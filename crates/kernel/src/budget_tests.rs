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

/// Raises `budget`'s interrupt from every pooled reader's authorizer when that reader prepares a statement that
/// reads `table`, which is before the statement takes its first step, so a read under `budget` is stopped inside
/// that statement and not at its wait. `None` removes the authorizers.
fn raise_inside_statements_reading(
    store: &KernelStore,
    raise: Option<(&'static str, &EvalBudget)>,
) {
    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    for reader in &store.readers {
        let reader = reader.lock().unwrap_or_else(PoisonError::into_inner);
        match raise {
            Some((table, budget)) => {
                let budget = budget.clone();
                reader.authorizer(Some(move |context: AuthContext<'_>| {
                    if matches!(context.action, AuthAction::Read { table_name, .. } if table_name == table)
                    {
                        budget.cancel();
                    }
                    Authorization::Allow
                }))
            }
            None => reader.authorizer(None::<fn(AuthContext<'_>) -> Authorization>),
        }
        .unwrap();
    }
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
    let raised = EvalBudget::unbounded();
    raise_inside_statements_reading(&store, Some(("object_registry", &raised)));
    let started = Instant::now();
    assert_eq!(chunk(&raised).err(), Some(KernelError::Deadline));
    let stopped = started.elapsed();
    raise_inside_statements_reading(&store, None);
    assert!(raised.is_exhausted(), "the authorizer raised the budget");
    let started = Instant::now();
    let full = chunk(&EvalBudget::unbounded()).unwrap();
    let whole = started.elapsed();
    assert_eq!(full.rows.len(), SERVED);
    assert!(
        stopped * 4 < whole,
        "the stopped read took {stopped:?}, the whole read {whole:?}"
    );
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
            budget,
        )
    };
    let raised = EvalBudget::unbounded();
    raise_inside_statements_reading(&store, Some(("object_registry", &raised)));
    let started = Instant::now();
    assert_eq!(read(&raised).err(), Some(KernelError::Deadline));
    let stopped = started.elapsed();
    raise_inside_statements_reading(&store, None);
    assert!(raised.is_exhausted(), "the authorizer raised the budget");
    let started = Instant::now();
    let full = read(&EvalBudget::unbounded()).unwrap();
    let whole = started.elapsed();
    assert_eq!(full.rows.len(), SERVED);
    assert!(
        stopped * 4 < whole,
        "the stopped read took {stopped:?}, the whole read {whole:?}"
    );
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

/// If the closure cancels its budget and returns an error, `preview_within_budget` returns `KernelError::Deadline`.
/// Under a live budget the closure's own error stands.
#[test]
fn a_budgeted_preview_raised_inside_its_closure_answers_deadline_whatever_the_closure_returns() {
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let budget = EvalBudget::unbounded();
    let stopped = store.preview_within_budget(&budget, |_| -> Result<(), KernelError> {
        budget.cancel();
        Err(KernelError::Io)
    });
    assert_eq!(stopped.err(), Some(KernelError::Deadline));
    let live = store
        .preview_within_budget(&EvalBudget::unbounded(), |_| -> Result<(), KernelError> {
            Err(KernelError::CorruptCanonicalRow)
        });
    assert_eq!(live.err(), Some(KernelError::CorruptCanonicalRow));
}

/// If the authorizer exhausts the budget during statement preparation for an `outbox` backlog read,
/// `outbox_lag_excluding_within_budget` returns `Deadline`, and both readers come back usable.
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
    let raised = EvalBudget::unbounded();
    raise_inside_statements_reading(&store, Some(("outbox", &raised)));
    assert_eq!(
        store.outbox_lag_excluding_within_budget(1, &[], &raised),
        Err(KernelError::Deadline)
    );
    raise_inside_statements_reading(&store, None);
    assert!(raised.is_exhausted(), "the authorizer raised the budget");
    let lag = store.outbox_lag_excluding(1, &[]).unwrap();
    assert_eq!(lag.consumer_count, 1);
    assert!(lag.oldest_unconsumed_age_ms.is_some(), "{lag:?}");
    assert_readers_usable(&store, || store.outbox_lag_excluding(1, &[]).unwrap(), &lag);
}
