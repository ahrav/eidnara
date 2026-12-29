//! A claim of capture work whose preparation meets the Kernel store while it still opens, as the first message of a new
//! data root can. The clock is paused, so it moves only once the claim and all blocking work wait for something else.

use super::*;

const RULE: &str = "Use port 4321 for staging.";

/// A handler whose Kernel store has not begun to open, and a session that captures.
fn opening_handler() -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let made = handler_with_store(Arc::default(), default_test_config());
    let binding = capture_binding(&made.3, "pi");
    made.0.bind_route(test_route(7), binding);
    assert_eq!(made.0.kernel.state(), kernel_routes::KernelState::Starting);
    made
}

async fn offer(handler: &Handler) {
    let request = json!({"method": "memory.capture", "session_id": "ses",
        "messages": [{"id": "u1", "role": "user", "text": RULE}]});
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

async fn is_still_waiting(claim: &mut (impl Future<Output = Value> + Unpin)) {
    let ahead = tokio::time::timeout(Duration::from_secs(1), claim).await;
    assert!(
        ahead.is_err(),
        "the claim was answered while the store was opening: {ahead:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_message_that_met_the_opening_store_is_read_with_no_second_message() {
    let (handler, _store, dir, _project) = opening_handler();
    offer(&handler).await;
    let mut claim = Box::pin(next(&handler));
    is_still_waiting(&mut claim).await;
    // Another claim of the queue finds no lease in its way, and waits as well.
    let mut other = Box::pin(next(&handler));
    is_still_waiting(&mut other).await;

    let root = dir.path().join("kernel");
    let policy = StoreOpenPolicy::default();
    handler
        .kernel
        .open(root, policy, handler.cancel.clone())
        .await;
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
    assert_eq!(claim.await["state"], "pending");
    assert_eq!(prepared.load(Ordering::SeqCst), 1);
    // Behind the failure a claim waits for nothing, and reads the queue once as well.
    assert_eq!(next(&handler).await["state"], "pending");
    assert_eq!(prepared.load(Ordering::SeqCst), 2);
    assert_eq!(failed.elapsed(), Duration::ZERO);

    let queued = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((queued.pending, queued.failed), (1, 0));
}

#[tokio::test(start_paused = true)]
async fn a_claim_waits_no_longer_than_its_bound_and_not_at_all_with_nothing_queued() {
    let (handler, _store, _dir, _project) = opening_handler();
    let asked = tokio::time::Instant::now();
    assert_eq!(next(&handler).await["state"], "ready");
    assert_eq!(asked.elapsed(), Duration::ZERO);

    offer(&handler).await;
    let asked = tokio::time::Instant::now();
    assert_eq!(next(&handler).await["state"], "pending");
    // An OpenCode that closes waits for a claim under way, and its terminal ends it five seconds into a quit.
    assert_eq!(asked.elapsed().as_secs(), 3);
}
