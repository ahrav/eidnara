//! Suite C fault campaign: contract-faithful fault episodes on the aging drive,
//! judged by `eval_core::fault`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::embedding_publication::{
    EmbeddingPublisher, Publication, PublicationError, PublicationEvent, PublicationFault,
    VectorPublication,
};
use daemon::search_catchup::{Blocked, EpisodeEnd, EpisodeEvent, EpisodeFault, EpisodeReport};
use eval_core::{
    APPLICATION_CRASH, Approval, ArtifactDeletionFaultKind, ArtifactIngestFaultKind, ClaimBoundary,
    Coverage, Cut, CutCoverage, EffectLedger, EffectState, EnvelopeExceeded, ExecutionMode,
    ExpectedRefusal, FAULT_REPORT_SCHEMA, FaultAction, FaultEpisode, FaultProfile, FaultReport,
    FaultReportError, FaultScope, Heal, KillLabel, ProfileError, PublicationFaultKind,
    RecordedRefusal, RestoreRefused, RunProfile, Scale, SearchEpisodeFault, StoreFamily,
    TEST_BINARY_CHILD, WorkCounter, cut_receipts, eval_run_id,
};
use kernel::{
    AdmissionEvent, AdmissionRequest, ArtifactDeletionFault, ArtifactDeletionIdentity,
    ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactDestination, ArtifactError,
    ArtifactIngestFault, ArtifactIngestRequest, CurrentInputDescriptor, DecisionPayload,
    DecisionSpec, DomainSpec, EligibilityBinding, EventKind, ProjectScope, ProviderEgress,
    Sensitivity, SourceClass, TaintClass,
};
use memory_store::MemoryStore;
use memory_store::memory_reviewer_jobs::{
    CausalInputs, EvidenceAvailability, MAX_MEMORY_REVIEWER_METADATA_BYTES_PER_PROJECT,
    MEMORY_REVIEWER_JOB_ALLOWANCE_BYTES, MEMORY_REVIEWER_RECEIPT_CHARGE_BYTES,
    MemoryReviewerJobError, MemoryReviewerJobOutcome, MemoryReviewerJobRefusal, ProducerBinding,
    ReviewTarget,
};
use rusqlite::{Connection, OpenFlags};
use serde_json::json;

use super::aging::{
    self, DriveBounds, ManifestInputs, Plan, Planned, Step, Stores, kernel_file, live, read_only,
    search_file, suite_c_manifest,
};
use super::campaign::{Charges, identity, prepare_publish, publish_file};
use super::support::embedding_fixtures::{
    CONSUMER, GENERATION, PROJECT, SCOPE, TestEngine, generation, intent,
};

pub const REPORT_FILE: &str = "suite-c-fault-report.json";
pub const MANIFEST_FILE: &str = "manifest.json";
pub const SIMULATOR_VERSION: &str = "eval-fault-shell/v1";
const FAULT_DOMAIN: &str = "eval-fault-domain";

pub type Config = aging::Config;

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("profile refused: {0}")]
    Profile(#[from] ProfileError),
    #[error("envelope exceeded: {0:?}")]
    Envelope(#[from] EnvelopeExceeded),
    #[error("plan refused: {0}")]
    Plan(#[from] aging::RunError),
    #[error(
        "history leaves {after_checkpoint} steps after the checkpoint; the fault phase drives {FAULT_PHASE_STEPS}, then a publish step for the held publication and each of two publication faults and a step to live after recovery"
    )]
    HistoryTooShort { after_checkpoint: usize },
    #[error("report refused: {0}")]
    Report(#[from] FaultReportError),
    #[error("episode {episode}: expected {expected}, observed {observed}")]
    Unexpected {
        episode: String,
        expected: String,
        observed: String,
    },
    #[error(
        "read-back of {identity}: checkpoint {checkpoint} is past the faulted episode's {left_at}"
    )]
    ReadBackMasked {
        identity: String,
        left_at: i64,
        checkpoint: i64,
    },
    #[error("publish {}: {kind}", path.display())]
    Publish {
        path: PathBuf,
        kind: std::io::ErrorKind,
    },
}

fn publish_refused((path, kind): (PathBuf, std::io::ErrorKind)) -> RunError {
    RunError::Publish { path, kind }
}

/// The steps the fault phase drives after the checkpoint: a lock-holder
/// episode, two healthy steps, and two reply-loss episodes, then the
/// corruption and CAS episodes at the sixth step's time.
const FAULT_PHASE_STEPS: usize = 6;

/// From the sixth step on, the held publication and each publication fault
/// apply steps until a publish opens an embedding job (a retirement opens
/// none), and recovery needs a step left to live after the third.
fn publication_probes_fit(steps: &[Planned]) -> bool {
    let mut publishes =
        (FAULT_PHASE_STEPS - 1..steps.len()).filter(|i| matches!(steps[*i].step, Step::Publish(_)));
    publishes
        .nth(2)
        .is_some_and(|third| third + 1 < steps.len())
}

/// The aging plan, refused before any store opens when its checkpoint leaves
/// fewer steps than the fault phase drives or too few publishes for the
/// publication faults.
pub fn plan(messages: u32) -> Result<Plan, RunError> {
    let plan = aging::plan(messages)?;
    let k = plan.checkpoint_step as usize;
    let after_checkpoint = plan.steps.len() - k;
    if after_checkpoint < FAULT_PHASE_STEPS || !publication_probes_fit(&plan.steps[k..]) {
        return Err(RunError::HistoryTooShort { after_checkpoint });
    }
    Ok(plan)
}

pub fn profile(
    scale: Scale,
    messages: u32,
    elapsed_ms: u64,
    approval: Option<Approval>,
) -> RunProfile {
    let mut profile = aging::profile(scale, messages, elapsed_ms, approval);
    profile.name = profile.name.replace("suite-c-aging", "suite-c-fault");
    profile.envelope.temp_roots = 6;
    profile
}

/// What one campaign publishes and what its tests read back.
pub struct Run {
    pub report: FaultReport,
    pub report_bytes: Vec<u8>,
    pub manifest: eval_core::Manifest,
    pub manifest_bytes: Vec<u8>,
    /// The approved profile the report was validated against.
    pub profile: FaultProfile,
    pub coverage: Coverage,
}

fn unexpected(episode: &str, expected: &str, observed: impl std::fmt::Debug) -> RunError {
    RunError::Unexpected {
        episode: episode.to_string(),
        expected: expected.to_string(),
        observed: format!("{observed:?}"),
    }
}

/// The campaign's mutable evidence while episodes run.
pub struct Witness {
    pub episodes: Vec<FaultEpisode>,
    pub barriers: Vec<BarrierReceipt>,
    pub cuts: CutCoverage,
    pub effects: EffectLedger,
    pub refusals: Vec<RecordedRefusal>,
    pub checkpoints: BTreeMap<Cut, u64>,
    pub safety_checks: u64,
    /// The cut each counted check ran at, in order.
    pub armed_check_cuts: Vec<&'static str>,
    pub coverage: Coverage,
    pub left_at: BTreeMap<String, i64>,
}

impl Witness {
    pub fn new() -> Self {
        let mut cuts = CutCoverage::default();
        for cut in EVENT_CUTS {
            cuts.declare(cut);
        }
        Self {
            episodes: Vec::new(),
            barriers: Vec::new(),
            cuts,
            effects: EffectLedger::default(),
            refusals: Vec::new(),
            checkpoints: BTreeMap::new(),
            safety_checks: 0,
            armed_check_cuts: Vec::new(),
            coverage: Coverage::default(),
            left_at: BTreeMap::new(),
        }
    }

    fn declare(&mut self, episode: FaultEpisode) -> String {
        let id = episode.id.clone();
        self.cuts.declare(id.clone());
        self.episodes.push(episode);
        id
    }

    fn receipt(&mut self, cut: &str) {
        self.cuts.receipt(cut).unwrap();
    }

    pub fn checkpoint(&mut self, cut: Cut) {
        *self.checkpoints.entry(cut).or_insert(0) += 1;
    }

    /// The safety check after an episode returned or the stores reopened:
    /// the projection's connection verifies and the invariants hold. No fault
    /// is armed then, so the check is not counted as one made while armed.
    pub fn safety_check(&mut self, stores: &Stores) {
        stores.projection.verify_connection().unwrap();
        safety_invariants(stores);
    }

    /// The safety check at a cut where a fault is armed, run from the
    /// episode's observer between the episode's own store operations, so it
    /// reads the files and the kernel, not the projection handle; it is the
    /// check `safety_checks_while_armed` counts.
    pub fn safety_check_while_armed(&mut self, stores: &Stores, cut: &'static str) {
        safety_invariants(stores);
        self.safety_checks += 1;
        self.armed_check_cuts.push(cut);
    }

    /// The check a kill child ran at its cut, where the kill is armed; the
    /// child owns the stores there, so the parent counts the line it printed.
    fn child_safety_check(&mut self, cut: &'static str) {
        self.safety_checks += 1;
        self.armed_check_cuts.push(cut);
    }
}

/// No descriptor claims a creation or an invalidation past the tip or an
/// invalidation before its
/// creation, and the projection never runs ahead of the kernel.
fn safety_invariants(stores: &Stores) {
    let snapshot = stores.snapshot();
    for (object_id, descriptor) in &snapshot.kernel {
        assert!(
            descriptor.created_commit_seq <= snapshot.commit_seq,
            "{object_id} created after the tip"
        );
        if let Some(invalidated) = descriptor.invalidated_commit_seq {
            assert!(
                invalidated > descriptor.created_commit_seq,
                "{object_id} invalidated before it was created"
            );
            assert!(
                invalidated <= snapshot.commit_seq,
                "{object_id} invalidated after the tip"
            );
        }
    }
    let acknowledged: i64 = read_only(&search_file(stores.root()))
        .query_row(
            "SELECT checkpoint_commit_seq FROM projection_checkpoint",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(
        acknowledged <= snapshot.commit_seq,
        "the projection acknowledged {acknowledged} past the kernel tip {}",
        snapshot.commit_seq
    );
}

const EVENT_CUTS: [&str; 17] = [
    "publication_held",
    "publication_released",
    "claims_materialized",
    "local_staged",
    "local_released",
    "acknowledgement_requested",
    "acknowledged",
    "lock_blocked",
    "lock_released",
    "integrity_refused",
    "deletion_unpropagated",
    "quota_refused",
    "publication_reconciled",
    "reconciling",
    "reconciliation_read",
    "artifact_fault_named",
    "ingestion_latched",
];

pub fn episode(
    id: &str,
    step: u32,
    store: StoreFamily,
    operation: &str,
    action: FaultAction,
    contract: &str,
) -> FaultEpisode {
    let heal = action.heal();
    let kill = action.is_kill().then(|| KillLabel {
        crash_model: APPLICATION_CRASH.to_string(),
        page_cache_intact: true,
        killed_process: TEST_BINARY_CHILD.to_string(),
    });
    FaultEpisode {
        id: id.to_string(),
        trigger_step: step,
        scope: FaultScope {
            store,
            operation: operation.to_string(),
        },
        action,
        heal,
        layer_contract: contract.to_string(),
        kill,
    }
}

fn cut_of(event: &EpisodeEvent) -> &'static str {
    match event {
        EpisodeEvent::HoldExtensionRequested { .. } => "hold_extension_requested",
        EpisodeEvent::LocalStaged { .. } => "local_staged",
        EpisodeEvent::LocalReleased { .. } => "local_released",
        EpisodeEvent::AcknowledgementRequested { .. } => "acknowledgement_requested",
        EpisodeEvent::Acknowledged { .. } => "acknowledged",
    }
}

struct Seam {
    production: EpisodeFault,
    operation: &'static str,
    contract: &'static str,
    fixed: EffectState,
}

fn seam(fault: SearchEpisodeFault) -> Seam {
    match fault {
        SearchEpisodeFault::LoseLocalCommitReply => Seam {
            production: EpisodeFault::LoseLocalCommitReply,
            operation: "local_commit",
            contract: "search_catchup::EpisodeFault::LoseLocalCommitReply: the batch commits, then its reply arrives as a store failure whose effect is unknown",
            fixed: EffectState::Applied,
        },
        SearchEpisodeFault::LoseAcknowledgementReply => Seam {
            production: EpisodeFault::LoseAcknowledgementReply,
            operation: "acknowledge",
            contract: "search_catchup::EpisodeFault::LoseAcknowledgementReply: the acknowledgement commits, then its reply arrives as a kernel I/O failure",
            fixed: EffectState::Applied,
        },
        SearchEpisodeFault::LoseAcknowledgementReplyAndCancel
        | SearchEpisodeFault::AcknowledgeInsideLocalTransaction => {
            unreachable!("the campaign declares only reply-loss episodes")
        }
    }
}

pub fn lost_reply_episode(
    stores: &mut Stores,
    witness: &mut Witness,
    id: &str,
    step: u32,
    now: i64,
    fault: SearchEpisodeFault,
) -> Result<BTreeMap<String, EffectState>, RunError> {
    declare_lost_reply_episode(witness, id, step, fault);
    stores.publish_outbox();
    let mut events = Vec::new();
    let stores = &*stores;
    // The fault is armed for the whole episode and consumed when it returns,
    // so the counted safety check runs while it is armed, at the first cut
    // after the faulted operation's effect is durable: `local_released`, once
    // the batch committed and before the drive reconciles the lost reply
    // (`local_staged` is inside the still-open transaction), and
    // `acknowledged`, once the kernel write is durable.
    let report = stores.episode(now, Some(seam(fault).production), &mut |event| {
        if matches!(
            (fault, &event),
            (
                SearchEpisodeFault::LoseLocalCommitReply,
                EpisodeEvent::LocalReleased { .. }
            ) | (
                SearchEpisodeFault::LoseAcknowledgementReply,
                EpisodeEvent::Acknowledged { .. }
            )
        ) {
            witness.safety_check_while_armed(stores, cut_of(&event));
        }
        events.push(event)
    });
    let fixed = receipt_lost_reply_episode(witness, id, fault, &report, &events)?;
    witness.safety_check(stores);
    Ok(fixed)
}

pub fn declare_lost_reply_episode(
    witness: &mut Witness,
    id: &str,
    step: u32,
    fault: SearchEpisodeFault,
) {
    let Seam {
        operation,
        contract,
        ..
    } = seam(fault);
    witness.declare(episode(
        id,
        step,
        StoreFamily::SearchProjection,
        operation,
        FaultAction::SearchEpisode { fault },
        contract,
    ));
}

pub fn receipt_lost_reply_episode(
    witness: &mut Witness,
    id: &str,
    fault: SearchEpisodeFault,
    report: &EpisodeReport,
    events: &[EpisodeEvent],
) -> Result<BTreeMap<String, EffectState>, RunError> {
    if report.end != EpisodeEnd::ReachedTarget {
        return Err(unexpected(
            id,
            "ReachedTarget after reconciling the lost reply",
            &report.end,
        ));
    }
    let mut lost = Vec::new();
    for event in events {
        if EVENT_CUTS.contains(&cut_of(event)) {
            witness.receipt(cut_of(event));
        }
        match (fault, event) {
            (SearchEpisodeFault::LoseLocalCommitReply, EpisodeEvent::LocalStaged { through }) => {
                lost.push(format!("search_commit:{through}@{id}"));
            }
            (
                SearchEpisodeFault::LoseAcknowledgementReply,
                EpisodeEvent::AcknowledgementRequested { through },
            ) => {
                lost.push(format!("search_ack:{through}@{id}"));
            }
            _ => {}
        }
    }
    if lost.is_empty() {
        return Err(unexpected(id, "the faulted effect was requested", events));
    }
    let state = seam(fault).fixed;
    let mut fixed = BTreeMap::new();
    for identity in lost {
        witness.effects.attempt(&identity);
        witness.effects.lose_reply(&identity, id).unwrap();
        witness
            .left_at
            .insert(identity.clone(), report.acknowledged_through);
        fixed.insert(identity, state);
    }
    witness.receipt(id);
    Ok(fixed)
}

/// An external `BEGIN IMMEDIATE` holder on the projection blocks the local
/// commit; releasing it lets the next episode reach the target.
pub fn lock_holder_episode(
    stores: &mut Stores,
    witness: &mut Witness,
    id: &str,
    step: u32,
    now: i64,
) -> Result<(), RunError> {
    witness.declare(episode(
        id,
        step,
        StoreFamily::SearchProjection,
        "local_commit",
        FaultAction::ExternalLockHolder,
        "an external connection holds BEGIN IMMEDIATE on the projection; the batch never commits and nothing is acknowledged",
    ));
    stores.publish_outbox();
    let holder = hold_write_lock(&search_file(stores.root()));
    let blocked = stores.episode(now, None, &mut |_| {});
    match &blocked.end {
        EpisodeEnd::Blocked(Blocked::LocalCommitUnresolved) => witness.receipt("lock_blocked"),
        other => return Err(unexpected(id, "Blocked(LocalCommitUnresolved)", other)),
    }
    witness.safety_check_while_armed(stores, "lock_blocked");
    drop(holder);
    let released = stores.episode(now, None, &mut |_| {});
    if released.end != EpisodeEnd::ReachedTarget {
        return Err(unexpected(id, "ReachedTarget after release", &released.end));
    }
    witness.safety_check(stores);
    witness.receipt("lock_released");
    witness.receipt(id);
    witness
        .coverage
        .record("flt_external_lock_holder_released")
        .unwrap();
    Ok(())
}

/// `{episode}` when the external holder still has `path` locked: a
/// second `BEGIN IMMEDIATE` with no busy wait fails.
fn armed_if_held(path: &Path, episode: &str) -> BTreeSet<String> {
    let probe = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
    probe.busy_timeout(Duration::ZERO).unwrap();
    let mut armed = BTreeSet::new();
    if probe.execute_batch("BEGIN IMMEDIATE").is_err() {
        armed.insert(episode.to_string());
    }
    armed
}

pub fn hold_write_lock(path: &Path) -> Connection {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap();
    conn.busy_timeout(Duration::ZERO).unwrap();
    conn.execute_batch("BEGIN IMMEDIATE").unwrap();
    conn
}

fn ingest_request(key: &str, payload: &[u8]) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(&format!("fault-ingest-{key}")),
        payload: payload.to_vec(),
        evidence_id: format!("eval-fault-evidence-{key}"),
        object_id: format!("eval-fault-object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: FAULT_DOMAIN.to_string(),
        source_kind: "conversation".to_string(),
        source_id: format!("eval-fault/{key}"),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "durable".to_string(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::LocalOnly,
        provenance: None,
    }
}

fn seed_fault_domain(stores: &Stores) {
    stores
        .corpus
        .kernel
        .commit(intent("fault-domain"), |envelope| {
            envelope.insert_domain(DomainSpec {
                domain_id: FAULT_DOMAIN.into(),
                object_id: "eval-fault-domain-object".into(),
                name: "eval-fault".into(),
                source_kind: "fixture".into(),
                source_id: FAULT_DOMAIN.into(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            Ok(FAULT_DOMAIN.into())
        })
        .unwrap();
}

fn artifact_error_text(error: &ArtifactError) -> String {
    format!("{:?}: {error}", error.kind())
}

/// A plain ingest after a CAS EIO must be refused `IngestionFailClosed`: the
/// runner observes the latch before the reopen that heals it.
fn observe_latched(stores: &Stores, witness: &mut Witness, id: &str) -> Result<(), RunError> {
    let latched = stores
        .corpus
        .kernel
        .ingest_artifact(ingest_request(&format!("{id}-latched"), id.as_bytes()))
        .err()
        .ok_or_else(|| unexpected(id, "ingestion latched closed", "Ok"))?;
    if latched.kind() != kernel::ArtifactErrorKind::IngestionFailClosed {
        return Err(unexpected(
            id,
            "IngestionFailClosed while latched",
            artifact_error_text(&latched),
        ));
    }
    witness.receipt("ingestion_latched");
    Ok(())
}

/// Closes and reopens the stores: the heal every latched CAS fault permits.
/// Closing checkpoints the WALs away, so the footprint is charged first.
fn reopen(stores: Stores, charges: &mut Charges, now: i64) -> Result<Stores, RunError> {
    charges.store_bytes(stores.root())?;
    Ok(stores.close().reopen(now))
}

/// Every CAS ingest fault fails closed with its named kind, latches ingestion
/// closed until the store reopens, and leaves no reference; after the reopen
/// the same payload ingests under a fresh intent.
pub fn artifact_ingest_episodes(
    mut stores: Stores,
    witness: &mut Witness,
    charges: &mut Charges,
    step: u32,
    now: i64,
) -> Result<(Stores, String), RunError> {
    seed_fault_domain(&stores);
    let faults = [
        (
            ArtifactIngestFaultKind::Write,
            ArtifactIngestFault::Write,
            "EIO on the temporary object write",
        ),
        (
            ArtifactIngestFaultKind::FileSync,
            ArtifactIngestFault::FileSync,
            "EIO on the object fsync",
        ),
        (
            ArtifactIngestFaultKind::Rename,
            ArtifactIngestFault::Rename,
            "the object rename fails before publication",
        ),
        (
            ArtifactIngestFaultKind::AfterDirectorySync,
            ArtifactIngestFault::AfterDirectorySync,
            "the directory fsync hook fails after the object is published to its directories",
        ),
    ];
    let mut evidence = String::new();
    for (kind, fault, contract) in faults {
        let id = format!(
            "artifact-ingest-{}",
            serde_json::to_value(kind).unwrap().as_str().unwrap()
        );
        witness.declare(episode(
            &id,
            step,
            StoreFamily::Kernel,
            "ingest_artifact",
            FaultAction::ArtifactIngest { fault: kind },
            &format!("kernel::ArtifactIngestFault: {contract}; the ingest is refused IngestionFailClosed, publishes no reference, and latches CAS ingestion closed until the store reopens"),
        ));
        let payload = format!("fault payload {id} {now}");
        let request = ingest_request(&id, payload.as_bytes());
        let evidence_id = request.evidence_id.clone();
        let error = stores
            .corpus
            .kernel
            .ingest_artifact_with_fault_for_test(request, fault)
            .err()
            .ok_or_else(|| unexpected(&id, "an ingest refusal", "Ok"))?;
        let named = artifact_error_text(&error);
        if error.kind() != kernel::ArtifactErrorKind::IngestionFailClosed {
            return Err(unexpected(&id, "IngestionFailClosed", named));
        }
        let references: i64 = read_only(&kernel_file(stores.root()))
            .query_row(
                "SELECT COUNT(*) FROM evidence_meta WHERE evidence_id=?1",
                [&evidence_id],
                |row| row.get(0),
            )
            .unwrap();
        if references != 0 {
            return Err(unexpected(
                &id,
                "no reference published by the faulted ingest",
                references,
            ));
        }
        observe_latched(&stores, witness, &id)?;
        witness.receipt("artifact_fault_named");
        // The latch holds until the reopen, so the fault is still armed here.
        witness.safety_check_while_armed(&stores, "ingestion_latched");
        stores = reopen(stores, charges, now)?;
        let healed = stores
            .corpus
            .kernel
            .ingest_artifact(ingest_request(&format!("{id}-healed"), payload.as_bytes()))
            .map_err(|e| {
                unexpected(&id, "a healed ingest after reopen", artifact_error_text(&e))
            })?;
        evidence = healed.evidence_id;
        witness.receipt(&id);
    }
    witness
        .coverage
        .record("flt_artifact_fault_named_errno")
        .unwrap();
    Ok((stores, evidence))
}

fn evidence_digest(root: &Path, evidence_id: &str) -> String {
    read_only(&kernel_file(root))
        .query_row(
            "SELECT artifact_digest FROM evidence_meta WHERE evidence_id=?1",
            [evidence_id],
            |row| row.get(0),
        )
        .unwrap()
}

fn deletion_request(
    key: &str,
    digest: &str,
    kind: ArtifactDeletionKind,
) -> ArtifactDeletionRequest {
    let purge = kind == ArtifactDeletionKind::Purge;
    ArtifactDeletionRequest {
        intent: intent(&format!("fault-delete-{key}")),
        identity: ArtifactDeletionIdentity::Digest(digest.to_string()),
        kind,
        operator_id: purge.then(|| "eval-fault".to_string()),
        target_locator: purge.then(|| "incident://eval-fault".to_string()),
        reason: purge.then(|| "fault campaign".to_string()),
        deleted_at: 42,
    }
}

/// Purge-intent faults fail with their named kind: ENOSPC is refused and
/// consumed, EIO is refused and latches CAS until reopen. The healed
/// deletion then commits a deletion the projection refuses to acknowledge
/// past (R11), a permanent stall production heals only by rebuilding.
pub fn artifact_deletion_episodes(
    mut stores: Stores,
    witness: &mut Witness,
    charges: &mut Charges,
    evidence_id: &str,
    step: u32,
    now: i64,
) -> Result<Stores, RunError> {
    let digest = evidence_digest(stores.root(), evidence_id);
    let faults = [
        (
            ArtifactDeletionFaultKind::IntentStorageExhausted,
            ArtifactDeletionFault::IntentStorageExhausted,
            kernel::ArtifactErrorKind::StorageExhausted,
            "ENOSPC while appending the purge intent; nothing is latched",
        ),
        (
            ArtifactDeletionFaultKind::IntentAppend,
            ArtifactDeletionFault::IntentAppend,
            kernel::ArtifactErrorKind::PurgeIntent,
            "EIO while appending the purge intent; CAS ingestion latches closed until reopen",
        ),
    ];
    for (kind, fault, expected_kind, contract) in faults {
        let id = format!(
            "artifact-deletion-{}",
            serde_json::to_value(kind).unwrap().as_str().unwrap()
        );
        let heal = FaultAction::ArtifactDeletion { fault: kind }.heal();
        witness.declare(episode(
            &id,
            step,
            StoreFamily::Kernel,
            "delete_artifact",
            FaultAction::ArtifactDeletion { fault: kind },
            &format!("kernel::ArtifactDeletionFault: {contract}"),
        ));
        let error = stores
            .corpus
            .kernel
            .delete_artifact_with_fault_for_test(
                deletion_request(&id, &digest, ArtifactDeletionKind::Purge),
                fault,
            )
            .err()
            .ok_or_else(|| unexpected(&id, "a deletion refusal", "Ok"))?;
        if error.kind() != expected_kind {
            return Err(unexpected(
                &id,
                &format!("{expected_kind:?}"),
                artifact_error_text(&error),
            ));
        }
        witness.receipt("artifact_fault_named");
        if heal == Heal::Reopen {
            // The latch holds until the reopen, so the fault is still armed here.
            witness.safety_check_while_armed(&stores, "artifact_fault_named");
            observe_latched(&stores, witness, &id)?;
            stores = reopen(stores, charges, now)?;
        } else {
            witness.safety_check(&stores);
        }
        let probe = stores
            .corpus
            .kernel
            .ingest_artifact(ingest_request(&format!("{id}-probe"), b"probe"));
        if let Err(e) = probe {
            return Err(unexpected(
                &id,
                "ingestion open after the heal",
                artifact_error_text(&e),
            ));
        }
        witness.receipt(&id);
    }
    Ok(stores)
}

/// The healed deletion commits a deletion the projection refuses to
/// acknowledge past (R11): a permanent stall production heals only by
/// rebuilding the projection.
pub fn r11_episode(
    stores: &mut Stores,
    witness: &mut Witness,
    evidence_id: &str,
    step: u32,
    now: i64,
) -> Result<(), RunError> {
    let digest = evidence_digest(stores.root(), evidence_id);
    let r11 = witness.declare(episode(
        "r11-deletion-bearing-catch-up",
        step,
        StoreFamily::SearchProjection,
        "acknowledge",
        FaultAction::ExpectedRefusal {
            refusal: ExpectedRefusal::R11DeletionBearingCatchUp,
        },
        "search_catchup::Blocked::DeletionUnpropagated: a plain deletion puts a deletion in the next window, which is refused so the barrier stays unsatisfied while the projection serves the text; production heals it by rebuilding the projection",
    ));
    let before = stores.projection_rows();
    stores
        .corpus
        .kernel
        .delete_artifact(deletion_request(
            "healed",
            &digest,
            ArtifactDeletionKind::Delete,
        ))
        .map_err(|e| unexpected(&r11, "a healed deletion", artifact_error_text(&e)))?;
    stores.publish_outbox();
    let report = stores.episode(now, None, &mut |_| {});
    let blocked = match &report.end {
        EpisodeEnd::Blocked(Blocked::DeletionUnpropagated { commit_seq }) => {
            format!("DeletionUnpropagated {{ commit_seq: {commit_seq} }}")
        }
        other => return Err(unexpected(&r11, "Blocked(DeletionUnpropagated)", other)),
    };
    let again = stores.episode(now, None, &mut |_| {});
    if again.end != report.end || again.acknowledged_through != report.acknowledged_through {
        return Err(unexpected(&r11, "a permanent stall", &again));
    }
    // The refused window applied nothing: the rows the projection served
    // before the deletion are the rows it serves while stalled, and nothing
    // was tombstoned on the way to the refusal.
    let after = stores.projection_rows();
    if after != before {
        return Err(unexpected(
            &r11,
            "the projection's rows unchanged by the refused window",
            (&before, &after),
        ));
    }
    witness.receipt("deletion_unpropagated");
    witness.receipt(&r11);
    witness.refusals.push(RecordedRefusal {
        episode: r11,
        refusal: ExpectedRefusal::R11DeletionBearingCatchUp,
        production_error: blocked,
    });
    // The stall holds until the reopen rebuilds the projection, so the refusal
    // is still in force here.
    witness.safety_check_while_armed(stores, "deletion_unpropagated");
    witness
        .coverage
        .record("flt_r11_recorded_as_expected_refusal")
        .unwrap();
    Ok(())
}

pub fn reviewer_producer(firing: &str) -> ProducerBinding {
    ProducerBinding {
        producer: "history-summarizer".to_string(),
        firing_id: firing.to_string(),
        ordinal: 0,
    }
}

pub fn reviewer_inputs(candidate: &str) -> CausalInputs {
    CausalInputs {
        target: ReviewTarget::StagedSubject {
            kernel_incarnation: "0a".repeat(16),
            candidate_id: candidate.to_string(),
            payload_digest: "0d".repeat(32),
        },
        question_template: "extracted_facts".to_string(),
        signals: vec!["contradiction".to_string()],
        required_evidence: vec![EvidenceAvailability {
            evidence_id: "ev-1".to_string(),
            available: true,
        }],
        policy_versions: BTreeMap::from([("disclosure".to_string(), "3".to_string())]),
    }
}

/// The receipt quota refuses new reviewer work by name and deletes nothing.
pub fn quota_episode(
    root: &Path,
    witness: &mut Witness,
    charges: &mut Charges,
    step: u32,
    now: i64,
) -> Result<(), RunError> {
    let id = witness.declare(episode(
        "r24-receipt-quota",
        step,
        StoreFamily::Memory,
        "reserve_memory_reviewer_job",
        FaultAction::ExpectedRefusal {
            refusal: ExpectedRefusal::R24ReceiptQuotaExhausted,
        },
        "memory_reviewer_jobs::MemoryReviewerJobRefusal::MetadataQuota: receipt charges retained by a terminal job leave less than one admission's charge and allowance under the project quota, so admission refuses with no allowance left to release and deletes no receipt",
    ));
    let store = MemoryStore::open(&daemon::store_descriptor_in(root)).unwrap();
    let reserved = store
        .reserve_memory_reviewer_job(
            PROJECT,
            &reviewer_producer("f1"),
            &reviewer_inputs("cand-1"),
            now,
        )
        .unwrap();
    let causal_identity = match reserved {
        memory_store::memory_reviewer_jobs::ReserveOutcome::Reserved(job) => job.causal_identity,
        other => return Err(unexpected(&id, "a fresh reservation", other)),
    };
    let retained = i64::try_from(
        MAX_MEMORY_REVIEWER_METADATA_BYTES_PER_PROJECT - MEMORY_REVIEWER_RECEIPT_CHARGE_BYTES,
    )
    .unwrap();
    store
        .with_fenced_conn_for_test(|conn| {
            conn.execute(
                "UPDATE memory_reviewer_jobs SET receipt_charge_bytes = ?1 WHERE causal_identity = ?2",
                rusqlite::params![retained, causal_identity],
            )
        })
        .unwrap();
    store
        .finish_memory_reviewer_job(
            PROJECT,
            &causal_identity,
            MemoryReviewerJobOutcome::Failed,
            now,
        )
        .map_err(|e| unexpected(&id, "the planted job closed", e))?;
    let before = store.memory_reviewer_headroom(PROJECT).unwrap();
    let admission = MEMORY_REVIEWER_RECEIPT_CHARGE_BYTES + MEMORY_REVIEWER_JOB_ALLOWANCE_BYTES;
    if before.pending_jobs != 0 || before.project_metadata_remaining >= admission {
        return Err(unexpected(
            &id,
            "no open allowance and less than one admission's headroom",
            before,
        ));
    }
    let error = store
        .reserve_memory_reviewer_job(
            PROJECT,
            &reviewer_producer("f2"),
            &reviewer_inputs("cand-2"),
            now,
        )
        .err()
        .ok_or_else(|| unexpected(&id, "MetadataQuota", "Ok"))?;
    // The record carries the variant as production prints it, which is what
    // the report's evidence check reads.
    let refusal = match error {
        MemoryReviewerJobError::Refused(variant @ MemoryReviewerJobRefusal::MetadataQuota) => {
            format!("{variant:?}")
        }
        other => return Err(unexpected(&id, "MetadataQuota", other)),
    };
    let after = store.memory_reviewer_headroom(PROJECT).unwrap();
    if after.pending_jobs != before.pending_jobs
        || after.project_metadata_bytes != before.project_metadata_bytes
    {
        return Err(unexpected(
            &id,
            "nothing deleted by the refusal",
            (before, after),
        ));
    }
    // The drop that ends the episode can checkpoint the WAL away, so the
    // footprint is charged while the connection is open.
    charges.store_bytes(root)?;
    witness.receipt("quota_refused");
    witness.receipt(&id);
    witness.refusals.push(RecordedRefusal {
        episode: id,
        refusal: ExpectedRefusal::R24ReceiptQuotaExhausted,
        production_error: refusal,
    });
    witness
        .coverage
        .record("flt_r24_recorded_as_expected_refusal")
        .unwrap();
    Ok(())
}

/// A quiescent copy with one page of the kernel file overwritten is refused
/// before any store opens; the original reopens as it was.
pub fn corruption_episode(
    stores: Stores,
    witness: &mut Witness,
    charges: &mut Charges,
    step: u32,
    now: i64,
) -> Result<Stores, RunError> {
    let id = witness.declare(episode(
        "corrupt-quiescent-kernel-file",
        step,
        StoreFamily::Kernel,
        "reopen",
        FaultAction::CorruptQuiescentFile,
        "Copied::reopen: a copied file whose bytes no longer match the checkpoint's digest is refused FileDiffers before any store opens; the corruption is detected, not repaired",
    ));
    charges.store_bytes(stores.root())?;
    let mut closed = stores.close();
    let copy_root = charges.occupy()?;
    let (checkpoint, copied) = closed
        .copy(copy_root.path())
        .map_err(|e| unexpected(&id, "an admitted quiescent copy", e))?;
    let target = kernel_file(copied.root());
    let mut bytes = std::fs::read(&target).unwrap();
    let page = 4096usize;
    let start = page * 2;
    assert!(
        bytes.len() > start + page,
        "the kernel copy has a third page"
    );
    for byte in &mut bytes[start..start + page] {
        *byte ^= 0xA5;
    }
    std::fs::write(&target, &bytes).unwrap();
    let relative = target
        .strip_prefix(copied.root())
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let expected = format!("FileDiffers {{ path: {relative:?} }}");
    match copied.reopen(&checkpoint, now) {
        Err(RestoreRefused::FileDiffers { path }) if path == relative => {
            witness.receipt("integrity_refused");
        }
        Err(other) => return Err(unexpected(&id, &expected, other)),
        Ok(_) => return Err(unexpected(&id, &expected, "Ok")),
    }
    charges.vacate(copy_root)?;
    let stores = closed.reopen(now);
    witness.receipt(&id);
    witness.safety_check(&stores);
    witness
        .coverage
        .record("flt_corruption_detected_at_quiescence")
        .unwrap();
    Ok(stores)
}

/// One pending embedding job published under a publication fault. Under
/// `LoseLocalCommitReply` the outcome is unknown to the caller, so the job's
/// identity enters the ledger as a lost reply and is returned for the
/// read-back after reopen. Under `LoseLocalCommit` the commit rolled back,
/// which the seam's contract fixes, so the row is read at once and nothing is
/// returned.
pub fn publication_episode(
    stores: &mut Stores,
    witness: &mut Witness,
    id: &str,
    step: u32,
    now: i64,
    fault: PublicationFaultKind,
) -> Result<Option<String>, RunError> {
    let (production, contract) = match fault {
        PublicationFaultKind::LoseLocalCommitReply => (
            PublicationFault::LoseLocalCommitReply,
            "embedding_publication::PublicationFault::LoseLocalCommitReply: the vector and completion commit, then the reply is lost; the durable rows say it landed",
        ),
        PublicationFaultKind::LoseLocalCommit => (
            PublicationFault::LoseLocalCommit,
            "embedding_publication::PublicationFault::LoseLocalCommit: the commit rolls back and the reply arrives as a store failure; the durable rows say it did not land",
        ),
    };
    witness.declare(episode(
        id,
        step,
        StoreFamily::SearchProjection,
        "publish_embedding",
        FaultAction::EmbeddingPublication { fault },
        contract,
    ));
    let occurrence: String = read_only(&search_file(stores.root()))
        .query_row(
            "SELECT occurrence_id FROM embedding_jobs WHERE state IN ('pending','admitted') \
             ORDER BY occurrence_id LIMIT 1",
            [],
            |row| row.get(0),
        )
        .map_err(|e| unexpected(id, "a pending embedding job", e))?;
    let rows = stores.corpus.export();
    let row = rows
        .iter()
        .find(|row| row.detail.occurrence_id == occurrence)
        .ok_or_else(|| unexpected(id, "the pending occurrence in the export", &occurrence))?;
    let project = ProjectScope::new(PROJECT).unwrap();
    let vector = TestEngine::vector_for(row.text.as_deref().unwrap_or_default());
    let identity = format!("embedding:{occurrence}@{id}");
    let lost = FaultAction::EmbeddingPublication { fault }.loses_reply();
    if lost {
        witness.effects.attempt(&identity);
    }
    // The job's state and whether its vector row exists, read from the file.
    let durable = || -> Result<(String, bool), RunError> {
        let conn = read_only(&search_file(stores.root()));
        let state: String = conn
            .query_row(
                "SELECT state FROM embedding_jobs WHERE occurrence_id=?1 AND generation_id=?2",
                [&occurrence, GENERATION],
                |row| row.get(0),
            )
            .map_err(|e| unexpected(id, "the job's row", e))?;
        let vectors: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM occurrence_vectors WHERE occurrence_id=?1 AND generation_id=?2",
                [&occurrence, GENERATION],
                |row| row.get(0),
            )
            .map_err(|e| unexpected(id, "the vector rows", e))?;
        Ok((state, vectors > 0))
    };
    let before = durable()?;
    if before.1 {
        return Err(unexpected(id, "a job without a vector row", &before));
    }
    let mut events = Vec::new();
    let stores = &*stores;
    let mut publisher = EmbeddingPublisher::new(&stores.corpus.kernel, &stores.projection);
    let result = publisher.publish_with_fault_for_test(
        &VectorPublication {
            input: CurrentInputDescriptor {
                object_id: row.object_id.clone(),
                source_revision: row.revision,
                detail: row.detail.clone(),
                domain_id: row.domain_id.clone(),
                sensitivity: row.sensitivity,
                created_commit_seq: row.created_commit_seq,
            },
            generation: &generation(),
            vector: &vector,
            input_bytes: row.text.as_ref().map_or(0, |t| t.len() as u64),
            input_tokens: 3,
        },
        EligibilityBinding {
            project: &project,
            destination: ArtifactDestination::Local,
        },
        Instant::now() + Duration::from_secs(10),
        now,
        &mut |event| events.push(event),
        production,
    );
    match (fault, &result) {
        (PublicationFaultKind::LoseLocalCommitReply, Ok(Publication::Embedded))
        | (PublicationFaultKind::LoseLocalCommit, Err(PublicationError::LocalCommitUnresolved)) => {
        }
        _ => return Err(unexpected(id, "the fault's documented outcome", &result)),
    }
    let reconciling = events
        .iter()
        .position(|e| *e == PublicationEvent::Reconciling);
    let read = events
        .iter()
        .rposition(|e| *e == PublicationEvent::ReconciliationRead);
    match (reconciling, read) {
        (Some(started), Some(read)) if started < read => {
            witness.receipt("reconciling");
            witness.receipt("reconciliation_read");
        }
        _ => {
            return Err(unexpected(
                id,
                "Reconciling then ReconciliationRead",
                &events,
            ));
        }
    }
    let lost = if lost {
        witness.effects.lose_reply(&identity, id).unwrap();
        Some(identity)
    } else {
        // The rollback is the contract's fixed outcome, so the rows are read
        // now: the job is as it was and no vector row from this attempt is
        // durable.
        let after = durable()?;
        if after != before {
            return Err(unexpected(
                id,
                "the job's row and vector as before the rolled-back attempt",
                (&before, &after),
            ));
        }
        None
    };
    witness.receipt("publication_reconciled");
    witness.receipt(id);
    witness.safety_check(stores);
    Ok(lost)
}

/// Applies planned steps from `next`, catching up after each, until an
/// embedding job is open, and returns the index of the last step applied; a
/// retirement opens none, so a history that runs out first is refused.
fn open_embedding_job(
    stores: &mut Stores,
    steps: &[Planned],
    next: &mut usize,
    id: &str,
) -> Result<usize, RunError> {
    while stores.pending(WorkCounter::EmbeddingOpen) == 0 {
        let planned = steps
            .get(*next)
            .ok_or_else(|| unexpected(id, "a planned step that opens an embedding job", *next))?;
        stores.apply(planned);
        stores.catch_up(planned.now_ms);
        *next += 1;
    }
    Ok(*next - 1)
}

/// Reads every lost reply back by its identity from the closed files.
/// Read-back refuses checkpoints past the recorded fault boundary because monotonic checkpoints cannot prove the faulted effect.
/// An embedding job's row and a reviewer receipt name their own state, so
/// they are read directly.
pub fn read_back(root: &Path, witness: &mut Witness) -> Result<(), RunError> {
    let search = read_only(&search_file(root));
    let (projection, kernel) = checkpoints(root);
    let mut states = Vec::new();
    for identity in witness.effects.unknown() {
        let (effect, _episode) = identity.split_once('@').unwrap();
        let (kind, key) = effect.split_once(':').unwrap();
        let checkpoint = match kind {
            "search_commit" => projection,
            "search_ack" => kernel,
            "reviewer_completion" => {
                // Applied only as the completion it lost the reply of: complete
                // and selecting a published result. Another terminal, an open
                // receipt, or no receipt at all is not that completion.
                let selected: bool = read_only(&memory_file(root))
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM memory_reviewer_receipts
                          WHERE project=?1 AND causal_identity=?2 AND state='complete'
                            AND terminal_kind='complete' AND selected_candidate_id IS NOT NULL)",
                        [reviewer::PROJECT, key],
                        |row| row.get(0),
                    )
                    .unwrap();
                states.push((identity, applied(selected)));
                continue;
            }
            "embedding" => {
                let state: String = search
                    .query_row(
                        "SELECT state FROM embedding_jobs WHERE occurrence_id=?1",
                        [key],
                        |row| row.get(0),
                    )
                    .unwrap();
                states.push((identity, applied(state == "embedded")));
                continue;
            }
            other => panic!("no read-back for effect kind {other}"),
        };
        let left_at = witness.left_at[&identity];
        if checkpoint > left_at {
            return Err(RunError::ReadBackMasked {
                identity,
                left_at,
                checkpoint,
            });
        }
        let through: i64 = key.parse().unwrap();
        states.push((identity, applied(checkpoint >= through)));
    }
    for (identity, state) in states {
        witness.effects.read_back(&identity, state).unwrap();
    }
    Ok(())
}

/// The projection's local checkpoint and the kernel's acknowledged one, read
/// from the closed or crashed files.
fn checkpoints(root: &Path) -> (i64, i64) {
    let projection = read_only(&search_file(root))
        .query_row(
            "SELECT checkpoint_commit_seq FROM projection_checkpoint",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let kernel = read_only(&kernel_file(root))
        .query_row(
            "SELECT checkpoint_commit_seq FROM outbox_consumers WHERE consumer_id=?1",
            [CONSUMER],
            |row| row.get(0),
        )
        .unwrap();
    (projection, kernel)
}

fn applied(is: bool) -> EffectState {
    if is {
        EffectState::Applied
    } else {
        EffectState::NotApplied
    }
}

/// Each lost reply is recovered before any later catch-up can advance the
/// checkpoint its read-back reads.
pub fn campaign(
    plan: &Plan,
    charges: &mut Charges,
    witness: &mut Witness,
) -> Result<BTreeMap<String, EffectState>, RunError> {
    let k = plan.checkpoint_step as usize;
    let root = charges.occupy()?;
    let mut stores = Stores::open(root.path(), plan);
    live(&mut stores, &plan.steps[..k]);
    witness.checkpoint(Cut::AtQuiescence);
    let steps = &plan.steps[k..];
    assert!(
        steps.len() >= FAULT_PHASE_STEPS,
        "plan() refuses a history with fewer than {FAULT_PHASE_STEPS} steps after the checkpoint"
    );
    let step = |i: usize| (k + i) as u32;
    let mut expected = BTreeMap::new();

    stores.apply(&steps[0]);
    lock_holder_episode(
        &mut stores,
        witness,
        "projection-lock-holder",
        step(0),
        steps[0].now_ms,
    )?;
    stores.drain(steps[0].now_ms);

    for planned in &steps[1..3] {
        stores.apply(planned);
        stores.drain(planned.now_ms);
    }

    stores.apply(&steps[3]);
    expected.extend(lost_reply_episode(
        &mut stores,
        witness,
        "search-commit-reply-lost",
        step(3),
        steps[3].now_ms,
        SearchEpisodeFault::LoseLocalCommitReply,
    )?);
    let mut stores = recover(stores, witness, charges, steps[4].now_ms)?;

    stores.apply(&steps[4]);
    expected.extend(lost_reply_episode(
        &mut stores,
        witness,
        "search-ack-reply-lost",
        step(4),
        steps[4].now_ms,
        SearchEpisodeFault::LoseAcknowledgementReply,
    )?);
    let stores = recover(stores, witness, charges, steps[5].now_ms)?;
    expected.extend(reviewer_completion_episode(
        plan,
        charges,
        witness,
        step(5),
        steps[5].now_ms,
    )?);

    let stores = corruption_episode(stores, witness, charges, step(5), steps[5].now_ms)?;
    let (stores, evidence) =
        artifact_ingest_episodes(stores, witness, charges, step(5), steps[5].now_ms)?;
    let mut stores = artifact_deletion_episodes(
        stores,
        witness,
        charges,
        &evidence,
        step(5),
        steps[5].now_ms,
    )?;
    stores.drain(steps[5].now_ms);

    let mut next = 5;
    let at = open_embedding_job(&mut stores, steps, &mut next, "publication-held-at-gate")?;
    held_publication_episode(&mut stores, witness, step(at), steps[at].now_ms)?;
    for (id, fault) in [
        (
            "publication-commit-reply-lost",
            PublicationFaultKind::LoseLocalCommitReply,
        ),
        (
            "publication-commit-lost",
            PublicationFaultKind::LoseLocalCommit,
        ),
    ] {
        let at = open_embedding_job(&mut stores, steps, &mut next, id)?;
        if let Some(lost) =
            publication_episode(&mut stores, witness, id, step(at), steps[at].now_ms, fault)?
        {
            // The vector and completion committed before the reply was lost.
            expected.insert(lost, EffectState::Applied);
        }
    }
    let rest = next;
    let resumed = steps
        .get(rest)
        .ok_or_else(|| {
            unexpected(
                "r11-deletion-bearing-catch-up",
                "a step left to live after recovery",
                rest,
            )
        })?
        .now_ms;

    let quota_root = charges.occupy()?;
    quota_episode(quota_root.path(), witness, charges, step(rest), resumed)?;
    charges.vacate(quota_root)?;
    r11_episode(&mut stores, witness, &evidence, step(rest), resumed)?;
    witness.checkpoint(Cut::AfterFaultPhase);
    let mut stores = recover(stores, witness, charges, resumed)?;

    live(&mut stores, &steps[rest..]);
    witness.checkpoint(Cut::EndOfRun);
    // The stores' bytes are charged while they are open; closing them
    // checkpoints the WAL away.
    charges.store_bytes(root.path())?;
    drop(stores.close());
    charges.vacate(root)?;
    Ok(expected)
}

fn recover(
    stores: Stores,
    witness: &mut Witness,
    charges: &mut Charges,
    now: i64,
) -> Result<Stores, RunError> {
    // Closing checkpoints the WALs away, so the footprint is charged first.
    charges.store_bytes(stores.root())?;
    let closed = stores.close();
    read_back(closed.root(), witness)?;
    let stores = closed.reopen(now);
    witness.checkpoint(Cut::AfterRecovery);
    witness
        .coverage
        .record("flt_lost_reply_unknown_until_readback")
        .unwrap();
    witness.safety_check(&stores);
    Ok(stores)
}

pub fn check_expectations(
    expected: &BTreeMap<String, EffectState>,
    effects: &EffectLedger,
) -> Result<(), RunError> {
    let lost: BTreeSet<&String> = effects
        .effects
        .iter()
        .filter(|(_, effect)| effect.reply_lost())
        .map(|(identity, _)| identity)
        .collect();
    let fixed: BTreeSet<&String> = expected.keys().collect();
    if lost != fixed {
        return Err(unexpected(
            "campaign",
            &format!("fixed expectations for exactly {lost:?}"),
            fixed,
        ));
    }
    for (identity, state) in expected {
        let effect = &effects.effects[identity];
        if !effect.read_back || effect.expected != (eval_core::Expected::Exactly { state: *state })
        {
            return Err(unexpected(
                identity,
                &format!("read back {state:?}"),
                &effect.expected,
            ));
        }
    }
    Ok(())
}

pub fn run(config: &Config, spawn: Spawn) -> Result<Run, RunError> {
    let profile = profile(
        config.scale,
        config.messages,
        config.elapsed_bound_ms,
        config.approval.clone(),
    );
    let fault_profile = profile.fault_profile()?;
    prepare_publish(&config.publish, &[REPORT_FILE, MANIFEST_FILE]).map_err(publish_refused)?;
    // The manifest's clock and the envelope's start at the same boundary, as
    // Suite B's do, so `end_ms` is `start_ms` plus the elapsed time measured
    // from `start_ms`.
    let started_at_ms = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    let mut charges = Charges::new(profile.envelope.clone());
    let mut witness = Witness::new();
    // Planning runs under the clock: the elapsed bound covers the whole run.
    let plan = plan(config.messages)?;
    let steps = plan.steps.len() as u32;
    // The build identity is frozen before the campaign runs: the checkout,
    // the lockfile, and the executable the outcomes come from, not whatever
    // the tree holds when the report is written.
    let identity = identity(
        &profile,
        SIMULATOR_VERSION,
        aging::SEED,
        json!({
            "steps": steps,
            "fault_phase_step": plan.checkpoint_step,
            "messages": config.messages,
        }),
        &[std::env::current_exe().unwrap()],
    );
    let expected = campaign(&plan, &mut charges, &mut witness)?;
    for cut in KillCut::ALL {
        kill_episode(
            &plan,
            config.messages,
            &mut charges,
            &mut witness,
            spawn,
            cut,
        )?;
    }
    let liveness = vec![
        liveness(&plan, &mut charges, &mut witness, fault_profile.liveness())?,
        reviewer_liveness(&plan, &mut charges, &mut witness, fault_profile.liveness())?,
    ];
    check_expectations(&expected, &witness.effects)?;
    witness.cuts.verdict().map_err(FaultReportError::Coverage)?;
    witness
        .coverage
        .record("flt_every_declared_cut_receipted")
        .unwrap();
    // Every oracle checkpoint is receipted, reached or not: this campaign has
    // no atomic transition, so `AfterAtomicTransition` is `NotReached`.
    let declared = [
        Cut::AfterAtomicTransition,
        Cut::AtQuiescence,
        Cut::AfterFaultPhase,
        Cut::AfterRecovery,
        Cut::EndOfRun,
    ];
    let mut report = FaultReport {
        schema: FAULT_REPORT_SCHEMA.to_string(),
        eval_run_id: eval_run_id(&identity).unwrap(),
        profile_digest: profile.digest().unwrap(),
        claim_boundary: ClaimBoundary::pinned(),
        episodes: witness.episodes.clone(),
        barriers: witness.barriers.clone(),
        cuts: cut_receipts(&declared, &witness.checkpoints),
        coverage: witness.cuts.clone(),
        effects: witness.effects.clone(),
        expected_refusals: witness.refusals.clone(),
        safety_checks_while_armed: witness.safety_checks,
        liveness,
        markers: witness
            .coverage
            .fired()
            .iter()
            .map(|m| m.to_string())
            .collect(),
        envelope: charges.envelope.clone(),
    };
    charges.retain_publish_root()?;
    let bytes = loop {
        report.envelope = charges.envelope.clone();
        let bytes = serde_json::to_vec_pretty(&report.serialize(&fault_profile)?).unwrap();
        let peak = charges.envelope.peaks.artifact_bytes;
        charges.observe(eval_core::Resource::ArtifactBytes, bytes.len() as u64)?;
        if charges.envelope.peaks.artifact_bytes == peak {
            break bytes;
        }
    };
    let published: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let manifest = suite_c_manifest(ManifestInputs {
        identity,
        eval_run_id: report.eval_run_id.clone(),
        sample: format!("fault:{}", plan.checkpoint_step),
        result_digest: FaultReport::result_digest(&published)?,
        witness_digest: witness_digest(&report),
        cut_receipts: report.cuts.clone(),
        execution_mode: ExecutionMode::Generate,
        envelope: report.envelope.clone(),
        started_at_ms,
        task_corpus: aging::suite_c_task_corpus(),
        judge: "none".to_string(),
        execution_image: "in-process".to_string(),
    });
    let manifest_bytes = serde_json::to_vec_pretty(&manifest.to_value()).unwrap();
    // A manifest the directory then refuses to take takes the report back out
    // with it, as the aging shell does: a reader finds both files or none.
    let report_path = config.publish.join(REPORT_FILE);
    publish_file(&report_path, &bytes).map_err(publish_refused)?;
    if let Err(error) = publish_file(&config.publish.join(MANIFEST_FILE), &manifest_bytes) {
        let _ = std::fs::remove_file(&report_path);
        return Err(publish_refused(error));
    }
    Ok(Run {
        report,
        report_bytes: bytes,
        manifest,
        manifest_bytes,
        profile: fault_profile,
        coverage: witness.coverage,
    })
}

/// The digest covers barrier receipts, the effect ledger, and cut coverage.
/// A barrier's `pid` is omitted because the OS assigns it, so identical runs
/// may differ.
pub fn witness_digest(report: &FaultReport) -> String {
    let mut barriers = serde_json::to_value(&report.barriers).unwrap();
    for barrier in barriers.as_array_mut().unwrap() {
        barrier.as_object_mut().unwrap().remove("pid");
    }
    super::campaign::sha256_hex(
        &serde_json::to_vec(&json!({
            "barriers": barriers,
            "effects": report.effects,
            "coverage": report.coverage,
        }))
        .unwrap(),
    )
}

pub const USAGE: &str = "fault --scale <s0|s1|s2> --messages <n> --elapsed-bound-ms <n> \
--approved-by <name> --approval-run-id <hex64> --publish <dir>";

pub fn config_from_args(args: impl IntoIterator<Item = String>) -> Result<Config, String> {
    aging::config_from_args(args).map_err(|error| error.replace(aging::USAGE, USAGE))
}

// Process kill at a named cut, the held publication gate, and liveness mode.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, mpsc};

use daemon::claim_sources::{ClaimMaterializer, MaterializationEnd};
use daemon::embedding_dispatch::{DispatchBounds, DispatchEvent, EmbeddingDispatcher};
use daemon::harness_sources::Representation;
use eval_core::{BarrierReceipt, HealthyCore, Lane, LaneProgress, LivenessBounds, LivenessReport};
use host_runtime::local_embeddings::{LocalEmbeddingsComponent, LocalEmbeddingsLimits};
use kernel::CommitPageBounds;
use kernel::descriptor_object_id;
use kernel::source_identity::{Occurrence, OccurrenceClass, encode_preserving_span};

use super::aging::memory_file;
use super::support::embedding_fixtures::{
    GateGuard, bounds as dispatch_bounds, budget as dispatch_budget, component, grant,
};

/// One runtime per episode: the dispatcher parks blocking inference tasks on
/// it, and a runtime dropped while a gate still holds one would wait forever.
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}

/// Holds local embedding inference behind the fixture gate on its own runtime.
///
/// `gate` drops before `runtime` so a gate-blocked inference task resumes
/// before `Runtime::drop` waits for it.
pub struct GatedLane {
    pub gate: GateGuard,
    pub runtime: tokio::runtime::Runtime,
    pub local: LocalEmbeddingsComponent,
    pub engine: std::sync::Arc<TestEngine>,
}

impl GatedLane {
    pub fn new() -> Self {
        let engine = TestEngine::new();
        let gate = GateGuard(engine.block_calls());
        let local = component(&engine, LocalEmbeddingsLimits::default());
        Self {
            gate,
            runtime: runtime(),
            local,
            engine,
        }
    }
}

/// The drive publishes its rows `LocalOnly`, so the dispatcher's eligibility
/// names the local destination.
fn local_eligibility(project: &ProjectScope) -> EligibilityBinding<'_> {
    EligibilityBinding {
        project,
        destination: ArtifactDestination::Local,
    }
}

pub const BARRIER: &str = "eval-fault-barrier";
/// The line a kill child prints once the safety invariants held at its cut.
pub const SAFETY_CHECKED: &str = "eval-fault-safety-checked";
pub const CHILD_ROOT: &str = "EIDNARA_EVAL_FAULT_CHILD_ROOT";
pub const CHILD_MESSAGES: &str = "EIDNARA_EVAL_FAULT_CHILD_MESSAGES";
pub const CHILD_APPLIED: &str = "EIDNARA_EVAL_FAULT_CHILD_APPLIED";
pub const CHILD_CUT: &str = "EIDNARA_EVAL_FAULT_CHILD_CUT";

/// The named cuts a child can park at inside one catch-up episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KillCut {
    /// The batch is staged and its local transaction is still open.
    LocalStaged,
    /// The local prefix committed; the kernel writer is about to acknowledge it.
    AcknowledgementRequested,
}

impl KillCut {
    pub const ALL: [KillCut; 2] = [KillCut::LocalStaged, KillCut::AcknowledgementRequested];

    pub fn name(self) -> &'static str {
        match self {
            KillCut::LocalStaged => "local_staged",
            KillCut::AcknowledgementRequested => "acknowledgement_requested",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|cut| cut.name() == name)
    }

    fn through(self, event: &EpisodeEvent) -> Option<i64> {
        match (self, event) {
            (KillCut::LocalStaged, EpisodeEvent::LocalStaged { through })
            | (
                KillCut::AcknowledgementRequested,
                EpisodeEvent::AcknowledgementRequested { through },
            ) => Some(*through),
            _ => None,
        }
    }

    /// The local commit's state in the crashed files. The child parks inside
    /// the observer, which runs before the call it names: at `local_staged`
    /// the commit's transaction is open and the kill rolls it back; at
    /// `acknowledgement_requested` it has committed and the acknowledgement
    /// was never called. The cut fixes both, so the kill loses no reply.
    fn commit_state(self) -> EffectState {
        match self {
            KillCut::LocalStaged => EffectState::NotApplied,
            KillCut::AcknowledgementRequested => EffectState::Applied,
        }
    }
}

/// What a child needs to reach its cut on a root the parent prepared.
#[derive(Debug, Clone)]
pub struct ChildArgs {
    pub root: PathBuf,
    pub messages: u32,
    pub applied: u32,
    pub cut: KillCut,
}

impl ChildArgs {
    pub fn from_env() -> Option<Self> {
        let root = std::env::var(CHILD_ROOT).ok()?;
        Some(Self {
            root: PathBuf::from(root),
            messages: std::env::var(CHILD_MESSAGES).ok()?.parse().ok()?,
            applied: std::env::var(CHILD_APPLIED).ok()?.parse().ok()?,
            cut: KillCut::parse(&std::env::var(CHILD_CUT).ok()?)?,
        })
    }

    pub fn env(&self, command: &mut Command) {
        command
            .env(CHILD_ROOT, &self.root)
            .env(CHILD_MESSAGES, self.messages.to_string())
            .env(CHILD_APPLIED, self.applied.to_string())
            .env(CHILD_CUT, self.cut.name());
    }
}

/// How the campaign starts its child: the test re-executes the test binary at
/// its entrypoint, the example re-executes itself with `fault-child`.
pub type Spawn = fn(&ChildArgs) -> Command;

/// The child: reopen the root, apply the next step, run one episode, print the
/// barrier at the cut, and park until killed. Never returns.
pub fn child_main(args: &ChildArgs) -> ! {
    let plan = aging::plan(args.messages).expect("the parent planned the same history");
    let planned = &plan.steps[args.applied as usize];
    let mut stores = Stores::reconstruct(&args.root, &plan, args.applied, planned.now_ms);
    stores.apply(planned);
    stores.publish_outbox();
    let stores = &stores;
    let cut = args.cut;
    let report = stores.episode(planned.now_ms, None, &mut |event| {
        if let Some(through) = cut.through(&event) {
            // The kill is armed from here, so the check the parent counts
            // runs here, before the barrier; a failed invariant panics and
            // no barrier follows.
            safety_invariants(stores);
            let mut stdout = std::io::stdout().lock();
            writeln!(stdout, "{SAFETY_CHECKED} {}", cut.name()).unwrap();
            writeln!(stdout, "{BARRIER} {through} {}", cut.name()).unwrap();
            stdout.flush().unwrap();
            drop(stdout);
            loop {
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    });
    panic!("the child was not killed at its barrier: {report:?}");
}

/// Kills and reaps a still-running child when dropped.
pub struct ChildGuard(pub Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

pub fn kill_episode(
    plan: &Plan,
    messages: u32,
    charges: &mut Charges,
    witness: &mut Witness,
    spawn: Spawn,
    cut: KillCut,
) -> Result<(), RunError> {
    let id = format!("kill-at-{}", cut.name());
    witness.declare(episode(
        &id,
        plan.checkpoint_step,
        StoreFamily::SearchProjection,
        match cut {
            KillCut::LocalStaged => "local_commit",
            KillCut::AcknowledgementRequested => "acknowledge",
        },
        FaultAction::ProcessKill {
            cut: cut.name().to_string(),
        },
        "a SIGKILL of the test-binary child parked at the named cut: application-crash recovery with the page cache intact; not power loss, not a daemon crash, not a SQLite I/O fault",
    ));
    let k = plan.checkpoint_step as usize;
    let root = charges.occupy()?;
    let mut stores = Stores::open(root.path(), plan);
    live(&mut stores, &plan.steps[..k]);
    charges.store_bytes(stores.root())?;
    drop(stores.close());
    let args = ChildArgs {
        root: root.path().to_path_buf(),
        messages,
        applied: k as u32,
        cut,
    };
    let mut command = spawn(&args);
    command.stdout(Stdio::piped());
    charges.process_started()?;
    let mut child = ChildGuard(command.spawn().expect("the child spawns"));
    let pid = child.0.id();
    let stdout = child.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::sync_channel(1);
    let checked = format!("{SAFETY_CHECKED} {}", cut.name());
    std::thread::spawn(move || {
        let mut safe = false;
        let barrier = BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .inspect(|line| safe |= line.ends_with(&checked))
            .find(|line| line.contains(BARRIER));
        let _ = tx.send(barrier.map(|line| (safe, line)));
    });
    let (safe, line) = rx
        .recv_timeout(Duration::from_secs(120))
        .ok()
        .flatten()
        .ok_or_else(|| unexpected(&id, "a barrier line before the kill", "none"))?;
    if !safe {
        return Err(unexpected(&id, "a safety check at the cut", &line));
    }
    witness.child_safety_check(cut.name());
    let line = line[line.find(BARRIER).unwrap()..].to_string();
    let through: i64 = line
        .split(' ')
        .nth(1)
        .and_then(|t| t.parse().ok())
        .ok_or_else(|| unexpected(&id, "a barrier naming the window", &line))?;
    child.0.kill().unwrap();
    let status = child.0.wait().unwrap();
    let signal = {
        use std::os::unix::process::ExitStatusExt;
        status.signal().unwrap_or(0)
    };
    drop(child);
    charges.process_ended();
    witness.barriers.push(BarrierReceipt {
        episode: id.clone(),
        cut: cut.name().to_string(),
        pid,
        line,
        signal,
    });
    witness.receipt(cut.name());
    // The cut fixes both states, so they are checked here and enter no
    // ledger entry, as a rolled-back publication enters none.
    let (projection, acknowledged) = checkpoints(root.path());
    let state = applied(projection >= through);
    if state != cut.commit_state() {
        return Err(unexpected(
            &id,
            &format!(
                "the local commit through {through} {:?} in the crashed files",
                cut.commit_state()
            ),
            state,
        ));
    }
    if acknowledged >= through {
        return Err(unexpected(
            &id,
            "no acknowledgement in the crashed files",
            acknowledged,
        ));
    }
    // The crashed files hold the child's WAL: its open footprint.
    charges.store_bytes(root.path())?;
    let now = plan.steps[k].now_ms;
    let mut stores = Stores::reconstruct(root.path(), plan, k as u32 + 1, now);
    witness.checkpoint(Cut::AfterRecovery);
    stores.drain(now);
    witness.safety_check(&stores);
    witness.receipt(&id);
    witness
        .coverage
        .record("flt_kill_barrier_read_before_kill")
        .unwrap();
    charges.store_bytes(stores.root())?;
    drop(stores.close());
    charges.vacate(root)?;
    Ok(())
}

/// A dispatcher pass with inference held behind the fixture gate admits the
/// job once and publishes nothing; passes while held re-admit nothing; the
/// release publishes it.
pub fn held_publication_episode(
    stores: &mut Stores,
    witness: &mut Witness,
    step: u32,
    now: i64,
) -> Result<(), RunError> {
    let id = witness.declare(episode(
        "publication-held-at-gate",
        step,
        StoreFamily::SearchProjection,
        "dispatch_pass",
        FaultAction::HeldPublication,
        "embedding_fixtures::TestEngine::block_calls: inference does not answer until released; the row stays admitted, later passes poll it by identity without re-admitting, and the release publishes it once",
    ));
    let pending_before = stores.pending(WorkCounter::EmbeddingOpen);
    if pending_before == 0 {
        return Err(unexpected(&id, "a pending embedding job", 0));
    }
    let lane = GatedLane::new();
    let project = ProjectScope::new(PROJECT).unwrap();
    let short = DispatchBounds {
        result_wait: Duration::from_millis(50),
        grant: grant(3, now + 86_400_000),
        ..dispatch_bounds()
    };
    let pass = |bounds: &DispatchBounds| -> Vec<DispatchEvent> {
        let mut events = Vec::new();
        let mut dispatcher =
            EmbeddingDispatcher::new(&stores.corpus.kernel, &stores.projection, &lane.local);
        let end = lane.runtime.block_on(async {
            dispatcher.run_pass(
                local_eligibility(&project),
                bounds,
                &dispatch_budget(Duration::from_secs(30)),
                now,
                &mut |event| events.push(event),
            )
        });
        assert!(end.unwrap().is_none(), "the pass is not blocked");
        events
    };
    let held = pass(&short);
    let admitted = held
        .iter()
        .filter(|e| matches!(e, DispatchEvent::Admitted { .. }))
        .count();
    let published = |events: &[DispatchEvent]| {
        events
            .iter()
            .filter(|e| matches!(e, DispatchEvent::Published { .. }))
            .count()
    };
    if admitted == 0 || published(&held) != 0 {
        return Err(unexpected(&id, "admitted, nothing published", &held));
    }
    let again = pass(&short);
    if again
        .iter()
        .any(|e| matches!(e, DispatchEvent::Admitted { .. }))
        || published(&again) != 0
    {
        return Err(unexpected(&id, "no re-admission while held", &again));
    }
    witness.receipt("publication_held");
    witness.safety_check_while_armed(stores, "publication_held");
    TestEngine::release(&lane.gate.0);
    let released = pass(&dispatch_bounds());
    if published(&released) == 0 {
        return Err(unexpected(&id, "a publication after release", &released));
    }
    witness.receipt("publication_released");
    aging::embed_pending(
        &stores.corpus,
        &stores.projection,
        stores.root(),
        stores.bounds.hold,
        now,
    );
    witness.receipt(&id);
    witness
        .coverage
        .record("sls_embedding_publication_held_then_released")
        .unwrap();
    Ok(())
}

/// Every liveness decision is revision 1: none is corrected.
const DECISION_REVISION: i64 = 1;

/// Each claim publication ingests evidence and commits, so the window feeds a
/// decision every fourth step rather than every step.
const DECISION_PERIOD: u64 = 4;

fn decision_object(n: u64) -> String {
    format!("liveness-decision-{n}")
}

fn decision_payload(n: u64) -> DecisionPayload {
    DecisionPayload {
        summary: format!("Liveness rule {n} holds."),
        rationale: format!("Decision {n} is fed while the memory store is locked."),
    }
}

/// The decision window step `step` commits, if any: one every
/// `DECISION_PERIOD` steps inside the materialization lane's bound.
fn decision_at(step: u64, materialization_bound: u64) -> Option<u64> {
    (step <= materialization_bound && step % DECISION_PERIOD == 1).then_some(step / DECISION_PERIOD)
}

/// The bounds a liveness root runs under: every unit the plan publishes plus
/// the two claims the materializer publishes for each decision the window
/// commits. A catch-up hold admits every reference in its window, retired
/// claims included, so the plan's own bounds fall short once the claims
/// carry the total past the fixture floor.
pub fn liveness_bounds(plan: &Plan, window: u64, materialization_bound: u64) -> DriveBounds {
    let (mut units, mut bytes) = DriveBounds::demand(&plan.rendering, &plan.steps);
    for n in (1..=window).filter_map(|step| decision_at(step, materialization_bound)) {
        let payload = decision_payload(n);
        units += 2;
        bytes += payload.summary.len() + payload.rationale.len();
    }
    DriveBounds::raised(units, bytes)
}

fn decide(kernel: &kernel::KernelStore, n: u64) {
    let object_id = decision_object(n);
    let spec = DecisionSpec {
        decision_id: format!("{object_id}-1"),
        object_id: object_id.clone(),
        domain_id: "domain".to_string(),
        proposition_id: None,
        scope_id: Some(SCOPE.to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "PROJECT_RULES".to_string(),
        payload: decision_payload(n),
        source_kind: "assistant".to_string(),
        source_id: object_id.clone(),
        source_revision: DECISION_REVISION,
        sensitivity: Sensitivity::Normal,
    };
    let admission = AdmissionRequest {
        candidate_id: None,
        subject_object_id: Some(object_id.clone()),
        source_class: Some(SourceClass::ExplicitUser),
        taint_class: Some(TaintClass::UserExplicit),
        event: AdmissionEvent {
            kind: EventKind::Other,
            trigger_object_id: None,
            approval_object_id: None,
            evidence_id: None,
            reason: "liveness".to_string(),
        },
    };
    kernel
        .commit(intent(&format!("decide:{object_id}")), |envelope| {
            envelope.insert_decision(spec.clone())?;
            envelope.record_admission(admission.clone())?;
            Ok(String::new())
        })
        .unwrap();
}

fn retire_decision(kernel: &kernel::KernelStore, n: u64) {
    let object_id = decision_object(n);
    kernel
        .commit(intent(&format!("retire:{object_id}")), |envelope| {
            envelope.retire_decision(&object_id)?;
            Ok(String::new())
        })
        .unwrap();
}

/// Decision `n`'s `canonical_claims` descriptor ids: the kernel's identity
/// encoding of its object id and revision, one per representation the
/// materializer publishes for the class.
fn claim_descriptors(n: u64) -> BTreeSet<String> {
    let object_id = decision_object(n);
    let revision = DECISION_REVISION.to_string();
    let class = OccurrenceClass::CanonicalClaims;
    [Representation::DecisionSummary, Representation::Rationale]
        .into_iter()
        .map(|representation| {
            let encoded = encode_preserving_span(&Occurrence {
                class: class.code(),
                identity: &[(class.identity_fields()[0], &object_id)],
                revision: &revision,
                representation: representation.as_str(),
                span: None,
            })
            .unwrap();
            descriptor_object_id(&encoded.lineage_id, &revision)
        })
        .collect()
}

/// Whether the live `canonical_claims` descriptors are exactly decision
/// `n`'s, by descriptor identity: a predecessor's descriptor fails whenever
/// it was published.
pub fn newest_claims_live(root: &Path, n: u64) -> bool {
    let kernel = read_only(&kernel_file(root));
    let mut live = kernel
        .prepare(
            "SELECT object_id FROM object_registry WHERE object_id GLOB 'srcdesc:*' \
             AND source_kind='canonical_claims' AND invalidated_commit_seq IS NULL",
        )
        .unwrap();
    let live: BTreeSet<String> = live
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    live == claim_descriptors(n)
}

/// Feeds window step `step`: the next fresh planned step, kernel only, and on
/// a decision step the next decision after retiring the one before it.
/// Returns the kernel commits the feed made, read from the tip: a publish
/// commits once per unit and a retire of a dead lineage commits nothing.
pub fn feed(
    stores: &mut Stores,
    planned: Option<&Planned>,
    step: u64,
    materialization_bound: u64,
) -> u64 {
    let before = stores.tip();
    if let Some(planned) = planned {
        stores.apply_kernel_only(planned);
    }
    if let Some(n) = decision_at(step, materialization_bound) {
        if n > 0 {
            retire_decision(&stores.corpus.kernel, n - 1);
        }
        decide(&stores.corpus.kernel, n);
    }
    u64::try_from(stores.tip() - before).unwrap()
}

/// Liveness mode on its own root: the healthy core is the kernel, the
/// projection, the catch-up driver, the dispatcher, and the materializer;
/// a held memory-store write lock stays armed for the whole window while
/// fresh kernel-only work is fed in, and each lane is driven to its profile
/// bound in its own unit.
pub fn liveness(
    plan: &Plan,
    charges: &mut Charges,
    witness: &mut Witness,
    bounds: &LivenessBounds,
) -> Result<LivenessReport, RunError> {
    let core_lanes = [
        Lane::CatchUpEpisodes,
        Lane::EmbeddingPasses,
        Lane::MaterializationEpisodes,
    ];
    let window = core_lanes
        .iter()
        .map(|lane| lane.bound(bounds))
        .max()
        .unwrap_or(0);
    let root = charges.occupy()?;
    let mut stores = Stores::open_within(
        root.path(),
        plan,
        liveness_bounds(plan, window, bounds.materialization_episodes),
    );
    let k = plan.checkpoint_step as usize;
    live(&mut stores, &plan.steps[..k]);
    ClaimMaterializer::register(&stores.corpus.kernel, plan.steps[k].now_ms).unwrap();
    // Half the remaining history is the backlog the window opens with; the
    // other half is fed in as fresh kernel-only work while the faults stay armed.
    let (backlog, fresh) = plan.steps[k..].split_at((plan.steps.len() - k) / 2);
    for planned in backlog {
        stores.apply(planned);
    }
    let now = plan.steps.last().unwrap().now_ms;
    stores.publish_outbox();

    let memory_lock = witness.declare(episode(
        "liveness-memory-lock-holder",
        k as u32,
        StoreFamily::Memory,
        "write",
        FaultAction::ExternalLockHolder,
        "an external connection holds BEGIN IMMEDIATE on the memory store for the whole liveness window; the memory store is outside the healthy core and the lock is never released inside it",
    ));
    let holder = hold_write_lock(&memory_file(stores.root()));
    let outside_core: BTreeSet<String> = [memory_lock.clone()].into_iter().collect();

    let engine = TestEngine::new();
    let local = component(&engine, LocalEmbeddingsLimits::default());
    let runtime = runtime();
    let project = ProjectScope::new(PROJECT).unwrap();
    let kernel = std::sync::Arc::clone(&stores.corpus.kernel);
    let mut materializer = ClaimMaterializer::new(&kernel, ProviderEgress::LocalOnly);
    let page = CommitPageBounds {
        max_commits: 8.try_into().unwrap(),
        max_rows: 64.try_into().unwrap(),
        max_payload_bytes: (1u64 << 20).try_into().unwrap(),
    };
    let mut fresh = fresh.iter();
    let mut lanes: BTreeMap<Lane, LaneProgress> = core_lanes
        .into_iter()
        .map(|lane| (lane, LaneProgress::new(lane.bound(bounds))))
        .collect();
    for step in 1..=window {
        let fed = feed(
            &mut stores,
            fresh.next(),
            step,
            bounds.materialization_episodes,
        );
        stores.publish_outbox();
        let tip = stores.tip();
        for (lane, progress) in lanes.iter_mut() {
            if step > progress.bound {
                continue;
            }
            let (holds, blocked) = match lane {
                Lane::CatchUpEpisodes => {
                    let report = stores.episode(now, None, &mut |_| {});
                    let blocked = match &report.end {
                        EpisodeEnd::Blocked(b) => Some(format!("{b:?}")),
                        EpisodeEnd::ReachedTarget => None,
                    };
                    (
                        blocked.is_none() && report.acknowledged_through >= tip,
                        blocked,
                    )
                }
                Lane::EmbeddingPasses => {
                    let mut dispatcher =
                        EmbeddingDispatcher::new(&stores.corpus.kernel, &stores.projection, &local);
                    let end = runtime.block_on(async {
                        dispatcher.run_pass(
                            local_eligibility(&project),
                            &DispatchBounds {
                                grant: grant(3, now + 86_400_000),
                                ..dispatch_bounds()
                            },
                            &dispatch_budget(Duration::from_secs(30)),
                            now,
                            &mut |_| {},
                        )
                    });
                    let blocked = match &end {
                        Ok(Some(b)) => Some(format!("{b:?}")),
                        Ok(None) => None,
                        Err(e) => Some(format!("{e:?}")),
                    };
                    (
                        blocked.is_none() && stores.pending(WorkCounter::EmbeddingOpen) == 0,
                        blocked,
                    )
                }
                Lane::MaterializationEpisodes => {
                    let report = materializer.run_episode(page, now).unwrap();
                    let blocked = match &report.end {
                        MaterializationEnd::Blocked(b) => Some(format!("{b:?}")),
                        MaterializationEnd::ReachedTarget
                        | MaterializationEnd::Continues
                        | MaterializationEnd::Exhausted => None,
                    };
                    let materialized =
                        newest_claims_live(stores.root(), (step - 1) / DECISION_PERIOD);
                    if materialized {
                        witness.receipt("claims_materialized");
                    }
                    (
                        blocked.is_none() && report.acknowledged_through >= tip && materialized,
                        blocked,
                    )
                }
                Lane::ReviewerCoordinatorPasses => {
                    unreachable!("the reviewer arm drives this lane")
                }
            };
            progress.observe(step, fed, holds, blocked);
        }
        witness.safety_check_while_armed(&stores, "liveness_window_step");
    }

    let armed_at_bound = armed_if_held(&memory_file(stores.root()), &memory_lock);
    drop(holder);
    witness.receipt(&memory_lock);
    let report = LivenessReport {
        core: HealthyCore {
            families: [StoreFamily::Kernel, StoreFamily::SearchProjection]
                .into_iter()
                .collect(),
            lanes: [
                Lane::CatchUpEpisodes,
                Lane::EmbeddingPasses,
                Lane::MaterializationEpisodes,
            ]
            .into_iter()
            .collect(),
        },
        outside_core,
        armed_at_bound,
        lanes,
        permanent_stalls: witness
            .refusals
            .iter()
            .filter(|r| r.refusal == ExpectedRefusal::R11DeletionBearingCatchUp)
            .cloned()
            .collect(),
    };
    report.verdict(bounds).map_err(FaultReportError::Liveness)?;
    witness
        .coverage
        .record("flt_liveness_bounds_met_with_faults_armed")
        .unwrap();
    let _ = materializer;
    drop(kernel);
    charges.store_bytes(stores.root())?;
    drop(stores.close());
    charges.vacate(root)?;
    Ok(report)
}

// The reviewer coordinator liveness arm.

use daemon::history_summarizer_producer::StatedAddresses;
use daemon::memory_reviewer::coordinator::InvestigationPermits;
use daemon::memory_reviewer::lifecycle::{ActivationState, MemoryReviewerStatus};
use daemon::memory_reviewer::model_request::{Endpoint, Providers};
use daemon::memory_reviewer::worker::{MemoryReviewerHost, ProjectRoute, RootScope, Worker};
use host_runtime::model_execution::provider_address::NOT_MOVED;
use host_runtime::model_execution::supervisor::Supervisor;
use memory_store::memory_reviewer_jobs::MAX_PENDING_MEMORY_REVIEWER_JOBS_PER_PROJECT;
use tokio_util::sync::CancellationToken;

use super::support::memory_reviewer_gate::{
    Deployment, NoPublicModel, activation_record, write_activation_record,
};
use super::support::memory_reviewer_publish as reviewer;
use super::support::tls_peer::Peer;

/// The bound root every reviewer job is staged under.
pub const REVIEWER_DIGEST: &str =
    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const REVIEWER_CREDENTIAL: &str = "ANTHROPIC_API_KEY";
/// The keyed identity the host's selection file records for the credential.
const REVIEWER_CREDENTIAL_IDENTITY: &str = "eval-reviewer-credential-identity";
/// Ready jobs the window opens with, before any fresh job is fed.
const REVIEWER_BACKLOG: u64 = 2;

/// The production MemoryReviewer worker's surroundings for one root: the
/// owner's activation record for exactly that root's stores, a local TLS peer
/// on an OS-allocated port as the provider endpoint, the credential identity
/// derived, and one MODULE project whose one bound root stages every job the
/// rig feeds. The worker is built per pass, so the rig holds no store handle
/// and the stores close and reopen under it.
pub struct ReviewerRig {
    /// Declared before `runtime`, so its listener drops while the reactor
    /// that registered it still runs.
    peer: Peer,
    runtime: tokio::runtime::Runtime,
    status: Arc<MemoryReviewerStatus>,
    home: PathBuf,
    project_root: PathBuf,
    generation: u64,
    incarnation: String,
}

impl ReviewerRig {
    /// `project_root` is the route `generation` raised to MODULE authority;
    /// `activate` writes the owner's record, so a rig without it measures a
    /// worker whose gate stays closed.
    pub fn open(
        stores: &Stores,
        home: &Path,
        project_root: &Path,
        generation: u64,
        activate: bool,
    ) -> Self {
        let runtime = runtime();
        let peer = runtime.block_on(Peer::start());
        let incarnation = reviewer::kernel_incarnation(&stores.corpus.kernel);
        if activate {
            write_activation_record(
                home,
                &activation_record(&Deployment {
                    model: "claude-eval",
                    kernel_incarnation: &incarnation,
                    memstore_incarnation: &stores
                        .memory
                        .memory_reviewer_store_incarnation()
                        .unwrap(),
                    provider: &peer.sender().provider_identity(),
                    credential: REVIEWER_CREDENTIAL,
                    credential_fingerprint: REVIEWER_CREDENTIAL_IDENTITY,
                }),
            );
        }
        Self {
            runtime,
            peer,
            status: Arc::default(),
            home: home.to_path_buf(),
            project_root: project_root.to_path_buf(),
            generation,
            incarnation,
        }
    }

    /// Activates one fresh History Summarizer job, as the handoff leaves it,
    /// under the rig's bound root; a reservation refusal writes nothing.
    pub fn feed(
        &self,
        stores: &Stores,
        firing: u64,
        now: i64,
    ) -> Result<memory_store::memory_reviewer_jobs::MemoryReviewerJob, MemoryReviewerJobRefusal>
    {
        reviewer::try_ready_job(
            &stores.corpus.kernel,
            &stores.memory,
            REVIEWER_DIGEST,
            &self.incarnation,
            firing,
            now,
        )
    }

    /// The OS-allocated port the rig's provider peer listens on.
    pub fn port(&self) -> u16 {
        self.peer.port
    }

    /// The activation state the rig's worker last reported.
    pub fn activation_state(&self) -> ActivationState {
        self.status.activation_state()
    }

    /// The attempt markers the memory store holds: every send commits one
    /// first, so zero is the durable proof that nothing was sent.
    pub fn attempts(stores: &Stores) -> u64 {
        stores
            .memory
            .memory_reviewer_status_facts()
            .unwrap()
            .attempts_attempted
    }

    /// One production `Worker::pass` over `stores`, driven directly.
    pub fn pass(&self, stores: &Stores) -> usize {
        let worker = self.worker(stores);
        self.runtime
            .block_on(worker.pass(&CancellationToken::new()))
    }

    fn worker(&self, stores: &Stores) -> Arc<Worker> {
        let host = Arc::new(MemoryReviewerHost {
            supervisor: Arc::new(Supervisor::new(Arc::new(NoPublicModel))),
            credentials: [(
                REVIEWER_CREDENTIAL.to_string(),
                zeroize::Zeroizing::new("sk-eval-reviewer".to_string()),
            )]
            .into_iter()
            .collect(),
            credential_identities: std::sync::OnceLock::from(
                [(
                    REVIEWER_CREDENTIAL.to_string(),
                    REVIEWER_CREDENTIAL_IDENTITY.to_string(),
                )]
                .into_iter()
                .collect::<BTreeMap<_, _>>(),
            ),
            worker_instance: "eval-reviewer".to_string(),
            names_bedrock_endpoint: false,
        });
        let endpoint =
            Endpoint::for_test("localhost", self.peer.port, self.peer.roots.clone()).unwrap();
        let kernel = Arc::clone(&stores.corpus.kernel);
        let route = ProjectRoute {
            review: None,
            recorded: true,
            project: reviewer::PROJECT.to_string(),
            authority_generation: self.generation,
            roots: vec![RootScope {
                project_root: self.project_root.clone(),
                project_digest: REVIEWER_DIGEST.to_string(),
                scope_id: format!("project:{REVIEWER_DIGEST}"),
                bound: true,
            }],
        };
        Arc::new(Worker {
            host,
            home: self.home.clone(),
            store: Arc::clone(&stores.memory),
            kernel: Arc::new(move || Some(Arc::clone(&kernel))),
            projects: Arc::new(move || vec![route.clone()]),
            open_routes: Arc::new(|_| {
                let stated = [("anthropic".to_string(), NOT_MOVED.to_string())];
                Some(vec![StatedAddresses(stated.into())])
            }),
            status: Arc::clone(&self.status),
            permits: Arc::new(InvestigationPermits::default()),
            providers: Providers::at(endpoint.clone(), endpoint, "us-east-1"),
            rejection: Default::default(),
            switched: Default::default(),
        })
    }
}

/// [`reviewer_liveness`]'s window, unjudged; `activate` writes the owner's
/// activation record before the window opens, so a window without it
/// measures a worker whose gate stays closed.
pub fn reviewer_window(
    plan: &Plan,
    charges: &mut Charges,
    witness: &mut Witness,
    bounds: &LivenessBounds,
    activate: bool,
) -> Result<LivenessReport, RunError> {
    let bound = Lane::ReviewerCoordinatorPasses.bound(bounds);
    let root = charges.occupy()?;
    let stores = Stores::open(root.path(), plan);
    reviewer::commit_memory_domain(&stores.corpus.kernel);
    let project_root = root.path().join("reviewer-project");
    std::fs::create_dir_all(&project_root).unwrap();
    let generation = reviewer::activate_module_authority(&stores.memory, &project_root);
    let rig = ReviewerRig::open(
        &stores,
        &root.path().join("reviewer-home"),
        &project_root,
        generation,
        activate,
    );
    let feed = |firing| {
        rig.feed(&stores, firing, reviewer::now_ms())
            .unwrap_or_else(|refusal| panic!("reviewer job {firing}: {refusal}"));
    };
    for firing in 0..REVIEWER_BACKLOG {
        feed(firing);
    }

    let projection_lock = witness.declare(episode(
        "liveness-projection-lock-holder",
        plan.checkpoint_step,
        StoreFamily::SearchProjection,
        "write",
        FaultAction::ExternalLockHolder,
        "an external connection holds BEGIN IMMEDIATE on the search projection for the whole reviewer window; the projection is outside the reviewer arm's core, which never opens it, and the lock is never released inside it",
    ));
    let holder = hold_write_lock(&search_file(stores.root()));
    let mut progress = LaneProgress::new(bound);
    for step in 1..=bound {
        feed(REVIEWER_BACKLOG + step - 1);
        rig.pass(&stores);
        let ready = stores
            .memory
            .ready_memory_reviewer_jobs(
                reviewer::PROJECT,
                MAX_PENDING_MEMORY_REVIEWER_JOBS_PER_PROJECT,
                reviewer::now_ms(),
            )
            .unwrap()
            .len();
        let facts = stores.memory.memory_reviewer_status_facts().unwrap();
        let activation = rig.activation_state();
        let holds = activation == ActivationState::Open
            && ready == 0
            && facts.jobs_abstained == REVIEWER_BACKLOG + step;
        let blocked = (activation != ActivationState::Open).then(|| format!("{activation:?}"));
        progress.observe(step, 1, holds, blocked);
        witness.safety_check_while_armed(&stores, "liveness_window_step");
    }
    let attempts = ReviewerRig::attempts(&stores);
    if attempts != 0 {
        return Err(unexpected(
            "reviewer-liveness",
            "no attempt marker for policy-blocked subjects",
            attempts,
        ));
    }

    let armed_at_bound = armed_if_held(&search_file(stores.root()), &projection_lock);
    drop(holder);
    witness.receipt(&projection_lock);
    drop(rig);
    charges.store_bytes(stores.root())?;
    drop(stores.close());
    charges.vacate(root)?;
    Ok(LivenessReport {
        core: HealthyCore {
            families: [StoreFamily::Kernel, StoreFamily::Memory]
                .into_iter()
                .collect(),
            lanes: [Lane::ReviewerCoordinatorPasses].into_iter().collect(),
        },
        outside_core: [projection_lock].into_iter().collect(),
        armed_at_bound,
        lanes: [(Lane::ReviewerCoordinatorPasses, progress)]
            .into_iter()
            .collect(),
        permanent_stalls: Vec::new(),
    })
}

/// The reviewer coordinator arm on its own root: the healthy core is the
/// kernel, the memory store, and the production `Worker::pass`, driven
/// directly rather than through the worker task's loop; an external
/// `BEGIN IMMEDIATE` on the search projection, which the core never opens,
/// stays armed for the whole window as the outside-core fault. Each step
/// activates one fresh History Summarizer job and runs one pass, and the
/// predicate holds when the gate is open, no job is Ready, and every fed job
/// has settled. The staged subjects are default-Sensitive, so each run
/// settles as a policy-blocked abstention before any request: the arm
/// measures coordinator passes, not model work, and refuses the run if any
/// attempt marker was committed.
pub fn reviewer_liveness(
    plan: &Plan,
    charges: &mut Charges,
    witness: &mut Witness,
    bounds: &LivenessBounds,
) -> Result<LivenessReport, RunError> {
    let report = reviewer_window(plan, charges, witness, bounds, true)?;
    report.verdict(bounds).map_err(FaultReportError::Liveness)?;
    witness
        .coverage
        .record("sls_reviewer_passes_bounded_with_projection_locked")
        .unwrap();
    Ok(report)
}

/// A reviewer settlement whose completion commits and whose reply is then
/// lost through `storage::after_commit_for_test`, on its own root: the
/// settlement answers with a store error for a completion that applied, the
/// effect stays unknown over `{applied, not_applied}`, and the read-back from
/// the closed memory store before reopen at `AfterRecovery` names its state.
pub fn reviewer_completion_episode(
    plan: &Plan,
    charges: &mut Charges,
    witness: &mut Witness,
    step: u32,
    now: i64,
) -> Result<BTreeMap<String, EffectState>, RunError> {
    let id = "reviewer-completion-reply-lost";
    // The recovery below reads back every unknown effect from this root, so
    // no other episode's may still be pending.
    if let Some(pending) = witness.effects.unknown().into_iter().next() {
        return Err(unexpected(
            id,
            "no unknown effect from another root",
            pending,
        ));
    }
    let root = charges.occupy()?;
    let stores = Stores::open(root.path(), plan);
    reviewer::commit_memory_domain(&stores.corpus.kernel);
    let generation = reviewer::activate_module_authority(&stores.memory, root.path());
    let incarnation = reviewer::kernel_incarnation(&stores.corpus.kernel);
    // The receipt's run deadline is wall-clock by design, so the job is
    // stamped with the wall clock while the drive keeps its logical time.
    let wall = reviewer::now_ms();
    let begun = reviewer::begin_job(
        &stores.corpus.kernel,
        &stores.memory,
        REVIEWER_DIGEST,
        &incarnation,
        generation,
        1,
        wall,
    );
    witness.declare(episode(
        id,
        step,
        StoreFamily::Memory,
        "complete_memory_reviewer_receipt",
        FaultAction::ReviewerCompletionLoseReply,
        "storage::after_commit_for_test: the receipt completion commits, then a TEMP shadow of memory_reviewer_receipts on the writer connection refuses the settlement's read-back, so the caller sees SettlementError::Store for a completion that applied; the runner drops the shadow once the reply is lost",
    ));
    // The settlement runs this once, before the completion; the hook fires on
    // the completion's own commit.
    let shadow = || {
        storage::after_commit_for_test(|conn| {
            conn.execute("CREATE TEMP TABLE memory_reviewer_receipts (x)", [])
                .expect("plant a shadow after the completion commits");
        });
    };
    let settled = reviewer::settle_proposal(
        &stores.corpus.kernel,
        &stores.memory,
        REVIEWER_DIGEST,
        &incarnation,
        &begun,
        wall,
        Some(&shadow),
    );
    if !matches!(
        settled,
        Err(daemon::memory_reviewer::settlement::SettlementError::Store(
            _
        ))
    ) {
        return Err(unexpected(
            id,
            "a store error for the completion that applied",
            settled,
        ));
    }
    let identity = format!("reviewer_completion:{}@{id}", begun.job.causal_identity);
    witness.effects.attempt(&identity);
    witness.effects.lose_reply(&identity, id).unwrap();
    // The shadow refuses every callback on the writer connection, the
    // safety check's segment read included, so it is dropped first.
    stores
        .memory
        .execute_tag_sql_for_test("DROP TABLE temp.memory_reviewer_receipts")
        .unwrap();
    witness.safety_check(&stores);
    witness.receipt(id);
    let stores = recover(stores, witness, charges, now)?;
    charges.store_bytes(stores.root())?;
    drop(stores.close());
    charges.vacate(root)?;
    Ok([(identity, EffectState::Applied)].into_iter().collect())
}
