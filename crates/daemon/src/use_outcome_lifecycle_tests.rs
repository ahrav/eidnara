use super::source_capture_tests::delete_session;
use super::use_outcome_writer_tests::{
    bound, seed_memories, served, transform_with_usage_leaving_serves_pending,
};
use super::*;
use crate::use_outcome_writer::LifecycleWrite;

fn lifecycle_counts(handler: &Handler) -> Vec<(&'static str, u64)> {
    LifecycleWrite::ALL
        .iter()
        .map(|write| (write.name(), handler.use_outcome_lifecycle.get(*write)))
        .filter(|(_, count)| *count > 0)
        .collect()
}

fn lifecycle(records: &[kernel::UseOutcomeRecord]) -> Vec<(Option<i64>, Option<i64>)> {
    records
        .iter()
        .map(|record| (record.serve.deleted_at, record.serve.last_transform_at))
        .collect()
}

/// A handler with one recorded serve of `mem-a` for session `ses`, from one HARD fold; the fold's committed pass also touched the record.
pub(super) async fn served_handler() -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    let first = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(first["action"], "HARD", "{first}");
    assert_eq!(served(&handler, &project).len(), 1);
    (handler, store, dir, project)
}

/// `session.delete` marks the session's records deleted in its Kernel step, before the memory-store delete: a stop between the stores leaves the records marked and the memory rows in place, and the retry answers `ok`, deletes the rows, keeps the first timestamp, and commits nothing new. The served set reads the same records and decision rows after `ok`.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_marks_the_records_before_the_memory_rows_go_and_a_retry_keeps_the_first_time() {
    let (handler, store, _dir, project) = served_handler().await;
    let before = served(&handler, &project);
    handler
        .source_capture
        .stop_after_retirement
        .store(true, std::sync::atomic::Ordering::Release);
    let stopped = delete_session(&handler, "ses").await;
    assert_eq!(stopped["error"], "injected_stop", "{stopped}");
    let marked = served(&handler, &project);
    let deleted_at = marked[0]
        .serve
        .deleted_at
        .expect("the Kernel step committed");
    assert!(
        store.load("ses").unwrap().row_version.is_some(),
        "the memory rows are intact"
    );
    let kernel = handler.kernel.kernel_store().unwrap();
    let tip = kernel.tip().unwrap();

    let retried = delete_session(&handler, "ses").await;
    assert_eq!(retried["ok"], true, "{retried}");
    assert!(retried["deleted_rows"].as_u64().unwrap() > 0);
    assert_eq!(kernel.tip().unwrap(), tip, "the retry finds no live record");
    let after = served(&handler, &project);
    assert_eq!(after[0].serve.deleted_at, Some(deleted_at));
    assert_eq!(after.len(), before.len());
    assert_eq!(
        after[0].serve.use_outcome_id,
        before[0].serve.use_outcome_id
    );
    assert_eq!(after[0].decision_object_ids, before[0].decision_object_ids);
    assert_eq!(
        after[0].serve.last_transform_at, before[0].serve.last_transform_at,
        "the delete leaves the Kernel timestamp as it was"
    );
    assert_eq!(
        lifecycle_counts(&handler),
        [
            ("deleted_marked", 1),
            ("delete_nothing_live", 1),
            ("transform_touched", 1)
        ]
    );
}

/// A session with no record deletes with no Kernel commit for its records. A Kernel that is not Ready answers `kernel_unavailable`, counted, with the memory rows intact and `deleted_at` null; once the Kernel is Ready, one repeat answers `ok` and marks the records.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_with_nothing_live_commits_nothing_and_an_unready_kernel_converges_on_retry() {
    let producer = Arc::new(ProducerState::default());
    let (empty, _store, _dir, _project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let _ = call_transform(&empty, vec![ck("m1", 1, "hello")]).await;
    let tip = empty.kernel.kernel_store().unwrap().tip().unwrap();
    let deleted = delete_session(&empty, "ses").await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(empty.kernel.kernel_store().unwrap().tip().unwrap(), tip);
    assert_eq!(lifecycle_counts(&empty), [("delete_nothing_live", 1)]);

    let (handler, store, dir, project) = served_handler().await;
    let before = served(&handler, &project);
    handler
        .kernel
        .mark_unavailable(kernel_routes::UnavailableKind::Store);
    let refused = delete_session(&handler, "ses").await;
    assert_eq!(refused["error"], "kernel_unavailable", "{refused}");
    assert!(store.load("ses").unwrap().row_version.is_some());
    handler
        .kernel
        .open(
            dir.path().join("kernel"),
            StoreOpenPolicy::default(),
            handler.cancel.clone(),
        )
        .await;
    assert_eq!(handler.kernel.state(), kernel_routes::KernelState::Ready);
    assert_eq!(served(&handler, &project)[0].serve.deleted_at, None);
    let retried = delete_session(&handler, "ses").await;
    assert_eq!(retried["ok"], true, "{retried}");
    let after = served(&handler, &project);
    assert!(after[0].serve.deleted_at.is_some());
    assert_eq!(
        after[0].serve.use_outcome_id,
        before[0].serve.use_outcome_id
    );
    assert_eq!(after[0].decision_object_ids, before[0].decision_object_ids);
    assert_eq!(
        after[0].serve.last_transform_at, before[0].serve.last_transform_at,
        "the delete leaves the Kernel timestamp as it was"
    );
    assert_eq!(
        lifecycle_counts(&handler),
        [
            ("deleted_marked", 1),
            ("delete_kernel_unavailable", 1),
            ("transform_touched", 1)
        ]
    );
}

/// A delete step whose commit ran but whose answer was an I/O error leaves the memory rows in place, a waiting message among them, and the records marked: the step answers `kernel_unavailable`, counted, and the repeat answers `ok` with nothing live and the first timestamp kept. The fault seam replaces the step's answer after the commit, so it models an unknown commit outcome; a Kernel conflict rolls its transaction back before answering, so the `Conflict` arm below checks only the step's classification, `source_retirement_failed` with no lifecycle count.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_step_with_an_unknown_outcome_converges_on_retry() {
    let (handler, store, _dir, project) = served_handler().await;
    let key = capture_key(&project);
    let message = memory_store::memory_capture::CaptureSource {
        project: &key,
        harness: "pi",
        session_id: "ses",
        message_id: "waits",
        role: "user",
        text: "Keep each commit small.",
    };
    store.enqueue_memory_capture(message, now_ms()).unwrap();
    let waiting = || store.memory_capture_status(&key).unwrap().pending;
    assert_eq!(waiting(), 1);
    // Where that message cannot be noted, the mark is not made.
    let fault = "CREATE TRIGGER kept BEFORE INSERT ON memory_capture_jobs BEGIN SELECT RAISE(ABORT,'kept'); END";
    store.execute_tag_sql_for_test(fault).unwrap();
    let refused = delete_session(&handler, "ses").await;
    assert_eq!(refused["error"], "store_write_failed", "{refused}");
    let deleted_at = served(&handler, &project)[0].serve.deleted_at;
    assert_eq!((waiting(), deleted_at), (1, None));
    store.execute_tag_sql_for_test("DROP TRIGGER kept").unwrap();
    *handler.use_outcome_delete_fault.lock().unwrap() = Some(kernel::KernelError::Io);
    let failed = delete_session(&handler, "ses").await;
    assert_eq!(failed["error"], "kernel_unavailable", "{failed}");
    assert!(store.load("ses").unwrap().row_version.is_some());
    store.restart_memory_capture_for_test();
    assert_eq!(
        waiting(),
        1,
        "the message waits on where the mark's answer is an error"
    );
    let deleted_at = served(&handler, &project)[0].serve.deleted_at;
    assert!(deleted_at.is_some(), "the commit ran");
    let tip = handler.kernel.kernel_store().unwrap().tip().unwrap();
    let retried = delete_session(&handler, "ses").await;
    assert_eq!(retried["ok"], true, "{retried}");
    assert_eq!(served(&handler, &project)[0].serve.deleted_at, deleted_at);
    assert_eq!(handler.kernel.kernel_store().unwrap().tip().unwrap(), tip);
    assert_eq!(
        lifecycle_counts(&handler),
        [
            ("delete_nothing_live", 1),
            ("delete_kernel_unavailable", 1),
            ("transform_touched", 1)
        ]
    );

    let (handler, store, _dir, _project) = served_handler().await;
    let before = lifecycle_counts(&handler);
    *handler.use_outcome_delete_fault.lock().unwrap() = Some(kernel::KernelError::Conflict);
    let conflicted = delete_session(&handler, "ses").await;
    assert_eq!(
        conflicted["error"], "source_retirement_failed",
        "{conflicted}"
    );
    assert!(store.load("ses").unwrap().row_version.is_some());
    assert_eq!(
        lifecycle_counts(&handler),
        before,
        "a conflict is counted under no lifecycle name"
    );
}

/// The route stays bound after `session.delete`, so the session can keep passing; a later delete marks the records its later folds wrote, because each delete commits under its own attempt key. A later fold over a composition the deleted record already holds replays that record.
#[tokio::test(flavor = "current_thread")]
async fn a_second_delete_marks_records_written_after_the_first() {
    let (handler, _store, _dir, project) = served_handler().await;
    let first = delete_session(&handler, "ses").await;
    assert_eq!(first["ok"], true, "{first}");
    let first_mark = served(&handler, &project)[0].serve.deleted_at;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a."), ("mem-b", "Rule b.")],
    );
    let continued = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(continued["action"], "HARD", "{continued}");
    let records = served(&handler, &project);
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].serve.deleted_at, None);

    let second = delete_session(&handler, "ses").await;
    assert_eq!(second["ok"], true, "{second}");
    let records = served(&handler, &project);
    assert_eq!(records[0].serve.deleted_at, first_mark);
    assert!(records[1].serve.deleted_at.is_some());
    assert_eq!(
        handler
            .use_outcome_lifecycle
            .get(LifecycleWrite::DeletedMarked),
        2
    );
}

/// Route teardown without `session.delete` writes nothing: `deleted_at` stays null and the memory rows stay.
#[tokio::test(flavor = "current_thread")]
async fn a_route_torn_down_after_a_hard_fold_leaves_its_records_live() {
    let (handler, store, _dir, project) = served_handler().await;
    let tip = handler.kernel.kernel_store().unwrap().tip().unwrap();
    handler.unbind_route(test_route(7));
    assert!(
        matches!(
            handler.resolve_binding(test_route(7), "ses"),
            Err(BindingError::Unbound)
        ),
        "the route was torn down"
    );
    assert_eq!(served(&handler, &project)[0].serve.deleted_at, None);
    assert!(store.load("ses").unwrap().row_version.is_some());
    assert_eq!(handler.kernel.kernel_store().unwrap().tip().unwrap(), tip);
    assert_eq!(lifecycle_counts(&handler), [("transform_touched", 1)]);
}

/// Across a committing pass, a non-committing pass, a pass whose clock reads before the stored value, and a pass with the Kernel unavailable, `last_transform_at` never moves backward and moves only on a committing pass; every pass answers `ok` and no update appends a commit.
#[tokio::test(flavor = "current_thread")]
async fn last_transform_at_moves_forward_only_on_committing_passes() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let binding = bound(&project);
    let read = || {
        lifecycle(
            &kernel
                .served_set(binding.kernel_project.digest(), &binding.harness, "ses")
                .unwrap()
                .unwrap(),
        )
    };
    // The HARD fold's settle ran after its record was written, so the fold's own pass touched it.
    let [(None, Some(first))] = read()[..] else {
        panic!("{:?}", read());
    };
    let tip = kernel.tip().unwrap();

    // A later clock makes a touch on this pass observable, so the assertion holds only when the pass skips it.
    tokio::time::sleep(Duration::from_millis(2)).await;
    let repeat = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(repeat["committed"], false, "{repeat}");
    assert_eq!(read(), [(None, Some(first))]);

    tokio::time::sleep(Duration::from_millis(2)).await;
    let later = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "more")]).await;
    assert_eq!(later["committed"], true, "{later}");
    let [(None, Some(second))] = read()[..] else {
        panic!("{:?}", read());
    };
    assert!(second > first);
    assert_eq!(kernel.tip().unwrap(), tip, "the update appends no commit");

    // A stored value ahead of this host's clock stands for a pass whose clock reads earlier.
    let ahead = second + 3_600_000;
    let budget = kernel::applicability::EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(5)),
        Arc::default(),
    );
    kernel
        .advance_use_outcome_last_transform(
            &budget,
            binding.kernel_project.digest(),
            &binding.harness,
            "ses",
            ahead,
        )
        .unwrap();
    let behind = call_transform(
        &handler,
        vec![
            ck("m1", 1, "hello"),
            ck("m2", 2, "more"),
            ck("m3", 3, "again"),
        ],
    )
    .await;
    assert_eq!(behind["committed"], true, "{behind}");
    assert_eq!(read(), [(None, Some(ahead))]);

    handler
        .kernel
        .mark_unavailable(kernel_routes::UnavailableKind::Store);
    let unavailable = call_transform(
        &handler,
        vec![
            ck("m1", 1, "hello"),
            ck("m2", 2, "more"),
            ck("m3", 3, "again"),
            ck("m4", 4, "once more"),
        ],
    )
    .await;
    assert_eq!(unavailable["status"], "ok", "{unavailable}");
    assert_eq!(unavailable["committed"], true, "{unavailable}");
    assert_eq!(read(), [(None, Some(ahead))]);
    assert_eq!(
        lifecycle_counts(&handler),
        [
            ("transform_touched", 2),
            ("transform_skipped_unavailable", 1)
        ]
    );
}

/// A committing pass that meets a held Kernel writer skips the update within the write budget and answers `ok`; the next committing pass catches up.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_held_writer_skips_the_update_and_the_next_committing_pass_catches_up() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let touched = served(&handler, &project)[0].serve.last_transform_at;
    let (entered, held) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let holder = {
        let kernel = Arc::clone(&kernel);
        std::thread::spawn(move || {
            kernel
                .commit(kernel_route_fixtures::intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    held.recv().unwrap();
    let skipped = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "more")]).await;
    release.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(skipped["status"], "ok", "{skipped}");
    assert_eq!(skipped["committed"], true, "{skipped}");
    assert_eq!(
        served(&handler, &project)[0].serve.last_transform_at,
        touched
    );

    let caught_up = call_transform(
        &handler,
        vec![
            ck("m1", 1, "hello"),
            ck("m2", 2, "more"),
            ck("m3", 3, "again"),
        ],
    )
    .await;
    assert_eq!(caught_up["committed"], true, "{caught_up}");
    assert!(served(&handler, &project)[0].serve.last_transform_at > touched);
    assert_eq!(
        lifecycle_counts(&handler),
        [("transform_touched", 2), ("transform_skipped_deadline", 1)]
    );
}

/// A committing pass whose record already carries a later time takes no writer: with the writer held by another commit, the staleness read answers `false`, the pass answers `ok` with no touch and no skip counted, and the record keeps its value.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_committing_pass_with_a_current_record_takes_no_writer() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let binding = bound(&project);
    let ahead = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap()
        + 3_600_000;
    kernel
        .advance_use_outcome_last_transform(
            &kernel::applicability::EvalBudget::new(
                Some(Instant::now() + Duration::from_secs(5)),
                Arc::default(),
            ),
            binding.kernel_project.digest(),
            &binding.harness,
            "ses",
            ahead,
        )
        .unwrap();
    let (entered, held) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let holder = {
        let kernel = Arc::clone(&kernel);
        std::thread::spawn(move || {
            kernel
                .commit(kernel_route_fixtures::intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    held.recv().unwrap();
    let started = Instant::now();
    let current = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "more")]).await;
    let elapsed = started.elapsed();
    release.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(current["committed"], true, "{current}");
    assert_eq!(
        served(&handler, &project)[0].serve.last_transform_at,
        Some(ahead)
    );
    assert_eq!(
        lifecycle_counts(&handler),
        [("transform_touched", 1)],
        "the pass skipped the writer without a deadline: {elapsed:?}"
    );
}

/// A pass's Kernel writes share one wait: once an earlier write spent it, a later touch answers `Deadline` with a free writer and leaves the record as it was.
#[tokio::test(flavor = "current_thread")]
async fn a_spent_pass_budget_skips_the_touch() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let binding = bound(&project);
    let touched = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap();
    let budget = crate::use_outcome_writer::PassWriteBudget::default();
    budget.spend(|_| std::thread::sleep(Duration::from_millis(260)));
    let write = budget.spend(|budget| {
        crate::use_outcome_writer::touch_session(
            &kernel,
            budget,
            &binding.kernel_project,
            &binding.harness,
            "ses",
            touched + 1,
        )
    });
    assert_eq!(write, Some(LifecycleWrite::TransformSkippedDeadline));
    assert_eq!(
        served(&handler, &project)[0].serve.last_transform_at,
        Some(touched)
    );
}

/// A HARD pass whose serve write counts `deadline` leaves its touch a full Kernel wait: the serve runs as a tracked job with its own waits, so with the writer free the touch advances `last_transform_at`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_serve_deadline_leaves_the_touch_its_own_kernel_wait() {
    let (handler, _store, _dir, project) = served_handler().await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a."), ("mem-b", "Rule b.")],
    );
    let touched = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap();
    tokio::time::sleep(Duration::from_millis(2)).await;
    let occupied = handler.use_outcome_writes.occupy_every_slot();
    let refold =
        transform_with_usage_leaving_serves_pending(&handler, big_messages(), 48_000, 50_000).await;
    drop(occupied);
    assert_eq!(refold["action"], "HARD", "{refold}");
    assert_eq!(
        handler
            .use_outcome_writes
            .get(crate::use_outcome_writer::UseOutcomeWrite::Deadline),
        1,
        "the serve found no write slot"
    );
    // The pass's touch runs in its after-pass job, after the response.
    handler.after_pass_jobs.settled().await;
    assert!(
        served(&handler, &project)[0]
            .serve
            .last_transform_at
            .unwrap()
            > touched,
        "the touch advanced the first fold's record"
    );
    assert_eq!(lifecycle_counts(&handler), [("transform_touched", 2)]);
}

/// A tracked serve that waits out its write budget on a held writer still touches afterwards: the job's touch runs under a budget of its own, so once the writer is released the serve counts `deadline` and the touch advances `last_transform_at` for the pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_serve_that_spends_its_wait_leaves_the_touch_a_budget_of_its_own() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(
        &kernel,
        &project,
        &[("mem-a", "Rule a."), ("mem-b", "Rule b.")],
    );
    let touched = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap();
    tokio::time::sleep(Duration::from_millis(2)).await;
    handler
        .use_outcome_writes
        .set_write_budget(Duration::from_millis(40));
    // The hold lasts from the pass's hand-off until past the 40 ms serve budget and ends well inside
    // the touch's own 250 ms, so the serve answers `deadline` and a touch that had inherited the
    // serve's spent wait would too.
    let (entered, held) = std::sync::mpsc::channel();
    let holder = {
        let kernel = Arc::clone(&kernel);
        let writes = Arc::clone(&handler.use_outcome_writes);
        std::thread::spawn(move || {
            kernel
                .commit(kernel_route_fixtures::intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    let deadline = Instant::now() + Duration::from_secs(10);
                    while !writes.job_in_flight() {
                        assert!(
                            Instant::now() < deadline,
                            "the pass never handed off a serve"
                        );
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    std::thread::sleep(Duration::from_millis(80));
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    held.recv().unwrap();
    let refold =
        transform_with_usage_leaving_serves_pending(&handler, big_messages(), 48_000, 50_000).await;
    assert_eq!(refold["action"], "HARD", "{refold}");
    holder.join().unwrap();
    handler.use_outcome_writes.settled().await;
    assert_eq!(
        handler
            .use_outcome_writes
            .get(crate::use_outcome_writer::UseOutcomeWrite::Deadline),
        1,
        "the serve spent its wait on the held writer"
    );
    assert!(
        served(&handler, &project)[0]
            .serve
            .last_transform_at
            .unwrap()
            > touched,
        "the job's touch advanced the record after the writer was released"
    );
    assert_eq!(lifecycle_counts(&handler), [("transform_touched", 2)]);
}

/// A touch that waits on a held Kernel writer does not hold the pass's breadcrumbs back: the settled pass's after-pass job writes its receipt and completion to the memory store's pass trace first, the holder then releases the writer, and the job's touch advances `last_transform_at` within its own Kernel wait.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_touch_waiting_on_the_writer_runs_after_the_pass_breadcrumbs_land() {
    let (handler, store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let touched = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap();
    tokio::time::sleep(Duration::from_millis(2)).await;
    let completed = |store: &MemoryStore| {
        store
            .load_pass_trace("ses")
            .unwrap()
            .unwrap()
            .last_completed_at_ms
    };
    let before = completed(&store);
    let (entered, held) = std::sync::mpsc::channel();
    let holder = {
        let kernel = Arc::clone(&kernel);
        let store = Arc::clone(&store);
        std::thread::spawn(move || {
            kernel
                .commit(kernel_route_fixtures::intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    let deadline = Instant::now() + Duration::from_secs(10);
                    while completed(&store) == before {
                        assert!(
                            Instant::now() < deadline,
                            "the pass completed only after its touch"
                        );
                        std::thread::sleep(Duration::from_micros(200));
                    }
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    held.recv().unwrap();
    let next = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "more")]).await;
    holder.join().unwrap();
    assert_eq!(next["committed"], true, "{next}");
    let counts = lifecycle_counts(&handler);
    assert!(
        served(&handler, &project)[0]
            .serve
            .last_transform_at
            .unwrap()
            > touched,
        "the touch did not land beside the settle: {counts:?}"
    );
    assert_eq!(counts, [("transform_touched", 2)]);
}

/// A session id the Kernel's secret detector matches still deletes: the delete receipt key carries a digest of the id, so the identity check passes, a session with nothing live commits nothing, and a session with a live record is marked.
#[tokio::test(flavor = "current_thread")]
async fn a_session_id_that_reads_as_a_secret_still_deletes() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let binding = bound(&project);
    // Assembled at run time so the repository's secret scanners see no credential-shaped literal.
    let session_id = format!("{}={}", "token", "abcdefghijklmnopqrstuvwxyz0123456789");
    let marked = crate::use_outcome_writer::mark_session_deleted(
        &kernel,
        &binding.kernel_project,
        &binding.harness,
        &session_id,
        1,
    );
    assert_eq!(marked, Ok(LifecycleWrite::DeleteNothingLive));
    assert_eq!(
        crate::use_outcome_writer::mark_session_deleted(
            &kernel,
            &binding.kernel_project,
            &binding.harness,
            "ses",
            1,
        ),
        Ok(LifecycleWrite::DeletedMarked),
        "a plain id still selects and marks its live record"
    );
}

/// With the Kernel Starting, and again once it is marked unavailable, `review.use_outcome` answers the kernel routes' `unavailable` state and carries no count.
#[tokio::test(flavor = "current_thread")]
async fn review_use_outcome_answers_an_unready_kernel_with_its_state_and_no_count() {
    let producer = Arc::new(ProducerState::default());
    let (starting, _store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    starting.kernel.set_expected(true);
    let (ready, _store, _dir, ready_project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    ready
        .kernel
        .mark_unavailable(kernel_routes::UnavailableKind::Store);
    for (handler, project, reason) in [
        (&starting, &project, "store_starting"),
        (&ready, &ready_project, "store_unavailable"),
    ] {
        let outcome = handler
            .dispatch_value(
                test_route(7),
                json!({
                    "method": "review.use_outcome",
                    "session_id": "ses",
                    "project_root": project,
                    "object_id": "mem-a",
                }),
            )
            .await;
        let PreparedOutcome::Response(bytes) = outcome else {
            panic!("{outcome:?}");
        };
        let answer: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(answer["state"]["kind"], "unavailable", "{answer}");
        assert_eq!(answer["state"]["reason"], reason, "{answer}");
        assert!(answer.get("served_sessions").is_none(), "{answer}");
        assert!(answer.get("disputed_after_serve").is_none(), "{answer}");
    }
}

/// With every after-pass slot taken, a committed pass writes its receipt, its completion and its touch on its own thread, before its response returns.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pass_with_no_after_pass_slot_writes_its_breadcrumbs_and_touch_before_it_returns() {
    let (handler, store, _dir, project) = served_handler().await;
    let before = store.load_pass_trace("ses").unwrap().unwrap();
    let touched = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap();
    tokio::time::sleep(Duration::from_millis(2)).await;
    let held = handler.after_pass_jobs.occupy_every_slot();
    let next = transform_with_usage_leaving_serves_pending(
        &handler,
        vec![ck("m1", 1, "hello"), ck("m2", 2, "more")],
        1_000,
        200_000,
    )
    .await;
    assert_eq!(next["committed"], true, "{next}");
    let after = store.load_pass_trace("ses").unwrap().unwrap();
    assert_eq!(after.receive_count, before.receive_count + 1);
    assert!(after.last_completed_at_ms > before.last_completed_at_ms);
    assert!(
        served(&handler, &project)[0]
            .serve
            .last_transform_at
            .unwrap()
            > touched,
        "the pass touched on its own thread"
    );
    drop(held);
}

/// A settled pass returns its response while its after-pass job still waits: with the Kernel writer held, the pass answers, its touch has not landed, and once the writer is released the job advances `last_transform_at`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pass_answers_before_its_after_pass_touch_lands() {
    let (handler, _store, _dir, project) = served_handler().await;
    let kernel = handler.kernel.kernel_store().unwrap();
    let touched = served(&handler, &project)[0]
        .serve
        .last_transform_at
        .unwrap();
    tokio::time::sleep(Duration::from_millis(2)).await;
    let (entered, held) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let holder = {
        let kernel = Arc::clone(&kernel);
        std::thread::spawn(move || {
            kernel
                .commit(kernel_route_fixtures::intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    released.recv().unwrap();
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    held.recv().unwrap();
    let next = transform_with_usage_leaving_serves_pending(
        &handler,
        vec![ck("m1", 1, "hello"), ck("m2", 2, "more")],
        1_000,
        200_000,
    )
    .await;
    assert_eq!(next["committed"], true, "{next}");
    assert_eq!(
        served(&handler, &project)[0].serve.last_transform_at,
        Some(touched),
        "the pass answered while its touch waited on the writer"
    );
    release.send(()).unwrap();
    holder.join().unwrap();
    handler.after_pass_jobs.settled().await;
    assert!(
        served(&handler, &project)[0]
            .serve
            .last_transform_at
            .unwrap()
            > touched,
        "the after-pass job touched once the writer was free"
    );
}
