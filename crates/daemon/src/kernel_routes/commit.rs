//! `kernel.commit`: one idempotent envelope carrying a typed operation list,
//! checked against the caller's mutation tokens inside the same transaction
//! that applies it.
//!
//! Writes arriving here are classified server-side from `source_kind`; a
//! caller may lower the derived class but never raise it, and the resulting
//! pair must satisfy the kernel's admission rules. Every written row is
//! stamped with the bound project's scope, or with that of the route's
//! principal where the row is that principal's alone, and admitted under the
//! derived classes, so visibility follows the kernel's admission rules rather
//! than anything the caller asserts. Each target a commit names is judged by
//! the route's scope ahead of any other answer about it, and one outside it
//! answers as an id never written does in the same request: `not_found`, but
//! that a new row's evidence and anchor are answered for at the kernel's own
//! check of them, behind its other checks of the row.
//!
//! # Disputes
//!
//! A `disposition` operation whose `event` is `mark_disputed` or `contradict`
//! cites evidence through one or both optional fields:
//!
//! - `evidence_id`: a Kernel evidence id. It is accepted when its
//!   `evidence_meta` row is live at the committing snapshot and a live
//!   decision, observation, decision event (through its decision), or asserted
//!   edge whose scope names the bound project cites it. The check and the
//!   admission write share the commit's writer transaction. The id is stored
//!   on the admission row's `evidence_id`.
//! - `evidence_ref`: `{ "path": <string>, "git_object_id": <string> }`. The
//!   object id is 40 or 64 lowercase hex bytes; the path is a relative
//!   repository path of at most 1024 bytes that passes the daemon's
//!   confined-path check and holds no secret-scanner detection. The route
//!   stores the bytes it received and does not look the object up in the
//!   repository.
//!
//! A dispute's admission row carries a structured `reason`, the
//! [`DisputeReason`] grammar: one ASCII line of `;`-separated `key=value`
//! pairs in the fixed order
//! `v=1;op=kernel.commit;event=<event>;reporter_taint=<taint>;evidence_id=<pct>;path=<pct>;oid=<hex>`,
//! absent fields omitted, at most 4096 bytes. Values are percent-encoded: RFC
//! 3986 unreserved bytes (`A-Z a-z 0-9 - . _ ~`) stand for themselves and every
//! other byte is `%` and two uppercase hex digits. A value is accepted only
//! when decoding it a second time yields the same string, so a stored value has
//! one reading, and [`DisputeReason::parse`] reads back exactly what
//! [`DisputeReason::render`] wrote. `reporter_taint` is the taint class derived from
//! `source_kind` and lowered only by an asserted class at or below it; the
//! row's own class columns keep the subject's prior classes. Every other
//! event takes neither field and records the constant reason
//! `kernel.commit`. The commit-log row carries the caller's `actor` and
//! `cause`.
//!
//! Refusals: a dispute with neither field, an empty value, a malformed reference, evidence on another
//! event, a capped or secret-bearing reason, or a reserved id for a new row answers
//! `invalid_input`; a nonexistent, retired, uncited, or foreign-cited evidence id answers `not_found`; an
//! asserted class above the derivation answers `class_over_declared`; a Kernel admission refusal, a
//! reporter taint other than `user_inferred` on a decision the user stated or approved or, from a
//! route that names a principal, on any decision kept for the project, or a route of another harness
//! than `cli` whose memory is off, but to a commit of `mark_stale`, `explicit_reject` and `quarantine` alone
//! that names no approval, answers `admission_policy`; an identity reused with different bytes answers
//! `operation_key_reused`, and so does, with any bytes, the identity of a commit that wrote a decision whose text was
//! erased since, because a replay would confirm a guess of that text; and any commit but the user's own mark and an
//! erase, while the newest committed window of the session holds a transient result that no message answers,
//! `unsupported_retention`, whatever it holds. Each refusal writes nothing, and a preview of dispositions answers the
//! same name its commit would. That last refusal and the one of a route whose memory is off come ahead of the receipt
//! lookup. Behind it, an `insert_decision` without `principal_only: false` in a session that other principals' routes
//! alone served answers `principal_mismatch`.
//! On a route of an archived project every harness, `cli` too, is refused with `admission_policy`, but for the
//! operator's orders from `cli`: an erase of a record or of the project, and an `archive_project`.
//! `admission_policy` also answers a replace and a retirement of a decision the user stated or
//! approved and, from a route that names a principal, of one kept for the project whose lineage is
//! not the memory tool's.
//!
//! This route is the validator for plugin-written disputes. Other callers of
//! `Envelope::record_admission` (the memory classifier, review acceptance,
//! harness sources, Kernel tests) write any `evidence_id` the Kernel's
//! foreign key accepts, and the `v=1` prefix marks the rows this route wrote.
//! A citation records that the evidence was live at filing and holds no
//! retention: a reader checks the evidence row's invalidation. A dispute on
//! a decision that bears authority demotes its dependents in the same commit
//! and copies the `reason` onto their `approval_revoked` rows; the preview
//! reports the subject's visibility only.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use context_core::canonical_json::is_lower_hex;
use host_runtime::RouteHandle;
use kernel::source_identity::identity_digest;
use kernel::{
    AdmissionEvent, AdmissionRequest, CommitIntent, CommitReceipt, DecisionAttribution,
    DecisionPayload, DecisionSpec, Disposition, DisputeReporter, DomainSpec, Envelope, EventKind,
    KernelError, KernelStore, ObjectState, ObservationDependencySpec, ObservationPayload,
    ObservationSpec, Outcome, Preview, PriorDecision, ScopeSpec, Sensitivity, ServedRow,
    SourceClass, Surface, SurfaceVisibility, TaintClass, TokenCheck, TokenConflict, VisibilityRow,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::dispute::{self, DisputeReason, EvidenceRef};
use super::project::{IntentRequest, ProjectBinding, ScopeFilter};
use super::reference::{self, Refer, Retire};
use super::{
    ConflictReason, InvalidReason, KernelOutcome, blocking, kernel_response, state_only, write_unit,
};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;
use crate::memory_reviewer::lifecycle;
use crate::request_budget::{RequestBudget, SharedBudget};
use crate::transform_unit::UnitRunner;

const OPERATION: &str = "kernel.commit";
/// Namespace of this route's receipts within a project.
const RECEIPT_FAMILY: &str = "commit";
/// Namespace of the receipts of the operator's operations, an erase of a record or of a project and an archive: steps
/// behind the commit act on what the request names, or on the project, so no receipt of another operation may answer it.
/// The daemon's own commits behind them, a project's batches and its archives, have namespaces of their own.
const OPERATOR_FAMILY: &str = "erase";
pub(super) const DEFAULT_DEADLINE: Duration = Duration::from_secs(5);
const MAX_DEADLINE: Duration = Duration::from_secs(30);
/// The whole envelope runs inside one exclusive-writer transaction. `deadline_ms` bounds
/// admission, including the blocking queue and SQLite's lock wait, not the admitted work;
/// the operation count bounds that work, but for an erase, which rewrites each revision of
/// its record. The erase of a project takes its rows in further commits, and starts none
/// behind the deadline.
const MAX_OPERATIONS: usize = 256;
/// Each token is one registry lookup inside the same writer transaction.
const MAX_TOKENS: usize = 1024;
/// Dependencies are summed across every observation in the request, since
/// each one is validated and inserted inside the same writer transaction.
pub const MAX_DEPENDENCIES: usize = 1024;
/// The longest `operator_id` of an erase, an archive or a restore, in bytes.
pub const MAX_OPERATOR_ID_BYTES: usize = 512;
/// Reason recorded on the admission decision of every route-written object.
const ADMISSION_REASON: &str = "kernel.commit";
const CAPTURE_ADMISSION_REASON: &str = "memory_capture";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CommitRequest {
    intent: IntentRequest,
    #[serde(default)]
    tokens: Vec<TokenRequest>,
    operations: Vec<Operation>,
    source_kind: String,
    #[serde(default)]
    asserted_source_class: Option<String>,
    #[serde(default)]
    asserted_taint_class: Option<String>,
    #[serde(default)]
    deadline_ms: Option<u64>,
    /// The caller could not compare the inserts with every memory of the project, so a later pass owes them that
    /// ([`crate::memory_reviewer::lifecycle::UNCOMPARED`]). It stands beside the operations, so that it is no part of
    /// their digest: a commit sent again can say another thing and is the same one.
    #[serde(default)]
    uncompared: bool,
    /// Judges each disposition operation without writing: no commit-log row,
    /// no receipt, and no token check, so the intent is parsed but never
    /// recorded. One insert alone is answered with its summary as the store would hold it. Refused for every other
    /// operation kind.
    #[serde(default)]
    preview: bool,
}

impl CommitRequest {
    /// Whether the model's words can stand in the commit. The user's own mark is a disposition under the source kind
    /// `user`, and an erase takes words away. Every other commit is taken for a write of the memory tool, a dispute with
    /// the path that it cites among them, also where a revised memory gives it another source kind.
    fn is_the_models_own(&self) -> bool {
        let is_disposition = |operation: &Operation| operation.disposition().is_some();
        let is_mark = self.source_kind == "user"
            && !self.operations.is_empty()
            && self.operations.iter().all(is_disposition);
        let is_erase = matches!(
            &*self.operations,
            [only] if matches!(only.order(), Some((Order::EraseRecord(_) | Order::EraseProject, _)))
        );
        !is_mark && !is_erase
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TokenRequest {
    object_id: String,
    known_as_of: i64,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Operation {
    InsertDecision {
        spec: DecisionRequest,
    },
    SupersedeDecision {
        replaced_object_id: String,
        spec: DecisionRequest,
    },
    RetireDecision {
        object_id: String,
    },
    /// Overwrites the text of the record `object_id` names in every revision; it stands alone in its commit.
    EraseDecision {
        object_id: String,
        operator_id: String,
    },
    /// Overwrites the text of every record of the bound project; it stands alone in its commit, which changes no row.
    EraseProject {
        operator_id: String,
    },
    /// Archives the bound project, or ends its archive; it stands alone in its commit, which changes no row.
    ArchiveProject {
        operator_id: String,
        archived: bool,
    },
    /// Keeps a host's pointer to a record of its own for the route's principal; it stands alone in its commit.
    ReferReference(Refer),
    /// Overwrites the reference that stands under a key; it stands alone in its commit.
    RetireReference(Retire),
    InsertObservation {
        spec: ObservationRequest,
    },
    /// Records an admission event on an existing decision in the bound project;
    /// the kernel's fixed event table decides the resulting disposition, and a
    /// transition toward a less restrictive disposition needs a valid approval.
    Disposition {
        object_id: String,
        event: DispositionEvent,
        #[serde(default)]
        approval_object_id: Option<String>,
        /// A Kernel evidence id the dispute cites; `mark_disputed` and
        /// `contradict` only.
        #[serde(default)]
        evidence_id: Option<String>,
        /// A repository file the dispute cites; `mark_disputed` and
        /// `contradict` only.
        #[serde(default)]
        evidence_ref: Option<EvidenceRef>,
        /// The admission row's `reason`, composed by the handler before any
        /// transaction runs.
        #[serde(skip)]
        reason: String,
    },
}

/// One disposition operation as the preview and the commit judge it.
#[derive(Clone, Copy)]
struct DispositionArgs<'a> {
    object_id: &'a str,
    event: DispositionEvent,
    approval_object_id: Option<&'a str>,
    evidence_id: Option<&'a str>,
    evidence_ref: Option<&'a EvidenceRef>,
    reason: &'a str,
}

/// What an operator orders. It stands alone in its commit, and is taken for an archived project too.
enum Order<'a> {
    EraseRecord(&'a str),
    EraseProject,
    SetArchived(bool),
}

impl Operation {
    /// The one reading of which operations are the operator's, each with the operator's id. A new operation has to be
    /// placed here.
    fn order(&self) -> Option<(Order<'_>, &str)> {
        match self {
            Self::EraseDecision {
                object_id,
                operator_id,
            } => Some((Order::EraseRecord(object_id), operator_id)),
            Self::EraseProject { operator_id } => Some((Order::EraseProject, operator_id)),
            Self::ArchiveProject {
                operator_id,
                archived,
            } => Some((Order::SetArchived(*archived), operator_id)),
            Self::InsertDecision { .. }
            | Self::SupersedeDecision { .. }
            | Self::RetireDecision { .. }
            | Self::ReferReference(_)
            | Self::RetireReference(_)
            | Self::InsertObservation { .. }
            | Self::Disposition { .. } => None,
        }
    }

    fn disposition(&self) -> Option<DispositionArgs<'_>> {
        match self {
            Self::Disposition {
                object_id,
                event,
                approval_object_id,
                evidence_id,
                evidence_ref,
                reason,
            } => Some(DispositionArgs {
                object_id,
                event: *event,
                approval_object_id: approval_object_id.as_deref(),
                evidence_id: evidence_id.as_deref(),
                evidence_ref: evidence_ref.as_ref(),
                reason,
            }),
            _ => None,
        }
    }

    /// Composes a disposition's `reason`: the structured dispute reason for
    /// `mark_disputed` and `contradict`, the constant route reason for every
    /// other event. A dispute without valid evidence, or evidence on another
    /// event, is `InvalidInput`.
    fn compose_reason(&mut self, reporter_taint: TaintClass) -> Result<(), InvalidReason> {
        let Self::Disposition {
            event,
            evidence_id,
            evidence_ref,
            reason,
            ..
        } = self
        else {
            return Ok(());
        };
        *reason = if dispute::is_dispute(event.kind()) {
            DisputeReason::validated(
                event.kind(),
                reporter_taint,
                evidence_id.as_deref(),
                evidence_ref.as_ref(),
            )?
        } else if evidence_id.is_some() || evidence_ref.is_some() {
            return Err(InvalidReason::InvalidInput);
        } else {
            ADMISSION_REASON.to_string()
        };
        Ok(())
    }
}

/// The event kinds a host command may name; each is a disposition transition,
/// never a maturity promotion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum DispositionEvent {
    MarkStale,
    MarkDisputed,
    ExplicitReject,
    Contradict,
    Quarantine,
}

impl DispositionEvent {
    const fn kind(self) -> EventKind {
        match self {
            Self::MarkStale => EventKind::MarkStale,
            Self::MarkDisputed => EventKind::MarkDisputed,
            Self::ExplicitReject => EventKind::ExplicitReject,
            Self::Contradict => EventKind::Contradict,
            Self::Quarantine => EventKind::Quarantine,
        }
    }
}

/// A decision as the wire carries it: `source_kind` comes from the request
/// and `scope_id` from the binding, so neither is accepted per row.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct DecisionRequest {
    decision_id: String,
    object_id: String,
    domain_id: String,
    #[serde(default)]
    proposition_id: Option<String>,
    #[serde(default)]
    anchor_id: Option<String>,
    #[serde(default)]
    evidence_id: Option<String>,
    decision_kind: String,
    payload: DecisionPayload,
    source_id: String,
    source_revision: i64,
    #[serde(default)]
    sensitivity: Option<Sensitivity>,
    /// Whether the route's principal alone reads the row. It then stands under the principal's scope and applies to
    /// that principal; on a route that names none it is invalid input. A successor names it as its predecessor did,
    /// since the kernel takes no successor under another scope. An absent member is `false`, but an insert in a
    /// session of other principals has to state it ([`CommitPlan::goes_by_another`]).
    #[serde(default, deserialize_with = "stated")]
    principal_only: Option<bool>,
}

/// A boolean that is there, so that `null` is refused and an absent one stays `None`.
fn stated<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<bool>, D::Error> {
    bool::deserialize(deserializer).map(Some)
}

impl DecisionRequest {
    fn into_spec(self, source_kind: &str, scope_id: &str) -> DecisionSpec {
        DecisionSpec {
            decision_id: self.decision_id,
            object_id: self.object_id,
            domain_id: self.domain_id,
            proposition_id: self.proposition_id,
            scope_id: Some(scope_id.to_string()),
            anchor_id: self.anchor_id,
            evidence_id: self.evidence_id,
            decision_kind: self.decision_kind,
            payload: self.payload,
            source_kind: source_kind.to_string(),
            source_id: self.source_id,
            source_revision: self.source_revision,
            sensitivity: self.sensitivity.unwrap_or(Sensitivity::Normal),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ObservationRequest {
    observation_id: String,
    object_id: String,
    domain_id: String,
    #[serde(default)]
    proposition_id: Option<String>,
    #[serde(default)]
    anchor_id: Option<String>,
    #[serde(default)]
    evidence_id: Option<String>,
    observation_kind: String,
    payload: ObservationPayload,
    observed_at: i64,
    #[serde(default)]
    dependencies: Vec<DependencyRequest>,
    source_id: String,
    source_revision: i64,
    #[serde(default)]
    sensitivity: Option<Sensitivity>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct DependencyRequest {
    dependency_object_id: String,
    dependency_kind: String,
    #[serde(default)]
    dependency_payload: Option<String>,
}

impl ObservationRequest {
    fn into_spec(self, source_kind: &str, scope_id: &str) -> ObservationSpec {
        ObservationSpec {
            observation_id: self.observation_id,
            object_id: self.object_id,
            domain_id: self.domain_id,
            proposition_id: self.proposition_id,
            scope_id: Some(scope_id.to_string()),
            anchor_id: self.anchor_id,
            evidence_id: self.evidence_id,
            observation_kind: self.observation_kind,
            payload: self.payload,
            observed_at: self.observed_at,
            dependencies: self
                .dependencies
                .into_iter()
                .map(|dependency| ObservationDependencySpec {
                    dependency_object_id: dependency.dependency_object_id,
                    dependency_kind: dependency.dependency_kind,
                    dependency_payload: dependency.dependency_payload,
                })
                .collect(),
            source_kind: source_kind.to_string(),
            source_id: self.source_id,
            source_revision: self.source_revision,
            sensitivity: self.sensitivity.unwrap_or(Sensitivity::Normal),
        }
    }
}

/// The closed table from a plugin route's `source_kind` to admission classes.
/// Everything a plugin relays is model output about something, so the source
/// class is always `ModelInference`; the taint class records what it is about.
pub(crate) fn derive_classes(source_kind: &str) -> Option<(SourceClass, TaintClass)> {
    match source_kind {
        "assistant" | "model" => {
            Some((SourceClass::ModelInference, TaintClass::AssistantInference))
        }
        "memory_classifier" => Some((
            SourceClass::ModelInference,
            TaintClass::MemoryClassifierInference,
        )),
        "user" => Some((SourceClass::ModelInference, TaintClass::UserInferred)),
        _ => None,
    }
}

/// Lower is more trusted.
const fn source_rank(class: SourceClass) -> u8 {
    match class {
        SourceClass::ExplicitUser => 0,
        SourceClass::TrustedLocalCode => 1,
        SourceClass::TrustedToolResult => 2,
        SourceClass::UntrustedRepoText => 3,
        SourceClass::UntrustedWeb => 4,
        SourceClass::ModelInference => 5,
    }
}

/// Lower is more trusted.
const fn taint_rank(class: TaintClass) -> u8 {
    match class {
        TaintClass::UserExplicit => 0,
        TaintClass::CurrentCode | TaintClass::CurrentTest | TaintClass::CurrentConfig => 1,
        TaintClass::UserInferred => 2,
        TaintClass::RepoUntrustedText | TaintClass::ToolUntrustedOutput => 3,
        TaintClass::AssistantInference | TaintClass::MemoryClassifierInference => 4,
        TaintClass::Personal | TaintClass::Unclassifiable => 5,
    }
}

/// The classes a write is admitted under: the derived pair, lowered to any
/// asserted class that ranks at or below it. An assertion above the derived
/// class is refused rather than clamped so the caller learns its claim was not
/// accepted. A pair forbidden by the kernel's admission table is malformed
/// input.
pub(crate) fn resolve_classes(
    source_kind: &str,
    asserted_source: Option<&str>,
    asserted_taint: Option<&str>,
) -> Result<(SourceClass, TaintClass), InvalidReason> {
    let (derived_source, derived_taint) =
        derive_classes(source_kind).ok_or(InvalidReason::InvalidInput)?;
    let source = match asserted_source {
        None => derived_source,
        Some(asserted) => {
            let asserted =
                SourceClass::try_from(asserted).map_err(|_| InvalidReason::InvalidInput)?;
            if source_rank(asserted) < source_rank(derived_source) {
                return Err(InvalidReason::ClassOverDeclared);
            }
            asserted
        }
    };
    let taint = match asserted_taint {
        None => derived_taint,
        Some(asserted) => {
            let asserted =
                TaintClass::try_from(asserted).map_err(|_| InvalidReason::InvalidInput)?;
            if taint_rank(asserted) < taint_rank(derived_taint) {
                return Err(InvalidReason::ClassOverDeclared);
            }
            asserted
        }
    };
    if !source.allows(taint) {
        return Err(InvalidReason::InvalidInput);
    }
    Ok((source, taint))
}

struct CommitPlan {
    intent: CommitIntent,
    tokens: Vec<TokenRequest>,
    operations: Vec<Operation>,
    source_kind: String,
    classes: (SourceClass, TaintClass),
    project: ProjectBinding,
    /// Whether the commit holds an insert that does not say that its row is the project's, in a session that other
    /// principals' routes alone served ([`HandlerCore::is_anothers`]). What one of them had the agent keep can be asked
    /// for again there, and the route's own reader, a person or the whole project, is not hers.
    goes_by_another: bool,
    /// [`CommitRequest::uncompared`].
    uncompared: bool,
    deadline: Duration,
    /// The caller as a dispute row records it: the derived classes and the
    /// reporting session, which names the serving record the row links. Each
    /// dispute adds its own payload.
    reporter: DisputeReporter,
}

pub(crate) enum CommitFailure {
    Kernel(KernelError),
    Token(TokenConflict),
    OperationKeyReused,
    /// A storage constraint (a duplicate `object_id` or `decision_id`, a
    /// broken reference) rejected a write inside the envelope.
    StorageConstraint,
    /// A successor's revision did not advance past its predecessor's.
    RevisionNotAdvanced,
    /// The store holds a scope under this project's reserved id whose terms
    /// name a different project.
    ScopeReserved,
    /// An insert in a session of other principals does not say that its row is the project's.
    PrincipalMismatch,
}

impl From<CommitFailure> for KernelOutcome {
    fn from(failure: CommitFailure) -> Self {
        match failure {
            CommitFailure::Kernel(error) => Self::from(error),
            CommitFailure::Token(TokenConflict::Advanced) => {
                Self::conflict(ConflictReason::KnownAsOfAdvanced)
            }
            CommitFailure::Token(TokenConflict::Retracted) => {
                Self::conflict(ConflictReason::Retracted)
            }
            CommitFailure::Token(TokenConflict::Superseded) => {
                Self::conflict(ConflictReason::Superseded)
            }
            CommitFailure::OperationKeyReused => Self::invalid(InvalidReason::OperationKeyReused),
            CommitFailure::StorageConstraint => Self::invalid(InvalidReason::AlreadyExists),
            CommitFailure::RevisionNotAdvanced => Self::invalid(InvalidReason::RevisionNotAdvanced),
            CommitFailure::ScopeReserved => Self::invalid(InvalidReason::ScopeReserved),
            CommitFailure::PrincipalMismatch => Self::invalid(InvalidReason::PrincipalMismatch),
        }
    }
}

/// The receipt's result payload; a replay reads it back from the receipt.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct CommitResult {
    /// Every object the envelope wrote or re-pointed; each becomes a token.
    touched: Vec<String>,
    /// Each id identifies a survivor whose replacement spec names an existing
    /// live decision. The kernel discards that spec's content and only
    /// re-points the predecessor, leaving the survivor's row unchanged.
    merged: Vec<String>,
    /// One entry per disposition operation, in request order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    dispositions: Vec<DispositionResult>,
    /// What stands behind an operation on a host's reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    reference: Option<reference::Answer>,
}

/// What one disposition operation did. `outcome` is the kernel's command
/// result and `disposition` the resulting state, both in the kernel's wire
/// spelling. `denied` is true when the event asked for a disposition the
/// subject did not take: a relaxation without a valid approval, which the
/// kernel records under the same `deny` outcome an admitted tightening gets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct DispositionResult {
    object_id: String,
    event: DispositionEvent,
    outcome: String,
    previous_disposition: String,
    disposition: String,
    denied: bool,
}

/// One `SurfaceVisibility` per `Surface`, in `Surface::ALL` order, so
/// serialization and `changes_to` read aligned positions of one list.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SurfaceVisibilities(Vec<SurfaceVisibility>);

impl SurfaceVisibilities {
    fn of(visibility: impl Fn(Surface) -> SurfaceVisibility) -> Self {
        Self(
            Surface::ALL
                .iter()
                .map(|surface| visibility(*surface))
                .collect(),
        )
    }

    /// Whether a surface serving the object now would show `projected`'s
    /// verdict instead; a hidden surface changing is not a visible change.
    fn changes_to(&self, projected: &Self) -> bool {
        self.0
            .iter()
            .zip(&projected.0)
            .any(|(now, next)| *now != SurfaceVisibility::Hidden && now != next)
    }
}

impl Serialize for SurfaceVisibilities {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (surface, visibility) in Surface::ALL.iter().zip(&self.0) {
            map.serialize_entry(surface.as_str(), visibility.as_str())?;
        }
        map.end()
    }
}

/// What one disposition operation would do, judged at the tip without writing.
/// `visibility_changes` is true when a surface that serves the object now
/// (`visible` or `labeled`) would show a different verdict afterwards; a
/// hidden surface staying hidden, or a surface newly hiding nothing it served,
/// changes nothing a user sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct DispositionPreview {
    #[serde(flatten)]
    result: DispositionResult,
    current: SurfaceVisibilities,
    projected: SurfaceVisibilities,
    visibility_changes: bool,
}

impl CommitResult {
    fn normalize(&mut self) {
        self.touched.sort();
        self.touched.dedup();
        self.merged.sort();
        self.merged.dedup();
    }
}

pub(crate) fn admit(
    envelope: &mut Envelope<'_>,
    object_id: &str,
    classes: (SourceClass, TaintClass),
) -> Result<Outcome, KernelError> {
    record(
        envelope,
        object_id,
        classes,
        EventKind::Other,
        None,
        ADMISSION_REASON,
    )
}

pub(crate) fn admit_capture(
    envelope: &mut Envelope<'_>,
    object_id: &str,
    approval: Option<&str>,
) -> Result<Outcome, KernelError> {
    let kind = if approval.is_some() {
        EventKind::Approve
    } else {
        EventKind::Other
    };
    record(
        envelope,
        object_id,
        (SourceClass::ModelInference, TaintClass::AssistantInference),
        kind,
        approval,
        CAPTURE_ADMISSION_REASON,
    )
}

pub(crate) fn accept_statement(
    envelope: &mut Envelope<'_>,
    object_id: &str,
) -> Result<Outcome, KernelError> {
    record(
        envelope,
        object_id,
        (SourceClass::ExplicitUser, TaintClass::UserExplicit),
        EventKind::AcceptedAdr,
        None,
        CAPTURE_ADMISSION_REASON,
    )
}

fn record(
    envelope: &mut Envelope<'_>,
    object_id: &str,
    (source_class, taint_class): (SourceClass, TaintClass),
    kind: EventKind,
    approval: Option<&str>,
    reason: &str,
) -> Result<Outcome, KernelError> {
    let decision = envelope.record_admission(AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_string()),
        source_class: Some(source_class),
        taint_class: Some(taint_class),
        event: AdmissionEvent {
            kind,
            trigger_object_id: None,
            approval_object_id: approval.map(str::to_string),
            evidence_id: None,
            reason: reason.to_string(),
        },
    })?;
    Ok(decision.outcome)
}

fn refuse_rewriting_user_authority(
    envelope: &Envelope<'_>,
    object_id: &str,
) -> Result<(), KernelError> {
    if envelope
        .subject_admission(object_id)?
        .is_some_and(|(prior, approval)| {
            prior.source_class == SourceClass::ExplicitUser || approval.is_some()
        })
    {
        return Err(KernelError::AdmissionPolicy);
    }
    Ok(())
}

/// How an operation of a caller changes the row it names.
enum RowChange {
    /// A replace, a fold or a retirement.
    Rewrite,
    /// A mark, by a reporter of this taint.
    Mark(TaintClass),
}

/// Refuses a change of a row that [`ProjectBinding::may_change`] withholds from the route: every reader of the project
/// is served it. Two changes are excepted, a rewrite of a row of the memory tool's own lineage and the person's own
/// mark. The lineage and the taint are a caller's words, so this keeps an agent from a mistake and is no boundary.
fn refuse_changing_the_projects_row(
    project: &ProjectBinding,
    state: &ObjectState,
    change: RowChange,
) -> Result<(), KernelError> {
    let excepted = match change {
        RowChange::Rewrite => {
            state.object.source_id == crate::memory_capture::AGENT_MEMORY_SOURCE_ID
        }
        RowChange::Mark(reporter_taint) => reporter_taint == TaintClass::UserInferred,
    };
    if excepted || project.may_change(state.scope_id.as_deref()) {
        Ok(())
    } else {
        Err(KernelError::AdmissionPolicy)
    }
}

/// The domain every route-materialized project scope belongs to. Scopes are
/// route-owned rows, so they hang off a route-owned domain that callers
/// cannot write into. Scope rows created under an earlier layout keep their
/// domain; the scope check compares terms only.
const PROJECT_SCOPES_DOMAIN_ID: &str = "project-scopes";

/// A caller-named domain; the route-owned one is refused as invalid input.
fn caller_domain(domain_id: &str) -> Result<&str, KernelError> {
    // Capture alone writes the statement domain: a row there approves a
    // captured memory as the user's statement. The daemon alone writes the
    // named-files domain, where a row says the daemon observed a file's
    // use, the block-order domain, where a row is a model's judgement
    // that orders a block's lasting rows, and the host-references domain,
    // whose rows two operations of their own order and overwrite.
    if domain_id == PROJECT_SCOPES_DOMAIN_ID
        || domain_id == crate::memory_capture::STATEMENT_DOMAIN_ID
        || super::is_daemon_record_domain(domain_id)
    {
        return Err(KernelError::InvalidInput);
    }
    Ok(domain_id)
}

/// The object of the bound project that a caller's operation replaces,
/// retires, or marks. An object of another project answers as absent, and a
/// row of the named-files domain, the block-order domain or the
/// host-references domain, which the daemon alone changes, is refused as
/// invalid input.
pub(super) fn caller_target(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
) -> Result<ObjectState, KernelError> {
    let state = scoped_object_state(envelope, filter, object_id)?;
    if super::is_daemon_record_domain(&state.object.domain_id) {
        return Err(KernelError::InvalidInput);
    }
    Ok(state)
}

/// A caller-named source lineage for a new row; a lineage of failure records
/// is refused as invalid input. The daemon's recorder alone starts a row
/// there, under the capture publication gate, and reads the lineage's newest
/// decision as the command's record, so a caller's decision or observation
/// on the lineage would stand in that read. The check runs in the commit's
/// transaction, after the Kernel has answered a retried commit from its
/// stored receipt.
fn caller_lineage(source_id: &str) -> Result<(), KernelError> {
    if crate::memory_capture::is_failure_lineage(source_id) {
        return Err(KernelError::InvalidInput);
    }
    Ok(())
}

/// Materializes the project scope, and the route-owned domain it belongs to,
/// the first time an operation needs it; the checks and the inserts share the
/// envelope's transaction, so two commits for a new project cannot both
/// insert either row.
pub(crate) fn ensure_scope(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    ready: &mut bool,
    domains_ready: &mut HashSet<String>,
    refused: &mut Option<CommitFailure>,
) -> Result<(), KernelError> {
    if !*ready {
        let expected = project.scope_spec(PROJECT_SCOPES_DOMAIN_ID);
        ensure_scope_object(envelope, project, expected, domains_ready, refused)?;
        *ready = true;
    }
    Ok(())
}

/// The scope `expected`, materialized with its domain where the store holds none; a stored one whose terms differ
/// refuses the commit. While the project is archived it answers `Busy`, which has background work keep its source and try
/// again. Every commit that makes the project's scope passes here. One that changes a memory of the project without it, a
/// review's settlement and a verifier's write among them, calls `archive::refuse_write` itself. Three ask nothing: a
/// source that capture publishes, an artifact whose upload ends, and the record of what a session was served.
fn ensure_scope_object(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    expected: ScopeSpec,
    domains_ready: &mut HashSet<String>,
    refused: &mut Option<CommitFailure>,
) -> Result<(), KernelError> {
    super::archive::refuse_write(envelope, project.digest(), KernelError::Busy)?;
    ensure_domain(envelope, PROJECT_SCOPES_DOMAIN_ID, domains_ready)?;
    match envelope.scope_terms(&expected.scope_id)? {
        None => {
            envelope.insert_scope(expected)?;
        }
        Some(terms) if terms == expected.terms => {}
        Some(_) => {
            *refused = Some(CommitFailure::ScopeReserved);
            return Err(KernelError::Conflict);
        }
    }
    Ok(())
}

/// The scope a decision row stands under and what it says of its writer and its reader, all three taken from the
/// route and none from the row: the workspace's scope, or, for a row that the route's principal alone reads, that
/// principal's.
pub(crate) fn decision_scope(
    envelope: &mut Envelope<'_>,
    project: &ProjectBinding,
    principal_only: bool,
    [shared_ready, hers_ready]: &mut [bool; 2],
    domains_ready: &mut HashSet<String>,
    refused: &mut Option<CommitFailure>,
) -> Result<(String, DecisionAttribution), KernelError> {
    let author = project.principal().map(str::to_owned);
    if !principal_only {
        ensure_scope(envelope, project, shared_ready, domains_ready, refused)?;
        let applies_to = None;
        return Ok((
            project.scope_id(),
            DecisionAttribution { author, applies_to },
        ));
    }
    if !*hers_ready {
        let expected = project
            .principal_scope_spec(PROJECT_SCOPES_DOMAIN_ID)
            .ok_or(KernelError::InvalidInput)?;
        ensure_scope_object(envelope, project, expected, domains_ready, refused)?;
        *hers_ready = true;
    }
    let (scope_id, applies_to) = (project.reader_id(), author.clone());
    Ok((scope_id, DecisionAttribution { author, applies_to }))
}

/// The kernel takes a blank evidence or anchor id for one never written, and reads no table for it.
const NEVER_WRITTEN: &str = "";

/// Puts [`NEVER_WRITTEN`] in the place of the evidence and the anchor of a new row that the route may not cite, so
/// the kernel refuses the row as it refuses one that cites an id never written, at the same point among its own
/// checks. An id that the kernel refuses as an identity stays, so that the kernel refuses it. The route may cite no
/// evidence that another project holds, and any other where a live row it reads cites it or no live row with a scope
/// does. It may name an anchor that a live decision or observation it reads names.
fn hide_citations_outside(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    [evidence_id, anchor_id]: [&mut Option<String>; 2],
) -> Result<(), KernelError> {
    let mut elsewhere = false;
    if let Some(id) = evidence_id
        && kernel::is_clean_identity(id)
        && (envelope.evidence_held_elsewhere(id, filter.project())?
            || (!envelope.evidence_cited_in(id, |scope_id| {
                let own = filter.matches_in(envelope, Some(scope_id))?;
                elsewhere |= !own;
                Ok(own)
            })? && elsewhere))
    {
        *id = NEVER_WRITTEN.to_owned();
    }
    if let Some(id) = anchor_id
        && kernel::is_clean_identity(id)
        && !envelope.anchor_named_in(id, |scope_id| filter.matches_in(envelope, Some(scope_id)))?
    {
        *id = NEVER_WRITTEN.to_owned();
    }
    Ok(())
}

pub(crate) const DOMAIN_SOURCE_KIND: &str = "kernel_route";

/// What precedes a domain's id in the object id of the domain's own row.
pub(crate) const DOMAIN_OBJECT_PREFIX: &str = "domain:";

/// The shared transaction prevents concurrent commits from inserting the same domain twice.
pub(crate) fn ensure_domain(
    envelope: &mut Envelope<'_>,
    domain_id: &str,
    ready: &mut HashSet<String>,
) -> Result<(), KernelError> {
    if ready.contains(domain_id) {
        return Ok(());
    }
    if !envelope.domain_exists(domain_id)? {
        let object_id = format!("{DOMAIN_OBJECT_PREFIX}{domain_id}");
        envelope.insert_domain(domain_spec(domain_id, object_id))?;
    }
    ready.insert(domain_id.to_string());
    Ok(())
}

/// How many ids under a writer's row prefix [`ensure_writer_domain`] tries.
/// Before a release reserved them, the alternates were as open to a caller
/// as `domain:<domain>` was, so a write walks eight of them: a bounded
/// number of registry lookups that a store with a few such rows passes.
pub(crate) const WRITER_DOMAIN_ROW_IDS: usize = 8;

/// Registers `domain_id`, a domain one of the daemon's own writers owns,
/// when no live row holds it. The domain's row takes the id
/// `domain:<domain_id>`. In a store where another row holds that id, which
/// a caller could write before the id was reserved, it takes the first of
/// the [`WRITER_DOMAIN_ROW_IDS`] ids `<row_prefix>0`, `<row_prefix>1`, ...
/// that the registry holds no row for, live or invalidated, and the row
/// that holds an id stays as it is. The writer's records name the domain by
/// `domain_id`, whichever id its row has. A store with no live row of the
/// domain that holds a row under every one of those ids refuses the write
/// with a conflict; a store whose domain is registered needs no free id.
pub(crate) fn ensure_writer_domain(
    envelope: &mut Envelope<'_>,
    domain_id: &str,
    row_prefix: &str,
) -> Result<(), KernelError> {
    if envelope.domain_exists(domain_id)? {
        return Ok(());
    }
    let preferred = format!("{DOMAIN_OBJECT_PREFIX}{domain_id}");
    let alternates = (0..WRITER_DOMAIN_ROW_IDS).map(|index| format!("{row_prefix}{index}"));
    for candidate in std::iter::once(preferred).chain(alternates) {
        if envelope.object_state(&candidate)?.is_none() {
            return envelope.insert_domain(domain_spec(domain_id, candidate));
        }
    }
    Err(KernelError::Conflict)
}

/// The row of the domain `domain_id` under `object_id`, which is also the
/// row's source id.
pub(crate) fn domain_spec(domain_id: &str, object_id: String) -> DomainSpec {
    DomainSpec {
        domain_id: domain_id.to_string(),
        object_id: object_id.clone(),
        name: domain_id.to_string(),
        source_kind: DOMAIN_SOURCE_KIND.to_string(),
        source_id: object_id,
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

/// The object, when its scope names the bound project by the same algebra
/// `kernel.read` serves rows with, so every row a read hands a token for is
/// one the same route may name. Whether the route may change it is judged
/// apart, by [`refuse_changing_the_projects_row`] among others. Returning
/// `NotFound` for an out-of-scope object, the same answer a missing object
/// gets, prevents cross-project object-id enumeration.
pub(crate) fn scoped_object_state(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
) -> Result<ObjectState, KernelError> {
    let state = envelope
        .object_state(object_id)?
        .ok_or(KernelError::NotFound)?;
    if !names_bound_project(envelope, filter, state.scope_id.as_deref())? {
        return Err(KernelError::NotFound);
    }
    Ok(state)
}

/// Whether a row's scope `scope_id` names the bound project: the scope test
/// [`scoped_object_state`] applies to an object's state. A row with no scope
/// does not.
pub(crate) fn names_bound_project(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    scope_id: Option<&str>,
) -> Result<bool, KernelError> {
    // An `exact` project term's value alone settles another project's scope; the rest stays unread.
    filter.matches_in(envelope, scope_id)
}

/// The admission request `event` makes against a live decision of the bound
/// project, once the object is in scope, and with its chain the approval that
/// the request names or, where it names none, the stored one. A reporter whose
/// taint is not the user's is refused, whatever it cites, on a decision that
/// [`refuse_rewriting_user_authority`] protects.
/// [`refuse_changing_the_projects_row`] is asked behind that approval's check,
/// so one out of scope answers as an id never written on such a row too.
fn disposition_request(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    args: DispositionArgs<'_>,
    plan: &CommitPlan,
) -> Result<(PriorDecision, AdmissionRequest), KernelError> {
    let DispositionArgs {
        object_id,
        event,
        approval_object_id,
        evidence_id,
        reason,
        ..
    } = args;
    let state = caller_target(envelope, filter, object_id)?;
    if state.object.object_kind != "decision" || state.object.invalidated_commit_seq.is_some() {
        return Err(KernelError::NotFound);
    }
    let reporter_taint = plan.reporter.taint_class;
    if reporter_taint != TaintClass::UserInferred {
        refuse_rewriting_user_authority(envelope, object_id)?;
    }
    let (prior, stored_approval) = envelope
        .subject_admission(object_id)?
        .ok_or(KernelError::AdmissionPolicy)?;
    if let Some(approval) = approval_object_id.or(stored_approval.as_deref()) {
        scoped_object_state(envelope, filter, approval)?;
        for member in envelope.approval_chain_members(approval)? {
            scoped_object_state(envelope, filter, &member)?;
        }
    }
    refuse_changing_the_projects_row(&plan.project, &state, RowChange::Mark(reporter_taint))?;
    if let Some(evidence_id) = evidence_id {
        require_visible_evidence(envelope, filter, evidence_id)?;
    }
    let request = AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.to_string()),
        source_class: Some(prior.source_class),
        taint_class: Some(prior.taint_class),
        event: AdmissionEvent {
            kind: event.kind(),
            trigger_object_id: None,
            approval_object_id: approval_object_id.map(str::to_string),
            evidence_id: evidence_id.map(str::to_string),
            reason: reason.to_string(),
        },
    };
    Ok((prior, request))
}

/// A dispute may cite an evidence row only while it is live and a live row
/// whose scope names the bound project cites it, whoever holds the evidence.
/// Every failing case answers `NotFound`, the answer a nonexistent id gets,
/// also where another project's stored scope does not load
/// ([`ScopeFilter::matches_in`]).
fn require_visible_evidence(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    evidence_id: &str,
) -> Result<(), KernelError> {
    let visible = envelope.evidence_cited_in(evidence_id, |scope_id| {
        filter.matches_in(envelope, Some(scope_id))
    })?;
    if visible {
        Ok(())
    } else {
        Err(KernelError::NotFound)
    }
}

impl DispositionResult {
    fn new(
        object_id: &str,
        event: DispositionEvent,
        prior: PriorDecision,
        outcome: Outcome,
        disposition: Disposition,
    ) -> Self {
        let denied = event
            .kind()
            .requested_disposition()
            .is_some_and(|requested| disposition != requested);
        Self {
            object_id: object_id.to_string(),
            event,
            outcome: outcome.as_str().to_string(),
            previous_disposition: prior.disposition.as_str().to_string(),
            disposition: disposition.as_str().to_string(),
            denied,
        }
    }
}

/// Records `event` on a live decision of the bound project.
fn record_disposition(
    envelope: &mut Envelope<'_>,
    filter: &mut ScopeFilter,
    args: DispositionArgs<'_>,
    plan: &CommitPlan,
) -> Result<DispositionResult, KernelError> {
    let (prior, request) = disposition_request(envelope, filter, args, plan)?;
    let decision = if dispute::is_dispute(args.event.kind()) {
        envelope.record_dispute_admission(
            request,
            &DisputeReporter {
                event_payload: args.evidence_ref.map(EvidenceRef::payload),
                ..plan.reporter.clone()
            },
        )?
    } else {
        envelope.record_admission(request)?
    };
    Ok(DispositionResult::new(
        args.object_id,
        args.event,
        prior,
        decision.outcome,
        decision.disposition,
    ))
}

/// Carries preview state between operations: the scope filter, the targets'
/// stored serving rows read once for the whole request, and the own row each
/// judged operation leaves its target with, so a later operation's `current`
/// is what the surfaces serve after the earlier one.
struct PreviewRun {
    filter: ScopeFilter,
    served: HashMap<String, ServedRow>,
    judged: HashMap<String, (VisibilityRow, Sensitivity)>,
}

impl PreviewRun {
    fn new(preview: &Preview<'_>, plan: &CommitPlan) -> Result<Self, KernelError> {
        let ids: Vec<&str> = plan
            .operations
            .iter()
            .filter_map(|operation| operation.disposition().map(|args| args.object_id))
            .collect();
        Ok(Self {
            filter: ScopeFilter::new(&plan.project),
            served: preview.served_rows_for(&ids, Some(plan.project.scope_term()))?,
            judged: HashMap::new(),
        })
    }

    /// Judges `event` against a live decision of the bound project without
    /// recording it, and reports what each surface serves now and would serve.
    fn disposition(
        &mut self,
        preview: &mut Preview<'_>,
        args: DispositionArgs<'_>,
        plan: &CommitPlan,
    ) -> Result<DispositionPreview, KernelError> {
        let DispositionArgs {
            object_id, event, ..
        } = args;
        let (prior, request) = disposition_request(preview, &mut self.filter, args, plan)?;
        let evaluation = preview.preview_admission(request)?;
        let served = self.served.get(object_id).ok_or(KernelError::NotFound)?;
        let current = match self.judged.get(object_id) {
            Some(&(own, sensitivity)) => {
                SurfaceVisibilities::of(|surface| served.visibility_with(own, sensitivity, surface))
            }
            None => SurfaceVisibilities::of(|surface| served.visibility(surface)),
        };
        let projected = SurfaceVisibilities::of(|surface| {
            served.visibility_with(evaluation.visibility, evaluation.sensitivity, surface)
        });
        let visibility_changes = current.changes_to(&projected);
        self.judged.insert(
            object_id.to_string(),
            (evaluation.visibility, evaluation.sensitivity),
        );
        Ok(DispositionPreview {
            result: DispositionResult::new(
                object_id,
                event,
                prior,
                evaluation.outcome,
                evaluation.disposition,
            ),
            current,
            projected,
            visibility_changes,
        })
    }
}

/// An identity the store already holds replays its receipt instead of being
/// judged again, the same answer the commit gives; otherwise every operation
/// is judged at the tip, each after the ones before it.
enum PreviewOutcome {
    Replay(CommitReceipt),
    Judged(Vec<DispositionPreview>),
}

/// Every operation of a preview must be a disposition; the tokens must be
/// absent because a preview checks none. The identity of a commit that wrote
/// a since-erased decision is refused as a reused one, as the commit refuses it.
fn preview(store: &KernelStore, plan: &CommitPlan) -> Result<(i64, PreviewOutcome), CommitFailure> {
    store
        .preview(Instant::now() + plan.deadline, |preview| {
            let error = KernelError::AdmissionPolicy;
            super::archive::refuse_write(preview, plan.project.digest(), error)?;
            if let Some(receipt) = preview.stored_receipt_unless_remediated(plan.intent.clone())? {
                return Ok(PreviewOutcome::Replay(receipt));
            }
            let mut run = PreviewRun::new(preview, plan)?;
            plan.operations
                .iter()
                .map(|operation| match operation.disposition() {
                    Some(args) => run.disposition(preview, args, plan),
                    None => Err(KernelError::InvalidInput),
                })
                .collect::<Result<Vec<_>, _>>()
                .map(PreviewOutcome::Judged)
        })
        .map_err(|error| match error {
            KernelError::Conflict => CommitFailure::OperationKeyReused,
            error => CommitFailure::Kernel(error),
        })
}

/// `refused` records why `apply` returns `KernelError::Conflict`, since the
/// kernel raises that same error for storage constraints. `overwrote` is
/// set where the text of a host's reference was overwritten, and by each erase of a record.
fn apply(
    envelope: &mut Envelope<'_>,
    filter: &mut ScopeFilter,
    plan: &CommitPlan,
    refused: &mut Option<CommitFailure>,
    overwrote: &mut bool,
) -> Result<String, KernelError> {
    let mut scopes_ready = [false; 2];
    let mut domains_ready: HashSet<String> = HashSet::new();
    let mut result = CommitResult::default();
    for operation in &plan.operations {
        match operation {
            Operation::InsertDecision { spec } => {
                caller_lineage(&spec.source_id)?;
                ensure_domain(
                    envelope,
                    caller_domain(&spec.domain_id)?,
                    &mut domains_ready,
                )?;
                let (scope_id, attribution) = decision_scope(
                    envelope,
                    &plan.project,
                    spec.principal_only.unwrap_or(false),
                    &mut scopes_ready,
                    &mut domains_ready,
                    refused,
                )?;
                let mut spec = spec.clone();
                let cited = [&mut spec.evidence_id, &mut spec.anchor_id];
                hide_citations_outside(envelope, filter, cited)?;
                let spec = spec.into_spec(&plan.source_kind, &scope_id);
                let outcome = envelope.insert_attributed_decision(spec, attribution)?;
                admit(envelope, &outcome.object_id, plan.classes)?;
                if plan.uncompared {
                    let event = lifecycle::comparison_event(lifecycle::UNCOMPARED, crate::now_ms());
                    envelope.append_decision_event(&outcome.decision_id, event)?;
                }
                result.touched.push(outcome.object_id);
            }
            Operation::SupersedeDecision {
                replaced_object_id,
                spec,
            } => {
                ensure_domain(
                    envelope,
                    caller_domain(&spec.domain_id)?,
                    &mut domains_ready,
                )?;
                let (scope_id, attribution) = decision_scope(
                    envelope,
                    &plan.project,
                    spec.principal_only.unwrap_or(false),
                    &mut scopes_ready,
                    &mut domains_ready,
                    refused,
                )?;
                let predecessor = caller_target(envelope, filter, replaced_object_id)?;
                refuse_rewriting_user_authority(envelope, replaced_object_id)?;
                refuse_changing_the_projects_row(&plan.project, &predecessor, RowChange::Rewrite)?;
                // The recorder alone writes the rows of a failure lineage:
                // it finds a command's record as the newest row there and
                // orders runs by the rationale it wrote, so a caller's
                // successor on or off the lineage would stand in that place.
                // The MemoryReviewer forms no proposal on such a target (see
                // `memory_reviewer::coordinator::proposal_target`).
                let recorded = crate::memory_capture::is_failure_lineage;
                if recorded(&predecessor.object.source_id) || recorded(&spec.source_id) {
                    return Err(KernelError::AdmissionPolicy);
                }
                // An existing replacement must belong to the bound project
                // whether or not it is live: a foreign retired id answering
                // `already_exists` where a foreign live one answers
                // `not_found` would reveal the foreign object's state. A live
                // one's stored revision, not the spec's, is what the kernel
                // compares.
                let (replacement_live, successor_revision) =
                    match envelope.object_state(&spec.object_id)? {
                        Some(state) => {
                            scoped_object_state(envelope, filter, &spec.object_id)?;
                            if state.object.invalidated_commit_seq.is_none() {
                                // A fold keeps the survivor's stored row, so
                                // a survivor on a failure lineage is refused
                                // as a successor there is.
                                if recorded(&state.object.source_id) {
                                    return Err(KernelError::AdmissionPolicy);
                                }
                                // A fold discards the spec and keeps the
                                // survivor's stored label, so the floor is
                                // judged against that label instead.
                                if state
                                    .object
                                    .sensitivity
                                    .restrictive(predecessor.object.sensitivity)
                                    != state.object.sensitivity
                                {
                                    return Err(KernelError::AdmissionPolicy);
                                }
                                // The mark names the survivor's kind of scope,
                                // as a successor's names its own.
                                let hers = plan.project.principal().is_some()
                                    && state.scope_id == Some(plan.project.reader_id());
                                if spec.principal_only.unwrap_or(false) != hers {
                                    return Err(KernelError::InvalidInput);
                                }
                                (true, state.object.source_revision)
                            } else {
                                (false, spec.source_revision)
                            }
                        }
                        None => (false, spec.source_revision),
                    };
                if successor_revision <= predecessor.object.source_revision {
                    *refused = Some(CommitFailure::RevisionNotAdvanced);
                    return Err(KernelError::Conflict);
                }
                let mut spec = spec.clone();
                let cited = [&mut spec.evidence_id, &mut spec.anchor_id];
                hide_citations_outside(envelope, filter, cited)?;
                let mut spec = spec.into_spec(&plan.source_kind, &scope_id);
                // The label floor is enforced here as well as in the client:
                // a successor may raise its predecessor's sensitivity but not
                // lower it.
                spec.sensitivity = spec.sensitivity.restrictive(predecessor.object.sensitivity);
                let outcome = envelope.supersede_attributed_decision(
                    replaced_object_id,
                    spec,
                    attribution,
                )?;
                if replacement_live {
                    result.merged.push(outcome.object_id.clone());
                } else {
                    admit(envelope, &outcome.object_id, plan.classes)?;
                }
                result.touched.push(replaced_object_id.clone());
                result.touched.push(outcome.object_id);
            }
            Operation::RetireDecision { object_id } => {
                let target = caller_target(envelope, filter, object_id)?;
                refuse_rewriting_user_authority(envelope, object_id)?;
                refuse_changing_the_projects_row(&plan.project, &target, RowChange::Rewrite)?;
                envelope.retire_decision(object_id)?;
                result.touched.push(object_id.clone());
            }
            Operation::EraseDecision {
                object_id,
                operator_id,
            } => {
                let retired = super::erase::erase(envelope, filter, object_id, operator_id)?;
                *overwrote = true;
                result.touched.extend(retired);
            }
            // Its rows are taken behind this commit, in commits of their own.
            Operation::EraseProject { .. } => {}
            // The state is set behind this commit, in a commit of the daemon's own.
            Operation::ArchiveProject { .. } => {}
            Operation::ReferReference(refer) => {
                let (project, classes) = (&plan.project, plan.classes);
                let answer =
                    reference::refer(envelope, project, classes, refer, refused, overwrote)?;
                result.reference = Some(answer);
            }
            Operation::RetireReference(retire) => {
                let answer = reference::retire(envelope, &plan.project, retire, overwrote)?;
                result.reference = Some(answer);
            }
            Operation::Disposition { .. } => {
                let args = operation.disposition().expect("a disposition operation");
                result
                    .dispositions
                    .push(record_disposition(envelope, filter, args, plan)?);
                result.touched.push(args.object_id.to_string());
            }
            Operation::InsertObservation { spec } => {
                caller_lineage(&spec.source_id)?;
                ensure_domain(
                    envelope,
                    caller_domain(&spec.domain_id)?,
                    &mut domains_ready,
                )?;
                ensure_scope(
                    envelope,
                    &plan.project,
                    &mut scopes_ready[0],
                    &mut domains_ready,
                    refused,
                )?;
                // A dependency of any kind is a target the commit names: one
                // outside the route's scope, live or retired, answers as an id
                // never written, and so do a scope's row and a domain's row,
                // which stand under no scope.
                // Where the kernel takes one for no identity, no row is read.
                let named = || (spec.dependencies.iter()).map(|named| &named.dependency_object_id);
                if named().any(|id| id.trim().is_empty() || !kernel::is_clean_identity(id)) {
                    return Err(KernelError::InvalidInput);
                }
                for id in named() {
                    scoped_object_state(envelope, filter, id)?;
                }
                let mut spec = spec.clone();
                let cited = [&mut spec.evidence_id, &mut spec.anchor_id];
                hide_citations_outside(envelope, filter, cited)?;
                let spec = spec.into_spec(&plan.source_kind, &plan.project.scope_id());
                let outcome = envelope.insert_observation(spec)?;
                admit(envelope, &outcome.object_id, plan.classes)?;
                result.touched.push(outcome.object_id);
            }
        }
    }
    result.normalize();
    serde_json::to_string(&result).map_err(|_| KernelError::InvalidInput)
}

/// Under the key of a commit that wrote a since-erased decision every digest answers as a reused key. No erase wrote one.
/// Behind the overwrite of a host's reference it runs the truncating checkpoint once, whatever the commit answers: one that
/// stands can answer an error, and its repeat runs none. The truncation is owed from the commit on, so that the store's
/// maintenance tries again where this one is held back or does not run: in each of its calls whose steps all answered
/// and whose walk counted no failed candidate. Behind an erase it marks alone: the settlement has the tries.
fn run(
    store: &KernelStore,
    plan: &CommitPlan,
    budget: &SharedBudget,
) -> Result<CommitReceipt, CommitFailure> {
    let mut entered = false;
    let mut overwrote = false;
    let mut refused = None;
    let mut filter = ScopeFilter::new(&plan.project);
    let result = store.commit_with_cancellable_wait(
        budget.eval(),
        || budget.is_exhausted(),
        plan.intent.clone(),
        true,
        |envelope| {
            entered = true;
            if plan.goes_by_another {
                refused = Some(CommitFailure::PrincipalMismatch);
                return Err(KernelError::Conflict);
            }
            if !(plan.operations.iter()).any(|operation| operation.order().is_some()) {
                let error = KernelError::AdmissionPolicy;
                super::archive::refuse_write(envelope, plan.project.digest(), error)?;
            }
            for token in &plan.tokens {
                scoped_object_state(envelope, &mut filter, &token.object_id)?;
                if let TokenCheck::Conflict(conflict) =
                    envelope.check_token(&token.object_id, token.known_as_of)?
                {
                    refused = Some(CommitFailure::Token(conflict));
                    return Err(KernelError::Conflict);
                }
            }
            let applied = apply(envelope, &mut filter, plan, &mut refused, &mut overwrote);
            // Nothing of a failed operation stands.
            overwrote &= applied.is_ok();
            applied
        },
    );
    if overwrote {
        store.owe_log_truncation();
    }
    if overwrote && !(plan.operations.iter()).any(|operation| operation.order().is_some()) {
        // The request's deadline bounds the commit's admission, which is over. The answer does not say how this ends.
        let until = budget
            .deadline()
            .max(Instant::now() + super::erase::READ_WAIT);
        let _ = store.checkpoint_truncate(until);
    }
    match result {
        Ok(receipt) => Ok(receipt),
        Err(KernelError::Conflict) => match refused {
            Some(failure) => Err(failure),
            // The receipt lookup runs before the operation, so a conflict
            // raised without entering it is a reused `operation_key`.
            None if !entered => Err(CommitFailure::OperationKeyReused),
            None => Err(CommitFailure::StorageConstraint),
        },
        Err(error) => Err(CommitFailure::Kernel(error)),
    }
}

/// The member that the steps behind an operator's commit add to its answer, by name.
type Settled = Option<(&'static str, Value)>;

/// Commits the plan. For an erase it also clears what the commit leaves outside the record's rows, and answers the
/// reply's `erase`: a failure behind the commit answers as the store's, and a repeat replays the commit and clears
/// again. For the erase of a project it takes the project's rows there too, and for an archive or a restore it sets the
/// project's state there and answers the reply's `archive`.
fn run_and_settle(
    store: &KernelStore,
    mut plan: CommitPlan,
    waiting: &super::erase::WaitingMessages,
    data_home: Option<&std::path::Path>,
    bindings: &std::sync::Mutex<crate::RouteBindings>,
    budget: &SharedBudget,
) -> Result<(CommitReceipt, Settled), CommitFailure> {
    let Some((order, operator_id)) = plan.operations.first().and_then(Operation::order) else {
        return Ok((run(store, &plan, budget)?, None));
    };
    if budget.is_exhausted() {
        return Err(CommitFailure::Kernel(KernelError::Deadline));
    }
    let deadline = budget.deadline();
    // Nothing binds a caller's digest to its operations: the receipt of another order under the same key and digest must
    // not replay as this one. The Kernel refuses a digest of another form.
    let digest = &mut plan.intent.request_digest;
    if is_lower_hex(digest, 64) {
        let ordered = match order {
            Order::EraseRecord(object_id) => json!(object_id),
            Order::EraseProject => Value::Null,
            Order::SetArchived(archived) => json!(archived),
        };
        *digest = identity_digest(json!([digest, ordered, operator_id]).to_string().as_bytes());
    }
    if let Order::EraseRecord(object_id) = order {
        super::erase::refuse_target(store, &plan.project, object_id, deadline)
            .map_err(CommitFailure::Kernel)?;
    }
    let receipt = run(store, &plan, budget);
    // Whatever the commit answers: one that stands can answer an error. An archive's own write marks what it clears.
    if let (Order::EraseRecord(_) | Order::EraseProject, Some(memory)) = (&order, &waiting.store) {
        memory.mark_text_cleared();
    }
    let receipt = receipt?;
    let project = &plan.project;
    let settled = match order {
        // The commit or receipt is already applied. Settlement observes its existing deadline; a cancel ends its wait for
        // the claim consumer alone.
        Order::EraseRecord(object_id) => {
            let record = (object_id, receipt.commit_seq);
            super::erase::settle(store, project, record, waiting, data_home, budget)
                .map(|erase| ("erase", erase))
        }
        // A cancel ends the project's batches and claims between two commits, and a repeat takes what is left.
        Order::EraseProject => {
            let by = (operator_id, receipt.commit_seq);
            super::erase::erase_project(store, project, by, waiting, data_home, budget)
                .map(|erase| ("erase", erase))
        }
        Order::SetArchived(archived) => {
            let may_restore = plan.reporter.harness == crate::OBSERVATIONAL_HARNESS;
            let act = (operator_id, archived, may_restore);
            super::archive::set(store, project, act, waiting, bindings, budget)
                .map(|archive| ("archive", archive))
        }
    };
    let settled = settled.map_err(behind_the_commit);
    Ok((receipt, Some(settled.map_err(CommitFailure::Kernel)?)))
}

/// The request's commit stands, so no failure behind it may answer as a rejection of the request.
fn behind_the_commit(error: KernelError) -> KernelError {
    match KernelOutcome::from(error) {
        KernelOutcome::Unavailable { .. } => error,
        _ => KernelError::Io,
    }
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_commit(
        &self,
        channel: RouteHandle,
        request: Value,
        runner: &dyn UnitRunner,
    ) -> PreparedOutcome {
        // The transport strips `session_id` before the body is parsed, so the
        // reporting session is read here.
        let session_id = request
            .get("session_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let named_root = (request.get("project_root").and_then(Value::as_str))
            .unwrap_or_default()
            .to_owned();
        let (scope, mut parsed) = match self.commit_request(channel, request) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        // Ahead of each check of what the commit holds, and of the receipt, so the answer tells nothing of either.
        if parsed.is_the_models_own() && self.transient_result_waits(channel).await {
            return state_only(KernelOutcome::invalid(InvalidReason::UnsupportedRetention));
        }
        if parsed.operations.len() > MAX_OPERATIONS {
            return crate::invalid_params_error(format!(
                "{OPERATION} carries at most {MAX_OPERATIONS} operations"
            ));
        }
        if parsed.tokens.len() > MAX_TOKENS {
            return crate::invalid_params_error(format!(
                "{OPERATION} carries at most {MAX_TOKENS} tokens"
            ));
        }
        let dependencies: usize = parsed
            .operations
            .iter()
            .map(|operation| match operation {
                Operation::InsertObservation { spec } => spec.dependencies.len(),
                _ => 0,
            })
            .sum();
        if dependencies > MAX_DEPENDENCIES {
            return crate::invalid_params_error(format!(
                "{OPERATION} carries at most {MAX_DEPENDENCIES} observation dependencies"
            ));
        }
        let lone = !parsed.preview && parsed.operations.len() == 1;
        let ordered = |operation: &Operation| operation.order().is_some();
        if scope.archived && !parsed.operations.iter().any(ordered) {
            return state_only(KernelOutcome::invalid(InvalidReason::AdmissionPolicy));
        }
        let refused = |operation: &Operation| {
            operation.order().is_some_and(|(order, operator_id)| {
                !lone
                    || operator_id.trim().is_empty()
                    || operator_id.len() > MAX_OPERATOR_ID_BYTES
                    // The state's readers are told the id as it was given, so the Kernel has to store it so.
                    || matches!(order, Order::SetArchived(_))
                        && !kernel::is_clean_identity(operator_id)
            })
        };
        // Without a principal a reference would have no reader of its own.
        let is_placed = lone && scope.project.principal().is_some();
        let is_reference_refused = |operation: &Operation| match operation {
            Operation::ReferReference(refer) => !(is_placed && refer.is_taken()),
            Operation::RetireReference(retire) => !(is_placed && retire.is_taken()),
            _ => false,
        };
        if (parsed.operations.iter())
            .any(|operation| refused(operation) || is_reference_refused(operation))
        {
            return state_only(KernelOutcome::invalid(InvalidReason::InvalidInput));
        }
        let order = parsed.operations.first().and_then(Operation::order);
        let is_order = order.is_some();
        // The spelling that the route was opened with can lead to another project than the caller resolved it to. A delete
        // and an erase have no way back, and an archive takes the memory it reaches out of use.
        if is_order && scope.project.root().as_os_str() != named_root.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        let classes = match resolve_classes(
            &parsed.source_kind,
            parsed.asserted_source_class.as_deref(),
            parsed.asserted_taint_class.as_deref(),
        ) {
            Ok(classes) => classes,
            Err(reason) => return state_only(KernelOutcome::invalid(reason)),
        };
        // The preview and the commit refuse malformed evidence by the same
        // name, before any transaction runs.
        for operation in &mut parsed.operations {
            if let Err(reason) = operation.validate(classes.1) {
                return state_only(KernelOutcome::invalid(reason));
            }
        }
        let family = if is_order {
            OPERATOR_FAMILY
        } else {
            RECEIPT_FAMILY
        };
        let Some(intent) = parsed.intent.into_intent(&scope.project, family) else {
            return crate::invalid_params_error(format!(
                "{OPERATION} intent.operation_key must not be blank"
            ));
        };
        // Asked ahead of the commit and judged inside it, where a stored receipt answers first.
        let goes_by_session = |operation: &Operation| match operation {
            Operation::InsertDecision { spec } => spec.principal_only != Some(false),
            _ => false,
        };
        let mut goes_by_another = false;
        if !parsed.preview && parsed.operations.iter().any(goes_by_session) {
            let person = scope.project.principal_term();
            let asked = match self.store() {
                Some(store) => self.is_anothers(&store, &session_id, person).await,
                None => None,
            };
            let Some(is_anothers) = asked else {
                return state_only(KernelError::Io.into());
            };
            goes_by_another = is_anothers;
        }
        let deadline = parsed
            .deadline_ms
            .map_or(DEFAULT_DEADLINE, Duration::from_millis)
            .min(MAX_DEADLINE);
        let plan = CommitPlan {
            intent,
            tokens: parsed.tokens,
            operations: parsed.operations,
            source_kind: parsed.source_kind,
            classes,
            reporter: DisputeReporter {
                source_class: classes.0,
                taint_class: classes.1,
                event_payload: None,
                project_digest: scope.project.digest().to_string(),
                harness: scope.harness,
                session_id,
            },
            project: scope.project,
            goes_by_another,
            uncompared: parsed.uncompared,
            deadline,
        };
        let store = scope.store;
        if parsed.preview {
            if !plan.tokens.is_empty() {
                return crate::invalid_params_error(format!(
                    "{OPERATION} preview checks no tokens; send none"
                ));
            }
            if let [Operation::InsertDecision { spec }] = plan.operations.as_slice() {
                let summary = spec.payload.summary.clone();
                return match blocking(move || kernel::stored_text(&summary)).await {
                    Ok(Ok(summary)) => {
                        kernel_response(&KernelOutcome::Available, json!({"summary": summary}))
                    }
                    Ok(Err(error)) => state_only(error.into()),
                    Err(outcome) => state_only(outcome),
                };
            }
            if plan
                .operations
                .iter()
                .any(|operation| !matches!(operation, Operation::Disposition { .. }))
            {
                return crate::invalid_params_error(format!(
                    "{OPERATION} preview supports disposition operations, or one insert_decision alone"
                ));
            }
            return match blocking(move || preview(&store, &plan)).await {
                Ok(Ok((tip, PreviewOutcome::Judged(previews)))) => kernel_response(
                    &KernelOutcome::Available,
                    json!({"known_as_of": tip, "previews": previews}),
                ),
                Ok(Ok((tip, PreviewOutcome::Replay(receipt)))) => kernel_response(
                    &KernelOutcome::Available,
                    json!({
                        "known_as_of": tip,
                        "receipt": {"commit_seq": receipt.commit_seq, "replayed": true},
                        "previews": [],
                    }),
                ),
                // A malformed combination of operations, not a kernel state: each operation previews on its own.
                Ok(Err(CommitFailure::Kernel(KernelError::PreviewAuthorityChanged))) => {
                    crate::invalid_params_error(format!(
                        "{OPERATION} preview cannot judge an operation whose approval chain an \
                         earlier operation in the same request changes; preview them in \
                         separate requests"
                    ))
                }
                Ok(Err(failure)) => state_only(KernelOutcome::from(failure)),
                Err(outcome) => state_only(outcome),
            };
        }
        let Ok(budget) = RequestBudget::derive(
            runner.cancel_signal(),
            Some(u64::try_from(plan.deadline.as_millis()).expect("clamped commit wait")),
            Some(MAX_DEADLINE),
        ) else {
            return state_only(KernelOutcome::from(KernelError::Deadline));
        };
        let shared = budget.shared().clone();
        let data_home = self.memory_reviewer_home();
        let bindings = Arc::clone(&self.bindings);
        let waiting = super::erase::WaitingMessages {
            store: self.store(),
            gate: Arc::clone(&self.capture_commit_gate),
            held: Arc::clone(&self.native_capture),
            routes: Arc::clone(&self.bindings),
        };
        let is_reference = matches!(
            *plan.operations,
            [Operation::ReferReference(_) | Operation::RetireReference(_)]
        );
        let write = write_unit(runner, move || {
            let data_home = data_home.as_deref();
            match run_and_settle(&store, plan, &waiting, data_home, &bindings, &shared) {
                Ok((receipt, settled)) => commit_response(receipt, settled, is_reference),
                Err(failure) => state_only(KernelOutcome::from(failure)),
            }
        });
        budget
            .shared()
            .bridge(write)
            .await
            .unwrap_or_else(state_only)
    }
}

fn commit_response(
    receipt: CommitReceipt,
    settled: Settled,
    is_reference: bool,
) -> PreparedOutcome {
    let result: CommitResult =
        serde_json::from_str(&receipt.result).unwrap_or_else(|_| CommitResult::default());
    // The receipt is another operation's, under the same key and digest: the reference's was not applied.
    if is_reference && result.reference.is_none() {
        return state_only(KernelOutcome::invalid(InvalidReason::OperationKeyReused));
    }
    let tokens: Vec<Value> = result
        .touched
        .iter()
        .map(|object_id| json!({"object_id": object_id, "known_as_of": receipt.commit_seq}))
        .collect();
    let mut body = json!({
        "receipt": {"commit_seq": receipt.commit_seq, "replayed": receipt.replayed},
        "known_as_of": receipt.commit_seq,
        "tokens": tokens,
        "merged": result.merged,
    });
    if !result.dispositions.is_empty() {
        body["dispositions"] = json!(result.dispositions);
    }
    if let Some(reference) = result.reference {
        body["reference"] = json!(reference);
    }
    if let Some((member, value)) = settled {
        body[member] = value;
    }
    kernel_response(&KernelOutcome::Available, body)
}

/// `reject_capture` records `EventKind::ExplicitReject` on capture decision
/// `object_id` with the source and taint classes of [`admit_capture`].
pub(crate) fn reject_capture(
    envelope: &mut Envelope<'_>,
    object_id: &str,
) -> Result<Outcome, KernelError> {
    record(
        envelope,
        object_id,
        (SourceClass::ModelInference, TaintClass::AssistantInference),
        EventKind::ExplicitReject,
        None,
        CAPTURE_ADMISSION_REASON,
    )
}

impl HandlerCore {
    /// The store and the parsed body of a commit, or its answer ahead of them. A route whose memory is off takes marks
    /// alone ([`is_mark_where_off`]). It refuses every other commit in one form, which tells nothing of a body that does
    /// not parse nor of the store. A `cli` route commits also there: the gateway's seeding mode binds with it and writes
    /// into a project whose memory may be off. `harness` is a claim and no authority, so this is no boundary. An archived
    /// project's route takes the operator's operations alone, which only the body tells.
    fn commit_request(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> Result<(super::RouteScope, CommitRequest), PreparedOutcome> {
        let binding = self.checked_binding(channel, &request, OPERATION)?;
        let parse = |request| super::parse_request_body::<CommitRequest>(request, OPERATION);
        if binding.memory_on() || binding.is_observational() {
            return Ok((self.scope_of(channel, binding)?, parse(request)?));
        }
        let refused = || state_only(KernelOutcome::invalid(InvalidReason::AdmissionPolicy));
        let parsed = parse(request).map_err(|_| refused())?;
        if parsed.operations.is_empty() || !parsed.operations.iter().all(is_mark_where_off) {
            return Err(refused());
        }
        Ok((self.scope_of(channel, binding)?, parsed))
    }
}

/// Whether a plugin's route takes `operation` also where its memory is off: a `mark_stale`, an `explicit_reject` or a
/// `quarantine` that names no approval. The commit's `source_kind` is not asked: it is the caller's own word.
fn is_mark_where_off(operation: &Operation) -> bool {
    use DispositionEvent::{ExplicitReject, MarkStale, Quarantine};
    operation.disposition().is_some_and(|mark| {
        matches!(mark.event, MarkStale | ExplicitReject | Quarantine)
            && mark.approval_object_id.is_none()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_write_is_capped_at_inference_classes() {
        assert_eq!(
            resolve_classes("assistant", None, None),
            Ok((SourceClass::ModelInference, TaintClass::AssistantInference))
        );
        assert_eq!(
            resolve_classes("assistant", Some("explicit_user"), None),
            Err(InvalidReason::ClassOverDeclared)
        );
        assert_eq!(
            resolve_classes("assistant", None, Some("current_code")),
            Err(InvalidReason::ClassOverDeclared)
        );
        // Lowering is allowed; an unknown class or source kind is malformed input.
        assert_eq!(
            resolve_classes("user", None, Some("personal")),
            Ok((SourceClass::ModelInference, TaintClass::Personal))
        );
        assert_eq!(
            resolve_classes("assistant", Some("oracle"), None),
            Err(InvalidReason::InvalidInput)
        );
        assert_eq!(
            resolve_classes("oracle", None, None),
            Err(InvalidReason::InvalidInput)
        );
    }

    #[test]
    fn every_source_class_has_one_rank() {
        let mut ranks: Vec<u8> = SourceClass::ALL
            .iter()
            .map(|class| source_rank(*class))
            .collect();
        ranks.sort_unstable();
        ranks.dedup();
        assert_eq!(ranks.len(), SourceClass::ALL.len());
        assert_eq!(source_rank(SourceClass::ModelInference), 5);
        assert!(
            TaintClass::ALL
                .iter()
                .all(|class| taint_rank(*class) <= taint_rank(TaintClass::Personal))
        );
    }

    #[test]
    fn a_pair_is_accepted_exactly_when_not_raised_and_legal_for_admission() {
        for source_kind in ["assistant", "model", "memory_classifier", "user"] {
            let (derived_source, derived_taint) = derive_classes(source_kind).unwrap();
            for source in SourceClass::ALL {
                for taint in TaintClass::ALL {
                    let outcome =
                        resolve_classes(source_kind, Some(source.as_str()), Some(taint.as_str()));
                    let raised = source_rank(*source) < source_rank(derived_source)
                        || taint_rank(*taint) < taint_rank(derived_taint);
                    let expected = if raised {
                        Err(InvalidReason::ClassOverDeclared)
                    } else if source.allows(*taint) {
                        Ok((*source, *taint))
                    } else {
                        Err(InvalidReason::InvalidInput)
                    };
                    assert_eq!(outcome, expected, "{source_kind} {source:?} {taint:?}");
                }
            }
        }
        // `user` derives a pair the table forbids only once lowered to a
        // repo or tool taint.
        assert!(resolve_classes("user", None, None).is_ok());
        assert_eq!(
            resolve_classes("user", None, Some("repo_untrusted_text")),
            Err(InvalidReason::InvalidInput)
        );
        assert_eq!(
            resolve_classes("user", None, Some("tool_untrusted_output")),
            Err(InvalidReason::InvalidInput)
        );
    }

    #[test]
    fn every_disposition_event_names_a_disposition_transition() {
        for (event, kind) in [
            (DispositionEvent::MarkStale, EventKind::MarkStale),
            (DispositionEvent::MarkDisputed, EventKind::MarkDisputed),
            (DispositionEvent::ExplicitReject, EventKind::ExplicitReject),
            (DispositionEvent::Contradict, EventKind::Contradict),
            (DispositionEvent::Quarantine, EventKind::Quarantine),
        ] {
            assert_eq!(event.kind(), kind);
            assert!(kind.requested_disposition().is_some(), "{kind:?}");
            // The wire spelling is the kernel's own event name.
            assert_eq!(
                serde_json::to_value(event).unwrap(),
                serde_json::Value::String(kind.as_str().to_string())
            );
        }
        assert!(serde_json::from_str::<DispositionEvent>("\"approve\"").is_err());
    }

    #[test]
    fn the_result_payload_round_trips_and_tolerates_an_unreadable_receipt() {
        let mut result = CommitResult {
            touched: vec!["b".to_string(), "a".to_string(), "b".to_string()],
            merged: vec!["c".to_string(), "c".to_string()],
            ..CommitResult::default()
        };
        result.normalize();
        assert_eq!(result.touched, ["a", "b"]);
        assert_eq!(result.merged, ["c"]);
        let encoded = serde_json::to_string(&result).unwrap();
        // Receipts recorded before disposition operations existed carry no
        // `dispositions` key, and an envelope without one still writes none.
        assert!(!encoded.contains("dispositions"));
        assert_eq!(
            serde_json::from_str::<CommitResult>(&encoded).unwrap(),
            result
        );
        result.dispositions.push(DispositionResult {
            object_id: "a".to_string(),
            event: DispositionEvent::Quarantine,
            outcome: "quarantine".to_string(),
            previous_disposition: "active".to_string(),
            disposition: "quarantined".to_string(),
            denied: false,
        });
        let encoded = serde_json::to_string(&result).unwrap();
        assert!(encoded.contains("\"event\":\"quarantine\""));
        assert_eq!(
            serde_json::from_str::<CommitResult>(&encoded).unwrap(),
            result
        );
        assert_eq!(
            serde_json::from_str::<CommitResult>("[\"a\"]").unwrap_or_default(),
            CommitResult::default()
        );
    }
}
// Placed after the test module so the cited lines above keep their numbers.
#[allow(clippy::items_after_test_module)]
impl Operation {
    /// The per-operation checks that run before any transaction and before the
    /// look-up of a receipt: the row ids must lie outside the ids the daemon
    /// derives for rows of its own, so the answer to one of those ids does not
    /// say whether a row holds it, and a disposition's reason must compose.
    fn validate(&mut self, reporter_taint: TaintClass) -> Result<(), InvalidReason> {
        if self.names_verifier_ids() {
            return Err(InvalidReason::InvalidInput);
        }
        self.compose_reason(reporter_taint)
    }

    /// Whether the operation writes a row under an id the daemon derives for a
    /// row of its own ([`super::is_writer_reserved_id`]). A row a caller
    /// placed under one would occupy that id for good.
    fn names_verifier_ids(&self) -> bool {
        let reserved = super::is_writer_reserved_id;
        match self {
            Self::InsertDecision { spec } | Self::SupersedeDecision { spec, .. } => {
                reserved(&spec.object_id) || reserved(&spec.decision_id)
            }
            Self::InsertObservation { spec } => {
                reserved(&spec.object_id) || reserved(&spec.observation_id)
            }
            Self::RetireDecision { .. }
            | Self::EraseDecision { .. }
            | Self::EraseProject { .. }
            | Self::ArchiveProject { .. }
            | Self::ReferReference(_)
            | Self::RetireReference(_)
            | Self::Disposition { .. } => false,
        }
    }
}
