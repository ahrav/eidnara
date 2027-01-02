//! A claim of capture work whose preparation meets the Kernel store while it still opens, as the first message of a new
//! data root can. The clock is paused, so it moves only once the claim and all blocking work wait for something else.

use super::*;

const RULE: &str = "Use port 4321 for staging.";

/// A handler whose Kernel store has not begun to open, and a session that captures.
fn opening_handler() -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    opening_handler_with(|_| ())
}

fn opening_handler_with(
    configure: impl Fn(&mut DaemonConfig),
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let made = handler_with_store(Arc::default(), default_test_config());
    let mut binding = capture_binding(&made.3, "pi");
    configure(&mut binding.config);
    made.0.bind_route(test_route(7), binding);
    made.0.kernel.set_expected(true);
    assert_eq!(made.0.kernel.state(), kernel_routes::KernelState::Starting);
    made
}

async fn offer(handler: &Handler) {
    offer_as(handler, "u1").await;
}

async fn offer_as(handler: &Handler, id: &str) {
    let request = json!({"method": "memory.capture", "session_id": "ses",
        "messages": [{"id": id, "role": "user", "text": RULE}]});
    let taken = handler.handle_memory_capture(test_route(7), &request).await;
    assert_eq!(tool_body(taken)["state"], "accepted");
}

async fn next(handler: &Handler) -> Value {
    let request = json!({"method": "memory.capture.next", "session_id": "ses"});
    let claim = handler.handle_native_capture_next(test_route(7), &request);
    // A claim with no bound of its own ends here and not with the run.
    let bounded = tokio::time::timeout(Duration::from_secs(60), claim).await;
    tool_body(bounded.expect("a claim waits for ever"))
}

/// Counts the preparations of a claim from here on.
fn preparations(handler: &Handler) -> Arc<AtomicUsize> {
    let count = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&count);
    handler.native_capture.lock().unwrap().preparing_for_test = Some(Arc::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    }));
    count
}

async fn open(handler: &Handler, dir: &tempfile::TempDir) {
    let (root, policy) = (dir.path().join("kernel"), StoreOpenPolicy::default());
    handler
        .kernel
        .open(root, policy, handler.cancel.clone())
        .await;
    assert_eq!(handler.kernel.state(), kernel_routes::KernelState::Ready);
}

fn counts(answer: &Value) -> [&Value; 4] {
    ["state", "pending", "failed", "completed"].map(|name| &answer[name])
}

async fn is_still_waiting(claim: &mut (impl Future<Output = Value> + Unpin)) {
    let ahead = tokio::time::timeout(Duration::from_secs(1), claim).await;
    assert!(
        ahead.is_err(),
        "the claim was answered while the store was opening: {ahead:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_message_that_met_the_opening_store_is_read_with_no_second_message() {
    let (handler, store, dir, project) = opening_handler();
    offer(&handler).await;
    let mut claim = Box::pin(next(&handler));
    is_still_waiting(&mut claim).await;
    // Another claim of the queue finds no lease in its way, and waits as well.
    let mut other = Box::pin(next(&handler));
    is_still_waiting(&mut other).await;

    open(&handler, &dir).await;
    // The open itself wakes both, and not the end of their bound. Who comes behind the open waits for no wake.
    let opened = tokio::time::Instant::now();
    let ended = handler.kernel.open_ended();
    tokio::time::timeout(Duration::ZERO, ended).await.unwrap();
    let (one, two) = tokio::join!(claim, other);
    assert_eq!(opened.elapsed(), Duration::ZERO);
    let (work, rest) = if one["state"] == "work" {
        (one, two)
    } else {
        (two, one)
    };
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(rest["state"], "pending", "{rest}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    assert_eq!(prompt["messages"][0]["text"], RULE, "{prompt}");

    let decision = json!({"message_id": prompt["messages"][0]["id"], "memories": []});
    let output = json!({"version": 1, "decisions": [decision]}).to_string();
    let submission = json!({"method": "memory.capture.submit", "session_id": "ses",
        "lease": work["lease"], "model": work["model"], "output": output});
    let taken = handler
        .handle_native_capture_submit(test_route(7), &submission)
        .await;
    assert_eq!(tool_body(taken)["state"], "processed");
    let queued = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((queued.pending, queued.completed), (0, 1));
}

#[tokio::test(start_paused = true)]
async fn a_store_that_fails_to_open_leaves_the_message_queued_and_reads_the_queue_once() {
    let (handler, store, _dir, project) = opening_handler();
    offer(&handler).await;
    let prepared = preparations(&handler);
    let mut claim = Box::pin(next(&handler));
    is_still_waiting(&mut claim).await;

    let kind = kernel_routes::UnavailableKind::Store;
    handler.kernel.mark_unavailable(kind);
    let failed = tokio::time::Instant::now();
    let answer = claim.await;
    assert_eq!(
        counts(&answer),
        [&json!("pending"), &json!(1), &json!(0), &json!(0)]
    );
    assert_eq!(prepared.load(Ordering::SeqCst), 1);
    // Behind the failure a claim waits for nothing, and reads the queue once as well.
    assert_eq!(counts(&next(&handler).await), counts(&answer));
    assert_eq!(prepared.load(Ordering::SeqCst), 2);
    assert_eq!(failed.elapsed(), Duration::ZERO);

    let queued = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((queued.pending, queued.failed), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn a_read_that_fails_on_an_open_store_is_not_taken_for_an_opening_one() {
    let (handler, _store, dir, _project) = opening_handler();
    open(&handler, &dir).await;
    let log = rusqlite::Connection::open(dir.path().join("kernel").join("kernel.sqlite")).unwrap();
    log.execute_batch("ALTER TABLE commit_log RENAME TO away")
        .unwrap();
    offer(&handler).await;
    let prepared = preparations(&handler);
    let answer = next(&handler).await;
    assert_eq!(
        counts(&answer),
        [&json!("pending"), &json!(1), &json!(0), &json!(0)]
    );
    assert_eq!(prepared.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn a_claim_waits_no_longer_than_its_bound_and_not_at_all_with_nothing_queued() {
    let (handler, _store, dir, _project) = opening_handler();
    let asked = tokio::time::Instant::now();
    assert_eq!(next(&handler).await["state"], "ready");
    assert_eq!(asked.elapsed(), Duration::ZERO);

    offer(&handler).await;
    let prepared = preparations(&handler);
    let asked = tokio::time::Instant::now();
    let answer = next(&handler).await;
    assert_eq!(
        counts(&answer),
        [&json!("pending"), &json!(1), &json!(0), &json!(0)]
    );
    // An OpenCode that closes waits for a claim under way, and its terminal ends it five seconds into a quit.
    assert_eq!(asked.elapsed(), Duration::from_secs(3));
    assert_eq!(prepared.load(Ordering::SeqCst), 1);

    open(&handler, &dir).await;
    assert_eq!(next(&handler).await["state"], "work");
}

/// The reading of what a message states asks for no stored memory, so it does not meet the opening store.
#[tokio::test(start_paused = true)]
async fn a_statement_reading_waits_for_no_store() {
    let (handler, _store, _dir, _project) =
        opening_handler_with(|config| config.statement_reading.enabled = true);
    offer(&handler).await;
    let asked = tokio::time::Instant::now();
    let work = next(&handler).await;
    assert_eq!(work["state"], "work", "{work}");
    let system = crate::memory_capture::STATEMENT_READING_SYSTEM_PROMPT;
    assert_eq!(work["system"], system);
    assert!(work["prompt"].as_str().unwrap().contains(RULE), "{work}");
    assert_eq!(asked.elapsed(), Duration::ZERO);
}

/// Without a model nothing is prepared.
#[tokio::test(start_paused = true)]
async fn a_message_behind_an_empty_model_chain_waits_for_no_store() {
    let (handler, _store, _dir, _project) =
        opening_handler_with(|config| config.model_chain.clear());
    offer(&handler).await;
    let asked = tokio::time::Instant::now();
    let answer = next(&handler).await;
    assert_eq!(
        counts(&answer),
        [&json!("pending"), &json!(1), &json!(0), &json!(0)]
    );
    assert_eq!(asked.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn no_more_claims_wait_than_the_daemon_declares_to_the_host() {
    let (handler, _store, dir, _project) = opening_handler();
    offer(&handler).await;
    let mut waiting: Vec<_> = (0..16)
        .map(|_| Box::pin(handler.kernel.open_ended()))
        .collect();
    for wait in &mut waiting {
        assert!(tokio::time::timeout(Duration::ZERO, wait).await.is_err());
    }
    let prepared = preparations(&handler);
    let asked = tokio::time::Instant::now();
    let answer = next(&handler).await;
    assert_eq!(
        counts(&answer),
        [&json!("pending"), &json!(1), &json!(0), &json!(0)]
    );
    assert_eq!(prepared.load(Ordering::SeqCst), 1);
    assert_eq!(asked.elapsed(), Duration::ZERO);

    // Each gives its place back with its end.
    drop(waiting);
    let mut claim = Box::pin(next(&handler));
    is_still_waiting(&mut claim).await;
    open(&handler, &dir).await;
    assert_eq!(claim.await["state"], "work");
}

#[tokio::test(start_paused = true)]
async fn a_frozen_plan_that_met_the_opening_store_is_committed_by_the_same_claim() {
    for with_a_message in [false, true] {
        let (handler, store, dir, project) = opening_handler();
        let key = capture_key(&project);
        offer(&handler).await;
        let jobs = store.pending_memory_captures(&key, "pi", now_ms()).unwrap();
        let plan =
            json!({"version": 3, "model": "custom-native/model", "existing": [], "memories": []});
        let frozen = store.prepare_memory_capture(jobs[0].row(), &plan.to_string());
        assert!(frozen.unwrap().is_some());
        if with_a_message {
            offer_as(&handler, "u2").await;
        }

        let prepared = preparations(&handler);
        let mut claim = Box::pin(next(&handler));
        is_still_waiting(&mut claim).await;
        open(&handler, &dir).await;
        let answer = claim.await;
        assert_eq!(prepared.load(Ordering::SeqCst), 2);
        let queued = store.memory_capture_status(&key).unwrap();
        let (state, left) = if with_a_message {
            ("work", 1)
        } else {
            ("ready", 0)
        };
        assert_eq!(answer["state"], state, "{answer}");
        assert_eq!((queued.pending, queued.completed), (left, 1));
    }
}

/// The open brings back which projects are archived and when each was restored. Until then a gateway's hand-in is queued by
/// nobody and answered `unavailable`, or `disabled` behind the user's no, and its `next` waits for the open, also for a
/// reading, which asks for no store. Behind the open both are served: that is the control. Rejects a daemon that takes a
/// map of archives that nobody has read for one that holds none.
#[tokio::test(start_paused = true)]
async fn a_gateway_is_held_to_no_archive_that_the_opening_store_has_not_brought_back() {
    let (handler, store, dir, project) = opening_handler();
    let mut binding = capture_binding(&project, OBSERVATIONAL_HARNESS);
    binding.config.statement_reading.enabled = true;
    handler.bind_route(test_route(7), binding);
    let hand_in = async |id: &str| {
        let request = json!({"method": "memory.capture", "session_id": "ses", "whole": true,
            "messages": [{"id": id, "role": "user", "text": RULE, "created_at_ms": 1}]});
        let taken = handler.handle_memory_capture(test_route(7), &request).await;
        tool_body(taken)["state"].clone()
    };
    assert_eq!(hand_in("u1").await, "unavailable");
    handler.capture_yeses.store(0, Ordering::SeqCst);
    assert_eq!(hand_in("u1").await, "disabled");
    handler.capture_yeses.store(usize::MAX, Ordering::SeqCst);
    // The no has settled a time, and this is not about that.
    (store.keep_capture_mark(memory_store::CaptureMark::default())).unwrap();
    let pending = || {
        store
            .memory_capture_status(&capture_key(&project))
            .unwrap()
            .pending
    };
    assert_eq!(pending(), 0);

    offer_as(&handler, "u2").await;
    // What is malformed is refused as behind the opening, and waits for nothing.
    let malformed = json!({"method": "memory.capture.next", "session_id": "ses", "model": 7});
    let refused = handler.handle_native_capture_next(test_route(7), &malformed);
    assert!(matches!(refused.await, PreparedOutcome::Error { .. }));
    let mut claim = Box::pin(next(&handler));
    is_still_waiting(&mut claim).await;
    open(&handler, &dir).await;
    assert_eq!(claim.await["state"], "work");
    assert_eq!(hand_in("u1").await, "accepted");
    assert_eq!(pending(), 2);
}
