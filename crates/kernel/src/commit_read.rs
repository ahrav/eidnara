//! A registered consumer reads canonical commits in `(after_commit, through_commit]` one complete
//! commit at a time; a commit is never split across pages, an oversized commit blocks rather than
//! skips, and missing history or malformed ordinals are refusals rather than an empty stream.

use std::num::{NonZeroU64, NonZeroUsize};

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use super::applicability::EvalBudget;
use super::open::{AcquireLimit, checked_database_incarnation_id};
use super::outbox::{OutboxEntry, outbox_entry};
use super::{CachedSql, KernelError, KernelStore, map_sqlite};

/// Identifies the reader and the target it captured once; retries carry the same request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReadRequest {
    pub consumer_id: String,
    pub incarnation: CommitReadIncarnation,
    /// Commits at or below this sequence are already applied.
    pub after_commit: i64,
    /// The fixed terminal target; nothing above it is read.
    pub through_commit: i64,
}

/// Identifies the history that a captured request's commit sequences refer to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CommitReadIncarnation {
    open_nonce: i64,
    /// A restore keeps `open_nonce` but can let later commits reuse sequences a captured request
    /// already names.
    restore_generation: u64,
}

/// A reader guard captures the target and incarnation together, preventing a restore from
/// separating them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitReadTarget {
    pub through_commit: i64,
    pub incarnation: CommitReadIncarnation,
}

/// One reader guard covers the statement that reads the committed tip and the durable database identity, and the incarnation read beside it. The classification generation brackets that statement under the seqlock discipline of [`crate::EgressSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifiedCommitReadTarget {
    pub database_incarnation_id: String,
    pub target: CommitReadTarget,
    pub classification_generation: Option<u64>,
}

impl IdentifiedCommitReadTarget {
    /// The egress state the capture observed, comparable with an eligibility batch's snapshot.
    pub fn egress_snapshot(&self) -> crate::EgressSnapshot {
        crate::EgressSnapshot {
            tip: self.target.through_commit,
            classification_generation: self.classification_generation,
        }
    }
}

/// Page capacity, checked from `COUNT` and `SUM(LENGTH())` before any payload is selected.
/// `max_payload_bytes` covers payload blobs only, not the other `OutboxEntry` columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitPageBounds {
    pub max_commits: NonZeroUsize,
    pub max_rows: NonZeroUsize,
    pub max_payload_bytes: NonZeroU64,
}

/// The whole of one canonical commit: every retained outbox row in ordinal order, or none for an
/// empty commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompleteCommit {
    pub commit_seq: i64,
    pub rows: Vec<OutboxEntry>,
}

/// Why a page ended where it did. Only this value decides whether the caller is done: `through` can
/// sit below `through_commit` when the target names a gap in `commit_log`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageEnd {
    /// Every commit through the target is in this or an earlier page.
    Exhausted,
    /// The next commit did not fit this page's remaining capacity. The caller applies this page,
    /// then reads again from `through`; the next read decides whether that commit fits a page
    /// alone.
    Deferred { next_commit: i64 },
    /// The first commit of an otherwise empty page exceeds a bound on its own, so nothing was
    /// returned and progress cannot move past `through` without a wider bound.
    Oversized {
        commit_seq: i64,
        rows: usize,
        payload_bytes: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitPage {
    pub commits: Vec<CompleteCommit>,
    /// The highest commit sequence this page completes, or `after_commit` when it completes none.
    pub through: i64,
    pub end: PageEnd,
}

/// A page boundary established from commit shapes alone; no outbox payload was selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitSpan {
    /// The highest commit sequence verified complete, or `after_commit` when none was.
    pub through: i64,
    pub end: PageEnd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CommitReadError {
    #[error("commit read request is malformed")]
    InvalidRequest,
    #[error("commit read names a consumer that is not registered")]
    UnknownConsumer,
    #[error("commit read was captured in another store incarnation")]
    IncarnationMismatch,
    #[error("commit read target lies beyond the committed tip")]
    TargetBeyondTip,
    #[error("commit read range lies below the consumer checkpoint")]
    BelowCheckpoint,
    #[error("commit {commit_seq} has retained events whose outbox rows are gone")]
    MissingHistory { commit_seq: i64 },
    #[error("commit {commit_seq} has more outbox rows than retained events")]
    SurplusRows { commit_seq: i64 },
    #[error("commit {commit_seq} has ordinals that are not 0..n")]
    MalformedOrdinals { commit_seq: i64 },
    #[error(transparent)]
    Kernel(#[from] KernelError),
}

fn sqlite(error: rusqlite::Error) -> CommitReadError {
    CommitReadError::Kernel(map_sqlite(error))
}

pub(crate) fn tip(tx: &Transaction<'_>) -> rusqlite::Result<i64> {
    tx.query_row_cached(
        "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
        [],
        |row| row.get(0),
    )
}

struct CommitShape {
    rows: usize,
    payload_bytes: u64,
}

fn shape(tx: &Transaction<'_>, commit_seq: i64) -> Result<CommitShape, CommitReadError> {
    let (events, event_ordinals): (i64, (Option<i64>, Option<i64>)) = tx
        .query_row_cached(
            "SELECT COUNT(*),MIN(ordinal),MAX(ordinal) FROM change_event WHERE commit_seq=?1",
            [commit_seq],
            |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?))),
        )
        .map_err(sqlite)?;
    let (rows, row_ordinals, payload_bytes): (i64, (Option<i64>, Option<i64>), Option<i64>) = tx
        .query_row_cached(
            "SELECT COUNT(*),MIN(ordinal),MAX(ordinal),SUM(LENGTH(payload))
             FROM outbox WHERE commit_seq=?1",
            [commit_seq],
            |row| Ok((row.get(0)?, (row.get(1)?, row.get(2)?), row.get(3)?)),
        )
        .map_err(sqlite)?;
    if rows < events {
        return Err(CommitReadError::MissingHistory { commit_seq });
    }
    if rows > events {
        return Err(CommitReadError::SurplusRows { commit_seq });
    }
    // Both ends are checked because `ordinal` has no CHECK constraint, and `rows-1` is used
    // because `MAX+1` overflows at `i64::MAX`.
    let contiguous = |(min, max): (Option<i64>, Option<i64>)| match (min, max) {
        (None, None) => rows == 0,
        (Some(0), Some(max)) => max == rows - 1,
        _ => false,
    };
    if !contiguous(event_ordinals) || !contiguous(row_ordinals) {
        return Err(CommitReadError::MalformedOrdinals { commit_seq });
    }
    let corrupt = || CommitReadError::Kernel(KernelError::CorruptCanonicalRow);
    Ok(CommitShape {
        rows: usize::try_from(rows).map_err(|_| corrupt())?,
        payload_bytes: u64::try_from(payload_bytes.unwrap_or(0)).map_err(|_| corrupt())?,
    })
}

fn outbox_rows(
    tx: &Transaction<'_>,
    commit_seq: i64,
    shape: &CommitShape,
) -> Result<Vec<OutboxEntry>, CommitReadError> {
    let last = i64::try_from(shape.rows)
        .map_err(|_| CommitReadError::Kernel(KernelError::CorruptCanonicalRow))?
        - 1;
    let mut statement = tx
        .prepare_cached(
            "SELECT outbox_position,commit_seq,ordinal,object_id,object_kind,source_kind,
                    source_id,source_revision,sensitivity_class,payload,created_at,ordinal=?2
             FROM outbox WHERE commit_seq=?1 ORDER BY ordinal",
        )
        .map_err(sqlite)?;
    let rows = statement
        .query_map(params![commit_seq, last], outbox_entry)
        .map_err(sqlite)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(sqlite)?;
    if rows.len() != shape.rows {
        return Err(CommitReadError::Kernel(KernelError::CorruptCanonicalRow));
    }
    Ok(rows)
}

impl KernelStore {
    /// Reads the durable database identity, which survives an ordinary reopen.
    pub fn database_incarnation_id_within_budget(
        &self,
        budget: &EvalBudget,
    ) -> Result<String, KernelError> {
        let limit = budget.acquire_limit();
        let reader = self.reader_with_limit(&limit)?;
        let identity = super::open::database_incarnation_id_via(&reader)?;
        limit.check()?;
        Ok(identity)
    }

    #[cfg(feature = "test-support")]
    pub fn materialized_outbox_rows_for_test(&self) -> usize {
        self.materialized_outbox_rows
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Captures the committed tip and the incarnation it belongs to from one reader snapshot.
    pub fn capture_commit_read_target(&self) -> Result<CommitReadTarget, KernelError> {
        self.capture_commit_read_target_inner(&AcquireLimit::default())
    }

    /// Exhaustion refuses the target with `KernelError::Deadline`, including when a reader is free.
    pub fn capture_commit_read_target_within_budget(
        &self,
        budget: &EvalBudget,
    ) -> Result<CommitReadTarget, KernelError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.capture_commit_read_target_inner(&limit))
    }

    /// One statement reads `through_commit` and `database_incarnation_id`; the same reader guard covers the call to `self.incarnation()`.
    ///
    /// # Errors
    ///
    /// The method returns [`KernelError::CorruptCanonicalRow`] when the database identity is missing or malformed, and [`KernelError::Deadline`] when the budget is exhausted, including when a reader is free.
    pub fn capture_identified_commit_read_target_within_budget(
        &self,
        budget: &EvalBudget,
    ) -> Result<IdentifiedCommitReadTarget, KernelError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            let reader = self.reader_with_limit(&limit)?;
            let generation_before = self
                .classification_generation
                .load(std::sync::atomic::Ordering::SeqCst);
            let (through_commit, database_incarnation_id) = reader
                .query_row_cached(
                    "SELECT (SELECT COALESCE(MAX(commit_seq),0) FROM commit_log),
                            (SELECT database_incarnation_id FROM kernel_format_marker WHERE singleton=1)",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .map_err(map_sqlite)?;
            let generation_after = self
                .classification_generation
                .load(std::sync::atomic::Ordering::SeqCst);
            let captured = IdentifiedCommitReadTarget {
                database_incarnation_id: checked_database_incarnation_id(database_incarnation_id)?,
                target: CommitReadTarget {
                    through_commit,
                    incarnation: self.incarnation(),
                },
                classification_generation: crate::admission::stable_generation(
                    generation_before,
                    generation_after,
                ),
            };
            limit.check()?;
            Ok(captured)
        })
    }

    fn capture_commit_read_target_inner(
        &self,
        limit: &AcquireLimit,
    ) -> Result<CommitReadTarget, KernelError> {
        let mut reader = self.reader_with_limit(limit)?;
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        let target = CommitReadTarget {
            through_commit: tip(&tx).map_err(map_sqlite)?,
            incarnation: self.incarnation(),
        };
        limit.check()?;
        Ok(target)
    }

    /// Pairing this value with database reads or writes requires a reader or writer guard, because a restore holds every guard while advancing
    /// `restore_generation` and swapping the database; an unguarded comparison with an earlier incarnation detects only a restore that already installed its database.
    pub(crate) fn incarnation(&self) -> CommitReadIncarnation {
        CommitReadIncarnation {
            open_nonce: self.open_nonce,
            restore_generation: self
                .restore_generation
                .load(std::sync::atomic::Ordering::SeqCst),
        }
    }

    /// A caller that acts on the check, such as with a guarded write, holds a reader or writer
    /// guard so a restore cannot occur between the check and the act. An unguarded call detects
    /// any restore that installed its database before the call, because the generation only increases.
    /// A match does not say that the handle is usable: a restore that failed to roll back leaves the generation.
    pub fn require_incarnation(&self, expected: CommitReadIncarnation) -> Result<(), KernelError> {
        if self.incarnation() != expected {
            return Err(KernelError::InvalidInput);
        }
        Ok(())
    }

    /// Reads whole commits in `(after_commit, through_commit]` for a registered consumer until a
    /// bound is reached. Shapes are measured with `COUNT` and `SUM(LENGTH())` before a payload is
    /// selected, so admission precedes materialization. Consumer, incarnation, target, and
    /// checkpoint are checked before any commit is read, and the retained `change_event` inventory
    /// distinguishes an empty commit from pruned outbox history. Everything is read in one snapshot
    /// on one reader connection.
    pub fn read_complete_commits(
        &self,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
    ) -> Result<CommitPage, CommitReadError> {
        self.read_complete_commits_inner(&AcquireLimit::default(), request, bounds)
    }

    /// Exhaustion returns `CommitReadError::Kernel(KernelError::Deadline)`, never a partial page.
    pub fn read_complete_commits_within_budget(
        &self,
        budget: &EvalBudget,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
    ) -> Result<CommitPage, CommitReadError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.read_complete_commits_inner(&limit, request, bounds))
    }

    /// Determines the same page boundary as [`Self::read_complete_commits`] from commit shapes
    /// without reading outbox payloads.
    pub fn verify_complete_commits(
        &self,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
    ) -> Result<CommitSpan, CommitReadError> {
        self.verify_complete_commits_inner(&AcquireLimit::default(), request, bounds)
    }

    /// Exhaustion returns `CommitReadError::Kernel(KernelError::Deadline)`, never a partial span.
    pub fn verify_complete_commits_within_budget(
        &self,
        budget: &EvalBudget,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
    ) -> Result<CommitSpan, CommitReadError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.verify_complete_commits_inner(&limit, request, bounds))
    }

    fn verify_complete_commits_inner(
        &self,
        limit: &AcquireLimit,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
    ) -> Result<CommitSpan, CommitReadError> {
        let (_, through, end) =
            self.walk_complete_commits(limit, request, bounds, |_, _, _| Ok(()))?;
        Ok(CommitSpan { through, end })
    }

    fn read_complete_commits_inner(
        &self,
        limit: &AcquireLimit,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
    ) -> Result<CommitPage, CommitReadError> {
        let (commits, through, end) =
            self.walk_complete_commits(limit, request, bounds, |tx, commit_seq, shape| {
                let rows = outbox_rows(tx, commit_seq, shape)?;
                #[cfg(feature = "test-support")]
                self.materialized_outbox_rows
                    .fetch_add(rows.len(), std::sync::atomic::Ordering::SeqCst);
                Ok(CompleteCommit { commit_seq, rows })
            })?;
        Ok(CommitPage {
            commits,
            through,
            end,
        })
    }

    /// `admit` runs after a commit's shape fits the page and before the page advances past it.
    fn walk_complete_commits<T>(
        &self,
        limit: &AcquireLimit,
        request: &CommitReadRequest,
        bounds: CommitPageBounds,
        mut admit: impl FnMut(&Transaction<'_>, i64, &CommitShape) -> Result<T, CommitReadError>,
    ) -> Result<(Vec<T>, i64, PageEnd), CommitReadError> {
        if request.consumer_id.trim().is_empty()
            || request.after_commit < 0
            || request.through_commit < request.after_commit
        {
            return Err(CommitReadError::InvalidRequest);
        }
        let mut reader = self.reader_with_limit(limit)?;
        if request.incarnation != self.incarnation() {
            return Err(CommitReadError::IncarnationMismatch);
        }
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        let checkpoint: i64 = tx
            .query_row_cached(
                "SELECT checkpoint_commit_seq FROM outbox_consumers WHERE consumer_id=?1",
                [request.consumer_id.as_str()],
                |row| row.get(0),
            )
            .optional()
            .map_err(sqlite)?
            .ok_or(CommitReadError::UnknownConsumer)?;
        if request.after_commit < checkpoint {
            return Err(CommitReadError::BelowCheckpoint);
        }
        if request.through_commit > tip(&tx).map_err(sqlite)? {
            return Err(CommitReadError::TargetBeyondTip);
        }
        // One more than the page can hold, so the commit that ends the page is seen without enumerating the whole range.
        let sequence_limit = i64::try_from(bounds.max_commits.get())
            .unwrap_or(i64::MAX - 1)
            .saturating_add(1);
        let mut sequences = tx
            .prepare_cached(
                "SELECT commit_seq FROM commit_log
                 WHERE commit_seq>?1 AND commit_seq<=?2 ORDER BY commit_seq LIMIT ?3",
            )
            .map_err(sqlite)?;
        let sequences = sequences
            .query_map(
                params![request.after_commit, request.through_commit, sequence_limit],
                |row| row.get::<_, i64>(0),
            )
            .map_err(sqlite)?;

        let mut commits = Vec::new();
        let mut through = request.after_commit;
        let mut used_rows = 0usize;
        let mut used_bytes = 0u64;
        let mut end = None;
        for commit_seq in sequences {
            limit.check()?;
            let commit_seq = commit_seq.map_err(sqlite)?;
            // A page full by count ends before inspecting the next commit; defects in that commit
            // belong to the page it opens.
            if commits.len() == bounds.max_commits.get() {
                end = Some(PageEnd::Deferred {
                    next_commit: commit_seq,
                });
                break;
            }
            let shape = shape(&tx, commit_seq)?;
            let fits = used_rows + shape.rows <= bounds.max_rows.get()
                && used_bytes + shape.payload_bytes <= bounds.max_payload_bytes.get();
            if !fits {
                end = Some(if commits.is_empty() {
                    PageEnd::Oversized {
                        commit_seq,
                        rows: shape.rows,
                        payload_bytes: shape.payload_bytes,
                    }
                } else {
                    PageEnd::Deferred {
                        next_commit: commit_seq,
                    }
                });
                break;
            }
            limit.check()?;
            let admitted = admit(&tx, commit_seq, &shape)?;
            used_rows += shape.rows;
            used_bytes += shape.payload_bytes;
            through = commit_seq;
            commits.push(admitted);
        }
        limit.check()?;
        Ok((commits, through, end.unwrap_or(PageEnd::Exhausted)))
    }

    /// When each commit of `commit_seqs` was recorded, in milliseconds since
    /// the Unix epoch by the writer's clock, keyed by sequence. A sequence
    /// the log does not hold has no entry. One statement on one reader reads
    /// every time, so the times are of one snapshot.
    pub fn commits_recorded_at(
        &self,
        commit_seqs: &[i64],
    ) -> Result<std::collections::HashMap<i64, i64>, KernelError> {
        if commit_seqs.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let reader = self.lock_reader()?;
        commits_recorded_at_on(&reader, commit_seqs)
    }

    /// [`Self::commits_recorded_at`] whose wait for a pooled reader ends at `budget`'s deadline or interrupt with [`KernelError::Deadline`].
    pub fn commits_recorded_at_within_budget(
        &self,
        commit_seqs: &[i64],
        budget: &crate::applicability::EvalBudget,
    ) -> Result<std::collections::HashMap<i64, i64>, KernelError> {
        if commit_seqs.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let reader = self.lock_reader_within(&budget.acquire_limit())?;
        commits_recorded_at_on(&reader, commit_seqs)
    }
}

/// The recorded times of `commit_seqs` read in one statement on `reader`.
fn commits_recorded_at_on(
    reader: &rusqlite::Connection,
    commit_seqs: &[i64],
) -> Result<std::collections::HashMap<i64, i64>, KernelError> {
    let sequences = serde_json::to_string(commit_seqs).map_err(|_| KernelError::InvalidInput)?;
    let mut statement = reader
        .prepare_cached(
            "SELECT commit_seq, recorded_at FROM commit_log
             WHERE commit_seq IN (SELECT value FROM json_each(?1))",
        )
        .map_err(map_sqlite)?;
    let times = statement
        .query_map([sequences], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(map_sqlite)?
        .collect::<rusqlite::Result<_>>()
        .map_err(map_sqlite)?;
    Ok(times)
}
