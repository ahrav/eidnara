use super::*;
use crate::applicability::EvalBudget;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

const LONG_SCAN: &str = "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<10000) SELECT sum(x) FROM n";

#[test]
fn sqlite_cancelled_rollback_probe() {
    for steps in [1, 1_000] {
        let mut connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch("CREATE TABLE probe(value INTEGER)")
            .unwrap();
        let tx = connection.transaction().unwrap();
        tx.execute("INSERT INTO probe VALUES(1)", []).unwrap();
        assert!(
            Transaction::new_unchecked(&tx, TransactionBehavior::Deferred).is_err(),
            "SQLite rejects a nested BEGIN"
        );
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let observed = Arc::clone(&calls);
        tx.progress_handler(
            steps,
            Some(move || {
                observed.fetch_add(1, Ordering::SeqCst);
                true
            }),
        )
        .unwrap();
        let rollback = tx.rollback();
        let autocommit = connection.is_autocommit();
        connection
            .progress_handler(0, None::<fn() -> bool>)
            .unwrap();
        println!(
            "steps={steps} rollback={rollback:?} autocommit={autocommit} callbacks={}",
            calls.load(Ordering::SeqCst)
        );
        assert_eq!(
            rollback
                .as_ref()
                .err()
                .and_then(rusqlite::Error::sqlite_error_code),
            (steps == 1).then_some(rusqlite::ErrorCode::OperationInterrupted)
        );
        assert_eq!(autocommit, steps == 1_000);
        assert_eq!(calls.load(Ordering::SeqCst) > 0, steps == 1);
        if !autocommit {
            assert_eq!(
                connection
                    .query_row("SELECT count(*) FROM probe", [], |row| row.get::<_, i64>(0))
                    .unwrap(),
                1
            );
            connection.execute_batch("ROLLBACK").unwrap();
        }
        assert_eq!(
            connection
                .query_row("SELECT count(*) FROM probe", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
}

/// A read that takes no budget ends with the one that its thread is held to, ahead of its statement and inside it, and
/// leaves nothing of that on a reader that the next read is handed.
#[test]
fn a_read_without_a_budget_ends_with_the_one_of_its_thread() {
    fn scan(reader: &Connection) -> Result<i64, Option<rusqlite::ErrorCode>> {
        let sum = reader.query_row(LONG_SCAN, [], |row| row.get(0));
        sum.map_err(|error| error.sqlite_error_code())
    }
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    let over = EvalBudget::unbounded();
    over.cancel();
    assert_eq!(
        reads_within(&over, || store.tip()),
        Err(KernelError::Deadline)
    );
    for _ in 0..store.readers.len() {
        let budget = EvalBudget::unbounded();
        let stopped = reads_within(&budget, || {
            let reader = store.lock_reader().unwrap();
            assert!(scan(&reader).is_ok());
            budget.cancel();
            scan(&reader)
        });
        assert_eq!(
            stopped,
            Err(Some(rusqlite::ErrorCode::OperationInterrupted))
        );
    }
    for _ in 0..store.readers.len() {
        let reader = store.lock_reader().unwrap();
        assert!(reader.is_autocommit() && scan(&reader).is_ok());
    }
}

#[test]
fn cancellation_does_not_relabel_an_unknown_commit_error() {
    let budget = EvalBudget::unbounded();
    let limit = budget.acquire_limit();
    let result: Result<(), KernelError> = limit.run(|| {
        budget.cancel();
        Err(KernelError::Io)
    });
    assert_eq!(result, Err(KernelError::Io));
}

#[test]
fn exhausted_limits_refuse_free_reader_and_writer_guards() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    for limit in [
        AcquireLimit::until(Instant::now()),
        AcquireLimit::new(None, Some(Arc::new(AtomicBool::new(true)))),
    ] {
        assert_eq!(
            store.lock_reader_within(&limit).unwrap_err(),
            KernelError::Deadline
        );
        assert_eq!(
            store.lock_writer_within(&limit).unwrap_err(),
            KernelError::Deadline
        );
        assert!(store.writer.try_lock().is_ok());
        assert!(store.readers.iter().all(|reader| reader.try_lock().is_ok()));
    }
}

#[test]
fn cancellation_after_mutex_acquisition_refuses_sql_and_releases_the_guard() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let budget = EvalBudget::unbounded();
    let limit = budget.acquire_limit();
    let writer = store.lock_writer_within(&limit).unwrap();
    budget.cancel();
    assert_eq!(
        LimitedConnection::new(writer, &limit).err(),
        Some(KernelError::Deadline)
    );
    let writer = store.writer.try_lock().unwrap();
    assert_eq!(
        writer
            .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        BUSY_TIMEOUT_MS
    );
}

fn write_wait_intent(key: &str) -> crate::CommitIntent {
    crate::CommitIntent {
        producer: "budget-test".to_owned(),
        operation_key: key.to_owned(),
        request_digest: "a".repeat(64),
        actor: "test".to_owned(),
        cause: "test writer admission".to_owned(),
    }
}

fn busy_timeout(connection: &Connection) -> i64 {
    connection
        .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
        .unwrap()
}

#[cfg(feature = "test-support")]
#[test]
fn a_direct_stop_ends_the_writer_mutex_wait_without_cancelling_the_budget() {
    use std::sync::mpsc;
    use std::time::Duration;

    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let tip = store.tip().unwrap();
    let budget = EvalBudget::unbounded();
    let stop = AtomicBool::new(false);
    let holder = store.writer.lock().unwrap();
    let previous = store.writer_wait_polls_for_test();
    let (send, done) = mpsc::channel();
    let (waited, result) = std::thread::scope(|scope| {
        scope.spawn(|| {
            let result = store.commit_with_cancellable_wait(
                &budget,
                || stop.load(Ordering::Acquire),
                write_wait_intent("mutex-stop"),
                false,
                |_| panic!("the stopped write must not run"),
            );
            send.send(result).unwrap();
        });
        // Nothing but the stop ends this wait, so a loaded host gets time for it.
        let within = Duration::from_secs(10);
        let until = Instant::now() + within;
        while store.writer_wait_polls_for_test() == previous && Instant::now() < until {
            std::thread::sleep(WRITER_ACQUIRE_POLL);
        }
        let waited = store.writer_wait_polls_for_test() > previous;
        stop.store(true, Ordering::Release);
        let result = done.recv_timeout(within);
        // Even a broken waiter gets released before the scope has to join it.
        drop(holder);
        (waited, result)
    });
    assert!(waited, "the contender reached the held mutex");
    assert_eq!(
        result.expect("the mutex is still held").unwrap_err(),
        KernelError::Deadline
    );
    assert!(
        !budget.is_exhausted(),
        "only the independent stop was raised"
    );
    assert_eq!(store.tip().unwrap(), tip);
}

#[cfg(feature = "test-support")]
#[test]
fn a_stopped_sqlite_wait_restores_the_writer_timeout() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let tip = store.tip().unwrap();
    let timeout = busy_timeout(&store.writer.lock().unwrap());
    assert!(timeout > 0);
    let conflicting = Connection::open(&store.db_path).unwrap();
    conflicting.execute_batch("BEGIN IMMEDIATE").unwrap();
    let previous = store.writer_wait_polls_for_test();
    let budget = EvalBudget::unbounded();
    let result = store.commit_with_cancellable_wait(
        &budget,
        || store.writer_wait_polls_for_test() > previous,
        write_wait_intent("sqlite-wait-stop"),
        false,
        |_| panic!("the stopped write must not run"),
    );
    assert_eq!(result.unwrap_err(), KernelError::Deadline);
    assert!(
        store.writer_wait_polls_for_test() > previous,
        "SQLite refused BEGIN"
    );
    assert!(!budget.is_exhausted());
    let writer = store.writer.lock().unwrap();
    assert!(writer.is_autocommit());
    assert_eq!(busy_timeout(&writer), timeout);
    drop(writer);
    assert!(
        !conflicting.is_autocommit(),
        "the competing SQLite writer is still held"
    );
    conflicting.execute_batch("ROLLBACK").unwrap();
    assert_eq!(store.tip().unwrap(), tip);
}

/// A maintenance pass that a reader holds back at its truncating checkpoint ends within 30 s and leaves the log,
/// and the pass puts the writer's wait back as it found it: behind a checkpoint that was held back, behind one that
/// ran, and behind one whose statement failed. Rejects a try on the writer's own wait of a minute, and a pass that
/// leaves its own wait on the writer, also where the statement's error would come ahead of the restore.
#[cfg(feature = "test-support")]
#[test]
fn a_maintenance_pass_waits_its_own_time_for_a_reader_and_restores_the_writers() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let timeout = Duration::from_secs(60);
    store.writer.lock().unwrap().busy_timeout(timeout).unwrap();
    let reader = Connection::open(&store.db_path).unwrap();
    let rows = "BEGIN; SELECT COUNT(*) FROM commit_log";
    reader.execute_batch(rows).unwrap();
    let log = || {
        fs::metadata(suffix_path(&store.db_path, "-wal"))
            .unwrap()
            .len()
    };
    let writers = || busy_timeout(&store.writer.lock().unwrap());
    let started = Instant::now();
    store.run_staging_maintenance(0).unwrap();
    assert!(started.elapsed() < timeout / 2);
    assert!(log() > 0, "the reader did not hold the try back");
    assert_eq!(writers(), 60_000);
    drop(reader);
    store.run_staging_maintenance(0).unwrap();
    assert_eq!((log(), writers()), (0, 60_000));
    let written = "CREATE TABLE written(at)";
    store.writer.lock().unwrap().execute_batch(written).unwrap();
    let denied = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&denied);
    let writer = store.writer.lock().unwrap();
    writer
        .authorizer(Some(move |context: AuthContext<'_>| {
            let checkpoint = "wal_checkpoint";
            if matches!(context.action, AuthAction::Pragma { pragma_name, .. } if pragma_name == checkpoint) {
                observed.store(true, Ordering::Release);
                return Authorization::Deny;
            }
            Authorization::Allow
        }))
        .unwrap();
    drop(writer);
    store.run_staging_maintenance(0).unwrap();
    assert!(denied.load(Ordering::Acquire), "no checkpoint was tried");
    assert_eq!(writers(), 60_000);
}

/// The truncation that the store owes is cleared while the writer is held: at the step behind the clearing the writer
/// is not free and nothing is owed. Rejects a clearing behind the writer's release, which could take the debt of a later
/// try with it, whose log could not be shown empty.
#[cfg(feature = "test-support")]
#[test]
fn the_owed_truncation_is_cleared_while_the_writer_is_held() {
    let root = tempfile::tempdir().unwrap();
    let store = Arc::new(KernelStore::open(root.path()).unwrap());
    let (probe, seen) = (Arc::downgrade(&store), Arc::new(AtomicBool::new(false)));
    let saw = Arc::clone(&seen);
    store.on_storage_step_for_test(crate::ArtifactStorageStep::LogTruncated, move || {
        let store = probe.upgrade().unwrap();
        let held = matches!(store.writer.try_lock(), Err(TryLockError::WouldBlock));
        saw.store(held && !store.owes_log_truncation(), Ordering::Release);
        None
    });
    store.run_staging_maintenance(0).unwrap();
    assert!(seen.load(Ordering::Acquire));
}

#[test]
fn a_stop_after_begin_rolls_back_and_restores_the_admitted_writer_timeout() {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization, TransactionOperation};

    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let tip = store.tip().unwrap();
    let began = Arc::new(AtomicBool::new(false));
    let timeout = {
        let writer = store.writer.lock().unwrap();
        let observed = Arc::clone(&began);
        writer
            .authorizer(Some(move |context: AuthContext<'_>| {
                if matches!(
                    context.action,
                    AuthAction::Transaction {
                        operation: TransactionOperation::Begin
                    }
                ) {
                    observed.store(true, Ordering::Release);
                }
                Authorization::Allow
            }))
            .unwrap();
        busy_timeout(&writer)
    };
    assert!(timeout > 0);
    let result = store.commit_with_cancellable_wait(
        &EvalBudget::unbounded(),
        || began.load(Ordering::Acquire),
        write_wait_intent("after-begin-stop"),
        false,
        |_| panic!("the stop behind BEGIN must refuse admission"),
    );
    assert_eq!(result.unwrap_err(), KernelError::Deadline);
    assert!(began.load(Ordering::Acquire));
    {
        let writer = store.writer.lock().unwrap();
        writer
            .authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .unwrap();
        assert!(writer.is_autocommit());
        assert_eq!(busy_timeout(&writer), timeout);
        let admitted = store.begin_immediate_until(&writer, &|| false).unwrap();
        assert_eq!(
            busy_timeout(&admitted),
            timeout,
            "work runs at the original timeout"
        );
        admitted.rollback().unwrap();
    }
    assert_eq!(store.tip().unwrap(), tip);
}

#[test]
fn a_replacement_retry_checks_the_direct_stop_after_a_busy_sqlite_lock() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let conflicting = Connection::open(&store.db_path).unwrap();
    conflicting.execute_batch("BEGIN IMMEDIATE").unwrap();
    let replacement = Connection::open(&store.db_path).unwrap();
    replacement.busy_timeout(std::time::Duration::ZERO).unwrap();
    let stop = std::cell::Cell::new(false);
    let budget = EvalBudget::unbounded();
    let result = replacement_step(
        Some(&budget.acquire_limit()),
        Some(&|| stop.get()),
        Instant::now(),
        || {
            let result = replacement.execute_batch("BEGIN IMMEDIATE");
            if result
                .as_ref()
                .err()
                .and_then(rusqlite::Error::sqlite_error_code)
                == Some(rusqlite::ErrorCode::DatabaseBusy)
            {
                stop.set(true);
            }
            result
        },
    );
    assert_eq!(result, Err(KernelError::Deadline));
    assert!(stop.get() && !budget.is_exhausted());
    assert!(!conflicting.is_autocommit());
    assert!(replacement.is_autocommit());
}

#[test]
fn sql_progress_cancels_scan_and_cleans_pooled_connection_on_error_and_unwind() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let budget = EvalBudget::unbounded();
    let limit = budget.acquire_limit();
    let cancel = budget.clone();
    let result: Result<(), KernelError> = limit.run(|| {
        let reader = store.reader_with_limit(&limit)?;
        reader
            .create_scalar_function(
                "cancel_budget",
                1,
                rusqlite::functions::FunctionFlags::SQLITE_UTF8,
                move |_| {
                    cancel.cancel();
                    Ok(1i64)
                },
            )
            .unwrap();
        reader
            .query_row(
                "WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1000000)
             SELECT sum(cancel_budget(x)) FROM n",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(super::super::map_sqlite)?;
        panic!("cancelled scan completed");
    });
    assert_eq!(result, Err(KernelError::Deadline));
    assert!(budget.is_exhausted(), "SQL function ran");
    let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let budget = EvalBudget::unbounded();
        let _reader = store.reader_with_limit(&budget.acquire_limit()).unwrap();
        budget.cancel();
        panic!("unwind with installed handler");
    }));
    assert!(unwind.is_err());
    let successful = EvalBudget::unbounded();
    {
        let reader = store
            .reader_with_limit(&successful.acquire_limit())
            .unwrap();
        assert_eq!(
            reader
                .query_row("SELECT 1", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            1
        );
    }
    successful.cancel();
    for reader in &store.readers {
        let reader = reader.lock().unwrap_or_else(PoisonError::into_inner);
        assert_eq!(
            reader
                .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            BUSY_TIMEOUT_MS
        );
        assert_eq!(
            reader
                .query_row(LONG_SCAN, [], |row| row.get::<_, i64>(0))
                .unwrap(),
            50_005_000
        );
    }
}

#[test]
fn precommit_exhaustion_rolls_back_and_restores_writer_settings() {
    for unwind in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        let budget = EvalBudget::unbounded();
        let limit = budget.acquire_limit();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            limit.run(|| {
                let mut writer = store.writer_with_limit(&limit)?;
                writer
                    .execute_batch("CREATE TEMP TABLE budget_probe(value INTEGER)")
                    .unwrap();
                let tx = writer.transaction(TransactionBehavior::Immediate)?;
                tx.execute("INSERT INTO budget_probe VALUES(1)", [])
                    .unwrap();
                limit.clone().set_progress_handler(&tx, 1).unwrap();
                budget.cancel();
                assert!(!unwind, "unwind with cancelled transaction");
                tx.commit()
            })
        }));
        if unwind {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap(), Err(KernelError::Deadline));
        }
        let writer = store.lock_writer().unwrap();
        assert!(writer.is_autocommit());
        assert_eq!(
            writer
                .query_row("SELECT count(*) FROM budget_probe", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        assert_eq!(
            writer
                .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            BUSY_TIMEOUT_MS
        );
        assert_eq!(
            writer
                .query_row(LONG_SCAN, [], |row| row.get::<_, i64>(0))
                .unwrap(),
            50_005_000
        );
    }
}

#[test]
fn interrupted_fence_read_reports_deadline_not_fence_loss() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let budget = EvalBudget::unbounded();
    let limit = budget.acquire_limit();
    let mut writer = store.writer_with_limit(&limit).unwrap();
    let tx = writer.transaction(TransactionBehavior::Immediate).unwrap();
    assert_eq!(
        crate::envelope::check_fence(&tx, store.lease_epoch()),
        Ok(())
    );
    // Every opcode polls, so the fence read observes the cancellation itself.
    limit.clone().set_progress_handler(&tx, 1).unwrap();
    budget.cancel();
    assert_eq!(
        crate::envelope::check_fence(&tx, store.lease_epoch()),
        Err(KernelError::Deadline)
    );
    drop(tx);
    drop(writer);
    let fresh = EvalBudget::unbounded();
    let mut writer = store.writer_with_limit(&fresh.acquire_limit()).unwrap();
    let tx = writer.transaction(TransactionBehavior::Immediate).unwrap();
    assert_eq!(
        crate::envelope::check_fence(&tx, store.lease_epoch()),
        Ok(())
    );
    assert_eq!(
        crate::envelope::check_fence(&tx, store.lease_epoch() + 1),
        Err(KernelError::FenceLost)
    );
}

#[test]
fn commit_clears_interrupt_before_sql_and_rearms_it_for_connection_reuse() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let budget = EvalBudget::unbounded();
    let limit = budget.acquire_limit();
    let mut writer = store.writer_with_limit(&limit).unwrap();
    writer
        .execute_batch("CREATE TEMP TABLE budget_probe(value INTEGER)")
        .unwrap();
    let tx = writer.transaction(TransactionBehavior::Immediate).unwrap();
    tx.execute("INSERT INTO budget_probe VALUES(1)", [])
        .unwrap();
    let called = Arc::new(AtomicBool::new(false));
    let observed = Arc::clone(&called);
    tx.progress_handler(
        1,
        Some(move || {
            observed.store(true, Ordering::SeqCst);
            true
        }),
    )
    .unwrap();
    tx.commit().unwrap();
    assert!(
        !called.load(Ordering::SeqCst),
        "COMMIT executes with no interrupt callback"
    );
    let tx = writer.transaction(TransactionBehavior::Immediate).unwrap();
    tx.execute("INSERT INTO budget_probe VALUES(2)", [])
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(
        writer
            .query_row("SELECT count(*) FROM budget_probe", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        2
    );
    budget.cancel();
    assert_eq!(
        writer
            .query_row(LONG_SCAN, [], |row| row.get::<_, i64>(0))
            .unwrap_err()
            .sqlite_error_code(),
        Some(rusqlite::ErrorCode::OperationInterrupted)
    );
    assert_eq!(
        writer.transaction(TransactionBehavior::Immediate).err(),
        Some(KernelError::Deadline)
    );
    drop(writer);
    let writer = store.lock_writer().unwrap();
    assert_eq!(
        writer
            .query_row(LONG_SCAN, [], |row| row.get::<_, i64>(0))
            .unwrap(),
        50_005_000
    );
}

#[test]
fn saved_sqlite_busy_timeout_can_expire_before_a_live_caller_budget() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    {
        let writer = store.lock_writer().unwrap();
        writer
            .execute_batch("CREATE TEMP TABLE budget_probe(value INTEGER)")
            .unwrap();
        writer
            .busy_timeout(std::time::Duration::from_millis(5))
            .unwrap();
    }
    let mut external = Connection::open(&store.db_path).unwrap();
    let held = external
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let budget = EvalBudget::new(
        Some(Instant::now() + std::time::Duration::from_secs(2)),
        Arc::new(AtomicBool::new(false)),
    );
    let limit = budget.acquire_limit();
    let result = limit.run(|| {
        let mut writer = store.writer_with_limit(&limit)?;
        let tx = writer.transaction(TransactionBehavior::Immediate)?;
        tx.execute("INSERT INTO budget_probe VALUES(1)", [])
            .unwrap();
        tx.commit()
    });
    assert_eq!(result, Err(KernelError::Busy));
    assert!(!budget.is_exhausted());
    drop(held);
    let writer = store.lock_writer().unwrap();
    assert_eq!(
        writer
            .query_row("SELECT count(*) FROM budget_probe", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        writer
            .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        5
    );
}

#[test]
fn interrupted_capture_pin_release_reports_deadline_and_keeps_writer_usable() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let budget = EvalBudget::unbounded();
    let limit = budget.acquire_limit();
    let mut writer = store.writer_with_limit(&limit).unwrap();
    let tx = writer.transaction(TransactionBehavior::Immediate).unwrap();
    // Fire on the first VDBE step so the UPDATE itself is what observes cancellation.
    tx.progress_handler(1, Some(|| true)).unwrap();
    assert_eq!(
        crate::backup::release_capture_pin_in_tx(&tx, "missing-pin", 1),
        Err(KernelError::Deadline)
    );
    drop(tx);
    assert_eq!(
        writer
            .query_row("SELECT count(*) FROM capture_pins", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

/// A store whose `ExplicitSearch` surface serves `count` decisions, committed 256 to a commit, and their ids.
fn store_serving(root: &Path, count: usize) -> (KernelStore, Vec<String>) {
    let store = KernelStore::open(root).unwrap();
    let intent = |key: &str| crate::CommitIntent {
        producer: "budget-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    };
    store
        .commit(intent("domain"), |envelope| {
            envelope.insert_domain(crate::DomainSpec {
                domain_id: "memory".to_string(),
                object_id: "memory-object".to_string(),
                name: "memory".to_string(),
                source_kind: "fixture".to_string(),
                source_id: "memory".to_string(),
                source_revision: 1,
                sensitivity: crate::Sensitivity::Normal,
            })?;
            Ok(String::new())
        })
        .unwrap();
    let ids: Vec<String> = (0..count).map(|n| format!("memory-{n}")).collect();
    for chunk in ids.chunks(256) {
        store
            .commit(intent(&chunk[0]), |envelope| {
                for object in chunk {
                    envelope.insert_decision(crate::DecisionSpec {
                        decision_id: format!("decision-{object}"),
                        object_id: object.clone(),
                        domain_id: "memory".to_string(),
                        proposition_id: None,
                        scope_id: None,
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "preference".to_string(),
                        payload: crate::DecisionPayload {
                            summary: format!("summary {object}"),
                            rationale: format!("rationale {object}"),
                        },
                        source_kind: "repo".to_string(),
                        source_id: format!("src/{object}"),
                        source_revision: 1,
                        sensitivity: crate::Sensitivity::Normal,
                    })?;
                    envelope.record_admission(crate::AdmissionRequest {
                        candidate_id: None,
                        subject_object_id: Some(object.clone()),
                        source_class: Some(crate::SourceClass::ExplicitUser),
                        taint_class: Some(crate::TaintClass::UserExplicit),
                        event: crate::AdmissionEvent {
                            kind: crate::EventKind::Other,
                            trigger_object_id: None,
                            approval_object_id: None,
                            evidence_id: None,
                            reason: "fixture".to_string(),
                        },
                    })?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    (store, ids)
}

/// How long a read runs on after one of its statements that reads `column` of `table` (any column for `None`) is
/// prepared, which is before that statement takes its first step, with the read's result. With `raise` the
/// authorizer that sees the preparation raises the read's budget, so the read is stopped inside that statement
/// and not at its wait. Every reader's prepared statements are flushed first, so the statement is prepared anew.
fn timed_past_statement<T>(
    store: &KernelStore,
    (table, column): (&'static str, Option<&'static str>),
    raise: bool,
    read: impl FnOnce(&EvalBudget) -> Result<T, KernelError>,
) -> (std::time::Duration, Result<T, KernelError>) {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    let budget = EvalBudget::unbounded();
    let prepared = Arc::new(std::sync::Mutex::new(None));
    for reader in &store.readers {
        let reader = reader.lock().unwrap_or_else(PoisonError::into_inner);
        reader.flush_prepared_statement_cache();
        let (budget, prepared) = (budget.clone(), Arc::clone(&prepared));
        reader
            .authorizer(Some(move |context: AuthContext<'_>| {
                if matches!(context.action, AuthAction::Read { table_name, column_name }
                    if table_name == table && column.is_none_or(|column| column == column_name))
                {
                    prepared.lock().unwrap().get_or_insert_with(Instant::now);
                    if raise {
                        budget.cancel();
                    }
                }
                Authorization::Allow
            }))
            .unwrap();
    }
    let result = read(&budget);
    let ended = Instant::now();
    for reader in &store.readers {
        let reader = reader.lock().unwrap_or_else(PoisonError::into_inner);
        reader
            .authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .unwrap();
    }
    assert_eq!(
        budget.is_exhausted(),
        raise,
        "the authorizer raises the budget"
    );
    let prepared = prepared
        .lock()
        .unwrap()
        .expect("the read prepares the statement");
    (ended - prepared, result)
}

/// R2's witness for `read`: raised as the statement that reads `statement` is prepared, the read answers
/// `Deadline` and runs on for under a quarter of the time the same read runs on past that preparation in full
/// (the least of three stopped samples, so noise can only lengthen the side the assertion favors). A reader
/// that checked its budget only behind its statements would run the statement to its end first. Answers the
/// full read.
fn assert_stops_inside_statement<T>(
    store: &KernelStore,
    statement: (&'static str, Option<&'static str>),
    read: impl Fn(&EvalBudget) -> Result<T, KernelError>,
) -> T {
    let stopped = (0..3)
        .map(|_| {
            let (ran_on, result) = timed_past_statement(store, statement, true, &read);
            assert_eq!(result.err(), Some(KernelError::Deadline));
            ran_on
        })
        .min()
        .unwrap();
    let (whole, full) = timed_past_statement(store, statement, false, &read);
    assert!(
        stopped * 4 < whole,
        "past its statement's preparation the stopped read ran on {stopped:?}, the whole read {whole:?}"
    );
    full.unwrap()
}

/// Every pooled reader is free, out of any transaction and back at its own busy timeout, and a read on each in turn
/// (the pool hands its readers out in turn) answers `expected`.
fn assert_readers_usable<T: PartialEq + std::fmt::Debug>(
    store: &KernelStore,
    read: impl Fn() -> T,
    expected: &T,
) {
    for reader in &store.readers {
        let reader = reader
            .try_lock()
            .expect("a stopped read gives its reader back");
        assert!(
            reader.is_autocommit(),
            "a stopped read rolls its transaction back"
        );
        assert_eq!(
            reader
                .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            BUSY_TIMEOUT_MS
        );
    }
    for _ in &store.readers {
        assert_eq!(&read(), expected);
    }
}

const SERVED: usize = 6_000;

/// R2: a chunk read whose budget is raised once its statement is prepared stops inside that statement with
/// `Deadline`, well before the same chunk read in full, and leaves both readers usable. A reader that checked the
/// budget only around the statement would run it to its end first, which the timing comparison rejects.
#[test]
fn a_chunk_read_raised_inside_its_statement_ends_as_deadline_and_keeps_the_readers() {
    let root = tempfile::tempdir().unwrap();
    let (store, _) = store_serving(root.path(), SERVED);
    let tip = store.tip().unwrap();
    let chunk = |budget: &EvalBudget| {
        store.visible_chunk_as_of_in_scope_within_budget(
            crate::Surface::ExplicitSearch,
            tip,
            None,
            SERVED,
            u64::MAX,
            None,
            None,
            None,
            budget,
        )
    };
    let full = assert_stops_inside_statement(&store, ("object_registry", None), chunk);
    assert_eq!(full.rows.len(), SERVED);
    let rows = |chunk: crate::VisibleChunk| {
        chunk
            .rows
            .into_iter()
            .map(|entry| entry.row.object.object_id)
            .collect::<Vec<_>>()
    };
    let expected = rows(full);
    assert_readers_usable(
        &store,
        || {
            rows(
                store
                    .visible_chunk_as_of_in_scope(
                        crate::Surface::ExplicitSearch,
                        tip,
                        None,
                        SERVED,
                        u64::MAX,
                        None,
                        None,
                        None,
                    )
                    .unwrap(),
            )
        },
        &expected,
    );
}

/// R2: a read by ids whose budget is raised once its statement is prepared stops inside that statement with
/// `Deadline`, well before the same read in full, and leaves both readers usable.
#[test]
fn a_read_by_ids_raised_inside_its_statement_ends_as_deadline_and_keeps_the_readers() {
    let root = tempfile::tempdir().unwrap();
    let (store, ids) = store_serving(root.path(), SERVED);
    let tip = store.tip().unwrap();
    let read = |budget: &EvalBudget| {
        store.visible_as_of_in_scope_within_budget(
            crate::Surface::ExplicitSearch,
            tip,
            Some(&ids),
            None,
            None,
            budget,
        )
    };
    let full = assert_stops_inside_statement(&store, ("object_registry", None), read);
    assert_eq!(full.rows.len(), SERVED);
    let rows = |visible: crate::VisibleAsOf| {
        visible
            .rows
            .into_iter()
            .map(|row| row.object.object_id)
            .collect::<Vec<_>>()
    };
    let expected = rows(full);
    assert_readers_usable(
        &store,
        || {
            rows(
                store
                    .visible_as_of_in_scope(crate::Surface::ExplicitSearch, tip, Some(&ids), None)
                    .unwrap(),
            )
        },
        &expected,
    );
}

/// The lookup's snapshot: a statement a budgeted preview runs stops inside itself once the budget is raised (the
/// statement's own result is `Deadline`, not only the preview's at its commit), and its reader returns to the pool
/// usable; the preview of a deadline alone runs the same statement to its end.
#[test]
fn a_budgeted_preview_stops_its_statements_and_keeps_the_readers() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let scan = |preview: &mut crate::Preview<'_>| {
        preview
            .tx
            .query_row(LONG_SCAN, [], |row| row.get::<_, i64>(0))
            .map_err(crate::map_sqlite)
    };
    let budget = EvalBudget::unbounded();
    let mut statement = None;
    let stopped = store.preview_within_budget(&budget, |preview| {
        budget.cancel();
        statement = Some(scan(preview));
        Ok(())
    });
    assert_eq!(statement, Some(Err(KernelError::Deadline)));
    assert_eq!(stopped.err(), Some(KernelError::Deadline));
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    assert_readers_usable(
        &store,
        || store.preview(deadline, scan).unwrap().1,
        &50_005_000,
    );
}

/// A budgeted preview whose budget is raised inside its closure answers `Deadline` whatever error the closure
/// returns, and under a live budget each closure error stands.
#[test]
fn a_budgeted_preview_raised_inside_its_closure_answers_deadline_whatever_the_closure_returns() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    for error in [KernelError::Io, KernelError::CorruptCanonicalRow] {
        let budget = EvalBudget::unbounded();
        let stopped = store.preview_within_budget(&budget, |_| -> Result<(), KernelError> {
            budget.cancel();
            Err(error)
        });
        assert_eq!(stopped.err(), Some(KernelError::Deadline), "{error:?}");
        let live = store
            .preview_within_budget(&EvalBudget::unbounded(), |_| -> Result<(), KernelError> {
                Err(error)
            });
        assert_eq!(live.err(), Some(error));
    }
}

/// The budgeted outbox lag stops inside its backlog scans: raised as its second scan over `outbox` is prepared,
/// behind the first scan's run over the backlog, the read answers `Deadline` well before the same scan's end,
/// and both readers come back usable. A lag read that bounded only its wait answers the lag, and one that
/// checked its budget only behind its scans runs the second to its end.
#[test]
fn a_budgeted_outbox_lag_raised_inside_its_backlog_scan_ends_as_deadline_and_keeps_the_readers() {
    let root = tempfile::tempdir().unwrap();
    let (store, _) = store_serving(root.path(), SERVED);
    let intent = crate::CommitIntent {
        producer: "budget-test".to_string(),
        operation_key: "projector".to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    };
    store
        .commit(intent, |envelope| {
            envelope.register_outbox_consumer("projector", 1)?;
            Ok(String::new())
        })
        .unwrap();
    // The lag's second scan reads `created_at`, so the budget is raised once the first has run over the backlog.
    let read = |budget: &EvalBudget| store.outbox_lag_excluding_within_budget(1, &[], budget);
    let lag = assert_stops_inside_statement(&store, ("outbox", Some("created_at")), read);
    assert_eq!(lag, store.outbox_lag_excluding(1, &[]).unwrap());
    assert_eq!(lag.consumer_count, 1);
    assert!(lag.oldest_unconsumed_age_ms.is_some(), "{lag:?}");
    assert_readers_usable(&store, || store.outbox_lag_excluding(1, &[]).unwrap(), &lag);
}

/// L14: the decision and payload-size reads on the limited reader, the route's, stop inside their statement over the
/// decisions once their budget is raised as it is prepared, and leave both readers usable. The reads that bound their
/// wait for a reader alone run that statement on the plain connection to its end and answer the rows. One commit short
/// of the tip each sibling answers the plain read's rows there, so a sibling that read at the tip fails it. The check
/// the recovery-lock test and the lookup's test ask of the readers, `readers_are_free_for_test`, is held here to fail
/// for one reader taken and for one left in a transaction.
#[test]
fn the_limited_decision_reads_raised_inside_their_statement_end_as_deadline_and_keep_the_readers() {
    let root = tempfile::tempdir().unwrap();
    let (store, ids) = store_serving(root.path(), SERVED);
    let tip = store.tip().unwrap();
    let statement = ("decisions", Some("decision_payload"));
    let sizes = assert_stops_inside_statement(&store, statement, |budget| {
        store.decision_payload_sizes_as_of_limited(&ids, tip, budget)
    });
    assert_eq!(sizes.len(), SERVED);
    assert_readers_usable(
        &store,
        || store.decision_payload_sizes_as_of(&ids, tip).unwrap(),
        &sizes,
    );
    let decisions = assert_stops_inside_statement(&store, statement, |budget| {
        store.decisions_for_objects_as_of_limited(&ids, tip, budget)
    });
    assert_eq!(decisions.len(), SERVED);
    assert_readers_usable(
        &store,
        || store.decisions_for_objects_as_of(&ids, tip).unwrap(),
        &decisions,
    );
    let (earlier, live) = (tip - 1, EvalBudget::unbounded());
    let sizes = store.decision_payload_sizes_as_of(&ids, earlier).unwrap();
    assert!(sizes.len() < SERVED, "{}", sizes.len());
    let limited = store.decision_payload_sizes_as_of_limited(&ids, earlier, &live);
    assert_eq!(limited.unwrap(), sizes);
    let decisions = store.decisions_for_objects_as_of(&ids, earlier).unwrap();
    let limited = store.decisions_for_objects_as_of_limited(&ids, earlier, &live);
    assert_eq!(limited.unwrap(), decisions);

    assert!(store.readers_are_free_for_test());
    let taken = store.readers[1].lock().unwrap();
    assert!(!store.readers_are_free_for_test(), "one reader taken");
    taken.execute_batch("BEGIN").unwrap();
    drop(taken);
    assert!(
        !store.readers_are_free_for_test(),
        "one reader left in a transaction"
    );
}

/// KR4: the reads a chain walk repeats at each hop, the seek of an id, the load of its row and the read of a link, answer
/// `Deadline` inside a budgeted preview raised in its closure, though each run takes far fewer steps than the progress
/// handler's interval: they are cached prepared statements, and the handler counts steps across a statement's runs.
/// Each run takes a step, so as many runs as the interval stop; under a live budget they run to the loop's end. A read
/// prepared anew at each run starts its count again and runs to the loop's end raised too.
#[test]
fn a_budgeted_preview_stops_the_walks_cached_reads_within_the_handlers_interval() {
    let root = tempfile::tempdir().unwrap();
    let (store, ids) = store_serving(root.path(), 1);
    let id = ids[0].as_str();
    type Run = fn(&crate::Preview<'_>, &str) -> Result<(), KernelError>;
    let reads: [(&str, Run); 3] = [
        ("seek", |preview, id| {
            preview.scope_holds_object("scope", id).map(drop)
        }),
        ("row", |preview, id| preview.supersession_row(id).map(drop)),
        ("link", |preview, id| {
            let mut rows = usize::MAX;
            preview
                .supersession_predecessors(id, Some(1), &mut rows)
                .map(drop)
        }),
    ];
    for (name, read) in reads {
        for raised in [false, true] {
            let budget = EvalBudget::unbounded();
            let mut runs = None;
            let _ = store.preview_within_budget(&budget, |preview| {
                if raised {
                    budget.cancel();
                }
                runs = Some((0..SQL_BUDGET_PROGRESS_STEPS).try_for_each(|_| read(preview, id)));
                Ok(())
            });
            let expected = if raised {
                Err(KernelError::Deadline)
            } else {
                Ok(())
            };
            assert_eq!(runs, Some(expected), "{name}, raised {raised}");
        }
    }
}
