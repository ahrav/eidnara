//! What the two reviews do while a provider refuses their sends for a short time.

use std::time::Instant;

use host_runtime::model_execution::backend::{
    BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal, ErrorClass,
    EventSink, FinishReason, LlmExecutionBackend,
};

use super::*;
use crate::history_summarizer_producer::host_tests::TestHost;
use crate::memory_reviewer::change_detection::SYSTEM_TEXT;
use crate::memory_reviewer::host_execution::PRODUCTION_WAITS;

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
            let model = request.model;
            let text = match model.as_str() {
                ANSWERING_SMALL => FLAG,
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
            assert_eq!(send.model, next.model);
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

/// The calls of kind review that the host's accounting holds for the project, one row's worth.
fn review_calls(rig: &Rig) -> Value {
    let binding = binding_with_harness(rig.project.to_str().unwrap(), "pi", "s1");
    let status = rig.handler.model_usage.status(&binding);
    let rows = json!(status)["project"].clone();
    assert_eq!(rows.as_array().map(Vec::len), Some(1), "{rows}");
    assert_eq!(rows[0]["kind"], "review");
    rows[0]["calls"].clone()
}

/// A memory with a later message, for a review through `scripted`.
async fn thursday_to_review(scripted: &Arc<Scripted>) -> (Rig, TestHost, Arc<Worker>) {
    let backend = Arc::clone(scripted);
    let through = reviewed_through(backend, switch_config(ReviewApply::Contest)).await;
    through.0.state_rules(&[THURSDAY]).await;
    let at = 1_700_000_000_000;
    through.0.user_says_later("later-1", at, TUESDAY).await;
    through
}

/// A session of three messages behind the one that states THURSDAY, for a review through `scripted`.
async fn session_to_review(scripted: &Arc<Scripted>) -> (Rig, TestHost, Arc<Worker>) {
    let through = reviewed_through(Arc::clone(scripted) as _, detection_config()).await;
    through.0.state_rules(&[THURSDAY]).await;
    through.2.drain(&CancellationToken::new()).await;
    for (index, text) in LATER.iter().enumerate() {
        let at = 1_700_000_000_000 + index as u64;
        let id = format!("later-{index}");
        through.0.publish_later(&id, at, text).await;
    }
    through.0.settle_capture().await;
    through
}

const LATER: [&str; 3] = [
    "Branches are cut on Tuesdays from now on.",
    "The changelog is written by hand.",
    "Tags are signed.",
];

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
        let (rig, host, worker) = thursday_to_review(&scripted).await;
        scripted.ends(&script);
        assert_eq!(worker.drain(&CancellationToken::new()).await, 1);
        assert_eq!(scripted.made_again(0, refused), models);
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

/// A session review whose first two sends are refused reads the messages in that attempt. Where the three sends
/// of an attempt are refused, one attempt is counted, no fourth send is made, and the next attempt reads them. A
/// permanent failure is sent once. Rejects one send an attempt, an attempt counted for each refusal, and a further
/// send behind every failure.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_session_review_waits_out_two_refusals_in_one_attempt() {
    let scripted = Arc::new(Scripted::default());
    let (rig, host, worker) = session_to_review(&scripted).await;
    for (script, sends) in [
        (vec![Some(ErrorClass::Permanent)], 1),
        (vec![REFUSED; 3], 3),
    ] {
        let before = scripted.sent.lock().unwrap().len();
        scripted.ends(&script);
        assert_eq!(worker.drain(&CancellationToken::new()).await, 0);
        assert_eq!(scripted.sent.lock().unwrap().len() - before, sends);
        worker.end_detection_waits_for_test();
    }
    scripted.ends(&[REFUSED, REFUSED]);
    assert_eq!(worker.drain(&CancellationToken::new()).await, 1);
    assert_eq!(scripted.made_again(5, [0, 1]), [ANSWERING_MODEL; 3]);
    let read = &scripted.sent.lock().unwrap()[7].1.prompt;
    assert!(LATER.iter().all(|text| read.contains(text)), "{read}");
    assert_eq!(review_calls(&rig), 8);
    host.end().await;
}

/// A cancel during the wait behind a refused send ends either review with no further send. The wait is production's, so
/// the cancel lands in it. Rejects a send that a cancelled wait still makes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_cancel_during_a_wait_sends_no_more() {
    PRODUCTION_WAITS.store(true, Ordering::Relaxed);
    for session_review in [false, true] {
        let scripted = Arc::new(Scripted::default());
        let (_rig, host, worker) = if session_review {
            session_to_review(&scripted).await
        } else {
            thursday_to_review(&scripted).await
        };
        let sent = scripted.sent.lock().unwrap().len() + 1;
        scripted.ends(&[REFUSED]);
        let cancel = CancellationToken::new();
        let drain = tokio::spawn({
            let (worker, cancel) = (Arc::clone(&worker), cancel.clone());
            async move { worker.drain(&cancel).await }
        });
        while scripted.sent.lock().unwrap().len() < sent {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        // The refused send's route closes ahead of the wait.
        host.standing(0).await;
        cancel.cancel();
        assert_eq!(drain.await.unwrap(), 0);
        assert_eq!(scripted.sent.lock().unwrap().len(), sent);
        host.end().await;
    }
}
