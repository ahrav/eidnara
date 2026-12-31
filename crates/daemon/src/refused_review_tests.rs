//! What the two reviews do while a provider refuses their sends for a short time.

use std::time::Instant;

use host_runtime::model_execution::backend::{
    BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal, ErrorClass,
    EventSink, FinishReason, LlmExecutionBackend,
};

use super::*;
use crate::history_summarizer_producer::host_tests::TestHost;
use crate::memory_reviewer::change_detection::SYSTEM_TEXT;
use crate::memory_reviewer::host_execution::{ENDLESS_WAITS, HostExecution, HostFailure};
use crate::memory_reviewer::model_request::SendError;

/// A model behind the test's own host. It ends the first runs as `script` says, by class, and answers each other one.
#[derive(Default)]
struct Scripted {
    script: Mutex<VecDeque<Option<ErrorClass>>>,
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
        self.sent.lock().unwrap().push(sent);
        let class = self.script.lock().unwrap().pop_front().flatten();
        Box::pin(async move {
            assert!(sink.mark_dispatched());
            if let Some(class) = class {
                return BackendTerminal::Failed(BackendError {
                    class,
                    message: "the provider refuses for now".to_owned(),
                    retry_after_secs: None,
                    provider_code: None,
                });
            }
            let session_review = request.system.unwrap_or_default().ends_with(SYSTEM_TEXT);
            let (model, prompt) = (request.model, request.prompt);
            let replaced = &change("s1", "replaced", "m1", LATER, "user", "high");
            let text = match model.as_str() {
                ANSWERING_SMALL => FLAG,
                _ if session_review && prompt.contains(LATER) => replaced,
                _ if session_review => NO_CHANGES,
                _ => RETAIN,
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
    fn ends(&self, script: &[Option<ErrorClass>]) {
        self.script.lock().unwrap().extend(script);
    }

    /// Checks the sends from `first` on against `refused`, the numbers of the refused ones: each is made again in the
    /// same bytes to the same model, in a session of its own, no earlier than its wait allows. Gives their models.
    fn made_again(&self, first: usize, refused: [usize; 2]) -> Vec<String> {
        let sent = &self.sent.lock().unwrap()[first..];
        for (index, wait) in refused.into_iter().zip([50, 100]) {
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
}

/// A project under `config`, and a worker that reviews it through a host whose runs are `backend`'s.
async fn reviewed_through(
    backend: Arc<dyn LlmExecutionBackend>,
    config: DaemonConfig,
) -> (Rig, TestHost, Arc<Worker>) {
    let host = TestHost::start_host(Some(backend)).await;
    let rig = Rig::open_with(config).await;
    rig.bind_without_addresses();
    let producers = host.producer_factory();
    let worker = new_worker(
        &rig.handler,
        producers,
        &rig.store,
        rig._dir.path(),
        &rig.status,
    );
    (rig, host, worker)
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
async fn thursday_to_review(
    scripted: &Arc<Scripted>,
    config: DaemonConfig,
) -> (Rig, TestHost, Arc<Worker>) {
    let through = reviewed_through(Arc::clone(scripted) as _, config).await;
    through.0.state_rules(&[THURSDAY]).await;
    let at = 1_700_000_000_000;
    through.0.user_says_later("later-1", at, TUESDAY).await;
    through
}

/// A session that replaces THURSDAY, behind the one that states it, for a review through `scripted`.
async fn session_to_review(scripted: &Arc<Scripted>) -> (Rig, TestHost, Arc<Worker>) {
    let through = reviewed_through(Arc::clone(scripted) as _, detection_config()).await;
    through.0.state_rules(&[THURSDAY]).await;
    through.2.drain(&CancellationToken::new()).await;
    let at = 1_700_000_000_000;
    through.0.publish_later("later-1", at, LATER).await;
    through.0.settle_capture().await;
    through
}

const LATER: &str = "Branches are cut on Tuesdays from now on.";
const REFUSED: Option<ErrorClass> = Some(ErrorClass::Transient);

/// A memory review whose first two sends are refused, of its first stage or of its own model, waits behind each and
/// settles on the answer. Rejects a wait in one of the two places, a loop with no wait, and a send that is not counted.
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
            vec![None, REFUSED, REFUSED],
            [1, 2],
            [small, own, own, own],
            [Complete, Failed, Failed, Complete],
        ),
    ] {
        let scripted = Arc::new(Scripted::default());
        let (rig, host, worker) =
            thursday_to_review(&scripted, switch_config(ReviewApply::Contest)).await;
        scripted.ends(&script);
        assert_eq!(worker.drain(&CancellationToken::new()).await, 1);
        assert_eq!(scripted.made_again(0, refused), models);
        let root = rig.project.to_string_lossy().to_string();
        let outcomes = list_review_outcomes(&rig.store, &root, None, 16).unwrap();
        assert!(outcomes.outcomes[0].selected, "the proposal stands");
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

const LASTING: Option<ErrorClass> = Some(ErrorClass::Permanent);

/// A session review whose three sends of one attempt are refused counts one attempt, makes no fourth send, and reads the
/// session in the next attempt, whose first two sends are refused as well. Rejects one send an attempt, and an answer
/// that is dropped behind a refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_review_waits_out_two_refusals_in_one_attempt() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host, worker) = session_to_review(&scripted).await;
    scripted.ends(&[REFUSED; 3]);
    assert_eq!(worker.drain(&CancellationToken::new()).await, 0);
    assert_eq!(scripted.made_again(1, [0, 1]), [ANSWERING_MODEL; 3]);
    worker.end_detection_waits_for_test();
    scripted.ends(&[REFUSED, REFUSED]);
    assert_eq!(worker.drain(&CancellationToken::new()).await, 1);
    assert!(rig.block().await.contains(&stated(LATER)));
    assert_eq!(review_calls(&rig), 7);
    host.end().await;
}

/// Each attempt of a session review counts once, whatever its sends: the third covers the session with no answer.
/// A lasting failure is sent once. Rejects an attempt counted for each refusal or for none, and a further send behind
/// every failure.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_reviews_attempt_counts_once_whatever_its_sends() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host, worker) = session_to_review(&scripted).await;
    for (script, sends, covered) in [
        (vec![LASTING], 1, 0),
        (vec![REFUSED; 3], 3, 0),
        (vec![REFUSED; 3], 3, 1),
    ] {
        let before = scripted.sent.lock().unwrap().len();
        scripted.ends(&script);
        assert_eq!(worker.drain(&CancellationToken::new()).await, covered);
        assert_eq!(scripted.sent.lock().unwrap().len() - before, sends);
        worker.end_detection_waits_for_test();
    }
    assert!(!rig.block().await.contains(&stated(LATER)));
    host.end().await;
}

/// A cancel in the wait behind a refused send ends the wait and the review, with no further send: in a session review,
/// and in a memory review at a named model of the first stage and at one derived from the review model's name. Rejects
/// a wait that runs on behind the cancel, a send that a cancelled wait still makes, and no wait behind a derived model.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cancel_during_a_wait_sends_no_more() {
    let memory = switch_config(ReviewApply::Contest);
    let mut derived = memory.clone();
    derived.memory_reviewer.model = Some("test/claude-opus-9".to_owned());
    derived.memory_reviewer.stage1_model = None;
    for config in [Some(memory), Some(derived), None] {
        let scripted = Arc::new(Scripted::default());
        let (_rig, host, worker) = match config {
            Some(config) => thursday_to_review(&scripted, config).await,
            None => session_to_review(&scripted).await,
        };
        let sent = scripted.sent.lock().unwrap().len() + 1;
        scripted.ends(&[REFUSED]);
        let (cancel, begun) = (CancellationToken::new(), Arc::default());
        let drain = ENDLESS_WAITS.scope(Arc::clone(&begun), worker.drain(&cancel));
        let ended = async {
            let cancelled = async {
                begun.notified().await;
                cancel.cancel();
            };
            tokio::join!(drain, cancelled).0
        };
        let ended = tokio::time::timeout(Duration::from_secs(30), ended).await;
        assert_eq!(ended.expect("the cancel ends the wait"), 0);
        assert_eq!(scripted.sent.lock().unwrap().len(), sent);
        host.end().await;
    }
}

/// A lasting failure of either stage gets none of these waits: the memory review goes on to its next round. Rejects a
/// wait behind every failure.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_lasting_failure_of_a_memory_review_gets_no_such_wait() {
    let scripted = Arc::new(Scripted::default());
    let (_rig, host, worker) =
        thursday_to_review(&scripted, switch_config(ReviewApply::Contest)).await;
    scripted.ends(&[LASTING, None, LASTING]);
    let (cancel, begun) = (CancellationToken::new(), Arc::default());
    let drain = ENDLESS_WAITS.scope(Arc::clone(&begun), worker.drain(&cancel));
    tokio::select! {
        settled = drain => assert_eq!(settled, 1),
        () = begun.notified() => panic!("a wait behind a lasting failure"),
    }
    assert_eq!(scripted.sent.lock().unwrap().len(), 4);
    host.end().await;
}

/// A further send asks the gate again and has no more time than the first had. Where the gate says no then, the request
/// still was sent. Rejects a further send that the user's withdrawn consent would have held back, one outside the
/// deadline, and a failure that reads as unsent.
#[tokio::test(flavor = "current_thread")]
async fn a_further_send_asks_the_gate_and_stands_inside_the_first_ones_deadline() {
    for (seconds, asked, error) in [
        (90, 2, SendError::EgressCheck),
        (4, 1, SendError::Transient),
    ] {
        let state = Arc::new(ProducerState::default());
        let refusal = HistorySummarizerProducerError::RunFailed {
            run_id: "run".to_owned(),
            detail: "the provider refuses for now".to_owned(),
            classification: Some(history_summarizer_producer::ErrorClassification {
                class: history_summarizer_producer::ErrorClass::Transient,
                retry_after_secs: None,
                scope: host_runtime::model_execution::protocol::ErrorScope::Model,
            }),
            class_field_present: true,
        };
        state.await_results.lock().unwrap().push_back(Err(refusal));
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
                "a session",
                ("", "prompt"),
                1,
                tokio::time::Instant::now() + Duration::from_secs(seconds),
                memory_store::memory_reviewer_ledger::ResponseAllowance::FULL,
                &mut Default::default(),
                &|| asks.fetch_add(1, Ordering::SeqCst) == 0,
            )
            .await;
        assert_eq!(
            failed.err(),
            Some(HostFailure {
                error,
                sent: true,
                reached: true
            })
        );
        assert_eq!(asks.into_inner(), asked);
        assert_eq!(state.starts.load(Ordering::SeqCst), 1);
    }
}
