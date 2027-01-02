use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        Arc, Barrier,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

#[path = "support/scan_audit.rs"]
mod scan_audit;

use cache_stability::{CoreState, DurabilityClass, FrozenUnit};
use context_core::redaction::RedactionErrorKind;
use memory_store::memory_capture::{CaptureEnqueue, CaptureSource, MAX_CAPTURE_ATTEMPTS};
use memory_store::{
    AuthoritySeedRow, Claim, DURABLE_WRITE_REGISTRY, FacadeMutationOutcome, LineageAnchor,
    LineageConstituent, LineageDescentDisposition, LineageDescentRequest, MemoryStore,
    MemoryStoreError, ModuleMeta, NoteEvaluationInput, NoteInput, NoteTransitionInput,
    NoteWriteInput, StoredHistorySegment, TailHygieneBaseline,
};
use rusqlite::{Connection, backup::Backup};
use scan_audit::{ScanAuditCounts, scan_audit_counts};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct Fixture {
    schema: String,
    content: Vec<ContentCase>,
}

#[derive(Deserialize)]
struct ContentCase {
    input: String,
    stored: String,
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("fixtures/durable-field-policy-v1.json")).unwrap()
}

/// `control` must occur in the stored bytes so an absence assertion cannot pass
/// without scanning them.
fn store_family_bytes(root: &std::path::Path, control: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for entry in std::fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("memory.sqlite")
            && entry.file_type().unwrap().is_file()
        {
            bytes.extend(std::fs::read(entry.path()).unwrap());
        }
    }
    assert!(!bytes.is_empty());
    assert!(
        bytes
            .windows(control.len())
            .any(|window| window == control.as_bytes()),
        "scan did not observe stored text, so an absence check would be vacuous"
    );
    bytes
}

#[test]
fn active_note_scan_audit_is_atomic_complete_and_opaque() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-scan-audit");
    let store = MemoryStore::open(&descriptor).unwrap();
    store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "plain content",
            surface_condition: Some("password=surface-secret"),
            anchor_block_id: Some("block-1"),
            now_ms: 1,
        })
        .unwrap();

    let note_audit = ScanAuditCounts {
        batches: 1,
        owner_scopes: 1,
        domain_owners: 1,
        field_scans: 3,
        owner_copies: 3,
        detections: 1,
    };
    assert_eq!(scan_audit_counts(temp.path()), note_audit);
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let ids = connection
        .prepare(
            "SELECT b.scan_batch_id,s.scan_id,o.owner_copy_id,o.field_id,s.finding_count
               FROM scan_batches b
               JOIN field_scans s USING(scan_batch_id)
               JOIN scan_owner_copies o USING(scan_id)
              ORDER BY o.field_id",
        )
        .unwrap()
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(
        ids.iter().map(|row| row.3.as_str()).collect::<Vec<_>>(),
        vec!["anchor_block_id", "content", "surface_condition"]
    );
    for (batch_id, scan_id, owner_copy_id, _, _) in &ids {
        for id in [batch_id, scan_id, owner_copy_id] {
            assert_eq!(id.len(), 32);
            assert!(id.bytes().all(|byte| byte.is_ascii_hexdigit()));
            assert!(!id.contains("project"));
            assert!(!id.contains("secret"));
        }
    }
    let private_owner_material: Vec<(String, String)> = connection
        .prepare(
            "SELECT scope_key,owner_key FROM scan_owner_scopes
             JOIN scan_domain_owners USING(owner_scope_id)",
        )
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(!private_owner_material.is_empty());
    for (scope_key, owner_key) in private_owner_material {
        for value in [scope_key, owner_key] {
            assert_eq!(value.len(), 64);
            assert!(value.bytes().all(|byte| byte.is_ascii_hexdigit()));
            assert!(!value.contains("project"));
            assert!(!value.contains("session"));
        }
    }
    assert_eq!(
        ids.iter().map(|row| row.4).collect::<Vec<_>>(),
        vec![0, 0, 1]
    );
    let family = store_family_bytes(temp.path(), "plain content");
    for forbidden in ["surface-secret", "password=surface-secret"] {
        assert!(
            !family
                .windows(forbidden.len())
                .any(|window| window == forbidden.as_bytes())
        );
    }
    // A detection row may carry only identity, ordinal, and bounded classifier metadata.
    // Any new column must be added here deliberately, so a byte offset, span length, or
    // matched text cannot appear under an unanticipated name.
    let columns = connection
        .prepare("PRAGMA table_info(scan_detections)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(
        columns,
        [
            "scan_id",
            "detection_ordinal",
            "exactness",
            "label_id",
            "span_kind",
            "action",
        ]
    );
    drop(connection);
    drop(store);
    let reopened = MemoryStore::open(&descriptor).unwrap();
    assert_eq!(scan_audit_counts(temp.path()), note_audit);
    drop(reopened);
}

#[test]
fn active_scan_audit_expires_with_its_session_note_owner() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-scan-retention");
    let store = MemoryStore::open(&descriptor).unwrap();
    store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "password=retained-secret",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    assert_eq!(
        scan_audit_counts(temp.path()),
        ScanAuditCounts {
            batches: 1,
            owner_scopes: 1,
            domain_owners: 1,
            field_scans: 1,
            owner_copies: 1,
            detections: 1,
        }
    );

    store.delete_session("session", "project").unwrap();

    assert_eq!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);

    store
        .append_history_segments(
            "source",
            &[StoredHistorySegment {
                sequence: 1,
                start_message: 1,
                end_message: 3,
                start_message_id: "m1#0".to_string(),
                end_message_id: "m3#0".to_string(),
                content: "copied password=history_segment-secret".to_string(),
                claims: vec![Claim {
                    key: "db.port".to_string(),
                    value: "5432".to_string(),
                    ordinal: 1,
                    anchor: Some("5432".to_string()),
                    said: None,
                }],
                ..StoredHistorySegment::default()
            }],
        )
        .unwrap();
    // The history_segment prepares session_id, start_message_id, end_message_id, title,
    // content, and the claim's key, value, anchor, and `key = value` pair as fields of
    // their own, never the claims JSON as one; only content carries a detection.
    assert_eq!(
        scan_audit_counts(temp.path()),
        ScanAuditCounts {
            batches: 1,
            owner_scopes: 1,
            domain_owners: 1,
            field_scans: 9,
            owner_copies: 9,
            detections: 1,
        }
    );
}

fn capture_source(message_id: &'static str) -> CaptureSource<'static> {
    CaptureSource {
        project: "/project",
        harness: "pi",
        session_id: "session",
        message_id,
        role: "user",
        text: "password=retained-secret. Use staging port 4321.",
    }
}

fn accepted_capture(result: CaptureEnqueue) -> String {
    match result {
        CaptureEnqueue::Accepted { job_id, .. } => job_id,
        other => panic!("capture source refused: {other:?}"),
    }
}

#[test]
fn active_scan_audit_expires_with_its_capture_source_text() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-capture-scan-retention");
    let store = MemoryStore::open(&descriptor).unwrap();

    let completed = accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-1"), 1)
            .unwrap(),
    );
    let completed_row = store.capture_row_for_test("/project", &completed);
    assert_ne!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);
    assert!(
        store
            .begin_memory_capture_attempt(completed_row, 0)
            .unwrap()
    );
    store.prepare_memory_capture(completed_row, "[]").unwrap();
    assert!(store.complete_memory_capture(completed_row, 7).unwrap());
    assert_eq!(
        scan_audit_counts(temp.path()),
        ScanAuditCounts::EMPTY,
        "a completed source releases its text and the scan audit of that text"
    );

    let abandoned = accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-2"), 2)
            .unwrap(),
    );
    let abandoned_row = store.capture_row_for_test("/project", &abandoned);
    assert_ne!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);
    for _ in 0..MAX_CAPTURE_ATTEMPTS {
        store
            .begin_memory_capture_attempt(abandoned_row, 0)
            .unwrap();
        store
            .fail_memory_capture(abandoned_row, "extraction_failed", 0, true, 50)
            .unwrap();
    }
    assert_eq!(
        store.memory_capture_status("/project").unwrap().pending,
        0,
        "the source must be abandoned before its audit is checked"
    );
    assert_eq!(
        scan_audit_counts(temp.path()),
        ScanAuditCounts::EMPTY,
        "an abandoned source releases its text and the scan audit of that text"
    );

    // A plan the Kernel keeps refusing is abandoned with its frozen output.
    let refused = accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-refused"), 3)
            .unwrap(),
    );
    let refused_row = store.capture_row_for_test("/project", &refused);
    let source_audit = scan_audit_counts(temp.path());
    assert_ne!(source_audit, ScanAuditCounts::EMPTY);
    store.begin_memory_capture_attempt(refused_row, 0).unwrap();
    store.prepare_memory_capture(refused_row, "[]").unwrap();
    assert_ne!(
        scan_audit_counts(temp.path()),
        source_audit,
        "the frozen output records its own audit"
    );
    let mut outcome = memory_store::memory_capture::CaptureRefusal::Retried;
    for attempts in 1..MAX_CAPTURE_ATTEMPTS {
        assert_eq!(
            outcome,
            memory_store::memory_capture::CaptureRefusal::Retried
        );
        outcome = store
            .refuse_memory_capture_commit(
                refused_row,
                ("[]", attempts),
                "kernel_write_refused",
                0,
                60,
            )
            .unwrap();
    }
    assert_eq!(
        outcome,
        memory_store::memory_capture::CaptureRefusal::Abandoned
    );
    assert_eq!(
        scan_audit_counts(temp.path()),
        ScanAuditCounts::EMPTY,
        "an abandoned refused plan releases the audits of its text and its frozen output"
    );

    // A deleted project's source goes with its frozen output, by the delete's own write.
    let deleted = accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-deleted"), 3)
            .unwrap(),
    );
    let deleted_row = store.capture_row_for_test("/project", &deleted);
    store.begin_memory_capture_attempt(deleted_row, 0).unwrap();
    store.prepare_memory_capture(deleted_row, "[]").unwrap();
    assert_ne!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let act = memory_store::memory_capture::OperatorAct::Delete;
    let abandoned = store.abandon_captures_of_project("/project", act, 4, deadline, &|| false);
    assert!(abandoned.unwrap());
    assert_eq!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);

    // No harness has asked this queue for work, so the source is kept for the 30 days. The same message is offered each
    // time, so the enqueue that drops the source stores nothing beside it. The last one prunes an hour after the one
    // before.
    let offer = |now_ms: i64| {
        store
            .enqueue_memory_capture(capture_source("native-waiting"), now_ms)
            .unwrap();
        scan_audit_counts(temp.path())
    };
    assert_ne!(offer(3), ScanAuditCounts::EMPTY);
    assert_ne!(offer(2_592_000_003), ScanAuditCounts::EMPTY);
    assert_eq!(
        offer(2_595_600_003),
        ScanAuditCounts::EMPTY,
        "an expired source releases its text and the scan audit of that text"
    );

    accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-3"), 3)
            .unwrap(),
    );
    assert_ne!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);
    store.delete_session("session", "/project").unwrap();
    assert_eq!(
        scan_audit_counts(temp.path()),
        ScanAuditCounts::EMPTY,
        "deleting the session removes the capture rows and their scan audit together"
    );
}

#[test]
fn reconciliation_retry_retires_the_frozen_output_audit_and_keeps_the_source_audit() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor =
        MemoryStore::test_descriptor(temp.path(), "production-capture-reconciliation-audit");
    let store = MemoryStore::open(&descriptor).unwrap();

    let job = accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-1"), 1)
            .unwrap(),
    );
    let job_row = store.capture_row_for_test("/project", &job);
    let source_audit = scan_audit_counts(temp.path());
    assert_ne!(source_audit, ScanAuditCounts::EMPTY);

    for attempt in 1..=3 {
        assert!(store.begin_memory_capture_attempt(job_row, 0).unwrap());
        store.prepare_memory_capture(job_row, "[]").unwrap();
        assert_ne!(
            scan_audit_counts(temp.path()),
            source_audit,
            "frozen output records its own audit"
        );
        store
            .retry_memory_capture_reconciliation(job_row, ("[]", attempt), 0, 50)
            .unwrap();
        assert_eq!(
            scan_audit_counts(temp.path()),
            source_audit,
            "clearing the frozen output retires its audit and keeps the source audit"
        );
    }

    store.prepare_memory_capture(job_row, "[]").unwrap();
    assert!(store.complete_memory_capture(job_row, 7).unwrap());
    assert_eq!(scan_audit_counts(temp.path()), ScanAuditCounts::EMPTY);
}

#[test]
fn prepare_that_loses_a_terminal_race_records_no_frozen_output_audit() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor =
        MemoryStore::test_descriptor(temp.path(), "production-capture-prepare-race-audit");
    let store = Arc::new(MemoryStore::open(&descriptor).unwrap());

    let job = accepted_capture(
        store
            .enqueue_memory_capture(capture_source("native-1"), 1)
            .unwrap(),
    );
    let job_row = store.capture_row_for_test("/project", &job);
    assert!(store.begin_memory_capture_attempt(job_row, 0).unwrap());
    let before = scan_audit_counts(temp.path());

    // Hold SQLite's write lock so the prepare's preliminary read sees a pending
    // row, then its fenced write waits behind a deletion of that row.
    let mut blocker = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let deletion = blocker
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    deletion
        .execute("DELETE FROM memory_capture_jobs WHERE job_id=?1", [&job])
        .unwrap();
    // The worker takes the row read above: looked up behind the deletion's
    // commit it would be gone, and the lookup panics on a missing row.
    let prepared = std::thread::scope(|scope| {
        let worker = scope.spawn(|| store.prepare_memory_capture(job_row, "[]"));
        std::thread::sleep(Duration::from_millis(500));
        deletion.commit().unwrap();
        worker.join().unwrap()
    });
    assert_eq!(prepared.unwrap(), None);

    assert_eq!(
        scan_audit_counts(temp.path()),
        before,
        "output that was never stored must not leave an audit behind"
    );
}

#[test]
fn active_scan_audit_survives_until_its_last_owner_expires() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-scan-shared-retention");
    let store = MemoryStore::open(&descriptor).unwrap();
    let note_id = store
        .seed_authority_rows(
            "store-uuid",
            "project",
            "notes",
            &[AuthoritySeedRow {
                source_row_id: 1,
                snapshot: json!({
                    "id": 1,
                    "project_path": "project",
                    "session_id": "source-session",
                    "content": "plain note",
                    "status": "ready"
                }),
            }],
        )
        .unwrap()[0];
    store
        .claim_note_delivery("project", "delivery-session", "fingerprint", "pass", 2)
        .unwrap();

    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let batch_id: String = connection
        .query_row(
            "SELECT b.scan_batch_id
               FROM scan_batches b
               JOIN field_scans s USING (scan_batch_id)
               JOIN scan_owner_copies c USING (scan_id)
              WHERE b.owner_kind = 'notes'
              GROUP BY b.scan_batch_id
             HAVING COUNT(DISTINCT c.domain_owner_id) = 2
              LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    drop(connection);

    store.delete_session("delivery-session", "project").unwrap();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let remaining_owners: i64 = connection
        .query_row(
            "SELECT COUNT(DISTINCT c.domain_owner_id)
               FROM field_scans s
               JOIN scan_owner_copies c USING (scan_id)
              WHERE s.scan_batch_id = ?1",
            [&batch_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(remaining_owners, 1);
    drop(connection);

    assert_eq!(
        store
            .read_project_notes("project", None, &["surfacing"], 10, 0)
            .unwrap()[0]
            .id,
        note_id
    );
    store
        .authority_begin_prepare("store-uuid", "project", "notes")
        .unwrap();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let retained: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM scan_batches WHERE scan_batch_id = ?1",
            [&batch_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(retained, 0);
}

#[test]
fn lineage_copy_links_source_scans_without_rescanning_and_survives_source_deletion() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-lineage-scan-links");
    let store = MemoryStore::open(&descriptor).unwrap();
    store
        .commit(
            "source",
            None,
            &CoreState {
                boundary_id: "password=lineage-secret".to_string(),
                ..CoreState::empty()
            },
            &ModuleMeta {
                initialized: true,
                newest_live_ordinal: 3,
                coverage_ordinal: Some(3),
                ..ModuleMeta::default()
            },
        )
        .unwrap();

    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let source_scan_ids = connection
        .prepare(
            "SELECT DISTINCT copies.scan_id
               FROM scan_owner_copies copies
               JOIN scan_domain_owners owners USING(domain_owner_id)
               JOIN scan_owner_scopes scopes USING(owner_scope_id)
              WHERE scopes.scope_kind='session'",
        )
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<BTreeSet<_>>>()
        .unwrap();
    assert!(!source_scan_ids.is_empty());
    // Descent scans the target metadata it writes, so total scans grow; the source's
    // password detection must not be rescanned.
    let secret_scans = |connection: &Connection| -> i64 {
        connection
            .query_row(
                "SELECT COUNT(DISTINCT scan_id) FROM scan_detections
                  WHERE label_id='password'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    let secret_scans_before = secret_scans(&connection);
    assert!(secret_scans_before > 0);
    drop(connection);

    let constituents = [LineageConstituent {
        prior_key: "source".to_string(),
        new_key: "target".to_string(),
        epoch: 1,
    }];
    let anchor = LineageAnchor {
        block_id: "summary#1".to_string(),
        message_id: "summary".to_string(),
        content_hash: "abc123".to_string(),
        ordinal: 1,
    };
    let outcome = store
        .descend_lineage(LineageDescentRequest {
            project_root: None,
            target_key: "target",
            expected_target_row_version: None,
            edge_id: 1,
            prior_key: "source",
            prior_epoch: 0,
            new_epoch: 1,
            constituents: &constituents,
            compaction_observed: true,
            anchor: Some(&anchor),
            now_ms: 2,
            knows_shape: &|_| true,
            first_marks: None,
        })
        .unwrap();
    assert_eq!(outcome.disposition, LineageDescentDisposition::Descended);

    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    assert_eq!(
        secret_scans(&connection),
        secret_scans_before,
        "lineage copy rescanned the source instead of linking its scans"
    );
    for scan_id in &source_scan_ids {
        let owner_count: i64 = connection
            .query_row(
                "SELECT COUNT(DISTINCT domain_owner_id)
                   FROM scan_owner_copies WHERE scan_id=?1",
                [scan_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(owner_count, 2, "source scan was not linked to target");
    }
    drop(connection);

    store.delete_session("source", "project").unwrap();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    for scan_id in source_scan_ids {
        let retained: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM field_scans WHERE scan_id=?1",
                [scan_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(retained, 1, "target did not retain linked source scan");
    }
}

#[test]
fn sqlite_online_backup_preserves_active_scan_audit_rows() {
    let source = tempfile::tempdir().unwrap();
    let source_descriptor = MemoryStore::test_descriptor(source.path(), "production-scan-backup");
    let store = MemoryStore::open(&source_descriptor).unwrap();
    store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "password=backup-secret",
            surface_condition: Some("plain condition"),
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    let expected = scan_audit_counts(source.path());
    drop(store);

    let restored = tempfile::tempdir().unwrap();
    let source_connection = Connection::open(source.path().join("memory.sqlite")).unwrap();
    let mut restored_connection = Connection::open(restored.path().join("memory.sqlite")).unwrap();
    {
        let backup = Backup::new(&source_connection, &mut restored_connection).unwrap();
        backup
            .run_to_completion(64, Duration::from_millis(1), None)
            .unwrap();
    }
    drop(restored_connection);
    drop(source_connection);

    let restored_descriptor =
        MemoryStore::test_descriptor(restored.path(), "production-scan-restore");
    let restored_store = MemoryStore::open(&restored_descriptor).unwrap();
    assert_eq!(scan_audit_counts(restored.path()), expected);
    assert_eq!(
        restored_store
            .read_notes("project", "session", 10, 0)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn concurrent_facade_duplicate_persists_one_active_scan_batch() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-scan-concurrent");
    let store = Arc::new(MemoryStore::open(&descriptor).unwrap());
    let start = Arc::new(Barrier::new(3));
    let invoked = Arc::new(AtomicUsize::new(0));
    let mut workers = Vec::new();
    for _ in 0..2 {
        let store = Arc::clone(&store);
        let start = Arc::clone(&start);
        let invoked = Arc::clone(&invoked);
        workers.push(std::thread::spawn(move || {
            start.wait();
            store
                .with_facade_command(
                    "route",
                    "project",
                    "notes",
                    "scope",
                    "tool",
                    "write",
                    Some("same-command"),
                    |_| {
                        invoked.fetch_add(1, Ordering::SeqCst);
                        Ok(br#"{"result":"plain"}"#.to_vec())
                    },
                )
                .unwrap()
        }));
    }
    start.wait();
    let outcomes = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(invoked.load(Ordering::SeqCst), 1);
    assert_eq!(
        outcomes
            .iter()
            .filter(|outcome| matches!(outcome, FacadeMutationOutcome::Applied(_)))
            .count(),
        1
    );
    assert_eq!(scan_audit_counts(temp.path()).batches, 1);
}

/// `every_durable_write_family_is_declared_once_with_a_distinct_owner_kind` owns declaration completeness.
#[test]
fn durable_write_registry_references_real_bindings_and_checked_tests() {
    let store_source = include_str!("../src/lib.rs");
    assert!(!store_source.contains("PreparedWrite::new(\""));

    // The module half of `<module>::<fn>` must resolve to one of these sources, so a
    // same-named function in an unrelated file cannot satisfy the entry.
    let sources: BTreeMap<&str, &str> = BTreeMap::from([
        (
            "production_redaction",
            include_str!("production_redaction.rs"),
        ),
        ("lib", store_source),
        (
            "memory_reviewer_jobs",
            include_str!("memory_reviewer_jobs.rs"),
        ),
        (
            "contradiction_candidates",
            include_str!("contradiction_candidates.rs"),
        ),
        (
            "memory_capture::tests",
            include_str!("../src/memory_capture.rs"),
        ),
        // Kernel oracles live in the extracted crate; the registry still names them.
        (
            "kernel_redaction",
            include_str!("../../kernel/tests/kernel_redaction.rs"),
        ),
        (
            "kernel_envelope",
            include_str!("../../kernel/tests/kernel_envelope.rs"),
        ),
        (
            "kernel_outbox",
            include_str!("../../kernel/tests/kernel_outbox.rs"),
        ),
        (
            "kernel_schema",
            include_str!("../../kernel/tests/kernel_schema.rs"),
        ),
    ]);
    for entry in DURABLE_WRITE_REGISTRY {
        let (module, test_name) = entry
            .test
            .rsplit_once("::")
            .unwrap_or_else(|| panic!("{:?} test {} is not module::fn", entry.family, entry.test));
        let source = sources.get(module).unwrap_or_else(|| {
            panic!(
                "{:?} references module {module}, which is not a checked test source",
                entry.family
            )
        });
        let signature = format!("fn {test_name}(");
        let position = source.find(&signature).unwrap_or_else(|| {
            panic!(
                "{:?} references missing function {}",
                entry.family, entry.test
            )
        });
        let preceding = &source[position.saturating_sub(256)..position];
        let attributes = preceding
            .rsplit_once("#[test]")
            .map(|(_, attributes)| attributes)
            .unwrap_or_else(|| {
                panic!(
                    "{:?} references {} which is not a #[test] function",
                    entry.family, entry.test
                )
            });
        assert!(
            !attributes.contains('}') && !attributes.contains("fn "),
            "{:?} references {} but the nearest #[test] belongs to another item",
            entry.family,
            entry.test
        );
        assert!(
            !attributes.contains("ignore"),
            "{:?} references {} which is ignored and never runs",
            entry.family,
            entry.test
        );
    }
}

/// The `meta` column's and the `block_identities` rows' byte and receipt contract: clean
/// values are stored as their serialization byte for byte with no detection recorded; a
/// secret planted in a nested map's value is substituted and recorded as exactly one
/// detection on its field's scan; a secret planted in a nested map's key is refused with no
/// row and no receipt, even when an earlier value in the same document carried a detection.
#[test]
fn cache_state_meta_is_stored_byte_identical_when_clean_and_scanned_to_every_nested_key() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-meta");
    let store = MemoryStore::open(&descriptor).unwrap();
    let stored_meta = |session: &str| -> String {
        let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
        connection
            .query_row(
                "SELECT meta FROM cache_state WHERE session_id = ?1",
                [session],
                |row| row.get(0),
            )
            .unwrap()
    };
    let stored_identities = |session: &str| -> String {
        let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
        connection
            .query_row(
                "SELECT identities FROM block_identities WHERE session_id = ?1 AND mid = 'mid-1'",
                [session],
                |row| row.get(0),
            )
            .unwrap()
    };
    let finding_counts = |connection: &Connection, field: &str| -> Vec<i64> {
        connection
            .prepare(
                "SELECT finding_count FROM field_scans WHERE scan_id IN \
                 (SELECT scan_id FROM scan_owner_copies WHERE field_id = ?1) \
                 ORDER BY finding_count",
            )
            .unwrap()
            .query_map([field], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let identity = |kind_tag: &str| {
        vec![memory_store::BlockIdentity {
            kind_tag: kind_tag.to_string(),
            byte_fingerprint: "fp".to_string(),
            ..Default::default()
        }]
    };

    let identities = |entries: &[(&str, &str)]| memory_store::BlockIdentityDelta {
        upserts: entries
            .iter()
            .map(|(mid, kind_tag)| (mid.to_string(), identity(kind_tag)))
            .collect(),
        ..memory_store::BlockIdentityDelta::default()
    };
    let clean = ModuleMeta {
        last_render_config: "render-v1".to_string(),
        ..ModuleMeta::default()
    };
    store
        .commit_with_block_identities_for_test(
            "clean",
            None,
            &CoreState::empty(),
            &clean,
            &identities(&[("mid-1", "text")]),
        )
        .unwrap();
    assert_eq!(
        stored_meta("clean"),
        serde_json::to_string(&clean).unwrap(),
        "clean meta is stored as its serialization, byte for byte"
    );
    assert_eq!(
        stored_identities("clean"),
        serde_json::to_string(&identity("text")).unwrap(),
        "a clean identity row is stored as its serialization, byte for byte"
    );
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    assert_eq!(
        finding_counts(&connection, "meta"),
        [0],
        "clean meta records one receipt with no finding"
    );
    assert_eq!(
        finding_counts(&connection, "block_identities"),
        [0],
        "clean identities record one receipt with no finding"
    );
    drop(connection);

    // A secret under a nested map value is substituted and recorded.
    let planted = ModuleMeta {
        shadow_acked_watermarks: json!({ "note": "password=planted-secret" }),
        ..ModuleMeta::default()
    };
    store
        .commit_with_block_identities_for_test(
            "planted",
            None,
            &CoreState::empty(),
            &planted,
            &identities(&[("mid-1", "password=planted-secret")]),
        )
        .unwrap();
    for stored in [stored_meta("planted"), stored_identities("planted")] {
        assert!(!stored.contains("planted-secret"), "{stored}");
        assert!(stored.contains("password=<REDACTED:password>"), "{stored}");
    }
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    for field in ["meta", "block_identities"] {
        assert_eq!(
            finding_counts(&connection, field),
            [0, 1],
            "the substitution left exactly one finding on the planted {field} scan"
        );
    }
    drop(connection);

    let keyed_meta = ModuleMeta {
        shadow_acked_watermarks: json!({ "a-note": "password=earlier-value", "password=key-secret": 1 }),
        ..ModuleMeta::default()
    };
    let keyed_identities = identities(&[
        ("a-mid", "password=earlier-value"),
        ("password=key-secret", "text"),
    ]);
    for (keyed, delta) in [
        (keyed_meta, memory_store::BlockIdentityDelta::default()),
        (ModuleMeta::default(), keyed_identities),
    ] {
        let audit_before_refusal = scan_audit_counts(temp.path());
        let refused = store
            .commit_with_block_identities_for_test(
                "keyed",
                None,
                &CoreState::empty(),
                &keyed,
                &delta,
            )
            .unwrap_err();
        assert!(
            matches!(refused, memory_store::MemoryStoreError::Redaction(_)),
            "{refused:?}"
        );
        let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
        let keyed_rows: i64 = connection
            .query_row(
                "SELECT (SELECT COUNT(*) FROM cache_state WHERE session_id = 'keyed')
                      + (SELECT COUNT(*) FROM block_identities WHERE session_id = 'keyed')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(keyed_rows, 0, "a refused commit stores nothing");
        assert_eq!(
            scan_audit_counts(temp.path()),
            audit_before_refusal,
            "a refused commit leaves every scan-audit table unchanged, so the detection \
             gathered before the refusal was discarded with the write"
        );
    }
}

/// A secret-bearing summarizer detail committed through `commit` is stored within its bound,
/// stable under both redactors, and its detection is recorded on the field's own receipt.
#[test]
fn a_secret_bearing_summarizer_detail_is_stored_within_its_bound_with_its_detection_recorded() {
    use context_core::redaction::{redact_durable_text, redact_transaction_durable_text};
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-detail");
    let store = MemoryStore::open(&descriptor).unwrap();
    let detail = "password=abc next ".repeat(28);
    assert!(memory_store::serialized_str_len(&detail) <= memory_store::MAX_SUMMARIZER_DETAIL_BYTES);
    assert!(
        memory_store::serialized_str_len(&redact_durable_text(&detail).text)
            > memory_store::MAX_SUMMARIZER_DETAIL_BYTES
    );
    let mut meta = ModuleMeta::default();
    meta.history_summarizer.last_failure = Some(detail);
    store
        .commit("detail", None, &CoreState::empty(), &meta)
        .unwrap();
    let stored = store
        .load("detail")
        .unwrap()
        .meta
        .history_summarizer
        .last_failure
        .expect("the detail is stored");
    assert!(stored.contains("<REDACTED:password>"), "{stored}");
    assert!(!stored.contains("abc"), "{stored}");
    assert!(
        memory_store::serialized_str_len(&stored) <= memory_store::MAX_SUMMARIZER_DETAIL_BYTES,
        "{}",
        stored.len()
    );
    assert_eq!(redact_durable_text(&stored).text, stored);
    assert_eq!(redact_transaction_durable_text(&stored).text, stored);
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let findings: Vec<i64> = connection
        .prepare(
            "SELECT finding_count FROM field_scans WHERE scan_id IN \
             (SELECT scan_id FROM scan_owner_copies WHERE field_id = 'last_failure')",
        )
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(
        findings.iter().any(|count| *count >= 1),
        "the detail's receipt records its detection: {findings:?}"
    );
}

#[test]
fn cache_state_redacts_payloads_preserves_existing_ids_and_rejects_integrity() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-cache-state");
    let store = MemoryStore::open(&descriptor).unwrap();
    let core = CoreState {
        version: 1,
        boundary_id: "boundary".to_string(),
        frozen_units: vec![FrozenUnit {
            key: "unit".to_string(),
            kind: "drop".to_string(),
            frozen_payload: "password=payload-secret".to_string(),
            durability_class: DurabilityClass::Episode,
            reset_rule: "run_started".to_string(),
        }],
        ..CoreState::empty()
    };
    store
        .commit("session", None, &core, &ModuleMeta::default())
        .unwrap();
    let loaded = store.load("session").unwrap();
    assert_eq!(
        loaded.core.frozen_units[0].frozen_payload,
        "password=<REDACTED:password>"
    );

    // Redacting a persisted boundary ID would collapse distinct legacy boundaries onto one
    // placeholder, so an existing row's boundary must round-trip verbatim.
    let mut existing_identity = core;
    existing_identity.boundary_id = "password=legacy-boundary".to_string();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO cache_state(session_id, row_version, core_state, meta)
             VALUES (?1, 0, ?2, ?3)",
            rusqlite::params![
                "existing-identity",
                serde_json::to_string(&existing_identity).unwrap(),
                serde_json::to_string(&ModuleMeta::default()).unwrap()
            ],
        )
        .unwrap();
    drop(connection);
    store
        .commit(
            "existing-identity",
            Some(0),
            &existing_identity,
            &ModuleMeta::default(),
        )
        .unwrap();
    assert_eq!(
        store.load("existing-identity").unwrap().core.boundary_id,
        "password=legacy-boundary"
    );

    let error = store
        .commit(
            "password=new-session",
            None,
            &CoreState::empty(),
            &ModuleMeta::default(),
        )
        .unwrap_err();
    assert!(
        matches!(error, memory_store::MemoryStoreError::Redaction(_)),
        "{error:?}"
    );
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO cache_state(session_id, row_version, core_state, meta)
             VALUES (?1, 0, ?2, ?3)",
            rusqlite::params![
                "password=legacy-session",
                serde_json::to_string(&CoreState::empty()).unwrap(),
                serde_json::to_string(&ModuleMeta::default()).unwrap()
            ],
        )
        .unwrap();
    drop(connection);
    store
        .commit(
            "password=legacy-session",
            Some(0),
            &CoreState::empty(),
            &ModuleMeta::default(),
        )
        .unwrap();

    let meta = ModuleMeta {
        tail_hygiene_baseline: Some(TailHygieneBaseline {
            content_signature: "password=signature-secret".to_string(),
            ..TailHygieneBaseline::default()
        }),
        ..ModuleMeta::default()
    };
    let error = store
        .commit("rejected", None, &CoreState::empty(), &meta)
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));
    assert!(!error.to_string().contains("signature-secret"));
    assert!(store.load("rejected").unwrap().row_version.is_none());
}

#[test]
fn transform_diagnostics_redact_before_persistence() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-diagnostic");
    let store = MemoryStore::open(&descriptor).unwrap();
    store
        .trace_pass_rejected("session", "password=trace-secret", 1)
        .unwrap();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let stored: String = connection
        .query_row("SELECT last_reject_error FROM pass_trace", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(stored, "password=<REDACTED:password>");
}

#[test]
fn authority_routes_reject_new_secret_identities_and_preserve_exact_existing_bindings() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor =
        MemoryStore::test_descriptor(temp.path(), "production-redaction-authority-route");
    let store = MemoryStore::open(&descriptor).unwrap();

    let error = store
        .bind_authority_route("store", "project", "password=new-route")
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));

    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO authority(context_store_uuid, project, domain, state)
             VALUES (?1, ?2, 'notes', 'TS')",
            ["password=legacy-store", "password=legacy-project"],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO authority_route_bindings(route_project_root, context_store_uuid, project)
             VALUES (?1, ?2, ?3)",
            [
                "password=legacy-route",
                "password=legacy-store",
                "password=legacy-project",
            ],
        )
        .unwrap();
    drop(connection);

    store
        .bind_authority_route(
            "password=legacy-store",
            "password=legacy-project",
            "password=legacy-route",
        )
        .unwrap();
}

#[test]
fn workspace_member_seed_redacts_share_categories_and_rejects_secret_identities() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-workspace");
    let store = MemoryStore::open(&descriptor).unwrap();

    store
        .seed_workspace_member(
            "workspace",
            "project",
            r#"["CONSTRAINTS","password=share-secret"]"#,
        )
        .unwrap();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let (share_categories, members): (String, i64) = connection
        .query_row(
            "SELECT share_categories,
                    (SELECT COUNT(*) FROM workspace_members)
               FROM workspaces WHERE name = 'workspace'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(share_categories.contains("CONSTRAINTS"));
    assert!(
        share_categories.contains("<REDACTED:"),
        "{share_categories}"
    );
    assert!(!share_categories.contains("share-secret"));
    assert_eq!(members, 1);
    let seeded_audit = ScanAuditCounts {
        batches: 1,
        owner_scopes: 1,
        domain_owners: 1,
        field_scans: 3,
        owner_copies: 3,
        detections: 1,
    };
    assert_eq!(scan_audit_counts(temp.path()), seeded_audit);
    drop(connection);

    for (workspace, project_path) in [
        ("password=workspace-secret", "project"),
        ("other-workspace", "password=path-secret"),
    ] {
        let error = store
            .seed_workspace_member(workspace, project_path, "[]")
            .unwrap_err();
        assert!(
            matches!(
                error,
                MemoryStoreError::Redaction(RedactionErrorKind::SecretDetected)
            ),
            "{error:?}"
        );
        assert!(!error.to_string().contains("secret"));
    }
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let (workspaces, members): (i64, i64) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM workspaces),
                    (SELECT COUNT(*) FROM workspace_members)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((workspaces, members), (1, 1));
    assert_eq!(scan_audit_counts(temp.path()), seeded_audit);
    let family = store_family_bytes(temp.path(), "CONSTRAINTS");
    for forbidden in ["share-secret", "workspace-secret", "path-secret"] {
        assert!(
            !family
                .windows(forbidden.len())
                .any(|window| window == forbidden.as_bytes())
        );
    }
}

#[test]
fn authority_creation_and_checksums_reject_secret_material() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-authority");
    let store = MemoryStore::open(&descriptor).unwrap();

    let error = store
        .authority_begin_prepare("password=store-secret", "project", "notes")
        .unwrap_err();
    assert!(
        matches!(error, memory_store::MemoryStoreError::Redaction(_)),
        "{error:?}"
    );
    assert!(
        store
            .authority_status("password=store-secret", "project", "notes")
            .unwrap()
            .is_none()
    );

    let preparing = store
        .authority_begin_prepare("0123456789abcdef0123456789abcdef", "project", "notes")
        .unwrap();
    let error = store
        .authority_verify_prepare(
            "0123456789abcdef0123456789abcdef",
            "project",
            "notes",
            preparing.generation,
            "password=checksum-secret",
            "clean-checksum",
        )
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));
    assert!(!error.to_string().contains("checksum-secret"));

    let ready = store
        .authority_begin_prepare("legacy-store", "legacy-project", "notes")
        .unwrap();
    store
        .authority_finish_prepare(
            "legacy-store",
            "legacy-project",
            "notes",
            ready.generation,
            "hash",
            "hash",
            true,
        )
        .unwrap();
    store
        .authority_begin_drain(
            "legacy-store",
            "legacy-project",
            "notes",
            "clean-lease",
            100,
            0,
        )
        .unwrap();
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    connection
        .execute(
            "UPDATE authority SET coordinator_lease = 'password=legacy-lease'
              WHERE context_store_uuid = 'legacy-store' AND project = 'legacy-project'
                AND domain = 'notes'",
            [],
        )
        .unwrap();
    drop(connection);
    store
        .authority_begin_drain(
            "legacy-store",
            "legacy-project",
            "notes",
            "password=legacy-lease",
            200,
            0,
        )
        .unwrap();
    let error = store
        .authority_begin_drain(
            "legacy-store",
            "legacy-project",
            "notes",
            "password=new-lease",
            300,
            0,
        )
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));
}

#[test]
fn note_fields_follow_content_and_integrity_policy() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-note-fields");
    let store = MemoryStore::open(&descriptor).unwrap();
    let note = store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "ordinary",
            surface_condition: Some("password=condition-secret"),
            anchor_block_id: Some("anchor"),
            now_ms: 1,
        })
        .unwrap();
    assert_eq!(
        note.surface_condition.as_deref(),
        Some("password=<REDACTED:password>")
    );

    let error = store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "ordinary",
            surface_condition: None,
            anchor_block_id: Some("password=anchor-secret"),
            now_ms: 2,
        })
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));
    assert!(!error.to_string().contains("anchor-secret"));

    let error = store
        .insert_project_note(NoteWriteInput {
            project_path: "project",
            route_project_root: None,
            session_id: Some("session"),
            content: "ordinary",
            surface_condition: None,
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: Some("password=provider-secret"),
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: 3,
        })
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));
    assert!(!error.to_string().contains("provider-secret"));
}

#[test]
fn active_note_writes_redact_before_persistence() {
    let fixture = fixture();
    assert_eq!(fixture.schema, "eidnara.durable-field-policy/v1");
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-note");
    let store = MemoryStore::open(&descriptor).unwrap();

    for (index, case) in fixture.content.iter().enumerate() {
        let session = format!("session-{index}");
        store
            .insert_note(NoteInput {
                project_path: "project",
                route_project_root: None,
                session_id: &session,
                content: &case.input,
                surface_condition: None,
                anchor_block_id: None,
                now_ms: index as i64,
            })
            .unwrap();
        let notes = store.read_notes("project", &session, 10, 0).unwrap();
        assert_eq!(notes[0].content, case.stored);
    }
}

#[test]
fn a_provider_rule_detection_persists_its_label_in_scan_detections() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-provider-label");
    let store = MemoryStore::open(&descriptor).unwrap();
    // Assembled at runtime so the fixture carries no credential-shaped literal for a
    // repository secret scanner to flag; the value the redactor sees is unchanged.
    let credential = format!(
        "xoxb-{}-{}-{}",
        "123456789012", "1234567890123", "abcdefghijklmnopqrstuvwx"
    );
    let content = format!("deploy token {credential} rotated");

    store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: &content,
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();

    let notes = store.read_notes("project", "session", 10, 0).unwrap();
    assert_eq!(notes.len(), 1);
    assert!(
        !notes[0].content.contains(&credential),
        "the credential must not persist: {}",
        notes[0].content
    );
    assert!(notes[0].content.contains("<SLACK_TOKEN_REDACTED>"));

    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let labels = connection
        .prepare("SELECT DISTINCT label_id FROM scan_detections ORDER BY label_id")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert_eq!(labels, vec!["slack_token".to_string()]);
}

/// A vendor's token that a user names in a sentence never reaches the capture
/// queue, whose text a pasted row stores as it stands: not with a mark behind it,
/// and not beside words that clear a finding of the corpus rules. The audit names
/// the vendor.
#[test]
fn a_captured_message_stores_no_vendor_token() {
    let body = "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc6Hd0J";
    for (token, marker, label) in [
        (
            format!("ya29.a0AfH6SMB{body}"),
            "<GOOGLE_OAUTH_TOKEN_REDACTED>",
            "google_oauth_token",
        ),
        (
            format!("glpat-{body}.01.0a1bcdefg"),
            "<GITLAB_TOKEN_REDACTED>",
            "gitlab_token",
        ),
        (
            format!("gldt-{}", &body[..20]),
            "<GITLAB_TOKEN_REDACTED>",
            "gitlab_token",
        ),
        (
            ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat(),
            "<NPM_TOKEN_REDACTED>",
            "npm_token",
        ),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(temp.path(), "production-capture-token");
        let store = MemoryStore::open(&descriptor).unwrap();
        let message = |token: &str| {
            format!(
                "Our test token is {token}, please rotate it on Friday (the old one was {token}). Not {token}."
            )
        };
        accepted_capture(
            store
                .enqueue_memory_capture(
                    CaptureSource {
                        text: &message(&token),
                        ..capture_source("native-1")
                    },
                    1,
                )
                .unwrap(),
        );
        let queued = store.pending_memory_captures("/project", "pi", 1).unwrap();
        assert_eq!(queued[0].text, message(marker));
        let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
        let labels = connection
            .prepare("SELECT DISTINCT label_id FROM scan_detections")
            .unwrap()
            .query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert_eq!(labels, [label]);
    }
}

#[test]
fn transaction_produced_facade_text_is_redacted_and_bounded() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-facade");
    let store = MemoryStore::open(&descriptor).unwrap();
    let outcome = store
        .with_facade_command(
            "route",
            "project",
            "notes",
            "scope",
            "tool",
            "write",
            Some("command-1"),
            |_| Ok(br#"{"result":"password=hunter-two"}"#.to_vec()),
        )
        .unwrap();
    let FacadeMutationOutcome::Applied(response) = outcome else {
        panic!("first facade command must apply");
    };
    assert_eq!(
        std::str::from_utf8(&response).unwrap(),
        r#"{"result":"password=<REDACTED:password>"}"#
    );
    let persisted_response: Vec<u8> = Connection::open(temp.path().join("memory.sqlite"))
        .unwrap()
        .query_row(
            "SELECT response_json FROM facade_mutation_ledger WHERE command_id='command-1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(persisted_response, response);
    let committed_audit = scan_audit_counts(temp.path());
    let replay = store
        .with_facade_command(
            "route",
            "project",
            "notes",
            "scope",
            "tool",
            "write",
            Some("command-1"),
            |_| panic!("replay must not invoke mutation"),
        )
        .unwrap();
    assert_eq!(replay, FacadeMutationOutcome::Duplicate(response));
    assert_eq!(scan_audit_counts(temp.path()), committed_audit);

    let oversized = store.with_facade_command(
        "route",
        "project",
        "notes",
        "scope",
        "tool",
        "write",
        Some("command-2"),
        |_| Ok(vec![b'x'; 512 * 1024 + 1]),
    );
    assert!(matches!(
        oversized,
        Err(memory_store::MemoryStoreError::Redaction(
            context_core::redaction::RedactionErrorKind::InputLimit
        ))
    ));
    assert_eq!(scan_audit_counts(temp.path()), committed_audit);

    let mut invoked = false;
    let error = store
        .with_facade_command(
            "route",
            "project",
            "notes",
            "scope",
            "password=tool-secret",
            "write",
            None,
            |_| {
                invoked = true;
                Ok(Vec::new())
            },
        )
        .unwrap_err();
    assert!(matches!(
        error,
        memory_store::MemoryStoreError::Redaction(_)
    ));
    assert!(!invoked);

    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    connection
        .execute(
            "INSERT INTO facade_mutation_ledger
                 (identity_scope, tool, action, command_id, response_json, created_at_ms)
             VALUES (?1, 'password=legacy-tool',
                     'password=legacy-action', 'legacy-command', X'7B7D', 1)",
            ["legacy-scope\0project"],
        )
        .unwrap();
    drop(connection);
    let replay = store
        .with_facade_command(
            "route",
            "project",
            "notes",
            "legacy-scope",
            "password=legacy-tool",
            "password=legacy-action",
            Some("legacy-command"),
            |_| panic!("exact replay must not invoke mutation"),
        )
        .unwrap();
    assert_eq!(replay, FacadeMutationOutcome::Duplicate(b"{}".to_vec()));
    let existing = store
        .with_facade_command(
            "route",
            "project",
            "notes",
            "legacy-scope",
            "password=legacy-tool",
            "password=legacy-action",
            Some("next-command"),
            |_| Ok(b"{}".to_vec()),
        )
        .unwrap();
    assert_eq!(existing, FacadeMutationOutcome::Applied(b"{}".to_vec()));
}

/// The `notes_facade_authority_*` triggers abort a facade write whenever the caller's
/// route resolves to a `notes` authority in any state other than `MODULE`.
#[test]
fn facade_note_mutations_abort_unless_the_notes_authority_is_module() {
    const STORE_UUID: &str = "0123456789abcdef0123456789abcdef";
    const PROJECT: &str = "project";
    const ROUTE: &str = "route";
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-facade-authority");
    let store = MemoryStore::open(&descriptor).unwrap();
    store
        .bind_authority_route(STORE_UUID, PROJECT, ROUTE)
        .unwrap();
    let preparing = store
        .authority_begin_prepare(STORE_UUID, PROJECT, "notes")
        .unwrap();
    assert_eq!(preparing.state, "PREPARING");

    let facade_insert = |command: &str, content: &str| {
        store.with_facade_command(
            ROUTE,
            PROJECT,
            "notes",
            "scope",
            "tool",
            "insert",
            Some(command),
            |txn| {
                let note = NoteInput {
                    project_path: PROJECT,
                    route_project_root: None,
                    session_id: "session",
                    content,
                    surface_condition: None,
                    anchor_block_id: None,
                    now_ms: 1,
                };
                txn.insert_note_once(note, true)
                    .map(|(note_id, _)| note_id.to_string().into_bytes())
            },
        )
    };
    let read = || store.read_notes(PROJECT, "session", 10, 0).unwrap();
    let ledger_rows = || -> i64 {
        Connection::open(temp.path().join("memory.sqlite"))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM facade_mutation_ledger", [], |row| {
                row.get(0)
            })
            .unwrap()
    };

    store
        .insert_note(NoteInput {
            project_path: PROJECT,
            route_project_root: None,
            session_id: "session",
            content: "words that stand",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    let audit_before = scan_audit_counts(temp.path());
    let notes_before = read();
    for content in ["a note", "words that stand"] {
        let error = facade_insert("insert-while-preparing", content).unwrap_err();
        assert!(error.to_string().contains("authority_draining"), "{error}");
    }
    assert_eq!(read(), notes_before);
    assert_eq!(scan_audit_counts(temp.path()), audit_before);

    assert_eq!(ledger_rows(), 0);

    let module = store
        .authority_finish_prepare(
            STORE_UUID,
            PROJECT,
            "notes",
            preparing.generation,
            "h",
            "h",
            true,
        )
        .unwrap();
    assert_eq!(module.state, "MODULE");
    let FacadeMutationOutcome::Applied(response) =
        facade_insert("insert-while-module", "a note").unwrap()
    else {
        panic!("a fresh command id must apply");
    };
    let note_id: i64 = std::str::from_utf8(&response).unwrap().parse().unwrap();
    let notes_before = read();
    assert_eq!(notes_before.len(), 2);
    assert_eq!(notes_before[0].id, note_id);

    let draining = store
        .authority_begin_drain(STORE_UUID, PROJECT, "notes", "lease", 100, 0)
        .unwrap();
    assert_eq!(draining.state, "DRAINING");
    let audit_before = scan_audit_counts(temp.path());
    let status_version = notes_before[0].status_version;
    let cases: [(&str, Result<FacadeMutationOutcome, MemoryStoreError>); 4] = [
        (
            "insert",
            facade_insert("insert-while-draining", "another note"),
        ),
        (
            "insert of words that stand",
            facade_insert("insert-again-while-draining", "a note"),
        ),
        (
            "update",
            store.with_facade_command(
                ROUTE,
                PROJECT,
                "notes",
                "scope",
                "tool",
                "update",
                Some("update-while-draining"),
                |txn| {
                    txn.update_note_cas(
                        PROJECT,
                        note_id,
                        "active",
                        status_version,
                        Some("changed"),
                        None,
                        None,
                        5,
                    )
                    .map(|_| b"{}".to_vec())
                },
            ),
        ),
        (
            "dismiss",
            store.with_facade_command(
                ROUTE,
                PROJECT,
                "notes",
                "scope",
                "tool",
                "dismiss",
                Some("dismiss-while-draining"),
                |txn| {
                    txn.dismiss_note(PROJECT, "session", note_id, None, 6)
                        .map(|_| b"{}".to_vec())
                },
            ),
        ),
    ];
    for (label, result) in cases {
        let error = result.unwrap_err();
        assert!(
            error.to_string().contains("authority_draining"),
            "{label}: {error}"
        );
    }
    assert_eq!(read(), notes_before);
    assert_eq!(ledger_rows(), 1, "the command that ran under MODULE");
    assert_eq!(scan_audit_counts(temp.path()), audit_before);
}

#[test]
fn new_idempotency_identities_reject_without_substitution_or_collapse() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-identity");
    let store = MemoryStore::open(&descriptor).unwrap();
    let mut accepted_invocations = 0;
    for command_id in ["clean-command-one", "clean-command-two"] {
        let outcome = store
            .with_facade_command(
                "route",
                "project",
                "notes",
                "scope",
                "tool",
                "write",
                Some(command_id),
                |_| {
                    accepted_invocations += 1;
                    Ok(command_id.as_bytes().to_vec())
                },
            )
            .unwrap();
        assert!(matches!(outcome, FacadeMutationOutcome::Applied(_)));
    }
    assert_eq!(accepted_invocations, 2);
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    let accepted: (i64, i64) = connection
        .query_row(
            "SELECT COUNT(*),COUNT(DISTINCT command_id)
               FROM facade_mutation_ledger
              WHERE command_id IN ('clean-command-one','clean-command-two')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(accepted, (2, 2));
    drop(connection);

    let mut invoked = false;
    for command_id in ["password=first-identity", "password=second-identity"] {
        let result = store.with_facade_command(
            "route",
            "project",
            "notes",
            "scope",
            "tool",
            "write",
            Some(command_id),
            |_| {
                invoked = true;
                Ok(Vec::new())
            },
        );
        let diagnostic = result.unwrap_err().to_string();
        assert!(!diagnostic.contains(command_id));
        assert!(!diagnostic.contains("first-identity"));
        assert!(!diagnostic.contains("second-identity"));
    }
    assert!(!invoked);
    let connection = Connection::open(temp.path().join("memory.sqlite")).unwrap();
    assert_eq!(
        connection
            .query_row("SELECT COUNT(*) FROM facade_mutation_ledger", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        2
    );
}

#[test]
fn history_segment_content_redacts_and_new_message_identities_reject() {
    // A keyword-assigned secret the scanner detects, assembled at run time.
    let secret = |tail: &str| format!("{}={tail}", ["pass", "word"].concat());
    let temp = tempfile::tempdir().unwrap();
    let descriptor =
        MemoryStore::test_descriptor(temp.path(), "production-redaction-history_segment");
    let store = MemoryStore::open(&descriptor).unwrap();
    let history_segment = StoredHistorySegment {
        sequence: 1,
        start_message: 1,
        end_message: 2,
        start_message_id: "message-1".to_string(),
        end_message_id: "message-2".to_string(),
        title: "password=title-secret".to_string(),
        content: "password=content-secret".to_string(),
        p1: Some(format!(
            " port 5432 then {} then done ",
            secret("p1-secret")
        )),
        // Anchors outside, inside, and straddling each edge of the secret.
        claims: [
            ("port 5432".to_string(), secret("value-secret")),
            (secret("p1-secret"), "5432".to_string()),
            (
                format!("5432 then {}", secret("p1-sec")),
                "5432".to_string(),
            ),
            ("p1-secret then done".to_string(), "5432".to_string()),
        ]
        .into_iter()
        .map(|(anchor, value)| Claim {
            key: "db.port".to_string(),
            value,
            ordinal: 1,
            anchor: Some(anchor),
            said: None,
        })
        // A key that makes its `key = value` pair a secret assignment is dropped, and so is a
        // key the scanner rewrites. The words of the user's are scanned by themselves and behind the key.
        .chain([
            Claim {
                key: "db.port".to_string(),
                value: "5432".to_string(),
                ordinal: 1,
                anchor: None,
                said: Some(format!("take 5432, {}", secret("said-secret"))),
            },
            Claim {
                key: "api.key".to_string(),
                value: String::new(),
                ordinal: 1,
                anchor: None,
                said: Some("abc".to_string()),
            },
            Claim {
                key: "api.key".to_string(),
                value: "abc".to_string(),
                ordinal: 1,
                anchor: None,
                said: None,
            },
            Claim {
                key: format!("auth.{}", secret("key-secret")),
                value: "5432".to_string(),
                ordinal: 1,
                anchor: None,
                said: None,
            },
        ])
        .collect(),
        ..StoredHistorySegment::default()
    };

    store
        .replace_history_segments("session", std::slice::from_ref(&history_segment))
        .unwrap();
    let stored = store.load_history_segments("session").unwrap();
    assert_eq!(stored[0].title, "password=<REDACTED:password>");
    assert_eq!(stored[0].content, "password=<REDACTED:password>");
    let p1 = stored[0].p1.as_deref().unwrap();
    assert_eq!(
        p1,
        " port 5432 then password=<REDACTED:password> then done "
    );
    // Each value and anchor is scanned as its own field, and every stored
    // anchor lies inside the stored trimmed p1.
    assert_eq!(stored[0].claims.len(), 6);
    let said = |at: usize| stored[0].claims[at].said.as_deref();
    assert_eq!(said(0), None);
    assert_eq!(said(4), Some("take 5432, password=<REDACTED:password>"));
    assert!(said(5).is_some_and(|said| !said.contains("abc")));
    assert_eq!(stored[0].claims[0].value, "password=<REDACTED:password>");
    assert_eq!(stored[0].claims[0].anchor.as_deref(), Some("port 5432"));
    for claim in &stored[0].claims {
        assert!(!claim.value.contains("secret"), "{claim:?}");
        if let Some(anchor) = &claim.anchor {
            assert!(!anchor.contains("secret"), "{claim:?}");
            assert!(p1.trim().contains(anchor.as_str()), "{claim:?}");
        }
    }

    // A non-overlapping range exercises redaction validation instead of overlap validation.
    let rejected = StoredHistorySegment {
        sequence: 2,
        start_message: 3,
        end_message: 4,
        start_message_id: "password=identity-secret".to_string(),
        end_message_id: "message-4".to_string(),
        ..history_segment
    };
    let error = store
        .append_history_segments("session", &[rejected])
        .unwrap_err();
    assert!(
        matches!(
            error,
            MemoryStoreError::Redaction(RedactionErrorKind::SecretDetected)
        ),
        "{error:?}"
    );
    assert!(!error.to_string().contains("identity-secret"));
    assert_eq!(store.load_history_segments("session").unwrap().len(), 1);
}

#[test]
fn note_transition_content_redacts_and_compiled_artifacts_reject() {
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-note-state");
    let store = MemoryStore::open(&descriptor).unwrap();
    let note = store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "ordinary note",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    let applied = store
        .transition_note(NoteTransitionInput {
            project_path: "project",
            note_id: note.id,
            from_status: "active",
            source_revision: note.status_version,
            to_status: "dismissed",
            result: Some("password=resolution-secret"),
            now_ms: 2,
        })
        .unwrap();
    let memory_store::NoteCasOutcome::Applied(applied) = applied else {
        panic!("note transition must apply");
    };
    assert_eq!(
        applied.dismissal_resolution.as_deref(),
        Some("password=<REDACTED:password>")
    );

    let pending = store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "conditional note",
            surface_condition: Some("always"),
            anchor_block_id: None,
            now_ms: 3,
        })
        .unwrap();
    let error = store
        .write_note_evaluation(NoteEvaluationInput {
            project_path: "project",
            note_id: pending.id,
            source_revision: pending.status_version,
            verdict: false,
            compiled_check: Some("password=compiled-secret"),
            manifest_json: None,
            check_hash: None,
            next_due_at: None,
            now_ms: 4,
        })
        .unwrap_err();
    assert!(!error.to_string().contains("compiled-secret"));
}

/// Notes whose content prepared before a later field refused, on the durable layer and
/// inside a facade transaction: a secret anchor identity, an oversized surface condition,
/// and a surface condition that redaction grows past the bound each append no audit row.
/// A condition exactly at the bound is accepted, so the bound the cases straddle is the
/// store's. An accepted note persists its redacted content and exactly its own scans, and
/// the stored bytes name the detection without the secret.
#[test]
fn refused_note_fields_append_no_audit_after_earlier_fields_prepared() {
    const STORE_UUID: &str = "0123456789abcdef0123456789abcdef";
    let temp = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(temp.path(), "production-redaction-refusals");
    let store = MemoryStore::open(&descriptor).unwrap();
    store
        .bind_authority_route(STORE_UUID, "project", "route")
        .unwrap();
    let preparing = store
        .authority_begin_prepare(STORE_UUID, "project", "notes")
        .unwrap();
    store
        .authority_finish_prepare(
            STORE_UUID,
            "project",
            "notes",
            preparing.generation,
            "h",
            "h",
            true,
        )
        .unwrap();
    // The durable text bound the store applies to every prepared field.
    let max = 512 * 1024;
    let secret = "\npassword=hunter-two";
    let grows = format!("{}{secret}", "x".repeat(max - secret.len()));
    let oversized = "o".repeat(max + 1);
    fn note<'a>(content: &'a str, condition: &'a str, anchor: &'a str) -> NoteInput<'a> {
        NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content,
            surface_condition: Some(condition),
            anchor_block_id: Some(anchor),
            now_ms: 1,
        }
    }
    let cases = [
        ("secret identity", "ordinary", "password=anchor-secret"),
        ("oversized condition", oversized.as_str(), "anchor"),
        ("condition growth", grows.as_str(), "anchor"),
    ];
    let before = scan_audit_counts(temp.path());
    for (case, condition, anchor) in cases {
        assert!(
            store
                .insert_note(note("clean content", condition, anchor))
                .is_err(),
            "durable {case}"
        );
        assert_eq!(scan_audit_counts(temp.path()), before, "durable {case}");
        let refused = store.with_facade_command(
            "route",
            "project",
            "notes",
            "scope",
            "tool",
            "insert",
            Some(&format!("insert-{case}")),
            |txn| {
                txn.insert_note_once(note("clean content", condition, anchor), true)
                    .map(|(note_id, _)| note_id.to_string().into_bytes())
            },
        );
        assert!(
            matches!(refused, Err(MemoryStoreError::Redaction(_))),
            "transaction {case}: {refused:?}"
        );
        assert_eq!(scan_audit_counts(temp.path()), before, "transaction {case}");
    }

    let at_bound = "c".repeat(max);
    store
        .insert_note(note("bound content", &at_bound, "anchor"))
        .expect("a condition exactly at the bound is accepted");
    let bounded = scan_audit_counts(temp.path());
    let stored = store
        .insert_note(note(
            "keep password=content-secret here",
            "ordinary",
            "anchor",
        ))
        .unwrap();
    assert_eq!(stored.content, "keep password=<REDACTED:password> here");
    let counts = scan_audit_counts(temp.path());
    assert_eq!(counts.field_scans - bounded.field_scans, 3);
    assert_eq!(counts.detections - bounded.detections, 1);
    let bytes = store_family_bytes(temp.path(), "<REDACTED:password>");
    assert!(
        !bytes
            .windows("content-secret".len())
            .any(|window| window == b"content-secret")
    );
}
