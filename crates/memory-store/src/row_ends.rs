//! What the rows of each durable-write family hold and what ends them.
//!
//! [`DurableWriteFamily::rows`] matches every family by name, so a family added later does not compile without an answer.
//! The tests hold the declaration's tables, its digest columns and its `session.delete` to the schema of a new store. The
//! other ends, and the Kernel's tables, are names that no test follows. It ends no row.

use crate::{DurableWriteFamily, contradiction_candidates};
use FamilyRows::{All, Kernel, KernelKind, Kind};
use RowEnd::{Call, Clock, Delivered, Displaced, StoreRemoval, Uncalled, WithOwner};
use RowHolds::{Digest, Neither, Words};

/// What removes a row, or empties it of what it holds. A write that puts newer words into a row that stands is no end.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowEnd {
    /// The named sweep takes the row, or empties it, once it is older than the age that the second name gives: a constant or
    /// a column of the code that sweeps.
    Clock(&'static str, &'static str),
    /// The named wire call or function takes it.
    Call(&'static str),
    /// The row is work that waits, and the named function takes it once the work is done or given up.
    Delivered(&'static str),
    /// It is a receipt of a scan. `retire_active_scan_domain_owners` takes an owner and its links to scans. A scan goes with
    /// its detections once no owner is linked to it, a batch once it holds no scan, and a scope once it holds no owner. An
    /// owner can outlast the row that was scanned. A row that a named sweep or call takes with its parent names that end.
    WithOwner,
    /// The named write puts other rows in its place, or pushes it past a cap.
    Displaced(&'static str),
    /// Nothing but a test calls the named function so. The product takes the row by another end that stands beside this one,
    /// or keeps it.
    Uncalled(&'static str),
    /// Nothing but the removal of the store's files, for the reason given.
    StoreRemoval(&'static str),
}

/// The most that a row holds of what a person or a model wrote. A column that the store takes as content counts, whatever
/// today's callers put into it. One that it takes as an identifier or a digest is read as what it names.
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
    /// The rows of a table of the Kernel, whose schema this crate does not know. The five Kernel families name their control
    /// tables here. That another table of `kernel::schema` is absent says nothing of what ends its rows.
    Kernel(&'static str, RowHolds, &'static [RowEnd]),
    /// The rows of a table of the Kernel that the second name describes, where the table has others beside them.
    KernelKind(&'static str, &'static str, RowHolds, &'static [RowEnd]),
}

/// `MemoryStore::delete_session_of`, which deletes by the column `session_id`, and empties the answers of
/// `facade_mutation_ledger` under the session's scope, whose keys it keeps. Of `notes` it takes the type `session` under
/// the project of the call alone, so a note of the session under another project stays. Of `memory_capture_jobs` it takes
/// each row of a session that is proven on the route's project while the store holds its lineage, and else the rows of that
/// route's own queue and those of the same project that name nobody, and it leaves its own mark there.
const DELETE: RowEnd = Call("session.delete");
/// What `session.recomp`, a pass that changes who folds the session, and a revert that leaves nothing folded run.
const RESET: RowEnd = Call("reset_session");
/// Takes what was folded from the messages that a revert took back.
const REVERT: RowEnd = Call("truncate_history_segments_for_revert");
/// Removes the new key's own rows, or overwrites its state, for the copy of a prior key's. Of `notes` it takes those of the
/// projects in which the prior key has a note.
const DESCENT: RowEnd = Displaced("descend_lineage");
/// What the erase of one memory runs over the sessions that were served it. It empties or takes the rows named here, those of
/// a waiting summary and of a transcript always and the others where they hold its words; out of the rest it cuts the words, and they stand.
const CUT: RowEnd = Call("cut_sessions");
const SYNC: RowEnd = Displaced("apply_state_sync_by_route");
const NEW_SEED: RowEnd = Displaced("authority_begin_prepare");
const LAPSED: RowEnd = Clock(
    "retire_settled_memory_reviewer_jobs",
    "MEMORY_REVIEWER_SETTLED_RETENTION_MS",
);
const SWEPT: RowEnd = Clock("delete_aged", "STAGING_RETENTION_MS");

/// The switch of capture has a row of its own beside these: [`DurableWriteFamily::MemoryCapture`] names it. A reset is no
/// end: it empties the core and keeps the last firings, in which the beginning of a refused answer can stand.
const STATE: FamilyRows = Kind("cache_state", "a session's", Words, &[DELETE, DESCENT]);
const PASS_TRACE: FamilyRows = All("pass_trace", Words, &[DELETE]);
const PASS_ENDS: &[RowEnd] = &[DELETE, RESET, DESCENT, Displaced("commit_transform")];
/// The result of a tool that the user lists as transient, and what the model answers to it, has a fixed word here in the
/// place of its digest.
const IDENTITIES: FamilyRows = All("block_identities", Digest("identities"), PASS_ENDS);
const FRONTIERS: FamilyRows = All("overlay_frontiers", Neither, &[DELETE, DESCENT]);
/// The row of a result of a tool that the user lists as transient, or of what the model answers to it, holds none of its
/// words.
const TAGS: FamilyRows = All("tags", Words, &[DELETE, DESCENT, CUT]);
const MARKS: FamilyRows = All("temporal_marks", Words, &[DELETE, DESCENT]);
const HINTS: FamilyRows = All("user_hints", Words, &[DELETE, DESCENT, SYNC]);
const NUDGES: FamilyRows = All("channel1_appends", Words, &[DELETE, DESCENT]);
const REDUCTIONS: FamilyRows = All("reduce_command_ledger", Neither, &[DELETE]);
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
    &[StoreRemoval("a dismissal marks it and keeps its text")],
);
const SEEDED_SESSION_NOTES: FamilyRows = Kind(
    "notes",
    "a session's, seeded",
    Words,
    &[NEW_SEED, DELETE, DESCENT],
);
/// A seed can leave the session's id out, and an end that matches by `session_id` does not reach such a row.
const SEEDED_LOOSE_NOTES: FamilyRows = Kind(
    "notes",
    "of type `session`, seeded with no session",
    Words,
    &[NEW_SEED],
);
const SEEDED_PROJECT_NOTES: FamilyRows = Kind("notes", "a project's, seeded", Words, &[NEW_SEED]);
/// The ids of a delivery hold a digest over all memory lines of its pass, where the pass shows memories.
const DELIVERIES: FamilyRows = All(
    "note_deliveries",
    Digest("delivered_pass_fingerprint"),
    &[DELETE],
);
/// One copy for each write of a note, emptied once the note has a later one. The last one of a deleted note never has,
/// and stays as long as the store.
const NOTE_FEED: FamilyRows = All(
    "changefeed",
    Words,
    &[Displaced("drop_replaced_note_texts")],
);
/// The two ages count from the end of the claim: the first clears the response, the second deletes the row.
const CLAIMS: FamilyRows = All(
    "note_eval_claims",
    Words,
    &[
        Clock("collect_ledgers_tx", "response_redact_ms"),
        Clock("collect_ledgers_tx", "terminal_retention_ms"),
    ],
);
const WORKSPACES: FamilyRows = All("workspaces", Words, &[SYNC]);
const MEMBERS: FamilyRows = All("workspace_members", Words, &[SYNC]);

const REVIEW_JOBS: FamilyRows = All("memory_reviewer_jobs", Digest("target_json"), &[LAPSED]);
const REVIEW_RECEIPTS: FamilyRows = All(
    "memory_reviewer_receipts",
    Digest("selected_payload_digest"),
    &[LAPSED],
);
const FROZEN_PAGES: FamilyRows = Kind(
    "memory_reviewer_frozen_selections",
    "a frozen page",
    Digest("page_json"),
    &[
        Delivered("enqueue_frozen_selection"),
        Clock("expire_memory_reviewer_work", "selection_deadline_ms"),
        Uncalled("complete_frozen_selection"),
    ],
);
/// The page is gone from it. It waits a queue's lifetime longer than a job, from the page's deadline.
const ENDED_PAGES: FamilyRows = Kind(
    "memory_reviewer_frozen_selections",
    "a page that has ended",
    Neither,
    &[Clock(
        "retire_settled_memory_reviewer_jobs",
        "MEMORY_REVIEWER_SETTLED_RETENTION_MS + MEMORY_REVIEWER_QUEUE_LIFETIME_MS",
    )],
);
const REVIEW_TOTALS: FamilyRows = All(
    "memory_reviewer_metadata_totals",
    Neither,
    &[StoreRemoval("one row for each project's sum")],
);

/// The receipts of a session's history go past the cap of its rings too, while their owner stays.
const OF_RINGS: &str = "of a session's history rings";
const RING_ENDS: &[RowEnd] = &[WithOwner, Displaced("evict_history_receipts_beyond")];
const OF_RETIRED: &str = "of another owner that some call retires";
/// Of the owners and their scopes, those of a session's history among them.
const RETIRED: &str = "that some call retires";
const OF_KEPT: &str = "of an owner that nothing retires";
const KEPT: &[RowEnd] = &[StoreRemoval("its owner stays, as a route's binding does")];

/// The id of a file's capture holds the digest of the file. A domain's own id holds none.
const OBJECTS: FamilyRows = Kernel(
    "object_registry",
    Digest("object_id"),
    &[StoreRemoval("a retirement marks it and deletes nothing")],
);
const REFUSED: &[RowEnd] = &[StoreRemoval("append-only: a trigger refuses a deletion")];
/// The sweep takes a row only where its session has no `cache_state` row.
const SESSION_ROOTS: FamilyRows = All(
    "transform_session_roots",
    Neither,
    &[
        Clock("prune_transform_session_roots", "RETENTION_MS"),
        DELETE,
    ],
);

/// The answers of the note tool's commands. The delete empties a row and keeps its key, and the clock takes keys that a
/// delete emptied: an answer that holds words has no age. A bind that finds the key under the project drops the root's. The
/// maintenance pass takes the words of a note from an answer once the note has others.
const NOTE_ANSWERS: FamilyRows = Kind(
    "facade_mutation_ledger",
    "the answer of a note's command",
    Words,
    &[
        DELETE,
        Clock("prune_transform_session_roots", "RETENTION_MS"),
        Displaced("with_facade_command"),
        Displaced("drop_replaced_note_texts"),
        Displaced("bind_authority_route"),
    ],
);

/// The words that an erase has still to cut out of the sessions. The row stays behind that without them.
const OWED_CUTS: FamilyRows = Kind(
    "facade_mutation_ledger",
    "what an erase owes",
    Words,
    &[Delivered("settle_cuts")],
);

impl DurableWriteFamily {
    /// The rows that this family's writes insert or change, or an earlier release's did, by table, with every end that they
    /// have. What a trigger inserts belongs to the write that fires it. What a trigger only updates, the activity in
    /// `transform_session_roots` and the totals of the old transcripts, is not named with that write.
    pub const fn rows(self) -> &'static [FamilyRows] {
        match self {
            Self::CacheState => &[
                STATE,
                PASS_TRACE,
                SESSION_ROOTS,
                IDENTITIES,
                All("covered_system_messages", Words, PASS_ENDS),
                FRONTIERS,
                TAGS,
                MARKS,
                HINTS,
                NUDGES,
                REDUCTIONS,
            ],
            Self::TransformDiagnostics => &[PASS_TRACE],
            // The product writes these two in the pass that `CacheState` names.
            Self::TransformOverlays => &[NUDGES, HINTS],
            Self::CommandLedgers => &[
                REDUCTIONS,
                DROPS,
                All("recomp_commands", Neither, &[DELETE]),
                All("wrapup_commands", Words, &[DELETE]),
                All(
                    "memory_classifier_receipts",
                    Words,
                    &[StoreRemoval("it answers its command, however late")],
                ),
                // The digest is that of the classifier's instructions, and of no message.
                All(
                    "memory_classifier_attempts",
                    Digest("system_prompt_hash"),
                    &[StoreRemoval("nothing ends the receipt that it belongs to")],
                ),
            ],
            Self::Notes => &[
                SESSION_NOTES,
                PROJECT_NOTES,
                SEEDED_SESSION_NOTES,
                SEEDED_LOOSE_NOTES,
                SEEDED_PROJECT_NOTES,
                DELIVERIES,
                NOTE_FEED,
                CLAIMS,
            ],
            Self::NoteEvaluationLedgers => &[
                CLAIMS,
                All(
                    "note_eval_acquisitions",
                    Digest("acquisition_id"),
                    &[Clock("collect_ledgers_tx", "no_work_retention_ms")],
                ),
                PROJECT_NOTES,
                SEEDED_PROJECT_NOTES,
                NOTE_FEED,
                // The end of a selection's claim enqueues its page, and the end of a review's claim closes its job.
                REVIEW_JOBS,
                REVIEW_RECEIPTS,
                FROZEN_PAGES,
                ENDED_PAGES,
                All(
                    "memory_reviewer_selection_cursors",
                    Digest("cursor"),
                    &[StoreRemoval("one row for each task, moved in place")],
                ),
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
                        CUT,
                    ],
                ),
                All("chunk_transcript_totals", Neither, &[DELETE]),
            ],
            Self::Tags => &[TAGS],
            Self::HistorySummarizerSideChannels => &[
                STATE,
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
                        CUT,
                    ],
                ),
                All("history_segment_events", Words, FOLD_ENDS),
                All("primer_candidates", Words, &[DELETE, RESET, REVERT, CUT]),
                All("user_memory_candidates", Words, FOLD_ENDS),
                REVIEW_JOBS,
                REVIEW_TOTALS,
            ],
            Self::WorkspaceProfileMemory => &[WORKSPACES, MEMBERS],
            Self::AuthorityRoutes => &[
                All(
                    "authority_route_bindings",
                    Neither,
                    &[StoreRemoval("a later bind looks the route's project up")],
                ),
                NOTE_ANSWERS,
                SESSION_NOTES,
                PROJECT_NOTES,
                SEEDED_SESSION_NOTES,
                SEEDED_LOOSE_NOTES,
                SEEDED_PROJECT_NOTES,
                DELIVERIES,
                NOTE_FEED,
            ],
            // The next seed clears the checksum of the one before it. The row itself stays.
            Self::AuthorityControl => &[
                All("authority", Digest("checksum_expected"), &[NEW_SEED]),
                CLAIMS,
                NOTE_FEED,
            ],
            Self::AuthoritySeedRows => &[
                All("authority_seed_rows", Words, &[NEW_SEED]),
                SEEDED_SESSION_NOTES,
                SEEDED_LOOSE_NOTES,
                SEEDED_PROJECT_NOTES,
                NOTE_FEED,
                STATE,
                SESSION_ROOTS,
                SEGMENTS,
                DROPS,
                HINTS,
                WORKSPACES,
                MEMBERS,
                All("user_memories", Words, &[StoreRemoval("no call uses it")]),
            ],
            Self::FacadeMutationLedger => &[
                NOTE_ANSWERS,
                OWED_CUTS,
                SESSION_NOTES,
                PROJECT_NOTES,
                SEEDED_SESSION_NOTES,
                SEEDED_LOOSE_NOTES,
                SEEDED_PROJECT_NOTES,
                NOTE_FEED,
                CLAIMS,
            ],
            Self::LineageCopies => &[
                STATE,
                SESSION_ROOTS,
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
                Kernel("commit_log", Words, REFUSED),
                Kernel("change_event", Words, REFUSED),
                Kernel("operation_receipts", Words, REFUSED),
                OBJECTS,
                Kernel("outbox", Words, &[Delivered("prune_outbox")]),
                KernelKind(
                    "durable_text_redactions",
                    "of a commit and what it writes",
                    Digest("owner_id"),
                    &[StoreRemoval("no call deletes it")],
                ),
                KernelKind(
                    "durable_text_redactions",
                    "of the outbox",
                    Neither,
                    &[Delivered("prune_outbox")],
                ),
            ],
            // The overwrite of the name. The row itself stays.
            Self::KernelDomainsRegistry => &[
                Kernel("domains", Words, &[Uncalled("remediate_text")]),
                OBJECTS,
            ],
            Self::KernelStaging => &[
                Kernel("extraction_runs", Digest("provenance_witness"), &[SWEPT]),
                // The erase of a decision overwrites the proposal whose acceptance wrote it.
                KernelKind(
                    "candidates",
                    "an accepted proposal",
                    Words,
                    &[SWEPT, Call("remediate_text")],
                ),
                KernelKind("candidates", "any other", Words, &[SWEPT]),
                KernelKind(
                    "durable_text_redactions",
                    "of a candidate",
                    Digest("owner_id"),
                    &[SWEPT],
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
                KernelKind(
                    "durable_text_redactions",
                    "of the projection",
                    Digest("owner_id"),
                    &[Displaced("replace_alignment_projection_tx")],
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
                Kernel("consumer_abandonments", Words, REFUSED),
            ],
            // A capture's owner is its job id, which digests the message.
            Self::RedactionReceipts => &[
                Kind("scan_batches", OF_RINGS, Neither, RING_ENDS),
                Kind("scan_batches", OF_RETIRED, Neither, &[WithOwner]),
                Kind("scan_batches", OF_KEPT, Neither, KEPT),
                Kind("field_scans", OF_RINGS, Neither, RING_ENDS),
                Kind("field_scans", OF_RETIRED, Neither, &[WithOwner]),
                Kind("field_scans", OF_KEPT, Neither, KEPT),
                Kind("scan_owner_copies", OF_RINGS, Neither, RING_ENDS),
                Kind("scan_owner_copies", OF_RETIRED, Neither, &[WithOwner]),
                Kind("scan_owner_copies", OF_KEPT, Neither, KEPT),
                Kind("scan_detections", OF_RINGS, Neither, RING_ENDS),
                Kind("scan_detections", OF_RETIRED, Neither, &[WithOwner]),
                Kind("scan_detections", OF_KEPT, Neither, KEPT),
                Kind("scan_owner_scopes", RETIRED, Neither, &[WithOwner]),
                Kind("scan_owner_scopes", OF_KEPT, Neither, KEPT),
                Kind(
                    "scan_domain_owners",
                    RETIRED,
                    Digest("owner_key"),
                    &[WithOwner],
                ),
                Kind("scan_domain_owners", OF_KEPT, Neither, KEPT),
            ],
            Self::MemoryReviewerJobs => &[
                REVIEW_JOBS,
                REVIEW_RECEIPTS,
                All("memory_reviewer_attempts", Digest("body_digest"), &[LAPSED]),
                FROZEN_PAGES,
                ENDED_PAGES,
                REVIEW_TOTALS,
                All(
                    "memory_reviewer_retired_generation",
                    Neither,
                    &[StoreRemoval("one row that only rises: a trigger keeps it")],
                ),
                All(
                    "memory_reviewer_store_identity",
                    Neither,
                    &[StoreRemoval("the store's identity: a trigger keeps it")],
                ),
                CLAIMS,
                STATE,
            ],
            // The first two kinds hold the text, which each of their ends empties but the memory store's own delete of the
            // session: the row is then of the third. With a Kernel `session.delete` empties it so ahead of that delete. A failure or
            // a refusal does so at the cap of attempts alone, and a conflict below the cap turns the second kind into the first.
            // Of the product's calls a later enqueue and the daemon's pass read the clocks.
            Self::MemoryCapture => &[
                Kind(
                    "memory_capture_jobs",
                    "a message that waits for its extraction",
                    Words,
                    &[
                        Clock(
                            "expire_unprepared_captures",
                            "CAPTURE_UNPREPARED_MAX_AGE_MS, or CAPTURE_UNASKED_MAX_AGE_MS",
                        ),
                        Call("fail_memory_capture"),
                        Call("drop_unprepared_captures"),
                        Call("abandon_captures_of_project"),
                        Call("abandon_captures_of_session"),
                        DELETE,
                    ],
                ),
                Kind(
                    "memory_capture_jobs",
                    "a message with a frozen plan",
                    Words,
                    &[
                        Delivered("complete_memory_capture"),
                        Call("refuse_memory_capture_commit"),
                        Call("retry_memory_capture_reconciliation"),
                        Call("drop_unprepared_captures"),
                        Call("abandon_captures_of_project"),
                        Call("abandon_captures_of_session"),
                        DELETE,
                    ],
                ),
                Kind(
                    "memory_capture_jobs",
                    "a finished message",
                    Digest("job_id"),
                    &[
                        Clock("prune_terminal_captures", "CAPTURE_REPLAY_RETENTION_MS"),
                        DELETE,
                    ],
                ),
                // It names a session, a queue and a time. `session.delete` leaves it, and a later one moves its time.
                Kind(
                    "memory_capture_jobs",
                    "the mark of a deletion",
                    Neither,
                    &[Clock(
                        "prune_terminal_captures",
                        "CAPTURE_REPLAY_RETENTION_MS",
                    )],
                ),
                // The host refuses the key of this row as a session's, so `session.delete` does not reach it.
                Kind(
                    "cache_state",
                    "the switch of capture",
                    Neither,
                    &[StoreRemoval("one row: it says when capture was last off")],
                ),
            ],
            Self::ContradictionCandidates => contradiction_candidates::FAMILY_ROWS,
        }
    }
}

/// The families named, as a slice. It does not compile where the names leave one of the type out.
#[cfg(any(test, feature = "test-support"))]
macro_rules! every_family {
    ($($family:path),+ $(,)?) => {{
        let _ = |family: DurableWriteFamily| match family { $($family)|+ => () };
        &[$($family),+]
    }};
}
#[cfg(any(test, feature = "test-support"))]
pub(crate) use every_family;

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::MemoryStore;

    /// The columns of each table that a new store holds, by the file's own schema, generated ones among them. SQLite's own
    /// tables and the two of the storage layer are left out. `MemoryStore::delete_session_of` does not see a generated
    /// column, so it would pass over a table whose `session_id` is one.
    fn schema() -> BTreeMap<String, BTreeSet<String>> {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "row-ends");
        let columns: Vec<(String, String, i64)> = store
            .with_conn_for_test(|conn| {
                conn.prepare(
                    "SELECT t.name, c.name, c.hidden
                       FROM sqlite_master AS t, pragma_table_xinfo(t.name) AS c
                      WHERE t.type = 'table' AND lower(t.name) NOT GLOB 'sqlite_*'",
                )?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                .collect()
            })
            .unwrap();
        let mut tables: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (table, column, hidden) in columns {
            assert!(
                column != "session_id" || hidden == 0,
                "`session.delete` passes over {table}"
            );
            tables.entry(table).or_default().insert(column);
        }
        for infrastructure in storage::INFRASTRUCTURE_TABLES {
            assert!(tables.remove(*infrastructure).is_some());
        }
        tables
    }

    /// One declaration, with no kind where it speaks of the whole table.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Rows {
        is_kernel: bool,
        table: &'static str,
        kind: Option<&'static str>,
        holds: RowHolds,
        ends: &'static [RowEnd],
    }

    fn declared() -> impl Iterator<Item = (DurableWriteFamily, Rows)> {
        let read = |rows: &FamilyRows| {
            let (is_kernel, table, kind, holds, ends) = match *rows {
                All(table, holds, ends) => (false, table, None, holds, ends),
                Kind(table, kind, holds, ends) => (false, table, Some(kind), holds, ends),
                Kernel(table, holds, ends) => (true, table, None, holds, ends),
                KernelKind(table, kind, holds, ends) => (true, table, Some(kind), holds, ends),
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
    /// a row with no stated end, an end with no name and a digest named in a column that the table lacks.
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
            assert!(!table.trim().is_empty(), "{family:?} leaves a table blank");
            assert!(
                !ends.is_empty(),
                "{family:?} states no end for the rows of {table}"
            );
            for end in ends {
                let is_named = match end {
                    WithOwner => true,
                    Clock(sweep, age) => !sweep.trim().is_empty() && !age.trim().is_empty(),
                    Call(text) | Delivered(text) | Displaced(text) | Uncalled(text)
                    | StoreRemoval(text) => !text.trim().is_empty(),
                };
                assert!(is_named, "{family:?} leaves a blank in {end:?} for {table}");
                assert!(
                    !matches!(end, StoreRemoval(_)) || ends.len() == 1,
                    "{family:?} names another end for {table}"
                );
            }
            if let Digest(column) = rows.holds {
                assert!(
                    if rows.is_kernel {
                        !column.trim().is_empty()
                    } else {
                        schema[table].contains(column)
                    },
                    "{table} has no column {column:?}"
                );
            }
        }
    }

    /// The declaration names `session.delete` for each table that has a column `session_id`, and for the command ledger,
    /// which holds the session's id in `identity_scope`. Of a table with kinds the route
    /// spares the rows named here: a note that is not of the type `session` or names no session, the switch, whose key
    /// the host refuses as a session's, and the mark that the route itself leaves.
    #[test]
    fn a_session_table_names_the_session_delete() {
        let schema = schema();
        let by_session: BTreeSet<&str> = schema
            .iter()
            .filter(|(_, columns)| columns.contains("session_id"))
            .map(|(table, _)| table.as_str())
            .chain(["facade_mutation_ledger"])
            .collect();
        let is_swept = |rows: &Rows| rows.ends.contains(&Call("session.delete"));
        let named = tables_where(|rows| is_swept(&rows));
        let wrong: Vec<_> = named.symmetric_difference(&by_session).collect();
        assert!(
            wrong.is_empty(),
            "the tables that name `session.delete` are those with a `session_id`, and the command ledger: {wrong:?}"
        );
        let spared: BTreeSet<(&str, Option<&str>)> = declared()
            .filter(|(_, rows)| by_session.contains(rows.table) && !is_swept(rows))
            .map(|(_, rows)| (rows.table, rows.kind))
            .collect();
        let expected = [
            ("cache_state", Some("the switch of capture")),
            ("facade_mutation_ledger", Some("what an erase owes")),
            ("memory_capture_jobs", Some("the mark of a deletion")),
            ("notes", Some("a project's")),
            ("notes", Some("a project's, seeded")),
            ("notes", Some("of type `session`, seeded with no session")),
        ];
        assert_eq!(spared, BTreeSet::from(expected));
    }

    /// Two answers for one row are none. The kinds of a table say which of its rows they are, so a family that names the
    /// whole of a table does not stand beside one that names a kind of it. The kinds are written out here, so that one
    /// that is dropped or renamed shows. That the kinds of a table are all its rows no test says.
    #[test]
    fn families_that_share_a_table_agree() {
        let mut answers = BTreeMap::new();
        let mut has_kinds = BTreeMap::new();
        let mut kinds = BTreeSet::new();
        for (family, rows) in declared() {
            let table = (rows.is_kernel, rows.table);
            let first = *answers.entry((table, rows.kind)).or_insert(rows);
            assert_eq!(rows, first, "{family:?}");
            let is_kind = *has_kinds.entry(table).or_insert(rows.kind.is_some());
            assert_eq!(rows.kind.is_some(), is_kind, "{family:?}: {}", rows.table);
            kinds.extend(rows.kind.map(|kind| (rows.table, kind)));
        }
        let of_owners = [
            "of another owner that some call retires",
            "of an owner that nothing retires",
        ];
        let of_themselves: &[&str] =
            &["that some call retires", "of an owner that nothing retires"];
        let expected: [(&str, &[&str]); 13] = [
            ("cache_state", &["a session's", "the switch of capture"]),
            ("candidates", &["an accepted proposal", "any other"]),
            (
                "durable_text_redactions",
                &[
                    "of a commit and what it writes",
                    "of the outbox",
                    "of a candidate",
                    "of the projection",
                ],
            ),
            (
                "facade_mutation_ledger",
                &["the answer of a note's command", "what an erase owes"],
            ),
            ("field_scans", &of_owners),
            (
                "memory_capture_jobs",
                &[
                    "a message that waits for its extraction",
                    "a message with a frozen plan",
                    "a finished message",
                    "the mark of a deletion",
                ],
            ),
            (
                "memory_reviewer_frozen_selections",
                &["a frozen page", "a page that has ended"],
            ),
            (
                "notes",
                &[
                    "a session's",
                    "a project's",
                    "a session's, seeded",
                    "of type `session`, seeded with no session",
                    "a project's, seeded",
                ],
            ),
            ("scan_batches", &of_owners),
            ("scan_detections", &of_owners),
            ("scan_domain_owners", of_themselves),
            ("scan_owner_copies", &of_owners),
            ("scan_owner_scopes", of_themselves),
        ];
        let of_rings = [
            "field_scans",
            "scan_batches",
            "scan_detections",
            "scan_owner_copies",
        ];
        let expected: BTreeSet<(&str, &str)> = expected
            .iter()
            .flat_map(|(table, kinds)| kinds.iter().map(|kind| (*table, *kind)))
            .chain(of_rings.map(|table| (table, "of a session's history rings")))
            .collect();
        assert_eq!(kinds, expected);
    }

    /// Of two messages of one age, the expiry empties the one that has no plan and leaves the one that has. The
    /// declaration names it for the first kind and not for the second. The user's drop, the delete of the project's memory
    /// and that of the session empty both, and are named for both.
    #[test]
    fn a_waiting_message_names_the_expiry_and_the_drop_where_they_reach_it() {
        use crate::memory_capture::{CaptureEnqueue, CaptureSource};
        const HOUR_MS: i64 = 60 * 60 * 1000;
        let expired_at = 40 * 24 * HOUR_MS;
        let expiry = "expire_unprepared_captures";
        let (of_project, of_session) =
            ("abandon_captures_of_project", "abandon_captures_of_session");
        for end in [expiry, "drop_unprepared_captures", of_project, of_session] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "row-ends");
            let offer = |message_id: &str, now_ms: i64| {
                let source = CaptureSource {
                    project: "/project",
                    harness: "pi",
                    session_id: "session",
                    message_id,
                    role: "user",
                    text: "a made-up fact of the project",
                };
                match store.enqueue_memory_capture(source, now_ms).unwrap() {
                    CaptureEnqueue::Accepted { job_id, .. } => job_id,
                    other => panic!("{other:?}"),
                }
            };
            let [bare, planned] = ["bare", "planned"].map(|message| offer(message, 1));
            let row = store.capture_row_for_test("/project", &planned);
            assert!(store.begin_memory_capture_attempt(row, 1).unwrap());
            store.prepare_memory_capture(row, "[]").unwrap();
            if end == expiry {
                offer("an hour before", expired_at - HOUR_MS);
                offer("at the hour", expired_at);
            } else if end == of_project {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
                let act = crate::memory_capture::OperatorAct::Delete;
                store
                    .abandon_captures_of_project("/project", act, 2, deadline, &|| false)
                    .unwrap();
            } else if end == of_session {
                let own = ["/project".to_owned()];
                store
                    .abandon_captures_of_session("session", &own, false, 2)
                    .unwrap();
            } else {
                store
                    .drop_unprepared_captures("/project", "pi", false, None, 2)
                    .unwrap();
            }
            for (job, kind, is_emptied) in [
                (&bare, "a message that waits for its extraction", true),
                (&planned, "a message with a frozen plan", end != expiry),
            ] {
                let text: String = store
                    .with_conn_for_test(|conn| {
                        let sql = "SELECT text FROM memory_capture_jobs WHERE job_id = ?1";
                        conn.query_row(sql, [job], |row| row.get(0))
                    })
                    .unwrap();
                assert_eq!(text.is_empty(), is_emptied, "{end}: {kind}");
                let (_, rows) = declared()
                    .find(|(_, rows)| rows.kind == Some(kind))
                    .unwrap();
                let is_named = rows.ends.iter().any(|named| match named {
                    Clock(name, _) | Call(name) => *name == end,
                    _ => false,
                });
                assert_eq!(is_named, is_emptied, "{kind} names {end}");
            }
        }
    }
}
