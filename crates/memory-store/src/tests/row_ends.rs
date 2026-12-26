//! What ends the rows of each family of durable writes, shown by runs (outside seat h143).
//!
//! For every family of `DurableWriteFamily::ALL` that this crate reaches, one run opens a store
//! of its own, writes rows of the family with a made-up word in every text the caller hands over,
//! and then applies each end that `DurableWriteFamily::rows` names, each on a fresh copy of the
//! same writes. The census reads the database file through a second connection and counts, for
//! each table, its rows and the rows that hold the word in any column.
//!
//! Run it with
//! `cargo test -p memory-store --locked --lib row_ends -- --nocapture --test-threads=1`.
//! Set `ROW_ENDS_ROOT` to a directory of your own to keep each run's store for a later look.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

use super::*;

/// Stands in every text a writer hands the store, and in no identifier.
const WORD: &str = "quillfeather9041";
const SESSION: &str = "ses-h143";
/// Stands in an identifier of every row an end writes to make a clock tick; the census leaves
/// those rows out.
const HELPER: &str = "clockh143";
const PROJECT: &str = "/proj/h143";
/// The session a lineage copy descends from: an end leaves its rows, and so does the census.
const PRIOR: &str = "prior-clockh143";
/// A reading of the clock 400 days back, for rows a sweep of the present clock should find aged.
const LONG_AGO_DAYS: i64 = 400;

fn now_ms() -> i64 {
    let elapsed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    i64::try_from(elapsed.as_millis()).unwrap()
}

fn long_ago_ms() -> i64 {
    now_ms() - LONG_AGO_DAYS * 24 * 60 * 60 * 1000
}

/// Rows and rows that hold the word, by table.
type Census = BTreeMap<String, (i64, i64)>;

fn census(dir: &Path) -> Census {
    let conn =
        Connection::open_with_flags(dir.join("memory.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut census = Census::new();
    for table in tables {
        let columns: Vec<String> = conn
            .prepare("SELECT name FROM pragma_table_info(?1)")
            .unwrap()
            .query_map([&table], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let holds = |token: &str| -> String {
            columns
                .iter()
                .map(|column| {
                    format!("COALESCE(instr(CAST(\"{column}\" AS BLOB), CAST('{token}' AS BLOB)), 0) > 0")
                })
                .collect::<Vec<_>>()
                .join(" OR ")
        };
        let count = |filter: &str| -> i64 {
            conn.query_row(
                &format!("SELECT COUNT(*) FROM \"{table}\" WHERE {filter}"),
                [],
                |row| row.get(0),
            )
            .unwrap()
        };
        let own = format!("NOT ({})", holds(HELPER));
        let rows = count(&own);
        let with_word = count(&format!("{own} AND ({})", holds(WORD)));
        census.insert(table, (rows, with_word));
    }
    census
}

/// The tables whose rows or word-holding rows differ between two readings, as
/// `table rows(+delta) word(+delta)`.
fn grown(before: &Census, after: &Census) -> BTreeMap<String, (i64, i64)> {
    after
        .iter()
        .filter_map(|(table, (rows, word))| {
            let (rows_before, word_before) = before.get(table).copied().unwrap_or((0, 0));
            let delta = (rows - rows_before, word - word_before);
            (delta != (0, 0)).then(|| (table.clone(), delta))
        })
        .collect()
}

/// One way the crate writes rows of a family: `at_ms` is the clock reading the writer hands the
/// store wherever the call takes one.
struct Writer {
    family: DurableWriteFamily,
    path: &'static str,
    /// Which rows of a table the writer leaves, where the family names more than one kind.
    of: &'static str,
    /// What stands in the store ahead of the write and is none of the writer's rows.
    before: fn(&MemoryStore, i64),
    write: fn(&MemoryStore, i64),
}

fn text(what: &str) -> String {
    format!("{WORD} {what}")
}

fn write_cache_state(store: &MemoryStore, at_ms: i64) {
    let core = CoreState {
        version: 1,
        boundary_id: "boundary".to_string(),
        frozen_units: vec![cache_stability::FrozenUnit {
            key: "unit".to_string(),
            kind: "drop".to_string(),
            frozen_payload: text("frozen payload"),
            durability_class: cache_stability::DurabilityClass::Episode,
            reset_rule: "run_started".to_string(),
        }],
        ..CoreState::empty()
    };
    let tags = [TagMintInput {
        block_id: "m1#0".to_string(),
        kind: "message".to_string(),
        token_count: 11,
        source_bytes: text("tag source").into_bytes(),
    }];
    let marks = [TemporalMarkInput {
        ordinal: 1,
        block_id: "m1#0".to_string(),
        marker_text: text("temporal mark"),
    }];
    let hint = UserHintDecisionInput {
        ordinal: 1,
        block_id: "m1#0".to_string(),
        hint_text: text("user hint"),
    };
    let append = Channel1AppendRow {
        block_id: "m1#0".to_string(),
        reminder_text: text("reminder"),
        fired_at_ms: at_ms,
    };
    let identities = BlockIdentityDelta {
        upserts: [(
            "m1".to_string(),
            vec![BlockIdentity {
                kind_tag: "text".to_string(),
                // As the daemon hands it over: the SHA-256 of the block's bytes, in hex.
                byte_fingerprint: block_digest(&text("typed block")),
            }],
        )]
        .into_iter()
        .collect(),
        ..BlockIdentityDelta::default()
    };
    let covered = CoveredSystemMessageDelta {
        upserts: [(1, text("covered system message"))].into_iter().collect(),
        ..CoveredSystemMessageDelta::default()
    };
    store
        .commit_transform(
            SESSION,
            TransformCommit {
                expected: None,
                core: &core,
                meta: &ModuleMeta::default(),
                consumed_drop_ids: &[],
                first_applied_command_ids: &[],
                history_segment_max_seq: None,
                project_root: Some(PROJECT),
                first_divergence: Some(&format!(r#"{{"note":"{WORD} first divergence"}}"#)),
                pass: None,
                overlays: TransformOverlayBatch {
                    max_seen_ordinal: Some(1),
                    tag_mints: &tags,
                    temporal_marks: &marks,
                    user_hint: Some(&hint),
                    channel1_append: Some(&append),
                    identities: Some(&identities),
                    clear_identities: false,
                    covered_systems: Some(&covered),
                    created_at_ms: at_ms,
                },
            },
        )
        .unwrap();
}

fn write_transform_diagnostics(store: &MemoryStore, at_ms: i64) {
    store.trace_pass_received(SESSION, at_ms).unwrap();
    store
        .trace_pass_rejected(SESSION, &text("reject error"), at_ms)
        .unwrap();
}

fn write_transform_overlays(store: &MemoryStore, at_ms: i64) {
    assert!(
        store
            .append_channel1_nudge(SESSION, "m2#0", &text("nudge"), at_ms)
            .unwrap()
    );
    assert!(
        store
            .append_user_hint(SESSION, "m2#0", &text("hint"), at_ms)
            .unwrap()
    );
}

fn write_command_ledgers(store: &MemoryStore, at_ms: i64) {
    store
        .append_pending_agent_drops_with_command(
            SESSION,
            Some("command-1"),
            &["m1#0".to_string()],
            at_ms,
            false,
        )
        .unwrap();
    store
        .record_recomp_command(SESSION, "recomp-1", "started", at_ms)
        .unwrap();
    store
        .record_wrapup_command(
            SESSION,
            "wrapup-1",
            "completed",
            1,
            &text("wrapup summary"),
            at_ms,
        )
        .unwrap();
}

fn write_tags(store: &MemoryStore, at_ms: i64) {
    let tags = [TagMintInput {
        block_id: "m3#0".to_string(),
        kind: "message".to_string(),
        token_count: 7,
        source_bytes: text("tag source").into_bytes(),
    }];
    store.mint_or_get_tags(SESSION, &tags, at_ms).unwrap();
}

fn write_session_note(store: &MemoryStore, at_ms: i64) {
    store
        .insert_note(NoteInput {
            project_path: PROJECT,
            route_project_root: None,
            session_id: SESSION,
            content: &text("session note"),
            surface_condition: Some(&text("session note condition")),
            anchor_block_id: Some("anchor"),
            now_ms: at_ms,
        })
        .unwrap();
}

fn write_project_note(store: &MemoryStore, at_ms: i64) {
    store
        .insert_project_note(NoteWriteInput {
            project_path: PROJECT,
            route_project_root: None,
            session_id: Some(SESSION),
            content: &text("project note"),
            surface_condition: Some(&text("project note condition")),
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: at_ms,
        })
        .unwrap();
}

fn write_history_segments(store: &MemoryStore, _at_ms: i64) {
    store
        .commit(SESSION, None, &CoreState::empty(), &ModuleMeta::default())
        .unwrap();
    let summary = text("summary of the talk");
    store
        .replace_history_segments(
            SESSION,
            &[StoredHistorySegment {
                sequence: 1,
                start_message: 10,
                end_message: 19,
                start_message_id: "m10".to_string(),
                end_message_id: "m19".to_string(),
                title: text("title"),
                content: summary.clone(),
                p1: Some(summary),
                ..StoredHistorySegment::default()
            }],
        )
        .unwrap();
}

fn write_workspace(store: &MemoryStore, _at_ms: i64) {
    store
        .seed_workspace_member(
            "workspace-h143",
            PROJECT,
            &format!(r#"["CONSTRAINTS","{WORD} category"]"#),
        )
        .unwrap();
}

const STORE_UUID: &str = "0123456789abcdef0123456789abcdef";

fn write_authority_route(store: &MemoryStore, _at_ms: i64) {
    store
        .authority_begin_prepare(STORE_UUID, PROJECT, "notes")
        .unwrap();
    store
        .bind_authority_route(STORE_UUID, PROJECT, "/route/h143")
        .unwrap();
}

fn write_authority_control(store: &MemoryStore, _at_ms: i64) {
    store
        .authority_begin_prepare(STORE_UUID, PROJECT, "notes")
        .unwrap();
}

fn write_facade_ledger(store: &MemoryStore, _at_ms: i64) {
    let response = format!(r#"{{"result":"{WORD} facade answer"}}"#);
    store
        .with_facade_command(
            "/route/h143",
            PROJECT,
            "notes",
            "scope",
            "tool",
            "write",
            Some("command-1"),
            |_| Ok(response.clone().into_bytes()),
        )
        .unwrap();
}

fn write_memory_capture(store: &MemoryStore, at_ms: i64) {
    use crate::memory_capture::{CaptureEnqueue, CaptureSource};
    let said = text("stated fact. Use staging port 4321.");
    let result = store
        .enqueue_memory_capture(
            CaptureSource {
                project: PROJECT,
                harness: "pi",
                session_id: SESSION,
                message_id: "m1",
                role: "user",
                text: &said,
            },
            at_ms,
        )
        .unwrap();
    assert!(
        matches!(result, CaptureEnqueue::Accepted { .. }),
        "{result:?}"
    );
}

const WRITERS: &[Writer] = &[
    Writer {
        family: DurableWriteFamily::CacheState,
        path: "commit_transform",
        of: "",
        before: nothing,
        write: write_cache_state,
    },
    Writer {
        family: DurableWriteFamily::TransformDiagnostics,
        path: "trace_pass_received + trace_pass_rejected",
        of: "",
        before: nothing,
        write: write_transform_diagnostics,
    },
    Writer {
        family: DurableWriteFamily::TransformOverlays,
        path: "append_channel1_nudge + append_user_hint",
        of: "",
        before: nothing,
        write: write_transform_overlays,
    },
    Writer {
        family: DurableWriteFamily::CommandLedgers,
        path: "reduce, recomp and wrapup commands",
        of: "",
        before: nothing,
        write: write_command_ledgers,
    },
    Writer {
        family: DurableWriteFamily::Tags,
        path: "mint_or_get_tags",
        of: "",
        before: nothing,
        write: write_tags,
    },
    Writer {
        family: DurableWriteFamily::Notes,
        path: "insert_note (a session note)",
        of: "session notes",
        before: nothing,
        write: write_session_note,
    },
    Writer {
        family: DurableWriteFamily::Notes,
        path: "insert_project_note",
        of: "project notes",
        before: nothing,
        write: write_project_note,
    },
    Writer {
        family: DurableWriteFamily::HistorySegments,
        path: "replace_history_segments",
        of: "",
        before: nothing,
        write: write_history_segments,
    },
    Writer {
        family: DurableWriteFamily::WorkspaceProfileMemory,
        path: "seed_workspace_member",
        of: "",
        before: nothing,
        write: write_workspace,
    },
    Writer {
        family: DurableWriteFamily::AuthorityRoutes,
        path: "bind_authority_route",
        of: "",
        before: nothing,
        write: write_authority_route,
    },
    Writer {
        family: DurableWriteFamily::AuthorityControl,
        path: "authority_begin_prepare",
        of: "",
        before: nothing,
        write: write_authority_control,
    },
    Writer {
        family: DurableWriteFamily::FacadeMutationLedger,
        path: "with_facade_command",
        of: "",
        before: nothing,
        write: write_facade_ledger,
    },
    Writer {
        family: DurableWriteFamily::MemoryCapture,
        path: "enqueue_memory_capture",
        of: "",
        before: nothing,
        write: write_memory_capture,
    },
    Writer {
        family: DurableWriteFamily::CommandLedgers,
        path: "begin_memory_classifier_receipt",
        of: "",
        before: nothing,
        write: write_classifier_receipt,
    },
    Writer {
        family: DurableWriteFamily::NoteEvaluationLedgers,
        path: "acquire + complete_note_evaluation",
        of: "",
        before: nothing,
        write: write_note_evaluation,
    },
    Writer {
        family: DurableWriteFamily::ChunkTranscripts,
        path: "publish_history_summarizer_chunk",
        of: "",
        before: nothing,
        write: write_summarizer_publication,
    },
    Writer {
        family: DurableWriteFamily::HistorySummarizerSideChannels,
        path: "publish_history_summarizer_chunk + drain",
        of: "",
        before: nothing,
        write: write_summarizer_publication_drained,
    },
    Writer {
        family: DurableWriteFamily::AuthoritySeedRows,
        path: "seed_authority_rows",
        of: "seeded project notes",
        before: nothing,
        write: write_authority_seed,
    },
    Writer {
        family: DurableWriteFamily::LineageCopies,
        path: "descend_lineage",
        of: "session notes",
        before: write_lineage_prior,
        write: write_lineage_copy,
    },
    Writer {
        family: DurableWriteFamily::MemoryReviewerJobs,
        path: "reserve_memory_reviewer_job",
        of: "",
        before: nothing,
        write: write_reviewer_job,
    },
    Writer {
        family: DurableWriteFamily::ContradictionCandidates,
        path: "replace_candidates_for_descriptor",
        of: "",
        before: nothing,
        write: write_contradiction_candidates,
    },
    Writer {
        family: DurableWriteFamily::MemoryCapture,
        path: "enqueue + complete_memory_capture",
        of: "",
        before: nothing,
        write: write_memory_capture_completed,
    },
    Writer {
        family: DurableWriteFamily::HistorySummarizerSideChannels,
        path: "publish with an undelivered event",
        of: "",
        before: nothing,
        write: write_summarizer_publication_undelivered,
    },
    Writer {
        family: DurableWriteFamily::AuthoritySeedRows,
        path: "apply_authority_state_sync",
        of: "",
        before: nothing,
        write: write_state_sync,
    },
    Writer {
        family: DurableWriteFamily::NoteEvaluationLedgers,
        path: "a poll that finds no work",
        of: "",
        before: nothing,
        write: write_note_evaluation_no_work,
    },
    Writer {
        family: DurableWriteFamily::CommandLedgers,
        path: "begin_memory_classifier_attempt",
        of: "",
        before: nothing,
        write: write_classifier_attempt,
    },
    Writer {
        family: DurableWriteFamily::MemoryReviewerJobs,
        path: "freeze_selection",
        of: "",
        before: nothing,
        write: write_frozen_selection,
    },
    Writer {
        family: DurableWriteFamily::AuthoritySeedRows,
        path: "seed_authority_rows (a session's note)",
        of: "seeded session notes",
        before: nothing,
        write: write_authority_seed_of_a_session_note,
    },
    Writer {
        family: DurableWriteFamily::Notes,
        path: "claim_note_delivery",
        of: "project notes",
        before: nothing,
        write: write_note_delivery,
    },
    Writer {
        family: DurableWriteFamily::HistorySummarizerSideChannels,
        path: "a pending publication, seeded by SQL",
        of: "",
        before: nothing,
        write: write_pending_publication,
    },
];

/// A directory of its own for one run: under `ROW_ENDS_ROOT` where that is set, and kept there.
fn run_dir(name: &str) -> (PathBuf, Option<tempfile::TempDir>) {
    match std::env::var_os("ROW_ENDS_ROOT") {
        Some(root) => {
            let dir = PathBuf::from(root).join(name);
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            (dir, None)
        }
        None => {
            let temp = tempfile::tempdir().unwrap();
            (temp.path().to_path_buf(), Some(temp))
        }
    }
}

fn show(delta: &BTreeMap<String, (i64, i64)>) -> String {
    delta
        .iter()
        .map(|(table, (rows, word))| format!("{table} {rows:+}/{word:+}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Which tables each writer's rows stand in: `table rows/rows-with-the-word`.
#[test]
fn row_ends_discovery() {
    for (index, writer) in WRITERS.iter().enumerate() {
        let (dir, _keep) = run_dir(&format!("d{index}"));
        let store = MemoryStore::open(&descriptor(&dir)).unwrap();
        (writer.before)(&store, now_ms());
        let before = census(&dir);
        (writer.write)(&store, now_ms());
        let after = census(&dir);
        println!(
            "WRITE {:?} [{}]: {}",
            writer.family,
            writer.path,
            show(&grown(&before, &after))
        );
    }
}

/// A History Summarizer publication: the summary, the transcript of its chunk, and one piece of
/// each side channel, drained as the daemon drains them.
fn write_summarizer_publication(store: &MemoryStore, at_ms: i64) {
    store
        .commit_with_block_identities_for_test(
            SESSION,
            None,
            &CoreState::empty(),
            &publishing_meta(),
            &selected_identity_delta(),
        )
        .unwrap();
    let event = HistorySummarizerEventCandidate {
        kind: "causal_incident".into(),
        fields_json: format!(r#"{{"what":"{WORD} event"}}"#),
        created_at: at_ms,
        harness: "module".into(),
        ..Default::default()
    };
    let primer = HistorySummarizerPrimerCandidate {
        project_path: PROJECT.into(),
        session_id: SESSION.into(),
        question: text("primer question"),
        source_history_segment_start: Some(10),
        source_history_segment_end: Some(20),
        source_start_message_id: "m10".into(),
        source_end_message_id: "m20".into(),
        source_message_time: at_ms,
        created_at: at_ms,
    };
    let user_memory = HistorySummarizerUserMemoryCandidate {
        content: text("user memory candidate"),
        session_id: SESSION.into(),
        source_history_segment_start: Some(10),
        source_history_segment_end: Some(20),
        created_at: at_ms,
    };
    let segment = StoredHistorySegment {
        start_message: 10,
        end_message: 20,
        end_message_id: "m20".into(),
        title: text("published title"),
        content: text("published summary"),
        created_at: at_ms,
        ..Default::default()
    };
    let transcript = format!("U: {WORD} said in the chunk");
    let expected = store.load(SESSION).unwrap().row_version;
    store
        .publish_history_summarizer_chunk(HistorySummarizerPublishRequest {
            session_id: SESSION,
            expected_row_version: expected,
            expected_revert_epoch: 0,
            predicate: &publish_predicate(),
            project_path: PROJECT,
            history_segments: &[segment],
            events: std::slice::from_ref(&event),
            primer_candidates: std::slice::from_ref(&primer),
            user_memory_candidates: std::slice::from_ref(&user_memory),
            publication_floor_ordinal: 21,
            chunk_transcript: Some(&transcript),
            memory_reviewer_nonadmission: None,
            memory_reviewer_activation: None,
            published_at_ms: at_ms,
        })
        .unwrap();
}

fn write_summarizer_publication_drained(store: &MemoryStore, at_ms: i64) {
    write_summarizer_publication(store, at_ms);
    let drained = store
        .drain_history_summarizer_side_channels(SESSION, i64::MAX, 32)
        .unwrap();
    assert_eq!(drained.failed, 0, "{drained:?}");
}

fn write_note_evaluation(store: &MemoryStore, at_ms: i64) {
    let preparing = store
        .authority_begin_prepare("ctx", EVAL_PROJECT, "notes")
        .unwrap();
    store
        .authority_finish_prepare(
            "ctx",
            EVAL_PROJECT,
            "notes",
            preparing.generation,
            "hash",
            "hash",
            true,
        )
        .unwrap();
    eval_note(store, &text("watched note"));
    let claim = eval_claim(store, "acq-h143", 0, at_ms);
    store
        .complete_note_evaluation(
            EVAL_PROJECT,
            &claim.claim_id,
            "comp-h143",
            "eval-a",
            0,
            at_ms + 50,
            |_, _| Err(text("evaluation error")),
        )
        .unwrap();
}

fn write_authority_seed(store: &MemoryStore, _at_ms: i64) {
    let rows = [AuthoritySeedRow {
        source_row_id: 1,
        snapshot: serde_json::json!({
            "id": 1,
            "project_path": PROJECT,
            "session_id": SESSION,
            "content": text("seeded note"),
            "status": "active"
        }),
    }];
    store
        .seed_authority_rows(STORE_UUID, PROJECT, "notes", &rows)
        .unwrap();
}

/// The copy a new session key takes of a prior key's rows: the prior key is another session,
/// `PRIOR`, written through the cache-state and the publication paths.
fn write_lineage_prior(store: &MemoryStore, _at_ms: i64) {
    store
        .insert_note(NoteInput {
            project_path: PROJECT,
            route_project_root: None,
            session_id: PRIOR,
            content: &text("prior session note"),
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    store
        .commit(
            PRIOR,
            None,
            &CoreState {
                boundary_id: "boundary".to_string(),
                frozen_units: vec![cache_stability::FrozenUnit {
                    key: "unit".to_string(),
                    kind: "drop".to_string(),
                    frozen_payload: text("prior frozen payload"),
                    durability_class: cache_stability::DurabilityClass::Episode,
                    reset_rule: "run_started".to_string(),
                }],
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
    let summary = text("prior summary");
    store
        .replace_history_segments(
            PRIOR,
            &[StoredHistorySegment {
                sequence: 1,
                start_message: 1,
                end_message: 3,
                start_message_id: "m1".to_string(),
                end_message_id: "m3".to_string(),
                title: text("prior title"),
                content: summary.clone(),
                p1: Some(summary),
                ..StoredHistorySegment::default()
            }],
        )
        .unwrap();
}

fn write_lineage_copy(store: &MemoryStore, at_ms: i64) {
    let constituents = [LineageConstituent {
        prior_key: PRIOR.to_string(),
        new_key: SESSION.to_string(),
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
            target_key: SESSION,
            expected_target_row_version: None,
            edge_id: 1,
            prior_key: PRIOR,
            prior_epoch: 0,
            new_epoch: 1,
            constituents: &constituents,
            compaction_observed: true,
            anchor: Some(&anchor),
            now_ms: at_ms,
        })
        .unwrap();
    assert_eq!(outcome.disposition, LineageDescentDisposition::Descended);
}

fn write_reviewer_job(store: &MemoryStore, at_ms: i64) {
    use crate::memory_reviewer_jobs::{
        CausalInputs, EvidenceAvailability, ProducerBinding, ReviewTarget,
    };
    let inputs = CausalInputs {
        target: ReviewTarget::StagedSubject {
            kernel_incarnation: "0a".repeat(16),
            candidate_id: "cand-h143".to_string(),
            payload_digest: "0d".repeat(32),
        },
        question_template: "extracted_facts".to_string(),
        signals: vec!["contradiction".to_string()],
        required_evidence: vec![EvidenceAvailability {
            evidence_id: "ev-1".to_string(),
            available: true,
        }],
        policy_versions: BTreeMap::from([("disclosure".to_string(), "3".to_string())]),
    };
    let producer = ProducerBinding {
        producer: "history-summarizer".to_string(),
        firing_id: "firing-h143".to_string(),
        ordinal: 0,
    };
    store
        .reserve_memory_reviewer_job(PROJECT, &producer, &inputs, at_ms)
        .unwrap();
}

const PROJECT_DIGEST: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn write_contradiction_candidates(store: &MemoryStore, at_ms: i64) {
    use crate::contradiction_candidates::{CandidateCaps, CandidateScore, DescriptorCandidates};
    let rows = [CandidateScore {
        decision_object_id: "d1",
        decision_id: "d1",
        matched_terms: 3,
        decision_terms: 4,
    }];
    store
        .replace_candidates_for_descriptor(
            &DescriptorCandidates {
                project_digest: PROJECT_DIGEST,
                evidence_id: "ev-1",
                publish_tip: 10,
                kernel_incarnation_id: STORE_UUID,
                matcher_digest: &"c".repeat(64),
                created_at_ms: at_ms,
                rows: &rows,
            },
            CandidateCaps {
                per_descriptor: 4,
                per_project: 4096,
            },
        )
        .unwrap();
}

/// The request whose digest a classifier receipt keeps: the prompt body holds the word.
fn classifier_request() -> serde_json::Value {
    serde_json::json!({
        "task": "classify",
        "prompt_body": text("memory the classifier is shown"),
        "items": ["mcm_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"],
    })
}

fn write_classifier_receipt(store: &MemoryStore, at_ms: i64) {
    use crate::memory_classifier_ledger::{
        MemoryClassifierReceiptBinding, MemoryClassifierReceiptKey,
        memory_classifier_request_digest,
    };
    store
        .begin_memory_classifier_receipt(
            MemoryClassifierReceiptKey {
                project: PROJECT,
                producer: "memory_classifier.run_task",
                operation_key: "command-1",
            },
            &MemoryClassifierReceiptBinding {
                database_incarnation_id: "context-store-0123456789abcdef".to_string(),
                authority_generation: 3,
                request_digest: memory_classifier_request_digest(&classifier_request()).unwrap(),
                ledger_session: SESSION.to_string(),
                command_id: "cmd-1".to_string(),
            },
            at_ms,
        )
        .unwrap();
}

/// Applies one end as the store offers it and hands the store back. `None` where no run of this
/// crate reaches the end. An end that needs a write of its own to make a clock tick writes rows
/// that hold [`HELPER`] in an identifier.
fn apply_end(end: RowEnd, dir: &Path, store: MemoryStore) -> Option<MemoryStore> {
    let now = now_ms();
    match end {
        RowEnd::Call("session.delete") => {
            // The daemon's `session.delete` calls these two, in this order, with the project
            // the session's notes stand under (`crates/daemon/src/lib.rs`, `delete_session`).
            store.delete_session(SESSION, PROJECT).unwrap();
            store.delete_session(SESSION, EVAL_PROJECT).unwrap();
            store.truncate_write_ahead_log().unwrap();
        }
        RowEnd::Call("session.recomp") => {
            let Some(row_version) = store.load(SESSION).unwrap().row_version else {
                return Some(store);
            };
            store
                .reset_session_for_recomp(SESSION, Some(row_version))
                .unwrap();
        }
        RowEnd::Clock("prune_transform_session_roots") => {
            // The open prunes roots idle for 30 days, and only where the store holds a write
            // of the last 30 days: another session's commit stands for it.
            // The store stamps a session's activity from the host's clock, so the stamp is set
            // back here, as the crate's own test of the prune sets it.
            store
                .with_fenced_conn_for_test(|tx| {
                    tx.execute(
                        "UPDATE cache_state SET last_activity_at = ?1 WHERE session_id = ?2",
                        params![long_ago_ms(), SESSION],
                    )
                })
                .unwrap();
            let helper = format!("ses-{HELPER}");
            store
                .commit_transform(
                    &helper,
                    TransformCommit {
                        expected: None,
                        core: &CoreState::empty(),
                        meta: &ModuleMeta::default(),
                        consumed_drop_ids: &[],
                        first_applied_command_ids: &[],
                        history_segment_max_seq: None,
                        project_root: Some("/proj/other"),
                        first_divergence: None,
                        pass: None,
                        overlays: TransformOverlayBatch {
                            created_at_ms: now,
                            ..Default::default()
                        },
                    },
                )
                .unwrap();
            drop(store);
            return Some(MemoryStore::open(&descriptor(dir)).unwrap());
        }
        RowEnd::Clock("prune_terminal_captures") => {
            // The prune runs inside an enqueue, at most once an hour of the caller's clock; it
            // drops the text of a source that waited seven days only where the reading before
            // it is one to two hours old, and deletes a row 30 days behind that. Three
            // enqueues of another session hand it those readings.
            use crate::memory_capture::CaptureSource;
            let hour = 60 * 60 * 1000;
            let month = 31 * 24 * hour;
            for (index, at_ms) in [now, now + hour + hour / 2, now + month + 2 * hour]
                .into_iter()
                .enumerate()
            {
                let message = format!("m{index}-{HELPER}");
                store
                    .enqueue_memory_capture(
                        CaptureSource {
                            project: PROJECT,
                            harness: "pi",
                            session_id: &format!("ses-{HELPER}"),
                            message_id: &message,
                            role: "user",
                            text: "another message of another session",
                        },
                        at_ms,
                    )
                    .unwrap();
            }
        }
        RowEnd::Clock("collect_ledgers_tx") => {
            // The collection runs inside a poll for work.
            let _ = store.acquire_note_evaluation(
                EVAL_PROJECT,
                &format!("acq-{HELPER}"),
                "eval-a",
                0,
                1,
                |_| NoteEvalSelection::NoWork {
                    cycle_exhausted: false,
                },
                now,
            );
        }
        RowEnd::Clock("retire_settled_memory_reviewer_jobs") => {
            // The daemon's reviewer lifecycle calls the two in this order
            // (`crates/daemon/src/memory_reviewer/lifecycle.rs`).
            store.expire_memory_reviewer_work(now).unwrap();
            store.retire_settled_memory_reviewer_jobs(now).unwrap();
        }
        RowEnd::Delivered("drain_history_summarizer_side_channels") => {
            store
                .drain_history_summarizer_side_channels(SESSION, i64::MAX, 32)
                .unwrap();
        }
        RowEnd::Delivered("commit_transform") => {
            // The pass that applies a queued drop names it consumed in its commit.
            let loaded = store.load(SESSION).unwrap();
            let consumed: Vec<i64> = store
                .load_pending_agent_drops(SESSION)
                .unwrap()
                .iter()
                .map(|drop| drop.id)
                .collect();
            store
                .commit_transform(
                    SESSION,
                    TransformCommit {
                        expected: loaded.row_version,
                        core: &loaded.core,
                        meta: &loaded.meta,
                        consumed_drop_ids: &consumed,
                        first_applied_command_ids: &[],
                        history_segment_max_seq: None,
                        project_root: None,
                        first_divergence: None,
                        pass: None,
                        overlays: TransformOverlayBatch::default(),
                    },
                )
                .unwrap();
        }
        RowEnd::Displaced("with_facade_command") => {
            // 512 later commands of the same scope push the first one out.
            for index in 0..512 {
                store
                    .with_facade_command(
                        "/route/h143",
                        PROJECT,
                        "notes",
                        "scope",
                        "tool",
                        "write",
                        Some(&format!("command-{HELPER}-{index}")),
                        |_| Ok(br#"{"result":"later"}"#.to_vec()),
                    )
                    .unwrap();
            }
        }
        RowEnd::Displaced("replace_candidates_for_descriptor") => {
            // A later set of the same descriptor that names no decision of the first.
            use crate::contradiction_candidates::{CandidateCaps, DescriptorCandidates};
            store
                .replace_candidates_for_descriptor(
                    &DescriptorCandidates {
                        project_digest: PROJECT_DIGEST,
                        evidence_id: "ev-1",
                        publish_tip: 11,
                        kernel_incarnation_id: STORE_UUID,
                        matcher_digest: &"c".repeat(64),
                        created_at_ms: now,
                        rows: &[],
                    },
                    CandidateCaps {
                        per_descriptor: 4,
                        per_project: 4096,
                    },
                )
                .unwrap();
        }
        RowEnd::Displaced("apply_authority_state_sync") => {
            // A later sync that carries an empty profile and no workspace.
            if store.load(SESSION).unwrap().row_version.is_none() {
                store
                    .commit(SESSION, None, &CoreState::empty(), &ModuleMeta::default())
                    .unwrap();
            }
            let seq = store.load(SESSION).unwrap().meta.shadow_seq;
            store
                .apply_authority_state_sync(ModuleStateSyncRequest {
                    session_id: SESSION,
                    project_path: PROJECT,
                    user_profile_present: true,
                    workspace_present: true,
                    ..history_segment_sync(seq, &[])
                })
                .unwrap();
        }
        RowEnd::Displaced("evict_chunk_transcripts_tx") => {
            // Nine later transcripts of 1 MiB each pass the session's 8 MiB.
            publish_transcripts(&store, SESSION, 100, 9, now, 1024 * 1024);
        }
        RowEnd::Displaced("authority_begin_prepare") => {
            // A second prepare of the same authority starts its seed anew.
            let _ = store.authority_begin_prepare(STORE_UUID, PROJECT, "notes");
        }
        _ => return None,
    }
    Some(store)
}

/// Every end that a family names for a table of this store, `session.delete` first: a run
/// applies each of them behind each writer, so an end that no family names for a table shows too.
fn ends_to_apply() -> Vec<RowEnd> {
    let mut ends = vec![RowEnd::Call("session.delete")];
    for family in DurableWriteFamily::ALL {
        for rows in family.rows() {
            for end in rows.ends() {
                let applies = !matches!(end, RowEnd::StoreRemoval | RowEnd::WithOwner);
                if applies && !rows.is_kernel() && !ends.contains(end) {
                    ends.push(*end);
                }
            }
        }
    }
    ends
}

/// Every end that a family names for `table`, for rows of the kind `of` where the table has
/// more than one kind.
fn declared_ends(table: &str, of: &str) -> Vec<RowEnd> {
    let mut ends: Vec<RowEnd> = Vec::new();
    for family in DurableWriteFamily::ALL {
        for rows in family.rows() {
            if rows.is_kernel()
                || rows.table() != table
                || !(rows.kind().is_empty() || rows.kind() == of)
            {
                continue;
            }
            for end in rows.ends() {
                if !ends.contains(end) {
                    ends.push(*end);
                }
            }
        }
    }
    ends
}

/// The tables of scan receipts, each with the expression that names one row for good: the
/// store mints these ids and gives none twice.
const SCAN_TABLES: [(&str, &str); 6] = [
    ("scan_batches", "scan_batch_id"),
    ("scan_owner_scopes", "owner_scope_id"),
    ("scan_domain_owners", "domain_owner_id"),
    ("field_scans", "scan_id"),
    ("scan_owner_copies", "owner_copy_id"),
    ("scan_detections", "scan_id || ':' || detection_ordinal"),
];

/// The receipt rows the store holds, by table.
fn scan_ids(dir: &Path) -> BTreeMap<&'static str, BTreeSet<String>> {
    let conn =
        Connection::open_with_flags(dir.join("memory.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    SCAN_TABLES
        .iter()
        .map(|(table, id)| {
            let ids = conn
                .prepare(&format!("SELECT {id} FROM {table}"))
                .unwrap()
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            (*table, ids)
        })
        .collect()
}

/// What one end left of what one writer wrote into one table: rows and rows with the word.
struct Outcome {
    family: DurableWriteFamily,
    path: &'static str,
    of: &'static str,
    end: RowEnd,
    table: String,
    written: (i64, i64),
    left: (i64, i64),
}

fn run_every_end_behind_every_writer() -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for (number, end) in ends_to_apply().into_iter().enumerate() {
        for (index, writer) in WRITERS.iter().enumerate() {
            let (dir, _keep) = run_dir(&format!("e{number}w{index}"));
            let store = MemoryStore::open(&descriptor(&dir)).unwrap();
            let at_ms = match end {
                RowEnd::Clock(_) => long_ago_ms(),
                _ => now_ms(),
            };
            (writer.before)(&store, at_ms);
            let (opened, opened_scans) = (census(&dir), scan_ids(&dir));
            (writer.write)(&store, at_ms);
            let (written, written_scans) = (census(&dir), scan_ids(&dir));
            let _store = apply_end(end, &dir, store)
                .unwrap_or_else(|| panic!("{end:?} is named by a family and applied by no run"));
            let (ended, ended_scans) = (census(&dir), scan_ids(&dir));
            let mut push = |table: &str, written: (i64, i64), left: (i64, i64)| {
                outcomes.push(Outcome {
                    family: writer.family,
                    path: writer.path,
                    of: writer.of,
                    end,
                    table: table.to_string(),
                    written,
                    left,
                });
            };
            for (table, delta) in grown(&opened, &written) {
                if !is_scan(&table) {
                    let left = (
                        ended[&table].0 - opened[&table].0,
                        ended[&table].1 - opened[&table].1,
                    );
                    push(&table, delta, left);
                }
            }
            // A receipt is the writer's where the write made it, and left where the end kept it.
            for (table, _) in SCAN_TABLES {
                let own: BTreeSet<&String> = written_scans[table]
                    .difference(&opened_scans[table])
                    .collect();
                let left = own
                    .iter()
                    .filter(|id| ended_scans[table].contains(**id))
                    .count();
                if !own.is_empty() {
                    push(table, (own.len() as i64, 0), (left as i64, 0));
                }
            }
        }
    }
    outcomes
}

/// Whether the end took what the writer wrote into the table. An end that works through later
/// rows of the same session leaves those rows, so there the rows that hold the word decide.
fn gone(outcome: &Outcome) -> bool {
    match outcome.end {
        RowEnd::Displaced("evict_chunk_transcripts_tx") => outcome.left.1 == 0,
        _ => outcome.left == (0, 0),
    }
}

fn is_scan(table: &str) -> bool {
    SCAN_TABLES.iter().any(|(scan, _)| *scan == table)
}

fn nothing(_store: &MemoryStore, _at_ms: i64) {}

/// Prints three kinds of line and fails where a run and a family's declaration disagree.
///
/// `RUN family | path | end | table | written rows/with the word | left rows/with the word`,
/// for each writer, end and table the writer left rows in.
/// `SCRUB ...` for an end that kept a row and took the word out of it.
/// `TABLE family | table | kind of rows | words | end | what the runs show`, for each table a
/// family names and each end it names for it.
#[test]
fn row_ends_runs() {
    let outcomes = run_every_end_behind_every_writer();
    let mut faults = Vec::new();
    for outcome in &outcomes {
        let Outcome {
            family,
            path,
            end,
            table,
            written,
            left,
            ..
        } = outcome;
        println!(
            "RUN {family:?} | {path} | {end:?} | {table} | {}/{} | {}/{}",
            written.0, written.1, left.0, left.1
        );
        if is_scan(table) {
            continue;
        }
        let named = declared_ends(table, outcome.of).contains(end);
        if named && !gone(outcome) {
            faults.push(format!(
                "{family:?} [{path}]: {end:?} is named for {table} and left {left:?} of {written:?}"
            ));
        }
        if !named && left.0 < written.0 {
            faults.push(format!(
                "{family:?} [{path}]: {end:?} is not named for {table} and took rows: {left:?} of {written:?}"
            ));
        }
        if left.0 == written.0 && left.1 < written.1 {
            println!(
                "SCRUB {family:?} | {path} | {end:?} | {table} | the word left {} of {} rows",
                written.1 - left.1,
                written.1
            );
        }
    }

    // The receipts of a scan go with the rows the scan was of.
    let mut followed = (0, 0);
    for (index, outcome) in outcomes.iter().enumerate() {
        let same_run = |other: &&Outcome| other.path == outcome.path && other.end == outcome.end;
        if outcomes[..index].iter().any(|other| same_run(&other)) {
            continue;
        }
        let data: Vec<&Outcome> = outcomes
            .iter()
            .filter(same_run)
            .filter(|other| !is_scan(&other.table))
            .collect();
        let scans: Vec<&Outcome> = outcomes
            .iter()
            .filter(same_run)
            .filter(|other| is_scan(&other.table))
            .collect();
        if data.iter().all(|other| other.left == (0, 0)) && !data.is_empty() {
            followed.0 += 1;
            // A scope row stays while another owner of the scope stands, as the rows an end
            // writes to make a clock tick do.
            let orphaned = |scan: &&Outcome| scan.table != "scan_owner_scopes" && scan.left.0 != 0;
            if scans.iter().any(orphaned) {
                println!(
                    "ORPHANED {:?} | {} | {:?} | every row of the writer went and receipts of their scans stay",
                    outcome.family, outcome.path, outcome.end
                );
            }
        } else if data.iter().all(|other| other.left.0 >= other.written.0) {
            followed.1 += 1;
            if scans.iter().any(|scan| scan.left.0 < scan.written.0) {
                println!(
                    "RECEIPTS {:?} | {} | {:?} | the rows stayed and receipts of their scans went",
                    outcome.family, outcome.path, outcome.end
                );
            }
        }
    }

    for family in DurableWriteFamily::ALL {
        for rows in family.rows() {
            let reached: Vec<&Outcome> = outcomes
                .iter()
                .filter(|outcome| outcome.family == *family && outcome.table == rows.table())
                .filter(|outcome| rows.kind().is_empty() || outcome.of == rows.kind())
                .collect();
            let holds = rows.holds();
            let words = match (holds.words, holds.word_digest) {
                (true, None) => "words".to_string(),
                (true, Some(column)) => format!("words and a digest of them in {column}"),
                (false, Some(column)) => format!("a digest of words in {column}"),
                (false, None) => "no words".to_string(),
            };
            for end in rows.ends() {
                let shown = match end {
                    _ if rows.is_kernel() => "no run of this crate".to_string(),
                    RowEnd::WithOwner => format!(
                        "gone in {} of {} runs that took every row of the writer; {} runs kept rows",
                        followed.0, followed.0, followed.1
                    ),
                    RowEnd::StoreRemoval => match reached.len() {
                        0 => "no run reaches it".to_string(),
                        runs => format!("still there behind each of {runs} runs"),
                    },
                    _ => {
                        let own: Vec<&&Outcome> = reached
                            .iter()
                            .filter(|outcome| outcome.end == *end)
                            .collect();
                        let other = outcomes.iter().find(|outcome| {
                            outcome.end == *end
                                && outcome.table == rows.table()
                                && (rows.kind().is_empty() || outcome.of == rows.kind())
                        });
                        match (own.is_empty(), other) {
                            (false, _) if own.iter().all(|outcome| gone(outcome)) => {
                                format!("gone in {} of {} runs", own.len(), own.len())
                            }
                            (false, _) => "STILL THERE".to_string(),
                            (true, Some(other)) if gone(other) => {
                                format!("gone behind a write of {:?}", other.family)
                            }
                            (true, Some(_)) => "STILL THERE".to_string(),
                            (true, None) => "no run reaches it".to_string(),
                        }
                    }
                };
                println!(
                    "TABLE {family:?} | {} | {} | {words} | {end:?} | {shown}",
                    rows.table(),
                    rows.kind()
                );
            }
        }
    }
    // The made-up word stands in rows of a table exactly where a family says that the table holds
    // words. A table that no writer reached is left out; the Kernel's are the Kernel driver's.
    let mut held: BTreeMap<&str, bool> = BTreeMap::new();
    for family in DurableWriteFamily::ALL {
        for rows in family.rows().iter().filter(|rows| !rows.is_kernel()) {
            held.insert(rows.table(), rows.holds().words);
        }
    }
    for (table, words) in held {
        let written: Vec<&Outcome> = outcomes
            .iter()
            .filter(|outcome| outcome.table == table)
            .collect();
        let seen = written.iter().any(|outcome| outcome.written.1 > 0);
        match written.is_empty() {
            true => println!("HOLDS {table} | named {words} | no writer reaches it"),
            false => println!("HOLDS {table} | named {words} | the word stood in its rows: {seen}"),
        }
        if !written.is_empty() && seen != words {
            faults.push(format!(
                "{table}: a family says words: {words}, and the word stood in its rows: {seen}"
            ));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// The capture job id as `memory_capture::job_id` builds it, worked here from its inputs: a
/// SHA-256 over a domain string and, each behind its length, the project, the harness, the
/// session id, the message id, the role and the stored text.
fn capture_job_id_of(text: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"eidnara-memory-capture-source-v2");
    for part in [PROJECT, "pi", SESSION, "m1", "user", text] {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn capture_said() -> String {
    text("stated fact. Use staging port 4321.")
}

/// A captured message that reached its commit: the store empties its text and keeps the row.
fn write_memory_capture_completed(store: &MemoryStore, at_ms: i64) {
    write_memory_capture(store, at_ms);
    let job_id = capture_job_id_of(&capture_said());
    let row = store.capture_row_for_test(PROJECT, &job_id);
    assert!(store.begin_memory_capture_attempt(row, at_ms).unwrap());
    store.prepare_memory_capture(row, "[]").unwrap();
    assert!(store.complete_memory_capture(row, 7).unwrap());
}

/// A publication whose event could not be delivered with it: the event waits in the outbox.
fn write_summarizer_publication_undelivered(store: &MemoryStore, at_ms: i64) {
    store.fail_next_history_summarizer_side_channel_for_test("event");
    write_summarizer_publication(store, at_ms);
}

/// The state a harness's own store hands over in one sync: the user's profile lines, the
/// workspace, a summary and a hint.
fn write_state_sync(store: &MemoryStore, _at_ms: i64) {
    store
        .commit(SESSION, None, &CoreState::empty(), &ModuleMeta::default())
        .unwrap();
    let profile = [text("user profile line")];
    let workspace = ModuleWorkspaceRow {
        name: "workspace-h143".to_string(),
        share_categories: vec![text("category")],
        members: vec![ModuleWorkspaceMemberRow {
            project_path: PROJECT.to_string(),
            display_name: text("member"),
            display_path: PROJECT.to_string(),
        }],
    };
    let summary = text("synced summary");
    let segments = [StoredHistorySegment {
        sequence: 1,
        start_message: 1,
        end_message: 3,
        start_message_id: "m1".to_string(),
        end_message_id: "m3".to_string(),
        title: text("synced title"),
        content: summary.clone(),
        p1: Some(summary),
        ..StoredHistorySegment::default()
    }];
    store
        .apply_authority_state_sync(ModuleStateSyncRequest {
            session_id: SESSION,
            project_path: PROJECT,
            user_profile: &profile,
            user_profile_present: true,
            workspace: Some(&workspace),
            workspace_present: true,
            ..history_segment_sync(0, &segments)
        })
        .unwrap();
}

fn capture_rows(dir: &Path) -> Vec<(String, String, Option<i64>, Option<i64>)> {
    let conn =
        Connection::open_with_flags(dir.join("memory.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    conn.prepare(
        "SELECT job_id, text, commit_seq, abandoned_at_ms FROM memory_capture_jobs
          WHERE session_id = ?1",
    )
    .unwrap()
    .query_map([SESSION], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

/// A captured message that reached its commit keeps a row whose text is empty and whose id is a
/// digest of that text and of the row's own columns: whoever reads the row confirms a guess of
/// what was typed.
#[test]
fn row_ends_capture_digest() {
    let (dir, _keep) = run_dir("capture-digest");
    let store = MemoryStore::open(&descriptor(&dir)).unwrap();
    write_memory_capture_completed(&store, now_ms());
    let rows = capture_rows(&dir);
    let (job_id, stored, commit_seq, _) = &rows[0];
    let right = capture_job_id_of(&capture_said()) == *job_id;
    let wrong = capture_job_id_of(&text("stated fact. Use staging port 4322.")) == *job_id;
    println!(
        "DIGEST completed capture: text {stored:?}, commit_seq {commit_seq:?}, job_id {job_id}; \
         the digest of the typed message equals it: {right}; of a message one digit off: {wrong}"
    );
    assert!(stored.is_empty() && right && !wrong);
}

/// The capture queue's clock ticks inside an enqueue alone: a message that waits for extraction
/// keeps its text through a restart and through any time in which no later message is captured.
#[test]
fn row_ends_capture_clock() {
    use crate::memory_capture::CaptureSource;
    let (dir, _keep) = run_dir("capture-clock");
    let store = MemoryStore::open(&descriptor(&dir)).unwrap();
    write_memory_capture(&store, long_ago_ms());
    let show = |when: &str| {
        let rows = capture_rows(&dir);
        match rows.first() {
            Some((_, stored, _, abandoned)) => println!(
                "CLOCK {when}: the row stands, its text holds the word: {}, abandoned: {}",
                stored.contains(WORD),
                abandoned.is_some()
            ),
            None => println!("CLOCK {when}: the row is gone"),
        }
    };
    show("queued 400 days ago and never extracted");
    drop(store);
    let store = MemoryStore::open(&descriptor(&dir)).unwrap();
    show("behind a reopen of the store today");
    let now = now_ms();
    let hour = 60 * 60 * 1000;
    let later = |at_ms: i64, message: &str| {
        store
            .enqueue_memory_capture(
                CaptureSource {
                    project: PROJECT,
                    harness: "pi",
                    session_id: &format!("ses-{HELPER}"),
                    message_id: message,
                    role: "user",
                    text: "another message of another session",
                },
                at_ms,
            )
            .unwrap();
    };
    later(now, "m-a");
    show("behind the first later message, today");
    later(now + 3 * hour, "m-b");
    show("behind a second later message, three hours on");
    later(now + 4 * hour + hour / 2, "m-c");
    show("behind a third later message, ninety minutes behind the second");
    later(now + 31 * 24 * hour, "m-d");
    show("behind a fourth later message, 31 days on");
}

/// A poll for evaluation work that finds none: the ledger keeps the decision for its replay.
fn write_note_evaluation_no_work(store: &MemoryStore, at_ms: i64) {
    let preparing = store
        .authority_begin_prepare("ctx", EVAL_PROJECT, "notes")
        .unwrap();
    store
        .authority_finish_prepare(
            "ctx",
            EVAL_PROJECT,
            "notes",
            preparing.generation,
            "hash",
            "hash",
            true,
        )
        .unwrap();
    store
        .acquire_note_evaluation(
            EVAL_PROJECT,
            "acq-no-work-h143",
            "eval-a",
            0,
            1,
            |_| NoteEvalSelection::NoWork {
                cycle_exhausted: false,
            },
            at_ms,
        )
        .unwrap();
}

/// The same queued message as `row_ends_capture_clock`, with no later message at all: a sweep
/// that a clock of the daemon's own would call takes the text at its second hourly reading.
#[test]
fn row_ends_capture_clock_with_a_sweep() {
    let (dir, _keep) = run_dir("capture-sweep");
    let store = MemoryStore::open(&descriptor(&dir)).unwrap();
    write_memory_capture(&store, long_ago_ms());
    drop(store);
    let store = MemoryStore::open(&descriptor(&dir)).unwrap();
    let show = |when: &str, swept: (usize, usize)| {
        let rows = capture_rows(&dir);
        let state = match rows.first() {
            Some((_, stored, _, _)) if stored.contains(WORD) => "the row stands with its text",
            Some(_) => "the row stands, its text gone",
            None => "the row is gone",
        };
        println!(
            "SWEEP {when}: expired {}, deleted {}; {state}",
            swept.0, swept.1
        );
    };
    let now = now_ms();
    let hour = 60 * 60 * 1000;
    show("at the reopen", store.sweep_memory_captures(now).unwrap());
    show(
        "30 seconds on",
        store.sweep_memory_captures(now + 30_000).unwrap(),
    );
    show(
        "one hour on",
        store.sweep_memory_captures(now + hour).unwrap(),
    );
    show("30 days and two hours on, behind hourly sweeps", {
        // The hourly readings between are left out: each finds nothing aged.
        store
            .sweep_memory_captures(now + 30 * 24 * hour + hour)
            .unwrap();
        store
            .sweep_memory_captures(now + 30 * 24 * hour + 2 * hour)
            .unwrap()
    });
}

/// A classifier receipt with one attempt under it.
fn write_classifier_attempt(store: &MemoryStore, at_ms: i64) {
    use crate::memory_classifier_ledger::{
        MemoryClassifierAttemptSpec, MemoryClassifierReceiptKey,
    };
    write_classifier_receipt(store, at_ms);
    store
        .begin_memory_classifier_attempt(
            MemoryClassifierReceiptKey {
                project: PROJECT,
                producer: "memory_classifier.run_task",
                operation_key: "command-1",
            },
            1,
            &MemoryClassifierAttemptSpec {
                attempt_index: 0,
                model: "prov/model-a",
                prompt_template_version: 1,
                system_prompt_hash: &"a".repeat(64),
                schema_version: 1,
                child_session: "eidnara-memory_classifier:classify:0123456789abcdef",
                project_root: PROJECT,
                harness: "pi",
            },
            at_ms,
        )
        .unwrap();
}

/// A page of review subjects that a selection froze for its slot.
fn write_frozen_selection(store: &MemoryStore, at_ms: i64) {
    use crate::memory_reviewer_jobs::{
        CausalInputs, EvidenceAvailability, FrozenSelectionPage, ReviewTarget,
    };
    let page = FrozenSelectionPage {
        references: vec![CausalInputs {
            target: ReviewTarget::StagedSubject {
                kernel_incarnation: "0a".repeat(16),
                candidate_id: "cand-frozen-h143".to_string(),
                payload_digest: "0d".repeat(32),
            },
            question_template: "extracted_facts".to_string(),
            signals: vec!["contradiction".to_string()],
            required_evidence: vec![EvidenceAvailability {
                evidence_id: "ev-1".to_string(),
                available: true,
            }],
            policy_versions: BTreeMap::from([("disclosure".to_string(), "3".to_string())]),
        }],
        next_cursor: None,
    };
    store
        .freeze_selection(PROJECT, "slot-1", "attempt-1", &page, at_ms)
        .unwrap();
}

/// A seed row that carries a session's note.
fn write_authority_seed_of_a_session_note(store: &MemoryStore, _at_ms: i64) {
    let rows = [AuthoritySeedRow {
        source_row_id: 2,
        snapshot: serde_json::json!({
            "id": 2,
            "type": "session",
            "project_path": PROJECT,
            "session_id": SESSION,
            "content": text("seeded session note"),
            "status": "active"
        }),
    }];
    store
        .seed_authority_rows(STORE_UUID, PROJECT, "notes", &rows)
        .unwrap();
}

/// A project note whose condition came true, handed to a session's pass: the delivery row is
/// the session's, the note the project's.
fn write_note_delivery(store: &MemoryStore, at_ms: i64) {
    let note = store
        .insert_project_note(NoteWriteInput {
            project_path: PROJECT,
            route_project_root: None,
            session_id: Some("writer-h143"),
            content: &text("wait for the release"),
            surface_condition: Some(&text("release exists")),
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: at_ms,
        })
        .unwrap();
    let claimed = store.claim_due_note(PROJECT, at_ms + 1).unwrap().unwrap();
    assert_eq!(claimed.id, note.id);
    let evaluated = store
        .write_note_evaluation(NoteEvaluationInput {
            project_path: PROJECT,
            note_id: note.id,
            source_revision: claimed.status_version,
            verdict: true,
            compiled_check: Some("release exists"),
            manifest_json: Some("{}"),
            check_hash: Some("hash"),
            next_due_at: None,
            now_ms: at_ms + 2,
        })
        .unwrap();
    assert!(matches!(evaluated, NoteCasOutcome::Applied(_)));
    let delivered = store
        .claim_note_delivery(PROJECT, SESSION, "pass-1", "pass-1", at_ms + 3)
        .unwrap();
    assert_eq!(delivered.len(), 1);
}

/// A publication parked for a later firing. No call of this crate's surface writes one alone, so
/// the row is seeded by SQL, as the crate's own tests seed it.
fn write_pending_publication(store: &MemoryStore, at_ms: i64) {
    store
        .commit(SESSION, None, &CoreState::empty(), &ModuleMeta::default())
        .unwrap();
    store
        .with_fenced_conn_for_test(|tx| {
            tx.execute(
                "INSERT INTO history_summarizer_pending_publications(
                     session_id, firing_seq, payload_deflate, created_at_ms
                 ) VALUES (?1, 1, ?3, ?2)",
                params![SESSION, at_ms, text("parked summary").into_bytes()],
            )
        })
        .unwrap();
}

/// The digest the daemon stores for one block of a message (`wire::fingerprint`): the SHA-256 of
/// the block's bytes, in hex.
fn block_digest(block: &str) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(block.as_bytes()))
}
