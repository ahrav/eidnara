//! Durable automatic-capture inbox. Source text is redacted before storage;
//! identities are rejected rather than rewritten. Prepared model output is
//! frozen before the kernel commit, so recovery repeats identical operations.
//! Completed rows retain their replay identity but release source/output bytes.
//! Abandoned rows retain replay identity but are excluded from queue and quota counts.
//! A prune, of an enqueue or of the daemon's pass, that can expire sources also deletes each
//! completed row whose enqueue, and each abandoned one whose abandonment, lay more than
//! [`CAPTURE_REPLAY_RETENTION_MS`] back at the prune before it too.
//! A released text leaves its row and not yet the store's files: [`MemoryStore::truncate_cleared_captures`] takes it out
//! of the write-ahead log and of the older version of its page.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use context_core::redaction::{FRAGMENT_CONTEXT_BYTES, earlier_durable_text, redact_durable_text};
use rusqlite::{OptionalExtension, ToSql, params};
use sha2::{Digest, Sha256};
use storage::{GuardedConn, StoreError};

use crate::{
    ActiveWriteTransaction, CACHE_STATE_RETAINED_OWNER_KEY, DurableWriteFamily, JsonScanPolicy,
    MemoryStore, MemoryStoreError, PreparedWrite, RedactionErrorKind, RouteLineage,
    WriteDisposition, canonical_root, lineage_root, lineage_says, marked_root, refuses_person,
    retire_active_scan_domain_owner,
};

pub const MAX_CAPTURE_SOURCE_BYTES: usize = 64 * 1024;
pub const MAX_CAPTURE_PREPARED_BYTES: usize = 512 * 1024;
/// The text and frozen-plan bytes one drain window of
/// `pending_memory_captures` retains. The extraction window is also held to
/// [`MAX_CAPTURE_SOURCE_BYTES`] of source text.
const MAX_CAPTURE_BATCH_RETAINED_BYTES: usize = 1024 * 1024;
pub const MAX_PENDING_CAPTURE_PER_PROJECT: i64 = 1024;
pub const MAX_PENDING_CAPTURE_TOTAL: i64 = 8192;
/// The recorded model failures between two pauses of a source.
pub const MAX_CAPTURE_FAILURES: u32 = 3;
/// The recorded model failures that abandon a source, and the plan count at
/// which a refused or conflicting frozen plan abandons it.
pub const MAX_CAPTURE_ATTEMPTS: u32 = 9;
// The ninth failure ends a run of three, as each that pauses the source does, so
// the failures since the last pause alone tell the daemon a last attempt.
const _: () = assert!(MAX_CAPTURE_ATTEMPTS.is_multiple_of(MAX_CAPTURE_FAILURES));
/// The jobs in one drain window of `pending_memory_captures`, the `LIMIT` of
/// each window's statement, and the sources one extraction dispatch records.
const MAX_CAPTURE_BATCH_JOBS: usize = 32;
/// Mirrors `kernel::source_identity::HARNESSES`; a daemon test pins the two equal.
pub const CAPTURE_HARNESSES: [&str; 2] = ["opencode", "pi"];
/// The harness of an observational route, which a contract host opens; `daemon::OBSERVATIONAL_HARNESS` is this one. The
/// Kernel captures no source of it, so it is none of [`CAPTURE_HARNESSES`]. A claim of it that keeps to its session gets
/// no source of another one ([`MemoryStore::pending_memory_captures_for`]).
pub const OBSERVATIONAL_CAPTURE_HARNESS: &str = "cli";
/// A source whose recorded model failures reach a multiple of
/// [`MAX_CAPTURE_FAILURES`] below [`MAX_CAPTURE_ATTEMPTS`] is paused for this
/// duration. The pause keeps the count, and storing it starts a fresh failure
/// allowance. A claim that finds a pause's end further ahead of its clock than this
/// sets it to this far ahead ([`MemoryStore::cap_memory_capture_pauses`]). Reopening
/// the store clears the pause early and keeps the count.
pub const CAPTURE_FAILURE_PAUSE_MS: i64 = 6 * 60 * 60 * 1000;
/// The longest wait a dispatch, a failure or a refused commit stores in `retry_at_ms`:
/// the cap of the daemon's `capture_retry_delay_ms`, which a daemon test holds to it.
/// Every `retry_at_ms` a caller passes stands at most this far ahead of its clock. The
/// writers store it unchecked, and a window reads one further ahead as over.
pub const MAX_CAPTURE_RETRY_WAIT_MS: i64 = 128_000;
/// The age past which a prune that can expire sources deletes a replay identity, by
/// the caller's clock at the prune before that one: a completed source's from its
/// first enqueue, an abandoned one's from its abandonment, so text dropped late is not
/// queued anew when its transcript is offered again. The identity stays until such a
/// prune runs or a deletion of its session takes it. A pending source is retained until it
/// finishes or expires.
pub const CAPTURE_REPLAY_RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// How long a pending source that holds no frozen plan waits for extraction,
/// measured from its first enqueue; a prune after that, by an enqueue of its own
/// project and harness or by the daemon's pass, abandons it with [`CAPTURE_EXPIRED_ERROR`]. A source
/// waits while no summarizer chain is configured and while a non-model failure
/// keeps retrying it. Seven days outlasts a weekend or a holiday before the
/// user configures a chain or an outage clears. They count where a harness has asked
/// the source's queue for work for an hour, with no day between two asks; else the source
/// waits as one of another queue.
pub const CAPTURE_UNPREPARED_MAX_AGE_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// How long such a source waits in every other queue, which nobody has asked for it: a harness of its own project reads
/// it once the user opens that one again. No longer than the identity of a source that was read or dropped is kept.
pub const CAPTURE_UNASKED_MAX_AGE_MS: i64 = CAPTURE_REPLAY_RETENTION_MS;
/// Two asks of one queue that lie further apart belong to two stretches of [`CaptureAsks`].
const CAPTURE_ASKS_MAX_GAP_MS: i64 = 24 * 60 * 60 * 1000;
/// The closed error an expired source keeps for status.
pub const CAPTURE_EXPIRED_ERROR: &str = "source_expired";
/// What a source that the user dropped, or that waited when a deletion of its session began to commit, keeps in the
/// place of an error, since an abandoned row has to hold one. [`STATUS_SQL`] names it, so that no status counts it as failed.
const CAPTURE_DROPPED: &str = "dropped_by_user";
/// What a source keeps there that waited when an operator deleted its project's memory; no status counts it as failed
/// either.
const CAPTURE_PROJECT_DELETED: &str = "project_deleted";
/// What a source keeps there that was first queued while an operator had its project archived, once the project is
/// restored; no status counts it as failed either.
const CAPTURE_PROJECT_RESTORED: &str = "project_restored";
/// What the record of a refused message keeps there: one that a request offered under another principal than its session's,
/// or under none. No status counts it as failed either.
const CAPTURE_REFUSED: &str = "refused_for_principal";
/// The queue is pruned at most this often, in the caller's clock.
const CAPTURE_PRUNE_INTERVAL_MS: i64 = 60 * 60 * 1000;
/// The longest step of the caller's clock from one prune to the next at which the
/// later one expires sources and deletes finished ones. Over a longer step the clock
/// may have moved and not the time.
const CAPTURE_EXPIRY_MAX_STEP_MS: i64 = CAPTURE_PRUNE_INTERVAL_MS + 60 * 60 * 1000;
/// The sources one prune expires at most.
const MAX_CAPTURE_EXPIRY_BATCH: i64 = 256;
/// [`MemoryStore::take_given_up_captures`] answers with a number at most this often, in the
/// caller's clock.
pub const GIVEN_UP_NOTICE_INTERVAL_MS: i64 = 24 * 60 * 60 * 1000;
/// How long the count of the sources given up is kept behind the last of them, and behind the last call that a user sees
/// and that was answered with it.
pub const GIVEN_UP_KEPT_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// How many calls are answered with a source given up: of those that a user sees, where the second is for a terminal that
/// closed at the first, and of the unattended ones.
const GIVEN_UP_ANSWERS: [u8; 2] = [2, 1];

/// `pending` excludes abandoned jobs; they still count as failed, but for those the user dropped, or a delete of the
/// session or an operator's act on the project abandoned, and for the record of a message refused for its principal.
const STATUS_SQL: &str = "SELECT COALESCE(SUM(commit_seq IS NULL AND abandoned_at_ms IS NULL),0),COALESCE(SUM(prepared_json IS NOT NULL),0),COALESCE(SUM(commit_seq IS NOT NULL),0),COALESCE(SUM(commit_seq IS NULL AND last_error IS NOT NULL AND NOT (abandoned_at_ms IS NOT NULL AND last_error IN ('dropped_by_user','project_deleted','project_restored','refused_for_principal'))),0) FROM memory_capture_jobs WHERE project=?1";
/// The act of an operator on a project that abandons sources of its queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatorAct {
    /// The delete of the project's memory takes each source that waits.
    Delete,
    /// The end of an archive takes those that were first queued at the archive's time or later.
    Restore { archived_at_ms: i64 },
}
/// The ripe jobs that a window offers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingWindow {
    /// Jobs that hold a frozen plan.
    Plans,
    /// Sources that hold no plan and whose model-failure pause has ended.
    Sources,
    /// [`Self::Sources`] without those up to rowid `?5` that are of another session than `?4`.
    SourcesOfSession,
    /// Those of [`Self::Sources`] whose rowids the JSON array `?4` names.
    SourcesNamed,
}

/// The first 32 jobs of a window.
///
/// They stand in the order of `rowid`, which an enqueue sets above every row the
/// table holds: the order of arrival, whatever the clock read. The inner select
/// lists the numbers of the pair's pending rows from the pending index alone; the
/// outer one reads those rows by number, needs no sorter and stops at the 32nd ripe
/// one. It tests the pair and the pending state again on the row itself, each term
/// under a `+` that leaves the index out of the read: a damaged index can list a row
/// of another project, and the daemon checks a job against the project the job names.
/// The `NULL` test of the plan is a top-level term ahead of the deadline terms, which
/// stand behind the text and the plan in the record: SQLite decides a row of the other
/// window from the record's header and follows no overflow page of a long plan for it.
///
/// A stored wait has ended once the reader's clock `?3` has reached it. A retry
/// deadline also holds nothing while it stands further ahead of that clock than the
/// longest wait its writer stores: a clock that read later wrote it.
fn pending_window_sql(window: PendingWindow) -> String {
    let kind = match window {
        PendingWindow::Plans => "prepared_json IS NOT NULL",
        PendingWindow::Sources | PendingWindow::SourcesNamed => {
            "prepared_json IS NULL AND paused_until_ms<=?3"
        }
        PendingWindow::SourcesOfSession => {
            "prepared_json IS NULL AND (+session_id=?4 OR +rowid>?5) AND paused_until_ms<=?3"
        }
    };
    let listed = match window {
        PendingWindow::SourcesNamed => "SELECT value FROM json_each(?4)",
        _ => QUEUED_ROWIDS_SQL,
    };
    let ripe = ripe_rows_sql(
        "job_id,project,harness,session_id,message_id,role,text,prepared_json,attempts,failures,rowid,created_at_ms,retry_at_ms",
        listed,
        kind,
    );
    format!("{ripe} LIMIT {MAX_CAPTURE_BATCH_JOBS}")
}

/// Reads `columns` of the pair's pending rows among those that `listed` lists, of one `kind` and with no dispatch to wait
/// for, in the order of arrival.
fn ripe_rows_sql(columns: &str, listed: &str, kind: &str) -> String {
    format!(
        "SELECT {columns} FROM memory_capture_jobs WHERE rowid IN ({listed}) AND +project=?1 AND +harness=?2 AND +commit_seq IS NULL AND +abandoned_at_ms IS NULL AND {kind} AND (retry_at_ms<=?3 OR retry_at_ms>?3+{MAX_CAPTURE_RETRY_WAIT_MS}) ORDER BY rowid"
    )
}

/// What [`RipeSource`] holds of each source behind rowid `?6`. With a session in `?4` it leaves out those up to rowid `?5`
/// that are of another one.
fn ripe_sources_sql() -> String {
    ripe_rows_sql(
        "rowid,job_id,attempts,failures,last_error IS 'provider_unavailable'",
        QUEUED_ROWIDS_SQL,
        "prepared_json IS NULL AND +rowid>?6 AND (?4 IS NULL OR +session_id=?4 OR +rowid>?5) AND paused_until_ms<=?3",
    )
}
const GOT_NO_ANSWER_SQL: &str = "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND last_error='provider_unavailable')";
const AWAITS_EXTRACTION_SQL: &str = "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL)";
/// The pending sources, first queued at `?2` or later where that is a time, of the project `?1` and of each principal in it,
/// whose key is the project's digest, a `:` and the principal's term. No other project's key begins so: each digest has 64
/// characters, and none of them is a `:`. It reads the rows and no index, which can be damaged and hide one that waits. The
/// finished rows go within weeks, and the act is an operator's.
const PENDING_OF_PROJECT_SQL: &str = "SELECT project,job_id FROM memory_capture_jobs NOT INDEXED WHERE (project=?1 OR substr(project,1,length(?1)+1)=?1||':') AND (?2 IS NULL OR created_at_ms>=?2) AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
const WAITING_JOBS_SQL: &str = "SELECT job_id FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE project=?1 AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
const QUEUED_ROWIDS_SQL: &str = "SELECT rowid FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
/// Without statistics the planner prefers the covering project index, which
/// holds every completed row; the partial index holds only the pending ones.
const PENDING_COUNTS_SQL: &str = "SELECT COALESCE(SUM(project=?1),0),COUNT(*) FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL";
/// The oldest pending sources that hold no frozen plan and were first queued before `?2`, where the JSON array `?1` names
/// their project and harness, or before `?3`, where it does not. The pending index only lists the rows, and each term is
/// tested on the row itself. A row that a damaged index lists wrongly is left out: SQLite refuses to change one whose entry
/// it does not find, and that would fail the prune for all the others.
const EXPIRED_SOURCES_SQL: &str = "SELECT job.project,job.job_id,job.harness,job.session_id,job.rowid FROM memory_capture_jobs AS listed INDEXED BY idx_memory_capture_pending CROSS JOIN memory_capture_jobs AS job ON job.rowid=listed.rowid WHERE listed.commit_seq IS NULL AND listed.abandoned_at_ms IS NULL AND +job.commit_seq IS NULL AND +job.abandoned_at_ms IS NULL AND job.prepared_json IS NULL AND +job.project=listed.project AND +job.harness=listed.harness AND +job.created_at_ms=listed.created_at_ms AND job.created_at_ms<iif((job.project,job.harness) IN (SELECT value->>0,value->>1 FROM json_each(?1)),?2,?3) ORDER BY job.created_at_ms,job.rowid LIMIT ?4";
/// How many sources that an expiry can drop wait in the queue of one project and harness, and since when, and how many
/// of them, up to rowid ?4, are of another session than ?3. One statement, so that the parts do not come from two
/// states of the queue.
const UNPREPARED_IN_QUEUE_SQL: &str = "SELECT COUNT(*),MIN(created_at_ms),COALESCE(SUM(session_id<>?3 AND rowid<=?4),0) FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL";
/// Whether the queue holds anything, and where ?3 names a session a frozen plan, a source of it, or one above rowid ?4.
const WAITS_FOR_SESSION_SQL: &str = "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND (?3 IS NULL OR prepared_json IS NOT NULL OR session_id=?3 OR rowid>?4))";
/// The pending sources of one harness, `?1`, with a frozen plan and without, over every project, each with its project. As
/// [`PENDING_OF_PROJECT_SQL`] does, it reads the rows, the finished ones too, and no index: a damaged one can hide a row
/// that waits, or list one that waits no more. A person asks for it by hand. It names no job: the id of a damaged row can be no
/// text, and each of these rows is only counted until the drop takes it ([`JOB_OF_ROW_SQL`]).
const UNPREPARED_OF_HARNESS_SQL: &str = "SELECT project,rowid FROM memory_capture_jobs NOT INDEXED WHERE harness=?1 AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
const JOB_OF_ROW_SQL: &str = "SELECT job_id FROM memory_capture_jobs WHERE rowid=?1";
const HIGHEST_ROWID_SQL: &str = "SELECT COALESCE(MAX(rowid),0) FROM memory_capture_jobs";
/// The last row behind row `?2` of each message of the project that the JSON array `?3` names, as pairs of a session
/// and a message id, with the clock of its enqueue and whether the queue holds a further row of the message: SQLite
/// takes a bare column from the row that holds the `MAX`. The mark of a deletion, which has no message id, is no message. The read runs one search of a session's rows for each named
/// pair, so its cost is the number of pairs times the messages of each pair's session behind that row, finished ones
/// among them, and one search more of the whole session for each message found, for its further rows. Its answer grows
/// with the messages named. Neither grows with the rows of any other session. The record of a refused message is no
/// row of it here, since the message never arrived in this queue.
const QUEUED_BEHIND_SQL: &str = "SELECT job.session_id,job.message_id,MAX(job.rowid),job.created_at_ms,(SELECT COUNT(*) FROM memory_capture_jobs AS held WHERE held.session_id=job.session_id AND held.project=?1 AND held.message_id=job.message_id AND held.last_error IS NOT 'refused_for_principal')>1 FROM json_each(?3) AS named CROSS JOIN memory_capture_jobs AS job INDEXED BY idx_memory_capture_session_project ON job.session_id=named.value->>0 AND job.project=?1 WHERE job.message_id=named.value->>1 AND job.message_id<>'' AND job.rowid>?2 AND job.last_error IS NOT 'refused_for_principal' GROUP BY job.session_id,job.message_id";
/// Whether a row of the project ahead of row `?2` has a later clock than `?3`. The mark of a deletion is no such row: a
/// second deletion moves its time and leaves its number.
const LATER_CLOCK_AHEAD_SQL: &str = "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE project=?1 AND rowid<?2 AND created_at_ms>?3 AND message_id<>'')";

fn pending_capture_counts(
    conn: &storage::GuardedConn<'_>,
    project: &str,
) -> rusqlite::Result<(i64, i64)> {
    conn.query_row(PENDING_COUNTS_SQL, [project], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })
}

fn prune_terminal_captures(tx: &GuardedConn<'_>, now_ms: i64) -> rusqlite::Result<usize> {
    tx.execute(
        "DELETE FROM memory_capture_jobs WHERE (commit_seq IS NOT NULL AND created_at_ms<?1) OR abandoned_at_ms<?1",
        [now_ms.saturating_sub(CAPTURE_REPLAY_RETENTION_MS)],
    )
}

/// Abandons up to [`MAX_CAPTURE_EXPIRY_BATCH`] pending sources that hold no
/// frozen plan and were first queued more than [`CAPTURE_UNPREPARED_MAX_AGE_MS`]
/// before `now_ms`, where `at_work` holds their queue as one asked for an hour, or more
/// than [`CAPTURE_UNASKED_MAX_AGE_MS`] before it, where it does not, with the abandonment
/// write a failed dispatch makes: the text is cleared, the identity and
/// [`CAPTURE_EXPIRED_ERROR`] stay, and the scan audit of the text is retired.
/// A source that holds a frozen plan is left to the plan path. A reconciliation
/// conflict releases the plan, and the source's age still counts from its first
/// enqueue. An extraction that is out for an expired source stores nothing: each
/// write it makes finds the row abandoned.
///
/// Returns those that it abandoned. One of a queue that `at_work` does not hold is elsewhere.
fn expire_unprepared_captures(
    tx: &GuardedConn<'_>,
    at_work: &BTreeMap<(String, String), bool>,
    now_ms: i64,
) -> rusqlite::Result<Vec<ExpiredSource>> {
    let [asked, unasked] = [CAPTURE_UNPREPARED_MAX_AGE_MS, CAPTURE_UNASKED_MAX_AGE_MS]
        .map(|age_ms| now_ms.saturating_sub(age_ms));
    let asked_an_hour = at_work.iter().filter(|(_, is_hour_old)| **is_hour_old);
    let seven_day_queues: Vec<_> = asked_an_hour.map(|(queue, _)| queue).collect();
    let seven_day_queues = serde_json::to_string(&seven_day_queues).expect("queues serialize");
    let jobs = {
        let mut statement = tx.prepare_cached(EXPIRED_SOURCES_SQL)?;
        statement
            .query_map(
                params![seven_day_queues, asked, unasked, MAX_CAPTURE_EXPIRY_BATCH],
                |row| {
                    let queue: (String, String) = (row.get(0)?, row.get(2)?);
                    let source = ExpiredSource {
                        job: row.get(1)?,
                        is_elsewhere: !at_work.contains_key(&queue),
                        asker: (queue.1, row.get(3)?),
                        rowid: row.get(4)?,
                    };
                    Ok((queue.0, source))
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (project, ExpiredSource { job, .. }) in &jobs {
        tx.execute_cached("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',last_error=?4 WHERE project=?1 AND job_id=?2", params![project, job, now_ms, CAPTURE_EXPIRED_ERROR])?;
        retire_capture_scans(tx, project, job)?;
    }
    Ok(jobs.into_iter().map(|(_, source)| source).collect())
}

/// The project and the row of each pending source of `harness`, with a frozen plan and without, in the queues of
/// the principal that the key `project` names behind its project, or of none where it names none.
fn unprepared_of_harness(
    conn: &GuardedConn<'_>,
    project: &str,
    harness: &str,
) -> rusqlite::Result<Vec<(String, i64)>> {
    let name = project.split_once(':').unzip().1;
    let mut statement = conn.prepare_cached(UNPREPARED_OF_HARNESS_SQL)?;
    let rows = statement.query_map([harness], |row| Ok((row.get(0)?, row.get(1)?)))?;
    let mut waiting: Vec<(String, _)> = rows.collect::<rusqlite::Result<_>>()?;
    waiting.retain(|(owner, ..)| owner.split_once(':').unzip().1 == name);
    Ok(waiting)
}

/// A prune that an enqueue or the daemon's pass runs.
#[derive(Clone, Copy)]
struct CapturePrune {
    /// The caller's clock less its reading at the prune before; `None` for the
    /// first prune after the store opened.
    step_ms: Option<i64>,
}

impl CapturePrune {
    /// Whether sources may expire and finished ones lose their replay identity: never
    /// on one reading of the clock alone.
    fn expires(self) -> bool {
        self.step_ms
            .is_some_and(|step| (0..=CAPTURE_EXPIRY_MAX_STEP_MS).contains(&step))
    }

    /// Tells the operator what the prune dropped, or that the clock's step kept it
    /// from dropping anything. A failed write is ignored: the caller can hold a lock,
    /// which the panic of `eprintln!` would poison.
    fn log(self, out: &mut impl Write, expired: usize) {
        let _ = match self.step_ms {
            Some(step) if !self.expires() => writeln!(
                out,
                "memory-store: the clock moved {} minutes since the last prune of captured turns; this one expires none",
                step / 60_000
            ),
            _ if expired > 0 => writeln!(
                out,
                "memory-store: {expired} captured turns waited more than seven days for extraction; their text is dropped"
            ),
            _ => Ok(()),
        };
    }
}

/// What a claimed prune took out.
struct PrunedCaptures {
    prune: CapturePrune,
    expired: Vec<ExpiredSource>,
    deleted: usize,
}

/// The sources given up, and which calls were answered with them. The next open store reads the count and its times from
/// the rows, and answers no call with it, since an earlier one may have.
#[derive(Default)]
pub(crate) struct GivenUpCaptures {
    all: Option<ToldGivenUp>,
    /// How many more calls are answered with it: of those that a user sees, and of the unattended ones.
    answers_left: [u8; 2],
    /// When a call of each kind was last answered so.
    told_at_ms: [Option<i64>; 2],
    /// The sessions that asked for work since the store was opened and get, of what waited then, their own sources alone:
    /// at most [`MAX_ASKERS`], without the later ones.
    askers: BTreeSet<Asker>,
}

/// Whether `at_ms` is less than `span_ms` from `now_ms`, by a clock that moved either way.
fn is_within(at_ms: i64, now_ms: i64, span_ms: i64) -> bool {
    now_ms.saturating_sub(at_ms).saturating_abs() < span_ms
}

impl GivenUpCaptures {
    /// The count at `now_ms`, for [`GIVEN_UP_KEPT_MS`]. It stays while no call that a user sees was answered with its last
    /// source.
    fn kept(&self, now_ms: i64) -> Option<ToldGivenUp> {
        self.all.filter(|all| {
            let last = self.told_at_ms[0].map_or(all.last_at_ms, |told| told.max(all.last_at_ms));
            self.answers_left[0] == GIVEN_UP_ANSWERS[0] || is_within(last, now_ms, GIVEN_UP_KEPT_MS)
        })
    }

    fn count(&mut self, more: ToldGivenUp) {
        if more.sources == 0 {
            return;
        }
        let kept = self.kept(more.last_at_ms);
        self.all = Some(kept.map_or(more, |kept| ToldGivenUp {
            sources: kept.sources + more.sources,
            unopened: kept.unopened + more.unopened,
            elsewhere: kept.elsewhere + more.elsewhere,
            first_at_ms: kept.first_at_ms.min(more.first_at_ms),
            last_at_ms: kept.last_at_ms.max(more.last_at_ms),
        }));
        self.answers_left = GIVEN_UP_ANSWERS;
    }
}

/// The queues, by project and harness, that a harness asks for work, each with the first and the last ask of the
/// stretch that lasts: its asks since the store was opened, with no [`CAPTURE_ASKS_MAX_GAP_MS`] between two of them.
/// What waited while the user was elsewhere is asked for behind the first messages that they type there again, so a
/// prune drops it by the seven days only once such a stretch is as old as the interval of the prunes.
pub(crate) type CaptureAsks = BTreeMap<(String, String), (i64, i64)>;

/// The plan count of each waiting source, by its row: one for each plan the store took for it and one for each refused
/// publication, since the store was opened. A source with no plan whose row then held the error of a conflict begins at
/// the dispatches of that row, if it can be read, so one that each opening finds so is ended across openings too. A
/// plan that was frozen ahead of the opening has no count until it is refused: its first refusal sets the count to the
/// source's dispatch count, that refusal included. A source that is completed or that a conflict, a refusal or a
/// failure abandons leaves it; one that leaves the queue another way stays until a sweep.
pub(crate) type PlanCounts = HashMap<i64, u32>;

/// The time that its harness gave the message of each source that waits, by its job and for as long as this store is
/// open: the table has no column for it. A new row brings its entry, unless the harness gave no time or the queue holds
/// a row of the message already, and each way out of the queue takes it behind its commit ([`retire_capture_scans`]).
pub(crate) type SaidTimes = HashMap<String, i64>;

/// The bytes of a table that held `rows` entries of `entry` bytes at most, with one growth more where the places of
/// removed entries fill it. It has the power of two of buckets of which seven in eight hold those rows.
const fn table_bytes_bound(rows: usize, entry: usize) -> usize {
    let buckets = (rows * 8).div_ceil(7).next_power_of_two();
    2 * buckets * (entry + 1) + 16
}

/// The bytes that `SaidTimes` retains at most: an entry for each source that can be pending, and its job's 64 digits.
pub const SAID_TIMES_RETAINED_BYTES_BOUND: usize = {
    let rows = MAX_PENDING_CAPTURE_TOTAL as usize;
    table_bytes_bound(rows, size_of::<(String, i64)>()) + rows * 64
};

/// The bytes that `PlanCounts` retains at most. A sweep leaves it no more rows than can be pending, and the row that
/// brought the sweep comes on top.
pub const PLAN_COUNTS_RETAINED_BYTES_BOUND: usize = table_bytes_bound(
    MAX_PENDING_CAPTURE_TOTAL as usize + 1,
    size_of::<(i64, u32)>(),
);

/// How many sources were given up, for one notice to the user or his status. A count that an open store took over from the
/// rows names none apart that waited for its session or elsewhere.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToldGivenUp {
    pub sources: usize,
    pub first_at_ms: i64,
    pub last_at_ms: i64,
    /// How many of them expired while they waited for their own session, which was not seen to ask for them.
    pub unopened: usize,
    /// How many others expired in another queue than the one at work, be it of another project, principal or harness, or by
    /// the daemon's pass in a queue that no harness had asked for work within the day.
    pub elsewhere: usize,
}

/// A session by its harness and its id.
type Asker = (String, String);

/// A source of a session beyond these can be counted as one whose session did not ask.
const MAX_ASKERS: usize = 256;

struct ExpiredSource {
    job: String,
    asker: Asker,
    rowid: i64,
    is_elsewhere: bool,
}

/// One native completed text message, scoped by the host's route.
pub struct CaptureSource<'a> {
    /// The key of a project and its principal, as the host makes it, which the pending bound and the status count by
    /// across harnesses; it names a queue together with `harness`. What stands behind a `:` is the principal: the drop of
    /// what waits in every project keeps to it, and a project's delete takes each. What stands ahead of it is the project
    /// ([`queue_project`]), which the store holds against a session's lineage. It reads nothing else out of the key.
    pub project: &'a str,
    pub harness: &'a str,
    pub session_id: &'a str,
    pub message_id: &'a str,
    pub role: &'a str,
    pub text: &'a str,
}

/// `Full` is not an acknowledgment: the caller must keep the source for retry.
#[derive(Debug, PartialEq, Eq)]
pub enum CaptureEnqueue {
    Accepted {
        job_id: String,
        replayed: bool,
    },
    Full,
    /// The session has another owner. Its lineage is on another project's root alone, or holds the marks of other persons and
    /// none of the route's, as it refuses the route a pass; or a row of the session stands in the queue, waiting or finished:
    /// of this project under another principal or none, or
    /// of another project on which the session has lineage, or of any other project where it has none. A resumed or
    /// switched conversation then copies no new text into this project's memory. Under each other key of this project
    /// that holds the session, and where marks refuse the route under each marked person's, a record of the message stays,
    /// without its text, and a later offer of it there by the same
    /// harness is a replay.
    ProjectMismatch,
}

/// Debug excludes source text and prepared model output.
#[derive(Clone)]
pub struct CaptureJob {
    pub job_id: String,
    /// [`CaptureSource::project`].
    pub project: String,
    pub harness: String,
    pub session_id: String,
    pub message_id: String,
    pub role: String,
    pub text: String,
    pub prepared: Option<String>,
    /// The dispatches, whatever their end.
    pub attempts: u32,
    /// The recorded model failures, across pauses and store owners.
    pub failures: u32,
    pub rowid: i64,
    /// The clock of the enqueue that brought the row.
    pub created_at_ms: i64,
    /// The time that the harness gave the message, no later than `created_at_ms`. `None` where it gave none, for a
    /// further row of a message, behind an end of the source that was rolled back, and where the store was opened since.
    pub said_at_ms: Option<i64>,
    /// The end of the wait behind its last dispatch, also once it is over, or `0` where none is stored. A damaged one reads
    /// as the latest time.
    pub retry_at_ms: i64,
}

/// How the dispatches of a source have ended that awaits its extraction and is ripe, without its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RipeSource {
    pub rowid: i64,
    pub job_id: String,
    pub attempts: u32,
    pub failures: u32,
    /// Its last extraction ended with no answer ([`MemoryStore::last_extraction_got_no_answer`]).
    pub got_no_answer: bool,
}

impl CaptureJob {
    /// The model failures recorded since the source's last pause.
    pub fn failures_since_pause(&self) -> u32 {
        self.failures % MAX_CAPTURE_FAILURES
    }

    /// The row this job was read from.
    pub fn row(&self) -> CaptureRow<'_> {
        CaptureRow {
            project: &self.project,
            job_id: &self.job_id,
            rowid: self.rowid,
        }
    }
}

/// Names one row of the queue, for the writes that settle work on it. The job id
/// alone does not: it is a digest of the message, so a message offered again after
/// its row was deleted has the same id. An open store gives no `rowid` to a second
/// source, so a write for a deleted row changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureRow<'a> {
    pub project: &'a str,
    pub job_id: &'a str,
    pub rowid: i64,
}

/// Messages of the queue, each a session and a message id, with the number of its last row, the clock of that row's
/// enqueue, and whether the queue holds a further row of the message, as it does of an edited one.
pub type QueuedMessages = HashMap<(String, String), (i64, i64, bool)>;

/// Only content-free state is exposed by the status surface.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CaptureQueueStatus {
    pub pending: i64,
    pub prepared: i64,
    pub completed: i64,
    pub failed: i64,
}

/// What the queue holds across every project and what left it, for the daemon's health
/// report: counts, ages and waits alone. It names no project, session or message and holds
/// no text and no error code.
///
/// The first five counts name one state each and add up to the pending sources: a source
/// under a lease is `leased` whatever else holds of it, then one that holds a frozen plan
/// is `prepared`, one whose pause stands is `paused`, one with a recorded dispatch is
/// `retrying`, and the rest is `waiting`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CaptureQueueOverview {
    /// Sources with no recorded extraction dispatch.
    pub waiting: u64,
    /// Sources of the rows the caller names as under a lease.
    pub leased: u64,
    /// Sources with a recorded dispatch, whose next try is due or waits out a retry of at
    /// most [`MAX_CAPTURE_RETRY_WAIT_MS`].
    pub retrying: u64,
    /// Sources that rest behind failures or behind extractions without an answer.
    pub paused: u64,
    /// Sources that hold a frozen plan.
    pub prepared: u64,
    /// The time since the first enqueue of the oldest pending source; 0 with none pending.
    pub oldest_pending_age_ms: u64,
    /// The time until the first pause of a `paused` source ends; 0 with none paused.
    pub next_pause_end_in_ms: u64,
    /// Sources marked complete with a kernel receipt since the store opened.
    pub stored_since_open: u64,
    /// Abandoned sources that the store still holds, by the causes in [`GIVEN_UP_ERRORS`].
    pub given_up: u64,
    /// Pending sources that a deletion of their session ended since the store opened. Behind one that ended partway the
    /// session can still stand.
    pub ended_since_open: u64,
    /// Enqueues that a full queue refused since the store opened. The daemon ends a request at its
    /// first such source, so a refused request of several sources counts once.
    pub refused_since_open: u64,
}

/// What left the queue, and what it refused, since the store opened. The counts live in
/// memory, start at zero with each open and are added to behind the commit of the write
/// they count.
#[derive(Default)]
pub(crate) struct CaptureSinceOpen {
    stored: AtomicU64,
    ended: AtomicU64,
    refused: AtomicU64,
}

impl CaptureSinceOpen {
    /// Counts the pending sources that a deletion of their session ended.
    pub(crate) fn ended_with_session(&self, sources: u64) {
        self.ended.fetch_add(sources, Ordering::Relaxed);
    }
}

/// Every pending source: its row, whether it holds a plan, its dispatches, the end of its
/// pause, and its first enqueue. The dispatches and the pause stand behind the text and the
/// plan in the record, so they are read only where no plan decides the state. SQLite answers a
/// `NULL` test from the record's header where it is a condition, as in a `CASE`; selected as a
/// value it reads the whole plan. The two terms under a `+` test the row itself, as those of
/// [`pending_window_sql`] do.
const OVERVIEW_SQL: &str = "SELECT rowid,CASE WHEN prepared_json IS NULL THEN 0 ELSE 1 END,CASE WHEN prepared_json IS NULL THEN attempts ELSE 0 END,CASE WHEN prepared_json IS NULL THEN paused_until_ms ELSE 0 END,created_at_ms FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL AND +commit_seq IS NULL AND +abandoned_at_ms IS NULL";
/// The codes that an abandoned row holds where the queue gave its source up, by which
/// [`MemoryStore::memory_capture_overview`] counts it. A new code of such an end is added here.
/// A code of an end on purpose, as `dropped_by_user`, is left out.
pub const GIVEN_UP_ERRORS: [&str; 8] = [
    // The last recorded model or output failure.
    "model_failed",
    "output_limit",
    "source_too_large",
    "extraction_failed",
    // A frozen plan refused or in conflict at the cap of the plan count.
    "invalid_preparation",
    "kernel_write_refused",
    "reconciliation_conflict",
    CAPTURE_EXPIRED_ERROR,
];

fn given_up_sql() -> String {
    let codes = GIVEN_UP_ERRORS.join("','");
    format!(
        "SELECT COUNT(*),COALESCE(MIN(abandoned_at_ms),0),COALESCE(MAX(abandoned_at_ms),0) FROM memory_capture_jobs INDEXED BY idx_memory_capture_project WHERE commit_seq IS NULL AND abandoned_at_ms>?1 AND last_error IN ('{codes}')"
    )
}

/// What the store knows of the projects that it serves.
pub struct ProjectTraces {
    /// The root of each session that sent a pass, once, as the pass brought it.
    pub roots: Vec<String>,
    /// How many sources wait in each queue, by the `project` that they were queued under and their harness.
    pub waiting: Vec<(String, String, i64)>,
}

/// Pending sources of one harness, with a frozen plan and without, for a question whether to drop them. A
/// fragment of a long message counts as one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnpreparedCaptures {
    /// Those of the project, or of every one, as was asked.
    pub count: usize,
    /// Those of the other projects, where one was asked for.
    pub elsewhere: usize,
    /// The highest row of `count`. What is queued later in this process stands above it.
    pub through: Option<i64>,
}

/// What a drop did to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DroppedCaptures {
    pub count: usize,
    /// Those that the drop covers but for their row, which is above the bound. They still wait.
    pub since: usize,
    pub elsewhere: usize,
}

/// What a refused, conflicting, or failed kernel commit did to its capture
/// job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureRefusal {
    /// The job holds another plan, a later freeze of the same bytes, or
    /// none, is complete, or is abandoned; it is left as it is.
    Stale,
    /// The job stays queued for its next retry.
    Retried,
    /// The job reached [`MAX_CAPTURE_ATTEMPTS`] and released its payload.
    Abandoned,
}

/// The text of a message directly before and behind a fragment of it, both empty for
/// a message that is not split. It is scanned with the fragment, so a credential
/// that the cut runs through is found, and it is stored nowhere.
#[derive(Clone, Copy, Default)]
pub struct BesideFragment<'a> {
    pub lead: &'a str,
    pub tail: &'a str,
}

impl<'a> BesideFragment<'a> {
    /// What stands beside `fragment` in `text`, as much on each side as the scan can use.
    pub fn of(text: &'a str, fragment: Range<usize>) -> Self {
        let from = fragment.start.saturating_sub(FRAGMENT_CONTEXT_BYTES);
        let to = fragment.end.saturating_add(FRAGMENT_CONTEXT_BYTES);
        Self {
            lead: &text[text.ceil_char_boundary(from)..fragment.start],
            tail: &text[fragment.end..text.floor_char_boundary(to)],
        }
    }

    fn is_empty(self) -> bool {
        self.lead.is_empty() && self.tail.is_empty()
    }
}

/// Set ahead of the parts of each id this build gives a source that comes with no text beside it.
/// The release before this one set it ahead of every id.
const JOB_ID_DOMAIN: &[u8] = b"eidnara-memory-capture-source-v2";
/// The same for a fragment that comes with the text beside it, whose stored text depends on both.
const FRAGMENT_JOB_ID_DOMAIN: &[u8] = b"eidnara-memory-capture-fragment-v1";
/// The same of the builds before that release, whose ids are looked up and given to no new job.
const EARLIER_JOB_ID_DOMAIN: &[u8] = b"eidnara-memory-capture-source-v1";

/// The messages that were refused for the person whose route offered them, before any pass had shown whether they are the
/// answer to a transient result: the session and the [`message_key`], with each queue that the refusal is for. Nothing of
/// them is stored. A queue stands here until an enqueue of its person
/// meets it, which is refused and, where no queue of that person is held, leaves the record; until such a record stands; until a
/// pass has shown the one route that holds it for a transient answer; or until the session
/// or the project is deleted or the store is closed.
pub(crate) type UnseenRefusals = HashMap<(String, String), HashMap<String, UnseenRefusal>>;

#[derive(Debug, Clone, Default)]
pub(crate) struct UnseenRefusal {
    /// How many routes hold the message for a pass ([`HeldRefusal`]).
    holds: usize,
    /// A route that holds it no more, or never did, offered it, and no pass has shown it that.
    is_open: bool,
}

/// A route's hold of a message that the queue refuses it, for as long as this stands.
#[derive(Debug)]
pub struct HeldRefusal {
    unseen: Arc<Mutex<UnseenRefusals>>,
    message: (String, String),
    queues: Vec<String>,
    is_transient: AtomicBool,
}

impl HeldRefusal {
    /// A pass has shown the route that the message is a transient answer: with this hold ends what it alone refused.
    pub fn end_as_transient(&self) {
        self.is_transient.store(true, Ordering::Relaxed);
    }
}

impl Drop for HeldRefusal {
    fn drop(&mut self) {
        let mut unseen = self.unseen.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(kept) = unseen.get_mut(&self.message) else {
            return;
        };
        for queue in &self.queues {
            if let Some(refusal) = kept.get_mut(queue) {
                refusal.holds = refusal.holds.saturating_sub(1);
                refusal.is_open |= !*self.is_transient.get_mut();
            }
        }
        kept.retain(|_, refusal| refusal.holds > 0 || refusal.is_open);
        if kept.is_empty() {
            unseen.remove(&self.message);
        }
    }
}

/// How many messages [`UnseenRefusals`] keeps. One more is not taken, since nothing is written of what no pass has shown.
const MAX_UNSEEN_REFUSALS: usize = 4_096;

/// The person's part of a queue's key, and nothing for a queue that names nobody.
pub fn queue_person(project: &str) -> &str {
    project.split_once(':').map_or("", |(_, person)| person)
}

/// What names the message that the wire id `id` is of: the SHA-256 of the message's own id, with which the id of each part
/// begins.
fn message_key(id: &str) -> String {
    match id.split_once(':') {
        Some((key, at))
            if key.len() == 64
                && key
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
                && at
                    .parse::<u64>()
                    .is_ok_and(|number| number.to_string() == at) =>
        {
            key.to_owned()
        }
        _ => format!("{:x}", Sha256::digest(id)),
    }
}

/// The id of the record that `source` was refused for the person of the queue `project`. It goes by the message and by no
/// text: that can be the answer to a transient result.
fn record_id(source: &CaptureSource<'_>, project: &str) -> String {
    let key = message_key(source.message_id);
    let message = CaptureSource {
        project,
        message_id: &key,
        role: "user",
        harness: "",
        ..*source
    };
    job_id(JOB_ID_DOMAIN, &message, "")
}

/// A raw-text digest stored beside the redacted row would confirm guesses
/// about a redacted secret; hashing redacted text preserves replay identity.
fn job_id(domain: &[u8], source: &CaptureSource<'_>, redacted_text: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(domain);
    for part in [
        source.project,
        source.harness,
        source.session_id,
        source.message_id,
        source.role,
        redacted_text,
    ] {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

/// The id that a build of scanner version 11 gave the job of `source`, of which this build stores
/// `text`.
///
/// That build's scanner found less and scanned a fragment alone, so where this one replaced
/// something, the source is scanned again as that build did. A source this build leaves as it is
/// was left so before as well: this build also scans a fragment alone, and finds all that the
/// other found. The id can digest text that holds a credential, so it is looked up and never
/// stored. No row of this build has an id of that domain, so a revision is never taken for a row
/// this build wrote.
fn earlier_job_id(source: &CaptureSource<'_>, text: &str) -> String {
    let earlier = (text != source.text).then(|| earlier_durable_text(source.text));
    job_id(
        EARLIER_JOB_ID_DOMAIN,
        source,
        earlier.as_deref().unwrap_or(text),
    )
}

/// The id that a build with the rules of this one gives the job of `source`, of which this build
/// stores `text`, where it scans a fragment alone: a release before this one, or this one for a
/// client that sends no text beside it. Where such a release had fewer rules and left a form in the
/// source that this build masks, its job has another id and is not found, so the source is read once
/// more behind the update. A fragment that comes with that text has an id of another domain, so a fragment whose
/// neighbour changed is never taken for a row this build wrote of it. The id can digest a part of
/// a credential, so it is looked up and never stored.
fn alone_job_id(source: &CaptureSource<'_>, text: &str) -> String {
    let alone = (text != source.text).then(|| redact_durable_text(source.text).text);
    job_id(JOB_ID_DOMAIN, source, alone.as_deref().unwrap_or(text))
}

/// Frozen output is audited under its own owner, so clearing it retires that
/// audit alone and leaves the source-text audit in place.
fn prepared_output_owner(job: &str) -> String {
    format!("{job}/prepared_json")
}

/// Whether the id of a row that `plan` lists reads as a key's name and the opening of a value once a value and a closing
/// mark of either kind stand behind it. A reader that shows such an id sets text behind it, and a scan of what it shows
/// would take that text for the value, up to the next mark.
fn an_id_opens_a_value(plan: &str) -> bool {
    let plan: serde_json::Value = serde_json::from_str(plan).unwrap_or_default();
    let rows = plan["existing"].as_array().into_iter().flatten();
    rows.filter_map(|row| row["id"].as_str()).any(|id| {
        let read = |mark| redact_durable_text(&format!("{id}{}{mark}", "Qd6Gj5Cc3Ly4".repeat(2)));
        !(read('\'').detections.is_empty() && read('"').detections.is_empty())
    })
}

/// State transitions key an existing row; both identities were scanned and
/// rejected-or-stored at enqueue. A clean re-read skips the audit; a write
/// that stores new text (`prepared_json`) registers its own scan under `owner`.
fn prepared_write(row: CaptureRow<'_>, owner: &str) -> Result<PreparedWrite, MemoryStoreError> {
    let mut write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
    write.domain_owner("project", row.project, owner);
    write.existing_identity("project", row.project)?;
    write.existing_identity("job_id", row.job_id)?;
    write.skip_audit_when_only_clean_identities();
    Ok(write)
}

/// The scan audit vouches for text the row holds; a terminal write or a row
/// deletion removes that text, so the audit is removed with it. The message's
/// typed time ([`SaidTimes`]) is no part of the write, which can still be rolled
/// back: each caller takes it out once its write has committed. One that deletes
/// rows holds the times over its commit, as an enqueue does, so that no message
/// comes anew ahead of that. Where the row stays, its identity holds it off.
fn retire_capture_scans(tx: &GuardedConn<'_>, project: &str, job: &str) -> rusqlite::Result<()> {
    retire_prepared_output_scans(tx, project, job)?;
    retire_active_scan_domain_owner(
        tx,
        "project",
        project,
        DurableWriteFamily::MemoryCapture.owner_kind(),
        job,
    )
}

fn retire_prepared_output_scans(
    tx: &GuardedConn<'_>,
    project: &str,
    job: &str,
) -> rusqlite::Result<()> {
    retire_active_scan_domain_owner(
        tx,
        "project",
        project,
        DurableWriteFamily::MemoryCapture.owner_kind(),
        &prepared_output_owner(job),
    )
}

/// A closed error code: lowercase ASCII letters and `_`, at most 64 bytes. The one of a conflict is refused, since an
/// opening reads it as a plan released: [`MemoryStore::retry_memory_capture_reconciliation`] alone stores it.
fn valid_error_code(code: &str) -> Result<(), MemoryStoreError> {
    if code.is_empty()
        || code.len() > 64
        || matches!(code, "reconciliation_conflict" | CAPTURE_REFUSED)
        || !code.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
    {
        return Err(MemoryStoreError::Serde("invalid capture error code".into()));
    }
    Ok(())
}

/// The project of the queue `key`, a [`CaptureSource::project`], without its principal.
pub fn queue_project(key: &str) -> &str {
    key.split_once(':').map_or(key, |(project, _)| project)
}

/// The projects on which `session_id` has transform lineage, as [`queue_project`] names them: the host makes a project's
/// name of its canonical root, by the SHA-256 of the root's bytes, and the lineage table holds that root as text. A root
/// that is no UTF-8 stands there with other bytes, and a link's spelling can stand there: such lineage counts and is of
/// none of the queue's projects here. The bytes are hashed as they stand, so that none keeps a session from its deletion.
/// A person's mark on a root is no root, and is left out.
fn lineage_projects(tx: &GuardedConn<'_>, session_id: &str) -> rusqlite::Result<BTreeSet<String>> {
    let mut statement = tx.prepare_cached("SELECT project_root FROM transform_session_roots WHERE session_id=?1 AND instr(project_root,?2)=0")?;
    let roots = statement.query_map(params![session_id, super::MARK.to_string()], |row| {
        Ok(format!("{:x}", Sha256::digest(row.get_ref(0)?.as_bytes()?)))
    })?;
    roots.collect()
}

/// Whether persons' marks stand on `session_id`, on whatever root, and none is of the person whose term is `who`. The rows
/// are read one by one up to that person's, and each term is compared whole, by its stored bytes.
fn is_marked_by_others(
    tx: &GuardedConn<'_>,
    session_id: &str,
    who: &str,
) -> rusqlite::Result<bool> {
    let mut statement = tx.prepare_cached("SELECT project_root FROM transform_session_roots WHERE session_id=?1 AND instr(project_root,?2)>0")?;
    let marks = statement.query_map(params![session_id, super::MARK.to_string()], |row| {
        let value = row.get_ref(0)?.as_bytes()?;
        let mut parts = value.splitn(2, |byte| *byte == super::MARK as u8);
        Ok(parts.nth(1) == Some(who.as_bytes()))
    })?;
    let mut is_marked = false;
    for is_theirs in marks {
        if is_theirs? {
            return Ok(false);
        }
        is_marked = true;
    }
    Ok(is_marked)
}

/// A route that hands in what was typed in one session, with what the lineage rule asks of the file system for it
/// ([`MemoryStore::capture_route`]).
pub struct CaptureRoute<'a> {
    lineage: RouteLineage<'a>,
    /// [`MemoryStore::names_of`] the route's root; none where it has come to name another directory than at its bind.
    own: Vec<PathBuf>,
    /// Whether the daemon's process holds the session on another root alone, asked inside the enqueue.
    is_elsewhere: Box<dyn Fn() -> bool + 'a>,
    /// No pass has shown the route what it offers: the store takes nothing of it, and answers as if it had but for what
    /// another person's mark refuses. Of what it would refuse for the route's person it keeps the message's id in memory, but
    /// not for these persons ([`queue_person`]): a pass of theirs has shown them the message already.
    pub unseen: Option<Vec<String>>,
}

/// `None` where `rows` leave the session to a route whose root goes by the names `own` and that names `person`. Else, as they
/// refuse it a pass, the session's marks where it is another person's, on whatever root: none for a refusal by the root alone.
/// The roots are compared as
/// they stand, and no file system is asked: a row that was written since the names were asked for holds its root as a bind
/// resolved it.
fn refusal(rows: &[String], own: &[PathBuf], person: Option<&str>) -> Option<Vec<PathBuf>> {
    let (proven, mut marks) = lineage_says(rows, own, |root| root.into());
    let is_anothers = refuses_person(&marks, person);
    marks.retain(|_| is_anothers);
    (is_anothers || proven == Some(false)).then_some(marks)
}

/// Whether lineage refuses a write on a route whose root goes by the names `own`. Its call asked the lineage rule ahead of its
/// work, and what another route stored since can have given the session lineage without a row in `cache_state`, whose
/// version is all that the write compares. `None` asks nothing.
pub(crate) fn refuses_first_state(
    tx: &GuardedConn<'_>,
    session_id: &str,
    own: Option<Vec<PathBuf>>,
    person: Option<&str>,
) -> rusqlite::Result<bool> {
    let Some(own) = own else {
        return Ok(false);
    };
    Ok(refusal(&lineage_rows(tx, session_id)?, &own, person).is_some())
}

/// The lineage rows of `session_id`. A root that is no text is an empty one, which is of no route.
pub(crate) fn lineage_rows(
    conn: &GuardedConn<'_>,
    session_id: &str,
) -> rusqlite::Result<Vec<String>> {
    conn.prepare_cached("SELECT project_root FROM transform_session_roots WHERE session_id=?1")?
        .query_map([session_id], |row| {
            Ok(match String::from_utf8_lossy(row.get_ref(0)?.as_bytes()?) {
                Cow::Owned(root) if !root.contains(super::MARK) => String::new(),
                row => row.into_owned(),
            })
        })?
        .collect()
}

/// Gives a session with neither lineage nor stored state that of the route whose source or session note is its first: the root's row and the person's mark, both
/// dated `now_ms`. With no stored state beside it a mark that is dated 0, as a pass writes it, would go at the next opening
/// of the store. The receipt is of the kind and owner that an accepted pass gives a root. A root that the scan takes for a
/// credential is not stored; no pass on it is accepted either. `first_marks` moves by one for each row.
pub(crate) fn give_lineage(
    tx: &GuardedConn<'_>,
    first_marks: &AtomicU64,
    session_id: &str,
    route: RouteLineage<'_>,
    now_ms: i64,
) -> rusqlite::Result<()> {
    let is_known: bool =
        tx.query_row_cached(super::KNOWS_SESSION, [session_id], |row| row.get(0))?;
    if is_known {
        return Ok(());
    }
    let mut receipt = PreparedWrite::new(DurableWriteFamily::CacheState);
    receipt.domain_owner("session", session_id, CACHE_STATE_RETAINED_OWNER_KEY);
    if receipt.identity("project_root", route.root).is_err() {
        return Ok(());
    }
    let prepared = receipt.into();
    ActiveWriteTransaction { tx, prepared }.persist_audit()?;
    let mark = route.person.map(|person| marked_root(route.root, person));
    for value in [Some(route.root.into()), mark].into_iter().flatten() {
        tx.execute_cached(
            "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES (?1,?2,?3)",
            params![session_id, value.to_string_lossy(), now_ms],
        )?;
        first_marks.fetch_add(1, Ordering::SeqCst);
    }
    Ok(())
}

/// What the host's lineage rule said of a session on the route that deletes it, for as long as no other deletion of the
/// session has ended since.
#[derive(Debug, Clone, Copy)]
pub struct AskedLineage {
    /// The session is proven on the root of the route's project.
    pub is_proven: bool,
    /// The person that the route names has a mark on that root, under whatever spelling of it.
    pub is_marked: bool,
}

/// Whether the lineage that the store holds now refuses a deletion of `session_id` on a route whose queues are `own`: the
/// session has lineage on another root and none on the route's own, and is not proven there, or the route names a person
/// and the session holds another person's mark and none of theirs, on whatever root. The stored values are compared as they
/// stand, and no file system is asked. Without a proof each row was written behind the rule's answer, with its root as that
/// pass's commit, or the bind of a message's route, resolved it: under a link that has moved since the bind this is another
/// root, and the deletion is refused. A mark counts without its root's own row too, as it does for the rule.
pub(crate) fn refuses_deletion(
    tx: &GuardedConn<'_>,
    session_id: &str,
    own: &[String],
    asked: AskedLineage,
) -> rusqlite::Result<bool> {
    let mut roots = lineage_projects(tx, session_id)?;
    let has_a_root = !roots.is_empty();
    roots.retain(|root| own.iter().any(|key| queue_project(key) == root));
    if roots.is_empty() && has_a_root && !asked.is_proven {
        return Ok(true);
    }
    // The queues of one route are of one person. The key of a route that names nobody is its project alone.
    let who = own.first().and_then(|key| key.split_once(':'));
    match who {
        Some((_, who)) if !asked.is_marked => is_marked_by_others(tx, session_id, who),
        _ => Ok(false),
    }
}

/// Whether a row that the queue holds under `session_id` keeps a new source of the session out of the queue `key`. One of
/// the same project under another principal, or none, does. One of another project does where the session has lineage on
/// that project, or on none: then nothing shows that the two are not one conversation. The mark of a deletion keeps none out,
/// nor does another project's record of a refusal, which is of no conversation there.
fn is_held_elsewhere(tx: &GuardedConn<'_>, session_id: &str, key: &str) -> rusqlite::Result<bool> {
    let mut statement = tx.prepare_cached(&format!(
        "SELECT DISTINCT project FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2 AND NOT {IS_MARK}
            AND (last_error IS NOT ?3 OR abandoned_at_ms IS NULL OR substr(project||':',1,length(?4)+1)=?4||':')"
    ))?;
    let own = queue_project(key);
    let others = statement.query_map([session_id, key, CAPTURE_REFUSED, own], |row| row.get(0))?;
    let others: Vec<String> = others.collect::<rusqlite::Result<_>>()?;
    if others.is_empty() {
        return Ok(false);
    }
    let lineage = lineage_projects(tx, session_id)?;
    let mut others = others.iter().map(|other| queue_project(other));
    Ok(others.any(|p| p == queue_project(key) || lineage.is_empty() || lineage.contains(p)))
}

/// The queues in which a refusal of `source` leaves its record: each other key of the same project that holds the session, and
/// that of each person whose mark is one of `marks`, which refuse it, in this project and in that of the mark's root, since
/// that person can go on with the session in either folder. There is none where the route's root alone refuses it. A key that
/// holds the mark of a deletion alone holds no session, as to the refusal itself ([`is_held_elsewhere`]).
fn refusing_queues(
    tx: &GuardedConn<'_>,
    source: &CaptureSource<'_>,
    marks: &[PathBuf],
) -> rusqlite::Result<Vec<String>> {
    let mut statement = tx.prepare_cached(
        &format!("SELECT DISTINCT project FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2 AND NOT {IS_MARK}"),
    )?;
    let others = statement.query_map([source.session_id, source.project], |row| row.get(0))?;
    let mut others: Vec<String> = others.collect::<rusqlite::Result<_>>()?;
    let own = queue_project(source.project);
    others.retain(|other| queue_project(other) == own);
    for (root, person) in marks
        .iter()
        .filter_map(|mark| mark.to_str()?.split_once(super::MARK))
    {
        let of_the_root = format!("{:x}", Sha256::digest(root));
        others.extend([own, &of_the_root].map(|project| format!("{project}:{person}")));
    }
    others.retain(|other| other != source.project);
    Ok(others)
}

/// The jobs that whole messages, each an id, a role and a text that holds nothing to mask, have in the queue `project`.
#[cfg(any(test, feature = "test-support"))]
pub fn job_ids_for_test(
    project: &str,
    harness: &str,
    session_id: &str,
    messages: &[(&str, &str, &str)],
) -> Vec<String> {
    let of = |&(message_id, role, text): &(&str, &str, &str)| {
        let source = CaptureSource {
            project,
            harness,
            session_id,
            message_id,
            role,
            text,
        };
        job_id(JOB_ID_DOMAIN, &source, text)
    };
    messages.iter().map(of).collect()
}

/// What a deletion of a session takes from the queue.
pub(crate) struct DeletedCaptures {
    /// The queue and the job of each row, whether it is a source of the session and no record, and whether it is pending.
    pub(crate) rows: Vec<(String, String, bool, bool)>,
    /// How many of them are of the route's own queues, or of the same project and name nobody. A record of what was refused for
    /// somebody else is none: the route's person is told of no such message.
    pub(crate) own: usize,
    /// The projects that the deletion is for: the route's own, and where the session is proven each on which it has
    /// lineage and each whose pending sources it takes.
    pub(crate) projects: BTreeSet<String>,
}

/// The one rule of which rows of the queue a deletion of `session_id` takes, sent on a route whose queues are `own`. Where
/// the host's lineage rule has proven the session on the route's project, `is_proven`, and the store still holds its
/// lineage, it is every row of the session but the marks of deletions. Another deletion can have taken the lineage since the host asked. Else
/// nothing shows that the route's session is the one of another project's rows, and it is the rows of `own`, with those
/// of the same project that name nobody, which the route's person can have queued ahead of their name.
/// These alone are the route's own rows, whichever others it takes. The call stands ahead of the session's sweep, which
/// takes the lineage. [`MemoryStore::abandon_captures_of_session`] and [`MemoryStore::delete_session_of`] both ask it.
pub(crate) fn captures_of_deletion(
    tx: &GuardedConn<'_>,
    session_id: &str,
    own: &[String],
    is_proven: bool,
) -> rusqlite::Result<DeletedCaptures> {
    let is_own = |(queue, ..): &(String, String, bool, bool)| {
        (own.iter()).any(|key| queue == key || queue == queue_project(key))
    };
    let mut rows: Vec<_> = tx
        .prepare_cached(&format!("SELECT project,job_id,last_error IS NOT '{CAPTURE_REFUSED}' OR abandoned_at_ms IS NULL,commit_seq IS NULL AND abandoned_at_ms IS NULL FROM memory_capture_jobs WHERE session_id=?1 AND NOT {IS_MARK}"))?
        .query_map([session_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let lineage = is_proven.then(|| lineage_projects(tx, session_id));
    let mut projects = lineage.transpose()?.unwrap_or_default();
    rows.retain(|row| !projects.is_empty() || is_own(row));
    let own_rows = rows.iter().filter(|row| row.2 && is_own(row)).count();
    let waiting = rows.iter().filter(|(.., waits)| *waits);
    let queues = own.iter().chain(waiting.map(|(queue, ..)| queue));
    projects.extend(queues.map(|key| queue_project(key).to_owned()));
    Ok(DeletedCaptures {
        rows,
        own: own_rows,
        projects,
    })
}

/// Deletes the rows of `taken` with the audits that they own under `project`, which the session's sweep does not retire.
/// A row that an index misses, or that a trigger keeps, still has its text, so it fails the deletion. Their typed times are
/// the caller's to take out, behind the commit ([`retire_capture_scans`]).
pub(crate) fn delete_taken(tx: &GuardedConn<'_>, taken: &DeletedCaptures) -> rusqlite::Result<()> {
    for (queue, job, ..) in &taken.rows {
        retire_capture_scans(tx, queue, job)?;
        let gone = tx.execute_cached("DELETE FROM memory_capture_jobs WHERE job_id=?1", [job])?;
        if gone != 1 {
            return Err(rusqlite::Error::StatementChangedRows(gone));
        }
    }
    Ok(())
}

/// Whether a row is the mark of a deletion ([`lay_marks`]), as a term of each statement that asks. No message is one,
/// since an enqueue refuses an empty id. A row with no message id that is not ended so is none either, since it can hold a
/// text: a deletion takes it, or clears it where [`MemoryStore::abandon_captures_of_session`] comes ahead.
const IS_MARK: &str =
    "(message_id='' AND abandoned_at_ms IS NOT NULL AND last_error='dropped_by_user')";

/// The job id of the mark that a deletion of `session_id` leaves in the queue `key`. It digests a word of its own ahead of
/// the two, so it is no source's. A key holds no line's end.
fn mark_job_id(key: &str, session_id: &str) -> String {
    let named = format!("eidnara-memory-capture-deletion-v1\n{key}\n{session_id}");
    format!("{:x}", Sha256::digest(named))
}

/// Leaves the marks of a deletion of `session_id` at `now_ms`, on a route whose queues are `own`: one in each of
/// `projects` under the name of that route, and one there under none, which are one row where it names nobody. Another person's queue gets none, also where the
/// deletion took rows of it. A mark is an abandoned row with no text, which no status counts as failed and which the prune
/// of those rows ends. A second deletion moves its time and adds no row, and a clock that was set back in between does not
/// move it back; a time that is no integer gives way to the deletion's own. A session whose id the scan reads as a secret gets none, as an enqueue takes nothing of it.
pub(crate) fn lay_marks(
    tx: &GuardedConn<'_>,
    session_id: &str,
    own: &[String],
    projects: &BTreeSet<String>,
    now_ms: i64,
) -> rusqlite::Result<()> {
    if !redact_durable_text(session_id).detections.is_empty() {
        return Ok(());
    }
    let names = own.iter().map(|key| &key[queue_project(key).len()..]);
    for name in names.chain([""]) {
        for key in projects.iter().map(|project| format!("{project}{name}")) {
            let laid = tx.execute_cached(
                "INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,last_error,created_at_ms,abandoned_at_ms) VALUES (?1,?2,'none',?3,'','user','',?4,?5,?5) ON CONFLICT(job_id) DO UPDATE SET created_at_ms=max(created_at_ms,excluded.created_at_ms),abandoned_at_ms=iif(typeof(abandoned_at_ms)='integer',max(abandoned_at_ms,excluded.abandoned_at_ms),excluded.abandoned_at_ms)",
                params![mark_job_id(&key, session_id), key, session_id, CAPTURE_DROPPED, now_ms],
            )?;
            // A mark that a trigger keeps out would let the session's earlier messages in again.
            if laid != 1 {
                return Err(rusqlite::Error::StatementChangedRows(laid));
            }
        }
    }
    Ok(())
}

impl MemoryStore {
    /// When `session_id` was last deleted, by the marks that its deletions left in `queues`. `None` where there is none:
    /// for a queue that no deletion was for, another person's among them, for a session whose id the scan reads as a
    /// secret, and once a prune has ended them, [`CAPTURE_REPLAY_RETENTION_MS`] behind the last deletion at the earliest.
    /// A mark of one of the queues whose time is no integer, a missing one among them, fails the read: it is no absence
    /// of a mark, also beside a whole mark of another queue. The statement reads such a time as a text, which `MAX` puts
    /// above each number.
    pub fn session_deleted_at(
        &self,
        session_id: &str,
        queues: &[String],
    ) -> Result<Option<i64>, MemoryStoreError> {
        let marks: Vec<_> = (queues.iter().map(|key| mark_job_id(key, session_id))).collect();
        let marks = serde_json::to_string(&marks).expect("job ids serialize");
        let last = "SELECT MAX(iif(typeof(abandoned_at_ms)='integer',abandoned_at_ms,'unreadable')) FROM memory_capture_jobs WHERE job_id IN (SELECT value FROM json_each(?1))";
        let read = |conn: &GuardedConn<'_>| conn.query_row_cached(last, [marks], |row| row.get(0));
        self.inner.with_conn(read).map_err(Into::into)
    }

    pub(crate) fn resume_memory_capture_after_open(
        &self,
        now_ms: i64,
    ) -> Result<(), MemoryStoreError> {
        let kept_since = now_ms.saturating_sub(GIVEN_UP_KEPT_MS);
        let earlier = self.inner.with_conn(|conn| {
            conn.query_row(&given_up_sql(), [kept_since], |row| {
                Ok(ToldGivenUp {
                    sources: row.get::<_, i64>(0)? as usize,
                    first_at_ms: row.get(1)?,
                    last_at_ms: row.get(2)?,
                    ..ToldGivenUp::default()
                })
            })
        })?;
        self.given_up_captures().all = (earlier.sources > 0).then_some(earlier);
        self.inner.with_conn(|conn| {
            // This index holds all that the statement reads, so a damaged row does not end it.
            let conflicted = conn.prepare("SELECT rowid FROM memory_capture_jobs INDEXED BY idx_memory_capture_project WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL AND last_error='reconciliation_conflict'")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<Vec<i64>>>()?;
            // The terms under a `+` test the row itself, as those of [`OVERVIEW_SQL`] do. One that holds a plan gets no count.
            let mut attempts = conn.prepare("SELECT attempts FROM memory_capture_jobs WHERE rowid=?1 AND +commit_seq IS NULL AND +abandoned_at_ms IS NULL AND +last_error='reconciliation_conflict' AND +prepared_json IS NULL")?;
            // A row that cannot be read costs its own source the count, and this read ends no opening. It stands in no
            // write, which the engine would refuse to commit behind a damaged page.
            *self.plan_counts() = (conflicted.into_iter())
                .filter_map(|rowid| Some((rowid, attempts.query_row([rowid], |row| row.get(0)).ok()?)))
                .collect();
            Ok(())
        })?;
        PreparedWrite::new(DurableWriteFamily::MemoryCapture).execute(&self.inner, |tx| {
            tx.tx().execute("UPDATE memory_capture_jobs SET paused_until_ms=0 WHERE commit_seq IS NULL AND prepared_json IS NULL AND abandoned_at_ms IS NULL AND paused_until_ms>0", [])?;
            let highest = tx.tx().query_row(HIGHEST_ROWID_SQL, [], |row| row.get(0))?;
            self.memory_capture_highest_rowid.store(highest, Ordering::Relaxed);
            self.memory_capture_rowid_at_open.store(highest, Ordering::Relaxed);
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Takes each source that waits now for one of a daemon before this one, as a restart does. The plan
    /// counts of this one go first, as the next daemon has none ahead of its resume, which then sets those of an opening.
    #[cfg(any(test, feature = "test-support"))]
    pub fn restart_memory_capture_for_test(&self) {
        self.plan_counts().clear();
        self.resume_memory_capture_after_open(crate::current_time_ms())
            .expect("the capture queue resumes");
        self.said_times().clear();
    }

    /// No source that awaits extraction leaves the queue unread while the guard lives. A claim asks the queue for the
    /// last time and hands its work out under one guard. The user's drop, and the
    /// delete and the restore of a project's memory hold it for their one write, and the deletion of a session for each of its own, two with a Kernel and one without. So each of them ends ahead of that question, or it comes
    /// behind the hand-out and cannot call it back. An expiry waits for nobody: while the guard lives, it is left to a later prune. A source that a failed
    /// extraction gives up has been read, and its lease keeps other claims away.
    ///
    /// Nobody holds it for longer than one write of the store. It is taken behind the daemon's capture commit gate, and
    /// ahead of the store's connection, of the lock of the daemon's routes and of the leases. Whoever holds it waits for no gate.
    pub fn hold_unread_captures(&self) -> MutexGuard<'_, ()> {
        (self.memory_capture_unread.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether somebody has the guard of [`Self::hold_unread_captures`] now. This waits for nobody.
    pub fn unread_captures_are_held(&self) -> bool {
        let tried = self.memory_capture_unread.try_lock();
        matches!(tried, Err(TryLockError::WouldBlock))
    }

    /// Claims the prune an enqueue or the daemon's pass runs: the first after the store opens, which drops
    /// nothing and leaves its reading for the next, and each one a whole interval from
    /// the last, by a clock that moved either way. The
    /// reading is kept before the write, so a failed transaction skips one interval
    /// instead of retrying the prune on every call.
    ///
    /// The caller has the store's connection. An expiry takes sources out unread, so where a claim is about to hand
    /// one out ([`Self::hold_unread_captures`]) the prune is left to the next caller, and nobody waits here. A claim
    /// that begins to hold them from here on asks the queue behind the caller's write.
    fn claim_capture_prune(&self, now_ms: i64) -> Option<CapturePrune> {
        let mut last = self
            .memory_capture_last_prune_ms
            .lock()
            .expect("capture prune mutex");
        let step_ms = last.map(|last| now_ms.saturating_sub(last));
        if step_ms.is_some_and(|step| step.saturating_abs() < CAPTURE_PRUNE_INTERVAL_MS) {
            return None;
        }
        let prune = CapturePrune { step_ms };
        if prune.expires() && self.unread_captures_are_held() {
            return None;
        }
        *last = Some(now_ms);
        Some(prune)
    }

    /// What [`Self::enqueue_memory_capture_fragment`] needs of the route that `lineage` is of, for the sources of
    /// `session_id`. It resolves roots, whose file system can take long to answer: a caller asks ahead of the locks that
    /// others wait for.
    pub fn capture_route<'a>(
        &self,
        session_id: &str,
        lineage: RouteLineage<'a>,
        is_elsewhere: impl Fn() -> bool + 'a,
    ) -> Result<CaptureRoute<'a>, MemoryStoreError> {
        let root = Path::new(lineage.root);
        let mut own = self.names_of(session_id, [lineage.bound, root])?;
        if lineage_root(lineage.bound) != root {
            own.clear();
        }
        Ok(CaptureRoute {
            lineage,
            own,
            is_elsewhere: Box::new(is_elsewhere),
            unseen: None,
        })
    }

    /// The names that `roots`, resolved already, go by for [`refusal`]: each as it stands, and the root of each lineage row of
    /// the session that is one of them under another spelling, as of a directory that has moved and left a link. Asks the
    /// file system with the store's connection released, up to the first such row, and not at all where a row stands by one of
    /// `roots`.
    pub(crate) fn names_of(
        &self,
        session_id: &str,
        roots: [&Path; 2],
    ) -> Result<Vec<PathBuf>, MemoryStoreError> {
        let (mut own, mut spelled) = (roots.map(PathBuf::from).to_vec(), None);
        let rows = (self.inner).with_conn(|conn| lineage_rows(conn, session_id))?;
        lineage_says(&rows, &own, |root| {
            let named = canonical_root(root);
            spelled = own.contains(&named).then(|| root.into());
            named
        });
        own.extend(spelled);
        Ok(own)
    }

    /// [`Self::enqueue_memory_capture_fragment`] of a message that is not split, for no route.
    #[cfg(any(test, feature = "test-support"))]
    pub fn enqueue_memory_capture(
        &self,
        source: CaptureSource<'_>,
        now_ms: i64,
    ) -> Result<CaptureEnqueue, MemoryStoreError> {
        self.enqueue_memory_capture_fragment(source, BesideFragment::default(), None, None, now_ms)
    }

    /// Fills the room for the ids of messages that were refused unseen with those of a session that no test opens, each for
    /// `queue`.
    #[cfg(any(test, feature = "test-support"))]
    pub fn fill_unseen_refusals_for_test(&self, queue: &str) {
        let queues = HashMap::from([(queue.to_owned(), UnseenRefusal::default())]);
        let kept = |at: usize| (("filled".to_owned(), at.to_string()), queues.clone());
        self.unseen_refusals()
            .extend((0..MAX_UNSEEN_REFUSALS).map(kept));
    }

    /// The hold of a message on a route of `project`, where what was refused unseen has it for a queue of that project.
    pub fn hold_unseen_refusal(
        &self,
        session_id: &str,
        message_id: &str,
        project: &str,
    ) -> Option<HeldRefusal> {
        let message = (session_id.to_owned(), message_key(message_id));
        let mut unseen = self.unseen_refusals();
        let mut queues = Vec::new();
        for (queue, refusal) in unseen.get_mut(&message)? {
            if queue_project(queue) == queue_project(project) {
                refusal.holds += 1;
                queues.push(queue.clone());
            }
        }
        (!queues.is_empty()).then(|| HeldRefusal {
            unseen: Arc::clone(&self.memory_capture_unseen),
            message,
            queues,
            is_transient: AtomicBool::new(false),
        })
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn count_unseen_refusals_for_test(&self) -> usize {
        self.unseen_refusals().len()
    }

    pub(crate) fn unseen_refusals(&self) -> MutexGuard<'_, UnseenRefusals> {
        (self.memory_capture_unseen.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// Lets go of what was refused unseen for the queues of `projects`, in `session` alone where one is given.
    pub fn forget_unseen_refusals(&self, session: Option<&str>, projects: &BTreeSet<String>) {
        self.unseen_refusals().retain(|(of, _), queues| {
            queues.retain(|queue, _| {
                session.is_some_and(|session| session != of)
                    || !projects.contains(queue_project(queue))
            });
            !queues.is_empty()
        });
    }

    pub(crate) fn said_times(&self) -> MutexGuard<'_, SaidTimes> {
        (self.memory_capture_said_at.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// The plan counts. A write takes them inside its transaction, behind the store's connection, and changes them behind
    /// its commit ahead of letting them go: no other caller then acts on a plan or a refusal that is committed and not
    /// counted, and a write that does not commit counts nothing. Whoever has them asks for no connection.
    fn plan_counts(&self) -> MutexGuard<'_, PlanCounts> {
        (self.memory_capture_plan_counts.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// [`Self::plan_counts`] for the write `tx`, which can count a plan or a refused publication of the source of `row`.
    ///
    /// Where the counts are at their bound and hold none of it, those of sources that wait no more go first. If the queue
    /// cannot be read, the write ends with that error and every count stays.
    fn plan_counts_with_a_place(
        &self,
        tx: &GuardedConn<'_>,
        row: CaptureRow<'_>,
    ) -> rusqlite::Result<MutexGuard<'_, PlanCounts>> {
        let mut counts = self.plan_counts();
        if counts.len() >= MAX_PENDING_CAPTURE_TOTAL as usize && !counts.contains_key(&row.rowid) {
            let waiting = tx.prepare("SELECT rowid FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL")?
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<HashSet<i64>>>()?;
            counts.retain(|rowid, _| waiting.contains(rowid));
        }
        Ok(counts)
    }

    /// Releases the plan count of the source of `row` and its typed time, and counts it as given up, behind the commit that
    /// abandoned it.
    fn settle_given_up_capture(
        &self,
        row: CaptureRow<'_>,
        mut counts: MutexGuard<'_, PlanCounts>,
        now_ms: i64,
    ) {
        counts.remove(&row.rowid);
        drop(counts);
        self.said_times().remove(row.job_id);
        self.given_up_captures().count(ToldGivenUp {
            sources: 1,
            first_at_ms: now_ms,
            last_at_ms: now_ms,
            ..ToldGivenUp::default()
        });
    }

    fn given_up_captures(&self) -> MutexGuard<'_, GivenUpCaptures> {
        (self.memory_capture_given_up.lock()).expect("given up captures mutex")
    }

    /// Counts what expired as given up. A source that waited when the store was opened is one that waited for its own
    /// session where a session of its harness gets no source of another one, and its own was not seen to ask so. That
    /// says nothing of whether the user opened it: a plugin's session that shows no key of its own is not seen here. A source of
    /// another queue counts as that alone. The opening is the bound for [`OBSERVATIONAL_CAPTURE_HARNESS`] too, as the wire
    /// states the number, though its sessions get no later source of another one either.
    fn count_expired_captures(&self, expired: &[ExpiredSource], now_ms: i64) {
        let at_open = self.memory_capture_rowid_at_open.load(Ordering::Relaxed);
        let mut given_up = self.given_up_captures();
        let is_unopened = |source: &&ExpiredSource| {
            let (harness, _) = &source.asker;
            let mut askers = given_up.askers.iter();
            !source.is_elsewhere
                && source.rowid <= at_open
                && askers.any(|(asker, _)| asker == harness)
                && !given_up.askers.contains(&source.asker)
        };
        let unopened = expired.iter().filter(is_unopened).count();
        given_up.count(ToldGivenUp {
            sources: expired.len(),
            unopened,
            elsewhere: expired.iter().filter(|source| source.is_elsewhere).count(),
            first_at_ms: now_ms,
            last_at_ms: now_ms,
        });
    }

    /// The stretches of asks that last at `now_ms`, by a clock that moved either way.
    fn capture_asks(&self, now_ms: i64) -> MutexGuard<'_, CaptureAsks> {
        let mut asks = self.memory_capture_asks.lock().expect("capture asks mutex");
        asks.retain(|_, (_, last)| {
            now_ms.saturating_sub(*last).saturating_abs() < CAPTURE_ASKS_MAX_GAP_MS
        });
        asks
    }

    /// The queues at work, each with whether a harness has asked it for work for an hour, so that its unread sources are
    /// dropped at [`CAPTURE_UNPREPARED_MAX_AGE_MS`]. To an enqueue that is its queue `own` alone, and to the daemon's
    /// pass, which has none, each one whose stretch of asks lasts.
    fn capture_queues_at_work(
        &self,
        own: Option<(&str, &str)>,
        now_ms: i64,
    ) -> BTreeMap<(String, String), bool> {
        let asks = self.capture_asks(now_ms);
        let is_hour_old =
            |(first, _): &(i64, i64)| now_ms.saturating_sub(*first) >= CAPTURE_PRUNE_INTERVAL_MS;
        let Some((project, harness)) = own else {
            return (asks.iter())
                .map(|(queue, ask)| (queue.clone(), is_hour_old(ask)))
                .collect();
        };
        let queue = (project.to_owned(), harness.to_owned());
        let asked_an_hour = asks.get(&queue).is_some_and(is_hour_old);
        BTreeMap::from([(queue, asked_an_hour)])
    }

    /// Runs the hour's one prune where this call claims it. An enqueue names its queue as `own` and holds every other one
    /// to the unasked age; the daemon's pass has none and holds each queue to its own age.
    fn prune_captures(
        &self,
        tx: &GuardedConn<'_>,
        own: Option<(&str, &str)>,
        now_ms: i64,
    ) -> rusqlite::Result<Option<PrunedCaptures>> {
        let Some(prune) = self.claim_capture_prune(now_ms) else {
            return Ok(None);
        };
        let (mut expired, mut deleted) = (Vec::new(), 0);
        if let (true, Some(step_ms)) = (prune.expires(), prune.step_ms) {
            let at_work = self.capture_queues_at_work(own, now_ms);
            expired = expire_unprepared_captures(tx, &at_work, now_ms)?;
            if !expired.is_empty() {
                self.mark_text_cleared();
            }
            // By the reading at the prune before, the earlier of the two: a clock that
            // runs ahead at this one alone puts no identity past its age.
            deleted = prune_terminal_captures(tx, now_ms - step_ms)?;
        }
        Ok(Some(PrunedCaptures {
            prune,
            expired,
            deleted,
        }))
    }

    /// Takes out the typed times of what a prune expired, counts it and writes its line: behind the commit, so none of these
    /// is of a drop that was rolled back.
    fn tell_of_pruned_captures(
        &self,
        PrunedCaptures { prune, expired, .. }: &PrunedCaptures,
        now_ms: i64,
    ) {
        for source in expired {
            self.said_times().remove(&source.job);
        }
        self.count_expired_captures(expired, now_ms);
        prune.log(&mut std::io::stderr(), expired.len());
    }

    /// Prunes the queue for a caller with a clock and no source to queue, under the hour's claim that an enqueue takes too.
    /// An enqueue holds its own queue alone to [`CAPTURE_UNPREPARED_MAX_AGE_MS`]. This holds every queue to it that a
    /// harness has asked for an hour, and the others to [`CAPTURE_UNASKED_MAX_AGE_MS`]. Returns how many sources it expired,
    /// at most 256, and finished rows it deleted: zero also where an enqueue or a sweep has pruned within the hour.
    pub fn sweep_memory_captures(&self, now_ms: i64) -> Result<usize, MemoryStoreError> {
        let write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
        let pruned = write.execute(&self.inner, |tx| {
            let pruned = self.prune_captures(tx.tx(), None, now_ms)?;
            Ok(WriteDisposition::Applied(pruned))
        })?;
        Ok(pruned.map_or(0, |pruned| {
            self.tell_of_pruned_captures(&pruned, now_ms);
            pruned.expired.len() + pruned.deleted
        }))
    }

    /// How many sources, of every project, were given up, and when: each one that a failed or refused dispatch abandoned or
    /// that expired. A fragment counts as one. `None` where there is none, and once [`GIVEN_UP_KEPT_MS`] are over. This
    /// takes nothing.
    pub fn kept_given_up_captures(&self, now_ms: i64) -> Option<ToldGivenUp> {
        self.given_up_captures().kept(now_ms)
    }

    /// [`Self::kept_given_up_captures`] for an answer that tells of it unasked: twice for a call that a user sees, and once
    /// for one that `is_unattended`, which has a log and no user. Each of the two has an interval of its own, and gets
    /// `None` while its last number is younger than [`GIVEN_UP_NOTICE_INTERVAL_MS`]. A source that is given up later begins
    /// both anew. What a user was told needs no log behind it.
    pub fn take_given_up_captures(&self, now_ms: i64, is_unattended: bool) -> Option<ToldGivenUp> {
        let mut given_up = self.given_up_captures();
        let kept = given_up.kept(now_ms)?;
        let kind = usize::from(is_unattended);
        let is_early = given_up.told_at_ms[kind]
            .is_some_and(|told| is_within(told, now_ms, GIVEN_UP_NOTICE_INTERVAL_MS));
        if given_up.answers_left[kind] == 0 || is_early {
            return None;
        }
        given_up.told_at_ms[kind] = Some(now_ms);
        given_up.answers_left[kind] -= 1;
        if !is_unattended {
            given_up.answers_left[1] = 0;
        }
        Some(kept)
    }

    /// Enqueues redacted source text before acknowledging it. Replaying a
    /// completed source does not recreate its payload or consume a queue slot.
    /// A source that a build of scanner version 11 queued is a replay of its job, though this build
    /// redacts more of the same text. So is one that a later build queued, where the rules of this
    /// one redact the same of it.
    ///
    /// A session has one owner for its passes and its sources. A `route` whose pass the session's lineage refuses, by its root
    /// or for its person, is refused here too. For no route neither is asked nor given.
    /// The first source that this takes from a session with neither lineage nor stored state gives it the route's, but not where the route's root
    /// has come to name another directory: that lineage would refuse the route itself.
    ///
    /// `said_at_ms` is the time that the harness gave the message. A new row holds it in memory until it leaves the
    /// queue ([`CaptureJob::said_at_ms`]), and no later than `now_ms`: no message is typed behind its arrival. A replay
    /// changes nothing of it, and a further row of a message that has one gets none.
    pub fn enqueue_memory_capture_fragment(
        &self,
        source: CaptureSource<'_>,
        beside: BesideFragment<'_>,
        said_at_ms: Option<i64>,
        route: Option<&CaptureRoute<'_>>,
        now_ms: i64,
    ) -> Result<CaptureEnqueue, MemoryStoreError> {
        if !(CAPTURE_HARNESSES.contains(&source.harness)
            || source.harness == OBSERVATIONAL_CAPTURE_HARNESS)
            || !matches!(source.role, "user" | "assistant")
            || source.text.trim().is_empty()
            || source.text.len() > MAX_CAPTURE_SOURCE_BYTES
            || beside.lead.len().max(beside.tail.len()) > FRAGMENT_CONTEXT_BYTES
            || [source.session_id, source.message_id]
                .iter()
                .any(|id| id.is_empty() || id.len() > 256 || id.chars().any(char::is_control))
            || source.project.is_empty()
            || source.project.len() > 4096
        {
            return Err(MemoryStoreError::Serde(
                "invalid memory capture source".into(),
            ));
        }
        let mut write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
        write.identity("project", source.project)?;
        write.identity("session_id", source.session_id)?;
        write.identity("message_id", source.message_id)?;
        let text = write.content_fragment("text", source.text, beside)?;
        let (domain, alone) = if beside.is_empty() {
            (JOB_ID_DOMAIN, None)
        } else {
            (FRAGMENT_JOB_ID_DOMAIN, Some(alone_job_id(&source, &text)))
        };
        let job = job_id(domain, &source, &text);
        let earlier = earlier_job_id(&source, &text);
        write.domain_owner("project", source.project, job.as_str());
        write.identity("job_id", &job)?;
        let unseen = route.and_then(|route| route.unseen.as_ref());
        let message = (source.session_id.to_owned(), message_key(source.message_id));
        let mut ended = Vec::new();
        let mut pruned = None;
        let mut said = None;
        let enqueued = write.execute(&self.inner, |tx| {
            let tx = tx.tx();
            pruned = self.prune_captures(tx, Some((source.project, source.harness)), now_ms)?;
            // The earlier ids first: an edit that this build queued beside such a job can leave the
            // same text as the original, and then has the id that this build gives the original.
            for id in [Some(&earlier), alone.as_ref(), Some(&job)].into_iter().flatten() {
                let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE job_id=?1)", [id], |row| row.get(0))?;
                if exists {
                    return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::Accepted { job_id: id.clone(), replayed: true })));
                }
            }
            let mut gives_lineage = false;
            let refusal = match route {
                Some(route) => {
                    let rows = lineage_rows(tx, source.session_id)?;
                    let has_no_root = rows.iter().all(|row| row.contains(super::MARK));
                    // Ahead of the look at what the process holds: a pass that leaves its root there compares the count behind it.
                    // One with stored state gets no lineage from a source, and a pass asked again would be let in, so its count stands.
                    gives_lineage = has_no_root && unseen.is_none() && !tx.query_row_cached(super::KNOWS_SESSION, [source.session_id], |row| row.get::<_, bool>(0))?;
                    self.first_marks.fetch_add(u64::from(gives_lineage), Ordering::SeqCst);
                    // A root that is no text is none here, and refuses nothing by itself.
                    let by_root = !route.lineage.root.is_empty();
                    refusal(&rows, &route.own, route.lineage.person).filter(|marks| by_root || !marks.is_empty()).or((has_no_root && (route.is_elsewhere)()).then(Vec::new))
                }
                None => None,
            };
            if refusal.is_some() || is_held_elsewhere(tx, source.session_id, source.project)? {
                let marks = refusal.unwrap_or_default();
                // Where no person's mark refuses the route a pass is still open to it, so what it offers waits for that.
                let is_open = unseen.is_some() && marks.is_empty();
                let mut queues = Vec::new();
                for queue in refusing_queues(tx, &source, &marks)? {
                    let theirs = CaptureSource { project: &queue, ..source };
                    let alone = alone.is_some().then(|| alone_job_id(&theirs, &text));
                    let jobs = [Some(job_id(domain, &theirs, &text)), Some(earlier_job_id(&theirs, &text)), alone];
                    let has_it = jobs.iter().flatten().try_fold(false, |has_it, id| {
                        Ok::<_, rusqlite::Error>(has_it || tx.query_row_cached("SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE job_id=?1)", [id], |row| row.get(0))?)
                    })?;
                    if !has_it && !unseen.is_some_and(|shown| shown.iter().any(|person| person == queue_person(&queue))) {
                        queues.push(queue);
                    }
                }
                // Kept ahead of the commit, which writes nothing else then: an enqueue that comes next finds them.
                let mut kept = self.unseen_refusals();
                if unseen.is_some() && !queues.is_empty() && (kept.len() < MAX_UNSEEN_REFUSALS || kept.contains_key(&message)) {
                    let kept = kept.entry(message.clone()).or_default();
                    queues.drain(..).for_each(|queue| kept.entry(queue).or_default().is_open |= !is_open);
                }
                drop(kept);
                if unseen.is_some() && !queues.is_empty() { return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::Full))); }
                for queue in &queues {
                    self.record_refused(tx, &source, queue, now_ms)?;
                }
                ended = queues;
                if !is_open { return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::ProjectMismatch))); }
            }
            if unseen.is_some() { return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: false }))); }
            // A record of this message in a queue of the same person, in whatever folder, makes it a replay here, whatever part
            // and text is offered. The answer names the job that the source would have. A record of #2560 has the message's id
            // alone, or that of the part.
            let mut refused = tx.prepare_cached("SELECT project,MAX(message_id=?4) FROM memory_capture_jobs WHERE session_id=?1 AND last_error=?2 AND abandoned_at_ms IS NOT NULL
                AND substr(project,instr(project||':',':'))=substr(?3,instr(?3||':',':')) GROUP BY project")?;
            let refused = refused.query_map([source.session_id, CAPTURE_REFUSED, source.project, source.message_id], |row| Ok((row.get(0)?, row.get(1)?)))?;
            for (queue, has_its_id) in refused.collect::<rusqlite::Result<Vec<(String, bool)>>>()? {
                if has_its_id || tx.query_row_cached("SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE job_id=?1)", [record_id(&source, &queue)], |row| row.get(0))? {
                    ended = self.unseen_queues_of(&message, source.project).0;
                    return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: true })));
                }
            }
            let (hers, is_held) = self.unseen_queues_of(&message, source.project);
            if !hers.is_empty() {
                // While one of them is held no pass has shown the message to that route, so all of them wait for it.
                if !is_held {
                    self.record_refused(tx, &source, source.project, now_ms)?;
                    ended = hers;
                }
                return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: true })));
            }
            // A placeholder can be longer than what it stands for. The bound is one of a new row:
            // a source that has its row, or that is refused, writes no text.
            if text.len() > MAX_CAPTURE_SOURCE_BYTES { return Ok(WriteDisposition::Replay(None)); }
            let (project_pending, total) = pending_capture_counts(tx, source.project)?;
            if project_pending >= MAX_PENDING_CAPTURE_PER_PROJECT || total >= MAX_PENDING_CAPTURE_TOTAL {
                return Ok(WriteDisposition::Replay(Some(CaptureEnqueue::Full)));
            }
            // An edited message is offered under its own id with the time of its first words, which says nothing of the
            // edit.
            let is_edit = said_at_ms.is_some() && tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE session_id=?1 AND project=?2 AND message_id=?3)",
                params![source.session_id, source.project, source.message_id], |row| row.get(0),
            )?;
            let rowid = self.next_capture_rowid(tx)?;
            tx.execute("INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,created_at_ms,rowid) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![job,source.project,source.harness,source.session_id,source.message_id,source.role,text,now_ms,rowid])?;
            if let Some(route) = route.filter(|route| gives_lineage && !route.own.is_empty()) {
                give_lineage(tx, &self.first_marks, source.session_id, route.lineage, now_ms)?;
            }
            // Taken ahead of the commit and written behind it, as the plan counts are: no reader finds the row without
            // its time, and a write that does not commit leaves none.
            said = said_at_ms.filter(|_| !is_edit).map(|said_at_ms| (self.said_times(), said_at_ms.min(now_ms)));
            Ok(WriteDisposition::Applied(Some(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: false })))
        })?;
        if !ended.is_empty() {
            let mut kept = self.unseen_refusals();
            if let Some(queues) = kept.get_mut(&message) {
                queues.retain(|queue, _| !ended.contains(queue));
                if queues.is_empty() {
                    kept.remove(&message);
                }
            }
        }
        if let Some((mut times, said_at_ms)) = said {
            times.insert(job, said_at_ms);
        }
        if let Some(pruned) = &pruned {
            self.tell_of_pruned_captures(pruned, now_ms);
        }
        if enqueued == Some(CaptureEnqueue::Full) {
            let refused = &self.memory_capture_since_open.refused;
            refused.fetch_add(1, Ordering::Relaxed);
        }
        enqueued.ok_or_else(|| {
            MemoryStoreError::Serde("redacted capture source requires smaller fragments".into())
        })
    }

    /// The queues of the person of `project` for which `message` was refused unseen, and whether a route holds it for one.
    fn unseen_queues_of(&self, message: &(String, String), project: &str) -> (Vec<String>, bool) {
        let kept = self.unseen_refusals();
        let hers = kept.get(message).into_iter().flatten();
        let hers = hers.filter(|(queue, _)| queue_person(queue) == queue_person(project));
        hers.fold(
            (Vec::new(), false),
            |(mut queues, is_held), (queue, refusal)| {
                queues.push(queue.clone());
                (queues, is_held || refusal.holds > 0)
            },
        )
    }

    /// Takes the number of the next row. Left to itself SQLite gives the row one past the table's highest, which
    /// after a deletion of the newest row is that row's own number again.
    fn next_capture_rowid(&self, tx: &GuardedConn<'_>) -> rusqlite::Result<i64> {
        let highest: i64 = tx.query_row_cached(HIGHEST_ROWID_SQL, [], |row| row.get(0))?;
        let rowid = highest
            .max(self.memory_capture_highest_rowid.load(Ordering::Relaxed))
            .checked_add(1)
            .ok_or(rusqlite::Error::IntegralValueOutOfRange(0, highest))?;
        self.memory_capture_highest_rowid
            .store(rowid, Ordering::Relaxed);
        Ok(rowid)
    }

    /// Leaves the record in `queue` that the message of `source` was refused for its person ([`refusing_queues`]). It is an
    /// abandoned row without text, one for the whole message ([`record_id`]). Each part of the message is a replay for that
    /// person from then on, whatever its text. A job that the queue holds of it is found ahead of the record.
    fn record_refused(
        &self,
        tx: &GuardedConn<'_>,
        source: &CaptureSource<'_>,
        queue: &str,
        now_ms: i64,
    ) -> rusqlite::Result<()> {
        let rowid = self.next_capture_rowid(tx)?;
        tx.execute_cached("INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,last_error,created_at_ms,abandoned_at_ms,rowid) VALUES (?1,?2,?3,?4,?5,?6,'',?7,?8,?8,?9) ON CONFLICT(job_id) DO NOTHING",
            params![record_id(source, queue),queue,source.harness,source.session_id,source.message_id,source.role,CAPTURE_REFUSED,now_ms,rowid])?;
        Ok(())
    }

    /// Reads two windows, each the first ripe jobs of its kind in the order of
    /// their arrival: frozen plans awaiting a kernel commit, then sources awaiting
    /// extraction. A retry deadline further ahead of `now_ms` than its writer could
    /// set it holds nothing, so the caller reads `now_ms` after the pair's last
    /// wait was stored: the daemon's one lease per queue orders the two.
    /// The pause of a source holds it until `now_ms` reaches its end, however far ahead
    /// that stands ([`Self::cap_memory_capture_pauses`]).
    /// A window holds at most 32 jobs and 1 MiB of retained text and plan bytes; the
    /// extraction window also holds at most 64 KiB of source text. The windows are
    /// independent, so a plan whose commit keeps failing takes no slot from a source
    /// that has not reached the model. Prepared jobs respect commit retry deadlines
    /// but do not consume the model-failure allowance.
    pub fn pending_memory_captures(
        &self,
        project: &str,
        harness: &str,
        now_ms: i64,
    ) -> Result<Vec<CaptureJob>, MemoryStoreError> {
        self.pending_memory_captures_for(project, harness, now_ms, None)
    }

    /// [`Self::pending_memory_captures`], and with a `session` without the sources of any other one that were queued
    /// before this store was opened, or in the queue of [`OBSERVATIONAL_CAPTURE_HARNESS`] at any time. A frozen plan is
    /// read either way, since a model has read its source. The call is an ask of the queue, and an hour of these lets
    /// what waits there expire by its seven days.
    pub fn pending_memory_captures_for(
        &self,
        project: &str,
        harness: &str,
        now_ms: i64,
        session: Option<&str>,
    ) -> Result<Vec<CaptureJob>, MemoryStoreError> {
        self.capture_asks(now_ms)
            .entry((project.to_owned(), harness.to_owned()))
            .or_insert((now_ms, now_ms))
            .1 = now_ms;
        if let Some(session) = session {
            let mut given_up = self.given_up_captures();
            if given_up.askers.len() < MAX_ASKERS {
                (given_up.askers).insert((harness.to_owned(), session.to_owned()));
            }
        }
        let kept_through = self.kept_for_own_session_through(harness);
        let bound: [&dyn ToSql; 5] = [&project, &harness, &now_ms, &session, &kept_through];
        let sources = match session {
            Some(_) => (PendingWindow::SourcesOfSession, &bound[..]),
            None => (PendingWindow::Sources, &bound[..3]),
        };
        self.read_pending_windows(&[(PendingWindow::Plans, &bound[..3]), sources])
    }

    /// The row up to which a claim of `harness` that keeps to its session gets no source of another one: the last one
    /// that was queued before this store was opened, and every one for [`OBSERVATIONAL_CAPTURE_HARNESS`].
    fn kept_for_own_session_through(&self, harness: &str) -> i64 {
        if harness == OBSERVATIONAL_CAPTURE_HARNESS {
            return i64::MAX;
        }
        self.memory_capture_rowid_at_open.load(Ordering::Relaxed)
    }

    /// Sets each pause's end that stands further ahead of `now_ms` than [`CAPTURE_FAILURE_PAUSE_MS`] to that far ahead,
    /// for the waiting sources of the pair that hold no frozen plan, and answers with the row of each and the end it
    /// had: only a clock that read later can have stored it. For a value that is no integer it answers with the end that
    /// it sets, so a damaged end fails no claim. The daemon's claim calls this ahead of
    /// [`Self::pending_memory_captures_for`], with one reading of the clock for both. A claim that finds no such end
    /// writes nothing and takes no write lock. The daemon's one lease per queue keeps every other writer
    /// of the pair's pauses out between the read and the write. Both test the pair and the waiting state on the row
    /// itself too, as the windows do.
    pub fn cap_memory_capture_pauses(
        &self,
        project: &str,
        harness: &str,
        now_ms: i64,
    ) -> Result<Vec<(i64, i64)>, MemoryStoreError> {
        let latest = now_ms.saturating_add(CAPTURE_FAILURE_PAUSE_MS);
        let further = format!(
            "WHERE rowid IN ({QUEUED_ROWIDS_SQL}) AND +project=?1 AND +harness=?2 AND +commit_seq IS NULL AND +abandoned_at_ms IS NULL AND prepared_json IS NULL AND paused_until_ms>?3"
        );
        let had: Vec<(i64, i64)> = self.inner.with_conn(|conn| {
            conn.prepare_cached(&format!(
                "SELECT rowid,paused_until_ms FROM memory_capture_jobs {further}"
            ))?
            .query_map(params![project, harness, latest], |row| {
                Ok((row.get(0)?, row.get_ref(1)?.as_i64().unwrap_or(latest)))
            })?
            .collect()
        })?;
        if !had.is_empty() {
            PreparedWrite::new(DurableWriteFamily::MemoryCapture).execute(&self.inner, |tx| {
                tx.tx().execute(
                    &format!("UPDATE memory_capture_jobs SET paused_until_ms=?3 {further}"),
                    params![project, harness, latest],
                )?;
                Ok(WriteDisposition::Applied(()))
            })?;
        }
        Ok(had)
    }

    /// Each source behind the row `behind` that a window of [`Self::pending_memory_captures_for`] could hold, in the same
    /// order and without its text: at most [`MAX_PENDING_CAPTURE_PER_PROJECT`].
    pub fn ripe_memory_capture_sources_behind(
        &self,
        project: &str,
        harness: &str,
        now_ms: i64,
        session: Option<&str>,
        behind: i64,
    ) -> Result<Vec<RipeSource>, MemoryStoreError> {
        let kept_through = self.kept_for_own_session_through(harness);
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(&ripe_sources_sql())?
                    .query_map(
                        params![project, harness, now_ms, session, kept_through, behind],
                        |row| {
                            Ok(RipeSource {
                                rowid: row.get(0)?,
                                job_id: row.get(1)?,
                                attempts: row.get(2)?,
                                failures: row.get(3)?,
                                got_no_answer: row.get(4)?,
                            })
                        },
                    )?
                    .collect()
            })
            .map_err(Into::into)
    }

    /// The first window of the sources `rowids`, by the bounds of [`Self::pending_memory_captures_for`]. One that is not
    /// ripe any more is left out.
    pub fn pending_memory_captures_of(
        &self,
        project: &str,
        harness: &str,
        now_ms: i64,
        rowids: &[i64],
    ) -> Result<Vec<CaptureJob>, MemoryStoreError> {
        let rowids = serde_json::Value::from(rowids).to_string();
        let bound: [&dyn ToSql; 4] = [&project, &harness, &now_ms, &rowids];
        self.read_pending_windows(&[(PendingWindow::SourcesNamed, &bound[..])])
    }

    fn read_pending_windows(
        &self,
        windows: &[(PendingWindow, &[&dyn ToSql])],
    ) -> Result<Vec<CaptureJob>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                let mut jobs = Vec::new();
                for &(window, bound) in windows {
                    let prepared = window == PendingWindow::Plans;
                    let mut statement = conn.prepare_cached(&pending_window_sql(window))?;
                    let rows = statement.query_map(bound, |row| {
                        let job_id: String = row.get(0)?;
                        Ok(CaptureJob {
                            said_at_ms: self.said_times().get(&job_id).copied(),
                            job_id,
                            project: row.get(1)?,
                            harness: row.get(2)?,
                            session_id: row.get(3)?,
                            message_id: row.get(4)?,
                            role: row.get(5)?,
                            text: row.get(6)?,
                            prepared: row.get(7)?,
                            attempts: row.get(8)?,
                            failures: row.get(9)?,
                            rowid: row.get(10)?,
                            created_at_ms: row.get(11)?,
                            retry_at_ms: row.get_ref(12)?.as_i64().unwrap_or(i64::MAX),
                        })
                    })?;
                    let mut bytes = 0;
                    let mut retained_bytes = 0;
                    for row in rows {
                        let job = row?;
                        let charge = job.text.len() + job.prepared.as_ref().map_or(0, String::len);
                        if (!prepared && bytes + job.text.len() > MAX_CAPTURE_SOURCE_BYTES)
                            || retained_bytes + charge > MAX_CAPTURE_BATCH_RETAINED_BYTES
                        {
                            break;
                        }
                        bytes += job.text.len();
                        retained_bytes += charge;
                        jobs.push(job);
                    }
                }
                Ok(jobs)
            })
            .map_err(Into::into)
    }

    /// Whether the row is queued and awaits extraction: it is neither
    /// deleted, completed nor abandoned and holds no frozen plan, the condition
    /// under which [`Self::begin_memory_capture_attempts`] records a dispatch.
    pub fn memory_capture_awaits_extraction(
        &self,
        row: CaptureRow<'_>,
    ) -> Result<bool, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(AWAITS_EXTRACTION_SQL)?
                    .query_row(params![row.project, row.job_id, row.rowid], |row| {
                        row.get(0)
                    })
            })
            .map_err(Into::into)
    }

    /// The rowids of the project's jobs for `harness` that are neither
    /// completed nor abandoned, whenever their next attempt is due: at most
    /// [`MAX_PENDING_CAPTURE_PER_PROJECT`].
    pub fn queued_memory_capture_rowids(
        &self,
        project: &str,
        harness: &str,
    ) -> Result<Vec<i64>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(QUEUED_ROWIDS_SQL)?
                    .query_map(params![project, harness], |row| row.get(0))?
                    .collect()
            })
            .map_err(Into::into)
    }

    /// The messages of `named`, each a session and a message id, that have a row of the project behind `rowid`, in
    /// whatever harness and state, but for the record of a refusal; behind row 0 they are all that have one. An enqueue gives a row a number
    /// above every row the table holds, so of two rows the higher number arrived later, whatever the clock read.
    pub fn memory_captures_queued_behind(
        &self,
        project: &str,
        rowid: i64,
        named: &[(String, String)],
    ) -> Result<QueuedMessages, MemoryStoreError> {
        let named = serde_json::to_string(named).expect("pairs of strings serialize");
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(QUEUED_BEHIND_SQL)?
                    .query_map(params![project, rowid, named], |row| {
                        Ok((
                            (row.get(0)?, row.get(1)?),
                            (row.get(2)?, row.get(3)?, row.get(4)?),
                        ))
                    })?
                    .collect()
            })
            .map_err(Into::into)
    }

    /// Whether the clock was seen to stand later ahead of the arrival of `job`: a row of the project that arrived
    /// before it has a later clock. The read goes through the project's rows, so it is asked only where a row that
    /// would tell is gone.
    pub fn memory_capture_clock_was_set_back(
        &self,
        job: &CaptureJob,
    ) -> Result<bool, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(LATER_CLOCK_AHEAD_SQL)?
                    .query_row(params![job.project, job.rowid, job.created_at_ms], |row| {
                        row.get(0)
                    })
            })
            .map_err(Into::into)
    }

    /// The typed times that the store holds for the messages of `project` that wait, in whatever harness.
    pub fn waiting_memory_capture_times(
        &self,
        project: &str,
    ) -> Result<Vec<i64>, MemoryStoreError> {
        let times = self.inner.with_conn(|conn| {
            conn.prepare_cached(WAITING_JOBS_SQL)?
                .query_map([project], |row| row.get(0))?
                .map(|job: rusqlite::Result<String>| Ok(self.said_times().get(&job?).copied()))
                .collect::<rusqlite::Result<Vec<_>>>()
        })?;
        Ok(times.into_iter().flatten().collect())
    }

    /// Records each dispatch, including interrupted ones, for replay and backoff until
    /// `retry_at_ms`, at most [`MAX_CAPTURE_RETRY_WAIT_MS`] ahead.
    /// A deleted, completed, or abandoned job cannot acquire an attempt.
    pub fn begin_memory_capture_attempt(
        &self,
        row: CaptureRow<'_>,
        retry_at_ms: i64,
    ) -> Result<bool, MemoryStoreError> {
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET attempts=attempts+1,retry_at_ms=?3 WHERE project=?1 AND job_id=?2 AND rowid=?4 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL", params![row.project,row.job_id,retry_at_ms,row.rowid])?;
            Ok(WriteDisposition::Applied(changed == 1))
        })
    }

    /// Records one dispatch for a whole batch, or none: a source swept or
    /// prepared since the queue was read leaves every other member untouched.
    /// Each `(row, retry_at_ms)` pair sets that source's own retry deadline, at most
    /// [`MAX_CAPTURE_RETRY_WAIT_MS`] ahead.
    pub fn begin_memory_capture_attempts(
        &self,
        jobs: &[(CaptureRow<'_>, i64)],
    ) -> Result<bool, MemoryStoreError> {
        if jobs.is_empty() || jobs.len() > MAX_CAPTURE_BATCH_JOBS {
            return Err(MemoryStoreError::Serde(
                "memory capture batch must hold 1..=32 jobs".into(),
            ));
        }
        let mut write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
        for (row, _) in jobs {
            write.domain_owner("project", row.project, row.job_id);
        }
        for (row, _) in jobs {
            write.existing_identity("project", row.project)?;
            write.existing_identity("job_id", row.job_id)?;
        }
        write.skip_audit_when_only_clean_identities();
        write.execute(&self.inner, |tx| {
            let tx = tx.tx();
            for (row, _) in jobs {
                let eligible: bool = tx.query_row(AWAITS_EXTRACTION_SQL, params![row.project,row.job_id,row.rowid], |row| row.get(0))?;
                if !eligible {
                    return Ok(WriteDisposition::Replay(false));
                }
            }
            for (row, retry_at_ms) in jobs {
                tx.execute("UPDATE memory_capture_jobs SET attempts=attempts+1,retry_at_ms=?3 WHERE project=?1 AND job_id=?2", params![row.project,row.job_id,retry_at_ms])?;
            }
            Ok(WriteDisposition::Applied(true))
        })
    }

    /// Takes back the dispatch that [`Self::begin_memory_capture_attempts`]
    /// recorded for a source of a batch that then went to no model, so that it
    /// counts for nothing in the source's retry delay, and is due again at once.
    pub fn withdraw_memory_capture_attempt(
        &self,
        row: CaptureRow<'_>,
    ) -> Result<(), MemoryStoreError> {
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            tx.tx().execute("UPDATE memory_capture_jobs SET attempts=attempts-1,retry_at_ms=0 WHERE project=?1 AND job_id=?2 AND rowid=?3 AND attempts>0 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL", params![row.project,row.job_id,row.rowid])?;
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Freezes accepted output. Replays return the first frozen bytes, never
    /// replacing a possibly committed plan with a stochastic new response.
    /// Each plan it stores raises the source's plan count, as each refused commit does
    /// ([`Self::refuse_memory_capture_commit`]). The count begins at zero where the store is opened, but at the
    /// dispatch count for a waiting source with no plan whose last recorded error is then a conflict, if it can be read.
    pub fn prepare_memory_capture(
        &self,
        row: CaptureRow<'_>,
        output: &str,
    ) -> Result<Option<String>, MemoryStoreError> {
        if output.len() > MAX_CAPTURE_PREPARED_BYTES {
            return Err(MemoryStoreError::Serde(
                "memory capture output is too large".into(),
            ));
        }
        let previous: Option<(Option<String>, Option<i64>, Option<i64>)> = self.inner.with_conn(|conn| conn.query_row(
            "SELECT prepared_json,commit_seq,abandoned_at_ms FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3",
            params![row.project,row.job_id,row.rowid], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
        ).optional())?;
        match previous {
            Some((Some(frozen), None, None)) => return Ok(Some(frozen)),
            None | Some((_, Some(_), _)) | Some((_, _, Some(_))) => return Ok(None),
            Some((None, None, None)) => {}
        }
        let mut write = prepared_write(row, &prepared_output_owner(row.job_id))?;
        // Redaction here would invalidate source quotations. Refuse instead of
        // storing output different from what the daemon validated.
        let output = match write.identity("prepared_json", output) {
            // Behind a credential's name and `=`, this scan reads the backslash that JSON
            // puts before a double quote as the value. So a finding stands only where the
            // walk, which scans a plain member unescaped as the queue scanned the source,
            // refuses the plan too. The walk alone would refuse more: a quotation can end
            // in a value that the queue keeps where more text follows on its line. A plan
            // with a row's id that would open a value for the text shown behind it stays
            // refused: the walk reads the id by itself and finds no value in it.
            Err(refusal @ MemoryStoreError::Redaction(RedactionErrorKind::SecretDetected))
                if !an_id_opens_a_value(output) =>
            {
                let policy = JsonScanPolicy::DurableRejectProtected;
                match write.json_content("prepared_json", output, policy) {
                    Ok(output) if !write.recorded_detections(&["prepared_json"]) => output,
                    _ => return Err(refusal),
                }
            }
            prepared => prepared?,
        };
        let (stored, counts) = write.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET prepared_json=?3,last_error=NULL,retry_at_ms=0 WHERE project=?1 AND job_id=?2 AND rowid=?4 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL",params![row.project,row.job_id,output,row.rowid])?;
            let stored = tx.tx().query_row("SELECT prepared_json FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL",params![row.project,row.job_id,row.rowid],|row| row.get(0)).optional()?.flatten();
            // A write that lost the race stored nothing, so it owes no audit.
            Ok(if changed == 1 {
                WriteDisposition::Applied((stored, Some(self.plan_counts_with_a_place(tx.tx(), row)?)))
            } else {
                WriteDisposition::Replay((stored, None))
            })
        })?;
        if let Some(mut counts) = counts {
            let plans = counts.entry(row.rowid).or_default();
            *plans = plans.saturating_add(1);
        }
        Ok(stored)
    }

    /// The frozen plan a pending job holds and the job's dispatch count, in
    /// one read that writes nothing. Each freeze follows a dispatch, and each
    /// refused commit records one, so the count read beside a plan names that
    /// freeze of it: a later freeze of the same bytes carries a higher count.
    pub fn frozen_memory_capture(
        &self,
        row: CaptureRow<'_>,
    ) -> Result<Option<(String, u32)>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.query_row(
                    "SELECT prepared_json,attempts FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NOT NULL",
                    params![row.project, row.job_id, row.rowid],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
            })
            .map_err(Into::into)
    }

    /// A rejected kernel transaction made no write. When the job still holds
    /// `frozen` at the dispatch count `attempts` the commit read beside it,
    /// its plan is released and the source is extracted again after
    /// `retry_at_ms`, at most [`MAX_CAPTURE_RETRY_WAIT_MS`] ahead. A conflict met at a
    /// plan count of [`MAX_CAPTURE_ATTEMPTS`] or more abandons the source, which releases
    /// its text and keeps its identity and error. A committed source is immutable.
    pub fn retry_memory_capture_reconciliation(
        &self,
        row: CaptureRow<'_>,
        (frozen, attempts): (&str, u32),
        retry_at_ms: i64,
        now_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        let (outcome, counts) = prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let counts = self.plan_counts();
            let plans = counts.get(&row.rowid).copied().unwrap_or(0);
            let abandoned_at_ms = (plans >= MAX_CAPTURE_ATTEMPTS).then_some(now_ms);
            let changed = tx.execute("UPDATE memory_capture_jobs SET prepared_json=NULL,last_error='reconciliation_conflict',retry_at_ms=?4,abandoned_at_ms=?7,text=iif(?7 IS NULL,text,'') WHERE project=?1 AND job_id=?2 AND rowid=?6 AND prepared_json=?3 AND attempts=?5 AND commit_seq IS NULL AND abandoned_at_ms IS NULL", params![row.project, row.job_id, frozen, retry_at_ms, attempts, row.rowid, abandoned_at_ms])?;
            if changed == 0 {
                return Ok(WriteDisposition::Applied((CaptureRefusal::Stale, counts)));
            }
            retire_prepared_output_scans(tx, row.project, row.job_id)?;
            let outcome = if abandoned_at_ms.is_some() {
                retire_capture_scans(tx, row.project, row.job_id)?;
                self.mark_text_cleared();
                CaptureRefusal::Abandoned
            } else {
                CaptureRefusal::Retried
            };
            Ok(WriteDisposition::Applied((outcome, counts)))
        })?;
        if outcome == CaptureRefusal::Abandoned {
            self.settle_given_up_capture(row, counts, now_ms);
        }
        Ok(outcome)
    }

    /// Marks a proven kernel commit, releasing payload bytes but retaining the
    /// source identity. A no-memory result still needs a kernel receipt.
    pub fn complete_memory_capture(
        &self,
        row: CaptureRow<'_>,
        commit_seq: i64,
    ) -> Result<bool, MemoryStoreError> {
        if commit_seq < 0 {
            return Err(MemoryStoreError::Serde(
                "invalid capture commit sequence".into(),
            ));
        }
        let counts = prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET commit_seq=?3,text='',prepared_json=NULL,last_error=NULL WHERE project=?1 AND job_id=?2 AND rowid=?4 AND commit_seq IS NULL AND prepared_json IS NOT NULL",params![row.project,row.job_id,commit_seq,row.rowid])?;
            if changed == 1 {
                retire_capture_scans(tx, row.project, row.job_id)?;
                self.mark_text_cleared();
            }
            Ok(WriteDisposition::Applied(
                (changed == 1).then(|| self.plan_counts()),
            ))
        })?;
        let completed = counts.is_some();
        if let Some(mut counts) = counts {
            counts.remove(&row.rowid);
            self.said_times().remove(row.job_id);
        }
        let stored = &self.memory_capture_since_open.stored;
        stored.fetch_add(u64::from(completed), Ordering::Relaxed);
        Ok(completed)
    }

    /// Failures retain the source and any frozen output for later recovery, which waits
    /// until `retry_at_ms`, at most [`MAX_CAPTURE_RETRY_WAIT_MS`] ahead.
    /// A `model_failure` is counted against a source that holds no frozen plan:
    /// every [`MAX_CAPTURE_FAILURES`]th pauses it, and the
    /// [`MAX_CAPTURE_ATTEMPTS`]th abandons it. One reported for a source that
    /// holds a plan changes nothing. Any other failure counts nothing against it.
    /// The caller supplies a closed error code, never a provider error body.
    /// Abandonment releases the text but keeps identity and error for status.
    /// Returns whether this call abandoned the source.
    pub fn fail_memory_capture(
        &self,
        row: CaptureRow<'_>,
        code: &str,
        retry_at_ms: i64,
        model_failure: bool,
        now_ms: i64,
    ) -> Result<bool, MemoryStoreError> {
        valid_error_code(code)?;
        let counts = prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4,failures=failures+?5 WHERE project=?1 AND job_id=?2 AND rowid=?6 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND (?5=0 OR prepared_json IS NULL)",params![row.project,row.job_id,code,retry_at_ms, i64::from(model_failure),row.rowid])?;
            let mut is_given_up = false;
            if model_failure && changed == 1 {
                let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='' WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND failures>=?4",params![row.project,row.job_id,now_ms,MAX_CAPTURE_ATTEMPTS])?;
                is_given_up = abandoned == 1;
                if is_given_up {
                    retire_capture_scans(tx, row.project, row.job_id)?;
                    self.mark_text_cleared();
                }
                // Every third failure pauses the job for a bounded window
                // rather than until the next open, so a long-lived writer recovers.
                tx.execute("UPDATE memory_capture_jobs SET paused_until_ms=?3 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND failures%?4=0",params![row.project,row.job_id,now_ms.saturating_add(CAPTURE_FAILURE_PAUSE_MS),MAX_CAPTURE_FAILURES])?;
            }
            Ok(WriteDisposition::Applied(
                is_given_up.then(|| self.plan_counts()),
            ))
        })?;
        let is_given_up = counts.is_some();
        if let Some(counts) = counts {
            self.settle_given_up_capture(row, counts, now_ms);
        }
        Ok(is_given_up)
    }

    /// Whether the last extraction of a source that awaits another one ended with no answer.
    pub fn last_extraction_got_no_answer(
        &self,
        row: CaptureRow<'_>,
    ) -> Result<bool, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(GOT_NO_ANSWER_SQL)?
                    .query_row(params![row.project, row.job_id, row.rowid], |row| {
                        row.get(0)
                    })
            })
            .map_err(Into::into)
    }

    /// Holds a source back until `until_ms`, at most [`CAPTURE_FAILURE_PAUSE_MS`] ahead, as every third recorded failure
    /// does, and records none. One that holds a frozen plan or has left the queue stays as it is, and a new owner of the
    /// store ends this pause as any other.
    pub fn pause_memory_capture(
        &self,
        row: CaptureRow<'_>,
        until_ms: i64,
    ) -> Result<(), MemoryStoreError> {
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            tx.tx().execute("UPDATE memory_capture_jobs SET paused_until_ms=?4 WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL",params![row.project,row.job_id,row.rowid,until_ms])?;
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Ends the pause that [`Self::pause_memory_capture`] has written until `until_ms`, or whose end
    /// [`Self::cap_memory_capture_pauses`] has set to that. One that a recorded failure has written since stays.
    pub fn end_memory_capture_pause(
        &self,
        row: CaptureRow<'_>,
        until_ms: i64,
    ) -> Result<(), MemoryStoreError> {
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            tx.tx().execute("UPDATE memory_capture_jobs SET paused_until_ms=0 WHERE project=?1 AND job_id=?2 AND rowid=?3 AND paused_until_ms=?4",params![row.project,row.job_id,row.rowid,until_ms])?;
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Records a failure that left the frozen plan `frozen`, read at the
    /// dispatch count `attempts`, unjudged: the job keeps the plan and waits
    /// until `retry_at_ms`, at most [`MAX_CAPTURE_RETRY_WAIT_MS`] ahead. A job that
    /// holds another plan, a later freeze of the same bytes, or none is left as it is.
    pub fn retain_memory_capture_plan(
        &self,
        row: CaptureRow<'_>,
        (frozen, attempts): (&str, u32),
        code: &str,
        retry_at_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        valid_error_code(code)?;
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4 WHERE project=?1 AND job_id=?2 AND rowid=?7 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts=?6",params![row.project,row.job_id,code,retry_at_ms,frozen,attempts,row.rowid])?;
            Ok(WriteDisposition::Applied(if changed == 1 {
                CaptureRefusal::Retried
            } else {
                CaptureRefusal::Stale
            }))
        })
    }

    /// Records a kernel refusal of the frozen plan `frozen`, read at the
    /// dispatch count `attempts`, as one dispatch. The plan is tried again after
    /// `retry_at_ms`, at most [`MAX_CAPTURE_RETRY_WAIT_MS`] ahead.
    /// The same plan meets the same refusal until canonical state changes, so
    /// the refusal that brings the plan count to [`MAX_CAPTURE_ATTEMPTS`] or more
    /// abandons the source, which releases its text and plan and keeps its identity
    /// and `code`. A plan that the store found frozen when it was opened has no count: its
    /// first refusal sets the count to the dispatch count, itself included, which every
    /// dispatch and every refused publication raised in the store. So a plan that is
    /// refused in every life of the daemon is ended, and each earlier dispatch of its
    /// source, also one that stored no plan, then counts towards both bounds. A job that holds
    /// another plan, a later freeze of the same bytes, or none is left as it
    /// is.
    pub fn refuse_memory_capture_commit(
        &self,
        row: CaptureRow<'_>,
        (frozen, attempts): (&str, u32),
        code: &str,
        retry_at_ms: i64,
        now_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        valid_error_code(code)?;
        let (outcome, mut counts) = prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let counts = self.plan_counts_with_a_place(tx, row)?;
            let plans = (counts.get(&row.rowid).copied().unwrap_or(attempts)).saturating_add(1);
            let abandoned_at_ms = (plans >= MAX_CAPTURE_ATTEMPTS).then_some(now_ms);
            let charged = tx.execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4,attempts=attempts+1,abandoned_at_ms=?8,text=iif(?8 IS NULL,text,''),prepared_json=iif(?8 IS NULL,prepared_json,NULL) WHERE project=?1 AND job_id=?2 AND rowid=?7 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts=?6",params![row.project,row.job_id,code,retry_at_ms,frozen,attempts,row.rowid,abandoned_at_ms])?;
            if charged == 0 {
                return Ok(WriteDisposition::Applied((CaptureRefusal::Stale, counts)));
            }
            let outcome = if abandoned_at_ms.is_some() {
                retire_capture_scans(tx, row.project, row.job_id)?;
                self.mark_text_cleared();
                CaptureRefusal::Abandoned
            } else {
                CaptureRefusal::Retried
            };
            Ok(WriteDisposition::Applied((outcome, counts)))
        })?;
        match outcome {
            CaptureRefusal::Retried => *counts.entry(row.rowid).or_insert(attempts) += 1,
            CaptureRefusal::Abandoned => self.settle_given_up_capture(row, counts, now_ms),
            CaptureRefusal::Stale => {}
        }
        Ok(outcome)
    }

    pub fn prune_terminal_memory_captures(&self, now_ms: i64) -> Result<usize, MemoryStoreError> {
        PreparedWrite::new(DurableWriteFamily::MemoryCapture).execute(&self.inner, |tx| {
            Ok(WriteDisposition::Applied(prune_terminal_captures(
                tx.tx(),
                now_ms,
            )?))
        })
    }

    /// The row that holds `job_id` now, as a lease taken now would name it.
    #[cfg(any(test, feature = "test-support"))]
    pub fn capture_row_for_test<'a>(&self, project: &'a str, job_id: &'a str) -> CaptureRow<'a> {
        let rowid = self
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT rowid FROM memory_capture_jobs WHERE project=?1 AND job_id=?2",
                    [project, job_id],
                    |row| row.get(0),
                )
            })
            .expect("the job is queued");
        CaptureRow {
            project,
            job_id,
            rowid,
        }
    }

    /// How many pending sources of `project` and `harness` hold no frozen plan, and when the oldest
    /// was first queued. A fragment of a long message counts as one.
    pub fn unprepared_in_queue(
        &self,
        project: &str,
        harness: &str,
    ) -> Result<(i64, Option<i64>), MemoryStoreError> {
        let (count, oldest, _) = self.unprepared_for(project, harness, None)?;
        Ok((count, oldest))
    }

    /// [`Self::unprepared_in_queue`], and how many of these are kept from `session` for another one: those that
    /// [`Self::pending_memory_captures_for`] leaves out for it. None without one.
    pub fn unprepared_for(
        &self,
        project: &str,
        harness: &str,
        session: Option<&str>,
    ) -> Result<(i64, Option<i64>, i64), MemoryStoreError> {
        let kept_through = self.kept_for_own_session_through(harness);
        self.inner
            .with_conn(|conn| {
                conn.query_row(
                    UNPREPARED_IN_QUEUE_SQL,
                    params![project, harness, session, kept_through],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
            })
            .map_err(Into::into)
    }

    /// Whether anything waits in the queue of `project` and `harness`, whenever it is due, and where `session` is one for
    /// which [`Self::pending_memory_captures_for`] leaves some out, whether anything is left to it.
    pub fn memory_capture_waits_for(
        &self,
        project: &str,
        harness: &str,
        session: Option<&str>,
    ) -> Result<bool, MemoryStoreError> {
        let kept_through = self.kept_for_own_session_through(harness);
        self.inner
            .with_conn(|conn| {
                conn.query_row(
                    WAITS_FOR_SESSION_SQL,
                    params![project, harness, session, kept_through],
                    |row| row.get(0),
                )
            })
            .map_err(Into::into)
    }

    /// What waits in the queue of `project` and `harness`, or with `every_project` in each queue of
    /// `harness` and of the same principal, or of none.
    pub fn unprepared_by_project(
        &self,
        project: &str,
        harness: &str,
        every_project: bool,
    ) -> Result<UnpreparedCaptures, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                let mut waiting = unprepared_of_harness(conn, project, harness)?;
                let of_harness = waiting.len();
                waiting.retain(|(owner, ..)| every_project || owner == project);
                Ok(UnpreparedCaptures {
                    count: waiting.len(),
                    elsewhere: of_harness - waiting.len(),
                    through: waiting.iter().map(|(.., rowid)| *rowid).max(),
                })
            })
            .map_err(Into::into)
    }

    /// Drops the pending sources of `harness`, with a frozen plan and without, those of `project` or of
    /// every project under the same principal or none, at the wish of the user. It is the write of a project's delete with `CAPTURE_DROPPED`: the
    /// text goes, and the plan with it, the identity stays for [`CAPTURE_REPLAY_RETENTION_MS`], and an extraction that is
    /// out stores nothing. The identity holds the session's id, so what a fork offers of it is a new
    /// source. None of them counts as failed or as given up. The caller holds the daemon's capture commit gate, or a
    /// publication that has read a plan could still save its memory.
    ///
    /// With `through`, the bound of [`UnpreparedCaptures`], it takes no source that was queued behind the
    /// question. One of the counted that got a plan since goes too. One that completed or left the queue since is passed
    /// over, and none goes in its place.
    ///
    /// # Errors
    ///
    /// Fails where the write does, also for one source that it could not clear or whose id it could not read, with nothing
    /// written.
    pub fn drop_unprepared_captures(
        &self,
        project: &str,
        harness: &str,
        every_project: bool,
        through: Option<i64>,
        now_ms: i64,
    ) -> Result<DroppedCaptures, MemoryStoreError> {
        let _unread = self.hold_unread_captures();
        let write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
        let (dropped, mut times, ended) = write.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let mut dropped = DroppedCaptures { count: 0, since: 0, elsewhere: 0 };
            let mut ended = Vec::new();
            for (owner, rowid) in unprepared_of_harness(tx, project, harness)? {
                if !every_project && owner != project {
                    dropped.elsewhere += 1;
                } else if through.is_some_and(|through| rowid > through) {
                    dropped.since += 1;
                } else {
                    let job: String = tx.query_row_cached(JOB_OF_ROW_SQL, [rowid], |row| row.get(0))?;
                    let changed = tx.execute_cached("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',prepared_json=NULL,last_error=?4 WHERE project=?1 AND job_id=?2 AND rowid=?5", params![owner, job, now_ms, CAPTURE_DROPPED, rowid])?;
                    // A row that a trigger keeps still waits with its text and its plan.
                    if changed != 1 {
                        return Err(rusqlite::Error::StatementChangedRows(changed));
                    }
                    retire_capture_scans(tx, &owner, &job)?;
                    self.mark_text_cleared();
                    dropped.count += 1;
                    ended.push(job);
                }
            }
            Ok(WriteDisposition::Applied((dropped, self.said_times(), ended)))
        })?;
        for job in &ended {
            times.remove(job);
        }
        Ok(dropped)
    }

    /// Called inside the write that clears a text, or behind an erase of the Kernel's rows, so that no truncation misses it.
    pub fn mark_text_cleared(&self) {
        self.memory_capture_text_cleared
            .store(true, Ordering::Relaxed);
    }

    /// Runs [`Self::truncate_write_ahead_log`] where the mark of a cleared text stands, waits at most `within` for the
    /// connection and another connection's locks together, and answers whether the mark stood. The queue's row no longer
    /// holds such a text. Until this goes through, the log or an older version of the row's page in the database file can.
    /// It reaches those two alone: two kinds of copy that outlast it stand at `secure_delete` in the comment of
    /// `ConnectionProfile::apply`, and a session's stored history keeps the same words.
    ///
    /// # Errors
    ///
    /// As [`Self::truncate_write_ahead_log`], and [`StoreError::Deadline`] where the connection stayed taken. The mark
    /// then stands for the next call.
    pub fn truncate_cleared_captures(&self, within: Duration) -> Result<bool, MemoryStoreError> {
        let is_cleared = self.memory_capture_text_cleared.load(Ordering::Relaxed);
        if is_cleared {
            self.truncate_log(Some(Instant::now() + within))?;
        }
        Ok(is_cleared)
    }

    /// Abandons the pending sources of `project` that `act` names, of each harness and principal. As
    /// [`Self::drop_unprepared_captures`] does, it takes a source with a frozen plan too, and the plan with it. The text
    /// goes from the row and stands in the write-ahead log until [`Self::truncate_write_ahead_log`]. The identity
    /// stays as [`CAPTURE_REPLAY_RETENTION_MS`] says, and none counts as failed or as given up. Answers whether any waited.
    ///
    /// # Errors
    ///
    /// [`StoreError::Deadline`] where `stopped` or `deadline` ended the wait for the unread guard, or `deadline` the
    /// wait for the write, with nothing written. A stop does not end the wait for the write.
    pub fn abandon_captures_of_project(
        &self,
        project: &str,
        act: OperatorAct,
        now_ms: i64,
        deadline: Instant,
        stopped: &dyn Fn() -> bool,
    ) -> Result<bool, MemoryStoreError> {
        let (first_queued_from, ended) = match act {
            OperatorAct::Delete => (None, CAPTURE_PROJECT_DELETED),
            OperatorAct::Restore { archived_at_ms } => {
                (Some(archived_at_ms), CAPTURE_PROJECT_RESTORED)
            }
        };
        let _unread = loop {
            if stopped() || Instant::now() >= deadline {
                return Err(StoreError::Deadline.into());
            }
            match self.memory_capture_unread.try_lock() {
                Ok(guard) => break guard,
                Err(TryLockError::Poisoned(error)) => break error.into_inner(),
                Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(5)),
            }
        };
        let abandoned = self.abandon_captures(Some(deadline), ended, now_ms, |tx| {
            tx.prepare_cached(PENDING_OF_PROJECT_SQL)?
                .query_map(params![project, first_queued_from], |row| row.try_into())?
                .collect()
        })?;
        Ok(abandoned > 0)
    }

    /// Abandons every pending source that a deletion of `session_id` takes, on a route whose queues are `own` and with the
    /// lineage rule's answer `is_proven` as [`Self::delete_session_of`] says, those with a frozen plan too. A host whose
    /// deletion can still be refused hands `false`, and the sources of other queues are left to that call. The deletion
    /// does so right ahead of the first thing it commits elsewhere: one that then ends partway leaves none of these
    /// sources to be read or published. The text and the plan go as [`Self::abandon_captures_of_project`] says, with the
    /// mark of a cleared text. Each counts as ended with its session here, and [`Self::delete_session_of`], which deletes
    /// the rows, counts it no second time. A repeat finds none.
    ///
    /// Answers the projects that the deletion is for. The delete behind this call finds these sources waiting no longer,
    /// so it takes the projects that its own rows name no more from this answer.
    ///
    /// # Errors
    ///
    /// Fails where the write does, with nothing written.
    pub fn abandon_captures_of_session(
        &self,
        session_id: &str,
        own: &[String],
        is_proven: bool,
        now_ms: i64,
    ) -> Result<BTreeSet<String>, MemoryStoreError> {
        let _unread = self.hold_unread_captures();
        let mut projects = BTreeSet::new();
        let ended = self.abandon_captures(None, CAPTURE_DROPPED, now_ms, |tx| {
            let taken = captures_of_deletion(tx, session_id, own, is_proven)?;
            projects = taken.projects;
            Ok((taken.rows.into_iter())
                .filter_map(|(project, job, _, is_pending)| is_pending.then_some((project, job)))
                .collect())
        })?;
        self.memory_capture_since_open.ended_with_session(ended);
        Ok(projects)
    }

    /// Abandons the sources that `pending` finds, each named by its project and job, with `code` in the place of an
    /// error, and answers how many they were. The caller holds the unread guard ([`Self::hold_unread_captures`]).
    fn abandon_captures(
        &self,
        deadline: Option<Instant>,
        code: &str,
        now_ms: i64,
        pending: impl FnOnce(&GuardedConn<'_>) -> rusqlite::Result<Vec<(String, String)>>,
    ) -> Result<u64, MemoryStoreError> {
        let write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
        let (ended, mut times) = write.execute_bounded(&self.inner, deadline, |tx| {
            let tx = tx.tx();
            let jobs = pending(tx)?;
            for (project, job) in &jobs {
                let changed = tx.execute_cached("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',prepared_json=NULL,last_error=?4 WHERE project=?1 AND job_id=?2", params![project, job, now_ms, code])?;
                // A row that an index misses, or that a trigger keeps, still waits with its text.
                if changed != 1 {
                    return Err(rusqlite::Error::StatementChangedRows(changed));
                }
                retire_capture_scans(tx, project, job)?;
                self.mark_text_cleared();
            }
            Ok(WriteDisposition::Applied((jobs, self.said_times())))
        })?;
        for (_, job) in &ended {
            times.remove(job);
        }
        Ok(ended.len() as u64)
    }

    /// Whether an enqueue for `session_id` under `project` finds [`CaptureEnqueue::ProjectMismatch`] by the queue's own rows. The
    /// enqueue refuses by the session's lineage as well, and this asks nothing of it. The enqueue expires old
    /// rows ahead of its question and this read expires none, so it can still say yes where the last such row is due to go.
    pub fn refuses_capture_of(
        &self,
        session_id: &str,
        project: &str,
    ) -> Result<bool, MemoryStoreError> {
        self.inner
            .with_conn(|conn| is_held_elsewhere(conn, session_id, project))
            .map_err(Into::into)
    }

    pub fn memory_capture_status(
        &self,
        project: &str,
    ) -> Result<CaptureQueueStatus, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.query_row(STATUS_SQL, [project], |row| {
                    Ok(CaptureQueueStatus {
                        pending: row.get(0)?,
                        prepared: row.get(1)?,
                        completed: row.get(2)?,
                        failed: row.get(3)?,
                    })
                })
            })
            .map_err(Into::into)
    }

    /// The roots and the queues of every project, in one snapshot. The wait for the connection and the running statement end
    /// with [`StoreError::Deadline`] at `deadline`; a lock of SQLite's can outlast it. The pending index lists the sources,
    /// and each row that it lists says itself whose it is and that it waits. No text is read. A person's mark on a root is
    /// no root, and is left out.
    pub fn project_traces(&self, deadline: Instant) -> Result<ProjectTraces, MemoryStoreError> {
        let is_over = move || Instant::now() >= deadline;
        let traces = self
            .inner
            .with_conn_interruptible(deadline, is_over, |conn| {
                let roots = conn
                    .prepare_cached("SELECT DISTINCT project_root FROM transform_session_roots WHERE instr(project_root,?1)=0")?
                    .query_map([super::MARK.to_string()], |row| row.get(0))?
                    .collect::<Result<_, _>>()?;
                let waiting = conn
                    .prepare_cached("SELECT job.project,job.harness,COUNT(*) FROM memory_capture_jobs AS listed INDEXED BY idx_memory_capture_pending CROSS JOIN memory_capture_jobs AS job ON job.rowid=listed.rowid WHERE listed.commit_seq IS NULL AND listed.abandoned_at_ms IS NULL AND +job.commit_seq IS NULL AND +job.abandoned_at_ms IS NULL GROUP BY job.project,job.harness")?
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
                    .collect::<Result<_, _>>()?;
                Ok(ProjectTraces { roots, waiting })
            })?;
        Ok(traces)
    }

    /// The queue of every project at `now_ms`, where the rows `leased` are under a lease of
    /// the caller. It returns no text and reads the pending sources, at most
    /// [`MAX_PENDING_CAPTURE_TOTAL`] of them, through the pending index, and the count of the
    /// abandoned ones from the project index alone. A pause holds its source by the rule of the
    /// windows that offer the sources: until `now_ms` has reached its end, however far ahead
    /// that stands. A long text costs the walk of its pages
    /// where the dispatches or the pause behind it in the record are to be read.
    pub fn memory_capture_overview(
        &self,
        now_ms: i64,
        leased: &HashSet<i64>,
    ) -> Result<CaptureQueueOverview, MemoryStoreError> {
        let since_open = &self.memory_capture_since_open;
        let mut overview = CaptureQueueOverview::default();
        self.inner.with_conn(|conn| {
            let mut statement = conn.prepare_cached(OVERVIEW_SQL)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let (rowid, prepared, attempts): (i64, bool, i64) =
                    (row.get(0)?, row.get(1)?, row.get(2)?);
                let (paused_until, created): (i64, i64) = (row.get(3)?, row.get(4)?);
                let age = now_ms.saturating_sub(created).max(0) as u64;
                overview.oldest_pending_age_ms = overview.oldest_pending_age_ms.max(age);
                let pause = paused_until.saturating_sub(now_ms);
                let count = if leased.contains(&rowid) {
                    &mut overview.leased
                } else if prepared {
                    &mut overview.prepared
                } else if pause > 0 {
                    let next = &mut overview.next_pause_end_in_ms;
                    *next = if overview.paused == 0 {
                        pause as u64
                    } else {
                        (*next).min(pause as u64)
                    };
                    &mut overview.paused
                } else if attempts > 0 {
                    &mut overview.retrying
                } else {
                    &mut overview.waiting
                };
                *count += 1;
            }
            overview.given_up =
                conn.prepare_cached(&given_up_sql())?
                    .query_row([i64::MIN], |row| row.get::<_, i64>(0))? as u64;
            // Behind the rows: a write that took a source out of them has committed ahead of this read.
            overview.stored_since_open = since_open.stored.load(Ordering::Relaxed);
            overview.ended_since_open = since_open.ended.load(Ordering::Relaxed);
            overview.refused_since_open = since_open.refused.load(Ordering::Relaxed);
            Ok(())
        })?;
        Ok(overview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(text: &str) -> CaptureSource<'_> {
        CaptureSource {
            project: "/project",
            harness: "pi",
            session_id: "session",
            message_id: "native-1",
            role: "user",
            text,
        }
    }

    fn truncates(store: &MemoryStore) -> bool {
        store
            .truncate_cleared_captures(Duration::from_secs(1))
            .unwrap()
    }

    fn accepted(result: CaptureEnqueue) -> String {
        match result {
            CaptureEnqueue::Accepted { job_id, .. } => job_id,
            CaptureEnqueue::Full => panic!("queue full"),
            CaptureEnqueue::ProjectMismatch => panic!("project mismatch"),
        }
    }

    fn is_replay(result: CaptureEnqueue) -> bool {
        let CaptureEnqueue::Accepted { replayed, .. } = result else {
            panic!("{result:?}")
        };
        replayed
    }

    #[test]
    fn capture_replays_and_freezes_output_across_restart() {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
        let store = MemoryStore::open(&descriptor).unwrap();
        let id = accepted(
            store
                .enqueue_memory_capture(source("Use staging port 4321."), 1)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        let scan_batches = |store: &MemoryStore| -> i64 {
            store
                .with_conn_for_test(|conn| {
                    conn.query_row("SELECT COUNT(*) FROM scan_batches", [], |row| row.get(0))
                })
                .unwrap()
        };
        let audited_at_enqueue = scan_batches(&store);
        // A queued source awaits extraction whenever its next attempt is
        // due, in its own project and harness.
        assert!(store.memory_capture_awaits_extraction(row).unwrap());
        assert!(
            !store
                .memory_capture_awaits_extraction(CaptureRow {
                    project: "/other",
                    ..row
                })
                .unwrap()
        );
        assert!(
            store
                .queued_memory_capture_rowids("/project", "opencode")
                .unwrap()
                .is_empty()
        );
        assert!(store.begin_memory_capture_attempt(row, 100).unwrap());
        assert!(
            store.memory_capture_awaits_extraction(row).unwrap(),
            "a source in its backoff still awaits extraction"
        );
        assert_eq!(
            scan_batches(&store),
            audited_at_enqueue,
            "a key-only transition stores no new text and leaves no scan receipt"
        );
        assert_eq!(
            store.prepare_memory_capture(row, "[]").unwrap(),
            Some("[]".into())
        );
        assert_eq!(
            scan_batches(&store),
            audited_at_enqueue + 1,
            "frozen output is new durable text and keeps its scan receipt"
        );
        assert_eq!(
            store.prepare_memory_capture(row, "[1]").unwrap(),
            Some("[]".into())
        );
        drop(store);
        let store = MemoryStore::open(&descriptor).unwrap();
        let jobs = store.pending_memory_captures("/project", "pi", 2).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].attempts, 1);
        assert_eq!(jobs[0].prepared.as_deref(), Some("[]"));
        // A job with a frozen plan is queued and no longer awaits extraction.
        assert!(!store.memory_capture_awaits_extraction(row).unwrap());
        assert_eq!(
            store
                .queued_memory_capture_rowids("/project", "pi")
                .unwrap(),
            [row.rowid]
        );
        assert!(store.complete_memory_capture(row, 7).unwrap());
        assert!(truncates(&store));
        assert!(
            store
                .queued_memory_capture_rowids("/project", "pi")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            store
                .enqueue_memory_capture(source("Use staging port 4321."), 3)
                .unwrap(),
            CaptureEnqueue::Accepted {
                job_id: id,
                replayed: true
            }
        );
        assert!(
            store
                .pending_memory_captures("/project", "pi", 200)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap().completed,
            1
        );
    }

    #[test]
    fn capture_redacts_sources_and_refuses_secret_outputs_and_identities() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("password=hunter-two. Use staging port 4321."), 1)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        let jobs = store.pending_memory_captures("/project", "pi", 1).unwrap();
        assert!(!jobs[0].text.contains("hunter-two"));
        assert!(jobs[0].text.contains("4321"));
        assert!(
            store
                .prepare_memory_capture(row, "password=hunter-two")
                .is_err()
        );
        let mut bad = source("Keep this.");
        bad.message_id = "password=hunter-two";
        assert!(store.enqueue_memory_capture(bad, 1).is_err());
        for word in ["module", "cli2", "CLI"] {
            let mut unknown_harness = source("Keep this.");
            unknown_harness.harness = word;
            assert!(
                store.enqueue_memory_capture(unknown_harness, 1).is_err(),
                "{word}: a harness that is neither a plugin's nor an observational route's may enqueue no source"
            );
        }
        assert!(
            store
                .pending_memory_captures("/other", "pi", 1)
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .pending_memory_captures("/project", "opencode", 1)
                .unwrap()
                .is_empty()
        );
    }

    /// A plan of the daemon's form whose one memory states and quotes `text` in place of a stored row.
    /// It ends in a blank, which a plan that is parsed and written again would not keep.
    fn plan_stating(text: &str) -> String {
        let replaced = "mem_0123456789abcdef";
        let plan = serde_json::json!({
            "version": 3,
            "model": "test/model",
            "existing": [{
                "id": replaced,
                "category": "PROJECT_RULES",
                "content": "User stated: Ask Dana.",
                "can_replace": true,
                "source_revision": 1,
                "created_commit_seq": 1,
            }],
            "memories": [{
                "category": "PROJECT_RULES",
                "content": format!("User stated: {text}"),
                "quote": text,
                "replaces": replaced,
            }],
            "head": {"commit": "0123456789abcdef0123456789abcdef01234567"},
        });
        format!("{plan} ")
    }

    /// A rule that says where a key comes from holds no key, so the queue takes it as typed. JSON
    /// puts a backslash before each of its double quotes, which the scan of the whole plan reads as
    /// a value in the first three. Each plan is taken all the same and keeps its scan receipt.
    #[test]
    fn a_plan_that_says_where_a_key_comes_from_freezes_byte_for_byte() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let scan_batches = || -> i64 {
            let count = "SELECT COUNT(*) FROM scan_batches";
            (store.with_conn_for_test(|conn| conn.query_row(count, [], |row| row.get(0)))).unwrap()
        };
        for (index, text) in [
            r#"The upload job reads UPLOAD_API_TOKEN = "${UPLOAD_VAR}" on every run."#,
            r#"Keep UPLOAD_PASSWORD = "" in the sample settings."#,
            r#"Always set UPLOAD_SECRET = process.env["UPLOAD_VAR"] in the job."#,
            "The upload job reads UPLOAD_API_TOKEN=${UPLOAD_VAR} on every run.",
            r#"The settings hold upload_api_token: "${UPLOAD_VAR}" and no value."#,
            r#"Keep UPLOAD_PASSWORD = "changeme" in the sample settings."#,
            r#"The settings hold {"upload_api_token": "${UPLOAD_VAR}"} and no value."#,
            "The upload job sets UPLOAD_SECRET=$(vault read upload) on every run.",
        ]
        .into_iter()
        .enumerate()
        {
            let id = accepted(
                store
                    .enqueue_memory_capture(numbered_source(index, text), 1)
                    .unwrap(),
            );
            let queued = job_rows(&store).pop().unwrap();
            assert_eq!(queued, (id.clone(), text.to_owned()), "taken as typed");
            let row = store.capture_row_for_test("/project", &id);
            let plan = plan_stating(text);
            let is_found_whole = !redact_durable_text(&plan).detections.is_empty();
            assert_eq!(is_found_whole, index < 3, "{text}");
            let audited = scan_batches();
            let answered = store.prepare_memory_capture(row, &plan);
            assert!(answered.is_ok(), "{text}: {answered:?}");
            assert_eq!(answered.unwrap().as_ref(), Some(&plan));
            assert_eq!(scan_batches(), audited + 1, "{text}");
            let frozen = store.frozen_memory_capture(row).unwrap();
            assert_eq!(frozen, Some((plan, 0)));
        }
    }

    /// The queue holds a mark where the user typed a value. A plan that holds a value of a key's
    /// form is refused, and so is one with a row's id that ends in a key's name, `=` and a mark
    /// that would open a value for the text behind it. The job keeps its text and holds no plan;
    /// the plan that quotes the queue's mark freezes.
    #[test]
    fn a_plan_that_holds_a_value_of_a_keys_form_is_refused_and_not_stored() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let value = ["Qd6Gj5", "Cc3Ly4"].concat();
        let typed = format!("The upload job reads UPLOAD_API_TOKEN={value} on every run.");
        let id = accepted(store.enqueue_memory_capture(source(&typed), 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        let queued = "The upload job reads UPLOAD_API_TOKEN=<REDACTED:api_token> on every run.";
        let waiting = [(id.clone(), queued.to_owned())];
        assert!(job_rows(&store) == waiting, "the queue holds the mark");
        let clean = "The upload job stops:";
        let linked = |id: &str| {
            serde_json::json!({
                "existing": [{"id": id, "category": "PROJECT_RULES", "content": "A note."}],
                "memories": [{"category": "PROJECT_RULES", "content": clean, "contests": [id]}],
            })
        };
        for (held, plan) in [
            ("a quotation", plan_stating(&typed)),
            (
                "an appended line",
                plan_stating(&format!("{clean}\nERROR: UPLOAD_API_TOKEN={value}")),
            ),
            (
                "a line that ends the assignment of the line ahead",
                plan_stating(&format!("{clean}\nERROR: UPLOAD_API_TOKEN=\n{value} ERROR")),
            ),
            (
                "a member named as a credential",
                serde_json::json!({"memories": [{"password": value}]}).to_string(),
            ),
            (
                "a member named as an identity",
                serde_json::json!({"existing": [{"id": npm_token()}]}).to_string(),
            ),
            (
                "an id that opens a value with an apostrophe",
                linked("mem-API_KEY='").to_string(),
            ),
            (
                "an id that opens a value with a quotation mark",
                linked("mem-API_KEY=\"").to_string(),
            ),
            (
                "the first of two members of one name",
                format!(r#"{{"quote":"UPLOAD_API_TOKEN={value}","quote":"{clean}"}}"#),
            ),
        ] {
            let answered = store.prepare_memory_capture(row, &plan);
            assert!(
                matches!(
                    answered,
                    Err(MemoryStoreError::Redaction(
                        RedactionErrorKind::SecretDetected
                    ))
                ),
                "{held}"
            );
            assert!(
                store.frozen_memory_capture(row).unwrap().is_none(),
                "{held}"
            );
            assert!(job_rows(&store) == waiting, "{held}");
        }
        let marked = plan_stating(queued);
        let answered = store.prepare_memory_capture(row, &marked).unwrap();
        assert_eq!(answered, Some(marked));
    }

    #[test]
    fn interrupted_dispatches_do_not_exhaust_confirmed_failure_allowance() {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
        for attempt in 0..5 {
            let store = MemoryStore::open(&descriptor).unwrap();
            let id = accepted(
                store
                    .enqueue_memory_capture(source("Keep this project fact."), 0)
                    .unwrap(),
            );
            let row = store.capture_row_for_test("/project", &id);
            let pending = store
                .pending_memory_captures("/project", "pi", 100)
                .unwrap();
            assert_eq!(pending.len(), 1);
            assert_eq!(pending[0].attempts, attempt);
            assert_eq!(pending[0].failures, 0);
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            // No terminal model error was recorded before this simulated crash.
        }
    }

    /// Changes rows with `sql` while the schema does not hold the pending index, which then lists them as they were.
    fn change_behind_the_pending_index(dir: &std::path::Path, sql: &str) {
        change_behind_an_index(dir, "idx_memory_capture_pending", sql);
    }

    fn change_behind_an_index(dir: &std::path::Path, index: &str, sql: &str) {
        // Each connection reads the schema that the one before it left.
        for sql in [
            &*format!(
                "PRAGMA writable_schema=ON;
                 CREATE TABLE taken AS SELECT * FROM sqlite_schema WHERE name='{index}';
                 DELETE FROM sqlite_schema WHERE name='{index}';"
            ),
            sql,
            "PRAGMA writable_schema=ON;
             INSERT INTO sqlite_schema SELECT * FROM taken;
             DROP TABLE taken;",
        ] {
            rusqlite::Connection::open(dir.join("memory.sqlite"))
                .unwrap()
                .execute_batch(sql)
                .unwrap();
        }
    }

    /// The pending index still lists a finished source, one that was given up, one that is too young and one under the
    /// project that it had. A sweep that took the index's word for them would fail on the first and give up the next two, and
    /// one that took the last would fail on it. The finished one is old enough to be deleted behind that.
    #[test]
    fn a_sweep_expires_no_row_that_a_damaged_index_lists() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ids: Vec<String> = (0..5)
            .map(|index| {
                let source = numbered_source(index, "Keep this project fact.");
                accepted(store.enqueue_memory_capture(source, 1).unwrap())
            })
            .collect();
        let now = 31 * DAY_MS;
        change_behind_the_pending_index(
            dir.path(),
            &format!(
                "UPDATE memory_capture_jobs SET commit_seq=7,text='' WHERE job_id='{}';
                 UPDATE memory_capture_jobs SET abandoned_at_ms={now},text='',last_error='model_failed' WHERE job_id='{}';
                 UPDATE memory_capture_jobs SET created_at_ms={now} WHERE job_id='{}';
                 UPDATE memory_capture_jobs SET project='/other' WHERE job_id='{}';",
                ids[0], ids[1], ids[2], ids[3]
            ),
        );
        assert_eq!(store.sweep_memory_captures(now).unwrap(), 0);
        // One that expired and the finished one.
        assert_eq!(store.sweep_memory_captures(now + HOUR_MS).unwrap(), 2);
        let expired: Vec<String> = store
            .with_conn_for_test(|conn| {
                conn.prepare(
                    "SELECT job_id FROM memory_capture_jobs WHERE last_error='source_expired' ORDER BY rowid",
                )?
                .query_map([], |row| row.get(0))?
                .collect()
            })
            .unwrap();
        assert_eq!(expired, ids[4..]);
    }

    /// The pending index lists seven rows for the pair, and five of them no longer belong
    /// to it: two hold another project, one another harness, one a finished source and one
    /// an abandoned one.
    #[test]
    fn a_window_returns_no_row_that_a_damaged_index_lists_for_the_pair() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ids: Vec<String> = (0..7)
            .map(|index| {
                let source = numbered_source(index, "Keep this project fact.");
                accepted(store.enqueue_memory_capture(source, 1).unwrap())
            })
            .collect();
        let rows: Vec<_> = ids
            .iter()
            .map(|id| store.capture_row_for_test("/project", id))
            .collect();
        for row in &rows[..2] {
            store.begin_memory_capture_attempt(*row, 0).unwrap();
            store.prepare_memory_capture(*row, "[]").unwrap();
        }
        // Another project's only source, which is finished behind the index.
        let finished = CaptureSource {
            project: "/finished",
            session_id: "another-session",
            message_id: "native-finished",
            ..source("Keep this project fact.")
        };
        accepted(store.enqueue_memory_capture(finished, 1).unwrap());
        change_behind_the_pending_index(
            dir.path(),
            &format!(
                "UPDATE memory_capture_jobs SET commit_seq=7,text='' WHERE project='/finished';
                 UPDATE memory_capture_jobs SET project='/other' WHERE job_id IN ('{}','{}');
                 UPDATE memory_capture_jobs SET harness='opencode' WHERE job_id='{}';
                 UPDATE memory_capture_jobs SET commit_seq=7,text='' WHERE job_id='{}';
                 UPDATE memory_capture_jobs SET abandoned_at_ms=7,text='',last_error='source_expired' WHERE job_id='{}';",
                ids[0], ids[2], ids[3], ids[4], ids[6]
            ),
        );
        // The counts by project are of the rows as well, and go by whose they are now. A project of which the index
        // alone still lists something has none.
        let traces = store.project_traces(Instant::now() + Duration::from_secs(30));
        let waiting = traces.unwrap().waiting;
        let count = |project: &str, harness: &str, count| (project.into(), harness.into(), count);
        assert_eq!(
            waiting,
            [
                count("/other", "pi", 2),
                count("/project", "opencode", 1),
                count("/project", "pi", 2)
            ]
        );
        assert_eq!(
            store
                .queued_memory_capture_rowids("/project", "pi")
                .unwrap(),
            rows.iter().map(|row| row.rowid).collect::<Vec<_>>(),
            "the index still lists every row for the pair"
        );
        let offered: Vec<String> = store
            .pending_memory_captures("/project", "pi", 1)
            .unwrap()
            .into_iter()
            .map(|job| job.job_id)
            .collect();
        assert_eq!(offered, [ids[1].as_str(), ids[5].as_str()]);
        let overview = store.memory_capture_overview(1, &HashSet::new()).unwrap();
        assert_eq!((overview.prepared, overview.waiting), (2, 3));

        // Of far pauses on every row, a claim sets that of the pair's own waiting source alone.
        store
            .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET paused_until_ms=100000000")
            .unwrap();
        let had = store.cap_memory_capture_pauses("/project", "pi", 1);
        assert_eq!(had.unwrap(), [(rows[5].rowid, 100_000_000)]);
        let set: i64 = store
            .with_conn_for_test(|conn| {
                let sql =
                    "SELECT COUNT(*) FROM memory_capture_jobs WHERE paused_until_ms<100000000";
                conn.query_row(sql, [], |row| row.get(0))
            })
            .unwrap();
        assert_eq!(set, 1);
    }

    /// The two windows at the edges of each stored wait. Every stamp stays as its writer
    /// stored it, 128 seconds or six hours past `NOW`, and the reader's clock moves: a
    /// millisecond behind `NOW`, the stamp stands further ahead than any writer sets it. A
    /// deadline holds nothing there, and a pause holds until the clock reaches its end.
    #[test]
    fn a_retry_deadline_holds_no_further_ahead_than_its_writer_stores_and_a_pause_to_its_end() {
        const NOW: i64 = 1_700_000_000_000;
        const RETRY_MS: i64 = 128_000;
        const PAUSE_MS: i64 = 21_600_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), NOW)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        // Whether the job of `row` is handed out at each edge of a wait of `longest_ms`.
        let offered = |store: &MemoryStore, row: CaptureRow<'_>, longest_ms: i64| {
            [-1, 0, longest_ms - 1, longest_ms].map(|since_now_ms| {
                let jobs = store
                    .pending_memory_captures("/project", "pi", NOW + since_now_ms)
                    .unwrap();
                jobs.iter().any(|job| job.rowid == row.rowid)
            })
        };
        let held_between = [true, false, false, true];
        // Confirmed failures at `failed_at_ms` until the count is a multiple of three, which
        // pauses the source from then on.
        let pause = |store: &MemoryStore, row: CaptureRow<'_>, retry_at_ms, failed_at_ms| {
            for _ in 0..MAX_CAPTURE_FAILURES {
                store
                    .fail_memory_capture(row, "extraction_failed", retry_at_ms, true, failed_at_ms)
                    .unwrap();
                let failures: u32 = store
                    .with_conn_for_test(|conn| {
                        conn.query_row(
                            "SELECT failures FROM memory_capture_jobs WHERE rowid=?1",
                            [row.rowid],
                            |row| row.get(0),
                        )
                    })
                    .unwrap();
                if failures.is_multiple_of(MAX_CAPTURE_FAILURES) {
                    return;
                }
            }
            panic!("no failure of the three paused the source");
        };

        store
            .begin_memory_capture_attempt(row, NOW + RETRY_MS)
            .unwrap();
        // A retry deadline holds in the store's next opening too.
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(
            offered(&store, row, RETRY_MS),
            held_between,
            "a source's retry"
        );

        // So does that of a source whose dispatch failed: an open keeps the count of its
        // failures and the deadline. The count is read a millisecond behind `NOW`, where the
        // source is handed out.
        let failures = |store: &MemoryStore| {
            let jobs = store
                .pending_memory_captures("/project", "pi", NOW - 1)
                .unwrap();
            jobs[0].failures
        };
        store
            .fail_memory_capture(row, "extraction_failed", NOW + RETRY_MS, true, NOW)
            .unwrap();
        assert_eq!(failures(&store), 1);
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(failures(&store), 1, "an open keeps the count");
        assert_eq!(
            offered(&store, row, RETRY_MS),
            held_between,
            "a failed source's retry"
        );

        pause(&store, row, 0, NOW);
        assert_eq!(
            offered(&store, row, PAUSE_MS),
            [false, false, false, true],
            "a source's pause"
        );

        // A second source takes the later pauses, since the ninth failure of one abandons it.
        let second = numbered_source(2, "The build uses cargo.");
        let second = accepted(store.enqueue_memory_capture(second, NOW).unwrap());
        let second = store.capture_row_for_test("/project", &second);
        // A millisecond behind `NOW` one of the two holds nothing: in the first row the pause has
        // ended, and in the second the retry stands too far ahead.
        for (running, row, retry_at_ms, failed_at_ms) in [
            ("the retry", row, NOW + 4_000, NOW - PAUSE_MS - 1),
            ("the pause", second, NOW + RETRY_MS, NOW - 2_000),
        ] {
            pause(&store, row, retry_at_ms, failed_at_ms);
            let offered = offered(&store, row, RETRY_MS);
            assert!(!offered[0], "{running} holds the source");
        }

        // An open clears that pause and leaves the deadline that stands beside it.
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(
            offered(&store, second, RETRY_MS),
            held_between,
            "a paused source's retry"
        );

        // The plan is frozen on a row whose pause runs again, which its window does not read.
        pause(&store, second, NOW + RETRY_MS, NOW - 2_000);
        let again = offered(&store, second, RETRY_MS);
        assert!(!again[0], "the pause holds again");
        store.prepare_memory_capture(second, "[]").unwrap();
        store
            .fail_memory_capture(second, "kernel_write_failed", NOW + RETRY_MS, false, NOW)
            .unwrap();
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(
            offered(&store, second, RETRY_MS),
            held_between,
            "a frozen plan's retry"
        );
    }

    /// A claim sets the end of each pause of its own pair that stands further ahead than six hours, also of a source
    /// whose retry deadline runs, and of nothing else: a source with no pause, an end at the six hours, a frozen plan,
    /// the other harness and another project stay as they are, and so does every other column. A second claim finds
    /// none. Ahead of the write such an end holds its source in each of the reads of a claim.
    #[test]
    fn a_claim_sets_the_far_pauses_of_its_own_pair_alone_and_once() {
        const NOW: i64 = 1_700_000_000_000;
        const LATEST: i64 = NOW + 21_600_000;
        const FAR: i64 = LATEST + 1;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let rows: Vec<i64> = [
            ("far", "/project", "pi", FAR, 0),
            ("far-in-its-retry", "/project", "pi", 2 * NOW, NOW + 1_000),
            ("at-the-bound", "/project", "pi", LATEST, 0),
            ("planned", "/project", "pi", FAR, 0),
            ("other-harness", "/project", "opencode", FAR, 0),
            ("other-project", "/another", "pi", FAR, 0),
            ("not-paused", "/project", "pi", 0, 0),
            ("nearer", "/project", "pi", NOW + 1, 0),
        ]
        .into_iter()
        .map(|(message_id, project, harness, paused_until_ms, retry_at_ms)| {
            let queued = CaptureSource {
                project,
                harness,
                session_id: message_id,
                message_id,
                ..source("Keep this project fact.")
            };
            let id = accepted(store.enqueue_memory_capture(queued, NOW).unwrap());
            let row = store.capture_row_for_test(project, &id);
            if message_id == "planned" {
                store.prepare_memory_capture(row, "[]").unwrap();
            }
            store
                .execute_tag_sql_for_test(&format!(
                    "UPDATE memory_capture_jobs SET attempts=5,failures=3,last_error='model_failed',retry_at_ms={retry_at_ms},paused_until_ms={paused_until_ms} WHERE rowid={}",
                    row.rowid
                ))
                .unwrap();
            row.rowid
        })
        .collect();
        let table = || -> Vec<(i64, String)> {
            store
                .with_conn_for_test(|conn| {
                    conn.prepare(
                        "SELECT paused_until_ms,json_array(attempts,failures,retry_at_ms,last_error,prepared_json,text,commit_seq,abandoned_at_ms,created_at_ms) FROM memory_capture_jobs ORDER BY rowid",
                    )?
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect()
                })
                .unwrap()
        };
        let ripe = store
            .pending_memory_captures_for("/project", "pi", NOW, Some("far"))
            .unwrap();
        let ripe: Vec<i64> = ripe.iter().map(|job| job.rowid).collect();
        assert_eq!(ripe, [rows[3], rows[6]], "the plan and the unpaused source");
        let listed = store
            .ripe_memory_capture_sources_behind("/project", "pi", NOW, None, 0)
            .unwrap();
        let listed: Vec<i64> = listed.iter().map(|source| source.rowid).collect();
        assert_eq!(listed, [rows[6]]);

        let mut expected = table();
        let mut had = store
            .cap_memory_capture_pauses("/project", "pi", NOW)
            .unwrap();
        had.sort_unstable();
        assert_eq!(had, [(rows[0], FAR), (rows[1], 2 * NOW)]);
        expected[0].0 = LATEST;
        expected[1].0 = LATEST;
        assert_eq!(table(), expected);
        let again = store
            .cap_memory_capture_pauses("/project", "pi", NOW)
            .unwrap();
        assert_eq!(again, []);
        assert_eq!(table(), expected);
    }

    /// A pause's end that is no integer, which no writer stores, fails no claim of its pair: the claim sets it as one that
    /// stands too far ahead, and the source beside it is offered.
    #[test]
    fn a_pause_that_ends_at_no_number_costs_no_other_source_its_claim() {
        const NOW: i64 = 1_700_000_000_000;
        const LATEST: i64 = NOW + 21_600_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let [damaged, whole] = [0, 1].map(|index| {
            let source = numbered_source(index, "Keep this project fact.");
            let id = accepted(store.enqueue_memory_capture(source, NOW).unwrap());
            store.capture_row_for_test("/project", &id).rowid
        });
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE memory_capture_jobs SET paused_until_ms='damaged' WHERE rowid={damaged}"
            ))
            .unwrap();
        let offered_at = |now_ms: i64| -> Vec<i64> {
            store
                .cap_memory_capture_pauses("/project", "pi", now_ms)
                .unwrap();
            let jobs = store.pending_memory_captures("/project", "pi", now_ms);
            jobs.unwrap().iter().map(|job| job.rowid).collect()
        };
        assert_eq!(offered_at(NOW), [whole]);
        assert_eq!(offered_at(LATEST - 1), [whole]);
        assert_eq!(offered_at(LATEST), [damaged, whole]);
    }

    /// 34 turns queued under a clock that is set back before each: a full window holds the
    /// first 32 ripe ones as they arrived, though each stamp of a turn, its enqueue's and
    /// its retry's, falls behind the one before it, and turns that wait take no place.
    #[test]
    fn a_full_window_holds_the_first_ripe_turns_in_the_order_of_arrival() {
        const NOW: i64 = 1_700_000_000_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ids: Vec<String> = (0..34)
            .map(|index| {
                accepted(
                    store
                        .enqueue_memory_capture(
                            numbered_source(index, "Keep this project fact."),
                            NOW - index as i64 * 1_000,
                        )
                        .unwrap(),
                )
            })
            .collect();
        let row = |id| store.capture_row_for_test("/project", id);
        let offered = |now_ms: i64| -> Vec<String> {
            store
                .pending_memory_captures("/project", "pi", now_ms)
                .unwrap()
                .into_iter()
                .map(|job| job.job_id)
                .collect()
        };
        let retry_at = |place: usize| NOW + 100_000 - place as i64 * 1_000;

        for (place, id) in ids[..32].iter().enumerate() {
            store
                .begin_memory_capture_attempt(row(id), retry_at(place))
                .unwrap();
        }
        assert_eq!(
            offered(NOW),
            ids[32..],
            "two ripe turns behind 32 whose retry alone runs"
        );

        for (place, id) in ids[..32].iter().enumerate() {
            for _ in 0..MAX_CAPTURE_FAILURES {
                store
                    .fail_memory_capture(row(id), "extraction_failed", retry_at(place), true, NOW)
                    .unwrap();
            }
        }
        assert_eq!(
            offered(NOW + 100_000),
            ids[32..],
            "two ripe turns behind 32 whose pause alone runs"
        );
        assert_eq!(
            offered(NOW + CAPTURE_FAILURE_PAUSE_MS),
            ids[..32],
            "the sources, once every pause has ended"
        );

        for (place, id) in ids.iter().enumerate() {
            store.prepare_memory_capture(row(id), "[]").unwrap();
            store
                .fail_memory_capture(row(id), "kernel_write_failed", retry_at(place), false, NOW)
                .unwrap();
        }
        assert_eq!(
            offered(NOW + 68_000),
            ids[32..],
            "two ripe plans behind 32 whose retry runs"
        );
        assert_eq!(offered(NOW + 100_000), ids[..32], "the frozen plans");
    }

    #[test]
    fn confirmed_failures_pause_work_until_a_new_owner_can_retry() {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
        let store = MemoryStore::open(&descriptor).unwrap();
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 0)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        for _ in 0..MAX_CAPTURE_FAILURES {
            store.begin_memory_capture_attempt(row, 0).unwrap();
            store
                .fail_memory_capture(row, "extraction_failed", 0, true, 0)
                .unwrap();
        }
        assert!(
            store
                .pending_memory_captures("/project", "pi", 100)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap().completed,
            0
        );
        drop(store);
        let reopened = MemoryStore::open(&descriptor).unwrap();
        let pending = reopened
            .pending_memory_captures("/project", "pi", 100)
            .unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].attempts, MAX_CAPTURE_FAILURES);
        assert_eq!(pending[0].failures, 3, "an open keeps the count");
        assert_eq!(pending[0].failures_since_pause(), 0);
    }

    #[test]
    fn confirmed_failures_pause_work_for_a_bounded_window_without_a_new_owner() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 0)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        for _ in 0..MAX_CAPTURE_FAILURES {
            store.begin_memory_capture_attempt(row, 0).unwrap();
            store
                .fail_memory_capture(row, "extraction_failed", 0, true, 1_000)
                .unwrap();
        }
        assert!(
            store
                .pending_memory_captures("/project", "pi", 1_000 + CAPTURE_FAILURE_PAUSE_MS - 1)
                .unwrap()
                .is_empty(),
            "the exhausted allowance pauses the source for the whole window"
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap().pending,
            1,
            "a paused source still occupies its queue slot"
        );
        let resumed = store
            .pending_memory_captures("/project", "pi", 1_000 + CAPTURE_FAILURE_PAUSE_MS)
            .unwrap();
        assert_eq!(
            resumed.len(),
            1,
            "the pause lifts on its own once the window passes"
        );
        assert_eq!(resumed[0].attempts, MAX_CAPTURE_FAILURES);
        assert_eq!(resumed[0].failures, 3, "a pause keeps the count");
        assert_eq!(
            resumed[0].failures_since_pause(),
            0,
            "a lifted pause grants a fresh failure allowance"
        );
    }

    #[test]
    fn job_identity_derives_from_redacted_text_so_a_stored_digest_cannot_confirm_a_secret() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let raw = "password=hunter-two. Use staging port 4321.";
        let redacted = context_core::redaction::redact_durable_text(raw).text;
        assert_ne!(redacted, raw);
        let digest = |text: &str| {
            let mut hash = Sha256::new();
            hash.update(b"eidnara-memory-capture-source-v2");
            for part in ["/project", "pi", "session", "native-1", "user", text] {
                hash.update((part.len() as u64).to_le_bytes());
                hash.update(part.as_bytes());
            }
            format!("{:x}", hash.finalize())
        };
        let id = accepted(store.enqueue_memory_capture(source(raw), 1).unwrap());
        assert_eq!(id, digest(&redacted));
        assert_ne!(id, digest(raw));
        assert_eq!(
            store.enqueue_memory_capture(source(raw), 2).unwrap(),
            CaptureEnqueue::Accepted {
                job_id: id,
                replayed: true
            }
        );
    }

    /// [`row_before`] of a build before the last release.
    fn earlier_row(
        store: &MemoryStore,
        source: &CaptureSource<'_>,
        text: &str,
        finished: bool,
    ) -> String {
        row_before(store, EARLIER_JOB_ID_DOMAIN, source, text, finished)
    }

    /// Writes the row that the build whose ids are of `domain` made of `source`, which stored
    /// `text` of it, and returns the row's id. A finished row keeps no text.
    fn row_before(
        store: &MemoryStore,
        domain: &[u8],
        source: &CaptureSource<'_>,
        text: &str,
        finished: bool,
    ) -> String {
        let id = job_id(domain, source, text);
        store
            .with_fenced_conn_for_test(|conn| {
                conn.execute(
                    "INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,created_at_ms,commit_seq) VALUES (?1,?2,?3,?4,?5,?6,?7,1,?8)",
                    params![
                        id,
                        source.project,
                        source.harness,
                        source.session_id,
                        source.message_id,
                        source.role,
                        if finished { "" } else { text },
                        finished.then_some(7),
                    ],
                )
            })
            .unwrap();
        id
    }

    /// The value is computed outside this crate, by the encoding of the build before this one.
    #[test]
    fn the_earlier_id_is_the_one_the_build_before_gave() {
        let text = "Keep this project fact.";
        assert_eq!(
            earlier_job_id(&source(text), text),
            "3defb8e16450d97e15985f2645af801027ffd9376739c23c297c1924bb3dccef"
        );
    }

    fn job_rows(store: &MemoryStore) -> Vec<(String, String)> {
        store
            .with_conn_for_test(|conn| {
                conn.prepare("SELECT job_id,text FROM memory_capture_jobs ORDER BY rowid")?
                    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect()
            })
            .unwrap()
    }

    fn npm_token() -> String {
        // The last six characters are the checksum of the 30 before them.
        ["npm_", "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5", "0Zb5Hm"].concat()
    }

    /// Google's shortest token: its placeholder is four bytes longer.
    fn google_token() -> String {
        ["ya29.", "a0AfH6SMBq7Zt3Kp1Lm9"].concat()
    }

    /// A message that a build with scanner version 11 queued, whose rules left a vendor's token or a
    /// field's value in its text or took a part of it, is offered again after the upgrade: it is a replay
    /// of that build's job, waiting or done. Without that job the message is stored under the id of
    /// the text this build leaves, and no digest of the token is.
    #[test]
    fn a_source_the_build_before_queued_is_a_replay_of_its_job() {
        let google = google_token();
        let gitlab = ["glpat-", "q8Zt3Kp1Lm9Xw2Vb7Ny4", "Rc6Hd0J.01.0a1bcdefg"].concat();
        let npm = npm_token();
        let stripe = ["sk_live_", "Ab3dE5fGh7Jk9Lm2Np4Qr6St"].concat();
        let slack = [
            "xoxb-",
            "123456789012-1234567890123",
            "-Ab3dE5fGh7Jk9Lm2Np4Qr6Sv",
        ]
        .concat();
        let sendgrid = [
            "SG",
            "q8Zt3Kp1Lm9Xw2Vb7Ny4Rc",
            "Hd0Jf5Gs6Tk2Pq9Wz3Lx7Mv1Bn4Cr8Dy5Fh0Jt6KuEi",
        ]
        .join(".");
        let sentence = |token: &str| format!("Upload with {token}, please.");
        let beside_test = |token: &str| format!("Our test token is {token} until Friday");
        // Both runs in front of the token have the shape of the token up to the full stop
        // inside it. The first fails the entropy floor of the rule and the second passes it.
        let (dull, sharp) = ("A".repeat(40), "q8Zt3Kp1Lm9Xw2Vb7Ny4".repeat(2));
        let joined = |run: &str, token: &str| format!("Use SG.{run}.{token} now");
        let secret = "<REDACTED:secret>";
        let value = ["Qd6Gj5", "Cc3Ly4"].concat();
        let field = |value: &str| format!("The api_key: {value} is good until Friday.");
        for (raw, stored_then, stored_now) in [
            (
                sentence(&google),
                sentence(&google),
                sentence("<GOOGLE_OAUTH_TOKEN_REDACTED>"),
            ),
            (
                sentence(&gitlab),
                sentence(&format!("{secret}Rc6Hd0J.01.0a1bcdefg")),
                sentence("<GITLAB_TOKEN_REDACTED>"),
            ),
            (
                sentence(&npm),
                sentence(&npm),
                sentence("<NPM_TOKEN_REDACTED>"),
            ),
            (sentence(&stripe), sentence(&stripe), sentence(secret)),
            (
                beside_test(&slack),
                beside_test(&slack),
                beside_test("<SLACK_TOKEN_REDACTED>"),
            ),
            (
                joined(&dull, &sendgrid),
                joined(&dull, secret),
                joined(&dull, secret),
            ),
            (
                joined(&sharp, &sendgrid),
                joined(&sharp, secret),
                format!("Use {secret} now"),
            ),
            (field(&value), field(&value), field("<REDACTED:api_key>")),
        ] {
            for finished in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let store = MemoryStore::open_for_test(dir.path(), "capture");
                let earlier = earlier_row(&store, &source(&raw), &stored_then, finished);
                let before = job_rows(&store);
                assert_eq!(
                    store.enqueue_memory_capture(source(&raw), 2).unwrap(),
                    CaptureEnqueue::Accepted {
                        job_id: earlier.clone(),
                        replayed: true
                    },
                    "{stored_now}"
                );
                assert_eq!(job_rows(&store), before, "{stored_now}");
            }
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let id = accepted(store.enqueue_memory_capture(source(&raw), 1).unwrap());
            assert_eq!(id, job_id(JOB_ID_DOMAIN, &source(&raw), &stored_now));
            assert_eq!(job_rows(&store), [(id, stored_now)]);
        }
    }

    /// A build with scanner version 14 stored a field's value mid-line and gave the job an id that no
    /// lookup makes today. Offered again, the message is a second row, and the old one stays as it is.
    #[test]
    fn a_source_that_version_14_queued_with_a_value_mid_line_is_a_second_row() {
        let sentence = |value: &str| format!("The api_key: {value} is good until Friday.");
        let raw = sentence(&["Qd6Gj5", "Cc3Ly4"].concat());
        let stored_now = sentence("<REDACTED:api_key>");
        for finished in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            row_before(&store, JOB_ID_DOMAIN, &source(&raw), &raw, finished);
            let [before] = <[_; 1]>::try_from(job_rows(&store)).unwrap();
            let id = job_id(JOB_ID_DOMAIN, &source(&raw), &stored_now);
            assert_eq!(
                store.enqueue_memory_capture(source(&raw), 2).unwrap(),
                CaptureEnqueue::Accepted {
                    job_id: id.clone(),
                    replayed: false
                }
            );
            assert_eq!(job_rows(&store), [before, (id, stored_now.clone())]);
        }
    }

    /// A source at the bound whose placeholder is longer than its token: the job that the build
    /// before gave it is found, waiting or done, and without one the source is refused.
    #[test]
    fn a_source_that_grows_past_the_bound_is_still_a_replay() {
        let token = google_token();
        let mut raw = format!("{token} ");
        while raw.len() < MAX_CAPTURE_SOURCE_BYTES {
            raw.push_str("A line of a log. ");
        }
        raw.truncate(MAX_CAPTURE_SOURCE_BYTES);
        for finished in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let earlier = earlier_row(&store, &source(&raw), &raw, finished);
            assert_eq!(
                store.enqueue_memory_capture(source(&raw), 2).unwrap(),
                CaptureEnqueue::Accepted {
                    job_id: earlier,
                    replayed: true
                }
            );
            assert_eq!(job_rows(&store).len(), 1);
        }
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert!(matches!(
            store.enqueue_memory_capture(source(&raw), 2),
            Err(MemoryStoreError::Serde(_))
        ));
        assert!(job_rows(&store).is_empty());
        // Refused for its principal it stores no text, and leaves its record as any other source does.
        accepted(store.enqueue_memory_capture(source("A fact."), 3).unwrap());
        let named = CaptureSource {
            project: "/project:principal:alice",
            message_id: "grows",
            ..source(&raw)
        };
        let refused = store.enqueue_memory_capture(named, 3).unwrap();
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        assert_eq!(job_rows(&store).len(), 2);
    }

    /// The build before this one queued a message with a token in it, and this build queued an
    /// edit of the message with the placeholder in its place, so both leave the same text now.
    /// Each of the two, offered again, is a replay of its own job.
    #[test]
    fn a_message_and_its_edit_are_each_a_replay_of_their_own_job() {
        let sentence = |token: &str| format!("Upload with {token}, please.");
        let original = sentence(&google_token());
        let edited = sentence("<GOOGLE_OAUTH_TOKEN_REDACTED>");
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let earlier = earlier_row(&store, &source(&original), &original, false);
        let later = accepted(store.enqueue_memory_capture(source(&edited), 2).unwrap());
        assert_eq!(later, job_id(JOB_ID_DOMAIN, &source(&original), &edited));
        for (text, job) in [(&original, &earlier), (&edited, &later)] {
            assert_eq!(
                store.enqueue_memory_capture(source(text), 3).unwrap(),
                CaptureEnqueue::Accepted {
                    job_id: job.clone(),
                    replayed: true
                },
                "{text}"
            );
        }
        assert_eq!(job_rows(&store).len(), 2);
    }

    /// A message that held a placeholder is edited to hold a token, of which the build before
    /// left that very placeholder. The row this build wrote of the first text is no row of that
    /// build, so the edit is a job of its own.
    #[test]
    fn an_edit_is_no_replay_of_a_row_this_build_wrote() {
        let gitlab = ["glpat-", "q8Zt3Kp1Lm9Xw2Vb7Ny4", "Rc6Hd0J"].concat();
        let sentence = |token: &str| format!("Upload with {token}, please.");
        let first = sentence("<REDACTED:secret>Rc6Hd0J");
        let edited = sentence(&gitlab);
        assert_eq!(earlier_durable_text(&edited), first);
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let one = accepted(store.enqueue_memory_capture(source(&first), 1).unwrap());
        assert_eq!(
            store.enqueue_memory_capture(source(&edited), 2).unwrap(),
            CaptureEnqueue::Accepted {
                job_id: job_id(
                    JOB_ID_DOMAIN,
                    &source(&edited),
                    &sentence("<GITLAB_TOKEN_REDACTED>")
                ),
                replayed: false
            }
        );
        let rows = job_rows(&store);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], (one, first));
        assert_eq!(rows[1].1, sentence("<GITLAB_TOKEN_REDACTED>"));
    }

    /// The fragments of `text` cut at `cut`, each queued with the text beside it: the ids of
    /// their jobs.
    fn enqueue_cut(store: &MemoryStore, text: &str, cut: usize) -> [String; 2] {
        [("part-0", 0..cut), ("part-1", cut..text.len())].map(|(message_id, range)| {
            let fragment = CaptureSource {
                message_id,
                ..source(&text[range.clone()])
            };
            let beside = BesideFragment::of(text, range);
            accepted(
                store
                    .enqueue_memory_capture_fragment(fragment, beside, None, None, 2)
                    .unwrap(),
            )
        })
    }

    /// The fragments of one message, each queued with the text beside it: a token
    /// the cut runs through is stored in neither, and the fragments the build before
    /// stored it in are replays.
    #[test]
    fn a_fragment_stores_no_part_of_a_token_its_cut_runs_through() {
        let before = format!("{}The deploy token is ", "A line of a log.\n".repeat(960));
        let after = ", please rotate it.";
        let text = format!("{before}{}{after}", npm_token());
        for cut in [
            before.len() + 1,
            before.len() + 20,
            text.len() - after.len() - 1,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let [first, second] = enqueue_cut(&store, &text, cut);
            assert_eq!(
                job_rows(&store),
                [
                    (first, format!("{before}<NPM_TOKEN_REDACTED>")),
                    (second, format!("<NPM_TOKEN_REDACTED>{after}")),
                ],
                "cut at {cut}"
            );

            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let (left, right) = text.split_at(cut);
            let earlier = [("part-0", left), ("part-1", right)].map(|(message_id, part)| {
                let fragment = CaptureSource {
                    message_id,
                    ..source(part)
                };
                earlier_row(&store, &fragment, part, false)
            });
            assert_eq!(enqueue_cut(&store, &text, cut), earlier, "cut at {cut}");
            assert_eq!(job_rows(&store).len(), 2, "cut at {cut}");
        }
    }

    /// The release before this one scanned a fragment alone, so it stored a token that the cut runs
    /// through in two halves, and withheld what stands whole in one of them. Each of its jobs,
    /// waiting or done, is found when the fragment is offered again with the text beside it.
    #[test]
    fn a_fragment_the_release_before_queued_is_a_replay_of_its_job() {
        let token = npm_token();
        let (head, rest) = token.split_at(20);
        let before = [
            "Deploy with password=",
            "hunter-two-hunter on Friday. The deploy token is ",
        ]
        .concat();
        let text = format!("{before}{token}, please rotate it.");
        let cut = before.len() + head.len();
        let (left, right) = text.split_at(cut);
        let [left_then, right_then] = [left, right].map(|part| redact_durable_text(part).text);
        assert!(left_then.ends_with(head) && !left_then.contains("hunter"));
        assert!(right_then.starts_with(rest));
        for finished in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let released = [("part-0", left, &left_then), ("part-1", right, &right_then)].map(
                |(message_id, part, stored)| {
                    let fragment = CaptureSource {
                        message_id,
                        ..source(part)
                    };
                    row_before(&store, JOB_ID_DOMAIN, &fragment, stored, finished)
                },
            );
            assert_eq!(enqueue_cut(&store, &text, cut), released);
            assert_eq!(job_rows(&store).len(), 2);
        }
    }

    /// The word behind the field's name fits the match limit and the whole match does not. The build
    /// before this rule left the text behind the value as written, and so does this one: a fragment
    /// of such text alone finds its job.
    #[test]
    fn a_fragment_behind_a_value_over_the_match_limit_is_a_replay_of_its_job() {
        let value = ["Qd6Gj5", "Cc3Ly4"].concat();
        let ahead = format!("token: {value}\"{}", "x".repeat(1024));
        let behind = format!("{} and more", "x".repeat(31_726));
        let fragment = CaptureSource {
            message_id: "part-1",
            ..source(&behind)
        };
        for finished in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let queued = row_before(&store, FRAGMENT_JOB_ID_DOMAIN, &fragment, &behind, finished);
            let [_, offered] = enqueue_cut(&store, &format!("{ahead}{behind}"), ahead.len());
            assert_eq!(offered, queued);
            assert_eq!(job_rows(&store).len(), 2);
        }
    }

    /// The same bytes of a fragment are offered twice, and only the text before them changed: it
    /// completes a token now. The second offer is a job of its own, though the build before would
    /// have left both the same.
    #[test]
    fn a_fragment_whose_neighbour_completes_a_token_is_a_new_job() {
        let token = npm_token();
        let (head, rest) = token.split_at(10);
        let text = |head: &str| format!("The deploy token is {head}{rest}, please rotate it.");
        let cut = "The deploy token is ".len() + head.len();
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let [_, plain] = enqueue_cut(&store, &text(&head.replace("npm", "npx")), cut);
        let [_, masked] = enqueue_cut(&store, &text(head), cut);
        let rows = job_rows(&store);
        assert!(rows.contains(&(plain, format!("{rest}, please rotate it."))));
        assert!(rows.contains(&(masked, "<NPM_TOKEN_REDACTED>, please rotate it.".into())));
        assert_eq!(rows.len(), 4);

        // The same for a fragment whose text behind it completes the token.
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let short = &token[..token.len() - 6];
        let [plain, _] = enqueue_cut(&store, &text(head).replace(&token, short), cut);
        let [masked, _] = enqueue_cut(&store, &text(head), cut);
        let rows = job_rows(&store);
        assert!(rows.contains(&(plain, format!("The deploy token is {head}"))));
        assert!(rows.contains(&(masked, "The deploy token is <NPM_TOKEN_REDACTED>".into())));
        assert_eq!(rows.len(), 4);
    }

    /// Each side of a fragment begins and ends with a whole character, also where its bound falls
    /// inside one.
    #[test]
    fn the_text_beside_a_fragment_is_cut_between_two_characters() {
        // The four bytes of the crab stand at 2 of each seven, and both bounds inside them.
        let text = "ab🦀\n".repeat(30_000);
        let fragment = 77_000..91_001;
        let BesideFragment { lead, tail } = BesideFragment::of(&text, fragment.clone());
        for side in [lead, tail] {
            let short = FRAGMENT_CONTEXT_BYTES - side.len();
            assert!((1..=3).contains(&short), "{short}");
        }
        assert_eq!(
            [lead, &text[fragment.clone()], tail].concat(),
            text[fragment.start - lead.len()..fragment.end + tail.len()]
        );
    }

    #[test]
    fn exhausted_attempts_abandon_a_source_beyond_queue_quota_and_owner_resets() {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
        let store = MemoryStore::open(&descriptor).unwrap();
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 0)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        for attempt in 0..MAX_CAPTURE_ATTEMPTS {
            assert!(
                store.begin_memory_capture_attempt(row, 0).unwrap(),
                "attempt {attempt} must still be dispatchable"
            );
            let is_given_up = store
                .fail_memory_capture(row, "extraction_failed", 0, true, 50)
                .unwrap();
            assert_eq!(is_given_up, attempt == 8, "attempt {attempt}");
        }
        assert!(
            !store
                .fail_memory_capture(row, "extraction_failed", 0, true, 50)
                .unwrap(),
            "an abandoned source is not abandoned again"
        );
        assert!(
            store
                .pending_memory_captures("/project", "pi", 100)
                .unwrap()
                .is_empty()
        );
        assert!(!store.begin_memory_capture_attempt(row, 0).unwrap());
        assert_eq!(store.prepare_memory_capture(row, "[]").unwrap(), None);
        assert_eq!(
            store.memory_capture_status("/project").unwrap(),
            CaptureQueueStatus {
                pending: 0,
                prepared: 0,
                completed: 0,
                failed: 1
            }
        );
        let text: String = store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT text FROM memory_capture_jobs WHERE job_id=?1",
                    [&id],
                    |row| row.get(0),
                )
            })
            .unwrap();
        assert_eq!(text, "", "an abandoned source releases its text bytes");
        assert_eq!(
            store
                .with_conn_for_test(|conn| pending_capture_counts(conn, "/project"))
                .unwrap(),
            (0, 0),
            "abandoned sources do not consume the pending quota"
        );
        drop(store);
        let reopened = MemoryStore::open(&descriptor).unwrap();
        assert!(
            reopened
                .pending_memory_captures("/project", "pi", 100)
                .unwrap()
                .is_empty(),
            "a new store owner must not revive an abandoned source"
        );
        assert_eq!(
            reopened
                .enqueue_memory_capture(source("Keep this project fact."), 3)
                .unwrap(),
            CaptureEnqueue::Accepted {
                job_id: id,
                replayed: true
            }
        );
        assert_eq!(
            reopened.memory_capture_status("/project").unwrap().pending,
            0
        );
    }

    fn numbered_source(index: usize, text: &str) -> CaptureSource<'_> {
        // Leaked ids keep the borrowed source shape for a handful of rows.
        CaptureSource {
            message_id: Box::leak(format!("native-{index}").into_boxed_str()),
            ..source(text)
        }
    }

    #[test]
    fn refused_plans_and_new_sources_drain_in_separate_windows() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let mut refused = Vec::new();
        for index in 0..40 {
            let id = accepted(
                store
                    .enqueue_memory_capture(numbered_source(index, "Use staging port 4321."), 1)
                    .unwrap(),
            );
            let row = store.capture_row_for_test("/project", &id);
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            assert!(store.prepare_memory_capture(row, "{}").unwrap().is_some());
            refused.push(id);
        }
        let later = accepted(
            store
                .enqueue_memory_capture(numbered_source(40, "The build uses cargo."), 2)
                .unwrap(),
        );

        let jobs = store.pending_memory_captures("/project", "pi", 10).unwrap();
        let (plans, sources): (Vec<_>, Vec<_>) =
            jobs.iter().partition(|job| job.prepared.is_some());
        assert_eq!(
            plans
                .iter()
                .map(|job| job.job_id.as_str())
                .collect::<Vec<_>>(),
            refused[..32],
            "the oldest 32 frozen plans fill their own window"
        );
        assert_eq!(
            sources
                .iter()
                .map(|job| job.job_id.as_str())
                .collect::<Vec<_>>(),
            [later.as_str()],
            "a source awaiting extraction is read however many plans wait ahead of it"
        );
    }

    /// The list of the sources behind a row goes on where the window ahead ended, here at its 64 KiB of text, and names what
    /// a window would hold: no source that rests, that waits behind its dispatch or that holds a frozen plan, and none of
    /// another session that was queued before the store was opened, where the reader keeps to its own. The window of named
    /// sources has the bounds of any other one and leaves out what is not ripe.
    #[test]
    fn a_list_behind_a_row_goes_on_where_the_window_ahead_ended() {
        const NOW: i64 = 1_700_000_000_000;
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
        let store = MemoryStore::open(&descriptor).unwrap();
        let long = "source text ".repeat(16 * 1024 / 12);
        assert!(4 * long.len() <= MAX_CAPTURE_SOURCE_BYTES);
        assert!(5 * long.len() > MAX_CAPTURE_SOURCE_BYTES);
        let queue = |store: &MemoryStore, session_id: &str, message_id: &str, text: &str| {
            let queued = CaptureSource {
                session_id,
                message_id,
                ..source(text)
            };
            accepted(store.enqueue_memory_capture(queued, NOW).unwrap())
        };
        for message_id in ["first", "second", "third", "fourth", "fifth"] {
            queue(&store, "session", message_id, &long);
        }
        let short = "A short fact.";
        let elsewhere = queue(&store, "other", "elsewhere", short);
        let resting = queue(&store, "session", "resting", short);
        let waiting = queue(&store, "session", "waiting", short);
        let frozen = queue(&store, "session", "frozen", short);
        queue(&store, "session", "short", short);
        let row = store.capture_row_for_test("/project", &waiting);
        assert!(
            store
                .begin_memory_capture_attempt(row, NOW + 1_000)
                .unwrap()
        );
        let row = store.capture_row_for_test("/project", &frozen);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        assert!(store.prepare_memory_capture(row, "[]").unwrap().is_some());

        drop(store);
        let store = MemoryStore::open(&descriptor).unwrap();
        // An open ends each pause, so this one is written behind it.
        let row = store.capture_row_for_test("/project", &resting);
        store.pause_memory_capture(row, NOW + 1_800_000).unwrap();
        queue(&store, "other", "since", short);

        let messages = |jobs: &[CaptureJob]| -> Vec<String> {
            jobs.iter().map(|job| job.message_id.clone()).collect()
        };
        for (session, further) in [
            (None, &["fifth", "elsewhere", "short", "since"][..]),
            (Some("session"), &["fifth", "short", "since"]),
        ] {
            let behind = |rowid: i64| {
                store
                    .ripe_memory_capture_sources_behind("/project", "pi", NOW, session, rowid)
                    .unwrap()
            };
            let named = |ripe: &[RipeSource]| {
                let rowids: Vec<i64> = ripe.iter().map(|ripe| ripe.rowid).collect();
                store
                    .pending_memory_captures_of("/project", "pi", NOW, &rowids)
                    .unwrap()
            };
            let ahead = store
                .pending_memory_captures_for("/project", "pi", NOW, session)
                .unwrap();
            assert_eq!(
                messages(&ahead),
                ["frozen", "first", "second", "third", "fourth"],
                "{session:?}"
            );
            let ripe = behind(ahead.last().unwrap().rowid);
            assert_eq!(messages(&named(&ripe)), further, "{session:?}");
            assert!(behind(ripe.last().unwrap().rowid).is_empty(), "{session:?}");
            // The first four fill the text of a window, whoever names the fifth.
            assert_eq!(messages(&named(&behind(0))), messages(&ahead[1..]));
        }
        let first_short = store.capture_row_for_test("/project", &elsewhere).rowid;
        let short_ones: Vec<i64> = (first_short..first_short + 10).rev().collect();
        for (harness, ripe) in [
            ("pi", &["elsewhere", "short", "since"][..]),
            ("opencode", &[]),
        ] {
            let named = store.pending_memory_captures_of("/project", harness, NOW, &short_ones);
            assert_eq!(messages(&named.unwrap()), ripe, "{harness}");
        }
    }

    /// The list says of each source how its dispatches have ended. A failure of the model's own is no end without an answer.
    #[test]
    fn a_list_of_ripe_sources_says_how_their_dispatches_ended() {
        const NOW: i64 = 1_700_000_000_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ends = [
            None,
            Some("provider_unavailable"),
            Some("model_failed"),
            Some("cancelled"),
        ];
        let ids: Vec<String> = (0..ends.len())
            .map(|index| {
                let source = numbered_source(index, "Keep this project fact.");
                accepted(store.enqueue_memory_capture(source, NOW).unwrap())
            })
            .collect();
        for (id, end) in ids.iter().zip(ends) {
            let row = store.capture_row_for_test("/project", id);
            if let Some(end) = end {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                store
                    .fail_memory_capture(row, end, 0, end == "model_failed", NOW)
                    .unwrap();
            }
        }
        let ripe = store.ripe_memory_capture_sources_behind("/project", "pi", NOW, None, 0);
        let ripe: Vec<_> = (ripe.unwrap().into_iter())
            .map(|ripe| {
                let row = store.capture_row_for_test("/project", &ripe.job_id);
                assert_eq!(row.rowid, ripe.rowid);
                assert_eq!(
                    store.last_extraction_got_no_answer(row).unwrap(),
                    ripe.got_no_answer
                );
                (
                    ripe.job_id,
                    ripe.attempts,
                    ripe.failures,
                    ripe.got_no_answer,
                )
            })
            .collect();
        let said = [(0, 0, false), (1, 0, true), (1, 1, false), (1, 0, false)];
        let expected: Vec<_> = (ids.into_iter().zip(said))
            .map(|(id, (attempts, failures, got_none))| (id, attempts, failures, got_none))
            .collect();
        assert_eq!(ripe, expected);
    }

    /// Each window holds 1 MiB of retained bytes of its own, and the 64 KiB
    /// source-text bound applies to the extraction window alone. A window ends at
    /// the first row that overruns a bound: a short row behind that one would fit and
    /// is left for a later call, so a window hands out no row ahead of one of its own
    /// that arrived before it.
    #[test]
    fn each_drain_window_spends_its_own_byte_budget() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        // Three plans of 470 KiB, each with 40 KiB of text: two fill the plan
        // window's 1 MiB to within less than one source's text, and the
        // third waits. A budget the two windows shared would admit no source.
        let plan = format!("\"{}\"", "p".repeat(470 * 1024));
        // Two plan jobs hold 80 KiB of text, past the 64 KiB the extraction
        // window admits.
        let plan_text = "plan text ".repeat(4 * 1024);
        let source_text = "source text ".repeat(16 * 1024 / 12);
        let retained = 2 * (plan.len() + plan_text.len());
        assert!(retained <= MAX_CAPTURE_BATCH_RETAINED_BYTES);
        assert!(MAX_CAPTURE_BATCH_RETAINED_BYTES - retained < source_text.len());
        let mut plans = Vec::new();
        for index in 0..3 {
            let id = accepted(
                store
                    .enqueue_memory_capture(numbered_source(index, &plan_text), 1)
                    .unwrap(),
            );
            let row = store.capture_row_for_test("/project", &id);
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            assert!(store.prepare_memory_capture(row, &plan).unwrap().is_some());
            plans.push(id);
        }
        let mut sources = Vec::new();
        for index in 3..9 {
            sources.push(accepted(
                store
                    .enqueue_memory_capture(numbered_source(index, &source_text), 2)
                    .unwrap(),
            ));
        }
        // Behind the third plan and the fifth source, which overrun, a plan and a source
        // short enough for what the rows ahead of those leave of each bound.
        let short = "A short fact.";
        assert!(retained + short.len() + "[]".len() <= MAX_CAPTURE_BATCH_RETAINED_BYTES);
        assert!(4 * source_text.len() + short.len() <= MAX_CAPTURE_SOURCE_BYTES);
        assert!(5 * source_text.len() > MAX_CAPTURE_SOURCE_BYTES);
        for (index, prepared) in [(9, true), (10, false)] {
            let id = accepted(
                store
                    .enqueue_memory_capture(numbered_source(index, short), 3)
                    .unwrap(),
            );
            if prepared {
                let row = store.capture_row_for_test("/project", &id);
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                assert!(store.prepare_memory_capture(row, "[]").unwrap().is_some());
            }
        }
        let jobs = store.pending_memory_captures("/project", "pi", 10).unwrap();
        let ids = |prepared: bool| -> Vec<&str> {
            jobs.iter()
                .filter(|job| job.prepared.is_some() == prepared)
                .map(|job| job.job_id.as_str())
                .collect()
        };
        assert_eq!(
            ids(true),
            plans[..2],
            "the plan window stops at its retained-byte bound, ahead of a short plan that would fit"
        );
        assert!(
            jobs.iter()
                .filter(|job| job.prepared.is_some())
                .map(|job| job.text.len())
                .sum::<usize>()
                > MAX_CAPTURE_SOURCE_BYTES,
            "the source-text bound applies to the extraction window alone"
        );
        assert_eq!(
            ids(false),
            sources[..4],
            "the extraction window holds 64 KiB of source text whatever the plan window retained, \
             and stops ahead of a short source that would fit"
        );
    }

    /// A refusal or a conflict names the plan the commit read and the
    /// dispatch count read beside it. A job that has since frozen another
    /// plan, or the same bytes again, keeps its dispatch count, its plan,
    /// and its text.
    #[test]
    fn an_answer_about_an_earlier_freeze_leaves_the_job_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Use staging port 4321."), 1)
                .unwrap(),
        );
        let job = store.capture_row_for_test("/project", &id);
        let freeze = |plan: &str| -> u32 {
            assert!(store.begin_memory_capture_attempt(job, 0).unwrap());
            assert!(store.prepare_memory_capture(job, plan).unwrap().is_some());
            let (frozen, attempts) = store
                .frozen_memory_capture(job)
                .unwrap()
                .expect("the job holds a plan");
            assert_eq!(frozen, plan);
            attempts
        };
        let row = || -> (u32, Option<String>, String, Option<String>, i64) {
            store
                .with_conn_for_test(|conn| {
                    conn.query_row(
                        "SELECT attempts,prepared_json,text,last_error,retry_at_ms FROM memory_capture_jobs WHERE job_id=?1",
                        [&id],
                        |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                            ))
                        },
                    )
                })
                .unwrap()
        };
        let first = freeze("[1]");
        assert_eq!(first, 1);
        assert_eq!(
            store
                .retry_memory_capture_reconciliation(job, ("[1]", first), 0, 10)
                .unwrap(),
            CaptureRefusal::Retried
        );
        assert_eq!(
            store.frozen_memory_capture(job).unwrap(),
            None,
            "a released job holds no plan"
        );
        // The job is dispatched again and freezes the same bytes on the
        // dispatch before the cap.
        for _ in 2..MAX_CAPTURE_ATTEMPTS - 1 {
            let attempts = freeze("[1]");
            let conflict = store.retry_memory_capture_reconciliation(job, ("[1]", attempts), 0, 10);
            assert_eq!(conflict.unwrap(), CaptureRefusal::Retried);
        }
        let second = freeze("[1]");
        assert_eq!(second, MAX_CAPTURE_ATTEMPTS - 1);
        let before = row();
        for (plan, attempts, why) in [
            ("[1]", first, "the first freeze of the same bytes"),
            ("[2]", second, "another plan"),
        ] {
            assert_eq!(
                store
                    .refuse_memory_capture_commit(
                        job,
                        (plan, attempts),
                        "kernel_write_refused",
                        99,
                        20
                    )
                    .unwrap(),
                CaptureRefusal::Stale,
                "a late refusal of {why}"
            );
            assert_eq!(row(), before, "{why}");
            assert_eq!(
                store
                    .retry_memory_capture_reconciliation(job, (plan, attempts), 99, 20)
                    .unwrap(),
                CaptureRefusal::Stale,
                "a late conflict of {why}"
            );
            assert_eq!(row(), before, "{why}");
            assert_eq!(
                store
                    .retain_memory_capture_plan(job, (plan, attempts), "kernel_write_failed", 99)
                    .unwrap(),
                CaptureRefusal::Stale,
                "a late write failure of {why}"
            );
            assert_eq!(row(), before, "{why}");
        }
        assert_eq!(
            store
                .retain_memory_capture_plan(job, ("[1]", second), "kernel_write_failed", 77)
                .unwrap(),
            CaptureRefusal::Retried
        );
        let kept = row();
        assert_eq!(
            kept,
            (
                before.0,
                before.1.clone(),
                before.2.clone(),
                Some("kernel_write_failed".into()),
                77
            ),
            "a write failure of the freeze the job holds keeps the plan and sets its wait"
        );
        assert_eq!(
            store
                .refuse_memory_capture_commit(job, ("[1]", second), "kernel_write_refused", 99, 30)
                .unwrap(),
            CaptureRefusal::Abandoned,
            "a refusal of the freeze the job holds reaches the cap"
        );
        let after = row();
        assert_eq!(
            (after.0, after.1, after.2, after.3),
            (
                MAX_CAPTURE_ATTEMPTS,
                None,
                String::new(),
                Some("kernel_write_refused".into())
            )
        );
    }

    /// Eight dispatches end with no recorded failure, two of them with no word of
    /// their end, and the ninth records one: the source keeps its text. Each
    /// further failure is recorded behind an open of the store. Two more dispatches
    /// that record none leave the count at eight, and the ninth recorded failure
    /// abandons the source. The rule holds for each harness's queue.
    #[test]
    fn the_ninth_recorded_failure_abandons_a_source_and_other_dispatches_spend_none() {
        for harness in CAPTURE_HARNESSES {
            the_ninth_recorded_failure_abandons_a_source_of(harness);
        }
    }

    fn the_ninth_recorded_failure_abandons_a_source_of(harness: &'static str) {
        let dir = tempfile::tempdir().unwrap();
        let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
        let mut store = MemoryStore::open(&descriptor).unwrap();
        let typed = CaptureSource {
            harness,
            ..source("Keep this project fact.")
        };
        let id = accepted(store.enqueue_memory_capture(typed, 0).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        for end in [
            Some("provider_unavailable"),
            Some("cancelled"),
            Some("provider_unavailable"),
            None,
            Some("provider_unavailable"),
            Some("cancelled"),
            None,
            Some("provider_unavailable"),
        ] {
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            if let Some(code) = end {
                store.fail_memory_capture(row, code, 0, false, 50).unwrap();
            }
        }
        for failure in 1..=9 {
            if failure == 9 {
                for (dispatches, code) in [(17, "provider_unavailable"), (18, "cancelled")] {
                    assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                    store.fail_memory_capture(row, code, 0, false, 50).unwrap();
                    let queued = store
                        .pending_memory_captures("/project", harness, 100)
                        .unwrap();
                    assert_eq!(
                        (queued[0].attempts, queued[0].failures),
                        (dispatches, 8),
                        "{harness}"
                    );
                }
            }
            assert!(
                store.begin_memory_capture_attempt(row, 0).unwrap(),
                "the {harness} source still waits ahead of recorded failure {failure}"
            );
            store
                .fail_memory_capture(row, "model_failed", 0, true, 50)
                .unwrap();
            assert_eq!(
                store
                    .pending_memory_captures("/project", harness, 100)
                    .unwrap()
                    .is_empty(),
                [3, 6, 9].contains(&failure),
                "the third and the sixth failure pause the {harness} source, at failure {failure}"
            );
            drop(store);
            store = MemoryStore::open(&descriptor).unwrap();
            let queued: Vec<_> = store
                .pending_memory_captures("/project", harness, 100)
                .unwrap()
                .into_iter()
                .map(|job| (job.text, job.attempts, job.failures))
                .collect();
            if failure < 9 {
                let text = "Keep this project fact.".to_owned();
                assert_eq!(queued, [(text, 8 + failure, failure)], "{harness}");
            } else {
                assert_eq!(queued, [], "{harness}");
            }
        }
        let status = store.memory_capture_status("/project").unwrap();
        assert_eq!((status.pending, status.failed), (0, 1), "{harness}");
    }

    /// A model failure reported behind the freeze of a source's plan changes
    /// nothing of the source. Counted there, it would pass the third with no
    /// pause, and the conflict that releases the plan would keep the charge.
    #[test]
    fn a_model_failure_behind_a_frozen_plan_is_not_counted() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 0)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        let fail = |code, model_failure| {
            store
                .fail_memory_capture(row, code, 0, model_failure, 50)
                .unwrap();
        };
        let state = || -> (u32, i64, Option<String>) {
            store
                .inner
                .with_conn(|conn| {
                    conn.query_row(
                        "SELECT failures,paused_until_ms,last_error FROM memory_capture_jobs",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    )
                })
                .unwrap()
        };
        for _ in 0..2 {
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            fail("model_failed", true);
        }
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        assert!(store.prepare_memory_capture(row, "[]").unwrap().is_some());
        fail("output_limit", true);
        assert_eq!(state(), (2, 0, None), "the freeze cleared the error word");
        fail("kernel_write_failed", false);
        assert_eq!(state(), (2, 0, Some("kernel_write_failed".to_owned())));

        let released = store.retry_memory_capture_reconciliation(row, ("[]", 3), 0, 60);
        assert_eq!(released.unwrap(), CaptureRefusal::Retried);
        fail("model_failed", true);
        let paused_until = 50 + CAPTURE_FAILURE_PAUSE_MS;
        assert_eq!(state(), (3, paused_until, Some("model_failed".to_owned())));
    }

    /// The bound of a frozen plan counts the plans the store took for a source and their refused publications alone,
    /// while the store stays open. Ten
    /// dispatches that nobody reports, or that end with no answer of a model, and one that is taken back ahead of each
    /// answered one bring a source no nearer to it, and no further from it: the ninth plan that meets a conflict abandons
    /// the source, or the eighth refusal of its one plan, as
    /// with none ahead. A plan that is offered again while one is frozen counts for nothing, as do a write failure that
    /// keeps the plan and a late answer about the freeze before it.
    #[test]
    fn dispatches_with_no_answer_bring_no_source_nearer_the_bound_of_its_plan() {
        for (end, conflicts, last) in [
            (None, true, 9),
            (None, false, 8),
            (Some("provider_unavailable"), true, 9),
            (Some("cancelled"), false, 8),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let typed = source("The build uses cargo.");
            let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            for _ in 0..10 {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                if let Some(code) = end {
                    store.fail_memory_capture(row, code, 0, false, 50).unwrap();
                }
            }
            for nth in 1..=last {
                if conflicts || nth == 1 {
                    assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                    store.withdraw_memory_capture_attempt(row).unwrap();
                    assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                }
                for _ in 0..2 {
                    assert!(store.prepare_memory_capture(row, "[]").unwrap().is_some());
                }
                let freeze = ("[]", 10 + nth);
                let kept = store.retain_memory_capture_plan(row, freeze, "kernel_write_failed", 0);
                assert_eq!(kept.unwrap(), CaptureRefusal::Retried);
                let earlier = ("[]", 9 + nth);
                let late = [
                    store.refuse_memory_capture_commit(row, earlier, "kernel_write_refused", 0, 60),
                    store.retry_memory_capture_reconciliation(row, earlier, 0, 60),
                ];
                assert_eq!(late.map(Result::unwrap), [CaptureRefusal::Stale; 2]);
                let outcome = if conflicts {
                    store.retry_memory_capture_reconciliation(row, freeze, 0, 60)
                } else {
                    store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60)
                };
                let expected = if nth == last {
                    CaptureRefusal::Abandoned
                } else {
                    CaptureRefusal::Retried
                };
                assert_eq!(
                    outcome.unwrap(),
                    expected,
                    "number {nth} behind {end:?}, conflicts: {conflicts}"
                );
            }
            assert!(store.plan_counts().is_empty(), "{end:?}");
        }
    }

    /// Answers the next dispatch of the source of `row`, its `dispatch`th, with a plan that meets a conflict.
    fn conflict(store: &MemoryStore, row: CaptureRow<'_>, dispatch: u32) -> CaptureRefusal {
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        store
            .retry_memory_capture_reconciliation(row, ("[]", dispatch), 0, 60)
            .unwrap()
    }

    /// Plans and refused publications count together towards the bound of a conflict. One plan that is refused seven
    /// times stands at a plan count of eight, so the conflict it then meets is retried, and that of the next plan
    /// abandons the source.
    #[test]
    fn refusals_of_a_plan_count_towards_the_bound_of_a_later_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let typed = source("The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        for dispatches in 1..=7 {
            let freeze = ("[]", dispatches);
            let refused =
                store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60);
            assert_eq!(refused.unwrap(), CaptureRefusal::Retried);
        }
        let first = store.retry_memory_capture_reconciliation(row, ("[]", 8), 0, 60);
        assert_eq!(first.unwrap(), CaptureRefusal::Retried);
        assert_eq!(conflict(&store, row, 9), CaptureRefusal::Abandoned);
    }

    /// A source whose every plan meets a conflict is ended also where each life of the store takes one plan of it alone:
    /// the conflict of the ninth life abandons it, as the ninth conflict of one life does. Its text is released, it is
    /// given up once, and the same conflict met again, later, changes nothing. This rejects a count of the plans that begins
    /// again with each life, and one that a refused publication alone takes from the source's dispatches.
    #[test]
    fn a_source_that_meets_one_conflict_in_each_life_is_abandoned_in_the_ninth() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let typed = source("The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        for life in 1..=9 {
            store.restart_memory_capture_for_test();
            let expected = if life == 9 {
                CaptureRefusal::Abandoned
            } else {
                CaptureRefusal::Retried
            };
            assert_eq!(conflict(&store, row, life), expected, "life {life}");
        }
        let state = || -> (Option<i64>, String, String) {
            store
                .with_conn_for_test(|conn| {
                    let sql = "SELECT abandoned_at_ms,text,last_error FROM memory_capture_jobs";
                    conn.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                })
                .unwrap()
        };
        let abandoned = (
            Some(60),
            String::new(),
            "reconciliation_conflict".to_owned(),
        );
        assert_eq!(state(), abandoned);
        let again = store.retry_memory_capture_reconciliation(row, ("[]", 9), 0, 70);
        assert_eq!(again.unwrap(), CaptureRefusal::Stale);
        assert_eq!(state(), abandoned);
        let given_up = store.kept_given_up_captures(70).unwrap();
        assert_eq!(given_up.sources, 1);
    }

    /// A source that a store opened again dispatches once, and whose plan commits, is completed with that one dispatch,
    /// also where a conflict and eight calls that nobody reported lie ahead of the opening. This rejects a count that
    /// abandons a source at an opening or at a stored plan, ahead of its next conflict.
    #[test]
    fn a_plan_that_commits_behind_an_opening_completes_its_source_with_one_dispatch() {
        for earlier in [0, 9] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let typed = source("The build uses cargo.");
            let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            if earlier > 0 {
                assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
            }
            for _ in 1..earlier {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            }
            drop(store);
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let at_open = store.plan_counts().get(&row.rowid).copied();
            assert_eq!(at_open, (earlier > 0).then_some(earlier));
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            store.prepare_memory_capture(row, "[]").unwrap();
            assert!(store.complete_memory_capture(row, 7).unwrap(), "{earlier}");
            let state: (u32, Option<i64>) = store
                .with_conn_for_test(|conn| {
                    let sql = "SELECT attempts,commit_seq FROM memory_capture_jobs";
                    conn.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
                })
                .unwrap();
            assert_eq!(state, (earlier + 1, Some(7)));
            assert!(store.plan_counts().is_empty(), "{earlier}");
        }
    }

    /// An opening counts the dispatches of each source whose last recorded error is the conflict, and of no other. Behind
    /// eight calls that nobody reported, or a conflict and seven failures of the model, the next conflict is retried, as
    /// with no opening: a typed statement is not lost to them. Behind seven unreported calls and a conflict, the next
    /// conflict abandons the source. Behind one conflict and the opening, eight unreported calls count for nothing, and
    /// the next conflict is retried at a count of two. This rejects a count for every waiting source, one for each source
    /// with some error, one for the first source alone, and one that a conflict takes from the dispatches of its own life.
    #[test]
    fn an_opening_counts_the_dispatches_of_a_source_whose_last_error_is_a_conflict_alone() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ids = [1, 2, 3, 4].map(|index| {
            let typed = numbered_source(index, "The build uses cargo.");
            accepted(store.enqueue_memory_capture(typed, 1).unwrap())
        });
        let [unreported, failed, conflicted, conflicted_once] =
            [0, 1, 2, 3].map(|nth: usize| store.capture_row_for_test("/project", &ids[nth]));
        let dispatch = |store: &MemoryStore, row, times: u32| {
            for _ in 0..times {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            }
        };
        dispatch(&store, unreported, 8);
        assert_eq!(conflict(&store, failed, 1), CaptureRefusal::Retried);
        for _ in 0..7 {
            dispatch(&store, failed, 1);
            let ended = store.fail_memory_capture(failed, "model_failed", 0, true, 50);
            assert!(!ended.unwrap());
        }
        dispatch(&store, conflicted, 7);
        assert_eq!(conflict(&store, conflicted, 8), CaptureRefusal::Retried);
        let met = conflict(&store, conflicted_once, 1);
        assert_eq!(met, CaptureRefusal::Retried);
        drop(store);

        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let at_open = HashMap::from([(conflicted.rowid, 8), (conflicted_once.rowid, 1)]);
        assert_eq!(*store.plan_counts(), at_open);
        dispatch(&store, conflicted_once, 8);
        for (row, last, expected) in [
            (unreported, 9, CaptureRefusal::Retried),
            (failed, 9, CaptureRefusal::Retried),
            (conflicted, 9, CaptureRefusal::Abandoned),
            (conflicted_once, 10, CaptureRefusal::Retried),
        ] {
            assert_eq!(conflict(&store, row, last), expected, "{}", row.rowid);
        }
        let counted = [(unreported, 1), (failed, 1), (conflicted_once, 2)];
        let counted = HashMap::from(counted.map(|(row, plans)| (row.rowid, plans)));
        assert_eq!(*store.plan_counts(), counted);
    }

    /// What a dispatch behind a conflict writes decides the count at an opening. The word of one that ends as `cancelled` or
    /// `provider_unavailable` replaces the conflict, so its source opens with no count and its next conflict is retried.
    /// One that nobody reports writes none, so its source opens at all eight dispatches and its next conflict abandons it.
    /// A source that conflicts have abandoned holds the same error and opens with no count. This rejects a count for each
    /// source that ever met a conflict, one that leaves out the calls behind it, and one that takes in what waits no more.
    #[test]
    fn what_a_dispatch_records_behind_a_conflict_decides_the_count_at_an_opening() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let queued = |index: usize| {
            let typed = numbered_source(index, "The build uses cargo.");
            accepted(store.enqueue_memory_capture(typed, 1).unwrap())
        };
        let ended = [
            (Some("cancelled"), None, CaptureRefusal::Retried),
            (Some("provider_unavailable"), None, CaptureRefusal::Retried),
            (None, Some(8), CaptureRefusal::Abandoned),
        ];
        let ids = [1, 2, 3].map(queued);
        let rows = (ids.each_ref()).map(|id| store.capture_row_for_test("/project", id));
        for (row, (end, ..)) in rows.into_iter().zip(ended) {
            assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
            for _ in 0..7 {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            }
            if let Some(code) = end {
                store.fail_memory_capture(row, code, 0, false, 50).unwrap();
            }
        }
        let abandoned = queued(4);
        let abandoned = store.capture_row_for_test("/project", &abandoned);
        for dispatch in 1..=9 {
            conflict(&store, abandoned, dispatch);
        }
        drop(store);

        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let error_of = |row: CaptureRow<'_>| -> String {
            store
                .with_conn_for_test(|conn| {
                    let sql = "SELECT last_error FROM memory_capture_jobs WHERE rowid=?1";
                    conn.query_row(sql, [row.rowid], |row| row.get(0))
                })
                .unwrap()
        };
        assert_eq!(error_of(abandoned), "reconciliation_conflict");
        assert_eq!(store.plan_counts().get(&abandoned.rowid), None);
        for (row, (end, count, next)) in rows.into_iter().zip(ended) {
            assert_eq!(error_of(row), end.unwrap_or("reconciliation_conflict"));
            assert_eq!(
                store.plan_counts().get(&row.rowid).copied(),
                count,
                "{end:?}"
            );
            assert_eq!(conflict(&store, row, 9), next, "{end:?}");
        }
    }

    /// The count that an opening takes from the dispatches of a source behind a conflict holds towards the bound of a
    /// refused plan too: behind six unreported dispatches and a conflict, the first refusal of the next plan abandons the
    /// source. With no opening it is retried. This rejects a count that the opening gives to conflicts alone.
    #[test]
    fn a_refusal_behind_an_opening_counts_the_dispatches_ahead_of_a_conflict() {
        for (is_opened_again, expected) in [
            (true, CaptureRefusal::Abandoned),
            (false, CaptureRefusal::Retried),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let mut store = MemoryStore::open_for_test(dir.path(), "capture");
            let typed = source("The build uses cargo.");
            let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            for _ in 0..6 {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            }
            assert_eq!(conflict(&store, row, 7), CaptureRefusal::Retried);
            if is_opened_again {
                drop(store);
                store = MemoryStore::open_for_test(dir.path(), "capture");
            }
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            store.prepare_memory_capture(row, "[]").unwrap();
            let refused =
                store.refuse_memory_capture_commit(row, ("[]", 8), "kernel_write_refused", 0, 60);
            assert_eq!(
                refused.unwrap(),
                expected,
                "opened again: {is_opened_again}"
            );
        }
    }

    /// The row itself says whether an opening counts its dispatches. A source whose last call was cancelled, which a
    /// damaged index still lists behind a conflict, and one that holds a plan beside the word of a conflict open with
    /// no count, as do a finished and an abandoned one that the index still lists as waiting. Once the index is rebuilt,
    /// the next conflict of the first two is retried and their texts stay. This rejects a count that takes the index's
    /// word, or the error's alone.
    #[test]
    fn an_opening_counts_no_row_that_a_damaged_index_or_a_frozen_plan_puts_behind_a_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ids = [1, 2, 3, 4, 5].map(|index| {
            let typed = numbered_source(index, "The build uses cargo.");
            accepted(store.enqueue_memory_capture(typed, 1).unwrap())
        });
        let rows = (ids.each_ref()).map(|id| store.capture_row_for_test("/project", id));
        for row in rows {
            assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
            for _ in 0..8 {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            }
        }
        let [cancelled, frozen, whole, finished, abandoned] = rows;
        store.prepare_memory_capture(frozen, "[]").unwrap();
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE memory_capture_jobs SET last_error='reconciliation_conflict' WHERE rowid={}",
                frozen.rowid
            ))
            .unwrap();
        drop(store);
        change_behind_an_index(
            dir.path(),
            "idx_memory_capture_project",
            &format!(
                "UPDATE memory_capture_jobs SET last_error='cancelled' WHERE rowid={};
                 UPDATE memory_capture_jobs SET commit_seq=7,text='' WHERE rowid={};
                 UPDATE memory_capture_jobs SET abandoned_at_ms=60,text='' WHERE rowid={}",
                cancelled.rowid, finished.rowid, abandoned.rowid
            ),
        );

        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(*store.plan_counts(), HashMap::from([(whole.rowid, 9)]));
        store
            .execute_tag_sql_for_test("REINDEX idx_memory_capture_project")
            .unwrap();
        assert_eq!(conflict(&store, cancelled, 10), CaptureRefusal::Retried);
        let met = store.retry_memory_capture_reconciliation(frozen, ("[]", 9), 0, 60);
        assert_eq!(met.unwrap(), CaptureRefusal::Retried);
        let waiting = store.pending_memory_captures("/project", "pi", 60).unwrap();
        let texts: Vec<_> = waiting.iter().map(|job| job.text.as_str()).collect();
        assert_eq!(texts, ["The build uses cargo."; 3]);
    }

    /// The word of a conflict is no failure that a caller reports: each write that takes a code refuses it and changes no
    /// row. Else an opening would count the dispatches of a source that met no conflict.
    #[test]
    fn no_caller_records_a_conflict_as_a_failure() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let typed = source("The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        let (freeze, code) = (("[]", 1), "reconciliation_conflict");
        assert!(store.fail_memory_capture(row, code, 9, false, 60).is_err());
        let kept = store.retain_memory_capture_plan(row, freeze, code, 9);
        assert!(kept.is_err());
        let refused = store.refuse_memory_capture_commit(row, freeze, code, 9, 60);
        assert!(refused.is_err());
        let state: (u32, i64, Option<String>) = store
            .with_conn_for_test(|conn| {
                let sql = "SELECT attempts,retry_at_ms,last_error FROM memory_capture_jobs";
                conn.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            })
            .unwrap();
        assert_eq!(state, (1, 0, None));
    }

    /// A dispatch count that damage left at the top of its range opens as a count like another: a stored plan and a refusal
    /// add no more to it, and the conflict or the refusal then abandons the source and releases its text and its plan.
    #[test]
    fn a_plan_count_at_the_top_of_its_range_grows_no_more() {
        for (attempts, is_dispatched) in [(u32::MAX - 1, true), (u32::MAX, false)] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let typed = source("The build uses cargo.");
            let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
            store
                .execute_tag_sql_for_test(&format!(
                    "UPDATE memory_capture_jobs SET attempts={attempts}"
                ))
                .unwrap();
            drop(store);
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            if is_dispatched {
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            }
            store.prepare_memory_capture(row, "[]").unwrap();
            let freeze = ("[]", u32::MAX);
            let ended = if is_dispatched {
                store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60)
            } else {
                store.retry_memory_capture_reconciliation(row, freeze, 0, 60)
            };
            assert_eq!(ended.unwrap(), CaptureRefusal::Abandoned, "{attempts}");
            let kept: (String, Option<String>) = store
                .with_conn_for_test(|conn| {
                    let sql = "SELECT text,prepared_json FROM memory_capture_jobs";
                    conn.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
                })
                .unwrap();
            assert_eq!(kept, (String::new(), None), "{attempts}");
        }
    }

    /// A source behind a conflict whose dispatches cannot be read costs the store no opening and no other source its
    /// count: one whose `attempts` is no number, and one that holds no pause and whose text ends early in the file,
    /// ahead of its `attempts`. This rejects one read of all the rows, which ends at the first damaged one, and a read
    /// inside the resume's write.
    #[test]
    fn a_damaged_row_behind_a_conflict_opens_with_no_count() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let long = "fact ".repeat(8_000);
        let [no_number, cut, whole] = [(1, "One fact."), (2, &long), (3, "Another fact.")].map(
            |(index, text): (usize, &str)| {
                let typed = numbered_source(index, text);
                let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
                let row = store.capture_row_for_test("/project", &id);
                for dispatch in 1..=2 {
                    assert_eq!(conflict(&store, row, dispatch), CaptureRefusal::Retried);
                }
                row.rowid
            },
        );
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE memory_capture_jobs SET attempts='damaged' WHERE rowid={no_number}"
            ))
            .unwrap();
        drop(store);
        let path = dir.path().join("memory.sqlite");
        let mut file = std::fs::read(&path).unwrap();
        let page_bytes = usize::from(u16::from_be_bytes([file[16], file[17]]));
        // An overflow page begins with the number of the next one, 0 on the last.
        let page = file
            .chunks_exact_mut(page_bytes)
            .find(|page| {
                page[..4] != [0; 4] && page[4..].iter().all(|byte| b"fact ".contains(byte))
            })
            .expect("the long text overflows its page");
        page[..4].fill(0);
        std::fs::write(&path, &file).unwrap();

        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(*store.plan_counts(), HashMap::from([(whole, 2)]));
        let kind_of = |rowid: i64| {
            store.with_conn_for_test(|conn| {
                let sql =
                    "SELECT typeof(attempts),attempts FROM memory_capture_jobs WHERE rowid=?1";
                conn.query_row(sql, [rowid], |row| row.get::<_, String>(0))
            })
        };
        assert_eq!(kind_of(no_number).unwrap(), "text");
        let cut = kind_of(cut);
        assert!(matches!(cut, Err(StoreError::Damaged { .. })), "{cut:?}");
    }

    /// A store that is opened again while a plan of a source is frozen counts its plans from zero: eight more that meet a
    /// conflict are retried, and so is the conflict of the frozen plan, whatever its dispatch count. A plan that
    /// is held across the opening and then refused counts on from its source's dispatches, here the one that it
    /// answered: seven refusals are retried and the eighth abandons the source, as with no opening between them. Else a
    /// plan that every life of the daemon refuses fewer than nine times would never end. A late refusal, which
    /// changes no row, sets no count.
    #[test]
    fn a_store_opened_again_begins_the_plan_count_again() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let typed = source("The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        for dispatch in 1..=8 {
            assert_eq!(conflict(&store, row, dispatch), CaptureRefusal::Retried);
        }
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let held = store.retry_memory_capture_reconciliation(row, ("[]", 9), 0, 60);
        assert_eq!(held.unwrap(), CaptureRefusal::Retried);
        for dispatch in 10..=17 {
            assert_eq!(
                conflict(&store, row, dispatch),
                CaptureRefusal::Retried,
                "dispatch {dispatch}"
            );
        }
        assert_eq!(conflict(&store, row, 18), CaptureRefusal::Abandoned);

        let typed = numbered_source(2, "The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let refused = |dispatches: u32| {
            let freeze = ("[]", dispatches);
            store
                .refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60)
                .unwrap()
        };
        assert_eq!(refused(2), CaptureRefusal::Stale);
        assert!(store.plan_counts().is_empty());
        for dispatches in 1..=7 {
            assert_eq!(refused(dispatches), CaptureRefusal::Retried);
        }
        assert_eq!(refused(8), CaptureRefusal::Abandoned);
    }

    /// A frozen plan that every publication refuses is ended also where the daemon starts again ahead of the ninth
    /// refusal of each of its lives. No expiry takes a source that holds a plan, so nothing else ends it. The source
    /// is abandoned at its eighth refusal, which is the first behind the third reopening, as with no start between them,
    /// and its text, its plan and its place among the pending ones are released.
    #[test]
    fn a_plan_that_each_life_of_the_daemon_refuses_is_abandoned_at_its_eighth_refusal() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = refused(&store, 1, 3);
        let row = store.capture_row_for_test("/project", &id);
        drop(store);
        let mut refusals = 3;
        for life in [2, 2, 1] {
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let status = store.memory_capture_status("/project").unwrap();
            assert_eq!((status.pending, status.prepared), (1, 1), "the plan waits");
            for _ in 0..life {
                refusals += 1;
                let freeze = ("[]", refusals);
                let refusal =
                    store.refuse_memory_capture_commit(row, freeze, "invalid_preparation", 0, 60);
                let expected = if refusals == 8 {
                    CaptureRefusal::Abandoned
                } else {
                    CaptureRefusal::Retried
                };
                assert_eq!(refusal.unwrap(), expected, "refusal {refusals}");
            }
        }
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let status = store.memory_capture_status("/project").unwrap();
        assert_eq!((status.pending, status.prepared, status.failed), (0, 0, 1));
        let (text, plan): (String, Option<String>) = store
            .with_conn_for_test(|conn| {
                let sql = "SELECT text,prepared_json FROM memory_capture_jobs";
                conn.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
            })
            .unwrap();
        assert_eq!((text.as_str(), plan), ("", None));
    }

    /// A source whose first `ahead` dispatches stored no plan, each cancelled or, with `model_failure`, ended by a
    /// recorded failure of the model, and whose next dispatch is answered with a plan that is frozen.
    fn frozen_behind(store: &MemoryStore, index: usize, ahead: u32, model_failure: bool) -> String {
        let typed = numbered_source(index, "The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        let code = if model_failure {
            "model_failed"
        } else {
            "cancelled"
        };
        for _ in 0..ahead {
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            let failed = store.fail_memory_capture(row, code, 0, model_failure, 50);
            assert!(!failed.unwrap());
        }
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        id
    }

    /// The first refusal of a plan that is frozen across an opening of the store sets the plan count to the source's
    /// dispatch count, that refusal included, so each earlier dispatch counts, also one that stored no plan. Behind
    /// three cancelled dispatches and the frozen fourth, the fifth refusal abandons the source; behind six, the second;
    /// behind eight, cancelled or failed by the model, the first. With no opening, each of these refusals is retried.
    #[test]
    fn the_first_refusal_behind_an_opening_counts_every_dispatch_of_its_source() {
        for (ahead, model_failure, last) in
            [(3, false, 5), (6, false, 2), (8, false, 1), (8, true, 1)]
        {
            for is_opened_again in [true, false] {
                let dir = tempfile::tempdir().unwrap();
                let mut store = MemoryStore::open_for_test(dir.path(), "capture");
                let id = frozen_behind(&store, 1, ahead, model_failure);
                let row = store.capture_row_for_test("/project", &id);
                if is_opened_again {
                    drop(store);
                    store = MemoryStore::open_for_test(dir.path(), "capture");
                }
                for refusal in 1..=last {
                    let freeze = ("[]", ahead + refusal);
                    let refused = store.refuse_memory_capture_commit(
                        row,
                        freeze,
                        "kernel_write_refused",
                        0,
                        60,
                    );
                    let expected = if is_opened_again && refusal == last {
                        CaptureRefusal::Abandoned
                    } else {
                        CaptureRefusal::Retried
                    };
                    assert_eq!(
                        refused.unwrap(),
                        expected,
                        "refusal {refusal} behind {ahead} dispatches, opened again: {is_opened_again}"
                    );
                }
            }
        }
    }

    /// Behind an opening a refusal sets the count of a plan that is frozen across it, and a conflict sets none. Six
    /// cancelled dispatches and a seventh that is frozen: the refusal behind the opening is retried at a count of
    /// eight, the conflict behind it is retried, and the conflict of the next plan, at a count of nine, abandons the
    /// source. Ten cancelled dispatches and one plan: a refusal behind the opening that does not commit sets no count,
    /// so the plan's conflict is retried, and the next plan of the source stands at a count of one.
    #[test]
    fn a_conflict_behind_an_opening_counts_no_dispatch_of_its_source() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let refused_first = frozen_behind(&store, 1, 6, false);
        let met_first = frozen_behind(&store, 2, 10, false);
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");

        let row = store.capture_row_for_test("/project", &refused_first);
        let refused =
            store.refuse_memory_capture_commit(row, ("[]", 7), "kernel_write_refused", 0, 60);
        assert_eq!(refused.unwrap(), CaptureRefusal::Retried);
        let met = store.retry_memory_capture_reconciliation(row, ("[]", 8), 0, 60);
        assert_eq!(met.unwrap(), CaptureRefusal::Retried);
        assert_eq!(conflict(&store, row, 9), CaptureRefusal::Abandoned);

        let row = store.capture_row_for_test("/project", &met_first);
        store.execute_tag_sql_for_test(NO_COMMIT).unwrap();
        let refused =
            store.refuse_memory_capture_commit(row, ("[]", 11), "kernel_write_refused", 0, 60);
        assert!(refused.is_err());
        assert!(store.plan_counts().is_empty());
        store
            .execute_tag_sql_for_test("DROP TRIGGER no_commit")
            .unwrap();
        let met = store.retry_memory_capture_reconciliation(row, ("[]", 11), 0, 60);
        assert_eq!(met.unwrap(), CaptureRefusal::Retried);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        assert_eq!(*store.plan_counts(), HashMap::from([(row.rowid, 1)]));
    }

    /// A source with a frozen plan that was refused `refusals` times, so that its plan count is one more.
    fn refused(store: &MemoryStore, index: usize, refusals: u32) -> String {
        let typed = numbered_source(index, "The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        for dispatches in 1..=refusals {
            let freeze = ("[]", dispatches);
            let refusal =
                store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60);
            assert_eq!(refusal.unwrap(), CaptureRefusal::Retried);
        }
        id
    }

    /// A plan that another one was stored ahead of, behind the first look at the row, counts for nothing. The trigger
    /// stores that other one inside the write.
    #[test]
    fn a_plan_that_lost_to_another_counts_for_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let typed = source("The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store
            .execute_tag_sql_for_test(
                "CREATE TRIGGER ahead BEFORE UPDATE ON memory_capture_jobs WHEN NEW.prepared_json='[1]' BEGIN
                    UPDATE memory_capture_jobs SET prepared_json='[2]' WHERE rowid=OLD.rowid;
                    SELECT RAISE(IGNORE);
                END",
            )
            .unwrap();
        let stored = store.prepare_memory_capture(row, "[1]").unwrap();
        assert_eq!(stored.as_deref(), Some("[2]"));
        assert!(store.plan_counts().is_empty());
    }

    /// Makes each write of the capture queue fail as it commits, behind all its statements, until the trigger
    /// `no_commit` is dropped.
    const NO_COMMIT: &str = "CREATE TABLE parents (id INTEGER PRIMARY KEY);
        CREATE TABLE children (id INTEGER REFERENCES parents(id) DEFERRABLE INITIALLY DEFERRED);
        CREATE TRIGGER no_commit AFTER UPDATE ON memory_capture_jobs BEGIN INSERT INTO children VALUES (1); END";

    /// Each write that changes a plan count is made to fail as it commits, behind all its statements: the count is as it
    /// was, and so is the row.
    #[test]
    fn a_write_that_does_not_commit_changes_no_plan_count() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let first = refused(&store, 1, 0);
        let first = store.capture_row_for_test("/project", &first);
        let last = refused(&store, 2, 7);
        let last = store.capture_row_for_test("/project", &last);
        let typed = numbered_source(3, "The build uses cargo.");
        let open = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let open = store.capture_row_for_test("/project", &open);
        assert!(store.begin_memory_capture_attempt(open, 0).unwrap());
        let [ninth, failing] = [4, 5].map(|index| {
            let typed = numbered_source(index, "The build uses cargo.");
            accepted(store.enqueue_memory_capture(typed, 1).unwrap())
        });
        let ninth = store.capture_row_for_test("/project", &ninth);
        for dispatch in 1..=8 {
            assert_eq!(conflict(&store, ninth, dispatch), CaptureRefusal::Retried);
        }
        assert!(store.begin_memory_capture_attempt(ninth, 0).unwrap());
        store.prepare_memory_capture(ninth, "[]").unwrap();
        let failing = store.capture_row_for_test("/project", &failing);
        assert_eq!(conflict(&store, failing, 1), CaptureRefusal::Retried);
        let fail = || store.fail_memory_capture(failing, "model_failed", 0, true, 60);
        for _ in 0..8 {
            assert!(!fail().unwrap());
        }
        let before = HashMap::from([
            (first.rowid, 1),
            (last.rowid, 8),
            (ninth.rowid, 9),
            (failing.rowid, 1),
        ]);
        assert_eq!(*store.plan_counts(), before);

        store.execute_tag_sql_for_test(NO_COMMIT).unwrap();
        let refuse = |row, freeze| {
            store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60)
        };
        assert!(store.prepare_memory_capture(open, "[]").is_err());
        assert!(refuse(first, ("[]", 1)).is_err());
        assert!(store.complete_memory_capture(first, 7).is_err());
        assert!(refuse(last, ("[]", 8)).is_err());
        let meets = || store.retry_memory_capture_reconciliation(ninth, ("[]", 9), 0, 60);
        assert!(meets().is_err());
        assert!(fail().is_err());
        assert_eq!(*store.plan_counts(), before);
        assert_eq!(store.frozen_memory_capture(open).unwrap(), None);
        assert_eq!(store.take_given_up_captures(60, false), None);

        store
            .execute_tag_sql_for_test("DROP TRIGGER no_commit")
            .unwrap();
        assert_eq!(refuse(first, ("[]", 1)).unwrap(), CaptureRefusal::Retried);
        assert_eq!(refuse(last, ("[]", 8)).unwrap(), CaptureRefusal::Abandoned);
        assert_eq!(meets().unwrap(), CaptureRefusal::Abandoned);
        assert!(fail().unwrap());
        assert_eq!(*store.plan_counts(), HashMap::from([(first.rowid, 2)]));
    }

    /// A source is given up and released in the one statement that judges its plan. Where that statement changes no row, as
    /// under a trigger that ignores it, the plan is not said to be abandoned, and its text, its audits and its count stay.
    #[test]
    fn a_plan_that_no_statement_abandoned_is_not_said_to_be() {
        for conflicts in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let id = refused(&store, 1, 7);
            let row = store.capture_row_for_test("/project", &id);
            let mut freeze = ("[]", 8);
            if conflicts {
                let met = store.retry_memory_capture_reconciliation(row, freeze, 0, 60);
                assert_eq!(met.unwrap(), CaptureRefusal::Retried);
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                store.prepare_memory_capture(row, "[]").unwrap();
                freeze.1 = 9;
            }
            let state = || -> (u32, String, Option<String>, i64) {
                store
                    .with_conn_for_test(|conn| {
                        conn.query_row(
                            "SELECT attempts,text,prepared_json,(SELECT COUNT(*) FROM scan_owner_copies) FROM memory_capture_jobs",
                            [],
                            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                        )
                    })
                    .unwrap()
            };
            let settle = || {
                let settled = if conflicts {
                    store.retry_memory_capture_reconciliation(row, freeze, 0, 60)
                } else {
                    store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60)
                };
                settled.unwrap()
            };
            let (before, counts) = (state(), store.plan_counts().clone());
            assert!(before.3 > 0, "the source has audits");
            store
                .execute_tag_sql_for_test(
                    "CREATE TRIGGER ignored BEFORE UPDATE ON memory_capture_jobs WHEN NEW.abandoned_at_ms IS NOT NULL
                    BEGIN SELECT RAISE(IGNORE); END",
                )
                .unwrap();
            assert_eq!(settle(), CaptureRefusal::Stale, "conflicts: {conflicts}");
            assert_eq!((state(), store.plan_counts().clone()), (before, counts));
            store
                .execute_tag_sql_for_test("DROP TRIGGER ignored")
                .unwrap();
            assert_eq!(settle(), CaptureRefusal::Abandoned);
            let (_, text, plan, audits) = state();
            assert_eq!((text.as_str(), plan, audits), ("", None, 0));
        }
    }

    /// A refusal, too, is committed only where it can be counted: while another caller has the counts, nobody sees it.
    #[test]
    fn no_refusal_is_seen_that_is_not_counted() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = refused(&store, 1, 0);
        let row = store.capture_row_for_test("/project", &id);
        let reader = rusqlite::Connection::open(dir.path().join("memory.sqlite")).unwrap();
        let counts = store.plan_counts();
        let freeze = ("[]", 1);
        std::thread::scope(|scope| {
            let refusal = scope.spawn(|| {
                store.refuse_memory_capture_commit(row, freeze, "kernel_write_refused", 0, 60)
            });
            std::thread::sleep(std::time::Duration::from_millis(300));
            let sql = "SELECT attempts FROM memory_capture_jobs";
            let seen: u32 = reader.query_row(sql, [], |row| row.get(0)).unwrap();
            drop(counts);
            let refusal = refusal.join().unwrap();
            assert_eq!(refusal.unwrap(), CaptureRefusal::Retried);
            assert_eq!(seen, 1, "a refusal that nobody has counted");
        });
        assert_eq!(*store.plan_counts(), HashMap::from([(row.rowid, 2)]));
    }

    /// A plan and a refusal are committed by a caller that has the counts, which it lets go behind the count: inside
    /// the commit of each, nobody else can take them. Inside the commit of a write that counts nothing they are free.
    /// So no caller finds the counts in a state that leaves out a plan or a refusal that is committed.
    #[test]
    fn a_plan_and_a_refusal_are_committed_with_the_counts_in_hand() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(MemoryStore::open_for_test(dir.path(), "capture"));
        let typed = source("The build uses cargo.");
        let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        let in_hand = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = std::sync::Arc::clone(&in_hand);
        let committing = std::sync::Arc::clone(&store);
        let hook = move || {
            let counts = committing.memory_capture_plan_counts.try_lock();
            let is_in_hand = matches!(counts, Err(TryLockError::WouldBlock));
            seen.lock().unwrap().push(is_in_hand);
        };
        store
            .with_conn_for_test(|conn| {
                conn.commit_hook_for_test(Some(hook));
                Ok(())
            })
            .unwrap();
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        let refusal =
            store.refuse_memory_capture_commit(row, ("[]", 1), "kernel_write_refused", 0, 60);
        assert_eq!(refusal.unwrap(), CaptureRefusal::Retried);
        store
            .with_conn_for_test(|conn| {
                conn.commit_hook_for_test(None::<fn()>);
                Ok(())
            })
            .unwrap();
        assert_eq!(*in_hand.lock().unwrap(), [false, true, true]);
        assert_eq!(*store.plan_counts(), HashMap::from([(row.rowid, 2)]));
    }

    /// A sweep that cannot read the queue ends the write that asked for it, and every source keeps its count.
    #[test]
    fn a_sweep_that_cannot_read_the_queue_costs_no_source_its_count() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let waits = refused(&store, 1, 7);
        let waits = store.capture_row_for_test("/project", &waits);
        let typed = numbered_source(2, "The build uses cargo.");
        let new = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
        let new = store.capture_row_for_test("/project", &new);
        assert!(store.begin_memory_capture_attempt(new, 0).unwrap());
        let left = (1_000_000..).take(8_191).map(|rowid| (rowid, 1));
        store.plan_counts().extend(left);

        let index: String = store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT sql FROM sqlite_schema WHERE name='idx_memory_capture_pending'",
                    [],
                    |row| row.get(0),
                )
            })
            .unwrap();
        store
            .execute_tag_sql_for_test("DROP INDEX idx_memory_capture_pending")
            .unwrap();
        assert!(store.prepare_memory_capture(new, "[]").is_err());
        assert_eq!(store.frozen_memory_capture(new).unwrap(), None);
        assert_eq!(store.plan_counts().len(), 8_192);
        store.execute_tag_sql_for_test(&index).unwrap();

        store.prepare_memory_capture(new, "[]").unwrap();
        let expected = HashMap::from([(waits.rowid, 8), (new.rowid, 1)]);
        assert_eq!(*store.plan_counts(), expected);
        let refusal =
            store.refuse_memory_capture_commit(waits, ("[]", 8), "kernel_write_refused", 0, 60);
        assert_eq!(refusal.unwrap(), CaptureRefusal::Abandoned);
    }

    /// Whoever sees a plan finds it counted: while another caller has the counts, a plan that waits to be counted is not
    /// committed, and a second caller that settles the ninth plan as soon as it can ends the source and its count. A caller
    /// that has the store's connection and calls in again is told so ahead of any wait for the counts, whichever of the
    /// writes that take them it calls.
    #[test]
    fn no_plan_is_seen_that_is_not_counted() {
        let settles: [fn(&MemoryStore, CaptureRow<'_>) -> bool; 2] = [
            |store, row| {
                let met = store.retry_memory_capture_reconciliation(row, ("[]", 9), 0, 60);
                met.unwrap() == CaptureRefusal::Abandoned
            },
            |store, row| store.complete_memory_capture(row, 7).unwrap(),
        ];
        for settle in settles {
            let dir = tempfile::tempdir().unwrap();
            let store = std::sync::Arc::new(MemoryStore::open_for_test(dir.path(), "capture"));
            let typed = source("The build uses cargo.");
            let id = accepted(store.enqueue_memory_capture(typed, 1).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            for dispatch in 1..=8 {
                assert_eq!(conflict(&store, row, dispatch), CaptureRefusal::Retried);
            }
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());

            let counts = store.plan_counts();
            let (tell, told) = std::sync::mpsc::channel();
            let nested = std::sync::Arc::clone(&store);
            let (job_id, rowid) = (id.clone(), row.rowid);
            std::thread::spawn(move || {
                let row = CaptureRow {
                    project: "/project",
                    job_id: &job_id,
                    rowid,
                };
                let freeze = ("[]", 9);
                let answers = nested.with_conn_for_test(|_| {
                    Ok([
                        nested
                            .retry_memory_capture_reconciliation(row, freeze, 0, 60)
                            .is_err(),
                        nested
                            .refuse_memory_capture_commit(row, freeze, "refused", 0, 60)
                            .is_err(),
                        nested.complete_memory_capture(row, 7).is_err(),
                        nested
                            .fail_memory_capture(row, "model_failed", 0, true, 60)
                            .is_err(),
                        nested.prepare_memory_capture(row, "[]").is_err(),
                    ])
                });
                tell.send(answers.unwrap()).unwrap();
            });
            let answers = told.recv_timeout(std::time::Duration::from_secs(30));
            assert_eq!(answers.expect("no call waits"), [true; 5]);

            let reader = rusqlite::Connection::open(dir.path().join("memory.sqlite")).unwrap();
            std::thread::scope(|scope| {
                let freeze = scope.spawn(|| store.prepare_memory_capture(row, "[]").unwrap());
                std::thread::sleep(std::time::Duration::from_millis(300));
                let settled = scope.spawn(|| {
                    let began = std::time::Instant::now();
                    // Until the plan is committed there is none to settle.
                    while began.elapsed().as_secs() < 30 {
                        if settle(&store, row) {
                            return true;
                        }
                    }
                    false
                });
                let sql = "SELECT prepared_json IS NOT NULL FROM memory_capture_jobs";
                let was_seen: bool = reader.query_row(sql, [], |row| row.get(0)).unwrap();
                drop(counts);
                assert_eq!(freeze.join().unwrap().as_deref(), Some("[]"));
                assert!(!was_seen, "a plan that nobody has counted");
                assert!(settled.join().unwrap(), "the ninth plan is settled");
            });
            assert!(store.plan_counts().is_empty());
        }
    }

    /// A source leaves the plan counts as it is completed or abandoned; one that the user's drop took stays. A new source
    /// that finds the counts at their bound sweeps out each one that waits no more, and one that waits keeps its count.
    /// One that finds them a row below their bound sweeps nothing.
    /// The table stays within the bytes the daemon declares through four fills and sweeps, which bring it to half of them.
    /// The other half is for the one time that it grows where the places of removed rows have filled it.
    #[test]
    fn the_plan_counts_hold_no_more_sources_than_can_wait() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let queued = |index: usize| {
            let typed = numbered_source(index, "The build uses cargo.");
            accepted(store.enqueue_memory_capture(typed, 1).unwrap())
        };
        let counts = || store.plan_counts().clone();
        // A source of the other harness's queue whose plan is frozen and was refused once waits through all of it.
        let other = CaptureSource {
            harness: "opencode",
            ..numbered_source(100, "The build uses cargo.")
        };
        let other = accepted(store.enqueue_memory_capture(other, 1).unwrap());
        let other = store.capture_row_for_test("/project", &other);
        assert!(store.begin_memory_capture_attempt(other, 0).unwrap());
        store.prepare_memory_capture(other, "[]").unwrap();
        let refused =
            store.refuse_memory_capture_commit(other, ("[]", 1), "kernel_write_refused", 0, 60);
        assert_eq!(refused.unwrap(), CaptureRefusal::Retried);
        let other = (other.rowid, 2);

        let [completed, failed, dropped] = [1, 2, 3].map(queued);
        let row = store.capture_row_for_test("/project", &completed);
        assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        assert_eq!(counts(), HashMap::from([other, (row.rowid, 2)]));
        assert!(store.complete_memory_capture(row, 7).unwrap());
        assert_eq!(counts(), HashMap::from([other]));

        let row = store.capture_row_for_test("/project", &failed);
        assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
        for failure in 1..=9 {
            assert_eq!(
                counts(),
                HashMap::from([other, (row.rowid, 1)]),
                "{failure}"
            );
            store
                .fail_memory_capture(row, "model_failed", 0, true, 50)
                .unwrap();
        }
        assert_eq!(counts(), HashMap::from([other]));

        let row = store.capture_row_for_test("/project", &dropped);
        assert_eq!(conflict(&store, row, 1), CaptureRefusal::Retried);
        let gone = store.drop_unprepared_captures("/project", "pi", false, None, 60);
        assert_eq!(gone.unwrap().count, 1);
        assert_eq!(counts(), HashMap::from([other, (row.rowid, 1)]));

        let waits = queued(4);
        let waits = store.capture_row_for_test("/project", &waits);
        assert_eq!(conflict(&store, waits, 1), CaptureRefusal::Retried);
        let mut waiting = HashMap::from([other, (waits.rowid, 1)]);
        let bytes = |capacity: usize| {
            let buckets = (capacity * 8).div_ceil(7).next_power_of_two();
            buckets * (size_of::<(i64, u32)>() + 1) + 16
        };
        for round in 1..=4 {
            // The rows of sources that have left the queue take every place but one, which a new source takes.
            let places = 8_191 - store.plan_counts().len();
            let left = (i64::from(round) * 1_000_000..).take(places);
            store.plan_counts().extend(left.map(|rowid| (rowid, 1)));
            let last = queued(3 + 2 * round as usize);
            let last = store.capture_row_for_test("/project", &last);
            assert_eq!(conflict(&store, last, 1), CaptureRefusal::Retried);
            assert_eq!(conflict(&store, waits, round + 1), CaptureRefusal::Retried);
            assert_eq!(
                store.plan_counts().len(),
                8_192,
                "a source below the bound, and one that has its place"
            );

            let new = queued(4 + 2 * round as usize);
            let new = store.capture_row_for_test("/project", &new);
            assert_eq!(conflict(&store, new, 1), CaptureRefusal::Retried);
            waiting.extend([(waits.rowid, round + 1), (last.rowid, 1), (new.rowid, 1)]);
            assert_eq!(counts(), waiting, "round {round}");
            let table = bytes(store.plan_counts().capacity());
            assert!(table <= PLAN_COUNTS_RETAINED_BYTES_BOUND, "{table} bytes");
        }
        // A row that finds the table full of rows and of the places of removed ones makes it grow, as a map does that is
        // to hold one row more than it can. It does so once: the rows then fill less than half of the table, where the
        // map clears those places and grows no more.
        let full = HashMap::<i64, u32>::with_capacity(8_193).capacity();
        let grown = HashMap::<i64, u32>::with_capacity(full + 1).capacity();
        assert!(8_193 <= grown / 2, "{grown} rows");
        let table = bytes(grown);
        assert!(table <= PLAN_COUNTS_RETAINED_BYTES_BOUND, "{table} bytes");
    }

    /// The time that a harness gave a message is held with its waiting row, and no later than the row's own clock. An
    /// offer that brings no row sets none: a replay, also of a message that has left the queue, and one that is refused.
    /// Each of the eight ways out of the queue takes the message's time with it and leaves that of another message, and
    /// so does a start all of them. It rejects a map that grows, one that a replay writes, and one that an end of one
    /// message empties.
    #[test]
    fn a_messages_time_leaves_the_store_with_the_message() {
        type Road = fn(&MemoryStore, CaptureRow<'_>);
        const DAY_MS: i64 = 24 * 60 * 60 * 1000;
        let roads: [(&str, Road); 8] = [
            ("commit", |store, row| {
                store.prepare_memory_capture(row, "[]").unwrap();
                assert!(store.complete_memory_capture(row, 7).unwrap());
            }),
            ("conflict", |store, row| {
                for attempt in 1..=MAX_CAPTURE_ATTEMPTS {
                    assert_eq!(store.said_times()[row.job_id], 5, "conflict {attempt}");
                    store.begin_memory_capture_attempt(row, 0).unwrap();
                    store.prepare_memory_capture(row, "[]").unwrap();
                    let freeze = ("[]", attempt);
                    (store.retry_memory_capture_reconciliation(row, freeze, 0, 60)).unwrap();
                }
            }),
            ("refusal", |store, row| {
                store.prepare_memory_capture(row, "[]").unwrap();
                for attempts in 0..MAX_CAPTURE_ATTEMPTS - 1 {
                    assert_eq!(store.said_times()[row.job_id], 5, "refusal {attempts}");
                    let (freeze, code) = (("[]", attempts), "kernel_write_refused");
                    (store.refuse_memory_capture_commit(row, freeze, code, 0, 60)).unwrap();
                }
            }),
            ("model failure", |store, row| {
                for failure in 0..MAX_CAPTURE_ATTEMPTS {
                    assert_eq!(store.said_times()[row.job_id], 5, "failure {failure}");
                    (store.fail_memory_capture(row, "model_failed", 0, true, 60)).unwrap();
                }
            }),
            ("expiry", |store, _| {
                store.sweep_memory_captures(31 * DAY_MS).unwrap();
                let expired = store.sweep_memory_captures(31 * DAY_MS + CAPTURE_PRUNE_INTERVAL_MS);
                assert_eq!(expired.unwrap(), 1);
            }),
            ("drop", |store, row| {
                (store.drop_unprepared_captures(row.project, "pi", false, None, 60)).unwrap();
            }),
            ("project", |store, row| {
                let deadline = Instant::now() + Duration::from_secs(60);
                let ended = store.abandon_captures_of_project(
                    row.project,
                    OperatorAct::Delete,
                    60,
                    deadline,
                    &|| false,
                );
                assert!(ended.unwrap());
            }),
            ("session", |store, row| {
                store.delete_session("session", row.project).unwrap();
            }),
        ];
        for (road, leaves) in roads {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let offer = |source, said_at_ms, now_ms| {
                let beside = BesideFragment::default();
                (store.enqueue_memory_capture_fragment(
                    source,
                    beside,
                    Some(said_at_ms),
                    None,
                    now_ms,
                ))
                .unwrap()
            };
            let elsewhere = CaptureSource {
                project: "/elsewhere",
                session_id: "other",
                ..source("The build uses cargo.")
            };
            let stays = accepted(offer(elsewhere, 90, 10));
            let row = store.capture_row_for_test("/elsewhere", &stays);
            store.prepare_memory_capture(row, "[]").unwrap();
            let of_the_other = HashMap::from([(stays.clone(), 10)]);
            assert_eq!(*store.said_times(), of_the_other, "clipped to the clock");

            let typed = || source("Use staging port 4321.");
            let id = accepted(offer(typed(), 5, 10));
            let refused = CaptureSource {
                project: "/elsewhere",
                ..source("Use yarn.")
            };
            assert_eq!(offer(refused, 4, 11), CaptureEnqueue::ProjectMismatch);
            accepted(offer(typed(), 3, 12));
            let both = HashMap::from([(stays, 10), (id.clone(), 5)]);
            assert_eq!(*store.said_times(), both, "{road}");
            let job = &store.pending_memory_captures("/project", "pi", 12).unwrap()[0];
            assert_eq!((job.said_at_ms, job.created_at_ms), (Some(5), 10));

            leaves(&store, store.capture_row_for_test("/project", &id));
            assert_eq!(*store.said_times(), of_the_other, "{road}");
            if road != "session" {
                accepted(offer(typed(), 3, 70));
                assert_eq!(*store.said_times(), of_the_other, "a replay behind {road}");
            }
            store.restart_memory_capture_for_test();
            assert_eq!(*store.said_times(), HashMap::new());
        }
    }

    /// A message is taken for an edit only while the queue holds a row under its id. The one row is pruned, and other
    /// words come under the id with a time: the new source holds it, no later than its arrival. It rejects an enqueue
    /// that tells an edit from the rows that have left.
    #[test]
    fn words_under_an_id_whose_rows_are_pruned_hold_their_time() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |text, said_at_ms, now_ms| {
            let beside = BesideFragment::default();
            let offered = store.enqueue_memory_capture_fragment(
                source(text),
                beside,
                said_at_ms,
                None,
                now_ms,
            );
            accepted(offered.unwrap())
        };
        let said_of = |id: &String| store.said_times().get(id).copied();
        let first = offer("Use staging port 4321.", Some(5), 10);
        let edit = offer("Use staging port 5000.", Some(5), 20);
        assert_eq!((said_of(&first), said_of(&edit)), (Some(5), None));
        for id in [&first, &edit] {
            let row = store.capture_row_for_test("/project", id);
            store.prepare_memory_capture(row, "[]").unwrap();
            assert!(store.complete_memory_capture(row, 7).unwrap());
        }
        let later = 40 * 24 * 60 * 60 * 1000;
        assert_eq!(store.prune_terminal_memory_captures(later).unwrap(), 2);
        let anew = offer("Use staging port 6000.", Some(later + 9), later);
        assert_eq!(said_of(&anew), Some(later));
    }

    /// A clock that was set back ahead of a source shows in a row of its project that arrived before it with a later
    /// clock, and in no other: not in one behind it, in one of the same clock, or in one of another project. It rejects
    /// a read that takes any later clock of the queue for a clock set back.
    #[test]
    fn a_clock_set_back_shows_in_an_earlier_row_of_the_project_alone() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let fact = "Keep this project fact.";
        let elsewhere = CaptureSource {
            project: "/elsewhere",
            session_id: "other",
            ..source(fact)
        };
        accepted(store.enqueue_memory_capture(elsewhere, 90).unwrap());
        for (at, now_ms) in [50, 50, 60, 55].into_iter().enumerate() {
            let queued = store.enqueue_memory_capture(numbered_source(at + 2, fact), now_ms);
            accepted(queued.unwrap());
        }
        let jobs = store
            .pending_memory_captures("/project", "pi", 100)
            .unwrap();
        let is_shown = |job| store.memory_capture_clock_was_set_back(job).unwrap();
        let shown: Vec<bool> = jobs.iter().map(is_shown).collect();
        assert_eq!(shown, [false, false, false, true]);
    }

    type End = (&'static str, fn(&MemoryStore) -> bool);
    /// The writes that end several messages of `/project` and `session` at once, and whether each went through.
    const ENDS_OF_SEVERAL: [End; 3] = [
        ("drop", |store| {
            (store.drop_unprepared_captures("/project", "pi", false, None, 60)).is_ok()
        }),
        ("project", |store| {
            let (act, deadline) = (
                OperatorAct::Delete,
                Instant::now() + Duration::from_secs(60),
            );
            (store.abandon_captures_of_project("/project", act, 60, deadline, &|| false)).is_ok()
        }),
        ("session", |store| {
            store.delete_session("session", "/project").is_ok()
        }),
    ];

    /// An enqueue with a typed time commits with the times in hand, so no caller finds the row without its time, and
    /// none takes the row out of the queue ahead of the entry. So does each end of several messages, so nobody queues one
    /// of them anew ahead of the removal. It rejects a write that takes the times behind its commit.
    #[test]
    fn a_typed_message_is_committed_with_the_times_in_hand() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(MemoryStore::open_for_test(dir.path(), "capture"));
        let (seen, in_hand) = std::sync::mpsc::channel();
        let committing = std::sync::Arc::clone(&store);
        let hook = move || {
            let times = committing.memory_capture_said_at.try_lock();
            seen.send(matches!(times, Err(TryLockError::WouldBlock)))
                .unwrap();
        };
        store
            .with_conn_for_test(|conn| {
                conn.commit_hook_for_test(Some(hook));
                Ok(())
            })
            .unwrap();
        for (index, (end, ends)) in ENDS_OF_SEVERAL.into_iter().enumerate() {
            let (typed, beside) = (numbered_source(index, "Use yarn."), Default::default());
            accepted(
                (store.enqueue_memory_capture_fragment(typed, beside, Some(5), None, 10)).unwrap(),
            );
            assert!(ends(&store));
            assert_eq!(in_hand.try_iter().collect::<Vec<_>>(), [true; 2], "{end}");
        }
        store
            .with_conn_for_test(|conn| {
                conn.commit_hook_for_test(None::<fn()>);
                Ok(())
            })
            .unwrap();
    }

    /// A conflict releases the plan and waits for its retry deadline. The
    /// conflict of the ninth plan abandons the source.
    #[test]
    fn a_conflict_backs_off_and_is_abandoned_at_the_cap_of_the_plan_count() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Use staging port 4321."), 1)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        let later = accepted(
            store
                .enqueue_memory_capture(numbered_source(1, "The build uses cargo."), 2)
                .unwrap(),
        );
        for dispatch in 1..=MAX_CAPTURE_ATTEMPTS {
            let now = i64::from(dispatch) * 100;
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            assert!(store.prepare_memory_capture(row, "[]").unwrap().is_some());
            let outcome = store
                .retry_memory_capture_reconciliation(row, ("[]", dispatch), now + 50, now)
                .unwrap();
            if dispatch < MAX_CAPTURE_ATTEMPTS {
                assert_eq!(outcome, CaptureRefusal::Retried, "dispatch {dispatch}");
                let ripe = |at: i64| -> Vec<String> {
                    store
                        .pending_memory_captures("/project", "pi", at)
                        .unwrap()
                        .into_iter()
                        .map(|job| job.job_id)
                        .collect()
                };
                assert_eq!(
                    ripe(now + 49),
                    std::slice::from_ref(&later),
                    "the released source waits for its retry deadline"
                );
                assert_eq!(ripe(now + 50), [id.as_str(), later.as_str()]);
            } else {
                assert_eq!(outcome, CaptureRefusal::Abandoned);
            }
        }
        let status = store.memory_capture_status("/project").unwrap();
        assert_eq!((status.pending, status.prepared, status.failed), (1, 0, 1));
        let (text, error): (String, String) = store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT text,last_error FROM memory_capture_jobs WHERE job_id=?1",
                    [&id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
            })
            .unwrap();
        assert_eq!(text, "", "an abandoned source releases its text bytes");
        assert_eq!(error, "reconciliation_conflict");
    }

    #[test]
    fn a_refused_plan_backs_off_by_its_dispatch_count_and_is_abandoned_at_the_cap() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Use staging port 4321."), 1)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        assert!(store.prepare_memory_capture(row, "{}").unwrap().is_some());
        // One model dispatch is recorded; each refusal is one more.
        for refusal in 1..MAX_CAPTURE_ATTEMPTS - 1 {
            let retry_at = i64::from(refusal) * 100;
            assert_eq!(
                store
                    .refuse_memory_capture_commit(
                        row,
                        ("{}", refusal),
                        "kernel_write_refused",
                        retry_at,
                        retry_at
                    )
                    .unwrap(),
                CaptureRefusal::Retried,
                "refusal {refusal} leaves the plan queued"
            );
            assert!(
                store
                    .pending_memory_captures("/project", "pi", retry_at - 1)
                    .unwrap()
                    .is_empty(),
                "the plan waits for its retry deadline"
            );
            let jobs = store
                .pending_memory_captures("/project", "pi", retry_at)
                .unwrap();
            assert_eq!(jobs.len(), 1);
            assert_eq!(jobs[0].attempts, refusal + 1);
            assert!(jobs[0].prepared.is_some(), "the frozen plan is kept");
        }
        assert_eq!(
            store
                .refuse_memory_capture_commit(
                    row,
                    ("{}", MAX_CAPTURE_ATTEMPTS - 1),
                    "kernel_write_refused",
                    0,
                    5_000
                )
                .unwrap(),
            CaptureRefusal::Abandoned,
            "the refusal that reaches the cap of the plan count abandons the source"
        );
        assert!(
            store
                .pending_memory_captures("/project", "pi", i64::MAX)
                .unwrap()
                .is_empty()
        );
        let status = store.memory_capture_status("/project").unwrap();
        assert_eq!(
            (status.pending, status.prepared, status.failed),
            (0, 0, 1),
            "an abandoned plan leaves the pending count and stays counted as failed"
        );
        let (text, error): (String, String) = store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT text,last_error FROM memory_capture_jobs WHERE job_id=?1",
                    [&id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
            })
            .unwrap();
        assert_eq!(text, "", "an abandoned source releases its text bytes");
        assert_eq!(error, "kernel_write_refused");
        assert_eq!(
            store
                .refuse_memory_capture_commit(
                    row,
                    ("{}", MAX_CAPTURE_ATTEMPTS),
                    "kernel_write_refused",
                    0,
                    6_000
                )
                .unwrap(),
            CaptureRefusal::Stale,
            "an abandoned source records no further refusal"
        );
    }

    /// Seven rows behind one source, each queued at an earlier reading of the clock than the row before it: two
    /// completed in the other harness, one of another project, one abandoned, one pending, one with a frozen plan,
    /// and one of the completed messages queued again with other words, which counts at its last row, with that row's
    /// clock. A drain window
    /// of further rows follows them. The read returns the named messages alone, and each of them that has a row of the
    /// project behind the source: none for a message ahead of it, for the source itself, for a message of another
    /// project or for one never queued. It goes by the named sessions' rows, so a queue that keeps thirty days of
    /// finished rows adds nothing to it. An edit of the message ahead that was refused for its principal is no row of it.
    #[test]
    fn the_rows_behind_a_source_are_the_projects_each_message_at_its_last() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let queue = |project, harness, session_id, message_id, text, now_ms| {
            let queued = CaptureSource {
                project,
                harness,
                session_id,
                message_id,
                role: "user",
                text,
            };
            accepted(store.enqueue_memory_capture(queued, now_ms).unwrap())
        };
        let fact = "Keep this project fact.";
        let ahead = queue("/project", "pi", "session", "ahead", fact, 90);
        let source = queue("/project", "pi", "session", "source", fact, 80);
        let completed = queue("/project", "opencode", "other", "edited", fact, 70);
        let settled = queue("/project", "opencode", "other", "settled", fact, 65);
        queue("/elsewhere", "pi", "elsewhere", "elsewhere", fact, 60);
        let abandoned = queue("/project", "pi", "session", "abandoned", fact, 50);
        let pending = queue("/project", "pi", "session", "pending", fact, 40);
        let frozen = queue("/project", "pi", "session", "frozen", fact, 30);
        let edited = queue("/project", "opencode", "other", "edited", "Keep it so.", 20);
        let row = |id| store.capture_row_for_test("/project", id);
        for id in [&completed, &settled] {
            store.prepare_memory_capture(row(id), "[]").unwrap();
            assert!(store.complete_memory_capture(row(id), 7).unwrap());
        }
        for _ in 0..MAX_CAPTURE_ATTEMPTS {
            store
                .begin_memory_capture_attempt(row(&abandoned), 0)
                .unwrap();
            store
                .fail_memory_capture(row(&abandoned), "model_failed", 0, true, 0)
                .unwrap();
        }
        assert_eq!(store.memory_capture_status("/project").unwrap().failed, 1);
        store.prepare_memory_capture(row(&frozen), "[]").unwrap();

        let pair = |session: &str, message: &str| (session.to_owned(), message.to_owned());
        let mut named: Vec<(String, String)> =
            ["ahead", "source", "abandoned", "pending", "frozen", "never"]
                .map(|message| pair("session", message))
                .into();
        named.extend(["edited", "settled"].map(|message| pair("other", message)));
        named.push(pair("elsewhere", "elsewhere"));
        let behind = |id, named: &[(String, String)]| {
            store
                .memory_captures_queued_behind("/project", row(id).rowid, named)
                .unwrap()
        };
        let queued = |session: &str, message: &str, id, now_ms| {
            let is_edited = message == "edited";
            (pair(session, message), (row(id).rowid, now_ms, is_edited))
        };
        assert!(row(&edited).rowid > row(&frozen).rowid);
        let refused = CaptureSource {
            project: "/project:principal:alice",
            message_id: "ahead",
            ..self::source("Keep it otherwise.")
        };
        let refused = store.enqueue_memory_capture(refused, 15).unwrap();
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        let behind_the_source = HashMap::from([
            queued("other", "edited", &edited, 20),
            queued("other", "settled", &settled, 65),
            queued("session", "abandoned", &abandoned, 50),
            queued("session", "pending", &pending, 40),
            queued("session", "frozen", &frozen, 30),
        ]);
        assert_eq!(behind(&source, &named), behind_the_source);
        assert_eq!(behind(&edited, &named), HashMap::new());
        // Behind no row at all, the messages ahead of the source answer too.
        let mut every = behind_the_source;
        every.extend([
            queued("session", "ahead", &ahead, 90),
            queued("session", "source", &source, 80),
        ]);
        let wide = store.memory_captures_queued_behind("/project", 0, &named);
        assert_eq!(wide.unwrap(), every);

        let late: Vec<String> = (0..MAX_CAPTURE_BATCH_JOBS)
            .map(|index| format!("late-{index}"))
            .collect();
        for message_id in &late {
            queue("/project", "pi", "session", message_id, fact, 10);
        }
        assert_eq!(
            behind(&source, &named[2..4]),
            HashMap::from([
                queued("session", "abandoned", &abandoned, 50),
                queued("session", "pending", &pending, 40),
            ]),
            "the rows behind hold a drain window of other messages"
        );
        named.extend(late.iter().map(|message| pair("session", message)));
        assert_eq!(behind(&source, &named).len(), 5 + MAX_CAPTURE_BATCH_JOBS);
    }

    #[test]
    fn non_model_failures_never_abandon_a_source() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 0)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        for _ in 0..MAX_CAPTURE_ATTEMPTS + 1 {
            store.begin_memory_capture_attempt(row, 0).unwrap();
            store
                .fail_memory_capture(row, "kernel_write_failed", 0, false, 50)
                .unwrap();
        }
        let pending = store
            .pending_memory_captures("/project", "pi", 100)
            .unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].attempts, MAX_CAPTURE_ATTEMPTS + 1);
    }

    #[test]
    fn status_query_uses_the_project_index_instead_of_scanning_the_table() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let plan = |sql: &str, binds: &[&str]| -> Vec<String> {
            store
                .with_conn_for_test(|conn| {
                    let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))?;
                    let rows = statement.query_map(rusqlite::params_from_iter(binds), |row| {
                        row.get::<_, String>(3)
                    })?;
                    rows.collect()
                })
                .unwrap()
        };
        let status = plan(STATUS_SQL, &[""]);
        assert!(
            status
                .iter()
                .any(|step| step.contains("USING COVERING INDEX idx_memory_capture_project")),
            "{status:?}"
        );
        assert!(
            !status
                .iter()
                .any(|step| step.contains("SCAN memory_capture_jobs")),
            "{status:?}"
        );
        let steps_of = |window, binds: &[&str]| {
            let mut steps = plan(&pending_window_sql(window), binds);
            // The library puts a filter ahead of the list or not; the claim is the same.
            steps.retain(|step| step != "CREATE BLOOM FILTER");
            steps
        };
        assert_eq!(
            steps_of(
                PendingWindow::SourcesOfSession,
                &["", "pi", "0", "ses", "0"]
            ),
            steps_of(PendingWindow::Sources, &["", "pi", "0"]),
            "what is left out for a session is left out of the same walk"
        );
        let mut listed = plan(&ripe_sources_sql(), &["", "pi", "0", "ses", "0", "0"]);
        listed.retain(|step| step != "CREATE BLOOM FILTER");
        assert_eq!(
            listed,
            steps_of(PendingWindow::Sources, &["", "pi", "0"]),
            "and so is what stands ahead of a row"
        );
        let named = steps_of(PendingWindow::SourcesNamed, &["", "pi", "0", "[]"]);
        assert_eq!(
            named[0],
            "SEARCH memory_capture_jobs USING INTEGER PRIMARY KEY (rowid=?)"
        );
        assert!(
            !named.iter().any(|step| step.contains("TEMP B-TREE")),
            "no sorter may hold the text of named rows: {named:?}"
        );
        for window in [PendingWindow::Plans, PendingWindow::Sources] {
            let steps = steps_of(window, &["", "pi", "0"]);
            assert_eq!(
                steps,
                [
                    "SEARCH memory_capture_jobs USING INTEGER PRIMARY KEY (rowid=?)",
                    "LIST SUBQUERY 1",
                    "SEARCH memory_capture_jobs USING INDEX idx_memory_capture_pending (project=? AND harness=?)",
                ],
                "the pending index must find the rows, and no sorter may hold their text"
            );
        }
        assert!(
            plan(UNPREPARED_IN_QUEUE_SQL, &["", "pi", "", ""])[0]
                .starts_with("SEARCH memory_capture_jobs USING INDEX idx_memory_capture_pending (project=? AND harness=?"),
            "a refused call must read its own queue alone"
        );
        let behind = plan(QUEUED_BEHIND_SQL, &["", "0", "[]"]);
        let by_session = "SEARCH job USING INDEX idx_memory_capture_session_project (session_id=? AND project=? AND rowid>?)";
        assert!(
            behind.iter().any(|step| step == by_session),
            "the read must visit the named sessions' rows behind the given one alone: {behind:?}"
        );
        let set_back = plan(LATER_CLOCK_AHEAD_SQL, &["", "0", "0"]);
        assert!(
            (set_back.iter()).any(|step| step.contains("idx_memory_capture_project (project=?")),
            "the read must visit the project's rows alone: {set_back:?}"
        );
        let counts = plan(PENDING_COUNTS_SQL, &[""]);
        assert_eq!(
            counts,
            ["SCAN memory_capture_jobs USING INDEX idx_memory_capture_pending"],
            "quota counts must read only pending rows, not every completed one"
        );
        assert_eq!(
            plan(OVERVIEW_SQL, &[]),
            ["SCAN memory_capture_jobs USING INDEX idx_memory_capture_pending"],
            "the health report's states must read only pending rows"
        );
        assert_eq!(
            plan(&given_up_sql(), &[""]),
            ["SCAN memory_capture_jobs USING COVERING INDEX idx_memory_capture_project"],
            "the health report's count of what was given up must read no row"
        );
    }

    /// What a window reads of the rows it does not offer: no stamp of a row behind its 32nd
    /// ripe one, and none of a row that belongs to the other window. A stamp stands behind
    /// the row's text and plan, so a test of it can walk every page of a large row. The
    /// stamps change and the statement's steps do not; the returned rows and the query plan
    /// are the same wherever these tests stand.
    #[test]
    fn a_window_tests_no_wait_of_a_row_that_it_can_leave_out_without() {
        const NOW: i64 = 1_700_000_000_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let ids: Vec<String> = (0..40)
            .map(|index| {
                let source = numbered_source(index, "Keep this project fact.");
                accepted(store.enqueue_memory_capture(source, NOW).unwrap())
            })
            .collect();
        let row = |id| store.capture_row_for_test("/project", id);
        let last_offered = row(&ids[31]).rowid;
        // The rows one drain's window returned and the steps its statement ran.
        let window_run = |prepared: bool| -> (u64, u64) {
            let sql = pending_window_sql(if prepared {
                PendingWindow::Plans
            } else {
                PendingWindow::Sources
            });
            store.start_statement_work_ledger();
            store
                .pending_memory_captures("/project", "pi", NOW)
                .unwrap();
            let mut runs = store.take_statement_work();
            runs.retain(|run| run.sql == sql);
            assert_eq!(runs.len(), 1);
            (runs[0].rows, runs[0].vm_steps)
        };
        let set = |column: &str, stamp: i64, behind: i64| {
            store
                .execute_tag_sql_for_test(&format!(
                    "UPDATE memory_capture_jobs SET {column}={stamp} WHERE rowid>{behind}"
                ))
                .unwrap();
        };
        for prepared in [false, true] {
            if prepared {
                for id in &ids {
                    store.prepare_memory_capture(row(id), "[]").unwrap();
                }
            }
            let (own, other) = (window_run(prepared), window_run(!prepared));
            assert_eq!((own.0, other.0), (32, 0));
            for column in ["retry_at_ms", "paused_until_ms"] {
                // A wait that runs, and one further ahead than its writer stores: each takes a
                // test of the retry deadline of its own number of steps.
                for stamp in [NOW + 60_000, 2 * NOW] {
                    set(column, stamp, last_offered);
                    assert_eq!(window_run(prepared), own, "{column} behind the 32nd row");
                    set(column, stamp, 0);
                    assert_eq!(window_run(!prepared), other, "{column} of the other window");
                    set(column, 0, 0);
                }
            }
        }
    }

    #[test]
    fn terminal_sources_are_pruned_after_the_replay_retention_window() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let completed = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 1)
                .unwrap(),
        );
        let completed_row = store.capture_row_for_test("/project", &completed);
        store
            .begin_memory_capture_attempt(completed_row, 0)
            .unwrap();
        store.prepare_memory_capture(completed_row, "[]").unwrap();
        assert!(store.complete_memory_capture(completed_row, 7).unwrap());
        let mut still_pending = source("Another project fact.");
        still_pending.message_id = "native-2";
        accepted(store.enqueue_memory_capture(still_pending, 1).unwrap());
        // Refused for its principal at 5, so its record is taken 30 days behind that and not by the clock of another row.
        let types = |project, now_ms| {
            let typed = CaptureSource {
                project,
                message_id: "native-3",
                ..source("A preference typed under a name.")
            };
            store.enqueue_memory_capture(typed, now_ms).unwrap()
        };
        let refused = types("/project:principal:alice", 5);
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        let replays = |now_ms| is_replay(types("/project", now_ms));

        assert_eq!(
            store
                .prune_terminal_memory_captures(1 + CAPTURE_REPLAY_RETENTION_MS)
                .unwrap(),
            0,
            "a completed source keeps its replay identity for the whole window"
        );
        assert_eq!(
            store
                .enqueue_memory_capture(
                    source("Keep this project fact."),
                    1 + CAPTURE_REPLAY_RETENTION_MS
                )
                .unwrap(),
            CaptureEnqueue::Accepted {
                job_id: completed.clone(),
                replayed: true
            }
        );
        assert_eq!(
            store
                .prune_terminal_memory_captures(2 + CAPTURE_REPLAY_RETENTION_MS)
                .unwrap(),
            1
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap(),
            CaptureQueueStatus {
                pending: 1,
                prepared: 0,
                completed: 0,
                failed: 0
            },
            "a prune deletes no pending source, whatever its age"
        );
        assert_eq!(
            store
                .enqueue_memory_capture(
                    source("Keep this project fact."),
                    3 + CAPTURE_REPLAY_RETENTION_MS
                )
                .unwrap(),
            CaptureEnqueue::Accepted {
                job_id: completed,
                replayed: false
            },
            "a pruned identity is captured again"
        );
        let prune = |now_ms| store.prune_terminal_memory_captures(now_ms).unwrap();
        assert_eq!(prune(5 + CAPTURE_REPLAY_RETENTION_MS), 0);
        assert!(replays(5 + CAPTURE_REPLAY_RETENTION_MS));
        assert_eq!(prune(6 + CAPTURE_REPLAY_RETENTION_MS), 1);
        assert!(!replays(6 + CAPTURE_REPLAY_RETENTION_MS));
    }

    #[test]
    fn enqueue_prunes_expired_terminal_sources_without_a_scheduler() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let completed = accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 1)
                .unwrap(),
        );
        let completed_row = store.capture_row_for_test("/project", &completed);
        store
            .begin_memory_capture_attempt(completed_row, 0)
            .unwrap();
        store.prepare_memory_capture(completed_row, "[]").unwrap();
        assert!(store.complete_memory_capture(completed_row, 7).unwrap());
        let mut dropped = source("A fact no model extracted.");
        dropped.message_id = "native-0";
        let dropped = accepted(store.enqueue_memory_capture(dropped, 1).unwrap());
        let dropped_row = store.capture_row_for_test("/project", &dropped);
        for _ in 0..MAX_CAPTURE_ATTEMPTS {
            store.begin_memory_capture_attempt(dropped_row, 0).unwrap();
            store
                .fail_memory_capture(dropped_row, "extraction_failed", 0, true, 1)
                .unwrap();
        }
        // How many turns are completed, and how many abandoned.
        let finished = |store: &MemoryStore| {
            let status = store.memory_capture_status("/project").unwrap();
            (status.completed, status.failed)
        };
        assert_eq!(finished(&store), (1, 1));
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let mut later = source("A later project fact.");
        later.message_id = "native-2";
        accepted(
            store
                .enqueue_memory_capture(later, 2 + CAPTURE_REPLAY_RETENTION_MS)
                .unwrap(),
        );
        assert_eq!(
            finished(&store),
            (1, 1),
            "the first enqueue after the store opens has one reading alone and prunes nothing"
        );
        let after_a_jump = 2 + CAPTURE_REPLAY_RETENTION_MS + 2 * HOUR_MS + 1;
        let mut behind_a_jump = source("A project fact behind a jump of the clock.");
        behind_a_jump.message_id = "native-3";
        accepted(
            store
                .enqueue_memory_capture(behind_a_jump, after_a_jump)
                .unwrap(),
        );
        assert_eq!(
            finished(&store),
            (1, 1),
            "nor does one more than two hours behind the reading before it"
        );
        let mut an_hour_on = source("A project fact an hour on.");
        an_hour_on.message_id = "native-4";
        accepted(
            store
                .enqueue_memory_capture(an_hour_on, after_a_jump + CAPTURE_PRUNE_INTERVAL_MS)
                .unwrap(),
        );
        assert_eq!(
            finished(&store),
            (0, 0),
            "the next enqueue an interval on prunes the expired identities on its own"
        );
    }

    const HOUR_MS: i64 = 3_600_000;
    const DAY_MS: i64 = 24 * HOUR_MS;
    const WEEK_MS: i64 = 604_800_000;

    #[test]
    fn a_queue_is_dated_by_its_own_oldest_source_without_a_plan() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let queue = |project, harness| store.unprepared_in_queue(project, harness).unwrap();
        assert_eq!(queue("/project", "pi"), (0, None));
        let elsewhere = CaptureSource {
            project: "/other",
            session_id: "other",
            ..source("A fact of another project.")
        };
        let id = accepted(store.enqueue_memory_capture(elsewhere, 5).unwrap());
        accepted(
            store
                .enqueue_memory_capture(source("Keep this project fact."), 9)
                .unwrap(),
        );
        assert_eq!(queue("/other", "pi"), (1, Some(5)));
        assert_eq!(queue("/project", "pi"), (1, Some(9)));
        assert_eq!(queue("/project", "opencode"), (0, None));
        let row = store.capture_row_for_test("/other", &id);
        store.begin_memory_capture_attempt(row, 0).unwrap();
        store.prepare_memory_capture(row, "[]").unwrap();
        assert_eq!(
            queue("/other", "pi"),
            (0, None),
            "a frozen plan does not expire"
        );
    }

    #[test]
    fn an_unprepared_source_expires_once_it_waits_past_its_bound() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                message_id,
                ..source("An unread project fact.")
            };
            store.enqueue_memory_capture(source, now_ms).unwrap()
        };
        let old = accepted(offer("old", 1));
        let frozen = accepted(offer("frozen", 1));
        let young = accepted(offer("young", 1 + 2 * HOUR_MS));
        let [old_row, frozen_row, young_row] =
            [&old, &frozen, &young].map(|id| store.capture_row_for_test("/project", id));
        store.begin_memory_capture_attempt(frozen_row, 0).unwrap();
        store.prepare_memory_capture(frozen_row, "[]").unwrap();

        // Each of these enqueues prunes, and the last two an hour after the one before.
        offer("later-1", 1 + WEEK_MS - HOUR_MS);
        offer("later-2", 1 + WEEK_MS);
        asks(&store, "/project", 1 + WEEK_MS);
        assert!(
            store.memory_capture_awaits_extraction(old_row).unwrap(),
            "a source waits for extraction through its whole bound"
        );
        let expired_at = 1 + WEEK_MS + HOUR_MS;
        assert_eq!(
            offer("old", expired_at),
            CaptureEnqueue::Accepted {
                job_id: old.clone(),
                replayed: true
            },
            "the enqueue that drops a source replays its identity and queues no text again"
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap(),
            CaptureQueueStatus {
                pending: 4,
                prepared: 1,
                completed: 0,
                failed: 1
            }
        );
        let row: (String, String, i64) = store
            .with_conn_for_test(|conn| {
                conn.query_row(
                    "SELECT text,last_error,abandoned_at_ms FROM memory_capture_jobs WHERE job_id=?1",
                    [&old],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
            })
            .unwrap();
        assert_eq!(row, (String::new(), "source_expired".into(), expired_at));

        assert_eq!(store.prepare_memory_capture(old_row, "[]").unwrap(), None);
        assert!(
            !store
                .begin_memory_capture_attempts(&[(young_row, 0), (old_row, 0)])
                .unwrap(),
            "a batch that lost a source to a prune is not dispatched"
        );
        let waiting = store
            .pending_memory_captures("/project", "pi", expired_at)
            .unwrap();
        assert!(
            waiting
                .iter()
                .any(|job| job.job_id == young && job.attempts == 0)
        );
        assert_eq!(
            store.frozen_memory_capture(frozen_row).unwrap(),
            Some(("[]".into(), 1)),
            "a source that holds a frozen plan stays on the plan path"
        );

        let end = expired_at + CAPTURE_REPLAY_RETENTION_MS;
        assert_eq!(store.prune_terminal_memory_captures(end).unwrap(), 0);
        assert_eq!(
            store.prune_terminal_memory_captures(end + 1).unwrap(),
            1,
            "an abandoned identity is retained from its abandonment"
        );
    }

    /// A harness asks the queue of Pi in `project` for work, whatever it gets.
    fn asks(store: &MemoryStore, project: &str, now_ms: i64) {
        store
            .pending_memory_captures(project, "pi", now_ms)
            .unwrap();
    }

    /// A message waits in the queue `(project, harness)` while the user types to Pi in "/project" alone, where a model
    /// answers nothing. Behind 29 days the first message in its own queue leaves it there, and it can be read. It is
    /// left for an hour of that, and its age ends it then as it ends any other of a queue in use. Where nobody comes
    /// back it goes behind its 30 days, and is counted as one that waited elsewhere.
    fn waits_for_its_own_queue(project: &str, harness: &str) {
        for comes_back in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let offer = |(project, harness): (&str, &str), message_id: &str, now_ms: i64| {
                let source = CaptureSource {
                    project,
                    harness,
                    session_id: &format!("{project}-{harness}"),
                    message_id,
                    ..source("An unread project fact.")
                };
                accepted(store.enqueue_memory_capture(source, now_ms).unwrap())
            };
            let (here, elsewhere) = (("/project", "pi"), (project, harness));
            let waiting = offer(elsewhere, "waits", 1);
            let waiting = store.capture_row_for_test(project, &waiting);
            let waits = || store.memory_capture_awaits_extraction(waiting).unwrap();
            let own = offer(here, "own", 1);
            let own = store.capture_row_for_test("/project", &own);
            // Two messages an hour apart, and a request for work behind the first: the second one's prune expires.
            let works_until = |now_ms: i64| {
                offer(here, &format!("before {now_ms}"), now_ms - HOUR_MS);
                asks(&store, "/project", now_ms - HOUR_MS);
                offer(here, &format!("at {now_ms}"), now_ms);
            };
            let gone = |now_ms: i64| {
                let told = store
                    .take_given_up_captures(now_ms, false)
                    .unwrap_or_default();
                (told.sources, told.unopened, told.elsewhere)
            };

            works_until(8 * DAY_MS);
            assert!(!store.memory_capture_awaits_extraction(own).unwrap());
            assert_eq!(gone(8 * DAY_MS), (1, 0, 0), "its own project's alone");
            works_until(29 * DAY_MS);
            assert!(waits(), "nobody has asked for it in 29 days");
            assert_eq!(gone(29 * DAY_MS), (2, 0, 0));

            if comes_back {
                let back = 29 * DAY_MS + HOUR_MS;
                offer(elsewhere, "comes back", back);
                assert!(waits(), "the first message there leaves it");
                let read = store.pending_memory_captures(project, harness, back);
                assert_eq!(read.unwrap()[0].message_id, "waits");
                offer(elsewhere, "an hour on", back + HOUR_MS);
                assert!(!waits(), "it had its hour");
                assert_eq!(gone(back + DAY_MS), (3, 0, 0));
            } else {
                works_until(30 * DAY_MS);
                assert!(waits(), "its 30 days are not over");
                offer(here, "a day later", 31 * DAY_MS - HOUR_MS);
                offer(here, "and an hour", 31 * DAY_MS);
                assert!(!waits());
                assert_eq!(gone(31 * DAY_MS), (3, 0, 1));
            }
        }
    }

    #[test]
    fn work_in_one_project_leaves_what_waits_in_another_for_thirty_days() {
        waits_for_its_own_queue("/other", "pi");
    }

    #[test]
    fn work_in_one_harness_leaves_what_waits_for_the_other_for_thirty_days() {
        waits_for_its_own_queue("/project", "opencode");
    }

    /// The user comes back to a project behind ten days in another one, with no restart of the daemon in between. The
    /// hour of requests from before they left is none that the project had since, and neither is the minute in which Pi
    /// asked at the opening.
    #[test]
    fn requests_from_before_the_user_left_count_for_nothing_when_they_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |project: &str, message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                project,
                session_id: project,
                message_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, now_ms).unwrap())
        };
        asks(&store, "/left", 1);
        asks(&store, "/left", 1 + HOUR_MS);
        let waiting = offer("/left", "waits", 1 + HOUR_MS);
        let waiting = store.capture_row_for_test("/left", &waiting);
        for (back, asked) in [
            (10 * DAY_MS, None),
            (20 * DAY_MS, Some(20 * DAY_MS - 60_000)),
        ] {
            offer(
                "/project",
                &format!("elsewhere until {back}"),
                back - HOUR_MS,
            );
            if let Some(asked) = asked {
                asks(&store, "/left", asked);
            }
            offer("/left", &format!("comes back at {back}"), back);
            assert!(
                store.memory_capture_awaits_extraction(waiting).unwrap(),
                "{asked:?}"
            );
        }
    }

    /// Rejects a drop that passes over a message with a plan or leaves its plan, and one that takes a message of another
    /// project without `every_project`, or of the other harness, for its plan.
    #[test]
    fn a_drop_takes_what_waits_in_one_project_or_in_all_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |project: &str, harness: &str, message_id: &str| {
            let source = CaptureSource {
                project,
                harness,
                session_id: &format!("{project}-{harness}"),
                message_id,
                ..source("An unread project fact.")
            };
            store.enqueue_memory_capture(source, 1).unwrap()
        };
        let waits = |harness: &str, every_project| {
            let waiting = store.unprepared_by_project("/project", harness, every_project);
            let waiting = waiting.unwrap();
            assert_eq!(waiting.through.is_some(), waiting.count > 0);
            (waiting.count, waiting.elsewhere)
        };
        let drops = |every_project, through, now_ms| {
            let dropped =
                store.drop_unprepared_captures("/project", "pi", every_project, through, now_ms);
            let dropped = dropped.unwrap();
            (dropped.count, dropped.since, dropped.elsewhere)
        };
        let freeze = |project: &str, id: &str| {
            let row = store.capture_row_for_test(project, id);
            store.begin_memory_capture_attempt(row, 0).unwrap();
            store.prepare_memory_capture(row, "[]").unwrap();
        };
        let unread = accepted(offer("/project", "pi", "unread"));
        let frozen = accepted(offer("/project", "pi", "frozen"));
        freeze("/project", &frozen);
        // A model had this one, and its reading failed: it waits again, with no plan.
        let failed = accepted(offer("/project", "pi", "failed"));
        let failed = store.capture_row_for_test("/project", &failed);
        store.begin_memory_capture_attempt(failed, 0).unwrap();
        store
            .fail_memory_capture(failed, "extraction_failed", 0, true, 1)
            .unwrap();
        let [other_harness, other_project] =
            [("/project", "opencode"), ("/other", "pi")].map(|(project, harness)| {
                accepted(offer(project, harness, "unread"));
                let planned = accepted(offer(project, harness, "frozen"));
                freeze(project, &planned);
                planned
            });
        let unread_row = store.capture_row_for_test("/project", &unread);
        store.begin_memory_capture_attempt(unread_row, 0).unwrap();
        let keeps_its_plan = |project, id| {
            let row = store.capture_row_for_test(project, id);
            store.frozen_memory_capture(row).unwrap() == Some(("[]".into(), 1))
        };
        assert_eq!(waits("pi", false), (3, 2));
        assert_eq!(waits("pi", true), (5, 0));

        assert_eq!(drops(false, None, 5), (3, 0, 2));
        assert_eq!(waits("pi", false), (0, 2));
        assert!(keeps_its_plan("/other", &other_project));
        for id in [&unread, &frozen] {
            let row: (String, Option<String>, String, i64) = store
                .with_conn_for_test(|conn| {
                    conn.query_row(
                        "SELECT text,prepared_json,last_error,abandoned_at_ms FROM memory_capture_jobs WHERE job_id=?1",
                        [id],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                    )
                })
                .unwrap();
            assert_eq!(row, (String::new(), None, CAPTURE_DROPPED.into(), 5));
        }
        assert_eq!(
            store.prepare_memory_capture(unread_row, "[]").unwrap(),
            None,
            "an answer that was out stores nothing"
        );
        assert_eq!(
            offer("/project", "pi", "unread"),
            CaptureEnqueue::Accepted {
                job_id: unread.clone(),
                replayed: true
            },
            "a message that is offered again does not wait again"
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap(),
            CaptureQueueStatus {
                pending: 2,
                prepared: 1,
                completed: 0,
                failed: 0
            },
            "the other harness keeps its two, one with a plan, and no failure is counted"
        );
        assert_eq!(store.take_given_up_captures(5, false), None);

        assert_eq!(drops(true, None, 6), (2, 0, 0));
        assert_eq!(waits("pi", false), (0, 0));
        assert_eq!(waits("opencode", false), (2, 0));
        assert!(keeps_its_plan("/project", &other_harness));
    }

    /// A yes covers the messages that the question counted, also one that got a plan meanwhile. One that comes behind the
    /// question stays, with a plan and without, also where one of the counted completed meanwhile. Rejects a drop that
    /// passes over a plan of a counted message, and one that takes a later message for its plan or in the place of the
    /// completed one.
    #[test]
    fn a_drop_takes_nothing_that_was_queued_behind_its_question() {
        for (every_project, gets_a_plan) in
            [(false, false), (false, true), (true, false), (true, true)]
        {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let offer = |project: &str, message_id: &str| {
                let source = CaptureSource {
                    project,
                    // A session belongs to one project.
                    session_id: project,
                    message_id,
                    ..source("An unread project fact.")
                };
                accepted(store.enqueue_memory_capture(source, 1).unwrap())
            };
            let first = offer("/project", "first");
            let second = offer("/project", "second");
            offer("/other", "third");
            let asked = store.unprepared_by_project("/project", "pi", every_project);
            let asked = asked.unwrap();
            assert_eq!(asked.count, if every_project { 3 } else { 2 });

            let later = offer("/project", "later");
            offer("/other", "later");
            if gets_a_plan {
                for id in [&first, &later, &second] {
                    let row = store.capture_row_for_test("/project", id);
                    store.begin_memory_capture_attempt(row, 0).unwrap();
                    store.prepare_memory_capture(row, "[]").unwrap();
                }
                let second = store.capture_row_for_test("/project", &second);
                assert!(store.complete_memory_capture(second, 7).unwrap());
            }
            let dropped =
                store.drop_unprepared_captures("/project", "pi", every_project, asked.through, 2);
            let (since, elsewhere) = if every_project { (2, 0) } else { (1, 2) };
            assert_eq!(
                dropped.unwrap(),
                DroppedCaptures {
                    count: asked.count - usize::from(gets_a_plan),
                    since,
                    elsewhere
                }
            );
            let waiting = store.pending_memory_captures("/project", "pi", 2).unwrap();
            let waiting: Vec<_> = (waiting.iter())
                .map(|job| (job.message_id.as_str(), job.prepared.is_some()))
                .collect();
            assert_eq!(waiting, [("later", gets_a_plan)], "{every_project}");
        }
    }

    /// Each row of the queue as it stands, in the order of arrival, by no index.
    fn queue_as_it_stands(store: &MemoryStore) -> Vec<String> {
        let rows = "SELECT json_array(message_id,project,text,prepared_json,commit_seq,abandoned_at_ms,last_error)
                    FROM memory_capture_jobs NOT INDEXED ORDER BY rowid";
        let read = store.with_conn_for_test(|conn| {
            let mut rows = conn.prepare(rows)?;
            rows.query_map([], |row| row.get(0))?.collect()
        });
        read.unwrap()
    }

    /// The rows say what waits, and no index. The pending index still lists a message that was given up, one that gave its
    /// memory and one under the project that it had: the count and the drop pass over them and take the one that waits.
    /// Where the index does not list one that waits, the count names it, and the drop fails and changes nothing, since its
    /// entry does not fit the row. Rejects a count or a drop that trusts the index.
    #[test]
    fn a_drop_goes_by_the_rows_where_a_damaged_index_says_otherwise() {
        for is_hidden in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            for index in 0..4 {
                let source = numbered_source(index, "An unread project fact.");
                accepted(store.enqueue_memory_capture(source, 1).unwrap());
            }
            let behind_the_index = if is_hidden {
                let ends = "UPDATE memory_capture_jobs SET abandoned_at_ms=1,text='',last_error='model_failed'
                            WHERE message_id='native-0'";
                store.execute_tag_sql_for_test(ends).unwrap();
                "UPDATE memory_capture_jobs SET abandoned_at_ms=NULL,text='A fact.',prepared_json='[]',last_error=NULL
                 WHERE message_id='native-0'"
            } else {
                "UPDATE memory_capture_jobs SET abandoned_at_ms=1,text='',last_error='model_failed'
                 WHERE message_id='native-1';
                 UPDATE memory_capture_jobs SET commit_seq=7,text='' WHERE message_id='native-2';
                 UPDATE memory_capture_jobs SET project='/other' WHERE message_id='native-3'"
            };
            drop(store);
            change_behind_the_pending_index(dir.path(), behind_the_index);
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let before = queue_as_it_stands(&store);
            let counted = store.unprepared_by_project("/project", "pi", false);
            let counted = counted.unwrap();
            let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
            let behind = queue_as_it_stands(&store);
            if is_hidden {
                assert_eq!((counted.count, counted.elsewhere), (4, 0));
                assert!(dropped.is_err(), "{dropped:?}");
                assert_eq!(behind, before);
            } else {
                let (count, elsewhere) = (1, 1);
                assert_eq!((counted.count, counted.elsewhere), (count, elsewhere));
                let waits = "SELECT rowid FROM memory_capture_jobs WHERE message_id='native-0'";
                let waits =
                    store.with_conn_for_test(|conn| conn.query_row(waits, [], |row| row.get(0)));
                assert_eq!(counted.through, waits.unwrap());
                let taken = DroppedCaptures {
                    count,
                    since: 0,
                    elsewhere,
                };
                assert_eq!(dropped.unwrap(), taken);
                assert_eq!(behind[1..], before[1..]);
                assert_ne!(behind[0], before[0]);
            }
        }
    }

    /// The index of the job ids lists two messages in each other's place. A drop of the first one, which alone was counted,
    /// takes that one and leaves the later one whole. Rejects a write that finds its row by the job's id alone.
    #[test]
    fn a_drop_takes_no_other_message_where_the_index_of_the_jobs_is_damaged() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let [first, later] = [0, 1].map(|index| {
            let source = numbered_source(index, "An unread project fact.");
            accepted(store.enqueue_memory_capture(source, 1).unwrap())
        });
        let bound = store.capture_row_for_test("/project", &first).rowid;
        drop(store);
        // The ids change places while the table has no key. Each connection reads the schema that the one before it left.
        for sql in [
            "PRAGMA writable_schema=ON;
             CREATE TABLE taken AS SELECT * FROM sqlite_schema
                 WHERE name IN ('memory_capture_jobs','sqlite_autoindex_memory_capture_jobs_1');
             DELETE FROM sqlite_schema WHERE name='sqlite_autoindex_memory_capture_jobs_1';
             UPDATE sqlite_schema SET sql=replace(sql,'PRIMARY KEY','') WHERE name='memory_capture_jobs';",
            &*format!(
                "UPDATE memory_capture_jobs SET job_id=iif(job_id='{first}','{later}','{first}')"
            ),
            "PRAGMA writable_schema=ON;
             UPDATE sqlite_schema SET sql=(SELECT sql FROM taken WHERE type='table') WHERE name='memory_capture_jobs';
             INSERT INTO sqlite_schema SELECT * FROM taken WHERE type='index';
             DROP TABLE taken;",
        ] {
            let behind_the_index = rusqlite::Connection::open(dir.path().join("memory.sqlite"));
            behind_the_index.unwrap().execute_batch(sql).unwrap();
        }
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let before = queue_as_it_stands(&store);
        let dropped = store.drop_unprepared_captures("/project", "pi", false, Some(bound), 2);
        assert_eq!(dropped.unwrap().count, 1);
        let behind = queue_as_it_stands(&store);
        assert!(behind[0].contains(CAPTURE_DROPPED), "{behind:?}");
        assert_eq!(behind[1], before[1]);
    }

    /// A message that the store keeps as it was, with no error, is not told as dropped: the drop fails and takes back what
    /// it wrote of the message ahead of it, which still waits with its typed time. So do the deletes of a project and of a
    /// session. Rejects a write that counts each row that it names, and one that forgets a time ahead of its commit.
    #[test]
    fn a_drop_that_changes_one_message_less_than_it_names_changes_none() {
        for (end, ends) in ENDS_OF_SEVERAL {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            for (index, typed_at_ms) in [(0, 5), (1, 7)] {
                let (source, beside) = (
                    numbered_source(index, "An unread fact."),
                    Default::default(),
                );
                let typed_at_ms = Some(typed_at_ms);
                let offered =
                    store.enqueue_memory_capture_fragment(source, beside, typed_at_ms, None, 10);
                let id = accepted(offered.unwrap());
                let row = store.capture_row_for_test("/project", &id);
                assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
                store.prepare_memory_capture(row, "[]").unwrap();
            }
            let audits = || -> i64 {
                let count = "SELECT COUNT(*) FROM scan_owner_copies";
                let read =
                    store.with_conn_for_test(|conn| conn.query_row(count, [], |row| row.get(0)));
                read.unwrap()
            };
            // One trigger alone, so a drop that deletes rows goes through and fails here.
            let change = if end == "session" { "DELETE" } else { "UPDATE" };
            let keeps = format!(
                "CREATE TRIGGER keeps BEFORE {change} ON memory_capture_jobs WHEN OLD.message_id='native-1'
                 BEGIN SELECT RAISE(IGNORE); END"
            );
            store.execute_tag_sql_for_test(&keeps).unwrap();
            let before = (queue_as_it_stands(&store), audits());
            assert!(before.1 > 0);
            assert!(!ends(&store), "{end}");
            assert_eq!((queue_as_it_stands(&store), audits()), before, "{end}");
            let waiting = store.pending_memory_captures("/project", "pi", 60).unwrap();
            let times: Vec<_> = (waiting.iter())
                .map(|job| (job.created_at_ms, job.said_at_ms))
                .collect();
            assert_eq!(times, [(10, Some(5)), (10, Some(7))], "{end}");
        }
    }

    /// An end of one message, and an expiry of two, clears a text and then fails at its audit. SQLite takes back the whole
    /// write, and the messages wait again with their typed times. Rejects an end that takes a time out ahead of its commit.
    #[test]
    fn an_end_that_fails_at_a_texts_audit_leaves_each_typed_time() {
        const EXPIRES_AT: i64 = CAPTURE_UNASKED_MAX_AGE_MS + 100;
        type End = (&'static str, fn(&MemoryStore, CaptureRow<'_>) -> bool);
        let ends: [End; 3] = [
            ("commit", |store, row| {
                store.prepare_memory_capture(row, "[]").unwrap();
                store.complete_memory_capture(row, 7).is_ok()
            }),
            ("failure", |store, row| {
                let fails = || store.fail_memory_capture(row, "model_failed", 0, true, 60);
                (0..MAX_CAPTURE_ATTEMPTS).all(|_| fails().is_ok())
            }),
            ("expiry", |store, _| {
                store.sweep_memory_captures(EXPIRES_AT).unwrap();
                let behind = EXPIRES_AT + CAPTURE_PRUNE_INTERVAL_MS;
                store.sweep_memory_captures(behind).is_ok()
            }),
        ];
        for (end, ends) in ends {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let [first, second] = [(0, 5), (1, 7)].map(|(index, typed_at_ms)| {
                let (source, beside) = (numbered_source(index, "A fact."), Default::default());
                let typed_at_ms = Some(typed_at_ms);
                let offered =
                    store.enqueue_memory_capture_fragment(source, beside, typed_at_ms, None, 10);
                accepted(offered.unwrap())
            });
            let keeps = "CREATE TRIGGER keeps BEFORE DELETE ON scan_domain_owners
                         BEGIN SELECT RAISE(ABORT,'kept'); END";
            store.execute_tag_sql_for_test(keeps).unwrap();
            assert!(
                !ends(&store, store.capture_row_for_test("/project", &first)),
                "{end}"
            );
            let times = HashMap::from([(first, 5), (second, 7)]);
            assert_eq!(*store.said_times(), times, "{end}");
        }
    }

    /// The job id of a damaged row reads as no text. One such row waits under another person, with a plan, one in another
    /// project and, behind the question, one in the queue itself: the counts name what each of them named, and the drop takes
    /// the message that was counted and leaves these as they are. A drop that is to take such a row fails and writes nothing.
    /// Rejects a scan that reads the id of a row that it only counts, and a drop that passes over one that it cannot read.
    #[test]
    fn a_row_without_a_readable_id_fails_the_drop_that_takes_it_and_no_other() {
        for damaged_id in ["NULL", "CAST(message_id AS BLOB)"] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let offer = |project: &str, message_id: &str| {
                let source = CaptureSource {
                    project,
                    session_id: project,
                    message_id,
                    ..source("An unread project fact.")
                };
                accepted(store.enqueue_memory_capture(source, 1).unwrap())
            };
            let damage = |message_id: &str| {
                let sql = format!(
                    "UPDATE memory_capture_jobs SET job_id={damaged_id} WHERE message_id='{message_id}'"
                );
                store.execute_tag_sql_for_test(&sql).unwrap();
            };
            let waits = |every_project| {
                let waiting = store.unprepared_by_project("/project", "pi", every_project);
                let waiting = waiting.unwrap();
                (waiting.count, waiting.elsewhere)
            };
            let drops =
                |through| store.drop_unprepared_captures("/project", "pi", false, through, 2);
            let counted = offer("/project", "counted");
            let counted = store.capture_row_for_test("/project", &counted).rowid;
            let planned = offer("/project:principal:a", "hers");
            let planned = store.capture_row_for_test("/project:principal:a", &planned);
            assert!(store.begin_memory_capture_attempt(planned, 0).unwrap());
            store.prepare_memory_capture(planned, "[]").unwrap();
            offer("/other", "elsewhere");
            damage("hers");
            damage("elsewhere");
            assert_eq!(
                [waits(false), waits(true)],
                [(1, 1), (2, 0)],
                "{damaged_id}"
            );

            offer("/project", "behind");
            damage("behind");
            let before = queue_as_it_stands(&store);
            let taken = DroppedCaptures {
                count: 1,
                since: 1,
                elsewhere: 1,
            };
            assert_eq!(drops(Some(counted)).unwrap(), taken, "{damaged_id}");
            let behind = queue_as_it_stands(&store);
            assert!(behind[0].contains(CAPTURE_DROPPED), "{behind:?}");
            assert_eq!(behind[1..], before[1..], "{damaged_id}");

            assert_eq!(waits(false), (1, 1), "{damaged_id}");
            assert!(drops(None).is_err(), "{damaged_id}");
            assert_eq!(queue_as_it_stands(&store), behind, "{damaged_id}");
        }
    }

    /// A restore takes what was first queued at the archive's time or later, of each principal and with a frozen plan too,
    /// and what a harness offered again meanwhile counts from its first time. Rejects a restore that leaves a message of
    /// the archive's own millisecond, one that takes the project's own queue alone or a source that has its outcome, and a
    /// status that counts what it took as failed.
    #[test]
    fn a_restored_projects_sources_are_kept_where_they_waited_at_the_archive() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |project: &str, message_id: &str, at_ms: i64| {
            let source = CaptureSource {
                project,
                session_id: project,
                message_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, at_ms).unwrap())
        };
        let queues = ["/project", "/project:principal:a", "/projects"];
        for project in queues {
            offer(project, "waited", 9);
            let planned = offer(project, "inside", 10);
            let row = store.capture_row_for_test(project, &planned);
            store.begin_memory_capture_attempt(row, 0).unwrap();
            store.prepare_memory_capture(row, "[]").unwrap();
            offer(project, "waited", 11);
        }
        // Two of the same time that wait no more: one gave its memory, and one expired.
        let done = offer("/project", "done", 10);
        let row = store.capture_row_for_test("/project", &done);
        store.prepare_memory_capture(row, "[]").unwrap();
        assert!(store.complete_memory_capture(row, 7).unwrap());
        offer("/project", "expired", 10);
        let expire =
            "UPDATE memory_capture_jobs SET abandoned_at_ms=11,text='',last_error='source_expired'
                      WHERE project='/project' AND message_id='expired'";
        store.execute_tag_sql_for_test(expire).unwrap();
        let outcomes = || {
            let sql = "SELECT json_group_array(json_array(message_id,commit_seq,abandoned_at_ms,last_error))
                       FROM memory_capture_jobs WHERE message_id IN ('done','expired')";
            let read = store.with_conn_for_test(|conn| conn.query_row(sql, [], |row| row.get(0)));
            read.unwrap()
        };
        let before: String = outcomes();
        let act = OperatorAct::Restore { archived_at_ms: 10 };
        let restore = || {
            let deadline = Instant::now() + Duration::from_secs(60);
            store.abandon_captures_of_project("/project", act, 12, deadline, &|| false)
        };
        assert!(restore().unwrap());
        assert!(!restore().unwrap());
        let status = |project: &str| {
            let status = store.memory_capture_status(project).unwrap();
            [
                status.pending,
                status.prepared,
                status.completed,
                status.failed,
            ]
        };
        let expected = [[1, 0, 1, 1], [1, 0, 0, 0], [2, 1, 0, 0]];
        assert_eq!(queues.map(status), expected);
        assert_eq!(outcomes(), before);
        // Each of the two rows keeps its identity, under the restore's own word and without its text and plan.
        let ended = "SELECT COUNT(*) FROM memory_capture_jobs WHERE message_id='inside' AND text='' AND
                     prepared_json IS NULL AND abandoned_at_ms=12 AND last_error='project_restored'";
        let ended: i64 = store
            .with_conn_for_test(|conn| conn.query_row(ended, [], |row| row.get(0)))
            .unwrap();
        assert_eq!(ended, 2);
        offer("/project", "inside", 13);
        assert_eq!(status("/project"), expected[0]);
        let waits = store.pending_memory_captures("/project", "pi", 12).unwrap();
        let waits: Vec<_> = waits.iter().map(|job| job.message_id.as_str()).collect();
        assert_eq!(waits, ["waited"]);
        assert_eq!(store.take_given_up_captures(12, false), None);
    }

    /// The rows say what waits and since when, and no index. A row that the pending index lists under a time ahead of the
    /// archive, one that it does not list, and one that the project's index lists as finished are found, and since the entry
    /// does not fit its row the restore fails and changes nothing. Rejects an act that trusts either index: it ends well,
    /// and the message keeps its text and can be handed out behind it.
    #[test]
    fn a_restore_ends_well_over_no_row_that_a_damaged_index_hides() {
        let listed_earlier =
            "UPDATE memory_capture_jobs SET created_at_ms=10 WHERE message_id='hidden'";
        let waits_again =
            "UPDATE memory_capture_jobs SET abandoned_at_ms=NULL,last_error=NULL,text='A fact.',
                           created_at_ms=10 WHERE message_id='hidden'";
        for (index, hidden) in [
            ("idx_memory_capture_pending", listed_earlier),
            ("idx_memory_capture_pending", waits_again),
            ("idx_memory_capture_project", waits_again),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            for (message_id, at_ms) in [("inside", 10), ("hidden", 9)] {
                let source = CaptureSource {
                    message_id,
                    ..source("An unread project fact.")
                };
                accepted(store.enqueue_memory_capture(source, at_ms).unwrap());
            }
            if hidden.contains("abandoned_at_ms") {
                let ends = "UPDATE memory_capture_jobs SET abandoned_at_ms=9,text='',last_error='model_failed'
                            WHERE message_id='hidden'";
                store.execute_tag_sql_for_test(ends).unwrap();
            }
            drop(store);
            change_behind_an_index(dir.path(), index, hidden);
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let deadline = Instant::now() + Duration::from_secs(60);
            let act = OperatorAct::Restore { archived_at_ms: 10 };
            let project = source("").project;
            let restored = store.abandon_captures_of_project(project, act, 12, deadline, &|| false);
            assert!(restored.is_err(), "{index}: {hidden}");
            let waits = "SELECT COUNT(*) FROM memory_capture_jobs NOT INDEXED
                         WHERE abandoned_at_ms IS NULL AND text<>''";
            let waits: i64 = store
                .with_conn_for_test(|conn| conn.query_row(waits, [], |row| row.get(0)))
                .unwrap();
            assert_eq!(waits, 2, "{index}: {hidden}");
        }
    }

    /// A delete takes each source that waits, whatever its row gives for a time. Rejects one that compares the time.
    #[test]
    fn a_delete_asks_no_source_for_its_time() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        accepted(store.enqueue_memory_capture(source("A fact."), 9).unwrap());
        let odd = "UPDATE memory_capture_jobs SET created_at_ms=-1e300";
        store.execute_tag_sql_for_test(odd).unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        let (project, act) = (source("").project, OperatorAct::Delete);
        let deleted = store.abandon_captures_of_project(project, act, 12, deadline, &|| false);
        assert!(deleted.unwrap());
        assert_eq!(store.memory_capture_status(project).unwrap().pending, 0);
    }

    /// A delete of a project takes what waits in it, of both harnesses, with a frozen plan and without, and nothing
    /// of another project. No row it ended counts as failed, where one that expired does; the message offered again
    /// is a replay. It waits for a claim that is about to hand a source out, and a wait for that claim or for another
    /// writer that its caller stops writes nothing.
    #[test]
    fn a_deleted_projects_sources_lose_text_and_plan_and_count_as_neither() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |project: &str, harness: &str, message_id: &str| {
            let source = CaptureSource {
                project,
                harness,
                session_id: &format!("{project}-{harness}"),
                message_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, 1).unwrap())
        };
        let ours = [
            offer("/project", "pi", "bare"),
            offer("/project", "pi", "planned"),
            offer("/project", "opencode", "bare"),
        ];
        let theirs = offer("/other", "pi", "planned");
        for (project, job) in [("/project", &ours[1]), ("/other", &theirs)] {
            let row = store.capture_row_for_test(project, job);
            store.begin_memory_capture_attempt(row, 0).unwrap();
            assert_eq!(
                store.prepare_memory_capture(row, "[]").unwrap().as_deref(),
                Some("[]")
            );
        }
        let status = |project: &str| {
            let status = store.memory_capture_status(project).unwrap();
            [
                status.pending,
                status.prepared,
                status.completed,
                status.failed,
            ]
        };
        assert_eq!(
            [status("/project"), status("/other")],
            [[3, 1, 0, 0], [1, 1, 0, 0]]
        );
        let abandon = |within_ms: u64, stopped: bool| {
            let deadline = Instant::now() + Duration::from_millis(within_ms);
            store.abandon_captures_of_project("/project", OperatorAct::Delete, 5, deadline, &|| {
                stopped
            })
        };
        let file = "SELECT file FROM pragma_database_list";
        let file: String = store
            .with_conn_for_test(|conn| conn.query_row(file, [], |row| row.get(0)))
            .unwrap();
        let writer = rusqlite::Connection::open(file).unwrap();
        writer.execute_batch("BEGIN IMMEDIATE").unwrap();
        assert!(abandon(100, false).is_err());
        writer.execute_batch("ROLLBACK").unwrap();
        let held = store.hold_unread_captures();
        assert!(abandon(20, false).is_err() && abandon(60_000, true).is_err());
        std::thread::scope(|scope| {
            let leaving = scope.spawn(|| abandon(60_000, false));
            std::thread::sleep(Duration::from_millis(200));
            assert!(!leaving.is_finished(), "a claim holds what waits");
            drop(held);
            assert!(leaving.join().unwrap().unwrap());
        });
        assert_eq!(
            [status("/project"), status("/other")],
            [[0; 4], [1, 1, 0, 0]]
        );
        let ended = "SELECT COUNT(*) FROM memory_capture_jobs WHERE project='/project' AND text=''
                     AND prepared_json IS NULL AND abandoned_at_ms=5 AND last_error='project_deleted'";
        let ended: i64 = store
            .with_conn_for_test(|conn| conn.query_row(ended, [], |row| row.get(0)))
            .unwrap();
        assert_eq!(ended, 3);
        // The delete truncates the log itself. Where a reader holds that off, the daemon's pass does it.
        assert!(truncates(&store));
        for is_unattended in [false, true] {
            assert_eq!(store.take_given_up_captures(10, is_unattended), None);
        }
        assert_eq!(offer("/project", "pi", "bare"), ours[0]);
        assert_eq!(status("/project"), [0; 4]);
        // A source that waits and failed counts as both, whatever code its failure has.
        let later = offer("/project", "pi", "later");
        let row = store.capture_row_for_test("/project", &later);
        store
            .fail_memory_capture(row, "project_deleted", 0, false, 5)
            .unwrap();
        assert_eq!(status("/project"), [1, 0, 0, 1]);
        let expired =
            "UPDATE memory_capture_jobs SET last_error='source_expired' WHERE project='/project'";
        store.execute_tag_sql_for_test(expired).unwrap();
        assert_eq!(status("/project"), [1, 0, 0, 4]);
    }

    /// 1,024 sources fill the project's queue. The last row is the oldest, the
    /// harnesses alternate, and every third source failed and carries a retry stamp,
    /// a minute past the last prune, which the expiry does not read. No harness asks for
    /// them, so all are past their 30 days. A prune drops the 256 oldest and leaves the
    /// rest to the next one.
    #[test]
    fn a_prune_expires_the_256_oldest_sources_and_the_enqueue_takes_a_freed_place() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let now = 2_000 + CAPTURE_UNASKED_MAX_AGE_MS;
        let last_prune = now + 2 * HOUR_MS;
        let retry_at = last_prune + 60_000;
        store
            .execute_tag_sql_for_test(&format!(
                "WITH RECURSIVE n(at) AS (SELECT 1024 UNION ALL SELECT at-1 FROM n WHERE at>1)
                 INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms,attempts,last_error,retry_at_ms)
                 SELECT 'job-'||at,'/project',iif(at%2,'pi','opencode'),'other','native-'||at,'user','A project fact.',at,
                        iif(at%3,0,1),iif(at%3,NULL,'provider_unavailable'),iif(at%3,0,{retry_at}) FROM n"
            ))
            .unwrap();
        let offer = |message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                message_id,
                ..source("A later project fact.")
            };
            store.enqueue_memory_capture(source, now_ms).unwrap()
        };
        // The age of the oldest source that waits, and how many wait.
        let waiting = || -> (i64, i64) {
            store
                .with_conn_for_test(|conn| {
                    conn.query_row(
                        "SELECT MIN(created_at_ms),COUNT(*) FROM memory_capture_jobs WHERE abandoned_at_ms IS NULL AND session_id='other'",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                })
                .unwrap()
        };
        assert_eq!(offer("later-1", now), CaptureEnqueue::Full);
        assert_eq!(waiting(), (1, 1024));
        accepted(offer("later-2", now + HOUR_MS));
        assert_eq!(waiting(), (257, 768));
        accepted(offer("later-3", now + HOUR_MS + 1));
        assert_eq!(waiting(), (257, 768));
        accepted(offer("later-4", last_prune));
        assert_eq!(waiting(), (513, 512));
        // The odd rows are of the queue that enqueued, though nobody has asked it, and the even ones of the other harness.
        let told = store.take_given_up_captures(last_prune, false).unwrap();
        assert_eq!((told.sources, told.elsewhere), (512, 256));

        // A sweep holds both queues to one batch, once they were asked for an hour, and takes the hour from an enqueue.
        for harness in CAPTURE_HARNESSES {
            store
                .pending_memory_captures("/project", harness, last_prune)
                .unwrap();
        }
        let swept_at = last_prune + HOUR_MS;
        assert_eq!(store.sweep_memory_captures(swept_at).unwrap(), 256);
        assert_eq!(waiting(), (769, 256));
        accepted(offer("later-5", swept_at + 1));
        assert_eq!(waiting(), (769, 256));
    }

    /// A claim holds what waits unread while it hands a source to a model. The user's drop and the deletion of the
    /// session wait for it. An enqueue does not: its own message is stored, and what it would have expired goes with
    /// the next one.
    #[test]
    fn no_source_leaves_the_queue_unread_while_a_claim_holds_it() {
        type Leaves = fn(&MemoryStore);
        let offer = |store: &MemoryStore, session_id: &str, message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                session_id,
                message_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, now_ms).unwrap())
        };
        let drops: Leaves = |store| {
            let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
            assert_eq!(dropped.unwrap().count, 1);
        };
        let deletes: Leaves = |store| {
            store.delete_session("read-last", "/project").unwrap();
        };
        for (case, leaves) in [("drop", drops), ("deletion", deletes)] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let job = offer(&store, "read-last", "u1", 1);
            let row = store.capture_row_for_test("/project", &job);
            let awaits = || store.memory_capture_awaits_extraction(row).unwrap();
            let held = store.hold_unread_captures();
            std::thread::scope(|scope| {
                let leaving = scope.spawn(|| leaves(&store));
                std::thread::sleep(std::time::Duration::from_millis(200));
                let waited = awaits();
                drop(held);
                leaving.join().unwrap();
                assert!(waited, "{case}: it left the queue under the claim");
            });
            assert!(!awaits(), "{case}: it leaves behind the claim");
        }

        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let job = offer(&store, "read-last", "u1", 1);
        let row = store.capture_row_for_test("/project", &job);
        let awaits = || store.memory_capture_awaits_extraction(row).unwrap();
        // The clock moved by a week, so this one expires nothing.
        offer(&store, "other", "in-a-week", 2 + WEEK_MS);
        asks(&store, "/project", 2 + WEEK_MS);
        let held = store.hold_unread_captures();
        let expires_at = 2 + WEEK_MS + HOUR_MS;
        assert_eq!(store.sweep_memory_captures(expires_at).unwrap(), 0);
        let job = offer(&store, "other", "beside-the-claim", expires_at);
        let beside = store.capture_row_for_test("/project", &job);
        assert!(store.memory_capture_awaits_extraction(beside).unwrap());
        assert!(awaits(), "expiry: it left the queue under the claim");
        drop(held);
        offer(&store, "other", "behind-the-claim", expires_at + 1);
        assert!(!awaits(), "expiry: the next enqueue takes it out");
    }

    /// An enqueue holds to the seven days its own queue alone, also where another one was asked for an hour. It takes the
    /// hour's prune from the sweep, and the sweep of the next hour ends what that other queue still holds. The hour of a queue
    /// runs from its first request, however late the last one is.
    #[test]
    fn an_enqueue_and_a_sweep_share_the_hours_prune() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |project: &str, message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                project,
                session_id: project,
                message_id,
                ..source("An unread project fact.")
            };
            let job = accepted(store.enqueue_memory_capture(source, now_ms).unwrap());
            store.capture_row_for_test(project, &job).rowid
        };
        let expired = || -> Vec<i64> {
            store
                .with_conn_for_test(|conn| {
                    conn.prepare("SELECT rowid FROM memory_capture_jobs WHERE last_error='source_expired' ORDER BY rowid")?
                        .query_map([], |row| row.get(0))?
                        .collect()
                })
                .unwrap()
        };
        let sweep = |now_ms: i64| store.sweep_memory_captures(now_ms).unwrap();
        // A name that JSON has to escape. The daemon's own are hexadecimal.
        const OTHER: &str = "/other \"caf\u{e9}\" \\";
        let own = offer("/project", "waits", 1);
        let other = offer(OTHER, "waits", 1);
        let frozen = offer(OTHER, "has a plan", 1);
        store
            .execute_tag_sql_for_test(&format!(
                "UPDATE memory_capture_jobs SET prepared_json='[]' WHERE rowid={frozen}"
            ))
            .unwrap();
        let start = 8 * DAY_MS;
        assert_eq!(sweep(start), 0, "the clock moved by eight days");
        asks(&store, "/project", start);
        asks(&store, OTHER, start);
        asks(&store, "/project", start + HOUR_MS - 1);
        let later = offer("/project", "an hour on", start + HOUR_MS);
        assert_eq!(expired(), [own]);
        assert_eq!(sweep(start + HOUR_MS), 0, "the enqueue took this hour");
        assert_eq!(expired(), [own]);
        asks(&store, OTHER, start + 2 * HOUR_MS - 1);
        assert_eq!(sweep(start + 2 * HOUR_MS), 1);
        assert_eq!(expired(), [own, other]);

        // A sweep deletes finished rows too: at the reading before, the first identity was past its 30 days and the second
        // stood at exactly 30. It expires the message that came an hour on, which nobody asked for in 30 days, and leaves
        // the one with a plan.
        let a_month_on = start + 2 * HOUR_MS + CAPTURE_REPLAY_RETENTION_MS;
        assert_eq!(sweep(a_month_on), 0, "the clock moved by 30 days");
        assert_eq!(sweep(a_month_on + HOUR_MS), 2);
        assert_eq!(expired(), [other, later]);
    }

    #[test]
    fn a_prune_expires_sources_only_after_a_step_the_clock_can_have_run() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let start = 100 * HOUR_MS;
        for (now_ms, expires, why) in [
            (start, Some(false), "the first prune has one reading alone"),
            (start + HOUR_MS - 1, None, "the interval has not passed"),
            (start - HOUR_MS + 1, None, "nor by a clock set back by less"),
            (start + HOUR_MS, Some(true), "one interval"),
            (start + 3 * HOUR_MS, Some(true), "the longest step"),
            (start + 5 * HOUR_MS + 1, Some(false), "a longer step"),
            (start + 6 * HOUR_MS + 1, Some(true), "one interval after it"),
            (start, Some(false), "a clock set back"),
            (start + HOUR_MS, Some(true), "one interval after that"),
            (start, Some(false), "a clock set back by one interval"),
            (start - HOUR_MS / 2, None, "a clock set back by half of one"),
            (
                start + HOUR_MS / 2,
                None,
                "one from there, half from `start`",
            ),
            (start + HOUR_MS, Some(true), "one from `start`"),
        ] {
            let prune = store.claim_capture_prune(now_ms);
            assert_eq!(prune.map(CapturePrune::expires), expires, "{why}");
        }
    }

    /// The clock stands a year ahead at one enqueue, still does an hour less at the next,
    /// and is then put right.
    #[test]
    fn a_clock_that_was_ahead_at_one_enqueue_drops_no_source() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                message_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, now_ms).unwrap())
        };
        let waiting = offer("native-1", 1);
        let waiting = store.capture_row_for_test("/project", &waiting);
        for (message_id, now_ms) in [
            ("ahead", 52 * WEEK_MS),
            ("still-ahead", 52 * WEEK_MS - HOUR_MS),
            ("native-2", 60_000),
            ("native-3", 60_000 + HOUR_MS),
        ] {
            offer(message_id, now_ms);
            assert!(
                store.memory_capture_awaits_extraction(waiting).unwrap(),
                "{message_id}"
            );
        }
    }

    /// Each road on which a message is given up counts it, behind its commit. The number is given
    /// out twice, and at most once a day; what is given up in between waits for the next call.
    #[test]
    fn what_is_given_up_is_counted_on_each_road_and_told_once_a_day_at_most() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                message_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, now_ms).unwrap())
        };
        offer("expires", 1);
        offer("waits", 1 + WEEK_MS);
        asks(&store, "/project", 1 + WEEK_MS);
        let told = |now_ms| {
            let given_up = store.take_given_up_captures(now_ms, false)?;
            assert_eq!(given_up.unopened, 0, "no session was kept from a source");
            Some(given_up.sources)
        };
        assert_eq!(told(1 + WEEK_MS), None);
        offer("prunes", 1 + WEEK_MS + HOUR_MS);

        let now = 3 * WEEK_MS;
        let dispatched = |message_id: &str, dispatches: u32| {
            let id = offer(message_id, now);
            let row = store.capture_row_for_test("/project", &id);
            for dispatch in 1..dispatches {
                assert_eq!(conflict(&store, row, dispatch), CaptureRefusal::Retried);
            }
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            store.prepare_memory_capture(row, "[]").unwrap();
            id
        };
        let fail = |message_id: &str, failures: u32| {
            let id = offer(message_id, now);
            let row = store.capture_row_for_test("/project", &id);
            for _ in 0..failures {
                store
                    .fail_memory_capture(row, "model_failed", 0, true, now)
                    .unwrap();
            }
        };
        fail("is tried again", MAX_CAPTURE_ATTEMPTS - 1);
        fail("fails", MAX_CAPTURE_ATTEMPTS);
        let last = ("[]", MAX_CAPTURE_ATTEMPTS);
        let conflicts = dispatched("conflicts", MAX_CAPTURE_ATTEMPTS);
        let row = store.capture_row_for_test("/project", &conflicts);
        assert_eq!(
            store
                .retry_memory_capture_reconciliation(row, last, 0, now)
                .unwrap(),
            CaptureRefusal::Abandoned
        );
        let refused = dispatched("is refused", MAX_CAPTURE_ATTEMPTS);
        let row = store.capture_row_for_test("/project", &refused);
        assert_eq!(
            store
                .refuse_memory_capture_commit(row, last, "kernel_write_refused", 0, now)
                .unwrap(),
            CaptureRefusal::Abandoned
        );
        assert_eq!(told(now), Some(4));

        let day = GIVEN_UP_NOTICE_INTERVAL_MS;
        assert_eq!(told(now + day), Some(4), "the terminal can have closed");
        assert_eq!(told(now + 2 * day), None);
        fail("fails within the day", MAX_CAPTURE_ATTEMPTS);
        fail("fails within the day too", MAX_CAPTURE_ATTEMPTS);
        assert_eq!(told(now + 2 * day - 1), None);
        assert_eq!(told(now + 2 * day), Some(6));
        fail("fails behind a clock that went back", MAX_CAPTURE_ATTEMPTS);
        assert_eq!(told(now), Some(7));
    }

    /// A run of a script has a log and no user. What it was answered with alone is not told in the next log again, and a user
    /// is still told of it, whatever the order of the two.
    #[test]
    fn what_a_log_was_told_waits_on_for_a_user() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let fails = |message_id: &str| {
            let source = CaptureSource {
                message_id,
                ..source("An unread project fact.")
            };
            let id = accepted(store.enqueue_memory_capture(source, 1).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            for _ in 0..MAX_CAPTURE_ATTEMPTS {
                store
                    .fail_memory_capture(row, "model_failed", 0, true, 1)
                    .unwrap();
            }
        };
        let told = |now_ms, is_unattended| {
            let told = store.take_given_up_captures(now_ms, is_unattended)?;
            Some(told.sources)
        };
        let day = GIVEN_UP_NOTICE_INTERVAL_MS;
        let (log, user) = (true, false);
        fails("first");
        assert_eq!(told(1, log), Some(1));
        assert_eq!(told(1 + 2 * day, log), None, "no log has it twice");
        fails("second");
        assert_eq!(told(day, log), None, "one a day for the logs");
        assert_eq!(told(1 + day, log), Some(2));
        assert_eq!(told(1 + day, user), Some(2));
        fails("third");
        fails("fourth");
        assert_eq!(told(1 + 2 * day, user), Some(4));
        assert_eq!(told(1 + 3 * day, log), None, "a user has read of them");
        assert_eq!(told(1 + 3 * day, user), Some(4));
        assert_eq!(told(1 + 4 * day, user), None);
    }

    /// A status reads what was given up for a week behind the last loss and the last word on it to a user, also from the
    /// store that the next daemon opens, and for as long as no user was told.
    #[test]
    fn what_was_given_up_is_kept_for_a_week_once_a_user_was_told_of_it() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = MemoryStore::open_for_test(dir.path(), "capture");
        let fails = |store: &MemoryStore, message_id: &str, now_ms: i64| {
            let source = CaptureSource {
                message_id,
                ..source("An unread project fact.")
            };
            let id = accepted(store.enqueue_memory_capture(source, now_ms).unwrap());
            let row = store.capture_row_for_test("/project", &id);
            for _ in 0..MAX_CAPTURE_ATTEMPTS {
                store
                    .fail_memory_capture(row, "model_failed", 0, true, now_ms)
                    .unwrap();
            }
        };
        let times = |kept: Option<ToldGivenUp>| {
            kept.map(|kept| (kept.sources, kept.first_at_ms, kept.last_at_ms))
        };
        let kept = |store: &MemoryStore, now_ms| times(store.kept_given_up_captures(now_ms));
        // A store opens at the host's time, so each loss lies in the past.
        let third = crate::current_time_ms() - HOUR_MS;
        let second = third - DAY_MS;
        let back = second - WEEK_MS;
        let first = back - 20 * DAY_MS;
        assert_eq!(kept(&store, first), None);
        fails(&store, "first", first);
        let one = Some((1, first, first));
        assert_eq!(kept(&store, first), one);
        assert!(store.take_given_up_captures(first + 1, true).is_some());
        assert_eq!(kept(&store, back), one, "a log is no user");
        assert_eq!(times(store.take_given_up_captures(back, false)), one);
        assert_eq!(kept(&store, second - 1), one);
        assert_eq!(kept(&store, second), None);

        fails(&store, "second", second);
        fails(&store, "third", third);
        let both = Some((2, second, third));
        assert_eq!(kept(&store, third), both, "the first is over");

        drop(store);
        store = MemoryStore::open_for_test(dir.path(), "capture");
        let end = third + WEEK_MS;
        assert_eq!(kept(&store, end - 1), both, "it is over here too");
        for is_unattended in [false, true] {
            let told = store.take_given_up_captures(end - 1, is_unattended);
            assert_eq!(told, None, "an earlier daemon may have told it");
        }
        assert_eq!(kept(&store, end), None);
        let set_back = second - DAY_MS;
        fails(&store, "fourth", set_back);
        assert_eq!(
            times(store.take_given_up_captures(set_back, false)),
            Some((3, set_back, third)),
            "the clock was set back: the smallest and the greatest time"
        );
    }

    /// Where a session gets no source of another one that waited at the opening of the store, such a source can expire
    /// though a model was there to read it. It is named as one that waited for its session, unless that one has asked.
    #[test]
    fn what_expired_for_a_session_that_did_not_ask_is_counted_apart() {
        for (askers, unopened) in [
            (&[][..], 0),
            (&[("opencode", "new")][..], 0),
            (&[("pi", "new")][..], 2),
            (&[("pi", "new"), ("pi", "first")][..], 1),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let offer = |session_id: &str, now_ms: i64| {
                let source = CaptureSource {
                    session_id,
                    ..source("An unread project fact.")
                };
                store.enqueue_memory_capture(source, now_ms).unwrap();
            };
            offer("first", 1);
            offer("second", 1);
            store.restart_memory_capture_for_test();
            offer("came since", 2);
            for &(harness, session) in askers {
                let pending =
                    store.pending_memory_captures_for("/project", harness, 3, Some(session));
                let own = pending
                    .unwrap()
                    .iter()
                    .filter(|job| job.session_id == "first")
                    .count();
                assert_eq!(own, usize::from(session == "first"), "{askers:?}");
            }
            let waits = |session| store.unprepared_for("/project", "pi", session).unwrap();
            assert_eq!(waits(Some("first")), (3, Some(1), 1));
            assert_eq!(waits(Some("new")), (3, Some(1), 2));
            assert_eq!(waits(None), (3, Some(1), 0));

            let expires = 2 + WEEK_MS + HOUR_MS;
            offer("prunes", expires - HOUR_MS);
            asks(&store, "/project", expires - HOUR_MS);
            offer("prunes too", expires);
            // One answer takes both numbers, so none is left that day for another harness that asks beside it.
            let told = ToldGivenUp {
                sources: 3,
                first_at_ms: expires,
                last_at_ms: expires,
                unopened,
                elsewhere: 0,
            };
            let day = GIVEN_UP_NOTICE_INTERVAL_MS;
            for (at_ms, told) in [
                (expires, Some(told)),
                (expires, None),
                (expires + day, Some(told)),
                (expires + 2 * day, None),
            ] {
                assert_eq!(
                    store.take_given_up_captures(at_ms, false),
                    told,
                    "{askers:?}"
                );
            }
        }
    }

    /// A session that gets of what waited at the opening its own sources alone comes back for these, for a frozen plan of
    /// any session and for what came since. Nothing of another harness is among it.
    #[test]
    fn what_a_session_can_get_is_told_from_what_waits_for_others() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |harness: &str, session_id: &str| {
            let source = CaptureSource {
                harness,
                session_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, 1).unwrap())
        };
        let first = offer("pi", "first");
        offer("opencode", "other");
        store.restart_memory_capture_for_test();
        let waits_for = |harness: &str, session: Option<&str>| {
            let waits = store.memory_capture_waits_for("/project", harness, session);
            waits.unwrap()
        };
        let waits = |harness: &str, session: &str| waits_for(harness, Some(session));
        assert!(waits_for("pi", None) && waits_for("opencode", None));
        assert!(!waits_for("cli", None), "nothing waits for this harness");
        let row = store.capture_row_for_test("/project", &first);
        store.begin_memory_capture_attempt(row, i64::MAX).unwrap();
        assert!(waits("pi", "first"), "it is not due and waits all the same");
        assert!(waits("opencode", "other"));
        assert!(!waits("pi", "new"));
        assert!(!waits("opencode", "new"));

        store.prepare_memory_capture(row, "[]").unwrap();
        assert!(waits("pi", "new"), "a frozen plan is of any session");
        assert!(!waits("opencode", "new"));
        offer("opencode", "came since");
        assert!(waits("opencode", "new"));
    }

    /// A session of a contract host gets none of another one's sources, also of those that came since the store was opened,
    /// from each read that names it. A frozen plan is of any session.
    #[test]
    fn a_contract_hosts_session_gets_its_own_sources_alone() {
        let harness = OBSERVATIONAL_CAPTURE_HARNESS;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |session_id: &str| {
            let source = CaptureSource {
                harness,
                session_id,
                ..source("An unread project fact.")
            };
            accepted(store.enqueue_memory_capture(source, 1).unwrap())
        };
        let assert_gets = |sessions: &[&str]| {
            let own = Some("own");
            let window = store.pending_memory_captures_for("/project", harness, 1, own);
            let window = window.unwrap();
            let read: Vec<_> = window.iter().map(|job| job.session_id.as_str()).collect();
            assert_eq!(read, sessions);
            let ripe = store.ripe_memory_capture_sources_behind("/project", harness, 1, own, 0);
            let unread = window.iter().filter(|job| job.prepared.is_none()).count();
            assert_eq!(ripe.unwrap().len(), unread);
            let waits = store.memory_capture_waits_for("/project", harness, own);
            assert_eq!(waits.unwrap(), !sessions.is_empty());
        };
        let other = offer("other");
        assert_gets(&[]);
        let of_others = store.unprepared_for("/project", harness, Some("own"));
        assert_eq!(of_others.unwrap(), (1, Some(1), 1));
        offer("own");
        assert_gets(&["own"]);
        let of_others = store.unprepared_for("/project", harness, Some("own"));
        assert_eq!(of_others.unwrap(), (2, Some(1), 1));
        let row = store.capture_row_for_test("/project", &other);
        store.begin_memory_capture_attempt(row, 0).unwrap();
        store.prepare_memory_capture(row, "[]").unwrap();
        assert_gets(&["other", "own"]);
    }

    #[test]
    fn a_prune_logs_what_it_did_and_ignores_a_standard_error_that_is_gone() {
        struct Gone;
        impl Write for Gone {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let on_time = CapturePrune {
            step_ms: Some(HOUR_MS),
        };
        let jumped = CapturePrune {
            step_ms: Some(50 * HOUR_MS),
        };
        on_time.log(&mut Gone, 3);
        jumped.log(&mut Gone, 0);

        let mut written = Vec::new();
        on_time.log(&mut written, 0);
        on_time.log(&mut written, 3);
        jumped.log(&mut written, 0);
        let written = String::from_utf8(written).unwrap();
        let lines: Vec<&str> = written.lines().collect();
        assert_eq!(lines.len(), 2, "{written}");
        assert!(lines[0].contains(" 3 captured turns "), "{written}");
        assert!(lines[1].contains(" 3000 minutes "), "{written}");
    }

    /// A lease outlives its row: the session is deleted and the same message is
    /// offered again, which gives the new row the old job id. The old row was queued
    /// before this process opened the store. When it was the newest of the table, its
    /// rowid is the one SQLite would give the new row, behind the mark of the deletion,
    /// which takes the number of a further row that went.
    #[test]
    fn a_write_for_a_deleted_row_leaves_the_row_that_took_its_job_id() {
        for newest in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let descriptor = MemoryStore::test_descriptor(dir.path(), "capture");
            let store = MemoryStore::open(&descriptor).unwrap();
            let offer = |store: &MemoryStore, session_id: &str, now_ms: i64| {
                let source = CaptureSource {
                    session_id,
                    ..source("Keep this project fact.")
                };
                accepted(store.enqueue_memory_capture(source, now_ms).unwrap())
            };
            let ahead = CaptureSource {
                message_id: "ahead",
                ..source("Keep this project fact.")
            };
            accepted(store.enqueue_memory_capture(ahead, 1).unwrap());
            let id = offer(&store, "session", 1);
            if !newest {
                offer(&store, "other", 2);
            }
            let old = store.capture_row_for_test("/project", &id);
            drop(store);
            let store = MemoryStore::open(&descriptor).unwrap();
            store.delete_session("session", "/project").unwrap();
            assert_eq!(offer(&store, "session", 3), id);

            let new = store.capture_row_for_test("/project", &id);
            let state = || -> String {
                store
                    .with_conn_for_test(|conn| {
                        conn.query_row(
                            "SELECT json_array(attempts,failures,paused_until_ms,retry_at_ms,last_error,prepared_json,text,commit_seq,abandoned_at_ms) FROM memory_capture_jobs WHERE job_id=?1",
                            [&id],
                            |row| row.get(0),
                        )
                    })
                    .unwrap()
            };
            for holds_plan in [false, true] {
                if holds_plan {
                    assert!(store.begin_memory_capture_attempt(new, 0).unwrap());
                    store.prepare_memory_capture(new, "[]").unwrap();
                }
                let before = state();
                let case = format!("newest: {newest}, holds a plan: {holds_plan}");
                assert!(!store.memory_capture_awaits_extraction(old).unwrap());
                assert!(!store.begin_memory_capture_attempt(old, 9).unwrap());
                assert!(!store.begin_memory_capture_attempts(&[(old, 9)]).unwrap());
                assert_eq!(store.prepare_memory_capture(old, "[1]").unwrap(), None);
                assert_eq!(store.frozen_memory_capture(old).unwrap(), None);
                assert!(!store.complete_memory_capture(old, 7).unwrap());
                store
                    .fail_memory_capture(old, "model_failed", 9, true, 9)
                    .unwrap();
                let plan = ("[]", 1);
                for outcome in [
                    store.retry_memory_capture_reconciliation(old, plan, 9, 9),
                    store.refuse_memory_capture_commit(old, plan, "kernel_write_refused", 9, 9),
                    store.retain_memory_capture_plan(old, plan, "kernel_write_failed", 9),
                ] {
                    assert_eq!(outcome.unwrap(), CaptureRefusal::Stale, "{case}");
                }
                assert_eq!(state(), before, "{case}");
            }
        }
    }

    #[test]
    fn capture_never_recaptures_a_conversation_under_another_project() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        store
            .enqueue_memory_capture(source("Project-private fact."), 1)
            .unwrap();
        let mut switched = source("Project-private fact.");
        switched.project = "/different-project";
        assert_eq!(
            store.enqueue_memory_capture(switched, 2).unwrap(),
            CaptureEnqueue::ProjectMismatch
        );
        assert_eq!(
            store.memory_capture_status("/different-project").unwrap(),
            CaptureQueueStatus::default()
        );
    }

    /// `printf /acme | sha256sum`, and so for the other two: a project's name in the queue, of a root in the lineage table.
    const ACME: &str = "66082a6210d883cf127aca66183fc5abb906ea41d44ed2cdeefb04d8dc9df463";
    const GLOBEX: &str = "90653f5ea0e6f36fd3e873424aa9a4a2273a55361d7cc1adf90d2514aec87a1a";
    const INITECH: &str = "31125e6d2b44c906027cc57a404af6cb5a574a616aeb0373be63573128df2238";

    /// A store whose session `session` has lineage on `roots` and a row in each of `queues`, by its key and whether it
    /// waits. A row's message id is its key. Another session has lineage on each project, which says nothing of this one.
    fn session_of(roots: &[&str], queues: &[(&str, bool)]) -> (tempfile::TempDir, MemoryStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let own = roots.iter().map(|root| ("session", root));
        let others = ["/acme", "/globex", "/initech"];
        let lineage = own.chain(others.iter().map(|root| ("unasked", root)));
        let lineage = lineage.map(|(session, root)| {
            format!("INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{session}','{root}',1);")
        });
        let rows = queues.iter().map(|(key, waits)| {
            let (text, commit) = if *waits { ("A fact.", "NULL") } else { ("", "7") };
            format!(
                "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,commit_seq,created_at_ms)
                 VALUES ('{key}','{key}','pi','session','{key}','user','{text}',{commit},1);"
            )
        });
        let sql: String = lineage.chain(rows).collect();
        store.execute_tag_sql_for_test(&sql).unwrap();
        (dir, store)
    }

    /// What the stored lineage refuses, once for the read ahead of a deletion and once for the deletion itself, which then
    /// changes nothing. Fails for a rule that takes a mark for a root, one that counts a mark beside its root's row or on
    /// the route's root alone, one that holds a mark against a route that names nobody, one that passes over what was asked,
    /// one that looks for the person's mark under the route's first queue alone, and a deletion that reads the lineage
    /// outside the transaction that it writes in. And for one that passes over the marks where another root has a row and the
    /// proven one has none, and one that takes a longer term for the person's by its end.
    #[test]
    fn a_deletion_is_refused_by_another_root_or_another_persons_mark_alone() {
        let [alice, bob] = ["alice", "bob"].map(|name| format!("{ACME}:principal:{name}"));
        let (acme, globex) = ("/acme", "/globex");
        let (proven, marked, unasked) = ((true, false), (true, true), (false, false));
        let beside = [format!("{GLOBEX}:principal:alice"), alice.clone()];
        let [nobodys, alice, bob] = [ACME.to_owned(), alice, bob].map(|key| [key]);
        for (roots, marks, own, asked, is_refused) in [
            (&[][..], &[][..], &nobodys[..], unasked, false),
            (&[globex], &[], &nobodys, unasked, true),
            (&[globex], &[], &nobodys, proven, false),
            (&[acme, globex], &[], &nobodys, unasked, false),
            (&[acme], &[(acme, "bob")], &nobodys, unasked, false),
            (&[acme], &[(acme, "bob")], &alice, unasked, true),
            (&[acme], &[(acme, "bob")], &alice, proven, true),
            (&[acme], &[(acme, "bob")], &alice, marked, false),
            (&[acme], &[(acme, "bob")], &bob, unasked, false),
            (
                &[acme],
                &[(acme, "bob"), (acme, "alice")],
                &alice,
                unasked,
                false,
            ),
            (&[], &[(acme, "bob")], &alice, unasked, true),
            (&[], &[(acme, "bob")], &bob, unasked, false),
            (&[acme, globex], &[(globex, "bob")], &alice, proven, true),
            (
                &[acme, globex],
                &[(globex, "bob")],
                &nobodys,
                unasked,
                false,
            ),
            (&[globex], &[(globex, "alice")], &alice, unasked, true),
            (&[globex], &[(globex, "bob")], &alice, proven, true),
            (&[globex], &[(globex, "alice")], &alice, proven, false),
            (
                &[acme],
                &[(acme, "bob:principal:alice")],
                &alice,
                proven,
                true,
            ),
            (
                &[acme, globex],
                &[(acme, "bob"), (globex, "alice")],
                &alice,
                unasked,
                false,
            ),
            (
                &[acme],
                &[(acme, "bob"), (acme, "alice")],
                &beside,
                proven,
                false,
            ),
            (&[acme], &[(acme, "bob")], &beside, proven, true),
        ] {
            let case =
                format!("lineage on {roots:?}, marks {marks:?}, a route of {own:?}, {asked:?}");
            let (_dir, store) = session_of(roots, &[(own.last().unwrap(), true)]);
            for (root, name) in marks {
                let mark = format!(
                    "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                     VALUES ('session','{root}'||char(0)||'principal:{name}',0);"
                );
                store.execute_tag_sql_for_test(&mark).unwrap();
            }
            let (is_proven, is_marked) = asked;
            let asked = AskedLineage {
                is_proven,
                is_marked,
            };
            let refuses = store.refuses_session_deletion("session", own, asked);
            assert_eq!(refuses.unwrap(), is_refused, "{case}");
            store.start_statement_work_ledger();
            let deleted =
                store.delete_session_of("session", "/notes", own, asked, BTreeSet::new(), 5);
            assert_eq!(deleted.unwrap().is_none(), is_refused, "{case}");
            // A pass can commit between a read that stands ahead of the transaction, or in one of its own, and its begin.
            let ran = store.take_statement_work();
            let at = |part: &str| ran.iter().position(|work| work.sql.contains(part)).unwrap();
            let begins = (ran.iter()).filter(|work| work.sql.contains("BEGIN IMMEDIATE"));
            assert_eq!(begins.count(), 1, "{case}");
            let read = at("SELECT project_root FROM transform_session_roots");
            assert!(
                at("BEGIN IMMEDIATE") < read && read < at("COMMIT"),
                "{case}"
            );
            // A deletion that is served leaves its marks in the queue, which are no rows of the session.
            let rows =
                "SELECT (SELECT COUNT(*) FROM transform_session_roots WHERE session_id='session')
                             + (SELECT COUNT(*) FROM memory_capture_jobs WHERE message_id<>'')";
            let left =
                |conn: &GuardedConn<'_>| conn.query_row(rows, [], |row| row.get::<_, i64>(0));
            let stands = (roots.len() + marks.len() + 1) as i64;
            let left = store.with_conn_for_test(left).unwrap();
            assert_eq!(left, if is_refused { stands } else { 0 }, "{case}");
        }
    }

    /// A root whose stored bytes are no UTF-8 is one root in its own row and in a mark on it, stored as text or as a BLOB,
    /// and the refused deletion leaves both rows and the message. Fails for a root's row that is decoded ahead of its hash,
    /// by which bob's own deletion is refused, and for a read of the marks that takes text alone.
    #[test]
    fn a_mark_on_a_root_that_is_no_utf8_refuses_as_on_any_other() {
        let root = b"/ac\xffme";
        let digest = format!("{:x}", Sha256::digest(root));
        let asked = AskedLineage {
            is_proven: false,
            is_marked: false,
        };
        for is_a_blob in [false, true] {
            let (_dir, store) = session_of(&[], &[(&digest, true)]);
            for value in [root.to_vec(), [&root[..], b"\0principal:bob"].concat()] {
                let hex: String = value.iter().map(|byte| format!("{byte:02x}")).collect();
                let value = match is_a_blob {
                    true => format!("x'{hex}'"),
                    false => format!("CAST(x'{hex}' AS TEXT)"),
                };
                let row = format!(
                    "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                     VALUES ('session',{value},0);"
                );
                store.execute_tag_sql_for_test(&row).unwrap();
            }
            let left = || {
                let rows = "SELECT (SELECT COUNT(*) FROM transform_session_roots WHERE session_id='session'),
                                   (SELECT COUNT(*) FROM memory_capture_jobs WHERE text<>'')";
                let read = |row: &rusqlite::Row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?));
                store
                    .with_conn_for_test(|conn| conn.query_row(rows, [], read))
                    .unwrap()
            };
            for (name, is_refused) in [("alice", true), ("bob", false)] {
                let own = [format!("{digest}:principal:{name}")];
                let refuses = store.refuses_session_deletion("session", &own, asked);
                assert_eq!(refuses.unwrap(), is_refused, "{name}, {is_a_blob}");
                let deleted =
                    store.delete_session_of("session", "/notes", &own, asked, BTreeSet::new(), 5);
                assert_eq!(
                    deleted.unwrap().is_none(),
                    is_refused,
                    "{name}, {is_a_blob}"
                );
                let stands = if is_refused { (2, 1) } else { (0, 0) };
                assert_eq!(left(), stands, "{name}, {is_a_blob}");
            }
        }
    }

    /// A row of another project keeps a source out where the session has lineage on that project or on none, and lineage on
    /// another root alone keeps it out whichever project's row stands there. A rule that
    /// goes by the lineage of the source's own project alone fails at the session with lineage on both, one by the id
    /// alone at the first case, one that takes a row for its whole key's project at those that name a principal, and one
    /// that asks the waiting rows alone at the finished one. A refusal leaves a record on each queue of the source's own
    /// project that holds the session and on no other: a record at every refusal fails at the rows of another project.
    #[test]
    fn a_row_of_another_project_refuses_by_the_sessions_lineage() {
        let [alice, bob] = ["principal:alice", "principal:bob"];
        let (acme_alice, acme_bob) = (format!("{ACME}:{alice}"), format!("{ACME}:{bob}"));
        let globex_bob = format!("{GLOBEX}:{bob}");
        // The last member is `None` where the source is taken, and else the queues that keep a record of it.
        for (roots, held, offered, records) in [
            (&["/acme"][..], &[(GLOBEX, true)][..], ACME, None),
            (&["/acme"], &[(&globex_bob, true)], &acme_alice, None),
            (&["/initech"], &[(GLOBEX, true)], ACME, Some(&[] as &[&str])),
            (&["/globex"], &[(GLOBEX, true)], ACME, Some(&[])),
            (&["/acme", "/globex"], &[(GLOBEX, false)], ACME, Some(&[])),
            (
                &["/acme", "/globex"],
                &[(&globex_bob, true)],
                ACME,
                Some(&[]),
            ),
            (&["/acme", "/globex"], &[(GLOBEX, true)], ACME, Some(&[])),
            (&[], &[(GLOBEX, true)], ACME, Some(&[])),
            // The same project under another principal, or under none, wherever the lineage is.
            (
                &["/acme"],
                &[(&acme_bob, true)],
                &acme_alice,
                Some(&[&acme_bob]),
            ),
            (&["/acme"], &[(ACME, true)], &acme_alice, Some(&[ACME])),
            (
                &["/acme"],
                &[(&acme_alice, true)],
                ACME,
                Some(&[&acme_alice]),
            ),
            (
                &["/initech"],
                &[(GLOBEX, true), (&acme_bob, true)],
                &acme_alice,
                Some(&[&acme_bob]),
            ),
            // Rows of both refuse it.
            (
                &["/globex"],
                &[(GLOBEX, true), (ACME, false), (&acme_bob, true)],
                &acme_alice,
                Some(&[ACME, &acme_bob]),
            ),
            (&["/acme"], &[(ACME, true)], ACME, None),
        ] {
            let case = format!("lineage on {roots:?}, rows of {held:?}, a source of {offered}");
            let (_dir, store) = session_of(roots, held);
            let person = offered.split_once(':').map(|(_, person)| person);
            let answer = hand_in(&store, route_of("/acme", person), "typed");
            match answer {
                CaptureEnqueue::Accepted { replayed, .. } => {
                    assert!(records.is_none() && !replayed, "{case}")
                }
                refused => {
                    assert_eq!(
                        (refused, records.is_some()),
                        (CaptureEnqueue::ProjectMismatch, true),
                        "{case}"
                    );
                }
            }
            let mut queues: Vec<&str> = held.iter().map(|(key, _)| *key).collect();
            queues.extend(records.unwrap_or(&[offered]));
            queues.sort();
            assert_eq!(
                queues_of(&store),
                queues,
                "{case}: the rows behind the offer"
            );
        }
    }

    /// Offers the message `id` on the route that `lineage` is of, as the daemon does: the queue is the bound root's, and the
    /// person's in it. `ahead` runs behind the look at the roots and ahead of the enqueue.
    fn hand_in_on(
        store: &MemoryStore,
        lineage: RouteLineage<'_>,
        id: &str,
        now_ms: i64,
        ahead: impl FnOnce(),
    ) -> Result<CaptureEnqueue, MemoryStoreError> {
        let digest = format!("{:x}", Sha256::digest(lineage.bound.to_str().unwrap()));
        let person = lineage.person.map(|person| format!(":{person}"));
        let route = store.capture_route("session", lineage, || false).unwrap();
        ahead();
        let offer = CaptureSource {
            project: &(digest + &person.unwrap_or_default()),
            message_id: id,
            ..source("Run the linter before each commit.")
        };
        let beside = BesideFragment::default();
        store.enqueue_memory_capture_fragment(offer, beside, None, Some(&route), now_ms)
    }

    /// Offers the message `id` of the model on a route that no pass has shown it, and has shown it to `shown`.
    fn offer_unseen(
        store: &MemoryStore,
        lineage: RouteLineage<'_>,
        id: &str,
        text: &str,
        shown: &[&str],
    ) -> Result<CaptureEnqueue, MemoryStoreError> {
        let digest = format!("{:x}", Sha256::digest(lineage.bound.to_str().unwrap()));
        let person = lineage.person.map(|person| format!(":{person}"));
        let mut route = store.capture_route("session", lineage, || false).unwrap();
        route.unseen = Some(shown.iter().map(|person| person.to_string()).collect());
        let offer = CaptureSource {
            project: &(digest + &person.unwrap_or_default()),
            message_id: id,
            ..source(text)
        };
        store.enqueue_memory_capture_fragment(offer, Default::default(), None, Some(&route), 5)
    }

    const ALICE: Option<&str> = Some("principal:alice");
    const BOB: Option<&str> = Some("principal:bob");

    /// A route of `root` whose directory stood at its bind.
    fn route_of<'a>(root: &'a str, person: Option<&'a str>) -> RouteLineage<'a> {
        RouteLineage {
            asked: None,
            bound: Path::new(root),
            root,
            person,
        }
    }

    fn hand_in(store: &MemoryStore, lineage: RouteLineage<'_>, id: &str) -> CaptureEnqueue {
        hand_in_on(store, lineage, id, 5, || {}).unwrap()
    }

    /// The lineage rows of the session `session`, each with its date.
    fn lineage_of(store: &MemoryStore) -> Vec<(String, i64)> {
        let rows = "SELECT project_root,observed_at FROM transform_session_roots
                    WHERE session_id='session' ORDER BY project_root";
        let read = |conn: &GuardedConn<'_>| {
            conn.prepare(rows)?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect()
        };
        store.with_conn_for_test(read).unwrap()
    }

    /// The queue asks of a hand-in what the lineage rule asks of a pass on the same route, with no row of the session in the
    /// queue. Fails for a question by the queue's rows alone, for one that takes a mark for a root or holds it against a
    /// route that names nobody, for a mark that counts on the route's root alone, for a record at every refusal or at none,
    /// for one in the source's project alone, and for one under the queues that hold the session or under those of the marks
    /// alone.
    #[test]
    fn a_hand_in_is_refused_where_the_lineage_refuses_its_routes_pass() {
        let (acme, globex) = ("/acme", "/globex");
        let carol = Some("principal:carol");
        // The last member is `None` where the source is taken, and else whose queues keep a record of it, in this project and
        // in that of each other root with a mark.
        for (roots, marks, who, records) in [
            (&[acme][..], &[][..], None, None),
            (&[acme], &[], ALICE, None),
            (&[globex], &[], None, Some(&[][..])),
            (&[globex], &[(globex, ALICE)], ALICE, Some(&[])),
            (&[acme, globex], &[], None, None),
            (&[acme], &[(acme, ALICE)], ALICE, None),
            (&[acme], &[(acme, ALICE)], None, None),
            (&[acme], &[(acme, ALICE)], BOB, Some(&[ALICE])),
            (&[acme], &[(acme, ALICE), (acme, BOB)], BOB, None),
            (
                &[acme],
                &[(acme, ALICE), (acme, carol)],
                BOB,
                Some(&[ALICE, carol]),
            ),
            (&[acme, globex], &[(globex, ALICE)], BOB, Some(&[ALICE])),
            (&[globex], &[(globex, ALICE)], BOB, Some(&[ALICE])),
            (&[acme, globex], &[(globex, BOB)], BOB, None),
            (&[], &[(acme, ALICE)], BOB, Some(&[ALICE])),
        ] {
            let case = format!("lineage on {roots:?}, marks {marks:?}, a route of {who:?}");
            let (_dir, store) = session_of(roots, &[]);
            for (root, person) in marks {
                let mark = format!(
                    "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                     VALUES ('session','{root}'||char(0)||'{}',0);",
                    person.unwrap()
                );
                store.execute_tag_sql_for_test(&mark).unwrap();
            }
            let ahead = lineage_of(&store);
            let answer = hand_in(&store, route_of(acme, who), "typed");
            let is_refused = answer == CaptureEnqueue::ProjectMismatch;
            assert_eq!(is_refused, records.is_some(), "{case}");
            let key = |who: &str| format!("{ACME}:{who}");
            let rows = records.unwrap_or(std::slice::from_ref(&who)).iter();
            let mut rows: Vec<String> = rows.map(|who| who.map_or(ACME.to_owned(), key)).collect();
            let of_the_root = |(root, person): &(&str, Option<&str>)| {
                let is_recorded =
                    *root == globex && records.is_some_and(|who| who.contains(person));
                is_recorded.then(|| format!("{GLOBEX}:{}", person.unwrap()))
            };
            rows.extend(marks.iter().filter_map(of_the_root));
            assert_eq!(queues_of(&store), rows, "{case}");
            let texts = "SELECT COUNT(*) FROM memory_capture_jobs WHERE text<>''";
            let texts = |conn: &GuardedConn<'_>| conn.query_row(texts, [], |row| row.get(0));
            let texts: i64 = store.with_conn_for_test(texts).unwrap();
            assert_eq!(texts, i64::from(!is_refused), "{case}");
            assert_eq!(lineage_of(&store), ahead, "{case}: the lineage stands");
        }

        let key = |who: &str| format!("{ACME}:principal:{who}");
        let (_dir, store) = session_of(&[acme], &[(&key("alice"), true)]);
        let mark = "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                    VALUES ('session','/acme'||char(0)||'principal:bob',0);";
        store.execute_tag_sql_for_test(mark).unwrap();
        let answer = hand_in(&store, route_of(acme, carol), "typed");
        assert_eq!(answer, CaptureEnqueue::ProjectMismatch);
        let records = "SELECT project FROM memory_capture_jobs WHERE message_id='typed' AND text='' ORDER BY project";
        let records = |conn: &GuardedConn<'_>| -> rusqlite::Result<Vec<String>> {
            let mut records = conn.prepare(records)?;
            records.query_map([], |row| row.get(0))?.collect()
        };
        let records = store.with_conn_for_test(records).unwrap();
        assert_eq!(records, ["alice", "bob"].map(key), "both sets of queues");
        assert_eq!(queues_of(&store), ["alice", "alice", "bob"].map(key));
    }

    /// The first source of a session gives it its route's root and person, in the write of its row, with one receipt of the
    /// root and no stored state; a later one gives nothing. Fails for lineage in a write of its own, ahead of the row's or
    /// behind it, for one that a refused source leaves, for one at every source, for a mark with the date
    /// that a pass gives it, which the next opening of the store takes ahead of the root's row, and for a route of no name
    /// that leaves a mark.
    #[test]
    fn the_first_source_of_a_session_gives_it_its_routes_lineage_with_its_row_or_neither() {
        let hers = route_of("/acme", ALICE);
        let given = ["/acme", "/acme\0principal:alice"].map(|row| (row.to_owned(), 5));
        let (_dir, store) = session_of(&[], &[]);
        let receipts = || {
            let copies = "SELECT COUNT(*) FROM scan_owner_copies WHERE field_id='project_root'";
            let read = |conn: &GuardedConn<'_>| conn.query_row(copies, [], |row| row.get(0));
            store.with_conn_for_test(read).unwrap()
        };
        // A source that a full queue refuses is no row of the session.
        let full = format!(
            "WITH RECURSIVE n(at) AS (SELECT 1 UNION ALL SELECT at+1 FROM n WHERE at<1024)
             INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
             SELECT 'job-'||at,'{ACME}:principal:alice','pi','another','m-'||at,'user','A fact.',1 FROM n;"
        );
        store.execute_tag_sql_for_test(&full).unwrap();
        assert_eq!(hand_in(&store, hers, "typed"), CaptureEnqueue::Full);
        assert_eq!((lineage_of(&store), receipts()), (vec![], 0));
        let emptied = "DELETE FROM memory_capture_jobs;";
        store.execute_tag_sql_for_test(emptied).unwrap();
        for fails in ["=0", ">0"] {
            store
                .execute_tag_sql_for_test(&format!(
                    "CREATE TRIGGER fails BEFORE INSERT ON transform_session_roots
                     WHEN instr(NEW.project_root,char(0)){fails} BEGIN SELECT RAISE(ABORT,'made'); END;"
                ))
                .unwrap();
            let failed = hand_in_on(&store, hers, "typed", 5, || {});
            assert!(failed.is_err(), "{fails}");
            assert_eq!(queues_of(&store), Vec::<String>::new(), "{fails}");
            assert_eq!(lineage_of(&store), [], "{fails}");
            let drop = "DROP TRIGGER fails;";
            store.execute_tag_sql_for_test(drop).unwrap();
        }
        let counted = store.first_marks();
        accepted(hand_in(&store, hers, "typed"));
        let moved = store.first_marks() - counted;
        assert_eq!(moved, 3, "the look ahead, her root and her mark");
        assert_eq!(lineage_of(&store), given);
        assert_eq!(store.load("session").unwrap().row_version, None);
        assert!(store.knows_session("session").unwrap());
        accepted(hand_in_on(&store, hers, "later", 9, || {}).unwrap());
        assert_eq!(lineage_of(&store), given);
        assert_eq!(receipts(), 1);

        // A day ahead of the end of retention both rows stand, and a day behind it neither does.
        const DAY_MS: i64 = 24 * 60 * 60 * 1000;
        for (days, left) in [(29, &given[..]), (31, &[])] {
            let now_ms = 5 + days * DAY_MS;
            let recent = format!(
                "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                 VALUES ('recent','/{days}',{now_ms});"
            );
            store.execute_tag_sql_for_test(&recent).unwrap();
            store.prune_transform_session_roots(Some(now_ms)).unwrap();
            assert_eq!(lineage_of(&store), left, "{days}");
        }
        // Both stand for as long as a note of the session does: another person would read it behind them.
        let (_dir, store) = session_of(&[], &[]);
        accepted(hand_in(&store, hers, "typed"));
        let recent = "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('recent','/acme',99999999999);";
        store.execute_tag_sql_for_test(recent).unwrap();
        let note = crate::NoteInput {
            project_path: "/acme",
            route_project_root: None,
            session_id: "session",
            content: "A note.",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 5,
        };
        store.insert_note(note).unwrap();
        store
            .prune_transform_session_roots(Some(99_999_999_999))
            .unwrap();
        assert_eq!(lineage_of(&store), given);

        let (_dir, store) = session_of(&[], &[]);
        accepted(hand_in(&store, route_of("/acme", None), "typed"));
        assert_eq!(lineage_of(&store), given[..1]);
        store.delete_session("session", "/notes").unwrap();
        assert_eq!(lineage_of(&store), []);

        // A root that reads as a credential is no durable text, so its session stays with none.
        accepted(hand_in(
            &store,
            route_of("/password=root-secret", None),
            "typed",
        ));
        assert_eq!(lineage_of(&store), []);
    }

    /// An earlier build leaves a session with stored state and a waiting source and with no lineage. No source gives it one: a
    /// pass alone does, whose writes then meet no owner that came between two of them. Fails for lineage that goes by the
    /// lineage rows alone, and for a source that moves the count there, by which each read beside it runs anew.
    #[test]
    fn a_session_of_an_earlier_build_gets_no_lineage_from_a_source() {
        let hers = route_of("/acme", ALICE);
        let (_dir, store) = session_of(&[], &[]);
        let first = accepted(hand_in(&store, hers, "typed"));
        let earlier = "DELETE FROM transform_session_roots WHERE session_id='session';
                       INSERT INTO cache_state(session_id,row_version,core_state,meta) VALUES ('session',1,'{}','{}');";
        store.execute_tag_sql_for_test(earlier).unwrap();
        let again = CaptureEnqueue::Accepted {
            job_id: first,
            replayed: true,
        };
        assert_eq!(hand_in(&store, hers, "typed"), again);
        assert_eq!(lineage_of(&store), []);
        let counted = store.first_marks();
        accepted(hand_in(&store, hers, "later"));
        assert_eq!(lineage_of(&store), []);
        assert_eq!(store.first_marks(), counted);
    }

    /// The word of a refusal is no code that a failure of a job can carry, and a job that waits and has it all the same still
    /// keeps the session out of another project's queue, and is counted where the session is deleted. Fails for a record that is
    /// told by its word alone.
    #[test]
    fn a_waiting_job_is_no_record_of_a_refusal() {
        assert!(valid_error_code("model_failed").is_ok());
        assert!(valid_error_code(CAPTURE_REFUSED).is_err());
        let (_dir, store) = session_of(&[], &[(ACME, true)]);
        let word = format!("UPDATE memory_capture_jobs SET last_error='{CAPTURE_REFUSED}';");
        store.execute_tag_sql_for_test(&word).unwrap();
        let refused = hand_in(&store, route_of("/globex", None), "typed");
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        let counted = store.with_conn_for_test(|conn| {
            Ok(captures_of_deletion(conn, "session", &[ACME.to_owned()], false)?.own)
        });
        assert_eq!(counted.unwrap(), 1);
    }

    /// At the bound of what is kept in memory a message that no pass has shown is not taken, and nothing is written of it. One
    /// that is kept already needs no room. Fails for a bound that lets go of the message in silence, for a record that stands
    /// for a message which nobody was shown, and for a bound that counts a repeat.
    #[test]
    fn an_unseen_refusal_past_the_bound_is_not_taken() {
        let (_dir, store) = session_of(&[], &[]);
        accepted(hand_in(&store, route_of("/acme", ALICE), "hers"));
        let kept = |at: usize| (("another".to_owned(), at.to_string()), HashMap::new());
        store
            .unseen_refusals()
            .extend((1..MAX_UNSEEN_REFUSALS).map(kept));
        for (person, id, answer) in [
            (BOB, "last", CaptureEnqueue::ProjectMismatch),
            (BOB, "past", CaptureEnqueue::Full),
            (BOB, "last", CaptureEnqueue::ProjectMismatch),
            (None, "past", CaptureEnqueue::Full),
        ] {
            let offered = offer_unseen(&store, route_of("/acme", person), id, "Said.", &[]);
            assert_eq!(offered.unwrap(), answer, "{person:?}, {id}");
            assert_eq!(queues_of(&store).len(), 1);
        }
        assert!(is_replay(hand_in(&store, route_of("/acme", ALICE), "last")));
        assert_eq!(store.unseen_refusals().len(), MAX_UNSEEN_REFUSALS - 1);
    }

    /// What is kept in memory of a refusal ahead of a pass goes by its queues. In a session of alice in one project and of carol
    /// in another bob's message is kept out for each, and for none whom a pass had shown it already, whose word takes no
    /// earlier refusal back. A deletion for another project leaves it. The same words that wait in her queue, under whatever id
    /// a build gave their job, keep no edit of hers out. A message that its route still holds is refused with no record, and
    /// one whose record stands takes no room. It rejects an entry for one person, one that the next pass takes back, one that a
    /// deletion takes by the session alone, one beside her own job, and one that stays behind its record.
    #[test]
    fn a_refusal_ahead_of_a_pass_is_kept_for_each_queue_that_it_is_for() {
        const CAROL: Option<&str> = Some("principal:carol");
        let marks = [("/acme", ALICE), ("/globex", CAROL)];
        let (_dir, store) = session_of(&["/acme", "/globex"], &[]);
        for (root, person) in marks {
            let person = person.unwrap();
            let mark = format!(
                "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                 VALUES ('session','{root}'||char(0)||'{person}',0);"
            );
            store.execute_tag_sql_for_test(&mark).unwrap();
        }
        let text = "Run the linter before each commit.";
        let bobs = |id, shown: &[&str]| {
            let offered = offer_unseen(&store, route_of("/acme", BOB), id, text, shown);
            assert_eq!(offered.unwrap(), CaptureEnqueue::ProjectMismatch);
        };
        bobs("hers", &["principal:alice", "principal:carol"]);
        assert!(store.unseen_refusals().is_empty());
        bobs("his", &[]);
        bobs("his", &["principal:alice"]);
        let globex = format!("{:x}", Sha256::digest("/globex"));
        store.forget_unseen_refusals(Some("another"), &[ACME.to_owned(), globex].into());
        store.forget_unseen_refusals(Some("session"), &["elsewhere".to_owned()].into());
        for (root, person) in marks {
            assert!(
                is_replay(hand_in(&store, route_of(root, person), "his")),
                "{root}"
            );
        }
        accepted(hand_in(&store, route_of("/acme", ALICE), "hers"));
        assert!(store.unseen_refusals().is_empty());

        // A route that names nobody holds what the queue alone refuses it.
        let held = offer_unseen(&store, route_of("/acme", None), "held", text, &[]);
        accepted(held.unwrap());
        let rows = queues_of(&store);
        let of_the_route = store.hold_unseen_refusal("session", "held", ACME);
        assert!(is_replay(hand_in(&store, route_of("/acme", ALICE), "held")));
        assert_eq!(
            (queues_of(&store), store.unseen_refusals().len()),
            (rows.clone(), 1)
        );
        // Its release leaves the record, and with that the id goes.
        assert_eq!(
            hand_in(&store, route_of("/acme", None), "held"),
            CaptureEnqueue::ProjectMismatch
        );
        assert_eq!(queues_of(&store).len(), rows.len() + 1);
        assert!(store.unseen_refusals().is_empty());
        drop(of_the_route);
        assert!(is_replay(hand_in(&store, route_of("/acme", ALICE), "held")));
        assert!(store.unseen_refusals().is_empty());

        // Her own job keeps the id away, under this build's id and under an earlier one's.
        let alices = format!("{ACME}:principal:alice");
        let hers = CaptureSource {
            project: &alices,
            message_id: "hers",
            ..source(text)
        };
        let earlier = format!(
            "UPDATE memory_capture_jobs SET job_id='{}' WHERE message_id='hers' AND project='{alices}'",
            earlier_job_id(&hers, text)
        );
        for earlier in [None, Some(&earlier)] {
            if let Some(earlier) = earlier {
                store.execute_tag_sql_for_test(earlier).unwrap();
            }
            for is_seen in [false, true] {
                if is_seen {
                    hand_in(&store, route_of("/acme", BOB), "hers");
                } else {
                    bobs("hers", &["principal:carol"]);
                }
                assert!(store.unseen_refusals().is_empty());
                let in_hers = queues_of(&store)
                    .into_iter()
                    .filter(|queue| *queue == alices);
                assert_eq!(in_hers.count(), 3);
            }
        }

        bobs("deleted", &[]);
        deletes(&store, &[alices], false, 9).unwrap();
        let left = store.unseen_refusals().clone();
        let left: Vec<_> = left.into_values().flat_map(HashMap::into_keys).collect();
        assert!(
            !left.is_empty() && left.iter().all(|queue| queue.ends_with("carol")),
            "{left:?}"
        );
    }

    /// A message of alice's is refused in two folders, and a route holds it for a pass in the first alone. Her own offer meets
    /// it ahead of that pass: she is refused, no record is written and both stand as they were. A pass that shows the route a
    /// transient answer ends what it held and writes nothing, and her next offer leaves the record of the other folder's. A
    /// pass that shows it durable leaves the record in the held folder. A route that ends with no pass leaves none, and her next
    /// offer does. Where the held one stands alone a transient answer leaves nothing, and she is taken, but not where bob has
    /// offered the message into the same queue. It rejects a hold that
    /// counts only where each queue is held, one that her offer ends, one that no end of the route's hold ends, and a
    /// transient answer that ends what another route offered.
    #[test]
    fn a_refusal_that_one_route_holds_waits_for_its_pass_whatever_else_was_refused() {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum End {
            Transient,
            Durable,
            NoPass,
        }
        for (is_mixed, is_bobs, end, behind_end, behind_hers) in [
            (true, false, End::Transient, 0, 1),
            (true, false, End::Durable, 1, 1),
            (true, false, End::NoPass, 0, 1),
            (false, false, End::Transient, 0, 0),
            (false, true, End::Transient, 0, 1),
            (false, false, End::NoPass, 0, 1),
        ] {
            let case = format!("mixed {is_mixed}, bob's {is_bobs}, {end:?}");
            let (_dir, store) = session_of(&["/acme", "/globex"], &[]);
            accepted(hand_in(&store, route_of("/acme", ALICE), "hers"));
            let held = offer_unseen(&store, route_of("/acme", None), "m", "Said.", &[]);
            accepted(held.unwrap());
            let hold = store.hold_unseen_refusal("session", "m", ACME).unwrap();
            if is_bobs {
                // Her mark refuses him, so his offer of it is held nowhere.
                let mark =
                    "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                            VALUES ('session','/acme'||char(0)||'principal:alice',0);";
                store.execute_tag_sql_for_test(mark).unwrap();
                let bobs = offer_unseen(&store, route_of("/acme", BOB), "m", "Said.", &[]);
                assert_eq!(bobs.unwrap(), CaptureEnqueue::ProjectMismatch);
            }
            let in_globex = format!("{:x}:principal:alice", Sha256::digest("/globex"));
            if is_mixed {
                let message = ("session".to_owned(), message_key("m"));
                let refused = UnseenRefusal {
                    holds: 0,
                    is_open: true,
                };
                let mut unseen = store.unseen_refusals();
                unseen.get_mut(&message).unwrap().insert(in_globex, refused);
            }
            let records = || -> i64 {
                let records = "SELECT count(*) FROM memory_capture_jobs WHERE last_error='refused_for_principal'";
                store
                    .with_conn_for_test(|conn| conn.query_row(records, [], |row| row.get(0)))
                    .unwrap()
            };
            let kept = || {
                store
                    .unseen_refusals()
                    .values()
                    .map(HashMap::len)
                    .sum::<usize>()
            };
            for _ in 0..2 {
                assert!(
                    is_replay(hand_in(&store, route_of("/acme", ALICE), "m")),
                    "{case}"
                );
                assert_eq!(
                    (records(), kept()),
                    (0, 1 + usize::from(is_mixed)),
                    "{case}"
                );
            }
            match end {
                End::Transient => hold.end_as_transient(),
                End::Durable => {
                    let released = hand_in(&store, route_of("/acme", None), "m");
                    assert_eq!(released, CaptureEnqueue::ProjectMismatch);
                }
                End::NoPass => {}
            }
            drop(hold);
            assert_eq!(records(), behind_end, "{case}");
            let is_refused = is_replay(hand_in(&store, route_of("/acme", ALICE), "m"));
            assert_eq!(is_refused, behind_hers == 1, "{case}");
            assert_eq!((records(), kept()), (behind_hers, 0), "{case}");
        }
    }

    /// Two whole messages whose own ids look like parts are two messages, a message is the same for each harness, and a record
    /// that #2560 left in another folder, by its text, keeps the message out too. Fails for a looser form of a part's id, for a
    /// record by the harness, and for a look that knows the new records alone.
    #[test]
    fn a_record_is_of_one_message_for_each_harness_and_of_an_earlier_build_too() {
        let (_dir, store) = session_of(&[], &[]);
        accepted(hand_in(&store, route_of("/acme", ALICE), "hers"));
        let looks_like_parts = ["z", "A", "0"].map(|letter| letter.repeat(64));
        let [no_hex, upper, digits] = &looks_like_parts;
        for [refused, other] in [
            [format!("{no_hex}:1"), format!("{no_hex}:2")],
            [format!("{upper}:1"), format!("{upper}:2")],
            [format!("{digits}:01"), format!("{digits}:02")],
        ] {
            let answer = hand_in(&store, route_of("/acme", BOB), &refused);
            assert_eq!(answer, CaptureEnqueue::ProjectMismatch);
            assert!(is_replay(hand_in(
                &store,
                route_of("/acme", ALICE),
                &refused
            )));
            assert!(
                !is_replay(hand_in(&store, route_of("/acme", ALICE), &other)),
                "{other}"
            );
        }
        assert_eq!(
            hand_in(&store, route_of("/acme", BOB), "his"),
            CaptureEnqueue::ProjectMismatch
        );
        let earlier = format!(
            "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,last_error,created_at_ms,abandoned_at_ms)
             VALUES ('by-a-text','{GLOBEX}:principal:alice','pi','session','earlier','user','','{CAPTURE_REFUSED}',5,5);"
        );
        store.execute_tag_sql_for_test(&earlier).unwrap();
        let hers = format!("{ACME}:principal:alice");
        let part_of_his = format!("{:x}:0", Sha256::digest("his"));
        for message_id in ["his", &part_of_his, "earlier"] {
            let offer = CaptureSource {
                project: &hers,
                harness: "opencode",
                message_id,
                ..source("Said.")
            };
            assert!(
                is_replay(store.enqueue_memory_capture(offer, 6).unwrap()),
                "{message_id}"
            );
        }
    }

    /// Lineage rows that cannot be read end the look with an error. Fails for a look that goes on with no names: the enqueue
    /// then reads the rows and refuses an owner whose root is stored under another spelling.
    #[test]
    fn a_look_at_the_roots_that_cannot_read_them_is_a_failure() {
        let (_dir, store) = session_of(&["/acme"], &[]);
        let gone = "ALTER TABLE transform_session_roots RENAME TO away;";
        store.execute_tag_sql_for_test(gone).unwrap();
        let route = store.capture_route("session", route_of("/acme", None), || false);
        assert!(route.is_err());
    }

    /// Bob's message that was refused in Alice's session stays out under her name in each folder that the session goes on in,
    /// while her own next message is taken there. Under his own name it is taken once the session is his too. Fails for a
    /// look under the offering queue alone, for one that keeps out each message, for one that goes by no person, and for a
    /// record without a digest that is not known there.
    #[test]
    fn a_refused_message_stays_out_in_each_later_folder_of_the_session() {
        let (_dir, store) = session_of(&[], &[]);
        accepted(hand_in(&store, route_of("/acme", ALICE), "hers"));
        let refused = hand_in(&store, route_of("/acme", BOB), "his");
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        // Each message leaves one record, whatever its text. What no pass has shown leaves none: its id stands in memory.
        let his_queue = format!("{ACME}:principal:bob");
        let mut his_route = store
            .capture_route("session", route_of("/acme", BOB), || false)
            .unwrap();
        let long = format!("{:x}:16384", Sha256::digest("long"));
        for (id, role, is_unseen) in [
            ("answer", "assistant", false),
            ("held", "user", true),
            (&long, "assistant", true),
        ] {
            his_route.unseen = is_unseen.then(Vec::new);
            for text in ["One text.", "Another text."] {
                let offer = CaptureSource {
                    project: &his_queue,
                    message_id: id,
                    role,
                    ..source(text)
                };
                let refused = store.enqueue_memory_capture_fragment(
                    offer,
                    Default::default(),
                    None,
                    Some(&his_route),
                    5,
                );
                assert_eq!(refused.unwrap(), CaptureEnqueue::ProjectMismatch);
            }
        }
        let records = || -> Vec<String> {
            let records = "SELECT message_id FROM memory_capture_jobs WHERE last_error IS NOT NULL ORDER BY rowid";
            let read = |conn: &GuardedConn<'_>| {
                let mut records = conn.prepare(records)?;
                records.query_map([], |row| row.get(0))?.collect()
            };
            store.with_conn_for_test(read).unwrap()
        };
        assert_eq!(records(), ["his", "answer"]);
        assert_eq!(store.unseen_refusals().len(), 2);
        let moved = "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                     VALUES ('session','/globex',5),('session','/globex'||char(0)||'principal:bob',0);";
        store.execute_tag_sql_for_test(moved).unwrap();
        store
            .execute_tag_sql_for_test("DELETE FROM memory_capture_jobs WHERE message_id='hers';")
            .unwrap();
        // The message is the same in each folder, whole or as a part of whatever cut.
        let part = |id: &str, at: u64| format!("{:x}:{at}", Sha256::digest(id));
        for root in ["/acme", "/globex"] {
            for id in ["his", "held", "answer"]
                .map(|id| [id.to_owned(), part(id, 0), part(id, 16_384)])
                .concat()
            {
                let again = hand_in(&store, route_of(root, ALICE), &id);
                assert!(is_replay(again), "{root}: {id}");
            }
            assert!(
                is_replay(hand_in(&store, route_of(root, ALICE), "long")),
                "{root}"
            );
        }
        // Her own enqueue left the record of the two, and each is one row in her queue.
        assert_eq!(records(), ["his", "answer", "held", "long"]);
        assert!(store.unseen_refusals().is_empty());
        assert_eq!(
            queues_of(&store),
            [(); 4].map(|()| format!("{ACME}:principal:alice"))
        );
        accepted(hand_in(&store, route_of("/globex", ALICE), "hers-too"));
        store
            .execute_tag_sql_for_test(
                "DELETE FROM memory_capture_jobs WHERE message_id='hers-too';",
            )
            .unwrap();
        let his_own = hand_in(&store, route_of("/globex", BOB), "his");
        assert!(!is_replay(his_own));
        let refused = UnseenRefusal {
            holds: 0,
            is_open: true,
        };
        let hers = HashMap::from([(format!("{ACME}:principal:alice"), refused)]);
        let unseen = (("session".to_owned(), message_key("both")), hers);
        store.unseen_refusals().extend([unseen]);
        assert!(!is_replay(hand_in(
            &store,
            route_of("/globex", BOB),
            "both"
        )));

        // A job that waits in the earlier folder with the refusal's word is no record, so the message is hers to send.
        let (_dir, store) = session_of(&["/acme"], &[]);
        accepted(hand_in(&store, route_of("/acme", ALICE), "typed"));
        let waits = format!(
            "UPDATE memory_capture_jobs SET last_error='{CAPTURE_REFUSED}';
             DELETE FROM transform_session_roots;
             INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('session','/globex',1);"
        );
        store.execute_tag_sql_for_test(&waits).unwrap();
        let hers = hand_in(&store, route_of("/globex", ALICE), "typed");
        assert!(!is_replay(hers));
    }

    /// Where a person's mark stands without a root's row, what the daemon's process holds says whose the session is: on
    /// another root alone it refuses the marked person too. Fails for a mark that is taken for a root's row.
    #[test]
    fn a_mark_alone_leaves_the_root_to_what_the_process_holds() {
        for is_elsewhere in [true, false] {
            let (_dir, store) = session_of(&[], &[]);
            let mark = "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                        VALUES ('session','/acme'||char(0)||'principal:alice',0);";
            store.execute_tag_sql_for_test(mark).unwrap();
            let route =
                store.capture_route("session", route_of("/acme", ALICE), move || is_elsewhere);
            let offer = CaptureSource {
                project: &format!("{ACME}:principal:alice"),
                ..source("Run the linter before each commit.")
            };
            let beside = BesideFragment::default();
            let answer = store
                .enqueue_memory_capture_fragment(offer, beside, None, Some(&route.unwrap()), 5)
                .unwrap();
            let is_refused = answer == CaptureEnqueue::ProjectMismatch;
            assert_eq!(is_refused, is_elsewhere);
            assert_eq!(queues_of(&store).len(), usize::from(!is_elsewhere));
        }
    }

    /// What lands between the look at the roots and the enqueue counts: the question is asked in the enqueue's own
    /// transaction. Fails for an answer that is kept from the look.
    #[test]
    fn lineage_that_lands_behind_the_look_at_the_roots_still_refuses() {
        let (_dir, store) = session_of(&[], &[]);
        let pass = "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('session','/globex',1);";
        let first = || store.execute_tag_sql_for_test(pass).unwrap();
        let answer = hand_in_on(&store, route_of("/acme", None), "typed", 5, first);
        assert_eq!(answer.unwrap(), CaptureEnqueue::ProjectMismatch);
        assert_eq!(queues_of(&store), Vec::<String>::new());

        let (_dir, store) = session_of(&[], &[]);
        let first = || drop(accepted(hand_in(&store, route_of("/acme", ALICE), "hers")));
        let answer = hand_in_on(&store, route_of("/acme", BOB), "his", 5, first);
        assert_eq!(answer.unwrap(), CaptureEnqueue::ProjectMismatch);
        let hers = format!("{ACME}:principal:alice");
        assert_eq!(queues_of(&store), [hers.clone(), hers], "hers and a record");
    }

    /// The look at the roots resolves each with the store's connection released, and the enqueue behind it resolves none: it
    /// runs under the capture gate, where a file system that does not answer would hold every other session. Fails for a
    /// question that asks the file system in the transaction.
    #[test]
    fn an_enqueue_asks_no_file_system() {
        let (_dir, store) = session_of(&["/acme/link", "/globex"], &[]);
        let store = std::rc::Rc::new(store);
        let resolved = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let (asked, seen) = (store.clone(), resolved.clone());
        crate::BEFORE_ROOT_RESOLUTION.set(Some(Box::new(move |_: &Path| {
            seen.borrow_mut()
                .push(asked.knows_session("session").is_ok());
        })));
        let mut looked = 0;
        let ahead = || looked = resolved.borrow().len();
        let answer = hand_in_on(&store, route_of("/acme", ALICE), "typed", 5, ahead);
        crate::BEFORE_ROOT_RESOLUTION.set(None);
        assert_eq!(answer.unwrap(), CaptureEnqueue::ProjectMismatch);
        let resolved = resolved.borrow();
        assert!(resolved.iter().all(|is_free| *is_free), "{resolved:?}");
        assert_eq!(resolved.len(), looked);
        assert_eq!(looked, 3, "the route's root and both stored ones");
    }

    /// A root goes by what it names. A session that an earlier build stored under a link's spelling is the project's own;
    /// one of a directory that a link has replaced since the bind is not the route's, whichever project the link leads to;
    /// and a route that was bound through a link above a removed directory has what was stored under either name. Fails for
    /// a comparison of the spellings, and for one that asks the file system for the route's root anew.
    #[cfg(unix)]
    #[test]
    fn a_hand_in_compares_the_roots_that_the_spellings_name() {
        let dir = tempfile::tempdir().unwrap();
        let above = canonical_root(dir.path());
        let at = |name: &str| above.join(name).to_str().unwrap().to_owned();
        let [app, other, link, up] = ["app", "other", "link", "up"].map(at);
        std::fs::create_dir(&app).unwrap();
        std::fs::create_dir(&other).unwrap();
        std::os::unix::fs::symlink(&app, &link).unwrap();
        std::os::unix::fs::symlink(&above, &up).unwrap();

        let (_dir, store) = session_of(&[&link], &[]);
        accepted(hand_in(&store, route_of(&app, None), "typed"));
        let [bound, gone] = ["up/gone", "gone"].map(at);
        let route = RouteLineage {
            asked: None,
            bound: Path::new(&bound),
            ..route_of(&gone, None)
        };
        for stored in [&bound, &gone] {
            let (_dir, store) = session_of(&[stored], &[]);
            accepted(hand_in(&store, route, "typed"));
        }

        std::fs::remove_dir(&app).unwrap();
        std::os::unix::fs::symlink(&other, &app).unwrap();
        for stored in [&app, &other] {
            let (_dir, store) = session_of(&[stored], &[]);
            let refused = hand_in(&store, route_of(&app, None), "typed");
            assert_eq!(refused, CaptureEnqueue::ProjectMismatch, "{stored}");
        }
        // Nor does the route give a new session a lineage by which each of its own calls behind that is refused.
        let (_dir, store) = session_of(&[], &[]);
        for id in ["typed", "later"] {
            accepted(hand_in(&store, route_of(&app, None), id));
        }
        assert_eq!(lineage_of(&store), []);
    }

    /// The route's own root is compared by the name that its bind gave it and never asked for anew, also where a link to
    /// another project's directory stands there as the look begins and is gone at a question of that name. Fails for a
    /// look that resolves the route's root by the names it is bound by: these are the other project's then, and the root is
    /// itself again as the look ends.
    #[cfg(unix)]
    #[test]
    fn a_root_that_is_another_ones_for_a_part_of_the_look_leaves_the_session_to_its_owner() {
        let dir = tempfile::tempdir().unwrap();
        let above = canonical_root(dir.path());
        let at = |name: &str| above.join(name).to_str().unwrap().to_owned();
        let [app, other] = ["app", "other"].map(at);
        std::fs::create_dir(&other).unwrap();
        std::os::unix::fs::symlink(&other, &app).unwrap();
        let swapped = std::rc::Rc::new(std::cell::Cell::new(0));
        for at in 1..=3 {
            let (_dir, store) = session_of(&[&other], &[]);
            let (root, mut asked, count) = (app.clone(), 0, swapped.clone());
            crate::BEFORE_ROOT_RESOLUTION.set(Some(Box::new(move |path: &Path| {
                asked += usize::from(path == Path::new(&root));
                if asked == at {
                    std::fs::remove_file(&root).unwrap();
                    std::fs::create_dir(&root).unwrap();
                    (asked, _) = (4, count.set(count.get() + 1));
                }
            })));
            let answer = hand_in_on(&store, route_of(&app, None), "typed", 5, || {});
            crate::BEFORE_ROOT_RESOLUTION.set(None);
            assert_eq!(answer.unwrap(), CaptureEnqueue::ProjectMismatch, "{at}");
            if swapped.get() == at {
                std::fs::remove_dir(&app).unwrap();
                std::os::unix::fs::symlink(&other, &app).unwrap();
            }
        }
        assert!(
            swapped.get() > 0,
            "the look asks the root once at the least"
        );
    }

    /// A refusal by a row of another project leaves no record under a person's name, also where that person has a mark on the
    /// root: she is no party to it, and would lose the message once she offers it herself. Fails for a record at each mark.
    #[test]
    fn a_refusal_for_another_projects_row_leaves_no_record_under_a_mark() {
        let (_dir, store) = session_of(&["/acme", "/globex"], &[(GLOBEX, true)]);
        let mark = "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                    VALUES ('session','/acme'||char(0)||'principal:alice',0);";
        store.execute_tag_sql_for_test(mark).unwrap();
        for person in [None, ALICE] {
            let refused = hand_in(&store, route_of("/acme", person), "typed");
            assert_eq!(refused, CaptureEnqueue::ProjectMismatch, "{person:?}");
            assert_eq!(queues_of(&store), [GLOBEX], "{person:?}");
        }
    }

    /// Deletes the session `session` at `now_ms` on a route whose queues are `own`, behind no write of its own. Nothing
    /// refuses it.
    fn deletes(
        store: &MemoryStore,
        own: &[String],
        is_proven: bool,
        now_ms: i64,
    ) -> Result<crate::DeletedSession, MemoryStoreError> {
        let ended_for = BTreeSet::new();
        let asked = AskedLineage {
            is_proven,
            is_marked: false,
        };
        let deleted =
            store.delete_session_of("session", "/notes", own, asked, ended_for, now_ms)?;
        Ok(deleted.expect("the lineage refuses no such deletion"))
    }

    /// The queue and the time of each mark that the store holds, by the queue. A mark has no text and names no message.
    fn marks_of(store: &MemoryStore) -> Vec<(String, i64)> {
        let read = |conn: &GuardedConn<'_>| {
            conn.prepare(
                "SELECT project,abandoned_at_ms FROM memory_capture_jobs
                  WHERE message_id='' AND text='' AND last_error='dropped_by_user' ORDER BY project",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
        };
        store.with_conn_for_test(read).unwrap()
    }

    /// The record of a refused message holds no text and no plan, waits for nothing, and is counted nowhere. A source that
    /// waits under the refused message's id stays as it is, and there is no record beside the same words. Words that were
    /// refused under that id are kept out of the queue, whose own job is still a replay.
    #[test]
    fn the_record_of_a_refused_message_holds_nothing_and_counts_nowhere() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let alices = format!("{ACME}:principal:alice");
        let offer = |project: &str, message_id: &str, text: &str, now_ms: i64| {
            let offered = CaptureSource {
                project,
                message_id,
                ..source(text)
            };
            store.enqueue_memory_capture(offered, now_ms).unwrap()
        };
        let waiting = accepted(offer(
            ACME,
            "waits",
            "Run the linter before each commit.",
            1,
        ));
        let reads = || {
            let statuses = [ACME, &alices].map(|queue| store.memory_capture_status(queue).unwrap());
            let overview = store.memory_capture_overview(9, &HashSet::new()).unwrap();
            let window = store.pending_memory_captures(ACME, "pi", 9).unwrap();
            let window = window.into_iter().map(|job| (job.job_id, job.text));
            (statuses, overview, Vec::from_iter(window))
        };
        let before = reads();
        assert_eq!(before.0[0].pending, 1);
        let text = "Run the linter before each commit.".to_owned();
        assert_eq!(before.2, [(waiting.clone(), text)]);
        let typed = "Indent my drafts with two spaces.";
        for (message_id, text) in [
            ("waits", "Run the linter before each commit."),
            ("typed", typed),
        ] {
            let refused = offer(&alices, message_id, text, 5);
            assert_eq!(refused, CaptureEnqueue::ProjectMismatch, "{message_id}");
        }
        assert_eq!(reads(), before);
        let record = "SELECT json_array(project,harness,session_id,role,text,prepared_json,last_error,commit_seq,abandoned_at_ms,created_at_ms)
                      FROM memory_capture_jobs WHERE message_id='typed'";
        let record: String = store
            .with_conn_for_test(|conn| conn.query_row(record, [], |row| row.get(0)))
            .unwrap();
        let holds =
            format!(r#"["{ACME}","pi","session","user","",null,"refused_for_principal",null,5,5]"#);
        assert_eq!(record, holds);

        // At its bound of 1,024 the queue still knows its own job and what it refused.
        store
            .execute_tag_sql_for_test(&format!(
                "WITH RECURSIVE n(at) AS (SELECT 1023 UNION ALL SELECT at-1 FROM n WHERE at>1)
                 INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
                 SELECT 'job-'||at,'{ACME}','pi','session','native-'||at,'user','A project fact.',5 FROM n"
            ))
            .unwrap();
        assert!(is_replay(offer(ACME, "typed", typed, 6)));
        let edit = |id| is_replay(offer(ACME, id, "Indent my drafts with tabs.", 6));
        assert!(edit("typed"));
        let edited = offer(&alices, "waits", "Indent my drafts with tabs.", 6);
        assert_eq!(edited, CaptureEnqueue::ProjectMismatch);
        assert!(edit("waits"));
        let own = offer(ACME, "waits", "Run the linter before each commit.", 6);
        assert_eq!(accepted(own), waiting);
        assert_eq!(offer(ACME, "more", typed, 6), CaptureEnqueue::Full);

        // With every other row of the session gone the record alone keeps the session with its queue.
        store
            .execute_tag_sql_for_test(
                "DELETE FROM memory_capture_jobs WHERE last_error IS NOT 'refused_for_principal'",
            )
            .unwrap();
        let later = offer(&alices, "later", typed, 7);
        assert_eq!(later, CaptureEnqueue::ProjectMismatch);
    }

    /// Offers `text` at 6 as the message `typed`, with the typed time 4, to the queue of no name, which holds the record
    /// of that message: the queue of the name `alice` refused its first words at 5. Whether the offer is a replay, and the
    /// typed times that the queue of no name then holds.
    fn offered_behind_its_refusal(text: &str) -> (bool, Vec<i64>) {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        accepted(store.enqueue_memory_capture(source("A fact."), 1).unwrap());
        let offer = |project, text, now_ms| {
            let typed = CaptureSource {
                project,
                message_id: "typed",
                ..source(text)
            };
            let beside = BesideFragment::default();
            (store.enqueue_memory_capture_fragment(typed, beside, Some(4), None, now_ms)).unwrap()
        };
        let first_words = "Indent my drafts with two spaces.";
        let refused = offer("/project:principal:alice", first_words, 5);
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        let is_replay = is_replay(offer("/project", text, 6));
        let times = store.waiting_memory_capture_times("/project").unwrap();
        (is_replay, times)
    }

    /// A refused message that is edited is offered under its id. It is the message of the other name still, so it queues
    /// nothing. Fails for a record that goes by the text.
    #[test]
    fn an_edit_of_a_refused_message_queues_nothing() {
        let edit = offered_behind_its_refusal("Indent my drafts with tabs.");
        assert_eq!(edit, (true, vec![]));
    }

    /// The same words offered again with their typed time are a replay of the record and queue nothing, so no time of
    /// theirs waits. Fails where the record is no replay of the words once a typed time comes with them.
    #[test]
    fn a_refused_message_offered_again_with_its_time_queues_nothing() {
        let again = offered_behind_its_refusal("Indent my drafts with two spaces.");
        assert_eq!(again, (true, vec![]));
    }

    /// A refused fragment is a replay where its cut runs through a token, and the answer names the job that its text as it
    /// would be stored has. It is one with other text beside it too. Fails for an answer by the id of the raw text, and for a
    /// record that goes by a text.
    #[test]
    fn a_refused_fragment_is_a_replay_where_its_cut_runs_through_a_token() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        accepted(store.enqueue_memory_capture(source("A fact."), 1).unwrap());
        let text = format!("The deploy token is {}, please rotate it.", npm_token());
        let cut = "The deploy token is ".len() + 20;
        let offer = |project| {
            let fragment = CaptureSource {
                project,
                message_id: "part-1",
                ..source(&text[cut..])
            };
            let beside = BesideFragment::of(&text, cut..text.len());
            (store.enqueue_memory_capture_fragment(fragment, beside, None, None, 2)).unwrap()
        };
        let refused = offer("/project:principal:alice");
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        let masked = CaptureSource {
            message_id: "part-1",
            ..source("")
        };
        let masked_text = "<NPM_TOKEN_REDACTED>, please rotate it.";
        let replay = CaptureEnqueue::Accepted {
            job_id: job_id(FRAGMENT_JOB_ID_DOMAIN, &masked, masked_text),
            replayed: true,
        };
        assert_eq!(offer("/project"), replay);

        // Offered with other text ahead of it the same part is masked otherwise.
        let part = CaptureSource {
            message_id: "part-1",
            ..source(&text[cut..])
        };
        let beside = BesideFragment {
            lead: "Another line. ",
            tail: "",
        };
        let changed = store.enqueue_memory_capture_fragment(part, beside, None, None, 3);
        assert!(is_replay(changed.unwrap()));
        assert_eq!(offer("/project"), replay);
    }

    /// Each record is pruned 30 days behind its own refusal, which a further refusal of the message does not move. The
    /// later record alone then keeps its message out and the session with its queue.
    #[test]
    fn a_record_is_pruned_by_its_own_refusal_and_the_next_one_holds_the_session() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |project, message_id, now_ms| {
            let offered = CaptureSource {
                project,
                message_id,
                ..source("A preference typed under a name.")
            };
            store.enqueue_memory_capture(offered, now_ms).unwrap()
        };
        let alices = "/project:principal:alice";
        accepted(offer("/project", "captured", 1));
        for (message_id, at) in [
            ("first", DAY_MS),
            ("second", 2 * DAY_MS),
            ("first", 3 * DAY_MS),
        ] {
            assert_eq!(
                offer(alices, message_id, at),
                CaptureEnqueue::ProjectMismatch
            );
        }
        let captured = "DELETE FROM memory_capture_jobs WHERE message_id='captured'";
        store.execute_tag_sql_for_test(captured).unwrap();
        let past_the_first = DAY_MS + CAPTURE_REPLAY_RETENTION_MS + 1;
        let pruned = store.prune_terminal_memory_captures(past_the_first);
        assert_eq!(pruned.unwrap(), 1);
        assert!(is_replay(offer("/project", "second", past_the_first)));
        let later = offer(alices, "later", past_the_first);
        assert_eq!(later, CaptureEnqueue::ProjectMismatch);
        assert!(!is_replay(offer("/project", "first", past_the_first)));
    }

    /// The queue of each row that the store holds, sorted.
    fn queues_of(store: &MemoryStore) -> Vec<String> {
        let read = |conn: &GuardedConn<'_>| {
            conn.prepare("SELECT project FROM memory_capture_jobs ORDER BY project")?
                .query_map([], |row| row.get(0))?
                .collect()
        };
        store.with_conn_for_test(read).unwrap()
    }

    /// A message offered again names its job, also once another project's row refuses each new one of the session. Fails
    /// for a refusal ahead of the look for the job.
    #[test]
    fn a_replay_is_answered_beside_a_row_that_refuses_a_new_source() {
        let (_dir, store) = session_of(&["/acme", "/globex"], &[]);
        let offer = |text| {
            let offered = CaptureSource {
                project: ACME,
                ..source(text)
            };
            store.enqueue_memory_capture(offered, 2).unwrap()
        };
        let first = accepted(offer("Run the linter before each commit."));
        let row = format!(
            "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
             VALUES ('theirs','{GLOBEX}','pi','session','theirs','user','A fact.',1);"
        );
        store.execute_tag_sql_for_test(&row).unwrap();
        let again = CaptureEnqueue::Accepted {
            job_id: first,
            replayed: true,
        };
        assert_eq!(offer("Run the linter before each commit."), again);
        let new = offer("Run the tests before each commit.");
        assert_eq!(new, CaptureEnqueue::ProjectMismatch);
    }

    /// A message offered again names its job, also once the session's lineage is another root's alone. Fails for the lineage
    /// asked ahead of the look for the job.
    #[test]
    fn a_replay_is_answered_beside_lineage_that_refuses_a_new_source() {
        let (_dir, store) = session_of(&[], &[]);
        let route = route_of("/acme", None);
        let first = accepted(hand_in(&store, route, "typed"));
        let moved =
            "UPDATE transform_session_roots SET project_root='/globex' WHERE session_id='session';";
        store.execute_tag_sql_for_test(moved).unwrap();
        let again = CaptureEnqueue::Accepted {
            job_id: first,
            replayed: true,
        };
        assert_eq!(hand_in(&store, route, "typed"), again);
        assert_eq!(
            hand_in(&store, route, "new"),
            CaptureEnqueue::ProjectMismatch
        );
        assert_eq!(queues_of(&store), [ACME]);
        assert_eq!(lineage_of(&store), [("/globex".to_owned(), 5)]);
    }

    /// A dropped source has no text and still names its message. It refuses another project's source as a waiting one
    /// does, a deletion takes it by the same rule, and a deletion is for no project on its account. Fails for a rule that
    /// asks for waiting or stored rows alone.
    #[test]
    fn a_dropped_source_refuses_and_is_deleted_as_a_waiting_one_and_names_no_project() {
        let (_dir, store) = session_of(&[], &[(ACME, true), (GLOBEX, true)]);
        let dropped = store.drop_unprepared_captures(ACME, "pi", true, None, 2);
        assert_eq!(dropped.unwrap().count, 2);
        let own = [ACME.to_owned()];
        let gone = |is_proven| {
            let deleted = deletes(&store, &own, is_proven, 5).unwrap();
            (deleted.rows, Vec::from_iter(deleted.projects))
        };
        assert_eq!(gone(false), (1, own.to_vec()));
        assert_eq!(
            queues_of(&store),
            [ACME, GLOBEX],
            "its mark beside the other's"
        );
        let offer = CaptureSource {
            project: ACME,
            ..source("Run the linter before each commit.")
        };
        let refused = store.enqueue_memory_capture(offer, 3).unwrap();
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);

        let lineage = "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('session','/acme',1);";
        store.execute_tag_sql_for_test(lineage).unwrap();
        assert_eq!(gone(true), (1, own.to_vec()), "the lineage's row alone");
        assert_eq!(queues_of(&store), [ACME], "its mark");
        let overview = store.memory_capture_overview(4, &HashSet::new()).unwrap();
        assert_eq!(overview.ended_since_open, 0);
    }

    /// A person's mark on a root stands beside the root's row and is no root of its own. A proven deletion is for the root's
    /// project and for no further one on the mark's account, and a mark whose root's row is gone is no lineage: that
    /// deletion takes the route's own rows alone. Fails for a rule that takes each value of the lineage table for a root.
    #[test]
    fn a_persons_mark_on_a_root_is_no_lineage_and_names_no_project() {
        for (roots, takes_all) in [(&["/acme"][..], true), (&[], false)] {
            let (_dir, store) = session_of(roots, &[(ACME, true), (GLOBEX, true)]);
            let mark = "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                        VALUES ('session','/acme'||char(0)||'principal:hers',0);";
            store.execute_tag_sql_for_test(mark).unwrap();
            let own = [ACME.to_owned()];
            let deleted = deletes(&store, &own, true, 5);
            let projects = if takes_all {
                vec![ACME, GLOBEX]
            } else {
                vec![ACME]
            };
            assert_eq!(Vec::from_iter(deleted.unwrap().projects), projects);
            // Two marks, or one beside the row that stays.
            assert_eq!(queues_of(&store), [ACME, GLOBEX]);
        }
    }

    /// A session's deletion takes what each harness queued. Fails for a rule that asks for the route's harness.
    #[test]
    fn a_deletion_takes_the_rows_of_each_harness() {
        for (roots, is_proven) in [(&["/acme"][..], true), (&[], false)] {
            let (_dir, store) = session_of(roots, &[(ACME, true)]);
            let row = "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
                       SELECT 'other',project,'opencode',session_id,'other',role,text,1 FROM memory_capture_jobs;";
            store.execute_tag_sql_for_test(row).unwrap();
            assert_eq!(queues_of(&store), [ACME, ACME]);
            let own = [ACME.to_owned()];
            deletes(&store, &own, is_proven, 5).unwrap();
            assert_eq!(queues_of(&store), [ACME], "{is_proven}: the mark");
        }
    }

    /// A lineage root that is stored as bytes and is no text keeps no session from its deletion, and it counts as lineage
    /// that is on neither project: beside the route's own root a source is taken, and alone it refuses one and lets a proven
    /// deletion take every queue. Fails for a rule that reads the roots as text.
    #[test]
    fn a_root_that_is_no_text_keeps_no_session_from_its_deletion() {
        // `printf '\x2f\xff' | sha256sum`
        const NO_TEXT: &str = "ce4db70e8ac268d1711ce53fb3a1493dc5c2281b6141bdd0036b8076a7fdbbb2";
        for roots in [&["/acme"][..], &[]] {
            let (_dir, store) = session_of(roots, &[(ACME, true), (GLOBEX, true)]);
            let root = "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('session',X'2FFF',1);";
            store.execute_tag_sql_for_test(root).unwrap();
            let answer = hand_in(&store, route_of("/acme", None), "typed");
            let is_refused = answer == CaptureEnqueue::ProjectMismatch;
            assert_eq!(is_refused, roots.is_empty(), "{roots:?}");
            let deleted = deletes(&store, &[ACME.to_owned()], true, 5);
            assert_eq!(deleted.unwrap().rows, 2 + 2 * roots.len(), "{roots:?}");
            let marks = [ACME, GLOBEX, NO_TEXT];
            assert_eq!(queues_of(&store), marks, "{roots:?}: the marks");
        }
        // Nor is it the directory whose name is the text that stands for it.
        let (_dir, store) = session_of(&[], &[]);
        store.execute_tag_sql_for_test("INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('session',X'2FFF',1);").unwrap();
        let named = hand_in(&store, route_of("/\u{fffd}", None), "typed");
        assert_eq!(named, CaptureEnqueue::ProjectMismatch);
    }

    /// A mark is no message: no status and no count of what was given up holds it, also by the statement of a build that
    /// knows no marks; another project's session and another person's of the id are taken beside it; and a second deletion
    /// takes no row. Fails for a mark with an error that a status counts, and for a refusal or a deletion that takes a mark
    /// for a row of the session.
    #[test]
    fn a_mark_is_counted_nowhere_refuses_nobody_and_is_no_row_of_a_second_deletion() {
        const EARLIER_STATUS_SQL: &str = "SELECT COALESCE(SUM(commit_seq IS NULL AND abandoned_at_ms IS NULL),0),COALESCE(SUM(prepared_json IS NOT NULL),0),COALESCE(SUM(commit_seq IS NOT NULL),0),COALESCE(SUM(commit_seq IS NULL AND last_error IS NOT NULL AND NOT (abandoned_at_ms IS NOT NULL AND last_error IN ('dropped_by_user','project_deleted'))),0) FROM memory_capture_jobs WHERE project=?1";
        let (dir, store) = session_of(&[], &[(ACME, true)]);
        let own = [ACME.to_owned()];
        // At the present time: the count of what was given up, which a store takes over at its opening, is of a week.
        let now = crate::current_time_ms();
        assert_eq!(deletes(&store, &own, false, now).unwrap().rows, 1);
        assert_eq!(marks_of(&store), [(ACME.to_owned(), now)]);
        let status = store.memory_capture_status(ACME).unwrap();
        assert_eq!(status, CaptureQueueStatus::default());
        let earlier = |conn: &GuardedConn<'_>| {
            conn.query_row(EARLIER_STATUS_SQL, [ACME], |row| {
                Ok([0, 1, 2, 3].map(|column| row.get_unwrap::<_, i64>(column)))
            })
        };
        assert_eq!(store.with_conn_for_test(earlier).unwrap(), [0; 4]);
        let overview = store.memory_capture_overview(now + 1, &HashSet::new());
        assert_eq!(overview.unwrap().given_up, 0);
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(store.kept_given_up_captures(now + 1), None);
        assert_eq!(deletes(&store, &own, false, now + 2).unwrap().rows, 0);
        // The lookup of where a message stands among the queue's rows takes no mark for a message.
        let later = CaptureSource {
            project: ACME,
            message_id: "later",
            ..source("Run the linter before each commit.")
        };
        accepted(store.enqueue_memory_capture(later, now + 3).unwrap());
        let named = ["", "later"].map(|id| ("session".to_owned(), id.to_owned()));
        let behind = store
            .memory_captures_queued_behind(ACME, 0, &named)
            .unwrap();
        let named: Vec<_> = behind.keys().map(|(_, id)| id.as_str()).collect();
        assert_eq!(named, ["later"]);
        store
            .execute_tag_sql_for_test("DELETE FROM memory_capture_jobs WHERE message_id<>'';")
            .unwrap();

        let bob = format!("{ACME}:principal:bob");
        for project in [GLOBEX, &bob] {
            let offer = CaptureSource {
                project,
                ..source("Run the linter before each commit.")
            };
            accepted(store.enqueue_memory_capture(offer, now + 4).unwrap());
            let gone = "DELETE FROM memory_capture_jobs WHERE message_id<>'';";
            store.execute_tag_sql_for_test(gone).unwrap();
        }
    }

    /// A refused message leaves its record in each other queue of the project that holds the session, and a queue that
    /// holds the mark of a deletion alone holds none. Her deletion takes her queues and leaves his row. Her message behind
    /// it is refused for his row and recorded in his queue alone, and his next message is taken. Fails for a record under
    /// the mark of the queue that names nobody, which keeps his own session out of his queue.
    #[test]
    fn a_refused_message_leaves_no_record_in_a_queue_that_holds_a_mark_alone() {
        let (_dir, store) = session_of(&[], &[]);
        let [alice, bob] = ["alice", "bob"].map(|name| format!("{ACME}:principal:{name}"));
        let offer = |project: &str, message_id: &str, now_ms| {
            let offered = CaptureSource {
                project,
                message_id,
                ..source("Run the linter before each commit.")
            };
            store.enqueue_memory_capture(offered, now_ms).unwrap()
        };
        accepted(offer(&bob, "his", 1));
        let own = [alice.clone(), ACME.to_owned()];
        assert_eq!(deletes(&store, &own, false, 2).unwrap().rows, 0);
        assert_eq!(offer(&alice, "hers", 3), CaptureEnqueue::ProjectMismatch);
        accepted(offer(&bob, "his-next", 4));
        assert_eq!(queues_of(&store), [ACME, &alice, &bob, &bob, &bob]);
    }

    /// No message can be taken for a mark. Fails for a store that lets one in with an empty id.
    #[test]
    fn a_source_with_no_message_id_is_refused() {
        let (_dir, store) = session_of(&[], &[]);
        let offer = |message_id| {
            let offered = CaptureSource {
                message_id,
                ..source("Run the linter before each commit.")
            };
            store.enqueue_memory_capture(offered, 2)
        };
        assert!(offer("").is_err());
        assert_eq!(queues_of(&store), Vec::<String>::new());
        accepted(offer("m1").unwrap());
    }

    /// A mark is the queue's whose deletion left it: another project's delete moves it not, and a second one of its own
    /// moves its time, by a clock that was set back not at all. Fails for a mark by the id alone, for one row for each
    /// deletion, and for one that takes the last time that it is handed.
    #[test]
    fn a_mark_is_of_its_own_project_and_keeps_the_latest_time() {
        let (_dir, store) = session_of(&[], &[]);
        for (project, at) in [(ACME, 10), (GLOBEX, 20), (ACME, 30), (ACME, 25)] {
            let own = [project.to_owned()];
            assert_eq!(deletes(&store, &own, false, at).unwrap().rows, 0);
        }
        let of = |project: &str| store.session_deleted_at("session", &[project.to_owned()]);
        assert_eq!(of(ACME).unwrap(), Some(30));
        assert_eq!(of(GLOBEX).unwrap(), Some(20));
        assert_eq!(of(INITECH).unwrap(), None);
        let marks = [(ACME.to_owned(), 30), (GLOBEX.to_owned(), 20)];
        assert_eq!(marks_of(&store), marks);
        let times =
            "SELECT created_at_ms,abandoned_at_ms FROM memory_capture_jobs WHERE project=?1";
        let times = store.with_conn_for_test(|conn| {
            conn.query_row(times, [ACME], |row| {
                Ok((row.get_unwrap(0), row.get_unwrap(1)))
            })
        });
        assert_eq!(times.unwrap(), (30_i64, 30_i64), "one time in both columns");
        let other = store.session_deleted_at("another", &[ACME.to_owned()]);
        assert_eq!(other.unwrap(), None);
        // A route of a root that is gone reads two queues, and the later of their marks holds.
        let both = [GLOBEX.to_owned(), ACME.to_owned()];
        assert_eq!(
            store.session_deleted_at("session", &both).unwrap(),
            Some(30)
        );
    }

    /// Behind the delete of alice's route a mark stands for her and for nobody in each project that the deletion was for,
    /// the one of the earlier write among them, and for bob in none, though his row went. Fails for a mark in each queue that
    /// lost a row, for one under nobody alone, behind which her own messages in a further project come back, and for a deletion that leaves out what the earlier write ended.
    #[test]
    fn a_deletion_marks_its_own_persons_queues_and_nobodys_and_no_other_persons() {
        let of = |project: &str, name: &str| format!("{project}:principal:{name}");
        let own = [of(ACME, "alice")];
        let bobs = of(ACME, "bob");
        let (_dir, store) = session_of(&["/acme", "/globex"], &[(&own[0], true), (&bobs, true)]);
        let ended_for = BTreeSet::from([INITECH.to_owned()]);
        let asked = AskedLineage {
            is_proven: true,
            is_marked: false,
        };
        let deleted = store.delete_session_of("session", "/notes", &own, asked, ended_for, 5);
        let projects = Vec::from_iter(deleted.unwrap().unwrap().projects);
        assert_eq!(projects, [INITECH, ACME, GLOBEX]);
        let marked = [INITECH, ACME, GLOBEX]
            .iter()
            .flat_map(|project| [(*project).to_owned(), of(project, "alice")])
            .map(|key| (key, 5));
        assert_eq!(marks_of(&store), Vec::from_iter(marked));
        assert_eq!(store.session_deleted_at("session", &[bobs]).unwrap(), None);
    }

    /// The deletion of a session that the queue holds nothing of leaves a mark all the same. One that the store rolls back
    /// behind the marks leaves none, and neither does one of an id that the scan reads as a secret, which no enqueue takes.
    #[test]
    fn a_deletion_marks_a_session_with_no_row_and_one_that_is_rolled_back_marks_none() {
        let (_dir, store) = session_of(&["/acme"], &[]);
        let own = [ACME.to_owned()];
        let fails = "CREATE TRIGGER fails BEFORE DELETE ON transform_session_roots
                     BEGIN SELECT RAISE(ABORT,'kept'); END;";
        store.execute_tag_sql_for_test(fails).unwrap();
        assert!(deletes(&store, &own, true, 5).is_err());
        assert_eq!(marks_of(&store), []);
        store
            .execute_tag_sql_for_test("DROP TRIGGER fails;")
            .unwrap();
        assert_eq!(deletes(&store, &own, true, 5).unwrap().rows, 1);
        assert_eq!(marks_of(&store), [(ACME.to_owned(), 5)]);

        let flagged = ["password", "made-up"].join("=");
        let asked = AskedLineage {
            is_proven: false,
            is_marked: false,
        };
        let deleted = store.delete_session_of(&flagged, "/notes", &own, asked, BTreeSet::new(), 6);
        assert_eq!(deleted.unwrap().unwrap().rows, 0);
        assert_eq!(marks_of(&store), [(ACME.to_owned(), 5)]);
    }

    /// A mark that the store does not write fails its deletion, which then takes nothing: a first one that a trigger keeps
    /// out, and a later time that a trigger keeps from a mark that stands. Fails for a delete that answers behind a write
    /// that changed no row.
    #[test]
    fn a_mark_that_is_not_written_fails_its_deletion() {
        let (_dir, store) = session_of(&[], &[(ACME, true)]);
        let own = [ACME.to_owned()];
        let skip = |on: &str, row: &str| {
            let skips = format!(
                "CREATE TRIGGER skips BEFORE {on} ON memory_capture_jobs WHEN {row}.message_id=''
                 BEGIN SELECT RAISE(IGNORE); END;"
            );
            store.execute_tag_sql_for_test(&skips).unwrap();
        };
        let drop_it = || {
            store
                .execute_tag_sql_for_test("DROP TRIGGER skips;")
                .unwrap()
        };
        skip("INSERT", "NEW");
        assert!(deletes(&store, &own, false, 5).is_err());
        assert_eq!(queues_of(&store), [ACME], "the message stands");
        assert_eq!(marks_of(&store), []);
        drop_it();
        assert_eq!(deletes(&store, &own, false, 5).unwrap().rows, 1);
        skip("UPDATE", "OLD");
        assert!(deletes(&store, &own, false, 9).is_err());
        drop_it();
        assert_eq!(marks_of(&store), [(ACME.to_owned(), 5)]);
    }

    /// The mark of a deletion is no witness of the clock. A second deletion moves its time and leaves its number, so it
    /// stands ahead of a source that arrived between the two, with a later clock than that source's. Fails for a read of
    /// the clock that takes a mark for a row that arrived: it tells a clock set back where none was.
    #[test]
    fn a_mark_that_a_second_deletion_moved_shows_no_clock_set_back() {
        let (_dir, store) = session_of(&[], &[]);
        let own = [ACME.to_owned()];
        deletes(&store, &own, false, 10).unwrap();
        let between = CaptureSource {
            project: ACME,
            session_id: "another",
            ..source("Run the linter before each commit.")
        };
        accepted(store.enqueue_memory_capture(between, 20).unwrap());
        deletes(&store, &own, false, 30).unwrap();
        assert_eq!(marks_of(&store), [(ACME.to_owned(), 30)]);
        let jobs = store.pending_memory_captures(ACME, "pi", 100).unwrap();
        assert_eq!(jobs.len(), 1);
        let is_shown = store.memory_capture_clock_was_set_back(&jobs[0]);
        assert!(!is_shown.unwrap());
    }

    /// A store keeps a mark for 30 days under its id, so the id's form stands: a mark laid by hand under the digest that
    /// `sha256sum` gives for the word, the queue's key and the session, each on a line of its own, is read, and a deletion
    /// moves it and adds no row. Fails for another word or another framing, behind which a store's marks are found no more.
    #[test]
    fn a_mark_is_found_under_the_id_that_a_store_holds() {
        const STORED: &str = "ac64e852206be637fdd052e5febefaeb6f024900f07e8f6d1e3443bc0a6a0151";
        let (_dir, store) = session_of(&[], &[]);
        let mark = format!(
            "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,last_error,created_at_ms,abandoned_at_ms)
             VALUES ('{STORED}','{ACME}','none','session','','user','','dropped_by_user',5,5);"
        );
        store.execute_tag_sql_for_test(&mark).unwrap();
        let own = [ACME.to_owned()];
        let read = store.session_deleted_at("session", &own);
        assert_eq!(read.unwrap(), Some(5));
        assert_eq!(deletes(&store, &own, false, 9).unwrap().rows, 0);
        assert_eq!(marks_of(&store), [(ACME.to_owned(), 9)]);
    }

    /// A mark whose time is no integer is given the time of the next deletion, and stays one row. One with no time at all is
    /// no mark to the deletion, which takes it and lays its own. Until then the read of the mark fails, also where the route's
    /// other queue holds a whole mark with a later time. Fails for a write that keeps what stands, behind which the
    /// read of the mark fails each hand-in of the session, for one that repairs a text alone, and for a read that takes a
    /// missing time for no deletion or lets a whole mark hide a damaged one.
    #[test]
    fn a_deletion_repairs_a_mark_whose_time_is_no_integer() {
        for damaged in ["'damaged'", "9.5", "NULL"] {
            let (_dir, store) = session_of(&[], &[]);
            let own = [ACME.to_owned()];
            deletes(&store, &own, false, 5).unwrap();
            deletes(&store, &[GLOBEX.to_owned()], false, 20).unwrap();
            let damage = format!(
                "UPDATE memory_capture_jobs SET abandoned_at_ms={damaged} WHERE project='{ACME}';"
            );
            store.execute_tag_sql_for_test(&damage).unwrap();
            let both = [ACME.to_owned(), GLOBEX.to_owned()];
            for queues in [&own[..], &both[..]] {
                let unread = store.session_deleted_at("session", queues);
                assert!(unread.is_err(), "{damaged}: {unread:?}");
            }
            let whole = store.session_deleted_at("session", &both[1..]);
            assert_eq!(whole.unwrap(), Some(20), "{damaged}");
            deletes(&store, &own, false, 3).unwrap();
            let read = store.session_deleted_at("session", &own);
            assert_eq!(read.unwrap(), Some(3), "{damaged}");
            assert_eq!(queues_of(&store), [ACME, GLOBEX], "{damaged}");
        }
    }

    /// A row with no message id that holds a text is no mark: a deletion of its session takes and counts it, and it keeps
    /// another project's message out as any row of the session does. The store writes none such; the rows are laid by hand.
    /// Where the write of ahead of the Kernel's step comes first, as in a daemon, the text goes with that. Fails for a rule
    /// that takes each row with no message id for a mark.
    #[test]
    fn a_row_with_no_message_id_that_holds_a_text_is_no_mark() {
        let waits = format!(
            "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
             VALUES ('nameless','{GLOBEX}','pi','session','','user','A fact.',1);"
        );
        let (_dir, store) = session_of(&[], &[]);
        store.execute_tag_sql_for_test(&waits).unwrap();
        let offer = CaptureSource {
            project: ACME,
            ..source("Run the linter before each commit.")
        };
        let refused = store.enqueue_memory_capture(offer, 2).unwrap();
        assert_eq!(refused, CaptureEnqueue::ProjectMismatch);
        let own = [GLOBEX.to_owned()];
        let texts = || {
            let texts = "SELECT COUNT(*) FROM memory_capture_jobs WHERE text<>''";
            let read =
                |conn: &GuardedConn<'_>| conn.query_row(texts, [], |row| row.get::<_, i64>(0));
            store.with_conn_for_test(read).unwrap()
        };
        assert_eq!(texts(), 1);
        assert_eq!(deletes(&store, &own, false, 5).unwrap().rows, 1);
        assert_eq!(texts(), 0);
        assert_eq!(marks_of(&store), [(GLOBEX.to_owned(), 5)]);

        store.execute_tag_sql_for_test(&waits).unwrap();
        let ended = store.abandon_captures_of_session("session", &own, false, 6);
        assert!(ended.unwrap().contains(GLOBEX));
        assert_eq!(texts(), 0, "ahead of the Kernel's step");
        deletes(&store, &own, false, 7).unwrap();
        let marked = store.session_deleted_at("session", &own);
        assert_eq!(marked.unwrap(), Some(7));
    }

    /// A mark stands for 30 days by the clock at the prune ahead, as each abandoned row does, and then goes.
    #[test]
    fn a_prune_ends_a_mark_behind_30_days() {
        let (_dir, store) = session_of(&[], &[]);
        let own = [ACME.to_owned()];
        deletes(&store, &own, false, DAY_MS).unwrap();
        let over = 31 * DAY_MS;
        for (now_ms, pruned) in [(over, 0), (over + HOUR_MS, 0), (over + 2 * HOUR_MS, 1)] {
            let stands = store.session_deleted_at("session", &own).unwrap();
            assert_eq!(stands, Some(DAY_MS), "ahead of {now_ms}");
            assert_eq!(store.sweep_memory_captures(now_ms).unwrap(), pruned);
        }
        assert_eq!(store.session_deleted_at("session", &own).unwrap(), None);
        assert_eq!(queues_of(&store), Vec::<String>::new());
    }

    /// A row that its deletion does not remove still holds the message, so the deletion fails and leaves the session whole.
    /// Fails for a deletion that passes over the count of removed rows.
    #[test]
    fn a_deletion_that_leaves_a_row_fails_and_changes_nothing() {
        let (_dir, store) = session_of(&["/acme"], &[(ACME, true), (GLOBEX, true)]);
        let keeps = format!(
            "CREATE TRIGGER keeps BEFORE DELETE ON memory_capture_jobs WHEN OLD.project='{GLOBEX}'
             BEGIN SELECT RAISE(IGNORE); END;"
        );
        store.execute_tag_sql_for_test(&keeps).unwrap();
        let own = [ACME.to_owned()];
        let failed = deletes(&store, &own, true, 5);
        assert!(failed.is_err());
        assert_eq!(queues_of(&store), [ACME, GLOBEX]);
        let overview = store.memory_capture_overview(2, &HashSet::new()).unwrap();
        assert_eq!((overview.waiting, overview.ended_since_open), (2, 0));
        let texts = "SELECT COUNT(*) FROM memory_capture_jobs WHERE text='A fact.'";
        let texts =
            store.with_conn_for_test(|conn| conn.query_row(texts, [], |row| row.get::<_, i64>(0)));
        assert_eq!(texts.unwrap(), 2);

        store
            .execute_tag_sql_for_test("DROP TRIGGER keeps;")
            .unwrap();
        let deleted = deletes(&store, &own, true, 5);
        assert_eq!(deleted.unwrap().rows, 2, "its own row and the lineage's");
    }

    /// The limit of 8,192 waiting sources is one for the store: eight principals of one project, each at its 1,024, leave
    /// no room to another project. Fails for a limit that counts by the project.
    #[test]
    fn eight_principals_of_one_project_fill_the_queue_for_every_other() {
        let (_dir, store) = session_of(&[], &[]);
        let rows = format!(
            "WITH RECURSIVE n(at) AS (SELECT 1 UNION ALL SELECT at+1 FROM n WHERE at<8192)
             INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
             SELECT 'job-'||at,'{ACME}:principal:'||(at%8),'pi','theirs','m-'||at,'user','A fact.',1 FROM n;"
        );
        store.execute_tag_sql_for_test(&rows).unwrap();
        let offer = |project, session_id| {
            let offered = CaptureSource {
                project,
                session_id,
                ..source("Run the linter before each commit.")
            };
            store.enqueue_memory_capture(offered, 2).unwrap()
        };
        assert_eq!(offer(GLOBEX, "session"), CaptureEnqueue::Full);
        let one_fewer = "DELETE FROM memory_capture_jobs WHERE job_id='job-1';";
        store.execute_tag_sql_for_test(one_fewer).unwrap();
        accepted(offer(GLOBEX, "session"));
        assert_eq!(offer(INITECH, "another"), CaptureEnqueue::Full);
    }

    /// A deletion on a route where the session is proven takes every row of it, and one where it is not its route's own
    /// rows, with those of the project that name nobody where the route names a person. It counts these alone, also where
    /// it takes others. The first is for its own project, each of the lineage and each whose waiting source it took, and
    /// the row of `/initech` is finished; the second is for its own project alone, also where a first pass there has given
    /// the session lineage since the question. One that was proven and finds the lineage gone, as behind
    /// another deletion, is as the second. Fails for a deletion by the id alone, one of the route's own
    /// rows alone, one that takes another person's rows, and a count of another person's or another project's.
    #[test]
    fn a_deletion_takes_every_queue_of_a_proven_session_and_else_its_own() {
        let [acme_alice, acme_bob] =
            ["alice", "bob"].map(|name| format!("{ACME}:principal:{name}"));
        let queues = [
            (ACME, true),
            (&acme_alice, true),
            (&acme_bob, true),
            (GLOBEX, true),
            (INITECH, false),
        ];
        for (roots, is_proven, own, counted, kept, projects) in [
            (
                &[][..],
                false,
                ACME,
                1,
                &[INITECH, &acme_alice, &acme_bob, GLOBEX][..],
                &[ACME][..],
            ),
            (
                &[],
                false,
                &acme_alice,
                2,
                &[INITECH, &acme_bob, GLOBEX],
                &[ACME],
            ),
            (
                &[],
                true,
                &acme_alice,
                2,
                &[INITECH, &acme_bob, GLOBEX],
                &[ACME],
            ),
            (
                &["/acme"],
                false,
                ACME,
                1,
                &[INITECH, &acme_alice, &acme_bob, GLOBEX],
                &[ACME],
            ),
            (&["/acme"], true, ACME, 1, &[], &[ACME, GLOBEX]),
            (&["/acme"], true, &acme_alice, 2, &[], &[ACME, GLOBEX]),
            (
                &["/acme", "/initech"],
                true,
                ACME,
                1,
                &[],
                &[INITECH, ACME, GLOBEX],
            ),
        ] {
            let case = format!("lineage on {roots:?}, proven {is_proven}, a route of {own}");
            let (_dir, store) = session_of(roots, &queues);
            let deleted = deletes(&store, &[own.to_owned()], is_proven, 5).unwrap();
            // Behind it stands a mark for each project that it was for, under nobody and under the route's person.
            let person = own.strip_prefix(ACME).unwrap();
            let marks = projects.iter().flat_map(|project| {
                BTreeSet::from([(*project).to_owned(), format!("{project}{person}")])
            });
            let mut left: Vec<String> = kept.iter().map(|key| (*key).to_owned()).collect();
            left.extend(marks);
            left.sort();
            assert_eq!(queues_of(&store), left, "{case}");
            assert_eq!(
                deleted.rows,
                counted + roots.len(),
                "{case}: its own rows and the lineage's"
            );
            assert!(
                deleted.projects.iter().eq(projects),
                "{case}: {:?}",
                deleted.projects
            );
            let waited = queues
                .iter()
                .filter(|(key, waits)| *waits && !kept.contains(key))
                .count();
            let overview = store.memory_capture_overview(2, &HashSet::new()).unwrap();
            assert_eq!(overview.ended_since_open, waited as u64, "{case}");
        }
    }

    /// Behind a pass on the project a delete of alice's route takes each row of the session. Her own is counted, and so is
    /// one that names nobody, which can be hers of before she took a name. Bob's goes and is not told.
    #[test]
    fn a_deletion_counts_a_persons_own_rows_and_those_of_nobody_and_no_other_persons() {
        let [alice, bob] = ["alice", "bob"].map(|name| format!("{ACME}:principal:{name}"));
        for (held, counted) in [(alice.as_str(), 1), (ACME, 1), (bob.as_str(), 0)] {
            let (_dir, store) = session_of(&["/acme"], &[(held, true)]);
            let deleted = deletes(&store, std::slice::from_ref(&alice), true, 5).unwrap();
            assert_eq!(deleted.rows, 1 + counted, "the lineage's row beside {held}");
            let overview = store.memory_capture_overview(2, &HashSet::new()).unwrap();
            assert_eq!(overview.ended_since_open, 1, "{held} is taken");
        }
    }

    #[test]
    fn capture_failure_and_session_deletion_do_not_report_success() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let id = accepted(
            store
                .enqueue_memory_capture(source("Keep pending work."), 1)
                .unwrap(),
        );
        let row = store.capture_row_for_test("/project", &id);
        store
            .fail_memory_capture(row, "provider_failed", 100, true, 0)
            .unwrap();
        assert_eq!(
            store.memory_capture_status("/project").unwrap(),
            CaptureQueueStatus {
                pending: 1,
                prepared: 0,
                completed: 0,
                failed: 1
            }
        );
        assert!(
            store
                .pending_memory_captures("/project", "pi", 99)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            store
                .pending_memory_captures("/project", "pi", 100)
                .unwrap()
                .len(),
            1
        );
        assert!(!store.complete_memory_capture(row, 7).unwrap());
        store.delete_session("session", "/project").unwrap();
        assert!(!store.begin_memory_capture_attempt(row, 101).unwrap());
        assert_eq!(store.prepare_memory_capture(row, "[]").unwrap(), None);
    }

    /// Each source of two projects is brought into one state through the store's own writes at clock readings
    /// chosen by hand, and the overview is held to the counts and times worked out from those readings. An overview
    /// that took a finished source for pending, a source whose pause has ended for paused, every row of a deleted
    /// session for ended, or the last pause's end for the next one fails here. So does one that let a pause
    /// further ahead than six hours hold nothing, counted a leased source by its pause, or left a leased or a planned
    /// source out of the age.
    #[test]
    fn the_overview_counts_each_pending_source_once_and_what_left_the_queue() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer =
            |project: &'static str, session: &'static str, message: &'static str, at: i64| {
                let offered = CaptureSource {
                    project,
                    session_id: session,
                    message_id: message,
                    ..source("Run the linter before each commit.")
                };
                let id = accepted(store.enqueue_memory_capture(offered, at).unwrap());
                (project, id)
            };
        fn row<'a>(store: &MemoryStore, (project, id): &'a (&str, String)) -> CaptureRow<'a> {
            store.capture_row_for_test(project, id)
        }
        // Never dispatched: waiting, and the oldest.
        let oldest = offer("/project", "one", "a", 1_000);
        let oldest = row(&store, &oldest);
        // Dispatched once and given back with no failure recorded: retrying.
        let given_back = offer("/project", "one", "b", 2_000);
        let given_back = row(&store, &given_back);
        assert!(
            store
                .begin_memory_capture_attempt(given_back, 3_000)
                .unwrap()
        );
        store
            .fail_memory_capture(given_back, "provider_unavailable", 3_000, false, 2_500)
            .unwrap();
        // Three recorded failures at 10,000: paused for six hours from there.
        let resting = offer("/other", "two", "c", 3_000);
        let resting = row(&store, &resting);
        // Three more at 12,000, in the first project: paused for six hours from there, the later end.
        let resting_longer = offer("/project", "one", "d", 3_500);
        let resting_longer = row(&store, &resting_longer);
        // A recorded failure follows a dispatch.
        let fails = |source: CaptureRow<'_>, now_ms: i64| {
            assert!(store.begin_memory_capture_attempt(source, 0).unwrap());
            store
                .fail_memory_capture(source, "model_failed", 0, true, now_ms)
                .unwrap();
        };
        for _ in 0..3 {
            fails(resting, 10_000);
            fails(resting_longer, 12_000);
        }
        // A frozen plan that no commit has completed: prepared.
        let planned = offer("/project", "one", "e", 4_000);
        let planned = row(&store, &planned);
        assert!(store.begin_memory_capture_attempt(planned, 0).unwrap());
        store.prepare_memory_capture(planned, "[]").unwrap();
        // Two completed, in the session that is deleted below: stored, and not ended. A repeated completion changes no
        // row and counts nothing.
        for message in ["f", "f-2"] {
            let stored = offer("/other", "gone", message, 5_000);
            let stored = row(&store, &stored);
            assert!(store.begin_memory_capture_attempt(stored, 0).unwrap());
            store.prepare_memory_capture(stored, "[]").unwrap();
            assert!(store.complete_memory_capture(stored, 7).unwrap());
            assert!(!store.complete_memory_capture(stored, 7).unwrap());
        }
        // Nine recorded failures: given up.
        let failing = offer("/project", "one", "g", 6_000);
        let failing = row(&store, &failing);
        for _ in 0..9 {
            fails(failing, 15_000);
        }
        // Three pending when their session is deleted: ended.
        for message in ["h", "h-2", "h-3"] {
            offer("/other", "gone", message, 7_000);
        }
        store.delete_session("gone", "/other").unwrap();
        // Dispatched and under a lease of the caller: leased, and not retrying.
        let out = offer("/project", "one", "i", 8_000);
        let out = row(&store, &out);
        assert!(store.begin_memory_capture_attempt(out, 0).unwrap());
        let leased = HashSet::from([out.rowid]);

        let at = |now_ms: i64| store.memory_capture_overview(now_ms, &leased).unwrap();
        let six_hours = 6 * 60 * 60 * 1000;
        let overview = CaptureQueueOverview {
            waiting: 1,
            leased: 1,
            retrying: 1,
            paused: 2,
            prepared: 1,
            oldest_pending_age_ms: 19_000,
            next_pause_end_in_ms: 10_000 + six_hours - 20_000,
            stored_since_open: 2,
            given_up: 1,
            ended_since_open: 3,
            refused_since_open: 0,
        };
        assert_eq!(at(20_000), overview);
        // At the first pause's end its source is given back, and the other one rests on.
        let later = at(10_000 + six_hours as i64);
        assert_eq!((later.retrying, later.paused), (2, 1));
        assert_eq!(later.next_pause_end_in_ms, 2_000);
        // At the reading that wrote the first pause it stands its whole six hours ahead and holds its source. The other
        // one, which a later reading wrote two seconds further ahead, holds its source as well.
        let written = at(10_000);
        assert_eq!((written.retrying, written.paused), (1, 2));
        assert_eq!(written.next_pause_end_in_ms, six_hours);
        // By a clock that went back behind each writing, each pause stands further ahead than its writer stored it and
        // still holds its source, and no source has an age.
        let back = at(500);
        assert_eq!((back.retrying, back.paused, back.prepared), (1, 2, 1));
        assert_eq!(
            (back.oldest_pending_age_ms, back.next_pause_end_in_ms),
            (0, 10_000 + six_hours - 500)
        );
        // A lease goes ahead of a frozen plan, and a plan ahead of a pause, which then ends no wait of a paused source.
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET paused_until_ms=20001 WHERE prepared_json IS NOT NULL",
            )
            .unwrap();
        assert_eq!(at(20_000), overview);
        let with_plan = HashSet::from([out.rowid, planned.rowid]);
        let both = store.memory_capture_overview(20_000, &with_plan).unwrap();
        assert_eq!((both.leased, both.prepared), (2, 0));
        // A lease goes ahead of a pause as well, so the pause of a leased source is not the next one to end. The age is
        // of the oldest pending source in whatever state: under a lease here, and holding a plan further down. A row
        // of the caller's set that is pending no longer, as the one given up, counts nowhere.
        let resting_and_oldest = HashSet::from([resting.rowid, oldest.rowid, failing.rowid]);
        let held = store.memory_capture_overview(20_000, &resting_and_oldest);
        let held = held.unwrap();
        assert_eq!((held.waiting, held.leased, held.paused), (0, 2, 1));
        assert_eq!(held.next_pause_end_in_ms, 12_000 + six_hours - 20_000);
        assert_eq!(held.oldest_pending_age_ms, 19_000);
        // The first pause to end is the next one wherever the walk of the queue meets it: `/other` stands ahead there, and
        // now has the later end.
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET paused_until_ms=paused_until_ms+3000 WHERE project='/other' AND paused_until_ms>0",
            )
            .unwrap();
        assert_eq!(at(20_000).next_pause_end_in_ms, 12_000 + six_hours - 20_000);
        // An end that a clock ahead stored eight hours off holds its source until a claim sets it nearer, and the
        // overview tells that distance: 20,000 ms and eight hours are 28,820,000 ms.
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET paused_until_ms=28820000 WHERE prepared_json IS NULL AND paused_until_ms>0",
            )
            .unwrap();
        let far = at(20_000);
        assert_eq!(
            (far.paused, far.next_pause_end_in_ms),
            (2, 8 * 60 * 60 * 1000)
        );
        // With no lease of the caller the dispatched source is one that is given back.
        let unleased = store
            .memory_capture_overview(20_000, &HashSet::new())
            .unwrap();
        assert_eq!((unleased.leased, unleased.retrying), (0, 2));
        store
            .execute_tag_sql_for_test(
                "UPDATE memory_capture_jobs SET created_at_ms=500 WHERE prepared_json IS NOT NULL",
            )
            .unwrap();
        assert_eq!(at(20_000).oldest_pending_age_ms, 19_500);

        // A project at its bound of 1,024 pending sources refuses each further one, which is counted. An offer refused
        // for its session's project is not.
        store
            .execute_tag_sql_for_test(
                "WITH RECURSIVE n(at) AS (SELECT 1024 UNION ALL SELECT at-1 FROM n WHERE at>1)
                 INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
                 SELECT 'job-'||at,'/full','pi','three','native-'||at,'user','A project fact.',9000+at FROM n",
            )
            .unwrap();
        for (session_id, answer) in [
            ("three", CaptureEnqueue::Full),
            ("one", CaptureEnqueue::ProjectMismatch),
            ("three", CaptureEnqueue::Full),
        ] {
            let refused = CaptureSource {
                project: "/full",
                session_id,
                message_id: "one-more",
                ..source("One more project fact.")
            };
            let offered = store.enqueue_memory_capture(refused, 20_000).unwrap();
            assert_eq!(offered, answer);
        }
        let full = at(20_000);
        assert_eq!((full.waiting, full.refused_since_open), (1_025, 2));

        // A store that is opened again counts from zero but for what it still holds, and its pauses have ended.
        drop(store);
        let reopened = MemoryStore::open_for_test(dir.path(), "capture");
        let fresh = reopened
            .memory_capture_overview(20_000, &HashSet::new())
            .unwrap();
        assert_eq!(
            (
                fresh.stored_since_open,
                fresh.given_up,
                fresh.ended_since_open,
                fresh.refused_since_open,
            ),
            (0, 1, 0, 0)
        );
        assert_eq!((fresh.paused, fresh.retrying, fresh.prepared), (0, 4, 1));
    }

    /// Two sources of two sessions, each in a project of its own, are given up at one reading of the clock and are held
    /// behind a start of the store. A count kept in memory since the store opened reads 0 there, and a count of one
    /// project's rows reads 1 where both stand. One that a deletion did not lower would stand at 2 behind the session's
    /// deletion, and at 1 behind the prune that comes 30 days after the abandonment. What the user dropped is abandoned
    /// too, was not given up, and moves no count.
    #[test]
    fn a_given_up_source_is_counted_behind_a_start() {
        const GIVEN_UP_AT: i64 = 1_700_000_000_000;
        const HOUR: i64 = 60 * 60 * 1000;
        const THIRTY_DAYS: i64 = 30 * 24 * HOUR;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer =
            |store: &MemoryStore, at: i64, project: &str, session_id: &str, message_id: &str| {
                let offered = CaptureSource {
                    project,
                    session_id,
                    message_id,
                    ..source("Run the linter before each commit.")
                };
                accepted(store.enqueue_memory_capture(offered, at).unwrap())
            };
        let given_up = |store: &MemoryStore, at: i64| {
            let overview = store.memory_capture_overview(at, &HashSet::new());
            overview.unwrap().given_up
        };
        for (project, session) in [("/project", "kept"), ("/other", "deleted")] {
            let id = offer(&store, GIVEN_UP_AT, project, session, "failing");
            let failing = store.capture_row_for_test(project, &id);
            for failure in 1..=9 {
                assert!(store.begin_memory_capture_attempt(failing, 0).unwrap());
                let before = given_up(&store, GIVEN_UP_AT);
                store
                    .fail_memory_capture(failing, "model_failed", 0, true, GIVEN_UP_AT)
                    .unwrap();
                let added = given_up(&store, GIVEN_UP_AT) - before;
                assert_eq!(added, u64::from(failure == 9), "failure {failure}");
            }
        }
        let ahead = store.memory_capture_overview(GIVEN_UP_AT, &HashSet::new());
        offer(&store, GIVEN_UP_AT, "/project", "kept", "dropped");
        let dropped = store
            .drop_unprepared_captures("/project", "pi", false, None, GIVEN_UP_AT)
            .unwrap();
        assert_eq!(dropped.count, 1);
        let behind = store.memory_capture_overview(GIVEN_UP_AT, &HashSet::new());
        assert_eq!(behind.unwrap(), ahead.unwrap());
        assert_eq!(given_up(&store, GIVEN_UP_AT), 2);

        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        assert_eq!(given_up(&store, GIVEN_UP_AT), 2);

        store.delete_session("deleted", "/other").unwrap();
        let behind = store.memory_capture_overview(GIVEN_UP_AT, &HashSet::new());
        let behind = behind.unwrap();
        assert_eq!((behind.given_up, behind.ended_since_open), (1, 0));

        // The prune of an enqueue goes by the clock at the prune before it, an hour back. At the second one that is 30
        // days to the millisecond behind the abandonment, and at the third it is more.
        for (enqueued_at, held) in [
            (GIVEN_UP_AT + THIRTY_DAYS, 1),
            (GIVEN_UP_AT + THIRTY_DAYS + HOUR, 1),
            (GIVEN_UP_AT + THIRTY_DAYS + 2 * HOUR, 0),
        ] {
            let message = format!("at-{enqueued_at}");
            offer(&store, enqueued_at, "/project", "kept", &message);
            assert_eq!(given_up(&store, enqueued_at), held, "{enqueued_at}");
        }
    }

    /// The first prune behind a start is a sweep and expires nothing. The next one, a sweep or an enqueue of another
    /// project, expires what waited for 31 days. Its harness asked for it up to a minute ahead of the start. The sweep counts
    /// it as elsewhere since those asks are forgotten, and an enqueue of another project does so in any case.
    #[test]
    fn the_second_prune_behind_a_start_expires_what_nobody_asked_for_since() {
        for by_an_enqueue in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let waiting = source("An unread project fact.");
            let waiting = accepted(store.enqueue_memory_capture(waiting, 1).unwrap());
            let waiting = store.capture_row_for_test("/project", &waiting);
            let start = 1 + 31 * DAY_MS;
            asks(&store, "/project", start - 2 * HOUR_MS);
            asks(&store, "/project", start - 60_000);
            drop(store);
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            assert_eq!(store.sweep_memory_captures(start).unwrap(), 0);
            assert!(store.memory_capture_awaits_extraction(waiting).unwrap());
            if by_an_enqueue {
                let elsewhere = CaptureSource {
                    project: "/other",
                    session_id: "other",
                    ..source("A fact of another project.")
                };
                accepted(
                    store
                        .enqueue_memory_capture(elsewhere, start + HOUR_MS)
                        .unwrap(),
                );
            } else {
                assert_eq!(store.sweep_memory_captures(start + HOUR_MS).unwrap(), 1);
            }
            assert!(!store.memory_capture_awaits_extraction(waiting).unwrap());
            let told = store
                .take_given_up_captures(start + HOUR_MS, false)
                .unwrap();
            assert_eq!((told.sources, told.elsewhere), (1, 1), "{by_an_enqueue}");
        }
    }

    /// A queue was asked for two hours. Its seven days hold until its last ask lies 24 hours back, and no longer.
    #[test]
    fn a_sweep_forgets_a_queue_whose_last_ask_lies_a_day_back() {
        for (behind_the_last_ask, expired) in [(DAY_MS - 1, 1), (DAY_MS, 0)] {
            let dir = tempfile::tempdir().unwrap();
            let store = MemoryStore::open_for_test(dir.path(), "capture");
            let last_ask = 40 * DAY_MS;
            let now_ms = last_ask + behind_the_last_ask;
            let waiting = source("An unread project fact.");
            accepted(
                store
                    .enqueue_memory_capture(waiting, now_ms - 8 * DAY_MS)
                    .unwrap(),
            );
            asks(&store, "/project", last_ask - 2 * HOUR_MS);
            asks(&store, "/project", last_ask);
            assert_eq!(store.sweep_memory_captures(now_ms - HOUR_MS).unwrap(), 0);
            let swept = store.sweep_memory_captures(now_ms).unwrap();
            assert_eq!(swept, expired, "{behind_the_last_ask} ms");
        }
    }

    /// The count stands across a start of the daemon and falls with no enqueue, at the first sweep whose reading before it
    /// lies more than 30 days behind the abandonment.
    #[test]
    fn a_sweep_takes_a_given_up_source_out_of_the_count() {
        const T: i64 = 1_700_000_000_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let given_up = source("Run the linter before each commit.");
        let id = accepted(store.enqueue_memory_capture(given_up, T).unwrap());
        let row = store.capture_row_for_test("/project", &id);
        for _ in 0..MAX_CAPTURE_ATTEMPTS {
            store
                .fail_memory_capture(row, "model_failed", 0, true, T)
                .unwrap();
        }
        drop(store);
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        for (hours, left) in [(0, 1), (1, 1), (2, 0)] {
            let now_ms = T + 30 * DAY_MS + hours * HOUR_MS;
            store.sweep_memory_captures(now_ms).unwrap();
            let overview = store.memory_capture_overview(now_ms, &HashSet::new());
            assert_eq!(overview.unwrap().given_up, left, "{hours} hours on");
        }
        assert!(!truncates(&store), "the text went with the failures");
    }

    /// Each write that gives a source up, with each code the daemon hands it, adds one. A count that names the codes and
    /// lacks one of them stays behind by that one.
    #[test]
    fn each_cause_of_giving_up_adds_one_to_the_count() {
        const NOW: i64 = 1_700_000_000_000;
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let given_up = || {
            let overview = store.memory_capture_overview(NOW, &HashSet::new());
            overview.unwrap().given_up
        };
        let queue = |message_id: &str| {
            let offered = CaptureSource {
                message_id,
                ..source("Run the linter before each commit.")
            };
            accepted(store.enqueue_memory_capture(offered, NOW).unwrap())
        };
        let mut count = 0;
        for code in [
            "model_failed",
            "output_limit",
            "source_too_large",
            "extraction_failed",
        ] {
            let id = queue(code);
            let row = store.capture_row_for_test("/project", &id);
            for _ in 0..MAX_CAPTURE_ATTEMPTS {
                let is_given_up = store.fail_memory_capture(row, code, 0, true, NOW).unwrap();
                assert_eq!(truncates(&store), is_given_up, "{code}");
            }
            count += 1;
            assert_eq!(given_up(), count, "{code}");
        }
        for code in [
            "invalid_preparation",
            "kernel_write_refused",
            "reconciliation_conflict",
        ] {
            let id = queue(code);
            let row = store.capture_row_for_test("/project", &id);
            for dispatch in 1..MAX_CAPTURE_ATTEMPTS {
                assert_eq!(conflict(&store, row, dispatch), CaptureRefusal::Retried);
            }
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            store.prepare_memory_capture(row, "[]").unwrap();
            assert!(!truncates(&store), "{code}");
            let freeze = ("[]", MAX_CAPTURE_ATTEMPTS);
            let refusal = if code == "reconciliation_conflict" {
                store.retry_memory_capture_reconciliation(row, freeze, 0, NOW)
            } else {
                store.refuse_memory_capture_commit(row, freeze, code, 0, NOW)
            };
            assert_eq!(refusal.unwrap(), CaptureRefusal::Abandoned, "{code}");
            count += 1;
            assert_eq!(given_up(), count, "{code}");
            assert!(truncates(&store), "{code}");
        }
        queue("expiring");
        // A queue that nobody asked, a moment past its 30 days.
        let expired = store.with_fenced_conn_for_test(|tx| {
            expire_unprepared_captures(tx, &BTreeMap::new(), NOW + CAPTURE_UNASKED_MAX_AGE_MS + 1)
        });
        assert_eq!(expired.unwrap().len(), 1);
        assert_eq!(given_up(), count + 1);
    }

    /// A session is deleted with rows in every state: two that wait, one with a frozen plan, which has an audit of its
    /// own, one that the user dropped and one completed. The audits of another session's source stay alone. A walk that
    /// ended at the first row it retires, or left out the plan's audit, would leave more.
    #[test]
    fn a_deleted_sessions_captures_leave_no_scan_audit() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let offer = |session_id: &str, message_id: &str| {
            let offered = CaptureSource {
                session_id,
                message_id,
                ..source("Run the linter before each commit.")
            };
            accepted(store.enqueue_memory_capture(offered, 1).unwrap())
        };
        let audits = || -> i64 {
            store
                .with_conn_for_test(|conn| {
                    conn.query_row("SELECT COUNT(*) FROM scan_owner_copies", [], |row| {
                        row.get(0)
                    })
                })
                .unwrap()
        };
        let dropped = offer("gone", "dropped");
        let of_the_text = audits();
        let row = store.capture_row_for_test("/project", &dropped);
        assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
        store.prepare_memory_capture(row, "[]").unwrap();
        assert!(audits() > of_the_text);
        store
            .drop_unprepared_captures("/project", "pi", false, None, 2)
            .unwrap();
        assert_eq!(audits(), 0, "the drop takes the audit of the plan too");
        offer("kept", "waits");
        let kept = audits();
        assert!(kept > 0);
        for (message, completes) in [("completed", true), ("planned", false)] {
            let id = offer("gone", message);
            let row = store.capture_row_for_test("/project", &id);
            assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
            store.prepare_memory_capture(row, "[]").unwrap();
            if completes {
                assert!(store.complete_memory_capture(row, 7).unwrap());
            }
        }
        offer("gone", "waits");
        offer("gone", "waits-too");
        assert!(audits() > kept);
        store.delete_session("gone", "/project").unwrap();
        assert_eq!(audits(), kept);
    }
}
