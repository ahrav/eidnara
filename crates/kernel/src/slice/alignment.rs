//! Derives decision-to-observation alignment at a requested commit snapshot.
//!
//! Derivation follows decision supersession chains, excludes ineligible evidence, and
//! emits rows ordered by `(decision_id, observation_id)`. Rebuilds publish the complete
//! projection in one fenced writer transaction.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::Ordering;

use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};

use super::read::snapshot_tip;
use crate::envelope::{AlignmentProjectionSpec, check_fence, replace_alignment_projection_tx};
use crate::{CachedSql, KernelError, KernelStore};

/// The one dependency kind the alignment projection reads.
///
/// `commit_affects_alignment` and `insert_observation` both gate on this kind,
/// so a second alignment-relevant kind added to the query below has to change
/// this constant with it.
pub const ALIGNMENT_DEPENDENCY_KIND: &str = "implements";

/// One active decision and classified observation pair emitted by derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlignmentRow {
    pub decision_id: String,
    pub observation_id: String,
    pub alignment_kind: String,
    pub alignment_payload: String,
}

/// Alignment rows derived from one historical view.
///
/// `known_as_of` preserves the requested sequence while `tip` is the resolved snapshot
/// tip. Rows are sorted lexicographically by decision ID and observation ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlignmentSnapshot {
    pub known_as_of: i64,
    pub tip: i64,
    pub rows: Vec<AlignmentRow>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlignmentRebuild {
    pub built_through_commit_seq: i64,
    pub rows: usize,
    pub published: bool,
}

#[derive(Debug)]
struct AlignmentInput {
    known_as_of: i64,
    tip: i64,
    decisions: HashMap<String, DecisionHistory>,
    observations: HashMap<String, String>,
    dependencies: Vec<Dependency>,
}

#[derive(Debug)]
struct DecisionHistory {
    decision_id: String,
    invalidated_commit_seq: Option<i64>,
    superseded_by: Option<String>,
    evidence_eligible: bool,
}

#[derive(Debug)]
struct Dependency {
    observation_id: String,
    decision_object_id: String,
}

#[derive(Serialize)]
struct AlignmentPayload<'a> {
    decision_id: &'a str,
    observation_id: &'a str,
    alignment_kind: &'a str,
}

/// Serde ignores unknown fields, so decoding only `classification` accepts wider payload shapes.
#[derive(Deserialize)]
struct ObservationClassification {
    classification: String,
}

impl KernelStore {
    /// Derives alignment from a consistent deferred transaction at `requested`.
    ///
    /// Returns [`KernelError::InvalidInput`] for a negative sequence,
    /// [`KernelError::FutureSnapshot`] when `requested` exceeds the transaction's current tip,
    /// [`KernelError::CorruptCanonicalRow`] for malformed stored observation
    /// JSON, [`KernelError::Conflict`] for a supersession cycle, and
    /// [`KernelError::Io`] for database failures.
    pub fn alignment_as_of(&self, requested: i64) -> Result<AlignmentSnapshot, KernelError> {
        let mut reader = self.lock_reader()?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(crate::map_sqlite_to_io)?;
        let input = load_alignment_input(&tx, requested)?;
        tx.commit().map_err(crate::map_sqlite_to_io)?;
        derive_alignment(input)
    }

    /// Replaces the persisted projection with rows derived at the current commit tip.
    ///
    /// The immediate writer transaction verifies the lease fence before publishing.
    /// An empty commit log returns `published: false` without replacing the projection.
    pub fn rebuild_alignment(&self) -> Result<AlignmentRebuild, KernelError> {
        let mut writer = self.lock_writer()?;
        rebuild_alignment_with_writer(&mut writer, self.lease_epoch())
    }

    /// Rebuilds the projection once where a decision was corrected or retired since the last build. The commit of such a
    /// change only owes the rebuild: it reads the dependencies of every project in the store, so its time would tell the
    /// commit's caller of records that the caller may not see. One that fails stays owed and fails no call.
    pub(crate) fn pay_owed_alignment(&self, writer: &mut Connection) {
        let is_owed = self.alignment_owed.swap(false, Ordering::AcqRel);
        if is_owed && rebuild_behind_decisions(writer, self.lease_epoch()).is_err() {
            self.alignment_owed.store(true, Ordering::Release);
        }
    }
}

/// Rebuilds where a decision was corrected or retired behind the projection's generation. An index holds both columns that
/// the look reads, so it reads no text.
fn rebuild_behind_decisions(writer: &mut Connection, lease_epoch: u64) -> Result<(), KernelError> {
    let is_behind = writer.query_row_cached(
        "SELECT EXISTS(
             SELECT 1 FROM decisions
             WHERE invalidated_commit_seq>COALESCE((SELECT built_through_commit_seq
                                                    FROM alignment_projection_state WHERE singleton=1),0)
         )",
        [],
        |row| row.get(0),
    );
    if is_behind.map_err(crate::map_sqlite_to_io)? {
        rebuild_alignment_with_writer(writer, lease_epoch)?;
    }
    Ok(())
}

/// Uses an immediate transaction and verifies `lease_epoch` before rebuilding.
pub(crate) fn rebuild_alignment_with_writer(
    writer: &mut Connection,
    lease_epoch: u64,
) -> Result<AlignmentRebuild, KernelError> {
    let tx = writer
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| KernelError::Io)?;
    rebuild_alignment_after_begin(tx, lease_epoch)
}

pub(crate) fn rebuild_alignment_after_begin(
    tx: Transaction<'_>,
    lease_epoch: u64,
) -> Result<AlignmentRebuild, KernelError> {
    check_fence(&tx, lease_epoch)?;
    let result = rebuild_alignment_tx(&tx)?;
    tx.commit().map_err(|_| KernelError::Io)?;
    Ok(result)
}

/// Derives and replaces alignment at `tx`'s current commit tip.
pub(crate) fn rebuild_alignment_tx(tx: &Transaction<'_>) -> Result<AlignmentRebuild, KernelError> {
    let tip = tx
        .query_row_cached(
            "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map_err(crate::map_sqlite_to_io)?;
    if tip == 0 {
        return Ok(AlignmentRebuild {
            built_through_commit_seq: 0,
            rows: 0,
            published: false,
        });
    }
    let rows = derive_alignment(load_alignment_input(tx, tip)?)?.rows;
    let specs = rows
        .into_iter()
        .map(|row| AlignmentProjectionSpec {
            decision_id: row.decision_id,
            observation_id: row.observation_id,
            alignment_kind: row.alignment_kind,
            alignment_payload: Some(row.alignment_payload),
            built_through_commit_seq: tip,
        })
        .collect::<Vec<_>>();
    let rows = replace_alignment_projection_tx(tx, tip, &specs)?;
    Ok(AlignmentRebuild {
        built_through_commit_seq: tip,
        rows,
        published: true,
    })
}

fn load_alignment_input(
    tx: &Transaction<'_>,
    requested: i64,
) -> Result<AlignmentInput, KernelError> {
    let tip = snapshot_tip(tx, requested)?;
    let dependencies = {
        let mut statement = tx
            .prepare_cached(
                "SELECT observation_id,dependency_object_id
                 FROM observation_dependencies
                 WHERE dependency_kind=?1",
            )
            .map_err(crate::map_sqlite_to_io)?;

        statement
            .query_map([ALIGNMENT_DEPENDENCY_KIND], |row| {
                Ok(Dependency {
                    observation_id: row.get(0)?,
                    decision_object_id: row.get(1)?,
                })
            })
            .map_err(crate::map_sqlite_to_io)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite_to_io)?
    };
    // Only the decisions a dependency can reach through supersession and the
    // observations a dependency names take part in the derivation, so those
    // are the only rows loaded; a store with no alignment dependency loads no
    // decision at all.
    let mut decisions: HashMap<String, DecisionHistory> = HashMap::new();
    let mut frontier: Vec<String> = dependencies
        .iter()
        .map(|dependency| dependency.decision_object_id.clone())
        .collect();
    frontier.sort_unstable();
    frontier.dedup();
    while !frontier.is_empty() {
        let ids = serde_json::to_string(&frontier).map_err(|_| KernelError::Io)?;
        let mut statement = tx
            .prepare_cached(
                "SELECT decision_id,object_id,
                        CASE WHEN invalidated_commit_seq<=?1 THEN invalidated_commit_seq END,
                        CASE WHEN invalidated_commit_seq<=?1 THEN superseded_by END,
                        evidence_id IS NULL OR EXISTS(
                            SELECT 1 FROM evidence_meta e
                            WHERE e.evidence_id=d.evidence_id
                              AND e.created_commit_seq<=?1
                              AND (e.invalidated_commit_seq IS NULL OR ?1<e.invalidated_commit_seq)
                        )
                 FROM decisions d
                 WHERE created_commit_seq<=?1
                   AND object_id IN (SELECT value FROM json_each(?2))",
            )
            .map_err(crate::map_sqlite_to_io)?;
        let loaded = statement
            .query_map(rusqlite::params![requested, ids], |row| {
                Ok((
                    row.get::<_, String>(1)?,
                    DecisionHistory {
                        decision_id: row.get(0)?,
                        invalidated_commit_seq: row.get(2)?,
                        superseded_by: row.get(3)?,
                        evidence_eligible: row.get(4)?,
                    },
                ))
            })
            .map_err(crate::map_sqlite_to_io)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite_to_io)?;
        let mut next = Vec::new();
        for (object_id, history) in loaded {
            if let Some(successor) = history.superseded_by.as_deref() {
                // Keep `frontier` sorted for `binary_search_by`.
                let in_frontier = frontier
                    .binary_search_by(|id| id.as_str().cmp(successor))
                    .is_ok();
                if !in_frontier && !decisions.contains_key(successor) {
                    next.push(successor.to_string());
                }
            }
            decisions.insert(object_id, history);
        }
        next.sort_unstable();
        next.dedup();
        next.retain(|id| !decisions.contains_key(id));
        frontier = next;
    }
    let observations = if dependencies.is_empty() {
        HashMap::new()
    } else {
        let mut ids: Vec<&str> = dependencies
            .iter()
            .map(|dependency| dependency.observation_id.as_str())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let ids = serde_json::to_string(&ids).map_err(|_| KernelError::Io)?;
        let mut statement = tx
            .prepare_cached(
                "SELECT observation_id,observation_payload
                 FROM observations o
                 WHERE created_commit_seq<=?1
                   AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)
                   AND (
                       evidence_id IS NULL OR EXISTS(
                           SELECT 1 FROM evidence_meta e
                           WHERE e.evidence_id=o.evidence_id
                             AND e.created_commit_seq<=?1
                             AND (e.invalidated_commit_seq IS NULL OR ?1<e.invalidated_commit_seq)
                       )
                   )
                   AND observation_id IN (SELECT value FROM json_each(?2))",
            )
            .map_err(crate::map_sqlite_to_io)?;
        let encoded = statement
            .query_map(rusqlite::params![requested, ids], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
            })
            .map_err(crate::map_sqlite_to_io)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(crate::map_sqlite_to_io)?;
        let mut observations = HashMap::with_capacity(encoded.len());
        for (observation_id, payload) in encoded {
            let decoded: ObservationClassification =
                serde_json::from_slice(&payload).map_err(|_| KernelError::CorruptCanonicalRow)?;
            observations.insert(observation_id, decoded.classification);
        }
        observations
    };
    Ok(AlignmentInput {
        known_as_of: requested,
        tip,
        decisions,
        observations,
        dependencies,
    })
}

fn derive_alignment(input: AlignmentInput) -> Result<AlignmentSnapshot, KernelError> {
    let mut rows = BTreeMap::new();
    for dependency in &input.dependencies {
        let Some(alignment_kind) = input.observations.get(&dependency.observation_id) else {
            continue;
        };
        let Some(decision) = resolve_decision(&input.decisions, &dependency.decision_object_id)?
        else {
            continue;
        };
        let payload = serde_json::to_string(&AlignmentPayload {
            decision_id: &decision.decision_id,
            observation_id: &dependency.observation_id,
            alignment_kind,
        })
        .map_err(|_| KernelError::InvalidInput)?;
        let row = AlignmentRow {
            decision_id: decision.decision_id.clone(),
            observation_id: dependency.observation_id.clone(),
            alignment_kind: alignment_kind.clone(),
            alignment_payload: payload,
        };
        // Every field is a function of this key, so a repeated key carries an
        // identical row and overwriting is lossless.
        rows.insert((row.decision_id.clone(), row.observation_id.clone()), row);
    }
    Ok(AlignmentSnapshot {
        known_as_of: input.known_as_of,
        tip: input.tip,
        rows: rows.into_values().collect(),
    })
}

/// Follows supersession links to an active, evidence-eligible decision.
///
/// Returns `Ok(None)` for missing, terminally invalidated, or evidence-ineligible
/// decisions. A cycle returns [`KernelError::Conflict`].
fn resolve_decision<'a>(
    decisions: &'a HashMap<String, DecisionHistory>,
    object_id: &str,
) -> Result<Option<&'a DecisionHistory>, KernelError> {
    let mut current = object_id;
    let mut visited = HashSet::new();
    loop {
        if !visited.insert(current) {
            return Err(KernelError::Conflict);
        }
        let Some(decision) = decisions.get(current) else {
            return Ok(None);
        };
        if decision.invalidated_commit_seq.is_none() {
            return Ok(decision.evidence_eligible.then_some(decision));
        }
        let Some(successor) = decision.superseded_by.as_deref() else {
            return Ok(None);
        };
        current = successor;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use crate::{
        CommitIntent, DecisionPayload, DecisionSpec, DomainSpec, Envelope, KernelError,
        KernelStore, ObservationDependencySpec, ObservationPayload, ObservationSpec, Sensitivity,
    };

    fn commit(
        store: &KernelStore,
        key: &str,
        write: impl FnOnce(&mut Envelope<'_>) -> Result<(), KernelError>,
    ) {
        let intent = CommitIntent {
            producer: "alignment-test".to_owned(),
            operation_key: key.to_owned(),
            request_digest: "a".repeat(64),
            actor: "test".to_owned(),
            cause: "proof".to_owned(),
        };
        let done = store.commit(intent, |envelope| write(envelope).map(|()| String::new()));
        done.unwrap_or_else(|error| panic!("{key}: {error:?}"));
    }

    /// Every decision has one text and one lineage, whoever wrote it.
    fn decision(id: &str, source_revision: i64) -> DecisionSpec {
        DecisionSpec {
            decision_id: format!("decision-{id}"),
            object_id: id.to_owned(),
            domain_id: "domain".to_owned(),
            proposition_id: None,
            scope_id: None,
            anchor_id: None,
            evidence_id: None,
            decision_kind: "fixture".to_owned(),
            payload: DecisionPayload {
                summary: "one text".to_owned(),
                rationale: String::new(),
            },
            source_kind: "fixture".to_owned(),
            source_id: "lineage".to_owned(),
            source_revision,
            sensitivity: Sensitivity::Normal,
        }
    }

    fn observation(id: &str, decision: &str, kind: &str) -> ObservationSpec {
        ObservationSpec {
            observation_id: format!("observation-{id}"),
            object_id: id.to_owned(),
            domain_id: "domain".to_owned(),
            proposition_id: None,
            scope_id: None,
            anchor_id: None,
            evidence_id: None,
            observation_kind: "fixture".to_owned(),
            payload: ObservationPayload {
                summary: "observed".to_owned(),
                classification: "implemented".to_owned(),
                detail: None,
            },
            observed_at: 1,
            dependencies: vec![ObservationDependencySpec {
                dependency_object_id: decision.to_owned(),
                dependency_kind: kind.to_owned(),
                dependency_payload: None,
            }],
            source_kind: "fixture".to_owned(),
            source_id: id.to_owned(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        }
    }

    /// A store of one domain and the decision `own`, beside `others` decisions of its text and as many observations of
    /// each of two kinds of dependency, one of which names `own`.
    fn store_beside(others: usize) -> (tempfile::TempDir, KernelStore) {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        commit(&store, "domain", |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: "domain".to_owned(),
                object_id: "domain-object".to_owned(),
                name: "fixture".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: "domain".to_owned(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.insert_decision(decision("own", 1)).map(|_| ())
        });
        commit(&store, "others", |envelope| {
            for at in 0..others {
                let named = format!("other-{at}");
                envelope.insert_decision(decision(&named, 1))?;
                let named = if at == 0 { "own" } else { &named };
                for kind in [super::ALIGNMENT_DEPENDENCY_KIND, "cites"] {
                    let id = format!("{kind}-{at}");
                    envelope.insert_observation(observation(&id, named, kind))?;
                }
            }
            Ok(())
        });
        (directory, store)
    }

    /// The steps that the engine takes for an insert, a correction and a retirement are the same beside 400 other
    /// decisions of the text and 800 observations, one of which names the corrected decision by an alignment dependency,
    /// as in a store that holds none of them. So what a caller reads from the time of such a commit says nothing of them.
    /// The control: the steps of a rebuild, which the maintenance takes, do differ.
    ///
    /// Rejects a commit that rebuilds the projection, or that looks for what would change in it through every dependency.
    #[test]
    fn a_decisions_commit_takes_the_same_steps_whatever_else_the_store_holds() {
        let taken = [0, 400].map(|others| {
            let (_directory, store) = store_beside(others);
            let steps = Arc::new(AtomicU64::new(0));
            let counter = Arc::clone(&steps);
            let count = move || {
                counter.fetch_add(1, Ordering::Relaxed);
                false
            };
            store
                .lock_writer()
                .unwrap()
                .progress_handler(1, Some(count))
                .unwrap();
            // The first commits prepare the statements that the next ones find in the cache.
            let of = |key: &str, write: &dyn Fn(&mut Envelope<'_>) -> Result<(), KernelError>| {
                steps.store(0, Ordering::Relaxed);
                commit(&store, key, write);
                steps.load(Ordering::Relaxed)
            };
            of("warm insert", &|it| {
                it.insert_decision(decision("warm", 1)).map(|_| ())
            });
            of("warm correct", &|it| {
                it.supersede_decision("warm", decision("warm-2", 2))
                    .map(|_| ())
            });
            of("warm retire", &|it| {
                it.retire_decision("warm-2").map(|_| ())
            });
            let written = [
                of("insert", &|it| {
                    it.insert_decision(decision("new", 1)).map(|_| ())
                }),
                of("correct", &|it| {
                    it.supersede_decision("own", decision("own-2", 2))
                        .map(|_| ())
                }),
                of("retire", &|it| it.retire_decision("own-2").map(|_| ())),
            ];
            steps.store(0, Ordering::Relaxed);
            store.pay_owed_alignment(&mut store.lock_writer().unwrap());
            (written, steps.load(Ordering::Relaxed))
        });
        assert_eq!(taken[0].0, taken[1].0);
        assert!(taken[1].1 > 10 * taken[0].1, "the control: {taken:?}");
    }
}
