//! Durable automatic-capture inbox. Source text is redacted before storage;
//! identities are rejected rather than rewritten. Prepared model output is
//! frozen before the kernel commit, so recovery repeats identical operations.
//! Completed rows retain their replay identity but release source/output bytes.
//! Abandoned rows retain replay identity but are excluded from queue and quota counts.
//! Both are pruned once [`CAPTURE_REPLAY_RETENTION_MS`] has passed since enqueue.

use std::sync::atomic::Ordering;

use context_core::redaction::redact_durable_text;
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
/// How long a completed or abandoned source keeps its replay identity, measured
/// from its first enqueue. Pending sources are retained until they finish.
pub const CAPTURE_REPLAY_RETENTION_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// Enqueue prunes expired identities at most this often, in the caller's clock.
const CAPTURE_PRUNE_INTERVAL_MS: i64 = 60 * 60 * 1000;
/// [`MemoryStore::abandon_unmatched_memory_captures`] abandons an otherwise
/// eligible model-unmatched source with the error `model_unmatched` when its
/// age since enqueue exceeds `CAPTURE_UNMATCHED_MS`.
pub const CAPTURE_UNMATCHED_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// `pending` excludes abandoned jobs; they still count as failed.
const STATUS_SQL: &str = "SELECT COALESCE(SUM(commit_seq IS NULL AND abandoned_at_ms IS NULL),0),COALESCE(SUM(prepared_json IS NOT NULL),0),COALESCE(SUM(commit_seq IS NOT NULL),0),COALESCE(SUM(commit_seq IS NULL AND last_error IS NOT NULL),0) FROM memory_capture_jobs WHERE project=?1";
/// The frozen-plan window: the oldest 32 ripe jobs that hold a frozen plan.
/// Index order is `(project,harness,created_at_ms,rowid)`, so the ORDER BY
/// needs no sorter. The `NULL` test is a top-level term ahead of the deadline
/// term, so SQLite decides a row of the other window from its record header
/// and reads no plan bytes for it.
const PENDING_PLANS_SQL: &str = "SELECT job_id,project,harness,session_id,message_id,role,text,prepared_json,attempts,failures FROM memory_capture_jobs WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NOT NULL AND retry_at_ms<=?3 ORDER BY created_at_ms,rowid LIMIT 32";
/// The extraction window: the oldest 32 ripe sources that hold no plan and
/// whose model-failure pause has ended.
const PENDING_SOURCES_SQL: &str = "SELECT job_id,project,harness,session_id,message_id,role,text,prepared_json,attempts,failures FROM memory_capture_jobs WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND (?4 IS NULL OR model=?4) AND retry_at_ms<=?3 AND paused_until_ms<=?3 ORDER BY created_at_ms,rowid LIMIT 32";
const AWAITS_EXTRACTION_SQL: &str = "SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL)";
/// For project `?1` and harness `?2`, the query selects up to 32 eligible
/// sources, oldest first: never dispatched, holding no plan, enqueued before
/// `?3`, and recorded under a model other than `?4` or under none. A NULL `?4`
/// admits every model.
const UNMATCHED_SQL: &str = "SELECT job_id FROM memory_capture_jobs WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND attempts=0 AND created_at_ms<?3 AND (?4 IS NULL OR model IS NULL OR model<>?4) ORDER BY created_at_ms,rowid LIMIT 32";
const ABANDON_UNMATCHED_SQL: &str = "UPDATE memory_capture_jobs SET last_error='model_unmatched',abandoned_at_ms=?5,text='' WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND attempts=0 AND created_at_ms<?3 AND (?4 IS NULL OR model IS NULL OR model<>?4)";
const QUEUED_IDS_SQL: &str = "SELECT job_id FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE project=?1 AND harness=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL";
/// Without statistics the planner prefers the covering project index, which
/// holds every completed row; the partial index holds only the pending ones.
const PENDING_COUNTS_SQL: &str = "SELECT COALESCE(SUM(project=?1),0),COUNT(*) FROM memory_capture_jobs INDEXED BY idx_memory_capture_pending WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL";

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
        "DELETE FROM memory_capture_jobs WHERE (commit_seq IS NOT NULL OR abandoned_at_ms IS NOT NULL) AND created_at_ms<?1",
        [now_ms.saturating_sub(CAPTURE_REPLAY_RETENTION_MS)],
    )
}

/// One native completed text message, scoped by the host's route.
pub struct CaptureSource<'a> {
    pub project: &'a str,
    pub harness: &'a str,
    pub session_id: &'a str,
    pub message_id: &'a str,
    pub role: &'a str,
    pub text: &'a str,
    pub model: Option<&'a str>,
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
fn prepared_write(
    project: &str,
    job: &str,
    owner: &str,
) -> Result<PreparedWrite, MemoryStoreError> {
    let mut write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
    write.domain_owner("project", project, owner);
    write.existing_identity("project", project)?;
    write.existing_identity("job_id", job)?;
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
            Ok(WriteDisposition::Applied(()))
        })
    }

    /// Enqueues redacted source text before acknowledging it. Replaying a
    /// completed source does not recreate its payload or consume a queue slot.
    /// Enqueue accepts a `model` value only when durable-text redaction
    /// preserves it unchanged.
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
            || source.model.is_some_and(|model| {
                model.is_empty() || model.len() > 512 || model.chars().any(char::is_control)
            })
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
        let model = source
            .model
            .filter(|model| redact_durable_text(model).text == *model)
            .map(|model| write.content("model", model))
            .transpose()?;
        let job = job_id(&source, &text);
        write.domain_owner("project", source.project, job.as_str());
        write.identity("job_id", &job)?;
        // The gate advances before the write so a failed transaction skips one
        // interval instead of retrying the prune on every enqueue.
        let prune_due = self.memory_capture_prune_due_ms.load(Ordering::Relaxed);
        let prune = now_ms >= prune_due;
        if prune {
            self.memory_capture_prune_due_ms.store(
                now_ms.saturating_add(CAPTURE_PRUNE_INTERVAL_MS),
                Ordering::Relaxed,
            );
        }
        write.execute(&self.inner, |tx| {
            let tx = tx.tx();
            if prune {
                prune_terminal_captures(tx, now_ms)?;
            }
            let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE job_id=?1)", [&job], |row| row.get(0))?;
            if exists {
                let named = match &model {
                    Some(model) => tx.execute("UPDATE memory_capture_jobs SET model=?2 WHERE job_id=?1 AND model IS NULL AND commit_seq IS NULL AND abandoned_at_ms IS NULL", params![job, model])? == 1,
                    None => false,
                };
                let replayed = CaptureEnqueue::Accepted { job_id: job.clone(), replayed: true };
                // A replay that fills `model` changes the pending job, so it counts as `Applied`.
                return Ok(if named { WriteDisposition::Applied(replayed) } else { WriteDisposition::Replay(replayed) });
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
            tx.execute("INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,created_at_ms,model) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![job,source.project,source.harness,source.session_id,source.message_id,source.role,text,now_ms,model])?;
            Ok(WriteDisposition::Applied(CaptureEnqueue::Accepted { job_id: job.clone(), replayed: false }))
        })
    }

    /// Reads two windows, each the oldest ripe jobs of its kind: frozen plans
    /// awaiting a kernel commit, then sources awaiting extraction. A window
    /// holds at most 32 jobs and 1 MiB of retained text and plan bytes; the
    /// extraction window also holds at most 64 KiB of source text. The windows
    /// are independent, so a plan whose commit keeps failing takes no slot
    /// from a source that has not reached the model. Prepared jobs respect
    /// commit retry deadlines but do not consume the model-failure allowance.
    /// With `model` set, the extraction window holds only the sources recorded
    /// under that provider/model; the frozen-plan window spans all models.
    pub fn pending_memory_captures(
        &self,
        project: &str,
        harness: &str,
        model: Option<&str>,
        now_ms: i64,
    ) -> Result<Vec<CaptureJob>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                let mut jobs = Vec::new();
                let plans = params![project, harness, now_ms];
                let sources = params![project, harness, now_ms, model];
                for (prepared, sql, bound) in [
                    (true, PENDING_PLANS_SQL, plans),
                    (false, PENDING_SOURCES_SQL, sources),
                ] {
                    let mut statement = conn.prepare_cached(sql)?;
                    let rows = statement.query_map(bound, |row| {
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

    /// Whether the job is queued and awaits extraction: it is neither
    /// completed nor abandoned and holds no frozen plan, the condition under
    /// which [`Self::begin_memory_capture_attempts`] records a dispatch.
    pub fn memory_capture_awaits_extraction(
        &self,
        project: &str,
        job: &str,
    ) -> Result<bool, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(AWAITS_EXTRACTION_SQL)?
                    .query_row(params![project, job], |row| row.get(0))
            })
            .map_err(Into::into)
    }

    /// The ids of the project's jobs for `harness` that are neither
    /// completed nor abandoned, whenever their next attempt is due: at most
    /// [`MAX_PENDING_CAPTURE_PER_PROJECT`].
    pub fn queued_memory_capture_ids(
        &self,
        project: &str,
        harness: &str,
    ) -> Result<Vec<String>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.prepare_cached(QUEUED_IDS_SQL)?
                    .query_map(params![project, harness], |row| row.get(0))?
                    .collect()
            })
            .map_err(Into::into)
    }

    pub fn abandon_unmatched_memory_captures(
        &self,
        project: &str,
        harness: &str,
        model: Option<&str>,
        now_ms: i64,
    ) -> Result<usize, MemoryStoreError> {
        let before = now_ms.saturating_sub(CAPTURE_UNMATCHED_MS);
        let jobs: Vec<String> = self.inner.with_conn(|conn| {
            conn.prepare_cached(UNMATCHED_SQL)?
                .query_map(params![project, harness, before, model], |row| row.get(0))?
                .collect()
        })?;
        if jobs.is_empty() {
            return Ok(0);
        }
        PreparedWrite::new(DurableWriteFamily::MemoryCapture).execute(&self.inner, |tx| {
            let tx = tx.tx();
            let mut abandoned = 0;
            for job in &jobs {
                let bound = params![project, job, before, model, now_ms];
                if tx.execute(ABANDON_UNMATCHED_SQL, bound)? == 1 {
                    retire_capture_scans(tx, project, job)?;
                    abandoned += 1;
                }
            }
            Ok(WriteDisposition::Applied(abandoned))
        })
    }

    /// Records each dispatch, including interrupted ones, for replay and backoff.
    /// A deleted, completed, or abandoned job cannot acquire an attempt.
    pub fn begin_memory_capture_attempt(
        &self,
        project: &str,
        job: &str,
        retry_at_ms: i64,
    ) -> Result<bool, MemoryStoreError> {
        prepared_write(project, job, job)?.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET attempts=attempts+1,retry_at_ms=?3 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL", params![project,job,retry_at_ms])?;
            Ok(WriteDisposition::Applied(changed == 1))
        })
    }

    /// Records one dispatch for a whole batch, or none: a source swept or
    /// prepared since the queue was read leaves every other member untouched.
    /// Each `(job_id, retry_at_ms)` pair sets that job's own retry deadline.
    pub fn begin_memory_capture_attempts(
        &self,
        project: &str,
        jobs: &[(&str, i64)],
    ) -> Result<bool, MemoryStoreError> {
        if jobs.is_empty() || jobs.len() > MAX_CAPTURE_BATCH_JOBS {
            return Err(MemoryStoreError::Serde(
                "memory capture batch must hold 1..=32 jobs".into(),
            ));
        }
        let mut write = PreparedWrite::new(DurableWriteFamily::MemoryCapture);
        for (job, _) in jobs {
            write.domain_owner("project", project, *job);
        }
        write.existing_identity("project", project)?;
        for (job, _) in jobs {
            write.existing_identity("job_id", job)?;
        }
        write.skip_audit_when_only_clean_identities();
        write.execute(&self.inner, |tx| {
            let tx = tx.tx();
            for (job, _) in jobs {
                let eligible: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL)", params![project,job], |row| row.get(0))?;
                if !eligible {
                    return Ok(WriteDisposition::Replay(false));
                }
            }
            for (job, retry_at_ms) in jobs {
                tx.execute("UPDATE memory_capture_jobs SET attempts=attempts+1,retry_at_ms=?3 WHERE project=?1 AND job_id=?2", params![project,job,retry_at_ms])?;
            }
            Ok(WriteDisposition::Applied(true))
        })
    }

    /// Freezes accepted output. Replays return the first frozen bytes, never
    /// replacing a possibly committed plan with a stochastic new response.
    pub fn prepare_memory_capture(
        &self,
        project: &str,
        job: &str,
        output: &str,
    ) -> Result<Option<String>, MemoryStoreError> {
        if output.len() > MAX_CAPTURE_PREPARED_BYTES {
            return Err(MemoryStoreError::Serde(
                "memory capture output is too large".into(),
            ));
        }
        let previous: Option<(Option<String>, Option<i64>, Option<i64>)> = self.inner.with_conn(|conn| conn.query_row(
            "SELECT prepared_json,commit_seq,abandoned_at_ms FROM memory_capture_jobs WHERE project=?1 AND job_id=?2",
            params![project,job], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?)),
        ).optional())?;
        match previous {
            Some((Some(frozen), None, None)) => return Ok(Some(frozen)),
            None | Some((_, Some(_), _)) | Some((_, _, Some(_))) => return Ok(None),
            Some((None, None, None)) => {}
        }
        let mut write = prepared_write(project, job, &prepared_output_owner(job))?;
        // Redaction here would invalidate source quotations. Refuse instead of
        // storing output different from what the daemon validated.
        let output = write.identity("prepared_json", output)?;
        write.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET prepared_json=?3,last_error=NULL,retry_at_ms=0 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL",params![project,job,output])?;
            let stored = tx.tx().query_row("SELECT prepared_json FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL",params![project,job],|row| row.get(0)).optional()?.flatten();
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
        project: &str,
        job: &str,
    ) -> Result<Option<(String, u32)>, MemoryStoreError> {
        self.inner
            .with_conn(|conn| {
                conn.query_row(
                    "SELECT prepared_json,attempts FROM memory_capture_jobs WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NOT NULL",
                    params![project, job],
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
        project: &str,
        job: &str,
        (frozen, attempts): (&str, u32),
        retry_at_ms: i64,
        now_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        prepared_write(project, job, job)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET prepared_json=NULL,last_error='reconciliation_conflict',retry_at_ms=?4 WHERE project=?1 AND job_id=?2 AND prepared_json=?3 AND attempts=?5 AND commit_seq IS NULL AND abandoned_at_ms IS NULL", params![project, job, frozen, retry_at_ms, attempts])?;
            if changed == 0 {
                return Ok(WriteDisposition::Applied(CaptureRefusal::Stale));
            }
            retire_prepared_output_scans(tx, project, job)?;
            let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='' WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND attempts>=?4", params![project, job, now_ms, MAX_CAPTURE_ATTEMPTS])?;
            if abandoned == 1 {
                retire_capture_scans(tx, project, job)?;
                return Ok(WriteDisposition::Applied(CaptureRefusal::Abandoned));
            }
            Ok(WriteDisposition::Applied(CaptureRefusal::Retried))
        })
    }

    /// Marks a proven kernel commit, releasing payload bytes but retaining the
    /// source identity. A no-memory result still needs a kernel receipt.
    pub fn complete_memory_capture(
        &self,
        project: &str,
        job: &str,
        commit_seq: i64,
    ) -> Result<bool, MemoryStoreError> {
        if commit_seq < 0 {
            return Err(MemoryStoreError::Serde(
                "invalid capture commit sequence".into(),
            ));
        }
        prepared_write(project, job, job)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let changed = tx.execute("UPDATE memory_capture_jobs SET commit_seq=?3,text='',prepared_json=NULL,last_error=NULL WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND prepared_json IS NOT NULL",params![project,job,commit_seq])?;
            if changed == 1 {
                retire_capture_scans(tx, project, job)?;
            }
            Ok(WriteDisposition::Applied(changed == 1))
        })
    }

    /// Failures retain the source and any frozen output for later recovery.
    /// The caller supplies a closed error code, never a provider error body.
    /// Abandonment releases the text but keeps identity and error for status.
    pub fn fail_memory_capture(
        &self,
        project: &str,
        job: &str,
        code: &str,
        retry_at_ms: i64,
        model_failure: bool,
        now_ms: i64,
    ) -> Result<(), MemoryStoreError> {
        valid_error_code(code)?;
        prepared_write(project, job, job)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            tx.execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4,failures=failures+?5 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL",params![project,job,code,retry_at_ms, i64::from(model_failure)])?;
            if model_failure {
                let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='' WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND attempts>=?4",params![project,job,now_ms,MAX_CAPTURE_ATTEMPTS])?;
                if abandoned == 1 {
                    retire_capture_scans(tx, project, job)?;
                }
                // Reaching the failure limit pauses the job for a bounded window
                // rather than until the next open, so a long-lived writer recovers.
                tx.execute("UPDATE memory_capture_jobs SET failures=0,paused_until_ms=?3 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json IS NULL AND failures>=?4",params![project,job,now_ms.saturating_add(CAPTURE_FAILURE_PAUSE_MS),MAX_CAPTURE_FAILURES])?;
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
        project: &str,
        job: &str,
        (frozen, attempts): (&str, u32),
        code: &str,
        retry_at_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        valid_error_code(code)?;
        prepared_write(project, job, job)?.execute(&self.inner, |tx| {
            let changed = tx.tx().execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts=?6",params![project,job,code,retry_at_ms,frozen,attempts])?;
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
        project: &str,
        job: &str,
        (frozen, attempts): (&str, u32),
        code: &str,
        retry_at_ms: i64,
        now_ms: i64,
    ) -> Result<CaptureRefusal, MemoryStoreError> {
        valid_error_code(code)?;
        prepared_write(project, job, job)?.execute(&self.inner, |tx| {
            let tx = tx.tx();
            let charged = tx.execute("UPDATE memory_capture_jobs SET last_error=?3,retry_at_ms=?4,attempts=attempts+1 WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts=?6",params![project,job,code,retry_at_ms,frozen,attempts])?;
            if charged == 0 {
                return Ok(WriteDisposition::Applied(CaptureRefusal::Stale));
            }
            let abandoned = tx.execute("UPDATE memory_capture_jobs SET abandoned_at_ms=?3,text='',prepared_json=NULL WHERE project=?1 AND job_id=?2 AND commit_seq IS NULL AND abandoned_at_ms IS NULL AND prepared_json=?5 AND attempts>=?4",params![project,job,now_ms,MAX_CAPTURE_ATTEMPTS,frozen])?;
            if abandoned == 1 {
                retire_capture_scans(tx, project, job)?;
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
            model: None,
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
        assert!(
            store
                .memory_capture_awaits_extraction("/project", &id)
                .unwrap()
        );
        assert!(
            !store
                .memory_capture_awaits_extraction("/other", &id)
                .unwrap()
        );
        assert!(
            store
                .queued_memory_capture_ids("/project", "opencode")
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .begin_memory_capture_attempt("/project", &id, 100)
                .unwrap()
        );
        assert!(
            store
                .memory_capture_awaits_extraction("/project", &id)
                .unwrap(),
            "a source in its backoff still awaits extraction"
        );
        assert_eq!(
            scan_batches(&store),
            audited_at_enqueue,
            "a key-only transition stores no new text and leaves no scan receipt"
        );
        assert_eq!(
            store.prepare_memory_capture("/project", &id, "[]").unwrap(),
            Some("[]".into())
        );
        assert_eq!(
            scan_batches(&store),
            audited_at_enqueue + 1,
            "frozen output is new durable text and keeps its scan receipt"
        );
        assert_eq!(
            store
                .prepare_memory_capture("/project", &id, "[1]")
                .unwrap(),
            Some("[]".into())
        );
        drop(store);
        let store = MemoryStore::open(&descriptor).unwrap();
        let jobs = store
            .pending_memory_captures("/project", "pi", None, 2)
            .unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].attempts, 1);
        assert_eq!(jobs[0].prepared.as_deref(), Some("[]"));
        // A job with a frozen plan is queued and no longer awaits extraction.
        assert!(
            !store
                .memory_capture_awaits_extraction("/project", &id)
                .unwrap()
        );
        assert_eq!(
            store.queued_memory_capture_ids("/project", "pi").unwrap(),
            std::slice::from_ref(&id)
        );
        assert!(store.complete_memory_capture("/project", &id, 7).unwrap());
        assert!(
            store
                .queued_memory_capture_ids("/project", "pi")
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
                .pending_memory_captures("/project", "pi", None, 200)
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
        let jobs = store
            .pending_memory_captures("/project", "pi", None, 1)
            .unwrap();
        assert!(!jobs[0].text.contains("hunter-two"));
        assert!(jobs[0].text.contains("4321"));
        assert!(
            store
                .prepare_memory_capture("/project", &id, "password=hunter-two")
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
                .pending_memory_captures("/other", "pi", None, 1)
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .pending_memory_captures("/project", "opencode", None, 1)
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
            let pending = store
                .pending_memory_captures("/project", "pi", None, 100)
                .unwrap();
            assert_eq!(pending.len(), 1);
            assert_eq!(pending[0].attempts, attempt);
            assert_eq!(pending[0].failures, 0);
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap()
            );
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
        for _ in 0..MAX_CAPTURE_FAILURES {
            store
                .begin_memory_capture_attempt("/project", &id, 0)
                .unwrap();
            store
                .fail_memory_capture("/project", &id, "extraction_failed", 0, true, 0)
                .unwrap();
        }
        assert!(
            store
                .pending_memory_captures("/project", "pi", None, 100)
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
            .pending_memory_captures("/project", "pi", None, 100)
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
        for _ in 0..MAX_CAPTURE_FAILURES {
            store
                .begin_memory_capture_attempt("/project", &id, 0)
                .unwrap();
            store
                .fail_memory_capture("/project", &id, "extraction_failed", 0, true, 1_000)
                .unwrap();
        }
        assert!(
            store
                .pending_memory_captures(
                    "/project",
                    "pi",
                    None,
                    1_000 + CAPTURE_FAILURE_PAUSE_MS - 1
                )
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
            .pending_memory_captures("/project", "pi", None, 1_000 + CAPTURE_FAILURE_PAUSE_MS)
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
        for attempt in 0..MAX_CAPTURE_ATTEMPTS {
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap(),
                "attempt {attempt} must still be dispatchable"
            );
            store
                .fail_memory_capture("/project", &id, "extraction_failed", 0, true, 50)
                .unwrap();
        }
        assert!(
            store
                .pending_memory_captures("/project", "pi", None, 100)
                .unwrap()
                .is_empty()
        );
        assert!(
            !store
                .begin_memory_capture_attempt("/project", &id, 0)
                .unwrap()
        );
        assert_eq!(
            store.prepare_memory_capture("/project", &id, "[]").unwrap(),
            None
        );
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
                .pending_memory_captures("/project", "pi", None, 100)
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
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap()
            );
            assert!(
                store
                    .prepare_memory_capture("/project", &id, "{}")
                    .unwrap()
                    .is_some()
            );
            refused.push(id);
        }
        let later = accepted(
            store
                .enqueue_memory_capture(numbered_source(40, "The build uses cargo."), 2)
                .unwrap(),
        );

        let jobs = store
            .pending_memory_captures("/project", "pi", None, 10)
            .unwrap();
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
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap()
            );
            assert!(
                store
                    .prepare_memory_capture("/project", &id, &plan)
                    .unwrap()
                    .is_some()
            );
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
        let jobs = store
            .pending_memory_captures("/project", "pi", None, 10)
            .unwrap();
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
        let freeze = |plan: &str| -> u32 {
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap()
            );
            assert!(
                store
                    .prepare_memory_capture("/project", &id, plan)
                    .unwrap()
                    .is_some()
            );
            let (frozen, attempts) = store
                .frozen_memory_capture("/project", &id)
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
                .retry_memory_capture_reconciliation("/project", &id, ("[1]", first), 0, 10)
                .unwrap(),
            CaptureRefusal::Retried
        );
        assert_eq!(
            store.frozen_memory_capture("/project", &id).unwrap(),
            None,
            "a released job holds no plan"
        );
        // The job is dispatched again and freezes the same bytes on the
        // dispatch before the cap.
        for _ in 2..MAX_CAPTURE_ATTEMPTS - 1 {
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap()
            );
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
                        "/project",
                        &id,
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
                    .retry_memory_capture_reconciliation("/project", &id, (plan, attempts), 99, 20)
                    .unwrap(),
                CaptureRefusal::Stale,
                "a late conflict of {why}"
            );
            assert_eq!(row(), before, "{why}");
            assert_eq!(
                store
                    .retain_memory_capture_plan(
                        "/project",
                        &id,
                        (plan, attempts),
                        "kernel_write_failed",
                        99
                    )
                    .unwrap(),
                CaptureRefusal::Stale,
                "a late write failure of {why}"
            );
            assert_eq!(row(), before, "{why}");
        }
        assert_eq!(
            store
                .retain_memory_capture_plan(
                    "/project",
                    &id,
                    ("[1]", second),
                    "kernel_write_failed",
                    77
                )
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
                .refuse_memory_capture_commit(
                    "/project",
                    &id,
                    ("[1]", second),
                    "kernel_write_refused",
                    99,
                    30
                )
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
        let later = accepted(
            store
                .enqueue_memory_capture(numbered_source(1, "The build uses cargo."), 2)
                .unwrap(),
        );
        for dispatch in 1..=MAX_CAPTURE_ATTEMPTS {
            let now = i64::from(dispatch) * 100;
            assert!(
                store
                    .begin_memory_capture_attempt("/project", &id, 0)
                    .unwrap()
            );
            assert!(
                store
                    .prepare_memory_capture("/project", &id, "[]")
                    .unwrap()
                    .is_some()
            );
            let outcome = store
                .retry_memory_capture_reconciliation(
                    "/project",
                    &id,
                    ("[]", dispatch),
                    now + 50,
                    now,
                )
                .unwrap();
            if dispatch < MAX_CAPTURE_ATTEMPTS {
                assert_eq!(outcome, CaptureRefusal::Retried, "dispatch {dispatch}");
                let ripe = |at: i64| -> Vec<String> {
                    store
                        .pending_memory_captures("/project", "pi", None, at)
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
        assert!(
            store
                .begin_memory_capture_attempt("/project", &id, 0)
                .unwrap()
        );
        assert!(
            store
                .prepare_memory_capture("/project", &id, "{}")
                .unwrap()
                .is_some()
        );
        // One model dispatch is recorded; each refusal is one more.
        for refusal in 1..MAX_CAPTURE_ATTEMPTS - 1 {
            let retry_at = i64::from(refusal) * 100;
            assert_eq!(
                store
                    .refuse_memory_capture_commit(
                        "/project",
                        &id,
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
                    .pending_memory_captures("/project", "pi", None, retry_at - 1)
                    .unwrap()
                    .is_empty(),
                "the plan waits for its retry deadline"
            );
            let jobs = store
                .pending_memory_captures("/project", "pi", None, retry_at)
                .unwrap();
            assert_eq!(jobs.len(), 1);
            assert_eq!(jobs[0].attempts, refusal + 1);
            assert!(jobs[0].prepared.is_some(), "the frozen plan is kept");
        }
        assert_eq!(
            store
                .refuse_memory_capture_commit(
                    "/project",
                    &id,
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
                .pending_memory_captures("/project", "pi", None, i64::MAX)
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
                    "/project",
                    &id,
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
        for _ in 0..MAX_CAPTURE_ATTEMPTS + 1 {
            store
                .begin_memory_capture_attempt("/project", &id, 0)
                .unwrap();
            store
                .fail_memory_capture("/project", &id, "kernel_write_failed", 0, false, 50)
                .unwrap();
        }
        let pending = store
            .pending_memory_captures("/project", "pi", None, 100)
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
        for (window, binds) in [
            (PENDING_PLANS_SQL, &["", "pi", "0"][..]),
            (PENDING_SOURCES_SQL, &["", "pi", "0", "prov/model"][..]),
        ] {
            assert_eq!(
                plan(window, binds),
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
    fn a_model_the_redaction_would_alter_is_left_unrecorded_and_waits_for_a_chain() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let shaped = ["prov/model ", "pass", "word=hunter-two"].concat();
        assert_ne!(redact_durable_text(&shaped).text, shaped);
        let recorded = |job: &str| -> Option<String> {
            store
                .with_conn_for_test(|conn| {
                    conn.query_row(
                        "SELECT model FROM memory_capture_jobs WHERE job_id=?1",
                        [job],
                        |row| row.get(0),
                    )
                })
                .unwrap()
        };
        let shaped_job = accepted(
            store
                .enqueue_memory_capture(
                    CaptureSource {
                        model: Some(shaped.as_str()),
                        ..source("Keep this project fact.")
                    },
                    1,
                )
                .unwrap(),
        );
        let named_job = accepted(
            store
                .enqueue_memory_capture(
                    CaptureSource {
                        message_id: "native-2",
                        model: Some("prov/model-a"),
                        ..source("Another project fact.")
                    },
                    1,
                )
                .unwrap(),
        );
        assert_eq!(recorded(shaped_job.as_str()), None);
        assert_eq!(
            recorded(named_job.as_str()).as_deref(),
            Some("prov/model-a")
        );
        // A replay with the same `message_id` preserves the row's `NULL` model.
        store
            .enqueue_memory_capture(
                CaptureSource {
                    model: Some(shaped.as_str()),
                    ..source("Keep this project fact.")
                },
                2,
            )
            .unwrap();
        assert_eq!(recorded(shaped_job.as_str()), None);
        let under = |model: Option<&str>| -> Vec<String> {
            store
                .pending_memory_captures("/project", "pi", model, 10)
                .unwrap()
                .into_iter()
                .map(|job| job.job_id)
                .collect()
        };
        assert!(under(Some(shaped.as_str())).is_empty());
        assert_eq!(under(Some("prov/model-a")), [named_job.clone()]);
        assert_eq!(under(None), [shaped_job, named_job]);
    }

    #[test]
    fn a_source_no_claim_matched_for_a_week_is_abandoned_as_model_unmatched() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "capture");
        let enqueue = |message_id: &'static str, model: Option<&'static str>| {
            accepted(
                store
                    .enqueue_memory_capture(
                        CaptureSource {
                            message_id,
                            model,
                            ..source("Keep this project fact.")
                        },
                        1_000,
                    )
                    .unwrap(),
            )
        };
        let a = enqueue("native-a", Some("prov/model-a"));
        let b = enqueue("native-b", Some("prov/model-b"));
        let none = enqueue("native-none", None);
        let sent = enqueue("native-sent", Some("prov/model-b"));
        assert!(
            store
                .begin_memory_capture_attempt("/project", &sent, 0)
                .unwrap()
        );
        let due = 1_000 + CAPTURE_UNMATCHED_MS;
        assert_eq!(
            store
                .abandon_unmatched_memory_captures("/project", "pi", Some("prov/model-a"), due)
                .unwrap(),
            0,
            "a source stays for the whole window"
        );
        assert_eq!(
            store
                .abandon_unmatched_memory_captures("/project", "pi", Some("prov/model-a"), due + 1)
                .unwrap(),
            2
        );
        let row = |job: &str| -> (Option<String>, String, Option<i64>) {
            store
                .with_conn_for_test(|conn| {
                    conn.query_row(
                        "SELECT last_error,text,abandoned_at_ms FROM memory_capture_jobs WHERE job_id=?1",
                        [job],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    )
                })
                .unwrap()
        };
        for job in [b.as_str(), none.as_str()] {
            assert_eq!(
                row(job),
                (
                    Some("model_unmatched".to_owned()),
                    String::new(),
                    Some(due + 1)
                )
            );
        }
        for job in [a.as_str(), sent.as_str()] {
            assert_eq!(
                row(job).2,
                None,
                "a matched or dispatched source stays queued"
            );
        }
        assert_eq!(
            store.memory_capture_status("/project").unwrap(),
            CaptureQueueStatus {
                pending: 2,
                prepared: 0,
                completed: 0,
                failed: 2
            }
        );
        assert_eq!(
            store
                .abandon_unmatched_memory_captures("/project", "pi", None, due + 1)
                .unwrap(),
            1,
            "a claim that names no model matches none"
        );
        assert_eq!(row(a.as_str()).0.as_deref(), Some("model_unmatched"));
        assert_eq!(row(sent.as_str()).2, None);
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
        store
            .begin_memory_capture_attempt("/project", &completed, 0)
            .unwrap();
        store
            .prepare_memory_capture("/project", &completed, "[]")
            .unwrap();
        assert!(
            store
                .complete_memory_capture("/project", &completed, 7)
                .unwrap()
        );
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
            "pending sources are never pruned, whatever their age"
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
        store
            .begin_memory_capture_attempt("/project", &completed, 0)
            .unwrap();
        store
            .prepare_memory_capture("/project", &completed, "[]")
            .unwrap();
        assert!(
            store
                .complete_memory_capture("/project", &completed, 7)
                .unwrap()
        );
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
            0,
            "an enqueue past the window prunes the expired identity on its own"
        );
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
        store
            .fail_memory_capture("/project", &id, "provider_failed", 100, true, 0)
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
                .pending_memory_captures("/project", "pi", None, 99)
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            store
                .pending_memory_captures("/project", "pi", None, 100)
                .unwrap()
                .len(),
            1
        );
        assert!(!store.complete_memory_capture("/project", &id, 7).unwrap());
        store.delete_session("session", "/project").unwrap();
        assert!(
            !store
                .begin_memory_capture_attempt("/project", &id, 101)
                .unwrap()
        );
        assert_eq!(
            store.prepare_memory_capture("/project", &id, "[]").unwrap(),
            None
        );
    }
}
