use rusqlite::{Transaction, TransactionBehavior};

use super::open::family_sidecars;
use super::outbox::published_watermark;
use super::{CachedSql, KernelError, KernelStore};

/// One-gibibyte main database size used by callers as an operational warning threshold.
///
/// The value is measured in bytes. [`KernelStore::facts`] reports the current size but
/// does not apply this threshold itself.
pub const MAIN_FILE_WARN_BYTES: u64 = 1024 * 1024 * 1024;

/// Combines transaction-consistent commit counters with separately sampled file sizes.
///
/// Sizes are sampled per file outside any transaction, so a concurrent commit or
/// checkpoint can change them between reads. They describe recent growth for
/// alerting, not a snapshot consistent with `commit_seq`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelFacts {
    pub commit_seq: i64,
    pub main_file_bytes: u64,
    pub family_bytes: u64,
    pub minimum_required_checkpoint: Option<i64>,
    pub commit_lag: Option<i64>,
    pub outbox_lag: OutboxLag,
    pub retained_outbox_rows: u64,
    pub artifact_budget: ArtifactBudgetFacts,
    /// [`KernelStore::artifact_ingestion_fail_closed`] read when the sample was taken.
    pub artifact_ingestion_fail_closed: bool,
    /// The scopes of the store that do not load or are no canonical scope.
    pub unreadable_scopes: u64,
}

/// `warn` becomes true at 80 percent of `cap_bytes`. Saturating arithmetic also makes
/// a zero-byte cap warn for every usage value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtifactBudgetFacts {
    pub usage_bytes: u64,
    pub cap_bytes: u64,
    pub warn: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutboxLag {
    /// Published outbox rows the slowest required consumer has not acknowledged.
    /// `None` when the lag counts no registered consumer.
    pub position_lag: Option<i64>,
    pub oldest_unconsumed_age_ms: Option<i64>,
    pub consumer_count: u64,
}

impl KernelStore {
    /// Samples transaction-consistent commit facts, then database-family and artifact sizes.
    ///
    /// `now_ms` is Unix-epoch milliseconds, while `oldest_unconsumed_age_ms` is an elapsed age in milliseconds measured from the oldest pending outbox row.
    /// Future-dated outbox rows report age zero. Missing database sidecar files contribute zero bytes.
    pub fn facts(&self, now_ms: i64) -> Result<KernelFacts, KernelError> {
        Ok(self
            .facts_unless(now_ms, &[], &|| false)?
            .expect("an uncancellable sample completes"))
    }

    /// [`facts`](Self::facts) whose artifact traversal, the longest step,
    /// stops once `cancelled` returns true and yields `None`. The consumer
    /// facts (`minimum_required_checkpoint`, `commit_lag`, `outbox_lag`)
    /// describe the registered consumers other than `excluded`, read in the
    /// transaction that reads the commit counters.
    pub fn facts_unless(
        &self,
        now_ms: i64,
        excluded: &[&str],
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<KernelFacts>, KernelError> {
        if now_ms < 0 {
            return Err(KernelError::InvalidInput);
        }
        // The pooled reader is released before the file and artifact walks so
        // those do not hold one of the two read slots.
        let (commit_seq, consumers, lag, retained_outbox_rows, unreadable_scopes) = {
            let mut reader = self.lock_reader()?;
            let tx = reader
                .transaction_with_behavior(TransactionBehavior::Deferred)
                .map_err(crate::map_sqlite_to_io)?;
            let commit_seq = tx
                .query_row(
                    "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .map_err(crate::map_sqlite)?;
            let consumers = consumer_horizon(&tx, excluded)?;
            let lag = outbox_lag_in(&tx, &consumers, now_ms)?;
            let retained_outbox_rows: u64 = tx
                .query_row("SELECT COUNT(*) FROM outbox", [], |row| {
                    row.get::<_, i64>(0)
                })
                .map_err(crate::map_sqlite)?
                .try_into()
                .unwrap_or(0);
            let unreadable_scopes = crate::scope::unreadable_scopes(&tx)?;
            tx.commit().map_err(crate::map_sqlite_to_io)?;
            (
                commit_seq,
                consumers,
                lag,
                retained_outbox_rows,
                unreadable_scopes,
            )
        };
        // `None` distinguishes no counted consumer from a caught-up consumer.
        let commit_lag = consumers
            .minimum_checkpoint
            .map(|checkpoint| commit_seq.saturating_sub(checkpoint));
        // Sizes are read below the retained root descriptor, so they describe the
        // family the open connections serve even if the root pathname has since
        // been pointed at another store.
        let main_name = self.db_path.file_name().ok_or(KernelError::Io)?;
        let main_file_bytes = file_len(&self.root_directory, main_name)?;
        let family_bytes =
            family_sidecars(&self.db_path)
                .iter()
                .try_fold(main_file_bytes, |total, path| {
                    let name = path.file_name().ok_or(KernelError::Io)?;
                    file_len(&self.root_directory, name).map(|length| total.saturating_add(length))
                })?;
        let Some(artifact_budget) = self.artifact_budget_facts_unless(cancelled)? else {
            return Ok(None);
        };
        Ok(Some(KernelFacts {
            commit_seq,
            main_file_bytes,
            family_bytes,
            minimum_required_checkpoint: consumers.minimum_checkpoint,
            commit_lag,
            outbox_lag: lag,
            unreadable_scopes,
            retained_outbox_rows,
            artifact_budget,
            artifact_ingestion_fail_closed: self.artifact_ingestion_fail_closed(),
        }))
    }

    /// # Errors
    ///
    /// As [`outbox_lag_excluding`](Self::outbox_lag_excluding).
    pub fn outbox_lag(&self, now_ms: i64) -> Result<OutboxLag, KernelError> {
        self.outbox_lag_excluding(now_ms, &[])
    }

    /// [`outbox_lag`](Self::outbox_lag) over the registered consumers other than `excluded`, so a caller that serves a read from some consumers' output measures the lag of those consumers alone. The count, the position lag and the age all describe the remaining consumers; with none remaining the lag reads as it does for an empty consumer set.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::InvalidInput`] if `now_ms` is negative; from the watermark read, which runs where a
    /// remaining consumer has a checkpoint and maps SQLite's errors by kind, [`KernelError::Busy`],
    /// [`KernelError::Conflict`] or [`KernelError::Io`]; and [`KernelError::Io`] if another database operation fails.
    pub fn outbox_lag_excluding(
        &self,
        now_ms: i64,
        excluded: &[&str],
    ) -> Result<OutboxLag, KernelError> {
        self.outbox_lag_with(None, now_ms, excluded)
    }

    /// [`outbox_lag_excluding`](Self::outbox_lag_excluding) under `budget`, on the limited reader: the wait for a
    /// pooled reader ends at the budget's deadline or interrupt, the reader's progress handler asks the budget
    /// as the scans run, and the budget is checked once more behind the read, each with
    /// [`KernelError::Deadline`]. The read takes its snapshot's tip first, one statement more than the plain read.
    ///
    /// # Errors
    ///
    /// As [`outbox_lag_excluding`](Self::outbox_lag_excluding), but for BEGIN and COMMIT, which on the limited reader map SQLite's errors
    /// by kind ([`KernelError::Busy`], [`KernelError::Conflict`] or [`KernelError::Io`]); [`KernelError::Deadline`] for a budget that runs
    /// out while the read waits for a reader, inside a statement or by the check behind the read; and, from the tip's statement at the
    /// snapshot's start, [`KernelError::Busy`] for a busy lock that outlasts the reader's busy timeout and [`KernelError::Io`] for another
    /// failure of that statement.
    pub fn outbox_lag_excluding_within_budget(
        &self,
        now_ms: i64,
        excluded: &[&str],
        budget: &crate::applicability::EvalBudget,
    ) -> Result<OutboxLag, KernelError> {
        self.outbox_lag_with(Some(budget), now_ms, excluded)
    }

    /// The outbox lag over the consumers other than `excluded`, read on a reader taken under `budget` when one
    /// is given and on the plain reader lock when not.
    fn outbox_lag_with(
        &self,
        budget: Option<&crate::applicability::EvalBudget>,
        now_ms: i64,
        excluded: &[&str],
    ) -> Result<OutboxLag, KernelError> {
        if now_ms < 0 {
            return Err(KernelError::InvalidInput);
        }
        let read =
            |tx: &Transaction<'_>| outbox_lag_in(tx, &consumer_horizon(tx, excluded)?, now_ms);
        if let Some(budget) = budget {
            let reader = super::envelope::SnapshotReader::Limited(budget);
            return Ok(self.read_snapshot_with(0, reader, |tx, _| read(tx))?.1);
        }
        let mut reader = self.lock_reader()?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite_to_io)?;
        let lag = read(&tx)?;
        tx.commit().map_err(crate::map_sqlite_to_io)?;
        Ok(lag)
    }

    /// Artifact traversal failures propagate as [`KernelError`].
    pub fn artifact_budget_facts(&self) -> Result<ArtifactBudgetFacts, KernelError> {
        Ok(self
            .artifact_budget_facts_unless(&|| false)?
            .expect("an uncancellable walk completes"))
    }

    fn artifact_budget_facts_unless(
        &self,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<ArtifactBudgetFacts>, KernelError> {
        let Some(usage_bytes) = self.reported_artifact_usage(cancelled)? else {
            return Ok(None);
        };
        let warn_at = self.artifact_cap.saturating_sub(self.artifact_cap / 5);
        Ok(Some(ArtifactBudgetFacts {
            usage_bytes,
            cap_bytes: self.artifact_cap,
            warn: usage_bytes >= warn_at,
        }))
    }
}

struct ConsumerHorizon {
    minimum_checkpoint: Option<i64>,
    count: u64,
}

/// The slowest checkpoint and the count of the registered consumers other than `excluded`.
fn consumer_horizon(
    tx: &Transaction<'_>,
    excluded: &[&str],
) -> Result<ConsumerHorizon, KernelError> {
    let excluded = serde_json::to_string(excluded).map_err(|_| KernelError::InvalidInput)?;
    tx.query_row_cached(
        "SELECT MIN(checkpoint_commit_seq), COUNT(*) FROM outbox_consumers
         WHERE consumer_id NOT IN (SELECT value FROM json_each(?1))",
        [excluded],
        |row| {
            Ok(ConsumerHorizon {
                minimum_checkpoint: row.get::<_, Option<i64>>(0)?,
                count: row.get::<_, i64>(1)?.try_into().unwrap_or(0),
            })
        },
    )
    .map_err(crate::map_sqlite_to_io)
}

/// Position lag counts published rows past the slowest checkpoint rather than
/// subtracting positions, so pruned rows below the horizon cannot skew it and a
/// publication watermark behind the newest commit is respected. Age covers
/// every unconsumed row, published or not, because an unpublished row is still
/// waiting on the consumer.
fn outbox_lag_in(
    tx: &Transaction<'_>,
    consumers: &ConsumerHorizon,
    now_ms: i64,
) -> Result<OutboxLag, KernelError> {
    let Some(checkpoint) = consumers.minimum_checkpoint else {
        return Ok(OutboxLag {
            position_lag: None,
            oldest_unconsumed_age_ms: None,
            consumer_count: consumers.count,
        });
    };
    let watermark = published_watermark(tx)?;
    let position_lag = tx
        .query_row_cached(
            "SELECT COUNT(*) FROM outbox WHERE commit_seq>?1 AND outbox_position<=?2",
            [checkpoint, watermark],
            |row| row.get::<_, i64>(0),
        )
        .map_err(crate::map_sqlite_to_io)?;
    let oldest_unconsumed_created_at = tx
        .query_row_cached(
            "SELECT MIN(created_at) FROM outbox WHERE commit_seq>?1",
            [checkpoint],
            |row| row.get::<_, Option<i64>>(0),
        )
        .map_err(crate::map_sqlite_to_io)?;
    Ok(OutboxLag {
        position_lag: Some(position_lag),
        oldest_unconsumed_age_ms: oldest_unconsumed_created_at
            .map(|created_at| now_ms.saturating_sub(created_at).max(0)),
        consumer_count: consumers.count,
    })
}

/// Size of the entry `name` inside `directory`, or zero when the entry is absent.
fn file_len(directory: &std::fs::File, name: &std::ffi::OsStr) -> Result<u64, KernelError> {
    match rustix::fs::statat(directory, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => Ok(u64::try_from(stat.st_size).unwrap_or(0)),
        Err(rustix::io::Errno::NOENT) => Ok(0),
        Err(_) => Err(KernelError::Io),
    }
}
