//! The projection's payload bytes are never read here; packing consumes the ranking and materializes payloads under its own bounds. Claim validation has the kernel read a claim's causal record and a rejected approach's text, each within a byte bound of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use host_runtime::RouteHandle;
use host_runtime::local_embeddings::{
    DenseUnavailable, InferenceFailureKind, LaneUnavailableState, LocalEmbeddingsComponent,
    LocalEmbeddingsStatus,
};
use kernel::applicability::EvalBudget;
use kernel::source_identity::OCCURRENCE_ENCODING_VERSION;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactDestination, ClaimFactBounds, CommitReadIncarnation, EgressSnapshot, KernelError,
    KernelStore, MAX_ELIGIBILITY_CANDIDATES, Surface, SurfaceVisibility,
};
use retrieval::ProjectionError;
use retrieval::batch::VectorGeneration;
use retrieval::claims::{
    ClaimCandidateBounds, ClaimCandidateError, UseVerdict, judge_selected_for_surface,
    read_selected_claims,
};
use retrieval::dense::scalar::ScalarRecipe;
use retrieval::dense::{
    CandidateCapacity, CandidatePolicy, CandidateRefusal, CapacityRefusal,
    Completion as DenseCompletion, ExhaustiveQuery, IncompleteReason as DenseIncompleteReason,
    LayeredRefusal, Metric, OracleBounds, OracleRefusal, Rescored, ScanBounds, exhaustive,
};
use retrieval::eligibility::{
    Authority, AuthorityMoved, Disposition, EligibilityReport, OccurrenceCandidate, judge_tracked,
    snapshot_moved,
};
use retrieval::exact::{
    AssociationRow, CertificateRefusal, CompletenessCertificate, Completion as ExactCompletion,
    Coverage, ExactQuery, Family, IncompleteReason as ExactIncompleteReason, Intent, LookupContext,
    LookupRefusal, ProofInvalidation, RequestIntent, Resolution, ResolveBounds, ResolveRefusal,
    ResolveRequest, Selector, SelectorBounds, SelectorValue, classify, coverage, page, resolve,
    validate_for_use,
};
use retrieval::fusion::IdentityRefusal;
use retrieval::fusion::{
    DeclaredLanes, Fused, FusedEntry, FusionParameters, Lane, LaneHit, LaneRanking, LaneWeights,
    OccurrenceId, RawScore, fuse,
};
use retrieval::lexical::{
    Completion, IncompleteReason, LexicalBounds, LexicalRefusal, RetrievalBounds, RetrievalRefusal,
    Scan, admit, analyze_segments, compile, scan,
};
use serde::Deserialize;
use serde_json::{Value, json};
use storage::{GuardedConn, StoreError};

use crate::dispatch::{PreparedOutcome, PreparedOutput, measure_json};
use crate::kernel_routes::RouteScope;
use crate::projection_gates::{ActivationGrant, Admission};
use crate::request_budget::{
    BlockingFailure, BudgetRefusal, Exhaustion, RequestBudget, SharedBudget,
};
use crate::search_lifecycle_owner::SearchLifecycleOwner;
use crate::search_projection::{SearchProjection, SearchProjectionError};
use crate::search_replacement::BuildError;
use crate::search_replacement::selection::SearchReader;
use crate::transform_unit::{UnitOutcome, UnitRunner};
use crate::vector_generation::ExpectedVectors;
use crate::vector_reader::{
    CompressedRefusal, CompressedRequest, PinnedVectors, RescoreEvent, rank_compressed,
};
use crate::{HandlerCore, invalid_params_error};

pub(crate) const OPERATION: &str = "retrieval.query";
/// Causal payload bytes the claim facts read may hold for one ranked result's claims.
const CLAIM_CAUSAL_PAYLOAD_BYTES: std::num::NonZeroU64 =
    std::num::NonZeroU64::new(1024 * 1024).expect("nonzero");

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum LimitsRefusal {
    #[error(
        "validation_batch {value} exceeds the kernel's {MAX_ELIGIBILITY_CANDIDATES} candidate batch"
    )]
    ValidationBatch { value: usize },
    #[error(
        "lexical_accepted {value} exceeds the kernel's {MAX_ELIGIBILITY_CANDIDATES} candidate batch"
    )]
    LexicalAccepted { value: usize },
    #[error(
        "exact_page_rows {value} exceeds the kernel's {MAX_ELIGIBILITY_CANDIDATES} candidate batch"
    )]
    ExactPageRows { value: usize },
    #[error("response_bytes {value} cannot hold the {floor}-byte empty fused envelope")]
    ResponseBytes { value: usize, floor: usize },
    #[error("response_bytes {value} exceeds the {max}-byte wire body the host can send")]
    ResponseBytesOverWire { value: usize, max: usize },
    #[error(
        "dense {bound} {value} exceeds the kernel's {MAX_ELIGIBILITY_CANDIDATES} candidate batch"
    )]
    Dense { bound: &'static str, value: usize },
    #[error("dense unit_norm_tolerance must be finite and not negative")]
    DenseTolerance,
    #[error(
        "dense unit_norm_tolerance {route} differs from the {view} the installed vectors' layers carry"
    )]
    DenseToleranceMismatch { route: f64, view: f64 },
    #[error("the dense candidate pool is refused: {0}")]
    DenseCapacity(CapacityRefusal),
    #[error("compressed dense vectors need declared dense limits")]
    DenseUndeclared,
    #[error("the compressed activation grant was withdrawn before installation")]
    ActivationRevoked,
}

/// An absent dense limit set leaves the dense lane undeclared; RP2.9 approves the values before it is declared.
#[derive(Debug, Clone, Copy)]
pub struct DenseLimits {
    pub k: NonZeroUsize,
    pub page_rows: NonZeroUsize,
    pub max_rows: NonZeroUsize,
    pub unit_norm_tolerance: f64,
}

#[derive(Debug, Clone)]
pub struct QueryRouteLimits {
    pub query_bytes: NonZeroUsize,
    pub probes: NonZeroUsize,
    pub lexical_scan_rows: NonZeroUsize,
    pub lexical_accepted: NonZeroUsize,
    /// A lexical probe matching at most this many rows qualifies to be ranked. Production uses 10,000, with a ranked-match budget of 15,000: the owner-approved D26b values under which a request's bm25 pass fits the lexical lane's latency budget at one million occurrences.
    pub lexical_qualifying_matches: NonZeroUsize,
    /// The match counts of the lexical probes one request ranks sum to at most this many.
    pub lexical_rank_budget: NonZeroUsize,
    pub validation_batch: NonZeroUsize,
    pub exact_page_rows: NonZeroUsize,
    pub exact_pages: NonZeroUsize,
    pub fused_union: NonZeroUsize,
    pub result_rows: NonZeroUsize,
    pub response_bytes: NonZeroUsize,
    pub deadline_ceiling: Duration,
    pub fusion: FusionParameters,
    pub dense: Option<DenseLimits>,
}

impl QueryRouteLimits {
    /// #825 D23's production limit set, which the daemon installs at startup and CI uses unchanged.
    pub fn production() -> Self {
        let n = |value: usize| NonZeroUsize::new(value).expect("D23 limits are positive");
        Self {
            query_bytes: n(4096),
            probes: n(16),
            lexical_scan_rows: n(4096),
            lexical_accepted: n(128),
            lexical_qualifying_matches: n(10_000),
            lexical_rank_budget: n(15_000),
            validation_batch: n(128),
            exact_page_rows: n(32),
            exact_pages: n(4),
            fused_union: n(320),
            result_rows: n(32),
            response_bytes: n(65_536),
            deadline_ceiling: Duration::from_secs(5),
            fusion: FusionParameters::new(
                LaneWeights {
                    exact: 1.0,
                    lexical: 1.0,
                    dense: 1.0,
                },
                60.0,
            )
            .expect("D23 fusion parameters are valid"),
            dense: Some(DenseLimits {
                k: n(64),
                page_rows: n(256),
                max_rows: n(1_500_000),
                unit_norm_tolerance: host_runtime::local_embeddings::bundle::UNIT_NORM_TOLERANCE,
            }),
        }
    }

    /// The lexical lane's retrieval bounds, drawn from these limits.
    pub fn lexical_retrieval_bounds(&self) -> RetrievalBounds {
        RetrievalBounds {
            max_probes: self.probes,
            scan_rows: self.lexical_scan_rows,
            max_accepted: self.lexical_accepted,
            batch_rows: self.validation_batch,
            qualifying_matches: self.lexical_qualifying_matches,
            rank_budget: self.lexical_rank_budget,
        }
    }

    /// An all-`Undeclared` lane array is larger than an array with one `Complete` lane.
    pub fn response_floor() -> NonZeroUsize {
        let mut statuses = [const { LaneStatus::Undeclared }; Lane::ORDER.len()];
        statuses[0] = LaneStatus::Complete;
        let bytes = measure_json(&fused_envelope(&statuses, false, Vec::new(), false))
            .expect("the empty fused envelope measures");
        NonZeroUsize::new(bytes).expect("the empty fused envelope is not empty")
    }

    /// `validate` rejects limits the kernel eligibility batch cannot serve, response bounds below the empty fused envelope, and response bounds above the host wire maximum at installation.
    pub fn validate(&self) -> Result<(), LimitsRefusal> {
        if self.validation_batch.get() > MAX_ELIGIBILITY_CANDIDATES {
            return Err(LimitsRefusal::ValidationBatch {
                value: self.validation_batch.get(),
            });
        }
        if self.lexical_accepted.get() > MAX_ELIGIBILITY_CANDIDATES {
            return Err(LimitsRefusal::LexicalAccepted {
                value: self.lexical_accepted.get(),
            });
        }
        if self.exact_page_rows.get() > MAX_ELIGIBILITY_CANDIDATES {
            return Err(LimitsRefusal::ExactPageRows {
                value: self.exact_page_rows.get(),
            });
        }
        let floor = Self::response_floor();
        if self.response_bytes < floor {
            return Err(LimitsRefusal::ResponseBytes {
                value: self.response_bytes.get(),
                floor: floor.get(),
            });
        }
        if self.response_bytes.get() > crate::dispatch::MAX_WIRE_BODY_BYTES {
            return Err(LimitsRefusal::ResponseBytesOverWire {
                value: self.response_bytes.get(),
                max: crate::dispatch::MAX_WIRE_BODY_BYTES,
            });
        }
        if let Some(dense) = &self.dense {
            for (bound, value) in [("k", dense.k.get()), ("page_rows", dense.page_rows.get())] {
                if value > MAX_ELIGIBILITY_CANDIDATES {
                    return Err(LimitsRefusal::Dense { bound, value });
                }
            }
            if !dense.unit_norm_tolerance.is_finite() || dense.unit_norm_tolerance < 0.0 {
                return Err(LimitsRefusal::DenseTolerance);
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QueryRequest {
    query: String,
    remaining_ms: Option<u64>,
    destination: Destination,
    harness: Option<String>,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Destination {
    Local,
    Remote,
}

impl From<Destination> for ArtifactDestination {
    fn from(destination: Destination) -> Self {
        match destination {
            Destination::Local => Self::Local,
            Destination::Remote => Self::Remote,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminal {
    Unauthorized,
    Deadline,
    Cancelled,
    LaneUnavailable,
    RequiredContextFailure,
    Disabled,
}

impl Terminal {
    pub fn code(self) -> &'static str {
        match self {
            Self::Unauthorized => "unauthorized",
            Self::Deadline => "deadline",
            Self::Cancelled => "cancelled",
            Self::LaneUnavailable => "lane_unavailable",
            Self::RequiredContextFailure => "required_context_failure",
            Self::Disabled => "disabled",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryFailure {
    Terminal(Terminal),
    /// `lane_unavailable` with the witness that produced it.
    Unavailable(&'static str),
    InvalidQuery(String),
}

impl From<Terminal> for QueryFailure {
    fn from(terminal: Terminal) -> Self {
        Self::Terminal(terminal)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaneStatus {
    Complete,
    /// `reason` names the deciding bound and `also` the lane's other bounds; `also` is serialized only when it is not empty.
    Incomplete {
        reason: &'static str,
        also: Vec<&'static str>,
    },
    Unavailable(&'static str),
    Undeclared,
}

impl LaneStatus {
    pub fn incomplete(reason: &'static str) -> Self {
        Self::Incomplete {
            reason,
            also: Vec::new(),
        }
    }

    fn json(&self) -> Value {
        match self {
            Self::Complete => json!({ "status": "complete" }),
            Self::Incomplete { reason, also } if also.is_empty() => {
                json!({ "status": "incomplete", "reason": reason })
            }
            Self::Incomplete { reason, also } => {
                json!({ "status": "incomplete", "reason": reason, "also": also })
            }
            Self::Unavailable(reason) => json!({ "status": "unavailable", "reason": reason }),
            Self::Undeclared => json!({ "status": "undeclared" }),
        }
    }

    fn degrades(&self) -> bool {
        matches!(self, Self::Incomplete { .. } | Self::Unavailable(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Probes,
    Exact,
    /// The lexical lane reads each candidate's occurrence row just before the kernel judges it, so its lane is finished under the connection.
    Lexical,
    /// The dense oracle judges each page it scores, so its lane is finished under the connection.
    Dense,
    /// The exact hits are judged by the kernel, after the projection connection is released.
    Admission,
    Fusion,
    Revalidation,
    /// Each batch of ranked claim occurrences is validated against its canonical decision.
    ClaimValidation,
    Materialization,
    Response,
}

pub struct QueryOutcome {
    pub statuses: [LaneStatus; Lane::ORDER.len()],
    /// The surviving ranking through the first survivor past `result_rows`, every claim in it validated.
    pub fused: Fused,
    pub truncated: bool,
    pub body: Value,
    pub exact: ExactReport,
    /// The kernel's verdicts on every fused entry; `None` when nothing was fused.
    pub revalidation: Option<EligibilityReport>,
    /// The ranked rows of rejected approaches that claim validation found expired and left out. A prototype of the
    /// outside seat h583: [`execute`] widens the lexical lane by it.
    pub expired: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactReport {
    /// Live rows in page order, before admission. A resolved lane lists the rows its resolver retained.
    pub rows: Vec<OccurrenceCandidate>,
    pub admission: ExactAdmission,
    /// One resolution per `id:` selector, in selector order; empty unless the lane resolved under a certificate.
    pub resolutions: Vec<Resolution>,
    pub route: ExactRoute,
}

/// How the exact lane routed the request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactRoute {
    /// The request named no `id:` selector.
    Undeclared,
    /// The lane read pages uncertified, so it formed no proof.
    Uncertified(Uncertified),
    /// The resolver ran and the request continued through hybrid retrieval.
    Hybrid(HybridCause),
    /// A whole-request proof passed final use; admission, fusion, and fused revalidation never ran.
    Direct,
}

/// Why the exact lane read pages uncertified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uncertified {
    /// The caller sought no certificate.
    NotSought,
    /// The pinned reader issued no certificate; the reason is the reader's refusal.
    Withheld(String),
    /// The projection refused the certificate before the first selector resolved.
    Refused(CertificateRefusal),
    /// The reader's admission or family was withdrawn before final use, so the resolution is discarded.
    Withdrawn,
}

/// Why a resolved request continued through hybrid retrieval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HybridCause {
    /// The selector shares the request with prose or other selectors.
    Mention,
    /// The resolution formed no proof; its completion, disqualification, and observed targets say why.
    Unproven,
    /// Final use invalidated the proof.
    FinalUse(ProofInvalidation),
    /// A test redirected a proven request through hybrid retrieval.
    Forced,
}

/// What the kernel said about the exact lane's rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactAdmission {
    /// The lane ended before admission, or read no live row.
    NotJudged,
    /// Every row judged under one reusable snapshot, in `rows` order.
    Judged(EligibilityReport),
    /// A batch's state differed from the first batch's or described no
    /// reusable window; the report covers that batch alone and its verdicts
    /// join nothing.
    Moved(EligibilityReport),
    KernelError,
    /// The certified resolver judged every row it read; `rows` holds the eligible rows it retained.
    Resolved,
}

/// Selects how [`execute`] runs the exact lane: uncertified page reads, or resolution under a certification.
pub enum ExactAuthority<'a> {
    Uncertified(Uncertified),
    Certified(&'a ExactCertification<'a>),
}

impl ExactAuthority<'_> {
    pub const NOT_SOUGHT: Self = Self::Uncertified(Uncertified::NotSought);

    /// The same authority for another pass of [`execute`].
    fn again(&self) -> Self {
        match self {
            Self::Uncertified(reason) => Self::Uncertified(reason.clone()),
            Self::Certified(certification) => Self::Certified(certification),
        }
    }
}

/// Who vouches for a certification at resolution and again at final use.
enum Grantor<'a> {
    Reader {
        reader: &'a SearchReader,
        kernel: &'a KernelStore,
    },
    #[cfg(any(test, feature = "test-support"))]
    Fixed {
        epoch: &'a dyn Fn() -> String,
        grant: &'a Admission,
    },
}

/// A completeness certificate and the pinned reader that issued it. The exact lane resolves `id:` selectors only under a certification; the inventory epoch and the reader's admission are read again at resolution and at final use.
pub struct ExactCertification<'a> {
    certificate: CompletenessCertificate,
    grantor: Grantor<'a>,
    forced_hybrid: bool,
    before_final_use: Option<&'a dyn Fn()>,
}

impl<'a> ExactCertification<'a> {
    /// Certifies `reader`'s family for one request; only a gate-admitted pin yields a reader.
    ///
    /// # Errors
    ///
    /// Returns the reader's refusal to certify its inventory.
    pub fn issue(
        reader: &'a SearchReader,
        kernel: &'a KernelStore,
        budget: &EvalBudget,
    ) -> Result<Self, BuildError> {
        Ok(Self {
            certificate: reader.completeness_certificate(kernel, budget)?,
            grantor: Grantor::Reader { reader, kernel },
            forced_hybrid: false,
            before_final_use: None,
        })
    }

    /// A certification over a fixture projection: `epoch` supplies the current inventory epoch each time it is read, and `grant` the admission.
    #[cfg(any(test, feature = "test-support"))]
    pub fn for_test(
        certificate: CompletenessCertificate,
        epoch: &'a dyn Fn() -> String,
        grant: &'a Admission,
    ) -> Self {
        Self {
            certificate,
            grantor: Grantor::Fixed { epoch, grant },
            forced_hybrid: false,
            before_final_use: None,
        }
    }

    /// Runs `hook` after resolution proves a request and before final use validates the proof, so a test can change authority or the budget in that window.
    #[cfg(any(test, feature = "test-support"))]
    pub fn before_final_use_for_test(mut self, hook: &'a dyn Fn()) -> Self {
        self.before_final_use = Some(hook);
        self
    }

    /// Routes a proven request through hybrid retrieval, so a test compares the two routes in separate executions.
    #[cfg(any(test, feature = "test-support"))]
    pub fn forcing_hybrid_for_test(mut self) -> Self {
        self.forced_hybrid = true;
        self
    }

    fn epoch(&self) -> String {
        match &self.grantor {
            Grantor::Reader { reader, kernel } => reader.inventory_epoch(kernel),
            #[cfg(any(test, feature = "test-support"))]
            Grantor::Fixed { epoch, .. } => epoch(),
        }
    }

    /// Whether the reader's admission and family still stand.
    fn usable(&self) -> bool {
        match &self.grantor {
            Grantor::Reader { reader, .. } => reader.usable(),
            #[cfg(any(test, feature = "test-support"))]
            Grantor::Fixed { grant, .. } => !grant.invalidated.is_cancelled(),
        }
    }
}

struct LaneOutput {
    ranking: Option<LaneRanking>,
    status: LaneStatus,
}

impl LaneOutput {
    fn unavailable(reason: &'static str) -> Self {
        Self {
            ranking: None,
            status: LaneStatus::Unavailable(reason),
        }
    }

    fn undeclared() -> Self {
        Self {
            ranking: None,
            status: LaneStatus::Undeclared,
        }
    }

    fn ranked(lane: Lane, hits: Vec<LaneHit>, status: LaneStatus) -> Self {
        match LaneRanking::consolidate(lane, OCCURRENCE_ENCODING_VERSION, hits) {
            Ok(ranking) => Self {
                ranking: Some(ranking),
                status,
            },
            Err(refusal) => Self::unavailable(identity_reason(&refusal)),
        }
    }
}

/// Engine text never reaches the wire; each refusal maps to one code.
fn projection_reason(error: &ProjectionError) -> &'static str {
    match error {
        ProjectionError::Sqlite(_) => "engine",
        _ => "projection",
    }
}

fn identity_reason(refusal: &IdentityRefusal) -> &'static str {
    match refusal {
        IdentityRefusal::EncodingVersion { .. } => "encoding_version",
        IdentityRefusal::ScoreLaneMismatch { .. } => "score_lane",
        IdentityRefusal::NonFiniteScore => "non_finite_score",
        _ => "identity",
    }
}

enum LaneRefusal {
    Budget,
    Reason(&'static str),
}

fn lookup_refusal(refusal: &LookupRefusal) -> LaneRefusal {
    match refusal {
        LookupRefusal::BudgetExhausted
        | LookupRefusal::Projection(ProjectionError::Interrupted) => LaneRefusal::Budget,
        LookupRefusal::NoCheckpoint => LaneRefusal::Reason("no_checkpoint"),
        LookupRefusal::StaleCursor { .. } => LaneRefusal::Reason("stale_cursor"),
        LookupRefusal::ForeignCursor => LaneRefusal::Reason("foreign_cursor"),
        LookupRefusal::ExtractionMismatch { .. } => LaneRefusal::Reason("extraction_version"),
        LookupRefusal::SchemaMismatch => LaneRefusal::Reason("projection_identity"),
        LookupRefusal::ObjectFormatMismatch { .. } => LaneRefusal::Reason("object_format"),
        LookupRefusal::RepositoryNotIndexed => LaneRefusal::Reason("repository_not_indexed"),
        LookupRefusal::Projection(error) => LaneRefusal::Reason(projection_reason(error)),
    }
}

fn retrieval_refusal(refusal: &RetrievalRefusal) -> LaneRefusal {
    match refusal {
        RetrievalRefusal::BudgetExhausted
        | RetrievalRefusal::Projection(ProjectionError::Interrupted)
        | RetrievalRefusal::Kernel(KernelError::Deadline) => LaneRefusal::Budget,
        RetrievalRefusal::ProbesOverBound { .. } => LaneRefusal::Reason("probes_over_bound"),
        RetrievalRefusal::BatchOverBound { .. } => LaneRefusal::Reason("batch_over_bound"),
        RetrievalRefusal::Projection(error) => LaneRefusal::Reason(projection_reason(error)),
        RetrievalRefusal::Kernel(_) => LaneRefusal::Reason("kernel"),
    }
}

fn lexical_refusal(refusal: &LexicalRefusal) -> &'static str {
    match refusal {
        LexicalRefusal::InputTooLong { .. } => "input_too_long",
        LexicalRefusal::TooManyAtoms { .. } => "too_many_atoms",
    }
}

fn exhaustion(budget: &SharedBudget) -> Terminal {
    match budget.exhaustion() {
        Some(Exhaustion::Cancelled) => Terminal::Cancelled,
        Some(Exhaustion::Deadline) | None => Terminal::Deadline,
    }
}

fn check(budget: &SharedBudget) -> Result<(), Terminal> {
    if budget.is_exhausted() {
        return Err(exhaustion(budget));
    }
    Ok(())
}
/// A stored identifier outside the contract spelling is a corrupt row, not a smaller result set.
fn hit(occurrence_id: &str, raw_score: RawScore) -> Result<LaneHit, IdentityRefusal> {
    OccurrenceId::parse(occurrence_id).map(|occurrence| LaneHit {
        occurrence,
        raw_score,
    })
}

pub struct DenseRequest<'a> {
    pub generation: &'a VectorGeneration,
    /// The kernel incarnation the projection was built for, which every generation the producer reads must name.
    pub kernel_incarnation_id: &'a str,
    pub query: &'a [f32],
    pub authority: Authority<'a>,
    pub budget: &'a EvalBudget,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DenseRanking {
    /// Best first; each row carries the terms the producer judged it under, so revalidation judges the same facts.
    pub hits: Vec<(OccurrenceCandidate, f64)>,
    pub status: LaneStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenseRefusal {
    Budget,
    /// The query vector is not a member of the generation, so the lane cannot run and the answer degrades.
    QueryShape,
    /// A stored vector failed the generation's layout; the request ends typed rather than serving a ranking over corrupt rows.
    Corruption,
    Unavailable(&'static str),
}

/// One ranking producer behind the dense lane; the exhaustive f32 oracle is the first.
pub trait DenseProducer: Send + Sync {
    fn rank(
        &self,
        conn: &GuardedConn<'_>,
        kernel: &KernelStore,
        request: DenseRequest<'_>,
    ) -> Result<DenseRanking, DenseRefusal>;
}

pub struct ExhaustiveProducer {
    pub limits: DenseLimits,
}

impl DenseProducer for ExhaustiveProducer {
    fn rank(
        &self,
        conn: &GuardedConn<'_>,
        kernel: &KernelStore,
        request: DenseRequest<'_>,
    ) -> Result<DenseRanking, DenseRefusal> {
        let query = ExhaustiveQuery {
            generation: request.generation,
            metric: Metric::InnerProduct,
            unit_norm_tolerance: self.limits.unit_norm_tolerance,
            query: request.query,
            authority: request.authority,
            bounds: OracleBounds {
                k: self.limits.k,
                page_rows: self.limits.page_rows,
                max_rows: self.limits.max_rows,
            },
        };
        let ranking = exhaustive(conn, kernel, &query, request.budget).map_err(oracle_refusal)?;
        let status = match ranking.completion {
            DenseCompletion::Incomplete(DenseIncompleteReason::RowBound) => {
                LaneStatus::incomplete("row_bound")
            }
            completion => lane_status(completion)?,
        };
        Ok(DenseRanking {
            hits: ranking
                .candidates
                .into_iter()
                .zip(ranking.ranked)
                .map(|(candidate, row)| (candidate, row.score))
                .collect(),
            status,
        })
    }
}

fn oracle_refusal(refusal: OracleRefusal) -> DenseRefusal {
    match refusal {
        OracleRefusal::BudgetExhausted
        | OracleRefusal::Projection(ProjectionError::Interrupted)
        | OracleRefusal::Kernel(KernelError::Deadline) => DenseRefusal::Budget,
        OracleRefusal::Query(_) => DenseRefusal::QueryShape,
        OracleRefusal::StoredRow { .. } | OracleRefusal::Unreadable { .. } => {
            DenseRefusal::Corruption
        }
        OracleRefusal::ReadFailed { .. } => DenseRefusal::Unavailable("read_failed"),
        OracleRefusal::BatchOverBound { .. } => DenseRefusal::Unavailable("batch_over_bound"),
        OracleRefusal::HeapOverBound { .. } => DenseRefusal::Unavailable("heap_over_bound"),
        OracleRefusal::Projection(error) => DenseRefusal::Unavailable(projection_reason(&error)),
        OracleRefusal::Kernel(_) => DenseRefusal::Unavailable("kernel"),
    }
}

/// A complete walk serves; a coverage shortfall serves marked incomplete; an ended budget ends the request; every other stop degrades the lane with its reason. The exhaustive producer keeps its rows at the row bound and serves that stop itself.
fn lane_status(completion: DenseCompletion) -> Result<LaneStatus, DenseRefusal> {
    let reason = match completion {
        DenseCompletion::Complete => return Ok(LaneStatus::Complete),
        DenseCompletion::Incomplete(DenseIncompleteReason::DenseCoverageShortfall) => {
            return Ok(LaneStatus::incomplete("coverage_shortfall"));
        }
        DenseCompletion::Incomplete(DenseIncompleteReason::BudgetExhausted) => {
            return Err(DenseRefusal::Budget);
        }
        DenseCompletion::Incomplete(DenseIncompleteReason::RowBound) => "row_bound",
        DenseCompletion::Incomplete(DenseIncompleteReason::KernelIncarnationChanged) => {
            "kernel_incarnation_changed"
        }
        DenseCompletion::Incomplete(DenseIncompleteReason::SnapshotChanged) => "snapshot_changed",
        DenseCompletion::Incomplete(DenseIncompleteReason::BatchBytes) => "batch_bytes",
        DenseCompletion::Incomplete(DenseIncompleteReason::HeapBytes) => "heap_bytes",
    };
    Err(DenseRefusal::Unavailable(reason))
}

/// Bounds of the compressed producer beyond [`DenseLimits`]; RP2.9 approves the values before a view is installed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompressedLimits {
    /// How the quantized pool's size follows from the lane's `k`.
    pub candidates: CandidatePolicy,
    pub scan: ScanBounds,
    /// Rows and tombstones the view's layers may carry together.
    pub max_entries: NonZeroUsize,
    pub max_layers: NonZeroUsize,
    pub max_pinned_bytes: u64,
    pub max_read_bytes: u64,
}

impl CompressedLimits {
    /// The pool `k` and the policy give; one kernel eligibility batch must be able to judge it whole.
    pub fn capacity(&self, dense: &DenseLimits) -> Result<CandidateCapacity, LimitsRefusal> {
        let capacity = CandidateCapacity::new(dense.k.get(), self.candidates)
            .map_err(LimitsRefusal::DenseCapacity)?
            .ok_or(LimitsRefusal::Dense {
                bound: "k",
                value: 0,
            })?;
        for (bound, value) in [
            ("candidates", capacity.candidates().get()),
            ("scan_page_rows", self.scan.page_rows.get()),
        ] {
            if value > MAX_ELIGIBILITY_CANDIDATES {
                return Err(LimitsRefusal::Dense { bound, value });
            }
        }
        Ok(capacity)
    }
}

/// A verified composition the dense lane ranks through, the grant its ledger charges are taken under, the activation grant that admits compressed use, and the producer's bounds.
#[derive(Clone)]
pub struct DenseVectors {
    view: Arc<PinnedVectors>,
    grant: Admission,
    activation: ActivationGrant,
    limits: CompressedLimits,
    #[cfg(any(test, feature = "test-support"))]
    observe: Option<DenseObserver>,
}

/// A test's view of the ranking's progress, run on the blocking thread that ranks.
#[cfg(any(test, feature = "test-support"))]
pub type DenseObserver = Arc<dyn Fn(RescoreEvent<'_>) + Send + Sync>;

impl DenseVectors {
    /// `activation` comes from [`crate::projection_gates::HookGate::admit_compressed_activation`]; installation refuses it once withdrawn, and a request whose ranking starts or finishes after the withdrawal degrades the lane as `activation_revoked`.
    pub fn new(
        view: Arc<PinnedVectors>,
        grant: Admission,
        activation: ActivationGrant,
        limits: CompressedLimits,
    ) -> Self {
        Self {
            view,
            grant,
            activation,
            limits,
            #[cfg(any(test, feature = "test-support"))]
            observe: None,
        }
    }

    /// The verified view this lane ranks through.
    pub fn view(&self) -> &Arc<PinnedVectors> {
        &self.view
    }

    /// Runs `observe` at every scan window and rescore event, on the blocking thread that ranks, so a test can hold the physical work there.
    #[cfg(any(test, feature = "test-support"))]
    pub fn with_observer_for_test(mut self, observe: DenseObserver) -> Self {
        self.observe = Some(observe);
        self
    }

    #[cfg(any(test, feature = "test-support"))]
    fn observe(&self, event: RescoreEvent<'_>) {
        if let Some(observe) = &self.observe {
            observe(event);
        }
    }

    #[cfg(not(any(test, feature = "test-support")))]
    fn observe(&self, _event: RescoreEvent<'_>) {}
}

/// The compressed producer: one quantized pool over the view's pinned codes, rescored from the same pinned original rows.
/// The producer owns a clone of the view's `Arc`, so a unit that moves the producer into its work keeps the view's pins and charges until that work returns.
pub struct CompressedProducer {
    pub limits: DenseLimits,
    pub vectors: DenseVectors,
}

impl DenseProducer for CompressedProducer {
    fn rank(
        &self,
        conn: &GuardedConn<'_>,
        kernel: &KernelStore,
        request: DenseRequest<'_>,
    ) -> Result<DenseRanking, DenseRefusal> {
        let vectors = &self.vectors;
        // Installation checked the pool against the route's limits; this check covers a producer built outside the handler and a request whose limits were read before a concurrent reinstallation.
        let capacity = vectors
            .limits
            .capacity(&self.limits)
            .map_err(|_| DenseRefusal::Unavailable("capacity"))?;
        let expected = ExpectedVectors {
            generation: request.generation,
            kernel_incarnation_id: request.kernel_incarnation_id,
            metric: Metric::InnerProduct,
            unit_norm_tolerance: self.limits.unit_norm_tolerance,
            recipe: ScalarRecipe::SymmetricInt8V1,
            checkpoint: None,
        };
        let compressed = CompressedRequest {
            expected: &expected,
            query: request.query,
            authority: request.authority,
            capacity,
            bounds: vectors.limits.scan,
            max_entries: vectors.limits.max_entries,
            max_layers: vectors.limits.max_layers,
            max_pinned_bytes: vectors.limits.max_pinned_bytes,
            max_read_bytes: vectors.limits.max_read_bytes,
            activation: &vectors.activation,
        };
        let mut observe = |event: RescoreEvent<'_>| vectors.observe(event);
        let ranking = rank_compressed(
            &vectors.view,
            conn,
            kernel,
            &compressed,
            request.budget,
            &vectors.grant,
            &mut observe,
        )
        .map_err(compressed_refusal)?;
        let status = lane_status(ranking.pool.ranking.completion)?;
        let Rescored { ranked, candidates } = ranking.rescored;
        Ok(DenseRanking {
            hits: candidates
                .into_iter()
                .zip(ranked)
                .map(|(candidate, row)| (candidate, row.score))
                .collect(),
            status,
        })
    }
}

/// Installed vectors need declared dense limits whose `unit_norm_tolerance` matches the view bit for bit and whose `k` gives an admissible pool.
fn check_pair(
    limits: Option<&QueryRouteLimits>,
    vectors: &DenseVectors,
) -> Result<(), LimitsRefusal> {
    let dense = limits
        .and_then(|limits| limits.dense)
        .ok_or(LimitsRefusal::DenseUndeclared)?;
    let view = vectors.view.layout().unit_norm_tolerance;
    if dense.unit_norm_tolerance.to_bits() != view.to_bits() {
        return Err(LimitsRefusal::DenseToleranceMismatch {
            route: dense.unit_norm_tolerance,
            view,
        });
    }
    vectors.limits.capacity(&dense).map(|_| ())
}

fn compressed_refusal(refusal: CompressedRefusal) -> DenseRefusal {
    match refusal {
        CompressedRefusal::Budget => DenseRefusal::Budget,
        CompressedRefusal::ActivationRevoked => DenseRefusal::Unavailable("activation_revoked"),
        CompressedRefusal::Query(_)
        | CompressedRefusal::Candidates(CandidateRefusal::Query { .. }) => DenseRefusal::QueryShape,
        CompressedRefusal::Candidates(CandidateRefusal::Layered(LayeredRefusal::Oracle(
            refusal,
        ))) => oracle_refusal(refusal),
        CompressedRefusal::Corrupt { .. } => DenseRefusal::Corruption,
        CompressedRefusal::Io { .. } => DenseRefusal::Unavailable("read_failed"),
        CompressedRefusal::Quarantined { .. } => DenseRefusal::Unavailable("quarantined"),
        CompressedRefusal::Identity { .. } => DenseRefusal::Unavailable("identity"),
        CompressedRefusal::Layers { .. }
        | CompressedRefusal::PinnedBytes { .. }
        | CompressedRefusal::ReadBytes { .. } => DenseRefusal::Unavailable("view_bound"),
        CompressedRefusal::Reservation { .. } => DenseRefusal::Unavailable("reservation"),
        CompressedRefusal::Candidates(
            CandidateRefusal::Codes { .. }
            | CandidateRefusal::CodeRows { .. }
            | CandidateRefusal::Layered(_),
        ) => DenseRefusal::Unavailable("layers"),
    }
}

/// What the route learned about the dense lane before the blocking scan was submitted.
pub enum DenseLane<'a> {
    Undeclared,
    /// The embedding lane produced no query vector; the answer degrades to the other lanes.
    Unavailable(&'static str),
    Ready {
        query: &'a [f32],
        generation_id: &'a str,
        producer: &'a dyn DenseProducer,
    },
}

impl DenseLane<'_> {
    /// The same lane for another pass of [`execute`].
    fn again(&self) -> Self {
        match *self {
            Self::Undeclared => Self::Undeclared,
            Self::Unavailable(reason) => Self::Unavailable(reason),
            Self::Ready {
                query,
                generation_id,
                producer,
            } => Self::Ready {
                query,
                generation_id,
                producer,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbedFailure {
    /// When the lane is starting, disabled, failing, busy, rejects the input, or serves another identity, the dense lane degrades.
    Unavailable(&'static str),
    /// Inference ran and failed or broke an invariant; seen before the share ends, it ends the request typed.
    Faulted,
}

/// One query embedding. The route awaits it for at most the embedding's share of the request's budget and submits its blocking scan work once that wait ends, so the future can be dropped ahead of `deadline`.
pub trait QueryEmbedder: Send + Sync {
    /// Embeds `text`, finishing by `deadline`, the request's own deadline and not the end of the share.
    fn embed<'a>(
        &'a self,
        text: &'a str,
        deadline: tokio::time::Instant,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = EmbedResult> + Send + 'a>>;
}

/// A full query queue degrades the lane as busy. A wait that reaches `deadline` reads as busy too, but the route ends its own wait earlier, at the embedding's share, and reports `slow`.
impl QueryEmbedder for LocalEmbeddingsComponent {
    fn embed<'a>(
        &'a self,
        text: &'a str,
        deadline: tokio::time::Instant,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = EmbedResult> + Send + 'a>> {
        Box::pin(embed_ready_query(self, text, deadline))
    }
}

async fn embed_ready_query(
    component: &LocalEmbeddingsComponent,
    text: &str,
    deadline: tokio::time::Instant,
) -> Result<Vec<f32>, EmbedFailure> {
    let lane = match component.status() {
        LocalEmbeddingsStatus::Ready(lane) => lane,
        LocalEmbeddingsStatus::Idle | LocalEmbeddingsStatus::Starting => {
            return Err(EmbedFailure::Unavailable("starting"));
        }
        LocalEmbeddingsStatus::Disabled { .. } => {
            return Err(EmbedFailure::Unavailable("disabled"));
        }
        LocalEmbeddingsStatus::Failing { .. } => {
            return Err(EmbedFailure::Unavailable("failing"));
        }
    };
    let admitted = component
        .preflight_embedding_for_lane(&lane, text)
        .map_err(embed_refusal)?;
    component
        .embed_query(&admitted, deadline)
        .await
        .map_err(embed_refusal)
}

fn embed_refusal(refusal: DenseUnavailable) -> EmbedFailure {
    match refusal {
        DenseUnavailable::LaneUnavailable { state } => EmbedFailure::Unavailable(match state {
            LaneUnavailableState::Starting => "starting",
            LaneUnavailableState::Unsupported | LaneUnavailableState::Disabled => "disabled",
            LaneUnavailableState::Failing => "failing",
        }),
        DenseUnavailable::LaneBusy { .. } => EmbedFailure::Unavailable("busy"),
        DenseUnavailable::IdentityChanged => EmbedFailure::Unavailable("lane_changed"),
        DenseUnavailable::EmptyInput
        | DenseUnavailable::ByteOverflow { .. }
        | DenseUnavailable::ZeroTokens { .. }
        | DenseUnavailable::TokenOverflow { .. }
        | DenseUnavailable::CountUnavailable(InferenceFailureKind::Input)
        | DenseUnavailable::Inference(InferenceFailureKind::Input) => {
            EmbedFailure::Unavailable("input")
        }
        DenseUnavailable::CountUnavailable(
            InferenceFailureKind::Execution
            | InferenceFailureKind::Artifact
            | InferenceFailureKind::Invariant,
        )
        | DenseUnavailable::Inference(
            InferenceFailureKind::Execution
            | InferenceFailureKind::Artifact
            | InferenceFailureKind::Invariant,
        ) => EmbedFailure::Faulted,
    }
}

/// Whether the text outside `query`'s selector mentions analyzes to at least one lexical atom; punctuation alone is not prose, so it declares no dense lane.
fn has_prose(intent: &Intent, query: &str, limits: &QueryRouteLimits) -> bool {
    match analyze_segments(&intent.lexical_segments(query), lexical_bounds(limits)) {
        Ok(analysis) => !analysis.is_empty(),
        Err(_) => true,
    }
}

fn lexical_bounds(limits: &QueryRouteLimits) -> LexicalBounds {
    LexicalBounds {
        max_input_bytes: limits.query_bytes,
        max_atoms: limits.probes,
    }
}

fn selector_bounds(limits: &QueryRouteLimits) -> SelectorBounds {
    SelectorBounds {
        max_input_bytes: limits.query_bytes,
        max_value_bytes: limits.query_bytes,
        // Every selector spends at least four request bytes, so this bounds the mentions a request can name without refusing any request `query_bytes` admits; the probe bound on `id:` selectors stays with the exact lane.
        max_selectors: limits.query_bytes,
    }
}

/// The dense lane's output and the terms its producer judged each hit under.
struct DenseHits {
    output: LaneOutput,
    candidates: Vec<(OccurrenceId, OccurrenceCandidate)>,
}

impl DenseHits {
    fn ended(output: LaneOutput) -> Self {
        Self {
            output,
            candidates: Vec::new(),
        }
    }
}

/// The producer judges its rows itself, so the lane is finished under the connection and only its terms join admission.
fn dense_lane(
    conn: &GuardedConn<'_>,
    kernel: &KernelStore,
    identity: &retrieval::ProjectionIdentity,
    authority: Authority<'_>,
    lane: &DenseLane<'_>,
    budget: &SharedBudget,
) -> Result<DenseHits, QueryFailure> {
    let (query, generation_id, producer) = match lane {
        DenseLane::Undeclared => return Ok(DenseHits::ended(LaneOutput::undeclared())),
        DenseLane::Unavailable(reason) => {
            return Ok(DenseHits::ended(LaneOutput::unavailable(reason)));
        }
        DenseLane::Ready {
            query,
            generation_id,
            producer,
        } => (*query, *generation_id, *producer),
    };
    let generation = VectorGeneration {
        generation_id: generation_id.to_string(),
        embedding_model: identity.embedding_model.clone(),
        tokenizer_fingerprint: identity.tokenizer_fingerprint.clone(),
        vector_dimension: identity.vector_dimension,
        generation_epoch: identity.generation_epoch,
    };
    let request = DenseRequest {
        generation: &generation,
        kernel_incarnation_id: &identity.kernel_incarnation_id,
        query,
        authority,
        budget: budget.eval(),
    };
    let ranking = match producer.rank(conn, kernel, request) {
        Ok(ranking) => ranking,
        Err(DenseRefusal::Budget) => return Err(exhaustion(budget).into()),
        Err(DenseRefusal::QueryShape) => {
            return Ok(DenseHits::ended(LaneOutput::unavailable("query_shape")));
        }
        Err(DenseRefusal::Corruption) => {
            return Err(QueryFailure::Unavailable("dense_corruption"));
        }
        Err(DenseRefusal::Unavailable(reason)) => {
            return Ok(DenseHits::ended(LaneOutput::unavailable(reason)));
        }
    };
    let mut hits = Vec::with_capacity(ranking.hits.len());
    let mut candidates = Vec::with_capacity(ranking.hits.len());
    for (candidate, score) in ranking.hits {
        let Ok(hit) = hit(&candidate.occurrence_id, RawScore::Dense(score)) else {
            return Ok(DenseHits::ended(LaneOutput::unavailable("identity")));
        };
        candidates.push((hit.occurrence, candidate));
        hits.push(hit);
    }
    Ok(DenseHits {
        output: LaneOutput::ranked(Lane::Dense, hits, ranking.status),
        candidates,
    })
}

struct ScopedHit {
    hit: LaneHit,
    candidate: OccurrenceCandidate,
}

/// A lane's projection read: work the kernel still judges, or the status that ended the lane.
enum LaneRead<T> {
    Pending(T),
    Ended(LaneStatus),
}

struct ExactHits {
    hits: Vec<ScopedHit>,
    status: LaneStatus,
}

/// The `id:` selector values the exact lane probes; the probe bound applies to their count.
fn object_ids(intent: &Intent) -> Vec<&str> {
    let selectors: Vec<&Selector> = match intent {
        Intent::Direct(selector) => vec![selector],
        Intent::Hybrid(mentions) => mentions.iter().map(|mention| &mention.selector).collect(),
    };
    selectors
        .iter()
        .filter(|selector| selector.family == Family::Id)
        .filter_map(|selector| match &selector.value {
            SelectorValue::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

fn row_candidate(row: &AssociationRow) -> OccurrenceCandidate {
    OccurrenceCandidate::new(
        row.occurrence_id.clone(),
        row.class,
        row.source_object_id.clone(),
        row.revision,
        row.source_artifact_digest.clone(),
    )
}

/// The exact lane's projection read: uncertified pages the kernel still judges, or a certified resolution whose rows the resolver already judged.
enum ExactRead {
    Pages {
        read: LaneRead<ExactHits>,
        route: ExactRoute,
    },
    Resolved(ResolvedLane),
}

struct ResolvedLane {
    hits: Vec<ScopedHit>,
    status: LaneStatus,
    resolutions: Vec<Resolution>,
    route: ExactRoute,
}

impl ResolvedLane {
    /// Ends the lane at `reason`, keeping the rows earlier selectors retained.
    fn stop(&mut self, reason: &'static str) {
        self.status = if self.hits.is_empty() {
            LaneStatus::Unavailable(reason)
        } else {
            LaneStatus::incomplete(reason)
        };
    }
}

/// Every `id:` selector's attempt reads at most the lane's page budget, and retains at most the rows those pages hold, up to one kernel batch, and at most the response's bytes.
fn resolve_bounds(limits: &QueryRouteLimits) -> ResolveBounds {
    let rows = limits.exact_page_rows.saturating_mul(limits.exact_pages);
    ResolveBounds {
        page_rows: limits.exact_page_rows,
        max_rows: rows,
        max_pages: limits.exact_pages,
        max_retained: rows
            .min(NonZeroUsize::new(MAX_ELIGIBILITY_CANDIDATES).expect("positive kernel cap")),
        max_retained_bytes: limits.response_bytes,
    }
}

/// What the exact lane reads under: the projection connection, the kernel, and the request's authority, limits, and budget.
#[derive(Clone, Copy)]
struct ExactScope<'a> {
    conn: &'a GuardedConn<'a>,
    kernel: &'a KernelStore,
    authority: Authority<'a>,
    limits: &'a QueryRouteLimits,
    budget: &'a SharedBudget,
}

fn exact_lane(
    scope: ExactScope<'_>,
    kernel_incarnation_id: &str,
    exact: &ExactAuthority<'_>,
    intent: &Intent,
) -> Result<ExactRead, QueryFailure> {
    let object_ids = object_ids(intent);
    if object_ids.is_empty() {
        return Ok(ExactRead::Pages {
            read: LaneRead::Ended(LaneStatus::Undeclared),
            route: ExactRoute::Undeclared,
        });
    }
    if object_ids.len() > scope.limits.probes.get() {
        return Err(QueryFailure::InvalidQuery(format!(
            "{} selectors exceed the {} probe bound",
            object_ids.len(),
            scope.limits.probes
        )));
    }
    let uncertified = match exact {
        ExactAuthority::Uncertified(uncertified) => uncertified.clone(),
        ExactAuthority::Certified(certification) if !certification.usable() => {
            Uncertified::Withdrawn
        }
        ExactAuthority::Certified(certification) => {
            let lane = resolve_lane(scope, certification, intent, &object_ids)?;
            match lane.route {
                ExactRoute::Uncertified(uncertified) => uncertified,
                _ => return Ok(ExactRead::Resolved(lane)),
            }
        }
    };
    Ok(ExactRead::Pages {
        read: exact_read(
            scope.conn,
            kernel_incarnation_id,
            &object_ids,
            scope.limits,
            scope.budget,
        )?,
        route: ExactRoute::Uncertified(uncertified),
    })
}

/// Resolves each `id:` selector under one certification, then routes the request. A refusal on a later selector ends the lane with the rows earlier selectors retained; a certificate refused at the first selector, or an admission withdrawn before final use, routes the lane to uncertified page reads.
fn resolve_lane(
    scope: ExactScope<'_>,
    certification: &ExactCertification<'_>,
    intent: &Intent,
    object_ids: &[&str],
) -> Result<ResolvedLane, QueryFailure> {
    let budget = scope.budget;
    let whole = matches!(intent, Intent::Direct(_));
    let intent = if whole {
        RequestIntent::WholeRequest
    } else {
        RequestIntent::Mention
    };
    let bounds = resolve_bounds(scope.limits);
    let epoch = certification.epoch();
    let authority = retrieval::exact::Authority {
        project: scope.authority.project,
        destination: scope.authority.destination,
        inventory_epoch: &epoch,
    };
    let mut lane = ResolvedLane {
        hits: Vec::new(),
        status: LaneStatus::Complete,
        resolutions: Vec::new(),
        route: ExactRoute::Hybrid(HybridCause::Unproven),
    };
    for object_id in object_ids {
        let request = ResolveRequest {
            query: ExactQuery::CanonicalObject(object_id.as_bytes()),
            intent,
            certificate: &certification.certificate,
            authority,
            bounds,
        };
        let resolution = match resolve(scope.conn, scope.kernel, &request, budget.eval()) {
            Ok(resolution) => resolution,
            Err(ResolveRefusal::BudgetExhausted) => return Err(exhaustion(budget).into()),
            Err(ResolveRefusal::Certificate(refusal)) if lane.resolutions.is_empty() => {
                lane.route = ExactRoute::Uncertified(Uncertified::Refused(refusal));
                return Ok(lane);
            }
            Err(refusal) => {
                lane.stop(match &refusal {
                    ResolveRefusal::Lookup(refusal) => match lookup_refusal(refusal) {
                        LaneRefusal::Budget => return Err(exhaustion(budget).into()),
                        LaneRefusal::Reason(reason) => reason,
                    },
                    ResolveRefusal::Projection(error) => projection_reason(error),
                    ResolveRefusal::Certificate(_) => "certificate",
                    ResolveRefusal::Kernel(_) => "kernel",
                    ResolveRefusal::BudgetExhausted
                    | ResolveRefusal::PageOverBound
                    | ResolveRefusal::RetainedOverBound => "exact_bound",
                });
                break;
            }
        };
        let retained = Arc::clone(&resolution.retained);
        let stop = match resolution.completion {
            ExactCompletion::Complete | ExactCompletion::NoMatch => None,
            ExactCompletion::Incomplete(ExactIncompleteReason::BudgetExhausted) => {
                return Err(exhaustion(budget).into());
            }
            ExactCompletion::Incomplete(ExactIncompleteReason::KernelIncarnationChanged) => {
                Some("kernel_incarnation_changed")
            }
            ExactCompletion::Incomplete(ExactIncompleteReason::RowBound) => Some("row_bound"),
            ExactCompletion::Incomplete(ExactIncompleteReason::PageBound) => Some("page_bound"),
            ExactCompletion::Incomplete(ExactIncompleteReason::RetentionExhausted) => {
                Some("retention_bound")
            }
        };
        lane.resolutions.push(resolution);
        let mut identity = false;
        for row in retained.iter() {
            match hit(&row.occurrence_id, RawScore::Exact) {
                Ok(hit) => lane.hits.push(ScopedHit {
                    hit,
                    candidate: row_candidate(row),
                }),
                Err(_) => identity = true,
            }
        }
        if identity {
            lane.stop("identity");
            break;
        }
        if let Some(reason) = stop
            && lane.status == LaneStatus::Complete
        {
            lane.status = LaneStatus::incomplete(reason);
        }
    }
    lane.route = match (whole, lane.resolutions.as_slice()) {
        (false, _) => ExactRoute::Hybrid(HybridCause::Mention),
        (true, [resolution]) => route(scope, certification, resolution)?,
        (true, _) => ExactRoute::Hybrid(HybridCause::Unproven),
    };
    Ok(lane)
}

/// The route of a whole-request resolution. Final use runs under the lane's read, after the admission check and a budget poll; it is the authorization linearization point of a direct answer.
fn route(
    scope: ExactScope<'_>,
    certification: &ExactCertification<'_>,
    resolution: &Resolution,
) -> Result<ExactRoute, QueryFailure> {
    let Some(proof) = &resolution.proof else {
        return Ok(ExactRoute::Hybrid(HybridCause::Unproven));
    };
    if certification.forced_hybrid {
        return Ok(ExactRoute::Hybrid(HybridCause::Forced));
    }
    if let Some(hook) = certification.before_final_use {
        hook();
    }
    check(scope.budget)?;
    if !certification.usable() {
        return Ok(ExactRoute::Uncertified(Uncertified::Withdrawn));
    }
    let epoch = certification.epoch();
    let authority = retrieval::exact::Authority {
        project: scope.authority.project,
        destination: scope.authority.destination,
        inventory_epoch: &epoch,
    };
    match validate_for_use(
        scope.conn,
        scope.kernel,
        proof,
        authority,
        scope.budget.eval(),
    ) {
        Ok(Ok(())) if certification.usable() => Ok(ExactRoute::Direct),
        Ok(Ok(())) => Ok(ExactRoute::Uncertified(Uncertified::Withdrawn)),
        Ok(Err(ProofInvalidation::BudgetExhausted)) => Err(exhaustion(scope.budget).into()),
        Ok(Err(invalidation)) => Ok(ExactRoute::Hybrid(HybridCause::FinalUse(invalidation))),
        Err(_) if scope.budget.is_exhausted() => Err(exhaustion(scope.budget).into()),
        Err(_) => Err(QueryFailure::Unavailable("exact_final_use")),
    }
}

fn exact_read(
    conn: &GuardedConn<'_>,
    kernel_incarnation_id: &str,
    object_ids: &[&str],
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
) -> Result<LaneRead<ExactHits>, QueryFailure> {
    let context = LookupContext {
        kernel_incarnation_id,
        page_rows: limits.exact_page_rows,
        budget: budget.eval(),
    };
    let mut hits = Vec::new();
    let mut status = LaneStatus::Complete;
    for object_id in object_ids {
        let query = ExactQuery::CanonicalObject(object_id.as_bytes());
        let mut cursor = None;
        for _ in 0..limits.exact_pages.get() {
            let page = match page(conn, &context, &query, cursor.as_ref()) {
                Ok(page) => page,
                Err(refusal) => {
                    return match lookup_refusal(&refusal) {
                        LaneRefusal::Budget => Err(exhaustion(budget).into()),
                        LaneRefusal::Reason(reason) => {
                            Ok(LaneRead::Ended(LaneStatus::Unavailable(reason)))
                        }
                    };
                }
            };
            for row in page.rows.iter().filter(|row| row.tombstone.is_none()) {
                let Ok(hit) = hit(&row.occurrence_id, RawScore::Exact) else {
                    return Ok(LaneRead::Ended(LaneStatus::Unavailable("identity")));
                };
                hits.push(ScopedHit {
                    hit,
                    candidate: row_candidate(row),
                });
            }
            cursor = page.next;
            if cursor.is_none() {
                break;
            }
        }
        if cursor.is_some() {
            status = LaneStatus::incomplete("page_bound");
        }
    }
    Ok(LaneRead::Pending(ExactHits { hits, status }))
}

fn lexical_read<'c>(
    conn: &'c GuardedConn<'c>,
    intent: &Intent,
    query: &str,
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
) -> Result<LaneRead<Scan<'c>>, QueryFailure> {
    let segments = match intent {
        Intent::Direct(_) => Vec::new(),
        Intent::Hybrid(_) => intent.lexical_segments(query),
    };
    let analysis = match analyze_segments(&segments, lexical_bounds(limits)) {
        Ok(analysis) => analysis,
        Err(refusal) => {
            return Ok(LaneRead::Ended(LaneStatus::Unavailable(lexical_refusal(
                &refusal,
            ))));
        }
    };
    if analysis.is_empty() {
        return Ok(LaneRead::Ended(LaneStatus::Undeclared));
    }
    let probes = compile(&analysis);
    match scan(
        conn,
        &probes,
        limits.lexical_retrieval_bounds(),
        budget.eval(),
    ) {
        Ok(scanned) => Ok(LaneRead::Pending(scanned)),
        Err(refusal) => match retrieval_refusal(&refusal) {
            LaneRefusal::Budget => Err(exhaustion(budget).into()),
            LaneRefusal::Reason(reason) => Ok(LaneRead::Ended(LaneStatus::Unavailable(reason))),
        },
    }
}

enum Judged {
    Eligible {
        eligible: BTreeSet<OccurrenceId>,
        /// Every batch's verdicts under the first batch's snapshot and incarnation, which
        /// every later batch matched or the judgement would have moved; `None` when no
        /// candidate was judged.
        report: Option<EligibilityReport>,
    },
    /// The batch whose state differed from the first batch's, with its reason.
    Moved(&'static str, EligibilityReport),
    Kernel,
}

/// Judges `candidates` in `validation_batch` slices, refusing to join verdicts from different kernel snapshots or incarnations.
///
/// `between_batches` runs before every slice after the first; the caller gates the first slice itself.
fn judge_eligible(
    kernel: &KernelStore,
    authority: Authority<'_>,
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
    candidates: &[(OccurrenceId, &OccurrenceCandidate)],
    mut between_batches: impl FnMut() -> Result<(), QueryFailure>,
) -> Result<Judged, QueryFailure> {
    let mut snapshot = None;
    let mut incarnation = None;
    let mut merged: Option<EligibilityReport> = None;
    for (index, batch) in candidates.chunks(limits.validation_batch.get()).enumerate() {
        if index > 0 {
            between_batches()?;
        }
        let terms: Vec<OccurrenceCandidate> =
            batch.iter().map(|(_, terms)| (*terms).clone()).collect();
        let (report, moved) = match judge_tracked(
            kernel,
            authority,
            &terms,
            budget.eval(),
            &mut snapshot,
            &mut incarnation,
        ) {
            Ok(judged) => judged,
            Err(KernelError::Deadline) => return Err(exhaustion(budget).into()),
            Err(_) => return Ok(Judged::Kernel),
        };
        match moved {
            Some(AuthorityMoved::Incarnation) => {
                return Ok(Judged::Moved("kernel_incarnation_changed", report));
            }
            Some(AuthorityMoved::Snapshot) => {
                return Ok(Judged::Moved("snapshot_changed", report));
            }
            None => {}
        }
        match &mut merged {
            Some(merged) => merged.occurrences.extend(report.occurrences),
            None => merged = Some(report),
        }
    }
    let eligible = candidates
        .iter()
        .zip(merged.iter().flat_map(|report| &report.occurrences))
        .filter(|(_, judged)| judged.disposition == Disposition::Eligible)
        .map(|((occurrence, _), _)| *occurrence)
        .collect();
    Ok(Judged::Eligible {
        eligible,
        report: merged,
    })
}

/// Judges the exact lane's rows under the request's authority before any position is assigned, so a row the caller may not see earns no position and consumes no union slot.
fn admit_exact(
    kernel: &KernelStore,
    authority: Authority<'_>,
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
    read: LaneRead<ExactHits>,
    route: ExactRoute,
    terms: &mut BTreeMap<OccurrenceId, OccurrenceCandidate>,
) -> Result<(LaneOutput, ExactReport), QueryFailure> {
    let ExactHits { hits, status } = match read {
        LaneRead::Pending(hits) => hits,
        LaneRead::Ended(status) => {
            return Ok((
                LaneOutput {
                    ranking: None,
                    status,
                },
                ExactReport {
                    rows: Vec::new(),
                    admission: ExactAdmission::NotJudged,
                    resolutions: Vec::new(),
                    route,
                },
            ));
        }
    };
    let rows: Vec<OccurrenceCandidate> =
        hits.iter().map(|scoped| scoped.candidate.clone()).collect();
    let candidates: Vec<(OccurrenceId, &OccurrenceCandidate)> = hits
        .iter()
        .map(|scoped| (scoped.hit.occurrence, &scoped.candidate))
        .collect();
    let (output, admission) =
        match judge_eligible(kernel, authority, limits, budget, &candidates, || {
            check(budget).map_err(Into::into)
        })? {
            Judged::Eligible { eligible, report } => {
                let mut ranked = Vec::new();
                for scoped in hits {
                    if eligible.contains(&scoped.hit.occurrence) {
                        terms.insert(scoped.hit.occurrence, scoped.candidate);
                        ranked.push(scoped.hit);
                    }
                }
                (
                    LaneOutput::ranked(Lane::Exact, ranked, status),
                    report.map_or(ExactAdmission::NotJudged, ExactAdmission::Judged),
                )
            }
            Judged::Moved(reason, report) => (
                LaneOutput::unavailable(reason),
                ExactAdmission::Moved(report),
            ),
            Judged::Kernel => (
                LaneOutput::unavailable("kernel"),
                ExactAdmission::KernelError,
            ),
        };
    Ok((
        output,
        ExactReport {
            rows,
            admission,
            resolutions: Vec::new(),
            route,
        },
    ))
}

/// The resolver judged every retained row, so a resolved lane takes no further admission and ranks every retained row before any downstream bound.
fn admit_resolved(
    lane: ResolvedLane,
    terms: &mut BTreeMap<OccurrenceId, OccurrenceCandidate>,
) -> (LaneOutput, ExactReport) {
    let ResolvedLane {
        hits,
        status,
        resolutions,
        route,
    } = lane;
    let report = ExactReport {
        rows: hits.iter().map(|scoped| scoped.candidate.clone()).collect(),
        admission: ExactAdmission::Resolved,
        resolutions,
        route,
    };
    if matches!(status, LaneStatus::Unavailable(_)) {
        return (
            LaneOutput {
                ranking: None,
                status,
            },
            report,
        );
    }
    let mut ranked = Vec::with_capacity(hits.len());
    for scoped in hits {
        terms.insert(scoped.hit.occurrence, scoped.candidate);
        ranked.push(scoped.hit);
    }
    (LaneOutput::ranked(Lane::Exact, ranked, status), report)
}

fn admit_lexical(
    kernel: &KernelStore,
    authority: Authority<'_>,
    budget: &SharedBudget,
    read: LaneRead<Scan<'_>>,
    terms: &mut BTreeMap<OccurrenceId, OccurrenceCandidate>,
) -> Result<LaneOutput, QueryFailure> {
    let scanned = match read {
        LaneRead::Pending(scanned) => scanned,
        LaneRead::Ended(status) => {
            return Ok(LaneOutput {
                ranking: None,
                status,
            });
        }
    };
    let retrieval = match admit(scanned, kernel, authority, budget.eval()) {
        Ok(retrieval) => retrieval,
        Err(refusal) => {
            return match retrieval_refusal(&refusal) {
                LaneRefusal::Budget => Err(exhaustion(budget).into()),
                LaneRefusal::Reason(reason) => Ok(LaneOutput::unavailable(reason)),
            };
        }
    };
    let status = match retrieval.completion {
        Completion::Complete | Completion::Empty => LaneStatus::Complete,
        Completion::Incomplete(IncompleteReason::BudgetExhausted) => {
            return Err(exhaustion(budget).into());
        }
        Completion::Incomplete(
            reason @ (IncompleteReason::ScanBound
            | IncompleteReason::CommonTerms
            | IncompleteReason::RankBudget
            | IncompleteReason::AcceptedBound),
        ) => lexical_incomplete(reason, &retrieval.reasons),
        Completion::Incomplete(IncompleteReason::KernelIncarnationChanged) => {
            return Ok(LaneOutput::unavailable("kernel_incarnation_changed"));
        }
        Completion::Incomplete(IncompleteReason::SnapshotChanged) => {
            return Ok(LaneOutput::unavailable("snapshot_changed"));
        }
    };
    let mut ranked = Vec::with_capacity(retrieval.contributions.len());
    for contribution in &retrieval.contributions {
        let Ok(hit) = hit(
            &contribution.occurrence_id,
            RawScore::Lexical(contribution.rank),
        ) else {
            return Ok(LaneOutput::unavailable("identity"));
        };
        terms.insert(hit.occurrence, contribution.occurrence_candidate());
        ranked.push(hit);
    }
    Ok(LaneOutput::ranked(Lane::Lexical, ranked, status))
}

struct Scanned {
    exact: ExactRead,
    /// The admitted lexical lane and the candidate terms its contributions were judged on.
    lexical: (LaneOutput, BTreeMap<OccurrenceId, OccurrenceCandidate>),
    dense: DenseHits,
}

/// The lanes' admitted rankings before fusion assigns positions, with the
/// request context they were judged under so [`select`] cannot be given another.
/// The rankings are read-only: `terms` covers exactly their hits.
pub struct Admitted<'a> {
    pub statuses: [LaneStatus; Lane::ORDER.len()],
    lanes: DeclaredLanes,
    /// The answer serves `lanes`' exact ranking directly; no other lane is declared.
    direct: bool,
    pub exact: ExactReport,
    terms: BTreeMap<OccurrenceId, OccurrenceCandidate>,
    /// The instant the request arrived, by which [`select`] judges expiry.
    now_ms: u64,
    projection: &'a SearchProjection,
    kernel: &'a KernelStore,
    authority: Authority<'a>,
    limits: &'a QueryRouteLimits,
    budget: &'a SharedBudget,
}

impl Admitted<'_> {
    pub fn lanes(&self) -> &DeclaredLanes {
        &self.lanes
    }
}

/// [`admit_lanes`] then [`select`]; the handler and the evaluator share this one path. `now_ms` is the instant the request arrived, in milliseconds since the Unix epoch.
#[allow(clippy::too_many_arguments)]
pub fn execute(
    projection: &SearchProjection,
    kernel: &KernelStore,
    authority: Authority<'_>,
    exact: ExactAuthority<'_>,
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
    query: &str,
    dense: DenseLane<'_>,
    now_ms: u64,
    mut before_phase: impl FnMut(Phase),
) -> Result<QueryOutcome, QueryFailure> {
    // A prototype of the outside seat h583. The lexical lane accepts `lexical_accepted` rows ahead of claim validation,
    // so an expired rejected approach that it ranks ahead of a live record holds a row of the lane until [`select`]
    // drops it, and as many of them as the lane accepts leave the answer empty. Where a pass dropped expired rows and
    // the lane stopped at its accepted bound with room left in the answer, the lanes are asked again with the lane
    // twice as wide and the fused union wider by as many rows. The lane ends at `lexical_scan_rows`, so a search asks
    // at most six times at the production limits (128 doubled five times is 4,096).
    let mut wider = limits.clone();
    loop {
        let admitted = admit_lanes(
            projection,
            kernel,
            authority,
            exact.again(),
            &wider,
            budget,
            query,
            dense.again(),
            now_ms,
            &mut before_phase,
        )?;
        let outcome = select(admitted, &mut before_phase)?;
        let cut = matches!(
            &outcome.statuses[lane_slot(Lane::Lexical)],
            LaneStatus::Incomplete { reason, also }
                if *reason == "accepted_bound" || also.contains(&"accepted_bound")
        );
        let accepted = wider
            .lexical_accepted
            .get()
            .saturating_mul(2)
            .min(limits.lexical_scan_rows.get());
        if outcome.expired == 0
            || !cut
            || outcome.truncated
            || accepted <= wider.lexical_accepted.get()
        {
            return Ok(outcome);
        }
        let more = accepted - limits.lexical_accepted.get();
        wider.lexical_accepted = NonZeroUsize::new(accepted).expect("twice a positive bound");
        wider.fused_union = limits.fused_union.saturating_add(more);
    }
}

/// Reads and judges every declared lane; ends at the admission phase.
#[allow(clippy::too_many_arguments)]
pub fn admit_lanes<'a>(
    projection: &'a SearchProjection,
    kernel: &'a KernelStore,
    authority: Authority<'a>,
    exact: ExactAuthority<'_>,
    limits: &'a QueryRouteLimits,
    budget: &'a SharedBudget,
    query: &str,
    dense: DenseLane<'_>,
    now_ms: u64,
    mut before_phase: impl FnMut(Phase),
) -> Result<Admitted<'a>, QueryFailure> {
    before_phase(Phase::Probes);
    check(budget)?;
    let intent = classify(query, selector_bounds(limits))
        .map_err(|refusal| QueryFailure::InvalidQuery(refusal.to_string()))?;

    // An uncertified exact lane runs only projection statements while the connection is held and takes its kernel readers after it is released; a certified one judges each page it resolves and validates a proof for final use under the connection. The lexical lane reads each candidate's occurrence row just before the kernel judges it, and the dense oracle judges each page it scores, so both read the kernel under the connection.
    let read = projection.read_under(budget, |conn| {
        let Some((identity, _)) = retrieval::batch::read_identity_and_checkpoint(conn)? else {
            return Ok(Err(QueryFailure::Unavailable("no_identity")));
        };
        let mut phases = || -> Result<Scanned, QueryFailure> {
            before_phase(Phase::Exact);
            check(budget)?;
            let scope = ExactScope {
                conn,
                kernel,
                authority,
                limits,
                budget,
            };
            let exact = exact_lane(scope, &identity.kernel_incarnation_id, &exact, &intent)?;
            if matches!(&exact, ExactRead::Resolved(lane) if lane.route == ExactRoute::Direct) {
                return Ok(Scanned {
                    exact,
                    lexical: (LaneOutput::undeclared(), BTreeMap::new()),
                    dense: DenseHits::ended(LaneOutput::undeclared()),
                });
            }
            before_phase(Phase::Lexical);
            check(budget)?;
            let lexical = lexical_read(conn, &intent, query, limits, budget)?;
            let mut lexical_terms = BTreeMap::new();
            let lexical = admit_lexical(kernel, authority, budget, lexical, &mut lexical_terms)?;
            before_phase(Phase::Dense);
            check(budget)?;
            let dense = if has_prose(&intent, query, limits) {
                dense_lane(conn, kernel, &identity, authority, &dense, budget)?
            } else {
                DenseHits::ended(LaneOutput::undeclared())
            };
            Ok(Scanned {
                exact,
                lexical: (lexical, lexical_terms),
                dense,
            })
        };
        Ok(phases())
    });
    let scanned = match read {
        Ok(result) => result?,
        Err(SearchProjectionError::Store(StoreError::Deadline)) => {
            return Err(exhaustion(budget).into());
        }
        Err(_) => return Err(QueryFailure::Unavailable("projection_read")),
    };
    let DenseHits {
        output: dense,
        candidates: dense_candidates,
    } = scanned.dense;
    let (lexical, lexical_terms) = scanned.lexical;
    if matches!(
        &scanned.exact,
        ExactRead::Pages {
            route: ExactRoute::Undeclared,
            ..
        }
    ) && lexical.status == LaneStatus::Undeclared
        && dense.status == LaneStatus::Undeclared
    {
        return Err(QueryFailure::InvalidQuery(
            "the query yields no probe".to_string(),
        ));
    }

    let mut terms: BTreeMap<OccurrenceId, OccurrenceCandidate> = BTreeMap::new();
    let (exact, exact_report) = match scanned.exact {
        ExactRead::Resolved(lane) if lane.route == ExactRoute::Direct => {
            admit_resolved(lane, &mut terms)
        }
        ExactRead::Resolved(lane) => {
            before_phase(Phase::Admission);
            check(budget)?;
            admit_resolved(lane, &mut terms)
        }
        ExactRead::Pages { read, route } => {
            before_phase(Phase::Admission);
            check(budget)?;
            admit_exact(kernel, authority, limits, budget, read, route, &mut terms)?
        }
    };
    let direct = exact_report.route == ExactRoute::Direct;
    terms.extend(lexical_terms);
    terms.extend(dense_candidates);
    if exact.ranking.is_none() && lexical.ranking.is_none() && dense.ranking.is_none() {
        return Err(QueryFailure::Unavailable("no_lane"));
    }
    let mut statuses = [const { LaneStatus::Undeclared }; Lane::ORDER.len()];
    for (lane, status) in [
        (Lane::Exact, exact.status),
        (Lane::Lexical, lexical.status),
        (Lane::Dense, dense.status),
    ] {
        statuses[lane_slot(lane)] = status;
    }
    let rankings = [exact.ranking, lexical.ranking, dense.ranking]
        .into_iter()
        .flatten();
    let lanes =
        DeclaredLanes::admit(rankings).map_err(|_| QueryFailure::Unavailable("duplicate_lane"))?;
    Ok(Admitted {
        statuses,
        lanes,
        direct,
        exact: exact_report,
        terms,
        now_ms,
        projection,
        kernel,
        authority,
        limits,
        budget,
    })
}

/// Fuses, revalidates, and materializes the response from admitted lanes. A rejected approach that had expired when the request arrived takes no place in it; the survivors keep the positions and scores that the lanes and fusion gave them.
pub fn select(
    admitted: Admitted<'_>,
    mut before_phase: impl FnMut(Phase),
) -> Result<QueryOutcome, QueryFailure> {
    let Admitted {
        statuses,
        lanes,
        direct,
        exact: exact_report,
        terms,
        now_ms,
        projection,
        kernel,
        authority,
        limits,
        budget,
    } = admitted;
    // A direct answer's occurrences passed final use when the exact lane routed it; claim validation below judges them again at the response's snapshot.
    let (fused, revalidation) = match lanes.lane(Lane::Exact).filter(|_| direct) {
        Some(ranking) if ranking.entries().len() > limits.fused_union.get() => {
            return Err(QueryFailure::Unavailable("fused_union"));
        }
        Some(ranking) => (Fused::direct(ranking, &limits.fusion), None),
        None => fuse_and_revalidate(
            lanes,
            &terms,
            kernel,
            authority,
            limits,
            budget,
            &mut before_phase,
        )?,
    };
    // A claim occurrence is served only with the canonical decision it validates to now; one the surface denies is dropped, and the survivors keep their fused positions and scores.
    let ranked: Vec<Option<&str>> = fused
        .entries()
        .iter()
        .map(|entry| {
            let candidate = &terms[entry.occurrence()];
            is_claim(candidate.class).then_some(candidate.occurrence_id.as_str())
        })
        .collect();
    let expired = std::cell::Cell::new(0_usize);
    let (references, survivors) = canonical_references(
        projection,
        kernel,
        authority,
        limits,
        budget,
        now_ms,
        &expired,
        &ranked,
        &mut before_phase,
    )?;
    let mut room = survivors;
    let fused = fused.filter(|entry| {
        let candidate = &terms[entry.occurrence()];
        let keep = room > 0
            && (!is_claim(candidate.class) || references.contains_key(&candidate.occurrence_id));
        room -= usize::from(keep);
        keep
    });

    before_phase(Phase::Materialization);
    check(budget)?;
    let degraded = statuses.iter().any(LaneStatus::degrades);
    let envelope = |entries: Vec<Value>, truncated: bool| {
        fused_envelope(&statuses, degraded, entries, truncated)
    };
    // `false` is the longer spelling, so the baseline over-counts a truncated body by one byte and never under-counts.
    let mut used = measure_json(&envelope(Vec::new(), false))
        .map_err(|_| QueryFailure::Unavailable("response_measure"))?;
    if used > limits.response_bytes.get() {
        return Err(QueryFailure::Unavailable("response_bytes"));
    }
    let mut entries = Vec::new();
    let mut truncated = false;
    for entry in fused.entries() {
        if entries.len() >= limits.result_rows.get() {
            truncated = true;
            break;
        }
        let value = entry_json(
            entry,
            references.get(&terms[entry.occurrence()].occurrence_id),
        );
        let size =
            measure_json(&value).map_err(|_| QueryFailure::Unavailable("response_measure"))? + 1;
        if used + size > limits.response_bytes.get() {
            truncated = true;
            break;
        }
        used += size;
        entries.push(value);
    }

    before_phase(Phase::Response);
    check(budget)?;
    let body = envelope(entries, truncated);
    Ok(QueryOutcome {
        statuses,
        fused,
        truncated,
        body,
        exact: exact_report,
        revalidation,
        expired: expired.get(),
    })
}

fn fuse_and_revalidate(
    lanes: DeclaredLanes,
    terms: &BTreeMap<OccurrenceId, OccurrenceCandidate>,
    kernel: &KernelStore,
    authority: Authority<'_>,
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
    before_phase: &mut impl FnMut(Phase),
) -> Result<(Fused, Option<EligibilityReport>), QueryFailure> {
    before_phase(Phase::Fusion);
    check(budget)?;
    let fused = fuse(lanes, &limits.fusion, limits.fused_union)
        .map_err(|_| QueryFailure::Unavailable("fused_union"))?;

    before_phase(Phase::Revalidation);
    check(budget)?;
    let candidates: Vec<(OccurrenceId, &OccurrenceCandidate)> = fused
        .entries()
        .iter()
        .map(|entry| {
            let occurrence = *entry.occurrence();
            let terms = terms
                .get(&occurrence)
                .expect("every fused entry came from an admitted lane hit");
            (occurrence, terms)
        })
        .collect();
    let (eligible, revalidation) =
        match judge_eligible(kernel, authority, limits, budget, &candidates, || {
            before_phase(Phase::Revalidation);
            check(budget).map_err(Into::into)
        })? {
            Judged::Eligible { eligible, report } => (eligible, report),
            Judged::Moved(reason, _) => return Err(QueryFailure::Unavailable(reason)),
            Judged::Kernel => return Err(QueryFailure::Unavailable("eligibility")),
        };
    Ok((
        fused.filter(|entry| eligible.contains(entry.occurrence())),
        revalidation,
    ))
}

fn lane_slot(lane: Lane) -> usize {
    Lane::ORDER
        .iter()
        .position(|candidate| *candidate == lane)
        .expect("every lane has a slot in Lane::ORDER")
}

/// The lexical lane's status when `deciding` is a bound; `recorded` adds every other bound the scan or admission stopped at.
fn lexical_incomplete(deciding: IncompleteReason, recorded: &[IncompleteReason]) -> LaneStatus {
    let reason = lexical_bound_reason(deciding).unwrap_or("not_a_bound");
    LaneStatus::Incomplete {
        reason,
        also: recorded
            .iter()
            .filter(|&&recorded| recorded != deciding)
            .filter_map(|&recorded| lexical_bound_reason(recorded))
            .collect(),
    }
}

/// The lexical lane's `incomplete` code for a bound the scan or admission stopped at; `None` for any other reason.
fn lexical_bound_reason(reason: IncompleteReason) -> Option<&'static str> {
    match reason {
        IncompleteReason::ScanBound => Some("scan_bound"),
        IncompleteReason::CommonTerms => Some("common_terms"),
        IncompleteReason::RankBudget => Some("rank_budget"),
        IncompleteReason::AcceptedBound => Some("accepted_bound"),
        IncompleteReason::BudgetExhausted
        | IncompleteReason::KernelIncarnationChanged
        | IncompleteReason::SnapshotChanged => None,
    }
}

fn lanes_json(statuses: &[LaneStatus; Lane::ORDER.len()]) -> Value {
    let mut lanes = serde_json::Map::new();
    for (lane, status) in Lane::ORDER.into_iter().zip(statuses) {
        lanes.insert(lane.code().to_string(), status.json());
    }
    Value::Object(lanes)
}

fn fused_envelope(
    statuses: &[LaneStatus; Lane::ORDER.len()],
    degraded: bool,
    entries: Vec<Value>,
    truncated: bool,
) -> Value {
    json!({
        "kind": "fused",
        "degraded": degraded,
        "lanes": lanes_json(statuses),
        "truncated": truncated,
        "entries": entries,
    })
}

/// `retrieval::claims` filters its selected read by the classes `coverage(Family::Id)` lists, so the route's claim set is read from the same table.
fn is_claim(class: OccurrenceClass) -> bool {
    matches!(coverage(Family::Id), Coverage::Extracted(classes) if classes.contains(&class))
}

/// The canonical decision and source revision each reachable claim occurrence validates to on the explicit-search surface, keyed by occurrence id, with the number of `ranked` entries that survive. `ranked` holds each fused entry's occurrence id when the entry is a claim. Claims are validated in ranked order until the survivors reach `result_rows` plus the one entry that marks the response truncated, so the projection read and the kernel facts cover the claims the response can serve; an occurrence that is not a current, permitted claim of the bound project, or whose claim is a rejected approach that has expired at `now_ms`, is absent. Every batch is judged at that one instant.
#[allow(clippy::too_many_arguments)]
fn canonical_references(
    projection: &SearchProjection,
    kernel: &KernelStore,
    authority: Authority<'_>,
    limits: &QueryRouteLimits,
    budget: &SharedBudget,
    now_ms: u64,
    expired: &std::cell::Cell<usize>,
    ranked: &[Option<&str>],
    before_phase: &mut impl FnMut(Phase),
) -> Result<(BTreeMap<String, CanonicalReference>, usize), QueryFailure> {
    let claims: Vec<String> = ranked.iter().flatten().map(|id| id.to_string()).collect();
    let reach = limits.result_rows.get().saturating_add(1);
    let mut references = BTreeMap::new();
    let mut judged_at = None;
    let (mut survivors, mut validated, mut claim) = (0, 0, 0);
    for (index, entry) in ranked.iter().enumerate() {
        if survivors == reach {
            break;
        }
        if let Some(occurrence_id) = entry {
            if claim == validated {
                // Counting ranked entries before flattening lets non-claim entries fill the remaining rows. Using `validated` as the growth target makes batches grow geometrically during denial runs until `limits.validation_batch` caps their size.
                let within_reach = ranked[index..]
                    .iter()
                    .take(reach - survivors)
                    .flatten()
                    .count();
                let size = within_reach
                    .max(validated)
                    .min(limits.validation_batch.get());
                let batch = &claims[validated..claims.len().min(validated + size)];
                before_phase(Phase::ClaimValidation);
                check(budget)?;
                validate_claims(
                    projection,
                    kernel,
                    authority,
                    budget,
                    now_ms,
                    expired,
                    batch,
                    &mut judged_at,
                    &mut references,
                )?;
                validated += batch.len();
            }
            claim += 1;
            if !references.contains_key(*occurrence_id) {
                continue;
            }
        }
        survivors += 1;
    }
    Ok((references, survivors))
}

/// All batches contributing to one answer share the snapshot and incarnation recorded in `judged_at`; a change returns `QueryFailure::Unavailable`.
#[allow(clippy::too_many_arguments)]
fn validate_claims(
    projection: &SearchProjection,
    kernel: &KernelStore,
    authority: Authority<'_>,
    budget: &SharedBudget,
    now_ms: u64,
    expired: &std::cell::Cell<usize>,
    batch: &[String],
    judged_at: &mut Option<(EgressSnapshot, CommitReadIncarnation)>,
    references: &mut BTreeMap<String, CanonicalReference>,
) -> Result<(), QueryFailure> {
    let refused = |_: ClaimCandidateError| {
        if budget.is_exhausted() {
            QueryFailure::from(exhaustion(budget))
        } else {
            QueryFailure::Unavailable("claim_validation")
        }
    };
    let max = NonZeroUsize::new(batch.len()).expect("a batch starts at an unvalidated claim");
    let bounds = ClaimCandidateBounds {
        max_rows: max,
        facts: ClaimFactBounds {
            max_claims: max,
            max_causal_payload_bytes: CLAIM_CAUSAL_PAYLOAD_BYTES,
        },
    };
    let read = projection.read_under(budget, |conn| {
        Ok(read_selected_claims(
            conn,
            kernel,
            budget.eval(),
            bounds,
            batch,
        ))
    });
    let selected = match read {
        Ok(selected) => selected.map_err(refused)?,
        Err(SearchProjectionError::Store(StoreError::Deadline)) => {
            return Err(exhaustion(budget).into());
        }
        Err(_) => return Err(QueryFailure::Unavailable("claim_validation")),
    };
    let judgement = judge_selected_for_surface(
        kernel,
        &selected,
        authority.project,
        authority.destination,
        Surface::ExplicitSearch,
        bounds.facts,
        budget.eval(),
        // Only a memory expires, so a decision of another domain with that kind and text keeps its row.
        |claim, summary| {
            let gone = claim.object.domain_id == crate::canonical_memory::MEMORY_DOMAIN_ID
                && portable_contract::expired(&claim.decision.decision_kind, summary, now_ms);
            expired.set(expired.get() + usize::from(gone));
            gone
        },
    )
    .map_err(refused)?;
    let (snapshot, incarnation) = judged_at
        .as_ref()
        .map_or((None, None), |(snapshot, incarnation)| {
            (Some(snapshot), Some(incarnation))
        });
    match snapshot_moved(
        snapshot,
        incarnation,
        &judgement.snapshot,
        &judgement.incarnation,
    ) {
        Some(AuthorityMoved::Incarnation) => {
            return Err(QueryFailure::Unavailable("kernel_incarnation_changed"));
        }
        Some(AuthorityMoved::Snapshot) => {
            return Err(QueryFailure::Unavailable("snapshot_changed"));
        }
        None => {}
    }
    judged_at.get_or_insert((judgement.snapshot, judgement.incarnation));
    references.extend(
        selected
            .rows
            .into_iter()
            .zip(judgement.verdicts)
            .zip(judgement.causality)
            .filter_map(|((row, verdict), causality)| {
                let UseVerdict::Permitted(visibility) = verdict else {
                    return None;
                };
                Some((
                    row.occurrence_id,
                    CanonicalReference {
                        object_id: row.object_id,
                        revision: row.revision,
                        visibility,
                        causality: causality.unwrap_or_else(|| {
                            debug_assert!(false, "a permitted claim has facts");
                            "unknown"
                        }),
                    },
                ))
            }),
    );
    Ok(())
}

/// The canonical decision a served claim occurrence names, as validated at the response's snapshot.
struct CanonicalReference {
    object_id: String,
    revision: i64,
    /// `labeled` obliges the presentation to carry the claim's label.
    visibility: SurfaceVisibility,
    /// The claim's causal class at the validation snapshot; it informs presentation and never ranking.
    causality: &'static str,
}

fn entry_json(entry: &FusedEntry, reference: Option<&CanonicalReference>) -> Value {
    let mut lanes = serde_json::Map::new();
    for lane in Lane::ORDER {
        if let Some(contribution) = entry.lane(lane) {
            let raw = match contribution.raw_score() {
                RawScore::Exact => Value::Null,
                RawScore::Lexical(value) | RawScore::Dense(value) => json!(value),
            };
            lanes.insert(
                lane.code().to_string(),
                json!({ "position": contribution.position().get(), "raw": raw }),
            );
        }
    }
    let mut value = json!({
        "occurrence_id": entry.occurrence().to_string(),
        "position": entry.position().get(),
        "score": entry.score(),
        "lanes": lanes,
    });
    if let Some(reference) = reference {
        value["canonical"] = json!({
            "decision_object_id": reference.object_id,
            "source_revision": reference.revision,
            "visibility": reference.visibility.as_str(),
            "causality": reference.causality,
        });
    }
    value
}

pub(crate) fn terminal_response(terminal: Terminal) -> PreparedOutcome {
    PreparedOutcome::Response(PreparedOutput::json(json!({
        "kind": "terminal",
        "terminal": terminal.code(),
    })))
}

fn unavailable_response(reason: &'static str) -> PreparedOutcome {
    PreparedOutcome::Response(PreparedOutput::json(json!({
        "kind": "terminal",
        "terminal": Terminal::LaneUnavailable.code(),
        "reason": reason,
    })))
}

impl HandlerCore {
    /// With dense vectors installed, the new limits must declare dense limits that serve them; uninstall the vectors first to remove dense limits.
    pub fn set_query_route_limits(
        &self,
        limits: Option<QueryRouteLimits>,
    ) -> Result<(), LimitsRefusal> {
        if let Some(limits) = &limits {
            limits.validate()?;
        }
        // Route limits, then vectors: both setters take the locks in this order and check the pair before either changes.
        let mut route = self
            .query_route
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let vectors = self
            .dense_vectors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(vectors) = vectors.as_ref() {
            check_pair(limits.as_ref(), vectors)?;
        }
        *route = limits.map(Arc::new);
        Ok(())
    }

    /// Installs the composition the dense lane ranks through, or removes it so the lane runs the exhaustive producer. The pool the installed limits give is checked against the route's dense limits first, and a later change of route limits is checked against it again.
    pub fn set_dense_vectors(&self, vectors: Option<DenseVectors>) -> Result<(), LimitsRefusal> {
        let retired = {
            let route = self
                .query_route
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut installed = self
                .dense_vectors
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(vectors) = &vectors {
                if vectors.activation.is_revoked() {
                    return Err(LimitsRefusal::ActivationRevoked);
                }
                check_pair(route.as_deref(), vectors)?;
            }
            std::mem::replace(&mut *installed, vectors)
        };
        // Dropping the retired vectors after both guards release lets requests take the route locks while the old view tears down.
        drop(retired);
        Ok(())
    }

    /// On a route whose memory is off the route answers `disabled` once the `project_root` has passed, ahead of the store's state, the harness claim and any ranking, so the answer tells nothing of the store.
    pub(crate) async fn handle_retrieval_query(
        &self,
        channel: RouteHandle,
        request: Value,
        runner: &dyn UnitRunner,
    ) -> PreparedOutcome {
        let now_ms = u64::try_from(crate::now_ms()).unwrap_or(0);
        let (scope, parsed) = match self.kernel_request_behind_switch::<QueryRequest>(
            channel,
            request,
            OPERATION,
            |_| Some(terminal_response(Terminal::Disabled)),
        ) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        if parsed
            .harness
            .as_deref()
            .is_some_and(|claimed| claimed != scope.harness)
        {
            return terminal_response(Terminal::Unauthorized);
        }
        let Some(limits) = self
            .query_route
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
        else {
            return terminal_response(Terminal::Disabled);
        };
        if parsed.query.len() > limits.query_bytes.get() {
            return invalid_params_error(format!(
                "{OPERATION} query exceeds {} bytes",
                limits.query_bytes
            ));
        }
        let destination = ArtifactDestination::from(parsed.destination);
        let budget = match RequestBudget::derive(
            runner.cancel_signal(),
            parsed.remaining_ms,
            Some(limits.deadline_ceiling),
        ) {
            Ok(budget) => budget,
            Err(BudgetRefusal::Cancelled) => return terminal_response(Terminal::Cancelled),
            Err(refusal) => return invalid_params_error(format!("{OPERATION}: {refusal}")),
        };
        let Some(lifecycle) = self.lifecycle_owner() else {
            return unavailable_response("no_lifecycle");
        };
        let shared = budget.shared().clone();
        let RouteScope {
            store,
            project,
            project_root: _,
            harness: _,
            scope_lists: _,
            archived: _,
            context_capabilities: _,
        } = scope;
        let query = parsed.query;
        let intent = classify(&query, selector_bounds(&limits)).ok();
        // Requests without prose or with more than `limits.probes` ID selectors skip dense inference.
        let embeds = limits.dense.is_some()
            && intent.as_ref().is_some_and(|intent| {
                has_prose(intent, &query, &limits)
                    && object_ids(intent).len() <= limits.probes.get()
            });
        let names_object = intent
            .as_ref()
            .is_some_and(|intent| !object_ids(intent).is_empty());
        let embedded = if embeds && !lifecycle.may_hold_family() {
            // Without a family the pin below refuses the request, and a vector would be computed for nothing. The word is answered only where a family is selected between this look and the pin.
            Embedded::Unavailable("no_family")
        } else if embeds {
            let embedder = self.query_embedder(&lifecycle);
            if shared.is_exhausted() {
                let terminal = exhaustion(&shared);
                drop(budget);
                return terminal_response(terminal);
            }
            // The embedding is awaited in place for at most half of what is left of the request's budget where it yields, which leaves the scan the other half; a poll that holds its thread can take more of both. Scan work is submitted only after the wait ends. The end of the share and cancellation each drop the wait, which leaves the inference queue; a native call already started stays owned by the lane's tracked worker. `timeout_at` polls the embedding ahead of its timer, so an answer first seen behind the share is dropped here.
            let deadline = tokio::time::Instant::from_std(shared.deadline());
            let now = tokio::time::Instant::now();
            let share_end = now + deadline.saturating_duration_since(now) / 2;
            let wait = tokio::time::timeout_at(share_end, embedder.embed(&query, deadline));
            let answer = shared.race(wait).await.and_then(Result::ok);
            let answer = answer.filter(|_| tokio::time::Instant::now() < share_end);
            if shared.is_exhausted() {
                let terminal = exhaustion(&shared);
                drop(budget);
                return terminal_response(terminal);
            }
            match answer {
                Some(Ok(vector)) => Embedded::Vector(vector),
                Some(Err(EmbedFailure::Unavailable(reason))) => Embedded::Unavailable(reason),
                Some(Err(EmbedFailure::Faulted)) => {
                    drop(budget);
                    return unavailable_response("embedding_failed");
                }
                None => Embedded::Unavailable("slow"),
            }
        } else {
            Embedded::Undeclared
        };
        if shared.is_exhausted() {
            let terminal = exhaustion(&shared);
            drop(budget);
            return terminal_response(terminal);
        }
        // For `Embedded::Vector`, the unit retains the cloned view, keeping its pins and charges held until the unit exits.
        let (limits, dense_vectors) = match &embedded {
            Embedded::Vector(_) => {
                let route = self
                    .query_route
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                let vectors = self
                    .dense_vectors
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                match route.clone() {
                    Some(limits) => (limits, vectors.clone()),
                    None => {
                        drop(vectors);
                        drop(route);
                        drop(budget);
                        return terminal_response(Terminal::Disabled);
                    }
                }
            }
            Embedded::Undeclared | Embedded::Unavailable(_) => {
                if self
                    .query_route
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .is_none()
                {
                    drop(budget);
                    return terminal_response(Terminal::Disabled);
                }
                (limits, None)
            }
        };
        #[cfg(any(test, feature = "test-support"))]
        let last_exact_route = Arc::clone(&self.last_exact_route);
        let work = runner.run_unit(Box::new(move || {
            let reader = match lifecycle.pin(shared.eval()) {
                Ok(reader) => reader,
                Err(_) if shared.is_exhausted() => {
                    return UnitOutcome::Terminal(terminal_response(exhaustion(&shared)));
                }
                Err(error) => {
                    return UnitOutcome::Terminal(unavailable_response(
                        lifecycle.pin_refusal(&error),
                    ));
                }
            };
            let producer: Option<Box<dyn DenseProducer>> =
                limits.dense.map(|dense| match dense_vectors {
                    Some(vectors) => Box::new(CompressedProducer {
                        limits: dense,
                        vectors,
                    }) as Box<dyn DenseProducer>,
                    None => Box::new(ExhaustiveProducer { limits: dense }),
                });
            let dense = match (&embedded, &producer) {
                (Embedded::Vector(vector), Some(producer)) => DenseLane::Ready {
                    query: vector,
                    generation_id: &reader.consumer().generation_id,
                    producer: producer.as_ref(),
                },
                (Embedded::Unavailable(reason), _) => DenseLane::Unavailable(reason),
                (Embedded::Undeclared, _) | (Embedded::Vector(_), None) => DenseLane::Undeclared,
            };
            // A family that cannot certify its inventory for this request leaves the exact lane uncertified; the request is still served.
            let certification =
                names_object.then(|| ExactCertification::issue(&reader, &store, shared.eval()));
            let exact = match &certification {
                None => ExactAuthority::NOT_SOUGHT,
                Some(Ok(certification)) => ExactAuthority::Certified(certification),
                Some(Err(_)) if shared.is_exhausted() => {
                    return UnitOutcome::Terminal(terminal_response(exhaustion(&shared)));
                }
                Some(Err(error)) => {
                    ExactAuthority::Uncertified(Uncertified::Withheld(error.to_string()))
                }
            };
            let outcome = execute(
                reader.projection(),
                &store,
                Authority {
                    project: project.scope(),
                    destination,
                },
                exact,
                &limits,
                &shared,
                &query,
                dense,
                now_ms,
                |_| {},
            );
            #[cfg(any(test, feature = "test-support"))]
            if let Ok(outcome) = &outcome {
                *last_exact_route
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) =
                    Some(outcome.exact.route.clone());
            }
            UnitOutcome::Terminal(match outcome {
                Ok(outcome) => PreparedOutcome::Response(PreparedOutput::json(outcome.body)),
                Err(QueryFailure::Terminal(terminal)) => terminal_response(terminal),
                Err(QueryFailure::Unavailable(reason)) => unavailable_response(reason),
                Err(QueryFailure::InvalidQuery(reason)) => {
                    invalid_params_error(format!("{OPERATION}: {reason}"))
                }
            })
        }));
        let outcome = budget.shared().bridge(work).await;
        drop(budget);
        match outcome {
            Ok(UnitOutcome::Terminal(outcome)) => outcome,
            Ok(UnitOutcome::Continue(_)) => unavailable_response("unit_continued"),
            Err(failed) => blocking_failure(failed),
        }
    }

    /// Parent Q6: the query is embedded in process by the lane the family was built under; nothing is routed, so no remaining duration crosses a process boundary.
    fn query_embedder(&self, lifecycle: &SearchLifecycleOwner) -> Arc<dyn QueryEmbedder> {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(embedder) = self
            .query_embedder_override
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
        {
            return embedder;
        }
        Arc::new(lifecycle.embeddings().clone())
    }

    /// The exact route of the latest `retrieval.query` answer served.
    #[cfg(any(test, feature = "test-support"))]
    pub fn last_exact_route_for_test(&self) -> Option<ExactRoute> {
        self.last_exact_route
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn set_query_embedder_for_test(&self, embedder: Option<Arc<dyn QueryEmbedder>>) {
        *self
            .query_embedder_override
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = embedder;
    }
}

pub type EmbedResult = Result<Vec<f32>, EmbedFailure>;

enum Embedded {
    Undeclared,
    Vector(Vec<f32>),
    Unavailable(&'static str),
}

fn blocking_failure(failed: host_runtime::BlockingWorkFailed) -> PreparedOutcome {
    match BlockingFailure::from(failed) {
        BlockingFailure::Panicked => PreparedOutcome::Error {
            code: "internal_error".to_string(),
            message: "query work failed".to_string(),
        },
        BlockingFailure::RuntimeStopped | BlockingFailure::RouteClosing => {
            terminal_response(Terminal::Cancelled)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_terminal_has_one_wire_code_and_the_response_names_it() {
        let all = [
            Terminal::Unauthorized,
            Terminal::Deadline,
            Terminal::Cancelled,
            Terminal::LaneUnavailable,
            Terminal::RequiredContextFailure,
            Terminal::Disabled,
        ];
        let codes: BTreeSet<&str> = all.iter().map(|terminal| terminal.code()).collect();
        assert_eq!(codes.len(), all.len());
        assert_eq!(
            Terminal::RequiredContextFailure.code(),
            "required_context_failure"
        );
        for terminal in all {
            let PreparedOutcome::Response(output) = terminal_response(terminal) else {
                panic!("a terminal is a response, not a transport error");
            };
            let body = output.json_for_test().unwrap();
            assert_eq!(body["kind"], "terminal");
            assert_eq!(body["terminal"], terminal.code());
        }
    }

    #[tokio::test]
    async fn a_lane_that_is_not_ready_is_an_unavailability_never_a_fault() {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(1);
        let unsupported = LocalEmbeddingsComponent::unsupported("no lane");
        assert_eq!(
            unsupported.embed("query", deadline).await,
            Err(EmbedFailure::Unavailable("disabled"))
        );
        let unconfigured = LocalEmbeddingsComponent::new(None);
        assert_eq!(
            unconfigured.embed("query", deadline).await,
            Err(EmbedFailure::Unavailable("disabled"))
        );
    }

    /// A search reads an idle lane as one that still loads and begins no load. The bundle does not exist, so a load that began would leave the lane disabled and no longer idle, as the one at the end does.
    #[tokio::test]
    async fn a_search_leaves_an_idle_lane_idle() {
        use host_runtime::SecondaryComponent;
        use host_runtime::local_embeddings::{LocalEmbeddingsConfig, LocalEmbeddingsLimits};
        let gone = std::path::PathBuf::from("/nonexistent/eidnara-no-bundle");
        let idle = LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
            bundle_dir: gone.clone(),
            bundle_manifest_sha256: None,
            ort_library: gone,
            ort_library_sha256: "ab".repeat(32),
            limits: LocalEmbeddingsLimits::default(),
        }));
        idle.initialize().await.unwrap();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(1);
        assert_eq!(
            idle.embed("query", deadline).await,
            Err(EmbedFailure::Unavailable("starting"))
        );
        assert!(matches!(idle.status(), LocalEmbeddingsStatus::Idle));
        idle.require();
        assert!(!matches!(idle.status(), LocalEmbeddingsStatus::Idle));
    }

    #[test]
    fn lexical_bounds_report_their_own_incomplete_reasons() {
        for (reason, code) in [
            (IncompleteReason::ScanBound, "scan_bound"),
            (IncompleteReason::CommonTerms, "common_terms"),
            (IncompleteReason::RankBudget, "rank_budget"),
            (IncompleteReason::AcceptedBound, "accepted_bound"),
        ] {
            assert_eq!(
                lexical_incomplete(reason, &[reason]).json(),
                json!({"status": "incomplete", "reason": code})
            );
        }
        assert_eq!(
            lexical_incomplete(
                IncompleteReason::CommonTerms,
                &[
                    IncompleteReason::CommonTerms,
                    IncompleteReason::RankBudget,
                    IncompleteReason::ScanBound,
                    IncompleteReason::AcceptedBound,
                ],
            )
            .json(),
            json!({
                "status": "incomplete",
                "reason": "common_terms",
                "also": ["rank_budget", "scan_bound", "accepted_bound"],
            })
        );
    }

    #[test]
    fn lane_statuses_serialize_their_reason_and_only_incomplete_or_unavailable_degrade() {
        assert_eq!(LaneStatus::Complete.json(), json!({"status": "complete"}));
        assert_eq!(
            LaneStatus::incomplete("scan_bound").json(),
            json!({"status": "incomplete", "reason": "scan_bound"})
        );
        assert_eq!(
            LaneStatus::Unavailable("snapshot_changed").json(),
            json!({"status": "unavailable", "reason": "snapshot_changed"})
        );
        assert_eq!(
            LaneStatus::Undeclared.json(),
            json!({"status": "undeclared"})
        );
        assert!(!LaneStatus::Complete.degrades());
        assert!(!LaneStatus::Undeclared.degrades());
        assert!(LaneStatus::incomplete("page_bound").degrades());
        assert!(LaneStatus::Unavailable("engine").degrades());
    }

    #[test]
    fn a_response_bound_below_the_empty_envelope_is_refused_at_installation() {
        let floor = QueryRouteLimits::response_floor();
        let mut statuses = [const { LaneStatus::Undeclared }; Lane::ORDER.len()];
        statuses[0] = LaneStatus::Complete;
        let envelope = json!({
            "kind": "fused",
            "degraded": false,
            "lanes": lanes_json(&statuses),
            "truncated": false,
            "entries": [],
        });
        assert_eq!(floor.get(), measure_json(&envelope).unwrap());
        let undeclared = lanes_json(&[const { LaneStatus::Undeclared }; Lane::ORDER.len()]);
        assert!(measure_json(&undeclared).unwrap() > measure_json(&envelope["lanes"]).unwrap());
        let limits = |response_bytes: NonZeroUsize| QueryRouteLimits {
            query_bytes: NonZeroUsize::new(64).unwrap(),
            probes: NonZeroUsize::new(4).unwrap(),
            lexical_scan_rows: NonZeroUsize::new(16).unwrap(),
            lexical_accepted: NonZeroUsize::new(8).unwrap(),
            lexical_qualifying_matches: NonZeroUsize::new(64).unwrap(),
            lexical_rank_budget: NonZeroUsize::new(96).unwrap(),
            validation_batch: NonZeroUsize::new(8).unwrap(),
            exact_page_rows: NonZeroUsize::new(4).unwrap(),
            exact_pages: NonZeroUsize::new(2).unwrap(),
            fused_union: NonZeroUsize::new(16).unwrap(),
            result_rows: NonZeroUsize::new(8).unwrap(),
            response_bytes,
            deadline_ceiling: Duration::from_secs(1),
            fusion: FusionParameters::new(
                retrieval::fusion::LaneWeights {
                    exact: 1.0,
                    lexical: 1.0,
                    dense: 1.0,
                },
                60.0,
            )
            .unwrap(),
            dense: None,
        };
        assert_eq!(limits(floor).validate(), Ok(()));
        let below = NonZeroUsize::new(floor.get() - 1).unwrap();
        assert_eq!(
            limits(below).validate(),
            Err(LimitsRefusal::ResponseBytes {
                value: below.get(),
                floor: floor.get(),
            })
        );
        let wire = NonZeroUsize::new(crate::dispatch::MAX_WIRE_BODY_BYTES).unwrap();
        assert_eq!(limits(wire).validate(), Ok(()));
        let over = NonZeroUsize::new(wire.get() + 1).unwrap();
        assert_eq!(
            limits(over).validate(),
            Err(LimitsRefusal::ResponseBytesOverWire {
                value: over.get(),
                max: wire.get(),
            })
        );
    }
}
