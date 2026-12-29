//! The memory store's on-disk identity: a fresh open lays down exactly the
//! baseline, a reopen accepts it, and any other baseline is refused.

use std::collections::BTreeSet;

use memory_store::{MemoryStore, MemoryStoreError, NoteCasOutcome, NoteInput};
use rusqlite::Connection;
use storage::{INFRASTRUCTURE_TABLES, STORE_BASELINE, StoreError, schema_inventory};

/// Every object the two baselines create, by kind and name, excluding SQLite's own
/// `sqlite_sequence` and `sqlite_autoindex_*`. A dropped, added, or misrenamed
/// table, index, or trigger fails here by name, independently of the digest.
const EXPECTED_OBJECTS: &[(&str, &str)] = &[
    ("index", "block_identities_by_scan_version"),
    ("index", "cache_state_by_activity"),
    ("index", "covered_system_messages_by_scan_version"),
    ("index", "idx_authority_project"),
    ("index", "idx_authority_route_bindings_authority"),
    ("index", "idx_changefeed_domain_seq"),
    ("index", "idx_channel1_appends_session"),
    ("index", "idx_chunk_transcripts_session_age"),
    ("index", "idx_chunk_transcripts_session_range"),
    ("index", "idx_contradiction_candidates_decision"),
    ("index", "idx_contradiction_candidates_eviction"),
    ("index", "idx_facade_mutation_ledger_scope_newest"),
    ("index", "idx_field_scans_batch"),
    ("index", "idx_history_segment_events_session"),
    ("index", "idx_history_segments_session_end_message"),
    ("index", "idx_history_summarizer_side_channel_outbox_due"),
    ("index", "idx_history_summarizer_side_channel_outbox_order"),
    ("index", "idx_memory_capture_pending"),
    ("index", "idx_memory_capture_project"),
    ("index", "idx_memory_capture_session_project"),
    ("index", "idx_memory_classifier_attempts_project_dispatched"),
    ("index", "idx_memory_reviewer_frozen_selections_deadline"),
    ("index", "idx_memory_reviewer_frozen_selections_state"),
    ("index", "idx_memory_reviewer_jobs_pending"),
    ("index", "idx_memory_reviewer_jobs_state"),
    ("index", "idx_memory_reviewer_receipts_state"),
    ("index", "idx_note_deliveries_retry"),
    ("index", "idx_note_eval_claims_active_note"),
    ("index", "idx_note_eval_claims_active_slot"),
    ("index", "idx_note_eval_claims_terminal_age"),
    ("index", "idx_note_eval_claims_unredacted"),
    ("index", "idx_notes_due"),
    ("index", "idx_notes_project_status_updated"),
    ("index", "idx_notes_scope_status"),
    ("index", "idx_pending_agent_drops_command"),
    ("index", "idx_pending_agent_drops_session"),
    ("index", "idx_primer_candidates_project"),
    ("index", "idx_primer_candidates_session"),
    ("index", "idx_recomp_commands_session_created"),
    ("index", "idx_reduce_command_ledger_session_newest"),
    ("index", "idx_scan_owner_copies_domain_owner"),
    ("index", "idx_scan_owner_copies_scan"),
    ("index", "idx_temporal_marks_session_created"),
    ("index", "idx_user_hints_session_created"),
    ("index", "idx_user_memories_status"),
    ("index", "idx_user_memory_candidates_session"),
    ("index", "idx_workspace_member_unique"),
    ("index", "idx_wrapup_commands_session_created"),
    ("index", "transform_session_roots_by_retention"),
    ("table", "authority"),
    ("table", "authority_route_bindings"),
    ("table", "authority_seed_rows"),
    ("table", "block_identities"),
    ("table", "cache_state"),
    ("table", "changefeed"),
    ("table", "channel1_appends"),
    ("table", "chunk_transcript_totals"),
    ("table", "chunk_transcripts"),
    ("table", "contradiction_candidate_totals"),
    ("table", "contradiction_candidates"),
    ("table", "covered_system_messages"),
    ("table", "facade_mutation_ledger"),
    ("table", "fence"),
    ("table", "field_scans"),
    ("table", "format_marker"),
    ("table", "history_segment_events"),
    ("table", "history_segments"),
    ("table", "history_summarizer_pending_publications"),
    ("table", "history_summarizer_side_channel_outbox"),
    ("table", "memory_capture_jobs"),
    ("table", "memory_classifier_attempts"),
    ("table", "memory_classifier_receipts"),
    ("table", "memory_reviewer_attempts"),
    ("table", "memory_reviewer_frozen_selections"),
    ("table", "memory_reviewer_jobs"),
    ("table", "memory_reviewer_metadata_totals"),
    ("table", "memory_reviewer_receipts"),
    ("table", "memory_reviewer_retired_generation"),
    ("table", "memory_reviewer_selection_cursors"),
    ("table", "memory_reviewer_store_identity"),
    ("table", "note_deliveries"),
    ("table", "note_eval_acquisitions"),
    ("table", "note_eval_claims"),
    ("table", "notes"),
    ("table", "overlay_frontiers"),
    ("table", "pass_trace"),
    ("table", "pending_agent_drops"),
    ("table", "primer_candidates"),
    ("table", "recomp_commands"),
    ("table", "reduce_command_ledger"),
    ("table", "scan_batches"),
    ("table", "scan_detections"),
    ("table", "scan_domain_owners"),
    ("table", "scan_owner_copies"),
    ("table", "scan_owner_scopes"),
    ("table", "tags"),
    ("table", "temporal_marks"),
    ("table", "transform_session_roots"),
    ("table", "user_hints"),
    ("table", "user_memories"),
    ("table", "user_memory_candidates"),
    ("table", "workspace_members"),
    ("table", "workspaces"),
    ("table", "wrapup_commands"),
    ("trigger", "cache_state_activity_to_roots_on_delete"),
    ("trigger", "cache_state_activity_to_roots_on_insert"),
    ("trigger", "cache_state_activity_to_roots_on_rename"),
    ("trigger", "cache_state_activity_to_roots_on_update"),
    ("trigger", "chunk_transcripts_total_delete"),
    ("trigger", "chunk_transcripts_total_insert"),
    ("trigger", "chunk_transcripts_total_update"),
    ("trigger", "memory_reviewer_attempts_marker_immutable"),
    ("trigger", "memory_reviewer_attempts_no_delete"),
    ("trigger", "memory_reviewer_attempts_reject_secret_insert"),
    ("trigger", "memory_reviewer_attempts_terminal_immutable"),
    (
        "trigger",
        "memory_reviewer_frozen_selections_metadata_delete",
    ),
    (
        "trigger",
        "memory_reviewer_frozen_selections_metadata_insert",
    ),
    (
        "trigger",
        "memory_reviewer_frozen_selections_metadata_update",
    ),
    (
        "trigger",
        "memory_reviewer_frozen_selections_reject_secret_insert",
    ),
    ("trigger", "memory_reviewer_jobs_metadata_delete"),
    ("trigger", "memory_reviewer_jobs_metadata_insert"),
    ("trigger", "memory_reviewer_jobs_metadata_update"),
    ("trigger", "memory_reviewer_jobs_reject_secret_insert"),
    ("trigger", "memory_reviewer_jobs_reject_secret_update"),
    ("trigger", "memory_reviewer_receipts_deadlines_immutable"),
    ("trigger", "memory_reviewer_receipts_no_delete"),
    ("trigger", "memory_reviewer_receipts_reject_secret_update"),
    ("trigger", "memory_reviewer_retired_generation_no_decrease"),
    ("trigger", "memory_reviewer_retired_generation_no_delete"),
    ("trigger", "memory_reviewer_retired_generation_no_reinsert"),
    (
        "trigger",
        "memory_reviewer_selection_cursors_reject_secret_insert",
    ),
    (
        "trigger",
        "memory_reviewer_selection_cursors_reject_secret_update",
    ),
    ("trigger", "memory_reviewer_store_identity_no_delete"),
    ("trigger", "memory_reviewer_store_identity_no_reinsert"),
    ("trigger", "memory_reviewer_store_identity_no_update"),
    ("trigger", "notes_facade_authority_delete"),
    ("trigger", "notes_facade_authority_insert"),
    ("trigger", "notes_facade_authority_update"),
    ("trigger", "notes_feed_delete"),
    ("trigger", "notes_feed_insert"),
    ("trigger", "notes_feed_update"),
    ("trigger", "notes_ownership_delete"),
    ("trigger", "notes_ownership_insert"),
    ("trigger", "notes_ownership_update"),
    ("trigger", "transform_session_roots_copy_activity_on_insert"),
    ("trigger", "transform_session_roots_copy_activity_on_rename"),
];

/// The objects `storage::open_sqlite` installs ahead of the consumer's baseline,
/// followed by this crate's baseline; together they are the whole schema.
fn expected_inventory() -> Vec<storage::SchemaObject> {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(STORE_BASELINE).unwrap();
    conn.execute_batch(include_str!("../baseline.sql")).unwrap();
    schema_inventory(&conn).unwrap()
}

fn inspect(dir: &std::path::Path) -> Connection {
    Connection::open_with_flags(
        dir.join("memory.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap()
}

fn notes_columns(conn: &Connection) -> BTreeSet<String> {
    conn.prepare("SELECT name FROM pragma_table_info('notes')")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test]
fn fresh_open_creates_memory_sqlite_with_the_eidnara_identity_and_the_whole_baseline() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "eidnara-test");
    drop(store);

    let conn = inspect(dir.path());
    let application_id: u32 = conn
        .query_row("PRAGMA application_id", [], |row| row.get(0))
        .unwrap();
    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    // ASCII `EIDN`, the value every Eidnara store family stamps.
    assert_eq!(application_id, 0x4549_444E);
    assert_eq!(user_version, 1);

    let expected = expected_inventory();
    assert_eq!(schema_inventory(&conn).unwrap(), expected);
    let own: Vec<(String, String)> = expected
        .iter()
        .filter(|o| !o.name.starts_with("sqlite_"))
        .map(|o| (o.kind.clone(), o.name.clone()))
        .collect();
    let pinned: Vec<(String, String)> = EXPECTED_OBJECTS
        .iter()
        .map(|(kind, name)| ((*kind).to_string(), (*name).to_string()))
        .collect();
    assert_eq!(own, pinned);

    let store_only = Connection::open_in_memory().unwrap();
    store_only.execute_batch(STORE_BASELINE).unwrap();
    let store_tables: BTreeSet<String> = schema_inventory(&store_only)
        .unwrap()
        .into_iter()
        .filter(|o| o.kind == "table" && !o.name.starts_with("sqlite_"))
        .map(|o| o.name)
        .collect();
    let infrastructure: BTreeSet<String> = INFRASTRUCTURE_TABLES
        .iter()
        .map(|t| (*t).to_string())
        .collect();
    assert_eq!(store_tables, infrastructure);
    for table in INFRASTRUCTURE_TABLES {
        assert!(
            EXPECTED_OBJECTS.contains(&("table", table)),
            "infrastructure table {table} is not pinned"
        );
    }
}

#[test]
fn the_published_baseline_digest_is_the_one_every_open_checks() {
    let dir = tempfile::tempdir().unwrap();
    drop(MemoryStore::open_for_test(dir.path(), "eidnara-test"));
    let stored: String = inspect(dir.path())
        .query_row(
            "SELECT baseline_sha256 FROM format_marker WHERE id = 0",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(memory_store::baseline_digest(), stored);
}

/// The digest that the Memory Stores of earlier builds hold: the `format_marker` row of the `store.db` that each of
/// six builds of the default branch laid down, from `1dec4b678` (24 November 2026, the merge of #1242) to
/// `f0b847577` (23 December 2026), read with `sqlite3` and not through this crate. Every byte of `baseline.sql` is of
/// the identity, so a build whose text differs, by a comment alone among them, refuses each of those stores
/// (`a_file_with_a_different_baseline_is_refused_as_a_baseline_mismatch`). A change of the baseline changes this
/// literal, and the text it replaces is frozen as `fixtures/prior_baseline.sql` is.
const DIGEST_IN_THE_STORES_OF_EARLIER_BUILDS: &str =
    "9cb222e4c7be5d34bb2ea6a59a89a9b67d42aa6290843c837dffe0c3d8a4522d";

/// Fails a build whose `baseline.sql` differs from the one the stores of earlier builds were laid down under and
/// that names no new digest: one that differs by a comment alone passes every other test here, which lay their stores
/// down under its own text, and refuses the store of every user.
#[test]
fn this_build_opens_the_stores_that_earlier_builds_laid_down() {
    assert_eq!(
        memory_store::baseline_digest(),
        DIGEST_IN_THE_STORES_OF_EARLIER_BUILDS,
        "the storage crate's baseline.sql or this crate's changed: every existing store.db is refused by this build"
    );
}

/// `notes` triggers require scalar functions that only `MemoryStore::open` registers,
/// so a raw connection cannot mutate `notes`.
#[test]
fn a_raw_connection_cannot_mutate_notes_because_the_trigger_functions_are_unregistered() {
    const TRIGGER_FUNCTIONS: [&str; 3] = [
        "note_caller_project",
        "facade_authority_domain",
        "facade_authority_route",
    ];
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "eidnara-test");
    let seeded = store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "seeded through the store",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    drop(store);

    let conn = Connection::open(dir.path().join("memory.sqlite")).unwrap();
    // Negative control: `cache_state` has no triggers, so this raw write succeeds and
    // the `notes` failures are the unregistered functions, not a read-only file or
    // a held lease.
    conn.execute(
        "INSERT INTO cache_state (session_id, row_version, core_state, meta)
         VALUES ('raw-session', 1, '{}', '{}')",
        [],
    )
    .unwrap();

    // SQLite resolves trigger functions at statement preparation and reports only the
    // first unresolved function, so the reported name depends on trigger creation
    // order.
    for sql in [
        "INSERT INTO notes (project_path, content) VALUES ('project', 'raw')",
        "UPDATE notes SET content = 'x' WHERE id = ?1",
        "DELETE FROM notes WHERE id = ?1",
    ] {
        let error = if sql.starts_with("INSERT") {
            conn.execute(sql, [])
        } else {
            conn.execute(sql, [seeded.id])
        }
        .unwrap_err()
        .to_string();
        assert!(error.contains("no such function: "), "{sql}: {error}");
        assert!(
            TRIGGER_FUNCTIONS.iter().any(|f| error.contains(f)),
            "{sql}: {error}"
        );
    }
    let (count, content): (i64, String) = conn
        .query_row(
            "SELECT COUNT(*), MAX(content) FROM notes WHERE id = ?1",
            [seeded.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((count, content.as_str()), (1, "seeded through the store"));
}

#[test]
fn notes_changefeed_triggers_snapshot_and_watch_every_column() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "eidnara-test");
    let conn = Connection::open(dir.path().join("memory.sqlite")).unwrap();
    let columns = notes_columns(&conn);
    assert!(columns.len() >= 40, "{columns:?}");

    assert!(
        store
            .pull_changefeed("notes", 0, 100)
            .unwrap()
            .rows
            .is_empty()
    );
    let note = store
        .insert_note(NoteInput {
            project_path: "project",
            route_project_root: None,
            session_id: "session",
            content: "first",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    let outcome = store
        .update_note_cas(
            "project",
            note.id,
            "active",
            note.status_version,
            Some("second"),
            None,
            None,
            2,
        )
        .unwrap();
    assert!(matches!(outcome, NoteCasOutcome::Applied(_)));
    store.delete_session("session", "project").unwrap();
    assert!(
        store
            .read_notes("project", "session", 10, 0)
            .unwrap()
            .is_empty()
    );

    let page = store.pull_changefeed("notes", 0, 100).unwrap();
    let ops: Vec<&str> = page.rows.iter().map(|row| row.op.as_str()).collect();
    // One feed row per API mutation.
    assert_eq!(ops, ["insert", "update", "tombstone"]);
    for row in &page.rows {
        assert_eq!(row.module_row_id, note.id);
        let keys: BTreeSet<String> = row
            .full_row_snapshot
            .as_object()
            .unwrap_or_else(|| panic!("{} snapshot is not an object", row.op))
            .keys()
            .cloned()
            .collect();
        assert_eq!(
            keys,
            columns,
            "{} snapshot: missing {:?}, extra {:?}",
            row.op,
            columns.difference(&keys).collect::<Vec<_>>(),
            keys.difference(&columns).collect::<Vec<_>>()
        );
    }

    let trigger_sql: String = conn
        .query_row(
            "SELECT sql FROM sqlite_master WHERE type = 'trigger' AND name = 'notes_feed_update'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let when_clause = trigger_sql
        .split_once("WHEN")
        .and_then(|(_, rest)| rest.split_once("BEGIN"))
        .map(|(when, _)| when)
        .unwrap_or_else(|| panic!("no WHEN clause in {trigger_sql}"));
    // Whole-token matching: `NEW.status` is not satisfied by `NEW.status_version`.
    let watched: BTreeSet<&str> = when_clause
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .filter_map(|token| {
            token
                .strip_prefix("NEW.")
                .or_else(|| token.strip_prefix("OLD."))
        })
        .collect();
    let unwatched: Vec<&String> = columns
        .iter()
        .filter(|col| col.as_str() != "id" && !watched.contains(col.as_str()))
        .collect();
    assert!(
        unwatched.is_empty(),
        "notes_feed_update WHEN clause does not compare {unwatched:?}"
    );
}

/// A reopen must accept the file without re-laying the baseline: the schema is
/// unchanged and a row written before the reopen is still there after it.
#[test]
fn reopening_the_same_file_keeps_the_schema_and_the_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "eidnara-test");
    store
        .bind_authority_route("00112233445566778899aabbccddeeff", "git:proj", "/repo")
        .unwrap();
    drop(store);
    let before = schema_inventory(&inspect(dir.path())).unwrap();

    drop(MemoryStore::open_for_test(dir.path(), "eidnara-test"));
    let conn = inspect(dir.path());
    assert_eq!(schema_inventory(&conn).unwrap(), before);
    let bound: String = conn
        .query_row(
            "SELECT project FROM authority_route_bindings WHERE route_project_root = '/repo'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(bound, "git:proj");
}

/// A file laid down under any other baseline text, even one differing by a
/// comment, is refused without mutation: the baseline bytes are the identity.
#[test]
fn a_file_with_a_different_baseline_is_refused_as_a_baseline_mismatch() {
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    let other_baseline = format!("{}\n-- one more comment\n", include_str!("../baseline.sql"));
    drop(storage::open_sqlite(&descriptor, &other_baseline).unwrap());
    let before = std::fs::read(dir.path().join("memory.sqlite")).unwrap();

    let Err(error) = MemoryStore::open(&descriptor) else {
        panic!("a file laid down under another baseline must not open");
    };
    // The comment-only difference leaves every schema object in place, so the digest
    // arm is the one that fires.
    assert!(
        matches!(
            &error,
            MemoryStoreError::Store(StoreError::OtherBaseline { cause, .. })
                if cause.contains("does not match the baseline digest")
        ),
        "{error}"
    );
    assert_eq!(
        std::fs::read(dir.path().join("memory.sqlite")).unwrap(),
        before
    );
}

/// The preceding Memory Store baseline, frozen byte for byte, and its digest. Its
/// MemoryReviewer receipt and attempt triggers refuse every delete, so a settled job kept its
/// rows for the store incarnation.
const PRIOR_BASELINE: &str = include_str!("fixtures/prior_baseline.sql");
const PRIOR_BASELINE_DIGEST: &str =
    "55edb9a928bb249a0860f69e23cc0e342c9a0fd246edaffe09d83b636202987d";

/// A store laid down under the prior baseline refuses to open and is left byte-identical.
#[test]
fn a_store_created_under_the_prior_baseline_refuses_to_open_untouched() {
    assert_eq!(
        storage::baseline_digest(PRIOR_BASELINE),
        PRIOR_BASELINE_DIGEST
    );
    assert_ne!(memory_store::baseline_digest(), PRIOR_BASELINE_DIGEST);
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    drop(storage::open_sqlite(&descriptor, PRIOR_BASELINE).unwrap());
    let before = std::fs::read(dir.path().join("memory.sqlite")).unwrap();

    let Err(error) = MemoryStore::open(&descriptor) else {
        panic!("a prior-baseline store must not open");
    };
    assert!(
        matches!(
            &error,
            MemoryStoreError::Store(StoreError::OtherBaseline { .. })
        ),
        "{error}"
    );
    assert_eq!(
        std::fs::read(dir.path().join("memory.sqlite")).unwrap(),
        before
    );
}

/// A nonempty file that does not begin with the engine's header is refused in the baseline's words ahead of the engine,
/// which would report it in the words of any failed call, or fill it where it holds a single byte; the refusal keeps
/// every byte. An empty file opens as a new store.
#[test]
fn a_file_that_is_no_database_is_refused_ahead_of_the_engine() {
    for bytes in [
        b"x".to_vec(),
        b"no database".repeat(64),
        vec![0; 4096],
        b"SQLite format 3".to_vec(),
        b"SQLite format 3 ".to_vec(),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
        let path = dir.path().join("memory.sqlite");
        std::fs::write(&path, &bytes).unwrap();
        let Err(error) = MemoryStore::open(&descriptor) else {
            panic!("a file of another kind must not open");
        };
        assert!(
            matches!(&error, MemoryStoreError::Store(StoreError::Baseline(_))),
            "{error:?}"
        );
        assert_eq!(
            error.to_string(),
            format!(
                "store: database does not match the baseline: {}: file is not a database",
                path.display()
            )
        );
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        for entry in std::fs::read_dir(dir.path()).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(
                name == "memory.sqlite" || name.ends_with(".lease"),
                "the refusal made {name} beside the store"
            );
        }
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("memory.sqlite"), b"").unwrap();
    MemoryStore::open_for_test(dir.path(), "eidnara-test");
}

/// A holder of the store's lease can be replacing its file, so what stands there meanwhile is not judged: the open
/// answers the held lease, which the daemon waits out, and opens the store once those bytes are gone and the lease is
/// free.
#[test]
fn a_held_lease_is_answered_ahead_of_a_file_that_is_no_database() {
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    let path = dir.path().join("memory.sqlite");
    let store = MemoryStore::open(&descriptor).unwrap();
    for suffix in ["", "-wal", "-shm"] {
        std::fs::remove_file(format!("{}{suffix}", path.display())).unwrap();
    }
    std::fs::write(&path, "no database".repeat(64)).unwrap();
    let held = MemoryStore::open(&descriptor).map(drop);
    assert!(
        matches!(&held, Err(MemoryStoreError::Store(StoreError::Lease(error)))
            if error.to_string().contains("held by a conflicting live lease")),
        "{held:?}"
    );
    std::fs::remove_file(&path).unwrap();
    drop(store);
    MemoryStore::open(&descriptor).expect("the store opens once its lease is free");
}

/// A relative path is refused as one, whatever stands there: the file it names depends on the working directory, so its
/// bytes are not looked at.
#[test]
fn a_relative_path_is_refused_ahead_of_the_look_at_its_file() {
    let mut descriptor = MemoryStore::test_descriptor(std::path::Path::new(""), "eidnara-test");
    descriptor.backend = storage::StorageBackend::Sqlite {
        path: "Cargo.toml".to_owned(),
    };
    assert!(std::path::Path::new("Cargo.toml").is_file());
    let refused = MemoryStore::open(&descriptor).map(drop);
    assert!(
        matches!(&refused, Err(MemoryStoreError::Store(StoreError::Io(error)))
            if error.kind() == std::io::ErrorKind::InvalidInput),
        "{refused:?}"
    );
}

/// A store's file that cannot be read says nothing of what it holds: the open answers the system's error, and the store
/// opens once the file can be read.
#[cfg(unix)]
#[test]
fn a_store_whose_header_cannot_be_read_is_not_refused_as_no_database() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    drop(MemoryStore::open(&descriptor).unwrap());
    let path = dir.path().join("memory.sqlite");
    let mode = |mode| {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o000);
    if std::fs::File::open(&path).is_ok() {
        return; // The mode stops no read of a privileged user's.
    }
    let refused = MemoryStore::open(&descriptor).map(drop);
    assert!(
        matches!(&refused, Err(MemoryStoreError::Store(StoreError::Io(error))) if error.raw_os_error().is_some()),
        "{refused:?}"
    );
    mode(0o600);
    MemoryStore::open(&descriptor).expect("the store opens once its file can be read");
}

/// The open waits on no FIFO at the store's path, and refuses it ahead of the look at the header.
#[cfg(unix)]
#[test]
fn a_fifo_at_the_stores_path_is_refused_without_waiting_on_it() {
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    let made = std::process::Command::new("mkfifo")
        .arg(dir.path().join("memory.sqlite"))
        .status();
    assert!(made.expect("mkfifo runs").success());
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::spawn(move || answer.send(MemoryStore::open(&descriptor).map(drop)));
    let refused = answered
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the open waits on no FIFO");
    assert!(
        matches!(&refused, Err(MemoryStoreError::Store(StoreError::Baseline(cause)))
            if cause.ends_with("is not a regular file")),
        "{refused:?}"
    );
}

/// A journal can restore the first page as a log can, so a file beside one is left to the engine, whose word that it is
/// no database names the store's file.
#[test]
fn a_file_beside_a_journal_is_left_to_the_engine() {
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    let path = dir.path().join("memory.sqlite");
    std::fs::write(&path, "no database".repeat(64)).unwrap();
    std::fs::write(dir.path().join("memory.sqlite-journal"), b"").unwrap();
    let refused = MemoryStore::open(&descriptor).map(drop);
    assert!(
        matches!(
            &refused,
            Err(MemoryStoreError::Store(StoreError::Damaged { path: named, cause }))
                if *named == path && cause == "file is not a database"
        ),
        "{refused:?}"
    );
}

/// The open resumes the capture queue behind the storage crate's own open. Damage that this statement is the first to
/// meet is told as damage too, with the store's file. By then the open has written its epoch to the store.
#[test]
fn a_store_whose_capture_queue_is_damaged_is_refused_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let descriptor = MemoryStore::test_descriptor(dir.path(), "eidnara-test");
    let path = dir.path().join("memory.sqlite");
    drop(MemoryStore::open(&descriptor).unwrap());
    let page: i64 = inspect(dir.path())
        .query_row(
            "SELECT rootpage FROM sqlite_schema WHERE name = 'memory_capture_jobs'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let page = page as usize * 4096;
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[page - 4096..page].fill(0xff);
    std::fs::write(&path, bytes).unwrap();
    let refused = MemoryStore::open(&descriptor).map(drop);
    assert!(
        matches!(
            &refused,
            Err(MemoryStoreError::Store(StoreError::Damaged { path: named, cause }))
                if *named == path && cause == "database disk image is malformed"
        ),
        "{refused:?}"
    );
}

/// A power loss can leave the main file's first page as zeros while the log that holds the page stands whole. The
/// engine rebuilds the page from the log, so such a store opens with what it held.
#[cfg(unix)]
#[test]
fn a_store_whose_log_holds_its_first_page_opens_behind_a_lost_header() {
    let dir = tempfile::tempdir().unwrap();
    let (live, copy) = (dir.path().join("live"), dir.path().join("copy"));
    std::fs::create_dir(&copy).unwrap();
    let store = MemoryStore::open_for_test(&live, "eidnara-test");
    store
        .bind_authority_route("00112233445566778899aabbccddeeff", "git:proj", "/repo")
        .unwrap();
    for suffix in ["", "-wal"] {
        let name = format!("memory.sqlite{suffix}");
        std::fs::copy(live.join(&name), copy.join(&name)).unwrap();
    }
    drop(store);
    let main = std::fs::File::options()
        .write(true)
        .open(copy.join("memory.sqlite"))
        .unwrap();
    assert!(
        main.metadata().unwrap().len() > 0,
        "the main file has pages"
    );
    std::os::unix::fs::FileExt::write_all_at(&main, &[0; 100], 0).unwrap();

    drop(MemoryStore::open_for_test(&copy, "eidnara-test"));
    let bound: String = inspect(&copy)
        .query_row(
            "SELECT project FROM authority_route_bindings WHERE route_project_root = '/repo'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(bound, "git:proj");
}
