//! What the two reviews do while a provider refuses their sends, or cannot be reached, for a short time.

use std::time::Instant;

use host_runtime::model_execution::backend::{
    BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal, ErrorClass,
    EventSink, FinishReason, LlmExecutionBackend,
};

use super::*;
use crate::history_summarizer_producer::host_tests::TestHost;
use crate::memory_reviewer::change_detection::SYSTEM_TEXT;
use crate::memory_reviewer::host_execution::{HostExecution, HostFailure, WAITS, Waits};
use crate::memory_reviewer::model_request::SendError;
use crate::memory_reviewer::stage_one;

/// How a run fails: its class and what the host says of it.
type Failure = (ErrorClass, &'static str);

/// A model behind the test's own host. It ends the first runs as `script` says and answers each other one.
#[derive(Default)]
struct Scripted {
    script: Mutex<VecDeque<Option<Failure>>>,
    /// Called at each send.
    at_send: Mutex<Option<Box<dyn Fn() + Send>>>,
    sent: Mutex<Vec<(Instant, BackendRequest)>>,
}

impl LlmExecutionBackend for Scripted {
    fn execute(
        &self,
        request: BackendRequest,
        sink: EventSink,
        _: CancellationToken,
    ) -> BackendFuture {
        let sent = (Instant::now(), request.clone());
        if let Some(at_send) = &*self.at_send.lock().unwrap() {
            at_send();
        }
        self.sent.lock().unwrap().push(sent);
        let failure = self.script.lock().unwrap().pop_front().flatten();
        Box::pin(async move {
            assert!(sink.mark_dispatched());
            if let Some((class, message)) = failure {
                return BackendTerminal::Failed(BackendError {
                    class,
                    message: message.to_owned(),
                    retry_after_secs: None,
                    provider_code: None,
                });
            }
            let (model, prompt) = (request.model, request.prompt);
            let system = request.system.unwrap_or_default();
            let replaced = &change("s1", "replaced", "m1", LATER, "user", "high");
            let text = if system.ends_with(&stage_one::system_text()) {
                FLAG
            } else if !system.ends_with(SYSTEM_TEXT) {
                RETIRE_CITING_LATER
            } else if prompt.contains(LATER) {
                replaced
            } else {
                NO_CHANGES
            };
            sink.emit(BackendEvent::AnsweringModel { model });
            sink.emit(BackendEvent::AssistantText {
                text: text.to_owned(),
                finish_reason: None,
            });
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed,
            }
        })
    }
}

impl Scripted {
    fn ends(&self, script: &[Option<Failure>]) {
        self.script.lock().unwrap().extend(script);
    }

    /// Checks the sends from `first` on against `refused`, the numbers of the refused ones: each is made again in the
    /// same bytes to the same model, in a session of its own, no earlier than its wait allows. Gives their models.
    fn made_again(&self, first: usize, refused: &[usize]) -> Vec<String> {
        let sent = &self.sent.lock().unwrap()[first..];
        for (&index, wait) in refused.iter().zip([50, 100]) {
            let [(at, send), (next_at, next)] = &sent[index..index + 2] else {
                unreachable!()
            };
            assert_eq!((&send.system, &send.prompt), (&next.system, &next.prompt));
            assert_eq!((&send.provider, &send.model), (&next.provider, &next.model));
            assert_eq!(send.max_output_tokens, next.max_output_tokens);
            assert!(*next_at - *at >= Duration::from_millis(wait), "no wait");
        }
        let sessions: HashSet<_> = sent.iter().map(|(_, send)| &send.session).collect();
        assert_eq!(sessions.len(), sent.len());
        sent.iter().map(|(_, send)| send.model.clone()).collect()
    }

    fn sends(&self) -> usize {
        self.sent.lock().unwrap().len()
    }
}

/// A project under `config`, whose worker reviews it through a host with the runs of `scripted`.
async fn reviewed_through(scripted: &Arc<Scripted>, config: DaemonConfig) -> (Rig, TestHost) {
    let host = TestHost::start_host(Some(Arc::clone(scripted) as _)).await;
    let mut rig = Rig::open_with(config).await;
    rig.bind_without_addresses();
    let producers = host.producer_factory();
    let (store, home) = (&rig.store, rig._dir.path());
    rig.worker = new_worker(&rig.handler, producers, store, home, &rig.status);
    (rig, host)
}

/// Drains the worker, and gives the runs settled with each wait that it asked for, in seconds.
async fn drained(rig: &Rig) -> (usize, Vec<u64>) {
    let waits = Arc::new(Waits::default());
    let settled = WAITS.scope(Arc::clone(&waits), rig.drain()).await;
    let asked = waits.asked.lock().unwrap();
    (settled, asked.iter().map(Duration::as_secs).collect())
}

/// The calls of kind review that the host's accounting holds for the project.
fn review_calls(rig: &Rig) -> Value {
    let binding = binding_with_harness(rig.project.to_str().unwrap(), "pi", "s1");
    let status = json!(rig.handler.model_usage.status(&binding));
    let rows = status["project"].as_array().unwrap();
    let review = rows.iter().find(|row| row["kind"] == "review");
    review.unwrap()["calls"].clone()
}

/// A memory with a later message, for a review under `config` through `scripted`.
async fn thursday_to_review(scripted: &Arc<Scripted>, config: DaemonConfig) -> (Rig, TestHost) {
    let (rig, host) = reviewed_through(scripted, config).await;
    rig.state_rules(&[THURSDAY]).await;
    rig.user_says_later("later-1", 1_700_000_000_000, TUESDAY)
        .await;
    (rig, host)
}

/// A session that replaces THURSDAY, behind the one that states it, for a review through `scripted`.
async fn session_to_review(scripted: &Arc<Scripted>) -> (Rig, TestHost) {
    let (rig, host) = reviewed_through(scripted, detection_config()).await;
    rig.state_rules(&[THURSDAY]).await;
    rig.drain().await;
    rig.publish_later("later-1", 1_700_000_000_000, LATER).await;
    rig.settle_capture().await;
    (rig, host)
}

fn memory_config() -> DaemonConfig {
    switch_config(ReviewApply::Contest)
}

/// The review of single memories with no first-stage model named, so one derived from the review model's name decides.
fn derived_config() -> DaemonConfig {
    let mut config = memory_config();
    config.memory_reviewer.model = Some("test/claude-opus-9".to_owned());
    config.memory_reviewer.stage1_model = None;
    config
}

const LATER: &str = "Branches are cut on Tuesdays from now on.";
const REFUSED: Option<Failure> = Some((ErrorClass::Transient, "the provider refuses for now"));
const LASTING: Option<Failure> = Some((ErrorClass::Permanent, "the provider refuses for good"));
/// The host's two messages for a lost connection, which it classes as lasting.
const UNREACHED: Option<Failure> = Some((
    ErrorClass::Permanent,
    "opencode could not reach the provider before it exited with status 1",
));
const BROKEN: Option<Failure> = Some((
    ErrorClass::Permanent,
    "pi connection to the provider failed or broke off",
));

/// A memory review whose sends are refused twice, in its first stage, of its own model or once in each, waits five and
/// ten seconds and settles on its model's answer. A lost connection is waited out as a refusal is. Rejects a wait in one of the two places, a count of refusals that one
/// stage keeps from the other, a loop with no wait, a send that is not counted, and a keep in the answer's place.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_memory_review_waits_out_two_refusals_in_either_stage() {
    use MemoryReviewerAttemptTerminal::{Complete, Failed};
    let (small, own) = (ANSWERING_SMALL, ANSWERING_MODEL);
    for (script, refused, models, terminals) in [
        (
            vec![REFUSED, REFUSED],
            [0, 1],
            [small, small, small, own],
            [Failed, Failed, Complete, Complete],
        ),
        (
            vec![None, UNREACHED, BROKEN],
            [1, 2],
            [small, own, own, own],
            [Complete, Failed, Failed, Complete],
        ),
        (
            vec![REFUSED, None, REFUSED],
            [0, 2],
            [small, small, own, own],
            [Failed, Complete, Failed, Complete],
        ),
    ] {
        let scripted = Arc::new(Scripted::default());
        let (rig, host) = thursday_to_review(&scripted, memory_config()).await;
        scripted.ends(&script);
        assert_eq!(drained(&rig).await, (1, vec![5, 10]));
        assert_eq!(scripted.made_again(0, &refused), models);
        // A keep would leave no hold: the model's retirement waits for a reader.
        assert_eq!(rig.active_review_holds(), 1);
        let root = rig.project.to_string_lossy().to_string();
        let outcomes = list_review_outcomes(&rig.store, &root, None, 16).unwrap();
        let job = &outcomes.outcomes[0].causal_identity;
        let attempts = rig.store.list_memory_reviewer_attempts(&root, job).unwrap();
        let ended = attempts
            .iter()
            .map(|attempt| attempt.terminal.as_ref().unwrap().0);
        assert_eq!(ended.collect::<Vec<_>>(), terminals);
        assert_eq!(review_calls(&rig), 4);
        host.end().await;
    }
}

/// A refusal of a derived first-stage model that has not answered yet gets the wait, and then moves the first stage to
/// the review model, as any failure of it does. Rejects a move with no wait, and a review that nobody decides.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_refused_derived_model_gives_way_to_the_review_model_behind_the_wait() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host) = thursday_to_review(&scripted, derived_config()).await;
    scripted.ends(&[REFUSED]);
    assert_eq!(drained(&rig).await, (1, vec![5]));
    let models = scripted.made_again(0, &[]);
    assert_eq!(models, ["claude-haiku-9", "claude-opus-9", "claude-opus-9"]);
    let sent = scripted.sent.lock().unwrap().clone();
    assert_eq!(sent[0].1.prompt, sent[1].1.prompt);
    assert_eq!(rig.active_review_holds(), 1);
    host.end().await;
}

/// A refusal that lasts spends one job's four attempts, with two waits, none behind the third refusal and no flat pause
/// beside them, and leaves the project's other review for later. Rejects a third wait, a pause of two seconds more, and
/// a second job that is sent into the same refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_refusal_that_lasts_spends_one_job_and_the_rest_wait() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host) = reviewed_through(&scripted, memory_config()).await;
    rig.state_rules(&[THURSDAY, LINTER]).await;
    let formatter = "Run the formatter instead of the linter before every commit.";
    for (id, text) in [("later-1", TUESDAY), ("later-2", formatter)] {
        rig.user_says_later(id, 1_700_000_000_000, text).await;
    }
    scripted.ends(&[REFUSED; 8]);
    assert_eq!(drained(&rig).await, (1, vec![5, 10]));
    assert_eq!(scripted.made_again(0, &[0, 1]), [ANSWERING_SMALL; 4]);
    assert_eq!(review_calls(&rig), 4);
    let root = rig.project.to_string_lossy().to_string();
    let now = crate::now_ms();
    let ready = rig.store.ready_memory_reviewer_jobs(&root, 16, now);
    assert_eq!(ready.unwrap().len(), 1, "the other review waits");
    host.end().await;
}

/// Puts the clock back by what the waits have moved it.
struct PutBack(Arc<Waits>);

impl Drop for PutBack {
    fn drop(&mut self) {
        for _ in self.0.asked.lock().unwrap().iter() {
            kernel::test_clock::step(-self.0.steps_ms);
        }
    }
}

/// No wait passes the end of the job's queue time, at which the ledger ends an attempt too. Behind a refusal
/// that leaves no room, in either stage, the next attempt follows at once. Rejects a wait that is held to the attempt's
/// thirty seconds alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_wait_passes_the_end_of_the_jobs_queue_time() {
    for script in [vec![REFUSED, REFUSED], vec![None, REFUSED, REFUSED]] {
        let scripted = Arc::new(Scripted::default());
        let (rig, host) = thursday_to_review(&scripted, memory_config()).await;
        assert_eq!(select_apart(&rig).await, 1);
        // The review keeps the end that it took the job with. The first wait moves the clock to where eight seconds are left
        // at the most, so the second wait of ten has no room, however slow the machine is. The ledger's end moves off at
        // each send, so that it cuts no attempt.
        let ends_in = |store: &MemoryStore, room: i64| {
            let end = crate::now_ms() + room;
            let set = format!("UPDATE memory_reviewer_jobs SET queue_deadline_ms = {end}");
            store.execute_tag_sql_for_test(&set).unwrap();
        };
        ends_in(&rig.store, 28_000);
        let store = Arc::clone(&rig.store);
        *scripted.at_send.lock().unwrap() = Some(Box::new(move || ends_in(&store, 1_000_000)));
        let waits = Arc::new(Waits {
            steps_ms: 20_000,
            ..Waits::default()
        });
        let _put_back = PutBack(Arc::clone(&waits));
        scripted.ends(&script);
        assert_eq!(WAITS.scope(Arc::clone(&waits), rig.drain()).await, 1);
        assert_eq!(*waits.asked.lock().unwrap(), [Duration::from_secs(5)]);
        assert_eq!(scripted.sends(), 4, "the next attempt follows at once");
        assert_eq!(rig.active_review_holds(), 1);
        host.end().await;
    }
}

/// What a provider's error is to the two reviews and to the count of a session's chunk.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// A stop that the provider named: the request is settled.
    Stop,
    /// It can be about the content: the review is given up at once, unread, as its last attempt leaves it, and the chunk
    /// counts as behind a stop.
    Doubt,
    /// It refuses the key: review closes for the process.
    Closing,
    /// It passes: the waits as for each refusal for load.
    Passing,
    /// It lasts, and each attempt asks again.
    Lasting,
}

/// Each kind of a provider's error in both harnesses, in the host's own reading of it. Rejects a further send behind a
/// stop or a doubt, a doubt that reads as a review that was declined or done or as a content filter's stop, one that
/// closes review for its 403, and an ordinary fault, the harness's own among them, that is given up for a word.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn each_kind_of_a_providers_error_is_sent_and_settled_as_it_allows() {
    use crate::history_summarizer::{ChunkFault, chunk_fault};
    use host_runtime::model_execution::backend::{Harness, is_content_filter};
    use host_runtime::model_execution::{opencode, pi, subprocess};
    use memory_store::memory_reviewer_ledger::AbstainReason::{BudgetExhausted, ModelDeclined};

    // Pi has the status in the text alone.
    let read = |is_stop, status: u16, text: &str| {
        [
            opencode::provider_error_end(is_stop, Some(status), text),
            pi::provider_error_end(is_stop, &format!("{status}: {text}")),
        ]
    };
    let own = |text| {
        [
            opencode::provider_error_end(false, None, text),
            pi::provider_error_end(false, text),
        ]
    };
    let crashed =
        |stderr| [Harness::OpenCode, Harness::Pi].map(|of| subprocess::exit_end(of, stderr));
    let policy = "Made up: against our usage policy. Please try again with another prompt.";
    let quota = r#"Made up: the quota is used up. {"violations": [{"quotaMetric": "made-up"}]}"#;
    let denied =
        "AccessDeniedException: Made up: not authorized to perform: a call, as no policy allows it";
    for (kind, ends) in [
        (Kind::Stop, read(true, 400, "Made up: blocked")),
        (Kind::Doubt, read(false, 400, policy)),
        (
            Kind::Doubt,
            read(false, 403, "Made up: your input was flagged"),
        ),
        (
            Kind::Doubt,
            read(
                false,
                403,
                "Made up: your request was rejected: content policy violation",
            ),
        ),
        (
            Kind::Doubt,
            read(false, 429, "Made up: content_policy_violation"),
        ),
        (
            Kind::Closing,
            read(
                false,
                403,
                "Made up: this API key is blocked by the organization's policy",
            ),
        ),
        (Kind::Passing, read(false, 429, quota)),
        (
            Kind::Lasting,
            read(
                false,
                404,
                "Made up: no endpoint matches the organization's data policy",
            ),
        ),
        (
            Kind::Lasting,
            crashed("TypeError: made up\n    at Array.filter (<anonymous>)"),
        ),
        (
            Kind::Doubt,
            read(false, 400, "Made up: a guardrail intervened"),
        ),
        (
            Kind::Passing,
            read(false, 429, "Made up: rate limit reached, try again"),
        ),
        (Kind::Lasting, read(false, 403, denied)),
        (
            Kind::Lasting,
            own("undefined is not an object (evaluating 'messages.filter')"),
        ),
    ] {
        for end in ends {
            let BackendTerminal::Failed(error) = end else {
                panic!("{kind:?}: {end:?}")
            };
            let of = format!("{kind:?} {error:?} {}", error.message);
            assert_eq!(
                is_content_filter(&error.message),
                kind == Kind::Stop,
                "{of}"
            );
            let failure = Some((error.class, &*error.message.clone().leak()));

            let scripted = Arc::new(Scripted::default());
            let (rig, host) = session_to_review(&scripted).await;
            let before = scripted.sends();
            scripted.ends(&[failure; 3]);
            let [passes, requests, given_up] = rig.session_counts();
            let (covered, waits) = drained(&rig).await;
            assert_eq!(waits.is_empty(), kind != Kind::Passing, "{of}");
            assert_eq!(
                rig.session_counts()[..2],
                [passes + 1, requests + 1],
                "{of}"
            );
            let sends = if kind == Kind::Passing { 3 } else { 1 };
            assert_eq!(scripted.sends() - before, sends, "{of}");
            assert_eq!(
                covered,
                usize::from(matches!(kind, Kind::Stop | Kind::Doubt)),
                "{of}"
            );
            assert_eq!(
                rig.session_counts()[2] - given_up,
                u64::from(kind == Kind::Doubt),
                "{of}"
            );
            if covered == 1 {
                scripted.script.lock().unwrap().clear();
                rig.worker.end_detection_waits_for_test();
                assert_eq!(drained(&rig).await, (0, vec![]), "{of}");
                assert_eq!(scripted.sends() - before, 1, "{of}");
            }
            host.end().await;

            // The first stage's request, and the one of the review's own model.
            for flagged in [false, true] {
                let scripted = Arc::new(Scripted::default());
                let (rig, host) = thursday_to_review(&scripted, memory_config()).await;
                scripted.ends(&vec![None; usize::from(flagged)]);
                scripted.ends(&[failure; 4]);
                let settled = usize::from(kind != Kind::Closing);
                assert_eq!(drained(&rig).await.0, settled, "{of}");
                let sends = match kind {
                    Kind::Stop | Kind::Doubt | Kind::Closing => 1 + usize::from(flagged),
                    Kind::Passing | Kind::Lasting => 4,
                };
                let is_open = rig.status.activation_state() == ActivationState::Open;
                assert_eq!(is_open, kind != Kind::Closing, "{of}");
                if !is_open {
                    assert_eq!(scripted.sends(), sends, "{of} {flagged}");
                    host.end().await;
                    continue;
                }
                let root = rig.project.to_string_lossy().to_string();
                let outcomes = list_review_outcomes(&rig.store, &root, None, 16).unwrap();
                let (sends, reason) = match kind {
                    // A stop of the first stage leaves the review to its own model, which gets a request of its own.
                    Kind::Stop => (2, ModelDeclined),
                    _ => (sends, BudgetExhausted),
                };
                assert_eq!(scripted.sends(), sends, "{of} {flagged}");
                if let [first, second] = &scripted.sent.lock().unwrap()[..] {
                    assert_ne!(first.1.prompt, second.1.prompt, "{of}");
                }
                assert_eq!(outcomes.outcomes[0].abstained_reason, Some(reason), "{of}");
                host.end().await;
            }

            let run = HistorySummarizerProducerError::RunFailed {
                run_id: "run".to_owned(),
                detail: error.message,
                classification: Some(history_summarizer_producer::ErrorClassification {
                    class: history_summarizer_producer::ErrorClass::from_wire(
                        error.class.as_wire_str(),
                    )
                    .unwrap(),
                    retry_after_secs: None,
                    scope: host_runtime::model_execution::protocol::ErrorScope::Model,
                }),
                class_field_present: true,
            };
            let ended = matches!(kind, Kind::Stop | Kind::Doubt).then_some(ChunkFault::Certain);
            assert_eq!(chunk_fault(&run), ended, "{of}");
        }
    }
}

/// A doubt gives the session up though its pass can write nothing: the project is archived while the request is with the
/// model, or the store takes no receipt. Behind that the pass sends nothing and writes the receipt of a session given up.
/// Rejects a request that goes out again, and a receipt of a session that was read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_doubt_is_remembered_where_its_pass_can_write_nothing() {
    for archived in [true, false] {
        let rig = thursday_stated().await;
        rig.publish_later("later-1", 1_700_000_000_000, LATER).await;
        rig.settle_capture().await;
        let before = detection_attempts(&rig).len();
        let doubt = host_runtime::model_execution::opencode::provider_error_end(
            false,
            Some(400),
            "Made up: blocked",
        );
        let BackendTerminal::Failed(doubt) = doubt else {
            unreachable!()
        };
        let failed = Err(HistorySummarizerProducerError::RunFailed {
            run_id: "run".to_owned(),
            detail: doubt.message,
            classification: None,
            class_field_present: false,
        });
        rig.state.await_results.lock().unwrap().push_back(failed);
        let kernel = rig.handler.kernel.kernel_store().unwrap();
        let store = rusqlite::Connection::open(kernel.db_path_for_test()).unwrap();
        if archived {
            rig.state.block_output.store(true, Ordering::SeqCst);
            let worker = Arc::clone(&rig.worker);
            let drain = tokio::spawn(async move { worker.drain(&CancellationToken::new()).await });
            while detection_attempts(&rig).len() == before {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            set_archive(&rig.handler, &rig.project, true).await;
            rig.state.block_output.store(false, Ordering::SeqCst);
            rig.state.notify.notify_one();
            assert_eq!(drain.await.unwrap(), 0);
            set_archive(&rig.handler, &rig.project, false).await;
        } else {
            store
                .execute_batch(
                    "CREATE TRIGGER no_receipt BEFORE INSERT ON commit_log WHEN NEW.operation_key LIKE '%#pass#%'
                     BEGIN SELECT RAISE(ABORT, 'no receipt'); END;",
                )
                .unwrap();
            assert_eq!(rig.drain().await, 0);
            store.execute_batch("DROP TRIGGER no_receipt").unwrap();
        }
        assert_eq!(rig.session_counts()[2], 0, "{archived}");
        rig.worker.end_detection_waits_for_test();
        assert_eq!(rig.drain().await, 1, "{archived}");
        assert_eq!(detection_attempts(&rig).len(), before + 1, "{archived}");
        assert_eq!(rig.session_counts()[2], 1, "{archived}");
        rig.given_up_receipt();
    }
}

/// A run that carries both a refused credential and a lost connection ends as the credential: one send, no wait, and
/// review closed. Rejects a lost connection that is read ahead of the class.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_refused_credential_wins_over_a_lost_connection() {
    let both = Some((ErrorClass::AuthRequired, BROKEN.unwrap().1));
    for session_review in [true, false] {
        let scripted = Arc::new(Scripted::default());
        let (rig, host) = if session_review {
            session_to_review(&scripted).await
        } else {
            thursday_to_review(&scripted, memory_config()).await
        };
        let before = scripted.sends();
        scripted.ends(&[both; 3]);
        assert_eq!(drained(&rig).await.1, [0_u64; 0]);
        assert_eq!(scripted.sends(), before + 1);
        assert_ne!(rig.status.activation_state(), ActivationState::Open);
        host.end().await;
    }
}

/// A session review reads the session behind one refusal and behind two, in one attempt: in its first, and in the one
/// behind an attempt whose three sends were refused. Rejects one send an attempt, and an answer that is dropped behind a
/// refusal. A lost connection is waited out as a refusal is.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_review_waits_out_two_refusals_in_one_attempt() {
    for scripts in [
        vec![vec![REFUSED]],
        vec![vec![UNREACHED, BROKEN]],
        vec![vec![REFUSED; 3], vec![REFUSED, REFUSED]],
    ] {
        let scripted = Arc::new(Scripted::default());
        let (rig, host) = session_to_review(&scripted).await;
        for script in &scripts {
            let (first, refusals) = (scripted.sends(), script.len());
            scripted.ends(script);
            let read = usize::from(refusals < 3);
            let waits = [5, 10][..2.min(refusals)].to_vec();
            assert_eq!(drained(&rig).await, (read, waits), "{script:?}");
            let refused = [0, 1];
            let models = scripted.made_again(first, &refused[..2.min(refusals)]);
            assert_eq!(models, vec![ANSWERING_MODEL; 3.min(refusals + 1)]);
            assert_eq!(rig.block().await.contains(&stated(LATER)), read == 1);
            if read == 0 {
                rig.worker.end_detection_waits_for_test();
            }
        }
        assert_eq!(review_calls(&rig), scripted.sends());
        host.end().await;
    }
}

/// Each attempt of a session review counts once, whatever its sends: the third gives the session up. The status and the
/// receipt count its request once as well. A lasting failure is sent once and gets no wait. Rejects an attempt counted
/// for each refusal or for none, a request counted for each send, and a further send behind every failure.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_reviews_attempt_counts_once_whatever_its_sends() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host) = session_to_review(&scripted).await;
    let refused = vec![REFUSED; 3];
    for (attempt, (script, waits)) in [
        (vec![LASTING], vec![]),
        (refused.clone(), vec![5, 10]),
        (refused, vec![5, 10]),
    ]
    .into_iter()
    .enumerate()
    {
        let (before, given_up) = (scripted.sends(), usize::from(attempt == 2));
        scripted.ends(&script);
        assert_eq!(drained(&rig).await, (given_up, waits));
        assert_eq!(scripted.sends() - before, script.len());
        let counts = [attempt as u64 + 2, attempt as u64 + 2, given_up as u64];
        assert_eq!(rig.session_counts(), counts);
        rig.worker.end_detection_waits_for_test();
    }
    assert!(rig.given_up_receipt().contains(" requests: 1,"));
    assert!(!rig.block().await.contains(&stated(LATER)));
    host.end().await;
}

/// A cancel in the wait behind a refused send ends the wait and the review, with no further send: in a session review,
/// and in a memory review in its first stage and at its own model. Rejects a wait that runs on behind the cancel, and a
/// send that a cancelled wait still makes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cancel_during_a_wait_sends_no_more() {
    for (session_review, script) in [
        (true, vec![REFUSED]),
        (false, vec![REFUSED]),
        (false, vec![None, REFUSED]),
    ] {
        let scripted = Arc::new(Scripted::default());
        let (rig, host) = if session_review {
            session_to_review(&scripted).await
        } else {
            thursday_to_review(&scripted, memory_config()).await
        };
        let sent = scripted.sends() + script.len();
        scripted.ends(&script);
        let cancel = CancellationToken::new();
        let waits = Arc::new(Waits {
            endless: true,
            ..Waits::default()
        });
        let mut drain = Box::pin(WAITS.scope(Arc::clone(&waits), rig.worker.drain(&cancel)));
        tokio::select! {
            _ = &mut drain => panic!("the review ended with no wait"),
            () = waits.begun.notified() => cancel.cancel(),
        }
        let ended = tokio::time::timeout(Duration::from_secs(30), drain).await;
        assert_eq!(ended.expect("the cancel ends the wait"), 0);
        assert_eq!(scripted.sends(), sent);
        host.end().await;
    }
}

/// A lasting failure of either stage gets none of these waits: the first stage makes its flat pause of two seconds, the
/// review's own model none. Rejects a wait behind every failure, and a first stage that lost its pause.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_lasting_failure_of_a_memory_review_gets_no_such_wait() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host) = thursday_to_review(&scripted, memory_config()).await;
    scripted.ends(&[LASTING, None, LASTING]);
    assert_eq!(drained(&rig).await, (1, vec![2]));
    assert_eq!(scripted.sends(), 4);
    host.end().await;
}

/// A further send asks the gate again, has a session of its own, and has what the ones ahead of it and their waits left
/// of the first one's time. Where the gate says no then, or that time ends, the request still was sent, and a model can
/// have seen it where one can have seen any of its sends. Rejects a further send behind a withdrawn consent, a deadline
/// of its own, a session that is named or deleted for another send, and a failure that reads as unsent or as seen.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_further_send_asks_the_gate_and_stands_inside_the_first_ones_deadline() {
    use host_runtime::model_execution::protocol::ErrorScope::{CredentialSource, Model};
    let sessions = ["a session", "a session-1", "a session-2"];
    let (first, second, third) = (90_000, 90_000 - 50, 90_000 - 150);
    for (seconds, scopes, yeses, error, reached, times, deleted) in [
        (
            90,
            vec![Model],
            1,
            SendError::EgressCheck,
            true,
            vec![first],
            2,
        ),
        (
            90,
            vec![CredentialSource],
            1,
            SendError::EgressCheck,
            false,
            vec![first],
            2,
        ),
        (
            4,
            vec![Model],
            9,
            SendError::Transient,
            true,
            vec![4_000],
            1,
        ),
        (
            90,
            vec![Model, Model],
            9,
            SendError::Deadline,
            true,
            vec![first, second, third],
            3,
        ),
    ] {
        let state = Arc::new(ProducerState::default());
        for scope in scopes {
            let refusal = HistorySummarizerProducerError::RunFailed {
                run_id: "run".to_owned(),
                detail: "the provider refuses for now".to_owned(),
                classification: Some(history_summarizer_producer::ErrorClassification {
                    class: history_summarizer_producer::ErrorClass::Transient,
                    retry_after_secs: None,
                    scope,
                }),
                class_field_present: true,
            };
            state.await_results.lock().unwrap().push_back(Err(refusal));
        }
        let timed_out = Err(HistorySummarizerProducerError::TimedOut);
        state.await_results.lock().unwrap().push_back(timed_out);
        let host = HostExecution::new(
            Arc::new(TestProducerFactory {
                state: Arc::clone(&state),
            }),
            PathBuf::from("/"),
            "pi".to_owned(),
            BTreeMap::new(),
            addresses_of("pi"),
            MODEL.to_owned(),
        );
        let asks = AtomicUsize::new(0);
        let failed = host
            .unwrap()
            .complete_resending(
                sessions[0],
                ("", "prompt"),
                1,
                tokio::time::Instant::now() + Duration::from_secs(seconds),
                memory_store::memory_reviewer_ledger::ResponseAllowance::FULL,
                &mut Default::default(),
                &|| asks.fetch_add(1, Ordering::SeqCst) < yeses,
            )
            .await;
        let sent = true;
        assert_eq!(
            failed.err(),
            Some(HostFailure {
                error,
                sent,
                reached
            })
        );
        let waited = state.await_timeouts.lock().unwrap().clone();
        assert_eq!(
            waited,
            times
                .iter()
                .copied()
                .map(Duration::from_millis)
                .collect::<Vec<_>>()
        );
        assert_eq!(*state.sessions.lock().unwrap(), sessions[..times.len()]);
        assert_eq!(*state.purges.lock().unwrap(), sessions[..deleted]);
    }
}
