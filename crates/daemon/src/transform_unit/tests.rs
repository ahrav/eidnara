#[path = "host_tests.rs"]
mod host_tests;

use super::*;
use crate::transform_unit::{DetachedRunner, UnitOutcome, UnitRunner};
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::task::Poll;
use tokio::sync::oneshot;

#[test]
fn spent_meter_cannot_reenter_admitted_body() {
    let body = br#"{"kind":"transform"}"#;
    let pool = TestPool::with_capacity(footprint_of(body));
    let meter = ResidentMeter::new(&pool);
    admit_body(body, &meter).unwrap();
    let decoded: Value = decode_metered(body, &meter).unwrap();
    let charges = meter.take_charges();
    let calls = pool.reserve_calls();
    assert!(admit_body(body, &meter).is_err());
    assert_eq!(pool.reserve_calls(), calls);
    drop(decoded);
    drop(charges);
    assert_pool_released(&pool);
}

pub(super) async fn watchdog<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(10), future)
        .await
        .expect("test operation must finish before the watchdog")
}

pub(super) struct BlockingGate {
    entered: oneshot::Receiver<()>,
    // Dropping the sender also releases blocking_recv during assertion unwinding.
    _release: oneshot::Sender<()>,
}

impl BlockingGate {
    pub(super) fn new() -> (Self, Box<dyn FnOnce() + Send>) {
        let (entered_tx, entered) = oneshot::channel();
        let (release, released) = oneshot::channel();
        let hook = Box::new(move || {
            let _ = entered_tx.send(());
            let _ = released.blocking_recv();
        });
        (
            Self {
                entered,
                _release: release,
            },
            hook,
        )
    }

    pub(super) async fn wait_entered(&mut self) {
        watchdog(&mut self.entered)
            .await
            .expect("blocking worker must reach the gate");
    }
}

/// The tracker owns each join independently of the handler's response waiter.
#[derive(Default)]
pub(super) struct JoinedUnitRunner {
    worker: DetachedRunner,
    joins: TaskTracker,
    before_unit: Mutex<VecDeque<Box<dyn FnOnce() + Send>>>,
    pub(super) submitted: AtomicUsize,
    pub(super) completed: Arc<AtomicUsize>,
    pub(super) failed: Arc<AtomicUsize>,
}

impl UnitRunner for JoinedUnitRunner {
    fn run_unit(
        &self,
        work: Box<dyn FnOnce() -> UnitOutcome + Send>,
    ) -> Pin<Box<dyn Future<Output = Result<UnitOutcome, BlockingWorkFailed>> + Send + 'static>>
    {
        let gate = self.before_unit.lock().unwrap().pop_front();
        self.submitted.fetch_add(1, Ordering::SeqCst);
        let joined = self.worker.run_unit(Box::new(move || {
            if let Some(gate) = gate {
                gate();
            }
            work()
        }));
        let (send, receive) = oneshot::channel();
        let completed = Arc::clone(&self.completed);
        let failed = Arc::clone(&self.failed);
        self.joins.spawn(async move {
            let result = joined.await;
            if result.is_err() {
                failed.fetch_add(1, Ordering::SeqCst);
            }
            completed.fetch_add(1, Ordering::SeqCst);
            let _ = send.send(result);
        });
        Box::pin(async move { receive.await.expect("independent join owner must finish") })
    }

    fn cancel_signal(&self) -> CancelSignal {
        self.worker.cancel_signal()
    }
}

impl JoinedUnitRunner {
    pub(super) fn cancel(&self) {
        self.worker.cancel.cancel();
    }

    pub(super) async fn join_all(&self) {
        self.joins.close();
        watchdog(self.joins.wait()).await;
    }
}

// Unlike handle_transform_with_runner, the caller retains this pool to inspect its charge
// after the handler waiter is gone. Both use the metered body entry, not Value dispatch.
async fn metered_transform(
    handler: &Handler,
    request: Value,
    runner: &dyn UnitRunner,
    pool: &TestPool,
) -> PreparedOutcome {
    let body = serde_json::to_vec(&request).unwrap();
    let meter = ResidentMeter::new(pool);
    if let Err(outcome) = admit_body(&body, &meter) {
        return outcome;
    }
    let probe = lane_probe(&body);
    let entry = PassEntry {
        core: &handler.core,
        route: test_route(7),
        probe: probe.as_ref(),
        meter: &meter,
        runner,
        clock: crate::transform_unit::PassClock::now(),
    };
    handler.dispatch_body(&entry, &body).await.1
}

fn assert_pool_released(pool: &TestPool) {
    let _all = pool
        .try_reserve(pool.capacity())
        .expect("every resident byte must return after the worker is joined");
    assert!(
        pool.try_reserve(1).is_none(),
        "release must not grow the pool"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn aborted_waiter_preserves_commit_bookkeeping_and_worker_charges() {
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let handler = Arc::new(handler);
    let runner = Arc::new(JoinedUnitRunner::default());
    let first = request(vec![ck("m1", 1, "keep this committed message")]);
    // Exact capacity makes even one prematurely released byte observable.
    let pool = Arc::new(TestPool::with_capacity(footprint_of(
        &serde_json::to_vec(&first).unwrap(),
    )));
    let stale_date = "Today's date: Fri Jan 01 2016";
    handler
        .guidance_dates
        .lock()
        .unwrap()
        .insert("ses".to_string(), stale_date.to_string());
    assert!(store.load("ses").unwrap().row_version.is_none());
    let (mut gate, hook) = BlockingGate::new();
    *handler.after_transform_commit.lock().unwrap() = Some(hook);
    let waiter = {
        let handler = Arc::clone(&handler);
        let runner = Arc::clone(&runner);
        let pool = Arc::clone(&pool);
        let first = first.clone();
        tokio::spawn(async move { metered_transform(&handler, first, &*runner, &pool).await })
    };
    gate.wait_entered().await;

    let committed = store.load("ses").unwrap();
    assert!(committed.row_version.is_some());
    assert!(committed.meta.initialized);
    assert_eq!(committed.meta.guidance_date, stale_date);
    assert!(
        !handler
            .transform_session_roots
            .lock()
            .unwrap()
            .contains_key("ses")
    );
    assert_eq!(handler.guidance_dates.lock().unwrap()["ses"], stale_date);
    assert!(pool.try_reserve(1).is_none());
    assert_eq!(handler.transform_units.available_permits(), 3);

    waiter.abort();
    assert!(watchdog(waiter).await.unwrap_err().is_cancelled());
    runner.worker.cancel.cancel();
    assert_eq!(
        runner.joins.len(),
        1,
        "waiter abort is not worker completion"
    );
    assert!(
        pool.try_reserve(1).is_none(),
        "the parked worker still owns its request"
    );
    assert_eq!(handler.transform_units.available_permits(), 3);
    assert_eq!(
        store.load("ses").unwrap().row_version,
        committed.row_version
    );

    let released_at_ms = now_ms().max(0) as u64;
    drop(gate);
    runner.join_all().await;
    assert!(
        DISPATCH_HEALTH
            .last_dispatch_completed_at_ms
            .load(Ordering::Relaxed)
            >= released_at_ms,
        "the unit's end must advance the lane heartbeat after its waiter was aborted"
    );
    assert!(
        handler.transform_session_roots.lock().unwrap()["ses"].contains(&canonical_root(&project))
    );
    assert!(!handler.guidance_dates.lock().unwrap().contains_key("ses"));
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert_pool_released(&pool);

    // The pass's after-pass job holds the store until it writes the breadcrumbs. Its look at the user's file, which runs
    // behind it for a session with capture off, holds the store while it asks for the mark.
    handler.after_pass_jobs.settled().await;
    super::capture_consent_tests::settled(&handler).await;
    *handler.store.lock().unwrap() = None;
    drop(store);
    let store = Arc::new(
        MemoryStore::open(&dev_descriptor_at(
            dir.path().join("data").to_str().unwrap(),
        ))
        .unwrap(),
    );
    let persisted = store.load("ses").unwrap();
    assert!(persisted.row_version >= committed.row_version);
    assert_eq!(persisted.core, committed.core);
    assert_eq!(persisted.meta.guidance_date, stale_date);
    handler.install_store_for_test(Arc::clone(&store));

    let runner = JoinedUnitRunner::default();
    let mut next = first;
    next["render_config"] = json!("cfg1");
    let response = tool_body(watchdog(metered_transform(&handler, next, &runner, &pool)).await);
    runner.join_all().await;
    // The second pass's receipt is written by its after-pass job.
    watchdog(handler.after_pass_jobs.settled()).await;
    assert_eq!(response["action"], "HARD");
    assert_eq!(response["committed"], true);
    let fresh = store.load("ses").unwrap().meta.guidance_date;
    assert_ne!(fresh, stale_date);
    let trace = store.load_pass_trace("ses").unwrap().unwrap();
    assert_eq!(trace.receive_count, 2);
    // The receive breadcrumb and guidance computation use the same pass timestamp.
    assert_eq!(
        fresh,
        handler.guidance_date_line_for_ms(trace.last_received_at_ms),
        "the next pass must compute a fresh date rather than reuse the committed pin"
    );
    assert_pool_released(&pool);
}

#[tokio::test(flavor = "current_thread")]
async fn aborted_page_waiter_keeps_applying_and_staged_bytes_until_worker_finishes() {
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let handler = Arc::new(handler);
    let runner = Arc::new(JoinedUnitRunner::default());
    let unpaged = request(vec![ck("m1", 1, "assembled page content")]);
    let mut page = unpaged.clone();
    page["transform_page_id"] = json!("held-page");
    page["transform_generation"] = json!(0);
    page["transform_page_index"] = json!(0);
    page["transform_page_total"] = json!(1);
    page["transform_page_complete"] = json!(true);
    page["transform_page_digest"] = json!(transform_page_content_digest(&page));
    let body = serde_json::to_vec(&page).unwrap();
    let staged_bytes = body.len();
    let pool = Arc::new(TestPool::with_capacity(footprint_of(&body)));
    let (mut gate, hook) = BlockingGate::new();
    *handler.after_transform_commit.lock().unwrap() = Some(hook);
    let waiter = {
        let handler = Arc::clone(&handler);
        let runner = Arc::clone(&runner);
        let pool = Arc::clone(&pool);
        let page = page.clone();
        tokio::spawn(async move { metered_transform(&handler, page, &*runner, &pool).await })
    };
    gate.wait_entered().await;
    let assert_applying = || {
        let pages = handler.transform_pages.lock().unwrap();
        assert!(matches!(
            &pages.sessions["ses"].phase,
            TransformPagePhase::Applying { transform_id, bytes }
                if transform_id == "held-page" && *bytes == staged_bytes
        ));
        assert_eq!(pages.total_staged_bytes, staged_bytes);
        assert_eq!(pages.pending_transform_count, 1);
        assert!(pages.sessions["ses"].completed.is_none());
    };
    assert_applying();
    assert!(store.load("ses").unwrap().row_version.is_some());
    assert!(pool.try_reserve(1).is_none());

    waiter.abort();
    assert!(watchdog(waiter).await.unwrap_err().is_cancelled());
    runner.worker.cancel.cancel();
    assert_applying();
    assert_eq!(runner.joins.len(), 1);
    assert!(pool.try_reserve(1).is_none());
    assert_eq!(handler.transform_units.available_permits(), 3);
    for blocked in [unpaged.clone(), page.clone()] {
        let outcome =
            watchdog(handler.handle_transform_with_runner(test_route(7), blocked, &*runner)).await;
        assert_eq!(error_code(outcome), "authority_transform_page_in_progress");
        assert_applying();
    }
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 1);

    drop(gate);
    runner.join_all().await;
    {
        let pages = handler.transform_pages.lock().unwrap();
        assert!(!pages.sessions.contains_key("ses"));
        assert_eq!(pages.total_staged_bytes, 0);
        assert_eq!(pages.pending_transform_count, 0);
        assert_eq!(pages.completed_bytes, 0);
    }
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert_pool_released(&pool);

    let runner = JoinedUnitRunner::default();
    let response = tool_body(watchdog(metered_transform(&handler, unpaged, &runner, &pool)).await);
    assert!(response["action"].is_string(), "{response}");
    page["transform_page_id"] = json!("next-page");
    let response = tool_body(watchdog(metered_transform(&handler, page, &runner, &pool)).await);
    assert!(response["action"].is_string(), "{response}");
    runner.join_all().await;
    let pages = handler.transform_pages.lock().unwrap();
    assert!(matches!(
        pages.sessions["ses"].phase,
        TransformPagePhase::Idle
    ));
    assert!(pages.completed("ses", "next-page").is_some());
    assert_eq!(pages.total_staged_bytes, 0);
    assert_eq!(pages.pending_transform_count, 0);
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert_pool_released(&pool);
}

/// A series of a second root whose request goes while the lineage rule's job for the window is queued keeps its resident bytes and its staged page counted until that job is over. The job is the last of those that the same series runs up to its refusal.
#[test]
fn a_series_dropped_while_the_lineage_rule_reads_its_window_keeps_its_bytes_counted() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    runtime.block_on(async {
        let (_, store, _dir, roots) = session_routed_at_a_second_root().await;
        let handler = restarted(&store, &roots);
        bind_ses(&handler, 7, &roots[1]);
        let runner = JoinedUnitRunner::default();
        let mut page = request(vec![ck("x1", 1, "another conversation")]);
        page["transform_page_id"] = json!("theirs");
        page["transform_generation"] = json!(0);
        page["transform_page_index"] = json!(0);
        page["transform_page_total"] = json!(1);
        page["transform_page_complete"] = json!(true);
        page["transform_page_digest"] = json!(transform_page_content_digest(&page));
        let body = serde_json::to_vec(&page).unwrap();
        let pool = TestPool::with_capacity(footprint_of(&body));
        let staged = || handler.transform_pages.lock().unwrap().total_staged_bytes;
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());

        let mut whole = Box::pin(metered_transform(&handler, page.clone(), &runner, &pool));
        let (mut gate, mut jobs) = (None, 0);
        let refused = loop {
            gate = run_queued_job(gate).await;
            match whole.as_mut().poll(&mut cx) {
                Poll::Ready(outcome) => break outcome,
                Poll::Pending => jobs += 1,
            }
        };
        assert_eq!(error_code(refused), "session_unresolved");
        drop(whole);
        assert_eq!(staged(), 0);
        assert_pool_released(&pool);

        let mut dropped = Box::pin(metered_transform(&handler, page, &runner, &pool));
        for _ in 0..jobs {
            gate = run_queued_job(gate).await;
            assert!(dropped.as_mut().poll(&mut cx).is_pending());
        }
        drop(dropped);
        assert_eq!(staged(), body.len());
        assert!(pool.try_reserve(1).is_none());
        drop(gate);
        watchdog(async {
            while staged() > 0 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await;
        assert_pool_released(&pool);
    });
}

/// A pass that the lineage rule refuses frees its window ahead of what counts the window's bytes. The page guard is the last of that, and its drop waits here for the lock of the pages.
#[test]
fn a_refused_pass_frees_its_window_ahead_of_its_hold() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let (handler, _store, _dir, _roots) = runtime.block_on(session_routed_at_a_second_root());
    let shown = request(vec![ck("x1", 1, "another conversation")]);
    let parsed: TransformRequest = serde_json::from_value(shown).unwrap();
    let window = Arc::downgrade(&parsed.messages[0]);
    let core = Arc::clone(&handler.core);
    let guard = PageApplyGuard::new(core, "ses".to_string(), "theirs".to_string());
    let guard = Arc::new(guard);
    let pages = handler.transform_pages.lock().unwrap();
    std::thread::scope(|scope| {
        let refused = scope.spawn(|| {
            let pool = TestPool::unbounded();
            let entry = PassEntry {
                core: &handler.core,
                route: test_route(8),
                probe: None,
                meter: &ResidentMeter::new(&pool),
                runner: &DetachedRunner::default(),
                clock: crate::transform_unit::PassClock::now(),
            };
            let ticket = TransformDispatchTicket::new(&DISPATCH_HEALTH);
            let now = std::time::Instant::now();
            let pass = handler.handle_transform_typed(&entry, parsed, Some(guard), now, &ticket);
            error_code(runtime.block_on(pass))
        });
        let waits = std::time::Instant::now();
        while window.strong_count() > 0 && waits.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(1));
        }
        let freed = window.strong_count() == 0 && !refused.is_finished();
        drop(pages);
        assert_eq!(refused.join().unwrap(), "session_unresolved");
        assert!(freed, "the hold was given back ahead of the window");
    });
}

#[test]
fn stale_apply_release_preserves_newer_attempt_and_matching_release_runs_once() {
    // Two live attempts retain 37 and 11 bytes. The second exposes an extra decrement
    // that zero-saturating counters would hide with only one attempt.
    let mut pages = TransformPageCoordinator {
        total_staged_bytes: 48,
        pending_transform_count: 2,
        ..TransformPageCoordinator::default()
    };
    pages.set_phase(
        "ses",
        TransformPagePhase::Applying {
            transform_id: "new-attempt".to_string(),
            bytes: 37,
        },
    );
    pages.set_phase(
        "other",
        TransformPagePhase::Applying {
            transform_id: "other-attempt".to_string(),
            bytes: 11,
        },
    );

    assert!(!pages.release_applying("ses", "old-attempt"));
    assert!(matches!(
        &pages.sessions["ses"].phase,
        TransformPagePhase::Applying { transform_id, bytes }
            if transform_id == "new-attempt" && *bytes == 37
    ));
    assert_eq!(pages.total_staged_bytes, 48);
    assert_eq!(pages.pending_transform_count, 2);

    assert!(pages.release_applying("ses", "new-attempt"));
    assert!(!pages.sessions.contains_key("ses"));
    assert_eq!(pages.total_staged_bytes, 11);
    assert_eq!(pages.pending_transform_count, 1);
    assert!(!pages.release_applying("ses", "new-attempt"));
    assert_eq!(pages.total_staged_bytes, 11);
    assert_eq!(pages.pending_transform_count, 1);
    assert!(pages.release_applying("other", "other-attempt"));
    assert_eq!(pages.total_staged_bytes, 0);
    assert_eq!(pages.pending_transform_count, 0);
    assert!(pages.sessions.is_empty());
}

#[test]
fn discard_leaves_an_applying_phase_to_its_guard() {
    let mut pages = TransformPageCoordinator::default();
    let staged = pages
        .stage(
            "ses",
            test_route(31),
            "t-1".to_string(),
            1,
            0,
            1,
            "d0".to_string(),
            json!({"messages": []}),
            37,
            true,
            1,
            Instant::now(),
        )
        .unwrap();
    assert!(matches!(staged, TransformPageStageAction::Apply { .. }));
    assert_eq!(pages.total_staged_bytes, 37);
    assert_eq!(pages.pending_transform_count, 1);

    assert_eq!(pages.discard("ses"), None);
    assert!(matches!(
        &pages.sessions["ses"].phase,
        TransformPagePhase::Applying { transform_id, bytes }
            if transform_id == "t-1" && *bytes == 37
    ));
    assert_eq!(pages.total_staged_bytes, 37);
    assert_eq!(pages.pending_transform_count, 1);
    assert!(matches!(
        pages.stage(
            "ses",
            test_route(31),
            "t-2".to_string(),
            1,
            0,
            1,
            "d1".to_string(),
            json!({"messages": []}),
            5,
            true,
            2,
            Instant::now(),
        ),
        Err(TransformPageStageError::InProgress)
    ));

    assert!(pages.release_applying("ses", "t-1"));
    assert_eq!(pages.total_staged_bytes, 0);
    assert_eq!(pages.pending_transform_count, 0);
    assert!(pages.sessions.is_empty());
}

#[test]
fn discard_during_apply_drops_the_retained_response_and_retains_none_afterwards() {
    fn stage_final(pages: &mut TransformPageCoordinator, id: &str) {
        let staged = pages
            .stage(
                "ses",
                test_route(31),
                id.to_string(),
                1,
                0,
                1,
                "d".to_string(),
                json!({"messages": []}),
                7,
                true,
                1,
                Instant::now(),
            )
            .unwrap();
        assert!(matches!(staged, TransformPageStageAction::Apply { .. }));
    }
    fn finish(pages: &mut TransformPageCoordinator, id: &str) {
        pages.finish_apply(
            "ses",
            test_route(31),
            id.to_string(),
            1,
            1,
            "d".to_string(),
            String::new(),
            Some(PreparedOutput::cached_bytes(vec![0; 5])),
        );
    }

    let mut pages = TransformPageCoordinator::default();
    stage_final(&mut pages, "a");
    finish(&mut pages, "a");
    assert!(pages.completed("ses", "a").is_some());
    stage_final(&mut pages, "b");
    assert_eq!(pages.discard("ses"), None);
    assert_eq!(pages.completed_bytes, 0);
    assert_eq!(pages.total_staged_bytes, 7);
    assert!(pages.release_applying("ses", "b"));
    assert!(pages.completed("ses", "a").is_none());
    assert!(pages.sessions.is_empty());

    let mut pages = TransformPageCoordinator::default();
    stage_final(&mut pages, "a");
    finish(&mut pages, "a");
    stage_final(&mut pages, "b");
    assert_eq!(pages.discard("ses"), None);
    finish(&mut pages, "b");
    assert!(pages.completed("ses", "b").is_none());
    assert_eq!(pages.completed_bytes, 0);
    assert_eq!(pages.total_staged_bytes, 0);
    assert!(pages.sessions.is_empty());

    let mut pages = TransformPageCoordinator::default();
    stage_final(&mut pages, "c");
    finish(&mut pages, "c");
    assert!(pages.completed("ses", "c").is_some());
}

#[tokio::test(flavor = "current_thread")]
async fn four_parked_units_keep_fifth_waiter_off_the_blocking_pool() {
    assert_eq!(TRANSFORM_UNITS_AT_ONCE, 4);
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let handler = Arc::new(handler);
    let runner = Arc::new(JoinedUnitRunner::default());
    let mut parked = Vec::new();
    for index in 0..4 {
        let route = test_route(20 + index);
        let session = format!("unit-{index}");
        handler.bind_route(route, binding(project.to_str().unwrap(), &session));
        let mut input = request(vec![ck("m1", 1, "one bounded unit")]);
        input["session_id"] = json!(session);
        let (mut gate, hook) = BlockingGate::new();
        runner.before_unit.lock().unwrap().push_back(hook);
        let waiter = {
            let handler = Arc::clone(&handler);
            let runner = Arc::clone(&runner);
            tokio::spawn(async move {
                handler
                    .handle_transform_with_runner(route, input, &*runner)
                    .await
            })
        };
        gate.wait_entered().await;
        parked.push((gate, waiter));
    }
    assert_eq!(handler.transform_units.available_permits(), 0);
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 4);
    assert_eq!(runner.joins.len(), 4);

    let input = request(vec![ck("m1", 1, "fifth unit")]);
    let pool = TestPool::with_capacity(footprint_of(&serde_json::to_vec(&input).unwrap()));
    let mut fifth = Box::pin(metered_transform(&handler, input.clone(), &*runner, &pool));
    // It parks on the exhausted permit acquisition, without a scheduling race.
    park(&mut fifth).await;
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 4);
    assert!(
        pool.try_reserve(1).is_none(),
        "the queued request retains its decode charge"
    );
    drop(fifth);
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 4);
    assert_pool_released(&pool);
    assert!(store.load("ses").unwrap().row_version.is_none());
    assert!(matches!(
        handler.transform_snapshots.lock().unwrap().get("ses"),
        TransformSnapshotLookup::Missing
    ));
    assert_eq!(handler.transform_units.available_permits(), 0);

    let mut replacement = Box::pin(metered_transform(&handler, input, &*runner, &pool));
    park(&mut replacement).await;
    assert!(pool.try_reserve(1).is_none());
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 4);
    assert_eq!(handler.transform_units.available_permits(), 0);

    // The other three gates stay closed so only permit admission can unblock the replacement.
    let (gate, first_waiter) = parked.remove(0);
    drop(gate);
    let (first, replacement) = watchdog(async { tokio::join!(first_waiter, replacement) }).await;
    assert_eq!(tool_body(first.unwrap())["committed"], true);
    assert_eq!(tool_body(replacement)["committed"], true);
    assert!(store.load("ses").unwrap().row_version.is_some());
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 5);
    assert_eq!(runner.completed.load(Ordering::SeqCst), 2);
    assert_eq!(runner.joins.len(), 3);
    assert_eq!(handler.transform_units.available_permits(), 1);
    assert_pool_released(&pool);
    for index in 1..4 {
        assert!(
            store
                .load(&format!("unit-{index}"))
                .unwrap()
                .row_version
                .is_none()
        );
    }

    for (gate, waiter) in parked {
        drop(gate);
        let response = tool_body(watchdog(waiter).await.unwrap());
        assert_eq!(response["committed"], true);
    }
    runner.join_all().await;
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 5);
    assert_eq!(runner.completed.load(Ordering::SeqCst), 5);
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert_pool_released(&pool);
}

#[tokio::test(flavor = "current_thread")]
async fn admission_refuses_the_request_past_the_waiter_bound_and_declares_it() {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let handler = Arc::new(handler);
    let runner = Arc::new(JoinedUnitRunner::default());
    let mut parked = Vec::new();
    for index in 0..TRANSFORM_UNITS_AT_ONCE {
        let route = test_route(20 + index as u16);
        let session = format!("unit-{index}");
        handler.bind_route(route, binding(project.to_str().unwrap(), &session));
        let mut input = request(vec![ck("m1", 1, "one bounded unit")]);
        input["session_id"] = json!(session);
        let (mut gate, hook) = BlockingGate::new();
        runner.before_unit.lock().unwrap().push_back(hook);
        let waiter = {
            let handler = Arc::clone(&handler);
            let runner = Arc::clone(&runner);
            tokio::spawn(async move {
                handler
                    .handle_transform_with_runner(route, input, &*runner)
                    .await
            })
        };
        gate.wait_entered().await;
        parked.push((gate, waiter));
    }
    assert_eq!(handler.transform_units.available_permits(), 0);

    let input = request(vec![ck("m1", 1, "queued unit")]);
    // Waiters of distinct sessions, so each session lane holds one pass and only the
    // admission bound can refuse.
    let queued_on = |index: usize| {
        let route = test_route(50 + index as u16);
        let session = format!("queued-{index}");
        handler.bind_route(route, binding(project.to_str().unwrap(), &session));
        let mut queued = input.clone();
        queued["session_id"] = json!(session);
        (route, queued)
    };
    let mut waiting = Vec::new();
    for index in TRANSFORM_UNITS_AT_ONCE..TRANSFORM_ADMISSION_PERMITS {
        let (route, queued) = queued_on(index);
        let mut queued = Box::pin(handler.handle_transform_with_runner(route, queued, &*runner));
        park(&mut queued).await;
        waiting.push(queued);
    }
    assert_eq!(
        runner.submitted.load(Ordering::SeqCst),
        TRANSFORM_UNITS_AT_ONCE
    );

    let refused_pool = TestPool::with_capacity(footprint_of(&serde_json::to_vec(&input).unwrap()));
    let refused = watchdog(metered_transform(
        &handler,
        input.clone(),
        &*runner,
        &refused_pool,
    ))
    .await;
    assert_eq!(error_code(refused), "queue_full");
    assert_pool_released(&refused_pool);
    let refused_route = test_route(40);
    handler.bind_route(refused_route, binding(project.to_str().unwrap(), "refused"));
    let mut refused_input = request(vec![ck("m1", 1, "refused unit")]);
    refused_input["session_id"] = json!("refused");
    refused_input["prompt_surface_config_identity"] = json!("refused-identity");
    let refused =
        watchdog(handler.handle_transform_with_runner(refused_route, refused_input, &*runner))
            .await;
    assert_eq!(error_code(refused), "queue_full");
    assert!(
        !handler
            .transform_route_channels
            .lock()
            .unwrap()
            .contains_key(&refused_route)
    );
    assert!(
        !handler
            .prompt_surface_epochs
            .lock()
            .unwrap()
            .contains_key("refused")
    );
    assert_eq!(
        runner.submitted.load(Ordering::SeqCst),
        TRANSFORM_UNITS_AT_ONCE
    );
    assert!(matches!(
        handler.transform_snapshots.lock().unwrap().get("ses"),
        TransformSnapshotLookup::Missing
    ));

    drop(waiting.pop());
    let (route, readmitted) = queued_on(TRANSFORM_ADMISSION_PERMITS - 1);
    let mut readmitted =
        Box::pin(handler.handle_transform_with_runner(route, readmitted, &*runner));
    park(&mut readmitted).await;
    waiting.push(readmitted);

    drop(waiting);
    for (gate, waiter) in parked {
        drop(gate);
        assert_eq!(
            tool_body(watchdog(waiter).await.unwrap())["committed"],
            true
        );
    }
    runner.join_all().await;
    assert_eq!(
        handler.transform_units.available_permits(),
        TRANSFORM_UNITS_AT_ONCE
    );
    assert_eq!(
        handler.transform_admission.available_permits(),
        TRANSFORM_ADMISSION_PERMITS
    );
    assert!(store.load("ses").unwrap().row_version.is_none());
    assert_eq!(
        Handler::new().resources().general_task_hold_bound,
        TRANSFORM_ADMISSION_PERMITS + kernel_routes::OPEN_WAITS
    );
}

#[tokio::test(flavor = "current_thread")]
async fn cancelled_unit_releases_its_charges_without_store_work() {
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let runner = JoinedUnitRunner::default();
    runner.worker.cancel.cancel();
    let pool = TestPool::with_capacity(64 * 1024);
    let outcome = watchdog(metered_transform(
        &handler,
        request(vec![ck("m1", 1, "cancelled before the unit")]),
        &runner,
        &pool,
    ))
    .await;
    runner.join_all().await;
    assert_eq!(error_code(outcome), "cancelled");
    assert!(store.load("ses").unwrap().row_version.is_none());
    assert!(store.load_pass_trace("ses").unwrap().is_none());
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert_pool_released(&pool);
}

#[tokio::test(flavor = "current_thread")]
async fn cancelled_unit_keeps_the_prior_ready_snapshot() {
    let (handler, _store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let runner = JoinedUnitRunner::default();
    let pool = TestPool::unbounded();
    let input = request(vec![ck("m1", 1, "first full pass")]);
    let first = watchdog(metered_transform(&handler, input.clone(), &runner, &pool)).await;
    assert_eq!(tool_body(first)["committed"], true);
    assert!(matches!(
        handler.transform_snapshots.lock().unwrap().get("ses"),
        TransformSnapshotLookup::Ready(_)
    ));

    runner.worker.cancel.cancel();
    let cancelled = watchdog(metered_transform(&handler, input, &runner, &pool)).await;
    runner.join_all().await;
    assert_eq!(error_code(cancelled), "cancelled");
    assert!(matches!(
        handler.transform_snapshots.lock().unwrap().get("ses"),
        TransformSnapshotLookup::Ready(_)
    ));
}

#[tokio::test(flavor = "current_thread")]
async fn emergency_cancellation_between_units_preserves_commit_and_releases_scratch() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = big_messages();
    let first = watchdog(call_transform(&handler, messages.clone())).await;
    assert_eq!(first["history_summarizer"]["fired"], true);
    wait_for_count(&producer.starts, 1).await;
    wait_for_count(&producer.await_outputs, 1).await;
    let seed_version = store.load("ses").unwrap().row_version.unwrap();

    let runner = JoinedUnitRunner::default();
    let pool = TestPool::with_capacity(4 * 1024 * 1024);
    let mut emergency = Box::pin(metered_transform(
        &handler,
        request_with_usage(messages.clone(), 48_000, 50_000),
        &runner,
        &pool,
    ));
    poll_fn(|cx| {
        assert!(emergency.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    wait_for_count(&runner.completed, 1).await;
    poll_fn(|cx| {
        assert!(
            emergency.as_mut().poll(cx).is_pending(),
            "the completed first unit must wait for the live history_summarizer"
        );
        Poll::Ready(())
    })
    .await;
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 1);
    assert_eq!(runner.completed.load(Ordering::SeqCst), 1);
    assert!(runner.joins.is_empty());
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert!(pool.try_reserve(pool.capacity()).is_none());
    let committed = store.load("ses").unwrap();
    assert!(committed.row_version.unwrap() > seed_version);
    assert!(
        handler
            .live_history_summarizer_sessions
            .lock()
            .unwrap()
            .contains_key("ses")
    );
    // A same-session pass parks in the lane while the emergency pass is between units.
    let waiter_runner = JoinedUnitRunner::default();
    let mut waiter = Box::pin(handler.handle_transform_with_runner(
        test_route(7),
        request(messages.clone()),
        &waiter_runner,
    ));
    park(&mut waiter).await;

    // The emergency pass's final settle unit blocks at a gate while both passes are polled.
    let (mut gate, hook) = BlockingGate::new();
    runner.before_unit.lock().unwrap().push_back(hook);
    runner.worker.cancel.cancel();
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    let (lanes, waiter_submitted) = (&handler.transform_session_lanes, &waiter_runner.submitted);
    let emergency = async {
        let outcome = emergency.await;
        (outcome, producer.starts.load(Ordering::SeqCst))
    };
    let ((outcome, starts), waited, ()) = watchdog(async {
        tokio::join!(emergency, waiter, async move {
            gate.wait_entered().await;
            tokio::task::yield_now().await;
            assert!(matches!(lanes.0.lock().unwrap().get("ses"), Some(Some(_))));
            assert_eq!(waiter_submitted.load(Ordering::SeqCst), 0);
            drop(gate);
        })
    })
    .await;
    runner.join_all().await;
    assert_eq!(starts, 1);
    let waited = tool_body(waited);
    waiter_runner.join_all().await;
    assert_eq!(waited["committed"], true);
    handler.tasks.close();
    watchdog(handler.tasks.wait()).await;
    assert_eq!(error_code(outcome), "cancelled");
    let persisted = store.load("ses").unwrap();
    assert!(persisted.row_version >= committed.row_version);
    assert!(persisted.meta.initialized);
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 2);
    assert_eq!(runner.completed.load(Ordering::SeqCst), 2);
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert_pool_released(&pool);
}

/// Delivers a synthetic join failure without running the failed submission's closure.
struct FailingRunner {
    joined: JoinedUnitRunner,
    fail_on: usize,
    failure: BlockingWorkFailed,
    submissions: AtomicUsize,
}

impl UnitRunner for FailingRunner {
    fn run_unit(
        &self,
        work: Box<dyn FnOnce() -> UnitOutcome + Send>,
    ) -> Pin<Box<dyn Future<Output = Result<UnitOutcome, BlockingWorkFailed>> + Send + 'static>>
    {
        if self.submissions.fetch_add(1, Ordering::SeqCst) + 1 == self.fail_on {
            drop(work);
            Box::pin(std::future::ready(Err(self.failure)))
        } else {
            self.joined.run_unit(work)
        }
    }

    fn cancel_signal(&self) -> CancelSignal {
        self.joined.cancel_signal()
    }
}

#[tokio::test(flavor = "current_thread")]
async fn synthetic_unit_failures_map_to_internal_error_and_release_resources() {
    for fail_on in 1..=2 {
        for failure in [
            BlockingWorkFailed::Panicked,
            BlockingWorkFailed::RuntimeStopped,
            BlockingWorkFailed::RouteClosing,
        ] {
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir, _project) =
                handler_with_store(Arc::clone(&producer), default_test_config());
            let runner = FailingRunner {
                joined: JoinedUnitRunner::default(),
                fail_on,
                failure,
                submissions: AtomicUsize::new(0),
            };
            let pool = TestPool::with_capacity(4 * 1024 * 1024);
            assert!(store.load("ses").unwrap().row_version.is_none());

            let outcome = watchdog(metered_transform(
                &handler,
                request_with_usage(big_messages(), 48_000, 50_000),
                &runner,
                &pool,
            ))
            .await;
            runner.joined.join_all().await;
            handler.tasks.close();
            watchdog(handler.tasks.wait()).await;

            let (code, _) = error_frame(outcome);
            assert_eq!(
                code, "internal_error",
                "{failure:?} at submission {fail_on} must not map to store_unavailable"
            );
            assert_eq!(runner.submissions.load(Ordering::SeqCst), fail_on);
            assert_eq!(runner.joined.submitted.load(Ordering::SeqCst), fail_on - 1);
            assert_eq!(runner.joined.completed.load(Ordering::SeqCst), fail_on - 1);
            assert!(runner.joined.joins.is_empty());
            assert_eq!(handler.transform_units.available_permits(), 4);
            assert_pool_released(&pool);

            let persisted = store.load("ses").unwrap();
            if fail_on == 1 {
                assert!(persisted.row_version.is_none());
                assert!(store.load_pass_trace("ses").unwrap().is_none());
                assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
            } else {
                assert!(persisted.row_version.is_some());
                assert!(persisted.meta.initialized);
                assert!(
                    persisted
                        .meta
                        .publication_floor_ordinal
                        .is_some_and(|floor| floor > 0)
                );
                assert_eq!(
                    persisted.meta.history_summarizer.state,
                    HistorySummarizerPhase::Idle
                );
                assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
                assert_eq!(producer.await_outputs.load(Ordering::SeqCst), 1);
            }
        }
    }
}

/// Binds `route` to `ses` and returns a same-session request whose text names the pass.
fn same_session_pass(handler: &Handler, project: &Path, route: u16, text: &str) -> Value {
    handler.bind_route(test_route(route), binding(project.to_str().unwrap(), "ses"));
    request(vec![ck("m1", 1, text)])
}

/// Polls `future` until it parks on something else than a job of the store: a pass that no live route proves asks one for
/// the session's lineage, ahead of its admission and in its lane.
pub(super) async fn park<F: Future + Unpin>(future: &mut F) {
    poll_fn(|cx| {
        assert!(Pin::new(&mut *future).poll(cx).is_pending());
        if crate::kernel_routes::STORE_JOBS.is_empty() {
            return Poll::Ready(());
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
}

fn durable_state(store: &MemoryStore) -> (Option<u64>, Value, Vec<StoredHistorySegment>) {
    let loaded = store.load("ses").unwrap();
    (
        loaded.row_version,
        serde_json::to_value(&loaded.meta).unwrap(),
        store.load_history_segments("ses").unwrap(),
    )
}

/// WP-P04 and WP-P18: with the active pass held at a barrier, a second same-session pass on
/// another route is admitted and waits, a third is refused `session_busy` without touching
/// state, and the waiter executes only after the active pass has committed.
#[tokio::test(flavor = "current_thread")]
async fn session_lane_holds_one_waiter_refuses_a_third_and_runs_in_arrival_order() {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    // A stored row and segment, so that the refused pass has something to change.
    store
        .commit("ses", None, &CoreState::empty(), &ModuleMeta::default())
        .unwrap();
    store
        .replace_history_segments("ses", &[stored_comp(1, 1, 1, "m1", "summary")])
        .unwrap();
    let handler = Arc::new(handler);
    let runner = Arc::new(JoinedUnitRunner::default());
    let (mut gate, hook) = BlockingGate::new();
    runner.before_unit.lock().unwrap().push_back(hook);
    let active = {
        let (handler, runner) = (Arc::clone(&handler), Arc::clone(&runner));
        let input = same_session_pass(&handler, &project, 31, "active pass");
        tokio::spawn(async move {
            handler
                .handle_transform_with_runner(test_route(31), input, &*runner)
                .await
        })
    };
    gate.wait_entered().await;

    // The waiter sends the message as the active pass did, with another count of tokens for its commit: a request
    // that shows another text under the stored segment takes the segment away, and that is no part of this order.
    let mut second_input = same_session_pass(&handler, &project, 32, "active pass");
    second_input["usage"]["current_total_input_tokens"] = json!(46_000);
    let mut waiting =
        Box::pin(handler.handle_transform_with_runner(test_route(32), second_input, &*runner));
    park(&mut waiting).await;
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 1);
    assert_eq!(handler.transform_units.available_permits(), 3);

    let before = durable_state(&store);
    let third_input = same_session_pass(&handler, &project, 33, "third pass");
    let third = tool_body(
        watchdog(handler.handle_transform_with_runner(test_route(33), third_input, &*runner)).await,
    );
    assert_eq!(third["status"], "session_busy");
    assert_eq!(third["committed"], false);
    assert!(third.get("operations").is_none());
    assert_eq!(durable_state(&store), before);
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 1);

    // The active pass's commit hook runs on its unit thread, before its lane place drops.
    let submitted_at_first_commit = Arc::new(AtomicUsize::new(usize::MAX));
    {
        let (runner, seen) = (Arc::clone(&runner), Arc::clone(&submitted_at_first_commit));
        *handler.after_transform_commit.lock().unwrap() = Some(Box::new(move || {
            seen.store(runner.submitted.load(Ordering::SeqCst), Ordering::SeqCst);
        }));
    }
    drop(gate);
    let first = tool_body(watchdog(active).await.unwrap());
    let second = tool_body(watchdog(waiting).await);
    runner.join_all().await;
    assert_eq!(submitted_at_first_commit.load(Ordering::SeqCst), 1);
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 2);
    assert_eq!(first["committed"], true);
    assert_eq!(second["committed"], true);
    let (first_version, second_version) = (
        first["row_version"].as_u64().unwrap(),
        second["row_version"].as_u64().unwrap(),
    );
    assert!(
        first_version < second_version,
        "the waiter commits after the active pass"
    );
    assert_eq!(store.load("ses").unwrap().row_version, Some(second_version));
    assert!(handler.transform_session_lanes.0.lock().unwrap().is_empty());
}

/// WP-P04 under cancellation: a cancelled pass whose unit is still blocked keeps its lane
/// place until that unit abandons; the waiter holds no unit permit or store lock, and an
/// abandoned wait gives its place back.
#[tokio::test(flavor = "current_thread")]
async fn cancelled_pass_keeps_its_lane_place_until_its_blocked_unit_finishes() {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let handler = Arc::new(handler);
    let cancelled_runner = Arc::new(JoinedUnitRunner::default());
    let (mut gate, hook) = BlockingGate::new();
    cancelled_runner.before_unit.lock().unwrap().push_back(hook);
    let cancelled = {
        let (handler, runner) = (Arc::clone(&handler), Arc::clone(&cancelled_runner));
        let input = same_session_pass(&handler, &project, 31, "cancelled pass");
        tokio::spawn(async move {
            handler
                .handle_transform_with_runner(test_route(31), input, &*runner)
                .await
        })
    };
    gate.wait_entered().await;
    cancelled.abort();
    assert!(watchdog(cancelled).await.unwrap_err().is_cancelled());
    cancelled_runner.worker.cancel.cancel();

    let runner = JoinedUnitRunner::default();
    // A waiter that gives up (its request deadline) leaves the lane as it found it.
    let abandoned_input = same_session_pass(&handler, &project, 32, "abandoned wait");
    let mut abandoned =
        Box::pin(handler.handle_transform_with_runner(test_route(32), abandoned_input, &runner));
    park(&mut abandoned).await;
    drop(abandoned);

    let next_input = same_session_pass(&handler, &project, 33, "next pass");
    let mut next =
        Box::pin(handler.handle_transform_with_runner(test_route(33), next_input.clone(), &runner));
    park(&mut next).await;
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 0);
    assert_eq!(handler.transform_units.available_permits(), 3);
    // The waiter holds no store lock: the store answers while it waits.
    assert!(store.load("ses").unwrap().row_version.is_none());
    let busy = tool_body(
        watchdog(handler.handle_transform_with_runner(test_route(33), next_input, &runner)).await,
    );
    assert_eq!(busy["status"], "session_busy");

    drop(gate);
    cancelled_runner.join_all().await;
    assert!(store.load("ses").unwrap().row_version.is_none());
    let next = tool_body(watchdog(next).await);
    runner.join_all().await;
    assert_eq!(next["committed"], true);
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 1);
    assert_eq!(handler.transform_units.available_permits(), 4);
    assert!(handler.transform_session_lanes.0.lock().unwrap().is_empty());
}

/// WP-P04 on the multi-thread runtime: passes activate in the order they joined, and a waiter
/// that gives up at any point, even as the lane is handed to it, never wedges the lane.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn session_lane_activates_in_join_order_under_contention() {
    let lanes = Arc::new(SessionLanes::default());
    let joins = Arc::new(Mutex::new(Vec::new()));
    let activations = Arc::new(Mutex::new(Vec::new()));
    let tasks: Vec<_> = (0..400usize)
        .map(|task| {
            let (lanes, joins, activations) = (
                Arc::clone(&lanes),
                Arc::clone(&joins),
                Arc::clone(&activations),
            );
            tokio::spawn(async move {
                let pass = loop {
                    let mut joins = joins.lock().unwrap();
                    if let Some(pass) = lanes.join("ses") {
                        joins.push(task);
                        break pass;
                    }
                    drop(joins);
                    tokio::task::yield_now().await;
                };
                if task % 7 == 0 {
                    // Gives up after at most a few polls, racing the hand-off.
                    let _ = tokio::time::timeout(
                        Duration::from_micros(task as u64 % 50),
                        pass.activate(),
                    )
                    .await;
                    return None;
                }
                let pass = pass.activate().await;
                activations.lock().unwrap().push(task);
                tokio::task::yield_now().await;
                drop(pass);
                Some(task)
            })
        })
        .collect();
    let mut completed = std::collections::HashSet::new();
    for task in tasks {
        completed.extend(watchdog(task).await.unwrap());
    }
    let expected: Vec<usize> = joins
        .lock()
        .unwrap()
        .iter()
        .copied()
        .filter(|task| completed.contains(task))
        .collect();
    assert_eq!(expected.len(), completed.len());
    assert_eq!(*activations.lock().unwrap(), expected);
    assert!(lanes.0.lock().unwrap().is_empty());
}

/// Polls `future` once.
async fn poll_once<F: Future + Unpin>(future: &mut F) -> Poll<F::Output> {
    poll_fn(|cx| Poll::Ready(Pin::new(&mut *future).poll(cx))).await
}

/// A waiter dropped unpolled after its hand-off leaves no lane behind.
#[tokio::test(flavor = "current_thread")]
async fn session_lane_waiter_dropped_after_hand_off_releases_the_lane() {
    let lanes = Arc::new(SessionLanes::default());
    let (a, b) = (lanes.join("ses").unwrap(), lanes.join("ses").unwrap());
    drop(a);
    drop(b);
    assert!(lanes.0.lock().unwrap().is_empty());
    let mut next = Box::pin(lanes.join("ses").unwrap().activate());
    assert!(poll_once(&mut next).await.is_ready());
}

/// A handed-off waiter dropped unpolled hands the lane on to the next waiter.
#[tokio::test(flavor = "current_thread")]
async fn session_lane_handed_off_waiter_dropped_unpolled_wakes_the_next() {
    let lanes = Arc::new(SessionLanes::default());
    let (a, b) = (lanes.join("ses").unwrap(), lanes.join("ses").unwrap());
    drop(a);
    let mut c = Box::pin(lanes.join("ses").unwrap().activate());
    park(&mut c).await;
    drop(b);
    assert!(poll_once(&mut c).await.is_ready());
}

/// A waiter that leaves before its hand-off frees the waiting slot for a new pass.
#[tokio::test(flavor = "current_thread")]
async fn session_lane_waiter_leaving_before_hand_off_frees_the_slot() {
    let lanes = Arc::new(SessionLanes::default());
    let (a, b) = (lanes.join("ses").unwrap(), lanes.join("ses").unwrap());
    drop(b);
    assert!(matches!(lanes.0.lock().unwrap().get("ses"), Some(None)));
    let mut d = Box::pin(lanes.join("ses").unwrap().activate());
    assert!(lanes.join("ses").is_none());
    park(&mut d).await;
    drop(a);
    assert!(poll_once(&mut d).await.is_ready());
}

/// Page `index` of a series of two that carries the messages of `full`.
fn page_of_two(full: &Value, id: &str, index: usize) -> Value {
    let mut page = if index == 1 {
        full.clone()
    } else {
        json!({"method": "transform", "session_id": "ses", "messages": full["messages"]})
    };
    page["transform_page_id"] = json!(id);
    page["transform_generation"] = json!(0);
    page["transform_page_index"] = json!(index);
    page["transform_page_total"] = json!(2);
    page["transform_page_complete"] = json!(index == 1);
    page["transform_page_digest"] = json!(transform_page_content_digest(&page));
    page
}

/// A pass stopped between two pages sends no further page, and the session's next pass can be small
/// enough for a request of its own.
#[tokio::test(flavor = "current_thread")]
async fn an_unpaged_pass_ends_the_page_series_of_a_stopped_pass() {
    let (handler, _store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let runner = JoinedUnitRunner::default();
    let full = same_session_pass(&handler, &project, 31, "a prompt");
    let first = page_of_two(&full, "stopped", 0);
    let staged =
        watchdog(handler.handle_transform_with_runner(test_route(31), first, &runner)).await;
    assert_eq!(tool_body(staged)["staged"], true);
    assert!(handler.transform_page_in_progress("ses"));

    let next =
        watchdog(handler.handle_transform_with_runner(test_route(31), full.clone(), &runner)).await;
    assert_eq!(tool_body(next)["committed"], true);
    {
        let pages = handler.transform_pages.lock().unwrap();
        assert_eq!(pages.total_staged_bytes, 0);
        assert_eq!(pages.pending_transform_count, 0);
    }

    let last = page_of_two(&full, "stopped", 1);
    let late = watchdog(handler.handle_transform_with_runner(test_route(31), last, &runner)).await;
    runner.join_all().await;
    assert_eq!(
        error_code(late),
        "authority_transform_page_attempt_mismatch"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_unpaged_pass_respects_a_live_sibling_collection() {
    let (handler, _store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let runner = JoinedUnitRunner::default();
    let a = same_session_pass(&handler, &project, 31, "the first message");
    let b = same_session_pass(&handler, &project, 32, "another terminal's message");
    let call = |route, input| {
        watchdog(handler.handle_transform_with_runner(test_route(route), input, &runner))
    };
    let charges = || {
        let pages = handler.transform_pages.lock().unwrap();
        (pages.total_staged_bytes, pages.pending_transform_count)
    };
    let start = Instant::now();
    *handler.collector_now.lock().unwrap() = Some(start);
    assert_eq!(
        tool_body(call(31, page_of_two(&a, "live", 0)).await)["staged"],
        true
    );
    let staged = charges();
    assert_eq!(staged.1, 1);
    assert_eq!(
        error_code(call(32, b.clone()).await),
        "authority_transform_page_in_progress"
    );
    assert_eq!(charges(), staged);

    let active = handler.transform_session_lanes.join("ses").unwrap();
    let waiting = handler.transform_session_lanes.join("ses").unwrap();
    assert_eq!(
        tool_body(call(31, a.clone()).await)["status"],
        "session_busy"
    );
    assert_eq!(charges(), staged);
    drop(waiting);
    drop(active);

    let tail = request(vec![ck("m2", 2, "the second message")]);
    assert_eq!(
        tool_body(call(31, page_of_two(&tail, "live", 1)).await)["committed"],
        true
    );
    assert_eq!(charges(), (0, 0));

    assert_eq!(
        tool_body(call(31, page_of_two(&a, "expired", 0)).await)["staged"],
        true
    );
    *handler.collector_now.lock().unwrap() = Some(start + TRANSFORM_PAGE_COLLECTOR_TTL);
    assert_eq!(tool_body(call(32, b).await)["committed"], true);
    assert_eq!(charges(), (0, 0));
    assert!(
        handler
            .transform_pages
            .lock()
            .unwrap()
            .completed("ses", "live")
            .is_some()
    );

    assert_eq!(
        tool_body(call(31, page_of_two(&a, "orphaned", 0)).await)["staged"],
        true
    );
    handler.unbind_route(test_route(31));
    assert_eq!(charges().1, 1);
    let next = request(vec![ck("m1", 1, "another terminal's next message")]);
    assert_eq!(tool_body(call(32, next).await)["committed"], true);
    assert_eq!(charges(), (0, 0));
    runner.join_all().await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_late_page_leaves_the_replacement_collection_untouched() {
    let (handler, _store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let runner = JoinedUnitRunner::default();
    let a = same_session_pass(&handler, &project, 31, "the older series");
    let b = same_session_pass(&handler, &project, 32, "the replacement series");
    let call = |route, input| {
        watchdog(handler.handle_transform_with_runner(test_route(route), input, &runner))
    };
    let start = Instant::now();
    *handler.collector_now.lock().unwrap() = Some(start);
    assert_eq!(
        tool_body(call(31, page_of_two(&a, "older", 0)).await)["staged"],
        true
    );
    let first = page_of_two(&b, "newer", 0);
    // A page-zero replacement still displaces the old series and can open on retry.
    assert_eq!(
        error_code(call(32, first.clone()).await),
        "authority_transform_page_attempt_mismatch"
    );
    assert_eq!(tool_body(call(32, first).await)["staged"], true);
    let staged = || {
        let pages = handler.transform_pages.lock().unwrap();
        let TransformPagePhase::Collecting(pending) = &pages.sessions["ses"].phase else {
            panic!("the replacement is still collecting");
        };
        (
            pages.total_staged_bytes,
            pages.pending_transform_count,
            pending.next_index,
            pending.last_activity,
            pending.digests.clone(),
        )
    };
    let before = staged();
    assert_eq!(before.1, 1);
    *handler.collector_now.lock().unwrap() = Some(start + Duration::from_secs(1));
    let tail = request(vec![ck("m2", 2, "the next message")]);
    let late = page_of_two(&tail, "older", 1);
    assert_eq!(
        error_code(call(31, late.clone()).await),
        "authority_transform_page_attempt_mismatch"
    );
    assert_eq!(staged(), before);
    let mut invalid = late;
    invalid["transform_page_digest"] = json!("invalid digest");
    assert_eq!(
        error_code(call(31, invalid.clone()).await),
        "authority_transform_page_digest_mismatch"
    );
    assert_eq!(staged(), before);

    let (mut gate, hook) = BlockingGate::new();
    runner.before_unit.lock().unwrap().push_back(hook);
    let last = page_of_two(&tail, "newer", 1);
    let mut applying = Box::pin(call(32, last.clone()));
    park(&mut applying).await;
    gate.wait_entered().await;
    assert_eq!(
        error_code(call(31, invalid.clone()).await),
        "authority_transform_page_digest_mismatch"
    );
    drop(gate);
    let applied = tool_body(applying.await);
    assert_eq!(applied["committed"], true);
    assert!(
        handler
            .transform_pages
            .lock()
            .unwrap()
            .completed("ses", "newer")
            .is_some(),
        "a rejected page during apply must not disable reply retention"
    );
    assert_eq!(
        error_code(call(31, invalid).await),
        "authority_transform_page_digest_mismatch"
    );
    assert_eq!(tool_body(call(32, last).await), applied);
    runner.join_all().await;
    let pages = handler.transform_pages.lock().unwrap();
    assert_eq!(pages.total_staged_bytes, 0);
    assert_eq!(pages.pending_transform_count, 0);
}

/// An unpaged pass that waits in the lane while the session's page stream starts staging is
/// refused when it activates.
#[tokio::test(flavor = "current_thread")]
async fn waiting_unpaged_pass_is_refused_when_a_page_stream_started_meanwhile() {
    let (handler, _store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let handler = Arc::new(handler);
    let runner = Arc::new(JoinedUnitRunner::default());
    let (mut gate, hook) = BlockingGate::new();
    runner.before_unit.lock().unwrap().push_back(hook);
    let active = {
        let (handler, runner) = (Arc::clone(&handler), Arc::clone(&runner));
        let input = same_session_pass(&handler, &project, 31, "active pass");
        tokio::spawn(async move {
            handler
                .handle_transform_with_runner(test_route(31), input, &*runner)
                .await
        })
    };
    gate.wait_entered().await;
    let unpaged = same_session_pass(&handler, &project, 32, "waiting pass");
    let mut waiting =
        Box::pin(handler.handle_transform_with_runner(test_route(32), unpaged, &*runner));
    park(&mut waiting).await;

    // Even a collection from the waiter's own route is newer than its admission.
    let full = request(vec![ck("m1", 1, "first page")]);
    let page = page_of_two(&full, "later-page", 0);
    let staged =
        watchdog(handler.handle_transform_with_runner(test_route(32), page, &*runner)).await;
    assert_eq!(tool_body(staged)["staged"], true);
    assert!(handler.transform_page_in_progress("ses"));

    drop(gate);
    assert_eq!(
        tool_body(watchdog(active).await.unwrap())["committed"],
        true
    );
    let refused = watchdog(waiting).await;
    runner.join_all().await;
    assert_eq!(error_code(refused), "authority_transform_page_in_progress");
    assert_eq!(runner.submitted.load(Ordering::SeqCst), 1);
    assert!(handler.transform_session_lanes.0.lock().unwrap().is_empty());
}

/// The notes in a retained answer are of the notes project of the route that it was made for. No other route gets it: not
/// one at another root, not one at another spelling of that root, which is another notes project, and not one at the same.
#[tokio::test(flavor = "current_thread")]
async fn a_retained_answer_replays_to_no_route_of_another_root() {
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let runner = JoinedUnitRunner::default();
    let call = |route: u16, page: Value| {
        watchdog(handler.handle_transform_with_runner(test_route(route), page, &runner))
    };
    crate::transform::deferred_notes::ready_note(&store, project.to_str().unwrap(), "alpha note");
    let other = dir.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let spelled = dir.path().join("spelled");
    std::os::unix::fs::symlink(&project, &spelled).unwrap();
    let full = same_session_pass(&handler, &project, 31, "a prompt");
    same_session_pass(&handler, &project, 32, "a prompt");
    same_session_pass(&handler, &other, 33, "a prompt");
    same_session_pass(&handler, &spelled, 34, "a prompt");

    let staged = tool_body(call(31, page_of_two(&full, "series", 0)).await);
    assert_eq!(staged["staged"], true);
    let tail = request(vec![ck("m2", 2, "another prompt")]);
    let last = page_of_two(&tail, "series", 1);
    let applied = tool_body(call(31, last.clone()).await);
    assert!(applied.to_string().contains("alpha note"), "{applied}");
    for route in [32, 33, 34] {
        assert_eq!(
            error_code(call(route, last.clone()).await),
            "authority_transform_page_attempt_mismatch",
            "route {route}"
        );
    }
    assert_eq!(tool_body(call(31, last).await), applied);
    runner.join_all().await;
}

/// A pass that is refused at a root without the session's lineage takes no capture checkpoint, whole or as a series: the answer that its window holds stands in no queue. The control: the same window at the session's own root is queued.
#[tokio::test(flavor = "current_thread")]
async fn a_refused_pass_queues_none_of_its_answers() {
    let (handler, store, _dir, roots) = session_routed_at_a_second_root().await;
    for (route, root) in [(7, &roots[0]), (8, &roots[1])] {
        handler.bind_route(test_route(route), capture_binding(root, "pi"));
    }
    let runner = JoinedUnitRunner::default();
    let call = |route: u16, input: Value| {
        watchdog(handler.handle_transform_with_runner(test_route(route), input, &runner))
    };
    let answer = json!({
        "role": "assistant",
        "content": [{ "type": "text", "text": "The port is 4321." }],
        "timestamp": 1_001,
    });
    let rows = [json!({ "type": "message", "id": "x1", "parentId": null, "message": answer })];
    let window = || {
        let mut window = source_capture_tests::pi_request(&rows, "base-1");
        window.as_object_mut().unwrap().remove("messages");
        window
    };
    let mut pages = [0, 1].map(|index| page_of_two(&window(), "theirs", index));
    for (page, shown) in pages.iter_mut().zip([&rows[..], &[]]) {
        page.as_object_mut().unwrap().remove("messages");
        page["native_messages"] = json!(shown);
        page["transform_page_digest"] = json!(transform_page_content_digest(page));
    }
    let queued = || {
        let jobs = "SELECT count(*) FROM memory_capture_jobs";
        let count =
            store.with_conn_for_test(|conn| conn.query_row(jobs, [], |row| row.get::<_, i64>(0)));
        count.unwrap()
    };
    let settled = async || {
        passes_settled(&handler).await;
        queued()
    };
    assert_eq!(error_code(call(8, window()).await), "session_unresolved");
    let [first, last] = pages;
    assert_eq!(tool_body(call(8, first).await)["staged"], true);
    assert_eq!(error_code(call(8, last).await), "session_unresolved");
    assert_eq!(settled().await, 0);
    assert_eq!(tool_body(call(7, window()).await)["status"], "ok");
    assert_eq!(settled().await, 1);
    runner.join_all().await;
}

/// The rule stands ahead of the admission: with no permit left a pass of another conversation at the second root is refused as with one, and the own root's pass, which the rule lets by, finds the queue full.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_at_a_second_root_is_refused_while_the_admission_is_full() {
    let (handler, _store, _dir, _roots) = session_routed_at_a_second_root().await;
    let runner = JoinedUnitRunner::default();
    let permits = u32::try_from(TRANSFORM_ADMISSION_PERMITS).unwrap();
    let admission = Arc::clone(&handler.transform_admission);
    let _all = admission.try_acquire_many_owned(permits).unwrap();
    for (route, code) in [(8, "session_unresolved"), (7, "queue_full")] {
        let pass = request(vec![ck("x1", 1, "another conversation")]);
        let pass = handler.handle_transform_with_runner(test_route(route), pass, &runner);
        assert_eq!(error_code(watchdog(pass).await), code, "route {route}");
    }
}

/// On a root without the session's lineage, what a request or its route lacks is answered ahead of the refusal, and the refusal ahead of a series that the session's own root collects. A series is decided on its assembled request: refused, it leaves no staged page and changes nothing that `held` reads, and one whose first page alone shows a stored message is let in.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_at_a_second_root_is_refused_in_its_place_and_as_a_whole_series() {
    let (handler, store, _dir, roots) = session_routed_at_a_second_root().await;
    let runner = JoinedUnitRunner::default();
    let call = |route: u16, input: Value| {
        watchdog(handler.handle_transform_with_runner(test_route(route), input, &runner))
    };
    let staged = || {
        let pages = handler.transform_pages.lock().unwrap();
        (pages.total_staged_bytes, pages.pending_transform_count)
    };
    let refusal = |outcome| {
        let (code, message) = error_frame(outcome);
        assert_eq!(format!("{code}: {message}"), ANOTHER_ROOTS_SESSION);
    };
    let theirs = request(vec![ck("x1", 1, "another conversation")]);
    let mut mismatched = theirs.clone();
    mismatched["session_id"] = json!("other-ses");
    let mut broken = theirs.clone();
    broken["messages"] = json!("no list");
    for (route, input, code) in [
        (10, theirs.clone(), "route_unbound"),
        (8, mismatched, "session_mismatch"),
        (8, broken, "bad_request"),
    ] {
        assert_eq!(error_code(call(route, input).await), code);
    }

    passes_settled(&handler).await;
    let before = held(&handler, &store);
    let last = page_of_two(&request(vec![ck("x2", 2, "its answer")]), "theirs", 1);
    let first = call(8, page_of_two(&theirs, "theirs", 0)).await;
    assert_eq!(tool_body(first)["staged"], true);
    assert_ne!(staged(), (0, 0));
    refusal(call(8, last).await);
    assert_eq!(staged(), (0, 0));

    let own = request(vec![ck("m1", 1, "a")]);
    let first = call(7, page_of_two(&own, "own", 0)).await;
    assert_eq!(tool_body(first)["staged"], true);
    let collected = staged();
    refusal(call(8, theirs.clone()).await);
    bind_ses(&handler, 9, &roots[0]);
    let sibling = error_code(call(9, theirs).await);
    assert_eq!(sibling, "authority_transform_page_in_progress");
    assert_eq!(staged(), collected);
    passes_settled(&handler).await;
    assert_eq!(held(&handler, &store), before);
    assert_eq!(tool_body(call(7, own.clone()).await)["status"], "ok");
    assert_eq!(staged(), (0, 0));

    let first = call(8, page_of_two(&own, "joins", 0)).await;
    assert_eq!(tool_body(first)["staged"], true);
    let last = page_of_two(&request(vec![ck("x2", 2, "its answer")]), "joins", 1);
    assert_eq!(tool_body(call(8, last).await)["committed"], true);
    runner.join_all().await;
}
