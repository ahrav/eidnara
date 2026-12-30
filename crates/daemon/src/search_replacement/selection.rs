use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::num::NonZeroUsize;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arc_swap::ArcSwapOption;
use host_runtime::LifecycleTransactionLock;
use host_runtime::generation::{
    CurrentProfile, GenerationError, GenerationStore, ProfileEvent, ValidatedGeneration,
};
use kernel::applicability::EvalBudget;
use kernel::{ArtifactDestination, CommitReadIncarnation, KernelStore, ProjectScope};
use retrieval::batch::{VectorGeneration, read_checkpoint, read_identity_and_checkpoint};
use retrieval::coverage::{
    CoverageBounds, CoverageReport, CoverageUnavailable, observe, verify_active_visiting,
    verify_pages,
};
use retrieval::exact::{CompletenessCertificate, EXTRACTION_VERSION};
use retrieval::{ProjectionError, ProjectionIdentity};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use storage::GuardedConn;

use super::{BuildError, VerifiedReplacement, wall_ms};
use crate::projection_gates::{
    Admission, EntryPoint, HookGate, InvalidationIdentity, ProjectionHook,
};
use crate::projection_lifecycle::{
    ConsumerBinding, LifecycleIntent, MAX_RECORD_BYTES, ProjectionLifecycle,
};
use crate::search_catchup::{Refusal, classify};
use crate::search_projection::{
    SearchProjection, SearchProjectionError, StoreFailure, classify_store_failure,
    search_descriptor,
};
use crate::search_seed::{SEED_FILE, SeedVerification};
use crate::search_writer::QuarantineKind;

const FAMILIES: &str = "search-families";
const CERTIFICATE: &str = "bootstrap.json";
/// The refusal of a manager that has no family selected, which the status reports as `no_family`.
pub(crate) const NO_FAMILY_SELECTED: &str = "search unavailable; rebuild required";

pub mod disable;
pub mod recovery;
pub(crate) mod residue;
pub mod retirement;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RetiringFamily {
    seed: SeedVerification,
    consumer: ConsumerBinding,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bootstrap {
    schema: u32,
    seed: SeedVerification,
    intent: LifecycleIntent,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    retiring: Option<RetiringFamily>,
}

impl Bootstrap {
    fn into_retiring(self) -> RetiringFamily {
        RetiringFamily {
            seed: self.seed,
            consumer: self.intent.consumer,
        }
    }

    fn retiring_is_bound(&self, old: &RetiringFamily) -> bool {
        old.seed.shape_matches_schema()
            && old.seed.stage_manifest().digest() == self.intent.selected_generation
            && old.consumer.generation_id == old.seed.generation_id
            && old.consumer.consumer_id != self.intent.consumer.consumer_id
            && old.seed.kernel_incarnation_id == self.seed.kernel_incarnation_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionEvent {
    MetadataWritten,
    Copied,
    Profile(ProfileEvent),
}

pub struct SelectionFailure<'a> {
    pub error: BuildError,
    candidate: VerifiedReplacement<'a>,
}

impl std::fmt::Debug for SelectionFailure<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.error.fmt(f)
    }
}

impl<'a> SelectionFailure<'a> {
    pub fn retry(
        self: Box<Self>,
        selection: &SearchSelection,
        observer: &mut dyn FnMut(SelectionEvent) -> Result<(), GenerationError>,
    ) -> Result<(), Box<Self>> {
        selection.select(self.candidate, observer)
    }

    pub fn reconcile(
        &self,
        selection: &SearchSelection,
        budget: &EvalBudget,
    ) -> Result<(), BuildError> {
        let owner = &self.candidate.owner;
        if selection.data_home != owner.data_home {
            return Err(BuildError::Invalid(
                "candidate belongs to another data home",
            ));
        }
        selection
            .reopen_locked(owner.kernel, owner.gate, budget, &owner._transaction)
            .map(drop)
    }
}

/// Reader clones retain the database lease and immutable seed pin even after request cancellation.
#[derive(Clone)]
pub struct SearchReader {
    family: Arc<SelectedFamily>,
    grant: Admission,
}

/// A family that passed `SearchSelection::validate_family`, with the database counters read where its scan began.
struct Validated {
    report: CoverageReport,
    version: FamilyVersion,
}

/// The family database's counters inside the retirement receipt transaction, before and after its writes. That transaction writes only the receipt tables, which no validation reads.
struct ReceiptWrite {
    before: FamilyVersion,
    after: FamilyVersion,
}

/// A commit on another connection moves `data_version`, and a write on the family's own connection moves `total_changes`, so equal values bound an unchanged database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FamilyVersion {
    data_version: i64,
    total_changes: u64,
}

impl FamilyVersion {
    fn read(conn: &GuardedConn<'_>) -> Result<Self, ProjectionError> {
        Ok(Self {
            data_version: conn.query_row("PRAGMA data_version", [], |row| row.get(0))?,
            total_changes: conn.total_changes(),
        })
    }
}

/// A verified occurrence as the kernel's live-descriptor inventory describes it: the columns both sides carry, so `validate_family` compares the inventory against the single scan that verified the family without rereading rows. A tombstoned row keeps nothing beyond its presence, since an inventory row naming it is a mismatch.
enum InventoriedOccurrence {
    Tombstoned,
    Live {
        tuple: Vec<u8>,
        payload_id: String,
        source_object_id: String,
        domain_id: String,
        sensitivity: kernel::Sensitivity,
        created_commit_seq: i64,
        source_evidence_id: String,
        source_artifact_digest: String,
    },
}

impl From<retrieval::StoredOccurrence> for InventoriedOccurrence {
    fn from(row: retrieval::StoredOccurrence) -> Self {
        if row.tombstone.is_some() {
            return Self::Tombstoned;
        }
        Self::Live {
            tuple: row.tuple,
            payload_id: row.payload_id,
            source_object_id: row.source_object_id,
            domain_id: row.domain_id,
            sensitivity: row.sensitivity,
            created_commit_seq: row.created_commit_seq,
            source_evidence_id: row.source_evidence_id,
            source_artifact_digest: row.source_artifact_digest,
        }
    }
}

impl InventoriedOccurrence {
    /// Whether this live row carries exactly the columns the kernel inventory records for `source`.
    fn matches(&self, source: &kernel::LiveDescriptor) -> bool {
        match self {
            Self::Tombstoned => false,
            Self::Live {
                tuple,
                payload_id,
                source_object_id,
                domain_id,
                sensitivity,
                created_commit_seq,
                source_evidence_id,
                source_artifact_digest,
            } => {
                *tuple == source.detail.occurrence_tuple
                    && *payload_id == source.detail.payload_id
                    && *source_object_id == source.object_id
                    && *domain_id == source.domain_id
                    && *sensitivity == source.sensitivity
                    && *created_commit_seq == source.created_commit_seq
                    && *source_evidence_id == source.detail.evidence_id
                    && *source_artifact_digest == source.detail.artifact_digest
            }
        }
    }
}

struct SelectedFamily {
    projection: Arc<SearchProjection>,
    certificate: Bootstrap,
    incarnation: CommitReadIncarnation,
    bounds: CoverageBounds,
    _seed_pin: ValidatedGeneration,
    /// What the seed's directory and files showed on both sides of the last hash of them; a pin that finds the same checks their shape and reads no byte of them.
    seed_seen: std::sync::Mutex<Option<SeedStamp>>,
    unavailable: std::sync::atomic::AtomicBool,
    /// The inventory epoch under the first kernel lease epoch a reader presented.
    inventory_epoch: std::sync::OnceLock<(u64, String)>,
}

/// The device, inode, size, and the times of the last write and of the last change of metadata, of a seed's directory, its manifest, and each file the manifest lists. A write to a file, a file put in another's place, and an entry added to or taken from the directory each move one of them.
type SeedStamp = Vec<(u64, u64, u64, i64, i64, i64, i64)>;

/// The stamp of the seed `digest` under `data_home`, or `None` where one of its paths cannot be read.
fn seed_stamp(
    data_home: &Path,
    digest: &str,
    manifest: &host_runtime::generation::GenerationManifest,
) -> Option<SeedStamp> {
    use host_runtime::generation::{GENERATION_MANIFEST_NAME, GENERATIONS_DIR_NAME};
    let lifecycle = host_runtime::lifecycle_dir_path(Some(data_home)).ok()?;
    let home = lifecycle.join(GENERATIONS_DIR_NAME).join(digest);
    let listed = manifest.files.iter().map(|file| home.join(&file.path));
    [home.clone(), home.join(GENERATION_MANIFEST_NAME)]
        .into_iter()
        .chain(listed)
        .map(|path| {
            let seen = fs::symlink_metadata(path).ok()?;
            Some((
                seen.dev(),
                seen.ino(),
                seen.size(),
                seen.mtime(),
                seen.mtime_nsec(),
                seen.ctime(),
                seen.ctime_nsec(),
            ))
        })
        .collect()
}

pub struct SearchSelection {
    data_home: PathBuf,
    identity: ProjectionIdentity,
    bounds: CoverageBounds,
    /// What a reader pins through: the home, identity and bounds as above, and the family this manager has selected.
    reader: Arc<ReaderSide>,
    maintenance: Option<disable::Maintenance>,
    recovery_incarnation: Option<(String, CommitReadIncarnation)>,
    #[cfg(feature = "test-support")]
    disable_barrier: Option<Arc<dyn Fn(crate::projection_lifecycle::WriteBarrier) + Send + Sync>>,
    #[cfg(feature = "test-support")]
    recovery_barrier: Option<Arc<dyn Fn(crate::projection_lifecycle::WriteBarrier) + Send + Sync>>,
    #[cfg(feature = "test-support")]
    recovery_sync_failure: Option<Arc<std::sync::atomic::AtomicBool>>,
}

/// What a pin needs of a manager and nothing a slice changes but the selected family, which it swaps whole: a reader pins through this side while a slice holds the manager for a build, as a reader that pinned ahead of that slice still reads.
pub(crate) struct ReaderSide {
    data_home: PathBuf,
    identity: ProjectionIdentity,
    bounds: CoverageBounds,
    selected: ArcSwapOption<SelectedFamily>,
}

impl ReaderSide {
    /// Whether a family stands selected, so that a pin through this side has one to judge.
    pub(crate) fn has_selected(&self) -> bool {
        self.selected.load().is_some()
    }

    pub(crate) fn pin(
        &self,
        kernel: &KernelStore,
        gate: &HookGate,
        budget: &EvalBudget,
    ) -> Result<SearchReader, BuildError> {
        deadline(budget)?;
        let grant = self.admit_reader(gate)?;
        let family = self
            .selected
            .load_full()
            .ok_or(BuildError::Invalid("search unavailable; rebuild required"))?;
        self.validate_seed(&family)?;
        self.revalidate_certificate(&family._seed_pin.digest, &family.certificate)?;
        family
            .certificate
            .seed
            .identity()
            .require_compatible(&self.identity)?;
        family.check_kernel(kernel, budget)?;
        if family.projection.quarantine().is_some() {
            return Err(BuildError::Invalid("search quarantined; rebuild required"));
        }
        admit_transition_hook(gate, &family.certificate)?;
        Ok(SearchReader { family, grant })
    }

    /// Validates the selected family's seed for one pin. The seed is immutable and as large as the projection, so its bytes are hashed only where its directory or one of its files shows another stamp than on both sides of the last hash; a pin that finds the stamp as it was checks the manifest's digest, each file's shape, and that the directory holds no other file.
    fn validate_seed(&self, family: &SelectedFamily) -> Result<(), BuildError> {
        let store = GenerationStore::open(Some(&self.data_home))?;
        let seed = &family._seed_pin;
        let stamp = || seed_stamp(&self.data_home, &seed.digest, &seed.manifest);
        let before = stamp();
        let mut seen = family
            .seed_seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if before.is_some() && *seen == before {
            store.validate_streaming_all(&seed.digest)?;
            return Ok(());
        }
        *seen = None;
        store.validate(&seed.digest)?;
        *seen = before.filter(|before| stamp().as_ref() == Some(before));
        Ok(())
    }

    fn admit_reader(&self, gate: &HookGate) -> Result<Admission, BuildError> {
        gate.require_selection_home(&self.data_home)?;
        Ok(gate.admit_within_limits(
            ProjectionHook::EmbeddingBootstrap,
            EntryPoint::Reload,
            &self.identity,
            &[
                ("local_transaction_rows", self.bounds.max_rows() as u64),
                (
                    "export_page_rows",
                    self.bounds.max_live_per_class.get() as u64,
                ),
            ],
        )?)
    }

    /// The durable certificate must still be the one the cached family was opened from.
    fn revalidate_certificate(&self, digest: &str, cached: &Bootstrap) -> Result<(), BuildError> {
        let found = match certificate_bytes(&self.family_home(digest)?) {
            Err(BuildError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(BuildError::Invalid("bootstrap certificate missing"));
            }
            result => result?,
        };
        let expected =
            serde_json::to_vec(cached).map_err(|_| BuildError::Invalid("bootstrap encoding"))?;
        if found != expected {
            return Err(BuildError::Invalid("bootstrap certificate changed"));
        }
        Ok(())
    }

    fn family_home(&self, digest: &str) -> Result<PathBuf, BuildError> {
        if !host_runtime::lifecycle::is_canonical_payload_digest(digest) {
            return Err(BuildError::Invalid("noncanonical family digest"));
        }
        Ok(self.data_home.join(FAMILIES).join(digest))
    }
}

impl SearchSelection {
    pub fn new(data_home: &Path, identity: ProjectionIdentity, bounds: CoverageBounds) -> Self {
        Self {
            data_home: data_home.to_owned(),
            reader: Arc::new(ReaderSide {
                data_home: data_home.to_owned(),
                identity: identity.clone(),
                bounds,
                selected: ArcSwapOption::empty(),
            }),
            identity,
            bounds,
            maintenance: None,
            recovery_incarnation: None,
            #[cfg(feature = "test-support")]
            disable_barrier: None,
            #[cfg(feature = "test-support")]
            recovery_barrier: None,
            #[cfg(feature = "test-support")]
            recovery_sync_failure: None,
        }
    }

    pub fn identity(&self) -> &ProjectionIdentity {
        &self.identity
    }

    pub fn bounds(&self) -> CoverageBounds {
        self.bounds
    }

    /// Whether a family is selected in this process; a selected family may still refuse a pin.
    pub fn has_selected(&self) -> bool {
        self.reader.selected.load().is_some()
    }

    pub fn holds_operation(&self, intent: &LifecycleIntent) -> bool {
        self.reader
            .selected
            .load()
            .as_ref()
            .is_some_and(|family| family.names_operation(intent))
    }

    /// Reads the selected family's coverage without gate admission: `HookGate` judges this observation, so a denial of the previous observation cannot prevent the next one.
    ///
    /// # Errors
    ///
    /// Returns `BuildError::Invalid` when no family is selected, the family is unavailable or quarantined, or a class exceeds the family's coverage bounds; propagates errors from `deadline` and `read_within`. Any other unavailable observation returns `ProjectionError::CorruptRow`, and an error `family_damage` classifies quarantines the family before it returns.
    pub fn observe_selected(&self, budget: &EvalBudget) -> Result<CoverageReport, BuildError> {
        let family = self
            .reader
            .selected
            .load_full()
            .ok_or(BuildError::Invalid("search unavailable; rebuild required"))?;
        if family
            .unavailable
            .load(std::sync::atomic::Ordering::Acquire)
            || family.projection.quarantine().is_some()
        {
            return Err(BuildError::Invalid("selected family unavailable"));
        }
        let observed = family
            .projection
            .read_within(deadline(budget)?, |conn| {
                observe(
                    conn,
                    &family.certificate.seed.kernel_incarnation_id,
                    &family.generation(),
                    family.bounds,
                )
            })
            .map_err(BuildError::from)
            .and_then(|observed| match observed {
                Ok(report) => Ok(report),
                Err(
                    CoverageUnavailable::OverBound { .. }
                    | CoverageUnavailable::TombstonedOverBound { .. },
                ) => Err(BuildError::Invalid(
                    "coverage exceeds its observation bound",
                )),
                Err(_) => Err(ProjectionError::CorruptRow.into()),
            });
        if let Err(error) = &observed
            && let Some(kind) = family_damage(error)
        {
            family.projection.enter_quarantine(kind, error);
        }
        observed
    }

    /// Judges the selected family under the gate and the kernel without rehashing its seed or rereading its certificate.
    ///
    /// # Errors
    ///
    /// Returns the kernel mismatch, the gate's denial, or `BuildError::Invalid` when no family is selected or it is quarantined. The kernel mismatch takes precedence over the gate's denial, so a selected checkpoint beyond a restored kernel's tip earns its rebuild.
    pub fn check_selected(
        &self,
        kernel: &KernelStore,
        gate: &HookGate,
        budget: &EvalBudget,
    ) -> Result<(), BuildError> {
        let family = self
            .reader
            .selected
            .load_full()
            .ok_or(BuildError::Invalid("search unavailable; rebuild required"))?;
        family.check_kernel(kernel, budget)?;
        self.admit(gate, budget)?;
        if family.projection.quarantine().is_some() {
            return Err(BuildError::Invalid("search quarantined; rebuild required"));
        }
        admit_transition_hook(gate, &family.certificate)
    }

    /// The identity the selected seed was built under, read from the selected family's durable bootstrap certificate. `None` when nothing is selected or the selector or certificate cannot be read.
    pub fn selected_seed_identity(&self) -> Option<ProjectionIdentity> {
        let CurrentProfile::Current(digest) = GenerationStore::open(Some(&self.data_home))
            .ok()?
            .read_search_current()
            .ok()?
        else {
            return None;
        };
        let bytes = certificate_bytes(&self.family_home(&digest).ok()?).ok()?;
        let certificate: Bootstrap = serde_json::from_slice(&bytes).ok()?;
        Some(certificate.seed.identity())
    }

    pub fn selected_quarantined(&self) -> bool {
        self.reader
            .selected
            .load()
            .as_ref()
            .is_some_and(|family| family.projection.quarantine().is_some())
    }

    pub fn selected_over_another_kernel(&self, kernel: &KernelStore, budget: &EvalBudget) -> bool {
        self.reader.selected.load().as_ref().is_some_and(|family| {
            matches!(
                family.check_kernel(kernel, budget),
                Err(BuildError::Mutation(ProjectionError::IdentityMismatch))
            )
        })
    }

    pub fn pin(
        &self,
        kernel: &KernelStore,
        gate: &HookGate,
        budget: &EvalBudget,
    ) -> Result<SearchReader, BuildError> {
        self.reader.pin(kernel, gate, budget)
    }

    /// The side of this manager that a reader pins through, which a pin may hold while a slice holds the manager.
    pub(crate) fn reader_side(&self) -> Arc<ReaderSide> {
        Arc::clone(&self.reader)
    }

    /// What the status asks of the selected family: the reader's admission, the transition hook, and the two checks of the family's files that a pin runs (the seed and the certificate), so that the status says `admitted` only where a search would be served.
    pub(crate) fn admit_selected_hooks(&self, gate: &HookGate) -> Result<(), BuildError> {
        self.admit_reader(gate)?;
        let family = self
            .reader
            .selected
            .load_full()
            .ok_or(BuildError::Invalid(NO_FAMILY_SELECTED))?;
        admit_transition_hook(gate, &family.certificate)?;
        self.reader.validate_seed(&family)?;
        self.reader
            .revalidate_certificate(&family._seed_pin.digest, &family.certificate)
    }

    /// The admission every reader of this manager's family takes: the gate's hook admission for this data home, then the family's limits.
    ///
    /// # Errors
    ///
    /// Returns the gate's denial.
    pub(crate) fn admit_reader(&self, gate: &HookGate) -> Result<Admission, BuildError> {
        self.reader.admit_reader(gate)
    }

    fn admit(&self, gate: &HookGate, budget: &EvalBudget) -> Result<Admission, BuildError> {
        deadline(budget)?;
        self.admit_reader(gate)
    }

    /// Publishes the durable pointer before swapping the in-process family; errors require reconciliation through `reopen`.
    pub fn select<'a>(
        &self,
        candidate: VerifiedReplacement<'a>,
        observer: &mut dyn FnMut(SelectionEvent) -> Result<(), GenerationError>,
    ) -> Result<(), Box<SelectionFailure<'a>>> {
        self.select_candidate(&candidate, observer)
            .map_err(|error| Box::new(SelectionFailure { error, candidate }))
    }

    /// Synchronous copy and fsync require healthy filesystem I/O; budget checks cannot preempt a blocked syscall.
    fn select_candidate(
        &self,
        candidate: &VerifiedReplacement<'_>,
        observer: &mut dyn FnMut(SelectionEvent) -> Result<(), GenerationError>,
    ) -> Result<(), BuildError> {
        if self.data_home != candidate.owner.data_home {
            return Err(BuildError::Invalid(
                "candidate belongs to another data home",
            ));
        }
        self.require_unpinned()?;
        candidate
            .owner
            .spec
            .identity
            .require_compatible(&self.identity)?;
        candidate.revalidate()?;
        let budget = &candidate
            .owner
            .admission
            .as_ref()
            .ok_or(BuildError::Expired)?
            .budget;
        self.admit(candidate.owner.gate, budget)?;
        let (intent, _) = candidate
            .owner
            .lifecycle
            .admitted_intent(candidate.owner.gate)?;
        if let CurrentProfile::Current(current) = candidate.owner.store.read_search_current()?
            && current != intent.selected_generation
            && current != candidate.staged.digest
        {
            return Err(BuildError::Invalid("old selection differs from intent"));
        }
        let prior = self.predecessor(&intent)?;
        if let Some(retiring) = prior.as_ref().and_then(|prior| prior.retiring.as_ref())
            && (candidate
                .owner
                .kernel
                .outbox_consumer_checkpoint_within_budget(budget, &retiring.consumer.consumer_id)?
                .is_some()
                || self
                    .family_home(&retiring.seed.stage_manifest().digest())?
                    .join(CERTIFICATE)
                    .try_exists()?)
        {
            return Err(kernel::KernelError::ConsumerPending.into());
        }
        let certificate = Bootstrap {
            schema: 2,
            seed: candidate.staged.verification.clone(),
            retiring: prior.map(Bootstrap::into_retiring),
            intent,
        };
        let bytes = serde_json::to_vec(&certificate)
            .map_err(|_| BuildError::Invalid("bootstrap encoding"))?;
        if bytes.len() as u64 > MAX_RECORD_BYTES {
            return Err(BuildError::Invalid("bootstrap certificate too large"));
        }
        let home = self.family_home(&candidate.staged.digest)?;
        create_directory(&self.data_home, FAMILIES)?;
        if home.try_exists()? {
            match self.remove_family(&candidate.staged.digest, &certificate)? {
                Reclaimed::Removed | Reclaimed::Absent => {}
                Reclaimed::Uncertified => {
                    return Err(BuildError::Invalid("uncertified family"));
                }
                Reclaimed::Residual => {
                    return Err(BuildError::Invalid("family directory not empty"));
                }
            }
        }
        create_directory(&self.data_home.join(FAMILIES), &candidate.staged.digest)?;
        let mut manifest = create_file(&home.join(CERTIFICATE))?;
        manifest.write_all(&bytes)?;
        observer(SelectionEvent::MetadataWritten)?;
        manifest.sync_all()?;
        open_directory(&home)?.sync_all()?;
        create_directory(&home, "search")?;
        let source = candidate.owner.store.validate(&candidate.staged.digest)?;
        let mut input = File::from(source.open_verified_file(SEED_FILE)?);
        let path = home.join("search").join(SEED_FILE);
        let mut output = create_file(&path)?;
        let mut buffer = [0; 64 * 1024];
        loop {
            deadline(budget)?;
            let count = input.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            output.write_all(&buffer[..count])?;
            observer(SelectionEvent::Copied)?;
        }
        deadline(budget)?;
        output.sync_all()?;
        if crate::search_seed::verify_closed(
            &path,
            &self.identity,
            candidate.owner.spec.seed.max_bytes,
            budget,
        )? != certificate.seed
        {
            return Err(BuildError::Invalid("copied seed differs from certificate"));
        }
        open_directory(&home.join("search"))?.sync_all()?;
        open_directory(&home)?.sync_all()?;
        let (family, _) =
            self.open_family(&candidate.staged.digest, candidate.owner.kernel, budget)?;
        let mut published = false;
        let mut retention_error = None;
        let result = candidate.owner.store.select_search(
            &candidate.staged.digest,
            &candidate.owner._transaction,
            &mut |event| {
                if event == ProfileEvent::AfterRename {
                    published = true;
                }
                observer(SelectionEvent::Profile(event))?;
                if event == ProfileEvent::BeforeRename {
                    candidate.revalidate().map_err(|error| {
                        retention_error = Some(error);
                        GenerationError::NativePayloadInvalid {
                            detail: "candidate retention or identity changed",
                        }
                    })?;
                }
                Ok(())
            },
        );
        if let Err(error) = result {
            if published {
                self.reader.selected.store(None);
            }
            return Err(retention_error.unwrap_or_else(|| error.into()));
        }
        candidate
            .revalidate()
            .inspect_err(|_| self.reader.selected.store(None))?;
        self.reader.selected.store(Some(Arc::new(family)));
        Ok(())
    }

    /// The owned supervisor pins the family it was started on; replacing that family would leave the pin on the old one and refuse the new one's maintenance, so the owner stops maintenance first.
    fn require_unpinned(&self) -> Result<(), BuildError> {
        if self.maintenance.as_ref().is_some_and(|owner| owner.pins()) {
            return Err(BuildError::Invalid(
                "maintenance is bound to the selected family",
            ));
        }
        Ok(())
    }

    /// Reopen recovers the selected database's own WAL without reinstalling its identity or copying its seed.
    pub fn reopen(
        &self,
        kernel: &KernelStore,
        gate: &HookGate,
        budget: &EvalBudget,
    ) -> Result<(), BuildError> {
        // An exhausted budget is refused before the lock's retry window can outlast it.
        deadline(budget)?;
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(&self.data_home))?;
        self.reopen_locked(kernel, gate, budget, &transaction)
            .map(drop)
    }

    /// Returns the validation of the selected family, or `None` when no family is selected.
    fn reopen_locked(
        &self,
        kernel: &KernelStore,
        gate: &HookGate,
        budget: &EvalBudget,
        transaction: &LifecycleTransactionLock,
    ) -> Result<Option<Validated>, BuildError> {
        self.admit(gate, budget)?;
        let store = GenerationStore::open(Some(&self.data_home))?;
        match store.reconcile_search(transaction)? {
            CurrentProfile::Absent => {
                self.reader.selected.store(None);
                Ok(None)
            }
            CurrentProfile::Quarantined => {
                self.reader.selected.store(None);
                Err(BuildError::Invalid("search selector quarantined"))
            }
            CurrentProfile::Current(digest) => {
                let (family, validated) = match self
                    .reader
                    .selected
                    .load_full()
                    .filter(|family| family._seed_pin.digest == digest)
                {
                    Some(family) => {
                        store.validate(&digest)?;
                        // Certificate loss withdraws the selection but does not damage the open
                        // database or invalidate readers that already hold it.
                        if let Err(error) =
                            self.revalidate_certificate(&digest, &family.certificate)
                        {
                            if matches!(error, BuildError::Invalid(_)) {
                                self.reader.selected.store(None);
                            }
                            return Err(error);
                        }
                        match family
                            .projection
                            .read_within(deadline(budget)?, verify_pages)
                            .map_err(BuildError::from)
                            .and_then(|()| self.validate_family(&family, kernel, budget))
                        {
                            Ok(validated) => (family, validated),
                            Err(error) => {
                                if let Some(kind) = family_damage(&error) {
                                    family.projection.enter_quarantine(kind, &error);
                                    self.reader.selected.store(None);
                                }
                                return Err(error);
                            }
                        }
                    }
                    None => {
                        // The durable pointer names a family this manager does not hold, so
                        // whatever is cached is stale whether or not the open succeeds.
                        self.require_unpinned()?;
                        self.reader.selected.store(None);
                        let (family, validated) = self.open_family(&digest, kernel, budget)?;
                        (Arc::new(family), validated)
                    }
                };
                self.admit(gate, budget)?;
                admit_transition_hook(gate, &family.certificate)?;
                self.reader.selected.store(Some(family));
                Ok(Some(validated))
            }
        }
    }

    /// The durable certificate must still be the one the cached family was opened from.
    fn revalidate_certificate(&self, digest: &str, cached: &Bootstrap) -> Result<(), BuildError> {
        self.reader.revalidate_certificate(digest, cached)
    }

    fn family_home(&self, digest: &str) -> Result<PathBuf, BuildError> {
        self.reader.family_home(digest)
    }

    fn open_family(
        &self,
        digest: &str,
        kernel: &KernelStore,
        budget: &EvalBudget,
    ) -> Result<(SelectedFamily, Validated), BuildError> {
        let home = self.family_home(digest)?;
        open_directory(&self.data_home.join(FAMILIES))?;
        open_directory(&home)?;
        open_directory(&home.join("search"))?;
        let bytes = certificate_bytes(&home)?;
        let certificate: Bootstrap =
            serde_json::from_slice(&bytes).map_err(|_| BuildError::Invalid("bootstrap corrupt"))?;
        if certificate.schema != 2
            || !certificate.seed.shape_matches_schema()
            || certificate.intent.validate().is_err()
            || certificate.seed.stage_manifest().digest() != digest
            || certificate.intent.staged_seed_digest.as_deref() != Some(digest)
            || certificate.intent.consumer.generation_id != certificate.seed.generation_id
            || certificate.intent.kernel_incarnation_id != certificate.seed.kernel_incarnation_id
            || certificate
                .intent
                .recovery_target
                .map(|target| target.commit_seq)
                != Some(certificate.seed.checkpoint_commit_seq)
            || certificate
                .intent
                .replacement_capture
                .as_deref()
                .and_then(|capture| capture.stage.as_deref())
                != Some(&certificate.seed)
            || certificate
                .retiring
                .as_ref()
                .is_some_and(|old| !certificate.retiring_is_bound(old))
        {
            return Err(BuildError::Invalid("bootstrap binding mismatch"));
        }
        certificate
            .seed
            .identity()
            .require_compatible(&self.identity)?;
        let seed_pin = GenerationStore::open(Some(&self.data_home))?.validate(digest)?;
        seed_pin.pin()?;
        if !home.join("search").join(SEED_FILE).is_file() {
            return Err(BuildError::Invalid("selected database missing"));
        }
        let family = SelectedFamily {
            unavailable: std::sync::atomic::AtomicBool::new(false),
            projection: Arc::new(SearchProjection::open(&home)?),
            certificate,
            incarnation: kernel
                .capture_commit_read_target_within_budget(budget)?
                .incarnation,
            bounds: self.bounds,
            _seed_pin: seed_pin,
            seed_seen: std::sync::Mutex::new(None),
            inventory_epoch: std::sync::OnceLock::new(),
        };
        // Run the page scan before readers share the family's connection.
        family
            .projection
            .read_within(deadline(budget)?, verify_pages)?;
        let validated = self.validate_family(&family, kernel, budget)?;
        Ok((family, validated))
    }

    fn validate_family(
        &self,
        family: &SelectedFamily,
        kernel: &KernelStore,
        budget: &EvalBudget,
    ) -> Result<Validated, BuildError> {
        family.check_kernel(kernel, budget)?;
        let now = wall_ms()?;
        // The kernel inventory is compared with the rows this one transaction verified, each kept as the columns the inventory names.
        let mut occurrences = std::collections::HashMap::new();
        let (version, report) = family.projection.read_within(deadline(budget)?, |conn| {
            let version = FamilyVersion::read(conn)?;
            verify_active_visiting(
                conn,
                &self.identity,
                &family.generation(),
                self.bounds,
                now,
                |mut row| {
                    let occurrence_id = std::mem::take(&mut row.occurrence_id);
                    occurrences.insert(occurrence_id, InventoriedOccurrence::from(row));
                    Ok(())
                },
            )
            .map(|report| (version, report))
            .map_err(|error| {
                match error {
                    // `check_kernel` excludes a kernel change, so the stored identity row itself is corrupt.
                    ProjectionError::IdentityMismatch => ProjectionError::CorruptRow,
                    error => error,
                }
            })
        })?;
        let seed = &family.certificate.seed;
        if report.checkpoint.snapshot_commit_seq != seed.snapshot_commit_seq
            || report.checkpoint.checkpoint_commit_seq < seed.checkpoint_commit_seq
            || report.checkpoint.hold_id != seed.hold_id
            || report.checkpoint.checkpoint_commit_seq
                > kernel
                    .capture_commit_read_target_within_budget(budget)?
                    .through_commit
        {
            return Err(BuildError::FamilyPrefix(
                "active checkpoint differs from certified prefix",
            ));
        }
        let ack = kernel.outbox_consumer_checkpoint_within_budget(
            budget,
            &family.certificate.intent.consumer.consumer_id,
        )?;
        if ack.is_none_or(|ack| {
            ack < seed.checkpoint_commit_seq || ack > report.checkpoint.checkpoint_commit_seq
        }) {
            return Err(BuildError::FamilyPrefix(
                "selected consumer checkpoint mismatch",
            ));
        }
        for class in kernel::source_identity::OccurrenceClass::ALL {
            let inventory = kernel.live_source_descriptors(
                class,
                report.checkpoint.checkpoint_commit_seq,
                None,
                self.bounds.max_live_per_class,
                budget,
            )?;
            if inventory.next.is_some() || inventory.rows.len() != report.class(class).lexical {
                return Err(BuildError::FamilyPrefix(
                    "canonical prefix inventory mismatch",
                ));
            }
            for source in inventory.rows {
                if occurrences
                    .get(&source.detail.occurrence_id)
                    .is_none_or(|row| !row.matches(&source))
                {
                    return Err(SearchProjectionError::from(ProjectionError::CorruptRow).into());
                }
            }
        }
        family.check_kernel(kernel, budget)?;
        Ok(Validated { report, version })
    }

    /// Whether `validate_family` would accept `family` again with `report`, given that the family database stands at `version` exactly when nothing that validation reads changed since it verified `report`. Equal counters mean no commit reached those rows, the kernel inventory at a fixed checkpoint does not change within one incarnation, and the checks that depend on the clock or on acknowledgements, which are not commits, run again.
    fn unchanged_since(
        &self,
        family: &SelectedFamily,
        kernel: &KernelStore,
        budget: &EvalBudget,
        report: &CoverageReport,
        version: FamilyVersion,
    ) -> Result<bool, BuildError> {
        family.check_kernel(kernel, budget)?;
        let now = wall_ms()?;
        let (current, expired) = family.projection.read_within(deadline(budget)?, |conn| {
            Ok((
                FamilyVersion::read(conn)?,
                retrieval::coverage::open_episode_expired(conn, now)?,
            ))
        })?;
        if current != version || expired {
            return Ok(false);
        }
        let ack = kernel.outbox_consumer_checkpoint_within_budget(
            budget,
            &family.certificate.intent.consumer.consumer_id,
        )?;
        Ok(ack.is_some_and(|ack| {
            ack >= family.certificate.seed.checkpoint_commit_seq
                && ack <= report.checkpoint.checkpoint_commit_seq
        }))
    }

    pub fn reclaim(&self, digest: &str) -> Result<(), BuildError> {
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(&self.data_home))?;
        if ProjectionLifecycle::protected_generations(&self.data_home, &transaction)?
            .contains(digest)
        {
            return Err(BuildError::Invalid("lifecycle pinned family"));
        }
        match self.reclaim_locked(digest)? {
            Reclaimed::Removed | Reclaimed::Absent => Ok(()),
            Reclaimed::Uncertified => Err(BuildError::Invalid("uncertified family")),
            Reclaimed::Residual => Err(BuildError::Invalid("family directory not empty")),
        }
    }

    /// Removes every family that neither the durable search pointer nor the lifecycle intent
    /// references and that no reader leases. A leased or uncertified family is retained and
    /// visited again by the next sweep; any other failure stops the sweep at that entry.
    pub fn sweep(&self) -> Result<SweepReport, BuildError> {
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(&self.data_home))?;
        let families = self.data_home.join(FAMILIES);
        if !families.try_exists()? {
            return Ok(SweepReport::default());
        }
        let directory = open_directory(&families)?;
        let selected = match GenerationStore::open(Some(&self.data_home))?.read_search_current()? {
            CurrentProfile::Current(digest) => Some(digest),
            CurrentProfile::Quarantined => {
                return Err(BuildError::Invalid("unknown selector references"));
            }
            CurrentProfile::Absent => None,
        };
        let protected = ProjectionLifecycle::protected_generations(&self.data_home, &transaction)?;
        let mut report = SweepReport::default();
        for entry in fs::read_dir(&families)? {
            let name = entry?.file_name();
            let Some(digest) = name
                .to_str()
                .filter(|digest| host_runtime::lifecycle::is_canonical_payload_digest(digest))
            else {
                report.retained += 1;
                continue;
            };
            if selected.as_deref() == Some(digest) || protected.contains(digest) {
                continue;
            }
            match self.reclaim_locked(digest) {
                Ok(Reclaimed::Removed) => report.removed += 1,
                Ok(Reclaimed::Absent) => {}
                Ok(Reclaimed::Uncertified | Reclaimed::Residual)
                | Err(BuildError::Projection(SearchProjectionError::Store(
                    storage::StoreError::Lease(_),
                ))) => report.retained += 1,
                Err(error) => return Err(error),
            }
        }
        directory.sync_all()?;
        Ok(report)
    }

    fn reclaim_locked(&self, digest: &str) -> Result<Reclaimed, BuildError> {
        let home = self.family_home(digest)?;
        // Non-following, so a dangling symlink is a retained entry rather than an absent one.
        match fs::symlink_metadata(&home) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Ok(Reclaimed::Residual),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Reclaimed::Absent);
            }
            Err(error) => return Err(error.into()),
        }
        if !home.join(CERTIFICATE).try_exists()? {
            if home.join("search").join(SEED_FILE).try_exists()? {
                return Ok(Reclaimed::Uncertified);
            }
            open_directory(&home)?;
            return self.remove_family_dirs(&home);
        }
        let bytes = match certificate_bytes(&home) {
            Ok(bytes) => bytes,
            Err(BuildError::Invalid(_)) => return Ok(Reclaimed::Uncertified),
            Err(error) => return Err(error),
        };
        let Ok(certificate) = serde_json::from_slice::<Bootstrap>(&bytes) else {
            return Ok(Reclaimed::Uncertified);
        };
        self.remove_family(digest, &certificate)
    }

    pub fn recover_partial(&self, gate: &HookGate) -> Result<LifecycleIntent, BuildError> {
        let _transaction = LifecycleTransactionLock::acquire_exclusive(Some(&self.data_home))?;
        let (intent, _) = ProjectionLifecycle::open(&self.data_home)?.admitted_intent(gate)?;
        let seed = intent
            .replacement_capture
            .as_ref()
            .and_then(|capture| capture.stage.as_deref())
            .ok_or(BuildError::Invalid("missing ownership certificate"))?
            .clone();
        let digest = seed.stage_manifest().digest();
        if intent.staged_seed_digest.as_deref() != Some(&digest) {
            return Err(BuildError::Invalid("unbound ownership certificate"));
        }
        match self.remove_family(
            &digest,
            &Bootstrap {
                schema: 2,
                seed,
                retiring: self.predecessor(&intent)?.map(Bootstrap::into_retiring),
                intent: intent.clone(),
            },
        )? {
            Reclaimed::Removed | Reclaimed::Absent => Ok(intent),
            Reclaimed::Uncertified => Err(BuildError::Invalid("uncertified family")),
            Reclaimed::Residual => Err(BuildError::Invalid("family directory not empty")),
        }
    }

    fn remove_family(
        &self,
        digest: &str,
        certificate: &Bootstrap,
    ) -> Result<Reclaimed, BuildError> {
        match GenerationStore::open(Some(&self.data_home))?.read_search_current()? {
            CurrentProfile::Current(current) if current == digest => {
                return Err(BuildError::Invalid("selected family"));
            }
            CurrentProfile::Quarantined => {
                return Err(BuildError::Invalid("unknown selector references"));
            }
            _ => {}
        }
        if !matches!(certificate.schema, 1 | 2)
            || !certificate.seed.shape_matches_schema()
            || certificate.seed.stage_manifest().digest() != digest
        {
            return Err(BuildError::Invalid("foreign family certificate"));
        }
        let home = self.family_home(digest)?;
        if !home.try_exists()? {
            return Ok(Reclaimed::Absent);
        }
        open_directory(&home)?;
        open_directory(&self.data_home.join(FAMILIES))?;
        if home.join("search").try_exists()? {
            open_directory(&home.join("search"))?;
        }
        if home.join(CERTIFICATE).try_exists()? {
            let found = certificate_bytes(&home)?;
            let expected = serde_json::to_vec(certificate)
                .map_err(|_| BuildError::Invalid("bootstrap encoding"))?;
            if !expected.starts_with(&found) {
                return Err(BuildError::Invalid("foreign family certificate"));
            }
        }
        let descriptor = search_descriptor(&home)
            .map_err(crate::search_projection::SearchProjectionError::from)?;
        storage::delete_sqlite_family(&descriptor)
            .map_err(crate::search_projection::SearchProjectionError::from)?;
        if home.join(CERTIFICATE).try_exists()? {
            fs::remove_file(home.join(CERTIFICATE))?;
        }
        self.remove_family_dirs(&home)
    }

    /// Removes the family's directories once their expected contents are gone; a residual entry
    /// leaves the home on disk and yields [`Reclaimed::Residual`].
    fn remove_family_dirs(&self, home: &Path) -> Result<Reclaimed, BuildError> {
        open_directory(home)?.sync_all()?;
        let search = home.join("search");
        if search.try_exists()? {
            open_directory(&search)?;
            for entry in fs::read_dir(&search)? {
                let entry = entry?;
                if entry.file_type()?.is_file()
                    && entry
                        .file_name()
                        .to_str()
                        .is_some_and(is_lease_sidecar_name)
                {
                    fs::remove_file(entry.path())?;
                }
            }
        }
        let mut residual = false;
        for path in [search, home.to_owned()] {
            match fs::remove_dir(path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty => {
                    residual = true;
                }
                Err(error) => return Err(error.into()),
            }
        }
        open_directory(&self.data_home.join(FAMILIES))?.sync_all()?;
        Ok(if residual {
            Reclaimed::Residual
        } else {
            Reclaimed::Removed
        })
    }
}

enum Reclaimed {
    Removed,
    Absent,
    /// A database without its certificate: ownership cannot be proven, so nothing is deleted.
    Uncertified,
    /// The database is gone but an unexpected entry keeps the family directory on disk.
    Residual,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SweepReport {
    pub removed: usize,
    /// Families a reader still leases, whose ownership is unproven, or whose name is foreign.
    pub retained: usize,
}

fn certificate_bytes(home: &Path) -> Result<Vec<u8>, BuildError> {
    owner_only_bytes(&home.join(CERTIFICATE))
}

fn owner_only_bytes(record: &Path) -> Result<Vec<u8>, BuildError> {
    let mut bytes = Vec::new();
    let manifest = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(record)?;
    let metadata = manifest.metadata()?;
    if !metadata.is_file()
        || metadata.nlink() != 1
        || metadata.mode() & 0o077 != 0
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.len() > MAX_RECORD_BYTES
    {
        return Err(BuildError::Invalid("insecure bootstrap certificate"));
    }
    manifest
        .take(MAX_RECORD_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_RECORD_BYTES {
        return Err(BuildError::Invalid("bootstrap too large"));
    }
    Ok(bytes)
}

impl SelectedFamily {
    /// Whether `intent` is the operation this family's certificate bound at selection. Consumed episodes, the capture record, and the prior disable move after selection, and a recertified recovery target moves only forward from the bound one.
    fn names_operation(&self, intent: &LifecycleIntent) -> bool {
        let bound = &self.certificate.intent;
        bound.recovery_target.is_some()
            && intent.recovery_target >= bound.recovery_target
            && *bound
                == LifecycleIntent {
                    episodes: crate::projection_lifecycle::EpisodeAccounting {
                        consumed: bound.episodes.consumed,
                        ..intent.episodes
                    },
                    replacement_capture: bound.replacement_capture.clone(),
                    prior_disabled: bound.prior_disabled.clone(),
                    recovery_target: bound.recovery_target,
                    ..intent.clone()
                }
    }

    fn generation(&self) -> VectorGeneration {
        let seed = &self.certificate.seed;
        VectorGeneration {
            generation_id: seed.generation_id.clone(),
            embedding_model: seed.embedding_model.clone(),
            tokenizer_fingerprint: seed.tokenizer_fingerprint.clone(),
            vector_dimension: seed.vector_dimension,
            generation_epoch: seed.generation_epoch,
        }
    }

    fn check_kernel(&self, kernel: &KernelStore, budget: &EvalBudget) -> Result<(), BuildError> {
        deadline(budget)?;
        if kernel
            .capture_commit_read_target_within_budget(budget)?
            .incarnation
            != self.incarnation
            || kernel.database_incarnation_id_within_budget(budget)?
                != self.certificate.seed.kernel_incarnation_id
        {
            return Err(ProjectionError::IdentityMismatch.into());
        }
        Ok(())
    }
}

impl SearchReader {
    pub fn digest(&self) -> &str {
        &self.family._seed_pin.digest
    }
    pub fn consumer(&self) -> &ConsumerBinding {
        &self.family.certificate.intent.consumer
    }
    pub fn handoff(&self) -> &LifecycleIntent {
        &self.family.certificate.intent
    }
    /// A connection clone retains the database lease; a reader clone also retains the seed pin.
    pub fn projection(&self) -> &Arc<SearchProjection> {
        &self.family.projection
    }

    /// Whether the family is still available and unquarantined and the gate still stands behind this reader's admission.
    pub fn usable(&self) -> bool {
        !self
            .family
            .unavailable
            .load(std::sync::atomic::Ordering::Acquire)
            && !self.grant.invalidated.is_cancelled()
            && self.family.projection.quarantine().is_none()
    }

    /// Local observations do not authorize egress; `authorize` rechecks canonical eligibility at use.
    pub fn read<T>(
        &self,
        budget: &EvalBudget,
        read: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, BuildError> {
        let deadline = self.pinned_deadline(budget)?;
        Ok(self.family.projection.read_within(deadline, read)?)
    }

    /// [`Self::read`] whose connection wait and statements also end once `budget` is exhausted.
    fn read_interruptible<T>(
        &self,
        budget: &EvalBudget,
        read: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, BuildError> {
        let deadline = self.pinned_deadline(budget)?;
        let stop = budget.clone();
        Ok(self
            .family
            .projection
            .read_until(deadline, move || stop.is_exhausted(), read)?)
    }

    fn pinned_deadline(&self, budget: &EvalBudget) -> Result<std::time::Instant, BuildError> {
        if !self.usable() {
            return Err(BuildError::Invalid("pinned read unavailable"));
        }
        deadline(budget)
    }

    /// The inventory epoch binds completeness certificates to the family's kernel incarnation, the kernel lease epoch, the seed digest, and the consumer ID.
    pub fn inventory_epoch(&self, kernel: &KernelStore) -> String {
        let lease_epoch = kernel.lease_epoch();
        let (computed_for, epoch) = self
            .family
            .inventory_epoch
            .get_or_init(|| (lease_epoch, self.digest_inventory_epoch(lease_epoch)));
        if *computed_for == lease_epoch {
            epoch.clone()
        } else {
            self.digest_inventory_epoch(lease_epoch)
        }
    }

    fn digest_inventory_epoch(&self, lease_epoch: u64) -> String {
        let seed = &self.family.certificate.seed;
        let mut digest = Sha256::new();
        for part in [
            seed.kernel_incarnation_id.as_bytes(),
            &lease_epoch.to_be_bytes(),
            self.digest().as_bytes(),
            self.consumer().consumer_id.as_bytes(),
        ] {
            digest.update(u64::try_from(part.len()).unwrap_or(u64::MAX).to_be_bytes());
            digest.update(part);
        }
        format!("inventory-{:x}", digest.finalize())
    }

    /// Certifies that this reader's family covers the kernel's exact-lookup inventory: the family's checkpoint equals the kernel tip, and the family's consumer has acknowledged that checkpoint. One kernel snapshot supplies the tip, the kernel identity, and the acknowledgement. The certificate names [`Self::inventory_epoch`].
    ///
    /// # Errors
    ///
    /// Returns `BuildError::Invalid` if the family's checkpoint is absent, differs from the kernel tip, or exceeds its consumer's acknowledgement, or if that acknowledgement is absent. Propagates errors from family validation, checkpoint reads, and kernel queries.
    pub fn completeness_certificate(
        &self,
        kernel: &KernelStore,
        budget: &EvalBudget,
    ) -> Result<CompletenessCertificate, BuildError> {
        deadline(budget)?;
        let observed =
            kernel.capture_consumer_tip_within_budget(budget, &self.consumer().consumer_id)?;
        let seed = &self.family.certificate.seed;
        if observed.target.incarnation != self.family.incarnation
            || observed.database_incarnation_id != seed.kernel_incarnation_id
        {
            return Err(ProjectionError::IdentityMismatch.into());
        }
        let checkpoint = self
            .read_interruptible(budget, |conn| match read_identity_and_checkpoint(conn)? {
                Some((identity, checkpoint))
                    if identity.kernel_incarnation_id == seed.kernel_incarnation_id =>
                {
                    Ok(checkpoint)
                }
                _ => Err(ProjectionError::IdentityMismatch),
            })?
            .ok_or(BuildError::Invalid("the family has no applied prefix"))?;
        let complete_through = checkpoint.checkpoint_commit_seq;
        if observed.target.through_commit != complete_through {
            return Err(BuildError::Invalid("the family trails the kernel tip"));
        }
        if observed
            .consumer_checkpoint
            .is_none_or(|acknowledged| acknowledged < complete_through)
        {
            return Err(BuildError::Invalid(
                "the family's consumer has not acknowledged its checkpoint",
            ));
        }
        Ok(CompletenessCertificate {
            canonical_incarnation_id: observed.database_incarnation_id,
            kernel_incarnation: observed.target.incarnation,
            inventory_epoch: self.inventory_epoch(kernel),
            identity_contract_version: seed.identity_contract_version.clone(),
            extraction_version: EXTRACTION_VERSION,
            complete_through_commit_seq: complete_through,
            projection: checkpoint,
        })
    }

    pub fn coverage(&self, budget: &EvalBudget) -> Result<CoverageReport, BuildError> {
        self.read(budget, |conn| {
            observe(
                conn,
                &self.family.certificate.seed.kernel_incarnation_id,
                &self.family.generation(),
                self.family.bounds,
            )?
            .map_err(|_| ProjectionError::CorruptRow)
        })
    }

    pub fn authorize(
        &self,
        kernel: &KernelStore,
        project: &ProjectScope,
        destination: ArtifactDestination,
        budget: &EvalBudget,
    ) -> Result<retrieval::eligibility::EligibilityReport, BuildError> {
        self.family.check_kernel(kernel, budget)?;
        let candidates = self.read(budget, |conn| {
            retrieval::eligibility::live_candidates(
                conn,
                None,
                NonZeroUsize::new(kernel::MAX_ELIGIBILITY_CANDIDATES).expect("positive kernel cap"),
            )
        })?;
        let result =
            retrieval::eligibility::judge_occurrences(kernel, project, destination, &candidates)?;
        self.family.check_kernel(kernel, budget)?;
        Ok(result)
    }
}

fn deadline(budget: &EvalBudget) -> Result<std::time::Instant, BuildError> {
    if budget.is_exhausted() {
        return Err(BuildError::Expired);
    }
    budget
        .deadline()
        .ok_or(BuildError::Invalid("selection requires a finite budget"))
}

/// The quarantine a `validate_family` failure earns, or `None` when the family's own state is
/// not in evidence. `None` keeps the cached `Arc`: dropping it would release this manager's file
/// lease while reader clones keep theirs, and the next `reopen` would then fail with
/// `LeaseError::Held` until every reader drained.
fn family_damage(error: &BuildError) -> Option<QuarantineKind> {
    match error {
        BuildError::Projection(SearchProjectionError::Store(store)) => {
            match classify_store_failure(store) {
                StoreFailure::Integrity => Some(QuarantineKind::Integrity),
                StoreFailure::Deadline | StoreFailure::Rejected | StoreFailure::Unknown => None,
            }
        }
        BuildError::Projection(SearchProjectionError::Connection(_)) => {
            Some(QuarantineKind::Integrity)
        }
        BuildError::Projection(SearchProjectionError::Quarantined(_)) => None,
        BuildError::Projection(SearchProjectionError::Projection(error))
        | BuildError::Mutation(error) => match classify(error) {
            Refusal::Integrity | Refusal::OperatorRepair => Some(QuarantineKind::Integrity),
            Refusal::Storage => Some(QuarantineKind::Storage),
            Refusal::Admission | Refusal::Identity => None,
        },
        BuildError::Kernel(kernel::KernelError::CorruptCanonicalRow) => {
            Some(QuarantineKind::Integrity)
        }
        BuildError::FamilyPrefix(_) => Some(QuarantineKind::Integrity),
        _ => None,
    }
}

/// `damages_family` identifies errors that report integrity damage to a family's own database or rows: a store integrity failure, a lost connection, a stored row that contradicts itself, or a stored prefix that contradicts the kernel's census of it.
pub(crate) fn damages_family(error: &BuildError) -> bool {
    match error {
        BuildError::Projection(SearchProjectionError::Store(store)) => {
            matches!(classify_store_failure(store), StoreFailure::Integrity)
        }
        BuildError::Projection(SearchProjectionError::Connection(_))
        | BuildError::FamilyPrefix(_) => true,
        BuildError::Projection(SearchProjectionError::Projection(error))
        | BuildError::Mutation(error) => matches!(classify(error), Refusal::Integrity),
        _ => false,
    }
}

/// Authorized recovery also needs the hook its transition names, as construction did.
fn admit_transition_hook(gate: &HookGate, certificate: &Bootstrap) -> Result<(), BuildError> {
    let hook = certificate.intent.transition.hook();
    if hook != ProjectionHook::EmbeddingBootstrap {
        gate.admit(hook, EntryPoint::Reload)?;
    }
    Ok(())
}

/// The lease store names its sidecar `<16 lowercase hex digits>.lease`; any other `.lease`
/// entry is foreign data the sweep must not unlink.
fn is_lease_sidecar_name(name: &str) -> bool {
    name.strip_suffix(".lease").is_some_and(|stem| {
        stem.len() == 16
            && stem
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn create_directory(parent: &Path, name: &str) -> Result<(), BuildError> {
    let parent_dir = crate::projection_lifecycle::open_directory(parent)?;
    let path = parent.join(name);
    match fs::DirBuilder::new().mode(0o700).create(&path) {
        // The umask may have narrowed the requested mode; the new directory is set to exactly owner-only.
        Ok(()) => fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            // A crash between the create and its chmod leaves an owner-owned directory the owner
            // cannot enter; only such a directory is widened, never one with wider bits.
            let metadata = fs::symlink_metadata(&path)?;
            if metadata.is_dir()
                && metadata.uid() == rustix::process::geteuid().as_raw()
                && metadata.mode() & 0o777 & !0o700 == 0
                && metadata.mode() & 0o700 != 0o700
            {
                fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
            }
        }
        Err(error) => return Err(error.into()),
    }
    open_directory(&path)?;
    parent_dir.sync_all()?;
    Ok(())
}

fn create_file(path: &Path) -> std::io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)?;
    file.set_permissions(fs::Permissions::from_mode(0o600))?;
    Ok(file)
}

fn open_directory(path: &Path) -> std::io::Result<File> {
    let directory = crate::projection_lifecycle::open_directory(path)?;
    let metadata = directory.metadata()?;
    if metadata.mode() & 0o077 != 0 || metadata.uid() != rustix::process::geteuid().as_raw() {
        return Err(std::io::ErrorKind::PermissionDenied.into());
    }
    Ok(directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_integrity_damage_to_the_family_counts_as_damage() {
        for damaged in [
            BuildError::Mutation(ProjectionError::CorruptRow),
            BuildError::Projection(SearchProjectionError::Projection(
                ProjectionError::CorruptRow,
            )),
            BuildError::Projection(SearchProjectionError::Connection("lost".to_owned())),
            BuildError::Projection(SearchProjectionError::Store(
                storage::StoreError::OtherBaseline {
                    path: PathBuf::from("/search.sqlite"),
                    cause: "defined otherwise: 1 (kv)".to_owned(),
                },
            )),
            BuildError::FamilyPrefix("canonical prefix inventory mismatch"),
        ] {
            assert!(damages_family(&damaged), "{damaged:?}");
            assert!(
                matches!(family_damage(&damaged), Some(QuarantineKind::Integrity)),
                "the reopen quarantine agrees: {damaged:?}"
            );
        }
        for refused in [
            BuildError::Kernel(kernel::KernelError::CorruptCanonicalRow),
            BuildError::Mutation(ProjectionError::IdentityMismatch),
            BuildError::Mutation(ProjectionError::Interrupted),
            BuildError::Invalid("bootstrap binding mismatch"),
            BuildError::Expired,
        ] {
            assert!(!damages_family(&refused), "{refused:?}");
        }
    }

    /// The README's list of what to delete names the two directories beside the managed one that hold search files.
    #[test]
    fn the_readme_lists_the_directories_of_the_search_files() {
        use crate::projection_lifecycle::CONTROL_DIR;
        let listed = format!(
            "\n- `~/.local/share/{FAMILIES}` and `~/.local/share/{CONTROL_DIR}`, where they stand: "
        );
        assert!(include_str!("../../../../README.md").contains(&listed));
    }
}
