//! Applies kernel mutations inside fenced SQLite transactions.
//!
//! A commit holds the store writer lock through validation, domain writes, change
//! events, outbox rows, receipt insertion, and projection rebuilds. Any returned
//! error rolls back the transaction in the process; a COMMIT refused in the `Io` class is settled at its log position on a best-effort basis, and what a reopen can still recover of it is stated at `settle_refusal`.
//! One error follows a commit that stands: `Io` where the store could not record the commit as acknowledged. A repeat under the same intent replays it.
//! Snapshot reads use deferred transactions so the reported tip and rows come from one database snapshot.
//! Timestamps the kernel records itself are Unix milliseconds; caller-supplied observation, event, and abandonment timestamps stay in the caller's own units, and commit sequences and source revisions are signed integers.

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::{Arc, LazyLock};
use std::time::Instant;

use super::admission::{AdmissionKey, DecisionContent, StoredAdmission};
use super::open::AcquireLimit;
use super::redaction::{RedactedField, clear_owner, clear_owner_kind, identity, record, redact};
use super::{KernelError, KernelStore, map_sqlite, map_sqlite_to_io};
use crate::CachedSql;
use crate::ProjectScope;
use crate::current_time_ms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    Normal,
    Sensitive,
    Secret,
}

impl Sensitivity {
    /// The whole vocabulary, in increasing strictness.
    pub const ALL: &'static [Self] = &[Self::Normal, Self::Sensitive, Self::Secret];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Sensitive => "sensitive",
            Self::Secret => "secret",
        }
    }

    /// An unrecognized stored class resolves to `Secret`, the strictest handling.
    pub fn from_stored(value: &str) -> Self {
        Self::from_stored_bytes(value.as_bytes())
    }

    pub(crate) fn from_stored_bytes(value: &[u8]) -> Self {
        match value {
            b"normal" => Self::Normal,
            b"sensitive" => Self::Sensitive,
            _ => Self::Secret,
        }
    }

    /// The stricter of two labels; a successor never relabels its
    /// predecessor's content below the label it was admitted under.
    #[must_use = "returns the stricter label; dropping it keeps the weaker one"]
    pub fn restrictive(self, other: Self) -> Self {
        match (self, other) {
            (Self::Secret, _) | (_, Self::Secret) => Self::Secret,
            (Self::Sensitive, _) | (_, Self::Sensitive) => Self::Sensitive,
            _ => Self::Normal,
        }
    }

    /// Why this class alone denies `destination`, before any provider-egress
    /// rule: a secret is denied everywhere, a remote model admits only
    /// `Normal`, and the configured model admits what a local reader is served. Every egress judgement derives its class rule from here so
    /// artifacts, served objects, and staged rows cannot drift apart.
    pub fn denies_destination(
        self,
        destination: crate::ArtifactDestination,
    ) -> Option<crate::EligibilityDeniedReason> {
        match (self, destination) {
            (Self::Secret, _) => Some(crate::EligibilityDeniedReason::Secret),
            (Self::Normal, _)
            | (
                Self::Sensitive,
                crate::ArtifactDestination::Local | crate::ArtifactDestination::ConfiguredModel,
            ) => None,
            (Self::Sensitive, crate::ArtifactDestination::Remote) => {
                Some(crate::EligibilityDeniedReason::SensitiveRemote)
            }
        }
    }
}

/// `producer` and `operation_key` form the dedup key, so `commit` rejects either one carrying a detected secret.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitIntent {
    pub producer: String,
    pub operation_key: String,
    pub request_digest: String,
    pub actor: String,
    pub cause: String,
}

impl CommitIntent {
    /// Producer names under this prefix belong to commits the store makes on its
    /// own behalf. A caller's intent may not use them, so a receipt found under
    /// such a producer can only have been written by the store.
    pub const RESERVED_PRODUCER_PREFIX: &'static str = "eidnara-kernel/";

    /// Refuses an intent a caller supplied that claims a reserved producer.
    pub(crate) fn refuse_reserved_producer(&self) -> Result<(), KernelError> {
        if self.producer.starts_with(Self::RESERVED_PRODUCER_PREFIX) {
            return Err(KernelError::InvalidInput);
        }
        Ok(())
    }

    /// The intent for a commit the store makes on this caller intent's behalf,
    /// under the reserved producer `purpose`. The key carries the caller's
    /// producer and key with their lengths, so two intents that split one text
    /// differently across the two fields derive distinct keys, then `suffix`.
    /// A caller cannot commit under the reserved producer, so a receipt found
    /// under the derived key was written by the store for this same intent.
    pub(crate) fn derived(&self, purpose: &str, suffix: &str) -> Self {
        Self {
            producer: format!("{}{purpose}", Self::RESERVED_PRODUCER_PREFIX),
            operation_key: format!(
                "{}:{}#{}:{}#{suffix}",
                self.producer.len(),
                self.producer,
                self.operation_key.len(),
                self.operation_key
            ),
            request_digest: self.request_digest.clone(),
            actor: self.actor.clone(),
            cause: self.cause.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReceipt {
    pub commit_seq: i64,
    pub result: String,
    pub replayed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainSpec {
    pub domain_id: String,
    pub object_id: String,
    pub name: String,
    pub source_kind: String,
    pub source_id: String,
    pub source_revision: i64,
    pub sensitivity: Sensitivity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ObjectRow {
    pub object_id: String,
    pub object_kind: String,
    pub domain_id: String,
    pub source_kind: String,
    pub source_id: String,
    pub source_revision: i64,
    pub created_commit_seq: i64,
    pub invalidated_commit_seq: Option<i64>,
    pub superseded_by: Option<String>,
    pub sensitivity: Sensitivity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownAsOf {
    pub known_as_of: i64,
    pub tip: i64,
    pub objects: Vec<ObjectRow>,
}

/// One object's registry row with its invalidation and succession columns
/// unmasked, the scope its typed row names, and the last commit that changed
/// it. A mutation token `(object_id, known_as_of)` is judged against this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectState {
    pub object: ObjectRow,
    pub scope_id: Option<String>,
    /// The digest of the artifact the row's `evidence_id` cites; `None` when
    /// the row cites no evidence or the evidence row is gone or invalidated.
    pub artifact_digest: Option<String>,
    pub latest_change_commit_seq: Option<i64>,
}

/// Filters observations by dependency edge, observation kind, and writer identity: the registry source kind, domain, and exact scope (`None` selects unscoped rows). Kinds are free-form literals any producer may reuse, so the writer identity is what keeps another producer's rows out of the result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependentObservationQuery<'a> {
    pub dependency_object_id: &'a str,
    pub dependency_kind: &'a str,
    pub observation_kind: &'a str,
    pub source_kind: &'a str,
    pub domain_id: &'a str,
    pub scope_id: Option<&'a str>,
}

/// The predecessors [`Envelope::supersession_predecessors`] returns when the
/// row allowance covers every linked row, or `RowsSpent` when it does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupersessionPredecessors {
    /// Every predecessor that matches what was asked.
    Read(Vec<SupersessionPredecessor>),
    /// The row allowance ran out before the read ended.
    RowsSpent,
}

/// One object superseded into another, as
/// [`Envelope::supersession_predecessors`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupersessionPredecessor {
    pub object_id: String,
    pub created_commit_seq: i64,
    /// The scope [`ObjectState::scope_id`] holds for the object. The
    /// predecessors of one read that share a scope share one copy of it.
    pub scope_id: Option<Arc<str>>,
}

/// The registry columns a walk of supersession links reads of one object, and
/// the scope [`ObjectState::scope_id`] holds for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupersessionRow {
    pub source_revision: i64,
    pub created_commit_seq: i64,
    pub invalidated_commit_seq: Option<i64>,
    pub superseded_by: Option<String>,
    pub scope_id: Option<String>,
}

/// One commit as the log holds it: its key and its actor as they were stored, and when the store recorded it, in
/// milliseconds since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoggedCommit {
    pub commit_seq: i64,
    pub operation_key: String,
    pub actor: String,
    pub recorded_at: i64,
}

/// Why a mutation token no longer names the object the caller read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenConflict {
    /// A change to the object committed after the token's `known_as_of`.
    Advanced,
    /// The object is missing or invalidated without a successor.
    Retracted,
    /// The object was replaced by a successor.
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenCheck {
    Unchanged,
    Conflict(TokenConflict),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryProvenance {
    pub repository_id: String,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagingCandidateSpec {
    pub extraction_run_id: String,
    pub candidate_id: String,
    pub extractor: String,
    pub source_kind: String,
    pub source_id: String,
    pub source_revision: i64,
    pub candidate_kind: String,
    pub payload: String,
    pub provenance: Option<RepositoryProvenance>,
    pub recorded_at: i64,
    pub lease_expires_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagingCandidateRow {
    pub candidate_id: String,
    pub payload: String,
    pub sensitivity: Sensitivity,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlignmentProjectionSpec {
    pub decision_id: String,
    pub observation_id: String,
    pub alignment_kind: String,
    pub alignment_payload: Option<String>,
    pub built_through_commit_seq: i64,
}

const DOMAIN_OBJECT_KIND: &str = "domain";
/// R4 caps an active staging lease at one hour past its last heartbeat.
pub(super) const MAX_STAGING_LEASE_MS: i64 = 3_600_000;
/// A caller-supplied heartbeat may lead the store clock only by this much, which
/// stays small against the lease cap so a future timestamp cannot extend the
/// reaper boundary.
pub(super) const MAX_STAGING_CLOCK_SKEW_MS: i64 = 60_000;

/// `INDEXED BY` requires each seek to use its table's partial index of live,
/// scoped citing rows. SQLite fails statement preparation when that index is
/// unusable.
const LIVE_CITING_SCOPE_SEEKS: [&str; 3] = [
    "SELECT scope_id FROM decisions INDEXED BY idx_decisions_live_evidence_scope
      WHERE evidence_id=?1 AND scope_id>=?2 AND scope_id IS NOT NULL
        AND invalidated_commit_seq IS NULL
      ORDER BY scope_id LIMIT 1",
    "SELECT scope_id FROM observations INDEXED BY idx_observations_live_evidence_scope
      WHERE evidence_id=?1 AND scope_id>=?2 AND scope_id IS NOT NULL
        AND invalidated_commit_seq IS NULL
      ORDER BY scope_id LIMIT 1",
    "SELECT scope_id FROM asserted_edges INDEXED BY idx_edges_live_evidence_scope
      WHERE evidence_id=?1 AND scope_id>=?2 AND scope_id IS NOT NULL
        AND invalidated_commit_seq IS NULL
      ORDER BY scope_id LIMIT 1",
];

pub const OPERATOR_REDACTION_PLACEHOLDER: &str = super::schema::operator_redaction_placeholder!();

/// The decisions one call of [`Envelope::remediate_project`] takes at most.
const MAX_REMEDIATED_DECISIONS: i64 = 256;

/// The bytes of the change events, about, that end one call of [`Envelope::remediate_project`]. A consumer reads whole
/// commits of at most 64 MiB, and a domain's id, which each event of a row repeats, can hold 512 KiB.
const MAX_REMEDIATED_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RemediationTarget {
    CanonicalDomainName {
        object_id: String,
    },
    /// The stored payload of a decision, live or retired, and the text of the review proposal whose acceptance wrote
    /// it. A payload that holds the marker already adds no change event.
    DecisionPayload {
        object_id: String,
    },
}

pub(super) struct PendingChange {
    pub(super) object: ObjectRow,
    pub(super) kind: &'static str,
    pub(super) replaced_object_id: Option<String>,
    pub(super) redactions: Vec<(String, RedactedField)>,
    /// Operator-supplied context for changes whose object row does not carry it.
    pub(super) audit: Option<serde_json::Value>,
}

impl PendingChange {
    /// Whether the change log keeps this payload too, which the outbox loses with its prune: that of each event with an
    /// `audit`, but for an admission whose cited and supporting approval are one, or both absent, unless it cited an
    /// observation and was neither admitted nor promoted. Its own row can lack such an approval and such an observation.
    fn stays_in_the_log(&self) -> bool {
        self.audit.as_ref().is_some_and(|audit| {
            // An admission alone has this member. Its object's kind tells nothing: an artifact can be given any kind.
            audit.get("cited_approval_object_id").is_none_or(|cited| {
                let event = audit["event_kind"].as_str().unwrap_or_default();
                *cited != audit["approval_object_id"]
                    || event.ends_with("_observed")
                        && !audit["trigger_object_id"].is_null()
                        && !matches!(self.kind, "admit" | "promote")
            })
        })
    }
}

#[derive(Serialize)]
struct ChangePayload<'a> {
    change_kind: &'a str,
    object: &'a ObjectRow,
    replaced_object_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audit: Option<&'a serde_json::Value>,
}

pub struct Envelope<'tx> {
    pub(super) tx: &'tx Transaction<'tx>,
    pub(super) commit_seq: i64,
    /// The commit's change events. A write of a column that a served list is made of pushes one, or it moves the
    /// classification generation: [`KernelStore::changed_since`] states the rule.
    pub(super) changes: Vec<PendingChange>,
    pub(super) admission_ordinal: usize,
    pub(super) admission_latest: HashMap<AdmissionKey, StoredAdmission>,
    pub(super) descriptor_objects: HashMap<String, String>,
    /// The evidence that this envelope's descriptors name.
    pub(super) described_evidence: BTreeSet<String>,
    /// Whether this envelope overwrote the address of an evidence row, which a served class rests on and no change event
    /// records. Its commit moves the classification generation.
    pub(super) forgot_address: bool,
    /// Causality subject to the `claimcauseobj:` row this envelope wrote for it.
    pub(super) causality_objects: HashMap<String, String>,
    /// Capture evidence id to the `localfileobj:` row this envelope wrote for it.
    pub(super) local_file_objects: HashMap<String, String>,
    /// Source id to the `memreview-decision-` row an accepted proposal wrote for it in this envelope.
    pub(super) accepted_decisions: HashMap<String, String>,
    /// The latest receipt result this envelope redacted, keyed by its original text.
    receipt_redaction: Option<(String, RedactedField)>,
    poisoned: Option<KernelError>,
    /// The store of a preview, whose answer from a stored receipt acknowledges that receipt's commit; a commit
    /// acknowledges by its own receipt.
    previewed: Option<&'tx KernelStore>,
}

impl Envelope<'_> {
    /// Every registry row this commit created under `prefix` must be the one
    /// `owned` records for its `source_id`; any other writer squatting on the
    /// namespace fails the commit.
    pub(super) fn check_reserved_ownership(
        &self,
        prefix: &str,
        owned: &HashMap<String, String>,
    ) -> Result<(), KernelError> {
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT object_id,source_id FROM object_registry
                 WHERE created_commit_seq=?1 AND object_id>=?2 AND object_id<?3",
            )
            .map_err(map_sqlite)?;
        let rows = statement
            .query_map(
                params![self.commit_seq, prefix, prefix_upper_bound(prefix)],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .map_err(map_sqlite)?;
        for row in rows {
            let (object_id, owner_id) = row.map_err(map_sqlite)?;
            if owned.get(&owner_id) != Some(&object_id) {
                return Err(KernelError::InvalidInput);
            }
        }
        Ok(())
    }
}

/// No `&mut Envelope` is reachable, so nothing lands in the log. The one mutation, [`Preview::preview_admission`], seeds the same-transaction prior cache the way `record_admission` does inside a commit, so a later operation in the same preview is judged against an earlier one's decision as the commit judges it. The authority cascade over a decision's dependents is not simulated; an operation whose authority chain an earlier operation in the preview touched is refused with [`KernelError::PreviewAuthorityChanged`] instead of being judged against stale authority.
pub struct Preview<'tx> {
    pub(super) envelope: Envelope<'tx>,
    /// The history the preview's snapshot belongs to, read while the preview
    /// held its reader.
    pub(super) incarnation: crate::CommitReadIncarnation,
}

impl Preview<'_> {
    /// The history this preview reads. The preview's reader keeps a restore
    /// out until the preview ends, so what a caller learns from the preview
    /// belongs to this history.
    pub fn incarnation(&self) -> crate::CommitReadIncarnation {
        self.incarnation
    }

    /// Records the preview's tip as acknowledged, for an answer that rests on rows as proof that an earlier commit of
    /// the caller stands, as a deletion that finds nothing left does. An answer from a stored receipt does so itself.
    pub fn record_acknowledged_tip(&self) -> Result<(), KernelError> {
        let store = self.envelope.previewed;
        store.map_or(Ok(()), |store| {
            store.record_acknowledged(self.envelope.commit_seq - 1)
        })
    }
}

impl<'tx> std::ops::Deref for Preview<'tx> {
    type Target = Envelope<'tx>;

    fn deref(&self) -> &Envelope<'tx> {
        &self.envelope
    }
}

impl Envelope<'_> {
    /// A recorded failure is returned by every later mutation and by `commit`, so a caller that discards a mutation's `Err` cannot commit a transaction whose change set no longer describes its writes. Every public mutator on the envelope goes through this gate.
    pub(super) fn guarded<T>(
        &mut self,
        mutation: impl FnOnce(&mut Self) -> Result<T, KernelError>,
    ) -> Result<T, KernelError> {
        self.guarded_typed(|error| *error, mutation)
    }

    pub(super) fn guarded_typed<T, E: From<KernelError>>(
        &mut self,
        poison: impl FnOnce(&E) -> KernelError,
        mutation: impl FnOnce(&mut Self) -> Result<T, E>,
    ) -> Result<T, E> {
        if let Some(error) = self.poisoned {
            return Err(error.into());
        }
        let outcome = mutation(self);
        if let Err(error) = &outcome {
            self.poisoned = Some(poison(error));
        }
        outcome
    }

    pub fn insert_domain(&mut self, spec: DomainSpec) -> Result<(), KernelError> {
        self.guarded(|envelope| envelope.insert_domain_inner(spec))
    }

    /// Returns whether a live domain row exists within the transaction.
    pub fn domain_exists(&self, domain_id: &str) -> Result<bool, KernelError> {
        self.tx
            .query_row(
                "SELECT 1 FROM domains WHERE domain_id=?1 AND invalidated_commit_seq IS NULL",
                [domain_id],
                |_| Ok(()),
            )
            .optional()
            .map_err(map_sqlite_to_io)
            .map(|row| row.is_some())
    }

    fn insert_domain_inner(&mut self, spec: DomainSpec) -> Result<(), KernelError> {
        let spec = RedactedDomain::new(spec)?;
        insert_domain(self.tx, self.commit_seq, &spec)?;
        self.changes.push(PendingChange {
            object: spec.object_row(self.commit_seq),
            kind: "insert",
            replaced_object_id: None,
            redactions: spec.text_fields(),
            audit: None,
        });
        Ok(())
    }

    /// `replaced_object_id` selects the row to supersede, so redacting it could resolve a different object.
    pub fn correct_domain(
        &mut self,
        replaced_object_id: &str,
        replacement: DomainSpec,
    ) -> Result<(), KernelError> {
        self.guarded(|envelope| envelope.correct_domain_inner(replaced_object_id, replacement))
    }

    fn correct_domain_inner(
        &mut self,
        replaced_object_id: &str,
        replacement: DomainSpec,
    ) -> Result<(), KernelError> {
        let replaced = identity(replaced_object_id)?;
        let mut replacement = RedactedDomain::new(replacement)?;
        let predecessor = self.invalidate_domain(&replaced)?;
        // Succession carries the predecessor's classification forward: a
        // correction cannot relabel a domain below the class it was admitted
        // under.
        replacement.sensitivity = replacement.sensitivity.restrictive(predecessor.sensitivity);
        insert_domain(self.tx, self.commit_seq, &replacement)?;
        self.set_domain_successor(&replaced, &replacement.object_id)?;
        self.changes.push(PendingChange {
            object: replacement.object_row(self.commit_seq),
            kind: "correct",
            replaced_object_id: Some(replaced),
            redactions: replacement.text_fields(),
            audit: None,
        });
        Ok(())
    }

    /// `object_id` selects the row to retire, so redacting it could resolve a different object.
    pub fn retire_domain(&mut self, object_id: &str) -> Result<(), KernelError> {
        self.guarded(|envelope| envelope.retire_domain_inner(object_id))
    }

    fn retire_domain_inner(&mut self, object_id: &str) -> Result<(), KernelError> {
        let object_id = identity(object_id)?;
        let mut object = self.invalidate_domain(&object_id)?;
        object.invalidated_commit_seq = Some(self.commit_seq);
        self.changes.push(PendingChange {
            object,
            kind: "retire",
            replaced_object_id: None,
            redactions: Vec::new(),
            audit: None,
        });
        Ok(())
    }

    /// # Errors
    ///
    /// - Returns [`KernelError::InvalidInput`] when `operator_id` is empty, `remediated_at` is negative, or the object is not of the kind the target names.
    /// - Returns [`KernelError::NotFound`] when no object carries the id, or its own row is missing.
    /// - Returns [`KernelError::Io`] when a decision's creating commit holds a settlement that does not decode or names another decision.
    pub fn remediate_text(
        &mut self,
        target: RemediationTarget,
        operator_id: &str,
        remediated_at: i64,
    ) -> Result<(), KernelError> {
        self.guarded(|envelope| envelope.remediate_text_inner(target, operator_id, remediated_at))
    }

    fn remediate_text_inner(
        &mut self,
        target: RemediationTarget,
        operator_id: &str,
        remediated_at: i64,
    ) -> Result<(), KernelError> {
        if operator_id.trim().is_empty() || remediated_at < 0 {
            return Err(KernelError::InvalidInput);
        }
        let operator_id = redact(operator_id)?;
        let (object, target, object_id) = match target {
            RemediationTarget::CanonicalDomainName { object_id } => {
                let object_id = identity(&object_id)?;
                // A retired or corrected domain keeps its plaintext name, so remediation must reach invalidated rows.
                let object = load_object_any_generation(self.tx, &object_id)?
                    .ok_or(KernelError::NotFound)?;
                if object.object_kind != DOMAIN_OBJECT_KIND {
                    return Err(KernelError::InvalidInput);
                }
                // `name<>?1` skips already-redacted domains; repeat remediation appends only an audit record.
                let rewritten = self
                    .tx
                    .execute_cached(
                        "UPDATE domains SET name=?1 WHERE object_id=?2 AND name<>?1",
                        params![OPERATOR_REDACTION_PLACEHOLDER, object_id],
                    )
                    .map_err(map_sqlite)?;
                if rewritten == 0 && !domain_name_is_redacted(self.tx, &object_id)? {
                    return Err(KernelError::NotFound);
                }
                (object, "canonical_domain_name", object_id)
            }
            RemediationTarget::DecisionPayload { object_id } => {
                let object_id = identity(&object_id)?;
                let object = load_object_any_generation(self.tx, &object_id)?
                    .ok_or(KernelError::NotFound)?;
                if object.object_kind != "decision" {
                    return Err(KernelError::InvalidInput);
                }
                let marker = operator_marker()?;
                let stored: Vec<u8> = self
                    .tx
                    .query_row_cached(
                        "SELECT decision_payload FROM decisions WHERE object_id=?1",
                        [&object_id],
                        |row| row.get(0),
                    )
                    .optional()
                    .map_err(map_sqlite)?
                    .ok_or(KernelError::NotFound)?;
                super::review_acceptance::overwrite_accepted_text(self.tx, &object_id)?;
                if stored == marker {
                    return Ok(());
                }
                self.tx
                    .execute_cached(
                        "UPDATE decisions SET decision_payload=?1 WHERE object_id=?2",
                        params![marker, object_id],
                    )
                    .map_err(map_sqlite)?;
                (object, "decision_payload", object_id)
            }
        };
        let audit = serde_json::json!({
            "target": target,
            "target_object_id": object_id,
            "operator_id": operator_id.text.clone(),
            "remediated_at": remediated_at,
            "replacement": OPERATOR_REDACTION_PLACEHOLDER,
        });
        self.changes.push(PendingChange {
            object,
            kind: super::OPERATOR_REMEDIATION_KIND,
            replaced_object_id: None,
            redactions: vec![("operator_id".to_string(), operator_id)],
            audit: Some(audit),
        });
        Ok(())
    }

    /// [`Self::remediate_text`] of a project: overwrites the stored payload of up to 256 decisions, fewer where their
    /// change events pass 16 MiB, that stand under a
    /// scope with the exact `project` term and still hold text or are live, then retires those that are live, and
    /// returns how many it took. An `entity` term of `project` is not read: the rows of every principal are taken. Of one
    /// scope's rows it takes the oldest first. A caller repeats it, a commit each, until it takes none.
    /// Each text goes ahead of its row's retirement, one row a statement, so that no statement's journal of old pages
    /// leaves memory.
    ///
    /// # Errors
    ///
    /// As [`Self::remediate_text`] and [`Self::retire_decision`] of each decision.
    pub fn remediate_project(
        &mut self,
        project: &ProjectScope,
        operator_id: &str,
        remediated_at: i64,
    ) -> Result<usize, KernelError> {
        self.guarded(|envelope| {
            envelope.remediate_project_inner(project, operator_id, remediated_at)
        })
    }

    fn remediate_project_inner(
        &mut self,
        project: &ProjectScope,
        operator_id: &str,
        remediated_at: i64,
    ) -> Result<usize, KernelError> {
        if operator_id.trim().is_empty() || remediated_at < 0 {
            return Err(KernelError::InvalidInput);
        }
        let mut rows = self.project_decisions(project, false)?;
        let mut bytes = 0;
        let fitting = rows.iter().take_while(|row| {
            let fits = bytes < MAX_REMEDIATED_BYTES;
            // One event for the text and one for the retirement.
            bytes += 2 * serde_json::to_vec(row).map_or(0, |row| row.len());
            fits
        });
        rows.truncate(fitting.count());
        for row in &rows {
            let target = RemediationTarget::DecisionPayload {
                object_id: row.object_id.clone(),
            };
            self.remediate_text(target, operator_id, remediated_at)?;
        }
        for row in rows
            .iter()
            .filter(|row| row.invalidated_commit_seq.is_none())
        {
            self.retire_decision(&row.object_id)?;
        }
        Ok(rows.len())
    }

    /// The decisions of `project` that [`Self::remediate_project`] passes over: retired, with no text of their own,
    /// those of every principal among them.
    pub fn remediated_decisions(
        &self,
        project: &ProjectScope,
    ) -> Result<Vec<ObjectRow>, KernelError> {
        self.project_decisions(project, true)
    }

    /// How many live decisions of the domain `domain_id` stand under a scope with the exact `project` term, and how many
    /// of them under one that holds an `entity` term too: the rows of every principal are counted, whatever `project`
    /// resolves. A decision that a read hides counts, and one that a correction, a retirement or an erase ended does not.
    /// The join starts at the project's rows: a store without statistics starts a plain one at the domain's, which every
    /// project of the store fills.
    ///
    /// # Errors
    ///
    /// [`KernelError::CorruptCanonicalRow`] where one of those scopes does not decode, such as one that names a second
    /// project, and where one table holds a row of the domain as live and the other as ended, as
    /// [`Self::remediate_project`] refuses it.
    pub fn count_project_decisions(
        &self,
        project: &ProjectScope,
        domain_id: &str,
    ) -> Result<ProjectDecisionCount, KernelError> {
        self.check_project_scopes(project)?;
        static SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT COUNT(*) FILTER (WHERE o.invalidated_commit_seq IS NULL),
                        COUNT(*) FILTER (WHERE o.invalidated_commit_seq IS NULL AND EXISTS(
                     SELECT 1 FROM scope_term t WHERE t.scope_id=d.scope_id AND t.dimension='entity')),
                        COUNT(*) FILTER (WHERE d.invalidated_commit_seq IS NOT o.invalidated_commit_seq)
                 FROM decisions d CROSS JOIN object_registry o ON o.object_id=d.object_id
                 WHERE d.scope_id IN ({PROJECT_SCOPES_SQL}) AND o.domain_id=?2"
            )
        });
        let (count, torn) = self
            .tx
            .query_row_cached(SQL.as_str(), [project.digest(), domain_id], |row| {
                let count = ProjectDecisionCount {
                    live: row.get(0)?,
                    kept_for_one_principal: row.get(1)?,
                };
                Ok((count, row.get::<_, i64>(2)?))
            })
            .map_err(map_sqlite)?;
        if torn > 0 {
            return Err(KernelError::CorruptCanonicalRow);
        }
        Ok(count)
    }

    /// The digest of each project of which [`Self::count_project_decisions`] counts a decision of the domain `domain_id`,
    /// or refuses one that one table holds as live alone. That count checks the scopes, and this read does not. A term of
    /// another form than a digest, which no route writes, names no project.
    pub fn projects_with_decisions(&self, domain_id: &str) -> Result<Vec<String>, KernelError> {
        self.tx
            .prepare_cached(
                "SELECT DISTINCT t.exact_value FROM scope_term t
                 WHERE t.dimension='project' AND t.operator='exact'
                   AND length(t.exact_value)=64 AND t.exact_value NOT GLOB '*[^0-9a-f]*'
                   AND EXISTS(
                     SELECT 1 FROM decisions d CROSS JOIN object_registry o ON o.object_id=d.object_id
                     WHERE d.scope_id=t.scope_id AND o.domain_id=?1
                       AND (o.invalidated_commit_seq IS NULL OR d.invalidated_commit_seq IS NULL))",
            )
            .and_then(|mut statement| statement.query_map([domain_id], |row| row.get(0))?.collect())
            .map_err(map_sqlite)
    }

    /// Every decision of the domain `domain_id` under a scope with the exact `project` term, live or not, in ascending
    /// order of the commit that created it and then of its object id: the rows of every principal are read, as
    /// [`Self::count_project_decisions`] counts them, whose walk and check of the scopes this is. No text is read; see
    /// [`Self::decision_content`].
    ///
    /// # Errors
    ///
    /// [`KernelError::CorruptCanonicalRow`] as there, and for a row that one table holds as live and the other as retired.
    pub fn project_revisions(
        &self,
        project: &ProjectScope,
        domain_id: &str,
    ) -> Result<Vec<ProjectRevision>, KernelError> {
        self.check_project_scopes(project)?;
        static SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT {OBJECT_ROW_COLUMNS},d.invalidated_commit_seq IS o.invalidated_commit_seq,
                        d.decision_id,d.scope_id,d.invalidated_commit_seq IS NOT NULL AND d.decision_payload=?3
                 FROM decisions d CROSS JOIN object_registry o ON o.object_id=d.object_id
                 WHERE d.scope_id IN ({PROJECT_SCOPES_SQL}) AND o.domain_id=?2
                 ORDER BY o.created_commit_seq,o.object_id"
            )
        });
        let marker = operator_marker()?;
        let mut statement = self.tx.prepare_cached(SQL.as_str()).map_err(map_sqlite)?;
        let rows = statement.query_map(params![project.digest(), domain_id, marker], |row| {
            let revision = ProjectRevision {
                object: object_row_from(row)?,
                decision_id: row.get(11)?,
                scope_id: row.get(12)?,
                erased: row.get(13)?,
            };
            Ok(row.get::<_, bool>(10)?.then_some(revision))
        });
        rows.map_err(map_sqlite)?
            .map(|row| {
                row.map_err(map_sqlite)?
                    .ok_or(KernelError::CorruptCanonicalRow)
            })
            .collect()
    }

    /// The kind and the stored payload of the decision `object_id`, live or not; [`KernelError::Io`] for an id of none.
    pub fn decision_content(&self, object_id: &str) -> Result<DecisionContent, KernelError> {
        let content = self.tx.query_row_cached(
            "SELECT decision_kind,decision_payload FROM decisions WHERE object_id=?1",
            [object_id],
            |row| {
                Ok(DecisionContent {
                    decision_kind: row.get(0)?,
                    stored_payload: row.get(1)?,
                })
            },
        );
        content.map_err(map_sqlite)
    }

    /// One matching term is no proof: a damaged scope can name a second project, whose rows are not this one's.
    fn check_project_scopes(&self, project: &ProjectScope) -> Result<(), KernelError> {
        let scopes: Vec<String> = self
            .tx
            .prepare_cached(PROJECT_SCOPES_SQL)
            .and_then(|mut statement| {
                let scopes = statement.query_map([project.digest()], |row| row.get(0))?;
                scopes.collect()
            })
            .map_err(map_sqlite)?;
        for scope_id in &scopes {
            crate::scope::check_scope_at(self.tx, scope_id, i64::MAX, None)?;
        }
        Ok(())
    }

    fn project_decisions(
        &self,
        project: &ProjectScope,
        remediated: bool,
    ) -> Result<Vec<ObjectRow>, KernelError> {
        // A limit in the text, since SQLite prepares a cached statement again for one that is bound.
        let limit = if remediated {
            i64::MAX
        } else {
            MAX_REMEDIATED_DECISIONS
        };
        let sql = format!(
            "SELECT {OBJECT_ROW_COLUMNS},d.invalidated_commit_seq IS o.invalidated_commit_seq
             FROM decisions d JOIN object_registry o ON o.object_id=d.object_id
             WHERE d.scope_id IN ({PROJECT_SCOPES_SQL})
               AND (d.invalidated_commit_seq IS NOT NULL AND d.decision_payload=?2)=?3
             ORDER BY d.scope_id,d.rowid LIMIT {limit}"
        );
        let marker = operator_marker()?;
        self.check_project_scopes(project)?;
        let mut statement = self.tx.prepare_cached(&sql).map_err(map_sqlite)?;
        let mut rows = statement
            .query(params![project.digest(), marker, remediated])
            .map_err(map_sqlite)?;
        let mut decisions = Vec::new();
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            // A row that one table holds as live and the other as retired would be selected by each batch.
            if !row.get::<_, bool>(10).map_err(map_sqlite)? {
                return Err(KernelError::CorruptCanonicalRow);
            }
            decisions.push(object_row_from(row).map_err(map_sqlite)?);
        }
        Ok(decisions)
    }

    /// The newest commit of `producer` whose operation key begins with `prefix`.
    ///
    /// # Errors
    ///
    /// `InvalidInput` for a prefix that does not end in an ASCII character.
    pub fn newest_commit_under(
        &self,
        producer: &str,
        prefix: &str,
    ) -> Result<Option<i64>, KernelError> {
        if !prefix.ends_with(|last: char| last.is_ascii()) {
            return Err(KernelError::InvalidInput);
        }
        self.tx
            .query_row_cached(
                "SELECT MAX(commit_seq) FROM commit_log
                 WHERE producer=?1 AND operation_key>=?2 AND operation_key<?3",
                params![producer, prefix, prefix_upper_bound(prefix)],
                |row| row.get(0),
            )
            .map_err(map_sqlite)
    }

    /// The commits of `producer` whose operation key begins with `prefix`, oldest first. Inside a commit's operation the
    /// log holds that commit too.
    pub fn commits_of(
        &self,
        producer: &str,
        prefix: &str,
    ) -> Result<Vec<LoggedCommit>, KernelError> {
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT commit_seq,operation_key,actor,recorded_at FROM commit_log
                 WHERE producer=?1 AND substr(operation_key,1,length(?2))=?2 ORDER BY commit_seq",
            )
            .map_err(map_sqlite)?;
        let commits = statement.query_map([producer, prefix], |row| {
            Ok(LoggedCommit {
                commit_seq: row.get(0)?,
                operation_key: row.get(1)?,
                actor: row.get(2)?,
                recorded_at: row.get(3)?,
            })
        });
        commits.and_then(Iterator::collect).map_err(map_sqlite)
    }

    /// Reads inside the envelope's transaction, so a check here and the write
    /// that follows it observe one state.
    pub fn object_state(&self, object_id: &str) -> Result<Option<ObjectState>, KernelError> {
        load_object_state(self.tx, object_id)
    }

    /// The commit that the decision `object_id`, live or retired, is anchored to as reachable; `None` for a decision
    /// with no such anchor.
    pub fn anchored_commit(&self, object_id: &str) -> Result<Option<String>, KernelError> {
        let oid = self.tx.query_row_cached(
            "SELECT a.reachable_from_oid FROM decisions d JOIN anchors a ON a.anchor_id=d.anchor_id
             WHERE d.object_id=?1",
            [object_id],
            |row| row.get(0),
        );
        Ok(oid.optional().map_err(map_sqlite)?.flatten())
    }

    /// Whether `object_id` names a decision or an observation of the scope `scope_id`, asked of the two tables'
    /// indexes and of no row. Where the engine numbered the rows, an id another scope holds and an id nobody
    /// wrote run the same four seeks, but for finding the held id's own index entry.
    pub fn scope_holds_object(&self, scope_id: &str, object_id: &str) -> Result<bool, KernelError> {
        sought_under(self.tx, &UNDER_SCOPE_SQL, &scope_id, object_id)
    }

    /// The supersession columns and the scope of `object_id`, as
    /// [`Self::object_state`] reads them, without that read's evidence and
    /// change-event lookups; `None` for an id the registry never held.
    pub fn supersession_row(
        &self,
        object_id: &str,
    ) -> Result<Option<SupersessionRow>, KernelError> {
        #[cfg(feature = "test-support")]
        SUPERSESSION_ROW_READS.set(SUPERSESSION_ROW_READS.get() + 1);
        static SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT o.source_revision,o.created_commit_seq,o.invalidated_commit_seq,
                        o.superseded_by,{OBJECT_SCOPE_SQL}
                   FROM object_registry o WHERE o.object_id=?1"
            )
        });
        self.tx
            .prepare_cached(SQL.as_str())
            .and_then(|mut statement| {
                statement
                    .query_row([object_id], |row| {
                        Ok(SupersessionRow {
                            source_revision: row.get(0)?,
                            created_commit_seq: row.get(1)?,
                            invalidated_commit_seq: row.get(2)?,
                            superseded_by: row.get(3)?,
                            scope_id: row.get(4)?,
                        })
                    })
                    .optional()
            })
            .map_err(map_sqlite)
    }

    /// The objects whose supersession link names `object_id` and whose
    /// invalidating commit is `invalidated_commit_seq`, or every linked object
    /// where that is `None`, each with its creating commit and its scope. The
    /// read spends one unit of `rows` per linked row it examines for a commit
    /// match, rows invalidated at another commit
    /// among them, and returns [`SupersessionPredecessors::RowsSpent`] at the
    /// first linked row it meets with `rows` at zero. It looks up the scope of
    /// the matching rows alone.
    pub fn supersession_predecessors(
        &self,
        object_id: &str,
        invalidated_commit_seq: Option<i64>,
        rows: &mut usize,
    ) -> Result<SupersessionPredecessors, KernelError> {
        static SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT o.object_id,o.invalidated_commit_seq,o.created_commit_seq,
                        CASE WHEN ?2 IS NULL OR o.invalidated_commit_seq=?2
                             THEN {OBJECT_SCOPE_SQL} END
                   FROM object_registry o INDEXED BY idx_objects_superseded_fk
                  WHERE o.superseded_by=?1"
            )
        });
        let mut statement = self.tx.prepare_cached(SQL.as_str()).map_err(map_sqlite)?;
        let mut linked = statement
            .query(params![object_id, invalidated_commit_seq])
            .map_err(map_sqlite)?;
        let mut predecessors = Vec::new();
        let mut scopes: HashSet<Arc<str>> = HashSet::new();
        while let Some(row) = linked.next().map_err(map_sqlite)? {
            let Some(left) = rows.checked_sub(1) else {
                return Ok(SupersessionPredecessors::RowsSpent);
            };
            *rows = left;
            let invalidated: Option<i64> = row.get(1).map_err(map_sqlite)?;
            if invalidated_commit_seq.is_none() || invalidated == invalidated_commit_seq {
                let scope_id = match row.get_ref(3).map_err(map_sqlite)?.as_str_or_null() {
                    Ok(None) => None,
                    Ok(Some(scope_id)) => Some(match scopes.get(scope_id) {
                        Some(held) => Arc::clone(held),
                        None => {
                            let held: Arc<str> = scope_id.into();
                            scopes.insert(Arc::clone(&held));
                            held
                        }
                    }),
                    Err(error) => return Err(map_sqlite(error.into())),
                };
                predecessors.push(SupersessionPredecessor {
                    object_id: row.get(0).map_err(map_sqlite)?,
                    created_commit_seq: row.get(2).map_err(map_sqlite)?,
                    scope_id,
                });
            }
        }
        Ok(SupersessionPredecessors::Read(predecessors))
    }

    /// Whether the evidence row `evidence_id` is live and cited by a live row
    /// whose scope `accepts` takes. The citers are the live decisions,
    /// observations, and asserted edges whose `evidence_id` is this row, and the
    /// live decisions whose events cite it; an unscoped citer offers no scope.
    /// `accepts` sees each distinct scope id at most once.
    ///
    /// The seeks in `LIVE_CITING_SCOPE_SEEKS` visit each distinct citing
    /// scope in each table, with one additional seek when the table is
    /// exhausted. An accepted direct citer ends the check before the
    /// decision-event scan. All reads use the envelope's transaction.
    pub fn evidence_cited_in(
        &self,
        evidence_id: &str,
        mut accepts: impl FnMut(&str) -> Result<bool, KernelError>,
    ) -> Result<bool, KernelError> {
        let live = self
            .tx
            .query_row_cached(
                "SELECT invalidated_commit_seq IS NULL FROM evidence_meta WHERE evidence_id=?1",
                [evidence_id],
                |row| row.get::<_, bool>(0),
            )
            .optional()
            .map_err(map_sqlite)?;
        if live != Some(true) {
            return Ok(false);
        }
        let mut refused: HashSet<String> = HashSet::new();
        let mut judge = |scope_id: &str| -> Result<bool, KernelError> {
            if refused.contains(scope_id) {
                return Ok(false);
            }
            if accepts(scope_id)? {
                return Ok(true);
            }
            refused.insert(scope_id.to_string());
            Ok(false)
        };
        for sql in LIVE_CITING_SCOPE_SEEKS {
            let mut statement = self.tx.prepare_cached(sql).map_err(map_sqlite)?;
            // Under BINARY collation the smallest string after `scope_id` is
            // `scope_id` followed by NUL, so seeking from it skips every row
            // of the scope just judged.
            let mut from = String::new();
            while let Some(scope_id) = statement
                .query_row(params![evidence_id, from], |row| row.get::<_, String>(0))
                .optional()
                .map_err(map_sqlite)?
            {
                if judge(&scope_id)? {
                    return Ok(true);
                }
                from = scope_id;
                from.push('\0');
            }
        }
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT d.scope_id FROM decision_events e
                   JOIN decisions d ON d.decision_id=e.decision_id
                  WHERE e.evidence_id=?1 AND d.scope_id IS NOT NULL
                    AND d.invalidated_commit_seq IS NULL",
            )
            .map_err(map_sqlite)?;
        let mut rows = statement.query([evidence_id]).map_err(map_sqlite)?;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let scope_id = row
                .get_ref(0)
                .map_err(map_sqlite)?
                .as_str()
                .map_err(|_| KernelError::Io)?;
            if judge(scope_id)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a live decision or observation whose scope `accepts` takes names the anchor `anchor_id`; an unscoped
    /// one offers no scope. One read over the two indexes by anchor ends at the first scope taken, however many rows
    /// name the anchor behind it, and offers each scope once.
    pub fn anchor_named_in(
        &self,
        anchor_id: &str,
        mut accepts: impl FnMut(&str) -> Result<bool, KernelError>,
    ) -> Result<bool, KernelError> {
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT scope_id FROM decisions INDEXED BY idx_decisions_anchor_fk
                  WHERE anchor_id=?1 AND scope_id IS NOT NULL AND invalidated_commit_seq IS NULL
                 UNION ALL
                 SELECT scope_id FROM observations INDEXED BY idx_observations_anchor_fk
                  WHERE anchor_id=?1 AND scope_id IS NOT NULL AND invalidated_commit_seq IS NULL",
            )
            .map_err(map_sqlite)?;
        let mut rows = statement.query([anchor_id]).map_err(map_sqlite)?;
        let mut refused: HashSet<String> = HashSet::new();
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let scope_id: String = row.get(0).map_err(map_sqlite)?;
            if !refused.contains(&scope_id) && accepts(&scope_id)? {
                return Ok(true);
            }
            refused.insert(scope_id);
        }
        Ok(false)
    }

    /// Counts the SQLite virtual-machine instructions `read` executes on this
    /// envelope's connection. The one-instruction progress handler replaces
    /// any existing handler and is removed after `read` returns.
    #[cfg(feature = "test-support")]
    pub fn sqlite_steps_for_test<T>(
        &self,
        read: impl FnOnce(&Self) -> Result<T, KernelError>,
    ) -> Result<(u64, T), KernelError> {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicU64, Ordering};
        let steps = Arc::new(AtomicU64::new(0));
        let counter = Arc::clone(&steps);
        self.tx
            .progress_handler(
                1,
                Some(move || {
                    counter.fetch_add(1, Ordering::Relaxed);
                    false
                }),
            )
            .map_err(map_sqlite)?;
        let result = read(self);
        self.tx
            .progress_handler(0, None::<fn() -> bool>)
            .map_err(map_sqlite)?;
        Ok((steps.load(Ordering::Relaxed), result?))
    }

    pub fn commit_seq(&self) -> i64 {
        self.commit_seq
    }

    /// Returns object IDs for the live observations `query` selects, ordered by creating commit and then object ID, so the order is stable across reads and does not depend on rowids; a following retirement acts on the rows this returned. The writer filter runs in the query, so the row count is bounded by what that writer wrote rather than by every row any producer attached to the dependency.
    pub fn live_dependent_observations(
        &self,
        query: &DependentObservationQuery<'_>,
    ) -> Result<Vec<String>, KernelError> {
        let mut statement = self
            .tx
            .prepare_cached(
                "SELECT o.object_id FROM observation_dependencies d
                  JOIN observations o ON o.observation_id=d.observation_id
                  JOIN object_registry r ON r.object_id=o.object_id
                  WHERE d.dependency_object_id=?1 AND d.dependency_kind=?2
                    AND o.observation_kind=?3 AND o.invalidated_commit_seq IS NULL
                    AND r.source_kind=?4 AND r.domain_id=?5 AND o.scope_id IS ?6
                  ORDER BY o.created_commit_seq, o.object_id",
            )
            .map_err(map_sqlite_to_io)?;
        statement
            .query_map(
                params![
                    query.dependency_object_id,
                    query.dependency_kind,
                    query.observation_kind,
                    query.source_kind,
                    query.domain_id,
                    query.scope_id,
                ],
                |row| row.get::<_, String>(0),
            )
            .map_err(map_sqlite_to_io)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(map_sqlite_to_io)
    }

    /// The receipt `KernelStore::commit` would replay for `intent` instead of
    /// running its operation, or `None` when the identity is unrecorded;
    /// `Conflict` when the key is recorded under another digest.
    ///
    /// In a preview, a receipt and `Conflict` each prove a commit, so the
    /// preview's tip is recorded as acknowledged ahead of either: a write of the
    /// record of acknowledged commits, behind a wait of a quarter of a second at
    /// most for its lock. Where the record cannot take that write, also where
    /// its lock is not released in time, the answer is `KernelError::Io`, and a
    /// repeat answers once it does. `None` and every other error write nothing,
    /// and neither does a call inside a commit's operation.
    pub fn stored_receipt(
        &self,
        intent: CommitIntent,
    ) -> Result<Option<CommitReceipt>, KernelError> {
        self.look_up_receipt(intent, false)
    }

    /// [`Self::stored_receipt`] for a caller that must not confirm a guess of an erased text: a key whose commit wrote a
    /// decision that a later commit remediated answers `Conflict` under every digest, as
    /// [`KernelStore::commit_with_cancellable_wait`] refuses it.
    pub fn stored_receipt_unless_remediated(
        &self,
        intent: CommitIntent,
    ) -> Result<Option<CommitReceipt>, KernelError> {
        self.look_up_receipt(intent, true)
    }

    fn look_up_receipt(
        &self,
        intent: CommitIntent,
        refuse_remediated: bool,
    ) -> Result<Option<CommitReceipt>, KernelError> {
        intent.refuse_reserved_producer()?;
        let receipt = stored_receipt(self.tx, &RedactedIntent::new(intent)?, refuse_remediated);
        // A key held under another digest, which answers `Conflict`, proves its commit as a receipt does.
        let proves = matches!(receipt, Ok(Some(_)) | Err(KernelError::Conflict));
        if let (true, Some(store)) = (proves, self.previewed) {
            store.record_acknowledged(self.commit_seq - 1)?;
        }
        receipt
    }

    /// Records `intent`'s receipt at this commit, so a later commit or preview under `intent` replays `result` as if `intent` had committed on its own. A caller that applies several keyed operations in one commit records each operation's receipt.
    ///
    /// # Errors
    ///
    /// `record_receipt` returns `InvalidInput` for a reserved producer, a malformed intent, or a `result` above `MAX_REDACTABLE_BYTES`, and `Conflict` when the key is already recorded.
    pub fn record_receipt(
        &mut self,
        intent: CommitIntent,
        result: &str,
    ) -> Result<(), KernelError> {
        self.guarded(|envelope| envelope.record_receipt_inner(intent, result))
    }

    /// [`Self::record_receipt`] for a receipt the store writes on its own behalf under a reserved producer, which no caller intent may name.
    pub(crate) fn record_reserved_receipt(
        &mut self,
        intent: &PreparedIntent,
        result: &str,
    ) -> Result<(), KernelError> {
        if !intent
            .0
            .producer
            .starts_with(CommitIntent::RESERVED_PRODUCER_PREFIX)
        {
            return Err(KernelError::InvalidInput);
        }
        self.guarded(|envelope| envelope.insert_receipt(&intent.0, result))
    }

    fn record_receipt_inner(
        &mut self,
        intent: CommitIntent,
        result: &str,
    ) -> Result<(), KernelError> {
        intent.refuse_reserved_producer()?;
        self.insert_receipt(&RedactedIntent::new(intent)?, result)
    }

    /// A recorded key, under this digest or another, fails the insert on the `(producer, operation_key)` uniqueness constraint, which maps to `Conflict`.
    fn insert_receipt(&mut self, intent: &RedactedIntent, result: &str) -> Result<(), KernelError> {
        let receipt_id = operation_identity(intent);
        let redacted = redact(result)?;
        self.tx
            .execute_cached(
                "INSERT INTO operation_receipts(
                     receipt_id,producer,operation_key,request_digest,commit_seq,result_payload,created_at
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![
                    receipt_id,
                    intent.producer,
                    intent.operation_key,
                    intent.request_digest,
                    self.commit_seq,
                    redacted.text.as_bytes(),
                    current_time_ms(),
                ],
            )
            .map_err(map_sqlite)?;
        record(
            self.tx,
            "operation_receipt",
            &receipt_id,
            "result_payload",
            &redacted,
            Some(self.commit_seq),
        )?;
        self.receipt_redaction = Some((result.to_string(), redacted));
        Ok(())
    }

    /// Succession is judged before invalidation because a superseded object is
    /// also invalidated, and advancement last because both of the others also
    /// leave a later change event.
    ///
    /// `known_as_of >= self.commit_seq` names a snapshot no reader has seen,
    /// and `Advanced` would compare against it as if it were real, so
    /// `check_token` returns `FutureSnapshot` before consulting any object.
    pub fn check_token(
        &self,
        object_id: &str,
        known_as_of: i64,
    ) -> Result<TokenCheck, KernelError> {
        if known_as_of >= self.commit_seq {
            return Err(KernelError::FutureSnapshot);
        }
        Ok(match self.object_state(object_id)? {
            None => TokenCheck::Conflict(TokenConflict::Retracted),
            Some(state) => token_check(&state, known_as_of),
        })
    }

    fn invalidate_domain(&self, object_id: &str) -> Result<ObjectRow, KernelError> {
        let object = load_object(self.tx, object_id)?.ok_or(KernelError::NotFound)?;
        if object.object_kind != DOMAIN_OBJECT_KIND {
            return Err(KernelError::InvalidInput);
        }
        let registry = self
            .tx
            .execute_cached(
                "UPDATE object_registry SET invalidated_commit_seq=?1
                 WHERE object_id=?2 AND object_kind=?3 AND invalidated_commit_seq IS NULL",
                params![self.commit_seq, object_id, DOMAIN_OBJECT_KIND],
            )
            .map_err(map_sqlite)?;
        let domains = self
            .tx
            .execute_cached(
                "UPDATE domains SET invalidated_commit_seq=?1
                 WHERE object_id=?2 AND invalidated_commit_seq IS NULL",
                params![self.commit_seq, object_id],
            )
            .map_err(map_sqlite)?;
        if registry != 1 || domains != 1 {
            return Err(KernelError::NotFound);
        }
        Ok(object)
    }

    fn set_domain_successor(
        &self,
        replaced_object_id: &str,
        successor_object_id: &str,
    ) -> Result<(), KernelError> {
        let registry = self
            .tx
            .execute_cached(
                "UPDATE object_registry SET superseded_by=?1
                 WHERE object_id=?2 AND object_kind=?3",
                params![successor_object_id, replaced_object_id, DOMAIN_OBJECT_KIND],
            )
            .map_err(map_sqlite)?;
        let domains = self
            .tx
            .execute_cached(
                "UPDATE domains SET superseded_by=?1 WHERE object_id=?2",
                params![successor_object_id, replaced_object_id],
            )
            .map_err(map_sqlite)?;
        if registry != 1 || domains != 1 {
            return Err(KernelError::NotFound);
        }
        Ok(())
    }
}

/// Whether a commit behind `?1` appended a change event: a seek on the events' primary key.
pub(crate) const CHANGED_SINCE_SQL: &str =
    "SELECT EXISTS(SELECT 1 FROM change_event WHERE commit_seq>?1)";

impl KernelStore {
    /// `operation` holds the writer mutex for an `IMMEDIATE` transaction. Re-entering the store deadlocks; blocking work extends the single-writer window; readers opened within `operation` cannot observe uncommitted writes.
    ///
    /// [`KernelError::Io`] can stand behind a commit that is durable, whose position the store could not record as acknowledged: a repeat under the same intent then replays it.
    pub fn commit(
        &self,
        intent: CommitIntent,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        self.commit_inner(intent, false, operation, || Ok(()), None, None)
    }

    #[cfg(feature = "test-support")]
    pub fn commit_with_fault_after_events_for_test(
        &self,
        intent: CommitIntent,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        self.commit_inner(
            intent,
            false,
            operation,
            || Err(KernelError::Fault),
            None,
            None,
        )
    }

    /// `commit` takes the writer with `Mutex::lock`, which has no timeout.
    /// `commit_before` polls for the writer until `deadline` and returns `KernelError::Deadline` if it cannot acquire it.
    pub fn commit_before(
        &self,
        deadline: Instant,
        intent: CommitIntent,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        self.commit_within(&AcquireLimit::until(deadline), intent, operation)
    }

    /// `commit_before` for a caller carrying an [`EvalBudget`](crate::applicability::EvalBudget): the wait for the
    /// writer stops at the budget's deadline or interrupt, whichever comes first,
    /// and returns `KernelError::Deadline`. The operation itself is not
    /// interrupted; a caller that must not act on an exhausted budget checks it
    /// again inside the operation.
    pub fn commit_within_budget(
        &self,
        budget: &crate::applicability::EvalBudget,
        intent: CommitIntent,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        self.commit_within(&budget.acquire_limit(), intent, operation)
    }

    /// Commits as in [`Self::commit_within_budget`], also polling for the SQLite write lock
    /// instead of sleeping inside SQLite. `stopped` is checked while acquiring or replacing
    /// the pooled writer, while waiting for SQLite's write lock, and again before admission.
    /// It need not be relayed to `budget`. Once admitted, the transaction runs to its own outcome.
    ///
    /// With `refuse_remediated`, a key whose commit wrote a decision that a later commit remediated answers `Conflict`
    /// under every digest, ahead of `operation` and of any row of the store, so no answer confirms a guess of the erased text.
    pub fn commit_with_cancellable_wait(
        &self,
        budget: &crate::applicability::EvalBudget,
        stopped: impl Fn() -> bool,
        intent: CommitIntent,
        refuse_remediated: bool,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        let stopped = || stopped() || budget.is_exhausted();
        if stopped() {
            return Err(KernelError::Deadline);
        }
        self.commit_inner(
            intent,
            refuse_remediated,
            operation,
            || Ok(()),
            Some(budget.acquire_limit()),
            Some(&stopped),
        )
    }

    /// `commit_before` for a caller carrying a cooperative interrupt as well as,
    /// or instead of, a deadline.
    pub(crate) fn commit_within(
        &self,
        limit: &AcquireLimit,
        intent: CommitIntent,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        self.commit_inner(
            intent,
            false,
            operation,
            || Ok(()),
            Some(limit.clone()),
            None,
        )
    }

    /// `limit` of `None` waits for the writer without a bound.
    fn commit_inner(
        &self,
        intent: CommitIntent,
        refuse_remediated: bool,
        operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
        after_events: impl FnOnce() -> Result<(), KernelError>,
        limit: Option<AcquireLimit>,
        stopped: Option<&dyn Fn() -> bool>,
    ) -> Result<CommitReceipt, KernelError> {
        intent.refuse_reserved_producer()?;
        let intent = RedactedIntent::new(intent)?;
        let transaction_id = operation_identity(&intent);
        let mut writer = match &limit {
            Some(limit) => self.lock_writer_with_stop(limit, stopped)?,
            None => self.lock_writer()?,
        };
        commit_watched(
            &mut writer,
            self,
            intent,
            refuse_remediated,
            transaction_id,
            operation,
            after_events,
            stopped,
        )
    }

    /// The number of commits the log holds for `producer` whose operation
    /// key is at or after `from` and before `to`, counted up to `limit`. The
    /// log keeps a commit for the store's lifetime, so the count of a key
    /// range only grows. The statement reads at most `limit` entries of the
    /// `(producer, operation_key)` index. The wait for a pooled reader and
    /// the statement stop at the budget's deadline or interrupt with
    /// `KernelError::Deadline`. A count above zero proves commits, so the tip
    /// is recorded as acknowledged first; `KernelError::Io` where that fails.
    pub fn commit_count_in_key_range_within_budget(
        &self,
        budget: &crate::applicability::EvalBudget,
        producer: &str,
        (from, to): (&str, &str),
        limit: usize,
    ) -> Result<usize, KernelError> {
        let reader = self.reader_with_limit(&budget.acquire_limit())?;
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let count = reader
            .query_row_cached(
                "SELECT COUNT(*) FROM (
                     SELECT 1 FROM commit_log
                     WHERE producer=?1 AND operation_key>=?2 AND operation_key<?3
                     LIMIT ?4
                 )",
                params![producer, from, to, limit],
                |row| row.get::<_, i64>(0),
            )
            .map_err(map_sqlite)?;
        // A caller takes a key's presence as its commit's receipt.
        if count > 0 {
            self.record_acknowledged_tip(&reader)?;
        }
        Ok(usize::try_from(count).unwrap_or(0))
    }

    /// The two newest decisions on the source lineage `(source_kind,
    /// source_id)`: the registered decisions of the greatest
    /// `source_revision`, live or not, the greatest first, with the tip the
    /// read saw. A writer that keeps one live decision per lineage reads
    /// them to find the row its next write follows, and the second row
    /// tells it when two decisions share the greatest revision, which names
    /// no single newest one. The statement walks the `(source_kind,
    /// source_id, source_revision, object_kind)` index from its greatest
    /// revision to the second decision. The wait for a pooled reader and
    /// the statements stop at the budget's deadline or interrupt with
    /// `KernelError::Deadline`, so a lineage with many rows of other kinds
    /// ends the read there and returns no partial answer.
    pub fn newest_decisions_on_lineage_within_budget(
        &self,
        budget: &crate::applicability::EvalBudget,
        source_kind: &str,
        source_id: &str,
    ) -> Result<(i64, Vec<ObjectRow>), KernelError> {
        static SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT {OBJECT_ROW_COLUMNS} FROM object_registry o
                 WHERE o.source_kind=?1 AND o.source_id=?2 AND o.object_kind='decision'
                 ORDER BY o.source_revision DESC LIMIT 2"
            )
        });
        let mut reader = self.reader_with_limit(&budget.acquire_limit())?;
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        let tip = super::commit_read::tip(&tx).map_err(map_sqlite)?;
        let rows = {
            let mut statement = tx.prepare_cached(SQL.as_str()).map_err(map_sqlite)?;
            statement
                .query_map(params![source_kind, source_id], object_row_from)
                .map_err(map_sqlite)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(map_sqlite)?
        };
        tx.commit()?;
        Ok((tip, rows))
    }

    /// The latest commit sequence, read without loading any object row. One
    /// statement is its own snapshot, so no transaction brackets it.
    pub fn tip(&self) -> Result<i64, KernelError> {
        let reader = self.lock_reader()?;
        Self::tip_on(&reader)
    }

    /// The tip and the classification generation as an egress read of this handle finds them, and whether a list of served
    /// rows that was read at the commit `after` has ended by then.
    ///
    /// A served list is what [`Self::visible_domain_decisions_as_of_in_scope`] answers, with the terms of its rows'
    /// scopes ([`Self::scope_terms`]); the answer covers no other read. `after` is a commit of the store's present
    /// history. A list ends where a commit behind `after` appended a change event: each commit that writes a column that
    /// those two reads take appends one. Two writes of such a column append none: a replayed ingest that tightens the
    /// class of evidence rows none of which is live, and [`Self::forget_artifact_address`]. Each moves the generation of the
    /// handle that makes it, so a caller
    /// compares the generation with the one that its list was read at. A handle that no longer owns the writer's fence
    /// cannot see another's generation, and for it each list has ended.
    ///
    /// The record of a serve and an empty commit end no list. The tests of `changed_since_tests.rs` hold the rule for the
    /// writes that they make.
    pub fn changed_since(&self, after: i64) -> Result<(crate::EgressSnapshot, bool), KernelError> {
        self.egress_read(|tx, _| {
            if check_fence(tx, self.lease_epoch()).is_err() {
                return Ok(true);
            }
            tx.query_row_cached(CHANGED_SINCE_SQL, [after], |row| row.get(0))
                .map_err(map_sqlite)
        })
    }

    /// The classification generation of this handle now, or `None` inside a classification change; read without a
    /// connection.
    pub fn classification_generation(&self) -> Option<u64> {
        let now = (self.classification_generation).load(std::sync::atomic::Ordering::SeqCst);
        crate::admission::stable_generation(now, now)
    }

    /// When commit `commit_seq` was recorded, in writer-clock milliseconds
    /// since the Unix epoch, or `None` for a sequence the log does not hold.
    #[cfg(feature = "test-support")]
    pub fn commit_recorded_at(&self, commit_seq: i64) -> Result<Option<i64>, KernelError> {
        let reader = self.lock_reader()?;
        reader
            .query_row_cached(
                "SELECT recorded_at FROM commit_log WHERE commit_seq=?1",
                [commit_seq],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(map_sqlite)
    }

    /// [`Self::tip`] for a caller carrying an [`EvalBudget`](crate::applicability::EvalBudget):
    /// the wait for a pooled reader stops at the budget's deadline or interrupt
    /// with `KernelError::Deadline`.
    pub fn tip_within_budget(
        &self,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<i64, KernelError> {
        let reader = self.lock_reader_within(&budget.acquire_limit())?;
        Self::tip_on(&reader)
    }

    pub(crate) fn tip_on(reader: &Connection) -> Result<i64, KernelError> {
        reader
            .query_row_cached(
                "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(map_sqlite)
    }

    /// States for `object_ids` in request order from one read transaction,
    /// paired with the tip that transaction observed; `None` marks an object the
    /// registry has never seen.
    pub fn object_states(
        &self,
        object_ids: &[String],
    ) -> Result<(i64, Vec<Option<ObjectState>>), KernelError> {
        let mut reader = self.lock_reader()?;
        object_states_on(&mut reader, object_ids)
    }

    pub fn object_states_within_budget(
        &self,
        budget: &crate::applicability::EvalBudget,
        object_ids: &[String],
    ) -> Result<(i64, Vec<Option<ObjectState>>), KernelError> {
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        object_states_on(&mut reader, object_ids)
    }

    /// The envelope's `commit_seq` is the sequence the next commit would take, so `check_token` judges a token from the tip the way that commit would.
    /// The reader is polled for until `deadline` and held for the whole of `read`, which is the caller's to bound: a pooled reader is shared with every other read path.
    /// A preview that answers from a stored receipt, or that calls [`Preview::record_acknowledged_tip`], records its tip as acknowledged first, and fails where that write fails; any other preview writes nothing.
    pub fn preview<T>(
        &self,
        deadline: Instant,
        read: impl FnOnce(&mut Preview<'_>) -> Result<T, KernelError>,
    ) -> Result<(i64, T), KernelError> {
        let mut reader = self.lock_reader_within(&AcquireLimit::until(deadline))?;
        let incarnation = self.incarnation();
        read_snapshot_on(&mut reader, 0, |tx, tip| {
            read(&mut Preview::at_tip(self, tx, tip, incarnation))
        })
    }

    /// `invalidated_commit_seq` and `superseded_by` are `None` for every returned row; `object_history_as_of` reads those columns.
    pub fn known_as_of(&self, requested: i64) -> Result<KnownAsOf, KernelError> {
        self.snapshot(
            requested,
            "SELECT object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                    created_commit_seq,NULL,NULL,sensitivity_class
             FROM object_registry
             WHERE created_commit_seq<=?1
               AND (invalidated_commit_seq IS NULL OR ?1<invalidated_commit_seq)
             ORDER BY object_id",
        )
    }

    /// Invalidation columns are masked past `requested`, so a later correction stays invisible to an earlier snapshot.
    pub fn object_history_as_of(&self, requested: i64) -> Result<KnownAsOf, KernelError> {
        self.snapshot(
            requested,
            "SELECT object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                    created_commit_seq,
                    CASE WHEN invalidated_commit_seq<=?1 THEN invalidated_commit_seq END,
                    CASE WHEN invalidated_commit_seq<=?1 THEN superseded_by END,
                    sensitivity_class
             FROM object_registry
             WHERE created_commit_seq<=?1
             ORDER BY object_id",
        )
    }

    fn snapshot(&self, requested: i64, sql: &str) -> Result<KnownAsOf, KernelError> {
        let (tip, objects) = self.read_snapshot(requested, |tx, _| {
            let mut statement = tx.prepare(sql).map_err(map_sqlite)?;
            let objects = statement
                .query_map([requested], object_row_from)
                .map_err(map_sqlite)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(map_sqlite)?;
            Ok(objects)
        })?;
        Ok(KnownAsOf {
            known_as_of: requested,
            tip,
            objects,
        })
    }

    /// `read` receives the tip the transaction observed along with the transaction.
    pub(super) fn read_snapshot<T>(
        &self,
        requested: i64,
        read: impl FnOnce(&Transaction<'_>, i64) -> Result<T, KernelError>,
    ) -> Result<(i64, T), KernelError> {
        if requested < 0 {
            return Err(KernelError::InvalidInput);
        }
        let mut reader = self.lock_reader()?;
        read_snapshot_on(&mut reader, requested, read)
    }

    /// [`Self::read_snapshot`] whose wait for a pooled reader ends at `budget`'s deadline or interrupt.
    pub(super) fn read_snapshot_within_budget<T>(
        &self,
        requested: i64,
        budget: &crate::applicability::EvalBudget,
        read: impl FnOnce(&Transaction<'_>, i64) -> Result<T, KernelError>,
    ) -> Result<(i64, T), KernelError> {
        if requested < 0 {
            return Err(KernelError::InvalidInput);
        }
        let mut reader = self.lock_reader_within(&budget.acquire_limit())?;
        read_snapshot_on(&mut reader, requested, read)
    }

    pub fn stage_candidate(
        &self,
        spec: StagingCandidateSpec,
    ) -> Result<StagingCandidateRow, KernelError> {
        let spec = RedactedCandidate::new(spec)?;
        let candidate_sensitivity = spec.candidate_sensitivity();
        let mut writer = self.lock_writer()?;
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite)?;
        check_fence(&tx, self.lease_epoch())?;
        self.stage_prepared_candidate(&tx, &spec)?;
        tx.commit().map_err(map_sqlite)?;
        Ok(StagingCandidateRow {
            candidate_id: spec.candidate_id,
            payload: spec.payload.text,
            sensitivity: candidate_sensitivity,
        })
    }

    /// Shared by the public `StagingCandidateSpec` path and the private review-input path. `stage_prepared_candidate` runs inside the caller's fenced immediate transaction; the caller commits it.
    pub(super) fn stage_prepared_candidate(
        &self,
        tx: &Transaction<'_>,
        spec: &RedactedCandidate,
    ) -> Result<(), KernelError> {
        let run_sensitivity = spec.run_sensitivity();
        let candidate_sensitivity = spec.candidate_sensitivity();
        let provenance = spec.witness.clone();
        let refresh_leases = spec.replay == StagingReplay::RefreshLeases;
        let existing = tx
            .query_row_cached(
                "SELECT extractor,source_kind,source_id,source_revision,sensitivity_class,
                        provenance_witness,terminal_state,lease_expires_at,heartbeat_at
                 FROM extraction_runs WHERE extraction_run_id=?1",
                [spec.extraction_run_id.as_str()],
                |row| {
                    Ok((
                        (
                            row.get::<_, String>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, Option<String>>(2)?,
                            row.get::<_, Option<i64>>(3)?,
                            row.get::<_, String>(4)?,
                            row.get::<_, Vec<u8>>(5)?,
                        ),
                        row.get::<_, Option<String>>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, i64>(8)?,
                    ))
                },
            )
            .optional()
            .map_err(map_sqlite)?;
        if let Some((stored_identity, terminal_state, lease_expires_at, heartbeat_at)) = existing {
            let expected = (
                spec.extractor.clone(),
                Some(spec.source_kind.clone()),
                Some(spec.source_id.clone()),
                Some(spec.source_revision),
                run_sensitivity.as_str().to_string(),
                provenance.clone(),
            );
            // An out-of-order producer inside the lease but behind the heartbeat would still
            // extend the run through the MAX assignments below.
            if stored_identity != expected
                || terminal_state.is_some()
                || lease_expires_at <= spec.recorded_at
                || lease_expires_at <= current_time_ms()
                // The store clock decides liveness, but an out-of-order producer inside a
                // live lease could still extend it from behind the heartbeat.
                || (refresh_leases && heartbeat_at > spec.recorded_at)
            {
                return Err(KernelError::Conflict);
            }
            // `?4` is false for an immutable replay, so both updates match no row.
            tx.execute_cached(
                "UPDATE extraction_runs
                 SET heartbeat_at=MAX(heartbeat_at,?1),lease_expires_at=MAX(lease_expires_at,?2)
                 WHERE extraction_run_id=?3 AND ?4",
                params![
                    spec.recorded_at,
                    spec.lease_expires_at,
                    spec.extraction_run_id,
                    refresh_leases
                ],
            )
            .map_err(map_sqlite)?;
            // Staging into a live run is a heartbeat for the run, and the run's
            // active candidates share its lease exactly as they do under
            // `renew_staging_run`: a candidate whose own lease lapsed while the
            // run's kept being extended would otherwise be revived by completion.
            tx.execute_cached(
                "UPDATE candidates
                 SET heartbeat_at=MAX(heartbeat_at,?1),lease_expires_at=MAX(lease_expires_at,?2)
                 WHERE extraction_run_id=?3 AND terminal_state IS NULL AND ?4",
                params![
                    spec.recorded_at,
                    spec.lease_expires_at,
                    spec.extraction_run_id,
                    refresh_leases
                ],
            )
            .map_err(map_sqlite)?;
        } else {
            tx.execute_cached(
                "INSERT INTO extraction_runs(
                     extraction_run_id,extractor,source_kind,source_id,source_revision,
                     sensitivity_class,provenance_witness,redaction_metadata,started_at,
                     heartbeat_at,lease_expires_at
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?9,?10)",
                params![
                    spec.extraction_run_id,
                    spec.extractor,
                    spec.source_kind,
                    spec.source_id,
                    spec.source_revision,
                    run_sensitivity.as_str(),
                    provenance,
                    b"[]".to_vec(),
                    spec.recorded_at,
                    spec.lease_expires_at,
                ],
            )
            .map_err(map_sqlite)?;
        }
        let existing_candidate = tx
            .query_row_cached(
                "SELECT extraction_run_id,sensitivity_class,candidate_kind,payload,
                        redaction_metadata,terminal_state
                 FROM candidates WHERE candidate_id=?1",
                [spec.candidate_id.as_str()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Vec<u8>>(3)?,
                        row.get::<_, Vec<u8>>(4)?,
                        row.get::<_, Option<String>>(5)?,
                    ))
                },
            )
            .optional()
            .map_err(map_sqlite)?;
        if let Some((
            run_id,
            stored_class,
            stored_kind,
            stored_payload,
            stored_metadata,
            candidate_terminal,
        )) = existing_candidate
        {
            let incoming_redacted = self_detections(spec);
            if run_id != spec.extraction_run_id
                || stored_class != candidate_sensitivity.as_str()
                || stored_kind != spec.candidate_kind.text
                || candidate_terminal.is_some()
                || incoming_redacted
                || stored_had_detections(&stored_metadata)
                || stored_payload != spec.payload.text.as_bytes()
            {
                return Err(KernelError::Conflict);
            }
            tx.execute_cached(
                "UPDATE candidates
                 SET heartbeat_at=MAX(heartbeat_at,?1),lease_expires_at=MAX(lease_expires_at,?2)
                 WHERE candidate_id=?3 AND ?4",
                params![
                    spec.recorded_at,
                    spec.lease_expires_at,
                    spec.candidate_id,
                    refresh_leases
                ],
            )
            .map_err(map_sqlite)?;
            return Ok(());
        }
        let candidate_metadata = spec.candidate_detection_json()?;
        tx.execute_cached(
            "INSERT INTO candidates(
                 candidate_id,extraction_run_id,candidate_kind,payload,sensitivity_class,
                 provenance_witness,redaction_metadata,created_at,heartbeat_at,lease_expires_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?8,?9)",
            params![
                spec.candidate_id,
                spec.extraction_run_id,
                spec.candidate_kind.text,
                spec.payload.text.as_bytes(),
                candidate_sensitivity.as_str(),
                provenance,
                candidate_metadata,
                spec.recorded_at,
                spec.lease_expires_at,
            ],
        )
        .map_err(map_sqlite)?;
        spec.record(tx)?;
        Ok(())
    }

    /// A truncate-then-insert rebuild rather than an upsert. An empty `rows` is rejected so an accidental empty vector cannot erase the projection; `clear_alignment_projection` publishes an intentionally empty rebuild.
    pub fn replace_alignment_projection(
        &self,
        rows: &[AlignmentProjectionSpec],
    ) -> Result<usize, KernelError> {
        if rows.is_empty() {
            return Err(KernelError::InvalidInput);
        }
        let generation = rows[0].built_through_commit_seq;
        let mut writer = self.lock_writer()?;
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite)?;
        check_fence(&tx, self.lease_epoch())?;
        let published = replace_alignment_projection_tx(&tx, generation, rows)?;
        tx.commit().map_err(map_sqlite)?;
        Ok(published)
    }

    /// Publishes an empty rebuild, so a rebuild that produced no alignments can retire the previous rows instead of leaving them queryable.
    pub fn clear_alignment_projection(
        &self,
        built_through_commit_seq: i64,
    ) -> Result<usize, KernelError> {
        if built_through_commit_seq < 1 {
            return Err(KernelError::InvalidInput);
        }
        let mut writer = self.lock_writer()?;
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite)?;
        check_fence(&tx, self.lease_epoch())?;
        let removed = replace_alignment_projection_tx(&tx, built_through_commit_seq, &[])?;
        tx.commit().map_err(map_sqlite)?;
        Ok(removed)
    }
}

/// `StagingReplay` controls whether re-staging updates heartbeat and lease columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StagingReplay {
    /// Public producers heartbeat a live run by staging into it: the run and its active candidates move their heartbeat and lease forward.
    RefreshLeases,
    /// A byte-identical restage is acknowledged without changing stored data or extending the queue deadline.
    Immutable,
}

/// `generation` is separate from `rows` because an empty rebuild still has to
/// order later replacements. Callers that must reject an empty rebuild validate
/// before calling.
pub(super) fn replace_alignment_projection_tx(
    tx: &Transaction<'_>,
    generation: i64,
    rows: &[AlignmentProjectionSpec],
) -> Result<usize, KernelError> {
    let rows = rows
        .iter()
        .map(RedactedProjection::new)
        .collect::<Result<Vec<_>, _>>()?;
    if rows
        .iter()
        .any(|row| row.built_through_commit_seq != generation)
    {
        return Err(KernelError::InvalidInput);
    }
    guard_projection_generation(tx, generation)?;
    let removed = truncate_alignment_projection(tx)?;
    {
        let mut statement = tx
            .prepare_cached(
                "INSERT INTO alignment_projection(
                     decision_id,observation_id,alignment_kind,alignment_payload,
                     built_through_commit_seq
                 ) VALUES (?1,?2,?3,?4,?5)",
            )
            .map_err(map_sqlite)?;
        for row in &rows {
            statement
                .execute(params![
                    row.decision_id,
                    row.observation_id,
                    row.alignment_kind.text,
                    row.alignment_payload
                        .as_ref()
                        .map(|field| field.text.as_bytes()),
                    row.built_through_commit_seq,
                ])
                .map_err(map_sqlite)?;
        }
    }
    for row in &rows {
        row.record(tx)?;
    }
    record_projection_generation(tx, generation)?;
    if rows.is_empty() {
        return Ok(removed);
    }
    Ok(rows.len())
}

/// The deferred transaction makes `tip` and `read` observe one snapshot.
fn object_states_on(
    reader: &mut Connection,
    object_ids: &[String],
) -> Result<(i64, Vec<Option<ObjectState>>), KernelError> {
    read_snapshot_on(reader, 0, |tx, _| {
        object_ids
            .iter()
            .map(|object_id| load_object_state(tx, object_id))
            .collect()
    })
}

fn read_snapshot_on<T>(
    reader: &mut Connection,
    requested: i64,
    read: impl FnOnce(&Transaction<'_>, i64) -> Result<T, KernelError>,
) -> Result<(i64, T), KernelError> {
    let tx = reader
        .transaction_with_behavior(TransactionBehavior::Deferred)
        .map_err(map_sqlite)?;
    let tip = tx
        .prepare_cached("SELECT COALESCE(MAX(commit_seq),0) FROM commit_log")
        .and_then(|mut statement| statement.query_row([], |row| row.get::<_, i64>(0)))
        .map_err(map_sqlite)?;
    if requested > tip {
        return Err(KernelError::FutureSnapshot);
    }
    let result = read(&tx, tip)?;
    tx.commit().map_err(map_sqlite)?;
    Ok((tip, result))
}

/// The receipt recorded under `intent` as `tx` sees it, for a caller or reserved producer alike; `Conflict` when the key is recorded under another digest.
pub(crate) fn recorded_receipt(
    tx: &Transaction<'_>,
    intent: &PreparedIntent,
) -> Result<Option<CommitReceipt>, KernelError> {
    stored_receipt(tx, &intent.0, false)
}

/// `PreparedIntent` reuses a single redaction across receipt lookups and commits.
pub(crate) struct PreparedIntent(RedactedIntent);

impl PreparedIntent {
    pub(crate) fn new(intent: CommitIntent) -> Result<Self, KernelError> {
        RedactedIntent::new(intent).map(Self)
    }

    /// This intent under `operation_key` and `request_digest`, checked as [`Self::new`] checks them; the producer, actor, and cause keep their redaction, so a caller keying many receipts under one producer scans those fields once.
    pub(crate) fn rekeyed(
        &self,
        operation_key: &str,
        request_digest: String,
    ) -> Result<Self, KernelError> {
        if !context_core::canonical_json::is_lower_hex(&request_digest, 64)
            || operation_key.trim().is_empty()
        {
            return Err(KernelError::InvalidInput);
        }
        Ok(Self(RedactedIntent {
            producer: self.0.producer.clone(),
            operation_key: identity(operation_key)?,
            request_digest,
            actor: self.0.actor.clone(),
            cause: self.0.cause.clone(),
        }))
    }
}

/// The receipt a repeat of `intent` replays; a stored key under a different
/// digest is `Conflict`, since the caller reused an identity for other bytes.
/// With `refuse_remediated`, so is a key whose commit wrote a decision that was
/// remediated since. That is asked ahead of the digest, so every digest takes one road.
fn stored_receipt(
    tx: &Transaction<'_>,
    intent: &RedactedIntent,
    refuse_remediated: bool,
) -> Result<Option<CommitReceipt>, KernelError> {
    let Some((digest, commit_seq, result)) = tx
        .query_row_cached(
            "SELECT request_digest,commit_seq,result_payload FROM operation_receipts
             WHERE producer=?1 AND operation_key=?2",
            params![intent.producer, intent.operation_key],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, Vec<u8>>(2)?,
                ))
            },
        )
        .optional()
        .map_err(map_sqlite)?
    else {
        return Ok(None);
    };
    if refuse_remediated && wrote_remediated_decision(tx, commit_seq)? {
        return Err(KernelError::Conflict);
    }
    if digest != intent.request_digest {
        return Err(KernelError::Conflict);
    }
    Ok(Some(CommitReceipt {
        commit_seq,
        result: String::from_utf8(result).map_err(|_| KernelError::Io)?,
        replayed: true,
    }))
}

/// Whether a later commit remediated a decision that the commit `commit_seq` inserted, or corrected another into. It
/// reads change events and not `created_commit_seq`: a fold's survivor was created by an earlier commit, and a domain
/// that this commit created can be remediated while its decisions keep their text.
pub(crate) fn wrote_remediated_decision(
    tx: &Transaction<'_>,
    commit_seq: i64,
) -> Result<bool, KernelError> {
    tx.query_row_cached(
        "SELECT EXISTS(SELECT 1 FROM change_event
          WHERE commit_seq>?1 AND change_kind=?4 AND object_id IN (
            SELECT object_id FROM change_event WHERE commit_seq=?1 AND change_kind IN (?2,?3)))",
        params![
            commit_seq,
            super::DECISION_INSERT_KIND,
            super::DECISION_CORRECT_KIND,
            super::OPERATOR_REMEDIATION_KIND,
        ],
        |row| row.get(0),
    )
    .map_err(map_sqlite)
}

#[allow(clippy::too_many_arguments)]
fn commit_prepared_with_writer(
    writer: &mut Connection,
    store: &KernelStore,
    intent: RedactedIntent,
    refuse_remediated: bool,
    transaction_id: String,
    operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    after_events: impl FnOnce() -> Result<(), KernelError>,
    stopped: Option<&dyn Fn() -> bool>,
) -> Result<CommitReceipt, KernelError> {
    let lease_epoch = store.lease_epoch();
    let tx = match stopped {
        Some(stopped) => store.begin_immediate_until(writer, stopped),
        None => writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite),
    }?;
    check_fence(&tx, lease_epoch)?;
    // A replay rests on the tip. For a new commit the record stands below the tip only where an earlier write of
    // it failed, and a commit there would be one more that is durable and answered as failed.
    store.record_acknowledged_tip(&tx)?;

    if let Some(receipt) = stored_receipt(&tx, &intent, refuse_remediated)? {
        let repair_alignment = commit_affects_alignment(&tx, receipt.commit_seq)?;
        let taken_back = stored_taken_back_ids(&tx, receipt.commit_seq)?;
        tx.commit().map_err(map_sqlite)?;
        // A replay names them once more: the first answer can have been lost with the entries behind its commit.
        store.record_taken_back(&taken_back)?;
        if repair_alignment {
            // The commit is already durable, so a stopped or failed repair cannot change its outcome.
            let _ = match stopped {
                Some(stopped) => store
                    .begin_immediate_until(writer, stopped)
                    .and_then(|tx| super::slice::rebuild_alignment_after_begin(tx, lease_epoch)),
                None => super::slice::rebuild_alignment_with_writer(writer, lease_epoch),
            };
        }
        return Ok(receipt);
    }

    let recorded_at = current_time_ms();
    tx.execute_cached(
        "INSERT INTO commit_log(
             transaction_id,writer_epoch,producer,operation_key,request_digest,
             recorded_at,actor,cause
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            transaction_id,
            i64::try_from(lease_epoch).map_err(|_| KernelError::InvalidInput)?,
            intent.producer,
            intent.operation_key,
            intent.request_digest,
            recorded_at,
            intent.actor.text,
            intent.cause.text,
        ],
    )
    .map_err(map_sqlite)?;
    let commit_seq = tx.last_insert_rowid();
    intent.record(&tx, &transaction_id, commit_seq)?;

    let mut envelope = Envelope {
        tx: &tx,
        commit_seq,
        changes: Vec::new(),
        admission_ordinal: 0,
        admission_latest: HashMap::new(),
        descriptor_objects: HashMap::new(),
        described_evidence: BTreeSet::new(),
        forgot_address: false,
        causality_objects: HashMap::new(),
        local_file_objects: HashMap::new(),
        accepted_decisions: HashMap::new(),
        receipt_redaction: None,
        poisoned: None,
        previewed: None,
    };
    let result = operation(&mut envelope)?;
    if let Some(error) = envelope.poisoned {
        return Err(error);
    }
    // The window stands until this function returns, behind the commit.
    let _change = (envelope.forgot_address).then(|| store.begin_classification_change());
    crate::cas::fold_described_evidence(&mut envelope)?;
    envelope.check_descriptor_ownership()?;
    envelope.check_causality_ownership()?;
    envelope.check_local_file_ownership()?;
    envelope.check_accepted_decision_ownership()?;
    let unconditional_changes = envelope
        .changes
        .iter()
        .any(|change| ALIGNMENT_CHANGE_KINDS.contains(&change.kind));
    let observation_inserted = envelope
        .changes
        .iter()
        .any(|change| change.kind == OBSERVATION_INSERT_KIND);
    let result = match envelope.receipt_redaction.take() {
        Some((text, redacted)) if text == result => redacted,
        _ => redact(&result)?,
    };

    let payloads = envelope
        .changes
        .iter()
        .map(|change| {
            serde_json::to_vec(&ChangePayload {
                change_kind: change.kind,
                object: &change.object,
                replaced_object_id: change.replaced_object_id.as_deref(),
                audit: change.audit.as_ref(),
            })
            .map_err(|_| KernelError::InvalidInput)
        })
        .collect::<Result<Vec<_>, _>>()?;

    for (index, change) in envelope.changes.iter().enumerate() {
        let ordinal = i64::try_from(index).map_err(|_| KernelError::InvalidInput)?;
        let event_id = format!("{commit_seq}:{ordinal}");
        tx.execute_cached(
            "INSERT INTO change_event(
                 commit_seq,ordinal,object_id,change_kind,idempotency_key,payload
             ) VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                commit_seq,
                ordinal,
                change.object.object_id,
                change.kind,
                transaction_id,
                change.stays_in_the_log().then_some(&payloads[index]),
            ],
        )
        .map_err(map_sqlite)?;
        for (name, field) in &change.redactions {
            record(
                &tx,
                "change_event",
                &event_id,
                name,
                field,
                Some(commit_seq),
            )?;
        }
    }
    // The list has its entries as soon as the commit's changes stand in the transaction, and so ahead of the commit: a
    // commit that stood without them would leave a reader of the list with a rule that is gone. It has them again behind
    // the commit: a reader that noted the list between the two can hold an answer from before the commit. Where the
    // transaction ends ahead of its commit, the first entries are taken back.
    let changed = envelope.changes.iter().zip(&payloads);
    let taken_back = taken_back_ids(changed.map(|(change, payload)| {
        let object_id = change.object.object_id.as_str();
        (change.kind, object_id, Some(payload.as_slice()))
    }));
    let listed = store.list_taken_back(&taken_back)?;
    after_events()?;
    for (index, change) in envelope.changes.iter().enumerate() {
        let ordinal = i64::try_from(index).map_err(|_| KernelError::InvalidInput)?;
        tx.execute_cached(
            "INSERT INTO outbox(
                 commit_seq,ordinal,object_id,object_kind,source_kind,source_id,
                 source_revision,sensitivity_class,payload,created_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![
                commit_seq,
                ordinal,
                change.object.object_id,
                change.object.object_kind,
                change.object.source_kind,
                change.object.source_id,
                change.object.source_revision,
                change.object.sensitivity.as_str(),
                payloads[index],
                recorded_at,
            ],
        )
        .map_err(map_sqlite)?;
        let outbox_position = tx.last_insert_rowid().to_string();
        for (name, field) in &change.redactions {
            record(
                &tx,
                "outbox",
                &outbox_position,
                name,
                field,
                Some(commit_seq),
            )?;
        }
    }
    tx.execute_cached(
        "INSERT INTO operation_receipts(
             receipt_id,producer,operation_key,request_digest,commit_seq,result_payload,created_at
         ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![
            transaction_id,
            intent.producer,
            intent.operation_key,
            intent.request_digest,
            commit_seq,
            result.text.as_bytes(),
            recorded_at,
        ],
    )
    .map_err(map_sqlite)?;
    record(
        &tx,
        "operation_receipt",
        &transaction_id,
        "result_payload",
        &result,
        Some(commit_seq),
    )?;
    // The unconditional kinds are already decided in memory, so only a commit
    // whose sole candidate is an observation insert pays a query.
    let rebuild_alignment = unconditional_changes
        || (observation_inserted && commit_affects_alignment(&tx, commit_seq)?);
    if rebuild_alignment {
        super::slice::rebuild_alignment_tx(&tx)?;
    }
    // A commit that the store refuses can still come to stand behind a process exit, so its entries stay from here on.
    listed.stands();
    tx.commit().map_err(settle_refusal(writer, lease_epoch))?;
    super::write_observer::record(super::write_observer::Boundary::Kernel, &intent.cause.text);
    store.record_taken_back(&taken_back)?;
    store.record_acknowledged(commit_seq)?;
    Ok(CommitReceipt {
        commit_seq,
        result: result.text,
        replayed: false,
    })
}

/// Single source for the pending-change and replay checks below, so a kind added
/// here cannot reach only one of them.
const ALIGNMENT_CHANGE_KINDS: &[&str] = &[
    "decision_insert",
    "decision_correct",
    "observation_correct",
    "decision_retire",
    "observation_retire",
    "artifact_deletion",
];

/// `derive_alignment` reads exactly one dependency kind, so an observation
/// insert carrying none of them adds no row the projection could contain.
/// Rebuilding for one anyway loads and decodes every decision and observation
/// in the store while the writer is held, which retrieval-time appends such as
/// applicability read repair would pay on every commit.
///
/// Corrections and retirements stay unconditional: the superseded observation
/// may have carried an `implements` dependency that the projection still holds.
const OBSERVATION_INSERT_KIND: &str = "observation_insert";

/// Derived from committed rows rather than from the pending changes, so the
/// live path and the replay path in `commit_prepared_with_writer` reach the
/// same answer for one commit sequence.
fn commit_affects_alignment(tx: &Transaction<'_>, commit_seq: i64) -> Result<bool, KernelError> {
    let kinds = serde_json::to_string(ALIGNMENT_CHANGE_KINDS).map_err(|_| KernelError::Io)?;
    tx.query_row_cached(
        "SELECT EXISTS(
             SELECT 1 FROM change_event e
             WHERE e.commit_seq=?1
               AND (
                 e.change_kind IN (SELECT value FROM json_each(?2))
                 OR (
                   e.change_kind=?3
                   AND EXISTS(
                     SELECT 1 FROM observation_dependencies d
                     JOIN observations o ON o.observation_id = d.observation_id
                     WHERE o.object_id = e.object_id
                       AND d.dependency_kind=?4
                   )
                 )
               )
         )",
        params![
            commit_seq,
            kinds,
            OBSERVATION_INSERT_KIND,
            super::slice::ALIGNMENT_DEPENDENCY_KIND
        ],
        |row| row.get(0),
    )
    .map_err(super::map_sqlite_to_io)
}

/// The objects that a commit took back or changed, for the store's list of them, by the kind, the object and the
/// payload of each of its changes: the object that a change replaced, the subject of an admission decision, and the
/// object of each other change that inserts nothing. An object that the commit itself made is none of them. A change
/// without its payload names nothing.
fn taken_back_ids<'a>(
    changes: impl Iterator<Item = (&'a str, &'a str, Option<&'a [u8]>)>,
) -> Vec<String> {
    let payload = |bytes: Option<&[u8]>| -> Option<serde_json::Value> {
        bytes.map(|bytes| serde_json::from_slice(bytes).unwrap_or_default())
    };
    let changes: Vec<_> = changes
        .map(|(kind, object_id, bytes)| (kind, object_id, payload(bytes)))
        .collect();
    let replaced =
        |payload: &serde_json::Value| payload["replaced_object_id"].as_str().map(str::to_owned);
    let inserts = |kind: &str| kind == "insert" || kind.ends_with("_insert");
    let made: HashSet<&str> = changes
        .iter()
        .filter(|(kind, _, payload)| inserts(kind) || payload.as_ref().and_then(replaced).is_some())
        .map(|(_, object_id, _)| *object_id)
        .collect();
    let named = changes.iter().filter(|(kind, ..)| !inserts(kind));
    let named = named.filter_map(|(_, object_id, payload)| {
        let payload = payload.as_ref()?;
        if payload["object"]["object_kind"] == "admission_decision" {
            return payload["audit"]["subject_object_id"]
                .as_str()
                .map(str::to_owned);
        }
        replaced(payload).or_else(|| Some((*object_id).to_owned()))
    });
    named.filter(|id| !made.contains(id.as_str())).collect()
}

/// [`taken_back_ids`] of the commit `commit_seq`, which stands: by the payloads that its events keep in the change
/// log, and else by those that the outbox holds until its prune. The entries ahead of the commit named each of them.
fn stored_taken_back_ids(
    tx: &Transaction<'_>,
    commit_seq: i64,
) -> Result<Vec<String>, KernelError> {
    let sql = "SELECT e.change_kind,e.object_id,COALESCE(e.payload,o.payload) FROM change_event e
               LEFT JOIN outbox o ON o.commit_seq=e.commit_seq AND o.ordinal=e.ordinal
               WHERE e.commit_seq=?1 ORDER BY e.ordinal";
    let mut statement = tx.prepare_cached(sql).map_err(map_sqlite)?;
    let changes = statement.query_map([commit_seq], |row| {
        let payload: Option<Vec<u8>> = row.get(2)?;
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, payload))
    });
    let changes: Vec<_> = changes.and_then(Iterator::collect).map_err(map_sqlite)?;
    let changes = changes
        .iter()
        .map(|(kind, object_id, payload)| (kind.as_str(), object_id.as_str(), payload.as_deref()));
    Ok(taken_back_ids(changes))
}

pub(super) fn commit_with_writer(
    writer: &mut Connection,
    store: &KernelStore,
    intent: CommitIntent,
    operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    after_events: impl FnOnce() -> Result<(), KernelError>,
) -> Result<CommitReceipt, KernelError> {
    commit_intent_with_writer(
        writer,
        store,
        PreparedIntent::new(intent)?,
        operation,
        after_events,
    )
}

pub(crate) fn commit_intent_with_writer(
    writer: &mut Connection,
    store: &KernelStore,
    intent: PreparedIntent,
    operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    after_events: impl FnOnce() -> Result<(), KernelError>,
) -> Result<CommitReceipt, KernelError> {
    let transaction_id = operation_identity(&intent.0);
    commit_watched(
        writer,
        store,
        intent.0,
        false,
        transaction_id,
        operation,
        after_events,
        None,
    )
}

/// The watermark is stored apart from the rows, so an empty rebuild still orders later replacements.
fn guard_projection_generation(tx: &Transaction<'_>, generation: i64) -> Result<(), KernelError> {
    let stored: Option<i64> = tx
        .query_row_cached(
            "SELECT built_through_commit_seq FROM alignment_projection_state WHERE singleton=1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(map_sqlite)?;
    if stored.is_some_and(|stored| generation < stored) {
        return Err(KernelError::Conflict);
    }
    Ok(())
}

fn record_projection_generation(tx: &Transaction<'_>, generation: i64) -> Result<(), KernelError> {
    tx.execute_cached(
        "INSERT INTO alignment_projection_state(singleton,built_through_commit_seq)
         VALUES (1,?1)
         ON CONFLICT(singleton) DO UPDATE SET built_through_commit_seq=excluded.built_through_commit_seq",
        [generation],
    )
    .map_err(map_sqlite)?;
    Ok(())
}

fn truncate_alignment_projection(tx: &Transaction<'_>) -> Result<usize, KernelError> {
    let removed = tx
        .execute_cached("DELETE FROM alignment_projection", [])
        .map_err(map_sqlite)?;
    clear_owner_kind(tx, "alignment_projection")?;
    Ok(removed)
}

struct RedactedIntent {
    producer: String,
    operation_key: String,
    request_digest: String,
    actor: RedactedField,
    cause: RedactedField,
}

impl RedactedIntent {
    fn new(intent: CommitIntent) -> Result<Self, KernelError> {
        if !context_core::canonical_json::is_lower_hex(&intent.request_digest, 64)
            || intent.producer.trim().is_empty()
            || intent.operation_key.trim().is_empty()
        {
            return Err(KernelError::InvalidInput);
        }
        Ok(Self {
            producer: identity(&intent.producer)?,
            operation_key: identity(&intent.operation_key)?,
            request_digest: intent.request_digest,
            actor: redact(&intent.actor)?,
            cause: redact(&intent.cause)?,
        })
    }

    fn record(
        &self,
        tx: &Transaction<'_>,
        owner_id: &str,
        commit_seq: i64,
    ) -> Result<(), KernelError> {
        for (name, field) in [("actor", &self.actor), ("cause", &self.cause)] {
            record(tx, "commit_log", owner_id, name, field, Some(commit_seq))?;
        }
        Ok(())
    }
}

struct RedactedDomain {
    domain_id: String,
    object_id: String,
    name: String,
    source_kind: String,
    source_id: String,
    source_revision: i64,
    sensitivity: Sensitivity,
}

impl RedactedDomain {
    fn new(spec: DomainSpec) -> Result<Self, KernelError> {
        if spec.source_revision < 0
            || spec.domain_id.trim().is_empty()
            || spec.object_id.trim().is_empty()
            || spec.name.trim().is_empty()
            || spec.source_kind.trim().is_empty()
            || spec.source_id.trim().is_empty()
        {
            return Err(KernelError::InvalidInput);
        }
        let name = identity(&spec.name)?;
        // The uniqueness index exempts the placeholder so remediated rows stop competing for a name; accepting it as input would let unlimited live domains share one canonical name.
        if name == OPERATOR_REDACTION_PLACEHOLDER {
            return Err(KernelError::InvalidInput);
        }
        Ok(Self {
            domain_id: identity(&spec.domain_id)?,
            object_id: identity(&spec.object_id)?,
            name,
            source_kind: identity(&spec.source_kind)?,
            source_id: identity(&spec.source_id)?,
            source_revision: spec.source_revision,
            sensitivity: spec.sensitivity,
        })
    }

    fn object_row(&self, commit_seq: i64) -> ObjectRow {
        ObjectRow {
            object_id: self.object_id.clone(),
            object_kind: DOMAIN_OBJECT_KIND.to_string(),
            domain_id: self.domain_id.clone(),
            source_kind: self.source_kind.clone(),
            source_id: self.source_id.clone(),
            source_revision: self.source_revision,
            created_commit_seq: commit_seq,
            invalidated_commit_seq: None,
            superseded_by: None,
            sensitivity: self.sensitivity,
        }
    }

    fn text_fields(&self) -> Vec<(String, RedactedField)> {
        Vec::new()
    }
}

fn insert_domain(
    tx: &Transaction<'_>,
    commit_seq: i64,
    spec: &RedactedDomain,
) -> Result<(), KernelError> {
    tx.execute_cached(
        "INSERT INTO domains(
             domain_id,object_id,name,created_commit_seq,sensitivity_class
         ) VALUES (?1,?2,?3,?4,?5)",
        params![
            spec.domain_id,
            spec.object_id,
            spec.name,
            commit_seq,
            spec.sensitivity.as_str(),
        ],
    )
    .map_err(map_sqlite)?;
    tx.execute_cached(
        "INSERT INTO object_registry(
             object_id,object_kind,domain_id,source_kind,source_id,source_revision,
             created_commit_seq,sensitivity_class
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            spec.object_id,
            DOMAIN_OBJECT_KIND,
            spec.domain_id,
            spec.source_kind,
            spec.source_id,
            spec.source_revision,
            commit_seq,
            spec.sensitivity.as_str(),
        ],
    )
    .map_err(map_sqlite)?;
    Ok(())
}

/// Column projection consumed by [`object_row_from`], aliased on `o`.
///
/// The mapper reads positional columns, so every query it maps must select
/// exactly this projection.
pub(super) const OBJECT_ROW_COLUMNS: &str = "o.object_id,o.object_kind,o.domain_id,o.source_kind,\
     o.source_id,o.source_revision,o.created_commit_seq,o.invalidated_commit_seq,\
     o.superseded_by,o.sensitivity_class";

/// The scopes that hold the exact `project` term `?1`, whatever terms stand beside it.
const PROJECT_SCOPES_SQL: &str = "SELECT scope_id FROM scope_term
     WHERE dimension='project' AND operator='exact' AND exact_value=?1";

/// What [`Envelope::count_project_decisions`] counts of one project and one domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectDecisionCount {
    pub live: i64,
    /// Those of `live` that are kept for one principal, whichever it is.
    pub kept_for_one_principal: i64,
}

/// A row of [`Envelope::project_revisions`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRevision {
    pub object: ObjectRow,
    pub decision_id: String,
    pub scope_id: String,
    /// Whether an operator's rewrite stands in the place of its text: `false` for a live row whose own text is the same.
    pub erased: bool,
}

/// What an operator's rewrite stores in a decision's payload, and what tells a rewritten row from another.
fn operator_marker() -> Result<Vec<u8>, KernelError> {
    serde_json::to_vec(&super::DecisionPayload {
        summary: OPERATOR_REDACTION_PLACEHOLDER.to_string(),
        rationale: String::new(),
    })
    .map_err(|_| KernelError::InvalidInput)
}

/// `prefix_upper_bound` returns an exclusive upper bound under SQLite's BINARY collation, so `object_id>=prefix AND object_id<bound` selects exactly the IDs starting with `prefix`.
///
/// # Panics
///
/// `prefix_upper_bound` panics when `prefix` is empty or ends in U+D7FF or U+10FFFF.
pub(super) fn prefix_upper_bound(prefix: &str) -> String {
    let mut bound = prefix.to_owned();
    let last = bound.pop().expect("a nonempty prefix");
    bound.push(char::from_u32(u32::from(last) + 1).expect("a prefix ending below U+D7FF"));
    bound
}

pub(super) fn object_row_from(row: &rusqlite::Row<'_>) -> rusqlite::Result<ObjectRow> {
    let sensitivity = row.get_ref(9)?.as_str().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(9, rusqlite::types::Type::Text, Box::new(error))
    })?;
    Ok(ObjectRow {
        object_id: row.get(0)?,
        object_kind: row.get(1)?,
        domain_id: row.get(2)?,
        source_kind: row.get(3)?,
        source_id: row.get(4)?,
        source_revision: row.get(5)?,
        created_commit_seq: row.get(6)?,
        invalidated_commit_seq: row.get(7)?,
        superseded_by: row.get(8)?,
        sensitivity: Sensitivity::from_stored(sensitivity),
    })
}

fn token_check(state: &ObjectState, known_as_of: i64) -> TokenCheck {
    if state.object.superseded_by.is_some() {
        return TokenCheck::Conflict(TokenConflict::Superseded);
    }
    if state.object.invalidated_commit_seq.is_some() {
        return TokenCheck::Conflict(TokenConflict::Retracted);
    }
    if state
        .latest_change_commit_seq
        .is_some_and(|latest| latest > known_as_of)
    {
        return TokenCheck::Conflict(TokenConflict::Advanced);
    }
    TokenCheck::Unchanged
}

/// The row id an id that names no row is sought as, so that its seeks run too. The engine gives each row a
/// positive id and no writer of this build names one; a hit for such an id counts for nothing.
const NO_ROW: i64 = -1;

/// For each of the two tables [`OBJECT_SCOPE_SQL`] reads an object's scope from, the row id an object id names,
/// from the table's index of object ids.
pub(crate) const ROW_ID_SQL: [&str; 2] = [
    "SELECT rowid FROM decisions WHERE object_id=?1",
    "SELECT rowid FROM observations WHERE object_id=?1",
];

/// For each table of [`ROW_ID_SQL`], whether the row `?2` is of the scope `?1`, from the table's index of scopes,
/// whose entries end in the row id.
pub(crate) const UNDER_SCOPE_SQL: [&str; 2] = [
    "SELECT 1 FROM decisions INDEXED BY idx_decisions_scope_fk WHERE scope_id=?1 AND rowid=?2",
    "SELECT 1 FROM observations INDEXED BY idx_observations_scope_fk WHERE scope_id=?1 AND rowid=?2",
];

/// Whether a scope bound as `scopes` holds `object_id` in a table of [`ROW_ID_SQL`], by the table's statement of
/// `under_scopes`. An id the scopes do not hold is sought in both tables, as [`NO_ROW`] where it names no row, so
/// where the engine numbered the rows the seeks do not tell an id the scopes leave out from an unwritten one.
pub(crate) fn sought_under(
    tx: &Transaction<'_>,
    under_scopes: &[&str; 2],
    scopes: &dyn rusqlite::ToSql,
    object_id: &str,
) -> Result<bool, KernelError> {
    for (row_id, under) in ROW_ID_SQL.iter().zip(under_scopes) {
        let row: Option<i64> = tx
            .query_row_cached(row_id, [object_id], |row| row.get(0))
            .optional()
            .map_err(map_sqlite)?;
        let held = tx
            .query_row_cached(under, params![scopes, row.unwrap_or(NO_ROW)], |_| Ok(()))
            .optional()
            .map_err(map_sqlite)?;
        if row.is_some() && held.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(feature = "test-support")]
thread_local! {
    static SUPERSESSION_ROW_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(feature = "test-support")]
impl KernelStore {
    /// Returns and resets the number of registry reads by an object id that this thread made through
    /// [`Envelope::supersession_row`].
    pub fn take_supersession_row_reads_for_test() -> usize {
        SUPERSESSION_ROW_READS.take()
    }
}

/// The scope of the typed row of registry row `o`, a decision's or else an
/// observation's: the value [`object_state_sql`] selects as
/// `COALESCE(dec.scope_id,obs.scope_id)` over its two joins, as subqueries a
/// statement runs only where it reads the column.
const OBJECT_SCOPE_SQL: &str = "COALESCE((SELECT scope_id FROM decisions WHERE object_id=o.object_id),\
              (SELECT scope_id FROM observations WHERE object_id=o.object_id))";

fn object_state_sql(where_clause: &str) -> String {
    format!(
        "SELECT {OBJECT_ROW_COLUMNS},
                COALESCE(dec.scope_id,obs.scope_id),
                (SELECT MAX(commit_seq) FROM change_event c WHERE c.object_id=o.object_id),
                em.artifact_digest
         FROM object_registry o
         LEFT JOIN decisions dec ON dec.object_id=o.object_id
         LEFT JOIN observations obs ON obs.object_id=o.object_id
         LEFT JOIN evidence_meta em
                ON em.evidence_id=COALESCE(dec.evidence_id,obs.evidence_id)
               AND em.invalidated_commit_seq IS NULL
         WHERE {where_clause}"
    )
}

fn object_state_from(row: &rusqlite::Row<'_>) -> rusqlite::Result<ObjectState> {
    Ok(ObjectState {
        object: object_row_from(row)?,
        scope_id: row.get(10)?,
        latest_change_commit_seq: row.get(11)?,
        artifact_digest: row.get(12)?,
    })
}

/// Decisions and observations are the object kinds that carry a scope and an
/// evidence citation; every other kind reads `None` for both.
pub(super) fn load_object_state(
    tx: &Transaction<'_>,
    object_id: &str,
) -> Result<Option<ObjectState>, KernelError> {
    // The query text embeds only constants, so it is identical on every call.
    // A per-call `format!` would allocate a string only to hash it against the
    // same `prepare_cached` entry every time.
    static SQL: LazyLock<String> = LazyLock::new(|| object_state_sql("o.object_id=?1"));
    tx.prepare_cached(SQL.as_str())
        .and_then(|mut statement| {
            statement
                .query_row([object_id], object_state_from)
                .optional()
        })
        .map_err(map_sqlite)
}

/// The states of every object named in `ids`, a JSON array of object ids,
/// keyed by object id; ids the registry has never seen are absent.
pub(super) fn load_object_states(
    tx: &Transaction<'_>,
    ids: &str,
) -> Result<HashMap<String, ObjectState>, KernelError> {
    static SQL: LazyLock<String> =
        LazyLock::new(|| object_state_sql("o.object_id IN (SELECT value FROM json_each(?1))"));
    let mut statement = tx.prepare_cached(SQL.as_str()).map_err(map_sqlite)?;
    let states = statement
        .query_map([ids], object_state_from)
        .map_err(map_sqlite)?
        .map(|state| state.map(|state| (state.object.object_id.clone(), state)))
        .collect::<rusqlite::Result<HashMap<_, _>>>()
        .map_err(map_sqlite)?;
    Ok(states)
}

fn load_object(tx: &Transaction<'_>, object_id: &str) -> Result<Option<ObjectRow>, KernelError> {
    tx.query_row_cached(
        "SELECT object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                created_commit_seq,NULL,NULL,sensitivity_class
         FROM object_registry WHERE object_id=?1 AND invalidated_commit_seq IS NULL",
        [object_id],
        object_row_from,
    )
    .optional()
    .map_err(map_sqlite)
}

pub(crate) fn load_object_any_generation(
    tx: &Transaction<'_>,
    object_id: &str,
) -> Result<Option<ObjectRow>, KernelError> {
    tx.query_row_cached(
        "SELECT object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                created_commit_seq,sensitivity_class,invalidated_commit_seq,superseded_by
         FROM object_registry WHERE object_id=?1",
        [object_id],
        |row| {
            let sensitivity: String = row.get(7)?;
            Ok(ObjectRow {
                object_id: row.get(0)?,
                object_kind: row.get(1)?,
                domain_id: row.get(2)?,
                source_kind: row.get(3)?,
                source_id: row.get(4)?,
                source_revision: row.get(5)?,
                created_commit_seq: row.get(6)?,
                invalidated_commit_seq: row.get(8)?,
                superseded_by: row.get(9)?,
                sensitivity: Sensitivity::from_stored(&sensitivity),
            })
        },
    )
    .optional()
    .map_err(map_sqlite)
}

fn domain_name_is_redacted(tx: &Transaction<'_>, object_id: &str) -> Result<bool, KernelError> {
    tx.query_row_cached(
        "SELECT name FROM domains WHERE object_id=?1",
        [object_id],
        |row| row.get::<_, String>(0),
    )
    .optional()
    .map(|name| name.is_some_and(|name| name == OPERATOR_REDACTION_PLACEHOLDER))
    .map_err(map_sqlite)
}

/// How a snapshot read takes its pooled reader and whether a budget bounds it.
#[derive(Clone, Copy)]
pub(super) enum SnapshotReader<'b> {
    /// The plain reader lock; nothing bounds the wait or the statements.
    Pooled,
    /// The wait for a free reader ends at the budget's deadline or interrupt.
    Waited(&'b crate::applicability::EvalBudget),
    /// The wait and every statement end there: the reader's progress handler asks the budget as the
    /// statements run. The reader's SQLite busy timeout is zero during a limited read (see
    /// `LimitedConnection::new`): the snapshot's first statement, which takes its read lock, is tried again at
    /// a busy lock for as long as the reader's own busy timeout with the budget asked between tries. A later
    /// statement that meets a busy lock is not tried again and answers at once what its read maps a busy lock
    /// to: [`KernelError::Busy`] from the reads that map SQLite's errors by kind, and [`KernelError::Io`] from
    /// the outbox lag's statements, which map every SQL error to it, but for
    /// the lag's watermark read, which maps by kind and can answer [`KernelError::Busy`].
    Limited(&'b crate::applicability::EvalBudget),
}

impl KernelStore {
    /// [`Self::read_snapshot`] on the reader `reader` names. A wait or statement the budget stops answers
    /// [`KernelError::Deadline`], whatever error `read` mapped a stopped statement to; a stopped statement rolls its
    /// transaction back, and the reader returns to the pool with its settings restored.
    pub(super) fn read_snapshot_with<T>(
        &self,
        requested: i64,
        reader: SnapshotReader<'_>,
        read: impl FnOnce(&Transaction<'_>, i64) -> Result<T, KernelError>,
    ) -> Result<(i64, T), KernelError> {
        let budget = match reader {
            SnapshotReader::Pooled => return self.read_snapshot(requested, read),
            SnapshotReader::Waited(budget) => {
                return self.read_snapshot_within_budget(requested, budget, read);
            }
            SnapshotReader::Limited(budget) => budget,
        };
        if requested < 0 {
            return Err(KernelError::InvalidInput);
        }
        let limit = budget.acquire_limit();
        let mut reader = self.reader_with_limit(&limit)?;
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        let tip = tx.retry_busy(|| crate::slice::snapshot_tip(&tx, requested))?;
        let result = read(&tx, tip);
        let result = limit.check().and(result)?;
        tx.commit()?;
        Ok((tip, result))
    }

    /// [`Self::preview`] under `budget` in place of a deadline for the reader: the wait for a pooled reader and
    /// each statement `read` runs end at the budget's deadline or interrupt with [`KernelError::Deadline`].
    pub fn preview_within_budget<T>(
        &self,
        budget: &crate::applicability::EvalBudget,
        read: impl FnOnce(&mut Preview<'_>) -> Result<T, KernelError>,
    ) -> Result<(i64, T), KernelError> {
        // `read` runs while the limited reader is held, so the incarnation read here is the snapshot's.
        self.read_snapshot_with(0, SnapshotReader::Limited(budget), |tx, tip| {
            read(&mut Preview::at_tip(self, tx, tip, self.incarnation()))
        })
    }

    /// The owner that a route's egress decision names and the artifact's facts as the project `asker` holds the bytes,
    /// with whether the owner cites them by its own row, or by an event alone. `None` stands for an owner that is not
    /// the asker's own: one that is not live, that a successor replaced, whose scope does not name the asker, or that
    /// cites no live evidence of the artifact, as [`Envelope::evidence_cited_in`] counts one. The served class and the
    /// facts are read for the asker's own owner alone, the facts also where no surface serves it, and all in one
    /// snapshot, so an ingest that reclassifies the digest cannot land between them.
    pub fn egress_owner(
        &self,
        asker: &ProjectScope,
        object_id: &str,
        digest: &str,
        destination: crate::ArtifactDestination,
    ) -> Result<Option<(crate::EgressCandidate, bool)>, KernelError> {
        use crate::admission::{ArtifactFacts, egress_candidates_tx};
        if !crate::cas::is_artifact_digest(digest) {
            return Err(KernelError::InvalidInput);
        }
        let read = |tx: &Transaction<'_>, tip| {
            // Only a live, unsuperseded owner vouches: a retired or replaced object's registry row still carries its
            // scope and citation. Without a citation any own-project object id would authorize any digest.
            let Some(owner) = load_object_state(tx, object_id)?.filter(|state| {
                state.object.invalidated_commit_seq.is_none()
                    && state.object.superseded_by.is_none()
            }) else {
                return Ok(None);
            };
            // The scope is judged ahead of the citation, and by its `exact` project value where that settles it:
            // another project's owner whose scope does not load answers as an id never written, whatever it cites.
            // The asker's own scope that does not load is an error.
            let own = match owner.scope_id.as_deref() {
                Some(scope_id) => asker.names_stored_in(tx, scope_id)?,
                None => false,
            };
            let cites_directly = owner.artifact_digest.as_deref() == Some(digest);
            let cites_by_event = || {
                tx.query_row_cached(
                    "SELECT EXISTS(SELECT 1 FROM decisions d
                       JOIN decision_events e ON e.decision_id=d.decision_id
                       JOIN evidence_meta m ON m.evidence_id=e.evidence_id
                      WHERE d.object_id=?1 AND d.invalidated_commit_seq IS NULL
                        AND m.artifact_digest=?2 AND m.invalidated_commit_seq IS NULL)",
                    [object_id, digest],
                    |row| row.get(0),
                )
                .map_err(map_sqlite)
            };
            if !own || !(cites_directly || cites_by_event()?) {
                return Ok(None);
            }
            let named = [(object_id, Some(digest))];
            let facts = ArtifactFacts::Of(asker);
            let candidate = egress_candidates_tx(tx, tip, &named, destination, facts)?.pop();
            Ok(candidate.map(|candidate| (candidate, cites_directly)))
        };
        self.egress_read(read).map(|(_, owner)| owner)
    }
}

impl<'tx> Preview<'tx> {
    /// An empty envelope over `tx`, numbered as the commit after `tip`, in the history `incarnation`, which the
    /// caller reads while it holds the reader `tx` runs on.
    fn at_tip(
        store: &'tx KernelStore,
        tx: &'tx Transaction<'tx>,
        tip: i64,
        incarnation: crate::CommitReadIncarnation,
    ) -> Self {
        Self {
            incarnation,
            envelope: Envelope {
                tx,
                commit_seq: tip + 1,
                changes: Vec::new(),
                admission_ordinal: 0,
                admission_latest: HashMap::new(),
                descriptor_objects: HashMap::new(),
                described_evidence: BTreeSet::new(),
                forgot_address: false,
                causality_objects: HashMap::new(),
                local_file_objects: HashMap::new(),
                accepted_decisions: HashMap::new(),
                receipt_redaction: None,
                poisoned: None,
                previewed: Some(store),
            },
        }
    }
}

/// A staging request after identity checks, redaction, and provenance encoding.
pub(super) struct RedactedCandidate {
    pub(super) extraction_run_id: String,
    pub(super) candidate_id: String,
    pub(super) extractor: String,
    pub(super) source_kind: String,
    pub(super) source_id: String,
    pub(super) source_revision: i64,
    pub(super) candidate_kind: RedactedField,
    pub(super) payload: RedactedField,
    /// Verified repository provenance; `None` classifies the run `Sensitive`.
    pub(super) provenance: Option<(String, String)>,
    /// Stored on both the run and the candidate row; part of the run's restage identity.
    pub(super) witness: Vec<u8>,
    pub(super) replay: StagingReplay,
    pub(super) recorded_at: i64,
    pub(super) lease_expires_at: i64,
}

impl RedactedCandidate {
    fn new(spec: StagingCandidateSpec) -> Result<Self, KernelError> {
        let lease_ceiling = spec
            .recorded_at
            .checked_add(MAX_STAGING_LEASE_MS)
            .ok_or(KernelError::InvalidInput)?;
        let skew_ceiling = current_time_ms()
            .checked_add(MAX_STAGING_CLOCK_SKEW_MS)
            .ok_or(KernelError::InvalidInput)?;
        if spec.source_revision < 0
            || spec.recorded_at < 0
            || spec.recorded_at > skew_ceiling
            || spec.lease_expires_at <= spec.recorded_at
            || spec.lease_expires_at > lease_ceiling
            || spec.extraction_run_id.trim().is_empty()
            || spec.candidate_id.trim().is_empty()
            || spec.extractor.trim().is_empty()
            || spec.source_kind.trim().is_empty()
            || spec.source_id.trim().is_empty()
            || spec.candidate_kind.trim().is_empty()
            || crate::review_staging::is_review_kind(&spec.candidate_kind)
        {
            return Err(KernelError::InvalidInput);
        }
        let provenance = spec
            .provenance
            .filter(|value| {
                !value.repository_id.trim().is_empty() && !value.revision.trim().is_empty()
            })
            .map(|value| {
                Ok::<_, KernelError>((identity(&value.repository_id)?, identity(&value.revision)?))
            })
            .transpose()?;
        Ok(Self {
            witness: provenance_witness(provenance.as_ref())?,
            replay: StagingReplay::RefreshLeases,
            extraction_run_id: identity(&spec.extraction_run_id)?,
            candidate_id: identity(&spec.candidate_id)?,
            extractor: identity(&spec.extractor)?,
            source_kind: identity(&spec.source_kind)?,
            source_id: identity(&spec.source_id)?,
            source_revision: spec.source_revision,
            candidate_kind: redact(&spec.candidate_kind)?,
            payload: redact(&spec.payload)?,
            provenance,
            recorded_at: spec.recorded_at,
            lease_expires_at: spec.lease_expires_at,
        })
    }

    fn run_sensitivity(&self) -> Sensitivity {
        if self.provenance.is_some() {
            Sensitivity::Normal
        } else {
            Sensitivity::Sensitive
        }
    }

    /// A vocabulary-covered detection is secret, which is stricter than the
    /// sensitive class that unproven provenance already yields.
    fn candidate_sensitivity(&self) -> Sensitivity {
        let detected = self
            .candidate_fields()
            .into_iter()
            .any(|(_, field)| !field.detections.is_empty());
        if detected {
            Sensitivity::Secret
        } else {
            self.run_sensitivity()
        }
    }

    fn candidate_fields(&self) -> Vec<(&'static str, &RedactedField)> {
        vec![
            ("candidate_kind", &self.candidate_kind),
            ("payload", &self.payload),
        ]
    }

    fn detection_json(
        &self,
        fields: Vec<(&'static str, &RedactedField)>,
    ) -> Result<Vec<u8>, KernelError> {
        #[derive(Serialize)]
        struct Metadata<'a> {
            field: &'a str,
            detector_id: &'a str,
            secret_type: &'a str,
            source_utf8_offset: usize,
            source_utf8_length: usize,
        }
        let metadata = fields
            .into_iter()
            .flat_map(|(name, field)| {
                field.detections.iter().map(move |detection| Metadata {
                    field: name,
                    detector_id: detection.detector_id,
                    secret_type: &detection.secret_type,
                    source_utf8_offset: detection.offset,
                    source_utf8_length: detection.length,
                })
            })
            .collect::<Vec<_>>();
        serde_json::to_vec(&metadata).map_err(|_| KernelError::InvalidInput)
    }

    fn candidate_detection_json(&self) -> Result<Vec<u8>, KernelError> {
        self.detection_json(self.candidate_fields())
    }

    fn record(&self, tx: &Transaction<'_>) -> Result<(), KernelError> {
        clear_owner(tx, "staging_candidate", &self.candidate_id)?;
        for (name, field) in self.candidate_fields() {
            record(
                tx,
                "staging_candidate",
                &self.candidate_id,
                name,
                field,
                None,
            )?;
        }
        Ok(())
    }
}

/// Public witness bytes: verified repository provenance, or the `unclassified` kind admission treats as unverified.
fn provenance_witness(provenance: Option<&(String, String)>) -> Result<Vec<u8>, KernelError> {
    match provenance {
        Some((repository_id, revision)) => serde_json::to_vec(&serde_json::json!({
            "kind": "repository",
            "repository_id": repository_id,
            "revision": revision,
        })),
        None => serde_json::to_vec(&serde_json::json!({"kind": "unclassified"})),
    }
    .map_err(|_| KernelError::InvalidInput)
}

struct RedactedProjection {
    decision_id: String,
    observation_id: String,
    alignment_kind: RedactedField,
    alignment_payload: Option<RedactedField>,
    built_through_commit_seq: i64,
}

impl RedactedProjection {
    fn new(spec: &AlignmentProjectionSpec) -> Result<Self, KernelError> {
        if spec.built_through_commit_seq < 1
            || spec.alignment_kind.trim().is_empty()
            || spec.decision_id.trim().is_empty()
            || spec.observation_id.trim().is_empty()
        {
            return Err(KernelError::InvalidInput);
        }
        Ok(Self {
            decision_id: identity(&spec.decision_id)?,
            observation_id: identity(&spec.observation_id)?,
            alignment_kind: redact(&spec.alignment_kind)?,
            alignment_payload: spec.alignment_payload.as_deref().map(redact).transpose()?,
            built_through_commit_seq: spec.built_through_commit_seq,
        })
    }

    /// A bare `decision:observation` join would alias distinct pairs when an id contains the separator.
    fn owner_id(&self) -> String {
        format!(
            "{}:{}:{}",
            self.decision_id.len(),
            self.decision_id,
            self.observation_id
        )
    }

    fn record(&self, tx: &Transaction<'_>) -> Result<(), KernelError> {
        let owner_id = self.owner_id();
        record(
            tx,
            "alignment_projection",
            &owner_id,
            "alignment_kind",
            &self.alignment_kind,
            None,
        )?;
        if let Some(payload) = &self.alignment_payload {
            record(
                tx,
                "alignment_projection",
                &owner_id,
                "alignment_payload",
                payload,
                None,
            )?;
        }
        Ok(())
    }
}

/// A redacted payload is lossy, so an unchanged retry cannot be proven from stored data without keeping secret-derived material.
fn self_detections(spec: &RedactedCandidate) -> bool {
    spec.candidate_fields()
        .into_iter()
        .any(|(_, field)| !field.detections.is_empty())
}

fn stored_had_detections(metadata: &[u8]) -> bool {
    match legacy_detections(metadata) {
        Some(entries) => !entries.is_empty(),
        None => true,
    }
}

/// Reads the detection array from the current bare-array form or the parent build's `{request_digest, detections}` object.
fn legacy_detections(metadata: &[u8]) -> Option<Vec<serde_json::Value>> {
    let value: serde_json::Value = serde_json::from_slice(metadata).ok()?;
    match value {
        serde_json::Value::Array(entries) => Some(entries),
        serde_json::Value::Object(fields) => match fields.get("detections") {
            Some(serde_json::Value::Array(entries)) => Some(entries.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Rewrites any candidate metadata still carrying the parent build's digest, which is an offline verifier for the redacted payload.
///
/// `candidates` is bounded only by retention, so the rewrite runs in committed
/// batches rather than loading the table into one transaction. The writer's `secure_delete`
/// zeroes the freed pages and the WAL is truncated afterwards, which shrinks the
/// residue but does not by itself prove the old bytes are unrecoverable.
/// Rewrites pre-redaction candidate verifier metadata in bounded batches. Each
/// batch is its own fenced transaction: the rewrite runs during open, after the
/// fence has been raised, and another opener may raise it again in between, at
/// which point this one holds no authority to commit further writes.
pub(super) fn strip_legacy_candidate_verifiers(
    conn: &mut rusqlite::Connection,
    lease_epoch: u64,
) -> Result<usize, KernelError> {
    const BATCH: usize = 256;
    let mut rewritten = 0;
    loop {
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(map_sqlite)?;
        check_fence(&tx, lease_epoch)?;
        let mut statement = tx
            .prepare(
                "SELECT candidate_id,redaction_metadata FROM candidates
                 WHERE substr(CAST(redaction_metadata AS TEXT),1,1)='{'
                 LIMIT ?1",
            )
            .map_err(map_sqlite)?;
        let batch = statement
            .query_map([i64::try_from(BATCH).unwrap_or(i64::MAX)], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
            })
            .map_err(map_sqlite)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(map_sqlite)?;
        drop(statement);
        if batch.is_empty() {
            tx.commit().map_err(map_sqlite)?;
            break;
        }
        for (candidate_id, metadata) in &batch {
            let detections = legacy_detections(metadata).unwrap_or_default();
            let replacement = serde_json::to_vec(&detections).map_err(|_| KernelError::Io)?;
            tx.execute_cached(
                "UPDATE candidates SET redaction_metadata=?1 WHERE candidate_id=?2",
                params![replacement, candidate_id],
            )
            .map_err(map_sqlite)?;
        }
        rewritten += batch.len();
        tx.commit().map_err(map_sqlite)?;
    }
    if rewritten > 0 {
        conn.pragma_update(None, "wal_checkpoint", "TRUNCATE")
            .map_err(map_sqlite)?;
    }
    Ok(rewritten)
}

/// A budget interrupt during the fence read is the caller's exhaustion, not a superseded writer;
/// every other read failure fails closed as `FenceLost`.
pub(super) fn check_fence(tx: &Connection, expected: u64) -> Result<(), KernelError> {
    let durable: i64 = tx
        .query_row_cached(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .map_err(|error| match map_sqlite(error) {
            KernelError::Deadline => KernelError::Deadline,
            _ => KernelError::FenceLost,
        })?;
    if u64::try_from(durable).ok() != Some(expected) {
        return Err(KernelError::FenceLost);
    }
    Ok(())
}

/// Without a length prefix, two different field splits would produce the same preimage.
fn operation_identity(intent: &RedactedIntent) -> String {
    let mut hash = Sha256::new();
    hash.update(b"eidnara-kernel-operation-v2\0");
    for component in [
        intent.producer.as_str(),
        intent.operation_key.as_str(),
        intent.request_digest.as_str(),
    ] {
        hash.update(
            u64::try_from(component.len())
                .unwrap_or(u64::MAX)
                .to_be_bytes(),
        );
        hash.update(component.as_bytes());
    }
    format!("{:x}", hash.finalize())
}

/// The caller holds the writer while settling an `Io` COMMIT failure, such as a failed log sync
/// or a full device. The returned mapper yields the refused COMMIT's own mapped error, whatever
/// the fence check or the settling write did; an error outside the `Io` class wrote no commit
/// frame and starts no settling transaction.
///
/// A COMMIT whose final log sync failed after its frames were written leaves those frames in the
/// log file past the log's index; a COMMIT whose log header sync failed after a log reset returns
/// before it writes any frame, and nothing of it can be recovered. From frames left past the
/// index, a reopen can recover the refused commit and the operation receipt that
/// `commit_prepared_with_writer` inserted in the refused transaction. The settling transaction
/// sets `user_version` to the value it already holds. SQLite writes page 1 for that statement
/// whatever the value, so the log gains one commit frame: within the same log generation it
/// replaces the refused commit's first frame and breaks the checksum chain behind it, and where
/// the settling transaction restarts the log, the rewritten header's new salts invalidate the
/// refused frames. The settling transaction preserves all reader-visible row values. It checks the
/// writer's fence first, and a fence that cannot be read or names another writer leaves the log
/// as it is.
///
/// What a reopen recovers stays best effort. Where the settling sync also fails, recovery ends at
/// the settling frame only while the page cache still holds that frame, as the test layer of
/// `tests/kernel_refused_commit.rs` keeps it; after power loss, or once a cache drops a page whose
/// write-back failed, nobody knows what the device holds. Within the same log generation, from the
/// moment the next commit writes a first frame equal byte for byte to the refused first frame
/// until it writes a later frame that differs or syncs, a process exit lets a reopen recover the
/// refused commit. If the settling frame write fails, if the settling write stops at its own sync
/// of the log's header before it writes any settling frame, or if the fence cannot be read, a
/// process exit before a later commit's final log sync may expose the refused commit on reopen; the
/// store then replays the recovered receipt when the caller resends the operation. When a later sync
/// passes, whether the device holds a page whose write-back failed at the refused commit's sync
/// stays unknown.
fn settle_refusal(
    writer: &mut Connection,
    lease_epoch: u64,
) -> impl FnOnce(rusqlite::Error) -> KernelError {
    move |error| {
        let error = map_sqlite(error);
        if matches!(error, KernelError::Io) {
            // A COMMIT that failed for another reason, such as memory, stays no storage refusal where the settling
            // write then meets a full device.
            let _ = super::commit_refusal::unnoted(|| rewrite_user_version(writer, lease_epoch));
        }
        error
    }
}

fn rewrite_user_version(writer: &mut Connection, lease_epoch: u64) -> Result<(), KernelError> {
    let tx = super::retention::begin_fenced_write(writer, lease_epoch)?;
    let user_version: i64 = tx
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(map_sqlite)?;
    tx.pragma_update(None, "user_version", user_version)
        .map_err(map_sqlite)?;
    tx.commit().map_err(map_sqlite)
}

/// [`commit_prepared_with_writer`] under the store's watch: every intent commit runs through here.
#[allow(clippy::too_many_arguments)]
fn commit_watched(
    writer: &mut Connection,
    store: &KernelStore,
    intent: RedactedIntent,
    refuse_remediated: bool,
    transaction_id: String,
    operation: impl FnOnce(&mut Envelope<'_>) -> Result<String, KernelError>,
    after_events: impl FnOnce() -> Result<(), KernelError>,
    stopped: Option<&dyn Fn() -> bool>,
) -> Result<CommitReceipt, KernelError> {
    store.watch_commit(|| {
        commit_prepared_with_writer(
            writer,
            store,
            intent,
            refuse_remediated,
            transaction_id,
            operation,
            after_events,
            stopped,
        )
    })
}

impl KernelStore {
    /// [`Self::tip_within_budget`] on the limited reader: the statement's wait at a busy SQLite lock ends at the
    /// budget's deadline or interrupt too, with [`KernelError::Deadline`], where the plain reader's busy wait
    /// runs its five seconds out. A lock that outlasts the reader's own busy timeout answers [`KernelError::Busy`].
    pub fn snapshot_tip_within_budget(
        &self,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<i64, KernelError> {
        self.read_snapshot_with(0, SnapshotReader::Limited(budget), |_, _| Ok(()))
            .map(|(tip, ())| tip)
    }
}

#[cfg(test)]
#[path = "changed_since_tests.rs"]
mod changed_since_tests;

#[cfg(test)]
mod tests {
    use super::{CommitIntent, PreparedIntent, commit_intent_with_writer, recorded_receipt};
    use rusqlite::TransactionBehavior;

    const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";

    fn intent(producer: &str, key: &str) -> CommitIntent {
        CommitIntent {
            producer: producer.to_string(),
            operation_key: key.to_string(),
            request_digest: "a".repeat(64),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        }
    }

    #[test]
    fn a_commit_result_repeating_a_reserved_receipt_is_redacted_like_any_result() {
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        let text = format!("result {SECRET}");
        let mut writer = store.lock_writer().unwrap();
        for (key, result) in [("same", text.clone()), ("other", format!("other {SECRET}"))] {
            let reserved =
                PreparedIntent::new(intent("eidnara-kernel/test", &format!("reserved-{key}")))
                    .unwrap();
            let receipt = commit_intent_with_writer(
                &mut writer,
                &store,
                PreparedIntent::new(intent("caller", key)).unwrap(),
                |envelope| {
                    envelope.record_reserved_receipt(&reserved, &text)?;
                    Ok(result.clone())
                },
                || Ok(()),
            )
            .unwrap();
            assert!(!receipt.result.contains(SECRET), "{key}");
            assert_eq!(
                receipt.result,
                crate::redaction::redact(&result).unwrap().text,
                "{key}"
            );
            let tx = writer
                .transaction_with_behavior(TransactionBehavior::Deferred)
                .unwrap();
            assert_eq!(
                recorded_receipt(&tx, &reserved).unwrap().unwrap().result,
                crate::redaction::redact(&text).unwrap().text,
                "{key}"
            );
            let detections: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM durable_text_redactions r
                     JOIN operation_receipts o ON o.receipt_id=r.owner_id
                     WHERE r.owner_kind='operation_receipt' AND o.commit_seq=?1",
                    [receipt.commit_seq],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(detections, 2, "{key}");
        }
    }

    /// The log counts a producer's commits in a key range up to the limit: a replayed commit and a commit whose operation fails add no entry, and a key outside the range or of another producer is left out.
    #[test]
    fn commits_are_counted_by_producer_and_key_range_up_to_a_limit() {
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        let budget = crate::applicability::EvalBudget::new(
            None,
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
        let count = |producer: &str, from: &str, to: &str, limit: usize| {
            store
                .commit_count_in_key_range_within_budget(&budget, producer, (from, to), limit)
                .unwrap()
        };
        assert_eq!(count("writer", "p:7:", "p:7;", 9), 0);
        for key in ["p:7:a", "p:7:b", "p:7:c", "p:8:a", "q:7:a"] {
            let receipt = store.commit(intent("writer", key), |_| Ok(String::new()));
            assert!(!receipt.unwrap().replayed, "{key}");
        }
        store
            .commit(intent("other", "p:7:d"), |_| Ok(String::new()))
            .unwrap();
        assert!(
            store
                .commit(intent("writer", "p:7:a"), |_| Ok(String::new()))
                .unwrap()
                .replayed
        );
        let refused = store.commit(intent("writer", "p:7:e"), |_| {
            Err(crate::KernelError::Conflict)
        });
        assert!(refused.is_err());
        assert_eq!(count("writer", "p:7:", "p:7;", 9), 3);
        assert_eq!(
            count("writer", "p:7:", "p:7;", 2),
            2,
            "the limit bounds the count"
        );
        assert_eq!(count("writer", "p:8:", "p:8;", 9), 1);
        assert_eq!(count("other", "p:7:", "p:7;", 9), 1);
    }

    /// The commit-count read and the lineage read end with `Deadline` under a budget whose interrupt is raised and under one whose deadline has passed, and answer under a budget with neither.
    #[test]
    fn the_budgeted_log_and_lineage_reads_end_at_a_spent_budget() {
        use crate::applicability::EvalBudget;
        use std::sync::Arc;
        use std::sync::atomic::AtomicBool;
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        store
            .commit(intent("writer", "p:7:a"), |_| Ok(String::new()))
            .unwrap();
        let read = |budget: &EvalBudget| {
            (
                store.commit_count_in_key_range_within_budget(
                    budget,
                    "writer",
                    ("p:7:", "p:7;"),
                    9,
                ),
                store
                    .newest_decisions_on_lineage_within_budget(budget, "capture", "lineage")
                    .map(|(tip, rows)| (tip, rows.len())),
            )
        };
        let raised = EvalBudget::new(None, Arc::new(AtomicBool::new(true)));
        let elapsed = EvalBudget::new(
            Some(std::time::Instant::now() - std::time::Duration::from_millis(1)),
            Arc::new(AtomicBool::new(false)),
        );
        for spent in [&raised, &elapsed] {
            assert_eq!(
                read(spent),
                (
                    Err(crate::KernelError::Deadline),
                    Err(crate::KernelError::Deadline)
                )
            );
        }
        let open = EvalBudget::new(None, Arc::new(AtomicBool::new(false)));
        assert_eq!(read(&open), (Ok(1), Ok((1, 0))));
    }

    /// A rekeyed intent names the operation identity, producer, actor, and cause of the intent built with that key and digest, and refuses what [`PreparedIntent::new`] refuses in those two fields.
    #[test]
    fn a_rekeyed_intent_is_the_intent_built_with_its_key() {
        let template = PreparedIntent::new(intent("eidnara-kernel/test", "first")).unwrap();
        let rekeyed = template.rekeyed("second", "b".repeat(64)).unwrap();
        let built = PreparedIntent::new(CommitIntent {
            request_digest: "b".repeat(64),
            ..intent("eidnara-kernel/test", "second")
        })
        .unwrap();
        assert_eq!(
            super::operation_identity(&rekeyed.0),
            super::operation_identity(&built.0)
        );
        assert_eq!(
            (
                &rekeyed.0.producer,
                &rekeyed.0.operation_key,
                &rekeyed.0.request_digest,
                &rekeyed.0.actor.text,
                &rekeyed.0.cause.text
            ),
            (
                &built.0.producer,
                &built.0.operation_key,
                &built.0.request_digest,
                &built.0.actor.text,
                &built.0.cause.text
            )
        );
        for (key, digest) in [
            ("", "b".repeat(64)),
            (" \t", "b".repeat(64)),
            (SECRET, "b".repeat(64)),
            ("key", "B".repeat(64)),
            ("key", "b".repeat(63)),
        ] {
            assert_eq!(
                template.rekeyed(key, digest.clone()).err(),
                Some(crate::KernelError::InvalidInput),
                "{key:?} {digest}"
            );
        }
    }

    #[test]
    fn prefix_upper_bound_brackets_exactly_the_prefixed_ids() {
        let bound = super::prefix_upper_bound("srcdesc:ab:");
        assert_eq!(bound, "srcdesc:ab;");
        for inside in ["srcdesc:ab:", "srcdesc:ab:1", "srcdesc:ab:\u{10ffff}"] {
            assert!(
                inside >= "srcdesc:ab:" && inside < bound.as_str(),
                "{inside}"
            );
        }
        for outside in ["srcdesc:ab", "srcdesc:ab;", "srcdesc:ac:", "srcdesc:aa:9"] {
            assert!(
                !(outside >= "srcdesc:ab:" && outside < bound.as_str()),
                "{outside}"
            );
        }
    }

    fn refusal(code: std::ffi::c_int) -> rusqlite::Error {
        rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None)
    }

    fn log_of(store: &crate::KernelStore) -> Vec<u8> {
        let mut log = store.db_path.clone().into_os_string();
        log.push("-wal");
        std::fs::read(log).unwrap()
    }

    /// A superseded writer preserves the log after an `Io` refusal, and the fence's own writer
    /// appends its settling frame; both return the refusal's `Io`.
    #[test]
    fn a_refusal_settles_the_log_only_under_the_writers_own_fence() {
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        let failed_sync = || refusal(rusqlite::ffi::SQLITE_IOERR_FSYNC);
        let mut writer = store.lock_writer().unwrap();
        let successor = store.lease_epoch() + 1;
        writer
            .execute(
                "UPDATE writer_fence SET writer_epoch=?1 WHERE id=0",
                [i64::try_from(successor).unwrap()],
            )
            .unwrap();
        let before = log_of(&store);

        let stale = super::settle_refusal(&mut writer, store.lease_epoch())(failed_sync());
        assert!(matches!(stale, crate::KernelError::Io), "{stale:?}");
        assert!(
            log_of(&store) == before,
            "a superseded writer preserves the log"
        );
        let current = super::settle_refusal(&mut writer, successor)(failed_sync());
        assert!(matches!(current, crate::KernelError::Io), "{current:?}");
        let settled = log_of(&store);
        assert!(
            settled.len() > before.len() && settled.starts_with(&before),
            "the fence's own writer appends its settling frame"
        );
    }

    /// A successor stamps its epoch while the settling transaction waits for the write lock. The
    /// fence is read behind that lock, so the superseded writer leaves the log as the successor's
    /// commit left it.
    #[test]
    fn a_refusal_reads_the_fence_behind_the_write_lock() {
        use std::cell::RefCell;
        thread_local! {
            static SUCCESSOR: RefCell<Option<rusqlite::Connection>> = const { RefCell::new(None) };
            static STAMPED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        }
        fn stamp(_: i32) -> bool {
            let Some(successor) = SUCCESSOR.take() else {
                return false;
            };
            successor.execute_batch("COMMIT").unwrap();
            let log = format!("{}-wal", successor.path().unwrap());
            STAMPED.set(std::fs::read(log).unwrap());
            true
        }
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        let mut writer = store.lock_writer().unwrap();
        let successor = rusqlite::Connection::open(&store.db_path).unwrap();
        successor
            .execute_batch(
                "BEGIN IMMEDIATE; UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
            )
            .unwrap();
        SUCCESSOR.set(Some(successor));
        writer.busy_handler(Some(stamp)).unwrap();

        let stale = super::settle_refusal(&mut writer, store.lease_epoch())(refusal(
            rusqlite::ffi::SQLITE_IOERR_FSYNC,
        ));
        assert_eq!(stale, crate::KernelError::Io);
        let stamped = STAMPED.take();
        assert!(!stamped.is_empty(), "the successor stamped its epoch");
        assert!(
            log_of(&store) == stamped,
            "a writer superseded while it waits for the lock preserves the log"
        );
    }

    /// The settling helper, handed a constructed error of the kernel's `Io` class (a failed sync,
    /// a full device, an allocation failure), appends a settling frame to a healthy log; handed
    /// one of another class, it leaves the log as it was. Each call returns the error's own class.
    /// No COMMIT is refused and no device is full here.
    #[test]
    fn a_refusal_settles_the_log_for_the_io_class_alone() {
        use crate::KernelError::{Busy, Conflict, Deadline, Io};
        use rusqlite::ffi;
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        let mut writer = store.lock_writer().unwrap();
        for (code, class, settles) in [
            (ffi::SQLITE_IOERR_FSYNC, Io, true),
            (ffi::SQLITE_FULL, Io, true),
            (ffi::SQLITE_NOMEM, Io, true),
            (ffi::SQLITE_BUSY, Busy, false),
            (ffi::SQLITE_LOCKED, Busy, false),
            (ffi::SQLITE_CONSTRAINT, Conflict, false),
            (ffi::SQLITE_INTERRUPT, Deadline, false),
        ] {
            let before = log_of(&store);
            let mapped = super::settle_refusal(&mut writer, store.lease_epoch())(refusal(code));
            assert_eq!(mapped, class, "{code}");
            let after = log_of(&store);
            assert!(after.starts_with(&before), "{code}");
            assert_eq!(after.len() > before.len(), settles, "{code}");
        }
    }

    /// A COMMIT that failed for memory stays no storage refusal where the settling transaction then meets a full
    /// device: here its fence's read, through a view that stands in front of the table. A settling write whose error is
    /// noted fails here.
    #[test]
    fn a_storage_error_of_the_settling_write_alone_is_no_refusal_for_storage() {
        use rusqlite::{ffi, functions::FunctionFlags};
        use std::sync::atomic::{AtomicBool, Ordering};
        static MET: AtomicBool = AtomicBool::new(false);
        let directory = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(directory.path()).unwrap();
        let mut writer = store.lock_writer().unwrap();
        writer
            .create_scalar_function("full_device", 0, FunctionFlags::SQLITE_UTF8, |_| {
                MET.store(true, Ordering::SeqCst);
                Err::<i64, _>(refusal(ffi::SQLITE_FULL))
            })
            .unwrap();
        writer
            .execute_batch(
                "CREATE TEMP VIEW writer_fence AS SELECT 0 AS id, full_device() AS writer_epoch",
            )
            .unwrap();
        let refused = store.watch_commit(|| {
            let settle = super::settle_refusal(&mut writer, store.lease_epoch());
            Err(settle(refusal(ffi::SQLITE_NOMEM)))
        });
        assert_eq!(refused.map(|_| ()), Err(crate::KernelError::Io));
        assert!(
            MET.load(Ordering::SeqCst),
            "the settling write met the device"
        );
        assert_eq!(store.refused_commits(), None);
    }

    /// Each of the two alignment reads of an intent commit notes a storage error it meets. Views whose columns fail
    /// stand in for the tables, so this holds the two mappings and no whole commit.
    #[test]
    fn a_storage_error_of_either_alignment_read_is_noted() {
        use crate::commit_refusal::StorageRefusal;
        use rusqlite::{Transaction, ffi, functions::FunctionFlags};
        type Read = fn(&Transaction<'_>) -> Result<(), crate::KernelError>;
        let connection = rusqlite::Connection::open_in_memory().unwrap();
        connection
            .create_scalar_function("io_failure", 0, FunctionFlags::SQLITE_UTF8, |_| {
                Err::<i64, _>(refusal(ffi::SQLITE_IOERR_READ))
            })
            .unwrap();
        connection
            .execute_batch(
                "CREATE TEMP VIEW commit_log AS SELECT io_failure() AS commit_seq;
                 CREATE TEMP VIEW change_event AS SELECT io_failure() AS commit_seq,
                     io_failure() AS change_kind, io_failure() AS object_id;
                 CREATE TABLE observations(observation_id, object_id);
                 CREATE TABLE observation_dependencies(observation_id, dependency_kind);",
            )
            .unwrap();
        let reads: [Read; 2] = [
            |tx| super::commit_affects_alignment(tx, 1).map(|_| ()),
            |tx| crate::slice::rebuild_alignment_tx(tx).map(|_| ()),
        ];
        for read in reads {
            let directory = tempfile::tempdir().unwrap();
            let store = crate::KernelStore::open(directory.path()).unwrap();
            let tx = connection.unchecked_transaction().unwrap();
            let refused = store.watch_commit(|| Err(read(&tx).unwrap_err()));
            assert_eq!(refused.map(|_| ()), Err(crate::KernelError::Io));
            let noted = store.refused_commits().map(|run| run.cause);
            assert_eq!(noted, Some(StorageRefusal::IoError));
        }
    }
}
