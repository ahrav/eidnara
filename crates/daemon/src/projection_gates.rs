//! The fail-closed gate every projection hook consults before it runs. A hook is admitted only when the runtime manifest enables it and every evidence gate passes under the projection identity the daemon runs with; installing another manifest or identity cancels the grant's token and nothing further is admitted under the old evidence, while work already admitted keeps its owners until it joins.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use kernel::source_identity::OccurrenceClass;
use retrieval::ProjectionIdentity;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::coverage::ProjectionCoverage;

/// Every product hook the projection has, with the classes each one touches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProjectionHook {
    MessageCleanup,
    EmbeddingBootstrap,
    EmbeddingRouting,
    EmbeddingRegistry,
    EmbeddingBackfill,
    EmbeddingIdentityGc,
    PromotedMemoryEmbeddings,
    GitIngest,
    GitDurableRows,
    GitJobs,
    GitSweeps,
    GitLeases,
}

const DENSE: [OccurrenceClass; 4] = [
    OccurrenceClass::Messages,
    OccurrenceClass::CanonicalClaims,
    OccurrenceClass::PromotedMemory,
    OccurrenceClass::GitCommits,
];

impl ProjectionHook {
    pub const ALL: [ProjectionHook; 12] = [
        Self::MessageCleanup,
        Self::EmbeddingBootstrap,
        Self::EmbeddingRouting,
        Self::EmbeddingRegistry,
        Self::EmbeddingBackfill,
        Self::EmbeddingIdentityGc,
        Self::PromotedMemoryEmbeddings,
        Self::GitIngest,
        Self::GitDurableRows,
        Self::GitJobs,
        Self::GitSweeps,
        Self::GitLeases,
    ];

    /// The manifest key of the hook.
    pub fn id(self) -> &'static str {
        match self {
            Self::MessageCleanup => "search_projection.message_cleanup",
            Self::EmbeddingBootstrap => "search_projection.embedding.bootstrap",
            Self::EmbeddingRouting => "search_projection.embedding.routing",
            Self::EmbeddingRegistry => "search_projection.embedding.registry",
            Self::EmbeddingBackfill => "search_projection.embedding.backfill",
            Self::EmbeddingIdentityGc => "search_projection.embedding.identity_gc",
            Self::PromotedMemoryEmbeddings => "search_projection.promoted_memory.embeddings",
            Self::GitIngest => "search_projection.git.ingest",
            Self::GitDurableRows => "search_projection.git.durable_rows",
            Self::GitJobs => "search_projection.git.jobs",
            Self::GitSweeps => "search_projection.git.sweeps",
            Self::GitLeases => "search_projection.git.leases",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|hook| hook.id() == id)
    }

    /// The classes whose coverage the hook needs before it may run.
    pub fn classes(self) -> &'static [OccurrenceClass] {
        match self {
            Self::MessageCleanup => &[OccurrenceClass::Messages],
            Self::EmbeddingBootstrap
            | Self::EmbeddingRouting
            | Self::EmbeddingRegistry
            | Self::EmbeddingBackfill
            | Self::EmbeddingIdentityGc => &DENSE,
            Self::PromotedMemoryEmbeddings => &[OccurrenceClass::PromotedMemory],
            Self::GitIngest
            | Self::GitDurableRows
            | Self::GitJobs
            | Self::GitSweeps
            | Self::GitLeases => &[OccurrenceClass::GitCommits],
        }
    }
}

/// Where a hook asks for admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryPoint {
    Startup,
    Reload,
    Dispatch,
    Explicit,
}

impl EntryPoint {
    pub const ALL: [EntryPoint; 4] = [Self::Startup, Self::Reload, Self::Dispatch, Self::Explicit];

    /// The contract's name for the entry point.
    pub fn id(self) -> &'static str {
        match self {
            Self::Startup => "startup",
            Self::Reload => "reload",
            Self::Dispatch => "dispatch",
            Self::Explicit => "explicit",
        }
    }
}

/// The gates a denial names. The capability gate denies through [`Denial::Unsupported`], which names the harness and capability instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gate {
    ClassCoverage,
    Freshness,
    Resource,
    BothHarness,
    /// The compression campaign's evidence, read by compressed activation alone.
    Compression,
}

/// The part of the projection identity a grant is bound to. The kernel incarnation is excluded: it changes on every kernel restart while the evidence about the projection's content, model, and limits stays valid; every other field invalidates the evidence when it changes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InvalidationIdentity {
    pub schema_version: u32,
    pub tokenizer_fingerprint: String,
    pub analysis_identity: String,
    pub embedding_model: String,
    pub projection_policy_version: String,
    pub identity_contract_version: String,
    pub limit_manifest_protocol_version: String,
    pub vector_dimension: u32,
    pub generation_epoch: u64,
}

impl From<&ProjectionIdentity> for InvalidationIdentity {
    // Destructured without `..` so a field added to the projection identity is an explicit include-or-exclude decision here rather than a silent exclusion from invalidation.
    fn from(identity: &ProjectionIdentity) -> Self {
        let ProjectionIdentity {
            schema_version,
            kernel_incarnation_id: _,
            projection_policy_version,
            identity_contract_version,
            limit_manifest_protocol_version,
            embedding_model,
            tokenizer_fingerprint,
            analysis_identity,
            vector_dimension,
            generation_epoch,
        } = identity;
        Self {
            schema_version: *schema_version,
            tokenizer_fingerprint: tokenizer_fingerprint.clone(),
            analysis_identity: analysis_identity.clone(),
            embedding_model: embedding_model.clone(),
            projection_policy_version: projection_policy_version.clone(),
            identity_contract_version: identity_contract_version.clone(),
            limit_manifest_protocol_version: limit_manifest_protocol_version.clone(),
            vector_dimension: *vector_dimension,
            generation_epoch: *generation_epoch,
        }
    }
}

/// The limits a runtime manifest carries, all as nonnegative integers. The gates read `catchup_lag_commits` and `decoded_heap_high_water_bytes`; the rest bound the slices the hooks run.
pub const REQUIRED_LIMITS: [&str; 27] = [
    "export_page_rows",
    "export_page_encoded_bytes",
    "export_row_standalone_encoded_bytes",
    "export_live_decoded_bytes",
    "catchup_batch_commits",
    "catchup_batch_encoded_bytes",
    "catchup_batch_source_bytes",
    "local_transaction_rows",
    "local_transaction_bytes",
    "pending_count",
    "pending_bytes",
    "embedding_input_bytes",
    "embedding_input_tokens",
    "supervisor_slice_ms",
    "retry_attempts",
    "lease_duration_ms",
    "capture_reference_count",
    "capture_hold_expiry_ms",
    "capture_disk_bytes",
    "catchup_lag_commits",
    "B_catchup_ms",
    "B_recovery_ms",
    "B_authorized_recovery_ms",
    "embedding_recovery_attempts",
    "query_service_opportunities",
    "physical_drain_ms",
    "decoded_heap_high_water_bytes",
];

pub const VECTOR_RESIDENT_BYTES: &str = "vector_resident_bytes";
pub const VECTOR_DISK_BYTES: &str = "vector_disk_bytes";
pub const VECTOR_DELTA_COUNT: &str = "vector_delta_count";

/// Limits the vector ledger reads when a manifest carries them. They are optional in the manifest: a manifest without one refuses the vector work that needs it, and nothing else, so an existing deployment keeps its other hooks.
pub const VECTOR_LIMITS: [&str; 3] = [VECTOR_RESIDENT_BYTES, VECTOR_DISK_BYTES, VECTOR_DELTA_COUNT];

/// The packing bounds, carried as one group: a manifest that names any of them
/// must name all of them and carry [`PACKING_APPROVAL_ID`] enabled, so a value
/// declared without approval fails at parse rather than bounding a request.
pub const PACKING_LIMITS: [&str; 11] = [
    "packing_fused_candidates",
    "packing_payload_loads",
    "packing_payload_bytes",
    "packing_item_bytes",
    "packing_parents",
    "packing_spans_per_parent",
    "packing_rendered_bytes",
    "packing_estimated_tokens",
    "packing_serialized_bytes",
    "packing_adjustment_passes",
    "packing_deadline_ms",
];

/// The `hooks` key under which a manifest approves the packing bounds it carries. Like the compressed-activation flag it is not a projection hook.
pub const PACKING_APPROVAL_ID: &str = "search_projection.packing.approved";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackingManifest {
    pub fused_candidates: u64,
    pub payload_loads: u64,
    pub payload_bytes: u64,
    pub item_bytes: u64,
    pub parents: u64,
    pub spans_per_parent: u64,
    pub rendered_bytes: u64,
    pub estimated_tokens: u64,
    pub serialized_bytes: u64,
    pub adjustment_passes: u64,
    pub deadline_ms: u64,
}

impl PackingManifest {
    fn parse(limits: &serde_json::Map<String, Value>) -> Result<Self, ManifestRefusal> {
        let limit = |name| required_limit(limits, name);
        Ok(Self {
            fused_candidates: limit("packing_fused_candidates")?,
            payload_loads: limit("packing_payload_loads")?,
            payload_bytes: limit("packing_payload_bytes")?,
            item_bytes: limit("packing_item_bytes")?,
            parents: limit("packing_parents")?,
            spans_per_parent: limit("packing_spans_per_parent")?,
            rendered_bytes: limit("packing_rendered_bytes")?,
            estimated_tokens: limit("packing_estimated_tokens")?,
            serialized_bytes: limit("packing_serialized_bytes")?,
            adjustment_passes: limit("packing_adjustment_passes")?,
            deadline_ms: limit("packing_deadline_ms")?,
        })
    }
}

const MANIFEST_FIELDS: [&str; 4] = [
    "protocol_version",
    "invalidation_identity",
    "limits",
    "hooks",
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestRefusal {
    #[error("the manifest is not an object of exactly the runtime fields")]
    Shape,
    #[error("the manifest carries no protocol version")]
    MissingProtocolVersion,
    #[error("the manifest's protocol version {manifest} is not its identity's {identity}")]
    ProtocolMismatch { manifest: String, identity: String },
    #[error("limit {0} is missing")]
    MissingLimit(String),
    #[error("limit {0} is not a nonnegative integer")]
    NonNumericLimit(String),
    #[error("{0} is not a runtime limit")]
    UnknownLimit(String),
    #[error("packing limits are declared without the packing approval flag")]
    PackingUnapproved,
    #[error("{0} is not a projection hook")]
    UnknownHook(String),
    #[error("hook {0} carries a flag that is not a boolean")]
    MalformedFlag(String),
}

/// The `hooks` key under which a manifest approves production use and full-corpus publication of compressed vector layers. It is not a projection hook: no class coverage or slice runs under it; it is the owners' enablement of a capability the compression evidence must then prove.
pub const COMPRESSED_ACTIVATION_ID: &str = "search_projection.vector.compressed_activation";

/// What product code reads from the manifest: nothing about the campaign that produced it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeManifest {
    pub protocol_version: String,
    pub identity: InvalidationIdentity,
    pub limits: BTreeMap<String, u64>,
    pub enabled: BTreeMap<ProjectionHook, bool>,
    /// The [`COMPRESSED_ACTIVATION_ID`] flag; absent is disabled.
    pub compressed_activation: bool,
    /// The [`PACKING_LIMITS`] group when the manifest carries it.
    pub packing: Option<PackingManifest>,
}

fn required_limit(
    limits: &serde_json::Map<String, Value>,
    name: &str,
) -> Result<u64, ManifestRefusal> {
    limits
        .get(name)
        .ok_or_else(|| ManifestRefusal::MissingLimit(name.to_owned()))?
        .as_u64()
        .ok_or_else(|| ManifestRefusal::NonNumericLimit(name.to_owned()))
}

impl RuntimeManifest {
    /// Parses the runtime schema: `protocol_version`, `invalidation_identity`, `limits`, and `hooks`, each hook an object of one boolean `enabled`. A changed limit ships under a new protocol version, so a version that is not the identity's is refused rather than applied to evidence gathered under the old limits.
    ///
    /// # Errors
    ///
    /// Any other top-level field, a missing or malformed identity, a missing, non-integer, or unknown limit, an unknown hook, or a non-boolean flag is a [`ManifestRefusal`].
    pub fn parse(value: &Value) -> Result<Self, ManifestRefusal> {
        let object = value.as_object().ok_or(ManifestRefusal::Shape)?;
        if object
            .keys()
            .any(|key| !MANIFEST_FIELDS.contains(&key.as_str()))
        {
            return Err(ManifestRefusal::Shape);
        }
        let protocol_version = object
            .get("protocol_version")
            .and_then(Value::as_str)
            .filter(|version| !version.is_empty())
            .ok_or(ManifestRefusal::MissingProtocolVersion)?
            .to_owned();
        let identity: InvalidationIdentity = object
            .get("invalidation_identity")
            .cloned()
            .and_then(|identity| serde_json::from_value(identity).ok())
            .ok_or(ManifestRefusal::Shape)?;
        if identity.limit_manifest_protocol_version != protocol_version {
            return Err(ManifestRefusal::ProtocolMismatch {
                manifest: protocol_version,
                identity: identity.limit_manifest_protocol_version,
            });
        }
        let limits_object = object
            .get("limits")
            .and_then(Value::as_object)
            .ok_or(ManifestRefusal::Shape)?;
        let mut limits = BTreeMap::new();
        for name in REQUIRED_LIMITS {
            limits.insert(name.to_owned(), required_limit(limits_object, name)?);
        }
        for name in VECTOR_LIMITS {
            if let Some(value) = limits_object.get(name) {
                let limit = value
                    .as_u64()
                    .ok_or_else(|| ManifestRefusal::NonNumericLimit(name.to_owned()))?;
                limits.insert(name.to_owned(), limit);
            }
        }
        let packing = PACKING_LIMITS
            .iter()
            .any(|name| limits_object.contains_key(*name))
            .then(|| PackingManifest::parse(limits_object))
            .transpose()?;
        if let Some(extra) = limits_object.keys().find(|key| {
            !REQUIRED_LIMITS.contains(&key.as_str())
                && !VECTOR_LIMITS.contains(&key.as_str())
                && !PACKING_LIMITS.contains(&key.as_str())
        }) {
            return Err(ManifestRefusal::UnknownLimit(extra.clone()));
        }
        let hooks_object = object
            .get("hooks")
            .and_then(Value::as_object)
            .ok_or(ManifestRefusal::Shape)?;
        let mut enabled = BTreeMap::new();
        let mut compressed_activation = false;
        let mut packing_approved = false;
        for (id, entry) in hooks_object {
            let flag = entry
                .as_object()
                .filter(|entry| entry.keys().all(|key| key == "enabled"))
                .and_then(|entry| entry.get("enabled"))
                .and_then(Value::as_bool)
                .ok_or_else(|| ManifestRefusal::MalformedFlag(id.clone()))?;
            // The flag lives beside the hooks because the manifest's fields are frozen; it is read here and never becomes a hook.
            if id == COMPRESSED_ACTIVATION_ID {
                compressed_activation = flag;
                continue;
            }
            if id == PACKING_APPROVAL_ID {
                packing_approved = flag;
                continue;
            }
            let hook = ProjectionHook::from_id(id)
                .ok_or_else(|| ManifestRefusal::UnknownHook(id.clone()))?;
            enabled.insert(hook, flag);
        }
        if packing.is_some() && !packing_approved {
            return Err(ManifestRefusal::PackingUnapproved);
        }
        Ok(Self {
            protocol_version,
            identity,
            limits,
            enabled,
            compressed_activation,
            packing,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityEvidence {
    Supported,
    Unsupported,
}

/// Whether a harness must prove the capability or must prove it stays off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapabilityDisposition {
    Required,
    OptionalDisabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capability {
    pub name: &'static str,
    pub disposition: CapabilityDisposition,
}

/// Every hook checks every row for both harnesses: a projection whose raw spans, sessions, or repository scopes were captured wrong is wrong for every class it serves.
pub const CAPABILITIES: [Capability; 8] = [
    Capability {
        name: "message_text_block_capture",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "durable_session_identity",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "tool_result_native_string_capture",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "tool_result_revision_identity",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "multipart_error_result_capture",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "git_repository_scope_declaration",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "projection_hook_activation",
        disposition: CapabilityDisposition::Required,
    },
    Capability {
        name: "dense_raw_tool_embedding",
        disposition: CapabilityDisposition::OptionalDisabled,
    },
];

pub const HARNESSES: [&str; 2] = kernel::source_identity::HARNESSES;

/// Observers whose decoded-heap high-water measurement the resource gate accepts. Logical admission charges are accounting, not a measurement, and no charge observer is named here.
pub const APPROVED_OBSERVERS: [&str; 1] = ["rp2.9.decoded-heap-high-water"];

/// A live decoded-heap high-water measurement and the observer that took it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceEvidence {
    pub observer: String,
    pub decoded_heap_high_water_bytes: u64,
}

/// One harness's full-path run under one identity. A failed run carries no text: the denial names the harness and the campaign record holds the cause (CC11).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HarnessRun {
    Passed { identity: InvalidationIdentity },
    Failed,
}

/// The RP2.9 criteria a compression campaign must pass before compressed layers may serve or publish in production.
pub const COMPRESSION_CRITERIA: [&str; 9] = [
    "fidelity",
    "request_latency",
    "startup_cold_cache",
    "concurrency",
    "freshness",
    "disk",
    "compaction",
    "cancellation",
    "task_cost",
];

/// The stages one harness's full-path trace must show, from a real embedding through validated application.
pub const TRACE_STAGES: [&str; 9] = [
    "real_embedding",
    "exact_lane",
    "lexical_lane",
    "dense_lane",
    "canonical_validation",
    "fusion",
    "span_grouping",
    "bounded_packing",
    "validated_application",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
}

/// How a harness trace was produced. Only a real run counts; a simulation or a report about a run proves nothing about the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceKind {
    Real,
    Simulated,
    ReportOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FullPathTrace {
    pub kind: TraceKind,
    pub stages: BTreeSet<String>,
}

/// What a compression campaign ran under beyond the projection identity: the build, the corpus, the quantizer recipe, the hardware, and the harness versions. The daemon supplies its own binding and the evidence must name the same one.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompressionBinding {
    pub build: String,
    pub corpus_sha256: String,
    pub quantizer_recipe: String,
    pub hardware: String,
    pub harnesses: BTreeMap<String, String>,
}

/// The compression campaign's record: its identity and binding, the caps it ran under, an outcome per criterion, a trace per harness, and whether the owners revoked it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompressionEvidence {
    pub identity: InvalidationIdentity,
    pub binding: CompressionBinding,
    /// The vector limits in force during the campaign; a manifest whose limits differ invalidates the evidence.
    pub limits: BTreeMap<String, u64>,
    pub criteria: BTreeMap<String, Outcome>,
    pub traces: BTreeMap<String, FullPathTrace>,
    pub revoked: bool,
}

/// A compression section the gate cannot read is `Malformed`, not a refused record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompressionRecord {
    Absent,
    Malformed,
    Campaign(Box<CompressionEvidence>),
}

impl CompressionRecord {
    /// Treats traces keyed outside [`HARNESSES`] as malformed.
    pub fn parse(section: Option<&serde_json::Value>) -> Self {
        let Some(section) = section else {
            return Self::Absent;
        };
        match serde_json::from_value::<CompressionEvidence>(section.clone()) {
            Ok(evidence)
                if evidence
                    .traces
                    .keys()
                    .all(|harness| HARNESSES.contains(&harness.as_str())) =>
            {
                Self::Campaign(Box::new(evidence))
            }
            _ => Self::Malformed,
        }
    }
}

/// Everything the gates read, gathered under `identity`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub identity: InvalidationIdentity,
    pub coverage: Option<ProjectionCoverage>,
    pub resource: Option<ResourceEvidence>,
    /// `(harness, capability)` to what the harness proved.
    pub capabilities: BTreeMap<(String, String), CapabilityEvidence>,
    pub harness_runs: BTreeMap<String, HarnessRun>,
    pub compression: CompressionRecord,
}

/// Why a hook was denied. Variants name gates, hooks, harnesses, class codes, and sizes, never content.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Denial {
    #[error("retrieval is stopped; explicit recovery is required")]
    RecoveryRequired,
    #[error("the lifecycle record could not be read: {0}")]
    ControlUnreadable(String),
    #[error("the projection admission was invalidated")]
    Invalidated,
    #[error("no manifest is installed")]
    NoManifest,
    #[error("hook {} is not enabled", .0.id())]
    Disabled(ProjectionHook),
    #[error("the manifest's identity is not the projection's")]
    ManifestIdentity,
    #[error("the evidence was gathered under another identity")]
    EvidenceIdentity,
    #[error("{0:?} evidence is missing")]
    Missing(Gate),
    #[error("{0:?} evidence failed: {1}")]
    Failed(Gate, String),
    #[error("the coverage observation trails the kernel by {lag} commits, above {max}")]
    Stale { lag: i64, max: u64 },
    #[error("observer {0} is not an approved decoded-heap observer")]
    UnapprovedObserver(String),
    #[error("{harness} does not satisfy capability {capability}")]
    Unsupported { harness: String, capability: String },
    #[error("{limit} observed at {observed}, above {max}")]
    LimitExceeded {
        limit: String,
        observed: u64,
        max: u64,
    },
    #[error("compressed activation is not enabled")]
    CompressionDisabled,
    #[error("the compression evidence was revoked")]
    Revoked,
    #[error(
        "the compression evidence ran under {limit} = {evidence}, but the manifest says {manifest}"
    )]
    LimitChanged {
        limit: String,
        evidence: u64,
        manifest: u64,
    },
}

impl Denial {
    /// The stable code a status surface or a route refusal reports for this denial. It names the gate or condition, never a record's content.
    pub fn code(&self) -> &'static str {
        match self {
            Self::RecoveryRequired => "recovery_required",
            Self::ControlUnreadable(_) => "control_unreadable",
            Self::Invalidated => "invalidated",
            Self::NoManifest => "no_manifest",
            Self::Disabled(_) => "hook_disabled",
            Self::ManifestIdentity => "manifest_identity",
            Self::EvidenceIdentity => "evidence_identity",
            Self::Missing(_) => "evidence_missing",
            Self::Failed(..) => "evidence_failed",
            Self::Stale { .. } => "coverage_stale",
            Self::UnapprovedObserver(_) => "unapproved_observer",
            Self::Unsupported { .. } => "capability_unsupported",
            Self::LimitExceeded { .. } => "limit_exceeded",
            Self::CompressionDisabled => "compression_disabled",
            Self::Revoked => "compression_revoked",
            Self::LimitChanged { .. } => "limit_changed",
        }
    }
}

/// A grant. `invalidated` fires when the gate's manifest or identity changes after the grant; the holder cancels its budget and lets admitted work join.
#[derive(Debug, Clone)]
pub struct Admission {
    pub hook: ProjectionHook,
    pub entry: EntryPoint,
    pub invalidated: CancellationToken,
}

/// A grant to use or publish compressed vector layers in production; `invalidated` fires when this process's gate is reinstalled, renewed with a changed verdict or binding, closed, or disabled, or when a later admission through it reads a durable stop record; [`ActivationGrant::is_revoked`] reads only the token. Only [`HookGate::admit_compressed_activation`] issues one, so installing compressed vectors or publishing a new compressed base, a compaction included, requires the gate's activation verdict.
#[derive(Debug, Clone)]
pub struct ActivationGrant {
    invalidated: CancellationToken,
}

impl ActivationGrant {
    /// Whether the gate withdrew the grant after issuing it.
    pub fn is_revoked(&self) -> bool {
        self.invalidated.is_cancelled()
    }
}

/// Outcome of a [`ProjectionAdmission::refresh`](crate::projection_admission::ProjectionAdmission::refresh) for existing grants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum Renewal {
    Kept,
    Invalidated,
    /// The gate is disabled: the evaluator is stored for cleanup and recovery, and nothing is admitted until authorized recovery.
    Disabled,
}

/// Whether an admission is judged on the freshness gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Freshness {
    /// The family's coverage observation is within `catchup_lag_commits` of the kernel.
    Required,
    /// The admitted work applies the commits the family trails by, or replaces the family.
    Restored,
}

/// One manifest, the projection identity the daemon runs with, one evidence packet, and the compression binding the daemon itself runs under, when it knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidenceEvaluator {
    pub manifest: RuntimeManifest,
    pub current: InvalidationIdentity,
    pub evidence: Evidence,
    /// `None` when the daemon cannot name its own build, corpus, recipe, hardware, and harness versions; the compression gate then refuses as missing rather than guessing.
    pub binding: Option<CompressionBinding>,
}

impl EvidenceEvaluator {
    /// Judges `hook`: its flag, the manifest's and the evidence's identity, then class coverage, freshness, resource, capability, and both-harness evidence. The first failure is the denial.
    ///
    /// # Errors
    ///
    /// Returns the [`Denial`].
    pub fn judge(&self, hook: ProjectionHook) -> Result<(), Denial> {
        if !self.manifest.enabled.get(&hook).copied().unwrap_or(false) {
            return Err(Denial::Disabled(hook));
        }
        self.gates(hook)
    }

    /// Judges compressed activation: the manifest's flag, then every gate a dense hook passes, then the compression campaign, which must be bound to this identity and this daemon's binding, unrevoked, run under the manifest's vector limits, passed on every criterion, and traced end to end by a real run of each harness.
    ///
    /// # Errors
    ///
    /// Returns the [`Denial`]; a report about a campaign never authorizes production on its own.
    pub fn judge_compressed_activation(&self) -> Result<(), Denial> {
        if !self.manifest.compressed_activation {
            return Err(Denial::CompressionDisabled);
        }
        self.gates(ProjectionHook::EmbeddingBootstrap)?;
        self.compression()
    }

    /// Judges `hook` for the lifecycle owner's own work on the projection: catching the Current family up, and recording, building, selecting, and completing its replacement. Every gate [`Self::judge`] applies is judged, with a family that trails the kernel past `catchup_lag_commits` admitted, because that work applies the commits the family trails by or replaces it. Message cleanup asks on the same thread; the owner runs it only where it found the family at the acknowledged tip, where both verdicts agree. Readers, and maintenance on its own threads, stay judged by [`Self::judge`].
    ///
    /// # Errors
    ///
    /// Returns the [`Denial`].
    pub fn judge_lifecycle_work(&self, hook: ProjectionHook) -> Result<(), Denial> {
        if !self.manifest.enabled.get(&hook).copied().unwrap_or(false) {
            return Err(Denial::Disabled(hook));
        }
        self.gates_with(hook, Freshness::Restored)
    }

    /// Both identities, then class coverage for `hook`, freshness, resource, capability, and both-harness evidence.
    fn gates(&self, hook: ProjectionHook) -> Result<(), Denial> {
        self.gates_with(hook, Freshness::Required)
    }

    fn gates_with(&self, hook: ProjectionHook, freshness: Freshness) -> Result<(), Denial> {
        if self.manifest.identity != self.current {
            return Err(Denial::ManifestIdentity);
        }
        if self.evidence.identity != self.current {
            return Err(Denial::EvidenceIdentity);
        }
        let coverage = self
            .evidence
            .coverage
            .as_ref()
            .ok_or(Denial::Missing(Gate::ClassCoverage))?;
        self.class_coverage(hook, coverage)?;
        match (self.freshness(coverage), freshness) {
            (Ok(()), _) => {}
            // Lifecycle work applies the commits a trailing family lacks or replaces the family. A checkpoint past the observed tip is refused for it as for a reader.
            (Err(Denial::Stale { lag, .. }), Freshness::Restored) if lag > 0 => {}
            (Err(denial), _) => return Err(denial),
        }
        self.resource()?;
        self.capability()?;
        self.both_harness()
    }

    fn compression(&self) -> Result<(), Denial> {
        let evidence = match &self.evidence.compression {
            CompressionRecord::Absent => return Err(Denial::Missing(Gate::Compression)),
            CompressionRecord::Malformed => {
                return Err(Denial::Failed(
                    Gate::Compression,
                    "the compression section is malformed".to_owned(),
                ));
            }
            CompressionRecord::Campaign(evidence) => evidence,
        };
        let binding = self
            .binding
            .as_ref()
            .ok_or(Denial::Missing(Gate::Compression))?;
        if evidence.identity != self.current || evidence.binding != *binding {
            return Err(Denial::EvidenceIdentity);
        }
        // Two bindings that both omit a harness compare equal without binding its version; the harness set is fixed, so the map is judged against it.
        if binding.harnesses.len() != HARNESSES.len()
            || HARNESSES
                .iter()
                .any(|harness| !binding.harnesses.contains_key(*harness))
        {
            return Err(Denial::Failed(
                Gate::Compression,
                "the binding does not name exactly one version per harness".to_owned(),
            ));
        }
        if evidence.revoked {
            return Err(Denial::Revoked);
        }
        for name in VECTOR_LIMITS {
            let manifest = self.limit(name)?;
            match evidence.limits.get(name) {
                Some(ran) if *ran == manifest => {}
                Some(ran) => {
                    return Err(Denial::LimitChanged {
                        limit: name.to_owned(),
                        evidence: *ran,
                        manifest,
                    });
                }
                None => {
                    return Err(Denial::Failed(
                        Gate::Compression,
                        format!("the campaign does not record {name}"),
                    ));
                }
            }
        }
        for criterion in COMPRESSION_CRITERIA {
            match evidence.criteria.get(criterion) {
                Some(Outcome::Passed) => {}
                Some(Outcome::Failed) => {
                    return Err(Denial::Failed(
                        Gate::Compression,
                        format!("criterion {criterion} failed"),
                    ));
                }
                None => {
                    return Err(Denial::Failed(
                        Gate::Compression,
                        format!("criterion {criterion} is missing"),
                    ));
                }
            }
        }
        for harness in HARNESSES {
            let unsupported = || Denial::Unsupported {
                harness: harness.to_owned(),
                capability: "compressed_full_path_trace".to_owned(),
            };
            let trace = evidence.traces.get(harness).ok_or_else(unsupported)?;
            if trace.kind != TraceKind::Real
                || TRACE_STAGES
                    .iter()
                    .any(|stage| !trace.stages.contains(*stage))
            {
                return Err(unsupported());
            }
        }
        Ok(())
    }

    fn limit(&self, name: &str) -> Result<u64, Denial> {
        self.manifest
            .limits
            .get(name)
            .copied()
            .ok_or_else(|| Denial::Failed(Gate::Resource, format!("limit {name} is absent")))
    }

    fn class_coverage(
        &self,
        hook: ProjectionHook,
        coverage: &ProjectionCoverage,
    ) -> Result<(), Denial> {
        // The report carries the projection identity it was read under and the registered generation its counts were taken for; a report for an older generation still names the current identity, so both are bound.
        let generation = &coverage.report.generation;
        if self.current != coverage.report.identity
            || generation.embedding_model != self.current.embedding_model
            || generation.tokenizer_fingerprint != self.current.tokenizer_fingerprint
            || generation.vector_dimension != self.current.vector_dimension
            || generation.generation_epoch != self.current.generation_epoch
        {
            return Err(Denial::EvidenceIdentity);
        }
        for class in hook.classes() {
            if !coverage
                .report
                .classes
                .iter()
                .any(|reported| reported.class == *class)
            {
                return Err(Denial::Failed(
                    Gate::ClassCoverage,
                    format!("class {} is not reported", class.code()),
                ));
            }
        }
        Ok(())
    }

    // The tip is the one the coverage packet was judged at, so the lag describes that observation and not a tip read elsewhere.
    fn freshness(&self, coverage: &ProjectionCoverage) -> Result<(), Denial> {
        let max = self.limit("catchup_lag_commits")?;
        let lag = coverage
            .kernel_snapshot
            .tip
            .checked_sub(coverage.report.checkpoint.checkpoint_commit_seq)
            .ok_or(Denial::Failed(
                Gate::Freshness,
                "the lag is outside the commit-sequence domain".to_owned(),
            ))?;
        match u64::try_from(lag) {
            Ok(lag) if lag <= max => Ok(()),
            _ => Err(Denial::Stale { lag, max }),
        }
    }

    fn resource(&self) -> Result<(), Denial> {
        let resource = self
            .evidence
            .resource
            .as_ref()
            .ok_or(Denial::Missing(Gate::Resource))?;
        if !APPROVED_OBSERVERS.contains(&resource.observer.as_str()) {
            return Err(Denial::UnapprovedObserver(resource.observer.clone()));
        }
        let max = self.limit("decoded_heap_high_water_bytes")?;
        if resource.decoded_heap_high_water_bytes > max {
            return Err(Denial::LimitExceeded {
                limit: "decoded_heap_high_water_bytes".to_owned(),
                observed: resource.decoded_heap_high_water_bytes,
                max,
            });
        }
        Ok(())
    }

    fn capability(&self) -> Result<(), Denial> {
        let mut proved = [[None; HARNESSES.len()]; CAPABILITIES.len()];
        for ((harness, capability), evidence) in &self.evidence.capabilities {
            let harness = HARNESSES.iter().position(|known| known == harness);
            let capability = CAPABILITIES
                .iter()
                .position(|known| known.name == capability);
            if let (Some(harness), Some(capability)) = (harness, capability) {
                proved[capability][harness] = Some(*evidence);
            }
        }
        for (capability, proved) in CAPABILITIES.iter().zip(proved) {
            for (harness, proved) in HARNESSES.into_iter().zip(proved) {
                let ok = match capability.disposition {
                    CapabilityDisposition::Required => {
                        proved == Some(CapabilityEvidence::Supported)
                    }
                    // Proof that the optional capability is off or no proof at all keeps it off; proof that it runs is a mismatch.
                    CapabilityDisposition::OptionalDisabled => {
                        proved != Some(CapabilityEvidence::Supported)
                    }
                };
                if !ok {
                    return Err(Denial::Unsupported {
                        harness: harness.to_owned(),
                        capability: capability.name.to_owned(),
                    });
                }
            }
        }
        Ok(())
    }

    fn both_harness(&self) -> Result<(), Denial> {
        for harness in HARNESSES {
            match self.evidence.harness_runs.get(harness) {
                Some(HarnessRun::Passed { identity }) if *identity == self.current => {}
                Some(HarnessRun::Passed { .. }) => return Err(Denial::EvidenceIdentity),
                Some(HarnessRun::Failed) => {
                    return Err(Denial::Failed(Gate::BothHarness, harness.to_owned()));
                }
                None => return Err(Denial::Missing(Gate::BothHarness)),
            }
        }
        Ok(())
    }
}

impl PartialEq<ProjectionIdentity> for InvalidationIdentity {
    // `PartialEq` and `From` use exhaustive patterns, so a field added to `ProjectionIdentity` requires review in both implementations.
    fn eq(&self, identity: &ProjectionIdentity) -> bool {
        let ProjectionIdentity {
            schema_version,
            kernel_incarnation_id: _,
            projection_policy_version,
            identity_contract_version,
            limit_manifest_protocol_version,
            embedding_model,
            tokenizer_fingerprint,
            analysis_identity,
            vector_dimension,
            generation_epoch,
        } = identity;
        self.schema_version == *schema_version
            && self.tokenizer_fingerprint == *tokenizer_fingerprint
            && self.analysis_identity == *analysis_identity
            && self.embedding_model == *embedding_model
            && self.projection_policy_version == *projection_policy_version
            && self.identity_contract_version == *identity_contract_version
            && self.limit_manifest_protocol_version == *limit_manifest_protocol_version
            && self.vector_dimension == *vector_dimension
            && self.generation_epoch == *generation_epoch
    }
}

fn judge_all(evaluator: &EvidenceEvaluator) -> Vec<Result<(), Denial>> {
    ProjectionHook::ALL
        .iter()
        .map(|hook| evaluator.judge(*hook))
        .collect()
}

fn judge_all_lifecycle_work(evaluator: &EvidenceEvaluator) -> Vec<Result<(), Denial>> {
    ProjectionHook::ALL
        .iter()
        .map(|hook| evaluator.judge_lifecycle_work(*hook))
        .collect()
}

/// Admission requests the test ledger keeps; a test reads the few it made, and a fixture daemon that runs for days judges millions.
#[cfg(feature = "test-support")]
const LEDGER_ENTRIES: usize = 1 << 16;

/// One admission request the gate judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerEntry {
    pub hook: ProjectionHook,
    pub entry: EntryPoint,
    pub verdict: Result<(), Denial>,
}

struct GateState {
    evaluator: Option<EvidenceEvaluator>,
    /// `evaluator`'s [`EvidenceEvaluator::judge`] verdict for each hook, in [`ProjectionHook::ALL`] order, judged when `evaluator` is set. A verdict depends on the evaluator alone, so it holds until the evaluator is replaced.
    verdicts: Vec<Result<(), Denial>>,
    /// `evaluator`'s [`EvidenceEvaluator::judge_lifecycle_work`] verdict for each hook, in the same order: what `lifecycle_thread` is admitted on.
    lifecycle_verdicts: Vec<Result<(), Denial>>,
    /// The thread running the lifecycle owner's own work, set by [`HookGate::lifecycle_work`] for the life of its guard. Its admissions read `lifecycle_verdicts`; every other thread reads `verdicts`.
    lifecycle_thread: Option<std::thread::ThreadId>,
    /// Activation admissions reuse this [`EvidenceEvaluator::judge_compressed_activation`] verdict until `evaluator` is replaced.
    activation: Result<(), Denial>,
    /// What admissions keep between them to read the control record.
    control_cache: crate::projection_lifecycle::ControlCache,
    disabled: bool,
    /// The token every grant under `evaluator` carries; replaced with the evaluator.
    invalidated: CancellationToken,
}

impl GateState {
    fn set_evaluator(&mut self, evaluator: Option<EvidenceEvaluator>) {
        self.verdicts = evaluator.as_ref().map_or_else(Vec::new, judge_all);
        self.lifecycle_verdicts = evaluator
            .as_ref()
            .map_or_else(Vec::new, judge_all_lifecycle_work);
        self.activation = evaluator
            .as_ref()
            .map_or(Err(Denial::NoManifest), |evaluator| {
                evaluator.judge_compressed_activation()
            });
        self.evaluator = evaluator;
    }

    /// The installed evaluator's verdict for `hook` on the calling thread: the lifecycle-work verdict for the thread running the lifecycle owner's work, the reader's verdict for every other; [`Denial::NoManifest`] without an evaluator.
    fn verdict(&self, hook: ProjectionHook) -> Result<(), Denial> {
        if self.lifecycle_thread == Some(std::thread::current().id()) {
            Self::verdict_in(&self.lifecycle_verdicts, hook)
        } else {
            self.reader_verdict(hook)
        }
    }

    /// The installed evaluator's [`EvidenceEvaluator::judge`] verdict for `hook`, whatever thread asks: what a judgment shared between threads is formed from.
    fn reader_verdict(&self, hook: ProjectionHook) -> Result<(), Denial> {
        Self::verdict_in(&self.verdicts, hook)
    }

    fn verdict_in(verdicts: &[Result<(), Denial>], hook: ProjectionHook) -> Result<(), Denial> {
        ProjectionHook::ALL
            .iter()
            .position(|known| *known == hook)
            .and_then(|index| verdicts.get(index))
            .cloned()
            .unwrap_or(Err(Denial::NoManifest))
    }

    /// Cancels every outstanding grant and starts a token for the next ones. A disable cancels without starting one, which is what keeps the gate latched.
    fn invalidate_grants(&mut self) {
        self.invalidated.cancel();
        self.invalidated = CancellationToken::new();
    }
}

/// The mark [`HookGate::lifecycle_work`] sets; dropping it clears the mark. It stays on the thread that took it.
#[must_use = "the mark lasts only while the guard is held"]
pub(crate) struct LifecycleWork<'a> {
    gate: &'a HookGate,
    _thread: std::marker::PhantomData<*const ()>,
}

impl Drop for LifecycleWork<'_> {
    fn drop(&mut self) {
        self.gate
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .lifecycle_thread = None;
    }
}

/// The shared gate every hook consults. It starts closed. `close`, and `renew` when its evidence withdraws a hook, cancel the previous grant's token before the new state is visible, and a group of hooks is judged under one state, so no grant spans two manifests.
pub struct HookGate {
    state: Mutex<GateState>,
    /// Advances under the `state` lock after every change to the evaluator, the verdicts, or the latch, so a [`VectorJudgment`] formed at one value describes the state until the next.
    epoch: std::sync::atomic::AtomicU64,
    data_home: Option<PathBuf>,
    /// The lifecycle control directory under `data_home` and its record's path, which every admission reads.
    control: Option<(PathBuf, PathBuf)>,
    #[cfg(feature = "test-support")]
    ledger: Mutex<std::collections::VecDeque<LedgerEntry>>,
}

impl HookGate {
    /// Stores the data home so admission checks consult durable lifecycle state.
    pub fn for_home(data_home: &Path) -> Self {
        use crate::projection_lifecycle::{CONTROL_DIR, CONTROL_RECORD};
        let dir = data_home.join(CONTROL_DIR);
        let record = dir.join(CONTROL_RECORD);
        Self {
            data_home: Some(data_home.to_owned()),
            control: Some((dir, record)),
            ..Self::empty()
        }
    }

    /// A gate with no manifest denies every hook.
    #[cfg(feature = "test-support")]
    pub fn closed() -> Self {
        Self::empty()
    }

    fn empty() -> Self {
        Self {
            data_home: None,
            control: None,
            epoch: std::sync::atomic::AtomicU64::new(1),
            state: Mutex::new(GateState {
                evaluator: None,
                verdicts: Vec::new(),
                lifecycle_verdicts: Vec::new(),
                lifecycle_thread: None,
                activation: Err(Denial::NoManifest),
                control_cache: Default::default(),
                disabled: false,
                invalidated: CancellationToken::new(),
            }),
            #[cfg(feature = "test-support")]
            ledger: Mutex::new(std::collections::VecDeque::new()),
        }
    }

    /// Installs `evaluator` and cancels every grant issued before it. Product code renews through the admission owner, which cancels only what the new evidence withdraws.
    #[cfg(feature = "test-support")]
    pub fn install(&self, evaluator: EvidenceEvaluator) {
        self.replace(Some(evaluator));
    }

    /// Installs `evaluator` without cancelling grants when the manifest and identity match, every hook the old evaluator admitted stays admitted, and an admitted activation stays admitted under the same binding. Any other change cancels as [`HookGate::close`] does. A disabled gate stores the evaluator and stays latched.
    pub(crate) fn renew(&self, evaluator: EvidenceEvaluator) -> Renewal {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let verdicts = judge_all(&evaluator);
        let lifecycle_verdicts = judge_all_lifecycle_work(&evaluator);
        let activation = evaluator.judge_compressed_activation();
        // A grant is kept only while the verdict it was issued on still admits its hook: a reader's on `verdicts`, the lifecycle thread's on `lifecycle_verdicts`.
        let still_admitted = |old: &[Result<(), Denial>], new: &[Result<(), Denial>]| {
            old.iter()
                .zip(new)
                .all(|(old, new)| old.is_err() || new.is_ok())
        };
        let renewal = if state.disabled {
            Renewal::Disabled
        } else if state.evaluator.as_ref().is_none_or(|old| {
            old.manifest == evaluator.manifest
                && old.current == evaluator.current
                && still_admitted(&state.verdicts, &verdicts)
                && still_admitted(&state.lifecycle_verdicts, &lifecycle_verdicts)
                && (state.activation.is_err()
                    || (activation.is_ok() && old.binding == evaluator.binding))
        }) {
            Renewal::Kept
        } else {
            state.invalidate_grants();
            Renewal::Invalidated
        };
        state.evaluator = Some(evaluator);
        state.verdicts = verdicts;
        state.lifecycle_verdicts = lifecycle_verdicts;
        state.activation = activation;
        self.advance();
        renewal
    }

    /// Marks the calling thread as running the lifecycle owner's own work until the guard drops. While it holds, this thread's admissions are judged by [`EvidenceEvaluator::judge_lifecycle_work`], so the owner catches up, rebuilds, and completes a family that trails the kernel past `catchup_lag_commits`; every other thread's admissions, a reader's pin and a supervisor's dispatch among them, stay judged by [`EvidenceEvaluator::judge`]. A supervisor the marked thread starts is admitted with that slice and judged by [`EvidenceEvaluator::judge`] on its own thread from then on. The caller holds the owner's manager for the life of the guard, which admits one slice or request at a time, and the work that needs the verdict stays on the calling thread.
    pub(crate) fn lifecycle_work(&self) -> LifecycleWork<'_> {
        let replaced = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .lifecycle_thread
            .replace(std::thread::current().id());
        // Judged after the state lock is released, so a broken precondition leaves the gate usable.
        debug_assert!(
            replaced.is_none(),
            "one slice or request holds the lifecycle mark at a time"
        );
        LifecycleWork {
            gate: self,
            _thread: std::marker::PhantomData,
        }
    }

    /// `renew` for tests of the refresh path, which keeps grants whose verdicts did not change and withdraws the rest.
    #[cfg(feature = "test-support")]
    pub fn renew_for_test(&self, evaluator: EvidenceEvaluator) -> Renewal {
        self.renew(evaluator)
    }

    /// Removes the evaluator: nothing is admitted until another is installed.
    pub fn close(&self) {
        self.replace(None);
    }

    /// Cancels ordinary grants without discarding the limit evidence needed for cleanup.
    pub(crate) fn disable(&self) {
        let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
        state.disabled = true;
        state.invalidated.cancel();
        self.advance();
    }

    /// Consults the durable record before an admission. A `Disabled` record, or one that was read and refused, latches the gate closed; a record that could not be read denies only this call, since the next lifecycle open or write repairs it and no durable stop exists.
    /// The caller holds `state` across the probe and the latch, so `authorized_recovery`, which persists the recovered record under the same lock, cannot interleave with a stale observation.
    fn observe_stop(&self, mut state: Option<&mut GateState>) -> Result<(), Denial> {
        use crate::projection_lifecycle::{ProjectionLifecycle, Unreadable};
        let Some((dir, record)) = &self.control else {
            return Ok(());
        };
        let cache = state.as_deref_mut().map(|state| &mut state.control_cache);
        let stop = ProjectionLifecycle::probe_stop(dir, record, cache)
            .map_err(|Unreadable(reason)| Denial::ControlUnreadable(reason))?;
        if stop && let Some(state) = state {
            state.disabled = true;
            state.invalidated.cancel();
            self.advance();
        }
        Ok(())
    }

    pub(crate) fn authorized_recovery(
        &self,
        home: &Path,
        expected: &InvalidationIdentity,
        persist: impl FnOnce() -> Result<(), crate::projection_lifecycle::IntentRefusal>,
    ) -> Result<(), crate::projection_lifecycle::IntentRefusal> {
        use crate::projection_lifecycle::IntentRefusal;
        if self.data_home.as_deref().is_some_and(|bound| bound != home) {
            return Err(IntentRefusal::Revoked);
        }
        let mut state = self.state.lock().map_err(|_| IntentRefusal::Revoked)?;
        let evaluator = state
            .evaluator
            .as_ref()
            .ok_or(IntentRefusal::Denied(Denial::NoManifest))?;
        if evaluator.current != *expected {
            return Err(IntentRefusal::Denied(Denial::EvidenceIdentity));
        }
        for hook in [
            ProjectionHook::EmbeddingBootstrap,
            ProjectionHook::EmbeddingBackfill,
        ] {
            state.verdict(hook).map_err(IntentRefusal::Denied)?;
        }
        persist()?;
        state.invalidate_grants();
        state.disabled = false;
        self.advance();
        Ok(())
    }

    /// Cleanup consumes resource evidence, not a query or hook grant.
    pub(crate) fn cleanup_limits(
        &self,
        expected: &InvalidationIdentity,
        requested: &[(&str, u64)],
    ) -> Result<(), Denial> {
        let state = self.cleanup_state(expected)?;
        let evaluator = state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
        requested_within(evaluator, requested)
    }

    pub(crate) fn cleanup_envelope(
        &self,
        expected: &InvalidationIdentity,
    ) -> Result<(u32, i64), Denial> {
        let state = self.cleanup_state(expected)?;
        let evaluator = state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
        let attempts = u32::try_from(evaluator.limit("retry_attempts")?)
            .ok()
            .filter(|n| *n > 0);
        let duration = i64::try_from(
            evaluator
                .limit("physical_drain_ms")?
                .min(evaluator.limit("B_recovery_ms")?),
        )
        .ok()
        .filter(|n| *n > 0);
        attempts
            .zip(duration)
            .ok_or_else(|| Denial::Failed(Gate::Resource, "invalid cleanup envelope".to_owned()))
    }

    fn cleanup_state(
        &self,
        expected: &InvalidationIdentity,
    ) -> Result<MutexGuard<'_, GateState>, Denial> {
        let state = self.state.lock().map_err(|_| Denial::NoManifest)?;
        let evaluator = state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
        if *expected != evaluator.current
            || *expected != evaluator.manifest.identity
            || *expected != evaluator.evidence.identity
            || evaluator.manifest.protocol_version != expected.limit_manifest_protocol_version
        {
            return Err(Denial::EvidenceIdentity);
        }
        evaluator.resource()?;
        Ok(state)
    }

    fn replace(&self, evaluator: Option<EvidenceEvaluator>) {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.invalidate_grants();
        state.set_evaluator(evaluator);
        self.advance();
    }

    /// Called with the `state` lock held, after the change it publishes.
    fn advance(&self) {
        self.epoch
            .fetch_add(1, std::sync::atomic::Ordering::Release);
    }

    /// The most recent 65,536 requests judged, oldest first.
    #[cfg(feature = "test-support")]
    pub fn ledger(&self) -> Vec<LedgerEntry> {
        self.ledger
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .cloned()
            .collect()
    }

    /// Appends `entries` and keeps the most recent `LEDGER_ENTRIES`, so a test daemon that admits for days holds a bounded ledger.
    #[cfg(feature = "test-support")]
    fn record(&self, entries: impl IntoIterator<Item = LedgerEntry>) {
        let mut ledger = self
            .ledger
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        ledger.extend(entries);
        let excess = ledger.len().saturating_sub(LEDGER_ENTRIES);
        ledger.drain(..excess);
    }

    /// Admits all hooks at `entry` when each judge succeeds under the same gate state. A poisoned gate denies as a closed one does, and so does an empty request.
    ///
    /// # Errors
    ///
    /// Returns the first [`Denial`] in `hooks` order; every hook is still judged.
    pub fn admit_all(
        &self,
        hooks: &[ProjectionHook],
        entry: EntryPoint,
    ) -> Result<Vec<Admission>, Denial> {
        if hooks.is_empty() {
            return Err(Denial::NoManifest);
        }
        let mut state: Option<MutexGuard<'_, GateState>> = self.state.lock().ok();
        let observed = self.observe_stop(state.as_deref_mut());
        let verdicts: Vec<Result<Admission, Denial>> = hooks
            .iter()
            .map(|hook| {
                observed.clone()?;
                let state = state.as_deref().ok_or(Denial::NoManifest)?;
                if state.disabled {
                    return Err(Denial::RecoveryRequired);
                }
                state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
                state.verdict(*hook)?;
                Ok(Admission {
                    hook: *hook,
                    entry,
                    invalidated: state.invalidated.clone(),
                })
            })
            .collect();
        drop(state);
        #[cfg(feature = "test-support")]
        self.record(
            hooks
                .iter()
                .zip(&verdicts)
                .map(|(hook, verdict)| LedgerEntry {
                    hook: *hook,
                    entry,
                    verdict: verdict.as_ref().map(|_| ()).map_err(Clone::clone),
                }),
        );
        verdicts.into_iter().collect()
    }

    /// # Errors
    ///
    /// Returns the [`Denial`] of `hook`.
    pub fn admit(&self, hook: ProjectionHook, entry: EntryPoint) -> Result<Admission, Denial> {
        self.admit_all(&[hook], entry)
            .map(|mut admissions| admissions.remove(0))
    }

    /// Admits `hook` at `entry` and checks `expected` and `requested` as [`Self::check_limits`] does, under one gate-state lock. With `test-support`, the ledger records the admission verdict.
    ///
    /// # Errors
    ///
    /// Returns the admission's [`Denial`] when admission fails; otherwise the first denial of the invalidation, identity, or limit checks.
    pub(crate) fn admit_within_limits(
        &self,
        hook: ProjectionHook,
        entry: EntryPoint,
        expected: &ProjectionIdentity,
        requested: &[(&str, u64)],
    ) -> Result<Admission, Denial> {
        let mut state: Option<MutexGuard<'_, GateState>> = self.state.lock().ok();
        let observed = self.observe_stop(state.as_deref_mut());
        let judged = observed.and_then(|()| {
            let state = state.as_deref().ok_or(Denial::NoManifest)?;
            if state.disabled {
                return Err(Denial::RecoveryRequired);
            }
            let evaluator = state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
            state.verdict(hook)?;
            Ok((state, evaluator))
        });
        #[cfg(feature = "test-support")]
        let admitted = judged.as_ref().map(|_| ()).map_err(Clone::clone);
        let verdict = judged.and_then(|(state, evaluator)| {
            let grant = Admission {
                hook,
                entry,
                invalidated: state.invalidated.clone(),
            };
            if grant.invalidated.is_cancelled() {
                return Err(Denial::Invalidated);
            }
            if evaluator.current != *expected {
                return Err(Denial::EvidenceIdentity);
            }
            requested_within(evaluator, requested)?;
            Ok(grant)
        });
        drop(state);
        #[cfg(feature = "test-support")]
        self.record([LedgerEntry {
            hook,
            entry,
            verdict: admitted,
        }]);
        verdict
    }

    /// Admits production use or full-corpus publication of compressed vector layers under the gate's current state, judged by [`EvidenceEvaluator::judge_compressed_activation`]. The grant carries the same invalidation token as every hook grant, so a changed manifest or identity withdraws it too.
    ///
    /// # Errors
    ///
    /// Returns the [`Denial`]; a gate without a manifest, a disabled gate, a durable stop record, or a manifest whose flag is off refuses before any evidence is read.
    pub fn admit_compressed_activation(&self) -> Result<ActivationGrant, Denial> {
        let mut state: Option<MutexGuard<'_, GateState>> = self.state.lock().ok();
        self.observe_stop(state.as_deref_mut())?;
        let state = state.ok_or(Denial::NoManifest)?;
        if state.disabled {
            return Err(Denial::RecoveryRequired);
        }
        if state.evaluator.is_none() {
            return Err(Denial::NoManifest);
        }
        state.activation.clone()?;
        Ok(ActivationGrant {
            invalidated: state.invalidated.clone(),
        })
    }

    /// Returns [`Denial::EvidenceIdentity`] unless `data_home` matches; an unbound gate is accepted only with `test-support`.
    pub(crate) fn require_selection_home(&self, data_home: &Path) -> Result<(), Denial> {
        match self.data_home.as_deref() {
            Some(home) if home == data_home => Ok(()),
            #[cfg(feature = "test-support")]
            None => Ok(()),
            _ => Err(Denial::EvidenceIdentity),
        }
    }

    /// Requires this gate to carry evidence for `identity` at `data_home`.
    pub(crate) fn require_binding(
        &self,
        data_home: &Path,
        identity: &ProjectionIdentity,
    ) -> Result<(), Denial> {
        let state = self.state.lock().map_err(|_| Denial::NoManifest)?;
        let evaluator = state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
        let expected = InvalidationIdentity::from(identity);
        if self.data_home.as_deref() != Some(data_home)
            || evaluator.manifest.identity != expected
            || evaluator.evidence.identity != expected
        {
            return Err(Denial::EvidenceIdentity);
        }
        Ok(())
    }

    /// Checks only `requested`; the caller supplies every charge its operation needs.
    pub fn check_limits(
        &self,
        grant: &Admission,
        expected: &InvalidationIdentity,
        requested: &[(&str, u64)],
    ) -> Result<(), Denial> {
        let state = self.state.lock().map_err(|_| Denial::NoManifest)?;
        if state.disabled {
            return Err(Denial::RecoveryRequired);
        }
        if grant.invalidated.is_cancelled() {
            return Err(Denial::Invalidated);
        }
        let evaluator = state.evaluator.as_ref().ok_or(Denial::NoManifest)?;
        if *expected != evaluator.current {
            return Err(Denial::EvidenceIdentity);
        }
        state.verdict(grant.hook)?;
        requested_within(evaluator, requested)
    }

    /// [`Self::check_limits`] of one [`VECTOR_LIMITS`] charge, judged through `judgment`, which the caller keeps across calls for `expected`. The gate's lock is taken only when its state changed since `judgment` was formed or when the charge is refused for a reason other than the grant's token or the limit itself, so every refusal is the one `check_limits` gives.
    ///
    /// # Errors
    ///
    /// As [`Self::check_limits`].
    pub(crate) fn check_vector_limit(
        &self,
        judgment: &mut VectorJudgment,
        grant: &Admission,
        expected: &InvalidationIdentity,
        limit: &str,
        observed: u64,
    ) -> Result<(), Denial> {
        let epoch = self.epoch.load(std::sync::atomic::Ordering::Acquire);
        if judgment.epoch != epoch {
            *judgment = self.judge_vector(expected);
        }
        let hook = ProjectionHook::ALL
            .iter()
            .position(|known| *known == grant.hook);
        let index = VECTOR_LIMITS.iter().position(|name| *name == limit);
        if let (Some(hook), Some(index)) = (hook, index)
            && judgment.admitted & (1 << hook) != 0
            && let Some(max) = judgment.limits[index]
            && !self.state.is_poisoned()
        {
            if grant.invalidated.is_cancelled() {
                return Err(Denial::Invalidated);
            }
            if observed > max {
                return Err(Denial::LimitExceeded {
                    limit: limit.to_owned(),
                    observed,
                    max,
                });
            }
            return Ok(());
        }
        self.check_limits(grant, expected, &[(limit, observed)])
    }

    fn judge_vector(&self, expected: &InvalidationIdentity) -> VectorJudgment {
        let Ok(state) = self.state.lock() else {
            return VectorJudgment::default();
        };
        let epoch = self.epoch.load(std::sync::atomic::Ordering::Relaxed);
        let Some(evaluator) = state
            .evaluator
            .as_ref()
            .filter(|evaluator| !state.disabled && evaluator.current == *expected)
        else {
            return VectorJudgment {
                epoch,
                ..VectorJudgment::default()
            };
        };
        let admitted = ProjectionHook::ALL
            .iter()
            .enumerate()
            .filter(|(_, hook)| state.reader_verdict(**hook).is_ok())
            .fold(0u16, |bits, (index, _)| bits | (1 << index));
        VectorJudgment {
            epoch,
            admitted,
            limits: VECTOR_LIMITS.map(|name| evaluator.limit(name).ok()),
        }
    }
}

/// Every state check [`HookGate::check_limits`] makes for one identity under one gate epoch: which hooks pass and each [`VECTOR_LIMITS`] value. The grant's token and the charge are judged on each call.
#[derive(Debug, Default)]
pub(crate) struct VectorJudgment {
    /// Zero before the first judgment; the gate's epoch starts at one.
    epoch: u64,
    /// Bit `i` is set when hook `ProjectionHook::ALL[i]` passes every state check for the identity.
    admitted: u16,
    limits: [Option<u64>; VECTOR_LIMITS.len()],
}

/// Requires each requested charge to fit its manifest limit.
fn requested_within(
    evaluator: &EvidenceEvaluator,
    requested: &[(&str, u64)],
) -> Result<(), Denial> {
    for &(name, observed) in requested {
        let max = evaluator.limit(name)?;
        if observed > max {
            return Err(Denial::LimitExceeded {
                limit: name.to_owned(),
                observed,
                max,
            });
        }
    }
    Ok(())
}
