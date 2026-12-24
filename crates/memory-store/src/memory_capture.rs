//! Durable automatic-capture inbox. Source text is redacted before storage;
//! identities are rejected rather than rewritten. Prepared model output is
//! frozen before the kernel commit, so recovery repeats identical operations.
//! Completed rows retain their replay identity but release source/output bytes.
//! Abandoned rows retain replay identity but are excluded from queue and quota counts.
//! A completed row is pruned once [`CAPTURE_REPLAY_RETENTION_MS`] has passed since its
//! enqueue, an abandoned one once it has passed since the abandonment.

use std::io::Write;
use std::sync::LazyLock;
use std::sync::atomic::Ordering;

use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
use storage::GuardedConn;

use crate::{
    DurableWriteFamily, MemoryStore, MemoryStoreError, PreparedWrite, WriteDisposition,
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
pub const MAX_CAPTURE_FAILURES: u32 = 3;
pub const MAX_CAPTURE_ATTEMPTS: u32 = 9;
/// The jobs in one drain window of `pending_memory_captures`, the `LIMIT` of
/// each window's statement, and the sources one extraction dispatch records.
const MAX_CAPTURE_BATCH_JOBS: usize = 32;
/// Mirrors `kernel::source_identity::HARNESSES`; a daemon test pins the two equal.
pub const CAPTURE_HARNESSES: [&str; 2] = ["opencode", "pi"];
/// A source that exhausts [`MAX_CAPTURE_FAILURES`] remains paused for this
/// duration, then becomes dispatchable with a fresh failure allowance.
/// Reopening the store clears the pause early.
pub const CAPTURE_FAILURE_PAUSE_MS: i64 = 6 * 60 * 60 * 1000;
/// The longest wait a dispatch or a failure stores in `retry_at_ms`: the cap of the daemon's
/// `capture_retry_delay_ms`, which the daemon holds equal to this.
pub const MAX_CAPTURE_RETRY_WAIT_MS: i64 = 128_000;
/// How long a completed source keeps its replay identity, measured from its first
/// enqueue, and an abandoned one, measured from its abandonment: text dropped late
/// is not queued anew when its transcript is offered again. A pending source is
/// retained until it finishes or expires.
pub const CAPTURE_REPLAY_RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// How long a pending source that holds no frozen plan waits for extraction,
/// measured from its first enqueue; a prune after that abandons it with
/// [`CAPTURE_EXPIRED_ERROR`]. A source waits while no summarizer chain is
/// configured, while a non-model failure keeps retrying it, and while nothing
/// drains its project. Seven days outlasts a weekend or a holiday before the
/// user configures a chain or an outage clears.
pub const CAPTURE_UNPREPARED_MAX_AGE_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// The closed error an expired source keeps for status.
pub const CAPTURE_EXPIRED_ERROR: &str = "source_expired";
/// Enqueue prunes at most this often, in the caller's clock.
const CAPTURE_PRUNE_INTERVAL_MS: i64 = 60 * 60 * 1000;
/// The longest step of the caller's clock from one prune to the next at which the
/// later one expires sources. Over a longer step the clock may have moved and not
/// the time.
const CAPTURE_EXPIRY_MAX_STEP_MS: i64 = CAPTURE_PRUNE_INTERVAL_MS + 60 * 60 * 1000;
/// The sources one prune expires at most.
const MAX_CAPTURE_EXPIRY_BATCH: i64 = 256;

/// A stored wait has ended at `?3` when the reader's clock has passed it, or when it lies further ahead of
/// that clock than its writer could have set it: a clock that was ahead wrote such a stamp, and the wait the
/// writer asked for is over by the time the longest one would be. The two bounds are
/// [`MAX_CAPTURE_RETRY_WAIT_MS`] and [`CAPTURE_FAILURE_PAUSE_MS`], which a test holds to these words.
const RETRY_ENDED_SQL: &str = "(retry_at_ms<=?3 OR retry_at_ms>?3+128000)";
const PAUSE_ENDED_SQL: &str = "(paused_until_ms<=?3 OR paused_until_ms>?3+21600000)";

/// `pending` excludes abandoned jobs; they still count as failed.
const STATUS_SQL: &str = "SELECT COALESCE(SUM(commit_seq IS NULL AND abandoned_at_ms IS NULL),0),COALESCE(SUM(prepared_json IS NOT NULL),0),COALESCE(SUM(commit_seq IS NOT NULL),0),COALESCE(SUM(commit_seq IS NULL AND last_error IS NOT NULL),0) FROM memory_capture_jobs WHERE project=?1";
/// The frozen-plan window: the oldest 32 ripe jobs that hold a frozen plan.
/// Index order is `(project,harness,created_at_ms,rowid)`, so the ORDER BY
/// needs no sorter. The `NULL` test is a top-level term ahead of the deadline
/// term, so SQLite decides a row of the other window from its record header
/// and reads no plan bytes for it.
static PENDING_PLANS_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT job_id,project,harness,session_id,message_id,role,text,prepared_json,attempts,failures,rowid FROM memory_capture_jobs WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NOT NULL AND {RETRY_ENDED_SQL} ORDER BY created_at_ms,rowid LIMIT 32"
    )
});
/// The extraction window: the oldest 32 ripe sources that hold no plan and
/// whose model-failure pause has ended.
static PENDING_SOURCES_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT job_id,project,harness,session_id,message_id,role,text,prepared_json,attempts,failures,rowid FROM memory_capture_jobs WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND {RETRY_ENDED_SQL} AND {PAUSE_ENDED_SQL} ORDER BY created_at_ms,rowid LIMIT 32"
    )
});
const AWAITS_EXTRACTION_SQL: &str = "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL)";
const QUEUED_ROWIDS_SQL: &str = "SELECT rowid FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
/// Without statistics the planner prefers the covering project index, which
/// holds every completed row; the partial index holds only the pending ones.
const PENDING_COUNTS_SQL: &str = "SELECT COALESCE(SUM(project=?1),0),COUNT(*) FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL";
/// The oldest pending sources that hold no frozen plan and were first queued
/// before `?1`.
const EXPIRED_SOURCES_SQL: &str = "SELECT project,job_id FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND created_at_ms<?1 ORDER BY created_at_ms,rowid LIMIT ?2";
const HIGHEST_ROWID_SQL: &str = "SELECT COALESCE(MAX(rowid),0) FROM memory_capture_jobs";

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
/// frozen plan and were first queued more than
/// [`CAPTURE_UNPREPARED_MAX_AGE_MS`] before `now_ms`, with the abandonment
/// write a failed dispatch makes: the text is cleared, the identity and
/// [`CAPTURE_EXPIRED_ERROR`] stay, and the scan audit of the text is retired.
/// A source that holds a frozen plan is left to the plan path. A reconciliation
/// conflict releases the plan, and the source's age still counts from its first
/// enqueue. An extraction that is out for an expired source stores nothing: each
/// write it makes finds the row abandoned.
///
/// Returns how many it abandoned.
fn expire_unprepared_captures(tx: &GuardedConn<'_>, now_ms: i64) -> rusqlite::Result<usize> {
    let cutoff = now_ms.saturating_sub(CAPTURE_UNPREPARED_MAX_AGE_MS);
    let jobs = {
        let mut statement = tx.prepare_cached(EXPIRED_SOURCES_SQL)?;
        statement
            .query_map(params![cutoff, MAX_CAPTURE_EXPIRY_BATCH], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (project, job) in &jobs {
        tx.execute_cached("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',last_error=?4 WHERE project=?1 AND job_id=?2", params![project, job, now_ms, CAPTURE_EXPIRED_ERROR])?;
        retire_capture_scans(tx, project, job)?;
    }
    Ok(jobs.len())
}

/// A prune that an enqueue runs.
#[derive(Clone, Copy)]
struct CapturePrune {
    /// The caller's clock less its reading at the prune before; `None` for the
    /// first prune after the store opened.
    step_ms: Option<i64>,
}

impl CapturePrune {
    /// Whether sources may expire: never on one reading of the clock alone.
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

/// One native completed text message, scoped by the host's route.
pub struct CaptureSource<'a> {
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
    /// A resumed or switched conversation cannot copy earlier text into a new project's memory.
    ProjectMismatch,
}

/// Debug excludes source text and prepared model output.
#[derive(Clone)]
pub struct CaptureJob {
    pub job_id: String,
    pub project: String,
    pub harness: String,
    pub session_id: String,
    pub message_id: String,
    pub role: String,
    pub text: String,
    pub prepared: Option<String>,
    pub attempts: u32,
    pub failures: u32,
    pub rowid: i64,
}

impl CaptureJob {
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
/// row, so a write for a deleted row changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureRow<'a> {
    pub project: &'a str,
    pub job_id: &'a str,
    pub rowid: i64,
}

/// Only content-free state is exposed by the status surface.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CaptureQueueStatus {
    pub pending: i64,
    pub prepared: i64,
    pub completed: i64,
    pub failed: i64,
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

/// A raw-text digest stored beside the redacted row would confirm guesses
/// about a redacted secret; hashing redacted text preserves replay identity.
fn job_id(source: &CaptureSource<'_>, redacted_text: &str) -> String {
    let mut hash = Sha256::new();
    hash.update(b"eidnara-memory-capture-source-v1");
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

/// Frozen output is audited under its own owner, so clearing it retires that
/// audit alone and leaves the source-text audit in place.
fn prepared_output_owner(job: &str) -> String {
    format!("{job}/prepared_json")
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
/// deletion removes that text, so the audit is removed with it.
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

/// A closed error code: lowercase ASCII letters and `_`, at most 64 bytes.
fn valid_error_code(code: &str) -> Result<(), MemoryStoreError> {
    if code.is_empty()
        || code.len() > 64
        || !code.bytes().all(|c| c.is_ascii_lowercase() || c == b'_')
    {
        return Err(MemoryStoreError::Serde("invalid capture error code".into()));
    }
    Ok(())
}

/// Capture rows own audits under `project`; retire them before the session
/// sweep deletes their rows, since that sweep retires only the `session` scope.
pub(crate) fn retire_capture_scans_for_session(
    tx: &GuardedConn<'_>,
    session_id: &str,
) -> rusqlite::Result<()> {
    let jobs = {
        let mut statement = tx
            .prepare_cached("SELECT project,job_id FROM memory_capture_jobs WHERE session_id=?1")?;
        statement
            .query_map([session_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (project, job) in &jobs {
        retire_capture_scans(tx, project, job)?;
    }
    Ok(())
}

impl MemoryStore {
    pub(crate) fn resume_memory_capture_after_open(&self) -> Result<(), MemoryStoreError> {
        PreparedWrite::new(DurableWriteFamily::MemoryCapture).execute(&self.inner, |tx| {
            tx.tx().execute("UPDATE memory_capture_jobs SET failures=0,paused_until_ms=0 WHERE commit_seq IS NULL AND prepared_json IS NULL AND abandoned_at_ms IS NULL AND (failures>0 OR paused_until_ms>0)", [])?;
            let highest = tx.tx().query_row(HIGHEST_ROWID_SQL, [], |row| row.get(0))?;
            self.memory_capture_highest_rowid.store(highest, Ordering::Relaxed);
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Claims the prune an enqueue runs: the first after the store opens, and each
    /// one a whole interval from the last, by a clock that moved either way. The
    /// reading is kept before the write, so a failed transaction skips one interval
    /// instead of retrying the prune on every enqueue.
    fn claim_capture_prune(&self, now_ms: i64) -> Option<CapturePrune> {
        let mut last = self
            .memory_capture_last_prune_ms
            .lock()
            .expect("capture prune mutex");
        let step_ms = last.map(|last| now_ms.saturating_sub(last));
        if step_ms.is_some_and(|step| step.saturating_abs() < CAPTURE_PRUNE_INTERVAL_MS) {
            return None;
        }
        *last = Some(now_ms);
        Some(CapturePrune { step_ms })
    }

    /// Enqueues redacted source text before acknowledging it. Replaying a
    /// completed source does not recreate its payload or consume a queue slot.
    pub fn enqueue_memory_capture(
        &self,
        source: CaptureSource<'_>,
        now_ms: i64,
    ) -> Result<CaptureEnqueue, MemoryStoreError> {
        if !CAPTURE_HARNESSES.contains(&source.harness)
            || !matches!(source.role, "user" | "assistant")
            || source.text.trim().is_empty()
            || source.text.len() > MAX_CAPTURE_SOURCE_BYTES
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
        let text = write.content("text", source.text)?;
        if text.len() > MAX_CAPTURE_SOURCE_BYTES {
            return Err(MemoryStoreError::Serde(
                "redacted capture source requires smaller fragments".into(),
            ));
        }
        let job = job_id(&source, &text);
        write.domain_owner("project", source.project, job.as_str());
        write.identity("job_id", &job)?;
        let prune = self.claim_capture_prune(now_ms);
        let mut expired = 0;
        let enqueued = write.execute(&self.inner, |tx| {
            let tx = tx.tx();
            // Both deletions read ages from stored stamps, so both wait for a second reading of the
            // clock that stands a believable step from the first.
            if prune.is_some_and(CapturePrune::expires) {
                expired = expire_unprepared_captures(tx, now_ms)?;
                prune_terminal_captures(tx, now_ms)?;
            }
            let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE job_id=?1)", [&job], |row| row.get(0))?;
            if exists {
                return Ok(WriteDisposition::Replay(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: true }));
            }
            let mismatched: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2)",
                params![source.session_id, source.project], |row| row.get(0),
            )?;
            if mismatched { return Ok(WriteDisposition::Replay(CaptureEnqueue::ProjectMismatch)); }
            let (project_pending, total) = pending_capture_counts(tx, source.project)?;
            if project_pending >= MAX_PENDING_CAPTURE_PER_PROJECT || total >= MAX_PENDING_CAPTURE_TOTAL {
                return Ok(WriteDisposition::Replay(CaptureEnqueue::Full));
            }
            // Left to itself SQLite gives the row one past the table's highest, which
            // after a deletion of the newest row is that row's own number again.
            let highest: i64 = tx.query_row(HIGHEST_ROWID_SQL, [], |row| row.get(0))?;
            let rowid = highest
                .max(self.memory_capture_highest_rowid.load(Ordering::Relaxed))
                .checked_add(1)
                .ok_or(rusqlite::Error::IntegralValueOutOfRange(0, highest))?;
            tx.execute("INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,created_at_ms,rowid) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![job,source.project,source.harness,source.session_id,source.message_id,source.role,text,now_ms,rowid])?;
            self.memory_capture_highest_rowid.store(rowid, Ordering::Relaxed);
            Ok(WriteDisposition::Applied(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: false }))
        })?;
        // After the commit, so no line names a drop that was rolled back.
        if let Some(prune) = prune {
            prune.log(&mut std::io::stderr(), expired);
        }
        Ok(enqueued)
    }

    /// Reads two windows, each the oldest ripe jobs of its kind: frozen plans
    /// awaiting a kernel commit, then sources awaiting extraction. A window
    /// holds at most 32 jobs and 1 MiB of retained text and plan bytes; the
    /// extraction window also holds at most 64 KiB of source text. The windows
    /// are independent, so a plan whose commit keeps failing takes no slot
    /// from a source that has not reached the model. Prepared jobs respect
    /// commit retry deadlines but do not consume the model-failure allowance.
    pub fn pending_memory_captures(
        &self,
        project: &str,
        harness: &str,
        now_ms: i64,
    ) -> Result<Vec<CaptureJob>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                let mut jobs = Vec::new();
                for (prepared, sql) in [(true, &*PENDING_PLANS_SQL), (false, &*PENDING_SOURCES_SQL)]
                {
                    let mut statement = conn.prepare_cached(sql)?;
                    let rows = statement.query_map(params![project, harness, now_ms], |row| {
                        Ok(CaptureJob {
                            job_id: row.get(0)?,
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

    /// Records each dispatch, including interrupted ones, for replay and backoff.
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
    /// Each `(row, retry_at_ms)` pair sets that source's own retry deadline.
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

    /// Freezes accepted output. Replays return the first frozen bytes, never
    /// replacing a possibly committed plan with a stochastic new response.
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
        let output = write.identity("prepared_json", output)?;
        write.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET prepared_json=?3,last_error=NULL,retry_at_ms=0 WHERE project=?1 AND job_id=?2 AND rowid=?4 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL",params![row.project,row.job_id,output,row.rowid])?;
            let stored = tx.tx().query_row("SELECT prepared_json FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND rowid=?3 AND commit_seq IS NULL",params![row.project,row.job_id,row.rowid],|row| row.get(0)).optional()?.flatten();
            // A write that lost the race stored nothing, so it owes no audit.
            Ok(if changed == 1 {
                WriteDisposition::Applied(stored)
            } else {
                WriteDisposition::Replay(stored)
            })
        })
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
    /// `retry_at_ms`. Each extraction records a dispatch, so a conflict that
    /// planning again cannot clear ends at [`MAX_CAPTURE_ATTEMPTS`]: the
    /// source is abandoned, which releases its text and keeps its identity
    /// and error. A committed source is immutable.
    pub fn retry_memory_capture_reconciliation(
        &self,
        row: CaptureRow<'_>,
        (frozen, attempts): (&str, u32),
        retry_at_ms: i64,
        now_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET prepared_json=NULL,last_error='reconciliation_conflict',retry_at_ms=?4 WHERE project=?1 AND job_id=?2 AND rowid=?6 AND prepared_json=?3 AND attempts=?5 AND commit_seq IS NULL AND abandoned_at_ms IS NULL", params![row.project, row.job_id, frozen, retry_at_ms, attempts, row.rowid])?;
            if changed == 0 {
                return Ok(WriteDisposition::Applied(CaptureRefusal::Stale));
            }
            retire_prepared_output_scans(tx, row.project, row.job_id)?;
            let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='' WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND attempts>=?4", params![row.project, row.job_id, now_ms, MAX_CAPTURE_ATTEMPTS])?;
            if abandoned == 1 {
                retire_capture_scans(tx, row.project, row.job_id)?;
                return Ok(WriteDisposition::Applied(CaptureRefusal::Abandoned));
            }
            Ok(WriteDisposition::Applied(CaptureRefusal::Retried))
        })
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
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET commit_seq=?3,text='',prepared_json=NULL,last_error=NULL WHERE project=?1 AND job_id=?2 AND rowid=?4 AND commit_seq IS NULL AND prepared_json IS NOT NULL",params![row.project,row.job_id,commit_seq,row.rowid])?;
            if changed == 1 {
                retire_capture_scans(tx, row.project, row.job_id)?;
            }
            Ok(WriteDisposition::Applied(changed == 1))
        })
    }

    /// Failures retain the source and any frozen output for later recovery.
    /// The caller supplies a closed error code, never a provider error body.
    /// Abandonment releases the text but keeps identity and error for status.
    pub fn fail_memory_capture(
        &self,
        row: CaptureRow<'_>,
        code: &str,
        retry_at_ms: i64,
        model_failure: bool,
        now_ms: i64,
    ) -> Result<(), MemoryStoreError> {
        valid_error_code(code)?;
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4,failures=failures+?5 WHERE project=?1 AND job_id=?2 AND rowid=?6 AND commit_seq IS NULL AND abandoned_at_ms IS NULL",params![row.project,row.job_id,code,retry_at_ms, i64::from(model_failure),row.rowid])?;
            if model_failure && changed == 1 {
                let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='' WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND attempts>=?4",params![row.project,row.job_id,now_ms,MAX_CAPTURE_ATTEMPTS])?;
                if abandoned == 1 {
                    retire_capture_scans(tx, row.project, row.job_id)?;
                }
                // Reaching the failure limit pauses the job for a bounded window
                // rather than until the next open, so a long-lived writer recovers.
                tx.execute("UPDATE memory_capture_jobs SET failures=0,paused_until_ms=?3 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND failures>=?4",params![row.project,row.job_id,now_ms.saturating_add(CAPTURE_FAILURE_PAUSE_MS),MAX_CAPTURE_FAILURES])?;
            }
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Records a failure that left the frozen plan `frozen`, read at the
    /// dispatch count `attempts`, unjudged: the job keeps the plan and waits
    /// until `retry_at_ms`. A job that holds another plan, a later freeze of
    /// the same bytes, or none is left as it is.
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
    /// dispatch count `attempts`, as one dispatch.
    /// The same plan meets the same refusal until canonical state changes, so
    /// it draws on the [`MAX_CAPTURE_ATTEMPTS`] allowance a model dispatch
    /// does. Reaching the allowance abandons the source, which releases its
    /// text and plan and keeps its identity and `code`. A job that holds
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
        prepared_write(row, row.job_id)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let charged = tx.execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4,attempts=attempts+1 WHERE project=?1 AND job_id=?2 AND rowid=?7 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts=?6",params![row.project,row.job_id,code,retry_at_ms,frozen,attempts,row.rowid])?;
            if charged == 0 {
                return Ok(WriteDisposition::Applied(CaptureRefusal::Stale));
            }
            let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',prepared_json=NULL WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts>=?4",params![row.project,row.job_id,now_ms,MAX_CAPTURE_ATTEMPTS,frozen])?;
            if abandoned == 1 {
                retire_capture_scans(tx, row.project, row.job_id)?;
                return Ok(WriteDisposition::Applied(CaptureRefusal::Abandoned));
            }
            Ok(WriteDisposition::Applied(CaptureRefusal::Retried))
        })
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

    fn accepted(result: CaptureEnqueue) -> String {
        match result {
            CaptureEnqueue::Accepted { job_id, .. } => job_id,
            CaptureEnqueue::Full => panic!("queue full"),
            CaptureEnqueue::ProjectMismatch => panic!("project mismatch"),
        }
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
        let mut unknown_harness = source("Keep this.");
        unknown_harness.harness = "module";
        assert!(
            store.enqueue_memory_capture(unknown_harness, 1).is_err(),
            "only the harnesses in CAPTURE_HARNESSES may enqueue sources"
        );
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
        assert_eq!(pending[0].failures, 0);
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
        assert_eq!(
            resumed[0].failures, 0,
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
            hash.update(b"eidnara-memory-capture-source-v1");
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
            store
                .fail_memory_capture(row, "extraction_failed", 0, true, 50)
                .unwrap();
        }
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

    /// Each window holds 1 MiB of retained bytes of its own, and the 64 KiB
    /// source-text bound applies to the extraction window alone.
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
            "the plan window stops at its retained-byte bound"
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
            "the extraction window holds 64 KiB of source text whatever the plan window retained"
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
            assert!(store.begin_memory_capture_attempt(job, 0).unwrap());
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

    /// A conflict releases the plan and waits for its retry deadline. The
    /// conflict met on the last dispatch of the allowance abandons the source.
    #[test]
    fn a_conflict_backs_off_and_is_abandoned_at_the_dispatch_cap() {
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
            "the refusal that reaches the dispatch cap abandons the source"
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
        for window in [&*PENDING_PLANS_SQL, &*PENDING_SOURCES_SQL] {
            assert_eq!(
                plan(window, &["", "pi", "0"]),
                [
                    "SEARCH memory_capture_jobs USING INDEX idx_memory_capture_pending (project=? AND harness=?)"
                ],
                "the partial index must supply the ORDER BY without a sorter"
            );
        }
        let counts = plan(PENDING_COUNTS_SQL, &[""]);
        assert_eq!(
            counts,
            ["SCAN memory_capture_jobs USING INDEX idx_memory_capture_pending"],
            "quota counts must read only pending rows, not every completed one"
        );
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
        assert_eq!(
            store.memory_capture_status("/project").unwrap().completed,
            1
        );
        let mut later = source("A later project fact.");
        later.message_id = "native-2";
        accepted(
            store
                .enqueue_memory_capture(later, 2 + CAPTURE_REPLAY_RETENTION_MS)
                .unwrap(),
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap().completed,
            1,
            "an enqueue whose clock stands 30 days from the last reading prunes nothing"
        );
        let mut an_hour_on = source("A project fact an hour on.");
        an_hour_on.message_id = "native-3";
        accepted(
            store
                .enqueue_memory_capture(
                    an_hour_on,
                    2 + CAPTURE_REPLAY_RETENTION_MS + CAPTURE_PRUNE_INTERVAL_MS,
                )
                .unwrap(),
        );
        assert_eq!(
            store.memory_capture_status("/project").unwrap().completed,
            0,
            "the next enqueue an interval on prunes the expired identity on its own"
        );
    }

    const HOUR_MS: i64 = 3_600_000;
    const WEEK_MS: i64 = 604_800_000;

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

    /// 1,024 sources fill the project's queue. The last row is the oldest, the
    /// harnesses alternate, and every third source failed and waits for a retry far
    /// ahead. A prune drops the 256 oldest and leaves the rest to the next one.
    #[test]
    fn a_prune_expires_the_256_oldest_sources_and_the_enqueue_takes_a_freed_place() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        store
            .execute_tag_sql_for_test(
                "WITH RECURSIVE n(at) AS (SELECT 1024 UNION ALL SELECT at-1 FROM n WHERE at>1)
                 INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms,attempts,last_error,retry_at_ms)
                 SELECT 'job-'||at,'/project',iif(at%2,'pi','opencode'),'other','native-'||at,'user','A project fact.',at,
                        iif(at%3,0,1),iif(at%3,NULL,'provider_unavailable'),iif(at%3,0,9000000000000000) FROM n",
            )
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
        let now = 2_000 + WEEK_MS;
        assert_eq!(offer("later-1", now), CaptureEnqueue::Full);
        assert_eq!(waiting(), (1, 1024));
        accepted(offer("later-2", now + HOUR_MS));
        assert_eq!(waiting(), (257, 768));
        accepted(offer("later-3", now + HOUR_MS + 1));
        assert_eq!(waiting(), (257, 768));
        accepted(offer("later-4", now + 2 * HOUR_MS));
        assert_eq!(waiting(), (513, 512));
    }

    #[test]
    fn the_bound_of_each_stored_wait_is_the_longest_wait_its_writer_stores() {
        assert_eq!(
            RETRY_ENDED_SQL,
            format!("(retry_at_ms<=?3 OR retry_at_ms>?3+{MAX_CAPTURE_RETRY_WAIT_MS})")
        );
        assert_eq!(
            PAUSE_ENDED_SQL,
            format!("(paused_until_ms<=?3 OR paused_until_ms>?3+{CAPTURE_FAILURE_PAUSE_MS})")
        );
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
        ] {
            let prune = store.claim_capture_prune(now_ms);
            assert_eq!(prune.map(CapturePrune::expires), expires, "{why}");
        }
    }

    /// The clock stands a year ahead at one enqueue and is then put right.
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
    /// rowid is the one SQLite would give the new row.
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
}
