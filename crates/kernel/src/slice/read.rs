use rusqlite::{OptionalExtension, Transaction, TransactionBehavior};

use std::borrow::Cow;
use std::collections::HashSet;

use serde::Deserialize;

use super::{DecisionAttribution, DecisionPayload, ObservationPayload};
use crate::admission::SUPPORT_EVENT_KIND;
use crate::envelope::{SnapshotReader, erased_sql};
use crate::{CachedSql, KernelError, KernelStore, Sensitivity};

/// Decision visible at a requested commit sequence.
///
/// Optional identifiers preserve nullable database relationships. `created_commit_seq` is the
/// sequence that introduced the row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRow {
    pub decision_id: String,
    pub object_id: String,
    pub proposition_id: Option<String>,
    pub scope_id: Option<String>,
    pub anchor_id: Option<String>,
    pub evidence_id: Option<String>,
    pub decision_kind: String,
    pub payload: DecisionPayload,
    pub attribution: DecisionAttribution,
    pub created_commit_seq: i64,
    pub sensitivity: Sensitivity,
    /// Whether the row is retired by now, whatever commit it is read at, and its stored payload is exactly what an
    /// operator's rewrite stores. So reads a record that an operator erased, and one whose writer stored the same text and
    /// that an ordinary act retired. Whether a reader is given such a row is the caller's to judge.
    pub erased: bool,
}

/// Events examined per linked row [`KernelStore::linked_decision_evidence_within_budget`] may return.
pub const LINKED_EVENT_WINDOW: usize = 4;

/// One evidence row a decision cites, itself or through one of its events, and whether that evidence was live at the snapshot read. A citation requires the evidence to be live when it is made, so only a later invalidation, such as an operator's artifact deletion, makes a cited row not live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedEvidence {
    pub evidence_id: String,
    pub live: bool,
}

/// One keyset page of decisions with their registry rows, from [`KernelStore::decision_page_within_budget`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionPage {
    /// Live decisions in object-id order.
    pub decisions: Vec<PagedDecision>,
    /// The cursor after which the next page starts; `None` when the page reached the last decision.
    pub next: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PagedDecision {
    pub object: crate::ObjectRow,
    pub decision: DecisionRow,
    /// The latest commit at or before the page's sequence that created this decision or folded a predecessor into it. A fold keeps the survivor's row and creation commit, so a reader replaying commits after a checkpoint below this value has not yet applied the fold that invalidated the predecessor.
    pub lineage_commit_seq: i64,
}

/// What [`KernelStore::scan_decision_payloads`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadScan {
    /// The object ids of the accepted decisions, in no stated order.
    pub object_ids: Vec<String>,
    /// Whether the scan read its last row. When it is `false`, `object_ids` holds what the scan had accepted by then.
    pub complete: bool,
}

/// Observation visible at a requested commit sequence.
///
/// `observed_at` is the stored observation timestamp. `created_commit_seq` orders the row in the
/// commit history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationRow {
    pub observation_id: String,
    pub object_id: String,
    pub proposition_id: Option<String>,
    pub scope_id: Option<String>,
    pub anchor_id: Option<String>,
    pub evidence_id: Option<String>,
    pub observation_kind: String,
    pub payload: ObservationPayload,
    pub observed_at: i64,
    pub created_commit_seq: i64,
    pub sensitivity: Sensitivity,
}

/// Point-in-time decision and observation view.
///
/// Rows are ordered lexicographically by their IDs. `known_as_of` records the requested commit
/// sequence, while `tip` records the latest commit visible in the same read transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceSnapshot {
    pub known_as_of: i64,
    pub tip: i64,
    pub decisions: Vec<DecisionRow>,
    pub observations: Vec<ObservationRow>,
}

impl KernelStore {
    /// Reads decisions and observations live at `requested` from one deferred transaction.
    ///
    /// Returns [`KernelError::InvalidInput`] for a negative sequence,
    /// [`KernelError::FutureSnapshot`] when `requested` exceeds the transaction's current tip,
    /// [`KernelError::CorruptCanonicalRow`] for invalid stored JSON payloads,
    /// the SQLite classification (`Busy`, `Conflict`, `Io`) for a row that
    /// fails while being read, and [`KernelError::Io`] for lock, statement, or
    /// commit failures.
    pub fn slice_as_of(&self, requested: i64) -> Result<SliceSnapshot, KernelError> {
        let mut reader = self.lock_reader()?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite_to_io)?;
        let snapshot = load_slice(&tx, requested)?;
        tx.commit().map_err(crate::map_sqlite_to_io)?;
        Ok(snapshot)
    }

    /// The live observation of one object at `requested`, looked up by the object's unique id.
    ///
    /// Returns the same errors as [`Self::slice_as_of`].
    pub fn observation_for_object_as_of(
        &self,
        object_id: &str,
        requested: i64,
    ) -> Result<Option<ObservationRow>, KernelError> {
        let mut reader = self.lock_reader()?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite_to_io)?;
        snapshot_tip(&tx, requested)?;
        let row = load_observation_for_object(&tx, requested, object_id)?;
        tx.commit().map_err(crate::map_sqlite_to_io)?;
        Ok(row)
    }

    /// One keyset page of the decisions created at or before `requested`, in object-id order after `after`.
    ///
    /// The page examines at most `max_rows` decision rows, live or invalidated, so its work is bounded whatever the share of invalidated decisions. It returns the live ones with their registry rows as they stood at `requested`, and stops before a live decision whose payload would take the page past `max_payload_bytes`; a single decision larger than the bound is returned alone. `next` is the last examined object id while decisions remain after it. The wait for a pooled reader stops at `budget`'s deadline or interrupt.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::Deadline`] when no reader frees before the budget runs out, [`KernelError::InvalidInput`] for a negative sequence, [`KernelError::FutureSnapshot`] when `requested` exceeds the tip, and [`KernelError::CorruptCanonicalRow`] for a decision without its registry row or with an invalid stored payload.
    pub fn decision_page_within_budget(
        &self,
        requested: i64,
        after: Option<&str>,
        max_rows: std::num::NonZeroUsize,
        max_payload_bytes: std::num::NonZeroU64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<DecisionPage, KernelError> {
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite)?;
        snapshot_tip(&tx, requested)?;
        let limit = i64::try_from(max_rows.get()).unwrap_or(i64::MAX);
        let keys: Vec<(String, u64, bool)> = tx
            .prepare_cached(
                "SELECT object_id, length(decision_payload),
                        invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq
                 FROM decisions
                 WHERE created_commit_seq<=?1 AND object_id>?2
                 ORDER BY object_id
                 LIMIT ?3",
            )
            .and_then(|mut statement| {
                statement
                    .query_map(
                        rusqlite::params![requested, after.unwrap_or(""), limit.saturating_add(1)],
                        |row| {
                            let size: i64 = row.get(1)?;
                            Ok((row.get(0)?, u64::try_from(size).unwrap_or(0), row.get(2)?))
                        },
                    )?
                    .collect()
            })
            .map_err(crate::map_sqlite)?;
        let mut examined = 0;
        let mut bytes = 0_u64;
        let mut live = Vec::new();
        for (object_id, size, is_live) in keys.iter().take(max_rows.get()) {
            if *is_live {
                if !live.is_empty() && bytes.saturating_add(*size) > max_payload_bytes.get() {
                    break;
                }
                bytes = bytes.saturating_add(*size);
                live.push(object_id.clone());
            }
            examined += 1;
        }
        // The byte cut never stops before the first live row and `max_rows` is nonzero, so `examined` is at least 1 whenever rows remain.
        let next = (examined < keys.len()).then(|| keys[examined - 1].0.clone());
        let decisions = load_decisions_for_objects(&tx, requested, &live)?;
        let ids = serde_json::to_string(&live).map_err(|_| KernelError::Io)?;
        let mut objects = crate::envelope::load_object_states(&tx, &ids)?;
        let mut folds = load_latest_folds(&tx, requested, &ids)?;
        let mut page = decisions
            .into_iter()
            .map(|decision| {
                let mut object = objects
                    .remove(&decision.object_id)
                    .ok_or(KernelError::CorruptCanonicalRow)?
                    .object;
                // A registry row is invalidated in the same commit as its decision, and the decision is live at `requested`, so the row's snapshot view is its live state.
                object.invalidated_commit_seq = None;
                object.superseded_by = None;
                let lineage_commit_seq = folds
                    .remove(&decision.object_id)
                    .map_or(object.created_commit_seq, |fold| {
                        fold.max(object.created_commit_seq)
                    });
                Ok(PagedDecision {
                    object,
                    decision,
                    lineage_commit_seq,
                })
            })
            .collect::<Result<Vec<_>, KernelError>>()?;
        if page.len() != live.len() {
            return Err(KernelError::CorruptCanonicalRow);
        }
        page.sort_by(|a, b| a.object.object_id.cmp(&b.object.object_id));
        tx.commit().map_err(crate::map_sqlite)?;
        Ok(DecisionPage {
            decisions: page,
            next,
        })
    }

    /// Query work scales with `object_ids`, not the store's total decision count.
    ///
    /// Object IDs are bound as one JSON array and matched through `json_each`, so the
    /// statement text is fixed and no bound-variable limit applies to the id count.
    /// Result order is unspecified; callers key rows by `object_id`.
    /// An empty id list returns an empty vector, after `requested` has been
    /// validated against the snapshot like any other call.
    ///
    /// Returns [`KernelError::InvalidInput`] for a negative sequence,
    /// [`KernelError::FutureSnapshot`] when `requested` exceeds the transaction's current tip,
    /// [`KernelError::CorruptCanonicalRow`] for invalid stored JSON payloads,
    /// the SQLite classification (`Busy`, `Conflict`, `Io`) for a row that
    /// fails while being read, and [`KernelError::Io`] for lock, statement, or
    /// commit failures.
    pub fn decisions_for_objects_as_of(
        &self,
        object_ids: &[String],
        requested: i64,
    ) -> Result<Vec<DecisionRow>, KernelError> {
        let mut reader = self.lock_reader()?;
        decisions_for_objects_on(&mut reader, object_ids, requested)
    }

    /// [`Self::decisions_for_objects_as_of`] whose wait for a pooled reader ends at `budget`'s deadline or interrupt with [`KernelError::Deadline`]: the budget bounds that wait alone, and the statements run on the plain connection to their end, waiting out a busy lock in its busy timeout; a read that must end inside a statement uses [`Self::decisions_for_objects_as_of_limited`].
    pub fn decisions_for_objects_as_of_within_budget(
        &self,
        object_ids: &[String],
        requested: i64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<DecisionRow>, KernelError> {
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        decisions_for_objects_on(&mut reader, object_ids, requested)
    }

    /// [`Self::decisions_for_objects_as_of`] on the limited reader: the wait for a pooled reader and each
    /// statement end at `budget`'s deadline or interrupt, and the snapshot's first statement is tried again at a
    /// busy SQLite lock under the budget for as long as the reader's own busy timeout.
    ///
    /// # Errors
    ///
    /// [`KernelError::Deadline`] for a budget that runs out while the read waits for a reader, inside a statement
    /// or by the check behind the read; [`KernelError::Busy`] for a busy lock at the snapshot's first statement that
    /// outlasts the reader's busy timeout; the SQLite classification (`Busy`, `Conflict`, `Io`) for a failed BEGIN
    /// or COMMIT; and otherwise as [`Self::decisions_for_objects_as_of`].
    pub fn decisions_for_objects_as_of_limited(
        &self,
        object_ids: &[String],
        requested: i64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<DecisionRow>, KernelError> {
        let reader = crate::envelope::SnapshotReader::Limited(budget);
        self.read_snapshot_with(requested, reader, |tx, _| {
            if object_ids.is_empty() {
                return Ok(Vec::new());
            }
            load_decisions_for_objects(tx, requested, object_ids)
        })
        .map(|(_, rows)| rows)
    }

    /// The object ids `observation_id` depends on through `dependency_kind`,
    /// in insertion order. Dependencies are written with the observation and
    /// never change, so no snapshot sequence applies. An unknown observation
    /// has no dependencies and yields an empty vector.
    #[cfg(feature = "test-support")]
    pub fn observation_dependency_targets_for_test(
        &self,
        observation_id: &str,
        dependency_kind: &str,
    ) -> Result<Vec<String>, KernelError> {
        let mut reader = self.lock_reader()?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite_to_io)?;
        let targets = {
            let mut statement = tx
                .prepare_cached(
                    "SELECT dependency_object_id FROM observation_dependencies
                      WHERE observation_id=?1 AND dependency_kind=?2
                      ORDER BY rowid",
                )
                .map_err(crate::map_sqlite_to_io)?;
            statement
                .query_map([observation_id, dependency_kind], |row| {
                    row.get::<_, String>(0)
                })
                .map_err(crate::map_sqlite_to_io)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(crate::map_sqlite_to_io)?
        };
        tx.commit().map_err(crate::map_sqlite_to_io)?;
        Ok(targets)
    }

    /// The evidence the decision at `decision_object_id` cites at snapshot `requested`: its own `evidence_id` and the evidence of its newest events, most recently cited first, ties in evidence-id order, at most `max` rows. Each row says whether the evidence was live at `requested`. The read walks the decision's events newest first in primary-key order and stops after the newest [`LINKED_EVENT_WINDOW`] × `max` at or before `requested`, so its work is bounded by that window and the events newer than the snapshot, whatever the decision's history. It stops sooner once `max` rows carry citations newer than the next event, which no older event can change; a decision that re-cites the same evidence heavily inside that window can return fewer than `max` rows. A decision unknown at `requested` cites nothing; one retired at `requested` still reports the citations it made. The wait for a pooled reader stops at `budget`'s deadline or interrupt.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::Deadline`] when no reader frees before the budget runs out, [`KernelError::InvalidInput`] for a negative sequence, [`KernelError::FutureSnapshot`] when `requested` exceeds the tip, and the SQLite classification (`Busy`, `Conflict`, `Io`) for a read that fails.
    pub fn linked_decision_evidence_within_budget(
        &self,
        decision_object_id: &str,
        requested: i64,
        max: std::num::NonZeroUsize,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<LinkedEvidence>, KernelError> {
        let mut rows = self.linked_decisions_evidence_within_budget(
            &[decision_object_id],
            requested,
            max,
            budget,
        )?;
        Ok(rows.pop().unwrap_or_default())
    }

    /// [`Self::linked_decision_evidence_within_budget`] for each of `decision_object_ids`, in request order, all read in one snapshot transaction; the work is that read's bound once per id.
    ///
    /// # Errors
    ///
    /// As [`Self::linked_decision_evidence_within_budget`].
    pub fn linked_decisions_evidence_within_budget(
        &self,
        decision_object_ids: &[&str],
        requested: i64,
        max: std::num::NonZeroUsize,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<Vec<LinkedEvidence>>, KernelError> {
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite)?;
        snapshot_tip(&tx, requested)?;
        let rows = decision_object_ids
            .iter()
            .map(|decision_object_id| linked_evidence(&tx, decision_object_id, requested, max))
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite)?;
        tx.commit().map_err(crate::map_sqlite)?;
        Ok(rows)
    }

    /// Returns decision-payload sizes in bytes at snapshot `requested`, keyed by `object_id`: the query reads `length(decision_payload)` only, so a caller can bound how many full payloads it materializes before asking for any of them.
    ///
    /// Uses the same id binding, snapshot, and error semantics as [`Self::decisions_for_objects_as_of`], except that no payload is parsed, so [`KernelError::CorruptCanonicalRow`] is never returned, and that a statement or commit failure also answers its SQLite classification.
    pub fn decision_payload_sizes_as_of(
        &self,
        object_ids: &[String],
        requested: i64,
    ) -> Result<Vec<(String, u64)>, KernelError> {
        let mut reader = self.lock_reader()?;
        decision_payload_sizes_on(&mut reader, object_ids, requested)
    }

    /// [`Self::decision_payload_sizes_as_of`] whose wait for a pooled reader ends at `budget`'s deadline or interrupt with [`KernelError::Deadline`]: the budget bounds that wait alone, and the statements run on the plain connection to their end, waiting out a busy lock in its busy timeout; a read that must end inside a statement uses [`Self::decision_payload_sizes_as_of_limited`].
    pub fn decision_payload_sizes_as_of_within_budget(
        &self,
        object_ids: &[String],
        requested: i64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<(String, u64)>, KernelError> {
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        decision_payload_sizes_on(&mut reader, object_ids, requested)
    }

    /// [`Self::decision_payload_sizes_as_of`] on the limited reader, as [`Self::decisions_for_objects_as_of_limited`]
    /// reads the decisions.
    ///
    /// # Errors
    ///
    /// As [`Self::decisions_for_objects_as_of_limited`] but for its rows: no payload is parsed, so [`KernelError::CorruptCanonicalRow`] is
    /// never returned, and a failure of the statement over the decisions' lengths answers its SQLite classification while the budget holds at the check behind the read.
    pub fn decision_payload_sizes_as_of_limited(
        &self,
        object_ids: &[String],
        requested: i64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<(String, u64)>, KernelError> {
        let reader = crate::envelope::SnapshotReader::Limited(budget);
        self.read_snapshot_with(requested, reader, |tx, _| {
            if object_ids.is_empty() {
                return Ok(Vec::new());
            }
            load_decision_payload_sizes(tx, requested, object_ids)
        })
        .map(|(_, sizes)| sizes)
    }

    /// Those of the decisions `object_ids`, live at `requested`, that are erased by now, as [`DecisionRow::erased`] says it.
    /// It reads no payload of another length than the marker's.
    ///
    /// # Errors
    ///
    /// [`KernelError::FutureSnapshot`] where `requested` exceeds the tip, and else the SQLite classification of a read that
    /// fails.
    pub fn erased_decisions(
        &self,
        object_ids: &[String],
        requested: i64,
    ) -> Result<HashSet<String>, KernelError> {
        let ids = serde_json::to_string(object_ids).map_err(|_| KernelError::Io)?;
        let sql = format!(
            "SELECT object_id FROM decisions
             WHERE object_id IN (SELECT value FROM json_each(?1))
               AND created_commit_seq<=?2 AND ?2<invalidated_commit_seq AND {}",
            erased_sql("decisions")
        );
        self.read_snapshot(requested, |tx, _| {
            let mut statement = tx.prepare_cached(&sql).map_err(crate::map_sqlite)?;
            let rows = statement.query_map(rusqlite::params![ids, requested], |row| row.get(0));
            let rows = rows.and_then(Iterator::collect);
            rows.map_err(crate::map_sqlite)
        })
        .map(|(_, erased)| erased)
    }

    /// The decisions of `domain_id`, of any project and live or not, that rest on evidence which a commit behind `requested`
    /// classed `secret` and which was of another class at `requested`: the evidence that the decision cites, that supports
    /// it, or that stands behind an observation which admitted it or its lineage. Such a class hides a decision from every
    /// surface but the audit's. A caller asks the serving view whether one is hidden: an admission since can have left the
    /// evidence behind. The class that an ingest gives evidence of no live row has no change event, so it is not told.
    ///
    /// # Errors
    ///
    /// [`KernelError::Deadline`] where the budget ends first, [`KernelError::FutureSnapshot`] where `requested` exceeds the
    /// tip, and else the SQLite classification of a read that fails.
    pub fn decisions_classed_since(
        &self,
        domain_id: &str,
        requested: i64,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<HashSet<String>, KernelError> {
        let sql = format!(
            "WITH classed(evidence_id) AS MATERIALIZED (
                 SELECT e.evidence_id FROM change_event c
                 CROSS JOIN evidence_meta e ON e.object_id=c.object_id
                 CROSS JOIN object_registry r ON r.object_id=c.object_id
                 WHERE c.commit_seq>?1 AND c.change_kind='classify'
                   AND e.sensitivity_class='secret' AND r.sensitivity_class<>'secret'
                   AND NOT EXISTS(SELECT 1 FROM change_event p
                       WHERE p.object_id=c.object_id AND p.commit_seq<=?1 AND p.change_kind='classify'
                         AND json_extract(CAST(p.payload AS TEXT),'$.audit.sensitivity')='secret'))
             SELECT o.object_id FROM (
                 SELECT d.object_id FROM classed CROSS JOIN decisions d USING(evidence_id)
                 UNION SELECT d.object_id FROM classed CROSS JOIN decision_events v USING(evidence_id)
                     CROSS JOIN decisions d USING(decision_id)
                     WHERE v.event_kind='{SUPPORT_EVENT_KIND}' AND v.commit_seq<=?1
                 UNION SELECT n.object_id FROM classed CROSS JOIN observations t USING(evidence_id)
                     CROSS JOIN admission_decisions a ON a.trigger_object_id=t.object_id
                     CROSS JOIN object_registry n ON n.source_kind=a.source_kind
                        AND n.source_id=a.source_id AND n.source_revision=a.source_revision
             ) CROSS JOIN object_registry o USING(object_id)
             WHERE o.domain_id=?2 AND o.object_kind='decision'"
        );
        let read = |tx: &Transaction<'_>, _| {
            let mut statement = tx.prepare_cached(&sql).map_err(crate::map_sqlite)?;
            let rows =
                statement.query_map(rusqlite::params![requested, domain_id], |row| row.get(0));
            let ids = rows.and_then(Iterator::collect);
            ids.map_err(crate::map_sqlite)
        };
        self.read_snapshot_with(requested, SnapshotReader::Limited(budget), read)
            .map(|(_, ids)| ids)
    }

    /// The decisions of `domain_id` under the scope `scope_id` that a commit after `after` and up to `through` created,
    /// live or not, whose stored payload bytes `accepts` takes.
    ///
    /// One statement hands each payload to `accepts` where SQLite holds it, so the scan keeps the accepted ids alone,
    /// whatever the size of the domain. Rows of other domains and scopes are passed over with their payloads unread.
    ///
    /// The wait for a pooled reader and the scan end at `budget`'s deadline or interrupt with
    /// [`KernelError::Deadline`]. The scan also has `time` of its own on the limited reader, counted from the moment
    /// the reader is held. Where that passes while the budget lasts, the scan ends inside its statement and is no
    /// error: [`PayloadScan::complete`] is `false`. So a scan too long for its time is told from a caller that had
    /// too little left.
    pub fn scan_decision_payloads(
        &self,
        domain_id: &str,
        scope_id: &str,
        (after, through): (i64, i64),
        budget: &crate::applicability::EvalBudget,
        time: std::time::Duration,
        mut accepts: impl FnMut(&[u8]) -> bool,
    ) -> Result<PayloadScan, KernelError> {
        // A scan from the first commit reads the scope's decisions; one from a later commit reads the commits since,
        // so its cost follows them and not the scope.
        const SCOPE_SQL: &str = "SELECT d.object_id,d.decision_payload
             FROM decisions d INDEXED BY idx_decisions_scope_fk
             CROSS JOIN object_registry o ON o.object_id=d.object_id
             WHERE d.scope_id=?1 AND o.domain_id=?2 AND d.created_commit_seq>?3 AND d.created_commit_seq<=?4";
        const SINCE_SQL: &str = "SELECT d.object_id,d.decision_payload
             FROM decisions d INDEXED BY idx_decisions_known_as_of
             CROSS JOIN object_registry o ON o.object_id=d.object_id
             WHERE d.created_commit_seq>?3 AND d.created_commit_seq<=?4 AND d.scope_id=?1 AND o.domain_id=?2";
        let reader = self.lock_reader_within(&budget.acquire_limit())?;
        // Linked, so the scan's own end leaves the caller's budget as it is.
        let limit = budget
            .linked()
            .bounded_by(std::time::Instant::now() + time)
            .acquire_limit();
        let mut object_ids = Vec::new();
        let scan = || -> Result<(), KernelError> {
            let mut reader = self.limited_connection(reader, &limit)?;
            let tx = reader.transaction(TransactionBehavior::Deferred)?;
            tx.retry_busy(|| snapshot_tip(&tx, 0))?;
            let mut statement = tx
                .prepare_cached(if after > 0 { SINCE_SQL } else { SCOPE_SQL })
                .map_err(crate::map_sqlite)?;
            let mut rows = statement
                .query(rusqlite::params![scope_id, domain_id, after, through])
                .map_err(crate::map_sqlite)?;
            while let Some(row) = rows.next().map_err(crate::map_sqlite)? {
                let payload = row
                    .get_ref(1)
                    .map_err(crate::map_sqlite)?
                    .as_blob()
                    .map_err(|_| KernelError::CorruptCanonicalRow)?;
                if accepts(payload) {
                    object_ids.push(row.get(0).map_err(crate::map_sqlite)?);
                }
            }
            Ok(())
        };
        let complete = match scan() {
            _ if budget.is_exhausted() => return Err(KernelError::Deadline),
            Ok(()) => true,
            Err(KernelError::Deadline) => false,
            Err(error) => return Err(error),
        };
        Ok(PayloadScan {
            object_ids,
            complete,
        })
    }
}

fn decision_payload_sizes_on(
    reader: &mut rusqlite::Connection,
    object_ids: &[String],
    requested: i64,
) -> Result<Vec<(String, u64)>, KernelError> {
    {
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite)?;
        snapshot_tip(&tx, requested)?;
        if object_ids.is_empty() {
            return Ok(Vec::new());
        }
        let sizes = load_decision_payload_sizes(&tx, requested, object_ids)?;
        tx.commit().map_err(crate::map_sqlite)?;
        Ok(sizes)
    }
}

/// Loads one snapshot from the caller's transaction so tip and rows share a database view.
pub(super) fn load_slice(
    tx: &Transaction<'_>,
    requested: i64,
) -> Result<SliceSnapshot, KernelError> {
    let tip = snapshot_tip(tx, requested)?;
    Ok(SliceSnapshot {
        known_as_of: requested,
        tip,
        decisions: load_decisions(tx, requested)?,
        observations: load_observations(tx, requested)?,
    })
}

fn decisions_for_objects_on(
    reader: &mut rusqlite::Connection,
    object_ids: &[String],
    requested: i64,
) -> Result<Vec<DecisionRow>, KernelError> {
    let tx = reader
        .transaction_with_behavior(TransactionBehavior::Deferred)
        .map_err(crate::map_sqlite_to_io)?;
    snapshot_tip(&tx, requested)?;
    if object_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = load_decisions_for_objects(&tx, requested, object_ids)?;
    tx.commit().map_err(crate::map_sqlite_to_io)?;
    Ok(rows)
}

/// Returns the transaction-visible tip after validating `requested` against the commit range.
pub(crate) fn snapshot_tip(tx: &Transaction<'_>, requested: i64) -> Result<i64, KernelError> {
    if requested < 0 {
        return Err(KernelError::InvalidInput);
    }
    let tip = tx
        .query_row_cached(
            "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(crate::map_sqlite)?;
    if requested > tip {
        return Err(KernelError::FutureSnapshot);
    }
    Ok(tip)
}

/// The rows of [`KernelStore::linked_decision_evidence_within_budget`], read in `tx`: the decision's own evidence and the evidence of its newest [`LINKED_EVENT_WINDOW`] × `max` events at or before `requested`, each kept at its latest citation, ordered by that citation newest first and then by evidence id, at most `max` rows.
fn linked_evidence(
    tx: &Transaction<'_>,
    decision_object_id: &str,
    requested: i64,
    max: std::num::NonZeroUsize,
) -> rusqlite::Result<Vec<LinkedEvidence>> {
    let Some((decision_id, created, own)) = tx
        .prepare_cached(
            "SELECT d.decision_id, d.created_commit_seq, m.evidence_id,
                    m.invalidated_commit_seq IS NULL OR ?2<m.invalidated_commit_seq
               FROM decisions d LEFT JOIN evidence_meta m ON m.evidence_id=d.evidence_id
              WHERE d.object_id=?1 AND d.created_commit_seq<=?2",
        )?
        .query_row(rusqlite::params![decision_object_id, requested], |row| {
            let own = row
                .get::<_, Option<String>>(2)?
                .map(|evidence_id| -> rusqlite::Result<_> { Ok((evidence_id, row.get(3)?)) })
                .transpose()?;
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, own))
        })
        .optional()?
    else {
        return Ok(Vec::new());
    };
    // Each evidence id with its latest citation and liveness.
    let mut cited: Vec<(String, i64, bool)> = Vec::new();
    let cite = |cited: &mut Vec<(String, i64, bool)>, evidence_id: &str, cited_at, live| {
        if let Some(entry) = cited.iter_mut().find(|(id, ..)| id == evidence_id) {
            entry.1 = entry.1.max(cited_at);
        } else {
            cited.push((evidence_id.to_string(), cited_at, live));
        }
    };
    if let Some((evidence_id, live)) = &own {
        cite(&mut cited, evidence_id, created, *live);
    }
    let mut events = tx.prepare_cached(
        "SELECT m.evidence_id, e.commit_seq,
                m.invalidated_commit_seq IS NULL OR ?2<m.invalidated_commit_seq
           FROM decision_events e LEFT JOIN evidence_meta m ON m.evidence_id=e.evidence_id
          WHERE e.decision_id=?1 AND e.commit_seq<=?2
          ORDER BY e.event_ordinal DESC",
    )?;
    let mut rows = events.query(rusqlite::params![decision_id, requested])?;
    // Stepping stops at the window, so the walk reads no older event. An append takes its decision's next ordinal in its own commit, and events are never updated or deleted, so commit sequences never rise along the walk: once `max` ids are cited after this event's commit, no later row can enter or reorder them, and the walk stops there.
    for _ in 0..max.get().saturating_mul(LINKED_EVENT_WINDOW) {
        let Some(row) = rows.next()? else { break };
        let cited_at: i64 = row.get(1)?;
        let settled = cited.iter().filter(|(_, at, _)| *at > cited_at).count() >= max.get();
        if settled {
            break;
        }
        if let Some(evidence_id) = row.get_ref(0)?.as_str_or_null()? {
            cite(&mut cited, evidence_id, cited_at, row.get(2)?);
        }
    }
    cited.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    cited.truncate(max.get());
    Ok(cited
        .into_iter()
        .map(|(evidence_id, _, live)| LinkedEvidence { evidence_id, live })
        .collect())
}

/// Loads decisions live at `requested`, ordered by `decision_id`.
pub(super) fn load_decisions(
    tx: &Transaction<'_>,
    requested: i64,
) -> Result<Vec<DecisionRow>, KernelError> {
    let mut statement = tx
        .prepare(&format!(
            "SELECT decision_id,object_id,proposition_id,scope_id,anchor_id,evidence_id,
                    decision_kind,decision_payload,created_commit_seq,
                    sensitivity_class,{}
             FROM decisions
             WHERE created_commit_seq<=?1
               AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)
             ORDER BY decision_id",
            erased_sql("decisions")
        ))
        .map_err(crate::map_sqlite_to_io)?;
    let rows = statement
        .query_map([requested], decision_row_from)
        .map_err(crate::map_sqlite_to_io)?
        .collect::<rusqlite::Result<_>>()
        .map_err(classify_row_error)?;
    Ok(rows)
}

/// Same live-at-`requested` predicate as [`load_decisions`], restricted to `object_ids`.
/// Result order is unspecified. `?1` carries the sequence; `?2` carries the ids as a JSON array.
fn load_decisions_for_objects(
    tx: &Transaction<'_>,
    requested: i64,
    object_ids: &[String],
) -> Result<Vec<DecisionRow>, KernelError> {
    let ids = serde_json::to_string(object_ids).map_err(|_| KernelError::Io)?;
    let mut statement = tx
        .prepare_cached(&format!(
            "SELECT decision_id,object_id,proposition_id,scope_id,anchor_id,evidence_id,
                    decision_kind,decision_payload,created_commit_seq,
                    sensitivity_class,{}
             FROM decisions
             WHERE created_commit_seq<=?1
               AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)
               AND object_id IN (SELECT value FROM json_each(?2))",
            erased_sql("decisions")
        ))
        .map_err(crate::map_sqlite_to_io)?;
    let rows = statement
        .query_map(rusqlite::params![requested, ids], decision_row_from)
        .map_err(crate::map_sqlite_to_io)?
        .collect::<rusqlite::Result<_>>()
        .map_err(classify_row_error)?;
    Ok(rows)
}

impl crate::Envelope<'_> {
    /// The decision rows of `object_ids` live at the committed tip this envelope extends, read in
    /// the envelope's transaction, in unspecified order, one row per id with a live decision.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::CorruptCanonicalRow`] for a stored payload that fails to decode.
    pub fn decisions_for_objects(
        &self,
        object_ids: &[String],
    ) -> Result<Vec<DecisionRow>, KernelError> {
        load_decisions_for_objects(self.tx, self.commit_seq - 1, object_ids)
    }

    /// The decision rows of `object_ids` live in the envelope's transaction with this commit's
    /// writes and retirements applied, in unspecified order, one row per id with a live decision.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::CorruptCanonicalRow`] for a stored payload that fails to decode.
    pub fn decisions_for_objects_in_commit(
        &self,
        object_ids: &[String],
    ) -> Result<Vec<DecisionRow>, KernelError> {
        load_decisions_for_objects(self.tx, self.commit_seq, object_ids)
    }

    /// `linked_decision_evidence` reads the decision's cited evidence in the envelope's
    /// transaction at the committed tip the envelope extends.
    pub fn linked_decision_evidence(
        &self,
        decision_object_id: &str,
        max: std::num::NonZeroUsize,
    ) -> Result<Vec<LinkedEvidence>, KernelError> {
        linked_evidence(self.tx, decision_object_id, self.commit_seq - 1, max)
            .map_err(crate::map_sqlite)
    }
}

/// Returns each successor's latest predecessor invalidation commit at or before `requested`. `ids` is a JSON array of successor IDs.
fn load_latest_folds(
    tx: &Transaction<'_>,
    requested: i64,
    ids: &str,
) -> Result<std::collections::HashMap<String, i64>, KernelError> {
    let mut statement = tx
        .prepare_cached(
            "SELECT superseded_by, MAX(invalidated_commit_seq)
             FROM decisions
             WHERE superseded_by IN (SELECT value FROM json_each(?2))
               AND invalidated_commit_seq<=?1
             GROUP BY superseded_by",
        )
        .map_err(crate::map_sqlite)?;
    statement
        .query_map(rusqlite::params![requested, ids], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(crate::map_sqlite)?
        .collect::<rusqlite::Result<_>>()
        .map_err(crate::map_sqlite)
}

/// Shares `load_decisions_for_objects`'s visibility predicate so a size row exists exactly when the full decision row would.
fn load_decision_payload_sizes(
    tx: &Transaction<'_>,
    requested: i64,
    object_ids: &[String],
) -> Result<Vec<(String, u64)>, KernelError> {
    let ids = serde_json::to_string(object_ids).map_err(|_| KernelError::Io)?;
    let mut statement = tx
        .prepare_cached(
            "SELECT object_id, length(decision_payload)
             FROM decisions
             WHERE created_commit_seq<=?1
               AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)
               AND object_id IN (SELECT value FROM json_each(?2))",
        )
        .map_err(crate::map_sqlite)?;
    let sizes = statement
        .query_map(rusqlite::params![requested, ids], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?.max(0) as u64,
            ))
        })
        .map_err(crate::map_sqlite)?
        .collect::<rusqlite::Result<_>>()
        .map_err(crate::map_sqlite)?;
    Ok(sizes)
}

/// A stored decision payload as this store's reads decode one: its two texts, borrowed from the payload's bytes where they
/// hold no escape, and the two names. A name that is no string, `null` among them, or that stands twice is an error, as
/// a missing text is: read as absent, a broken `applies_to` would say that the store names no principal the decision applies to.
pub struct StoredDecision<'a> {
    pub summary: Cow<'a, str>,
    pub rationale: Cow<'a, str>,
    pub author: Option<String>,
    pub applies_to: Option<String>,
}

/// A name that is present, which is a string.
fn present<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

impl<'a> StoredDecision<'a> {
    /// Decodes `payload`, whose members are read by their names alone: a payload stored as a list of the two texts names
    /// nobody, and a list of any other length is none.
    pub fn decode(payload: &'a [u8]) -> serde_json::Result<Self> {
        #[derive(Deserialize)]
        struct Listed<'a>(#[serde(borrow)] Cow<'a, str>, #[serde(borrow)] Cow<'a, str>);
        #[derive(Deserialize)]
        struct Named<'a> {
            #[serde(borrow)]
            summary: Cow<'a, str>,
            #[serde(borrow)]
            rationale: Cow<'a, str>,
            #[serde(default, deserialize_with = "present")]
            author: Option<String>,
            #[serde(default, deserialize_with = "present")]
            applies_to: Option<String>,
        }
        if payload.trim_ascii_start().starts_with(b"{") {
            let named: Named<'a> = serde_json::from_slice(payload)?;
            return Ok(Self {
                summary: named.summary,
                rationale: named.rationale,
                author: named.author,
                applies_to: named.applies_to,
            });
        }
        let Listed(summary, rationale) = serde_json::from_slice(payload)?;
        Ok(Self {
            summary,
            rationale,
            author: None,
            applies_to: None,
        })
    }
}

/// Column order matches the shared decision-loader SELECT list.
fn decision_row_from(row: &rusqlite::Row<'_>) -> rusqlite::Result<DecisionRow> {
    let stored = row.get::<_, Vec<u8>>(7)?;
    let sensitivity = row.get::<_, String>(9)?;
    let decoded = StoredDecision::decode(&stored).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            stored.len(),
            rusqlite::types::Type::Blob,
            Box::new(error),
        )
    })?;
    Ok(DecisionRow {
        decision_id: row.get(0)?,
        object_id: row.get(1)?,
        proposition_id: row.get(2)?,
        scope_id: row.get(3)?,
        anchor_id: row.get(4)?,
        evidence_id: row.get(5)?,
        decision_kind: row.get(6)?,
        payload: DecisionPayload {
            summary: decoded.summary.into_owned(),
            rationale: decoded.rationale.into_owned(),
        },
        attribution: DecisionAttribution {
            author: decoded.author,
            applies_to: decoded.applies_to,
        },
        created_commit_seq: row.get(8)?,
        sensitivity: Sensitivity::from_stored(&sensitivity),
        erased: row.get(10)?,
    })
}

/// Loads observations live at `requested`, ordered by `observation_id`.
pub(super) fn load_observations(
    tx: &Transaction<'_>,
    requested: i64,
) -> Result<Vec<ObservationRow>, KernelError> {
    let mut statement = tx
        .prepare(&format!(
            "{OBSERVATION_SELECT}
             WHERE created_commit_seq<=?1
               AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)
             ORDER BY observation_id"
        ))
        .map_err(crate::map_sqlite_to_io)?;
    let rows = statement
        .query_map([requested], observation_from_row)
        .map_err(crate::map_sqlite_to_io)?
        .collect::<rusqlite::Result<_>>()
        .map_err(classify_row_error)?;
    Ok(rows)
}

/// The one live observation of `object_id` at `requested`; `object_id` is unique on the table, so the primary key drives the lookup.
pub(crate) fn load_observation_for_object(
    tx: &Transaction<'_>,
    requested: i64,
    object_id: &str,
) -> Result<Option<ObservationRow>, KernelError> {
    tx.query_row_cached(
        &format!(
            "{OBSERVATION_SELECT}
             WHERE object_id=?2 AND created_commit_seq<=?1
               AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)"
        ),
        rusqlite::params![requested, object_id],
        observation_from_row,
    )
    .optional()
    .map_err(classify_row_error)
}

const OBSERVATION_SELECT: &str =
    "SELECT observation_id,object_id,proposition_id,scope_id,anchor_id,evidence_id,
                    observation_kind,observation_payload,observed_at,created_commit_seq,
                    sensitivity_class
             FROM observations";

fn observation_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ObservationRow> {
    let payload = row.get::<_, Vec<u8>>(7)?;
    let sensitivity = row.get::<_, String>(10)?;
    Ok(ObservationRow {
        observation_id: row.get(0)?,
        object_id: row.get(1)?,
        proposition_id: row.get(2)?,
        scope_id: row.get(3)?,
        anchor_id: row.get(4)?,
        evidence_id: row.get(5)?,
        observation_kind: row.get(6)?,
        payload: serde_json::from_slice(&payload).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                payload.len(),
                rusqlite::types::Type::Blob,
                Box::new(error),
            )
        })?,
        observed_at: row.get(8)?,
        created_commit_seq: row.get(9)?,
        sensitivity: Sensitivity::from_stored(&sensitivity),
    })
}

// A `serde_json::Error` indicates non-transient stored-payload corruption; every
// other failure this query can raise is retriable.
fn classify_row_error(error: rusqlite::Error) -> KernelError {
    match &error {
        rusqlite::Error::FromSqlConversionFailure(_, _, source)
            if source.downcast_ref::<serde_json::Error>().is_some() =>
        {
            KernelError::CorruptCanonicalRow
        }
        _ => crate::map_sqlite(error),
    }
}

impl crate::SnapshotRead<'_> {
    /// Hands `visit` the decisions of scope `scope_id` live at `through` whose registry `source_kind`
    /// is `source_kind`, as `(source_id, object_id)` registry pairs in that order after the pair
    /// `after`, at most `max_rows`, one row per call, and returns the number of rows handed over.
    /// The statement steps to the next row only after `visit` returns, so `visit` can read through
    /// this transaction, and a `visit` that breaks is handed no later row.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::InvalidInput`] for a `through` below zero or above this transaction's
    /// commit sequence, and the store's read errors.
    pub fn scope_source_decisions_after(
        &self,
        scope_id: &str,
        source_kind: &str,
        through: i64,
        after: Option<(&str, &str)>,
        max_rows: std::num::NonZeroUsize,
        mut visit: impl FnMut(String, String) -> std::ops::ControlFlow<()>,
    ) -> Result<usize, KernelError> {
        if !(0..=self.requested).contains(&through) {
            return Err(KernelError::InvalidInput);
        }
        let (after_source, after_id) = after.unwrap_or(("", ""));
        let mut statement = self
            .tx
            .prepare_cached(&limited(SCOPE_SOURCE_DECISIONS_AFTER_SQL, max_rows))
            .map_err(crate::map_sqlite)?;
        let mut rows = statement
            .query(rusqlite::params![
                scope_id,
                source_kind,
                through,
                after_source,
                after_id
            ])
            .map_err(crate::map_sqlite)?;
        let mut visited = 0;
        while let Some(row) = rows.next().map_err(crate::map_sqlite)? {
            visited += 1;
            let source_id = row.get(0).map_err(crate::map_sqlite)?;
            let object_id = row.get(1).map_err(crate::map_sqlite)?;
            if visit(source_id, object_id).is_break() {
                break;
            }
        }
        Ok(visited)
    }

    /// [`KernelStore::observation_for_object_as_of`] in this transaction.
    ///
    /// # Errors
    ///
    /// The errors of [`KernelStore::observation_for_object_as_of`].
    pub fn observation_for_object(
        &self,
        object_id: &str,
    ) -> Result<Option<ObservationRow>, KernelError> {
        load_observation_for_object(self.tx, self.requested, object_id)
    }

    /// [`KernelStore::linked_decision_evidence_within_budget`] in this transaction.
    ///
    /// # Errors
    ///
    /// The store's read errors.
    pub fn linked_decision_evidence(
        &self,
        decision_object_id: &str,
        max: std::num::NonZeroUsize,
    ) -> Result<Vec<LinkedEvidence>, KernelError> {
        linked_evidence(self.tx, decision_object_id, self.requested, max).map_err(crate::map_sqlite)
    }
}

/// The page of [`KernelStore::scope_decisions_after_within_budget`]. `INDEXED BY` holds the read to
/// the commit-sequence index, and the cursor bound `created_commit_seq>=?4` is the range it seeks.
const SCOPE_DECISIONS_AFTER_SQL: &str = "SELECT d.created_commit_seq, d.object_id
     FROM decisions d INDEXED BY idx_decisions_known_as_of
     JOIN object_registry o ON o.object_id=d.object_id
     WHERE d.scope_id=?1 AND o.source_kind<>?2 AND d.created_commit_seq<=?3
       AND (d.invalidated_commit_seq IS NULL OR ?3<d.invalidated_commit_seq)
       AND d.created_commit_seq>=?4 AND (d.created_commit_seq>?4 OR d.object_id>?5)
     ORDER BY d.created_commit_seq, d.object_id";

/// The page of [`crate::SnapshotRead::scope_source_decisions_after`]. `idx_objects_source` indexes
/// `(source_kind,source_id,source_revision,object_kind)`, so `INDEXED BY` seeks the cursor's
/// `source_id` among the source kind's registry entries and tests `object_kind` on each index
/// entry before its registry and decision rows are read.
const SCOPE_SOURCE_DECISIONS_AFTER_SQL: &str = "SELECT o.source_id, o.object_id
     FROM object_registry o INDEXED BY idx_objects_source
     JOIN decisions d ON d.object_id=o.object_id
     WHERE o.source_kind=?2 AND o.object_kind='decision'
       AND o.source_id>=?4 AND (o.source_id>?4 OR o.object_id>?5)
       AND d.scope_id=?1 AND d.created_commit_seq<=?3
       AND (d.invalidated_commit_seq IS NULL OR ?3<d.invalidated_commit_seq)
     ORDER BY o.source_id, o.object_id";

/// `sql` bounded by `max_rows`, written into the statement text: SQLite reads a bound `LIMIT`
/// parameter while it prepares the statement and expires the prepared statement when the
/// parameter is bound again, so a bound `LIMIT` prepares the cached statement anew at each
/// execution.
/// SQLite parses integer literals above `i64::MAX` as real values, causing `LIMIT` to report a
/// datatype mismatch.
fn limited(sql: &str, max_rows: std::num::NonZeroUsize) -> String {
    let max_rows = i64::try_from(max_rows.get()).unwrap_or(i64::MAX);
    format!("{sql} LIMIT {max_rows}")
}

impl KernelStore {
    /// The decisions of scope `scope_id` live at `requested` whose registry `source_kind` is not `excluded_source_kind`, as `(created_commit_seq, object_id)` pairs in that order after the pair `after`, at most `max_rows`. A decision's creating commit never changes, so a caller that pages by the last pair it acted on revisits no decision and passes over none created at or before `requested`. The read seeks the commit-sequence index `idx_decisions_known_as_of` at `after`'s sequence and walks it forward, so a page reads the decision rows of every scope from `after`'s commit sequence through its last row's commit sequence, or through `requested` when it is short, whatever the scope's size. The wait for a pooled reader and the read itself stop at `budget`'s deadline or interrupt.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::Deadline`] when no reader frees or the page query does not finish before the budget runs out, [`KernelError::InvalidInput`] for a negative sequence, [`KernelError::FutureSnapshot`] when `requested` exceeds the tip, and the SQLite classification (`Busy`, `Conflict`, `Io`) for a read that fails.
    pub fn scope_decisions_after_within_budget(
        &self,
        scope_id: &str,
        excluded_source_kind: &str,
        requested: i64,
        after: Option<(i64, &str)>,
        max_rows: std::num::NonZeroUsize,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<Vec<(i64, String)>, KernelError> {
        let mut reader = self.reader_with_limit(&budget.acquire_limit())?;
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        snapshot_tip(&tx, requested)?;
        let (after_seq, after_id) = after.unwrap_or((-1, ""));
        let rows = tx
            .prepare_cached(&limited(SCOPE_DECISIONS_AFTER_SQL, max_rows))
            .and_then(|mut statement| {
                statement
                    .query_map(
                        rusqlite::params![
                            scope_id,
                            excluded_source_kind,
                            requested,
                            after_seq,
                            after_id
                        ],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )?
                    .collect()
            })
            .map_err(crate::map_sqlite)?;
        tx.commit()?;
        Ok(rows)
    }
}

#[cfg(test)]
mod scope_decisions_plan_tests {
    use std::num::NonZeroUsize;

    /// The page seeks the commit-sequence index at the cursor rather than reading every decision of
    /// the scope, so its cost follows the rows after the cursor and not the scope's size.
    #[test]
    fn the_scope_decision_page_seeks_the_commit_sequence_index() {
        let directory = tempfile::tempdir().unwrap();
        drop(crate::KernelStore::open(directory.path()).unwrap());
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let mut statement = connection
            .prepare(&format!(
                "EXPLAIN QUERY PLAN {}",
                super::limited(
                    super::SCOPE_DECISIONS_AFTER_SQL,
                    NonZeroUsize::new(32).unwrap()
                )
            ))
            .unwrap();
        let plan = statement
            .query_map(
                rusqlite::params!["project:a", "verifier", 10, 3, "decision"],
                |row| row.get::<_, String>(3),
            )
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
            .join(" | ");
        assert!(
            plan.contains("SEARCH d USING INDEX idx_decisions_known_as_of (created_commit_seq>"),
            "{plan}"
        );
        assert!(!plan.contains("idx_decisions_scope_fk"), "{plan}");
        // Rows sort only inside one commit sequence, never across the whole read.
        assert!(!plan.contains("TEMP B-TREE FOR ORDER BY"), "{plan}");
    }

    #[test]
    fn a_page_statement_with_its_bound_in_the_text_is_prepared_once() {
        let directory = tempfile::tempdir().unwrap();
        drop(crate::KernelStore::open(directory.path()).unwrap());
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let executions = |sql: &str, bound: bool| {
            let mut statement = connection.prepare(sql).unwrap();
            for after in ["a", "b"] {
                let params = rusqlite::params_from_iter(
                    ["project:a", "verifier", "10", after, "decision", "32"]
                        .into_iter()
                        .take(if bound { 6 } else { 5 }),
                );
                statement.query(params).unwrap().next().unwrap();
            }
            statement.get_status(rusqlite::StatementStatus::RePrepare)
        };
        let page = super::SCOPE_SOURCE_DECISIONS_AFTER_SQL;
        assert_eq!(
            executions(&super::limited(page, NonZeroUsize::new(32).unwrap()), false),
            0
        );
        // A bound `LIMIT` parameter expires the statement at each rebind.
        assert!(executions(&format!("{page} LIMIT ?6"), true) > 0);
    }

    #[test]
    fn the_source_decision_page_seeks_the_registry_source_index() {
        let directory = tempfile::tempdir().unwrap();
        drop(crate::KernelStore::open(directory.path()).unwrap());
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let mut statement = connection
            .prepare(&format!(
                "EXPLAIN QUERY PLAN {} LIMIT 32",
                super::SCOPE_SOURCE_DECISIONS_AFTER_SQL
            ))
            .unwrap();
        let plan = statement
            .query_map(
                rusqlite::params!["project:a", "verifier", 10, "source", "decision"],
                |row| row.get::<_, String>(3),
            )
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
            .join(" | ");
        assert!(
            plan.contains(
                "SEARCH o USING INDEX idx_objects_source (source_kind=? AND source_id>?)"
            ),
            "{plan}"
        );
        assert!(
            plan.contains("SEARCH d USING INDEX sqlite_autoindex_decisions_2 (object_id=?)"),
            "{plan}"
        );
        assert!(!plan.contains("idx_decisions_known_as_of"), "{plan}");
        // Rows sort by `object_id` only among those sharing one `source_id`.
        assert!(
            plan.ends_with("USE TEMP B-TREE FOR LAST TERM OF ORDER BY"),
            "{plan}"
        );
    }

    /// A tip query the budget's progress handler interrupts reports the budget, as the page query
    /// does, so a cancellation during the snapshot's first read is `Deadline`.
    #[test]
    fn an_interrupted_tip_query_is_a_deadline() {
        let directory = tempfile::tempdir().unwrap();
        drop(crate::KernelStore::open(directory.path()).unwrap());
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let tx = rusqlite::Transaction::new_unchecked(
            &connection,
            rusqlite::TransactionBehavior::Deferred,
        )
        .unwrap();
        connection.progress_handler(1, Some(|| true)).unwrap();
        assert_eq!(
            super::snapshot_tip(&tx, 0),
            Err(crate::KernelError::Deadline)
        );
        connection
            .progress_handler(1, None::<fn() -> bool>)
            .unwrap();
        tx.rollback().unwrap();
    }
}
