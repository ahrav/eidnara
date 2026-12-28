//! What the rows of each durable-write family hold and what ends them.
//!
//! [`DurableWriteFamily::rows`] matches every family by name, so a family added later does not compile without an answer.
//! The tests hold the declaration's tables, its digest columns and its `session.delete` to the schema of a new store. The
//! other ends, and the Kernel's tables, are names that no test follows. It ends no row.

use crate::{DurableWriteFamily, contradiction_candidates};
use FamilyRows::{All, Kernel, Kind};
use RowEnd::{Call, Clock, Delivered, Displaced, StoreRemoval, WithOwner};
use RowHolds::{Digest, Neither, Words};

/// What removes a row, or empties it of what it holds. A write that puts newer words into a row that stands is no end.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowEnd {
    /// The named sweep takes the row once it is older than the sweep's age.
    Clock(&'static str),
    /// The named wire call or function takes it.
    Call(&'static str),
    /// The row is work that waits, and the named function takes it once the work is done.
    Delivered(&'static str),
    /// It is a receipt of a scan, and goes when `retire_active_scan_domain_owners` retires the owner recorded for it. That
    /// owner can outlast the row that was scanned. A row that a named sweep or call takes with its parent names that end.
    WithOwner,
    /// The named write puts other rows in its place, or pushes it past a cap.
    Displaced(&'static str),
    /// Nothing but the removal of the store's files, for the reason given.
    StoreRemoval(&'static str),
}

/// The most that a row holds of what a person or a model wrote. A column that takes such text from the store's caller
/// counts, whatever today's callers put into it.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowHolds {
    /// The text itself, redacted. A digest of it can stand beside it.
    Words,
    /// No text, and in the named column an unkeyed digest of it, by which a reader of the row confirms a guess.
    Digest(&'static str),
    /// Identifiers, paths, counts, times, and digests of those.
    Neither,
}

/// What a family leaves in one table: the table, what the rows hold, and every end that they have.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyRows {
    /// The rows of a table that all hold the same and end alike.
    All(&'static str, RowHolds, &'static [RowEnd]),
    /// The rows of a table that the second name describes, where the table has others beside them.
    Kind(&'static str, &'static str, RowHolds, &'static [RowEnd]),
    /// The rows of a control table of the Kernel, whose schema this crate does not know and `kernel::schema` lists.
    Kernel(&'static str, RowHolds, &'static [RowEnd]),
}

/// `MemoryStore::delete_session`, which deletes by the column `session_id`.
const DELETE: RowEnd = Call("session.delete");
/// What `session.recomp`, a pass that changes who folds the session, and a revert that leaves nothing folded run.
const RESET: RowEnd = Call("reset_session");
/// Takes what was folded from the messages that a revert took back.
const REVERT: RowEnd = Call("truncate_history_segments_for_revert");
/// Removes the new key's own rows, or overwrites its state, for the copy of a prior key's.
const DESCENT: RowEnd = Displaced("descend_lineage");
const SYNC: RowEnd = Displaced("apply_authority_state_sync");
const NEW_SEED: RowEnd = Displaced("authority_begin_prepare");
const RETIREMENT: RowEnd = Clock("retire_settled_memory_reviewer_jobs");
/// The receipts of a session's history also go past the cap of its rings, while their owner stays.
const SCAN_ENDS: &[RowEnd] = &[WithOwner, Displaced("evict_history_receipts_beyond")];

/// The switch of capture has a row of its own beside these: [`DurableWriteFamily::MemoryCapture`] names it.
const STATE: FamilyRows = Kind(
    "cache_state",
    "a session's",
    Words,
    &[DELETE, RESET, DESCENT],
);
const PASS_TRACE: FamilyRows = All("pass_trace", Words, &[DELETE]);
const PASS_ENDS: &[RowEnd] = &[DELETE, RESET, DESCENT, Displaced("commit_transform")];
const IDENTITIES: FamilyRows = All("block_identities", Digest("identities"), PASS_ENDS);
const FRONTIERS: FamilyRows = All("overlay_frontiers", Neither, &[DELETE, DESCENT]);
const TAGS: FamilyRows = All("tags", Words, &[DELETE, DESCENT]);
const MARKS: FamilyRows = All("temporal_marks", Words, &[DELETE, DESCENT]);
const HINTS: FamilyRows = All("user_hints", Words, &[DELETE, DESCENT, SYNC]);
const NUDGES: FamilyRows = All("channel1_appends", Words, &[DELETE, DESCENT]);
const DROPS: FamilyRows = All(
    "pending_agent_drops",
    Neither,
    &[Delivered("commit_transform"), DELETE],
);
const FOLD_ENDS: &[RowEnd] = &[DELETE, RESET, REVERT];
const SEGMENTS: FamilyRows = All(
    "history_segments",
    Words,
    &[DELETE, RESET, REVERT, DESCENT, SYNC],
);

/// A session's note has the type `session`. A project's has the type `smart`, also where it carries a `session_id`. A
/// seeded one of either type carries a `context_store_uuid`, and these two do not.
const SESSION_NOTES: FamilyRows = Kind("notes", "a session's", Words, &[DELETE, DESCENT]);
const PROJECT_NOTES: FamilyRows = Kind(
    "notes",
    "a project's",
    Words,
    &[StoreRemoval(
        "a dismissal marks the note and keeps its text, and no call deletes one",
    )],
);
const NOTE_FEED: FamilyRows = All(
    "changefeed",
    Words,
    &[StoreRemoval(
        "append-only: a copy of the note for each write of it, its deletion among them",
    )],
);
const WORKSPACES: FamilyRows = All("workspaces", Words, &[SYNC]);
const MEMBERS: FamilyRows = All("workspace_members", Words, &[SYNC]);

const REVIEW_JOBS: FamilyRows = All("memory_reviewer_jobs", Digest("target_json"), &[RETIREMENT]);
const REVIEW_CURSORS: FamilyRows = All(
    "memory_reviewer_selection_cursors",
    Neither,
    &[StoreRemoval(
        "one row for each task of a project, moved on in place",
    )],
);
const REVIEW_TOTALS: FamilyRows = All(
    "memory_reviewer_metadata_totals",
    Neither,
    &[StoreRemoval(
        "one row for each project, kept at the sum of its jobs and pages",
    )],
);

impl DurableWriteFamily {
    /// The rows that this family's writes insert, or an earlier release's did, by table, with every end that they have. A
    /// trigger's rows are the rows of the write that fires it.
    pub const fn rows(self) -> &'static [FamilyRows] {
        match self {
            Self::CacheState => &[
                STATE,
                PASS_TRACE,
                All(
                    "transform_session_roots",
                    Neither,
                    &[Clock("prune_transform_session_roots"), DELETE],
                ),
                IDENTITIES,
                All("covered_system_messages", Words, PASS_ENDS),
                FRONTIERS,
                TAGS,
                MARKS,
                HINTS,
                NUDGES,
            ],
            Self::TransformDiagnostics => &[PASS_TRACE],
            // The product writes these two in the pass that `CacheState` names.
            Self::TransformOverlays => &[NUDGES, HINTS],
            Self::CommandLedgers => &[
                All("reduce_command_ledger", Neither, &[DELETE]),
                DROPS,
                All("recomp_commands", Neither, &[DELETE]),
                All("wrapup_commands", Words, &[DELETE]),
                All(
                    "memory_classifier_receipts",
                    Words,
                    &[StoreRemoval(
                        "the receipt answers its command, however late it is sent again",
                    )],
                ),
                All(
                    "memory_classifier_attempts",
                    Neither,
                    &[StoreRemoval(
                        "an attempt belongs to its receipt, and nothing ends the receipt",
                    )],
                ),
            ],
            Self::Notes => &[
                SESSION_NOTES,
                PROJECT_NOTES,
                All("note_deliveries", Neither, &[DELETE]),
                NOTE_FEED,
            ],
            Self::NoteEvaluationLedgers => &[
                All("note_eval_claims", Words, &[Clock("collect_ledgers_tx")]),
                All(
                    "note_eval_acquisitions",
                    Neither,
                    &[Clock("collect_ledgers_tx")],
                ),
                NOTE_FEED,
                // The end of a selection's claim enqueues its page.
                REVIEW_JOBS,
                REVIEW_CURSORS,
                REVIEW_TOTALS,
            ],
            Self::HistorySegments => &[
                SEGMENTS,
                // An earlier release kept here what was said beside each summary. No family writes these two now, and
                // the product writes the table above in the families of the summarizer, the seed and the copy.
                All(
                    "chunk_transcripts",
                    Words,
                    &[
                        Call("delete_some_old_texts"),
                        DELETE,
                        RESET,
                        REVERT,
                        DESCENT,
                    ],
                ),
                All("chunk_transcript_totals", Neither, &[DELETE]),
            ],
            Self::Tags => &[TAGS],
            Self::HistorySummarizerSideChannels => &[
                SEGMENTS,
                All(
                    "history_summarizer_side_channel_outbox",
                    Words,
                    &[
                        Delivered("drain_history_summarizer_side_channels"),
                        DELETE,
                        RESET,
                        REVERT,
                    ],
                ),
                All(
                    "history_summarizer_pending_publications",
                    Words,
                    &[
                        Delivered("publish_history_summarizer_chunk"),
                        Call("settle_memory_reviewer_reservation"),
                        Displaced("record_memory_reviewer_reservation"),
                        DELETE,
                        RESET,
                        DESCENT,
                    ],
                ),
                All("history_segment_events", Words, FOLD_ENDS),
                All("primer_candidates", Words, FOLD_ENDS),
                All("user_memory_candidates", Words, FOLD_ENDS),
            ],
            Self::WorkspaceProfileMemory => &[WORKSPACES, MEMBERS],
            Self::AuthorityRoutes => &[
                All(
                    "authority_route_bindings",
                    Neither,
                    &[StoreRemoval(
                        "a route's project is looked up for as long as the store stands",
                    )],
                ),
                NOTE_FEED,
            ],
            // The next seed clears the checksum of the one before it. The row itself stays.
            Self::AuthorityControl => &[
                All("authority", Digest("checksum_expected"), &[NEW_SEED]),
                NOTE_FEED,
            ],
            Self::AuthoritySeedRows => &[
                All("authority_seed_rows", Words, &[NEW_SEED]),
                Kind(
                    "notes",
                    "a session's, seeded",
                    Words,
                    &[NEW_SEED, DELETE, DESCENT],
                ),
                Kind("notes", "a project's, seeded", Words, &[NEW_SEED]),
                NOTE_FEED,
                STATE,
                SEGMENTS,
                DROPS,
                HINTS,
                WORKSPACES,
                MEMBERS,
                All("user_memories", Words, &[SYNC]),
            ],
            Self::FacadeMutationLedger => &[
                All(
                    "facade_mutation_ledger",
                    Words,
                    &[Displaced("with_facade_command")],
                ),
                SESSION_NOTES,
                PROJECT_NOTES,
                NOTE_FEED,
            ],
            Self::LineageCopies => &[
                STATE,
                SESSION_NOTES,
                NOTE_FEED,
                SEGMENTS,
                IDENTITIES,
                TAGS,
                MARKS,
                HINTS,
                NUDGES,
                FRONTIERS,
            ],
            Self::KernelCommitEnvelope => &[
                Kernel(
                    "commit_log",
                    Words,
                    &[StoreRemoval("append-only: a trigger refuses a deletion")],
                ),
                Kernel(
                    "change_event",
                    Words,
                    &[StoreRemoval("append-only: a trigger refuses a deletion")],
                ),
                Kernel(
                    "operation_receipts",
                    Words,
                    &[StoreRemoval(
                        "a receipt answers a repeated operation: a trigger refuses a deletion",
                    )],
                ),
                // The id of a file's capture holds the digest of the file.
                Kernel(
                    "object_registry",
                    Digest("object_id"),
                    &[StoreRemoval(
                        "a retirement marks the object, whose commits and events stay",
                    )],
                ),
                // Nothing but a test calls the prune yet, so the daemon's rows stay.
                Kernel("outbox", Words, &[Delivered("prune_outbox")]),
            ],
            // The overwrite of the name, which nothing but a test asks for yet. The row itself stays.
            Self::KernelDomainsRegistry => &[Kernel("domains", Words, &[Call("remediate_text")])],
            Self::KernelStaging => &[
                Kernel(
                    "extraction_runs",
                    Digest("provenance_witness"),
                    &[Clock("run_staging_maintenance")],
                ),
                // The erase of an accepted record overwrites the proposal that it came from.
                Kernel(
                    "candidates",
                    Words,
                    &[Clock("run_staging_maintenance"), Call("remediate_text")],
                ),
            ],
            Self::KernelAlignmentProjection => &[
                Kernel(
                    "alignment_projection",
                    Words,
                    &[Displaced("replace_alignment_projection_tx")],
                ),
                Kernel(
                    "alignment_projection_state",
                    Neither,
                    &[StoreRemoval("one row, which each rebuild moves on")],
                ),
            ],
            Self::KernelConsumerControl => &[
                Kernel(
                    "outbox_consumers",
                    Neither,
                    &[
                        Call("deregister_outbox_consumer"),
                        Call("retire_outbox_consumer"),
                        Call("abandon_outbox_consumer"),
                    ],
                ),
                Kernel(
                    "consumer_abandonments",
                    Words,
                    &[StoreRemoval(
                        "the record of who gave a consumer up: a trigger refuses a deletion",
                    )],
                ),
            ],
            Self::RedactionReceipts => &[
                All("scan_batches", Neither, SCAN_ENDS),
                All("scan_owner_scopes", Neither, &[WithOwner]),
                All("scan_domain_owners", Neither, &[WithOwner]),
                All("field_scans", Neither, SCAN_ENDS),
                All("scan_owner_copies", Neither, SCAN_ENDS),
                All("scan_detections", Neither, SCAN_ENDS),
            ],
            Self::MemoryReviewerJobs => &[
                REVIEW_JOBS,
                All(
                    "memory_reviewer_receipts",
                    Digest("selected_payload_digest"),
                    &[RETIREMENT],
                ),
                All(
                    "memory_reviewer_attempts",
                    Digest("body_digest"),
                    &[RETIREMENT],
                ),
                All(
                    "memory_reviewer_frozen_selections",
                    Digest("page_json"),
                    &[
                        Delivered("retire_frozen_page_in_tx"),
                        Clock("expire_memory_reviewer_work"),
                        RETIREMENT,
                    ],
                ),
                REVIEW_CURSORS,
                REVIEW_TOTALS,
                All(
                    "memory_reviewer_retired_generation",
                    Neither,
                    &[StoreRemoval(
                        "one row, which only rises: a trigger refuses a deletion",
                    )],
                ),
                All(
                    "memory_reviewer_store_identity",
                    Neither,
                    &[StoreRemoval(
                        "one row, the store's identity: a trigger refuses a deletion",
                    )],
                ),
            ],
            Self::MemoryCapture => &[
                // Each end but the session's own empties the text and keeps the row, which is then a finished one.
                // Both clocks of the table are read inside a later enqueue alone.
                Kind(
                    "memory_capture_jobs",
                    "a message that waits",
                    Words,
                    &[
                        Delivered("complete_memory_capture"),
                        Clock("expire_unprepared_captures"),
                        Call("fail_memory_capture"),
                        Call("refuse_memory_capture_commit"),
                        Call("retry_memory_capture_reconciliation"),
                        Call("drop_unprepared_captures"),
                        DELETE,
                    ],
                ),
                Kind(
                    "memory_capture_jobs",
                    "a finished message",
                    Digest("job_id"),
                    &[Clock("prune_terminal_captures"), DELETE],
                ),
                Kind(
                    "cache_state",
                    "the switch of capture",
                    Neither,
                    &[StoreRemoval(
                        "one row for the store: what was said while capture was off stays out",
                    )],
                ),
            ],
            Self::ContradictionCandidates => contradiction_candidates::FAMILY_ROWS,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::MemoryStore;

    /// The columns of each table that a new store holds, by the file's own schema. The two tables of the storage layer
    /// are left out.
    fn schema() -> BTreeMap<String, BTreeSet<String>> {
        let dir = tempfile::tempdir().unwrap();
        drop(MemoryStore::open_for_test(dir.path(), "row-ends"));
        let conn = rusqlite::Connection::open(dir.path().join("memory.sqlite")).unwrap();
        let mut columns = conn
            .prepare(
                "SELECT t.name, c.name FROM sqlite_master AS t, pragma_table_info(t.name) AS c
                  WHERE t.type = 'table' AND t.name NOT LIKE 'sqlite_%'",
            )
            .unwrap();
        let mut tables: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for row in columns
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
        {
            let (table, column) = row.unwrap();
            tables.entry(table).or_default().insert(column);
        }
        for infrastructure in storage::INFRASTRUCTURE_TABLES {
            assert!(tables.remove(*infrastructure).is_some());
        }
        tables
    }

    /// One declaration, with the empty kind where the table has no kinds.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Rows {
        is_kernel: bool,
        table: &'static str,
        kind: &'static str,
        holds: RowHolds,
        ends: &'static [RowEnd],
    }

    fn declared() -> impl Iterator<Item = (DurableWriteFamily, Rows)> {
        let read = |rows: &FamilyRows| {
            let (is_kernel, table, kind, holds, ends) = match *rows {
                All(table, holds, ends) => (false, table, "", holds, ends),
                Kind(table, kind, holds, ends) => (false, table, kind, holds, ends),
                Kernel(table, holds, ends) => (true, table, "", holds, ends),
            };
            Rows {
                is_kernel,
                table,
                kind,
                holds,
                ends,
            }
        };
        DurableWriteFamily::ALL
            .iter()
            .flat_map(move |family| family.rows().iter().map(move |rows| (*family, read(rows))))
    }

    /// The tables that `names` picks among the declared rows.
    fn tables_where(names: impl Fn(Rows) -> bool) -> BTreeSet<&'static str> {
        declared()
            .filter(|(_, rows)| names(*rows))
            .map(|(_, rows)| rows.table)
            .collect()
    }

    /// It fails a table added with no family to name it, a family's table that the schema lacks, a family with no table,
    /// a row with no stated end and a digest named in a column that the table lacks.
    #[test]
    fn every_table_names_what_ends_its_rows() {
        let schema = schema();
        let tables: BTreeSet<&str> = schema.keys().map(String::as_str).collect();
        let named = tables_where(|rows| !rows.is_kernel);
        let unnamed: Vec<_> = tables.difference(&named).collect();
        assert!(
            unnamed.is_empty(),
            "no family says what ends the rows of {unnamed:?}"
        );
        let absent: Vec<_> = named.difference(&tables).collect();
        assert!(absent.is_empty(), "the store has no table {absent:?}");

        for family in DurableWriteFamily::ALL {
            assert!(!family.rows().is_empty(), "{family:?} names no table");
        }
        for (family, rows) in declared() {
            let Rows { table, ends, .. } = rows;
            assert!(
                !ends.is_empty(),
                "{family:?} states no end for the rows of {table}"
            );
            for end in ends {
                if let StoreRemoval(reason) = end {
                    assert!(!reason.is_empty(), "{family:?} gives no reason for {table}");
                    assert_eq!(ends.len(), 1, "{family:?} names another end for {table}");
                }
            }
            if let (Digest(column), false) = (rows.holds, rows.is_kernel) {
                assert!(
                    schema[table].contains(column),
                    "{table} has no column {column}"
                );
            }
        }
    }

    /// `MemoryStore::delete_session` sweeps each table that has a column `session_id`, and of a table with kinds it spares
    /// the rows named here: its own statement on `notes` takes the type `session` alone, and no session has the switch's key.
    #[test]
    fn a_session_table_names_the_session_delete() {
        let schema = schema();
        let by_session: BTreeSet<&str> = schema
            .iter()
            .filter(|(_, columns)| columns.contains("session_id"))
            .map(|(table, _)| table.as_str())
            .collect();
        let is_swept = |rows: &Rows| rows.ends.contains(&Call("session.delete"));
        let named = tables_where(|rows| is_swept(&rows));
        let wrong: Vec<_> = named.symmetric_difference(&by_session).collect();
        assert!(
            wrong.is_empty(),
            "a table names `session.delete` exactly where it has a `session_id`: {wrong:?}"
        );
        let spared: BTreeSet<(&str, &str)> = declared()
            .filter(|(_, rows)| by_session.contains(rows.table) && !is_swept(rows))
            .map(|(_, rows)| (rows.table, rows.kind))
            .collect();
        let expected = [
            ("cache_state", "the switch of capture"),
            ("notes", "a project's"),
            ("notes", "a project's, seeded"),
        ];
        assert_eq!(spared, BTreeSet::from(expected));
    }

    /// Two answers for one row are none. The kinds of a table say which of its rows they are, so a family that names the
    /// whole of a table does not stand beside one that names a kind of it.
    #[test]
    fn families_that_share_a_table_agree() {
        let mut answers = BTreeMap::new();
        let mut has_kinds = BTreeMap::new();
        for (family, rows) in declared() {
            let table = (rows.is_kernel, rows.table);
            let first = *answers.entry((table, rows.kind)).or_insert(rows);
            assert_eq!(rows, first, "{family:?}");
            let kinds = *has_kinds.entry(table).or_insert(!rows.kind.is_empty());
            assert_eq!(!rows.kind.is_empty(), kinds, "{family:?}: {}", rows.table);
        }
    }
}
