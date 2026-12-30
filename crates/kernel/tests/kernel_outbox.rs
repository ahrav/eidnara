//! These tests cover outbox checkpoint, publication, pruning, and writer-fence contracts.
//!
//! They inspect SQLite state directly to verify commit-boundary ordering and retention invariants without relying on public read projections.

#![cfg(feature = "test-support")]

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use kernel::applicability::EvalBudget;
use kernel::{CommitIntent, DomainSpec, KernelError, KernelStore, Sensitivity};
use rusqlite::{Connection, OpenFlags};

const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-outbox-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn domain(index: usize) -> DomainSpec {
    DomainSpec {
        domain_id: format!("domain-{index}"),
        object_id: format!("object-{index}"),
        name: format!("name-{index}"),
        source_kind: "fixture".to_string(),
        source_id: format!("source-{index}"),
        source_revision: i64::try_from(index).unwrap(),
        sensitivity: Sensitivity::Normal,
    }
}

fn inspect(root: &std::path::Path) -> Connection {
    Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
}

fn commit_domain(store: &KernelStore, index: usize) -> i64 {
    store
        .commit(intent(&format!("write-{index}")), |envelope| {
            envelope.insert_domain(domain(index))?;
            Ok(index.to_string())
        })
        .unwrap()
        .commit_seq
}

#[test]
fn consumer_insert_maps_only_constraint_failures_to_conflict() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("register-once"), |envelope| {
            envelope.register_outbox_consumer("search", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    assert_eq!(
        store
            .commit(intent("register-twice"), |envelope| {
                envelope.register_outbox_consumer("search", 2)?;
                Ok("duplicate".to_string())
            })
            .unwrap_err(),
        KernelError::Conflict
    );

    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .execute_batch("DROP TABLE outbox_consumers")
        .unwrap();
    drop(connection);
    assert_eq!(
        store
            .commit(intent("register-io"), |envelope| {
                envelope.register_outbox_consumer("other", 3)?;
                Ok("unreachable".to_string())
            })
            .unwrap_err(),
        KernelError::Io
    );
}

#[test]
fn acknowledgements_use_commit_boundaries_through_commit_log_tip() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let first = store
        .commit(intent("multi"), |envelope| {
            envelope.insert_domain(domain(1))?;
            envelope.insert_domain(domain(2))?;
            Ok("two".to_string())
        })
        .unwrap()
        .commit_seq;
    let second = commit_domain(&store, 3);
    let registration = store
        .commit(intent("register"), |envelope| {
            assert_eq!(envelope.register_outbox_consumer("search", 10)?, 0);
            Ok("registered".to_string())
        })
        .unwrap()
        .commit_seq;
    let outbox_rows = inspect(directory.path())
        .query_row("SELECT COUNT(*) FROM outbox", [], |row| {
            row.get::<_, i64>(0)
        })
        .unwrap();

    store.acknowledge_outbox("search", first, 11).unwrap();
    store.acknowledge_outbox("search", first, 12).unwrap();
    store.acknowledge_outbox("search", second, 13).unwrap();
    let empty_commit = store
        .commit(intent("outbox-empty"), |_| Ok("empty".to_string()))
        .unwrap()
        .commit_seq;
    assert!(empty_commit > registration);
    store
        .acknowledge_outbox("search", empty_commit, 14)
        .unwrap();

    let connection = inspect(directory.path());
    assert_eq!(
        connection
            .query_row(
                "SELECT (SELECT MAX(commit_seq) FROM commit_log)-checkpoint_commit_seq
                 FROM outbox_consumers WHERE consumer_id='search'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM outbox", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        outbox_rows
    );
    drop(connection);
    assert_eq!(
        store.acknowledge_outbox("search", second, 15).unwrap_err(),
        KernelError::InvalidCheckpoint
    );
    assert_eq!(
        store
            .acknowledge_outbox("search", empty_commit + 1, 15)
            .unwrap_err(),
        KernelError::InvalidCheckpoint
    );
}

#[test]
fn slow_consumer_sets_commit_prune_horizon_and_registration_sees_oldest_retained_commit() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let first = commit_domain(&store, 1);
    let second = commit_domain(&store, 2);
    let third = commit_domain(&store, 3);
    for consumer in ["slow", "fast"] {
        store
            .commit(intent(&format!("register-{consumer}")), |envelope| {
                assert_eq!(envelope.register_outbox_consumer(consumer, 10)?, 0);
                Ok("registered".to_string())
            })
            .unwrap();
    }
    store.acknowledge_outbox("slow", first, 11).unwrap();
    store.acknowledge_outbox("fast", third, 11).unwrap();
    let receipt_before: (String, i64, Vec<u8>) = inspect(directory.path())
        .query_row(
            "SELECT operation_key,commit_seq,result_payload FROM operation_receipts
             WHERE operation_key='write-1'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();

    let result = store.prune_outbox().unwrap();
    assert_eq!(result.horizon, first);
    assert_eq!(result.deleted, 1);
    let connection = inspect(directory.path());
    assert_eq!(
        connection
            .query_row("SELECT MIN(commit_seq) FROM outbox", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        second
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT COUNT(*) FROM durable_text_redactions r
                 WHERE r.owner_kind='outbox' AND NOT EXISTS (
                     SELECT 1 FROM outbox o WHERE CAST(o.outbox_position AS TEXT)=r.owner_id
                 )",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT operation_key,commit_seq,result_payload FROM operation_receipts
                 WHERE operation_key='write-1'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap(),
        receipt_before
    );
    drop(connection);

    store
        .commit(intent("register-new"), |envelope| {
            assert_eq!(envelope.register_outbox_consumer("new", 12)?, second - 1);
            Ok("registered".to_string())
        })
        .unwrap();
}

/// A checkpoint above the tip is damage: no acknowledgement can store it. Every row and the audit of its text stay, also
/// where another consumer's checkpoint is a sound one below.
#[test]
fn a_checkpoint_above_the_tip_prunes_nothing() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("register"), |envelope| {
            envelope.insert_domain(domain(1))?;
            envelope.register_outbox_consumer("search", 10)?;
            envelope.register_outbox_consumer("sound", 10)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let tip = commit_domain(&store, 2);
    store.acknowledge_outbox("sound", tip, 11).unwrap();
    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    // An audit row of the first outbox row's text.
    connection
        .execute(
            "INSERT INTO durable_text_redactions(owner_kind,owner_id,field_name,detection_ordinal,
                 detector_id,secret_type,source_utf8_offset,source_utf8_length)
             SELECT 'outbox',CAST(MIN(outbox_position) AS TEXT),'payload',0,'fixture','fixture',0,1
             FROM outbox",
            [],
        )
        .unwrap();
    let rows = || -> (i64, i64) {
        connection
            .query_row(
                "SELECT (SELECT COUNT(*) FROM outbox),
                        (SELECT COUNT(*) FROM durable_text_redactions WHERE owner_kind='outbox')",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    };
    assert_eq!(rows(), (4, 1));
    connection
        .execute(
            "UPDATE outbox_consumers SET checkpoint_commit_seq=?1 WHERE consumer_id='search'",
            [tip + 1],
        )
        .unwrap();
    assert_eq!(
        store.prune_outbox().unwrap_err(),
        KernelError::InvalidCheckpoint
    );
    assert_eq!(rows(), (4, 1));
    // The next commit takes the checkpoint's number, and a checkpoint at the tip has read all.
    assert_eq!(commit_domain(&store, 3), tip + 1);
    store.acknowledge_outbox("sound", tip + 1, 12).unwrap();
    store.prune_outbox().unwrap();
    assert_eq!(rows(), (0, 0));
}

#[test]
fn empty_required_set_refuses_prune_and_empty_outbox_registration_uses_pre_registration_tip() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let tip = store
        .commit(intent("empty"), |_| Ok("empty".to_string()))
        .unwrap()
        .commit_seq;
    assert_eq!(
        store.prune_outbox().unwrap_err(),
        KernelError::NoRequiredConsumers
    );
    store
        .commit(intent("register"), |envelope| {
            assert_eq!(envelope.register_outbox_consumer("search", 10)?, tip);
            Ok("registered".to_string())
        })
        .unwrap();
}

#[test]
fn deregistration_uses_commit_tip_without_publication_and_abandonment_records_four_facts() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    commit_domain(&store, 1);
    let registration_tip = store
        .commit(intent("register-pending"), |envelope| {
            envelope.register_outbox_consumer("pending", 1)?;
            Ok("registered".to_string())
        })
        .unwrap()
        .commit_seq;
    assert_eq!(
        store
            .commit(intent("deregister-pending"), |envelope| {
                envelope.deregister_outbox_consumer("pending", 2)?;
                Ok("removed".to_string())
            })
            .unwrap_err(),
        KernelError::ConsumerPending
    );
    store
        .acknowledge_outbox("pending", registration_tip, 3)
        .unwrap();
    store
        .commit(intent("deregister-caught-up"), |envelope| {
            envelope.deregister_outbox_consumer("pending", 4)?;
            Ok("removed".to_string())
        })
        .unwrap();

    let abandoned_registration = store
        .commit(intent("register-abandoned"), |envelope| {
            envelope.register_outbox_consumer("abandoned", 5)?;
            Ok("registered".to_string())
        })
        .unwrap()
        .commit_seq;
    store
        .acknowledge_outbox("abandoned", abandoned_registration, 6)
        .unwrap();
    store
        .commit(intent("abandon"), |envelope| {
            envelope.abandon_outbox_consumer(
                "abandoned",
                kernel::ConsumerAbandonment {
                    operator_id: "operator-1".to_string(),
                    reason: "retired".to_string(),
                    abandoned_at: 42,
                    barrier_id: None,
                },
            )?;
            Ok("abandoned".to_string())
        })
        .unwrap();

    let connection = inspect(directory.path());
    let facts: (String, i64, String, i64) = connection
        .query_row(
            "SELECT consumer_id,last_checkpoint_commit_seq,operator_id,abandoned_at
             FROM consumer_abandonments",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(facts.0, "abandoned");
    assert!(facts.1 > 0);
    assert_eq!(facts.2, "operator-1");
    assert_eq!(facts.3, 42);
    let payload: String = connection
        .query_row(
            "SELECT CAST(payload AS TEXT) FROM change_event
             WHERE change_kind='consumer_abandon'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        payload.contains("\"consumer_id\":\"abandoned\""),
        "{payload}"
    );
    assert!(payload.contains(&format!("\"checkpoint_commit_seq\":{}", facts.1)));
    assert!(payload.contains("\"operator_id\":\"operator-1\""));
    assert!(payload.contains("\"abandoned_at\":42"));
}

#[test]
fn derived_projection_discard_preserves_exact_checkpoints_and_receipts() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let receipt = store
        .commit(intent("empty"), |_| Ok("caller-result".to_string()))
        .unwrap();
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("search", 7)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let before_checkpoint: (String, i64, i64) = inspect(directory.path())
        .query_row(
            "SELECT consumer_id,checkpoint_commit_seq,updated_at FROM outbox_consumers",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    let before_receipt: (String, String, i64, Vec<u8>) = inspect(directory.path())
        .query_row(
            "SELECT producer,operation_key,commit_seq,result_payload FROM operation_receipts
             WHERE operation_key='empty'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(receipt.result, "caller-result");
    drop(store);

    let connection = Connection::open(directory.path().join("kernel.sqlite")).unwrap();
    connection
        .pragma_update(None, "foreign_keys", "OFF")
        .unwrap();
    connection
        .execute(
            "INSERT INTO alignment_projection(
                 decision_id,observation_id,alignment_kind,built_through_commit_seq
             ) VALUES ('derived-decision','derived-observation','derived',1)",
            [],
        )
        .unwrap();
    drop(connection);
    let store = KernelStore::open(directory.path()).unwrap();
    // The parent split discard out of replace: an empty slice is invalid input, and
    // clear_alignment_projection is the discard path.
    assert_eq!(
        store.replace_alignment_projection(&[]).unwrap_err(),
        KernelError::InvalidInput
    );
    store.clear_alignment_projection(1).unwrap();
    let connection = inspect(directory.path());
    assert_eq!(
        connection
            .query_row(
                "SELECT consumer_id,checkpoint_commit_seq,updated_at FROM outbox_consumers",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap(),
        before_checkpoint
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT producer,operation_key,commit_seq,result_payload FROM operation_receipts
                 WHERE operation_key='empty'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap(),
        before_receipt
    );
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM alignment_projection", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0
    );
}

#[test]
fn publication_marks_rows_through_the_position_and_leaves_later_rows_unpublished() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    store
        .commit(intent("multi"), |envelope| {
            envelope.insert_domain(domain(1))?;
            envelope.insert_domain(domain(2))?;
            Ok("two".to_string())
        })
        .unwrap();
    commit_domain(&store, 3);

    store.mark_outbox_published_through(2, 7).unwrap();
    let connection = inspect(directory.path());
    let published = |connection: &Connection| -> Vec<(i64, Option<i64>)> {
        connection
            .prepare("SELECT outbox_position,published_at FROM outbox ORDER BY outbox_position")
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    };
    assert_eq!(
        published(&connection),
        vec![(1, Some(7)), (2, Some(7)), (3, None)]
    );

    // A later timestamp must not rewrite an already published row.
    store.mark_outbox_published_through(3, 9).unwrap();
    assert_eq!(
        published(&connection),
        vec![(1, Some(7)), (2, Some(7)), (3, Some(9))]
    );
    assert_eq!(
        connection
            .query_row(
                "SELECT published_through_position FROM outbox_publication WHERE id=0",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        3
    );
}

#[test]
fn publication_stays_idempotent_after_the_rows_are_pruned() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let first = store
        .commit(intent("multi"), |envelope| {
            envelope.insert_domain(domain(1))?;
            envelope.insert_domain(domain(2))?;
            Ok("two".to_string())
        })
        .unwrap()
        .commit_seq;
    let second = commit_domain(&store, 3);
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("search", 10)?;
            Ok("registered".to_string())
        })
        .unwrap();

    store.mark_outbox_published_through(2, 7).unwrap();
    store.acknowledge_outbox("search", first, 11).unwrap();
    assert_eq!(store.prune_outbox().unwrap().deleted, 2);

    // The publisher lost its acknowledgement round trip and repeats a position whose rows are gone.
    store.mark_outbox_published_through(2, 7).unwrap();
    assert_eq!(
        inspect(directory.path())
            .query_row("SELECT MIN(commit_seq) FROM outbox", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        second
    );
}

#[test]
fn a_consumer_id_that_redaction_rewrites_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    assert_eq!(
        store
            .commit(intent("register-secret"), |envelope| {
                envelope.register_outbox_consumer(&format!("search-{SECRET}"), 10)?;
                Ok("registered".to_string())
            })
            .unwrap_err(),
        KernelError::InvalidInput
    );
}

#[test]
fn one_snapshot_reports_the_tip_identity_and_checkpoint_that_separate_reads_report() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let budget = EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(20)),
        Arc::new(AtomicBool::new(false)),
    );
    commit_domain(&store, 1);
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("search", 10)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let inspected = inspect(directory.path());
    let marker: String = inspected
        .query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let snapshot = |consumer: &str| {
        let snapshot = store
            .capture_consumer_tip_within_budget(&budget, consumer)
            .unwrap();
        assert_eq!(snapshot.target, store.capture_commit_read_target().unwrap());
        assert_eq!(snapshot.database_incarnation_id, marker);
        assert_eq!(
            snapshot.consumer_checkpoint,
            store.outbox_consumer_checkpoint(consumer).unwrap()
        );
        snapshot
    };
    let registered = snapshot("search");
    assert!(registered.consumer_checkpoint.is_some());
    assert_eq!(snapshot("absent").consumer_checkpoint, None);

    let tip = commit_domain(&store, 2);
    assert!(snapshot("search").consumer_checkpoint < Some(tip));
    store.acknowledge_outbox("search", tip, 11).unwrap();
    let acknowledged = snapshot("search");
    assert_eq!(acknowledged.target.through_commit, tip);
    assert_eq!(acknowledged.consumer_checkpoint, Some(tip));

    for consumer in ["", "  ", &format!("search-{SECRET}")] {
        assert_eq!(
            store
                .capture_consumer_tip_within_budget(&budget, consumer)
                .unwrap_err(),
            KernelError::InvalidInput
        );
    }
    let spent = EvalBudget::new(Some(Instant::now()), Arc::new(AtomicBool::new(false)));
    assert_eq!(
        store
            .capture_consumer_tip_within_budget(&spent, "search")
            .unwrap_err(),
        KernelError::Deadline
    );
}

#[test]
fn a_retired_consumer_leaves_past_commits_after_its_certified_checkpoint() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    commit_domain(&store, 1);
    let registered = store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("retiring", 10)?;
            envelope.register_outbox_consumer("successor", 10)?;
            Ok("registered".to_string())
        })
        .unwrap()
        .commit_seq;
    store
        .acknowledge_outbox("retiring", registered, 11)
        .unwrap();
    let later = commit_domain(&store, 2);
    assert_eq!(
        store
            .commit(intent("retire-uncertified"), |envelope| {
                envelope.retire_outbox_consumer("retiring", later, 12)?;
                Ok("retired".to_string())
            })
            .unwrap_err(),
        KernelError::ConsumerPending,
        "a consumer below its certified checkpoint stays registered"
    );
    assert_eq!(
        store
            .commit(intent("deregister-behind"), |envelope| {
                envelope.deregister_outbox_consumer("retiring", 12)?;
                Ok("removed".to_string())
            })
            .unwrap_err(),
        KernelError::ConsumerPending
    );
    // The release is durable while its commit record's write fails, and neither it nor a consumer's absence or
    // presence, which prove its release or registration to a caller, is answered until the write passes.
    let retire = || {
        store.commit(intent("retire"), |envelope| {
            envelope.retire_outbox_consumer("retiring", registered, 13)?;
            Ok("retired".to_string())
        })
    };
    let budget = kernel::applicability::EvalBudget::unbounded();
    store.fail_commit_record_writes_for_test(true);
    assert_eq!(retire().unwrap_err(), KernelError::Io);
    for consumer in ["retiring", "successor"] {
        let checkpoint = store.outbox_consumer_checkpoint(consumer);
        assert_eq!(checkpoint, Err(KernelError::Io), "{consumer}");
        let snapshot = store.capture_consumer_tip_within_budget(&budget, consumer);
        assert_eq!(snapshot.map(drop), Err(KernelError::Io), "{consumer}");
    }
    store.fail_commit_record_writes_for_test(false);
    let combined = store.capture_consumer_tip_within_budget(&budget, "successor");
    assert!(combined.unwrap().consumer_checkpoint.is_some());
    let recorded = std::fs::read(directory.path().join("acknowledged-commits")).unwrap();
    let tip = store.tip().unwrap();
    let slot = [tip.to_le_bytes(), (!tip).to_le_bytes()].concat();
    let slots = [&recorded[..16], &recorded[16..]];
    assert!(
        slots.contains(&slot.as_slice()),
        "the read recorded the tip"
    );
    assert!(retire().unwrap().replayed);
    assert_eq!(store.outbox_consumer_checkpoint("retiring").unwrap(), None);
    let payload: String = inspect(directory.path())
        .query_row(
            "SELECT CAST(payload AS TEXT) FROM change_event
             WHERE change_kind='consumer_deregister' AND object_id='retiring'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        payload.contains(&format!("\"certified_through\":{registered}")),
        "the retirement audit records the certified checkpoint: {payload}"
    );
    assert!(
        payload.contains(&format!("\"checkpoint_commit_seq\":{later}")),
        "the retirement audit records the acknowledged tip: {payload}"
    );
    assert!(
        store.outbox_consumer_checkpoint("successor").unwrap() < Some(later),
        "the successor keeps the commits the retired consumer skipped"
    );
    assert_eq!(
        store
            .commit(intent("retire-absent"), |envelope| {
                envelope.retire_outbox_consumer("retiring", registered, 14)?;
                Ok("retired".to_string())
            })
            .unwrap_err(),
        KernelError::NotFound
    );
}

#[test]
fn a_negative_retirement_certificate_is_rejected_before_the_checkpoint_comparison() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    commit_domain(&store, 1);
    let registered = store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("retiring", 10)?;
            Ok("registered".to_string())
        })
        .unwrap()
        .commit_seq;
    store
        .acknowledge_outbox("retiring", registered, 11)
        .unwrap();
    assert_eq!(
        store
            .commit(intent("retire-negative"), |envelope| {
                envelope.retire_outbox_consumer("retiring", -1, 12)?;
                Ok("retired".to_string())
            })
            .unwrap_err(),
        KernelError::InvalidInput,
        "a negative certificate is an argument error, not a satisfied checkpoint"
    );
    assert_eq!(
        store.outbox_consumer_checkpoint("retiring").unwrap(),
        Some(registered),
        "the consumer stays registered at its checkpoint"
    );
}

#[test]
fn argument_validation_is_separate_from_checkpoint_rejection() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    commit_domain(&store, 1);
    for error in [
        store.acknowledge_outbox("", 0, 0).unwrap_err(),
        store.acknowledge_outbox("search", 0, -1).unwrap_err(),
        store.mark_outbox_published_through(0, 1).unwrap_err(),
        store.mark_outbox_published_through(1, -1).unwrap_err(),
    ] {
        assert_eq!(error, KernelError::InvalidInput);
    }
    assert_eq!(
        store.acknowledge_outbox("absent", 0, 1).unwrap_err(),
        KernelError::NotFound
    );
}

#[test]
fn every_outbox_and_retention_entry_point_checks_the_writer_fence() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    commit_domain(&store, 1);
    store
        .commit(intent("register"), |envelope| {
            envelope.register_outbox_consumer("search", 10)?;
            Ok("registered".to_string())
        })
        .unwrap();
    store.invalidate_writer_fence_for_test().unwrap();

    for error in [
        store.prune_outbox().unwrap_err(),
        store.acknowledge_outbox("search", 1, 11).unwrap_err(),
        store.mark_outbox_published_through(1, 1).unwrap_err(),
        store.run_staging_maintenance(1).unwrap_err(),
        store.abandon_expired_staging_runs(1).unwrap_err(),
        store.delete_aged_staging_runs(1).unwrap_err(),
    ] {
        assert_eq!(error, KernelError::FenceLost);
    }
}

#[test]
fn a_lookup_id_that_redaction_rewrites_cannot_alias_onto_another_consumer() {
    const AWS_KEY: &str = "AKIAQ7RSTUVWXYZ23456";
    const REPLACEMENT: &str = "<AWS_ACCESS_KEY_ID_REDACTED>";

    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let first = commit_domain(&store, 1);
    commit_domain(&store, 2);
    // The literal replacement survives redaction unchanged, so registration accepts it.
    store
        .commit(intent("register-literal"), |envelope| {
            envelope.register_outbox_consumer(REPLACEMENT, 10)?;
            Ok("registered".to_string())
        })
        .unwrap();

    // Redacting this id yields exactly the registered id, which would advance a consumer
    // that has read nothing and let prune_outbox delete rows it never consumed.
    assert_eq!(
        store.acknowledge_outbox(AWS_KEY, first, 11).unwrap_err(),
        KernelError::InvalidInput
    );
    assert_eq!(
        store
            .commit(intent("deregister-alias"), |envelope| {
                envelope.deregister_outbox_consumer(AWS_KEY, 12)?;
                Ok("deregistered".to_string())
            })
            .unwrap_err(),
        KernelError::InvalidInput
    );
    assert_eq!(
        inspect(directory.path())
            .query_row(
                "SELECT checkpoint_commit_seq FROM outbox_consumers WHERE consumer_id=?1",
                [REPLACEMENT],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
}

#[test]
fn pending_outbox_reads_unpublished_rows_in_order_with_commit_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    assert_eq!(
        store.pending_outbox(0).unwrap_err(),
        KernelError::InvalidInput
    );
    assert!(store.pending_outbox(8).unwrap().is_empty());

    let first = store
        .commit(intent("multi"), |envelope| {
            envelope.insert_domain(domain(1))?;
            envelope.insert_domain(domain(2))?;
            Ok("two".to_string())
        })
        .unwrap()
        .commit_seq;
    let second = commit_domain(&store, 3);

    let all = store.pending_outbox(8).unwrap();
    let shape: Vec<(i64, i64, i64, &str, bool)> = all
        .iter()
        .map(|entry| {
            (
                entry.outbox_position,
                entry.commit_seq,
                entry.ordinal,
                entry.object_id.as_str(),
                entry.commit_boundary,
            )
        })
        .collect();
    assert_eq!(
        shape,
        vec![
            (1, first, 0, "object-1", false),
            (2, first, 1, "object-2", true),
            (3, second, 0, "object-3", true),
        ]
    );
    assert!(
        all.iter()
            .all(|entry| entry.sensitivity == Sensitivity::Normal && entry.object_kind == "domain")
    );
    // The payload is the stored change-event document for the same row.
    let stored: Vec<u8> = inspect(directory.path())
        .query_row(
            "SELECT o.payload FROM outbox o WHERE o.outbox_position=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(all[0].payload, stored);
    assert!(!all[0].payload.is_empty());

    // A limit that cuts a commit short still tells the publisher where it may
    // checkpoint; the boundary is judged against every row, not the batch.
    let cut = store.pending_outbox(1).unwrap();
    assert_eq!(cut.len(), 1);
    assert!(!cut[0].commit_boundary, "position 1 is mid-commit");
    assert_eq!(
        store.mark_outbox_published_through(1, 5).unwrap_err(),
        KernelError::InvalidCheckpoint
    );

    // Publication through a boundary removes those rows from the pending set.
    store.mark_outbox_published_through(2, 7).unwrap();
    let rest = store.pending_outbox(8).unwrap();
    assert_eq!(
        rest.iter()
            .map(|entry| entry.outbox_position)
            .collect::<Vec<_>>(),
        vec![3]
    );
    store.mark_outbox_published_through(3, 9).unwrap();
    assert!(store.pending_outbox(8).unwrap().is_empty());
}
