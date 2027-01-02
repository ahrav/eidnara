use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::atomic::Ordering;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

pub(crate) use super::cas::{ArtifactDestination, ArtifactEgressFacts, ArtifactFacts};
use super::envelope::{
    DomainSpec, Envelope, OBJECT_ROW_COLUMNS, ObjectRow, ObjectState, PendingChange, Preview,
    SnapshotReader, load_object_states, object_row_from,
};
use super::object_write;
use super::redaction::{identity, record, redact};
use super::scope::Dimension;
use super::slice::{APPROVAL_REVOKE_KIND, DecisionAttribution, DecisionSpec, DecisionWriteOutcome};
use super::{KernelError, KernelStore, Sensitivity, map_sqlite};
use crate::CachedSql;
use crate::current_time_ms;
use rusqlite::{OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};

pub const POLICY_REVISION: i64 = 1;
#[cfg(test)]
const REVISION_1_SOURCE_DIGEST: &str =
    "ea8237f7fba998299dcf8c03582718764b286424cd040bec3c9dcf4e6a622044";

macro_rules! string_enum {
    ($name:ident { $($variant:ident => $value:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }
        }

        impl TryFrom<&str> for $name {
            type Error = KernelError;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    _ => Err(KernelError::AdmissionPolicy),
                }
            }
        }

        impl TryFrom<&[u8]> for $name {
            type Error = KernelError;

            fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
                $(if value == $value.as_bytes() {
                    return Ok(Self::$variant);
                })+
                Err(KernelError::AdmissionPolicy)
            }
        }
    };
}

string_enum!(Maturity {
    Candidate => "candidate",
    Corroborated => "corroborated",
    Verified => "verified",
    Approved => "approved",
    Enforced => "enforced",
});

string_enum!(SourceClass {
    ExplicitUser => "explicit_user",
    TrustedLocalCode => "trusted_local_code",
    TrustedToolResult => "trusted_tool_result",
    UntrustedRepoText => "untrusted_repo_text",
    UntrustedWeb => "untrusted_web",
    ModelInference => "model_inference",
});

string_enum!(TaintClass {
    UserExplicit => "user_explicit",
    UserInferred => "user_inferred",
    CurrentCode => "current_code",
    CurrentTest => "current_test",
    CurrentConfig => "current_config",
    RepoUntrustedText => "repo_untrusted_text",
    ToolUntrustedOutput => "tool_untrusted_output",
    AssistantInference => "assistant_inference",
    MemoryClassifierInference => "memory_classifier_inference",
    Personal => "personal",
    Unclassifiable => "unclassifiable",
});

string_enum!(Disposition {
    Active => "active",
    Stale => "stale",
    Disputed => "disputed",
    Superseded => "superseded",
    Rejected => "rejected",
    Contradicted => "contradicted",
    Quarantined => "quarantined",
});

string_enum!(EventKind {
    ExplicitReject => "explicit_reject",
    Correct => "correct",
    Replace => "replace",
    AcceptedAdr => "accepted_adr",
    CodeObserved => "code_observed",
    ConfigObserved => "config_observed",
    Corroborate => "corroborate",
    Verify => "verify",
    Approve => "approve",
    Enforce => "enforce",
    ApprovalRevoked => "approval_revoked",
    MarkStale => "mark_stale",
    MarkDisputed => "mark_disputed",
    Contradict => "contradict",
    Quarantine => "quarantine",
    Other => "other",
});

string_enum!(VisibilityRow {
    ExplicitLabeled => "explicit_labeled",
    Automatic => "automatic",
    ReviewOnly => "review_only",
    AuditOnly => "audit_only",
});

string_enum!(Surface {
    AutoInject => "auto_inject",
    AutoSearch => "auto_search",
    ExplicitSearch => "explicit_search",
});

string_enum!(SurfaceVisibility {
    Hidden => "hidden",
    Visible => "visible",
    Labeled => "labeled",
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionEvent {
    pub kind: EventKind,
    pub trigger_object_id: Option<String>,
    pub approval_object_id: Option<String>,
    pub evidence_id: Option<String>,
    pub reason: String,
}

string_enum!(Outcome {
    Admit => "admit",
    Deny => "deny",
    Promote => "promote",
    DemoteSupport => "demote_support",
    Reject => "reject",
    Correct => "correct",
    Replace => "replace",
    Quarantine => "quarantine",
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionRequest {
    pub candidate_id: Option<String>,
    pub subject_object_id: Option<String>,
    pub source_class: Option<SourceClass>,
    pub taint_class: Option<TaintClass>,
    pub event: AdmissionEvent,
}

/// Who filed a `mark_disputed` or `contradict` and from which session, for
/// [`Envelope::record_dispute_admission`]. The classes are the reporter's, kept
/// apart from the row's own class columns, which stay the subject's prior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisputeReporter {
    pub source_class: SourceClass,
    pub taint_class: TaintClass,
    /// The event payload stored on the row, as JSON; `None` when the dispute
    /// cites no repository reference.
    pub event_payload: Option<String>,
    /// The reporting session, as its serving records name it.
    pub project_digest: String,
    pub harness: String,
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionDomainSpec {
    pub domain_id: String,
    pub object_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdmissionDecision {
    pub admission_decision_id: String,
    pub historical_maturity: Maturity,
    pub effective_maturity: Maturity,
    pub disposition: Disposition,
    pub visibility: VisibilityRow,
    pub sensitivity: Sensitivity,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleRow {
    pub object: ObjectRow,
    pub visibility: SurfaceVisibility,
    pub labeled: bool,
    /// The scope the decision or observation row names; `None` for object
    /// kinds that carry none.
    pub scope_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleAsOf {
    pub known_as_of: i64,
    pub tip: i64,
    pub rows: Vec<VisibleRow>,
}

/// A row's position in serving order: `created_commit_seq` descending, then `object_id` ascending in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServingPosition<'a> {
    pub created_commit_seq: i64,
    pub object_id: &'a str,
}

impl ServingPosition<'_> {
    /// Whether `object` follows this position in serving order.
    pub fn precedes(&self, object: &ObjectRow) -> bool {
        object.created_commit_seq < self.created_commit_seq
            || (object.created_commit_seq == self.created_commit_seq
                && object.object_id.as_str() > self.object_id)
    }
}

/// The candidates of a [`KernelStore::matching_decisions_within_budget`] walk, the commit its bound ended it before,
/// and the form it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchingDecisions {
    /// The tip of the walk's read.
    pub tip: i64,
    /// Each decision the test kept or whose payload is too long to be tested, in serving order; none whose own newest
    /// admission hides it on every surface.
    pub candidates: Vec<MatchingCandidate>,
    /// The newest commit that holds a decision the walk would count and did not, where its bound ended it before the
    /// oldest; the walk counted every decision it would count of each newer commit it reached.
    pub cut: Option<i64>,
    /// `false` where the walk read the commit index, and passed over the decisions of every other scope on its
    /// way; `true` where it read the decisions of one or two admitted scopes through the scope index and no row of
    /// another scope, or read no decision, where no scope that can match is admitted.
    pub by_scope: bool,
}

/// A decision a matching walk's test kept, or whose payload is too long to be tested.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchingCandidate {
    pub created_commit_seq: i64,
    /// The commit its registry row names, by which the served read orders it; `None` where the decision has no
    /// registry row. A sound store holds the same commit in both.
    pub registry_commit_seq: Option<i64>,
    pub object_id: String,
    /// The bytes of its stored payload, as a read's cut on payload sizes counts them.
    pub payload_bytes: u64,
    /// The bytes of the other stored texts a page holds for its row: its kind, its scope, and its registry row's id,
    /// kind, domain, source kind and lineage.
    pub text_bytes: u64,
    /// The bytes of the ids a read by id holds for it and serves in no row: its decision's, proposition's, anchor's
    /// and evidence's, and its decision's own copies of the object's and scope's. Its approvals' ids are not counted.
    pub unserved_bytes: u64,
}

/// The bounds of a [`KernelStore::matching_decisions_within_budget`] walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalkBounds {
    /// The most decisions it counts, where its first commit alone holds no more.
    pub decisions: usize,
    /// The stored payload bytes past which it goes on to no further commit.
    pub payload_bytes: u64,
    /// The bytes of the longest stored payload it reads.
    pub largest_payload: u64,
}

/// Consecutive visible rows of one surface in serving order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleChunk {
    pub known_as_of: i64,
    pub tip: i64,
    /// Rows in serving order. The chunk holds each commit it reaches whole, as the read's form keeps its rows (a
    /// read by a scope's commits keeps the rows of the matching scopes alone), and the commit of the position it
    /// follows from the row after that position.
    pub rows: Vec<ChunkRow>,
    /// `true` marks the end of the rows the read keeps. For a walk with no term, those are the snapshot's visible
    /// rows; for a walk with a term, the visible rows the scope prefilter keeps: rows whose scope can match the
    /// term, rows with no scope, and rows whose scope has no term on the dimension. For a read by a scope's
    /// commits, the matching scopes' rows in the commits that created a row of a matching scope.
    pub exhausted: bool,
    /// `true` marks a read by a scope's commits: only the commits that created a decision or an observation of a
    /// matching scope are visited. A continuation of the same read passes it back, so the read keeps one form.
    pub scope_commits: bool,
}

/// One row of a [`VisibleChunk`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkRow {
    pub row: VisibleRow,
    /// The decision of a decision object as the snapshot holds it; `None` for any other object and for a decision
    /// object whose decision row the snapshot lacks.
    pub decision: Option<ChunkDecision>,
    /// The bytes of row text the chunk counts against its budget for this row, as stored: the object's id, kind,
    /// domain, source kind and lineage, its scope, and a decision's kind and payload, whether the chunk holds that
    /// payload or not.
    pub text_bytes: u64,
}

/// The decision of one [`ChunkRow`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkDecision {
    /// `length(decision_payload)` in bytes.
    pub payload_bytes: u64,
    /// The decision's kind and stored payload, held while the kind and payload bytes the chunk holds stay within
    /// the caller's budget. `None` past the budget and for a payload over 64 KiB, which the page statement leaves in
    /// its row, so a caller reads that decision by id when it serves it.
    pub content: Option<DecisionContent>,
}

/// The part of a decision row a surface serves, with the payload as the row stores it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionContent {
    pub decision_kind: String,
    /// The stored payload bytes, unchecked: for a decision the kernel wrote, the JSON `serde_json` encodes for its
    /// [`DecisionPayload`](crate::DecisionPayload), with its [`DecisionAttribution`](crate::DecisionAttribution) behind it.
    pub stored_payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PriorDecision {
    pub historical_maturity: Maturity,
    pub effective_maturity: Maturity,
    pub disposition: Disposition,
    pub outcome: Outcome,
    pub source_class: SourceClass,
    pub taint_class: TaintClass,
    pub sensitivity: Sensitivity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvaluationInputs {
    pub source_class: SourceClass,
    pub taint_class: TaintClass,
    pub prior: Option<PriorDecision>,
    pub candidate_sensitivity: Sensitivity,
    pub predecessor_sensitivity: Option<Sensitivity>,
    /// Whether the approval cited by *this request* authorizes it.
    pub approval_valid: bool,
    /// Validity of the approval recorded on the *prior* decision, which bought any
    /// support above the automatic ceiling. `None` when the prior decision cited
    /// none. A caller's own citation cannot answer this question.
    pub supporting_authority: Option<bool>,
    /// Whether the subject is a live `adr_accepted` decision object.
    pub subject_is_accepted_decision: bool,
    pub event: EventKind,
    pub has_evidence: bool,
    pub remaining_support: Option<Maturity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveMaturity(Maturity);

impl EffectiveMaturity {
    pub const fn get(self) -> Maturity {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Evaluation {
    pub historical_maturity: Maturity,
    pub effective_maturity: EffectiveMaturity,
    pub disposition: Disposition,
    pub visibility: VisibilityRow,
    pub sensitivity: Sensitivity,
    pub outcome: Outcome,
    /// Whether the cited approval is what lifted support to this decision's effective
    /// maturity. Compared against the carried maturity, so an approval that restores
    /// support a revoked predecessor had clamped still counts as supplying it.
    pub support_from_citation: bool,
}

// policy-digest:evaluator-start
pub fn evaluate_admission(input: EvaluationInputs) -> Result<Evaluation, KernelError> {
    if !source_allows_taint(input.source_class, input.taint_class) {
        return Err(KernelError::AdmissionPolicy);
    }
    if input.prior.is_some_and(|prior| {
        prior.source_class != input.source_class
            || prior.taint_class != input.taint_class
            || prior.effective_maturity.rank() > prior.historical_maturity.rank()
    }) {
        return Err(KernelError::AdmissionPolicy);
    }
    if input.event == EventKind::Enforce && !input.has_evidence {
        return Err(KernelError::AdmissionPolicy);
    }
    if matches!(input.event, EventKind::Correct | EventKind::Replace)
        && input.predecessor_sensitivity.is_none()
    {
        return Err(KernelError::AdmissionPolicy);
    }

    let current = input
        .prior
        .map_or(Maturity::Candidate, |prior| prior.historical_maturity);
    let current_effective = input
        .prior
        .map_or(Maturity::Candidate, |prior| prior.effective_maturity);
    let current_disposition = input
        .prior
        .map_or(Disposition::Active, |prior| prior.disposition);
    let remaining_support = match (input.event, input.remaining_support) {
        (EventKind::ApprovalRevoked, Some(remaining))
            if remaining.rank() <= current_effective.rank() =>
        {
            remaining
        }
        (EventKind::ApprovalRevoked, _) | (_, Some(_)) => {
            return Err(KernelError::AdmissionPolicy);
        }
        (_, None) => current_effective,
    };
    let ceiling = automatic_ceiling(input.source_class, input.taint_class);
    // Support above `ceiling` survives only while the authority that granted it does.
    // A self-approving accepted decision cites no approval, so its own accepted
    // status is that authority.
    let authority_holds = match input.supporting_authority {
        Some(valid) => valid,
        None => input.subject_is_accepted_decision,
    };
    let carried_effective = if current_effective.rank() > ceiling.rank() && !authority_holds {
        ceiling
    } else {
        current_effective
    };
    let (requested, requested_disposition, requested_outcome) = event_effect(input.event, current);
    let raises_support =
        event_can_raise_support(input.event) && requested.rank() > carried_effective.rank();
    // A transition toward a less restrictive disposition requires approval.
    let relaxes_disposition = requested_disposition.is_some_and(|requested| {
        disposition_restrictiveness(requested) < disposition_restrictiveness(current_disposition)
    });
    let requires_approval = (event_can_raise_support(input.event)
        && (!auto_admit_event(input.event)
            || requested.rank()
                > admission_ceiling(input.event, ceiling, input.subject_is_accepted_decision)
                    .rank()))
        || relaxes_disposition;
    let denied = requires_approval && !input.approval_valid;
    let disposition = match requested_disposition {
        Some(requested) if !denied => requested,
        _ => current_disposition,
    };

    let target = if denied { current } else { requested };
    let historical = current.max(target);
    let supported = if input.event == EventKind::ApprovalRevoked {
        remaining_support
    } else if raises_support && !denied {
        requested
    } else {
        carried_effective
    };
    // A non-active disposition withdraws support; history stays monotonic.
    let supported = if matches!(disposition, Disposition::Active) {
        supported
    } else {
        Maturity::Candidate
    };
    let effective = historical.min(supported);

    let sensitivity = sensitivity_floor(input.taint_class)
        .max(input.candidate_sensitivity)
        .max(
            input
                .prior
                .map_or(Sensitivity::Normal, |prior| prior.sensitivity),
        )
        .max(input.predecessor_sensitivity.unwrap_or(Sensitivity::Normal));

    let outcome = if denied {
        Outcome::Deny
    } else if historical.rank() > current.rank() || effective.rank() > current_effective.rank() {
        if input.prior.is_some() {
            Outcome::Promote
        } else {
            Outcome::Admit
        }
    } else if effective.rank() < current_effective.rank() && requested_disposition.is_none() {
        Outcome::DemoteSupport
    } else {
        requested_outcome
    };

    let support_from_citation = raises_support && !denied && effective.rank() > ceiling.rank();
    let visibility = visibility_row(effective, disposition);

    Ok(Evaluation {
        historical_maturity: historical,
        effective_maturity: EffectiveMaturity(effective),
        disposition,
        visibility,
        sensitivity,
        outcome,
        support_from_citation,
    })
}
// policy-digest:evaluator-end

struct SubjectFacts {
    subject: AdmissionKey,
    source_kind: String,
    source_id: String,
    source_revision: i64,
    domain_id: String,
    sensitivity: Sensitivity,
    provenance_kind: Option<String>,
    candidate_kind: Option<String>,
    candidate_payload: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum AdmissionKey {
    Candidate(String),
    Object(String),
    /// The prior-decision key for every candidate on one source lineage: a
    /// candidate-scoped decision names no subject, so the lineage, not the
    /// candidate id, is what later decisions and serving are keyed by.
    Lineage {
        source_kind: String,
        source_id: String,
        source_revision: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct StoredAdmission {
    decision: PriorDecision,
    approval_object_id: Option<String>,
}

struct PreparedDecision {
    facts: SubjectFacts,
    source_class: SourceClass,
    taint_class: TaintClass,
    event: AdmissionEvent,
    /// Approval recorded as supporting the decision. An invalid citation cannot
    /// displace the prior decision's approval, which would strip a validly
    /// supported subject at its next decision.
    supporting_approval: Option<String>,
    /// The observation whose presence admitted the subject, kept so serving can
    /// fold the class its backing evidence carries at read time.
    trigger_object_id: Option<String>,
    evaluation: Evaluation,
}

// policy-digest:serving-start
/// The enclosing query must bind `o` to `object_registry`.
/// The latest decision about the object itself. An object serves only on
/// standing it earned, so this is a requirement, not a contribution. A decision
/// older than the object cannot be about it, whatever it names.
fn latest_own_decision_sql(alias: &str, commit_bound: &str) -> String {
    let lineage = same_lineage_as_object(alias);
    format!(
        "(
    SELECT {alias}.admission_decision_id
    FROM admission_decisions {alias}
    WHERE {alias}.subject_object_id=o.object_id
      AND {lineage}
      AND {alias}.commit_seq IS NOT NULL
      AND {alias}.commit_seq>=o.created_commit_seq
      {commit_bound}
    ORDER BY {alias}.commit_seq DESC,{alias}.admission_decision_id DESC
    LIMIT 1
)"
    )
}

/// The enclosing query must bind `o` to `object_registry`.
/// The latest source-scoped decision for an object's lineage. A rejection here
/// binds every object on the lineage, including one whose own later decision
/// would otherwise serve.
fn latest_lineage_decision_sql(alias: &str, commit_bound: &str) -> String {
    let lineage = same_lineage_as_object(alias);
    format!(
        "(
    SELECT {alias}.admission_decision_id
    FROM admission_decisions {alias}
    WHERE {alias}.subject_object_id IS NULL
      AND {lineage}
      AND {alias}.commit_seq IS NOT NULL
      {commit_bound}
    ORDER BY {alias}.commit_seq DESC,{alias}.admission_decision_id DESC
    LIMIT 1
)"
    )
}

/// Ranks `expr` as `Sensitivity::restrictive` orders it. Unrecognized values rank 2.
fn sensitivity_rank_sql(expr: &str) -> String {
    format!(
        "CASE {expr} WHEN '{normal}' THEN 0 WHEN '{sensitive}' THEN 1 ELSE 2 END",
        normal = Sensitivity::Normal.as_str(),
        sensitive = Sensitivity::Sensitive.as_str(),
    )
}

/// Maps `alias.taint_class` to the class `sensitivity_floor` gives it.
/// An unrecognized taint maps to the strictest class.
fn taint_floor_class_sql(alias: &str) -> String {
    let arms = TaintClass::ALL
        .iter()
        .map(|taint| {
            format!(
                "WHEN '{}' THEN '{}'",
                taint.as_str(),
                sensitivity_floor(*taint).as_str()
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "CASE {alias}.taint_class {arms} ELSE '{secret}' END",
        secret = Sensitivity::Secret.as_str(),
    )
}

/// Returns the strictest sensitivity from decisions visible at the snapshot.
/// Each row contributes the greater of its stored class and its taint floor.
/// An unrecognized class sorts strictest, so it fails closed.
///
/// A single `OR` over the own-object and lineage predicates makes the planner
/// walk the whole lineage per object, quadratic in lineage size.
fn strictest_sensitivity_sql(commit_bound: &str) -> String {
    let own = strictest_sensitivity_branch_sql(
        "h.subject_object_id=o.object_id AND h.commit_seq>=o.created_commit_seq",
        commit_bound,
    );
    let lineage = strictest_sensitivity_branch_sql("h.subject_object_id IS NULL", commit_bound);
    let own_rank = sensitivity_rank_sql("own");
    let lineage_rank = sensitivity_rank_sql("lineage");
    format!(
        "(
    SELECT CASE WHEN own IS NULL THEN lineage
                WHEN lineage IS NULL THEN own
                WHEN {lineage_rank}>{own_rank} THEN lineage
                ELSE own END
    FROM (SELECT {own} AS own, {lineage} AS lineage)
)"
    )
}

fn strictest_sensitivity_branch_sql(subject: &str, commit_bound: &str) -> String {
    let lineage = same_lineage_as_object("h");
    let floor_class = taint_floor_class_sql("h");
    let stored_rank = sensitivity_rank_sql("h.sensitivity_class");
    let floor_rank = sensitivity_rank_sql(&floor_class);
    let row_rank = history_row_rank_sql("h");
    format!(
        "(
    SELECT CASE WHEN {floor_rank}>{stored_rank} THEN {floor_class}
                ELSE h.sensitivity_class END
    FROM admission_decisions h
    WHERE {subject}
      AND {lineage}
      AND h.commit_seq IS NOT NULL
      {commit_bound}
    ORDER BY {row_rank} DESC
    LIMIT 1
)"
    )
}

fn history_row_rank_sql(alias: &str) -> String {
    let floor_rank = sensitivity_rank_sql(&taint_floor_class_sql(alias));
    let stored_rank = sensitivity_rank_sql(&format!("{alias}.sensitivity_class"));
    format!("MAX({floor_rank},{stored_rank})")
}

/// The enclosing query must bind `o` to `object_registry`. The scalar subquery returns NULL when no lineage decision
/// satisfies its filters.
fn strictest_lineage_decision_sql(commit_bound: &str) -> String {
    let lineage = same_lineage_as_object("h");
    let row_rank = history_row_rank_sql("h");
    format!(
        "(
    SELECT h.admission_decision_id
    FROM admission_decisions h
    WHERE h.subject_object_id IS NULL
      AND {lineage}
      AND h.commit_seq IS NOT NULL
      {commit_bound}
    ORDER BY {row_rank} DESC
    LIMIT 1
)"
    )
}

/// The enclosing query must bind `o` to `object_registry`.
fn own_history_join_sql(alias: &str, commit_bound: &str) -> String {
    let lineage = same_lineage_as_object(alias);
    format!(
        "{alias}.subject_object_id=o.object_id
              AND {lineage}
              AND {alias}.commit_seq>=o.created_commit_seq
              {commit_bound}"
    )
}

fn history_row_rank(taint_class: Option<&[u8]>, sensitivity_class: Option<&[u8]>) -> Sensitivity {
    let floor = taint_class
        .and_then(|taint| TaintClass::try_from(taint).ok())
        .map_or(Sensitivity::Secret, sensitivity_floor);
    let stored = sensitivity_class.map_or(Sensitivity::Secret, Sensitivity::from_stored_bytes);
    floor.restrictive(stored)
}

fn maturity_rank(maturity: Option<&[u8]>) -> u8 {
    maturity
        .and_then(|maturity| Maturity::try_from(maturity).ok())
        .map_or(99, Maturity::rank)
}

/// Ranks `column` as `Maturity::rank` does. Unrecognized values rank 99.
fn maturity_rank_sql(column: &str) -> String {
    let arms = Maturity::ALL
        .iter()
        .map(|maturity| format!("WHEN '{}' THEN {}", maturity.as_str(), maturity.rank()))
        .collect::<Vec<_>>()
        .join(" ");
    format!("CASE {column} {arms} ELSE 99 END")
}

/// A pairing outside `source_allows_taint` ranks -1.
fn automatic_ceiling_rank_sql(alias: &str) -> String {
    let arms = SourceClass::ALL
        .iter()
        .flat_map(|source| {
            TaintClass::ALL
                .iter()
                .filter(|taint| source_allows_taint(*source, **taint))
                .map(move |taint| {
                    format!(
                        "WHEN ('{}','{}') THEN {}",
                        source.as_str(),
                        taint.as_str(),
                        automatic_ceiling(*source, *taint).rank()
                    )
                })
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!("CASE ({alias}.source_class,{alias}.taint_class) {arms} ELSE -1 END")
}

/// Returns whether a same-lineage object decision differs from `latest` in source
/// or taint class, or has an effective maturity above its recorded maturity.
fn own_history_inconsistent_sql(latest: &str, commit_bound: &str) -> String {
    let lineage = same_lineage_as_object("p");
    let effective = maturity_rank_sql("p.effective_maturity");
    let historical = maturity_rank_sql("p.maturity");
    format!(
        "EXISTS(
    SELECT 1
    FROM admission_decisions p
    WHERE p.subject_object_id=o.object_id
      AND {lineage}
      AND p.commit_seq IS NOT NULL
      AND p.commit_seq>=o.created_commit_seq
      {commit_bound}
      AND (
            p.source_class<>{latest}.source_class
         OR p.taint_class<>{latest}.taint_class
         OR {effective}>{historical}
          )
)"
    )
}

// policy-digest:serving-end

// policy-digest:authority-start
/// Each approval may support at most 1,024 distinct subjects.
const MAX_APPROVAL_DEPENDENTS: usize = 1_024;

/// Total demotions one authority invalidation may perform. The transitive closure
/// over an authority graph is unbounded by the per-approval cap alone, and the whole
/// walk runs in the invalidating transaction.
const MAX_AUTHORITY_DEMOTIONS: usize = 4_096;

/// Selects rows of `admission_decisions a` with no later committed decision
/// for the same subject. `load_prior_decision` expresses this same rule as an
/// ordered single-row seek; the two formulations must stay equivalent.
const LATEST_SUBJECT_DECISION_PREDICATE: &str = "NOT EXISTS (
    SELECT 1 FROM admission_decisions newer
    WHERE newer.subject_object_id=a.subject_object_id
      AND newer.commit_seq IS NOT NULL
      AND (
          newer.commit_seq>a.commit_seq
          OR (
              newer.commit_seq=a.commit_seq
              AND newer.admission_decision_id>a.admission_decision_id
          )
      )
)";

/// Selects rows of `admission_decisions a` that are the latest committed
/// source-scoped decision on their lineage. `load_prior_decision` expresses this
/// same rule as an ordered single-row seek for candidate subjects; the two
/// formulations must stay equivalent.
const LATEST_LINEAGE_DECISION_PREDICATE: &str = "NOT EXISTS (
    SELECT 1 FROM admission_decisions newer
    WHERE newer.subject_object_id IS NULL
      AND newer.source_kind=a.source_kind
      AND newer.source_id=a.source_id
      AND newer.source_revision=a.source_revision
      AND newer.commit_seq IS NOT NULL
      AND (
          newer.commit_seq>a.commit_seq
          OR (
              newer.commit_seq=a.commit_seq
              AND newer.admission_decision_id>a.admission_decision_id
          )
      )
)";

/// Grant validation and revocation share this live-approval definition so an
/// object honored as an approval is always revocable.
const APPROVAL_OBJECT_PREDICATE: &str = "o.object_kind='decision'
   AND o.invalidated_commit_seq IS NULL
   AND d.decision_kind='adr_accepted'
   AND d.invalidated_commit_seq IS NULL";

/// The commit sequence an authority check reads up to: the present, for a
/// decision being written, or a snapshot parameter, for a serving read.
#[derive(Clone, Copy)]
enum AuthorityAsOf<'a> {
    Now,
    /// The name of a bound SQL parameter holding the snapshot commit sequence.
    Snapshot(&'a str),
}

impl AuthorityAsOf<'_> {
    /// A trailing `AND` clause bounding `alias.commit_seq` to the snapshot.
    fn bound(self, alias: &str) -> String {
        match self {
            Self::Now => String::new(),
            Self::Snapshot(param) => format!("AND {alias}.commit_seq<={param}"),
        }
    }

    /// Whether `alias` (an object or decision row) is live at the snapshot.
    fn live(self, alias: &str) -> String {
        match self {
            Self::Now => format!("{alias}.invalidated_commit_seq IS NULL"),
            Self::Snapshot(param) => format!(
                "{alias}.created_commit_seq<={param}
       AND ({alias}.invalidated_commit_seq IS NULL OR {param}<{alias}.invalidated_commit_seq)"
            ),
        }
    }
}

/// [`APPROVAL_OBJECT_PREDICATE`] at a chosen instant.
fn approval_object_predicate(as_of: AuthorityAsOf<'_>) -> String {
    format!(
        "o.object_kind='decision'
   AND {}
   AND d.decision_kind='adr_accepted'
   AND {}",
        as_of.live("o"),
        as_of.live("d")
    )
}

/// [`LATEST_SUBJECT_DECISION_PREDICATE`] at a chosen instant: rows of
/// `admission_decisions a` that are the latest committed decision on their
/// subject among those the snapshot can see.
fn latest_subject_decision_predicate(as_of: AuthorityAsOf<'_>) -> String {
    format!(
        "NOT EXISTS (
    SELECT 1 FROM admission_decisions newer
    WHERE newer.subject_object_id=a.subject_object_id
      AND newer.commit_seq IS NOT NULL
      {}
      AND (
          newer.commit_seq>a.commit_seq
          OR (
              newer.commit_seq=a.commit_seq
              AND newer.admission_decision_id>a.admission_decision_id
          )
      )
)",
        as_of.bound("newer")
    )
}

/// Accepted decision objects holding authority that one lineage may carry. The
/// bound is enforced where authority is granted, so a source-scoped decision
/// that withdraws it never has more bearers to cascade through than this.
const MAX_LINEAGE_AUTHORITY_BEARERS: usize = 64;

/// Longest authority chain [`validate_approval`] walks, counted in hops from the
/// approval to its root. A chain of this many hops holds this many plus one members,
/// which is what the walk's row count is compared against.
///
/// The walk deliberately expands one hop past this bound so an over-long chain
/// produces one row more than the count permits. Stopping the expansion exactly at
/// the bound would cap the row count at the permitted value, leaving the gate unable
/// to fire and validating a long chain on a truncated prefix of its ancestors.
///
/// A chain is human-authored accepted decisions, so real ones are short; the bound
/// only stops a pathological graph from making validation unbounded.
const MAX_AUTHORITY_CHAIN_DEPTH: usize = 64;

/// Ties a decision to the registry row's lineage. The enclosing query must bind
/// `o` to `object_registry`; `alias` binds the decision side.
fn same_lineage_as_object(alias: &str) -> String {
    format!(
        "{alias}.source_kind=o.source_kind
      AND {alias}.source_id=o.source_id
      AND {alias}.source_revision=o.source_revision"
    )
}

/// Derives allowed pairs from `source_allows_taint` to prevent SQL policy drift.
fn allowed_classification_pairs(alias: &str) -> String {
    let pairs = SourceClass::ALL
        .iter()
        .flat_map(|source| {
            TaintClass::ALL
                .iter()
                .filter(|taint| source_allows_taint(*source, **taint))
                .map(move |taint| format!("('{}','{}')", source.as_str(), taint.as_str()))
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("({alias}.source_class,{alias}.taint_class) IN (VALUES {pairs})")
}

/// What a lineage decision must look like to leave an object's own standing
/// intact. It only has to withhold nothing; carrying authority is the own row's
/// job. `alias` binds it to `admission_decisions`.
fn non_restrictive_row_fields(alias: &str) -> String {
    let pairs = allowed_classification_pairs(alias);
    let effective = maturity_rank_sql(&format!("{alias}.effective_maturity"));
    let historical = maturity_rank_sql(&format!("{alias}.maturity"));
    let ceiling = automatic_ceiling_rank_sql(alias);
    let verified = Maturity::Verified.rank();
    format!(
        "{alias}.disposition='active'
   AND {alias}.visibility='automatic'
   AND {alias}.sensitivity_class='normal'
   AND {alias}.policy_revision={POLICY_REVISION}
   AND {pairs}
   AND {effective}<={historical}
   AND {effective}>={verified}
   AND ({effective}<={ceiling} OR {alias}.approval_object_id IS NOT NULL)"
    )
}

fn approval_row_fields(alias: &str) -> String {
    format!(
        "{alias}.taint_class='user_explicit'
   AND {alias}.source_class='explicit_user'
   AND {alias}.maturity IN ('approved','enforced')
   AND {alias}.effective_maturity IN ('approved','enforced')
   AND ({alias}.maturity='enforced' OR {alias}.effective_maturity='approved')
   AND {alias}.disposition='active'
   AND {alias}.visibility='automatic'
   AND {alias}.sensitivity_class='normal'
   AND {alias}.policy_revision={POLICY_REVISION}
"
    )
}

/// Whether the object named by `object_column` qualifies as a live approval in its
/// own right at `as_of`. Used per chain member, so it takes the id from the
/// enclosing row rather than a bound parameter.
fn approval_qualifies_predicate(object_column: &str, as_of: AuthorityAsOf<'_>) -> String {
    let own = latest_own_decision_sql("own", &as_of.bound("own"));
    let lineage = latest_lineage_decision_sql("lin", &as_of.bound("lin"));
    let own_fields = approval_row_fields("a");
    let lineage_fields = non_restrictive_row_fields("l");
    let history_sensitivity = strictest_sensitivity_sql(&as_of.bound("h"));
    let own_history_inconsistent = own_history_inconsistent_sql("a", &as_of.bound("p"));
    let object = approval_object_predicate(as_of);
    // The registry and admission rows carry the class the decision was written
    // at; the evidence it cites carries the class it reads today. A decision
    // over evidence tightened since cannot vouch for anything.
    let cited_evidence_live = as_of.live("ce");
    format!(
        "EXISTS(
             SELECT 1
             FROM object_registry o
             JOIN decisions d ON d.object_id=o.object_id
             JOIN admission_decisions a ON a.admission_decision_id={own}
             WHERE o.object_id={object_column} AND {object}
               AND {own_fields}
               AND o.sensitivity_class='normal'
               AND COALESCE({history_sensitivity},'secret')='normal'
               AND NOT {own_history_inconsistent}
               AND (
                   d.evidence_id IS NULL
                   OR EXISTS(
                       SELECT 1 FROM evidence_meta ce
                       WHERE ce.evidence_id=d.evidence_id
                         AND {cited_evidence_live}
                         AND ce.sensitivity_class='normal'
                   )
               )
               AND (
                   NOT EXISTS(
                       SELECT 1 FROM admission_decisions l
                       WHERE l.admission_decision_id={lineage}
                   )
                   OR EXISTS(
                       SELECT 1 FROM admission_decisions l
                       WHERE l.admission_decision_id={lineage} AND {lineage_fields}
                   )
               )
         )"
    )
}

// policy-digest:authority-end

/// [`same_lineage_as_object`] for a reader outside the admission policy: the use-outcome dispute join ties an admission row to its served object's registry lineage by this same text. The enclosing query binds `o` to the served object's `object_registry` row.
pub(crate) fn same_lineage_as_registry_object(alias: &str) -> String {
    same_lineage_as_object(alias)
}

impl Envelope<'_> {
    #[cfg(feature = "test-support")]
    pub fn insert_admission_observation_for_test(
        &mut self,
        object_id: &str,
        observation_kind: &str,
        domain_id: &str,
        source_kind: &str,
        source_id: &str,
        source_revision: i64,
    ) -> Result<(), KernelError> {
        self.guarded(|envelope| {
            envelope.insert_admission_observation_for_test_inner(
                object_id,
                observation_kind,
                domain_id,
                source_kind,
                source_id,
                source_revision,
            )
        })
    }

    #[cfg(feature = "test-support")]
    fn insert_admission_observation_for_test_inner(
        &mut self,
        object_id: &str,
        observation_kind: &str,
        domain_id: &str,
        source_kind: &str,
        source_id: &str,
        source_revision: i64,
    ) -> Result<(), KernelError> {
        if source_revision < 0 || !matches!(observation_kind, "code_present" | "config_present") {
            return Err(KernelError::AdmissionPolicy);
        }
        let object_id = identity(object_id)?;
        let domain_id = identity(domain_id)?;
        let source_kind = identity(source_kind)?;
        let source_id = identity(source_id)?;
        self.tx
            .execute_cached(
                "INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 ) VALUES (?1,'observation',?2,?3,?4,?5,?6,'normal')",
                params![
                    object_id,
                    domain_id,
                    source_kind,
                    source_id,
                    source_revision,
                    self.commit_seq
                ],
            )
            .map_err(map_sqlite)?;
        self.tx
            .execute_cached(
                "INSERT INTO observations(
                     observation_id,object_id,observation_kind,observation_payload,observed_at,
                     created_commit_seq,sensitivity_class
                 ) VALUES (?1,?1,?2,X'7b7d',?3,?3,'normal')",
                params![object_id, observation_kind, self.commit_seq],
            )
            .map_err(map_sqlite)?;
        Ok(())
    }

    pub fn record_admission(
        &mut self,
        request: AdmissionRequest,
    ) -> Result<AdmissionDecision, KernelError> {
        self.guarded(|envelope| envelope.record_admission_inner(request, None))
    }

    /// [`Self::record_admission`] for a `mark_disputed` or `contradict`, storing
    /// the reporter's classes and event payload on the row and linking the
    /// reporting session's serving record of the subject: the one with the
    /// greatest `served_commit_seq` strictly below this commit, or none.
    ///
    /// # Errors
    ///
    /// As [`Self::record_admission`]; `InvalidInput` for another event kind, a
    /// request without a subject, or a payload that is not a JSON object or
    /// that a secret detector matches.
    pub fn record_dispute_admission(
        &mut self,
        request: AdmissionRequest,
        reporter: &DisputeReporter,
    ) -> Result<AdmissionDecision, KernelError> {
        self.guarded(|envelope| {
            let is_dispute = matches!(
                request.event.kind,
                EventKind::MarkDisputed | EventKind::Contradict
            );
            // The length check runs first, so the parse and the later secret scan read a bounded input.
            let payload_is_object = reporter.event_payload.as_deref().is_none_or(|payload| {
                payload.len() <= context_core::redaction::MAX_REDACTABLE_BYTES
                    && serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(payload)
                        .is_ok()
            });
            if !is_dispute || request.subject_object_id.is_none() || !payload_is_object {
                return Err(KernelError::InvalidInput);
            }
            envelope.record_admission_inner(request, Some(reporter))
        })
    }

    /// The serving rows for `ids`, the registry's live objects among them whose scope can match `scope`, keyed by object id.
    /// Ids that `identity` rejects are omitted from the query and absent from the result.
    pub fn served_rows_for(
        &self,
        ids: &[&str],
        scope: Option<ScopeTermFilter<'_>>,
    ) -> Result<HashMap<String, ServedRow>, KernelError> {
        let ids: Vec<String> = ids.iter().filter_map(|id| identity(id).ok()).collect();
        let ids = serde_json::to_string(&ids).map_err(|_| KernelError::InvalidInput)?;
        Ok(served_classes(self.tx, self.commit_seq, &ids, scope)?
            .into_iter()
            .map(|row| (row.object.object_id.clone(), row))
            .collect())
    }

    /// Whether no surface serves the live object `object_id`, whatever hides it. Its own newest admission is asked ahead
    /// of the served read, so damage in the other rows of an object that it hides leaves the answer as it is. An object
    /// that the served read fails on counts as served.
    pub fn is_hidden_everywhere(&self, object_id: &str) -> Result<bool, KernelError> {
        let own = rusqlite::named_params! {
            ":object_id": object_id, ":governing_as_of": self.commit_seq,
        };
        let hides = (self.tx)
            .query_row_cached(&OWN_ADMISSION_HIDES_SQL, own, |row| row.get(0))
            .map_err(map_sqlite)?;
        Ok(hides || !served_among(self.tx, self.commit_seq, &[object_id])?.contains(object_id))
    }

    /// The serving row of `object`, a registry's object. For one that a commit invalidated: its admissions as they stood
    /// ahead of that commit, with the class that its evidence has today. `None` where no admission serves it or `identity`
    /// rejects its id.
    pub fn last_served_row(&self, object: &ObjectRow) -> Result<Option<ServedRow>, KernelError> {
        let Ok(id) = identity(&object.object_id) else {
            return Ok(None);
        };
        let ids = serde_json::to_string(&[id]).map_err(|_| KernelError::InvalidInput)?;
        let ended = object.invalidated_commit_seq;
        let requested = ended.map_or(self.commit_seq, |ended| ended - 1);
        Ok(served_classes(self.tx, requested, &ids, None)?.pop())
    }

    /// Whether a stale or disputed mark bars `object_id` from a contest in this envelope.
    pub fn contest_observation_marked(&self, object_id: &str) -> Result<bool, KernelError> {
        Ok(
            !KernelStore::contest_marked_at(self.tx, self.commit_seq, &[object_id.to_owned()])?
                .is_empty(),
        )
    }

    /// Returns the prior decision and supporting approval id from the same cache
    /// used by admission evaluation, including writes within this envelope.
    pub fn subject_admission(
        &self,
        object_id: &str,
    ) -> Result<Option<(PriorDecision, Option<String>)>, KernelError> {
        let object_id = identity(object_id)?;
        Ok(load_prior_for_key(self, &AdmissionKey::Object(object_id))?
            .map(|stored| (stored.decision, stored.approval_object_id)))
    }

    /// Whether the commit that created `object_id` rejected it as well, as a writer does that stores a row to be hidden.
    pub fn is_rejected_at_birth(&self, object_id: &str) -> Result<bool, KernelError> {
        self.tx
            .query_row_cached(
                "SELECT EXISTS(SELECT 1 FROM object_registry o JOIN admission_decisions a
                   ON a.subject_object_id=o.object_id AND a.commit_seq=o.created_commit_seq
                 WHERE o.object_id=?1 AND a.disposition=?2)",
                [object_id, Disposition::Rejected.as_str()],
                |row| row.get(0),
            )
            .map_err(map_sqlite)
    }

    /// Reads the seed and ancestors with the policy's own-row and lineage traversal.
    /// Rejects chains above the authority bound instead of returning a partial list.
    pub fn approval_chain_members(
        &self,
        approval_object_id: &str,
    ) -> Result<Vec<String>, KernelError> {
        let approval_object_id = identity(approval_object_id)?;
        let chain = authority_chain_cte("?1", AuthorityAsOf::Now);
        let mut statement = self
            .tx
            .prepare_cached(&format!(
                "WITH RECURSIVE {chain} SELECT object_id FROM chain LIMIT {}",
                MAX_AUTHORITY_CHAIN_DEPTH + 2
            ))
            .map_err(map_sqlite)?;
        let members = statement
            .query_map([approval_object_id], |row| row.get(0))
            .map_err(map_sqlite)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(map_sqlite)?;
        if members.len() > MAX_AUTHORITY_CHAIN_DEPTH + 1 {
            return Err(KernelError::AdmissionPolicy);
        }
        Ok(members)
    }

    fn record_admission_inner(
        &mut self,
        request: AdmissionRequest,
        reporter: Option<&DisputeReporter>,
    ) -> Result<AdmissionDecision, KernelError> {
        refuse_succession_events(&request)?;
        let subject_object_id = request.subject_object_id.clone();
        let candidate_id = request.candidate_id.clone();
        let reason = request.event.reason.clone();
        self.with_authority_cascade(
            subject_object_id.as_deref(),
            candidate_id.as_deref(),
            &reason,
            |envelope| envelope.apply_admission(request, reporter),
        )
    }

    /// Writes a decision and, when it costs the subject the authority it held,
    /// demotes the dependents that were relying on it. Both callers must run the
    /// same cascade, so neither owns a copy of it.
    fn with_authority_cascade(
        &mut self,
        subject_object_id: Option<&str>,
        candidate_id: Option<&str>,
        reason: &str,
        write: impl FnOnce(&mut Self) -> Result<AdmissionDecision, KernelError>,
    ) -> Result<AdmissionDecision, KernelError> {
        // A candidate-scoped decision names no subject, but authority is judged
        // against the governing decision of a lineage, so writing one can unseat
        // every accepted decision object that shares it.
        let bearers = match (subject_object_id, candidate_id) {
            (Some(subject), _) if self.subject_grants_authority(Some(subject))? => {
                vec![subject.to_string()]
            }
            (Some(_), _) | (None, None) => Vec::new(),
            (None, Some(candidate)) => self.lineage_authority_bearers(candidate)?,
        };
        let decision = write(self)?;
        for bearer in &bearers {
            self.demote_dependents_if_authority_lost(Some(bearer), reason)?;
        }
        Ok(decision)
    }

    /// Accepted decision objects on a candidate's lineage that hold authority now.
    /// Collected before the write so the comparison after it is against what was
    /// actually granted. A decision that withdraws authority is never refused
    /// for the number of bearers it has to reach: the bound on that number is
    /// enforced when authority is granted.
    fn lineage_authority_bearers(&self, candidate_id: &str) -> Result<Vec<String>, KernelError> {
        let facts = load_candidate_facts(self, candidate_id)?;
        let lineage = Lineage {
            source_kind: facts.source_kind,
            source_id: facts.source_id,
            source_revision: facts.source_revision,
        };
        let candidates = qualifying_lineage_bearers(self, &lineage, None)?;
        let mut bearers = Vec::new();
        for object_id in candidates {
            if self.subject_grants_authority(Some(&object_id))? {
                bearers.push(object_id);
            }
        }
        Ok(bearers)
    }

    /// Most subjects are not decision objects, and the chain walk cannot make one an
    /// authority. Settling the object kind first keeps the recursive query off the
    /// path of every ordinary admission. The answer is of the stored rows alone, for the cascade.
    pub(super) fn subject_grants_authority(
        &self,
        subject_object_id: Option<&str>,
    ) -> Result<bool, KernelError> {
        let Some(subject) = subject_object_id else {
            return Ok(false);
        };
        if !subject_is_accepted_decision(self, Some(subject))? {
            return Ok(false);
        }
        chain_rows_valid(self, subject, None)
    }

    /// Quarantine, contradiction, rejection, and supersession break an approval's
    /// authority exactly as revocation does, so dependents still citing it follow.
    /// Returns how many dependents were demoted and how many were deferred, both zero while [`chain_rows_valid`] holds.
    pub(super) fn demote_dependents_if_authority_lost(
        &mut self,
        subject_object_id: Option<&str>,
        reason: &str,
    ) -> Result<(usize, usize), KernelError> {
        let Some(subject) = subject_object_id else {
            return Ok((0, 0));
        };
        if chain_rows_valid(self, subject, None)? {
            return Ok((0, 0));
        }
        let subject = subject.to_string();
        let (decisions, deferred) = self.demote_authority_dependents(&subject, reason)?;
        Ok((decisions.len(), deferred))
    }

    /// Writes a decision without the caller-event restrictions of
    /// [`Self::record_admission_inner`]. `ApprovalRevoked` lowers support to the
    /// automatic ceiling on its own authority, so only revocation may emit it.
    fn apply_admission(
        &mut self,
        request: AdmissionRequest,
        reporter: Option<&DisputeReporter>,
    ) -> Result<AdmissionDecision, KernelError> {
        let prepared = self.prepare_admission(request)?;
        self.write_reported_admission(prepared, None, reporter)
    }

    /// Writes the revocation of a source-scoped decision. The lineage, not a
    /// candidate, is the subject: the row governs every object on the lineage,
    /// and the staging candidate it was recorded through may have finished,
    /// lapsed, materialized, or been swept since.
    fn apply_lineage_revocation(
        &mut self,
        lineage: Lineage,
        source_class: SourceClass,
        taint_class: TaintClass,
        reason: &str,
    ) -> Result<AdmissionDecision, KernelError> {
        let facts = load_lineage_facts(self, lineage)?;
        let request = AdmissionRequest {
            candidate_id: None,
            subject_object_id: None,
            source_class: Some(source_class),
            taint_class: Some(taint_class),
            event: AdmissionEvent {
                kind: EventKind::ApprovalRevoked,
                trigger_object_id: None,
                approval_object_id: None,
                evidence_id: None,
                reason: reason.to_string(),
            },
        };
        let prepared = self.prepare_with_facts(request, facts)?;
        self.write_admission(prepared, None)
    }

    pub fn admit_domain_candidate(
        &mut self,
        request: AdmissionRequest,
        domain: AdmissionDomainSpec,
    ) -> Result<AdmissionDecision, KernelError> {
        self.guarded(|envelope| envelope.admit_domain_candidate_inner(request, domain))
    }

    fn admit_domain_candidate_inner(
        &mut self,
        request: AdmissionRequest,
        domain: AdmissionDomainSpec,
    ) -> Result<AdmissionDecision, KernelError> {
        if !matches!(
            request.event.kind,
            EventKind::AcceptedAdr
                | EventKind::CodeObserved
                | EventKind::ConfigObserved
                | EventKind::Corroborate
                | EventKind::Verify
                | EventKind::Approve
                | EventKind::Enforce
                | EventKind::ExplicitReject
                | EventKind::Contradict
                | EventKind::Quarantine
                | EventKind::MarkStale
                | EventKind::MarkDisputed
                | EventKind::Other
        ) {
            return Err(KernelError::AdmissionPolicy);
        }
        let reason = request.event.reason.clone();
        let prepared = self.prepare_admission(request)?;
        let candidate_id = prepared
            .facts
            .candidate_id()
            .ok_or(KernelError::AdmissionPolicy)?
            .to_string();
        if prepared.evaluation.outcome == Outcome::Deny
            || prepared.evaluation.disposition != Disposition::Active
        {
            // This write materializes nothing, so its decision stays candidate-scoped
            // and can unseat an accepted decision sharing the lineage.
            return self.with_authority_cascade(None, Some(&candidate_id), &reason, |envelope| {
                envelope.write_admission(prepared, None)
            });
        }
        if prepared.facts.candidate_kind.as_deref() != Some("domain")
            || prepared.facts.candidate_payload.as_deref() != Some(domain.name.as_str())
        {
            return Err(KernelError::AdmissionPolicy);
        }
        let object = ObjectRow {
            object_id: domain.object_id.clone(),
            object_kind: "domain".to_string(),
            domain_id: domain.domain_id.clone(),
            source_kind: prepared.facts.source_kind.clone(),
            source_id: prepared.facts.source_id.clone(),
            source_revision: prepared.facts.source_revision,
            created_commit_seq: self.commit_seq,
            invalidated_commit_seq: None,
            superseded_by: None,
            sensitivity: prepared.evaluation.sensitivity,
        };
        self.insert_domain(DomainSpec {
            domain_id: domain.domain_id,
            object_id: domain.object_id,
            name: domain.name,
            source_kind: prepared.facts.source_kind.clone(),
            source_id: prepared.facts.source_id.clone(),
            source_revision: prepared.facts.source_revision,
            sensitivity: prepared.evaluation.sensitivity,
        })?;
        self.write_admission(prepared, Some(object))
    }

    pub fn supersede_domain(
        &mut self,
        request: AdmissionRequest,
        replacement: AdmissionDomainSpec,
    ) -> Result<AdmissionDecision, KernelError> {
        self.guarded(|envelope| envelope.supersede_domain_inner(request, replacement))
    }

    fn supersede_domain_inner(
        &mut self,
        request: AdmissionRequest,
        replacement: AdmissionDomainSpec,
    ) -> Result<AdmissionDecision, KernelError> {
        let prepared = self.prepare_admission(request)?;
        let AdmissionKey::Object(replaced_object_id) = prepared.facts.subject.clone() else {
            return Err(KernelError::AdmissionPolicy);
        };
        if !matches!(prepared.event.kind, EventKind::Correct | EventKind::Replace) {
            return Err(KernelError::AdmissionPolicy);
        }
        // A replacement cannot bypass a predecessor with a quarantined,
        // rejected, or contradicted disposition.
        if load_prior_decision(self, &prepared.facts)?.is_some_and(|stored| {
            matches!(
                stored.decision.disposition,
                Disposition::Quarantined | Disposition::Rejected | Disposition::Contradicted
            )
        }) {
            return Err(KernelError::AdmissionPolicy);
        }
        self.correct_domain(
            &replaced_object_id,
            DomainSpec {
                domain_id: replacement.domain_id,
                object_id: replacement.object_id,
                name: replacement.name,
                source_kind: prepared.facts.source_kind.clone(),
                source_id: prepared.facts.source_id.clone(),
                source_revision: prepared.facts.source_revision,
                sensitivity: prepared.evaluation.sensitivity,
            },
        )?;
        if prepared.event.kind == EventKind::Replace {
            self.changes
                .last_mut()
                .ok_or(KernelError::AdmissionPolicy)?
                .kind = "replace";
        }
        let reason = prepared.event.reason.clone();
        self.with_authority_cascade(Some(&replaced_object_id), None, &reason, |envelope| {
            envelope.write_admission(prepared, None)
        })
    }

    /// Decision counterpart of [`Self::supersede_domain`]: the same
    /// predecessor-disposition guard, then the slice writer's correction, which
    /// carries the authority cascade. When `replacement` names a decision that
    /// is already live, the predecessor is folded into it instead of a new row
    /// being written, so one envelope can merge several predecessors into one
    /// survivor.
    pub fn supersede_decision(
        &mut self,
        replaced_object_id: &str,
        replacement: DecisionSpec,
    ) -> Result<DecisionWriteOutcome, KernelError> {
        self.supersede_attributed_decision(
            replaced_object_id,
            replacement,
            DecisionAttribution::default(),
        )
    }

    /// [`Self::supersede_decision`] whose replacement carries `attribution`; a fold keeps the survivor's own.
    pub fn supersede_attributed_decision(
        &mut self,
        replaced_object_id: &str,
        replacement: DecisionSpec,
        attribution: DecisionAttribution,
    ) -> Result<DecisionWriteOutcome, KernelError> {
        self.guarded(|envelope| {
            envelope.supersede_decision_inner(replaced_object_id, replacement, attribution)
        })
    }

    fn supersede_decision_inner(
        &mut self,
        replaced_object_id: &str,
        replacement: DecisionSpec,
        attribution: DecisionAttribution,
    ) -> Result<DecisionWriteOutcome, KernelError> {
        let facts = load_subject_facts(self, replaced_object_id)?;
        self.refuse_barred_lineage(&facts)?;
        // A live replacement is a fold target, so a barred survivor is refused before correction.
        if self
            .object_state(&replacement.object_id)?
            .is_some_and(|state| state.object.invalidated_commit_seq.is_none())
        {
            let survivor = load_subject_facts(self, &replacement.object_id)?;
            self.refuse_barred_lineage(&survivor)?;
        }
        self.correct_decision_inner(replaced_object_id, replacement, attribution)
    }

    /// A lineage barred by its latest admission decision cannot be corrected or folded.
    fn refuse_barred_lineage(&self, facts: &SubjectFacts) -> Result<(), KernelError> {
        if load_prior_decision(self, facts)?.is_some_and(|stored| {
            matches!(
                stored.decision.disposition,
                Disposition::Quarantined | Disposition::Rejected | Disposition::Contradicted
            )
        }) {
            return Err(KernelError::AdmissionPolicy);
        }
        Ok(())
    }

    pub fn revoke_approval(
        &mut self,
        approval_object_id: &str,
        reason: &str,
    ) -> Result<Vec<AdmissionDecision>, KernelError> {
        self.guarded(|envelope| envelope.revoke_approval_inner(approval_object_id, reason))
    }

    fn revoke_approval_inner(
        &mut self,
        approval_object_id: &str,
        reason: &str,
    ) -> Result<Vec<AdmissionDecision>, KernelError> {
        if reason.trim().is_empty() {
            return Err(KernelError::AdmissionPolicy);
        }
        let approval_object_id = identity(approval_object_id)?;
        let approval = self
            .tx
            .query_row_cached(
                &format!(
                    "SELECT {OBJECT_ROW_COLUMNS}
                     FROM object_registry o
                     JOIN decisions d ON d.object_id=o.object_id
                     WHERE o.object_id=?1 AND {APPROVAL_OBJECT_PREDICATE}"
                ),
                [approval_object_id.as_str()],
                object_row_from,
            )
            .optional()
            .map_err(map_sqlite)?
            .ok_or(KernelError::NotFound)?;
        object_write::invalidate(self.tx, self.commit_seq, "decisions", &approval_object_id)?;
        let mut invalidated = approval;
        invalidated.invalidated_commit_seq = Some(self.commit_seq);
        let revocation_reason = redact(reason)?;
        let revocation_audit = serde_json::json!({
            "approval_object_id": approval_object_id,
            "reason": revocation_reason.text,
            "policy_revision": POLICY_REVISION,
        });
        self.changes.push(PendingChange {
            object: invalidated,
            kind: APPROVAL_REVOKE_KIND,
            replaced_object_id: None,
            redactions: vec![("reason".to_string(), revocation_reason)],
            audit: Some(revocation_audit),
        });

        let audit_position = self.changes.len() - 1;
        let (decisions, deferred) =
            self.demote_authority_dependents(&approval_object_id, reason)?;
        if let Some(audit) = self
            .changes
            .get_mut(audit_position)
            .and_then(|change| change.audit.as_mut())
        {
            audit["demoted"] = serde_json::json!(decisions.len());
            audit["deferred"] = serde_json::json!(deferred);
        }
        Ok(decisions)
    }

    /// Demotes every subject whose support descends from `authority_object_id`.
    ///
    /// An authority chain is transitive: when A approves B and B approves C,
    /// invalidating A leaves C's chain broken. Demoting B alone stops B granting
    /// future admissions but leaves C surfaced, so the closure follows dependents
    /// that are themselves approvals until no live authority remains.
    ///
    /// `validate_approval` derives authority from the whole chain, so an unvisited
    /// descendant of a revoked root already grants nothing. Served visibility is
    /// another matter: `decided_row` reads the stored decision and accepts elevated
    /// support on any row that names an approval, so a descendant this walk never
    /// reaches stays surfaced. The walk is what repairs visibility.
    ///
    /// No *policy* outcome fails it. Failing would roll back the invalidation that
    /// prompted it, leaving the root active and every identical retry failing on the
    /// same graph — a permanently unrevokable approval. So the two conditions that
    /// would otherwise abort are deferred and counted instead: dependents past
    /// [`MAX_AUTHORITY_DEMOTIONS`], and dependents whose latest decision was written
    /// under a superseded policy revision and so cannot be re-evaluated. A deferred
    /// dependent is still traversed either way: the authority it granted onward
    /// descends from the revoked root, so its descendants are reached and, while
    /// the cap allows, demoted, even though its own row is left for later.
    ///
    /// An I/O error or a stored source/taint class outside the current vocabulary
    /// still propagates, because neither leaves a coherent transaction to commit.
    ///
    /// The walk runs inside the invalidating transaction, and this store admits one
    /// writer, so revoking a widely cited approval holds that writer for the whole
    /// cascade — a few statements per dependent, up to [`MAX_AUTHORITY_DEMOTIONS`] of
    /// them. That is accepted here because authority validity does not depend on the
    /// walk finishing: [`validate_approval`] reads the chain, so a deferred dependent
    /// already grants nothing. Chunking the visibility repair across transactions is
    /// the remaining work, not a correctness gap.
    fn demote_authority_dependents(
        &mut self,
        authority_object_id: &str,
        reason: &str,
    ) -> Result<(Vec<AdmissionDecision>, usize), KernelError> {
        let mut decisions = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut frontier = vec![authority_object_id.to_string()];
        let mut deferred = 0usize;
        visited.insert(format!("object:{authority_object_id}"));
        while let Some(authority) = frontier.pop() {
            for dependent in load_approval_dependents(self, &authority)? {
                if !visited.insert(dependent.visit_key()) {
                    continue;
                }
                let object_id = match &dependent.subject {
                    DependentSubject::Object(object_id) => Some(object_id.clone()),
                    // A source-scoped row holds no authority of its own, so it
                    // has no dependents to follow.
                    DependentSubject::Lineage(_) => None,
                };
                if decisions.len() >= MAX_AUTHORITY_DEMOTIONS
                    || dependent.policy_revision != POLICY_REVISION
                {
                    deferred += 1;
                    if let Some(object_id) = object_id {
                        frontier.push(object_id);
                    }
                    continue;
                }
                self.demote_one_dependent(dependent, reason, &mut decisions)?;
                // Any dependent may itself have granted authority; a non-approval
                // simply has no dependents of its own.
                if let Some(object_id) = object_id {
                    frontier.push(object_id);
                }
            }
        }
        Ok((decisions, deferred))
    }

    fn demote_one_dependent(
        &mut self,
        dependent: ApprovalDependent,
        reason: &str,
        decisions: &mut Vec<AdmissionDecision>,
    ) -> Result<(), KernelError> {
        let ApprovalDependent {
            subject,
            source_class,
            taint_class,
            ..
        } = dependent;
        let source_class = SourceClass::try_from(source_class.as_str())?;
        let taint_class = TaintClass::try_from(taint_class.as_str())?;
        let decision = match subject {
            DependentSubject::Object(object_id) => self.apply_admission(
                AdmissionRequest {
                    candidate_id: None,
                    subject_object_id: Some(object_id),
                    source_class: Some(source_class),
                    taint_class: Some(taint_class),
                    event: AdmissionEvent {
                        kind: EventKind::ApprovalRevoked,
                        trigger_object_id: None,
                        approval_object_id: None,
                        evidence_id: None,
                        reason: reason.to_string(),
                    },
                },
                None,
            )?,
            DependentSubject::Lineage(lineage) => {
                self.apply_lineage_revocation(lineage, source_class, taint_class, reason)?
            }
        };
        decisions.push(decision);
        Ok(())
    }

    /// Resolves the request's subject to its facts, then prepares the decision.
    /// A caller-facing request names exactly one of a candidate or an object.
    fn prepare_admission(
        &self,
        request: AdmissionRequest,
    ) -> Result<PreparedDecision, KernelError> {
        if request.candidate_id.is_some() == request.subject_object_id.is_some() {
            return Err(KernelError::AdmissionPolicy);
        }
        let facts = if let Some(candidate_id) = request.candidate_id.as_deref() {
            // A materialized candidate's decisions belong to its canonical object; a
            // candidate-keyed decision after materialization would be disconnected
            // from that object's chain.
            if candidate_is_materialized(self, candidate_id)? {
                return Err(KernelError::AdmissionPolicy);
            }
            load_candidate_facts(self, candidate_id)?
        } else {
            load_subject_facts(
                self,
                request
                    .subject_object_id
                    .as_deref()
                    .ok_or(KernelError::AdmissionPolicy)?,
            )?
        };
        self.prepare_with_facts(request, facts)
    }

    fn prepare_with_facts(
        &self,
        mut request: AdmissionRequest,
        facts: SubjectFacts,
    ) -> Result<PreparedDecision, KernelError> {
        let source_class = request.source_class.ok_or(KernelError::AdmissionPolicy)?;
        let taint_class = request.taint_class.ok_or(KernelError::AdmissionPolicy)?;
        if request.event.reason.trim().is_empty() {
            return Err(KernelError::AdmissionPolicy);
        }
        validate_provenance(source_class, taint_class, facts.provenance_kind.as_deref())?;
        let stored = load_prior_decision(self, &facts)?;
        let prior = stored.as_ref().map(|stored| stored.decision);
        // `AcceptedAdr` on an accepted decision supplies its own support, so
        // inheriting a predecessor's approval would make that record's root authority
        // depend on an ancestor it no longer needs, and a revoked one would block it.
        if request.event.approval_object_id.is_none()
            && !matches!(
                request.event.kind,
                EventKind::ApprovalRevoked
                    | EventKind::Correct
                    | EventKind::Replace
                    | EventKind::AcceptedAdr
            )
        {
            request.event.approval_object_id = stored
                .as_ref()
                .and_then(|stored| stored.approval_object_id.clone());
        }
        let approval_valid = validate_approval(
            self,
            request.event.approval_object_id.as_deref(),
            facts.subject_object_id(),
        )?;
        // The chain walk is expensive, and the cited approval is usually the stored
        // one because `prepare_admission` back-fills it.
        let stored_approval = stored
            .as_ref()
            .and_then(|stored| stored.approval_object_id.as_deref());
        let supporting_authority = match stored_approval {
            Some(approval) if Some(approval) == request.event.approval_object_id.as_deref() => {
                Some(approval_valid)
            }
            Some(approval) => Some(validate_approval(
                self,
                Some(approval),
                facts.subject_object_id(),
            )?),
            None => None,
        };
        let trigger = validate_trigger(self, &request.event, &facts)?;
        // A trigger cannot admit content classified below itself.
        let trigger_sensitivity = trigger.flatten().unwrap_or(Sensitivity::Normal);
        let trigger_object_id = match (request.event.kind, trigger) {
            (EventKind::CodeObserved | EventKind::ConfigObserved, Some(Some(_))) => request
                .event
                .trigger_object_id
                .as_deref()
                .map(identity)
                .transpose()?,
            _ => None,
        };
        // Revocation states the support that survives it rather than letting the
        // evaluator infer one: the automatic ceiling, never above what is held.
        let remaining_support = (request.event.kind == EventKind::ApprovalRevoked).then(|| {
            prior
                .map_or(Maturity::Candidate, |prior| prior.effective_maturity)
                .min(automatic_ceiling(source_class, taint_class))
        });
        // Succession composes the predecessor's sensitivity, which for these events
        // is the subject being replaced.
        let predecessor_sensitivity =
            matches!(request.event.kind, EventKind::Correct | EventKind::Replace)
                .then_some(facts.sensitivity);
        let evaluation = evaluate_admission(EvaluationInputs {
            source_class,
            taint_class,
            prior,
            candidate_sensitivity: facts.sensitivity.max(trigger_sensitivity),
            predecessor_sensitivity,
            remaining_support,
            approval_valid,
            supporting_authority,
            subject_is_accepted_decision: subject_is_accepted_decision(
                self,
                facts.subject_object_id(),
            )?,
            event: if trigger.is_some() {
                request.event.kind
            } else {
                EventKind::Other
            },
            has_evidence: request.event.evidence_id.is_some(),
        })?;
        // A citation that did not lift support contributed nothing, so it must not
        // displace the approval that did. That holds for a valid citation too:
        // revoking it would otherwise demote a subject whose real authority is
        // untouched. The evaluator answers this against the carried maturity, which
        // is what an approval restoring clamped support has to be measured against.
        let supporting_approval = if evaluation.support_from_citation {
            request.event.approval_object_id.clone()
        } else {
            stored
                .as_ref()
                .and_then(|stored| stored.approval_object_id.clone())
        };
        Ok(PreparedDecision {
            facts,
            source_class,
            taint_class,
            event: request.event,
            supporting_approval,
            trigger_object_id,
            evaluation,
        })
    }

    fn write_admission(
        &mut self,
        prepared: PreparedDecision,
        materialized: Option<ObjectRow>,
    ) -> Result<AdmissionDecision, KernelError> {
        self.write_reported_admission(prepared, materialized, None)
    }

    fn write_reported_admission(
        &mut self,
        prepared: PreparedDecision,
        materialized: Option<ObjectRow>,
        reporter: Option<&DisputeReporter>,
    ) -> Result<AdmissionDecision, KernelError> {
        let latest_key = prepared.facts.key();
        let latest = prepared.stored();
        let admission_decision_id = format!("{}:{:020}", self.commit_seq, self.admission_ordinal);
        self.admission_ordinal = self
            .admission_ordinal
            .checked_add(1)
            .ok_or(KernelError::AdmissionPolicy)?;
        let source_kind = identity(&prepared.facts.source_kind)?;
        let source_id = identity(&prepared.facts.source_id)?;
        let reason = redact(&prepared.event.reason)?;
        let evidence_id = prepared
            .event
            .evidence_id
            .as_deref()
            .map(identity)
            .transpose()?;
        let approval_object_id = prepared
            .supporting_approval
            .as_deref()
            .map(identity)
            .transpose()?;
        let cited_approval_object_id = prepared
            .event
            .approval_object_id
            .as_deref()
            .map(identity)
            .transpose()?;
        let trigger_object_id = prepared
            .event
            .trigger_object_id
            .as_deref()
            .map(identity)
            .transpose()?;
        let subject_object_id = materialized
            .as_ref()
            .map(|object| object.object_id.clone())
            .or_else(|| prepared.facts.subject_object_id().map(str::to_string));
        let use_outcome_id = match reporter {
            Some(reporter) => self.reporting_serve(reporter, subject_object_id.as_deref())?,
            None => None,
        };
        let event_payload = reporter
            .and_then(|reporter| reporter.event_payload.as_deref())
            .map(identity)
            .transpose()?;
        // An approval only grants support above the automatic ceiling, so a decision
        // resting at or below it derives nothing from the approval it cites. Stored
        // rather than re-derived in SQL, which would duplicate the ceiling table.
        let elevated_support = prepared.evaluation.effective_maturity.get().rank()
            > automatic_ceiling(prepared.source_class, prepared.taint_class).rank();
        // A decision that makes an accepted decision object an authority bearer on
        // its lineage is what the lineage bearer bound applies to; withdrawing that
        // authority later must never be refused for the count it created. Only a
        // row that would qualify as an approval is a bearer, so the same shape
        // `approval_row_fields` demands of a stored row is required of this one.
        if would_qualify_as_bearer(&prepared)
            && let Some(subject) = subject_object_id.as_deref()
            && subject_is_accepted_decision(self, Some(subject))?
        {
            enforce_lineage_bearer_cap(self, &prepared.facts, subject)?;
        }
        if elevated_support && let Some(approval) = approval_object_id.as_deref() {
            enforce_approval_dependent_cap(
                self,
                approval,
                subject_object_id.as_deref(),
                &prepared.facts,
            )?;
        }
        let candidate_payload_digest = prepared
            .facts
            .candidate_payload
            .as_deref()
            .map(|payload| format!("{:x}", Sha256::digest(payload)));
        self.tx
            .execute_cached(
                "INSERT INTO admission_decisions(
                     admission_decision_id,candidate_id,candidate_ref,candidate_kind,
                     candidate_payload_digest,subject_object_id,source_kind,source_id,
                     source_revision,source_class,taint_class,event_kind,maturity,
                     effective_maturity,disposition,visibility,outcome,sensitivity_class,
                     policy_revision,reason,evidence_id,approval_object_id,elevated_support,
                     commit_seq,decided_at,trigger_object_id,use_outcome_id,
                     reporter_source_class,reporter_taint_class,event_payload
                 ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,
                           ?20,?21,?22,?23,?24,?25,?26,?27,?28,?29,?30)",
                params![
                    admission_decision_id,
                    prepared.facts.candidate_id(),
                    prepared.facts.candidate_id(),
                    prepared.facts.candidate_kind,
                    candidate_payload_digest,
                    subject_object_id,
                    source_kind,
                    source_id,
                    prepared.facts.source_revision,
                    prepared.source_class.as_str(),
                    prepared.taint_class.as_str(),
                    prepared.event.kind.as_str(),
                    prepared.evaluation.historical_maturity.as_str(),
                    prepared.evaluation.effective_maturity.get().as_str(),
                    prepared.evaluation.disposition.as_str(),
                    prepared.evaluation.visibility.as_str(),
                    prepared.evaluation.outcome.as_str(),
                    prepared.evaluation.sensitivity.as_str(),
                    POLICY_REVISION,
                    reason.text,
                    evidence_id,
                    approval_object_id,
                    elevated_support,
                    self.commit_seq,
                    current_time_ms(),
                    prepared.trigger_object_id,
                    use_outcome_id,
                    reporter.map(|reporter| reporter.source_class.as_str()),
                    reporter.map(|reporter| reporter.taint_class.as_str()),
                    event_payload,
                ],
            )
            .map_err(map_sqlite)?;
        record(
            self.tx,
            "admission_decision",
            &admission_decision_id,
            "reason",
            &reason,
            Some(self.commit_seq),
        )?;

        let audit = serde_json::json!({
            "outcome": prepared.evaluation.outcome.as_str(),
            "historical_maturity": prepared.evaluation.historical_maturity.as_str(),
            "effective_maturity": prepared.evaluation.effective_maturity.get().as_str(),
            "disposition": prepared.evaluation.disposition.as_str(),
            "visibility": prepared.evaluation.visibility.as_str(),
            "sensitivity": prepared.evaluation.sensitivity.as_str(),
            "policy_revision": POLICY_REVISION,
            "trigger_object_id": trigger_object_id,
            "subject_object_id": subject_object_id,
            "candidate_id": prepared.facts.candidate_id(),
            "source_class": prepared.source_class.as_str(),
            "taint_class": prepared.taint_class.as_str(),
            "approval_object_id": approval_object_id,
            "cited_approval_object_id": cited_approval_object_id,
            "event_kind": prepared.event.kind.as_str(),
        });
        self.changes.push(PendingChange {
            object: ObjectRow {
                object_id: admission_decision_id.clone(),
                object_kind: "admission_decision".to_string(),
                domain_id: materialized
                    .as_ref()
                    .map_or(prepared.facts.domain_id, |object| object.domain_id.clone()),
                source_kind,
                source_id,
                source_revision: prepared.facts.source_revision,
                created_commit_seq: self.commit_seq,
                invalidated_commit_seq: None,
                superseded_by: None,
                sensitivity: prepared.evaluation.sensitivity,
            },
            kind: prepared.evaluation.outcome.as_str(),
            replaced_object_id: None,
            redactions: vec![("reason".to_string(), reason)],
            audit: Some(audit),
        });
        // A materializing decision is object-scoped: it names the new object, not
        // the lineage, so it is the object's prior and never the lineage's.
        match materialized.as_ref() {
            Some(object) => {
                self.admission_latest
                    .insert(AdmissionKey::Object(object.object_id.clone()), latest);
            }
            None => {
                self.admission_latest.insert(latest_key, latest);
            }
        }
        Ok(AdmissionDecision {
            admission_decision_id,
            historical_maturity: prepared.evaluation.historical_maturity,
            effective_maturity: prepared.evaluation.effective_maturity.get(),
            disposition: prepared.evaluation.disposition,
            visibility: prepared.evaluation.visibility,
            sensitivity: prepared.evaluation.sensitivity,
            outcome: prepared.evaluation.outcome,
        })
    }
}

impl Preview<'_> {
    /// Returns the evaluation `record_admission` would persist for `request` without writing it; the same prior, approval, and trigger checks decide both.
    /// The decision becomes the prior for later admissions of the same key in this preview, matching a written decision inside a commit.
    pub fn preview_admission(
        &mut self,
        request: AdmissionRequest,
    ) -> Result<Evaluation, KernelError> {
        refuse_succession_events(&request)?;
        let prepared = self.envelope.prepare_admission(request)?;
        self.refuse_changed_authority(&prepared)?;
        self.envelope
            .admission_latest
            .insert(prepared.facts.key(), prepared.stored());
        Ok(prepared.evaluation)
    }

    /// `prepare_admission` validates the cited and the stored approval by SQL over the committed ledger, which a decision previewed earlier never reaches, while a commit writes that decision and runs its authority cascade before judging the next one. The cascade also rewrites the subject's lineage row when that row rests on the withdrawn authority, and the lineage row is half of what the subject serves. Refuses when any of those chains holds an object or lineage an earlier admission in this preview decided, so neither the evaluation nor the served state it is compared against rests on authority the commit would have revised.
    fn refuse_changed_authority(&self, prepared: &PreparedDecision) -> Result<(), KernelError> {
        let envelope = &self.envelope;
        if envelope.admission_latest.is_empty() {
            return Ok(());
        }
        let own = load_prior_decision(envelope, &prepared.facts)?;
        let lineage = load_prior_for_key(
            envelope,
            &AdmissionKey::Lineage {
                source_kind: prepared.facts.source_kind.clone(),
                source_id: prepared.facts.source_id.clone(),
                source_revision: prepared.facts.source_revision,
            },
        )?;
        let mut approvals: Vec<&str> = Vec::with_capacity(3);
        for approval in [
            prepared.event.approval_object_id.as_deref(),
            own.as_ref()
                .and_then(|own| own.approval_object_id.as_deref()),
            lineage
                .as_ref()
                .and_then(|lineage| lineage.approval_object_id.as_deref()),
        ]
        .into_iter()
        .flatten()
        {
            if !approvals.contains(&approval) {
                approvals.push(approval);
            }
        }
        for approval in approvals {
            let members = match envelope.approval_chain_members(approval) {
                Ok(members) => members,
                // A chain past the authority bound validates as no authority
                // in both paths, whatever an earlier decision did to a member.
                Err(KernelError::AdmissionPolicy) => continue,
                Err(error) => return Err(error),
            };
            for member in members {
                if envelope
                    .admission_latest
                    .contains_key(&AdmissionKey::Object(member.clone()))
                    || lineage_key(envelope, &member)?
                        .is_some_and(|lineage| envelope.admission_latest.contains_key(&lineage))
                {
                    return Err(KernelError::PreviewAuthorityChanged);
                }
            }
        }
        Ok(())
    }
}

fn lineage_key(
    envelope: &Envelope<'_>,
    object_id: &str,
) -> Result<Option<AdmissionKey>, KernelError> {
    envelope
        .tx
        .query_row_cached(
            "SELECT source_kind,source_id,source_revision FROM object_registry
             WHERE object_id=?1",
            [object_id],
            |row| {
                Ok(AdmissionKey::Lineage {
                    source_kind: row.get(0)?,
                    source_id: row.get(1)?,
                    source_revision: row.get(2)?,
                })
            },
        )
        .optional()
        .map_err(map_sqlite)
}

impl PreparedDecision {
    /// The prior a later decision on the same key reads once this one is written.
    fn stored(&self) -> StoredAdmission {
        StoredAdmission {
            decision: PriorDecision {
                historical_maturity: self.evaluation.historical_maturity,
                effective_maturity: self.evaluation.effective_maturity.get(),
                disposition: self.evaluation.disposition,
                outcome: self.evaluation.outcome,
                source_class: self.source_class,
                taint_class: self.taint_class,
                sensitivity: self.evaluation.sensitivity,
            },
            approval_object_id: self.supporting_approval.clone(),
        }
    }
}

impl SubjectFacts {
    /// The key a prior decision is looked up and cached under.
    fn key(&self) -> AdmissionKey {
        match &self.subject {
            AdmissionKey::Candidate(_) => AdmissionKey::Lineage {
                source_kind: self.source_kind.clone(),
                source_id: self.source_id.clone(),
                source_revision: self.source_revision,
            },
            other => other.clone(),
        }
    }

    fn candidate_id(&self) -> Option<&str> {
        match &self.subject {
            AdmissionKey::Candidate(candidate_id) => Some(candidate_id),
            AdmissionKey::Object(_) | AdmissionKey::Lineage { .. } => None,
        }
    }

    fn subject_object_id(&self) -> Option<&str> {
        match &self.subject {
            AdmissionKey::Candidate(_) | AdmissionKey::Lineage { .. } => None,
            AdmissionKey::Object(object_id) => Some(object_id),
        }
    }
}

/// A candidate binds to at most one canonical object.
///
/// Reads `candidate_ref`, not `candidate_id`: the latter carries `ON DELETE SET NULL`,
/// so the staging sweep erases it after the retention cutoff and a newly staged
/// candidate reusing that id would materialize a second object.
fn candidate_is_materialized(
    envelope: &Envelope<'_>,
    candidate_id: &str,
) -> Result<bool, KernelError> {
    envelope
        .tx
        .query_row_cached(
            "SELECT EXISTS(
                 SELECT 1 FROM admission_decisions
                 WHERE candidate_ref=?1 AND subject_object_id IS NOT NULL
                   AND commit_seq IS NOT NULL
             )",
            [candidate_id],
            |row| row.get::<_, bool>(0),
        )
        .map_err(map_sqlite)
}

/// Maps failed, canceled, abandoned, and lease-expired active staging rows to
/// [`KernelError::NotFound`] because none can promote a candidate to canonical state.
/// Review subjects and proposals are private inputs, never admission subjects, so they map the same way.
fn load_candidate_facts(
    envelope: &Envelope<'_>,
    candidate_id: &str,
) -> Result<SubjectFacts, KernelError> {
    let candidate_id = identity(candidate_id)?;
    let (source_kind, source_id, source_revision, sensitivity, provenance, candidate_kind, payload) =
        envelope
            .tx
            .query_row_cached(
                "SELECT r.source_kind,r.source_id,r.source_revision,c.sensitivity_class,
                    c.provenance_witness,c.candidate_kind,c.payload
             FROM candidates c
             JOIN extraction_runs r USING(extraction_run_id)
             WHERE c.candidate_id=?1
               AND c.candidate_kind NOT IN (?3,?4)
               AND (c.terminal_state IS NULL OR c.terminal_state='completed')
               AND (r.terminal_state IS NULL OR r.terminal_state='completed')
               AND (c.terminal_state IS NOT NULL OR c.lease_expires_at>?2)
               AND (r.terminal_state IS NOT NULL OR r.lease_expires_at>?2)",
                params![
                    candidate_id.as_str(),
                    current_time_ms(),
                    crate::review_staging::REVIEW_SUBJECT_KIND,
                    crate::review_staging::REVIEW_PROPOSAL_KIND
                ],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, Vec<u8>>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, Vec<u8>>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(map_sqlite)?
            .ok_or(KernelError::NotFound)?;
    let provenance: serde_json::Value =
        serde_json::from_slice(&provenance).map_err(|_| KernelError::AdmissionPolicy)?;
    let payload = String::from_utf8(payload).map_err(|_| KernelError::AdmissionPolicy)?;
    Ok(SubjectFacts {
        subject: AdmissionKey::Candidate(candidate_id),
        source_kind: source_kind.ok_or(KernelError::AdmissionPolicy)?,
        source_id: source_id.ok_or(KernelError::AdmissionPolicy)?,
        source_revision: source_revision.ok_or(KernelError::AdmissionPolicy)?,
        domain_id: "kernel-staging".to_string(),
        sensitivity: Sensitivity::from_stored(&sensitivity),
        provenance_kind: provenance
            .get("kind")
            .and_then(|kind| kind.as_str())
            .map(str::to_string),
        candidate_kind: Some(candidate_kind),
        candidate_payload: Some(payload),
    })
}

/// One source lineage, the subject a source-scoped decision governs.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Lineage {
    source_kind: String,
    source_id: String,
    source_revision: i64,
}

/// Facts for a decision on a lineage itself, taken from the lineage's latest
/// source-scoped decision rather than from a staging candidate: that row is
/// durable where the candidate is not, and it already carries the class and
/// kind the lineage was last judged under. No provenance is asserted, so the
/// caller's classification is taken as given.
fn load_lineage_facts(
    envelope: &Envelope<'_>,
    lineage: Lineage,
) -> Result<SubjectFacts, KernelError> {
    let (candidate_kind, sensitivity): (Option<String>, String) = envelope
        .tx
        .query_row_cached(
            "SELECT candidate_kind,sensitivity_class FROM admission_decisions
             WHERE subject_object_id IS NULL
               AND source_kind=?1 AND source_id=?2 AND source_revision=?3
               AND commit_seq IS NOT NULL
             ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1",
            params![
                lineage.source_kind,
                lineage.source_id,
                lineage.source_revision
            ],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(map_sqlite)?
        .ok_or(KernelError::NotFound)?;
    Ok(SubjectFacts {
        subject: AdmissionKey::Lineage {
            source_kind: lineage.source_kind.clone(),
            source_id: lineage.source_id.clone(),
            source_revision: lineage.source_revision,
        },
        source_kind: lineage.source_kind,
        source_id: lineage.source_id,
        source_revision: lineage.source_revision,
        domain_id: "kernel-staging".to_string(),
        sensitivity: sensitivity_from_ledger(&sensitivity)?,
        provenance_kind: None,
        candidate_kind,
        candidate_payload: None,
    })
}

fn load_subject_facts(
    envelope: &Envelope<'_>,
    subject_object_id: &str,
) -> Result<SubjectFacts, KernelError> {
    let subject_object_id = identity(subject_object_id)?;
    envelope
        .tx
        .query_row_cached(
            "SELECT o.domain_id,o.source_kind,o.source_id,o.source_revision,o.sensitivity_class,
                    ev.sensitivity_class
             FROM object_registry o
             LEFT JOIN evidence_meta ev ON ev.object_id=o.object_id
             WHERE o.object_id=?1 AND o.invalidated_commit_seq IS NULL",
            [subject_object_id.as_str()],
            |row| {
                // The registry row is append-only, so a classification tightened by an
                // ingest replay lives on `evidence_meta`; the stricter of the two governs.
                let registry = Sensitivity::from_stored(&row.get::<_, String>(4)?);
                let evidence = row
                    .get::<_, Option<String>>(5)?
                    .map_or(Sensitivity::Normal, |class| {
                        Sensitivity::from_stored(&class)
                    });
                Ok(SubjectFacts {
                    subject: AdmissionKey::Object(subject_object_id.clone()),
                    domain_id: row.get(0)?,
                    source_kind: row.get(1)?,
                    source_id: row.get(2)?,
                    source_revision: row.get(3)?,
                    sensitivity: registry.restrictive(evidence),
                    provenance_kind: None,
                    candidate_kind: None,
                    candidate_payload: None,
                })
            },
        )
        .optional()
        .map_err(map_sqlite)?
        .ok_or(KernelError::NotFound)
}

/// An object subject's prior is its own latest decision; `visible_as_of` folds
/// the lineage's latest decision in separately, so a later object decision
/// cannot override a newer source rejection there.
///
/// A candidate subject's prior is the lineage's latest source-scoped decision,
/// whichever candidate recorded it. That row is what serving selects for every
/// object on the lineage, so a new candidate id must not start from a clean
/// slate: a rejection or quarantine recorded through one candidate binds the
/// next candidate on the same source until an approval relaxes it.
fn load_prior_decision(
    envelope: &Envelope<'_>,
    facts: &SubjectFacts,
) -> Result<Option<StoredAdmission>, KernelError> {
    load_prior_for_key(envelope, &facts.key())
}

/// The latest committed admission under `key`, read through the envelope's
/// same-transaction cache first so a decision written earlier in the envelope
/// is the prior a later one sees.
fn load_prior_for_key(
    envelope: &Envelope<'_>,
    key: &AdmissionKey,
) -> Result<Option<StoredAdmission>, KernelError> {
    if let Some(prior) = envelope.admission_latest.get(key) {
        return Ok(Some(prior.clone()));
    }
    let columns = "maturity,effective_maturity,disposition,outcome,source_class,
                        taint_class,sensitivity_class,policy_revision,approval_object_id";
    let map_row = |row: &rusqlite::Row<'_>| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, Option<String>>(8)?,
        ))
    };
    let row = match key {
        AdmissionKey::Object(object_id) => envelope
            .tx
            .query_row_cached(
                &format!(
                    "SELECT {columns}
                     FROM admission_decisions
                     WHERE subject_object_id=?1 AND commit_seq IS NOT NULL
                     ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
                ),
                [object_id.as_str()],
                map_row,
            )
            .optional()
            .map_err(map_sqlite)?,
        AdmissionKey::Lineage {
            source_kind,
            source_id,
            source_revision,
        } => envelope
            .tx
            .query_row_cached(
                &format!(
                    "SELECT {columns}
                     FROM admission_decisions
                     WHERE subject_object_id IS NULL
                       AND source_kind=?1 AND source_id=?2 AND source_revision=?3
                       AND commit_seq IS NOT NULL
                     ORDER BY commit_seq DESC,admission_decision_id DESC LIMIT 1"
                ),
                params![source_kind, source_id, source_revision],
                map_row,
            )
            .optional()
            .map_err(map_sqlite)?,
        // A candidate's prior lives under its lineage key; `SubjectFacts::key`
        // performs that translation, so a lookup keyed by the candidate id has
        // no answer and fails closed instead of reporting "no prior".
        AdmissionKey::Candidate(_) => return Err(KernelError::InvalidInput),
    };
    let Some((
        maturity,
        effective_maturity,
        disposition,
        outcome,
        source_class,
        taint_class,
        sensitivity,
        policy_revision,
        approval_object_id,
    )) = row
    else {
        return Ok(None);
    };
    // Rows with a different `policy_revision` are rejected because their
    // encoded values may have different semantics.
    if policy_revision != POLICY_REVISION {
        return Err(KernelError::AdmissionPolicy);
    }
    Ok(Some(StoredAdmission {
        decision: PriorDecision {
            historical_maturity: Maturity::try_from(maturity.as_str())?,
            effective_maturity: Maturity::try_from(effective_maturity.as_str())?,
            disposition: Disposition::try_from(disposition.as_str())?,
            outcome: Outcome::try_from(outcome.as_str())?,
            source_class: SourceClass::try_from(source_class.as_str())?,
            taint_class: TaintClass::try_from(taint_class.as_str())?,
            sensitivity: sensitivity_from_ledger(&sensitivity)?,
        },
        approval_object_id,
    }))
}

/// Strict counterpart of [`Sensitivity::from_stored`] for ledger rows: an
/// unknown value is an error, never a substituted default.
fn sensitivity_from_ledger(value: &str) -> Result<Sensitivity, KernelError> {
    let parsed = Sensitivity::from_stored(value);
    if parsed.as_str() == value {
        Ok(parsed)
    } else {
        Err(KernelError::AdmissionPolicy)
    }
}

/// Accepted decision objects on `lineage` whose own standing qualifies them as
/// approvals now, other than `except`, in id order. Objects that merely carry an
/// accepted decision without approval-grade standing grant nothing and are not
/// bearers.
fn qualifying_lineage_bearers(
    envelope: &Envelope<'_>,
    lineage: &Lineage,
    except: Option<&str>,
) -> Result<Vec<String>, KernelError> {
    // The qualification predicate binds `o` and `d` of its own, so the row being
    // judged is aliased apart from them.
    let qualifies = approval_qualifies_predicate("bearer.object_id", AuthorityAsOf::Now);
    let object = approval_object_predicate(AuthorityAsOf::Now)
        .replace("o.", "bearer.")
        .replace("d.", "accepted.");
    let mut statement = envelope
        .tx
        .prepare_cached(&format!(
            "SELECT bearer.object_id
             FROM object_registry bearer
             JOIN decisions accepted ON accepted.object_id=bearer.object_id
             WHERE bearer.source_kind=?1 AND bearer.source_id=?2 AND bearer.source_revision=?3
               AND bearer.object_id IS NOT ?4
               AND {object}
               AND {qualifies}
             ORDER BY bearer.object_id"
        ))
        .map_err(map_sqlite)?;
    let bearers = statement
        .query_map(
            params![
                lineage.source_kind,
                lineage.source_id,
                lineage.source_revision,
                except
            ],
            |row| row.get::<_, String>(0),
        )
        .map_err(map_sqlite)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(map_sqlite)?;
    Ok(bearers)
}

/// Whether the decision about to be written has the shape `approval_row_fields`
/// requires of an approval's own decision. A row of any other shape grants no
/// authority however high its maturity, so it enlarges no cascade.
fn would_qualify_as_bearer(prepared: &PreparedDecision) -> bool {
    let evaluation = &prepared.evaluation;
    let effective = evaluation.effective_maturity.get();
    prepared.source_class == SourceClass::ExplicitUser
        && prepared.taint_class == TaintClass::UserExplicit
        && matches!(
            evaluation.historical_maturity,
            Maturity::Approved | Maturity::Enforced
        )
        && matches!(effective, Maturity::Approved | Maturity::Enforced)
        && (evaluation.historical_maturity == Maturity::Enforced || effective == Maturity::Approved)
        && evaluation.disposition == Disposition::Active
        && evaluation.visibility == VisibilityRow::Automatic
        && evaluation.sensitivity == Sensitivity::Normal
}

/// Enforces [`MAX_LINEAGE_AUTHORITY_BEARERS`] when a decision would make
/// `subject` an authority bearer on its lineage: the other bearers already
/// qualifying there must leave room for it.
fn enforce_lineage_bearer_cap(
    envelope: &Envelope<'_>,
    facts: &SubjectFacts,
    subject: &str,
) -> Result<(), KernelError> {
    let lineage = Lineage {
        source_kind: facts.source_kind.clone(),
        source_id: facts.source_id.clone(),
        source_revision: facts.source_revision,
    };
    if qualifying_lineage_bearers(envelope, &lineage, Some(subject))?.len()
        >= MAX_LINEAGE_AUTHORITY_BEARERS
    {
        return Err(KernelError::AdmissionPolicy);
    }
    Ok(())
}

/// Enforces [`MAX_APPROVAL_DEPENDENTS`] dependents per approval object, counting
/// object subjects and staged lineages exactly as `load_approval_dependents`
/// collects them, so a revocation can always load what admissions were allowed
/// to create. The row this write supersedes is not a competing dependent: an
/// object decision excludes its own object, and a source-scoped decision
/// excludes its own lineage. A materializing decision supersedes nothing; the
/// lineage's row stays a dependent beside the new object, so both count.
fn enforce_approval_dependent_cap(
    envelope: &Envelope<'_>,
    approval_object_id: &str,
    subject_object_id: Option<&str>,
    facts: &SubjectFacts,
) -> Result<(), KernelError> {
    let own_lineage = subject_object_id.is_none();
    let dependents: i64 = envelope
        .tx
        .query_row_cached(
            &format!(
                "SELECT (
                    SELECT COUNT(DISTINCT a.subject_object_id) FROM admission_decisions a
                    JOIN object_registry o ON o.object_id=a.subject_object_id
                    WHERE a.approval_object_id=?1 AND a.subject_object_id IS NOT NULL
                      AND o.invalidated_commit_seq IS NULL
                      AND a.subject_object_id IS NOT ?2
                      AND a.elevated_support=1
                      AND a.commit_seq IS NOT NULL
                      AND {LATEST_SUBJECT_DECISION_PREDICATE}
                 ) + (
                    SELECT COUNT(*) FROM (
                        SELECT DISTINCT a.source_kind,a.source_id,a.source_revision
                        FROM admission_decisions a
                        WHERE a.approval_object_id=?1 AND a.subject_object_id IS NULL
                          AND NOT (?3 AND a.source_kind=?4 AND a.source_id=?5
                                   AND a.source_revision=?6)
                          AND a.elevated_support=1
                          AND a.commit_seq IS NOT NULL
                          AND {LATEST_LINEAGE_DECISION_PREDICATE}
                    )
                 )"
            ),
            params![
                approval_object_id,
                subject_object_id,
                own_lineage,
                facts.source_kind,
                facts.source_id,
                facts.source_revision
            ],
            |row| row.get(0),
        )
        .map_err(map_sqlite)?;
    let cap = i64::try_from(MAX_APPROVAL_DEPENDENTS).map_err(|_| KernelError::AdmissionPolicy)?;
    if dependents >= cap {
        return Err(KernelError::AdmissionPolicy);
    }
    Ok(())
}

/// Whether `subject_object_id` is a live `adr_accepted` decision object, the only
/// kind that can hold authority.
fn subject_is_accepted_decision(
    envelope: &Envelope<'_>,
    subject_object_id: Option<&str>,
) -> Result<bool, KernelError> {
    let Some(subject_object_id) = subject_object_id else {
        return Ok(false);
    };
    envelope
        .tx
        .query_row_cached(
            &format!(
                "SELECT EXISTS(
                     SELECT 1
                     FROM object_registry o
                     JOIN decisions d ON d.object_id=o.object_id
                     WHERE o.object_id=?1 AND {APPROVAL_OBJECT_PREDICATE}
                 )"
            ),
            [subject_object_id],
            |row| row.get::<_, bool>(0),
        )
        .map_err(map_sqlite)
}

/// Subjects whose latest decision still cites `approval_object_id`.
///
/// `LIMIT` exceeds [`MAX_APPROVAL_DEPENDENTS`] by one so the caller can distinguish
/// a set at the cap from one over it, while bounding the allocation.
/// One decision that currently takes elevated support from an approval: either
/// an object's own latest decision or a lineage's latest source-scoped decision,
/// which names the candidate it was recorded through.
/// What a dependent decision governs: one object, or one source lineage.
enum DependentSubject {
    Object(String),
    Lineage(Lineage),
}

struct ApprovalDependent {
    subject: DependentSubject,
    source_class: String,
    taint_class: String,
    policy_revision: i64,
}

impl ApprovalDependent {
    /// The key the cascade dedups on. Lineage components are length-prefixed so
    /// two lineages cannot spell one key; an object and a lineage never share
    /// one.
    fn visit_key(&self) -> String {
        match &self.subject {
            DependentSubject::Object(object_id) => format!("object:{object_id}"),
            DependentSubject::Lineage(lineage) => format!(
                "lineage:{}:{}:{}:{}:{}",
                lineage.source_kind.len(),
                lineage.source_kind,
                lineage.source_id.len(),
                lineage.source_id,
                lineage.source_revision
            ),
        }
    }
}

/// A source-scoped row is the lineage's governing decision at serving time,
/// joined against every object on the lineage, so its elevated support has to
/// fall with the approval like an object's does. It is a dependent whatever
/// became of the staging candidate it was recorded through: the candidate may
/// have finished, lapsed, materialized, or been swept, and only the sweep even
/// clears `candidate_id`.
fn load_approval_dependents(
    envelope: &Envelope<'_>,
    approval_object_id: &str,
) -> Result<Vec<ApprovalDependent>, KernelError> {
    let mut statement = envelope
        .tx
        .prepare_cached(&format!(
            "SELECT a.subject_object_id,a.source_kind,a.source_id,a.source_revision,
                    a.source_class,a.taint_class,a.policy_revision
             FROM admission_decisions a
             LEFT JOIN object_registry o ON o.object_id=a.subject_object_id
             WHERE a.approval_object_id=?1
               AND a.elevated_support=1
               AND a.commit_seq IS NOT NULL
               AND (
                   (a.subject_object_id IS NOT NULL
                    AND o.invalidated_commit_seq IS NULL
                    AND {LATEST_SUBJECT_DECISION_PREDICATE})
                   OR (a.subject_object_id IS NULL
                       AND {LATEST_LINEAGE_DECISION_PREDICATE})
               )
             ORDER BY a.subject_object_id,a.source_kind,a.source_id,a.source_revision
             LIMIT {limit}",
            limit = MAX_APPROVAL_DEPENDENTS + 1
        ))
        .map_err(map_sqlite)?;
    let dependents = statement
        .query_map([approval_object_id], |row| {
            let subject = match row.get::<_, Option<String>>(0)? {
                Some(object_id) => DependentSubject::Object(object_id),
                None => DependentSubject::Lineage(Lineage {
                    source_kind: row.get(1)?,
                    source_id: row.get(2)?,
                    source_revision: row.get(3)?,
                }),
            };
            Ok(ApprovalDependent {
                subject,
                source_class: row.get(4)?,
                taint_class: row.get(5)?,
                policy_revision: row.get(6)?,
            })
        })
        .map_err(map_sqlite)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(map_sqlite)?;
    if dependents.len() > MAX_APPROVAL_DEPENDENTS {
        return Err(KernelError::AdmissionPolicy);
    }
    Ok(dependents)
}

/// Succession and revocation events are recorded by the envelope's own
/// supersede, retire, and revoke paths; a caller naming one directly is refused.
fn refuse_succession_events(request: &AdmissionRequest) -> Result<(), KernelError> {
    if matches!(
        request.event.kind,
        EventKind::Correct | EventKind::Replace | EventKind::ApprovalRevoked
    ) {
        return Err(KernelError::AdmissionPolicy);
    }
    Ok(())
}

fn validate_provenance(
    source_class: SourceClass,
    taint_class: TaintClass,
    provenance_kind: Option<&str>,
) -> Result<(), KernelError> {
    let valid = match provenance_kind {
        None => true,
        Some("repository") => {
            source_class != SourceClass::ExplicitUser && taint_class != TaintClass::UserExplicit
        }
        Some("unclassified") => !matches!(
            source_class,
            SourceClass::ExplicitUser
                | SourceClass::TrustedLocalCode
                | SourceClass::TrustedToolResult
        ),
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(KernelError::AdmissionPolicy)
    }
}

// policy-digest:chain-start
fn validate_approval(
    envelope: &Envelope<'_>,
    approval_object_id: Option<&str>,
    subject_object_id: Option<&str>,
) -> Result<bool, KernelError> {
    let Some(approval_object_id) = approval_object_id else {
        return Ok(false);
    };
    let approval_object_id = identity(approval_object_id)?;
    Ok(
        chain_rows_valid(envelope, &approval_object_id, subject_object_id)?
            && chain_cites_normal(envelope.tx, &approval_object_id, i64::MAX)?,
    )
}

/// Whether the stored rows of the approval's chain are valid. The gates of the cascade ask this alone. A gate that asked
/// for the class too would pass over the dependents of an approval that is withdrawn while a class has ended its support,
/// and they could regain it once a later decision made the rows valid again and the class had ended.
fn chain_rows_valid(
    envelope: &Envelope<'_>,
    approval_object_id: &str,
    subject_object_id: Option<&str>,
) -> Result<bool, KernelError> {
    // Authority is transitive: an approval promoted by another approval holds no
    // authority once that ancestor loses its own. Deriving this from the chain makes
    // validity intrinsic, so revocation's demotion fan-out only has to restore
    // visibility and may skip work without leaving a live grant behind.
    //
    // The subject is rejected anywhere in that chain, not merely as the approval
    // itself. Granting from an approval that already descends from the subject would
    // close a cycle, and the resulting decision would hold a rung no valid authority
    // supports once the cycle is detected.
    let chain = authority_chain_cte("?1", AuthorityAsOf::Now);
    let chain_valid = authority_chain_valid_sql(AuthorityAsOf::Now);
    envelope
        .tx
        .query_row_cached(
            &format!(
                "WITH RECURSIVE {chain}
                 SELECT {chain_valid}
                    AND NOT EXISTS(
                            SELECT 1 FROM chain member WHERE member.object_id=?2
                        )"
            ),
            params![approval_object_id, subject_object_id],
            |row| row.get::<_, bool>(0),
        )
        .map_err(map_sqlite)
}

/// Whether no member of a valid `approval`'s chain cites bytes that the project of its scope, or one of the scope's set,
/// has given a class stricter than normal. Only a member that cites evidence and whose scope names a project, by an exact
/// value or a set, is asked: one that cites nothing, that has no scope, or whose scope has no such term gives no row and
/// stands. The predicate reads the class of the cited row alone, and an ingest by the project leaves that row as it is
/// where its holder cannot be told. The chain is the one at the commit `at`, which is today's at `i64::MAX`; a class is
/// always today's. For a member that is asked, the answer is no as well where the address of its cited row has been
/// overwritten, which a read at an earlier commit can meet and where nothing tells what class the project gave the bytes,
/// and where the scope's stored set is JSON of another shape than an array of strings, which names no project to ask
/// about; its set that is no JSON is an error.
fn chain_cites_normal(tx: &Transaction<'_>, approval: &str, at: i64) -> Result<bool, KernelError> {
    static SQL: LazyLock<String> = LazyLock::new(|| {
        let as_of = AuthorityAsOf::Snapshot(":governing_as_of");
        let chain = authority_chain_cte(":approval", as_of);
        format!(
            "WITH RECURSIVE {chain}
             SELECT DISTINCT iif(p.operator='exact',p.exact_value,iif(m.type='text'
                AND json_type(CAST(p.set_values AS TEXT))='array',m.value,NULL)),e.artifact_digest
             FROM chain CROSS JOIN decisions d ON d.object_id=chain.object_id
             CROSS JOIN evidence_meta e ON e.evidence_id=d.evidence_id
             CROSS JOIN scope_term p ON p.scope_id=d.scope_id
                AND p.dimension='project' AND p.operator IN ('exact','set')
             LEFT JOIN json_each(CAST(p.set_values AS TEXT)) m ON p.operator='set'"
        )
    });
    let mut statement = tx.prepare_cached(&SQL).map_err(map_sqlite)?;
    let bound = rusqlite::named_params! { ":governing_as_of": at, ":approval": approval };
    let cited = statement.query_map(bound, |row| row.try_into());
    for row in cited.map_err(map_sqlite)? {
        let (project, digest): (Option<String>, String) = row.map_err(map_sqlite)?;
        let Some(project) = project else {
            return Ok(false);
        };
        let open = (Sensitivity::Normal, crate::ProviderEgress::LocalOnly);
        if crate::cas::is_forgotten_address(&digest)
            || crate::cas::class_given_by(tx, &project, &digest, open)?.0 != Sensitivity::Normal
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The recursive table `chain(object_id,depth)` of approvals reachable from
/// `seed` through latest, current-policy, qualifying decisions, as of `as_of`.
/// A member's authority rests on two rows: its own latest decision and its
/// lineage's latest source-scoped decision, either of which may hold its
/// standing only through an approval it names. Both approvals join the chain,
/// so a lineage promoted by a since-revoked approval cannot keep an accepted
/// decision on it qualifying. Spelled without the `WITH RECURSIVE` keyword so a
/// caller can place it.
fn authority_chain_cte(seed: &str, as_of: AuthorityAsOf<'_>) -> String {
    let qualifies = approval_qualifies_predicate("chain.object_id", as_of);
    let latest = latest_subject_decision_predicate(as_of);
    let bound = as_of.bound("a");
    let lineage_latest = latest_lineage_decision_sql("lin", &as_of.bound("lin"));
    let lineage_bound = as_of.bound("l");
    let lineage_effective = maturity_rank_sql("l.effective_maturity");
    let lineage_ceiling = automatic_ceiling_rank_sql("l");
    format!(
        "chain(object_id,depth) AS (
             SELECT {seed},0
             UNION
             SELECT a.approval_object_id,chain.depth+1
             FROM chain
             JOIN admission_decisions a ON a.subject_object_id=chain.object_id
             WHERE a.approval_object_id IS NOT NULL
               AND a.commit_seq IS NOT NULL
               {bound}
               AND a.policy_revision={POLICY_REVISION}
               AND {latest}
               AND chain.depth<={MAX_AUTHORITY_CHAIN_DEPTH}
               AND {qualifies}
             UNION
             SELECT l.approval_object_id,chain.depth+1
             FROM chain
             JOIN object_registry o ON o.object_id=chain.object_id
             JOIN admission_decisions l ON l.admission_decision_id={lineage_latest}
             WHERE l.approval_object_id IS NOT NULL
               AND l.commit_seq IS NOT NULL
               {lineage_bound}
               AND l.policy_revision={POLICY_REVISION}
               AND {lineage_effective}>{lineage_ceiling}
               AND chain.depth<={MAX_AUTHORITY_CHAIN_DEPTH}
               AND {qualifies}
         )"
    )
}

/// Whether every member of `chain` qualifies and the chain is bounded: the
/// authority the seed holds is intact all the way to a root.
fn authority_chain_valid_sql(as_of: AuthorityAsOf<'_>) -> String {
    let member_qualifies = approval_qualifies_predicate("member.object_id", as_of);
    format!(
        "(SELECT COUNT(*) FROM chain)<={MAX_AUTHORITY_CHAIN_DEPTH}+1
         AND NOT EXISTS(SELECT 1 FROM chain member WHERE NOT {member_qualifies})"
    )
}

/// A scalar subquery: whether the approval named by `approval_column` held valid
/// authority at the snapshot. Authority is transitive and read at use, so a row
/// whose approval descends from one since revoked is served as if it named
/// none, whether or not the revocation's cascade has rewritten it yet.
fn approval_chain_valid_at_snapshot_sql(approval_column: &str) -> String {
    let as_of = AuthorityAsOf::Snapshot(":governing_as_of");
    let chain = authority_chain_cte(approval_column, as_of);
    let valid = authority_chain_valid_sql(as_of);
    format!(
        "(WITH RECURSIVE {chain}
          SELECT {approval_column} IS NOT NULL AND {valid})"
    )
}
// policy-digest:chain-end

/// The snapshot-bound authority check as SQL for readers outside this module.
/// Binds `:governing_as_of`; the policy digest covers the definition it wraps.
/// It judges the stored rows alone: the serving read also asks
/// [`chain_cites_normal`], so it can take an approval that this one calls valid as none.
pub(crate) fn supporting_approval_valid_sql(approval_column: &str) -> String {
    approval_chain_valid_at_snapshot_sql(approval_column)
}

/// The serving view's own-row selection at `:governing_as_of`, for readers
/// outside this module. The enclosing query must bind `o` to `object_registry`.
pub(crate) fn served_own_decision_sql(alias: &str) -> String {
    latest_own_decision_sql(alias, &format!("AND {alias}.commit_seq<=:governing_as_of"))
}

/// The serving view's lineage-row selection at `:governing_as_of`, for readers
/// outside this module. The enclosing query must bind `o` to `object_registry`.
pub(crate) fn served_lineage_decision_sql(alias: &str) -> String {
    latest_lineage_decision_sql(alias, &format!("AND {alias}.commit_seq<=:governing_as_of"))
}

/// A validated trigger reports the sensitivity it carries, which composes into the
/// admission so an observation cannot admit content less classified than itself.
///
/// `None` means the event has no trigger to satisfy, which is not a refusal.
type TriggerSensitivity = Option<Sensitivity>;

fn validate_trigger(
    envelope: &Envelope<'_>,
    event: &AdmissionEvent,
    facts: &SubjectFacts,
) -> Result<Option<TriggerSensitivity>, KernelError> {
    match event.kind {
        EventKind::CodeObserved | EventKind::ConfigObserved => {
            let Some(trigger_object_id) = event.trigger_object_id.as_deref() else {
                return Ok(None);
            };
            let trigger_object_id = identity(trigger_object_id)?;
            let expected = if event.kind == EventKind::CodeObserved {
                "code_present"
            } else {
                "config_present"
            };
            // The trigger's class is the stricter of the observation's own and
            // its backing evidence's: an observation recorded as normal over
            // secret evidence cannot admit content below the material that
            // supports it. That is the class, too, that the subject's own
            // project has given the evidence's bytes, whose row it may not be.
            let subject = match &facts.subject {
                AdmissionKey::Object(object_id) => Some(object_id),
                AdmissionKey::Candidate(_) | AdmissionKey::Lineage { .. } => None,
            };
            let classes: Option<[Option<String>; 4]> = envelope
                .tx
                .query_row_cached(
                    "SELECT observed.sensitivity_class,backing.sensitivity_class,
                            backing.artifact_digest,(
                                SELECT p.exact_value FROM decisions s JOIN scope_term p USING(scope_id)
                                WHERE s.object_id=?6 AND p.dimension='project')
                     FROM object_registry o
                     JOIN observations observed ON observed.object_id=o.object_id
                     LEFT JOIN evidence_meta backing
                            ON backing.evidence_id=observed.evidence_id
                     WHERE o.object_id=?1 AND o.object_kind='observation'
                       AND o.invalidated_commit_seq IS NULL
                       AND o.source_kind=?3
                       AND o.source_id=?4
                       AND o.source_revision=?5
                       AND observed.observation_kind=?2
                       AND observed.invalidated_commit_seq IS NULL
                       AND (
                           observed.evidence_id IS NULL
                           OR (
                               backing.evidence_id IS NOT NULL
                               AND backing.invalidated_commit_seq IS NULL
                           )
                       )",
                    params![
                        trigger_object_id,
                        expected,
                        facts.source_kind,
                        facts.source_id,
                        facts.source_revision,
                        subject
                    ],
                    |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?]),
                )
                .optional()
                .map_err(map_sqlite)?;
            match classes {
                Some([Some(observed), backing, digest, project]) => {
                    let mut sensitivity = sensitivity_from_ledger(&observed)?;
                    if let (Some(digest), Some(project)) = (digest, project) {
                        let (tx, class) =
                            (envelope.tx, (sensitivity, crate::ProviderEgress::LocalOnly));
                        (sensitivity, _) =
                            crate::cas::class_given_by(tx, &project, &digest, class)?;
                    }
                    if let Some(backing) = backing {
                        sensitivity = sensitivity.restrictive(sensitivity_from_ledger(&backing)?);
                    }
                    Ok(Some(Some(sensitivity)))
                }
                _ => Ok(None),
            }
        }
        // No writer records a passing artifact for an enforcement event, and a
        // bare evidence reference cannot establish that contract, so enforcement
        // resolves closed.
        EventKind::Enforce => Ok(None),
        _ => Ok(Some(None)),
    }
}

// policy-digest:serving-start
/// Column positions of one decision's group in the serving read's SELECT, so
/// `decided_row` indexes the row instead of matching column names.
struct DecidedColumns {
    maturity: usize,
    effective_maturity: usize,
    disposition: usize,
    visibility: usize,
    taint_class: usize,
    source_class: usize,
    policy_revision: usize,
    sensitivity_class: usize,
    approval_object_id: usize,
}

impl DecidedColumns {
    const fn starting_at(first: usize) -> Self {
        Self {
            maturity: first,
            effective_maturity: first + 1,
            disposition: first + 2,
            visibility: first + 3,
            taint_class: first + 4,
            source_class: first + 5,
            policy_revision: first + 6,
            sensitivity_class: first + 7,
            approval_object_id: first + 8,
        }
    }
}

const OWN_DECISION_COLUMNS: DecidedColumns = DecidedColumns::starting_at(10);
const LINEAGE_DECISION_COLUMNS: DecidedColumns = DecidedColumns::starting_at(19);
const ACCEPTED_DECISION_COLUMN: usize = 28;
const LINEAGE_HISTORY_RANK_COLUMN: usize = 29;
const OWN_COMMIT_SEQ_COLUMN: usize = 30;
const SCOPE_ID_COLUMN: usize = 31;
/// An idempotent ingest replay can tighten an artifact's classification on
/// `evidence_meta` without a commit-log row or a registry change, so the
/// served class folds that column in for evidence objects.
const EVIDENCE_SENSITIVITY_COLUMN: usize = 32;
/// The class of the evidence a decision or observation cites, read live for the
/// same reason as [`EVIDENCE_SENSITIVITY_COLUMN`]: a replay can tighten it after
/// the citing row was written, and the citing row is immutable.
const CITED_EVIDENCE_SENSITIVITY_COLUMN: usize = 33;
/// The strictest class among the evidence a decision's support events cite. A
/// replay can tighten that evidence after the decision and its events were
/// written, so serving reads the class live.
const SUPPORT_EVIDENCE_SENSITIVITY_COLUMN: usize = 34;
/// The classes of the observation that triggered the object's own admission and
/// of the evidence backing that observation, then the same pair for the lineage
/// admission. The admission folded them once when it was decided; serving folds
/// what they read today.
const TRIGGER_SENSITIVITY_COLUMNS: [usize; 4] = [35, 36, 37, 38];
const OWN_ADMISSION_DECISION_ID_COLUMN: usize = 39;
/// `o.object_kind` and `o.created_commit_seq`, at the positions `object_row_from` reads them from.
const OBJECT_KIND_COLUMN: usize = 1;
const CREATED_COMMIT_SEQ_COLUMN: usize = 6;
/// Groups the history rows of one object without reading its identifier text.
const OBJECT_ROWID_COLUMN: usize = 40;
const LAST_SERVED_COLUMN: usize = OBJECT_ROWID_COLUMN;
/// The first of the decision columns the page statement selects after the served columns, and their aliases in
/// column order.
const PAGE_DECISION_COLUMN: usize = LAST_SERVED_COLUMN + 1;
const PAGE_DECISION_ALIASES: [&str; 5] = [
    "dec_created_commit_seq",
    "dec_invalidated_commit_seq",
    "dec_payload_bytes",
    "dec_decision_payload",
    "dec_decision_kind",
];
/// The largest decision payload the page statement returns with its row. SQLite copies a result column's whole
/// value for every row it returns, so a larger payload is selected as NULL and its decision is read by id when a
/// page serves it.
const PAGE_PAYLOAD_INLINE_BYTES: u64 = 64 * 1024;

/// A text column's bytes borrowed from the row, `None` for SQL NULL.
fn bytes_column<'r>(
    row: &'r rusqlite::Row<'_>,
    index: usize,
) -> rusqlite::Result<Option<&'r [u8]>> {
    row.get_ref(index)?.as_bytes_or_null().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

/// A text column borrowed from the row, `None` for SQL NULL.
fn text_column<'r>(row: &'r rusqlite::Row<'_>, index: usize) -> rusqlite::Result<Option<&'r str>> {
    row.get_ref(index)?.as_str_or_null().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

fn sensitivity_from_rank(rank: i64) -> Sensitivity {
    usize::try_from(rank)
        .ok()
        .and_then(|index| Sensitivity::ALL.get(index))
        .copied()
        .unwrap_or(Sensitivity::Secret)
}

/// A named approval carries support only while its authority chain is
/// intact at the snapshot. A revoked root invalidates every grant below it
/// the moment it is revoked, so a row the cascade has not yet rewritten is
/// read as if it named no approval at all.
struct DecidedVisibility {
    unsupported: VisibilityRow,
    supported: VisibilityRow,
    approval_object_id: Option<String>,
}

impl DecidedVisibility {
    const AUDIT_ONLY: Self = Self {
        unsupported: VisibilityRow::AuditOnly,
        supported: VisibilityRow::AuditOnly,
        approval_object_id: None,
    };

    fn resolve(&self, approvals: &HashMap<String, bool>) -> VisibilityRow {
        let approval_valid = self
            .approval_object_id
            .as_deref()
            .is_some_and(|approval| approvals.get(approval).copied().unwrap_or(false));
        if approval_valid {
            self.supported
        } else {
            self.unsupported
        }
    }
}

/// The decision columns read once per row and shared by [`decided_row`] and the history fold.
struct DecidedTexts<'r> {
    policy_revision: Option<i64>,
    taint_class: Option<&'r [u8]>,
    source_class: Option<&'r [u8]>,
    sensitivity_class: Option<&'r [u8]>,
    maturity: Option<&'r [u8]>,
    effective_maturity: Option<&'r [u8]>,
}

impl<'r> DecidedTexts<'r> {
    fn read(row: &'r rusqlite::Row<'_>, columns: &DecidedColumns) -> rusqlite::Result<Self> {
        let policy_revision: Option<i64> = row.get(columns.policy_revision)?;
        if policy_revision.is_none() {
            return Ok(Self {
                policy_revision,
                taint_class: None,
                source_class: None,
                sensitivity_class: None,
                maturity: None,
                effective_maturity: None,
            });
        }
        Ok(Self {
            policy_revision,
            taint_class: bytes_column(row, columns.taint_class)?,
            source_class: bytes_column(row, columns.source_class)?,
            sensitivity_class: bytes_column(row, columns.sensitivity_class)?,
            maturity: bytes_column(row, columns.maturity)?,
            effective_maturity: bytes_column(row, columns.effective_maturity)?,
        })
    }
}

/// The strongest surface a single stored decision can justify, its sensitivity
/// ceiling, and whether the row could be interpreted at all. `None` when the
/// decision is absent.
fn decided_row(
    row: &rusqlite::Row<'_>,
    columns: &DecidedColumns,
    texts: &DecidedTexts<'_>,
) -> rusqlite::Result<Option<(DecidedVisibility, Sensitivity, bool)>> {
    let Some(revision) = texts.policy_revision else {
        return Ok(None);
    };
    let accepted_decision = row.get::<_, bool>(ACCEPTED_DECISION_COLUMN)?;
    let taint = texts
        .taint_class
        .and_then(|value| TaintClass::try_from(value).ok());
    let source = texts
        .source_class
        .and_then(|value| SourceClass::try_from(value).ok());
    let sensitivity = Sensitivity::from_stored_bytes(texts.sensitivity_class.unwrap_or_default());
    // A newer revision may attach meanings this binary cannot see, and a pairing
    // the evaluator forbids can only be corruption or an out-of-band write.
    let interpretable = revision <= POLICY_REVISION
        && match (source, taint) {
            (Some(source), Some(taint)) => source_allows_taint(source, taint),
            _ => false,
        };
    if !interpretable {
        return Ok(Some((
            DecidedVisibility::AUDIT_ONLY,
            Sensitivity::Secret,
            false,
        )));
    }
    let floor = taint.map_or(Sensitivity::Secret, sensitivity_floor);
    let stored = bytes_column(row, columns.visibility)?
        .and_then(|value| VisibilityRow::try_from(value).ok());
    let historical = texts
        .maturity
        .and_then(|value| Maturity::try_from(value).ok());
    let approval_object_id = row.get::<_, Option<String>>(columns.approval_object_id)?;
    let effective = texts.effective_maturity.map(Maturity::try_from);
    let disposition = bytes_column(row, columns.disposition)?.map(Disposition::try_from);
    let expected = |approval_valid: bool| match (effective, disposition) {
        // Support can only clamp what history earned, so effective above
        // historical is a state the evaluator cannot produce. Support above the
        // pairing's automatic ceiling is one the evaluator only reaches on a valid
        // approval, so a row that names none never earned it.
        (Some(Ok(effective)), Some(Ok(disposition)))
            if historical.is_some_and(|historical| effective.rank() <= historical.rank())
                && match (source, taint) {
                    (Some(source), Some(taint)) => {
                        effective.rank()
                            <= admission_ceiling(
                                EventKind::AcceptedAdr,
                                automatic_ceiling(source, taint),
                                accepted_decision,
                            )
                            .rank()
                            || approval_valid
                    }
                    _ => false,
                } =>
        {
            Some(visibility_row(effective, disposition))
        }
        _ => None,
    };
    let unsupported = served_visibility_row(stored, expected(false));
    let supported = if approval_object_id.is_some() {
        served_visibility_row(stored, expected(true))
    } else {
        unsupported
    };
    Ok(Some((
        DecidedVisibility {
            unsupported,
            supported,
            approval_object_id,
        },
        sensitivity.restrictive(floor),
        true,
    )))
}

// policy-digest:serving-end
/// The most rows a chunk read reserves room for before it reads any. A chunk gathers the rows its caller asks
/// for before it resolves their approvals, so the request is reserved once; a request above this grows the
/// vectors as rows arrive.
const CHUNK_ROWS_RESERVED: usize = 1 << 14;

#[cfg(feature = "test-support")]
thread_local! {
    static DOMAIN_READS_BY_COMMITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The decision rows that this thread's matching walk may still step to, of its store's budget of them.
    static WALK_ROWS_LEFT: std::cell::Cell<usize> = const { std::cell::Cell::new(usize::MAX) };
}

impl KernelStore {
    /// Returns and resets the number of domain reads this thread read by a scope's commits.
    #[cfg(feature = "test-support")]
    pub fn take_domain_reads_by_commits_for_test() -> usize {
        DOMAIN_READS_BY_COMMITS.with(|count| count.replace(0))
    }

    /// Holds each later matching walk of this store to `rows` decision rows that it steps to, of the scopes it
    /// tests and of any other, a row it steps to again counted again: a walk that steps to one more ends with
    /// [`KernelError::Deadline`], as it does at its budget's end. The statements that list and judge the scopes and
    /// that find a walk's first row read no decision row, and the budget does not count what they read; nor does it
    /// count a row that the walk's snapshot no longer holds, which a walk passes over.
    #[cfg(feature = "test-support")]
    pub fn set_matching_walk_rows_for_test(&self, rows: usize) {
        self.matching_walk_rows.store(rows, Ordering::SeqCst);
    }

    /// Which named objects have a governing stale or disputed mark at `requested`.
    /// The caller selects and authorizes the objects separately; this reads only their dispositions. The read ends at the
    /// deadline or interrupt of `budget` with [`KernelError::Deadline`].
    pub fn contest_marked_ids_as_of(
        &self,
        requested: i64,
        ids: &[String],
        budget: Option<&crate::applicability::EvalBudget>,
    ) -> Result<Vec<String>, KernelError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let reader = budget.map_or(SnapshotReader::Pooled, SnapshotReader::Limited);
        self.read_snapshot_with(requested, reader, |tx, _| {
            Self::contest_marked_at(tx, requested, ids)
        })
        .map(|(_, marked)| marked)
    }

    fn contest_marked_at(
        tx: &Transaction<'_>,
        requested: i64,
        ids: &[String],
    ) -> Result<Vec<String>, KernelError> {
        static SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT o.object_id FROM json_each(:ids) ids
                 JOIN object_registry o ON o.object_id=ids.value
                     AND o.created_commit_seq<=:governing_as_of
                 LEFT JOIN admission_decisions d ON d.admission_decision_id={own}
                 LEFT JOIN admission_decisions s ON s.admission_decision_id={lineage}
                 WHERE d.disposition IN (:stale,:disputed) OR s.disposition IN (:stale,:disputed)",
                own = served_own_decision_sql("own"),
                lineage = served_lineage_decision_sql("lineage"),
            )
        });
        let ids = serde_json::to_string(ids).map_err(|_| KernelError::InvalidInput)?;
        tx.prepare_cached(&SQL)
            .map_err(map_sqlite)?
            .query_map(
                rusqlite::named_params! {
                    ":ids": ids, ":governing_as_of": requested,
                    ":stale": Disposition::Stale.as_str(), ":disputed": Disposition::Disputed.as_str(),
                },
                |row| row.get(0),
            )
            .map_err(map_sqlite)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(map_sqlite)
    }

    /// Serving reads must use this filtered view; `known_as_of` remains an audit/replay view.
    ///
    /// An object serves only after it has its own committed decision.
    /// Visibility uses the latest committed object- or source-level decision
    /// at or before the snapshot — the same prior the writer evaluates against
    /// — so a newer source-level rejection overrides an earlier object-level
    /// admission.
    ///
    /// Rows fail closed when the classification pairing is rejected.
    /// Rows fail closed when `policy_revision` exceeds `POLICY_REVISION`.
    /// Rows fail closed when the decision's source lineage differs from the registry.
    /// Lower revisions keep the current surface mapping.
    pub fn visible_as_of(
        &self,
        surface: Surface,
        requested: i64,
    ) -> Result<VisibleAsOf, KernelError> {
        self.visible_as_of_in_scope(surface, requested, None, None)
    }

    /// [`Self::visible_as_of`] restricted to rows whose scope can match
    /// `scope.value` on `scope.dimension`, so a caller serving one value of
    /// that dimension never materializes rows that name another. The
    /// restriction is a superset of the scope algebra's verdict: a scope with
    /// no term on the dimension, a term whose operator the query cannot
    /// evaluate, and a redacted term are all kept for the caller to judge.
    ///
    /// `ids` narrows the read to the named objects before any row leaves SQL, so a targeted lookup stays cheap in a large scope.
    pub fn visible_as_of_in_scope(
        &self,
        surface: Surface,
        requested: i64,
        ids: Option<&[String]>,
        scope: Option<ScopeTermFilter<'_>>,
    ) -> Result<VisibleAsOf, KernelError> {
        self.visible_named_as_of(surface, requested, ids, scope, None, SnapshotReader::Pooled)
    }

    /// [`Self::visible_as_of_in_scope`] whose wait for a pooled reader and whose statements end at `budget`'s
    /// deadline or interrupt with [`KernelError::Deadline`], on a reader whose progress handler asks the budget. A read
    /// of `ids` under a `scope` takes the scopes it keeps from `lists`, and passes over the store's scope terms only
    /// where that slot holds no lists of the read's snapshot.
    pub fn visible_as_of_in_scope_within_budget(
        &self,
        surface: Surface,
        requested: i64,
        ids: Option<&[String]>,
        scope: Option<ScopeTermFilter<'_>>,
        lists: Option<&ScopeListSlot>,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<VisibleAsOf, KernelError> {
        let reader = SnapshotReader::Limited(budget);
        self.visible_named_as_of(surface, requested, ids, scope, lists, reader)
    }

    /// The rows [`Self::visible_as_of_in_scope`] describes, read on the reader `reader` names.
    fn visible_named_as_of(
        &self,
        surface: Surface,
        requested: i64,
        ids: Option<&[String]>,
        scope: Option<ScopeTermFilter<'_>>,
        lists: Option<&ScopeListSlot>,
        reader: SnapshotReader<'_>,
    ) -> Result<VisibleAsOf, KernelError> {
        let ids = ids
            .map(|ids| serde_json::to_string(ids).map_err(|_| KernelError::InvalidInput))
            .transpose()?;
        let selection = ids
            .as_deref()
            .map_or(ServedSelection::All, ServedSelection::Named);
        self.visible_selected_as_of(surface, requested, selection, scope, lists, reader)
    }

    /// A chunk of the rows that follow `after` in serving order, newest first, each decision object with its
    /// decision. The read stops at the end of the commit that brings the chunk to `min_rows` rows or its row
    /// text past `text_budget` bytes, each row counted as [`ChunkRow::text_bytes`]. A `min_rows` of zero reads as
    /// one, so a chunk that leaves rows unread holds a row to continue from. Read on from each chunk's last row
    /// until `exhausted`.
    ///
    /// With no `scope`, the chunks hold every row [`Self::visible_as_of_in_scope`] serves after `after`, read by
    /// a walk of the commits from the newest.
    ///
    /// With a `scope` term, the chunks hold, in the same order, every row whose own scope can match the term; a
    /// row with no scope, or whose scope has no term on the dimension, may be left out. A scope whose term on the
    /// dimension the statement cannot judge (a range, a redacted value, another operator) counts as one that can
    /// match, so a defect in such a scope or its rows can still fail a chunk. Where the rows that name a matching
    /// scope are at most `min_rows` and no more than the store's other rows, the read visits only the commits
    /// that created a decision or an observation of a matching scope, and keeps those scopes' rows alone
    /// ([`VisibleChunk::scope_commits`]); otherwise it walks every commit.
    ///
    /// `scope_commits` carries the form between the chunks of one read. `None` decides by the rule, at any
    /// position. A continuation of the same read, with `after` set, passes the `scope_commits` of the chunk it
    /// continues, so every chunk of the read takes its first chunk's form: `Some(true)` reads by the commits and
    /// `Some(false)` walks. A chunk with no `after` decides by the rule whatever it is passed. Pass a form only
    /// back to the read, at the same snapshot and term, that returned it.
    ///
    /// `own_scope` names the caller's own scope, which the chunk checks in its own read transaction before it
    /// reads a row: where the snapshot holds that scope, a stored term of it that does not load or decode fails
    /// the chunk, unless its readable, unredacted exact or set term on the term's dimension excludes the term's
    /// value for certain. A read passes it with its first chunk, whatever rows it then serves.
    #[allow(clippy::too_many_arguments)] // A continuation's form travels with its position and bounds.
    pub fn visible_chunk_as_of_in_scope(
        &self,
        surface: Surface,
        requested: i64,
        after: Option<ServingPosition<'_>>,
        min_rows: usize,
        text_budget: u64,
        scope: Option<ScopeTermFilter<'_>>,
        scope_commits: Option<bool>,
        own_scope: Option<&str>,
    ) -> Result<VisibleChunk, KernelError> {
        self.visible_chunk_with(
            SnapshotReader::Pooled,
            surface,
            requested,
            after,
            min_rows,
            text_budget,
            scope,
            scope_commits,
            own_scope,
        )
    }

    /// [`Self::visible_chunk_as_of_in_scope`] whose wait for a pooled reader and whose statements end at
    /// `budget`'s deadline or interrupt with [`KernelError::Deadline`]: the chunk is read on a reader whose
    /// progress handler asks the budget as its statements run, so a stopped chunk ends inside its statement and
    /// gives its reader back.
    #[allow(clippy::too_many_arguments)] // The unbounded read's arguments and the budget.
    pub fn visible_chunk_as_of_in_scope_within_budget(
        &self,
        surface: Surface,
        requested: i64,
        after: Option<ServingPosition<'_>>,
        min_rows: usize,
        text_budget: u64,
        scope: Option<ScopeTermFilter<'_>>,
        scope_commits: Option<bool>,
        own_scope: Option<&str>,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<VisibleChunk, KernelError> {
        self.visible_chunk_with(
            SnapshotReader::Limited(budget),
            surface,
            requested,
            after,
            min_rows,
            text_budget,
            scope,
            scope_commits,
            own_scope,
        )
    }

    /// The chunk [`Self::visible_chunk_as_of_in_scope`] describes, read on the reader `reader` names.
    #[allow(clippy::too_many_arguments)] // The chunk's arguments and its reader.
    fn visible_chunk_with(
        &self,
        reader: SnapshotReader<'_>,
        surface: Surface,
        requested: i64,
        after: Option<ServingPosition<'_>>,
        min_rows: usize,
        text_budget: u64,
        scope: Option<ScopeTermFilter<'_>>,
        scope_commits: Option<bool>,
        own_scope: Option<&str>,
    ) -> Result<VisibleChunk, KernelError> {
        let min_rows = min_rows.max(1);
        let scope_commits = scope_commits.filter(|_| after.is_some());
        let (tip, (scope_commits, (rows, exhausted))) =
            self.read_snapshot_with(requested, reader, |tx, _| {
                if let Some(own_scope) = own_scope {
                    crate::scope::check_scope_at(tx, own_scope, requested, scope)?;
                }
                // A read by the scope's commits, and the rule that chooses it, take the scopes that can match
                // the term as one list; a continuation of a walk needs none.
                let scopes = match (scope, scope_commits) {
                    (Some(term), None | Some(true)) => {
                        matching_scopes(tx, term).map_err(map_sqlite)?
                    }
                    _ => None,
                };
                let scopes = scopes.as_ref();
                let scope = match (scope, scope_commits) {
                    (Some(term), Some(true)) => ChunkScope::Commits(term, scopes),
                    (Some(term), None) if scope_rows_are_few(tx, term, scopes, min_rows)? => {
                        ChunkScope::Commits(term, scopes)
                    }
                    _ => ChunkScope::Walk(scope),
                };
                let chunk =
                    served_chunk(tx, surface, requested, after, min_rows, text_budget, scope)?;
                Ok((matches!(scope, ChunkScope::Commits(..)), chunk))
            })?;
        Ok(VisibleChunk {
            known_as_of: requested,
            tip,
            rows,
            exhausted,
            scope_commits,
        })
    }

    /// [`Self::visible_as_of_in_scope`] restricted to the decision objects of `domain_id`. The domain and kind are
    /// matched in SQL before any row is read, so rows of other domains are neither decoded nor counted against a
    /// caller's bounds, and a corrupt row outside the domain never fails this read. A stored scope term is no
    /// such row: with a `scope` term the read evaluates the terms on its dimension of every scope of the store,
    /// in any domain, so a term that fails that evaluation fails the read where a decision of the domain reaches
    /// its scope test, and a failure to read the scopes or their terms fails it for any domain.
    ///
    /// With a `scope` term the rows are the same whichever way the read reaches them, on a store the kernel
    /// wrote: its decisions name scopes the store holds, as the schema's foreign key requires, and its registry
    /// objects of kind `decision` have a row of `decisions` or, as an ingested artifact has, of `evidence_meta`.
    /// Where the stored decisions the scope prefilter can keep (those of a scope that can match the term, of a
    /// scope with no term on the dimension, and those with no scope) and the store's evidence rows are together
    /// at most half the domain's objects, the read visits only the commits that created such a decision of the
    /// domain or an artifact registered as one, so its cost follows those decisions, the evidence rows and the
    /// objects of those commits, and not the domain's other objects; otherwise it reads the domain through its
    /// index. It also reads through the index where the store holds more than 512 such scopes.
    pub fn visible_domain_decisions_as_of_in_scope(
        &self,
        surface: Surface,
        requested: i64,
        domain_id: &str,
        scope: Option<ScopeTermFilter<'_>>,
    ) -> Result<VisibleAsOf, KernelError> {
        self.visible_selected_as_of(
            surface,
            requested,
            ServedSelection::DomainDecisions(domain_id),
            scope,
            None,
            SnapshotReader::Pooled,
        )
    }

    /// [`Self::visible_domain_decisions_as_of_in_scope`] whose wait for a pooled reader ends at `budget`'s deadline or interrupt with [`KernelError::Deadline`].
    pub fn visible_domain_decisions_as_of_in_scope_within_budget(
        &self,
        surface: Surface,
        requested: i64,
        domain_id: &str,
        scope: Option<ScopeTermFilter<'_>>,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<VisibleAsOf, KernelError> {
        self.visible_selected_as_of(
            surface,
            requested,
            ServedSelection::DomainDecisions(domain_id),
            scope,
            None,
            SnapshotReader::Waited(budget),
        )
    }

    fn visible_selected_as_of(
        &self,
        surface: Surface,
        requested: i64,
        selection: ServedSelection<'_>,
        scope: Option<ScopeTermFilter<'_>>,
        lists: Option<&ScopeListSlot>,
        reader: SnapshotReader<'_>,
    ) -> Result<VisibleAsOf, KernelError> {
        let read = |tx: &Transaction<'_>, _: i64| {
            // Under a term, a domain read lists the scopes whose decisions the prefilter can keep, for its rule
            // and for the statement by their commits; where `kept_scopes` answers none, it reads through the
            // domain's index, as it did before the read had this choice.
            let scopes = match (selection, scope) {
                (ServedSelection::DomainDecisions(_), Some(term)) => kept_scopes(tx, term)?,
                _ => None,
            };
            let lists = match (selection, scope, lists) {
                (ServedSelection::Named(_), Some(term), Some(lists)) => {
                    lists.at(tx, self.incarnation(), term)?
                }
                _ => None,
            };
            let (selection, scope) = match (selection, &scopes) {
                (ServedSelection::Named(ids), _) if let Some(lists) = &lists => {
                    (ServedSelection::ScopedNamed(ids, &lists.kept), None)
                }
                (ServedSelection::DomainDecisions(domain_id), Some(scopes))
                    if domain_scope_rows_are_few(tx, scopes, domain_id)? =>
                {
                    #[cfg(feature = "test-support")]
                    DOMAIN_READS_BY_COMMITS.with(|count| count.set(count.get() + 1));
                    (
                        ServedSelection::ScopedDomainDecisions(domain_id, scopes),
                        None,
                    )
                }
                _ => (selection, scope),
            };
            let mut rows: Vec<VisibleRow> = served_rows(tx, surface, requested, selection, scope)?
                .into_iter()
                .filter_map(visible_row)
                .collect();
            rows.sort_unstable_by(|left, right| left.object.object_id.cmp(&right.object.object_id));
            Ok(rows)
        };
        let (tip, rows) = self.read_snapshot_with(requested, reader, read)?;
        Ok(VisibleAsOf {
            known_as_of: requested,
            tip,
            rows,
        })
    }

    /// The decisions created at or before `requested`, whose rows the snapshot still holds, that follow `after` in
    /// serving order under a scope that names `project`, and of those the ones whose stored payload `keeps` admits: the
    /// candidates of a read by ids. `keeps` is asked in no promised order.
    ///
    /// The walk reads the table `decisions`, the admissions of each decision it counts, and of a candidate the lengths of
    /// its registry texts and the commit its registry row names, where it has one, so a decision costs its step, a look
    /// at its own admissions, with its registry row where one of them hides it, and the caller's test of its payload,
    /// and no join of the served read. It does not compare that commit with the decision's own.
    /// A decision whose own newest admission at the snapshot hides it on every surface (one rejected, contradicted or
    /// quarantined, or of the class `secret`) is no candidate, and `keeps` is not handed its payload. The walk tests no
    /// other visibility and no snapshot bound beyond the creating and
    /// the invalidating commit: a candidate is a row to read by id, and that read decides what a surface serves, at the
    /// snapshot.
    /// It tests the decisions of each commit it reaches whole, and ends before the first commit that would bring
    /// the decisions it counted past `bounds.decisions`, or that follows once their stored payloads pass
    /// `bounds.payload_bytes`; it names that commit as [`MatchingDecisions::cut`]. A first commit that alone holds
    /// more is tested whole, so each call goes on past `after`. Where a bound would end the walk, it first asks the
    /// served read for the decisions it counted and those of that commit, and takes each that no surface serves, whatever
    /// hides it, out of the count and out of the candidates. So a walk ends where it would end in a store without them; a
    /// walk that no bound ends asks nothing and can hold such a candidate. A payload longer than `bounds.largest_payload` is
    /// not copied or tested: its decision is a candidate whatever it holds, unless its admission hides it as above, so
    /// the read by id judges it, and it counts toward both bounds.
    ///
    /// A decision is tested only under a scope that names `project` as a route's scope filter judges it: of the
    /// scopes the scope terms' statement keeps for the project's term `scope`, the walk loads each one's terms in
    /// its own transaction and judges them once, where it meets the scope's first decision in a commit it reaches.
    /// So no payload of another project's scope is read, and a kept scope whose terms do not load fails the walk
    /// that meets one of its decisions, whatever that decision's text holds, unless its id gives it to another reader
    /// ([`crate::ProjectScope::names_loaded`]). Where the scopes that can match are listed, the walk judges each of them ahead of its first row, and a scope whose terms do not load counts there
    /// as one that names `project`. Where one or two of them name it, as the shared scope and the scope of one
    /// principal do for a reader made by [`crate::ProjectScope::with_entity`], the walk reads their decisions through
    /// the scope index as one list, newest row first, and reads no row of another scope. Where none names it, the
    /// walk reads no decision. Two reads of that form do follow what other scopes hold, and neither reads a decision
    /// row: the terms of each listed scope, loaded to judge it, and the commit index's entries of one commit, the
    /// newest at or before the walk's position, whatever their scopes, read to find the walk's first row.
    /// The form by the scopes' rows rests on the rows
    /// of the table standing in the order of their commits, which the one writer keeps by appending. The store looks at
    /// that order as it is opened, and the walk asks whether another connection has written since. Where the order is
    /// not known so, the walk first passes over each row of the scopes it reads, and where one stands out of the order
    /// it reads the commit index instead, as it does where three or more of the scopes name `project`, and passes over
    /// each decision of another scope, and each scope id that is not UTF-8, before its payload is read.
    ///
    /// `own_scope` names the caller's own scope, which the walk checks first, in its own read transaction, as
    /// [`Self::visible_chunk_as_of_in_scope`] checks it, and behind it that of the `entity` that `project` resolves.
    ///
    /// The walk takes the scopes that can match the term from `lists`, and lists them itself where that slot answers
    /// no lists. Where they are more than a list keeps, it judges those that no exact `entity` term settles for
    /// another reader than `project`'s, by a stored value that reads as another's.
    ///
    /// `keeps` is handed each payload with its decision's object id, in serving order. It runs while the walk holds a
    /// pooled reader and its transaction: it does bounded work in memory and calls back into no store. `budget`
    /// stops the walk's statements between steps and cannot interrupt `keeps`. The walk asks it before each decision
    /// it tests: once it sees the budget's end it hands `keeps` no further payload; a payload already past that look can still reach `keeps`.
    ///
    /// The walk tests a commit's decisions once it has listed the commit whole and its bounds keep it, and tests each
    /// decision once. A walk of the scopes' rows reads a payload of at most 4 KiB with its
    /// row and holds one commit's payloads at a time, at most 32 MiB of them; every other payload is read by its row
    /// when it is tested.
    #[allow(clippy::too_many_arguments)] // The walk's position, bound and scopes travel with its test and budget.
    pub fn matching_decisions_within_budget(
        &self,
        requested: i64,
        after: Option<ServingPosition<'_>>,
        scope: ScopeTermFilter<'_>,
        project: &crate::ProjectScope,
        own_scope: Option<&str>,
        lists: &ScopeListSlot,
        bounds: WalkBounds,
        keeps: &mut dyn FnMut(&str, &[u8]) -> bool,
        budget: &crate::applicability::EvalBudget,
    ) -> Result<MatchingDecisions, KernelError> {
        const PAYLOAD_SQL: &str = "SELECT decision_payload FROM decisions WHERE rowid=:rowid";
        const TEXT_SQL: &str =
            "SELECT octet_length(dec.decision_kind)+COALESCE(octet_length(dec.scope_id),0)
                +COALESCE(octet_length(obj.object_id)+octet_length(obj.object_kind)
                    +octet_length(obj.domain_id)+octet_length(obj.source_kind)
                    +octet_length(obj.source_id),0),
                octet_length(dec.decision_id)+COALESCE(octet_length(dec.proposition_id),0)
                +COALESCE(octet_length(dec.anchor_id),0)+COALESCE(octet_length(dec.evidence_id),0)
                +octet_length(dec.object_id)+COALESCE(octet_length(dec.scope_id),0),
                obj.created_commit_seq
             FROM decisions dec LEFT JOIN object_registry obj ON obj.object_id=dec.object_id
             WHERE dec.rowid=:rowid";
        let read = |tx: &Transaction<'_>, tip| {
            #[cfg(feature = "test-support")]
            WALK_ROWS_LEFT.set(self.matching_walk_rows.load(Ordering::SeqCst));
            let of_entity = project.entity_scope_id();
            for own_scope in own_scope.into_iter().chain(of_entity.as_deref()) {
                crate::scope::check_scope_at(tx, own_scope, requested, Some(scope))?;
            }
            // An id that is not UTF-8 reads as one that the store does not hold, and leaves the others a list.
            let decoded =
                |scopes: &MatchingScopes| serde_json::from_str(&String::from_utf8_lossy(&scopes.0));
            let matching_scope_ids: Option<BTreeSet<String>> =
                match lists.at(tx, self.incarnation(), scope)? {
                    Some(lists) => Some(decoded(&lists.matching)),
                    None => (matching_scopes(tx, scope).map_err(map_sqlite)?)
                        .map(|scopes| decoded(&scopes)),
                }
                .transpose()
                .map_err(|_| KernelError::CorruptCanonicalRow)?;
            let mut judge = ScopeJudge {
                tx,
                project,
                term: scope,
                matching: matching_scope_ids.as_ref(),
                verdicts: HashMap::new(),
            };
            let new_walk = || MatchingWalk::new(after, requested, bounds);
            let mut tests = CommitTests {
                tx,
                test: &mut *keeps,
                by_row: tx.prepare_cached(PAYLOAD_SQL).map_err(map_sqlite)?,
                may_hide: tx
                    .prepare_cached(&ANY_HIDING_ADMISSION_SQL)
                    .map_err(map_sqlite)?,
                hides: tx
                    .prepare_cached(&OWN_ADMISSION_HIDES_SQL)
                    .map_err(map_sqlite)?,
                requested,
                largest_payload: bounds.largest_payload,
                budget,
                tested: 0,
                tested_bytes: 0,
            };
            // Of the scopes that can match, those the judge does not admit have no decision tested and no row read,
            // so they do not keep the walk off the ones that it does. A scope whose terms do not load counts as
            // admitted: the walk that meets a decision of it fails. A third admitted scope tells of too many to read
            // by their rows.
            let read: Vec<String> = match &matching_scope_ids {
                Some(listed) => (listed.iter())
                    .filter(|id| judge.admits(id).unwrap_or(true))
                    .take(3)
                    .cloned()
                    .collect(),
                None => reader_scopes(&mut judge)?,
            };
            let by_scope = match read[..] {
                // Where no scope is admitted, no decision is read.
                [] => Some(new_walk()),
                [_] | [_, _] => {
                    // Asked behind the first read of `tx`, whose snapshot then holds no write the answer leaves out.
                    let in_order = self.rows_known_in_order();
                    walk_scopes(tx, new_walk(), &read, in_order, &mut judge, &mut tests)?
                }
                _ => None,
            };
            let (walk, by_scope) = match by_scope {
                Some(walk) => (walk, true),
                None => {
                    let mut walk = new_walk();
                    walk_commits(tx, &mut walk, &mut judge, &mut tests)?;
                    (walk, false)
                }
            };
            let MatchingWalk { listed, cut, .. } = walk;
            // Both forms close the commits newest first, each in the order of its ids: serving order.
            debug_assert!(listed.is_sorted_by(|newer, older| newer.created >= older.created));
            let mut candidates = Vec::new();
            for row in listed {
                if row.kept {
                    let (text_bytes, unserved_bytes, registry_commit_seq): (i64, i64, _) = tx
                        .query_row_cached(
                            TEXT_SQL,
                            rusqlite::named_params! {":rowid": row.rowid},
                            |stored| Ok((stored.get(0)?, stored.get(1)?, stored.get(2)?)),
                        )
                        .map_err(map_sqlite)?;
                    candidates.push(MatchingCandidate {
                        created_commit_seq: row.created,
                        registry_commit_seq,
                        object_id: row.object_id,
                        payload_bytes: row.payload_bytes,
                        text_bytes: text_bytes.max(0) as u64,
                        unserved_bytes: unserved_bytes.max(0) as u64,
                    });
                }
            }
            Ok(MatchingDecisions {
                tip,
                candidates,
                cut,
                by_scope,
            })
        };
        self.read_snapshot_with(requested, SnapshotReader::Limited(budget), read)
            .map(|(_, found)| found)
    }

    /// The objects of `ids` that some surface serves at the snapshot `requested`, whatever hides the others, on a reader
    /// that `budget` limits. Ids whose served read fails for another cause than the budget count as served.
    pub fn served_among_within_budget(
        &self,
        requested: i64,
        ids: &[&str],
        budget: &crate::applicability::EvalBudget,
    ) -> Result<HashSet<String>, KernelError> {
        let reader = SnapshotReader::Limited(budget);
        let read = |tx: &Transaction<'_>, _| served_among(tx, requested, ids);
        Ok(self.read_snapshot_with(requested, reader, read)?.1)
    }

    /// Everything a dispatch decision for `candidates` needs, read in one
    /// snapshot at the tip: each object's state, the sensitivity the serving
    /// view folds onto it from its admission history, and the egress facts of
    /// the artifact the candidate names, over every holder's evidence. The tip is returned so the caller can key its
    /// answer to the snapshot every part of it came from.
    pub fn egress_candidates(
        &self,
        candidates: &[(String, Option<String>)],
        destination: ArtifactDestination,
    ) -> Result<(EgressSnapshot, Vec<EgressCandidate>), KernelError> {
        let named: Vec<(&str, Option<&str>)> = candidates
            .iter()
            .map(|(object_id, digest)| (object_id.as_str(), digest.as_deref()))
            .collect();
        self.egress_read(|tx, tip| {
            egress_candidates_tx(tx, tip, &named, destination, ArtifactFacts::OfEveryHolder)
        })
    }

    /// The state an egress verdict computed now would be keyed by, read
    /// without loading any candidate: the tip plus the classification
    /// generation, under the same seqlock discipline as `egress_candidates`.
    pub fn egress_snapshot(&self) -> Result<EgressSnapshot, KernelError> {
        let generation_before = self.classification_generation.load(Ordering::SeqCst);
        let tip = self.tip()?;
        let generation_after = self.classification_generation.load(Ordering::SeqCst);
        Ok(EgressSnapshot {
            tip,
            classification_generation: stable_generation(generation_before, generation_after),
        })
    }

    /// One read snapshot under the seqlock discipline of `egress_candidates`, so the returned snapshot says whether a classification merge overlapped everything `read` saw.
    pub(crate) fn egress_read<T>(
        &self,
        read: impl FnOnce(&Transaction<'_>, i64) -> Result<T, KernelError>,
    ) -> Result<(EgressSnapshot, T), KernelError> {
        let generation_before = self.classification_generation.load(Ordering::SeqCst);
        let (tip, value) = self.read_snapshot(0, read)?;
        let generation_after = self.classification_generation.load(Ordering::SeqCst);
        Ok((
            EgressSnapshot {
                tip,
                classification_generation: stable_generation(generation_before, generation_after),
            },
            value,
        ))
    }

    /// [`Self::egress_read`] whose reader wait and statements stop at `limit` with `KernelError::Deadline`.
    pub(crate) fn egress_read_within<T>(
        &self,
        limit: &super::open::AcquireLimit,
        read: impl FnOnce(&Transaction<'_>, i64) -> Result<T, KernelError>,
    ) -> Result<(EgressSnapshot, T), KernelError> {
        let mut reader = self.reader_with_limit(limit)?;
        let generation_before = self.classification_generation.load(Ordering::SeqCst);
        let tx = reader.transaction(rusqlite::TransactionBehavior::Deferred)?;
        let tip = super::commit_read::tip(&tx).map_err(map_sqlite)?;
        let value = read(&tx, tip)?;
        tx.commit()?;
        let generation_after = self.classification_generation.load(Ordering::SeqCst);
        Ok((
            EgressSnapshot {
                tip,
                classification_generation: stable_generation(generation_before, generation_after),
            },
            value,
        ))
    }
}

/// A decision a matching walk lists to test.
struct ListedDecision {
    created: i64,
    object_id: String,
    rowid: i64,
    payload_bytes: u64,
    /// Where [`MatchingWalk::payloads`] holds the stored payload, until the commit is closed; `None` where the walk
    /// did not keep it with the row.
    payload: Option<std::ops::Range<usize>>,
    /// Whether the decision is a candidate, once its commit is closed.
    kept: bool,
}

/// Whether the admission `a` alone hides its object on every surface: its visibility is one that no surface serves, or
/// its class is `secret`. The served read only restricts what an object's own newest admission allows.
fn hides_everywhere_sql() -> String {
    format!(
        "(a.visibility NOT IN ('{}','{}') OR a.sensitivity_class='{}')",
        VisibilityRow::Automatic.as_str(),
        VisibilityRow::ExplicitLabeled.as_str(),
        Sensitivity::Secret.as_str(),
    )
}

/// Whether any admission of the object `:object_id` at the snapshot hides it so. Where none does, its newest one does
/// not, and a walk asks no more.
static ANY_HIDING_ADMISSION_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT EXISTS(SELECT 1 FROM admission_decisions a
             WHERE a.subject_object_id=:object_id AND a.commit_seq<=:governing_as_of AND {})",
        hides_everywhere_sql()
    )
});

/// Whether the admission that the served read takes for the newest of the object `:object_id` itself hides it so.
static OWN_ADMISSION_HIDES_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT EXISTS(SELECT 1 FROM object_registry o
             JOIN admission_decisions a ON a.admission_decision_id={}
             WHERE o.object_id=:object_id AND {})",
        served_own_decision_sql("own"),
        hides_everywhere_sql()
    )
});

/// The test of a matching walk's decisions, with the statements that read a payload by its row and judge a decision's
/// own admissions at the snapshot `requested`.
struct CommitTests<'a, 't> {
    tx: &'a Transaction<'t>,
    test: &'a mut dyn FnMut(&str, &[u8]) -> bool,
    by_row: rusqlite::CachedStatement<'t>,
    may_hide: rusqlite::CachedStatement<'t>,
    hides: rusqlite::CachedStatement<'t>,
    requested: i64,
    largest_payload: u64,
    budget: &'a crate::applicability::EvalBudget,
    /// The decisions counted, those left untested among them, and their payload bytes: what the bounds are held to.
    tested: usize,
    tested_bytes: u64,
}

impl CommitTests<'_, '_> {
    /// Whether the walk passes over the decision `row` of the commit `created` because its object id does not read and no
    /// surface serves it. The row does not say which record it is, and the registry does: one of the decisions that the
    /// commit created and that no typed row names. Where a surface serves one of these, or there is none, the row can be
    /// one that the reader may see, and its listing fails.
    fn passes_over_unnamed(
        &self,
        row: &rusqlite::Row<'_>,
        created: i64,
    ) -> Result<bool, KernelError> {
        const UNNAMED_SQL: &str = "SELECT o.object_id FROM object_registry o
             WHERE o.created_commit_seq=?1 AND o.object_kind='decision'
               AND NOT EXISTS(SELECT 1 FROM decisions d WHERE d.object_id=o.object_id)
               AND NOT EXISTS(SELECT 1 FROM evidence_meta e WHERE e.object_id=o.object_id)";
        if text_column(row, 1).is_ok() {
            return Ok(false);
        }
        let mut statement = self.tx.prepare_cached(UNNAMED_SQL).map_err(map_sqlite)?;
        let unnamed: Vec<String> = statement
            .query_map([created], |row| row.get(0))
            .and_then(Iterator::collect)
            .map_err(map_sqlite)?;
        let ids: Vec<&str> = unnamed.iter().map(String::as_str).collect();
        Ok(!ids.is_empty() && served_among(self.tx, self.requested, &ids)?.is_empty())
    }

    /// Whether the decision `row` is a candidate: one whose payload is longer than the walk reads, or one the test
    /// keeps. One whose own newest admission hides it on every surface is none, and its payload is not tested, so that
    /// the time of a walk does not follow whether it holds a term of the query. `read` is its
    /// payload where the listing read it with the row; any other is read here by its row.
    fn keeps(&mut self, row: &ListedDecision, read: Option<&[u8]>) -> Result<bool, KernelError> {
        // The progress handler asks the budget once in a thousand steps of a statement, and a payload's lookup
        // takes few, so the walk asks it here, before each decision it tests.
        if self.budget.is_exhausted() {
            return Err(KernelError::Deadline);
        }
        self.tested += 1;
        self.tested_bytes += row.payload_bytes;
        let at_snapshot = rusqlite::named_params! {
            ":object_id": row.object_id, ":governing_as_of": self.requested,
        };
        let asks = |statement: &mut rusqlite::CachedStatement<'_>| {
            (statement.query_row(at_snapshot, |answer| answer.get::<_, bool>(0)))
                .map_err(map_sqlite)
        };
        if asks(&mut self.may_hide)? && asks(&mut self.hides)? {
            return Ok(false);
        }
        if row.payload_bytes > self.largest_payload {
            return Ok(true);
        }
        if let Some(payload) = read {
            return Ok((self.test)(&row.object_id, payload));
        }
        let test = &mut *self.test;
        self.by_row
            .query_row(rusqlite::named_params! {":rowid": row.rowid}, |stored| {
                let payload = bytes_column(stored, 0)?.unwrap_or_default();
                Ok(test(&row.object_id, payload))
            })
            .map_err(map_sqlite)
    }
}

/// The decisions a matching walk lists to test, in commits whole, and the commit it ends before.
struct MatchingWalk<'a> {
    after: Option<ServingPosition<'a>>,
    /// The snapshot: a decision row it no longer holds is no candidate.
    requested: i64,
    /// The newest commit the walk reads.
    from: i64,
    bounds: WalkBounds,
    listed: Vec<ListedDecision>,
    /// How many of `listed`, from the first on, the served read has answered for ([`Self::leave_out_unserved`]).
    known_served: usize,
    /// The payloads read with their rows of the commit the walk is in, one behind the other; emptied at its close.
    payloads: Vec<u8>,
    /// The decisions listed of the commit the walk is in.
    commit: Vec<ListedDecision>,
    current: Option<i64>,
    cut: Option<i64>,
}

impl<'a> MatchingWalk<'a> {
    fn new(after: Option<ServingPosition<'a>>, requested: i64, bounds: WalkBounds) -> Self {
        Self {
            after,
            requested,
            from: after.map_or(requested, |after| after.created_commit_seq.min(requested)),
            bounds,
            listed: Vec::new(),
            known_served: 0,
            payloads: Vec::new(),
            commit: Vec::new(),
            current: None,
            cut: None,
        }
    }

    /// Whether the walk goes on to a decision of commit `created`. A decision of another commit than the one the
    /// walk is in ends that one, as [`Self::close`] does.
    fn enters(
        &mut self,
        created: i64,
        tests: &mut CommitTests<'_, '_>,
    ) -> Result<bool, KernelError> {
        #[cfg(feature = "test-support")]
        WALK_ROWS_LEFT
            .with(|left| left.get().checked_sub(1).map(|rows| left.set(rows)))
            .ok_or(KernelError::Deadline)?;
        if self.current != Some(created) {
            if !self.close(tests)? {
                return Ok(false);
            }
            // A closed commit leaves none of its payloads with the walk.
            debug_assert!(self.payloads.is_empty());
            self.current = Some(created);
        }
        Ok(true)
    }

    /// Ends the commit the walk is in, and answers whether the walk goes on. Its decisions are listed, unless those
    /// not counted yet would bring the decisions counted past the bound, or the payloads counted have passed theirs, where
    /// the walk ends before that commit; the first commit a walk lists and one with none left to count end no walk. The
    /// decisions of a listed commit are tested here, by their ids; those of the commit the walk ends before are not.
    fn close(&mut self, tests: &mut CommitTests<'_, '_>) -> Result<bool, KernelError> {
        if self.is_past_its_bound(tests) {
            self.leave_out_unserved(tests)?;
            if self.is_past_its_bound(tests) {
                self.cut = self.current;
                return Ok(false);
            }
        }
        self.commit
            .sort_unstable_by(|left, right| left.object_id.cmp(&right.object_id));
        for row in &mut self.commit {
            let read = row.payload.take().map(|payload| &self.payloads[payload]);
            row.kept = tests.keeps(row, read)?;
        }
        // The walk held no more of the commit's payloads than its bound.
        debug_assert!(self.payloads.len() as u64 <= WALK_COPIED_BYTES);
        self.payloads.clear();
        self.listed.append(&mut self.commit);
        Ok(true)
    }

    /// Whether the decisions of the commit the walk is in would bring those counted past a bound.
    fn is_past_its_bound(&self, tests: &CommitTests<'_, '_>) -> bool {
        let untested = self.commit.len();
        untested > 0
            && !self.listed.is_empty()
            && (tests.tested + untested > self.bounds.decisions
                || tests.tested_bytes > self.bounds.payload_bytes)
    }

    /// Takes out of the walk, and out of what it counted, each decision that no surface serves at the snapshot, whatever
    /// hides it, as the served read answers for them. So no such decision says where the walk ends, nor how many calls
    /// read on behind it. A walk asks where a bound would end it, so one that reads to its last row asks nothing.
    fn leave_out_unserved(&mut self, tests: &mut CommitTests<'_, '_>) -> Result<(), KernelError> {
        let asked = self.listed.split_off(self.known_served);
        let ids: Vec<&str> = (asked.iter().chain(&self.commit))
            .map(|row| row.object_id.as_str())
            .collect();
        let served = served_among(tests.tx, self.requested, &ids)?;
        for row in asked {
            if served.contains(&row.object_id) {
                self.listed.push(row);
            } else {
                tests.tested -= 1;
                tests.tested_bytes -= row.payload_bytes;
            }
        }
        self.known_served = self.listed.len();
        self.commit.retain(|row| served.contains(&row.object_id));
        Ok(())
    }

    /// Whether a decision stands at or before the walk's position, which the walk passes over before it judges the
    /// decision's scope, so a scope met only there loads nothing. It compares the stored id's bytes, as a text id
    /// orders, so an id it passes over is never decoded.
    fn passed(&self, created: i64, object_id: Option<&[u8]>) -> bool {
        self.after.is_some_and(|after| {
            created == after.created_commit_seq
                && object_id.is_some_and(|object_id| object_id <= after.object_id.as_bytes())
        })
    }

    /// Lists the decision of a row of either form's statement, of the commit the walk is in. `payload` is the
    /// stored payload where the statement read it with the row: the walk keeps it while the commit's payloads stay
    /// within [`WALK_COPIED_BYTES`].
    fn list(&mut self, row: &rusqlite::Row<'_>, payload: Option<&[u8]>) -> rusqlite::Result<()> {
        if let Some(object_id) = text_column(row, 1)? {
            let start = self.payloads.len();
            let payload = payload
                .filter(|payload| (start + payload.len()) as u64 <= WALK_COPIED_BYTES)
                .map(|payload| {
                    self.payloads.extend_from_slice(payload);
                    start..self.payloads.len()
                });
            self.commit.push(ListedDecision {
                created: row.get(0)?,
                object_id: object_id.to_owned(),
                rowid: row.get(2)?,
                payload_bytes: row.get::<_, i64>(3)?.max(0) as u64,
                payload,
                kept: false,
            });
        }
        Ok(())
    }
}

/// The longest stored payload a walk of the scopes' rows reads with the row, in its listing, which spares the
/// statement that finds the row again. A working value: it was measured with payloads of about 1,000 bytes alone.
const WALK_INLINE_PAYLOAD_BYTES: u64 = 4 * 1024;

/// The most bytes of payloads read with their rows that a walk holds of one commit, which can hold any number of
/// decisions: what 8,192 of the longest take.
const WALK_COPIED_BYTES: u64 = 8_192 * WALK_INLINE_PAYLOAD_BYTES;

/// Which scopes a matching walk tests the decisions of: those the scope terms' statement keeps for the term and
/// whose terms, loaded in the walk's transaction, name the project, each scope judged once.
struct ScopeJudge<'a, 't> {
    tx: &'a Transaction<'t>,
    project: &'a crate::ProjectScope,
    term: ScopeTermFilter<'a>,
    /// The scopes the statement keeps, or `None` where they are found scope by scope.
    matching: Option<&'a BTreeSet<String>>,
    verdicts: HashMap<String, bool>,
}

impl ScopeJudge<'_, '_> {
    /// With no list it refuses each scope that [`READER_SQL`] leaves out, and `CASE` then reads no stored set of it.
    fn admits(&mut self, scope_id: &str) -> Result<bool, KernelError> {
        static KEPT_SQL: LazyLock<String> = LazyLock::new(|| {
            format!(
                "SELECT CASE WHEN EXISTS(SELECT 1 FROM ({}) WHERE scope_id=:scope_id)
                        THEN EXISTS(SELECT 1 FROM ({}) WHERE scope_id=:scope_id) ELSE 0 END",
                *READER_SQL,
                matching_scopes_sql()
            )
        });
        if let Some(verdict) = self.verdicts.get(scope_id) {
            return Ok(*verdict);
        }
        let kept = match self.matching {
            Some(ids) => ids.contains(scope_id),
            None => self
                .tx
                .query_row_cached(
                    &KEPT_SQL,
                    rusqlite::named_params! {
                        ":scope_dimension": self.term.dimension.as_str(),
                        ":scope_value": self.term.value,
                        ":entity": self.project.entity(),
                        ":scope_id": scope_id,
                    },
                    |row| row.get(0),
                )
                .map_err(map_sqlite)?,
        };
        let verdict = kept && self.project.names_stored_in(self.tx, scope_id)?;
        self.verdicts.insert(scope_id.to_owned(), verdict);
        Ok(verdict)
    }
}

/// The scopes that a walk with no list asks its judge about: those that [`matching_scopes_sql`] can keep, of an exact
/// value by the same test and of any other term whatever it holds, without those that an exact `entity` term
/// settles for another reader than the walk's: the scopes of the other principals of a project. So its time follows
/// the number of scopes the store holds. A term settles so where its stored value is text of printable ASCII, is not
/// empty and is not the reader's own, a part of what [`crate::ProjectScope::names_stored`] answers for with no load of
/// the scope. Any other value, one that does not read as text among them, leaves its scope to the judge.
static READER_SQL: LazyLock<String> = LazyLock::new(|| {
    format!(
        "SELECT DISTINCT t.scope_id FROM scope_term t
              WHERE t.dimension=:scope_dimension
                AND (t.operator<>'exact' OR t.set_values IS NOT NULL OR t.exact_value=:scope_value OR {} OR {})
                AND NOT EXISTS(SELECT 1 FROM scope_term e WHERE e.scope_id=t.scope_id AND e.dimension='entity'
                               AND e.operator='exact' AND e.exact_value IS NOT :entity
                               AND typeof(e.exact_value)='text' AND e.exact_value<>''
                               AND e.exact_value NOT GLOB '*[^ -~]*'
                               AND length(e.exact_value)=octet_length(e.exact_value))",
        crate::redaction::sql_contains_redaction_placeholder(":scope_value"),
        crate::redaction::sql_contains_redaction_placeholder("t.exact_value")
    )
});

/// The scopes that `judge`, which has no list, admits, at most three. One whose terms do not load counts as admitted,
/// and an id that is not UTF-8 names no scope that the walk reads. The judge keeps no scope that it refuses here,
/// which each scope of the store can be.
fn reader_scopes(judge: &mut ScopeJudge<'_, '_>) -> Result<Vec<String>, KernelError> {
    let params = rusqlite::named_params! {
        ":scope_dimension": judge.term.dimension.as_str(),
        ":scope_value": judge.term.value,
        ":entity": judge.project.entity(),
    };
    let mut statement = judge.tx.prepare_cached(&READER_SQL).map_err(map_sqlite)?;
    let mut rows = statement.query(params).map_err(map_sqlite)?;
    let mut read = Vec::new();
    while let Some(row) = rows.next().map_err(map_sqlite)? {
        let id = row.get_ref(0).map_err(map_sqlite)?.as_str();
        read.extend(
            id.ok()
                .filter(|id| judge.admits(id).unwrap_or(true))
                .map(str::to_owned),
        );
        judge.verdicts.retain(|_, admitted| *admitted);
        if read.len() == 3 {
            break;
        }
    }
    Ok(read)
}

/// Whether a decision row of the store stands out of the order of the commits, or a later one that this build appends
/// could: past the greatest rowid the engine numbers a row at random, and a commit past the log's tip is newer than
/// the next one. No seek tells it, since any one row can stand so: this reads each entry of the commit index once.
pub(crate) fn rows_out_of_order(store: &rusqlite::Connection) -> rusqlite::Result<bool> {
    let mut commits = store.prepare(
        "SELECT MIN(rowid),MAX(rowid),
                created_commit_seq>(SELECT COALESCE(MAX(commit_seq),0) FROM commit_log)
         FROM decisions INDEXED BY idx_decisions_known_as_of
         GROUP BY created_commit_seq ORDER BY created_commit_seq",
    )?;
    let mut commits = commits.query([])?;
    let mut last = i64::MIN;
    while let Some(row) = commits.next()? {
        if row.get::<_, i64>(0)? < last || row.get(2)? {
            return Ok(true);
        }
        last = row.get(1)?;
    }
    // The answer stands until the next look, so each row appended by then needs a number behind this one and under the
    // greatest: 2^62 are left, more than a store appends.
    Ok(last > 1 << 62)
}

/// The rows of two scopes, one arm a scope, which the scope index gives each in the order of its rowids, so the two
/// merge into one list in that order with no sort. A scope bound as NULL gives no row. Each row names its arm, and
/// says last whether the snapshot `:requested` no longer holds it: such a row carries no payload, and the walk passes
/// over it. The arms do not leave it out themselves. The scope index holds no invalidation, so an arm that did
/// would read on through its retired rows to its first standing one before the statement gave its first row,
/// whatever the other arm holds ahead of them.
static SCOPE_ROWS_SQL: LazyLock<String> = LazyLock::new(|| {
    let arm = |arm: u8| {
        format!(
            "SELECT created_commit_seq,object_id,rowid,length(decision_payload),
                    CASE WHEN length(decision_payload)<=:inline{arm}
                          AND (invalidated_commit_seq IS NULL OR invalidated_commit_seq>:requested)
                         THEN decision_payload END,{arm},
                    invalidated_commit_seq IS NOT NULL AND invalidated_commit_seq<=:requested
             FROM decisions INDEXED BY idx_decisions_scope_fk
             WHERE scope_id=:scope{arm} AND rowid<=:last_row"
        )
    };
    format!("{} UNION ALL {} ORDER BY 3 DESC", arm(0), arm(1))
});

/// Walks the decisions of `scopes`, one or two, through the scope index as one list, newest row first, behind the
/// last row of the newest commit the walk reads, and reads no row of another scope. It enters a row's commit and
/// then asks `judge` for the row's scope, where the walk meets that scope's first decision behind its position, as
/// the walk by the commit index does; a scope the judge does not admit is read no further. The walk rests on the rows
/// standing in the order of their commits. Where the store is not known to hold them so (`in_order`), it first passes
/// over every row of the scopes, and answers `None`, for the walk to be made by the commit index, where one stands
/// out of that order: under a row of an older commit, or on the other side of the walk's first row than its commit.
fn walk_scopes<'a>(
    tx: &Transaction<'_>,
    mut walk: MatchingWalk<'a>,
    scopes: &[String],
    in_order: bool,
    judge: &mut ScopeJudge<'_, '_>,
    tests: &mut CommitTests<'_, '_>,
) -> Result<Option<MatchingWalk<'a>>, KernelError> {
    const NEWEST_COMMIT_SQL: &str = "SELECT created_commit_seq
         FROM decisions INDEXED BY idx_decisions_known_as_of
         WHERE created_commit_seq<=:from ORDER BY created_commit_seq DESC LIMIT 1";
    const LAST_ROW_SQL: &str = "SELECT MAX(rowid)
         FROM decisions INDEXED BY idx_decisions_known_as_of WHERE created_commit_seq=:commit";
    // The statement has two arms: any other number of scopes is the commit index's to read.
    let mut arms = match scopes {
        [only] => [Some(only.as_str()), None],
        [first, second] => [Some(first.as_str()), Some(second.as_str())],
        _ => return Ok(None),
    };
    let newest: Option<i64> = tx
        .query_row_cached(
            NEWEST_COMMIT_SQL,
            rusqlite::named_params! {":from": walk.from},
            |row| row.get(0),
        )
        .optional()
        .map_err(map_sqlite)?;
    let Some(newest) = newest else {
        return Ok(Some(walk));
    };
    let mut last_row: i64 = tx
        .query_row_cached(
            LAST_ROW_SQL,
            rusqlite::named_params! {":commit": newest},
            |row| row.get(0),
        )
        .map_err(map_sqlite)?;
    // A payload past the longest one the walk reads is never read, here as by its row.
    let inline = walk.bounds.largest_payload.min(WALK_INLINE_PAYLOAD_BYTES) as i64;
    let mut statement = tx.prepare_cached(&SCOPE_ROWS_SQL).map_err(map_sqlite)?;
    if !in_order {
        let mut rows = statement
            .query(rusqlite::named_params! {
                ":scope0": arms[0], ":inline0": -1, ":scope1": arms[1], ":inline1": -1,
                ":last_row": i64::MAX, ":requested": walk.requested,
            })
            .map_err(map_sqlite)?;
        let mut newer = i64::MAX;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let created: i64 = row.get(0).map_err(map_sqlite)?;
            let is_past = row.get::<_, i64>(2).map_err(map_sqlite)? > last_row;
            if created > newer || is_past != (created > walk.from) {
                return Ok(None);
            }
            newer = created;
        }
    }
    // No payload of a scope is read before the scope is judged: its arm first runs with a bound no payload meets, up
    // to the row at which the walk judges the scope, and the statement runs again from that row on, with the scope's
    // payloads where it is admitted and without its arm where it is not.
    let mut is_judged = [false; 2];
    'run: loop {
        let inline_of = |arm: usize| if is_judged[arm] { inline } else { -1 };
        let mut rows = statement
            .query(rusqlite::named_params! {
                ":scope0": arms[0],
                ":inline0": inline_of(0),
                ":scope1": arms[1],
                ":inline1": inline_of(1),
                ":last_row": last_row,
                ":requested": walk.requested,
            })
            .map_err(map_sqlite)?;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            // A row that the snapshot no longer holds is no row of the walk: it enters no commit, has no scope judged
            // and counts toward no bound.
            if row.get(6).map_err(map_sqlite)? {
                continue;
            }
            let created: i64 = row.get(0).map_err(map_sqlite)?;
            debug_assert!(created <= walk.current.unwrap_or(walk.from));
            // Entering the row's commit closes the one before it, which can end the walk there, before the row's
            // scope is judged: a scope whose terms do not load fails the walks that the walk by commits fails.
            if !walk.enters(created, tests)? {
                return Ok(Some(walk));
            }
            if walk.passed(
                created,
                row.get_ref(1)
                    .map_err(map_sqlite)?
                    .as_bytes_or_null()
                    .ok()
                    .flatten(),
            ) {
                continue;
            }
            let arm = usize::from(row.get::<_, bool>(5).map_err(map_sqlite)?);
            if !is_judged[arm] {
                // What the statement returned holds no payload of a scope not judged yet.
                debug_assert_eq!(row.get_ref(4), Ok(rusqlite::types::ValueRef::Null));
                if let Some(scope_id) = arms[arm]
                    && !judge.admits(scope_id)?
                {
                    arms[arm] = None;
                }
                is_judged[arm] = true;
                last_row = row.get(2).map_err(map_sqlite)?;
                continue 'run;
            }
            if tests.passes_over_unnamed(row, created)? {
                continue;
            }
            let payload = bytes_column(row, 4).map_err(map_sqlite)?;
            walk.list(row, payload).map_err(map_sqlite)?;
        }
        walk.close(tests)?;
        return Ok(Some(walk));
    }
}

/// Walks every decision through the commit index, newest commit first, and lists those of a scope `judge` admits.
fn walk_commits(
    tx: &Transaction<'_>,
    walk: &mut MatchingWalk<'_>,
    judge: &mut ScopeJudge<'_, '_>,
    tests: &mut CommitTests<'_, '_>,
) -> Result<(), KernelError> {
    const ROWS_SQL: &str =
        "SELECT created_commit_seq,object_id,rowid,length(decision_payload),scope_id
         FROM decisions INDEXED BY idx_decisions_known_as_of
         WHERE created_commit_seq<=:from
           AND (invalidated_commit_seq IS NULL OR invalidated_commit_seq>:requested)
         ORDER BY created_commit_seq DESC";
    let mut statement = tx.prepare_cached(ROWS_SQL).map_err(map_sqlite)?;
    let mut rows = statement
        .query(rusqlite::named_params! {":from": walk.from, ":requested": walk.requested})
        .map_err(map_sqlite)?;
    while let Some(row) = rows.next().map_err(map_sqlite)? {
        let created: i64 = row.get(0).map_err(map_sqlite)?;
        if !walk.enters(created, tests)? {
            return Ok(());
        }
        // A scope id that is null or not UTF-8 names no scope the walk can judge, so its decision is passed over.
        let Ok(Some(scope_id)) = row.get_ref(4).map_err(map_sqlite)?.as_str_or_null() else {
            continue;
        };
        if walk.passed(
            created,
            row.get_ref(1)
                .map_err(map_sqlite)?
                .as_bytes_or_null()
                .ok()
                .flatten(),
        ) {
            continue;
        }
        if judge.admits(scope_id)? && !tests.passes_over_unnamed(row, created)? {
            walk.list(row, None).map_err(map_sqlite)?;
        }
    }
    walk.close(tests)?;
    Ok(())
}

/// The state, the served class and the artifact's facts of each of
/// `candidates`, in their order, as `tx` sees them at `tip`. `artifact_facts`
/// says whose evidence the facts are read from. Under
/// [`ArtifactFacts::Judged`] an object that no surface serves gets none, since
/// its verdict is settled ahead of them.
///
/// Returns `InvalidInput` where any candidate names a malformed digest.
pub(crate) fn egress_candidates_tx(
    tx: &Transaction<'_>,
    tip: i64,
    candidates: &[(&str, Option<&str>)],
    destination: ArtifactDestination,
    artifact_facts: ArtifactFacts<'_>,
) -> Result<Vec<EgressCandidate>, KernelError> {
    let ids: Vec<&str> = candidates.iter().map(|(id, _)| *id).collect();
    let ids = serde_json::to_string(&ids).map_err(|_| KernelError::InvalidInput)?;
    // Hidden at `ExplicitSearch`, the widest surface, means hidden everywhere;
    // the narrower surfaces ride along from the same row so a per-surface
    // judgement needs no second serving read.
    let served: HashMap<String, ServedClass> = served_classes(tx, tip, &ids, None)?
        .into_iter()
        .map(|row| {
            (
                row.object.object_id.clone(),
                ServedClass {
                    sensitivity: row.object.sensitivity,
                    visibility: row.visibility(Surface::ExplicitSearch),
                    auto_inject: row.visibility(Surface::AutoInject),
                    auto_search: row.visibility(Surface::AutoSearch),
                },
            )
        })
        .collect();
    // One registry read for the batch, and one egress-facts read per
    // distinct digest, instead of one of each per candidate.
    let states = load_object_states(tx, &ids)?;
    let mut artifacts: HashMap<&str, ArtifactEgressFacts> = HashMap::new();
    candidates
        .iter()
        .map(|(object_id, digest)| {
            let state = states.get(*object_id).cloned();
            let served = served.get(*object_id).copied();
            let artifact = match digest {
                Some(digest) if !crate::cas::is_artifact_digest(digest) => {
                    return Err(KernelError::InvalidInput);
                }
                Some(_)
                    if matches!(artifact_facts, ArtifactFacts::Judged(_))
                        && served.is_none_or(|served| {
                            served.visibility == SurfaceVisibility::Hidden
                        }) =>
                {
                    None
                }
                Some(digest) => Some(match artifacts.get(digest) {
                    Some(facts) => *facts,
                    None => {
                        let facts = artifact_facts.read(tx, digest, destination)?;
                        artifacts.insert(digest, facts);
                        facts
                    }
                }),
                None => None,
            };
            Ok(EgressCandidate {
                state,
                served,
                artifact,
            })
        })
        .collect()
}

/// A seqlock read: an even, unchanged generation proves no classification
/// merge ran during the snapshot.
pub(crate) fn stable_generation(before: u64, after: u64) -> Option<u64> {
    (before == after && before.is_multiple_of(2)).then_some(before)
}

/// Identifies the state [`KernelStore::egress_candidates`] read. Every write through the store that holds the writer lease and that changes an egress fact (registry state, admission and serving rows, scope terms, artifact classification, the holder and the address of an evidence row, live or retired, purge tombstones) appends to the commit log or runs inside a classification window, so two equal snapshots of one incarnation describe the same egress facts; eligibility verdict caches and exact final use rely on that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EgressSnapshot {
    /// The commit-log tip the snapshot observed.
    pub tip: i64,
    /// Artifact classification can change through an idempotent ingest replay
    /// without a commit-log row, so the tip alone does not identify the egress
    /// facts. `None` when such a change overlapped the read; a caller must then
    /// not cache what it judged.
    pub classification_generation: Option<u64>,
}

/// One candidate of [`KernelStore::egress_candidates`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgressCandidate {
    /// `None` when the registry has never seen the object.
    pub state: Option<ObjectState>,
    /// The serving view derives this class from the object's admission
    /// history; `None` when no admission decision serves the object, so its
    /// class is unknown.
    pub served: Option<ServedClass>,
    /// Facts for the artifact the candidate named, when it named one.
    pub artifact: Option<ArtifactEgressFacts>,
}

/// The serving view's verdict on one admitted object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServedClass {
    /// The strictest sensitivity in the object's admission history.
    pub sensitivity: Sensitivity,
    /// `Hidden` when no surface serves the object: admission rejected,
    /// contradicted, or quarantined it, or its class bars every surface.
    pub visibility: SurfaceVisibility,
    pub auto_inject: SurfaceVisibility,
    pub auto_search: SurfaceVisibility,
}

impl ServedClass {
    pub fn visibility_on(&self, surface: Surface) -> SurfaceVisibility {
        match surface {
            Surface::AutoInject => self.auto_inject,
            Surface::AutoSearch => self.auto_search,
            Surface::ExplicitSearch => self.visibility,
        }
    }
}

/// `ServedRow` keeps own and lineage rows separate so callers can evaluate a hypothetical own row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServedRow {
    /// `sensitivity` is the folded serving sensitivity, not the registry column.
    pub object: ObjectRow,
    pub scope_id: Option<String>,
    own: VisibilityRow,
    lineage: Option<VisibilityRow>,
    /// `shared_sensitivity` excludes the stored own row's class and trigger from the served sensitivity. A row that replaces the own row carries its own class and its own trigger, or none, so those two folds do not outlive it.
    shared_sensitivity: Sensitivity,
}

impl ServedRow {
    pub fn visibility(&self, surface: Surface) -> SurfaceVisibility {
        surface_visibility(self.row_with(self.own), surface, self.object.sensitivity)
    }

    /// Returns `surface` visibility after `own` replaces the stored own row. `sensitivity` is the class the evaluator folded for that row, trigger included when it names one.
    pub fn visibility_with(
        &self,
        own: VisibilityRow,
        sensitivity: Sensitivity,
        surface: Surface,
    ) -> SurfaceVisibility {
        surface_visibility(
            self.row_with(own),
            surface,
            self.shared_sensitivity.restrictive(sensitivity),
        )
    }

    fn row_with(&self, own: VisibilityRow) -> VisibilityRow {
        match self.lineage {
            Some(lineage) => served_visibility_row(Some(own), Some(lineage)),
            None => own,
        }
    }
}

/// One value on one scope dimension that a served-rows read is restricted to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScopeTermFilter<'a> {
    pub dimension: Dimension,
    pub value: &'a str,
}

// policy-digest:serving-start
/// `served_rows` returns every object admitted at `requested` that `surface` can serve, with its served sensitivity
/// and visibility, restricted to the objects `selection` names and to scopes that can match `scope` when given.
fn served_rows(
    tx: &Transaction<'_>,
    surface: Surface,
    requested: i64,
    selection: ServedSelection<'_>,
    scope: Option<ScopeTermFilter<'_>>,
) -> Result<Vec<(ObjectRow, SurfaceVisibility, Option<String>)>, KernelError> {
    Ok(
        served_classes_selected(tx, requested, selection, scope, Some(surface))?
            .into_iter()
            .map(|row| {
                let visibility = row.visibility(surface);
                (row.object, visibility, row.scope_id)
            })
            .collect(),
    )
}

/// The row a surface serves for one `served_rows` entry; `None` when the surface hides it.
fn visible_row(
    (object, visibility, scope_id): (ObjectRow, SurfaceVisibility, Option<String>),
) -> Option<VisibleRow> {
    match visibility {
        SurfaceVisibility::Hidden => None,
        visibility => Some(VisibleRow {
            object,
            visibility,
            labeled: visibility == SurfaceVisibility::Labeled,
            scope_id,
        }),
    }
}

/// Which commits a chunk read visits, and the scope term its rows are restricted to.
#[derive(Debug, Clone, Copy)]
enum ChunkScope<'a> {
    /// Every commit, newest first. With a term, rows whose scope cannot match it are left out.
    Walk(Option<ScopeTermFilter<'a>>),
    /// The commits that created a decision or an observation of a scope that can match the term: one of the
    /// listed scopes, a JSON array of their ids, or with no list one the statement finds by the term.
    Commits(ScopeTermFilter<'a>, Option<&'a MatchingScopes>),
}

/// The visible rows of `surface` that follow `after` in serving order in the commits `scope` visits, as its form
/// keeps them, and whether those commits hold no more such rows after them. Commits are read whole from the
/// newest one at or before `after`: the page
/// statement orders objects by commit, so the rows of each commit are sorted by `object_id` here. Reading stops
/// at the first commit boundary with `min_rows` rows gathered or with their row text, each row counted as
/// [`ChunkRow::text_bytes`], past `text_budget` bytes.
fn served_chunk(
    tx: &Transaction<'_>,
    surface: Surface,
    requested: i64,
    after: Option<ServingPosition<'_>>,
    min_rows: usize,
    text_budget: u64,
    scope: ChunkScope<'_>,
) -> Result<(Vec<ChunkRow>, bool), KernelError> {
    let newest = after.map_or(requested, |after| after.created_commit_seq);
    let (selection, term) = match scope {
        ChunkScope::Walk(term) => (ServedSelection::Page(newest), term),
        ChunkScope::Commits(term, list) => (ServedSelection::ScopedPage(newest, list), Some(term)),
    };
    // Drafts are finished in batches so that one approval lookup covers every commit of a batch. Returns the
    // row text bytes of the rows the batch adds.
    let finish = |drafts: &mut Vec<Draft>,
                  decisions: &mut Vec<(u64, Option<ChunkDecision>)>,
                  visible: &mut Vec<ChunkRow>| {
        fold_given(tx, requested, drafts)?;
        let approvals = draft_approvals(tx, requested, drafts)?;
        let finished = visible.len();
        visible.extend(
            drafts
                .drain(..)
                .zip(decisions.drain(..))
                .filter_map(|(draft, (text_bytes, decision))| {
                    let row = draft.finish(&approvals)?;
                    let visibility = row.visibility(surface);
                    let row = visible_row((row.object, visibility, row.scope_id))?;
                    Some(ChunkRow {
                        row,
                        decision,
                        text_bytes,
                    })
                })
                .filter(|entry| after.is_none_or(|after| after.precedes(&entry.row.object))),
        );
        // The statement returns the objects of one commit by descending id, so with each commit's rows reversed the
        // batch is in serving order already and the sort only confirms it; rows returned in another order (a
        // commit's retired rows stand apart from its live ones) are still sorted.
        for commit in visible[finished..].chunk_by_mut(|left, right| {
            left.row.object.created_commit_seq == right.row.object.created_commit_seq
        }) {
            commit.reverse();
        }
        visible[finished..].sort_unstable_by(|left, right| {
            right
                .row
                .object
                .created_commit_seq
                .cmp(&left.row.object.created_commit_seq)
                .then_with(|| left.row.object.object_id.cmp(&right.row.object.object_id))
        });
        Ok::<u64, KernelError>(
            visible[finished..]
                .iter()
                .fold(0, |bytes, entry| bytes.saturating_add(entry.text_bytes)),
        )
    };
    served_query(tx, requested, selection, term, |rows| {
        let reserved = min_rows.min(CHUNK_ROWS_RESERVED);
        let mut visible: Vec<ChunkRow> = Vec::with_capacity(reserved);
        let mut visible_bytes: u64 = 0;
        let mut drafts: Vec<Draft> = Vec::with_capacity(reserved);
        // One entry per draft: the row text bytes the chunk counts for it, and the decision of an object the
        // surface can serve.
        let mut decisions: Vec<(u64, Option<ChunkDecision>)> = Vec::with_capacity(reserved);
        let mut draft_bytes: u64 = 0;
        let mut held_bytes: u64 = 0;
        let mut commit = None;
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            let created: i64 = row.get(CREATED_COMMIT_SEQ_COLUMN).map_err(map_sqlite)?;
            if commit != Some(created) {
                if visible.len() + drafts.len() >= min_rows
                    || visible_bytes.saturating_add(draft_bytes) > text_budget
                {
                    let added = finish(&mut drafts, &mut decisions, &mut visible)?;
                    visible_bytes = visible_bytes.saturating_add(added);
                    draft_bytes = 0;
                    if visible.len() >= min_rows || visible_bytes > text_budget {
                        return Ok((visible, false));
                    }
                }
                commit = Some(created);
            }
            fold_history_row(&mut drafts, row, Some(surface))?;
            if let Some(draft) = drafts.last()
                && decisions.len() < drafts.len()
            {
                // Every row of an object carries the same registry texts, so its first row counts them.
                let registry_bytes = registry_text_bytes(row, &draft.latest).map_err(map_sqlite)?;
                draft_bytes = draft_bytes.saturating_add(registry_bytes);
                decisions.push((registry_bytes, None));
            }
            // The decision is read from the first row that leaves the object servable after `after`; every
            // row of an object carries the same decision columns.
            if let (Some(draft), Some((text_bytes, decision @ None))) =
                (drafts.last(), decisions.last_mut())
                && let Some(object) = &draft.latest.object
                && after.is_none_or(|after| after.precedes(object))
                && let Some((read, decision_bytes)) =
                    chunk_decision(row, requested, &mut held_bytes, text_budget)
                        .map_err(map_sqlite)?
            {
                *text_bytes = text_bytes.saturating_add(decision_bytes);
                draft_bytes = draft_bytes.saturating_add(decision_bytes);
                *decision = Some(read);
            }
        }
        finish(&mut drafts, &mut decisions, &mut visible)?;
        Ok((visible, true))
    })
}

/// The decision the page statement joined to a decision object, when the snapshot holds one. `held_bytes` counts
/// the kind and payload bytes of the decisions held so far; a decision's kind and payload are held while that count
/// stays within `payload_budget`, which bounds what a chunk holds of its decisions to the budget. The payload stays
/// as stored, so a caller that serves the stored text of a row reads each payload once. Beside the decision, the row
/// text bytes the chunk counts for it: its payload's and its kind's, as stored.
fn chunk_decision(
    row: &rusqlite::Row<'_>,
    requested: i64,
    held_bytes: &mut u64,
    payload_budget: u64,
) -> rusqlite::Result<Option<(ChunkDecision, u64)>> {
    if text_column(row, OBJECT_KIND_COLUMN)? != Some("decision") {
        return Ok(None);
    }
    let first = PAGE_DECISION_COLUMN;
    let Some(created_commit_seq) = row.get::<_, Option<i64>>(first)? else {
        return Ok(None);
    };
    let invalidated: Option<i64> = row.get(first + 1)?;
    if created_commit_seq > requested || invalidated.is_some_and(|at| at <= requested) {
        return Ok(None);
    }
    let payload_bytes = row.get::<_, i64>(first + 2)?.max(0) as u64;
    let decision_bytes = payload_bytes.saturating_add(column_bytes(row, first + 4)?);
    let mut content = None;
    if held_bytes.saturating_add(decision_bytes) <= payload_budget
        && let Some(payload) = bytes_column(row, first + 3)?
    {
        *held_bytes = held_bytes.saturating_add(decision_bytes);
        content = Some(DecisionContent {
            decision_kind: row.get(first + 4)?,
            stored_payload: payload.to_vec(),
        });
    }
    Ok(Some((
        ChunkDecision {
            payload_bytes,
            content,
        },
        decision_bytes,
    )))
}

/// The registry texts of an object in the page statement's row: its id, kind, domain, source kind and lineage
/// ([`object_row_from`]'s columns), and its scope. The statement selects no successor.
const REGISTRY_TEXT_COLUMNS: [usize; 6] = [0, OBJECT_KIND_COLUMN, 2, 3, 4, SCOPE_ID_COLUMN];

/// The stored bytes of a text column, zero for SQL NULL.
fn column_bytes(row: &rusqlite::Row<'_>, index: usize) -> rusqlite::Result<u64> {
    Ok(bytes_column(row, index)?.map_or(0, |text| text.len() as u64))
}

/// The stored bytes of the registry texts the page statement's row carries for its object: from the texts `latest`
/// decoded from the row, or from the row's columns where it decoded none (a row whose own decision the surface
/// hides; a later row of the object can still make it served, so every object counts its texts).
fn registry_text_bytes(row: &rusqlite::Row<'_>, latest: &LatestRow) -> rusqlite::Result<u64> {
    let Some(object) = &latest.object else {
        return REGISTRY_TEXT_COLUMNS
            .iter()
            .try_fold(0u64, |bytes, &column| {
                Ok(bytes.saturating_add(column_bytes(row, column)?))
            });
    };
    Ok([
        Some(&object.object_id),
        Some(&object.object_kind),
        Some(&object.domain_id),
        Some(&object.source_kind),
        Some(&object.source_id),
        latest.scope_id.as_ref(),
    ]
    .into_iter()
    .flatten()
    .fold(0u64, |bytes, text| bytes.saturating_add(text.len() as u64)))
}

/// The objects a served-class read returns, with the value its statement binds. Each variant is its own
/// prepared statement, so its predicate is one the planner can serve from an index.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ServedSelection<'a> {
    /// Every object at the snapshot.
    All,
    /// One page read: the objects created at or before `:created_at_or_before` in the page statement's order,
    /// each with the decision columns a page serves.
    Page(i64),
    /// [`Self::Page`] over the commits that created a decision or an observation of one of the scopes the second
    /// field lists, a JSON array of scope ids bound as `:matching_scopes`, holding the objects of those scopes
    /// alone. The statement seeks those commits in the registry's commit index, so its cost follows the rows of
    /// those commits and not the decisions and observations of other scopes in other commits. A read lists the
    /// scopes that can match its term with [`matching_scopes`]; a scope whose term the prefilter keeps unjudged,
    /// such as a range, is among them. With no list the statement finds those scopes by the bound scope term.
    ScopedPage(i64, Option<&'a MatchingScopes>),
    /// The objects a JSON string array of identifiers names, bound as `:ids`.
    Named(&'a str),
    /// [`Self::Named`] under a scope term, with the scopes the prefilter keeps for it as the list [`kept_scopes`]
    /// answers. On a store the kernel wrote the statement serves the rows [`Self::Named`] serves under that term,
    /// and it passes over no scope term.
    ScopedNamed(&'a str, &'a MatchingScopes),
    /// The decision objects of one domain, bound as `:domain_id`.
    DomainDecisions(&'a str),
    /// [`Self::DomainDecisions`] over the commits [`scoped_domain_commits_sql`] lists: those that created a
    /// decision of the domain that names one of the scopes the second field lists or no scope, or an artifact
    /// registered as a decision of the domain. The list holds the scopes that can match the read's term and
    /// those with no term on its dimension, so on a store the kernel wrote the statement serves the rows
    /// [`Self::DomainDecisions`] serves under that term. It seeks those commits in the registry's commit index,
    /// so its cost follows the rows the commit list visits and the objects of the listed commits, and not the
    /// other objects of the domain.
    ScopedDomainDecisions(&'a str, &'a MatchingScopes),
}

/// The class of the observation `trigger_column` names, as a scalar the enclosing query evaluates only when the
/// column is set.
fn trigger_sensitivity_sql(trigger_column: &str) -> String {
    format!(
        "CASE WHEN {trigger_column} IS NULL THEN NULL
                         ELSE (SELECT t.sensitivity_class FROM observations t
                                WHERE t.object_id={trigger_column}) END"
    )
}

/// The class of the evidence behind the observation `trigger_column` names, NULL when the observation cites none.
fn trigger_evidence_sensitivity_sql(trigger_column: &str) -> String {
    format!(
        "CASE WHEN {trigger_column} IS NULL THEN NULL
                         ELSE (SELECT e.sensitivity_class FROM observations t
                                JOIN evidence_meta e ON e.evidence_id=t.evidence_id
                                WHERE t.object_id={trigger_column}) END"
    )
}

/// The `event_kind` of a decision event that cites one row of the decision's supporting evidence.
pub(crate) const SUPPORT_EVENT_KIND: &str = "memory_reviewer_support";

/// Support events are bounded by `:governing_as_of`; evidence ranks use live `evidence_meta.sensitivity_class` values.
/// The `NOT EXISTS` test names no row of the statement, so it is evaluated at most once an execution: a snapshot
/// that holds no decision event of any kind skips the per-decision lookup.
fn strictest_support_evidence_sql(decision_column: &str) -> String {
    let rank = sensitivity_rank_sql("se.sensitivity_class");
    format!(
        "CASE WHEN {decision_column} IS NULL
                OR NOT EXISTS(SELECT 1 FROM decision_events ae
                              WHERE ae.commit_seq<=:governing_as_of) THEN NULL
              ELSE (SELECT se.evidence_id FROM decision_events de
                    JOIN evidence_meta se ON se.evidence_id=de.evidence_id
                    WHERE de.decision_id={decision_column}
                      AND de.event_kind='{SUPPORT_EVENT_KIND}'
                      AND de.commit_seq<=:governing_as_of
                    ORDER BY {rank} DESC
                    LIMIT 1) END"
    )
}

/// The served-class query text for one selection shape; the bound value is not part of the text. It embeds only
/// constants, so each shape is identical on every call.
fn served_classes_sql(selection: ServedSelection<'_>) -> String {
    let own_history = own_history_join_sql("d", "AND d.commit_seq<=:governing_as_of");
    let lineage = latest_lineage_decision_sql("a", "AND a.commit_seq<=:governing_as_of");
    // Evaluated once per statement: a store without lineage decisions at the snapshot skips the per-object lookup.
    let any_lineage_decision = "EXISTS(
                    SELECT 1 FROM admission_decisions l
                    WHERE l.subject_object_id IS NULL
                      AND l.commit_seq IS NOT NULL
                      AND l.commit_seq<=:governing_as_of)";
    let strictest_lineage = strictest_lineage_decision_sql("AND h.commit_seq<=:governing_as_of");
    let lineage_rank = history_row_rank_sql("lh");
    let d_trigger = trigger_sensitivity_sql("d.trigger_object_id");
    let d_trigger_evidence = trigger_evidence_sensitivity_sql("d.trigger_object_id");
    let s_trigger = trigger_sensitivity_sql("s.trigger_object_id");
    let s_trigger_evidence = trigger_evidence_sensitivity_sql("s.trigger_object_id");
    let support_evidence = strictest_support_evidence_sql("dec.decision_id");
    let matching_scopes = matching_scopes_sql();
    // The commits that created a decision or an observation of a matching scope hold every row of those scopes,
    // the rows the scoped form serves. The list names its indexes and its join order, so the planner lists the
    // commits through the scope indexes whatever statistics a store holds.
    let scoped_commits = format!(
        "o.created_commit_seq IN (
                    SELECT n.created_commit_seq FROM decisions nd INDEXED BY idx_decisions_scope_fk
                    CROSS JOIN object_registry n ON n.object_id=nd.object_id
                    WHERE nd.scope_id IN ({BOUND_SCOPES_SQL})
                      AND n.created_commit_seq<=:created_at_or_before
                    UNION ALL
                    SELECT n.created_commit_seq FROM observations nb INDEXED BY idx_observations_scope_fk
                    CROSS JOIN object_registry n ON n.object_id=nb.object_id
                    WHERE nb.scope_id IN ({BOUND_SCOPES_SQL})
                      AND n.created_commit_seq<=:created_at_or_before) AND"
    );
    // A domain read serves the registry's objects of kind `decision`, and the scope prefilter keeps one whose
    // decision names a listed scope (one that can match, or one with no term on the dimension) or no scope, and
    // one with no row of `decisions`. The listed commits hold each of those, so the scoped form serves the same
    // rows as the read through the domain's index. The commit list is the outer loop of a join whose order is
    // fixed, and the registry is read through its commit index by name, so the statement seeks the listed
    // commits whatever statistics a store holds: it can scan neither the registry nor the domain in their place.
    let scoped_domain = format!(
        "({}) listed
             CROSS JOIN object_registry o INDEXED BY idx_objects_known_as_of
               ON o.created_commit_seq=listed.created_commit_seq",
        scoped_domain_commits_sql()
    );
    let registry_source = match selection {
        ServedSelection::ScopedDomainDecisions(..) => scoped_domain.as_str(),
        ServedSelection::All
        | ServedSelection::Named(_)
        | ServedSelection::ScopedNamed(..)
        | ServedSelection::DomainDecisions(_)
        | ServedSelection::Page(_)
        | ServedSelection::ScopedPage(..) => "object_registry o",
    };
    // In the scoped forms SQLite's unary `+` keeps the snapshot bounds out of the index terms, so the planner
    // seeks the commit index by the listed commits under statistics that would favor a range of it or a union
    // of seeks on the invalidation column.
    let registry = match selection {
        ServedSelection::ScopedPage(..) | ServedSelection::ScopedDomainDecisions(..) => "+o.",
        ServedSelection::All
        | ServedSelection::Named(_)
        | ServedSelection::ScopedNamed(..)
        | ServedSelection::DomainDecisions(_)
        | ServedSelection::Page(_) => "o.",
    };
    let page_columns = format!(
        ",dec.created_commit_seq AS dec_created_commit_seq,
                    dec.invalidated_commit_seq AS dec_invalidated_commit_seq,
                    length(dec.decision_payload) AS dec_payload_bytes,
                    CASE WHEN length(dec.decision_payload)<={PAGE_PAYLOAD_INLINE_BYTES}
                         THEN dec.decision_payload END AS dec_decision_payload,
                    dec.decision_kind AS dec_decision_kind"
    );
    // The page statement orders by the registry's commit index read backwards, so the planner walks
    // `idx_objects_known_as_of` and a reader that stops early leaves the older commits unread. The order names
    // every index column, so the rows of one object are adjacent whatever plan serves the order.
    let page_order =
        "ORDER BY o.created_commit_seq DESC,o.invalidated_commit_seq DESC,o.object_id DESC";
    let (ids_predicate, decision_columns, order) = match selection {
        ServedSelection::Named(_) | ServedSelection::ScopedNamed(..) => (
            "o.object_id IN (SELECT value FROM json_each(:ids)) AND",
            String::new(),
            "",
        ),
        ServedSelection::All => ("", String::new(), ""),
        ServedSelection::DomainDecisions(_) => (
            "o.domain_id=:domain_id AND o.object_kind='decision' AND",
            String::new(),
            "",
        ),
        ServedSelection::Page(_) => (
            "o.created_commit_seq<=:created_at_or_before AND",
            page_columns,
            page_order,
        ),
        ServedSelection::ScopedPage(..) => (scoped_commits.as_str(), page_columns, page_order),
        ServedSelection::ScopedDomainDecisions(..) => (
            "o.domain_id=:domain_id AND o.object_kind='decision' AND",
            String::new(),
            "",
        ),
    };
    let (object_joins, scope_expr, cited_expr) = match selection {
        ServedSelection::DomainDecisions(_) | ServedSelection::ScopedDomainDecisions(..) => (
            "LEFT JOIN evidence_meta ev ON ev.object_id=o.object_id",
            "dec.scope_id",
            "dec.evidence_id",
        ),
        ServedSelection::Named(_)
        | ServedSelection::ScopedNamed(..)
        | ServedSelection::All
        | ServedSelection::Page(_)
        | ServedSelection::ScopedPage(..) => (
            "LEFT JOIN observations obs ON obs.object_id=o.object_id
             LEFT JOIN evidence_meta ev ON ev.object_id=o.object_id",
            "COALESCE(dec.scope_id,obs.scope_id)",
            "COALESCE(dec.evidence_id,obs.evidence_id)",
        ),
    };
    // For `All`, `Named`, `DomainDecisions`, and `Page`, unscoped rows and scopes that omit `:scope_dimension`
    // match every value of that dimension. The scoped page keeps the rows of the bound scopes alone; the list of the
    // scoped domain read and of the scoped read by ids holds the scopes that omit the dimension too, so they keep
    // what `DomainDecisions` and `Named` keep.
    let scope_predicate = match selection {
        ServedSelection::ScopedPage(..) => format!("{scope_expr} IN ({BOUND_SCOPES_SQL})"),
        ServedSelection::ScopedNamed(..) | ServedSelection::ScopedDomainDecisions(..) => {
            format!("({scope_expr} IS NULL OR {scope_expr} IN ({BOUND_SCOPES_SQL}))")
        }
        ServedSelection::All
        | ServedSelection::Named(_)
        | ServedSelection::DomainDecisions(_)
        | ServedSelection::Page(_) => format!(
            "(:scope_dimension IS NULL
                    OR {scope_expr} IN (
                        {matching_scopes})
                    OR {scope_expr} IS NULL
                    OR {scope_expr} NOT IN (
                        SELECT t.scope_id FROM scope_term t
                        WHERE t.dimension=:scope_dimension))"
        ),
    };
    format!(
        "SELECT o.object_id,o.object_kind,o.domain_id,o.source_kind,o.source_id,
                    o.source_revision,o.created_commit_seq,NULL AS invalidated_commit_seq,
                    NULL AS superseded_by,o.sensitivity_class,
                    d.maturity AS d_maturity,
                    d.effective_maturity AS d_effective_maturity,
                    d.disposition AS d_disposition,d.visibility AS d_visibility,
                    d.taint_class AS d_taint_class,d.source_class AS d_source_class,
                    d.policy_revision AS d_policy_revision,
                    d.sensitivity_class AS d_sensitivity_class,
                    d.approval_object_id AS d_approval_object_id,
                    s.maturity AS s_maturity,
                    s.effective_maturity AS s_effective_maturity,
                    s.disposition AS s_disposition,s.visibility AS s_visibility,
                    s.taint_class AS s_taint_class,s.source_class AS s_source_class,
                    s.policy_revision AS s_policy_revision,
                    s.sensitivity_class AS s_sensitivity_class,
                    s.approval_object_id AS s_approval_object_id,
                    CASE WHEN o.object_kind='decision'
                          AND dec.decision_kind='adr_accepted'
                          AND dec.created_commit_seq<=:governing_as_of
                          AND (dec.invalidated_commit_seq IS NULL
                               OR :governing_as_of<dec.invalidated_commit_seq)
                         THEN 1 ELSE 0 END AS accepted_decision,
                    CASE WHEN lh.admission_decision_id IS NULL THEN NULL
                         ELSE {lineage_rank} END AS lineage_history_rank,
                    d.commit_seq AS d_commit_seq,
                    {scope_expr} AS scope_id,
                    ev.sensitivity_class AS evidence_sensitivity_class,
                    CASE WHEN {cited_expr} IS NULL THEN NULL
                         ELSE (SELECT cited.sensitivity_class FROM evidence_meta cited
                                WHERE cited.evidence_id={cited_expr})
                         END AS cited_evidence_sensitivity_class,
                    sup.sensitivity_class AS support_evidence_sensitivity_class,
                    {d_trigger} AS d_trigger_sensitivity_class,
                    {d_trigger_evidence} AS d_trigger_evidence_sensitivity_class,
                    {s_trigger} AS s_trigger_sensitivity_class,
                    {s_trigger_evidence} AS s_trigger_evidence_sensitivity_class,
                    d.admission_decision_id AS d_admission_decision_id,
                    o.rowid AS o_rowid{decision_columns}
             FROM {registry_source}
             LEFT JOIN decisions dec ON dec.object_id=o.object_id
             {object_joins}
             LEFT JOIN evidence_meta sup ON sup.evidence_id={support_evidence}
             LEFT JOIN admission_decisions s
               ON s.admission_decision_id=CASE WHEN {any_lineage_decision} THEN {lineage} END
             LEFT JOIN admission_decisions lh
               ON lh.admission_decision_id=CASE WHEN s.admission_decision_id IS NULL THEN NULL
                                               ELSE {strictest_lineage} END
             CROSS JOIN admission_decisions d
               ON {own_history}
             WHERE {ids_predicate}
               {registry}created_commit_seq<=:governing_as_of
               AND ({registry}invalidated_commit_seq IS NULL
                    OR :governing_as_of<{registry}invalidated_commit_seq)
               AND {scope_predicate}
             {order}"
    )
}

/// The scopes whose term on `:scope_dimension` can match `:scope_value`.
fn matching_scopes_sql() -> String {
    // A redacted exact or set value decodes to `MatchOutcome::Uncertain` in the scope algebra, so the filter keeps that scope for the caller exactly as it keeps a scope whose operator is not `exact` or `set`.
    let exact_redacted = crate::redaction::sql_contains_redaction_placeholder("t.exact_value");
    let set_redacted = crate::redaction::sql_contains_redaction_placeholder("value");
    // A redacted context value decodes to `Uncertain` against every exact or
    // set term in the scope algebra, so the prefilter keeps every scope
    // constrained on the dimension for the caller to judge.
    let filter_redacted = crate::redaction::sql_contains_redaction_placeholder(":scope_value");
    // A stored set is JSON text in a BLOB column, and SQLite reads a BLOB argument of a JSON function as its
    // binary JSON, which it renders with no depth limit. The cast makes it parse the set as JSON text. A set
    // that is no JSON text, or one nested past SQLite's depth limit for it, would fail the statement, and with it each
    // read of every project: such a term cannot be evaluated, so its scope is kept as one of another operator is. The
    // set of an `exact` term is not read.
    format!(
        "SELECT t.scope_id FROM scope_term t
                        WHERE t.dimension=:scope_dimension
                          AND (t.operator NOT IN ('exact','set')
                               OR {filter_redacted}
                               OR t.exact_value=:scope_value
                               OR {exact_redacted}
                               OR (t.operator='set' AND json_valid(CAST(t.set_values AS TEXT)) IS NOT 1)
                               OR EXISTS(SELECT 1 FROM json_each(
                                             CASE WHEN t.operator='set' AND json_valid(CAST(t.set_values AS TEXT))
                                                  THEN CAST(t.set_values AS TEXT) END)
                                         WHERE value=:scope_value
                                            OR {set_redacted}))"
    )
}

/// The scopes a read lists with [`matching_scopes`] or [`kept_scopes`]: a JSON array of their ids in the bytes
/// SQLite wrote. The ids are not decoded here, so a stored id that is no UTF-8 reaches the statements as it is
/// stored. A read decodes the id of a scope where its statement returns a row of that scope that some outcome
/// of the approval check could make visible on the read's surface, whether or not the row is served in the end.
/// The list is one SQLite value; [`matching_scopes`] and [`kept_scopes`] say what a read does where none holds them.
#[derive(Debug)]
pub(crate) struct MatchingScopes(Vec<u8>);

impl rusqlite::ToSql for MatchingScopes {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(rusqlite::types::ToSqlOutput::Borrowed(
            rusqlite::types::ValueRef::Text(&self.0),
        ))
    }
}

/// The scopes that can match `scope`, as one list. A read by a scope's commits lists them once and binds the
/// list as `:matching_scopes` to each statement that counts their rows or reads by their commits, so those
/// statements scan no scope term. `None` leaves them the scan of the scope terms that a walk keeps: where more
/// than [`MOST_KEPT_SCOPES`] scopes can match, which the listing finds at one more, where it stops, and where
/// the list passes SQLite's length limit for a value.
fn matching_scopes(
    tx: &Transaction<'_>,
    scope: ScopeTermFilter<'_>,
) -> rusqlite::Result<Option<MatchingScopes>> {
    static MATCHING_SQL: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT json_group_array(scope_id),COUNT(*) FROM ({} LIMIT {})",
            matching_scopes_sql(),
            MOST_KEPT_SCOPES + 1
        )
    });
    match listed_scopes(tx, &MATCHING_SQL, scope) {
        Ok((scopes, listed)) => Ok((listed <= MOST_KEPT_SCOPES).then_some(scopes)),
        Err(rusqlite::Error::SqliteFailure(failure, _))
            if failure.extended_code == rusqlite::ffi::SQLITE_TOOBIG =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// The most scopes one list holds: that of a domain read, and each list of a [`ScopeListSlot`]. A store that holds
/// more scopes whose decisions the scope prefilter can keep is read through the domain's index, and by the form
/// that takes no list where a slot would hold it. A read pays for each listed scope in every statement that binds the
/// list, which expands it and seeks by each id, and no count of the rule holds that cost: the bound does.
const MOST_KEPT_SCOPES: i64 = 512;

/// The scopes whose rows the scope prefilter can keep under `scope`, for a domain read and for the lists of a
/// [`ScopeListSlot`]: the scopes that can match the term and the scopes with no term on its dimension, read from
/// the scopes the store holds, where the schema's foreign key gives every decision or observation that names a scope
/// a row. `None` gives a slot no lists, and sends a domain read through the
/// domain's index, whose statement keeps its own scans of the scope terms: where the store holds more than
/// [`MOST_KEPT_SCOPES`] such scopes, which the listing finds at one more than that, where it stops, so the
/// list it builds holds no more; and where the listing fails with a value past SQLite's length limit. Any other
/// failure fails the read.
fn kept_scopes(
    tx: &Transaction<'_>,
    scope: ScopeTermFilter<'_>,
) -> Result<Option<MatchingScopes>, KernelError> {
    static KEPT_SQL: LazyLock<String> = LazyLock::new(|| {
        format!(
            "SELECT json_group_array(scope_id),COUNT(*) FROM (
                {}
                UNION ALL
                SELECT s.scope_id FROM scopes s
                WHERE s.scope_id NOT IN (SELECT t.scope_id FROM scope_term t
                                         WHERE t.dimension=:scope_dimension)
                LIMIT {})",
            matching_scopes_sql(),
            MOST_KEPT_SCOPES + 1
        )
    });
    match listed_scopes(tx, &KEPT_SQL, scope) {
        Ok((scopes, listed)) => Ok((listed <= MOST_KEPT_SCOPES).then_some(scopes)),
        Err(rusqlite::Error::SqliteFailure(failure, _))
            if failure.extended_code == rusqlite::ffi::SQLITE_TOOBIG =>
        {
            Ok(None)
        }
        Err(error) => Err(map_sqlite(error)),
    }
}

/// The list and the count that `sql` answers for `scope`.
fn listed_scopes(
    tx: &Transaction<'_>,
    sql: &str,
    scope: ScopeTermFilter<'_>,
) -> rusqlite::Result<(MatchingScopes, i64)> {
    tx.query_row_cached(
        sql,
        rusqlite::named_params! {
            ":scope_dimension": scope.dimension.as_str(),
            ":scope_value": scope.value,
        },
        |row| {
            let scopes = bytes_column(row, 0)?.unwrap_or_default().to_vec();
            Ok((MatchingScopes(scopes), row.get(1)?))
        },
    )
}

/// The scope ids of the list bound as `:matching_scopes`.
const BOUND_SCOPES_SQL: &str = "SELECT value FROM json_each(:matching_scopes)";

/// The commits a domain read by a scope's commits seeks, one arm for each kind of row the scope prefilter keeps
/// among the bound domain's objects of kind `decision`: the decisions of the bound scopes, the decisions of no
/// scope, and the objects with no row of `decisions`. The kernel writes such an object only as an artifact, with
/// a row of `evidence_meta`, so the third arm visits the store's evidence rows and looks each up in the domain's
/// index. Each arm keeps the commits of the bound domain alone, so the statement seeks no commit of another
/// domain's rows; the arms name their indexes and their join order, and their union lists each commit once.
fn scoped_domain_commits_sql() -> String {
    format!(
        "SELECT n.created_commit_seq FROM decisions nd INDEXED BY idx_decisions_scope_fk
                    CROSS JOIN object_registry n ON n.object_id=nd.object_id
                    WHERE nd.scope_id IN ({BOUND_SCOPES_SQL})
                      AND +n.domain_id=:domain_id
                      AND n.created_commit_seq<=:governing_as_of
                    UNION
                    SELECT n.created_commit_seq FROM decisions nu INDEXED BY idx_decisions_scope_fk
                    CROSS JOIN object_registry n ON n.object_id=nu.object_id
                    WHERE nu.scope_id IS NULL
                      AND +n.domain_id=:domain_id
                      AND n.created_commit_seq<=:governing_as_of
                    UNION
                    SELECT n.created_commit_seq FROM evidence_meta ne
                    CROSS JOIN object_registry n INDEXED BY idx_objects_domain_fk
                      ON n.domain_id=:domain_id AND n.object_id=ne.object_id
                    WHERE n.object_kind='decision'
                      AND n.created_commit_seq<=:governing_as_of"
    )
}

/// The stored rows of `table` under one of the bound scopes, counted up to `limit`, as a scalar of a statement.
/// The limit stands in the statement's text, as in `slice::read`'s `limited`: SQLite reads a bound `LIMIT` while
/// it prepares a statement and expires the prepared statement when the parameter is bound again, so a bound
/// limit would prepare the cached statement anew at each read.
fn scope_rows_sql(table: &str, limit: i64) -> String {
    format!(
        "(SELECT COUNT(*) FROM (SELECT 1 FROM {table}
                               WHERE scope_id IN ({BOUND_SCOPES_SQL}) LIMIT {limit}))"
    )
}

/// The registry's highest row id, which stands for the rows of the store.
const STORE_ROWS_SQL: &str = "SELECT COALESCE(MAX(rowid),0) FROM object_registry";

/// Whether a chunk of `min_rows` rows is read by the commits of the scopes `scopes` lists and not by a walk of
/// every commit. A
/// walk stops where the chunk is full, and the read by commits lists every stored row that names a matching
/// scope once a chunk. So the commits are read when at most `min_rows` stored rows name a matching scope and the
/// store holds at least as many other rows. The rule counts stored rows, not rows a chunk can serve: the
/// decisions stored under a matching scope and the observations stored under one, retired, hidden and newer than
/// the snapshot alike, in two tables apart. A scope that stores more than `min_rows` rows is therefore walked
/// also where few of them can be served, and that walk passes every other row of the store. Each count stops at
/// `min_rows + 1` rows, so their sum passes `min_rows` exactly where the rows of the two tables together do. The
/// rows of the store are counted by the registry's highest row id, which stands for every object the store has
/// registered (decisions, observations, scopes, domains and the rest), at the snapshot or after it.
fn scope_rows_are_few(
    tx: &Transaction<'_>,
    term: ScopeTermFilter<'_>,
    scopes: Option<&MatchingScopes>,
    min_rows: usize,
) -> Result<bool, KernelError> {
    let min_rows = i64::try_from(min_rows).unwrap_or(i64::MAX);
    let limit = min_rows.saturating_add(1);
    // With no list the counts find the scopes by the term, in the list's place.
    let dimension = term.dimension.as_str();
    let by_term =
        rusqlite::named_params! { ":scope_dimension": dimension, ":scope_value": term.value };
    let listed = rusqlite::named_params! { ":matching_scopes": scopes };
    let scopes_sql = scopes.map_or_else(matching_scopes_sql, |_| BOUND_SCOPES_SQL.into());
    let named: i64 = tx
        .query_row_cached(
            &format!(
                "SELECT {} + {}",
                scope_rows_sql("decisions", limit),
                scope_rows_sql("observations", limit)
            )
            .replace(BOUND_SCOPES_SQL, &scopes_sql),
            if scopes.is_some() { listed } else { by_term },
            |row| row.get(0),
        )
        .map_err(map_sqlite)?;
    if named > min_rows {
        return Ok(false);
    }
    let stored: i64 = tx
        .query_row_cached(STORE_ROWS_SQL, [], |row| row.get(0))
        .map_err(map_sqlite)?;
    Ok(named <= stored.saturating_sub(named))
}

/// The objects of the bound domain counted up to twice `most`, and the rows the commit list of a domain read
/// visits, each kind counted up to one past `most`: the stored decisions of the bound scopes, those of no scope,
/// and the store's evidence rows.
fn domain_and_scope_rows_sql(most: i64) -> String {
    let limit = most.saturating_add(1);
    format!(
        "SELECT (SELECT COUNT(*) FROM (SELECT 1 FROM object_registry
                                       WHERE domain_id=:domain_id LIMIT {})),
                {}
              + (SELECT COUNT(*) FROM (SELECT 1 FROM decisions
                                       WHERE scope_id IS NULL LIMIT {limit}))
              + (SELECT COUNT(*) FROM (SELECT 1 FROM evidence_meta LIMIT {limit}))",
        most.saturating_mul(2),
        scope_rows_sql("decisions", limit)
    )
}

/// Whether the decisions of `domain_id` are read by the commits [`scoped_domain_commits_sql`] lists and not
/// through the domain's index. The read through the index visits every object of the domain. The read by commits
/// visits every stored decision of the scopes `scopes` lists and of no scope, in any domain and retired or not,
/// every evidence row of the store, and the objects of the commits it lists. So the commits are read when
/// those decisions and evidence rows are together at most half the domain's objects. The two reads serve the
/// same rows; the rule chooses between their costs, and it counts neither the objects of the listed commits,
/// which a commit shared with other writers widens, nor the scopes: the read has listed them once, and each
/// statement that binds the list, a count here or the read by commits, expands it again, at most
/// [`MOST_KEPT_SCOPES`] ids each time.
///
/// Neither count is known ahead, and either can be far the larger: a small domain of a large scope, a small
/// scope in a large domain. So the two are counted together under a bound that grows fourfold, the visited
/// rows to one past the bound for each kind and the domain's objects to twice it, until one count ends below
/// its limit. The counts of a read therefore visit a few times the smaller of the two numbers it compares,
/// beside the list's expansion in each round, and the statements they prepare are one for each bound reached.
fn domain_scope_rows_are_few(
    tx: &Transaction<'_>,
    scopes: &MatchingScopes,
    domain_id: &str,
) -> Result<bool, KernelError> {
    let mut most: i64 = 64;
    loop {
        let (domain_rows, named): (i64, i64) = tx
            .query_row_cached(
                &domain_and_scope_rows_sql(most),
                rusqlite::named_params! {
                    ":domain_id": domain_id,
                    ":matching_scopes": scopes,
                },
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(map_sqlite)?;
        if named <= most {
            // Every row the commit list visits is counted, and the domain as far as twice as many objects.
            return Ok(named.saturating_mul(2) <= domain_rows);
        }
        if domain_rows < most.saturating_mul(2) {
            // Every object of the domain is counted, and the commit list visits more than half as many rows.
            return Ok(false);
        }
        most = most.saturating_mul(4);
    }
}

/// The returned SQL checks approval authority at `:governing_as_of` for the identifiers bound to `:ids` as a JSON
/// string array.
fn approval_validity_sql() -> String {
    let valid = approval_chain_valid_at_snapshot_sql("ap.approval_object_id");
    format!(
        "SELECT ap.approval_object_id,{valid}
         FROM (SELECT value AS approval_object_id FROM json_each(:ids)) ap"
    )
}

/// The objects of `ids` that some surface serves at the snapshot `requested`, whatever hides the others. An id that the
/// served read fails on for another cause than its budget, as on a damaged row, counts as served: who reads it by its id
/// meets the failure. A read of several ids that fails is made again for each half of them, so the damage of one tells
/// nothing of another.
fn served_among(
    tx: &Transaction<'_>,
    requested: i64,
    ids: &[&str],
) -> Result<HashSet<String>, KernelError> {
    // What the widest surface hides, each surface does.
    let widest = Surface::ExplicitSearch;
    let mut served = HashSet::new();
    let mut left: Vec<&[&str]> = ids.chunks(SERVED_PER_STATEMENT).collect();
    while let Some(asked) = left.pop() {
        let named = serde_json::to_string(asked).map_err(|_| KernelError::InvalidInput)?;
        let named = ServedSelection::Named(&named);
        match served_classes_selected(tx, requested, named, None, Some(widest)) {
            Ok(rows) => served.extend(
                (rows.into_iter())
                    .filter(|row| row.visibility(widest) != SurfaceVisibility::Hidden)
                    .map(|row| row.object.object_id),
            ),
            Err(KernelError::Deadline) => return Err(KernelError::Deadline),
            Err(_) => match asked {
                [id] => served.extend([(*id).to_owned()]),
                _ => left.extend(<[_; 2]>::from(asked.split_at(asked.len() / 2))),
            },
        }
    }
    Ok(served)
}

/// How many objects [`served_among`] asks the served read for at once: a working value, which bounds the rows that one
/// statement answers.
const SERVED_PER_STATEMENT: usize = 1_024;

/// Returns served rows before a surface is applied.
pub(crate) fn served_classes(
    tx: &Transaction<'_>,
    requested: i64,
    ids: &str,
    scope: Option<ScopeTermFilter<'_>>,
) -> Result<Vec<ServedRow>, KernelError> {
    served_classes_selected(tx, requested, ServedSelection::Named(ids), scope, None)
}

/// [`served_classes`] for any [`ServedSelection`]; only the selected objects' rows are read and decoded. With
/// `visible_on`, rows no outcome of the approval check can make visible on that surface are omitted.
pub(crate) fn served_classes_selected(
    tx: &Transaction<'_>,
    requested: i64,
    selection: ServedSelection<'_>,
    scope: Option<ScopeTermFilter<'_>>,
    visible_on: Option<Surface>,
) -> Result<Vec<ServedRow>, KernelError> {
    let mut drafts = served_query(tx, requested, selection, scope, |rows| {
        let mut drafts: Vec<Draft> = Vec::new();
        while let Some(row) = rows.next().map_err(map_sqlite)? {
            fold_history_row(&mut drafts, row, visible_on)?;
        }
        Ok(drafts)
    })?;
    fold_given(tx, requested, &mut drafts)?;
    let approvals = draft_approvals(tx, requested, &drafts)?;
    Ok(drafts
        .into_iter()
        .filter_map(|draft| draft.finish(&approvals))
        .collect())
}

/// Runs the served-class statement of `selection` and hands its rows to `read`.
fn served_query<T>(
    tx: &Transaction<'_>,
    requested: i64,
    selection: ServedSelection<'_>,
    scope: Option<ScopeTermFilter<'_>>,
    read: impl FnOnce(&mut rusqlite::Rows<'_>) -> Result<T, KernelError>,
) -> Result<T, KernelError> {
    // Each shape's text is identical on every call, so building it once lets `prepare_cached` hash a stable string instead of a per-call `format!`.
    static NAMED_SQL: LazyLock<String> =
        LazyLock::new(|| served_classes_sql(ServedSelection::Named("")));
    static SCOPED_NAMED_SQL: LazyLock<String> =
        LazyLock::new(|| served_classes_sql(ServedSelection::ScopedNamed("", &NO_SCOPES)));
    static ALL_SQL: LazyLock<String> = LazyLock::new(|| served_classes_sql(ServedSelection::All));
    static PAGE_SQL: LazyLock<String> =
        LazyLock::new(|| served_classes_sql(ServedSelection::Page(0)));
    static NO_SCOPES: MatchingScopes = MatchingScopes(Vec::new());
    static SCOPED_PAGE_SQL: LazyLock<String> =
        LazyLock::new(|| served_classes_sql(ServedSelection::ScopedPage(0, Some(&NO_SCOPES))));
    // The scoped page with the scopes the bound term can match in the list's place, as a walk finds them.
    static TERM_PAGE_SQL: LazyLock<String> =
        LazyLock::new(|| SCOPED_PAGE_SQL.replace(BOUND_SCOPES_SQL, &matching_scopes_sql()));
    static DOMAIN_SQL: LazyLock<String> =
        LazyLock::new(|| served_classes_sql(ServedSelection::DomainDecisions("")));
    static SCOPED_DOMAIN_SQL: LazyLock<String> = LazyLock::new(|| {
        served_classes_sql(ServedSelection::ScopedDomainDecisions("", &NO_SCOPES))
    });
    let sql = match selection {
        ServedSelection::Named(_) => NAMED_SQL.as_str(),
        ServedSelection::ScopedNamed(..) => SCOPED_NAMED_SQL.as_str(),
        ServedSelection::All => ALL_SQL.as_str(),
        ServedSelection::Page(_) => PAGE_SQL.as_str(),
        ServedSelection::ScopedPage(_, Some(_)) => SCOPED_PAGE_SQL.as_str(),
        ServedSelection::ScopedPage(_, None) => TERM_PAGE_SQL.as_str(),
        ServedSelection::DomainDecisions(_) => DOMAIN_SQL.as_str(),
        ServedSelection::ScopedDomainDecisions(..) => SCOPED_DOMAIN_SQL.as_str(),
    };
    let mut statement = tx.prepare_cached(sql).map_err(map_sqlite)?;
    let decision_aliases: &[&str] = match selection {
        ServedSelection::Page(_) | ServedSelection::ScopedPage(..) => &PAGE_DECISION_ALIASES,
        ServedSelection::Named(_)
        | ServedSelection::ScopedNamed(..)
        | ServedSelection::All
        | ServedSelection::DomainDecisions(_)
        | ServedSelection::ScopedDomainDecisions(..) => &[],
    };
    assert_served_columns(&statement, decision_aliases);
    let scope_dimension = scope.map(|scope| scope.dimension.as_str());
    let scope_value = scope.map(|scope| scope.value);
    // Binding a name the statement lacks is an error, so each shape binds only its own selector.
    let params: &[(&str, &dyn rusqlite::ToSql)] = match &selection {
        ServedSelection::Named(ids) => &[
            (":governing_as_of", &requested),
            (":ids", ids),
            (":scope_dimension", &scope_dimension),
            (":scope_value", &scope_value),
        ],
        ServedSelection::ScopedNamed(ids, scopes) => &[
            (":governing_as_of", &requested),
            (":ids", ids),
            (":matching_scopes", *scopes),
        ],
        ServedSelection::DomainDecisions(domain_id) => &[
            (":governing_as_of", &requested),
            (":domain_id", domain_id),
            (":scope_dimension", &scope_dimension),
            (":scope_value", &scope_value),
        ],
        ServedSelection::ScopedDomainDecisions(domain_id, scopes) => &[
            (":governing_as_of", &requested),
            (":domain_id", domain_id),
            (":matching_scopes", *scopes),
        ],
        ServedSelection::All => &[
            (":governing_as_of", &requested),
            (":scope_dimension", &scope_dimension),
            (":scope_value", &scope_value),
        ],
        ServedSelection::Page(created_at_or_before)
        | ServedSelection::ScopedPage(created_at_or_before, None) => &[
            (":governing_as_of", &requested),
            (":created_at_or_before", created_at_or_before),
            (":scope_dimension", &scope_dimension),
            (":scope_value", &scope_value),
        ],
        ServedSelection::ScopedPage(created_at_or_before, Some(scopes)) => &[
            (":governing_as_of", &requested),
            (":created_at_or_before", created_at_or_before),
            (":matching_scopes", *scopes),
        ],
    };
    let mut rows = statement.query(params).map_err(map_sqlite)?;
    read(&mut rows)
}

/// Folds one statement row into its object's draft. `o` is the outer loop of the statement's `CROSS JOIN`, and
/// every other join is one row per object, so the history rows of one object arrive consecutively and the object
/// a row continues is the last draft.
fn fold_history_row(
    drafts: &mut Vec<Draft>,
    row: &rusqlite::Row<'_>,
    visible_on: Option<Surface>,
) -> Result<(), KernelError> {
    let history = HistoryRow::read(row).map_err(map_sqlite)?;
    match drafts.last_mut() {
        Some(draft) if draft.object_rowid == history.object_rowid => {
            draft.fold(row, &history, visible_on).map_err(map_sqlite)?;
        }
        _ => drafts.push(Draft::start(row, &history, visible_on).map_err(map_sqlite)?),
    }
    Ok(())
}

/// Folds onto each draft the class that its own project has given the bytes behind it, where the evidence it rests on is
/// no row that the project's own key wrote: a build of an earlier release let a record cite another project's evidence, and
/// evidence whose holder cannot be told is cited still. The served statement has read the class of the cited row alone,
/// onto which the project's ingest writes nothing. A class goes where that statement's own goes: the bytes behind the
/// object's own trigger restrict its latest row alone.
fn fold_given(tx: &Transaction<'_>, at: i64, drafts: &mut [Draft]) -> Result<(), KernelError> {
    static SQL: LazyLock<String> = LazyLock::new(|| {
        // A store in which no observation admitted anything skips the look for each object.
        let trigger_of = |decision: String| {
            format!(
                "SELECT t.evidence_id FROM admission_decisions r JOIN observations t ON t.object_id=r.trigger_object_id
                 WHERE r.admission_decision_id=CASE WHEN EXISTS(SELECT 1 FROM admission_decisions WHERE trigger_object_id IS NOT NULL) THEN {decision} END"
            )
        };
        let own = trigger_of(latest_own_decision_sql("a", "AND a.commit_seq<=?2"));
        let lineage = trigger_of(latest_lineage_decision_sql("a", "AND a.commit_seq<=?2"));
        let shared = format!(
            "SELECT COALESCE(d.evidence_id,b.evidence_id)
             UNION ALL SELECT v.evidence_id FROM decision_events v
             WHERE v.decision_id=d.decision_id AND v.commit_seq<=?2 AND v.event_kind='{SUPPORT_EVENT_KIND}'
             UNION ALL {lineage}"
        );
        format!(
            "SELECT i.key,COALESCE(p.exact_value,m.value),e.artifact_digest,e.evidence_id IN ({shared}) IS TRUE,
                    iif(r.object_id IS NULL,NULL,c.operation_key)
             FROM json_each(?1) i CROSS JOIN object_registry o ON o.object_id=i.value
             LEFT JOIN decisions d ON d.object_id=i.value
             LEFT JOIN observations b ON b.object_id=i.value
             CROSS JOIN scope_term p ON p.scope_id=COALESCE(d.scope_id,b.scope_id)
                AND p.dimension='project' AND p.operator IN ('exact','set')
             LEFT JOIN json_each(CAST(p.set_values AS TEXT)) m ON p.operator='set'
             CROSS JOIN evidence_meta e ON e.evidence_id IN ({shared} UNION ALL {own})
             LEFT JOIN commit_log c ON c.commit_seq=e.created_commit_seq
             LEFT JOIN object_registry r
                ON r.object_id=e.object_id AND r.created_commit_seq=e.created_commit_seq
             WHERE r.object_id IS NULL OR substr(c.operation_key,1,65) IS NOT p.exact_value||':'"
        )
    });
    // One entry for each draft, empty where it rests on nothing or is served nowhere.
    let named = Vec::from_iter(drafts.iter().map(|draft| match &draft.latest.object {
        Some(object) if draft.latest.rests_on_another_row => object.object_id.as_str(),
        _ => "",
    }));
    if named.iter().all(|id| id.is_empty()) {
        return Ok(());
    }
    let named = serde_json::to_string(&named).map_err(|_| KernelError::InvalidInput)?;
    let mut statement = tx.prepare_cached(&SQL).map_err(map_sqlite)?;
    let cited = statement.query_map(params![named, at], |row| row.try_into());
    let mut given = HashMap::new();
    for row in cited.map_err(map_sqlite)? {
        let (draft, project, digest, shared, key): (u32, String, String, bool, Option<String>) =
            row.map_err(map_sqlite)?;
        let Ok(holder) = crate::ProjectScope::new(&project) else {
            continue;
        };
        // The statement has passed over the rows of a route of the project, and this does over the reviewer's.
        if key.is_some_and(|key| crate::evidence_holder::key_names(&key, &holder) == Some(true)) {
            continue;
        }
        let bytes = (project, digest);
        if !given.contains_key(&bytes) {
            let open = (Sensitivity::Normal, crate::ProviderEgress::LocalOnly);
            let (class, _) = super::cas::class_given_by(tx, &bytes.0, &bytes.1, open)?;
            given.insert(bytes.clone(), class);
        }
        let latest = &mut drafts[draft as usize].latest;
        latest.own_fold = latest.own_fold.restrictive(given[&bytes]);
        if shared {
            latest.shared = latest.shared.restrictive(given[&bytes]);
        }
    }
    Ok(())
}

/// Whether each approval `drafts` name is valid at `requested`.
fn draft_approvals(
    tx: &Transaction<'_>,
    requested: i64,
    drafts: &[Draft],
) -> Result<HashMap<String, bool>, KernelError> {
    approval_validity(
        tx,
        requested,
        drafts.iter().flat_map(|draft| {
            draft
                .latest
                .own
                .approval_object_id
                .as_deref()
                .into_iter()
                .chain(
                    draft
                        .latest
                        .lineage
                        .iter()
                        .filter_map(|lineage| lineage.approval_object_id.as_deref()),
                )
        }),
    )
}

/// Whether a stored class differs from `first` as SQL `<>` judges them: a NULL on either side is no difference.
fn class_differs<T: Copy>(
    first: &Option<Result<T, Vec<u8>>>,
    text: Option<&[u8]>,
    as_str: fn(T) -> &'static str,
) -> bool {
    match (first, text) {
        (Some(Ok(known)), Some(text)) => as_str(*known).as_bytes() != text,
        (Some(Err(raw)), Some(text)) => raw != text,
        _ => false,
    }
}

/// A stored class as the fold compares it later: the enum when the text is known, else the raw text.
fn stored_class<T: for<'a> TryFrom<&'a [u8]>>(text: Option<&[u8]>) -> Option<Result<T, Vec<u8>>> {
    text.map(|text| T::try_from(text).map_err(|_| text.to_vec()))
}

/// The columns the served fold reads from every own-decision history row of an object.
struct HistoryRow<'r> {
    object_rowid: i64,
    commit_seq: i64,
    admission_decision_id: &'r [u8],
    texts: DecidedTexts<'r>,
    rank: Sensitivity,
    /// The row's effective maturity exceeds its recorded maturity.
    maturity_inconsistent: bool,
}

impl<'r> HistoryRow<'r> {
    fn read(row: &'r rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        let texts = DecidedTexts::read(row, &OWN_DECISION_COLUMNS)?;
        Ok(Self {
            object_rowid: row.get(OBJECT_ROWID_COLUMN)?,
            commit_seq: row.get(OWN_COMMIT_SEQ_COLUMN)?,
            admission_decision_id: bytes_column(row, OWN_ADMISSION_DECISION_ID_COLUMN)?
                .unwrap_or_default(),
            rank: history_row_rank(texts.taint_class, texts.sensitivity_class),
            maturity_inconsistent: maturity_rank(texts.effective_maturity)
                > maturity_rank(texts.maturity),
            texts,
        })
    }
}

/// Everything a served row takes from the object's latest own decision and the rows joined to it. `object` and
/// `scope_id` are `None` when the caller's surface cannot serve the row whatever the approval check says.
struct LatestRow {
    /// The class of evidence that the object cites, or of an observation that admitted it, is among those read.
    rests_on_another_row: bool,
    object: Option<ObjectRow>,
    scope_id: Option<String>,
    own: DecidedVisibility,
    /// The latest row could be interpreted under the current policy revision.
    interpretable: bool,
    lineage: Option<DecidedVisibility>,
    /// The shared class before the own history is folded in.
    shared: Sensitivity,
    /// The own row's class with its trigger folded in.
    own_fold: Sensitivity,
}

impl LatestRow {
    fn read(
        row: &rusqlite::Row<'_>,
        own: &DecidedTexts<'_>,
        visible_on: Option<Surface>,
    ) -> rusqlite::Result<Self> {
        let (own, own_sensitivity, interpretable) = decided_row(row, &OWN_DECISION_COLUMNS, own)?
            .unwrap_or((DecidedVisibility::AUDIT_ONLY, Sensitivity::Secret, false));
        let mut shared = Sensitivity::from_stored_bytes(bytes_column(row, 9)?.unwrap_or_default());
        // Neither scope may relax the other: a restriction on one
        // outlives a later permissive decision on the other, so the
        // served surface is the stricter of the two.
        let mut lineage = None;
        if let Some((lineage_row, lineage_sensitivity, _)) = decided_row(
            row,
            &LINEAGE_DECISION_COLUMNS,
            &DecidedTexts::read(row, &LINEAGE_DECISION_COLUMNS)?,
        )? {
            lineage = Some(lineage_row);
            shared = shared.restrictive(lineage_sensitivity);
        }
        if let Some(lineage_rank) = row.get::<_, Option<i64>>(LINEAGE_HISTORY_RANK_COLUMN)? {
            shared = shared.restrictive(sensitivity_from_rank(lineage_rank));
        }
        if let Some(evidence_class) = text_column(row, EVIDENCE_SENSITIVITY_COLUMN)? {
            shared = shared.restrictive(Sensitivity::from_stored(evidence_class));
        }
        let mut rests_on_another_row = false;
        // A decision or observation serves no lower than the evidence it
        // cites reads today, however it was classified when written.
        if let Some(cited_class) = text_column(row, CITED_EVIDENCE_SENSITIVITY_COLUMN)? {
            rests_on_another_row = true;
            shared = shared.restrictive(Sensitivity::from_stored(cited_class));
        }
        if let Some(support_class) = text_column(row, SUPPORT_EVIDENCE_SENSITIVITY_COLUMN)? {
            rests_on_another_row = true;
            shared = shared.restrictive(Sensitivity::from_stored(support_class));
        }
        // Nor lower than the observation that admitted it and the evidence
        // behind that observation read today.
        let (own_trigger, lineage_trigger) = TRIGGER_SENSITIVITY_COLUMNS.split_at(2);
        // The lineage trigger restricts every own row; the own trigger restricts only its own row.
        for &column in lineage_trigger {
            if let Some(trigger_class) = text_column(row, column)? {
                rests_on_another_row = true;
                shared = shared.restrictive(Sensitivity::from_stored(trigger_class));
            }
        }
        let mut own_fold = own_sensitivity;
        for &column in own_trigger {
            if let Some(trigger_class) = text_column(row, column)? {
                rests_on_another_row = true;
                own_fold = own_fold.restrictive(Sensitivity::from_stored(trigger_class));
            }
        }
        // Every later fold only restricts the row, so a row hidden under these values stays hidden.
        let decode = visible_on.is_none_or(|surface| {
            let floor = shared.restrictive(own_fold);
            let lineages = lineage.as_ref().map_or([None, None], |lineage| {
                [Some(lineage.unsupported), Some(lineage.supported)]
            });
            [own.unsupported, own.supported].into_iter().any(|own| {
                lineages.into_iter().any(|lineage| {
                    let row = match lineage {
                        Some(lineage) => served_visibility_row(Some(own), Some(lineage)),
                        None => own,
                    };
                    surface_visibility(row, surface, floor) != SurfaceVisibility::Hidden
                })
            })
        });
        let (object, scope_id) = if decode {
            (Some(object_row_from(row)?), row.get(SCOPE_ID_COLUMN)?)
        } else {
            (None, None)
        };
        Ok(Self {
            rests_on_another_row,
            object,
            scope_id,
            own,
            interpretable,
            lineage,
            shared,
            own_fold,
        })
    }
}

/// `(commit_seq, admission_decision_id)` of an own row, the order `latest_own_decision_sql` ranks rows by. The
/// identifier lives inline when it fits, so the common single-row object allocates nothing for its key.
struct OwnRowKey {
    commit_seq: i64,
    len: u8,
    inline: [u8; Self::INLINE],
    spilled: Option<Box<[u8]>>,
}

impl OwnRowKey {
    const INLINE: usize = 48;

    fn new(commit_seq: i64, admission_decision_id: &[u8]) -> Self {
        let mut inline = [0; Self::INLINE];
        let spilled = if admission_decision_id.len() <= Self::INLINE {
            inline[..admission_decision_id.len()].copy_from_slice(admission_decision_id);
            None
        } else {
            Some(admission_decision_id.into())
        };
        Self {
            commit_seq,
            len: admission_decision_id.len().min(Self::INLINE) as u8,
            inline,
            spilled,
        }
    }

    fn precedes(&self, commit_seq: i64, admission_decision_id: &[u8]) -> bool {
        let id = match &self.spilled {
            Some(spilled) => &spilled[..],
            None => &self.inline[..usize::from(self.len)],
        };
        (commit_seq, admission_decision_id) > (self.commit_seq, id)
    }
}

/// One object's served row under construction: its latest own decision plus the fold over its history.
struct Draft {
    object_rowid: i64,
    latest: LatestRow,
    latest_key: OwnRowKey,
    first_source_class: Option<Result<SourceClass, Vec<u8>>>,
    first_taint_class: Option<Result<TaintClass, Vec<u8>>>,
    /// A history row differs from the others in source or taint class, or has an effective maturity above its
    /// recorded maturity.
    inconsistent: bool,
    history_rank: Sensitivity,
}

impl Draft {
    fn start(
        row: &rusqlite::Row<'_>,
        history: &HistoryRow<'_>,
        visible_on: Option<Surface>,
    ) -> rusqlite::Result<Self> {
        Ok(Self {
            object_rowid: history.object_rowid,
            latest: LatestRow::read(row, &history.texts, visible_on)?,
            latest_key: OwnRowKey::new(history.commit_seq, history.admission_decision_id),
            first_source_class: stored_class(history.texts.source_class),
            first_taint_class: stored_class(history.texts.taint_class),
            inconsistent: history.maturity_inconsistent,
            history_rank: history.rank,
        })
    }

    fn fold(
        &mut self,
        row: &rusqlite::Row<'_>,
        history: &HistoryRow<'_>,
        visible_on: Option<Surface>,
    ) -> rusqlite::Result<()> {
        self.history_rank = self.history_rank.restrictive(history.rank);
        self.inconsistent |= history.maturity_inconsistent
            || class_differs(
                &self.first_source_class,
                history.texts.source_class,
                SourceClass::as_str,
            )
            || class_differs(
                &self.first_taint_class,
                history.texts.taint_class,
                TaintClass::as_str,
            );
        if self
            .latest_key
            .precedes(history.commit_seq, history.admission_decision_id)
        {
            self.latest = LatestRow::read(row, &history.texts, visible_on)?;
            self.latest_key = OwnRowKey::new(history.commit_seq, history.admission_decision_id);
        }
        Ok(())
    }
    fn finish(self, approvals: &HashMap<String, bool>) -> Option<ServedRow> {
        let Self {
            latest,
            inconsistent,
            history_rank,
            ..
        } = self;
        let LatestRow {
            object,
            scope_id,
            mut own,
            interpretable,
            lineage,
            mut shared,
            own_fold,
            ..
        } = latest;
        let mut object = object?;
        // An uninterpretable or inconsistent own row forces `AuditOnly` and a `Secret` shared class: the history rows that make it so stay under any row that replaces it.
        if !interpretable || inconsistent {
            own = DecidedVisibility::AUDIT_ONLY;
            shared = Sensitivity::Secret;
        }
        shared = shared.restrictive(history_rank);
        object.sensitivity = shared.restrictive(own_fold);
        Some(ServedRow {
            object,
            scope_id,
            own: own.resolve(approvals),
            lineage: lineage.map(|lineage| lineage.resolve(approvals)),
            shared_sensitivity: shared,
        })
    }
}

fn approval_validity<'a>(
    tx: &Transaction<'_>,
    requested: i64,
    approvals: impl Iterator<Item = &'a str>,
) -> Result<HashMap<String, bool>, KernelError> {
    static SQL: LazyLock<String> = LazyLock::new(approval_validity_sql);
    let distinct: BTreeSet<&str> = approvals.collect();
    if distinct.is_empty() {
        return Ok(HashMap::new());
    }
    let ids = serde_json::to_string(&distinct).map_err(|_| KernelError::InvalidInput)?;
    let mut judged = tx
        .prepare_cached(&SQL)
        .map_err(map_sqlite)?
        .query_map(
            rusqlite::named_params! { ":governing_as_of": requested, ":ids": ids },
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?)),
        )
        .map_err(map_sqlite)?
        .collect::<rusqlite::Result<HashMap<_, _>>>()
        .map_err(map_sqlite)?;
    for (approval, valid) in &mut judged {
        *valid = *valid && chain_cites_normal(tx, approval, requested)?;
    }
    Ok(judged)
}
// policy-digest:serving-end

/// The most bytes of one list a [`ScopeListSlot`] keeps: the 65,536 that `docs/host-wire-protocol.md` states for a
/// route's list in its section on `kernel.chain`. A list of [`MOST_KEPT_SCOPES`] scopes whose ids a kernel route
/// wrote takes about 38 KiB for projects and 76,801 bytes for principals, whose ids are of 147 bytes, so a slot
/// keeps the list of at most 436 scopes of principals. The ids of the matching scopes are among the kept ones, so
/// this bounds both lists.
const MOST_KEPT_LIST_BYTES: usize = 64 * 1024;

/// The scopes a request under one scope term reads by, listed in one snapshot of one store, with what they are
/// listed for: a scope's row and its terms are written once, in the commit that creates it, and never changed, so
/// the lists hold for each snapshot of the same history with the same newest scope.
#[derive(Debug)]
struct ScopeLists {
    incarnation: crate::CommitReadIncarnation,
    /// The commit that created the store's newest scope.
    newest_scope: i64,
    dimension: Dimension,
    value: String,
    /// What [`matching_scopes`] answers.
    matching: MatchingScopes,
    /// What [`kept_scopes`] answers.
    kept: MatchingScopes,
}

/// Where the requests of one route keep the lists of scopes they read by, so that, where the lists fit, they pass
/// over the store's scope terms once and again only behind a new scope. It starts empty, holds scope ids in memory
/// alone, at most 512 of them (`MOST_KEPT_SCOPES`) and 64 KiB (`MOST_KEPT_LIST_BYTES`) in each of its two lists,
/// and is gone with its owner.
#[derive(Debug, Default)]
pub struct ScopeListSlot(Mutex<Option<Arc<ScopeLists>>>);

impl ScopeListSlot {
    /// Bytes one slot may retain: its two lists, and beside them what they are listed for, with a term value of the
    /// 64 bytes of a project's digest, the one a route's requests name.
    pub const RETAINED_BYTES_BOUND: u64 = 2 * MOST_KEPT_LIST_BYTES as u64 + 512;

    /// The lists for `term` in the snapshot `tx` reads, of the history `incarnation`: the ones held where they are
    /// of that history, newest scope and term, else listed anew, and held unless the slot holds a newer scope's.
    /// `None` where [`kept_scopes`] answers none or a list past [`MOST_KEPT_LIST_BYTES`]. Such a listing, and one
    /// that fails or that the reader's budget stops, leaves the slot with a newer scope's lists or empty, since no
    /// later snapshot is of an older newest scope.
    fn at(
        &self,
        tx: &Transaction<'_>,
        incarnation: crate::CommitReadIncarnation,
        term: ScopeTermFilter<'_>,
    ) -> Result<Option<Arc<ScopeLists>>, KernelError> {
        const NEWEST_SCOPE_SQL: &str = "SELECT COALESCE(MAX(created_commit_seq),0) FROM scopes";
        let slot = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let newest_scope = tx
            .query_row_cached(NEWEST_SCOPE_SQL, [], |row| row.get(0))
            .map_err(map_sqlite)?;
        // A request whose snapshot is older than the one the slot's lists are of leaves those in place.
        let newer =
            |held: &ScopeLists| held.incarnation == incarnation && held.newest_scope > newest_scope;
        let mut held = slot();
        if let Some(lists) = held.as_ref().filter(|held| {
            (held.incarnation, held.newest_scope) == (incarnation, newest_scope)
                && (held.dimension, held.value.as_str()) == (term.dimension, term.value)
        }) {
            return Ok(Some(Arc::clone(lists)));
        }
        held.take_if(|held| !newer(held));
        drop(held);
        let kept = kept_scopes(tx, term)?.filter(|kept| kept.0.len() <= MOST_KEPT_LIST_BYTES);
        let Some(kept) = kept else {
            return Ok(None);
        };
        let Some(matching) = matching_scopes(tx, term).map_err(map_sqlite)? else {
            return Ok(None);
        };
        let lists = Arc::new(ScopeLists {
            incarnation,
            newest_scope,
            dimension: term.dimension,
            value: term.value.to_owned(),
            matching,
            kept,
        });
        let mut held = slot();
        if !held.as_ref().is_some_and(|held| newer(held)) {
            *held = Some(Arc::clone(&lists));
        }
        Ok(Some(lists))
    }
}

/// The scopes that can match a scope term, in the snapshot of the preview that answered them; see
/// [`crate::Preview::scopes_that_can_match`].
pub struct ScopesThatCanMatch<'a> {
    tx: &'a Transaction<'a>,
    lists: Arc<ScopeLists>,
}

/// [`crate::envelope::UNDER_SCOPE_SQL`] for the scopes of the list bound as `?1`: at most one seek for each.
const UNDER_LISTED_SCOPES_SQL: [&str; 2] = [
    "SELECT 1 FROM json_each(?1) s CROSS JOIN decisions d INDEXED BY idx_decisions_scope_fk
      WHERE d.scope_id=s.value AND d.rowid=?2 LIMIT 1",
    "SELECT 1 FROM json_each(?1) s CROSS JOIN observations b INDEXED BY idx_observations_scope_fk
      WHERE b.scope_id=s.value AND b.rowid=?2 LIMIT 1",
];

impl Preview<'_> {
    /// The scopes whose term can match `scope`, from `lists` or by a pass over the terms of the scopes the store
    /// holds: candidates, since the list keeps a redacted term and one whose operator it does not evaluate, and
    /// reads no term on another dimension. A scope with no term on the dimension is left out. `None` where the
    /// slot keeps no lists for this snapshot: more than 512 scopes can match or hold no term on the dimension, or
    /// their list passes 64 KiB.
    pub fn scopes_that_can_match(
        &self,
        scope: ScopeTermFilter<'_>,
        lists: &ScopeListSlot,
    ) -> Result<Option<ScopesThatCanMatch<'_>>, KernelError> {
        let lists = lists.at(self.tx, self.incarnation(), scope)?;
        Ok(lists.map(|lists| ScopesThatCanMatch { tx: self.tx, lists }))
    }
}

impl ScopesThatCanMatch<'_> {
    /// [`Envelope::scope_holds_object`] for these scopes, with at most one seek in each table for each of them:
    /// where the engine numbered the rows, an id that a scope outside the list holds and an id nobody wrote run the
    /// same seeks, but for finding the held id's own index entry. `true` says a candidate holds the id, and the
    /// scope of its row is the caller's to test.
    pub fn hold_object(&self, object_id: &str) -> Result<bool, KernelError> {
        let listed = &self.lists.matching;
        crate::envelope::sought_under(self.tx, &UNDER_LISTED_SCOPES_SQL, listed, object_id)
    }
}

/// Fail-stop guard for the positional reads in `decided_row`: every offset
/// constant must name the alias it was written against. Runs in release
/// builds too — the columns adjacent to each offset are all TEXT, so a
/// desynced constant reads a type-compatible wrong value and misgates
/// visibility instead of erroring. A few string compares per call is
/// negligible next to the multi-join query this guards.
fn assert_served_columns(statement: &rusqlite::Statement<'_>, decision_aliases: &[&str]) {
    // Per-field checks catch swapped interior aliases that count and
    // block-anchor checks miss.
    let expected = [
        (OWN_DECISION_COLUMNS.maturity, "d_maturity"),
        (
            OWN_DECISION_COLUMNS.effective_maturity,
            "d_effective_maturity",
        ),
        (OWN_DECISION_COLUMNS.disposition, "d_disposition"),
        (OWN_DECISION_COLUMNS.visibility, "d_visibility"),
        (OWN_DECISION_COLUMNS.taint_class, "d_taint_class"),
        (OWN_DECISION_COLUMNS.source_class, "d_source_class"),
        (OWN_DECISION_COLUMNS.policy_revision, "d_policy_revision"),
        (
            OWN_DECISION_COLUMNS.sensitivity_class,
            "d_sensitivity_class",
        ),
        (
            OWN_DECISION_COLUMNS.approval_object_id,
            "d_approval_object_id",
        ),
        (LINEAGE_DECISION_COLUMNS.maturity, "s_maturity"),
        (
            LINEAGE_DECISION_COLUMNS.effective_maturity,
            "s_effective_maturity",
        ),
        (LINEAGE_DECISION_COLUMNS.disposition, "s_disposition"),
        (LINEAGE_DECISION_COLUMNS.visibility, "s_visibility"),
        (LINEAGE_DECISION_COLUMNS.taint_class, "s_taint_class"),
        (LINEAGE_DECISION_COLUMNS.source_class, "s_source_class"),
        (
            LINEAGE_DECISION_COLUMNS.policy_revision,
            "s_policy_revision",
        ),
        (
            LINEAGE_DECISION_COLUMNS.sensitivity_class,
            "s_sensitivity_class",
        ),
        (
            LINEAGE_DECISION_COLUMNS.approval_object_id,
            "s_approval_object_id",
        ),
        (ACCEPTED_DECISION_COLUMN, "accepted_decision"),
        (LINEAGE_HISTORY_RANK_COLUMN, "lineage_history_rank"),
        (OWN_COMMIT_SEQ_COLUMN, "d_commit_seq"),
        (SCOPE_ID_COLUMN, "scope_id"),
        (EVIDENCE_SENSITIVITY_COLUMN, "evidence_sensitivity_class"),
        (
            CITED_EVIDENCE_SENSITIVITY_COLUMN,
            "cited_evidence_sensitivity_class",
        ),
        (
            SUPPORT_EVIDENCE_SENSITIVITY_COLUMN,
            "support_evidence_sensitivity_class",
        ),
        (
            TRIGGER_SENSITIVITY_COLUMNS[0],
            "d_trigger_sensitivity_class",
        ),
        (
            TRIGGER_SENSITIVITY_COLUMNS[1],
            "d_trigger_evidence_sensitivity_class",
        ),
        (
            TRIGGER_SENSITIVITY_COLUMNS[2],
            "s_trigger_sensitivity_class",
        ),
        (
            TRIGGER_SENSITIVITY_COLUMNS[3],
            "s_trigger_evidence_sensitivity_class",
        ),
        (OWN_ADMISSION_DECISION_ID_COLUMN, "d_admission_decision_id"),
        (OBJECT_ROWID_COLUMN, "o_rowid"),
    ];
    assert_eq!(
        statement.column_count(),
        PAGE_DECISION_COLUMN + decision_aliases.len(),
        "served_rows must select exactly {} columns",
        PAGE_DECISION_COLUMN + decision_aliases.len()
    );
    let decisions = decision_aliases
        .iter()
        .enumerate()
        .map(|(offset, alias)| (PAGE_DECISION_COLUMN + offset, *alias));
    for (index, alias) in expected.into_iter().chain(decisions) {
        assert_eq!(
            statement.column_name(index).ok(),
            Some(alias),
            "served_rows column {index} must be {alias}"
        );
    }
}

impl SourceClass {
    /// Lets a caller refuse an illegal pair before opening a transaction;
    /// `evaluate_admission` refuses the same pair as `KernelError::AdmissionPolicy`.
    pub const fn allows(self, taint: TaintClass) -> bool {
        source_allows_taint(self, taint)
    }
}

// policy-digest:tables-start
impl Maturity {
    const fn rank(self) -> u8 {
        match self {
            Self::Candidate => 0,
            Self::Corroborated => 1,
            Self::Verified => 2,
            Self::Approved => 3,
            Self::Enforced => 4,
        }
    }

    const fn max(self, other: Self) -> Self {
        if self.rank() >= other.rank() {
            self
        } else {
            other
        }
    }

    const fn min(self, other: Self) -> Self {
        if self.rank() <= other.rank() {
            self
        } else {
            other
        }
    }
}

pub const fn served_visibility_row(
    stored: Option<VisibilityRow>,
    expected: Option<VisibilityRow>,
) -> VisibilityRow {
    match (stored, expected) {
        (None, _) | (_, None) => VisibilityRow::AuditOnly,
        (Some(stored), Some(expected)) => match (stored, expected) {
            (VisibilityRow::AuditOnly, _) | (_, VisibilityRow::AuditOnly) => {
                VisibilityRow::AuditOnly
            }
            (VisibilityRow::ReviewOnly, _) | (_, VisibilityRow::ReviewOnly) => {
                VisibilityRow::ReviewOnly
            }
            (VisibilityRow::ExplicitLabeled, _) | (_, VisibilityRow::ExplicitLabeled) => {
                VisibilityRow::ExplicitLabeled
            }
            (VisibilityRow::Automatic, VisibilityRow::Automatic) => VisibilityRow::Automatic,
        },
    }
}

pub const fn surface_visibility(
    row: VisibilityRow,
    surface: Surface,
    sensitivity: Sensitivity,
) -> SurfaceVisibility {
    if matches!(sensitivity, Sensitivity::Secret)
        || matches!(
            (sensitivity, surface),
            (
                Sensitivity::Sensitive,
                Surface::AutoInject | Surface::AutoSearch
            )
        )
    {
        return SurfaceVisibility::Hidden;
    }
    match (row, surface) {
        (VisibilityRow::Automatic, _) => SurfaceVisibility::Visible,
        (VisibilityRow::ExplicitLabeled, Surface::ExplicitSearch) => SurfaceVisibility::Labeled,
        _ => SurfaceVisibility::Hidden,
    }
}

// A `None` disposition leaves the prior disposition in place.
const fn event_effect(
    event: EventKind,
    current: Maturity,
) -> (Maturity, Option<Disposition>, Outcome) {
    match event {
        EventKind::ExplicitReject => (current, Some(Disposition::Rejected), Outcome::Reject),
        EventKind::Correct => (current, Some(Disposition::Superseded), Outcome::Correct),
        EventKind::Replace => (current, Some(Disposition::Superseded), Outcome::Replace),
        EventKind::AcceptedAdr | EventKind::Approve => (Maturity::Approved, None, Outcome::Promote),
        EventKind::Enforce => (Maturity::Enforced, None, Outcome::Promote),
        EventKind::CodeObserved | EventKind::ConfigObserved | EventKind::Verify => {
            (Maturity::Verified, None, Outcome::Promote)
        }
        EventKind::Corroborate => (Maturity::Corroborated, None, Outcome::Promote),
        EventKind::ApprovalRevoked => (current, None, Outcome::DemoteSupport),
        EventKind::MarkStale => (current, Some(Disposition::Stale), Outcome::Deny),
        EventKind::MarkDisputed => (current, Some(Disposition::Disputed), Outcome::Deny),
        EventKind::Contradict => (current, Some(Disposition::Contradicted), Outcome::Deny),
        EventKind::Quarantine => (current, Some(Disposition::Quarantined), Outcome::Quarantine),
        EventKind::Other => (current, None, Outcome::Deny),
    }
}

const fn disposition_restrictiveness(disposition: Disposition) -> u8 {
    match disposition {
        Disposition::Active => 0,
        Disposition::Stale | Disposition::Disputed | Disposition::Superseded => 1,
        Disposition::Rejected => 2,
        Disposition::Contradicted | Disposition::Quarantined => 3,
    }
}

const fn auto_admit_event(event: EventKind) -> bool {
    matches!(
        event,
        EventKind::ExplicitReject
            | EventKind::Correct
            | EventKind::Replace
            | EventKind::AcceptedAdr
            | EventKind::CodeObserved
            | EventKind::ConfigObserved
    )
}

const fn event_can_raise_support(event: EventKind) -> bool {
    matches!(
        event,
        EventKind::AcceptedAdr
            | EventKind::CodeObserved
            | EventKind::ConfigObserved
            | EventKind::Corroborate
            | EventKind::Verify
            | EventKind::Approve
            | EventKind::Enforce
    )
}

const fn automatic_ceiling(source: SourceClass, taint: TaintClass) -> Maturity {
    match (source, taint) {
        (SourceClass::ExplicitUser, TaintClass::UserExplicit | TaintClass::UserInferred)
        | (
            SourceClass::TrustedLocalCode | SourceClass::TrustedToolResult,
            TaintClass::CurrentCode | TaintClass::CurrentTest | TaintClass::CurrentConfig,
        ) => Maturity::Verified,
        (
            _,
            TaintClass::RepoUntrustedText
            | TaintClass::ToolUntrustedOutput
            | TaintClass::AssistantInference
            | TaintClass::MemoryClassifierInference
            | TaintClass::Personal
            | TaintClass::Unclassifiable,
        ) => Maturity::Candidate,
        _ => Maturity::Candidate,
    }
}

/// An accepted ADR with verified-or-higher automatic maturity reaches `Approved`
/// without a separate approval object.
/// `subject_is_accepted_decision` confines the accepted-record exception to the object kind that
/// can hold authority; without it any subject submitted under `AcceptedAdr` would self-approve.
const fn admission_ceiling(
    event: EventKind,
    automatic: Maturity,
    subject_is_accepted_decision: bool,
) -> Maturity {
    match event {
        EventKind::AcceptedAdr
            if subject_is_accepted_decision && automatic.rank() >= Maturity::Verified.rank() =>
        {
            Maturity::Approved
        }
        _ => automatic,
    }
}

const fn sensitivity_floor(taint: TaintClass) -> Sensitivity {
    match taint {
        TaintClass::Personal | TaintClass::Unclassifiable => Sensitivity::Sensitive,
        _ => Sensitivity::Normal,
    }
}

const fn visibility_row(maturity: Maturity, disposition: Disposition) -> VisibilityRow {
    match disposition {
        Disposition::Active if maturity.rank() >= Maturity::Verified.rank() => {
            VisibilityRow::Automatic
        }
        Disposition::Active
        | Disposition::Stale
        | Disposition::Disputed
        | Disposition::Superseded => VisibilityRow::ExplicitLabeled,
        Disposition::Rejected => VisibilityRow::ReviewOnly,
        Disposition::Contradicted | Disposition::Quarantined => VisibilityRow::AuditOnly,
    }
}

const fn source_allows_taint(source: SourceClass, taint: TaintClass) -> bool {
    match source {
        SourceClass::ExplicitUser => matches!(
            taint,
            TaintClass::UserExplicit | TaintClass::UserInferred | TaintClass::Personal
        ),
        SourceClass::TrustedLocalCode => matches!(
            taint,
            TaintClass::CurrentCode
                | TaintClass::CurrentTest
                | TaintClass::CurrentConfig
                | TaintClass::RepoUntrustedText
                | TaintClass::Personal
                | TaintClass::Unclassifiable
        ),
        SourceClass::TrustedToolResult => matches!(
            taint,
            TaintClass::CurrentCode
                | TaintClass::CurrentTest
                | TaintClass::CurrentConfig
                | TaintClass::ToolUntrustedOutput
                | TaintClass::Personal
                | TaintClass::Unclassifiable
        ),
        SourceClass::UntrustedRepoText => matches!(
            taint,
            TaintClass::RepoUntrustedText | TaintClass::Personal | TaintClass::Unclassifiable
        ),
        SourceClass::UntrustedWeb => matches!(
            taint,
            TaintClass::ToolUntrustedOutput | TaintClass::Personal | TaintClass::Unclassifiable
        ),
        SourceClass::ModelInference => matches!(
            taint,
            TaintClass::UserInferred
                | TaintClass::AssistantInference
                | TaintClass::MemoryClassifierInference
                | TaintClass::Personal
                | TaintClass::Unclassifiable
        ),
    }
}
// policy-digest:tables-end

impl EventKind {
    /// The disposition an admitted event of this kind moves its subject to;
    /// `None` for events that leave the disposition alone. Reads the fixed
    /// event table, so a caller can tell a denied transition (the subject kept
    /// another disposition) from an admitted one without a second copy of it.
    pub fn requested_disposition(self) -> Option<Disposition> {
        event_effect(self, Maturity::Candidate).1
    }
}

const _: () = {
    assert!(Maturity::Candidate.rank() < Maturity::Corroborated.rank());
    assert!(Maturity::Corroborated.rank() < Maturity::Verified.rank());
    assert!(Maturity::Verified.rank() < Maturity::Approved.rank());
    assert!(Maturity::Approved.rank() < Maturity::Enforced.rank());
    assert!((Sensitivity::Normal as u8) < (Sensitivity::Sensitive as u8));
    assert!((Sensitivity::Sensitive as u8) < (Sensitivity::Secret as u8));
};

// `FromStr` for each `string_enum` through its `TryFrom<&str>`, placed here so cited lines above keep their numbers.
macro_rules! string_enum_from_str {
    ($($name:ident),+ $(,)?) => {$(
        impl std::str::FromStr for $name {
            type Err = KernelError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::try_from(value)
            }
        }
    )+};
}

string_enum_from_str! {
    Maturity, SourceClass, TaintClass, Disposition, EventKind,
    VisibilityRow, Surface, SurfaceVisibility, Outcome,
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;

    fn served_row(
        own: VisibilityRow,
        lineage: Option<VisibilityRow>,
        sensitivity: Sensitivity,
    ) -> ServedRow {
        served_row_folding(own, lineage, sensitivity, sensitivity)
    }

    /// `served` is the class the stored own row serves at; `shared` is the class every own row of the object inherits.
    fn served_row_folding(
        own: VisibilityRow,
        lineage: Option<VisibilityRow>,
        served: Sensitivity,
        shared: Sensitivity,
    ) -> ServedRow {
        ServedRow {
            object: ObjectRow {
                object_id: "object".to_string(),
                object_kind: "decision".to_string(),
                domain_id: "domain".to_string(),
                source_kind: "repo".to_string(),
                source_id: "lineage".to_string(),
                source_revision: 1,
                created_commit_seq: 1,
                invalidated_commit_seq: None,
                superseded_by: None,
                sensitivity: served,
            },
            scope_id: None,
            own,
            lineage,
            shared_sensitivity: shared,
        }
    }

    /// The stored own row's trigger classifies what it serves today, not a row that replaces it; the registry and lineage classes bind both.
    #[test]
    fn served_row_projects_a_replaced_own_row_without_the_stored_trigger_fold() {
        const SURFACES: [Surface; 3] = [
            Surface::AutoInject,
            Surface::AutoSearch,
            Surface::ExplicitSearch,
        ];
        let by_trigger = served_row_folding(
            VisibilityRow::Automatic,
            None,
            Sensitivity::Secret,
            Sensitivity::Normal,
        );
        assert_eq!(
            SURFACES.map(|surface| by_trigger.visibility(surface)),
            [SurfaceVisibility::Hidden; 3]
        );
        assert_eq!(
            SURFACES.map(|surface| {
                by_trigger.visibility_with(
                    VisibilityRow::ExplicitLabeled,
                    Sensitivity::Normal,
                    surface,
                )
            }),
            [
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Labeled
            ]
        );
        let by_registry = served_row_folding(
            VisibilityRow::Automatic,
            None,
            Sensitivity::Secret,
            Sensitivity::Secret,
        );
        assert_eq!(
            SURFACES.map(|surface| {
                by_registry.visibility_with(
                    VisibilityRow::ExplicitLabeled,
                    Sensitivity::Normal,
                    surface,
                )
            }),
            [SurfaceVisibility::Hidden; 3]
        );
    }

    /// A hypothetical own row is judged the way the stored one is: the
    /// lineage row still wins when stricter, and the folded sensitivity only
    /// ever tightens.
    #[test]
    fn served_row_projects_a_replaced_own_row_under_the_stored_lineage_and_sensitivity() {
        const SURFACES: [Surface; 3] = [
            Surface::AutoInject,
            Surface::AutoSearch,
            Surface::ExplicitSearch,
        ];
        let all = |row: &ServedRow, own, sensitivity| {
            SURFACES.map(|surface| row.visibility_with(own, sensitivity, surface))
        };
        let automatic = served_row(VisibilityRow::Automatic, None, Sensitivity::Normal);
        assert_eq!(
            SURFACES.map(|surface| automatic.visibility(surface)),
            [
                SurfaceVisibility::Visible,
                SurfaceVisibility::Visible,
                SurfaceVisibility::Visible
            ]
        );
        assert_eq!(
            all(
                &automatic,
                VisibilityRow::ExplicitLabeled,
                Sensitivity::Normal
            ),
            [
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Labeled
            ]
        );
        assert_eq!(
            all(&automatic, VisibilityRow::AuditOnly, Sensitivity::Normal),
            [SurfaceVisibility::Hidden; 3]
        );
        // The stricter sensitivity supplied by the evaluation hides the automatic surfaces.
        assert_eq!(
            all(&automatic, VisibilityRow::Automatic, Sensitivity::Sensitive),
            [
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Visible
            ]
        );
        // A secret object stays hidden however permissive the supplied classes are.
        let secret = served_row(VisibilityRow::Automatic, None, Sensitivity::Secret);
        assert_eq!(
            all(&secret, VisibilityRow::Automatic, Sensitivity::Normal),
            [SurfaceVisibility::Hidden; 3]
        );
        // A labeled lineage row caps a relaxed own row at labeled; an absent lineage row caps nothing.
        let capped = served_row(
            VisibilityRow::ExplicitLabeled,
            Some(VisibilityRow::ExplicitLabeled),
            Sensitivity::Normal,
        );
        assert_eq!(
            all(&capped, VisibilityRow::Automatic, Sensitivity::Normal),
            [
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Hidden,
                SurfaceVisibility::Labeled
            ]
        );
        let uncapped = served_row(VisibilityRow::ExplicitLabeled, None, Sensitivity::Normal);
        assert_eq!(
            all(&uncapped, VisibilityRow::Automatic, Sensitivity::Normal),
            [SurfaceVisibility::Visible; 3]
        );
        // An audit-only lineage row hides the object whatever its own row becomes.
        let audited = served_row(
            VisibilityRow::Automatic,
            Some(VisibilityRow::AuditOnly),
            Sensitivity::Normal,
        );
        assert_eq!(
            SURFACES.map(|surface| audited.visibility(surface)),
            [SurfaceVisibility::Hidden; 3]
        );
        assert_eq!(
            all(&audited, VisibilityRow::Automatic, Sensitivity::Normal),
            [SurfaceVisibility::Hidden; 3]
        );
    }

    #[test]
    fn vocabularies_round_trip_and_reject_unknown_tokens() {
        macro_rules! check {
            ($type:ty) => {
                for value in <$type>::ALL {
                    assert_eq!(<$type>::try_from(value.as_str()), Ok(*value));
                }
                assert_eq!(
                    <$type>::try_from("unknown"),
                    Err(KernelError::AdmissionPolicy)
                );
            };
        }
        check!(Maturity);
        check!(SourceClass);
        check!(TaintClass);
        check!(Disposition);
        check!(EventKind);
        check!(VisibilityRow);
        check!(Surface);
        check!(Outcome);
    }

    /// A dispute with evidence, judged against every prior maturity pair and
    /// disposition, denies, never raises maturity, and never moves to a less
    /// restrictive disposition without an approval; carrying evidence changes
    /// none of this.
    #[test]
    fn a_dispute_with_evidence_never_raises_standing_across_the_grid() {
        let landed = |prior: Disposition, event: EventKind| match (prior, event) {
            (
                Disposition::Active
                | Disposition::Stale
                | Disposition::Disputed
                | Disposition::Superseded,
                EventKind::MarkDisputed,
            ) => Disposition::Disputed,
            (
                Disposition::Active
                | Disposition::Stale
                | Disposition::Disputed
                | Disposition::Superseded
                | Disposition::Rejected
                | Disposition::Contradicted
                | Disposition::Quarantined,
                EventKind::Contradict,
            ) => Disposition::Contradicted,
            (Disposition::Rejected, EventKind::MarkDisputed) => Disposition::Rejected,
            (Disposition::Contradicted, EventKind::MarkDisputed) => Disposition::Contradicted,
            (Disposition::Quarantined, EventKind::MarkDisputed) => Disposition::Quarantined,
            (prior, event) => unreachable!("{prior:?} {event:?}"),
        };
        let mut judged = 0;
        for historical in Maturity::ALL {
            for effective in Maturity::ALL {
                if effective.rank() > historical.rank() {
                    continue;
                }
                for disposition in Disposition::ALL {
                    for event in [EventKind::MarkDisputed, EventKind::Contradict] {
                        for has_evidence in [true, false] {
                            let prior = PriorDecision {
                                historical_maturity: *historical,
                                effective_maturity: *effective,
                                disposition: *disposition,
                                outcome: Outcome::Admit,
                                source_class: SourceClass::ModelInference,
                                taint_class: TaintClass::UserInferred,
                                sensitivity: Sensitivity::Normal,
                            };
                            let result = evaluate_admission(EvaluationInputs {
                                source_class: SourceClass::ModelInference,
                                taint_class: TaintClass::UserInferred,
                                prior: Some(prior),
                                candidate_sensitivity: Sensitivity::Normal,
                                predecessor_sensitivity: None,
                                approval_valid: false,
                                supporting_authority: None,
                                subject_is_accepted_decision: false,
                                event,
                                has_evidence,
                                remaining_support: None,
                            })
                            .unwrap();
                            let case =
                                format!("{historical:?} {effective:?} {disposition:?} {event:?}");
                            assert_eq!(result.outcome, Outcome::Deny, "{case}");
                            assert_eq!(result.historical_maturity, *historical, "{case}");
                            assert!(
                                result.effective_maturity.get().rank() <= effective.rank(),
                                "{case}"
                            );
                            assert!(
                                disposition_restrictiveness(result.disposition)
                                    >= disposition_restrictiveness(*disposition),
                                "{case}"
                            );
                            let requested = event.requested_disposition().unwrap();
                            if disposition_restrictiveness(requested)
                                < disposition_restrictiveness(*disposition)
                            {
                                assert_eq!(result.disposition, *disposition, "{case}");
                            } else {
                                assert_eq!(result.disposition, requested, "{case}");
                            }
                            assert_eq!(result.disposition, landed(*disposition, event), "{case}");
                            judged += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(judged, 15 * Disposition::ALL.len() * 2 * 2);
    }

    #[test]
    fn every_legal_source_taint_pair_enforces_its_automatic_ceiling() {
        let mut legal_pairs = 0;
        for source_class in SourceClass::ALL {
            for taint_class in TaintClass::ALL {
                if !source_allows_taint(*source_class, *taint_class) {
                    continue;
                }
                legal_pairs += 1;
                let input = EvaluationInputs {
                    source_class: *source_class,
                    taint_class: *taint_class,
                    prior: None,
                    candidate_sensitivity: Sensitivity::Normal,
                    predecessor_sensitivity: None,
                    approval_valid: false,
                    supporting_authority: None,
                    subject_is_accepted_decision: false,
                    event: EventKind::CodeObserved,
                    has_evidence: true,
                    remaining_support: None,
                };
                let automatic = evaluate_admission(input).unwrap();
                let expected = match (source_class, taint_class) {
                    (
                        SourceClass::ExplicitUser,
                        TaintClass::UserExplicit | TaintClass::UserInferred,
                    )
                    | (
                        SourceClass::TrustedLocalCode | SourceClass::TrustedToolResult,
                        TaintClass::CurrentCode
                        | TaintClass::CurrentTest
                        | TaintClass::CurrentConfig,
                    ) => Maturity::Verified,
                    _ => Maturity::Candidate,
                };
                assert_eq!(
                    automatic.historical_maturity, expected,
                    "{source_class:?}/{taint_class:?}"
                );
                assert_eq!(
                    evaluate_admission(EvaluationInputs {
                        approval_valid: true,
                        supporting_authority: Some(true),
                        subject_is_accepted_decision: false,
                        ..input
                    })
                    .unwrap()
                    .historical_maturity,
                    Maturity::Verified,
                    "{source_class:?}/{taint_class:?} with approval"
                );
            }
        }
        assert_eq!(legal_pairs, 26);
    }

    #[test]
    fn a_correction_requires_its_predecessor_sensitivity() {
        for event in [EventKind::Correct, EventKind::Replace] {
            let missing = EvaluationInputs {
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                prior: None,
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: None,
                approval_valid: true,
                event,
                has_evidence: true,
                remaining_support: None,
                supporting_authority: None,
                subject_is_accepted_decision: false,
            };
            assert_eq!(
                evaluate_admission(missing),
                Err(KernelError::AdmissionPolicy),
                "{event:?}"
            );
            assert_eq!(
                evaluate_admission(EvaluationInputs {
                    predecessor_sensitivity: Some(Sensitivity::Secret),
                    ..missing
                })
                .unwrap()
                .sensitivity,
                Sensitivity::Secret,
                "{event:?}"
            );
        }
    }

    #[test]
    fn a_denied_transition_reports_denial_even_when_state_is_unchanged() {
        let prior = PriorDecision {
            historical_maturity: Maturity::Verified,
            effective_maturity: Maturity::Verified,
            disposition: Disposition::Active,
            outcome: Outcome::Admit,
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            sensitivity: Sensitivity::Normal,
        };
        let denied = evaluate_admission(EvaluationInputs {
            source_class: prior.source_class,
            taint_class: prior.taint_class,
            prior: Some(prior),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            event: EventKind::Approve,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        })
        .unwrap();
        assert_eq!(denied.outcome, Outcome::Deny);
        assert_eq!(denied.historical_maturity, Maturity::Verified);
        assert_eq!(denied.effective_maturity.get(), Maturity::Verified);

        let repeated = evaluate_admission(EvaluationInputs {
            source_class: prior.source_class,
            taint_class: prior.taint_class,
            prior: Some(PriorDecision {
                outcome: Outcome::Deny,
                ..prior
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            event: EventKind::Approve,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        })
        .unwrap();
        assert_eq!(repeated.outcome, Outcome::Deny);
    }

    #[test]
    fn an_authority_event_requires_approval_even_at_an_unchanged_rung() {
        let base = EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: None,
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: Some(Sensitivity::Normal),
            approval_valid: false,
            event: EventKind::Other,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        };
        let settled = PriorDecision {
            historical_maturity: Maturity::Approved,
            effective_maturity: Maturity::Approved,
            disposition: Disposition::Active,
            outcome: Outcome::Promote,
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            sensitivity: Sensitivity::Normal,
        };
        for (prior, event) in [
            (settled, EventKind::Approve),
            (
                PriorDecision {
                    historical_maturity: Maturity::Enforced,
                    effective_maturity: Maturity::Enforced,
                    ..settled
                },
                EventKind::Enforce,
            ),
        ] {
            let unauthorized = EvaluationInputs {
                prior: Some(prior),
                event,
                ..base
            };
            let result = evaluate_admission(unauthorized).unwrap();
            assert_eq!(result.outcome, Outcome::Deny, "{event:?}");

            let authorized = evaluate_admission(EvaluationInputs {
                approval_valid: true,
                ..unauthorized
            })
            .unwrap();
            assert_eq!(authorized.outcome, prior.outcome, "{event:?}");
        }
    }

    #[test]
    fn only_closed_auto_admit_event_set_avoids_approval() {
        for event in EventKind::ALL {
            let result = evaluate_admission(EvaluationInputs {
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                prior: None,
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: Some(Sensitivity::Normal),
                approval_valid: false,
                supporting_authority: None,
                subject_is_accepted_decision: true,
                event: *event,
                has_evidence: true,
                remaining_support: (*event == EventKind::ApprovalRevoked)
                    .then_some(Maturity::Candidate),
            });
            let result = result.unwrap();
            let admitted = matches!(
                event,
                EventKind::CodeObserved | EventKind::ConfigObserved | EventKind::AcceptedAdr
            );
            assert_eq!(
                result.historical_maturity.rank() > Maturity::Candidate.rank(),
                admitted,
                "{event:?}"
            );
        }
    }

    #[test]
    fn inference_ceiling_requires_authority_and_lifts_only_to_event_target() {
        let base = EvaluationInputs {
            source_class: SourceClass::ModelInference,
            taint_class: TaintClass::AssistantInference,
            prior: None,
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            supporting_authority: None,
            subject_is_accepted_decision: false,
            event: EventKind::Verify,
            has_evidence: true,
            remaining_support: None,
        };
        assert_eq!(
            evaluate_admission(base).unwrap().historical_maturity,
            Maturity::Candidate
        );
        assert_eq!(
            evaluate_admission(base).unwrap().disposition,
            Disposition::Active
        );
        assert_eq!(
            evaluate_admission(EvaluationInputs {
                approval_valid: true,
                supporting_authority: Some(true),
                subject_is_accepted_decision: false,
                ..base
            })
            .unwrap()
            .historical_maturity,
            Maturity::Verified
        );
    }

    #[test]
    fn support_loss_demotes_effective_maturity_without_rewriting_history() {
        let result = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::ModelInference,
            taint_class: TaintClass::AssistantInference,
            prior: Some(PriorDecision {
                historical_maturity: Maturity::Approved,
                effective_maturity: Maturity::Approved,
                disposition: Disposition::Active,
                outcome: Outcome::Promote,
                source_class: SourceClass::ModelInference,
                taint_class: TaintClass::AssistantInference,
                sensitivity: Sensitivity::Normal,
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            supporting_authority: None,
            subject_is_accepted_decision: false,
            event: EventKind::ApprovalRevoked,
            has_evidence: false,
            remaining_support: Some(Maturity::Candidate),
        })
        .unwrap();
        assert_eq!(result.historical_maturity, Maturity::Approved);
        assert_eq!(result.effective_maturity.get(), Maturity::Candidate);
        assert_eq!(result.outcome, Outcome::DemoteSupport);

        let later = evaluate_admission(EvaluationInputs {
            prior: Some(PriorDecision {
                historical_maturity: result.historical_maturity,
                effective_maturity: result.effective_maturity.get(),
                disposition: result.disposition,
                outcome: result.outcome,
                source_class: SourceClass::ModelInference,
                taint_class: TaintClass::AssistantInference,
                sensitivity: result.sensitivity,
            }),
            event: EventKind::Other,
            ..EvaluationInputs {
                source_class: SourceClass::ModelInference,
                taint_class: TaintClass::AssistantInference,
                prior: None,
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: None,
                approval_valid: false,
                supporting_authority: None,
                subject_is_accepted_decision: false,
                event: EventKind::Other,
                has_evidence: false,
                remaining_support: None,
            }
        })
        .unwrap();
        assert_eq!(later.effective_maturity.get(), Maturity::Candidate);
        assert_eq!(later.visibility, VisibilityRow::ExplicitLabeled);
    }

    #[test]
    fn restrictive_disposition_and_origin_classification_are_sticky() {
        let prior = PriorDecision {
            historical_maturity: Maturity::Candidate,
            effective_maturity: Maturity::Candidate,
            disposition: Disposition::Rejected,
            outcome: Outcome::Reject,
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            sensitivity: Sensitivity::Normal,
        };
        let observed = evaluate_admission(EvaluationInputs {
            source_class: prior.source_class,
            taint_class: prior.taint_class,
            prior: Some(prior),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            supporting_authority: None,
            subject_is_accepted_decision: false,
            event: EventKind::CodeObserved,
            has_evidence: true,
            remaining_support: None,
        })
        .unwrap();
        assert_eq!(observed.disposition, Disposition::Rejected);
        assert_eq!(observed.visibility, VisibilityRow::ReviewOnly);

        assert_eq!(
            evaluate_admission(EvaluationInputs {
                source_class: SourceClass::ModelInference,
                taint_class: TaintClass::AssistantInference,
                prior: Some(prior),
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: None,
                approval_valid: false,
                supporting_authority: None,
                subject_is_accepted_decision: false,
                event: EventKind::Other,
                has_evidence: false,
                remaining_support: None,
            }),
            Err(KernelError::AdmissionPolicy)
        );

        let quarantined = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::ModelInference,
            taint_class: TaintClass::AssistantInference,
            prior: Some(PriorDecision {
                historical_maturity: Maturity::Approved,
                effective_maturity: Maturity::Candidate,
                disposition: Disposition::Active,
                outcome: Outcome::DemoteSupport,
                source_class: SourceClass::ModelInference,
                taint_class: TaintClass::AssistantInference,
                sensitivity: Sensitivity::Normal,
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            supporting_authority: None,
            subject_is_accepted_decision: false,
            event: EventKind::Quarantine,
            has_evidence: false,
            remaining_support: None,
        })
        .unwrap();
        assert_eq!(quarantined.disposition, Disposition::Quarantined);
        assert_eq!(quarantined.effective_maturity.get(), Maturity::Candidate);
    }

    #[test]
    fn visibility_matrix_and_sensitivity_ceiling_are_total() {
        for maturity in Maturity::ALL {
            for disposition in Disposition::ALL {
                let row = visibility_row(*maturity, *disposition);
                for surface in Surface::ALL {
                    assert_eq!(
                        surface_visibility(row, *surface, Sensitivity::Secret),
                        SurfaceVisibility::Hidden
                    );
                }
            }
        }
        assert_eq!(
            surface_visibility(
                VisibilityRow::Automatic,
                Surface::AutoInject,
                Sensitivity::Sensitive
            ),
            SurfaceVisibility::Hidden
        );
        assert_eq!(
            surface_visibility(
                VisibilityRow::Automatic,
                Surface::ExplicitSearch,
                Sensitivity::Sensitive
            ),
            SurfaceVisibility::Visible
        );
        // Literal expected values so a change to `surface_visibility` cannot
        // validate itself.
        let normal_cells = [
            (
                VisibilityRow::Automatic,
                Surface::AutoInject,
                SurfaceVisibility::Visible,
            ),
            (
                VisibilityRow::Automatic,
                Surface::AutoSearch,
                SurfaceVisibility::Visible,
            ),
            (
                VisibilityRow::Automatic,
                Surface::ExplicitSearch,
                SurfaceVisibility::Visible,
            ),
            (
                VisibilityRow::ExplicitLabeled,
                Surface::AutoInject,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::ExplicitLabeled,
                Surface::AutoSearch,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::ExplicitLabeled,
                Surface::ExplicitSearch,
                SurfaceVisibility::Labeled,
            ),
            (
                VisibilityRow::ReviewOnly,
                Surface::AutoInject,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::ReviewOnly,
                Surface::AutoSearch,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::ReviewOnly,
                Surface::ExplicitSearch,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::AuditOnly,
                Surface::AutoInject,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::AuditOnly,
                Surface::AutoSearch,
                SurfaceVisibility::Hidden,
            ),
            (
                VisibilityRow::AuditOnly,
                Surface::ExplicitSearch,
                SurfaceVisibility::Hidden,
            ),
        ];
        assert_eq!(
            normal_cells.len(),
            VisibilityRow::ALL.len() * Surface::ALL.len()
        );
        for (row, surface, expected) in normal_cells {
            assert_eq!(
                surface_visibility(row, surface, Sensitivity::Normal),
                expected,
                "{row:?} x {surface:?}"
            );
        }
    }

    #[test]
    fn personal_and_unclassifiable_never_resolve_to_normal() {
        for taint_class in [TaintClass::Personal, TaintClass::Unclassifiable] {
            let result = evaluate_admission(EvaluationInputs {
                source_class: SourceClass::ModelInference,
                taint_class,
                prior: None,
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: None,
                approval_valid: false,
                supporting_authority: None,
                subject_is_accepted_decision: false,
                event: EventKind::Other,
                has_evidence: false,
                remaining_support: None,
            })
            .unwrap();
            assert!(result.sensitivity >= Sensitivity::Sensitive);
        }
    }

    /// Prior state for a subject that an approval lifted above its automatic ceiling.
    fn approved_prior() -> PriorDecision {
        PriorDecision {
            historical_maturity: Maturity::Approved,
            effective_maturity: Maturity::Approved,
            disposition: Disposition::Active,
            outcome: Outcome::Promote,
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            sensitivity: Sensitivity::Normal,
        }
    }

    fn trusted_code_input(event: EventKind) -> EvaluationInputs {
        EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: None,
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            supporting_authority: None,
            subject_is_accepted_decision: false,
            event,
            has_evidence: false,
            remaining_support: None,
        }
    }

    #[test]
    fn an_accepted_adr_roots_authority_only_from_an_accepted_decision_object() {
        // Both pairs have a `Verified` automatic ceiling, which is what lets an
        // accepted decision reach `Approved` on its own.
        for (source_class, taint_class) in [
            (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            (SourceClass::ExplicitUser, TaintClass::UserExplicit),
        ] {
            let deterministic = EvaluationInputs {
                source_class,
                taint_class,
                ..trusted_code_input(EventKind::AcceptedAdr)
            };
            let rooted = evaluate_admission(EvaluationInputs {
                subject_is_accepted_decision: true,
                ..deterministic
            })
            .unwrap();
            assert_eq!(
                rooted.historical_maturity,
                Maturity::Approved,
                "{source_class:?}"
            );
            assert_eq!(
                rooted.effective_maturity.get(),
                Maturity::Approved,
                "{source_class:?}"
            );
            assert_eq!(rooted.outcome, Outcome::Admit, "{source_class:?}");
            assert_eq!(
                rooted.visibility,
                VisibilityRow::Automatic,
                "{source_class:?}"
            );

            // The exception is confined to accepted-decision objects; any other
            // subject submitted the same way must still buy authority.
            let impostor = evaluate_admission(EvaluationInputs {
                subject_is_accepted_decision: false,
                ..deterministic
            })
            .unwrap();
            assert_eq!(
                impostor.historical_maturity,
                Maturity::Candidate,
                "{source_class:?}"
            );
            assert_eq!(
                impostor.effective_maturity.get(),
                Maturity::Candidate,
                "{source_class:?}"
            );
            assert_eq!(impostor.outcome, Outcome::Deny, "{source_class:?}");
        }

        // A pair whose automatic ceiling stays at `Candidate` still buys an approval,
        // even for an accepted decision object.
        let inferred = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::ModelInference,
            taint_class: TaintClass::AssistantInference,
            subject_is_accepted_decision: true,
            ..trusted_code_input(EventKind::AcceptedAdr)
        })
        .unwrap();
        assert_eq!(inferred.historical_maturity, Maturity::Candidate);
        assert_eq!(inferred.effective_maturity.get(), Maturity::Candidate);
        assert_eq!(inferred.outcome, Outcome::Deny);
    }

    #[test]
    fn leaving_a_restricted_disposition_requires_authority() {
        for restricted in [
            Disposition::Rejected,
            Disposition::Contradicted,
            Disposition::Quarantined,
        ] {
            for event in [EventKind::MarkStale, EventKind::MarkDisputed] {
                let prior = PriorDecision {
                    disposition: restricted,
                    ..approved_prior()
                };
                let input = EvaluationInputs {
                    prior: Some(prior),
                    ..trusted_code_input(event)
                };
                let denied = evaluate_admission(input).unwrap();
                assert_eq!(denied.disposition, restricted, "{restricted:?}/{event:?}");
                assert_eq!(denied.outcome, Outcome::Deny, "{restricted:?}/{event:?}");

                let authorized = evaluate_admission(EvaluationInputs {
                    approval_valid: true,
                    supporting_authority: Some(true),
                    subject_is_accepted_decision: false,
                    ..input
                })
                .unwrap();
                assert_ne!(
                    authorized.disposition, restricted,
                    "{restricted:?}/{event:?}"
                );
            }
        }
    }

    #[test]
    fn an_authority_event_on_a_held_rung_is_denied_not_replayed() {
        for event in [EventKind::Approve, EventKind::Enforce] {
            let unauthorized = evaluate_admission(EvaluationInputs {
                prior: Some(approved_prior()),
                supporting_authority: Some(true),
                subject_is_accepted_decision: false,
                has_evidence: true,
                ..trusted_code_input(event)
            })
            .unwrap();
            assert_eq!(unauthorized.outcome, Outcome::Deny, "{event:?}");
        }
    }

    #[test]
    fn revoked_authority_cannot_carry_support_above_the_automatic_ceiling() {
        let input = EvaluationInputs {
            prior: Some(approved_prior()),
            // The prior decision's own approval no longer validates.
            supporting_authority: Some(false),
            ..trusted_code_input(EventKind::CodeObserved)
        };
        let demoted = evaluate_admission(input).unwrap();
        assert_eq!(demoted.historical_maturity, Maturity::Approved);
        assert_eq!(demoted.effective_maturity.get(), Maturity::Verified);
        // A support-only change is reported as a demotion and leaves the disposition alone.
        assert_eq!(demoted.disposition, Disposition::Active);
        assert_eq!(demoted.outcome, Outcome::DemoteSupport);

        // A still-valid supporting approval keeps the support it granted.
        let retained = evaluate_admission(EvaluationInputs {
            supporting_authority: Some(true),
            ..input
        })
        .unwrap();
        assert_eq!(retained.effective_maturity.get(), Maturity::Approved);

        // A caller citing a bogus approval cannot demote a subject whose own
        // supporting approval is untouched.
        let unforgeable = evaluate_admission(EvaluationInputs {
            approval_valid: false,
            supporting_authority: Some(true),
            ..trusted_code_input(EventKind::Other)
        })
        .unwrap();
        assert_eq!(unforgeable.effective_maturity.get(), Maturity::Candidate);
        let unforgeable = evaluate_admission(EvaluationInputs {
            prior: Some(approved_prior()),
            approval_valid: false,
            supporting_authority: Some(true),
            ..trusted_code_input(EventKind::Other)
        })
        .unwrap();
        assert_eq!(unforgeable.effective_maturity.get(), Maturity::Approved);
        assert_ne!(unforgeable.outcome, Outcome::DemoteSupport);

        // Support never lifted by an approval is not clamped.
        let uncited = evaluate_admission(EvaluationInputs {
            prior: Some(PriorDecision {
                historical_maturity: Maturity::Verified,
                effective_maturity: Maturity::Verified,
                ..approved_prior()
            }),
            ..trusted_code_input(EventKind::CodeObserved)
        })
        .unwrap();
        assert_eq!(uncited.effective_maturity.get(), Maturity::Verified);
    }

    #[test]
    fn an_event_that_names_a_disposition_keeps_its_own_outcome() {
        // A non-active disposition withdraws support, so effective maturity drops.
        // That must not relabel the event as a support demotion.
        for (event, expected, disposition) in [
            (
                EventKind::Quarantine,
                Outcome::Quarantine,
                Disposition::Quarantined,
            ),
            (
                EventKind::ExplicitReject,
                Outcome::Reject,
                Disposition::Rejected,
            ),
            (
                EventKind::Contradict,
                Outcome::Deny,
                Disposition::Contradicted,
            ),
            (EventKind::MarkStale, Outcome::Deny, Disposition::Stale),
            (
                EventKind::MarkDisputed,
                Outcome::Deny,
                Disposition::Disputed,
            ),
        ] {
            let result = evaluate_admission(EvaluationInputs {
                prior: Some(approved_prior()),
                supporting_authority: Some(true),
                approval_valid: true,
                ..trusted_code_input(event)
            })
            .unwrap();
            assert_eq!(result.disposition, disposition, "{event:?}");
            assert_eq!(result.outcome, expected, "{event:?}");
            assert!(
                result.effective_maturity.get().rank() < approved_prior().effective_maturity.rank(),
                "{event:?} should withdraw support"
            );
        }
    }

    #[test]
    fn a_self_approving_record_decays_once_its_accepted_status_is_gone() {
        let self_approved = PriorDecision {
            source_class: SourceClass::ExplicitUser,
            taint_class: TaintClass::UserExplicit,
            ..approved_prior()
        };
        let base = EvaluationInputs {
            source_class: SourceClass::ExplicitUser,
            taint_class: TaintClass::UserExplicit,
            prior: Some(self_approved),
            // A self-approving record cites no approval.
            supporting_authority: None,
            ..trusted_code_input(EventKind::CodeObserved)
        };
        let held = evaluate_admission(EvaluationInputs {
            subject_is_accepted_decision: true,
            ..base
        })
        .unwrap();
        assert_eq!(held.effective_maturity.get(), Maturity::Approved);

        // Once the backing accepted status is gone, the support it granted goes too.
        let decayed = evaluate_admission(EvaluationInputs {
            subject_is_accepted_decision: false,
            ..base
        })
        .unwrap();
        assert_eq!(decayed.effective_maturity.get(), Maturity::Verified);
        assert_eq!(decayed.outcome, Outcome::DemoteSupport);
    }

    #[test]
    fn distinct_denied_events_are_each_recorded() {
        let prior = PriorDecision {
            historical_maturity: Maturity::Candidate,
            effective_maturity: Maturity::Candidate,
            outcome: Outcome::Deny,
            ..approved_prior()
        };
        for event in [EventKind::Corroborate, EventKind::Verify] {
            let denied = evaluate_admission(EvaluationInputs {
                prior: Some(prior),
                ..trusted_code_input(event)
            })
            .unwrap();
            assert_eq!(denied.outcome, Outcome::Deny, "{event:?}");
            assert_eq!(denied.effective_maturity.get(), Maturity::Candidate);
        }
    }

    #[test]
    fn relaxing_a_restrictive_disposition_requires_approval() {
        for prior_disposition in [
            Disposition::Rejected,
            Disposition::Contradicted,
            Disposition::Quarantined,
        ] {
            let prior = PriorDecision {
                historical_maturity: Maturity::Candidate,
                effective_maturity: Maturity::Candidate,
                disposition: prior_disposition,
                outcome: Outcome::Deny,
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                sensitivity: Sensitivity::Normal,
            };
            for event in EventKind::ALL {
                let result = evaluate_admission(EvaluationInputs {
                    source_class: prior.source_class,
                    taint_class: prior.taint_class,
                    prior: Some(prior),
                    candidate_sensitivity: Sensitivity::Normal,
                    predecessor_sensitivity: Some(Sensitivity::Normal),
                    approval_valid: false,
                    event: *event,
                    has_evidence: true,
                    remaining_support: (*event == EventKind::ApprovalRevoked)
                        .then_some(Maturity::Candidate),
                    supporting_authority: None,
                    subject_is_accepted_decision: false,
                })
                .unwrap();
                assert!(
                    disposition_restrictiveness(result.disposition)
                        >= disposition_restrictiveness(prior_disposition),
                    "{prior_disposition:?} relaxed to {:?} by unapproved {event:?}",
                    result.disposition
                );
            }
        }

        let approved = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: Some(PriorDecision {
                historical_maturity: Maturity::Candidate,
                effective_maturity: Maturity::Candidate,
                disposition: Disposition::Quarantined,
                outcome: Outcome::Quarantine,
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                sensitivity: Sensitivity::Normal,
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: true,
            event: EventKind::MarkStale,
            has_evidence: false,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        })
        .unwrap();
        assert_eq!(approved.disposition, Disposition::Stale);
    }

    #[test]
    fn prior_with_effective_above_historical_is_rejected() {
        assert_eq!(
            evaluate_admission(EvaluationInputs {
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                prior: Some(PriorDecision {
                    historical_maturity: Maturity::Candidate,
                    effective_maturity: Maturity::Enforced,
                    disposition: Disposition::Active,
                    outcome: Outcome::Admit,
                    source_class: SourceClass::TrustedLocalCode,
                    taint_class: TaintClass::CurrentCode,
                    sensitivity: Sensitivity::Normal,
                }),
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: None,
                approval_valid: false,
                event: EventKind::Enforce,
                has_evidence: false,
                remaining_support: None,
                supporting_authority: None,
                subject_is_accepted_decision: false,
            }),
            Err(KernelError::AdmissionPolicy)
        );
    }

    #[test]
    fn approval_revocation_requires_and_preserves_remaining_support() {
        let base = EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: Some(PriorDecision {
                historical_maturity: Maturity::Approved,
                effective_maturity: Maturity::Approved,
                disposition: Disposition::Active,
                outcome: Outcome::Promote,
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                sensitivity: Sensitivity::Normal,
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            event: EventKind::ApprovalRevoked,
            has_evidence: false,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        };
        assert_eq!(evaluate_admission(base), Err(KernelError::AdmissionPolicy));

        let unsupported = evaluate_admission(EvaluationInputs {
            remaining_support: Some(Maturity::Enforced),
            supporting_authority: None,
            subject_is_accepted_decision: false,
            ..base
        });
        assert_eq!(unsupported, Err(KernelError::AdmissionPolicy));

        for remaining in [Maturity::Candidate, Maturity::Corroborated] {
            let result = evaluate_admission(EvaluationInputs {
                remaining_support: Some(remaining),
                supporting_authority: None,
                subject_is_accepted_decision: false,
                ..base
            })
            .unwrap();
            assert_eq!(result.effective_maturity.get(), remaining);
            assert_eq!(result.outcome, Outcome::DemoteSupport);
        }

        // Remaining support may equal, but cannot exceed, a withdrawn prior's effective maturity.
        let already_demoted = EvaluationInputs {
            prior: Some(PriorDecision {
                effective_maturity: Maturity::Candidate,
                outcome: Outcome::DemoteSupport,
                ..base.prior.unwrap()
            }),
            ..base
        };
        assert_eq!(
            evaluate_admission(EvaluationInputs {
                remaining_support: Some(Maturity::Candidate),
                ..already_demoted
            })
            .unwrap()
            .effective_maturity
            .get(),
            Maturity::Candidate
        );
        assert_eq!(
            evaluate_admission(EvaluationInputs {
                remaining_support: Some(Maturity::Corroborated),
                ..already_demoted
            }),
            Err(KernelError::AdmissionPolicy)
        );
    }

    #[test]
    fn correction_and_replacement_are_distinct_effects() {
        for (prior_outcome, event, expected) in [
            (Outcome::Correct, EventKind::Replace, Outcome::Replace),
            (Outcome::Replace, EventKind::Correct, Outcome::Correct),
        ] {
            let result = evaluate_admission(EvaluationInputs {
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                prior: Some(PriorDecision {
                    historical_maturity: Maturity::Verified,
                    effective_maturity: Maturity::Candidate,
                    disposition: Disposition::Superseded,
                    outcome: prior_outcome,
                    source_class: SourceClass::TrustedLocalCode,
                    taint_class: TaintClass::CurrentCode,
                    sensitivity: Sensitivity::Normal,
                }),
                candidate_sensitivity: Sensitivity::Normal,
                predecessor_sensitivity: Some(Sensitivity::Normal),
                approval_valid: false,
                event,
                has_evidence: false,
                remaining_support: None,
                supporting_authority: None,
                subject_is_accepted_decision: false,
            })
            .unwrap();
            assert_eq!(result.outcome, expected);
        }
    }

    #[test]
    fn repeated_events_keep_their_requested_outcome() {
        let first = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: None,
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            event: EventKind::CodeObserved,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        })
        .unwrap();
        assert_eq!(first.outcome, Outcome::Admit);

        let replay = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: Some(PriorDecision {
                historical_maturity: first.historical_maturity,
                effective_maturity: first.effective_maturity.get(),
                disposition: first.disposition,
                outcome: first.outcome,
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                sensitivity: first.sensitivity,
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: false,
            event: EventKind::CodeObserved,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        })
        .unwrap();
        assert_eq!(replay.outcome, Outcome::Promote);
    }

    #[test]
    fn enforce_without_evidence_is_invalid_regardless_of_approval() {
        for approval_valid in [false, true] {
            assert_eq!(
                evaluate_admission(EvaluationInputs {
                    source_class: SourceClass::TrustedLocalCode,
                    taint_class: TaintClass::CurrentCode,
                    prior: None,
                    candidate_sensitivity: Sensitivity::Normal,
                    predecessor_sensitivity: None,
                    approval_valid,
                    event: EventKind::Enforce,
                    has_evidence: false,
                    remaining_support: None,
                    supporting_authority: None,
                    subject_is_accepted_decision: false,
                }),
                Err(KernelError::AdmissionPolicy),
                "approval_valid={approval_valid}"
            );
        }

        let enforced = PriorDecision {
            historical_maturity: Maturity::Enforced,
            effective_maturity: Maturity::Enforced,
            disposition: Disposition::Active,
            outcome: Outcome::Promote,
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            sensitivity: Sensitivity::Normal,
        };
        let replay = EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: Some(enforced),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: true,
            event: EventKind::Enforce,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        };
        assert_eq!(
            evaluate_admission(replay).unwrap().outcome,
            Outcome::Promote
        );

        assert_eq!(
            evaluate_admission(EvaluationInputs {
                has_evidence: false,
                remaining_support: None,
                supporting_authority: None,
                subject_is_accepted_decision: false,
                ..replay
            }),
            Err(KernelError::AdmissionPolicy)
        );

        // A denied `Enforce` whose computed state equals its prior must not pass either.
        assert_eq!(
            evaluate_admission(EvaluationInputs {
                prior: Some(PriorDecision {
                    historical_maturity: Maturity::Candidate,
                    effective_maturity: Maturity::Candidate,
                    disposition: Disposition::Active,
                    outcome: Outcome::Deny,
                    source_class: SourceClass::TrustedLocalCode,
                    taint_class: TaintClass::CurrentCode,
                    sensitivity: Sensitivity::Normal,
                }),
                approval_valid: false,
                has_evidence: false,
                remaining_support: None,
                supporting_authority: None,
                subject_is_accepted_decision: false,
                ..replay
            }),
            Err(KernelError::AdmissionPolicy)
        );
    }

    #[test]
    fn non_active_dispositions_withdraw_effective_support() {
        let promoted = evaluate_admission(EvaluationInputs {
            source_class: SourceClass::TrustedLocalCode,
            taint_class: TaintClass::CurrentCode,
            prior: Some(PriorDecision {
                historical_maturity: Maturity::Candidate,
                effective_maturity: Maturity::Candidate,
                disposition: Disposition::Rejected,
                outcome: Outcome::Reject,
                source_class: SourceClass::TrustedLocalCode,
                taint_class: TaintClass::CurrentCode,
                sensitivity: Sensitivity::Normal,
            }),
            candidate_sensitivity: Sensitivity::Normal,
            predecessor_sensitivity: None,
            approval_valid: true,
            event: EventKind::Enforce,
            has_evidence: true,
            remaining_support: None,
            supporting_authority: None,
            subject_is_accepted_decision: false,
        })
        .unwrap();
        assert_eq!(promoted.historical_maturity, Maturity::Enforced);
        assert_eq!(promoted.effective_maturity.get(), Maturity::Candidate);
        assert_eq!(promoted.disposition, Disposition::Rejected);
        assert_eq!(promoted.visibility, VisibilityRow::ReviewOnly);
    }

    fn digest_sections<'a>(source: &'a str, start: &str, end: &str) -> Vec<&'a str> {
        let mut found = Vec::new();
        let mut rest = source;
        while let Some((_, tail)) = rest.split_once(start) {
            let (body, remainder) = tail.split_once(end).expect("unterminated section");
            found.push(body);
            rest = remainder;
        }
        assert!(!found.is_empty(), "no sections found");
        found
    }

    /// The Rust half of the served read decides the latest own row, history consistency, the history class, and
    /// approval support, so its source sits under the serving digest beside the SQL it completes.
    #[test]
    fn the_served_fold_is_under_the_serving_digest() {
        let source = include_str!("admission.rs").replace("\r\n", "\n");
        // Runtime marker construction keeps this test's source text distinct from the markers the policy digest scans.
        let marker = |edge: &str| format!("\n// policy-digest:{}-{edge}\n", "serving");
        let serving = digest_sections(&source, &marker("start"), &marker("end")).concat();
        for item in [
            "fn served_rows(",
            "enum ServedSelection<",
            "fn trigger_sensitivity_sql(",
            "fn trigger_evidence_sensitivity_sql(",
            "fn strictest_support_evidence_sql(",
            "fn served_classes_selected(",
            "fn matching_scopes_sql(",
            "fn matching_scopes(",
            "const MOST_KEPT_SCOPES:",
            "fn kept_scopes(",
            "fn listed_scopes(",
            "fn scoped_domain_commits_sql(",
            "const BOUND_SCOPES_SQL:",
            "fn scope_rows_are_few(",
            "fn scope_rows_sql(",
            "const STORE_ROWS_SQL:",
            "fn domain_scope_rows_are_few(",
            "fn domain_and_scope_rows_sql(",
            "struct MatchingScopes(",
            "enum ChunkScope<",
            "fn served_classes_sql(",
            "fn served_query<",
            "fn fold_history_row(",
            "fn draft_approvals(",
            "fn fold_given(",
            "fn visible_row(",
            "fn served_chunk(",
            "fn chunk_decision(",
            "fn class_differs<",
            "fn stored_class<",
            "struct HistoryRow<",
            "struct LatestRow",
            "impl LatestRow",
            "struct OwnRowKey",
            "impl OwnRowKey",
            "struct Draft",
            "impl Draft",
            "fn approval_validity<",
        ] {
            assert!(
                serving.contains(item),
                "`{item}` is outside every serving digest section"
            );
        }
    }

    #[test]
    fn policy_revision_matches_policy_content() {
        let sections = digest_sections;
        fn section<'a>(source: &'a str, start: &str, end: &str) -> &'a str {
            source
                .split_once(start)
                .and_then(|(_, tail)| tail.split_once(end))
                .map(|(section, _)| section)
                .unwrap()
        }
        let source = include_str!("admission.rs").replace("\r\n", "\n");
        let source = source.as_str();
        let mut policy = [
            Maturity::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            SourceClass::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            TaintClass::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            Disposition::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            EventKind::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            VisibilityRow::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            Surface::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            Sensitivity::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
            Outcome::ALL
                .iter()
                .map(|value| value.as_str())
                .collect::<Vec<_>>(),
        ]
        .into_iter()
        .map(|values| values.join(","))
        .collect::<Vec<_>>()
        .join("\n");
        policy.push_str(section(
            source,
            "// policy-digest:evaluator-start",
            "// policy-digest:evaluator-end",
        ));
        policy.push_str(section(
            source,
            "// policy-digest:tables-start",
            "// policy-digest:tables-end",
        ));
        // Authority validity is policy expressed in SQL, so it belongs under the
        // same tripwire as the evaluator and its tables.
        policy.push_str(section(
            source,
            "// policy-digest:authority-start",
            "// policy-digest:authority-end",
        ));
        policy.push_str(section(
            source,
            "// policy-digest:chain-start",
            "// policy-digest:chain-end",
        ));
        // How persisted rows are interpreted for serving decides what a binary
        // claiming this revision will show for the same ledger.
        // So is which rows of evidence give a served record its project's class.
        let [holders, folds] = [
            include_str!("evidence_holder.rs"),
            include_str!("cas/ingest.rs"),
        ]
        .map(|source| source.replace("\r\n", "\n"));
        for source in [source, &holders, &folds] {
            for serving in sections(
                source,
                "// policy-digest:serving-start",
                "// policy-digest:serving-end",
            ) {
                policy.push_str(serving);
            }
        }
        let digest = format!("{:x}", Sha256::digest(policy));
        assert_eq!(POLICY_REVISION, 1);
        assert_eq!(digest, REVISION_1_SOURCE_DIGEST);
    }

    /// A domain read seeks the registry's domain index, so its cost follows the domain's objects rather than the
    /// store's.
    #[test]
    fn served_classes_for_one_domain_seek_the_domain_index() {
        let directory = tempfile::tempdir().unwrap();
        KernelStore::open(directory.path()).unwrap();
        let connection = rusqlite::Connection::open_with_flags(
            directory.path().join("kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let mut statement = connection
            .prepare(&format!(
                "EXPLAIN QUERY PLAN {}",
                served_classes_sql(ServedSelection::DomainDecisions(""))
            ))
            .unwrap();
        let plan = statement
            .query_map(
                rusqlite::named_params! {
                    ":governing_as_of": 1_i64,
                    ":domain_id": "memory",
                    ":scope_dimension": Option::<&str>::None,
                    ":scope_value": Option::<&str>::None,
                },
                |row| row.get::<_, String>(3),
            )
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        let registry = plan
            .iter()
            .find(|step| step.contains(" o ") || step.ends_with(" o"))
            .unwrap_or_else(|| panic!("no plan step for object_registry o in {plan:?}"));
        assert!(
            registry.starts_with("SEARCH o USING") && registry.contains("idx_objects_domain_fk"),
            "expected a domain seek on object_registry, planner chose: {registry}"
        );
    }

    /// The statement of a walk of one or two scopes' rows merges its two arms, each read through the scope index in
    /// the order of its rowids, and sorts nothing: no step of its plan builds a temporary B-tree or scans the
    /// table, so the statement reads the two scopes' rows alone. The plan holds on a fresh store and on one whose
    /// statistics describe 400,000 decisions in commits of 256 and in 17 scopes.
    #[test]
    fn the_rows_of_two_scopes_merge_by_the_scope_index_with_no_sort() {
        let directory = tempfile::tempdir().unwrap();
        KernelStore::open(directory.path()).unwrap();
        let path = directory.path().join("kernel.sqlite");
        // Each plan is made on a connection of its own, which reads the statistics the store then holds.
        let plan = || -> Vec<String> {
            rusqlite::Connection::open(&path)
                .unwrap()
                .prepare(&format!("EXPLAIN QUERY PLAN {}", *SCOPE_ROWS_SQL))
                .unwrap()
                .query_map(
                    rusqlite::named_params! {
                        ":scope0": "a", ":inline0": -1, ":scope1": "b", ":inline1": -1,
                        ":last_row": 1, ":requested": 1,
                    },
                    |row| row.get(3),
                )
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let arm = "SEARCH decisions USING INDEX idx_decisions_scope_fk (scope_id=? AND rowid<?)";
        let merged = ["MERGE (UNION ALL)", "LEFT", arm, "RIGHT", arm];
        assert_eq!(plan(), merged);
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(
                "ANALYZE;
                 DELETE FROM sqlite_stat1;
                 INSERT INTO sqlite_stat1(tbl,idx,stat) VALUES
                   ('decisions','idx_decisions_scope_fk','400000 23600'),
                   ('decisions','idx_decisions_known_as_of','400000 256 256 1'),
                   ('decisions','sqlite_autoindex_decisions_1','400000 1'),
                   ('decisions','sqlite_autoindex_decisions_2','400000 1');",
            )
            .unwrap();
        assert_eq!(plan(), merged);
    }

    /// The statement gives its first row by the same number of the engine's steps whatever history stands behind
    /// it. One scope holds the store's two newest rows, which stand; the other holds 8 or 800 older rows, each
    /// retired ahead of the snapshot. A statement whose arms leave retired rows out themselves reads that whole
    /// history for the second arm's first row, ahead of the first row of all, so its steps grow with the history.
    #[test]
    fn the_first_row_of_two_scopes_waits_for_no_retired_history_of_the_other() {
        let steps_to_the_first_row = |retired: i64| {
            let directory = tempfile::tempdir().unwrap();
            KernelStore::open(directory.path()).unwrap();
            let rows = format!(
                "WITH RECURSIVE numbered(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM numbered WHERE n<{retired}+2)
                 INSERT INTO decisions(decision_id,object_id,scope_id,decision_kind,decision_payload,
                                       created_commit_seq,invalidated_commit_seq,sensitivity_class)
                 SELECT 'd'||n,'o'||n,iif(n<={retired},'retired','standing'),'memory',x'7b7d',n,
                        iif(n<={retired},{retired}+1,NULL),'normal' FROM numbered"
            );
            let connection = fixture_rows(directory.path(), &rows);
            let steps = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
            let counter = std::sync::Arc::clone(&steps);
            let count = move || {
                counter.fetch_add(1, Ordering::Relaxed);
                false
            };
            connection.progress_handler(1, Some(count)).unwrap();
            let mut statement = connection.prepare(&SCOPE_ROWS_SQL).unwrap();
            let newest = retired + 2;
            let mut rows = statement
                .query(rusqlite::named_params! {
                    ":scope0": "retired", ":inline0": -1, ":scope1": "standing", ":inline1": -1,
                    ":last_row": newest, ":requested": newest,
                })
                .unwrap();
            let first = rows.next().unwrap().unwrap();
            let held: (i64, bool) = (first.get(2).unwrap(), first.get(6).unwrap());
            assert_eq!(held, (newest, false), "the newest row, which stands");
            steps.load(Ordering::Relaxed)
        };
        assert_eq!(steps_to_the_first_row(8), steps_to_the_first_row(800));
    }

    /// A page read by the commits of a scope lists them through the two scope indexes, seeks each in the
    /// registry's commit index and reads them in that index's order with no sort of its own, so it stops once
    /// the page is gathered as the unscoped page statement does. The read of one domain's decisions by a scope's
    /// commits lists them through the decisions' scope index and the evidence rows and seeks the same commit
    /// index; no step of it scans the registry or seeks the domain's index for the rows it serves. Neither
    /// statement names the scope terms, so neither can scan them under any alias: the scopes come from the bound
    /// list. The rules' counts scan no stored table either: they reach the rows through the scope indexes, the
    /// domain's index, the evidence rows' index or the registry's last row.
    /// The statements that list the scopes are the scans of the scope terms and are not checked here.
    /// The plans hold on a fresh store, on one whose statistics describe many rows of few scopes, under which
    /// the planner would otherwise list the commits by a scan of the commit index, and on one whose statistics
    /// describe ten commits of 40,100 objects, under which a statement that left the choice to the planner
    /// would scan the registry.
    #[test]
    fn a_page_by_scope_commits_seeks_the_commit_index_and_keeps_its_order() {
        let directory = tempfile::tempdir().unwrap();
        KernelStore::open(directory.path()).unwrap();
        let path = directory.path().join("kernel.sqlite");
        let plan_of = |sql: &str, params: &[(&str, &dyn rusqlite::ToSql)]| -> Vec<(i64, String)> {
            assert!(!sql.contains("scope_term"), "{sql}");
            rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap()
                .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                .unwrap()
                .query_map(params, |row| {
                    Ok((row.get::<_, i64>(1)?, row.get::<_, String>(3)?))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };
        let plan = || {
            plan_of(
                &served_classes_sql(ServedSelection::ScopedPage(
                    0,
                    Some(&MatchingScopes(Vec::new())),
                )),
                rusqlite::named_params! {
                    ":governing_as_of": 1_i64,
                    ":created_at_or_before": 1_i64,
                    ":matching_scopes": "[]",
                },
            )
        };
        // The rules' statements scan no table: the rows of the store are reached through the scope indexes,
        // the domain's index or the registry's last row, the evidence rows through an index of theirs as far as
        // the count's limit, and the scopes come from the bound list.
        let check_rule = || {
            let rule = [
                plan_of(
                    &format!("SELECT {}", scope_rows_sql("observations", 1)),
                    rusqlite::named_params! { ":matching_scopes": "[]" },
                ),
                plan_of(STORE_ROWS_SQL, &[]),
                plan_of(
                    &domain_and_scope_rows_sql(1),
                    rusqlite::named_params! {
                        ":domain_id": "memory",
                        ":matching_scopes": "[]",
                    },
                ),
            ]
            .concat();
            assert!(
                !rule.iter().any(|(_, step)| {
                    [
                        "SCAN object_registry",
                        "SCAN decisions",
                        "SCAN observations",
                    ]
                    .iter()
                    .any(|scan| step.starts_with(scan))
                }),
                "{rule:?}"
            );
            for step in [
                "SEARCH decisions USING COVERING INDEX idx_decisions_scope_fk (scope_id=?)",
                "SEARCH observations USING COVERING INDEX idx_observations_scope_fk (scope_id=?)",
                "SEARCH object_registry USING COVERING INDEX idx_objects_domain_fk (domain_id=?)",
            ] {
                assert!(rule.iter().any(|(_, found)| found == step), "{rule:?}");
            }
        };
        let check = |plan: Vec<(i64, String)>, commit_lists: &[&str]| {
            let outer: Vec<&str> = plan
                .iter()
                .filter(|(parent, _)| *parent == 0)
                .map(|(_, step)| step.as_str())
                .collect();
            // One step reads the registry for the rows the statement serves, and it seeks the listed commits.
            let registry: Vec<&str> = plan
                .iter()
                .map(|(_, step)| step.as_str())
                .filter(|step| step.split(' ').nth(1) == Some("o"))
                .collect();
            assert_eq!(
                registry,
                ["SEARCH o USING INDEX idx_objects_known_as_of (created_commit_seq=?)"],
                "{plan:?}"
            );
            assert!(
                !outer.iter().any(|step| step.contains("ORDER BY")),
                "the statement's order must come from the index: {plan:?}"
            );
            for step in commit_lists {
                assert!(plan.iter().any(|(_, found)| found == step), "{plan:?}");
            }
            outer
                .iter()
                .position(|step| step.starts_with("SEARCH o "))
                .unwrap()
        };
        // The read of one domain's decisions by a scope's commits seeks the same index by the commits of the
        // scope's decisions, where the read of the domain seeks the domain's index.
        let domain_plan = || {
            plan_of(
                &served_classes_sql(ServedSelection::ScopedDomainDecisions(
                    "",
                    &MatchingScopes(Vec::new()),
                )),
                rusqlite::named_params! {
                    ":governing_as_of": 1_i64,
                    ":domain_id": "memory",
                    ":matching_scopes": "[]",
                },
            )
        };
        let decisions = "SEARCH nd USING INDEX idx_decisions_scope_fk (scope_id=?)";
        let observations = "SEARCH nb USING INDEX idx_observations_scope_fk (scope_id=?)";
        let check_all = || {
            // The page statement reads the registry first, so its rows come in the commit index's order.
            assert_eq!(check(plan(), &[decisions, observations]), 0);
            check(
                domain_plan(),
                &[
                    decisions,
                    "SEARCH nu USING INDEX idx_decisions_scope_fk (scope_id=?)",
                    "SEARCH n USING INDEX idx_objects_domain_fk (domain_id=? AND object_id=?)",
                ],
            );
            check_rule();
        };
        check_all();
        // Statistics of 401,000 objects in commits of 256, 400,000 decisions in 17 scopes.
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "ANALYZE;
                 DELETE FROM sqlite_stat1;
                 INSERT INTO sqlite_stat1(tbl,idx,stat) VALUES
                   ('object_registry','idx_objects_known_as_of','401000 256 256 1'),
                   ('object_registry','sqlite_autoindex_object_registry_1','401000 1'),
                   ('decisions','idx_decisions_scope_fk','400000 23600'),
                   ('decisions','idx_decisions_known_as_of','400000 256 256 1'),
                   ('decisions','sqlite_autoindex_decisions_1','400000 1'),
                   ('decisions','sqlite_autoindex_decisions_2','400000 1'),
                   ('observations','idx_observations_scope_fk','1000 60'),
                   ('observations','sqlite_autoindex_observations_1','1000 1'),
                   ('observations','sqlite_autoindex_observations_2','1000 1'),
                   ('scope_term','sqlite_autoindex_scope_term_1','17 1 1');",
            )
            .unwrap();
        check_all();
        // The same objects in ten commits.
        connection
            .execute_batch(
                "UPDATE sqlite_stat1 SET stat='401000 40100 40100 1'
                 WHERE idx='idx_objects_known_as_of'",
            )
            .unwrap();
        drop(connection);
        check_all();
    }

    /// Runs `sql` on a connection of the test's own to the store under `directory`, with foreign keys off, so a
    /// fixture row needs none of the rows it names.
    fn fixture_rows(directory: &std::path::Path, sql: &str) -> rusqlite::Connection {
        let connection = rusqlite::Connection::open(directory.join("kernel.sqlite")).unwrap();
        connection
            .pragma_update(None, "foreign_keys", "OFF")
            .unwrap();
        connection.execute_batch(sql).unwrap();
        connection
    }

    /// A registry object `o<commit>` of `kind` in `domain`, created at `commit`.
    fn object_sql(commit: i64, domain: &str, kind: &str) -> String {
        format!(
            "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                 source_revision,created_commit_seq,sensitivity_class)
             VALUES('o{commit}','{kind}','{domain}','fixture','o{commit}',1,{commit},'normal');"
        )
    }

    /// The evidence row of the object `o<commit>`, as an ingested artifact has one.
    fn evidence_sql(commit: i64) -> String {
        format!(
            "INSERT INTO evidence_meta(evidence_id,object_id,artifact_reference,artifact_digest,
                 byte_length,media_type,retention_class,provider_egress_class,redaction_metadata,
                 created_commit_seq,sensitivity_class)
             VALUES('e{commit}','o{commit}','r','d',1,'text/plain','canonical','local_only',x'7b7d',
                    {commit},'normal');"
        )
    }

    /// The commit list of a domain read by a scope's commits holds the commits of the bound domain that created
    /// a decision of a bound scope (11), a decision of no scope (12) or an artifact registered as a decision
    /// (13), and no other: not the same three kinds of row of another domain (14 to 16), which an arm without
    /// its domain test would list, nor a decision of an unlisted scope (17), an artifact of another kind (18)
    /// or a row newer than the snapshot (19).
    #[test]
    fn the_domain_commit_list_holds_the_commits_of_the_rows_the_domain_read_keeps() {
        let directory = tempfile::tempdir().unwrap();
        KernelStore::open(directory.path()).unwrap();
        let decision = |commit: i64, domain: &str, scope: &str| {
            format!(
                "{} INSERT INTO decisions(decision_id,object_id,scope_id,decision_kind,
                        decision_payload,created_commit_seq,sensitivity_class)
                    VALUES('d{commit}','o{commit}',{scope},'memory',x'7b7d',{commit},'normal');",
                object_sql(commit, domain, "decision")
            )
        };
        let artifact = |commit: i64, domain: &str, kind: &str| {
            object_sql(commit, domain, kind) + &evidence_sql(commit)
        };
        let rows = [
            decision(11, "memory", "'scope-one'"),
            decision(12, "memory", "NULL"),
            artifact(13, "memory", "decision"),
            decision(14, "other", "'scope-one'"),
            decision(15, "other", "NULL"),
            artifact(16, "other", "decision"),
            decision(17, "memory", "'scope-two'"),
            artifact(18, "memory", "evidence"),
            decision(19, "memory", "NULL"),
        ];
        let listed: Vec<i64> = fixture_rows(directory.path(), &rows.concat())
            .prepare(&format!(
                "SELECT created_commit_seq FROM ({}) ORDER BY 1",
                scoped_domain_commits_sql()
            ))
            .unwrap()
            .query_map(
                rusqlite::named_params! {
                    ":matching_scopes": r#"["scope-one"]"#,
                    ":domain_id": "memory",
                    ":governing_as_of": 18_i64,
                },
                |row| row.get(0),
            )
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(listed, [11, 12, 13]);
    }

    /// Lays the scopes `from` to `to` in the store under `directory`, each id the SQL `printf` of `form` over the
    /// scope's number `n`, beside the ones laid before; answers whether a new slot keeps the store's list.
    fn slot_keeps(directory: &std::path::Path, form: &str, from: u32, to: u32) -> bool {
        let store = KernelStore::open(directory).unwrap();
        let scopes = format!(
            "WITH RECURSIVE numbered(n) AS (SELECT {from} UNION ALL SELECT n+1 FROM numbered WHERE n<{to})
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             SELECT printf({form}),0,'project','exact','one' FROM numbered"
        );
        fixture_rows(directory, &scopes);
        let kept = store.read_snapshot(0, |tx, _| {
            ScopeListSlot::default().at(tx, store.incarnation(), PROJECT_ONE)
        });
        kept.unwrap().1.is_some()
    }

    /// A slot keeps the lists of as many scopes as its bytes hold where each id is a principal's, the longest a
    /// kernel route writes: 436 of them, whose list is of 65,401 bytes. One more brings it to 65,551, past the
    /// 65,536 that the wire document states, and the slot keeps none.
    #[test]
    fn a_slot_keeps_the_most_scopes_it_may_of_principals_ids() {
        let directory = tempfile::tempdir().unwrap();
        let principals = "'project:%064d:principal:%064d',0,n";
        assert!(slot_keeps(directory.path(), principals, 1, 436));
        assert!(!slot_keeps(directory.path(), principals, 437, 437));
    }

    /// Where the ids are shorter, the count of scopes bounds the list and its bytes do not: a slot keeps the list
    /// of 512 scopes whose ids are projects', 38,401 bytes, and none of 513. Rejects a slot that keeps no list of
    /// more scopes than 436, the most of principals' ids.
    #[test]
    fn a_slot_keeps_the_most_scopes_it_may_where_their_list_fits() {
        let directory = tempfile::tempdir().unwrap();
        let projects = "'project:%064d',n";
        assert!(slot_keeps(directory.path(), projects, 1, 512));
        assert!(!slot_keeps(directory.path(), projects, 513, 513));
    }

    /// The scopes a read lists are bounded and a listing's failures are told apart. A domain read lists 512
    /// scopes the prefilter can keep, and one more sends it through the domain's index; an interrupted listing fails
    /// the read, where a listing that fell back on
    /// every failure would answer it through the index. A page read lists 512 scopes that can match and none
    /// past them. Both list a scope whose stored set is no JSON or is missing, as one that can match, where a statement
    /// that hands the set to the engine as it is fails both for every project. Where the list passes SQLite's length limit
    /// for a value, lowered here on the store's readers, the listing answers none as well and the page's chunk
    /// is read, by the commits, where a read with the list alone failed. Each listing stops at the scope past
    /// the bound: with 4,096 scopes it takes the VM steps it takes with 513, where one with no limit lists all.
    #[test]
    fn a_read_lists_a_bounded_number_of_scopes_and_fails_on_a_listing_it_cannot_recover() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let connection = fixture_rows(
            directory.path(),
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             VALUES('match',0,'project','exact','one'),('set',0,'project','exact','two')",
        );
        let term = ScopeTermFilter {
            dimension: Dimension::Project,
            value: "one",
        };
        let steps = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        // The number of scopes the page's listing lists, or the domain's, and the listing's steps in `steps`.
        let listed = |page: bool, interrupted: bool| {
            let counter = std::sync::Arc::clone(&steps);
            steps.store(0, Ordering::Relaxed);
            let step = move || {
                counter.fetch_add(1, Ordering::Relaxed);
                interrupted
            };
            store
                .read_snapshot(store.tip().unwrap(), |tx, _| {
                    tx.progress_handler(1, Some(step)).map_err(map_sqlite)?;
                    let listed = match page {
                        true => matching_scopes(tx, term).map_err(map_sqlite),
                        false => kept_scopes(tx, term),
                    };
                    tx.progress_handler(0, None::<fn() -> bool>)
                        .map_err(map_sqlite)?;
                    let ids = |scopes: MatchingScopes| {
                        serde_json::from_slice::<Vec<String>>(&scopes.0).map(|ids| ids.len())
                    };
                    Ok(listed?.map(ids).transpose().unwrap())
                })
                .map(|(_, listed)| listed)
        };
        assert_eq!(listed(false, false), Ok(Some(1)));
        assert!(listed(false, true).is_err());
        let run = |sql: &str| connection.execute_batch(sql).unwrap();
        for stored in ["CAST('not json' AS BLOB)", "NULL"] {
            run(&format!(
                "UPDATE scope_term SET operator='set',set_values={stored} WHERE scope_id='set'"
            ));
            assert_eq!(
                [listed(false, false), listed(true, false)],
                [Ok(Some(2)); 2]
            );
        }
        // An `exact` term does not use its set, so what stands there is not read.
        run("UPDATE scope_term SET operator='exact',set_values=x'5b' WHERE scope_id='set'");
        assert_eq!(
            [listed(false, false), listed(true, false)],
            [Ok(Some(1)); 2]
        );
        let bare =
            "INSERT INTO scopes(scope_id,object_id,domain_id,created_commit_seq,sensitivity_class)
                    SELECT 'bare-'||n,'bare-object-'||n,'memory',1,'normal'";
        let matching = "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
                        SELECT 'match-'||n,0,'project','exact','one'";
        for (page, insert) in [(false, bare), (true, matching)] {
            let rows = |first: i64, last: i64| {
                run(&format!(
                    "WITH RECURSIVE numbered(n) AS (SELECT {first} UNION ALL
                                                   SELECT n+1 FROM numbered WHERE n<{last})
                     {insert} FROM numbered"
                ));
            };
            rows(2, MOST_KEPT_SCOPES);
            assert_eq!(listed(page, false), Ok(Some(512)));
            rows(MOST_KEPT_SCOPES + 1, MOST_KEPT_SCOPES + 1);
            assert_eq!(listed(page, false), Ok(None));
            let past_the_bound = steps.load(Ordering::Relaxed);
            rows(MOST_KEPT_SCOPES + 2, 8 * MOST_KEPT_SCOPES);
            assert_eq!(listed(page, false), Ok(None));
            assert!(steps.load(Ordering::Relaxed) <= past_the_bound + 8);
        }
        for reader in &store.readers {
            let reader = reader.lock().unwrap();
            let limit = rusqlite::limits::Limit::SQLITE_LIMIT_LENGTH;
            reader.set_limit(limit, 4096).unwrap();
        }
        assert_eq!(listed(true, false), Ok(None));
        let chunk = store.visible_chunk_as_of_in_scope(
            Surface::ExplicitSearch,
            0,
            None,
            1,
            0,
            Some(term),
            None,
            None,
        );
        assert_eq!(chunk.map(|chunk| chunk.scope_commits), Ok(true));
    }

    /// A walk with no list of the scopes that can match judges them one by one and reads by those that name the project
    /// for its reader, at most three. Beside the scopes of 513 principals, whose exact `entity` terms settle them for
    /// each other reader, and of 600 whose terms settle nothing, of text beyond ASCII, a reader with no principal is
    /// given the shared scope alone, and a principal both scopes of her own with it. A scope whose `entity` term is a
    /// set is judged by the set. One whose terms do not load, of an id that tells nobody's, can be anyone's, and is given
    /// to every reader, once: one
    /// whose `entity` value is no UTF-8, from its first byte on or behind a NUL; one whose two project terms are sets
    /// that do not parse, which stops no other scope's judging;
    /// and, where a third term does not load, one whose exact `entity` value is empty and one whose `entity`
    /// term is a set beside an exact value of another principal. One with such a set beside the exact value of another
    /// project is that project's, and is given to none. Nor is a scope whose id is no UTF-8. The
    /// judge keeps none of the scopes that it refuses on the way.
    #[test]
    fn a_walk_with_no_list_reads_by_the_scopes_that_name_the_project_for_its_reader() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let digest = "1".repeat(64);
        let columns =
            "scope_term(scope_id,ordinal,dimension,operator,exact_value,set_values)".to_string();
        let numbered = |prefix: &str, last: i64, entity: &str| {
            format!(
                "WITH RECURSIVE numbered(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM numbered WHERE n<{last})
                 INSERT INTO {columns}
                 SELECT '{prefix}-'||n,0,'project','exact','{digest}',NULL FROM numbered
                 UNION ALL SELECT '{prefix}-'||n,1,'entity','exact','{entity}'||n,NULL FROM numbered;"
            )
        };
        let named =
            "INSERT INTO scopes(scope_id,object_id,domain_id,created_commit_seq,sensitivity_class)
             SELECT DISTINCT scope_id,hex(scope_id),'memory',1,'normal' FROM scope_term
             WHERE scope_id NOT IN (SELECT scope_id FROM scopes);";
        let rows = format!(
            "{}{}
             INSERT INTO {columns}
             VALUES('shared',0,'project','exact','{digest}',NULL),
                   ('set',0,'project','exact','{digest}',NULL),
                   ('set',1,'entity','set',NULL,CAST('[\"principal:1\"]' AS BLOB)),
                   ('of-7-too',0,'project','exact','{digest}',NULL),
                   ('of-7-too',1,'entity','exact','principal:7',NULL);{named}",
            numbered("of", 513, "principal:"),
            numbered("wide", 600, "principal:é"),
        );
        let connection = fixture_rows(directory.path(), &rows);
        let given = |entity: Option<&str>| {
            let everyone = crate::ProjectScope::new(&digest).unwrap();
            let project = match entity {
                Some(entity) => everyone.with_entity(entity),
                None => everyone,
            };
            let scopes = |tx: &Transaction<'_>, _| {
                let mut judge = judge(tx, &project);
                let read = reader_scopes(&mut judge)?;
                assert!(judge.verdicts.values().all(|admitted| *admitted));
                Ok(read)
            };
            let mut ids = store.read_snapshot(0, scopes).unwrap().1;
            ids.sort();
            ids
        };
        assert_eq!(given(None), ["shared"]);
        assert_eq!(given(Some("principal:nobody")), ["shared"]);
        assert_eq!(given(Some("principal:7")), ["of-7", "of-7-too", "shared"]);
        assert_eq!(given(Some("principal:1")), ["of-1", "set", "shared"]);
        let of_entity = |value: &str| {
            format!(
                "('odd',0,'project','exact','{digest}',NULL),('odd',1,'entity','exact',{value},NULL)"
            )
        };
        let unloaded = "('odd',2,'branch','set',NULL,CAST('not json' AS BLOB))";
        for (odd, unread) in [
            (of_entity("CAST(x'ff' AS TEXT)||'principal:9'"), true),
            (
                of_entity("'principal:9'||char(0)||CAST(x'ff' AS TEXT)"),
                true,
            ),
            (
                "('odd',0,'project','set',NULL,CAST('not json' AS BLOB)),
                 ('odd',1,'project','set',NULL,CAST('not json' AS BLOB))"
                    .to_string(),
                true,
            ),
            (
                "('odd',0,'project','exact','another',CAST('not json' AS BLOB))".to_string(),
                false,
            ),
            (format!("{},{unloaded}", of_entity("''")), true),
            (
                format!(
                    "('odd',0,'project','exact','{digest}',NULL),{unloaded},
                     ('odd',1,'entity','set','principal:9',CAST('[\"principal:1\"]' AS BLOB))"
                ),
                true,
            ),
            (
                format!("(CAST(x'ff' AS TEXT)||'odd',0,'project','exact','{digest}',NULL)"),
                false,
            ),
        ] {
            let insert = format!("INSERT INTO {columns} VALUES{odd};{named}");
            connection.execute_batch(&insert).unwrap();
            let by_the_rule: &[&str] = if unread {
                &["odd", "shared"]
            } else {
                &["shared"]
            };
            assert_eq!(given(None), by_the_rule, "{odd}");
            let clear = "DELETE FROM scope_term WHERE scope_id LIKE '%odd'";
            connection.execute_batch(clear).unwrap();
        }
    }

    /// The judge of a walk of `project`'s reader that has no list of the scopes that can match.
    fn judge<'a, 't>(
        tx: &'a Transaction<'t>,
        project: &'a crate::ProjectScope,
    ) -> ScopeJudge<'a, 't> {
        ScopeJudge {
            tx,
            project,
            term: ScopeTermFilter {
                dimension: Dimension::Project,
                value: project.digest(),
            },
            matching: None,
            verdicts: HashMap::new(),
        }
    }

    /// An `entity` value stored as a blob settles nothing, also where its bytes read as another principal's: its
    /// scope is left to the judge, who cannot load it, and is given to the walk beside the shared scope; the scope of
    /// another principal's text is left out. The kernel's tables are `STRICT` and refuse a blob where text belongs,
    /// which one changed bit of a stored row leaves all the same, so the two tables here are plain ones of the
    /// columns that the walk reads.
    #[test]
    fn a_walk_with_no_list_is_given_a_scope_whose_entity_value_is_stored_as_a_blob() {
        let mut db = rusqlite::Connection::open_in_memory().unwrap();
        let digest = "1".repeat(64);
        db.execute_batch(&format!(
            "CREATE TABLE scopes(scope_id);
             INSERT INTO scopes VALUES('shared'),('text'),('blob');
             CREATE TABLE scope_term(scope_id,ordinal,dimension,operator,exact_value,set_values,range_start,
                                     range_end,version_range,git_oid,git_start_oid,git_end_oid,payload);
             INSERT INTO scope_term(scope_id,ordinal,dimension,operator,exact_value)
             VALUES('shared',0,'project','exact','{digest}'),
                   ('text',0,'project','exact','{digest}'),('text',1,'entity','exact','principal:9'),
                   ('blob',0,'project','exact','{digest}'),
                   ('blob',1,'entity','exact',CAST('principal:9' AS BLOB));"
        ))
        .unwrap();
        let tx = db.transaction().unwrap();
        let project = crate::ProjectScope::new(&digest).unwrap();
        let project = project.with_entity("principal:7");
        let mut ids = reader_scopes(&mut judge(&tx, &project)).unwrap();
        ids.sort();
        assert_eq!(ids, ["blob", "shared"]);
    }

    /// Opens a store of `scopes` of the project of `digest`, one of them for `principal:7` alone (`own`), and of
    /// another project's (`other`), behind what `write` commits under them.
    fn reopened_store(
        directory: &std::path::Path,
        digest: &str,
        write: impl FnOnce(&dyn Fn(&str, &[&str])),
    ) -> KernelStore {
        let store = KernelStore::open(directory).unwrap();
        let laid = store.commit(scoped_chunk_intent("scopes"), |envelope| {
            insert_memory_domain(envelope)?;
            let other = "2".repeat(64);
            for (id, project, entity) in [
                ("shared", digest, None),
                ("own", digest, Some("principal:7")),
                ("other", &other, None),
            ] {
                let mut scope = project_scope(project);
                scope.scope_id = id.to_string();
                scope.object_id = format!("scope-object-{id}");
                scope
                    .terms
                    .extend(entity.map(|entity| crate::ScopeTermSpec {
                        dimension: "entity".to_string(),
                        operator: "exact".to_string(),
                        exact_value: Some(entity.to_string()),
                        ..crate::ScopeTermSpec::default()
                    }));
                envelope.insert_scope(scope)?;
            }
            Ok(String::new())
        });
        laid.unwrap();
        write(&|key, scopes| commit_under(&store, key, scopes));
        drop(store);
        KernelStore::open(directory).unwrap()
    }

    /// Commits a decision `{key}-{scope}` under each of `scopes`.
    fn commit_under(store: &KernelStore, key: &str, scopes: &[&str]) {
        let written = store.commit(scoped_chunk_intent(key), |envelope| {
            for scope in scopes {
                insert_decision_under(envelope, &format!("{key}-{scope}"), Some(scope))?;
            }
            Ok(String::new())
        });
        written.unwrap();
    }

    /// The candidates of `principal:7`'s walks of the project of `digest` that go on behind each cut, each of at most
    /// `most` decisions, and whether each went by the scopes' rows.
    fn pages_of(store: &KernelStore, digest: &str, most: usize) -> (Vec<String>, bool) {
        let project = crate::ProjectScope::new(digest).unwrap();
        let project = project.with_entity("principal:7");
        let term = ScopeTermFilter {
            dimension: Dimension::Project,
            value: digest,
        };
        let budget = crate::applicability::EvalBudget::unbounded();
        let bounds = WalkBounds {
            decisions: most,
            payload_bytes: u64::MAX,
            largest_payload: u64::MAX,
        };
        let (lists, tip) = (ScopeListSlot::default(), store.tip().unwrap());
        let (mut after, mut listed, mut by_scope) = (None, Vec::new(), true);
        loop {
            let position = after.map(|created_commit_seq| ServingPosition {
                created_commit_seq,
                object_id: "",
            });
            let keeps = &mut |_: &str, _: &[u8]| true;
            let found = store
                .matching_decisions_within_budget(
                    tip, position, term, &project, None, &lists, bounds, keeps, &budget,
                )
                .unwrap();
            by_scope &= found.by_scope;
            listed.extend(found.candidates.into_iter().map(|row| row.object_id));
            after = found.cut;
            if after.is_none() {
                return (listed, by_scope);
            }
        }
    }

    thread_local! {
        /// Each statement that a traced connection of this thread ran to its end, and the engine's steps it has
        /// taken on that connection, this run's among them.
        static STATEMENTS: std::cell::RefCell<Vec<(String, i32)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    /// Notes each statement of `connection` in [`STATEMENTS`].
    fn trace(connection: &rusqlite::Connection) {
        use rusqlite::trace::{TraceEvent, TraceEventCodes};
        let note = |event: TraceEvent<'_>| {
            if let TraceEvent::Profile(statement, _) = event {
                let steps = statement.get_status(rusqlite::StatementStatus::VmStep);
                STATEMENTS.with_borrow_mut(|ran| ran.push((statement.sql().into(), steps)));
            }
        };
        connection.trace_v2(TraceEventCodes::SQLITE_TRACE_PROFILE, Some(note));
    }

    /// A page of a store that the kernel alone wrote reads nothing for the order of its rows: behind an open and a
    /// commit, the pages of a reader of two scopes run the same statements, each with the same steps of the engine,
    /// beside one commit of another project as beside forty, which stand between her older rows and her newest, and
    /// each page runs one statement on the writer's connection, which asks whether another one wrote. A page that
    /// looks the order up again runs a statement whose steps grow with the commits, one that passes over her rows
    /// first runs the statement of her rows once more, and one that goes by the commits steps to each of them.
    #[test]
    fn the_pages_of_a_store_the_kernel_wrote_take_the_same_steps_beside_any_number_of_commits() {
        let digest = "1".repeat(64);
        let statements = |others: usize| {
            let directory = tempfile::tempdir().unwrap();
            let store = reopened_store(directory.path(), &digest, |commit| {
                for older in 0..3 {
                    commit(&format!("older-{older}"), &["shared", "own"]);
                }
                for index in 0..others {
                    commit(&format!("other-{index}"), &["other"]);
                }
            });
            commit_under(&store, "newest", &["shared", "own"]);
            trace(&store.lock_writer().unwrap());
            for reader in &store.readers {
                trace(&reader.lock().unwrap());
            }
            let (listed, by_scope) = pages_of(&store, &digest, 4);
            assert_eq!((listed.len(), by_scope), (8, true));
            STATEMENTS.take()
        };
        let beside_one = statements(1);
        let runs = |sql: &str| beside_one.iter().filter(|(ran, _)| ran == sql).count();
        // Two pages, each of which runs the statement of her rows again where it judges each of her two scopes.
        assert_eq!((runs(&SCOPE_ROWS_SQL), runs("PRAGMA data_version")), (6, 2));
        assert_eq!(beside_one, statements(40));
    }

    /// What the look at the order of the rows found stands through each write of the store's own, a refused one and a
    /// truncation of its log among them, and through the reads of its pool. It falls with the first write of another
    /// connection, whatever that writes, and with the writer's own connection, where another takes its place: what was
    /// written ahead of that one's open it does not tell. A later open looks anew.
    #[test]
    fn the_look_at_the_order_of_the_rows_stands_until_another_connection_writes() {
        let (directory, digest) = (tempfile::tempdir().unwrap(), "1".repeat(64));
        let store = reopened_store(directory.path(), &digest, |_| {});
        assert!(store.rows_known_in_order());
        commit_under(&store, "first", &["shared", "own"]);
        commit_under(&store, "first", &["shared", "own"]);
        let refused = store.commit(scoped_chunk_intent("refused"), |envelope| {
            insert_decision_under(envelope, "lost", Some("own"))?;
            Err(KernelError::InvalidInput)
        });
        assert_eq!(refused.err(), Some(KernelError::InvalidInput));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        assert!(store.checkpoint_truncate(deadline).unwrap());
        commit_under(&store, "second", &["shared"]);
        pages_of(&store, &digest, 1);
        let plain = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let count = "SELECT COUNT(*) FROM decisions";
        assert_eq!(plain.query_row(count, [], |row| row.get(0)), Ok(3));
        assert!(store.rows_known_in_order());
        let writer = store.lock_writer().unwrap();
        assert!(!store.rows_known_in_order(), "the writer is out");
        drop(writer);
        assert!(store.rows_known_in_order());
        plain
            .execute_batch("UPDATE decisions SET rowid=rowid+1 WHERE rowid=3")
            .unwrap();
        assert!(!store.rows_known_in_order());
        commit_under(&store, "third", &["shared"]);
        assert!(!store.rows_known_in_order());
        drop(store);
        let store = KernelStore::open(directory.path()).unwrap();
        assert!(store.rows_known_in_order());
        let used = store.lock_writer().unwrap();
        crate::pooled::note_corrupt_class();
        drop(used);
        drop(store.lock_writer().unwrap());
        assert_eq!(store.writer_replacements_for_test(), (1, 1));
        assert!(!store.rows_known_in_order(), "another connection writes");
    }

    /// A page that the writer fails to tell whether another connection wrote is answered by the rows of her scopes,
    /// whose order it sees for itself, and the failure marks the writer as one of any other use does: the next commit
    /// has a new one. The writer's connection here stands on a file that is no database. A page that drops the error
    /// leaves that connection in service, and the commit fails on it.
    #[test]
    fn a_writer_that_fails_a_page_is_replaced_ahead_of_its_next_use() {
        let (directory, digest) = (tempfile::tempdir().unwrap(), "1".repeat(64));
        let store = reopened_store(directory.path(), &digest, |commit| commit("row", &["own"]));
        let no_database = directory.path().join("no-database");
        std::fs::write(&no_database, [b'x'; 4096]).unwrap();
        *store.lock_writer().unwrap() = rusqlite::Connection::open(no_database).unwrap();
        let listed = vec!["row-own".to_string()];
        assert_eq!(pages_of(&store, &digest, 1), (listed, true));
        commit_under(&store, "later", &["own"]);
        assert_eq!(store.writer_replacements_for_test(), (1, 1));
    }

    /// A page is answered while the store's writer is out, and lists a row that another connection puts out of order
    /// behind the writer's commit and ahead of its return, where no look that the writer made at the begin of its
    /// commit answers for it: her oldest row is put over every row but her newest, and stands behind the bound of the
    /// first page. Ahead of that write the page goes by the rows of her scopes, whose order it has seen for itself.
    #[test]
    fn a_page_sees_a_row_put_out_of_order_between_the_writers_commit_and_its_return() {
        let (directory, digest) = (tempfile::tempdir().unwrap(), "1".repeat(64));
        let store = reopened_store(directory.path(), &digest, |commit| {
            for index in 0..4 {
                commit(&format!("row-{index}"), &["own"]);
            }
        });
        let listed = ["row-3-own", "row-2-own", "row-1-own", "row-0-own"].map(str::to_string);
        let mut writer = store.lock_writer().unwrap();
        let tx = crate::retention::begin_fenced_write(&mut writer, store.lease_epoch()).unwrap();
        assert!(!store.rows_known_in_order());
        tx.commit().unwrap();
        assert_eq!(pages_of(&store, &digest, 1), (listed.to_vec(), true));
        let other = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let put = "UPDATE decisions SET rowid=100 WHERE object_id='row-3-own';
                   UPDATE decisions SET rowid=99 WHERE object_id='row-0-own';";
        other.execute_batch(put).unwrap();
        assert_eq!(pages_of(&store, &digest, 1), (listed.to_vec(), false));
        drop(writer);
        assert_eq!(pages_of(&store, &digest, 1), (listed.to_vec(), false));
    }

    /// The domain rule reads by commits where the stored decisions the scope prefilter can keep are at most half
    /// the domain's objects, with both bounds inclusive and no other bound: a project of 8,193 decisions, one more
    /// than a page holds, is read by its commits in a domain of exactly twice as many objects, and through the
    /// index once a decision with no scope, or one more of the project, passes half. The rule counts stored
    /// decisions, so a retirement moves nothing, and every evidence row of the store beside them. The domain's objects are counted here by a statement of the test's.
    #[test]
    fn the_domain_rule_compares_the_stored_decisions_the_prefilter_keeps_with_half_the_domain() {
        const OWN: usize = 8193;
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let intent = |key: &str| crate::CommitIntent {
            producer: "domain-rule-test".to_string(),
            operation_key: key.to_string(),
            request_digest: "b".repeat(64),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        };
        let insert = |envelope: &mut crate::Envelope<'_>, object: String, project: Option<&str>| {
            envelope.insert_decision(crate::DecisionSpec {
                decision_id: format!("decision-{object}"),
                object_id: object.clone(),
                domain_id: "memory".to_string(),
                proposition_id: None,
                scope_id: project.map(|project| format!("scope-{project}")),
                anchor_id: None,
                evidence_id: None,
                decision_kind: "memory".to_string(),
                payload: crate::DecisionPayload {
                    summary: object.clone(),
                    rationale: object.clone(),
                },
                source_kind: "fixture".to_string(),
                source_id: format!("src/{object}"),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok::<(), KernelError>(())
        };
        store
            .commit(intent("scopes"), |envelope| {
                envelope.insert_domain(crate::DomainSpec {
                    domain_id: "memory".to_string(),
                    object_id: "memory-object".to_string(),
                    name: "memory".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "memory".to_string(),
                    source_revision: 1,
                    sensitivity: Sensitivity::Normal,
                })?;
                for project in ["one", "two"] {
                    envelope.insert_scope(crate::ScopeSpec {
                        scope_id: format!("scope-{project}"),
                        object_id: format!("scope-object-{project}"),
                        domain_id: "memory".to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: format!("scope-{project}"),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                        terms: vec![crate::ScopeTermSpec {
                            dimension: "project".to_string(),
                            operator: "exact".to_string(),
                            exact_value: Some(project.to_string()),
                            ..crate::ScopeTermSpec::default()
                        }],
                    })?;
                }
                Ok(String::new())
            })
            .unwrap();
        let domain_objects = || -> usize {
            let connection = rusqlite::Connection::open_with_flags(
                directory.path().join("kernel.sqlite"),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            let count: i64 = connection
                .query_row(
                    "SELECT COUNT(*) FROM object_registry WHERE domain_id='memory'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            usize::try_from(count).unwrap()
        };
        // The other project fills the domain to exactly twice the first project's decisions.
        let others = 2 * OWN - domain_objects() - OWN;
        let rows: Vec<(String, &str)> = (0..OWN)
            .map(|index| (format!("one-{index}"), "one"))
            .chain((0..others).map(|index| (format!("two-{index}"), "two")))
            .collect();
        for (commit, rows) in rows.chunks(1024).enumerate() {
            store
                .commit(intent(&format!("rows-{commit}")), |envelope| {
                    for (object, project) in rows {
                        insert(envelope, object.clone(), Some(project))?;
                    }
                    Ok(String::new())
                })
                .unwrap();
        }
        assert_eq!(domain_objects(), 2 * OWN);
        let by_commits = |value: &str| -> bool {
            let term = ScopeTermFilter {
                dimension: Dimension::Project,
                value,
            };
            store
                .read_snapshot(store.tip().unwrap(), |tx, _| {
                    let scopes = kept_scopes(tx, term)?.expect("the store holds few scopes");
                    domain_scope_rows_are_few(tx, &scopes, "memory")
                })
                .unwrap()
                .1
        };
        assert!(by_commits("one"));
        assert!(by_commits("two"));
        // A decision with no scope is one the prefilter keeps for every term: 8,194 of 16,387 pass half.
        store
            .commit(intent("unscoped"), |envelope| {
                insert(envelope, "unscoped".to_string(), None)?;
                Ok(String::new())
            })
            .unwrap();
        assert!(!by_commits("one"));
        assert!(by_commits("two"));
        // One more object of the domain that no term keeps makes them half again: 8,194 of 16,388.
        let fixture = |sql: &str| drop(fixture_rows(directory.path(), sql));
        fixture(&object_sql(1, "memory", "scope"));
        assert!(by_commits("one"));
        // An evidence row is one the commit list visits, in any domain: 8,195 rows pass half of 16,388.
        fixture(&evidence_sql(1));
        assert!(!by_commits("one"));
        fixture("DELETE FROM evidence_meta");
        assert!(by_commits("one"));
        // The count is of stored decisions: one more of the project passes half, and stays so once retired.
        store
            .commit(intent("one-more"), |envelope| {
                insert(envelope, "one-more".to_string(), Some("one"))?;
                Ok(String::new())
            })
            .unwrap();
        assert!(!by_commits("one"));
        store
            .commit(intent("retire"), |envelope| {
                envelope.retire_decision("one-more")?;
                Ok(String::new())
            })
            .unwrap();
        assert!(!by_commits("one"));
    }

    /// The commit intent of the scoped chunk tests under `key`.
    fn scoped_chunk_intent(key: &str) -> crate::CommitIntent {
        crate::CommitIntent {
            producer: "scoped-chunk-test".to_string(),
            operation_key: key.to_string(),
            request_digest: "b".repeat(64),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        }
    }

    /// The scope `scope-<project>` of the memory domain, with the one project term `project`.
    fn project_scope(project: &str) -> crate::ScopeSpec {
        crate::ScopeSpec {
            scope_id: format!("scope-{project}"),
            object_id: format!("scope-object-{project}"),
            domain_id: "memory".to_string(),
            source_kind: "fixture".to_string(),
            source_id: format!("scope-{project}"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: vec![crate::ScopeTermSpec {
                dimension: "project".to_string(),
                operator: "exact".to_string(),
                exact_value: Some(project.to_string()),
                ..crate::ScopeTermSpec::default()
            }],
        }
    }

    fn insert_memory_domain(envelope: &mut crate::Envelope<'_>) -> Result<(), KernelError> {
        envelope.insert_domain(crate::DomainSpec {
            domain_id: "memory".to_string(),
            object_id: "memory-object".to_string(),
            name: "memory".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "memory".to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })
    }

    /// The memory domain and the scopes of the projects `one` and `two`.
    fn insert_project_scopes(envelope: &mut crate::Envelope<'_>) -> Result<(), KernelError> {
        insert_memory_domain(envelope)?;
        envelope.insert_scope(project_scope("one"))?;
        envelope.insert_scope(project_scope("two"))?;
        Ok(())
    }

    /// An admitted decision `object` of the scope of `project`.
    fn insert_scoped_decision(
        envelope: &mut crate::Envelope<'_>,
        object: &str,
        project: &str,
    ) -> Result<(), KernelError> {
        insert_decision_under(envelope, object, Some(&format!("scope-{project}")))
    }

    /// An admitted decision `object` of the scope `scope_id`.
    fn insert_decision_under(
        envelope: &mut crate::Envelope<'_>,
        object: &str,
        scope_id: Option<&str>,
    ) -> Result<(), KernelError> {
        envelope.insert_decision(crate::DecisionSpec {
            decision_id: format!("decision-{object}"),
            object_id: object.to_string(),
            domain_id: "memory".to_string(),
            proposition_id: None,
            scope_id: scope_id.map(str::to_owned),
            anchor_id: None,
            evidence_id: None,
            decision_kind: "memory".to_string(),
            payload: crate::DecisionPayload {
                summary: object.to_string(),
                rationale: object.to_string(),
            },
            source_kind: "fixture".to_string(),
            source_id: format!("src/{object}"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })?;
        admit(envelope, object)
    }

    fn admit(envelope: &mut crate::Envelope<'_>, object: &str) -> Result<(), KernelError> {
        envelope.record_admission(AdmissionRequest {
            candidate_id: None,
            subject_object_id: Some(object.to_string()),
            source_class: Some(SourceClass::ExplicitUser),
            taint_class: Some(TaintClass::UserExplicit),
            event: AdmissionEvent {
                kind: EventKind::Other,
                trigger_object_id: None,
                approval_object_id: None,
                evidence_id: None,
                reason: "fixture".to_string(),
            },
        })?;
        Ok(())
    }

    /// The observation `observed-<name>` of the scope of `project`.
    fn insert_scoped_observation(
        envelope: &mut crate::Envelope<'_>,
        name: &str,
        project: &str,
    ) -> Result<(), KernelError> {
        envelope.insert_observation(crate::ObservationSpec {
            observation_id: format!("observation-{name}"),
            object_id: format!("observed-{name}"),
            domain_id: "memory".to_string(),
            proposition_id: None,
            scope_id: Some(format!("scope-{project}")),
            anchor_id: None,
            evidence_id: None,
            observation_kind: "implementation".to_string(),
            payload: crate::ObservationPayload {
                summary: "observed".to_string(),
                classification: "implemented".to_string(),
                detail: None,
            },
            observed_at: 1,
            dependencies: Vec::new(),
            source_kind: "fixture".to_string(),
            source_id: format!("src/observed-{name}"),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
        })?;
        Ok(())
    }

    /// VM steps and rows of one chunk read under the project term `one`, by its commits or by the walk, over a
    /// store whose oldest commit holds one decision of that project and whose newer commits hold `others`
    /// decisions of another project, four a commit, and one observation of it each. For the read by commits it also counts the rule's choice
    /// for the first chunk of a page, and requires that the rule picks the commits; the rule's choice for the other
    /// project's chunk of four is required to follow that project's decisions and observations, as counted here.
    fn scoped_chunk_steps(others: usize, by_commits: bool) -> ChunkSteps {
        // The first chunk of a `kernel.read` page asks for 8,193 rows.
        const MAX_CHUNK_ROWS: usize = 8193;
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .commit(scoped_chunk_intent("own"), |envelope| {
                insert_project_scopes(envelope)?;
                insert_scoped_decision(envelope, "own", "one")?;
                Ok(String::new())
            })
            .unwrap();
        let mut newest = store.tip().unwrap();
        for (commit, objects) in (0..others).collect::<Vec<_>>().chunks(4).enumerate() {
            newest = store
                .commit(
                    scoped_chunk_intent(&format!("others-{commit}")),
                    |envelope| {
                        for index in objects {
                            insert_scoped_decision(envelope, &format!("other-{index}"), "two")?;
                        }
                        insert_scoped_observation(envelope, &format!("other-{commit}"), "two")?;
                        Ok(String::new())
                    },
                )
                .unwrap()
                .commit_seq;
        }
        let term = ScopeTermFilter {
            dimension: Dimension::Project,
            value: "one",
        };
        let other = ScopeTermFilter {
            dimension: Dimension::Project,
            value: "two",
        };
        // The rule as a chunk runs it: the scopes that can match the term, listed once, and the count over them.
        let few = |tx: &Transaction<'_>, term: ScopeTermFilter<'_>, min_rows: usize| {
            let scopes = matching_scopes(tx, term).map_err(map_sqlite)?;
            scope_rows_are_few(tx, term, scopes.as_ref(), min_rows)
        };
        let rule = |tx: &Transaction<'_>| {
            if by_commits {
                few(tx, term, MAX_CHUNK_ROWS)
            } else {
                Ok(false)
            }
        };
        let read = |tx: &Transaction<'_>| {
            let scopes = matching_scopes(tx, term).map_err(map_sqlite)?;
            served_chunk(
                tx,
                Surface::ExplicitSearch,
                newest,
                None,
                usize::MAX,
                u64::MAX,
                if by_commits {
                    ChunkScope::Commits(term, scopes.as_ref())
                } else {
                    ChunkScope::Walk(Some(term))
                },
            )
        };
        let (_, measured) = store
            .read_snapshot(newest, |tx, _| {
                // The first pass warms the query path before VM-step counting begins.
                few(tx, other, 4)?;
                rule(tx)?;
                read(tx)?;
                let steps = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let counter = std::sync::Arc::clone(&steps);
                tx.progress_handler(
                    1,
                    Some(move || {
                        counter.fetch_add(1, Ordering::Relaxed);
                        false
                    }),
                )
                .map_err(map_sqlite)?;
                let few_others = few(tx, other, 4);
                let capped_steps = steps.swap(0, Ordering::Relaxed);
                let chosen = rule(tx);
                let rule_steps = steps.swap(0, Ordering::Relaxed);
                let chunk = read(tx);
                tx.progress_handler(0, None::<fn() -> bool>)
                    .map_err(map_sqlite)?;
                // The rule reads a chunk of four by the other project's commits where its decisions and its
                // observations together are at most four and the registry holds at least as many other rows.
                let counted = |sql: &str| -> usize {
                    let count: i64 = tx.query_row(sql, [], |row| row.get(0)).unwrap();
                    usize::try_from(count).unwrap()
                };
                let other_rows = counted(
                    "SELECT (SELECT COUNT(*) FROM decisions WHERE scope_id='scope-two')
                          + (SELECT COUNT(*) FROM observations WHERE scope_id='scope-two')",
                );
                assert_eq!(other_rows, others + others.div_ceil(4));
                let registry_rows = counted("SELECT COUNT(*) FROM object_registry");
                assert_eq!(chosen?, by_commits, "the rule's choice");
                assert_eq!(
                    few_others?,
                    other_rows <= 4 && other_rows <= registry_rows - other_rows,
                    "the rule's choice for the other project"
                );
                let (rows, _) = chunk?;
                Ok(ChunkSteps {
                    capped: capped_steps,
                    rule: rule_steps,
                    statement: steps.load(Ordering::Relaxed),
                    rows: rows.len(),
                })
            })
            .unwrap();
        measured
    }

    /// VM steps of the rule's count for the other project's term with a chunk of four rows, of the rule's choice
    /// for the read, and of the page statement for one chunk, and the rows it returned.
    #[derive(Debug)]
    struct ChunkSteps {
        capped: usize,
        rule: usize,
        statement: usize,
        rows: usize,
    }

    /// A chunk read by a scope's commits reads those commits alone: by a count of the statement's steps, and of
    /// the rule's that chooses it, the rows another project keeps in other commits add no work to it, while the
    /// walk under the same term passes each of them. The rule's count for that other project stops one row past
    /// the chunk, so its work does not grow with that project's rows either. The bounds allow eight VM steps more
    /// than alone; a cost of each other row or commit takes hundreds more.
    #[test]
    fn a_chunk_by_scope_commits_does_not_read_the_commits_of_other_scopes() {
        let alone = scoped_chunk_steps(0, true);
        // Four decisions and their commit's observation are one row past a chunk of four.
        assert_eq!(scoped_chunk_steps(4, true).rows, 1);
        let beside_few = scoped_chunk_steps(20, true);
        let beside = scoped_chunk_steps(400, true);
        assert_eq!((alone.rows, beside_few.rows, beside.rows), (1, 1, 1));
        for (others, read) in [(20, &beside_few), (400, &beside)] {
            assert!(
                read.rule <= alone.rule + 8 && read.statement <= alone.statement + 8,
                "one row cost {alone:?} alone and {read:?} beside {others} rows of another project"
            );
        }
        assert!(
            beside.capped <= beside_few.capped + 8,
            "a count stopped at five rows cost {beside_few:?} over 20 rows and {beside:?} over 400"
        );
        let walked_alone = scoped_chunk_steps(0, false);
        let walked = scoped_chunk_steps(400, false);
        assert_eq!(walked.rows, 1);
        assert!(
            walked.statement - walked_alone.statement >= 20 * beside.statement,
            "400 rows of another project added {} VM steps to the walk; the read by commits took {}",
            walked.statement - walked_alone.statement,
            beside.statement
        );
    }

    /// A decision and an observation of each of the scopes `scope-one` and `scope-two`: `own` and `observed-own`,
    /// and `foreign` and `observed-foreign`. Each foreign row has the row id of the own row of the other table.
    fn store_of_two_scopes() -> (tempfile::TempDir, KernelStore) {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .commit(scoped_chunk_intent("rows"), |envelope| {
                insert_project_scopes(envelope)?;
                insert_scoped_decision(envelope, "own", "one")?;
                insert_scoped_decision(envelope, "foreign", "two")?;
                insert_scoped_observation(envelope, "foreign", "two")?;
                insert_scoped_observation(envelope, "own", "one")?;
                Ok(String::new())
            })
            .unwrap();
        (directory, store)
    }

    /// By a count of the engine's steps, a read by ids costs the same at no other workspace and at three, where a
    /// statement that passes over the terms of the store's scopes takes more for each. The row read stands at no
    /// end of an index, whichever rows the other workspaces hold.
    #[test]
    fn a_read_by_ids_costs_the_same_beside_other_workspaces() {
        let steps = [0, 3].map(|others| {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            store
                .commit(scoped_chunk_intent("rows"), |envelope| {
                    insert_memory_domain(envelope)?;
                    envelope.insert_scope(project_scope("one"))?;
                    for own in ["own-a", "own-b", "own-c"] {
                        insert_scoped_decision(envelope, own, "one")?;
                    }
                    for other in 0..others {
                        let project = format!("other-{other}");
                        envelope.insert_scope(project_scope(&project))?;
                        insert_scoped_decision(envelope, &format!("of-{project}"), &project)?;
                    }
                    Ok(String::new())
                })
                .unwrap();
            let lists = ScopeListSlot::default();
            let own = ["own-b"];
            // The first read by each form lists the scopes and prepares the readers' statements.
            let forms = [None, Some(&lists)];
            for lists in forms {
                by_ids(&store, &own, lists).unwrap();
            }
            let taken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            for reader in &store.readers {
                let taken = Arc::clone(&taken);
                let count = move || {
                    taken.fetch_add(1, Ordering::Relaxed);
                    false
                };
                let reader = reader.lock().unwrap();
                reader.progress_handler(1, Some(count)).unwrap();
            }
            forms.map(|lists| {
                taken.store(0, Ordering::Relaxed);
                assert_eq!(by_ids(&store, &own, lists).unwrap(), own);
                taken.load(Ordering::Relaxed)
            })
        });
        assert!(steps[0][0] < steps[1][0], "{steps:?}");
        assert_eq!(steps[0][1], steps[1][1], "{steps:?}");
    }

    /// The ids of the rows a read by `ids` serves for the project `one` at the store's tip, from `lists` where a
    /// slot is given.
    fn by_ids(
        store: &KernelStore,
        ids: &[&str],
        lists: Option<&ScopeListSlot>,
    ) -> Result<Vec<String>, KernelError> {
        let ids: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
        let surface = Surface::ExplicitSearch;
        let term = Some(PROJECT_ONE);
        let reader = SnapshotReader::Pooled;
        store
            .visible_named_as_of(surface, store.tip()?, Some(&ids), term, lists, reader)
            .map(|visible| {
                let rows = visible.rows.into_iter();
                rows.map(|row| row.object.object_id).collect()
            })
    }

    /// Whether a scope that can match the project `of` holds `id`, by the lists of `slot`.
    fn listed_scope_holds(store: &KernelStore, slot: &ScopeListSlot, of: &str, id: &str) -> bool {
        let term = ScopeTermFilter {
            value: of,
            ..PROJECT_ONE
        };
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let seek = |preview: &mut Preview<'_>| {
            let scopes = preview.scopes_that_can_match(term, slot)?;
            scopes.expect("the slot holds lists").hold_object(id)
        };
        store.preview(deadline, seek).unwrap().1
    }

    fn held(slot: &ScopeListSlot) -> Option<Arc<ScopeLists>> {
        slot.0.lock().unwrap().clone()
    }

    /// A slot's lists serve the requests of one history, newest scope and term. A commit under a known scope leaves
    /// them, where a slot keyed by the store's tip lists anew. A commit that writes a further scope of the project
    /// has them listed anew, so its row is served and found, where a slot that keeps its lists leaves it out. A
    /// request of an older snapshot leaves the newer lists in the slot. The lists of another store or another term,
    /// whose newest scope is of the same commit, are not used.
    #[test]
    fn a_slot_lists_again_behind_a_new_scope_another_store_or_another_term_alone() {
        let (directory, store) = store_of_two_scopes();
        let slot = ScopeListSlot::default();
        let further = |envelope: &mut crate::Envelope<'_>, scope_id: &str, object: &str| {
            let mut scope = project_scope("one");
            (scope.scope_id, scope.object_id) = (scope_id.into(), format!("object-of-{scope_id}"));
            envelope.insert_scope(scope)?;
            insert_decision_under(envelope, object, Some(scope_id))
        };
        let write = |key: &str, scope_id: Option<&str>| {
            let write = store.commit(scoped_chunk_intent(key), |envelope| {
                match scope_id {
                    Some(scope_id) => further(envelope, scope_id, key)?,
                    None => insert_scoped_decision(envelope, key, "one")?,
                }
                Ok(String::new())
            });
            write.unwrap();
        };
        let found = |id: &str| {
            let own = by_ids(&store, &[id, "foreign"], Some(&slot));
            assert_eq!(own.unwrap(), [id]);
            assert!(listed_scope_holds(&store, &slot, "one", id), "{id}");
            assert!(!listed_scope_holds(&store, &slot, "one", "foreign"));
            held(&slot).unwrap()
        };
        let first = found("own");
        write("own-later", None);
        assert!(Arc::ptr_eq(&first, &found("own-later")));
        write("further", Some("scope-further"));
        let second = found("further");
        assert!(!Arc::ptr_eq(&first, &second));
        // The tip's lists are made while an older snapshot is read, which then lists for itself.
        let mut reader =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let older = reader.transaction().unwrap();
        let own = |tx: &Transaction<'_>| {
            let lists = slot.at(tx, store.incarnation(), PROJECT_ONE).unwrap();
            serde_json::from_slice::<BTreeSet<String>>(&lists.unwrap().matching.0).unwrap()
        };
        let known = BTreeSet::from(["scope-one", "scope-further"].map(str::to_owned));
        assert_eq!(own(&older), known);
        write("newest", Some("scope-newest"));
        let newest = found("newest");
        assert_eq!(own(&older), known);
        assert!(Arc::ptr_eq(&newest, &held(&slot).unwrap()));
        // Another store, of fewer commits, takes the slot, and a third of as many, whose scope has another id.
        let [here, there] = ["here", "there"].map(|scope_id| {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            let write = store.commit(scoped_chunk_intent("rows"), |envelope| {
                insert_memory_domain(envelope)?;
                further(envelope, scope_id, "own")?;
                Ok(String::new())
            });
            write.unwrap();
            (directory, store)
        });
        assert_eq!(by_ids(&here.1, &["own"], Some(&slot)).unwrap(), ["own"]);
        assert!(!Arc::ptr_eq(&newest, &held(&slot).unwrap()));
        assert_eq!(by_ids(&there.1, &["own"], Some(&slot)).unwrap(), ["own"]);
        assert!(!listed_scope_holds(&there.1, &slot, "two", "own"));
    }

    /// A read by ids that takes its scopes from a slot serves the rows it serves without: under the project's term
    /// `one` the decision and the observation of the project's scope, and the decision of a set that names it, of no
    /// scope, of a scope with no term and of one with a term on another dimension alone, and neither a row of another
    /// project, nor one of a set that leaves the project out, nor an id nobody wrote. So it does where the slot
    /// keeps no lists, with 513 scopes the term keeps; and where a stored set does not evaluate, its scope can match,
    /// so the row under it is served for the caller to judge, and every other one as before.
    #[test]
    fn a_read_by_ids_from_a_slot_serves_the_rows_of_the_read_without_one() {
        let (directory, store) = store_of_two_scopes();
        let term = |dimension: &str, values: &[&str]| crate::ScopeTermSpec {
            dimension: dimension.to_string(),
            operator: "set".to_string(),
            set_values: Some(values.iter().map(|value| (*value).into()).collect()),
            ..crate::ScopeTermSpec::default()
        };
        let write = store.commit(scoped_chunk_intent("more"), |envelope| {
            for (name, terms) in [
                ("bare", vec![]),
                ("branch", vec![term("branch", &["one"])]),
                ("set", vec![term("project", &["two", "one"])]),
                ("set-of-two", vec![term("project", &["two"])]),
            ] {
                let mut scope = project_scope(name);
                scope.terms = terms;
                envelope.insert_scope(scope)?;
                insert_scoped_decision(envelope, name, name)?;
            }
            insert_decision_under(envelope, "no-scope", None)?;
            admit(envelope, "observed-own")?;
            admit(envelope, "observed-foreign")?;
            Ok(String::new())
        });
        write.unwrap();
        let asked =
            "own foreign observed-own observed-foreign bare branch set set-of-two no-scope nobody";
        let asked: Vec<&str> = asked.split(' ').collect();
        let slot = ScopeListSlot::default();
        let read = || {
            let [without, with] = [None, Some(&slot)].map(|lists| by_ids(&store, &asked, lists));
            assert_eq!(with, without);
            with
        };
        let kept = ["bare", "branch", "no-scope", "observed-own", "own", "set"];
        assert_eq!(read().unwrap(), kept);
        assert!(held(&slot).is_some());
        // Four of the scopes are kept, and 509 more bring them past the bound.
        let connection = fixture_rows(
            directory.path(),
            "WITH RECURSIVE numbered(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM numbered WHERE n<509)
             INSERT INTO scopes(scope_id,object_id,domain_id,created_commit_seq,sensitivity_class)
             SELECT 'many-'||n,'many-object-'||n,'memory',3,'normal' FROM numbered",
        );
        assert_eq!(read().unwrap(), kept);
        assert!(held(&slot).is_none());
        let run = |sql: &str| connection.execute_batch(sql).unwrap();
        run("DELETE FROM scopes WHERE scope_id LIKE 'many-%'");
        run("UPDATE scope_term SET set_values=CAST('not json' AS BLOB)
             WHERE scope_id='scope-set-of-two'");
        let mut beside = kept.to_vec();
        beside.push("set-of-two");
        assert_eq!(read().unwrap(), beside);
        assert!(held(&slot).is_some());
    }

    /// A slot holds a list of 65,536 bytes and none past them, and nothing of a listing that was stopped, which
    /// fails its request. The list is `["scope-one","<id>"]`, 16 bytes beside the further scope's id.
    #[test]
    fn a_slot_holds_no_list_past_its_bytes_and_none_that_was_stopped() {
        let (directory, store) = store_of_two_scopes();
        // The lists `slot` answers, where the reader stops behind `most` steps, and the steps taken.
        let list = |slot: &ScopeListSlot, most: usize| {
            let steps = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let taken = Arc::clone(&steps);
            let listed = store.read_snapshot(1, |tx, _| {
                let stop = move || taken.fetch_add(1, Ordering::Relaxed) >= most;
                tx.progress_handler(1, Some(stop)).map_err(map_sqlite)?;
                let lists = slot.at(tx, store.incarnation(), PROJECT_ONE);
                tx.progress_handler(0, None::<fn() -> bool>)
                    .map_err(map_sqlite)?;
                Ok(lists?.is_some())
            });
            let listed = listed.map(|(_, listed)| listed);
            assert_eq!(held(slot).is_some(), listed == Ok(true));
            (listed, steps.load(Ordering::Relaxed))
        };
        let id = "x".repeat(65_521);
        let connection = fixture_rows(
            directory.path(),
            &format!(
                "INSERT INTO scopes(scope_id,object_id,domain_id,created_commit_seq,sensitivity_class)
                 VALUES('{id}','long','memory',1,'normal')"
            ),
        );
        assert_eq!(list(&ScopeListSlot::default(), usize::MAX).0, Ok(false));
        let shorten = "UPDATE scopes SET scope_id=substr(scope_id,2) WHERE object_id='long'";
        connection.execute_batch(shorten).unwrap();
        let (listed, steps) = list(&ScopeListSlot::default(), usize::MAX);
        assert_eq!(listed, Ok(true));
        for most in [steps / 4, 3 * steps / 4] {
            let stopped = list(&ScopeListSlot::default(), most).0;
            assert_eq!(stopped, Err(KernelError::Deadline));
        }
    }

    /// A row another writer numbered -1 makes no unwritten id read as held under its scope.
    #[test]
    fn a_row_numbered_minus_one_holds_no_unwritten_id() {
        let (directory, store) = store_of_two_scopes();
        let writer = rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        let numbered = "UPDATE decisions SET rowid=-1 WHERE scope_id='scope-one';
                        UPDATE observations SET rowid=-1 WHERE scope_id='scope-one'";
        writer.execute_batch(numbered).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let lists = ScopeListSlot::default();
        let seek = |id: &str, listed: bool| {
            let read = |p: &mut crate::Preview<'_>| match listed {
                false => p.scope_holds_object("scope-one", id).map(Some),
                true => p
                    .scopes_that_can_match(PROJECT_ONE, &lists)?
                    .map(|scopes| scopes.hold_object(id))
                    .transpose(),
            };
            store.preview(deadline, read).unwrap().1
        };
        for listed in [false, true] {
            let held = ["nobody", "own", "observed-own"].map(|id| seek(id, listed));
            assert_eq!(held, [Some(false), Some(true), Some(true)]);
        }
    }

    /// Each statement of the seeks by which a scope or a list of scopes holds an object reads an index alone:
    /// the steps are the engine's words for a search that opens no table. A lookup that learns the scope from
    /// the row, as `WHERE object_id=?1 AND scope_id=?2` does, fails here: its step names no covering index.
    #[test]
    fn the_seeks_of_a_held_object_open_no_table() {
        use crate::envelope::{ROW_ID_SQL, UNDER_SCOPE_SQL};
        let (_directory, store) = store_of_two_scopes();
        let plan = |sql: &str, params: &[&dyn rusqlite::ToSql]| {
            store
                .read_snapshot(store.tip().unwrap(), |tx, _| {
                    let mut statement = tx.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
                    let steps = statement.query_map(params, |row| row.get::<_, String>(3));
                    Ok(steps.unwrap().map(Result::unwrap).collect::<Vec<_>>())
                })
                .unwrap()
                .1
        };
        for (index, (table, alias)) in [("decisions", "d"), ("observations", "b")]
            .into_iter()
            .enumerate()
        {
            let under = |name: &str| {
                format!(
                    "SEARCH {name} USING COVERING INDEX idx_{table}_scope_fk (scope_id=? AND rowid=?)"
                )
            };
            assert_eq!(
                plan(ROW_ID_SQL[index], &[&"own"]),
                [format!(
                    "SEARCH {table} USING COVERING INDEX sqlite_autoindex_{table}_2 (object_id=?)"
                )]
            );
            assert_eq!(
                plan(UNDER_SCOPE_SQL[index], &[&"scope-one", &1_i64]),
                [under(table)]
            );
            let listed = plan(
                UNDER_LISTED_SCOPES_SQL[index],
                &[&r#"["scope-one"]"#, &1_i64],
            );
            assert_eq!(listed.len(), 2, "{listed:?}");
            assert!(listed[0].starts_with("SCAN s VIRTUAL TABLE"), "{listed:?}");
            assert_eq!(listed[1], under(alias));
        }
    }

    const PROJECT_ONE: ScopeTermFilter<'static> = ScopeTermFilter {
        dimension: Dimension::Project,
        value: "one",
    };

    /// A key another scope holds and a key nobody wrote run the same seeks, under the project's own scope and
    /// under the listed scopes: by a count of the engine's steps they differ by at most the one step onto the held
    /// key's own index entry. A lookup that reads the row of a held key, or that leaves the second seek out for an
    /// id that names no row, differs by more.
    #[test]
    fn a_key_another_scope_holds_runs_the_seeks_of_a_key_nobody_wrote() {
        let (_directory, store) = store_of_two_scopes();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let lists = ScopeListSlot::default();
        let read = |preview: &mut crate::Preview<'_>| {
            let scopes = preview.scopes_that_can_match(PROJECT_ONE, &lists)?.unwrap();
            for listed in [false, true] {
                let seek = |object: &str| match listed {
                    false => preview.scope_holds_object("scope-one", object).unwrap(),
                    true => scopes.hold_object(object).unwrap(),
                };
                // The first run of each seek prepares its statements.
                let counted = |object: &str| {
                    seek(object);
                    preview.sqlite_steps_for_test(|_| Ok(seek(object))).unwrap()
                };
                assert!(counted("own").1 && counted("observed-own").1);
                let (unwritten, held) = counted("nobody");
                assert!(!held);
                for foreign in ["foreign", "observed-foreign"] {
                    let (steps, held) = counted(foreign);
                    assert!(!held, "{foreign}");
                    assert!(
                        steps.abs_diff(unwritten) <= 1,
                        "{foreign} took {steps} steps beside {unwritten}, listed {listed}"
                    );
                }
            }
            Ok(())
        };
        store.preview(deadline, read).unwrap();
    }

    /// VM steps of the page statement for one chunk read by the commits of the project `one`, continued from the
    /// first row of that project's oldest commit, and the ids of the rows it returned. The oldest commit holds the
    /// decisions `own-a` and `own-b`, and each of the `newer` commits behind it one decision and one observation of
    /// the same project.
    fn continued_chunk_steps(newer: usize) -> (usize, Vec<String>) {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let oldest = store
            .commit(scoped_chunk_intent("own"), |envelope| {
                insert_project_scopes(envelope)?;
                insert_scoped_decision(envelope, "own-a", "one")?;
                insert_scoped_decision(envelope, "own-b", "one")?;
                Ok(String::new())
            })
            .unwrap()
            .commit_seq;
        let mut newest = oldest;
        for commit in 0..newer {
            let name = format!("newer-{commit}");
            newest = store
                .commit(scoped_chunk_intent(&name), |envelope| {
                    insert_scoped_decision(envelope, &name, "one")?;
                    insert_scoped_observation(envelope, &name, "one")?;
                    Ok(String::new())
                })
                .unwrap()
                .commit_seq;
        }
        let after = ServingPosition {
            created_commit_seq: oldest,
            object_id: "own-a",
        };
        let term = ScopeTermFilter {
            dimension: Dimension::Project,
            value: "one",
        };
        let read = |tx: &Transaction<'_>, scopes: Option<&MatchingScopes>| {
            served_chunk(
                tx,
                Surface::ExplicitSearch,
                newest,
                Some(after),
                usize::MAX,
                u64::MAX,
                ChunkScope::Commits(term, scopes),
            )
        };
        let (_, measured) = store
            .read_snapshot(newest, |tx, _| {
                // The scopes that can match the term, listed once as a chunk lists them, ahead of the count.
                let scopes = matching_scopes(tx, term).map_err(map_sqlite)?;
                // The first read warms the query path before VM-step counting begins.
                read(tx, scopes.as_ref())?;
                let steps = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let counter = std::sync::Arc::clone(&steps);
                tx.progress_handler(
                    1,
                    Some(move || {
                        counter.fetch_add(1, Ordering::Relaxed);
                        false
                    }),
                )
                .map_err(map_sqlite)?;
                let chunk = read(tx, scopes.as_ref());
                tx.progress_handler(0, None::<fn() -> bool>)
                    .map_err(map_sqlite)?;
                let (rows, _) = chunk?;
                let ids = rows.into_iter().map(|entry| entry.row.object.object_id);
                Ok((steps.load(Ordering::Relaxed), ids.collect()))
            })
            .unwrap();
        measured
    }

    /// A chunk read by a scope's commits that continues from a position lists no commit of the scope newer than
    /// that position's commit: by a count of the statement's steps, each newer commit of the same scope, with a
    /// decision and an observation of it, adds at most 32 VM steps to the continuation from the scope's oldest commit,
    /// for the list's seeks of the scope's rows. An arm of the commit list that listed the newer commits too would
    /// read their rows again at each chunk, some 300 VM steps a commit.
    ///
    /// The 32-step limit bounds the average increase in statement cost per added commit over each interval: 0 to 2
    /// and 2 to 40 newer commits.
    #[test]
    fn a_continued_chunk_by_scope_commits_lists_no_commit_newer_than_its_position() {
        let (behind_none, no_rows) = continued_chunk_steps(0);
        let (behind_two, rows) = continued_chunk_steps(2);
        let (behind_forty, more_rows) = continued_chunk_steps(40);
        let own_b = vec!["own-b".to_string()];
        assert_eq!(
            (no_rows, rows, more_rows),
            (own_b.clone(), own_b.clone(), own_b)
        );
        assert!(
            behind_two <= behind_none + 2 * 32
                && behind_two < behind_forty
                && behind_forty <= behind_two + 38 * 32,
            "the continuation cost {behind_none} VM steps behind no newer commit, {behind_two} behind 2 and \
             {behind_forty} behind 40"
        );
    }

    /// A chunk that checks its own scope and serves that scope's row begins one transaction on the store's
    /// connections, the read it serves from: a check that read in a transaction of its own, on another pooled reader
    /// or the same one, would begin a second.
    #[test]
    fn a_chunk_checks_its_own_scope_in_its_one_read_transaction() {
        use rusqlite::hooks::{AuthAction, AuthContext, Authorization, TransactionOperation};

        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .commit(
                crate::CommitIntent {
                    producer: "own-scope-reader-test".to_string(),
                    operation_key: "own".to_string(),
                    request_digest: "c".repeat(64),
                    actor: "test".to_string(),
                    cause: "proof".to_string(),
                },
                |envelope| {
                    envelope.insert_domain(crate::DomainSpec {
                        domain_id: "memory".to_string(),
                        object_id: "memory-object".to_string(),
                        name: "memory".to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: "memory".to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.insert_scope(crate::ScopeSpec {
                        scope_id: "scope-one".to_string(),
                        object_id: "scope-object-one".to_string(),
                        domain_id: "memory".to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: "scope-one".to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                        terms: vec![crate::ScopeTermSpec {
                            dimension: "project".to_string(),
                            operator: "exact".to_string(),
                            exact_value: Some("one".to_string()),
                            ..crate::ScopeTermSpec::default()
                        }],
                    })?;
                    envelope.insert_decision(crate::DecisionSpec {
                        decision_id: "decision-own".to_string(),
                        object_id: "own".to_string(),
                        domain_id: "memory".to_string(),
                        proposition_id: None,
                        scope_id: Some("scope-one".to_string()),
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "memory".to_string(),
                        payload: crate::DecisionPayload {
                            summary: "own".to_string(),
                            rationale: "own".to_string(),
                        },
                        source_kind: "fixture".to_string(),
                        source_id: "src/own".to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.record_admission(AdmissionRequest {
                        candidate_id: None,
                        subject_object_id: Some("own".to_string()),
                        source_class: Some(SourceClass::ExplicitUser),
                        taint_class: Some(TaintClass::UserExplicit),
                        event: AdmissionEvent {
                            kind: EventKind::Other,
                            trigger_object_id: None,
                            approval_object_id: None,
                            evidence_id: None,
                            reason: "fixture".to_string(),
                        },
                    })?;
                    Ok(String::new())
                },
            )
            .unwrap();
        let tip = store.tip().unwrap();
        // Every connection of the store counts the transactions it begins.
        let begun = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count_begins = |connection: &rusqlite::Connection| {
            let begun = std::sync::Arc::clone(&begun);
            connection
                .authorizer(Some(move |context: AuthContext<'_>| {
                    if let AuthAction::Transaction {
                        operation: TransactionOperation::Begin,
                    } = context.action
                    {
                        begun.fetch_add(1, Ordering::SeqCst);
                    }
                    Authorization::Allow
                }))
                .unwrap();
        };
        count_begins(&store.lock_writer().unwrap());
        for reader in &store.readers {
            count_begins(&reader.lock().unwrap());
        }
        let chunk = store
            .visible_chunk_as_of_in_scope(
                Surface::ExplicitSearch,
                tip,
                None,
                100,
                u64::MAX,
                Some(ScopeTermFilter {
                    dimension: Dimension::Project,
                    value: "one",
                }),
                None,
                Some("scope-one"),
            )
            .unwrap();
        assert_eq!(begun.load(Ordering::SeqCst), 1);
        assert_eq!(
            chunk
                .rows
                .iter()
                .map(|entry| entry.row.object.object_id.as_str())
                .collect::<Vec<_>>(),
            ["own"]
        );
    }

    #[test]
    fn approval_validity_judges_each_distinct_approval_once() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let (_, (none, judged)) = store
            .read_snapshot(0, |tx, tip| {
                let none = approval_validity(tx, tip, std::iter::empty())?;
                let judged = approval_validity(
                    tx,
                    tip,
                    ["approval-a", "approval-b", "approval-a"].into_iter(),
                )?;
                Ok((none, judged))
            })
            .unwrap();
        assert!(none.is_empty());
        assert_eq!(
            judged,
            HashMap::from([
                ("approval-a".to_string(), false),
                ("approval-b".to_string(), false),
            ])
        );
        let unsupported = DecidedVisibility {
            unsupported: VisibilityRow::AuditOnly,
            supported: VisibilityRow::Automatic,
            approval_object_id: Some("approval-a".to_string()),
        };
        assert_eq!(unsupported.resolve(&judged), VisibilityRow::AuditOnly);
        assert_eq!(
            unsupported.resolve(&HashMap::from([("approval-a".to_string(), true)])),
            VisibilityRow::Automatic
        );
        assert_eq!(
            unsupported.resolve(&HashMap::new()),
            VisibilityRow::AuditOnly
        );
    }

    /// The Rust fold over an object's own history ranks each row exactly as the SQL that ranks lineage history.
    #[test]
    fn history_fold_ranks_rows_as_the_served_sql_does() {
        let connection = rusqlite::Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE h(taint_class TEXT, sensitivity_class TEXT, maturity TEXT,
                                effective_maturity TEXT)",
            )
            .unwrap();
        let rank_sql = format!("SELECT {} FROM h", history_row_rank_sql("h"));
        let maturity_sql = format!(
            "SELECT {}, {} FROM h",
            maturity_rank_sql("h.maturity"),
            maturity_rank_sql("h.effective_maturity")
        );
        let taints: Vec<Option<&str>> = TaintClass::ALL
            .iter()
            .map(|taint| Some(taint.as_str()))
            .chain([Some("from_the_future"), Some(""), None])
            .collect();
        let classes: Vec<Option<&str>> = Sensitivity::ALL
            .iter()
            .map(|class| Some(class.as_str()))
            .chain([Some("weird"), Some(""), None])
            .collect();
        let maturities: Vec<Option<&str>> = Maturity::ALL
            .iter()
            .map(|maturity| Some(maturity.as_str()))
            .chain([Some("ascended"), None])
            .collect();
        for taint in &taints {
            for class in &classes {
                for maturity in &maturities {
                    connection.execute("DELETE FROM h", []).unwrap();
                    connection
                        .execute(
                            "INSERT INTO h VALUES (?1,?2,?3,?4)",
                            rusqlite::params![taint, class, maturity, maturity],
                        )
                        .unwrap();
                    let sql_rank: i64 = connection
                        .query_row(&rank_sql, [], |row| row.get(0))
                        .unwrap();
                    assert_eq!(
                        history_row_rank(taint.map(str::as_bytes), class.map(str::as_bytes)),
                        sensitivity_from_rank(sql_rank),
                        "taint {taint:?} class {class:?}"
                    );
                    let (sql_maturity, sql_effective): (i64, i64) = connection
                        .query_row(&maturity_sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
                        .unwrap();
                    assert_eq!(sql_maturity, sql_effective);
                    assert_eq!(
                        i64::from(maturity_rank(maturity.map(str::as_bytes))),
                        sql_maturity,
                        "maturity {maturity:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn byte_parsing_matches_text_parsing_for_every_vocabulary() {
        for value in TaintClass::ALL {
            assert_eq!(TaintClass::try_from(value.as_str().as_bytes()), Ok(*value));
        }
        for value in SourceClass::ALL {
            assert_eq!(SourceClass::try_from(value.as_str().as_bytes()), Ok(*value));
        }
        for value in Maturity::ALL {
            assert_eq!(Maturity::try_from(value.as_str().as_bytes()), Ok(*value));
        }
        for value in Disposition::ALL {
            assert_eq!(Disposition::try_from(value.as_str().as_bytes()), Ok(*value));
        }
        for value in VisibilityRow::ALL {
            assert_eq!(
                VisibilityRow::try_from(value.as_str().as_bytes()),
                Ok(*value)
            );
        }
        assert_eq!(
            TaintClass::try_from(b"user_explici".as_slice()),
            Err(KernelError::AdmissionPolicy)
        );
        assert_eq!(
            Sensitivity::from_stored_bytes(b"sensitive"),
            Sensitivity::Sensitive
        );
        assert_eq!(
            Sensitivity::from_stored_bytes(b"sensitiv"),
            Sensitivity::Secret
        );
    }

    /// A store with one admitted decision whose history the tests below extend through raw rows.
    fn store_with_one_decision(directory: &std::path::Path) -> (KernelStore, i64) {
        let store = KernelStore::open(directory).unwrap();
        let receipt = store
            .commit(
                crate::CommitIntent {
                    producer: "served-fold-test".to_string(),
                    operation_key: "seed".to_string(),
                    request_digest: "a".repeat(64),
                    actor: "test".to_string(),
                    cause: "proof".to_string(),
                },
                |envelope| {
                    envelope.insert_domain(crate::DomainSpec {
                        domain_id: "memory".to_string(),
                        object_id: "memory-object".to_string(),
                        name: "memory".to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: "memory".to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.insert_decision(crate::DecisionSpec {
                        decision_id: "decision-one".to_string(),
                        object_id: "one".to_string(),
                        domain_id: "memory".to_string(),
                        proposition_id: None,
                        scope_id: None,
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "adr_accepted".to_string(),
                        payload: crate::DecisionPayload {
                            summary: "one".to_string(),
                            rationale: "one".to_string(),
                        },
                        source_kind: "fixture".to_string(),
                        source_id: "src/one".to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.record_admission(AdmissionRequest {
                        candidate_id: None,
                        subject_object_id: Some("one".to_string()),
                        source_class: Some(SourceClass::ExplicitUser),
                        taint_class: Some(TaintClass::UserExplicit),
                        event: AdmissionEvent {
                            kind: EventKind::AcceptedAdr,
                            trigger_object_id: None,
                            approval_object_id: None,
                            evidence_id: None,
                            reason: "fixture".to_string(),
                        },
                    })?;
                    Ok(String::new())
                },
            )
            .unwrap();
        (store, receipt.commit_seq)
    }

    /// Two own rows at one commit are ordered by identifier, as `latest_own_decision_sql` orders them, whichever
    /// order the statement returns them in.
    #[test]
    fn the_latest_own_row_at_a_shared_commit_is_the_greater_identifier() {
        let directory = tempfile::tempdir().unwrap();
        let (store, commit_seq) = store_with_one_decision(directory.path());
        drop(store);
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        // Identifiers sort after the kernel's own ("9:" > "2:"), and the stricter row carries the lesser one.
        connection
            .execute_batch(&format!(
                "INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                     source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                     outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                 ) VALUES
                 ('9:z','one','fixture','src/one',1,'explicit_user','user_explicit','other','verified',
                  'verified','active','automatic','admit','normal',1,'fixture',{commit_seq},1),
                 ('9:a','one','fixture','src/one',1,'explicit_user','user_explicit','other','candidate',
                  'candidate','stale','explicit_labeled','deny','normal',1,'fixture',{commit_seq},1);"
            ))
            .unwrap();
        let sql_latest: String = connection
            .query_row(
                &format!(
                    "SELECT {} FROM object_registry o WHERE o.object_id='one'",
                    latest_own_decision_sql("a", &format!("AND a.commit_seq<={commit_seq}"))
                ),
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(sql_latest, "9:z");
        drop(connection);
        let store = KernelStore::open(directory.path()).unwrap();
        let visible = store
            .visible_domain_decisions_as_of_in_scope(
                Surface::AutoInject,
                commit_seq,
                "memory",
                None,
            )
            .unwrap();
        assert_eq!(
            visible
                .rows
                .iter()
                .map(|row| (row.object.object_id.as_str(), row.visibility))
                .collect::<Vec<_>>(),
            vec![("one", SurfaceVisibility::Visible)]
        );
    }

    #[test]
    fn a_named_read_returns_each_object_once_however_often_it_is_named() {
        let directory = tempfile::tempdir().unwrap();
        let (store, commit_seq) = store_with_one_decision(directory.path());
        let ids = ["one".to_string(), "one".to_string(), "one".to_string()];
        let visible = store
            .visible_as_of_in_scope(Surface::ExplicitSearch, commit_seq, Some(&ids), None)
            .unwrap();
        assert_eq!(visible.rows.len(), 1);
        assert_eq!(visible.rows[0].object.object_id, "one");
    }

    /// A surface-aware read omits exactly the rows the unfiltered read judges hidden on that surface.
    #[test]
    fn a_surface_aware_read_omits_only_hidden_rows() {
        let directory = tempfile::tempdir().unwrap();
        let (store, commit_seq) = store_with_one_decision(directory.path());
        drop(store);
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        // A labeled row, a sensitive automatic row, and a secret row beside the automatic one.
        connection
            .execute_batch(&format!(
                "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                     source_revision,created_commit_seq,sensitivity_class)
                 VALUES ('labeled','decision','memory','fixture','src/labeled',1,{commit_seq},'normal'),
                        ('sensitive','decision','memory','fixture','src/sensitive',1,{commit_seq},'sensitive'),
                        ('secret','decision','memory','fixture','src/secret',1,{commit_seq},'normal');
                 INSERT INTO decisions(decision_id,object_id,decision_kind,decision_payload,created_commit_seq,
                     sensitivity_class)
                 VALUES ('d-labeled','labeled','preference',X'7b7d',{commit_seq},'normal'),
                        ('d-sensitive','sensitive','preference',X'7b7d',{commit_seq},'sensitive'),
                        ('d-secret','secret','preference',X'7b7d',{commit_seq},'normal');
                 INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                     source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                     outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                 ) VALUES
                 ('a-labeled','labeled','fixture','src/labeled',1,'explicit_user','user_explicit','other',
                  'candidate','candidate','active','explicit_labeled','deny','normal',1,'fixture',{commit_seq},1),
                 ('a-sensitive','sensitive','fixture','src/sensitive',1,'explicit_user','user_explicit','other',
                  'verified','verified','active','automatic','admit','sensitive',1,'fixture',{commit_seq},1),
                 ('a-secret','secret','fixture','src/secret',1,'explicit_user','user_explicit','other',
                  'verified','verified','active','automatic','admit','secret',1,'fixture',{commit_seq},1);"
            ))
            .unwrap();
        drop(connection);
        let store = KernelStore::open(directory.path()).unwrap();
        for surface in Surface::ALL {
            let (_, (unfiltered, filtered)) = store
                .read_snapshot(commit_seq, |tx, _| {
                    let selection = ServedSelection::DomainDecisions("memory");
                    Ok((
                        served_classes_selected(tx, commit_seq, selection, None, None)?,
                        served_classes_selected(tx, commit_seq, selection, None, Some(*surface))?,
                    ))
                })
                .unwrap();
            assert_eq!(unfiltered.len(), 4, "{surface:?}");
            let expected: Vec<&ServedRow> = unfiltered
                .iter()
                .filter(|row| row.visibility(*surface) != SurfaceVisibility::Hidden)
                .collect();
            assert_eq!(filtered.iter().collect::<Vec<_>>(), expected, "{surface:?}");
            assert!(!expected.is_empty(), "{surface:?}");
            assert!(expected.len() < 4, "{surface:?}");
        }
    }

    #[test]
    fn the_served_fold_judges_own_history_consistency_as_the_authority_sql_does() {
        let directory = tempfile::tempdir().unwrap();
        let (store, commit_seq) = store_with_one_decision(directory.path());
        drop(store);
        let older = [
            ("explicit_user", "user_explicit"),
            ("explicit_user", "current_code"),
            ("trusted_local_code", "user_explicit"),
            ("trusted_local_code", "current_code"),
        ];
        let latest = [
            ("explicit_user", "user_explicit"),
            ("trusted_local_code", "current_code"),
        ];
        // The second pair claims support above the maturity it records.
        let maturities = [("verified", "verified"), ("candidate", "verified")];
        let mut rows = Vec::new();
        for latest_pair in latest {
            for latest_maturity in maturities {
                for first in older {
                    for first_maturity in maturities {
                        for second in older {
                            rows.push([
                                (first, first_maturity),
                                (second, ("verified", "verified")),
                                (latest_pair, latest_maturity),
                            ]);
                        }
                    }
                }
            }
        }
        let mut sql = String::new();
        for (case, history) in rows.iter().enumerate() {
            sql.push_str(&format!(
                "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                     source_revision,created_commit_seq,sensitivity_class)
                 VALUES ('case-{case}','decision','memory','fixture','src/case-{case}',1,{commit_seq},'normal');"
            ));
            for (index, ((source, taint), (maturity, effective))) in history.iter().enumerate() {
                sql.push_str(&format!(
                    "INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     ) VALUES ('case-{case}:{index}','case-{case}','fixture','src/case-{case}',1,'{source}',
                               '{taint}','other','{maturity}','{effective}','active','automatic','admit','normal',
                               1,'fixture',{commit_seq},1);"
                ));
            }
        }
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection.execute_batch(&sql).unwrap();
        let bound = format!("AND a.commit_seq<={commit_seq}");
        let expected: HashMap<String, bool> = connection
            .prepare(&format!(
                "SELECT o.object_id,{}
                 FROM object_registry o
                 JOIN admission_decisions d ON d.admission_decision_id={}
                 WHERE o.object_id GLOB 'case-*'",
                own_history_inconsistent_sql("d", &format!("AND p.commit_seq<={commit_seq}")),
                latest_own_decision_sql("a", &bound),
            ))
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        drop(connection);
        assert_eq!(expected.len(), rows.len());
        assert!(expected.values().any(|inconsistent| *inconsistent));
        assert!(expected.values().any(|inconsistent| !*inconsistent));
        let store = KernelStore::open(directory.path()).unwrap();
        let ids: Vec<&String> = expected.keys().collect();
        let ids = serde_json::to_string(&ids).unwrap();
        let (_, served) = store
            .read_snapshot(commit_seq, |tx, _| {
                served_classes(tx, commit_seq, &ids, None)
            })
            .unwrap();
        assert_eq!(served.len(), rows.len());
        for row in served {
            assert_eq!(
                row.shared_sensitivity == Sensitivity::Secret,
                expected[&row.object.object_id],
                "{}",
                row.object.object_id
            );
        }
    }

    fn served_read_steps(own: usize, lineage: usize, support: usize) -> usize {
        let directory = tempfile::tempdir().unwrap();
        let (store, commit_seq) = store_with_one_decision(directory.path());
        drop(store);
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection
            .execute_batch(&format!(
                "WITH RECURSIVE n(i) AS (SELECT 1 WHERE {support}>0 UNION ALL SELECT i+1 FROM n WHERE i<{support})
                 INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 )
                 SELECT 'support-object-'||i,'evidence','memory','fixture','src/support-'||i,1,
                        {commit_seq},'normal'
                 FROM n;
                 WITH RECURSIVE n(i) AS (SELECT 1 WHERE {support}>0 UNION ALL SELECT i+1 FROM n WHERE i<{support})
                 INSERT INTO evidence_meta(
                     evidence_id,object_id,artifact_reference,artifact_digest,byte_length,media_type,
                     retention_class,provider_egress_class,redaction_metadata,created_commit_seq,sensitivity_class
                 )
                 SELECT 'support-'||i,'support-object-'||i,'support-'||i,'d',1,'text/plain','canonical',
                        'remote_allowed',X'',{commit_seq},'normal'
                 FROM n;
                 WITH RECURSIVE n(i) AS (SELECT 1 WHERE {support}>0 UNION ALL SELECT i+1 FROM n WHERE i<{support})
                 INSERT INTO decision_events(
                     decision_id,event_ordinal,commit_seq,event_kind,event_payload,evidence_id,recorded_at
                 )
                 SELECT 'decision-one',i,{commit_seq},'{SUPPORT_EVENT_KIND}',X'','support-'||i,1
                 FROM n;"
            ))
            .unwrap();
        for (prefix, subject, count) in [("own", "'one'", own), ("lineage", "NULL", lineage)] {
            connection
                .execute_batch(&format!(
                    "WITH RECURSIVE n(i) AS (SELECT 1 WHERE {count}>0 UNION ALL SELECT i+1 FROM n WHERE i<{count})
                     INSERT INTO admission_decisions(
                         admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                         source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                         outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                     )
                     SELECT '{prefix}-'||i,{subject},'fixture','src/one',1,'explicit_user','user_explicit',
                            'other','verified','verified','active','automatic','admit','normal',1,'fixture',
                            {commit_seq},1
                     FROM n;"
                ))
                .unwrap();
        }
        drop(connection);
        let store = KernelStore::open(directory.path()).unwrap();
        let ids = serde_json::to_string(&["one"]).unwrap();
        let (_, steps) = store
            .read_snapshot(commit_seq, |tx, _| {
                // The first read warms the query path before VM-step counting begins.
                assert_eq!(served_classes(tx, commit_seq, &ids, None)?.len(), 1);
                let steps = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let counter = std::sync::Arc::clone(&steps);
                tx.progress_handler(
                    1,
                    Some(move || {
                        counter.fetch_add(1, Ordering::Relaxed);
                        false
                    }),
                )
                .map_err(map_sqlite)?;
                let read = served_classes(tx, commit_seq, &ids, None);
                tx.progress_handler(0, None::<fn() -> bool>)
                    .map_err(map_sqlite)?;
                assert_eq!(read?.len(), 1);
                Ok(steps.load(Ordering::Relaxed))
            })
            .unwrap();
        steps
    }

    #[test]
    fn lineage_history_cost_does_not_scale_with_own_history() {
        let lineage_cost =
            |own: usize| served_read_steps(own, 200, 0) - served_read_steps(own, 0, 0);
        let short = lineage_cost(0);
        let long = lineage_cost(40);
        assert!(
            long <= 2 * short,
            "200 lineage rows cost {short} VM steps beside one own row and {long} beside 41"
        );
    }

    #[test]
    fn support_citation_cost_does_not_scale_with_own_history() {
        let support_cost =
            |own: usize| served_read_steps(own, 0, 200) - served_read_steps(own, 0, 0);
        let short = support_cost(0);
        let long = support_cost(40);
        assert!(short > 0, "the support citations were never read");
        assert!(
            long <= 2 * short,
            "200 support citations cost {short} VM steps beside one own row and {long} beside 41"
        );
    }

    /// One of the two commits of the chunk cost store.
    #[derive(Clone, Copy, PartialEq)]
    enum Commit {
        First,
        Newest,
    }

    /// VM steps and rows of one chunk read over a store of two commits: the first holds the seed decision, the
    /// newest holds one decision, and `extra` admitted objects sit in the commit `extra_in` names. The chunk
    /// follows the start of the commit `after` names, or starts at the newest row.
    fn chunk_read_steps(
        (extra, extra_in): (usize, Commit),
        min_rows: usize,
        after: Option<Commit>,
    ) -> (usize, usize) {
        let directory = tempfile::tempdir().unwrap();
        let (store, first_commit) = store_with_one_decision(directory.path());
        let newest_commit = store
            .commit(
                crate::CommitIntent {
                    producer: "served-fold-test".to_string(),
                    operation_key: "newest".to_string(),
                    request_digest: "b".repeat(64),
                    actor: "test".to_string(),
                    cause: "proof".to_string(),
                },
                |envelope| {
                    envelope.insert_decision(crate::DecisionSpec {
                        decision_id: "decision-two".to_string(),
                        object_id: "two".to_string(),
                        domain_id: "memory".to_string(),
                        proposition_id: None,
                        scope_id: None,
                        anchor_id: None,
                        evidence_id: None,
                        decision_kind: "adr_accepted".to_string(),
                        payload: crate::DecisionPayload {
                            summary: "two".to_string(),
                            rationale: "two".to_string(),
                        },
                        source_kind: "fixture".to_string(),
                        source_id: "src/two".to_string(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.record_admission(AdmissionRequest {
                        candidate_id: None,
                        subject_object_id: Some("two".to_string()),
                        source_class: Some(SourceClass::ExplicitUser),
                        taint_class: Some(TaintClass::UserExplicit),
                        event: AdmissionEvent {
                            kind: EventKind::AcceptedAdr,
                            trigger_object_id: None,
                            approval_object_id: None,
                            evidence_id: None,
                            reason: "fixture".to_string(),
                        },
                    })?;
                    Ok(String::new())
                },
            )
            .unwrap()
            .commit_seq;
        drop(store);
        let seq = |commit: Commit| match commit {
            Commit::First => first_commit,
            Commit::Newest => newest_commit,
        };
        let extra_commit = seq(extra_in);
        let connection =
            rusqlite::Connection::open(directory.path().join("kernel.sqlite")).unwrap();
        connection
            .execute_batch(&format!(
                "WITH RECURSIVE n(i) AS (SELECT 1 WHERE {extra}>0 UNION ALL SELECT i+1 FROM n WHERE i<{extra})
                 INSERT INTO object_registry(
                     object_id,object_kind,domain_id,source_kind,source_id,source_revision,
                     created_commit_seq,sensitivity_class
                 )
                 SELECT 'extra-'||i,'evidence','memory','fixture','src/extra-'||i,1,{extra_commit},'normal'
                 FROM n;
                 WITH RECURSIVE n(i) AS (SELECT 1 WHERE {extra}>0 UNION ALL SELECT i+1 FROM n WHERE i<{extra})
                 INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,source_revision,
                     source_class,taint_class,event_kind,maturity,effective_maturity,disposition,visibility,
                     outcome,sensitivity_class,policy_revision,reason,commit_seq,decided_at
                 )
                 SELECT 'extra-admission-'||i,'extra-'||i,'fixture','src/extra-'||i,1,'explicit_user',
                        'user_explicit','other','verified','verified','active','automatic','admit','normal',1,
                        'fixture',{extra_commit},1
                 FROM n;"
            ))
            .unwrap();
        drop(connection);
        let store = KernelStore::open(directory.path()).unwrap();
        let after = after.map(|commit| ServingPosition {
            created_commit_seq: seq(commit),
            object_id: "",
        });
        let read = |tx: &Transaction<'_>| {
            served_chunk(
                tx,
                Surface::ExplicitSearch,
                newest_commit,
                after,
                min_rows,
                u64::MAX,
                ChunkScope::Walk(None),
            )
        };
        let (_, measured) = store
            .read_snapshot(newest_commit, |tx, _| {
                // The first read warms the query path before VM-step counting begins.
                read(tx)?;
                let steps = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let counter = std::sync::Arc::clone(&steps);
                tx.progress_handler(
                    1,
                    Some(move || {
                        counter.fetch_add(1, Ordering::Relaxed);
                        false
                    }),
                )
                .map_err(map_sqlite)?;
                let chunk = read(tx);
                tx.progress_handler(0, None::<fn() -> bool>)
                    .map_err(map_sqlite)?;
                let (rows, _) = chunk?;
                Ok((steps.load(Ordering::Relaxed), rows.len()))
            })
            .unwrap();
        measured
    }

    /// A chunk that its newest commit fills stops at that commit's end: the objects of older commits add no work
    /// to it, while a chunk that asks for every row reads them all.
    #[test]
    fn a_chunk_the_newest_commit_fills_does_not_read_the_older_commits() {
        let (alone, alone_rows) = chunk_read_steps((0, Commit::First), 1, None);
        let (beside_older, rows) = chunk_read_steps((400, Commit::First), 1, None);
        assert_eq!((alone_rows, rows), (1, 1));
        assert!(
            beside_older <= 2 * alone,
            "one row cost {alone} VM steps alone and {beside_older} beside 400 older objects"
        );
        let (every_row, rows) = chunk_read_steps((400, Commit::First), usize::MAX, None);
        assert_eq!(rows, 402);
        assert!(
            every_row >= 20 * beside_older,
            "402 rows cost {every_row} VM steps and the first row alone {beside_older}"
        );
    }

    /// A chunk after a position starts its read at that position's commit: the objects of newer commits add no
    /// work to it, while a chunk from the start reads them.
    #[test]
    fn a_chunk_after_a_position_does_not_read_the_newer_commits() {
        let first = Some(Commit::First);
        let (alone, alone_rows) = chunk_read_steps((0, Commit::Newest), usize::MAX, first);
        let (below_newer, rows) = chunk_read_steps((400, Commit::Newest), usize::MAX, first);
        assert_eq!(alone_rows, rows);
        assert!(rows >= 1, "the first commit serves its seed decision");
        assert!(
            below_newer <= 2 * alone,
            "the first commit cost {alone} VM steps alone and {below_newer} below 400 newer objects"
        );
        let (from_start, all) = chunk_read_steps((400, Commit::Newest), usize::MAX, None);
        assert_eq!(all, rows + 401);
        assert!(
            from_start >= 20 * below_newer,
            "the whole surface cost {from_start} VM steps and the first commit {below_newer}"
        );
    }

    /// The page statement takes its commit order from the registry's commit index: the outer loop searches
    /// `idx_objects_known_as_of`, and the statement's own `ORDER BY` adds no sorter, so a reader that stops
    /// early leaves the older commits unread.
    #[test]
    fn the_page_statement_reads_the_commit_index_in_commit_order() {
        let directory = tempfile::tempdir().unwrap();
        KernelStore::open(directory.path()).unwrap();
        let connection = rusqlite::Connection::open_with_flags(
            directory.path().join("kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let mut statement = connection
            .prepare(&format!(
                "EXPLAIN QUERY PLAN {}",
                served_classes_sql(ServedSelection::Page(0))
            ))
            .unwrap();
        let plan = statement
            .query_map(
                rusqlite::named_params! {
                    ":governing_as_of": 1_i64,
                    ":created_at_or_before": 1_i64,
                    ":scope_dimension": Option::<&str>::None,
                    ":scope_value": Option::<&str>::None,
                },
                |row| Ok((row.get::<_, i64>(1)?, row.get::<_, String>(3)?)),
            )
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        let outer: Vec<&str> = plan
            .iter()
            .filter(|(parent, _)| *parent == 0)
            .map(|(_, step)| step.as_str())
            .collect();
        assert!(
            outer[0]
                .starts_with("SEARCH o USING INDEX idx_objects_known_as_of (created_commit_seq<?)"),
            "expected the commit index as the outer loop, planner chose: {outer:?}"
        );
        assert!(
            !outer.iter().any(|step| step.contains("ORDER BY")),
            "the statement's order must come from the index: {outer:?}"
        );
    }

    /// Named object lookups must seek the append-only registry; a scan grows with every registered object.
    #[test]
    fn served_classes_for_named_ids_seek_the_registry() {
        let directory = tempfile::tempdir().unwrap();
        KernelStore::open(directory.path()).unwrap();
        let connection = rusqlite::Connection::open_with_flags(
            directory.path().join("kernel.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        let mut statement = connection
            .prepare(&format!(
                "EXPLAIN QUERY PLAN {}",
                served_classes_sql(ServedSelection::Named(""))
            ))
            .unwrap();
        let plan = statement
            .query_map(
                rusqlite::named_params! {
                    ":governing_as_of": 1_i64,
                    ":ids": r#"["object"]"#,
                    ":scope_dimension": Option::<&str>::None,
                    ":scope_value": Option::<&str>::None,
                },
                |row| row.get::<_, String>(3),
            )
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        let registry = plan
            .iter()
            .find(|step| step.contains(" o ") || step.ends_with(" o"))
            .unwrap_or_else(|| panic!("no plan step for object_registry o in {plan:?}"));
        assert!(
            registry.starts_with("SEARCH o USING") && registry.contains("object_id=?"),
            "expected an object_id seek on object_registry, planner chose: {registry}"
        );
    }
}
