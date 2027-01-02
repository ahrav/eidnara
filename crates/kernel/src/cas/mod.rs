//! Content-addressed artifact types, limits, layout, and fail-closed state.
//!
//! Payload limits are byte counts. The store latches storage failures, other
//! than exhausted capacity and an open or create refused for lack of a
//! descriptor. A latched store refuses new artifact ingestion.

mod deletion;
mod forget;
pub(super) mod gc;
mod ingest;
pub(super) mod read;
mod usage;

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use rustix::fs::{self as rfs, AtFlags};

use super::{CommitIntent, RepositoryProvenance, Sensitivity};
use crate::durable_fs::{
    StorageError, create_secure_directories, open_or_create_secure_directory,
    open_secure_directory, sync_directory,
};
use crate::{KernelError, KernelStore};

/// Default total artifact capacity in bytes.
pub(super) const DEFAULT_ARTIFACT_CAP: u64 = 4 * 1024 * 1024 * 1024;
/// Maximum payload accepted by one ingest, in bytes. Ingestion accepts exactly
/// this many bytes and rejects one more with `PayloadTooLarge`.
pub const MAX_PAYLOAD_BYTES: usize = 64 * 1024 * 1024;
/// Maximum recognized-secret findings accepted in one payload, counted before
/// overlapping findings merge into detections; the scan stops at the cap.
pub(super) const MAX_PAYLOAD_DETECTIONS: usize = 4096;
/// Maximum UTF-8 byte length of each artifact text field.
pub const MAX_TEXT_FIELD_BYTES: usize = 1024;

#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactIngestFault {
    Write,
    FileSync,
    ReservationCommit,
    Rename,
    AfterDirectorySync,
    /// Fails after the directory sync, and while the failed reference is being
    /// cleaned up another connection tries to raise the durable fence between
    /// the fence check and the unlink of the published object.
    TakeoverBeforeCleanupUnlink,
    AfterEvents,
}

/// A storage call of the artifact store that a test can stand in front of.
#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtifactStorageStep {
    /// The create of an ingest's temporary file, in a single ingest and in a batch.
    TempCreate,
    /// The open of a new shard under its temporary name, behind its `mkdir`.
    NewShardOpen,
    /// The rename of a new shard into the object tree.
    NewShardRename,
    /// The sync of the object tree's directory.
    ObjectTreeSync,
    /// The rename of a staged object into its shard.
    Rename,
    /// An ingest syncs each directory through which it published an object.
    PublishSync,
    /// The unlink of an object.
    Unlink,
    /// The store syncs the shard after unlinking an object.
    UnlinkSync,
    /// The commit behind the unlink that the cleanup of a failed reference tries for bytes that the ingest added. A
    /// cleanup that releases the reservation alone does not take this step.
    CleanupCommit,
    /// The truncating checkpoint of the write-ahead log, ahead of its wait for the writer.
    LogTruncate,
    /// Behind the clearing of the truncation that the store owed, ahead of the writer's release.
    LogTruncated,
}

/// What a test runs ahead of a step: an errno it returns refuses the step, which is then not taken.
#[cfg(feature = "test-support")]
pub(crate) type StorageStepHooks =
    std::collections::HashMap<ArtifactStorageStep, Box<dyn FnMut() -> Option<i32> + Send>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactIngestHook {
    AfterReservation,
    AfterPublish,
}

/// Injection flags carried through ingest so the private path keeps one signature
/// in every feature configuration. Production passes `Default`, which folds away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct IngestFaults {
    pub write: bool,
    pub file_sync: bool,
    pub reservation_commit: bool,
    pub rename: bool,
    pub after_directory_sync: bool,
    pub takeover_before_cleanup_unlink: bool,
    pub after_events: bool,
}

#[cfg(feature = "test-support")]
impl From<ArtifactIngestFault> for IngestFaults {
    fn from(fault: ArtifactIngestFault) -> Self {
        Self {
            write: fault == ArtifactIngestFault::Write,
            file_sync: fault == ArtifactIngestFault::FileSync,
            reservation_commit: fault == ArtifactIngestFault::ReservationCommit,
            rename: fault == ArtifactIngestFault::Rename,
            after_directory_sync: matches!(
                fault,
                ArtifactIngestFault::AfterDirectorySync
                    | ArtifactIngestFault::TakeoverBeforeCleanupUnlink
            ),
            takeover_before_cleanup_unlink: fault
                == ArtifactIngestFault::TakeoverBeforeCleanupUnlink,
            after_events: fault == ArtifactIngestFault::AfterEvents,
        }
    }
}

/// Most permissive destination class allowed by a provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderEgress {
    RemoteAllowed,
    LocalOnly,
}

impl ProviderEgress {
    /// Egress proofs derive provider classes from this list.
    pub const ALL: &'static [Self] = &[Self::RemoteAllowed, Self::LocalOnly];

    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::RemoteAllowed => "remote_allowed",
            Self::LocalOnly => "local_only",
        }
    }

    pub(super) fn from_stored(value: &str) -> Self {
        match value {
            "remote_allowed" => Self::RemoteAllowed,
            _ => Self::LocalOnly,
        }
    }

    #[must_use = "returns the stricter label; dropping it keeps the weaker one"]
    pub(super) fn restrictive(self, other: Self) -> Self {
        if self == Self::LocalOnly || other == Self::LocalOnly {
            Self::LocalOnly
        } else {
            Self::RemoteAllowed
        }
    }
}

/// Complete metadata and payload for one atomic artifact ingest.
///
/// Validation rejects oversized payloads, oversized text fields, negative source
/// revisions, and negative retention deadlines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactIngestRequest {
    pub intent: CommitIntent,
    pub payload: Vec<u8>,
    pub evidence_id: String,
    pub object_id: String,
    pub object_kind: String,
    pub domain_id: String,
    pub source_kind: String,
    pub source_id: String,
    /// Nonnegative revision supplied by the source system.
    pub source_revision: i64,
    pub media_type: String,
    pub retention_class: String,
    /// Optional absolute retention deadline in milliseconds.
    pub retain_until: Option<i64>,
    pub asserted_sensitivity: Sensitivity,
    pub provider_egress: ProviderEgress,
    pub provenance: Option<RepositoryProvenance>,
}

/// `retention_class` of evidence a MemoryReviewer run captured for itself; an ingest request for such a row must carry a finite `retain_until`, and a new reference commits only while that deadline is still ahead of the store clock. An identical request whose receipt already committed replays regardless. The text is a storage-format value matched byte for byte against stored rows by the capture expiry sweep, abandonment, and retention extension; it is independent of its Rust identifier.
pub const MEMORY_REVIEWER_CAPTURE_RETENTION_CLASS: &str = "curator_capture";

/// `retention_class` of evidence the daemon captured from a harness transform window (message text and tool results); an ingest request for such a row must carry a finite `retain_until`, after which the harness-capture sweep retires the capture's descriptors and evidence. Like every retention class, the text is a storage-format value matched byte for byte.
pub const HARNESS_CAPTURE_RETENTION_CLASS: &str = "harness_capture";

/// Stable identifiers returned after artifact bytes and evidence are committed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactHandle {
    pub digest: String,
    pub evidence_id: String,
}

/// Destination considered by artifact egress eligibility checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArtifactDestination {
    Local,
    Remote,
    /// The model the user configured for memory work on this deployment. Memory capture and the
    /// History Summarizer already send conversation and memory text to that model through the
    /// host, so this destination receives every class a local reader does and refuses `Secret`
    /// alone. The provider-egress class binds `Remote`, the destination nobody configured.
    ConfiguredModel,
}

impl ArtifactDestination {
    /// The destinations a route can name; egress proofs derive destinations from this list. [`Self::ConfiguredModel`] is the daemon's own and has its own table in `kernel_cas`.
    pub const ALL: &'static [Self] = &[Self::Local, Self::Remote];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibilityDeniedReason {
    UnknownSensitive,
    SensitiveRemote,
    ProviderRestricted,
    Secret,
    Tombstoned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactEligibility {
    Allowed,
    Denied(EligibilityDeniedReason),
}

/// An egress verdict and the class it was derived from, read in one snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtifactEgressFacts {
    pub eligibility: ArtifactEligibility,
    /// The restrictive fold over the references the read counts; `None` when it counts no live one and when the digest is
    /// tombstoned. A read that names no project counts the ended ones too, and [`KernelStore::artifact_egress_facts_for`]
    /// says when it does, so the class can be one that no live reference has. A judge's read, which takes the verdict alone, can leave it out too.
    pub stored_class: Option<(Sensitivity, ProviderEgress)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtifactErrorKind {
    PayloadTooLarge,
    Capacity,
    /// A write was counted as refused for lack of room: of the store's files, or of an ingest's reservation, its
    /// reference or the removal it owes ahead of them, where the engine names a full device, or where a write failed
    /// beside a log at or past the process's soft file-size limit. The last is a rule for the retry and proves no cause.
    /// A held batch answers [`KernelError::Io`] and names this kind in its `refused`.
    StorageExhausted,
    IngestionFailClosed,
    ReAdmissionBlocked,
    MissingObject,
    CorruptObject,
    ReferenceUnavailable,
    /// An ingest or a deletion was refused at the database and no other kind says why: a step failed and was not counted
    /// as exhausted storage, which it can still have been, as at an exhausted quota; the writer's fence was lost; the
    /// operation key of a deletion holds another request's receipt; the row of a held ingest did not read back as its
    /// holder's; or the commit stands and the store could not record it as acknowledged, which a repeat reports.
    ReferenceCommit,
    AlignmentRebuild,
    ReclaimInProgress,
    UnredactableSecret,
    /// The secret scan stopped before covering the whole payload, so the payload is refused unscanned rather than stored unproven.
    ScanIncomplete,
    DetectionLimit,
    TextFieldTooLong,
    InvalidInput,
    /// The intent's `operation_key` already carries a receipt for a different
    /// `request_digest`; no retry with this key can succeed.
    OperationKeyReused,
    /// A database constraint rejected the reference: an `object_id` or
    /// `evidence_id` the registry already holds, or a reference to a row that
    /// does not exist. Retrying the same request cannot succeed.
    StorageConstraint,
    PurgeIntent,
    PurgeUnlinkPending,
    /// An exact ingest found a recognized secret. Redaction would store bytes other than the ones
    /// offered, so the payload is refused instead; the reason names no content.
    ExactBytesRewritten,
    /// An exact ingest received bytes that are not valid UTF-8 text.
    UnsupportedShape,
    /// A stored object hashes to the payload's digest but holds different bytes. Nothing is
    /// replaced; the offered bytes are refused.
    DigestCollision,
}

impl ArtifactErrorKind {
    /// Every variant, in declaration order, so consumers can prove they map
    /// each one. Adding a variant fails `all_names_every_variant_once` to
    /// compile until its match is extended, which is where this list is
    /// revisited.
    pub const ALL: &'static [Self] = &[
        Self::PayloadTooLarge,
        Self::Capacity,
        Self::StorageExhausted,
        Self::IngestionFailClosed,
        Self::ReAdmissionBlocked,
        Self::MissingObject,
        Self::CorruptObject,
        Self::ReferenceUnavailable,
        Self::ReferenceCommit,
        Self::AlignmentRebuild,
        Self::ReclaimInProgress,
        Self::UnredactableSecret,
        Self::ScanIncomplete,
        Self::DetectionLimit,
        Self::TextFieldTooLong,
        Self::InvalidInput,
        Self::OperationKeyReused,
        Self::StorageConstraint,
        Self::PurgeIntent,
        Self::PurgeUnlinkPending,
        Self::ExactBytesRewritten,
        Self::UnsupportedShape,
        Self::DigestCollision,
    ];
}

/// Whether ingestion may store bytes other than the ones offered. `Redacting` replaces recognized
/// secrets in text payloads with placeholders and stores the result; `Exact` stores the offered
/// UTF-8 text unchanged or refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PayloadFidelity {
    Redacting,
    Exact,
}

/// Bounded artifact failure with optional capacity or digest context.
///
/// Display and debug output expose no payload bytes.
#[derive(thiserror::Error)]
#[error("{}", artifact_error_message(.kind, .usage, .cap, .digest))]
pub struct ArtifactError {
    kind: ArtifactErrorKind,
    usage: Option<u64>,
    cap: Option<u64>,
    digest: Option<String>,
}

impl ArtifactError {
    pub fn kind(&self) -> ArtifactErrorKind {
        self.kind
    }

    pub fn usage(&self) -> Option<u64> {
        self.usage
    }

    pub fn cap(&self) -> Option<u64> {
        self.cap
    }

    pub fn digest(&self) -> Option<&str> {
        self.digest.as_deref()
    }

    /// Whether the same request may be sent again. A repeat can fail again.
    pub fn is_retriable(&self) -> bool {
        matches!(
            self.kind,
            ArtifactErrorKind::Capacity
                | ArtifactErrorKind::StorageExhausted
                | ArtifactErrorKind::ReclaimInProgress
                | ArtifactErrorKind::PurgeUnlinkPending
        )
    }

    pub(super) fn new(kind: ArtifactErrorKind) -> Self {
        Self {
            kind,
            usage: None,
            cap: None,
            digest: None,
        }
    }

    pub(super) fn capacity(usage: u64, cap: u64) -> Self {
        Self {
            kind: ArtifactErrorKind::Capacity,
            usage: Some(usage),
            cap: Some(cap),
            digest: None,
        }
    }

    pub(super) fn for_digest(kind: ArtifactErrorKind, digest: &str) -> Self {
        Self {
            kind,
            usage: None,
            cap: None,
            digest: Some(digest.to_string()),
        }
    }
}

/// `Display` and `Debug` for `ArtifactError` both write through this type into the
/// caller's `Formatter`, which avoids building an owned `String` per rendering.
struct ArtifactErrorMessage<'a> {
    kind: &'a ArtifactErrorKind,
    usage: &'a Option<u64>,
    cap: &'a Option<u64>,
    digest: &'a Option<String>,
}

fn artifact_error_message<'a>(
    kind: &'a ArtifactErrorKind,
    usage: &'a Option<u64>,
    cap: &'a Option<u64>,
    digest: &'a Option<String>,
) -> ArtifactErrorMessage<'a> {
    ArtifactErrorMessage {
        kind,
        usage,
        cap,
        digest,
    }
}

impl fmt::Display for ArtifactErrorMessage<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            ArtifactErrorKind::PayloadTooLarge => write!(
                formatter,
                "artifact payload exceeds {MAX_PAYLOAD_BYTES} bytes"
            ),
            ArtifactErrorKind::Capacity => write!(
                formatter,
                "artifact capacity exceeded (usage={}, cap={})",
                self.usage.unwrap_or(0),
                self.cap.unwrap_or(0)
            ),
            ArtifactErrorKind::StorageExhausted => {
                formatter.write_str("artifact storage capacity is exhausted")
            }
            ArtifactErrorKind::IngestionFailClosed => {
                formatter.write_str("artifact ingestion is fail-closed until the store is reopened")
            }
            ArtifactErrorKind::ReAdmissionBlocked => write!(
                formatter,
                "artifact re-admission is blocked for digest {}",
                self.digest.as_deref().unwrap_or("unknown")
            ),
            ArtifactErrorKind::MissingObject => write!(
                formatter,
                "artifact object is missing for digest {}",
                self.digest.as_deref().unwrap_or("unknown")
            ),
            ArtifactErrorKind::CorruptObject => write!(
                formatter,
                "artifact object hash mismatch for digest {}",
                self.digest.as_deref().unwrap_or("unknown")
            ),
            ArtifactErrorKind::ReferenceUnavailable => {
                formatter.write_str("artifact reference is not live")
            }
            ArtifactErrorKind::ReferenceCommit => {
                formatter.write_str("artifact canonical reference commit failed")
            }
            ArtifactErrorKind::AlignmentRebuild => {
                formatter.write_str("artifact deletion could not rebuild the alignment projection")
            }
            ArtifactErrorKind::ReclaimInProgress => {
                formatter.write_str("artifact reclamation is in progress; retry ingestion")
            }
            ArtifactErrorKind::UnredactableSecret => formatter
                .write_str("artifact payload holds a recognized secret that cannot be redacted"),
            ArtifactErrorKind::ScanIncomplete => {
                formatter.write_str("artifact payload could not be fully scanned for secrets")
            }
            ArtifactErrorKind::TextFieldTooLong => write!(
                formatter,
                "artifact text field exceeds {MAX_TEXT_FIELD_BYTES} bytes"
            ),
            ArtifactErrorKind::DetectionLimit => write!(
                formatter,
                "artifact payload exceeds {MAX_PAYLOAD_DETECTIONS} recognized secrets"
            ),
            ArtifactErrorKind::InvalidInput => formatter.write_str("artifact input is invalid"),
            ArtifactErrorKind::PurgeIntent => {
                formatter.write_str("artifact purge intent could not be made durable")
            }
            ArtifactErrorKind::PurgeUnlinkPending => {
                formatter.write_str("artifact purge committed with durable unlink pending")
            }
            ArtifactErrorKind::OperationKeyReused => {
                formatter.write_str("operation key already used with a different request digest")
            }
            ArtifactErrorKind::StorageConstraint => {
                formatter.write_str("artifact reference violates a storage constraint")
            }
            ArtifactErrorKind::ExactBytesRewritten => formatter.write_str(
                "artifact payload holds a recognized secret and exact retention refuses to rewrite it",
            ),
            ArtifactErrorKind::UnsupportedShape => {
                formatter.write_str("artifact payload is not valid UTF-8 text")
            }
            ArtifactErrorKind::DigestCollision => write!(
                formatter,
                "artifact digest {} names stored bytes that differ from the payload",
                self.digest.as_deref().unwrap_or("unknown")
            ),
        }
    }
}

pub use deletion::{
    ARTIFACT_DELETION_SOURCE_KIND, ArtifactDeletionIdentity, ArtifactDeletionKind,
    ArtifactDeletionRequest, ArtifactDeletionResult, BarrierConsumerStatus, DeletionBarrierStatus,
};
#[cfg(feature = "test-support")]
pub use deletion::{ArtifactDeletionFault, ArtifactDeletionHook};
pub(crate) use forget::forgotten_address;
pub use forget::is_forgotten_address;
#[cfg(feature = "test-support")]
pub use gc::ArtifactGcFault;
pub use gc::ArtifactGcResult;
pub use gc::ENDED_ARTIFACTS_BYTES_BOUND;
pub(crate) use gc::ObjectPresence;
pub use ingest::exact_text_refusal;
pub(crate) use ingest::{class_given_by, fold_described_evidence, is_exact_retention};
pub(crate) use read::ArtifactFacts;
#[cfg(feature = "test-support")]
pub(crate) use usage::ReconciliationHook;
pub(crate) use usage::{ArtifactCensus, ArtifactUsage};

impl fmt::Debug for ArtifactError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

/// The artifact tree's two mutable children, opened `NOFOLLOW` below the held
/// store root when the store opens and held for its lifetime.
pub(super) struct ArtifactDirectories {
    pub(super) objects: File,
    pub(super) tmp: File,
}

/// Creates or opens the artifact tree below the held store root and returns the
/// descriptors the store keeps for its lifetime. Every later object and staging
/// path resolves below one of them: a same-UID process that renames `objects`
/// and creates another owner-only directory in its place cannot receive an
/// ingest whose reference commits against the original tree.
/// The device and inode that identify an open directory.
fn directory_identity(directory: &File) -> Result<(u64, u64), StorageError> {
    use std::os::unix::fs::MetadataExt;
    let metadata = directory.metadata().map_err(StorageError::Other)?;
    Ok((metadata.dev(), metadata.ino()))
}

pub(super) fn prepare_layout(root_directory: &File) -> Result<ArtifactDirectories, KernelError> {
    let artifacts = open_or_create_secure_directory(root_directory, "artifacts")
        .map_err(|_| KernelError::Io)?;
    let objects =
        open_or_create_secure_directory(&artifacts, "objects").map_err(|_| KernelError::Io)?;
    let tmp = open_or_create_secure_directory(&artifacts, "tmp").map_err(|_| KernelError::Io)?;
    // Enumerated through the descriptor just opened, like every other walk of the
    // artifact tree, so a same-UID swap of `artifacts` or `tmp` for a symlink
    // cannot redirect the sweep.
    for entry in rfs::Dir::read_from(&tmp).map_err(|_| KernelError::Io)? {
        let entry = entry.map_err(|_| KernelError::Io)?;
        let name = entry.file_name();
        if ingest::is_dot_entry(name) {
            continue;
        }
        let stat = match rfs::statat(&tmp, name, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => stat,
            Err(rustix::io::Errno::NOENT) => continue,
            Err(_) => return Err(KernelError::Io),
        };
        let kind = rfs::FileType::from_raw_mode(stat.st_mode);
        if kind.is_file() || kind.is_symlink() {
            let Ok(name) = name.to_str() else {
                continue;
            };
            crate::durable_fs::durable_unlink(&tmp, name).map_err(|_| KernelError::Io)?;
        }
    }
    Ok(ArtifactDirectories { objects, tmp })
}

impl KernelStore {
    /// Runs `hook` ahead of each later `step` of this store, in place of an earlier hook of that step. An errno it
    /// returns refuses the step.
    #[cfg(feature = "test-support")]
    pub fn on_storage_step_for_test(
        &self,
        step: ArtifactStorageStep,
        hook: impl FnMut() -> Option<i32> + Send + 'static,
    ) {
        self.storage_step_hooks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(step, Box::new(hook));
    }

    #[cfg(feature = "test-support")]
    pub(super) fn storage_step(&self, step: ArtifactStorageStep) -> Result<(), StorageError> {
        use crate::durable_fs::{classify_errno, classify_open};
        let hooks = || {
            let hooks = self.storage_step_hooks.lock();
            hooks.unwrap_or_else(std::sync::PoisonError::into_inner)
        };
        // Out of the map while it runs, so that a hook can use the store.
        let Some(mut hook) = hooks().remove(&step) else {
            return Ok(());
        };
        let errno = hook();
        hooks().entry(step).or_insert(hook);
        let Some(errno) = errno else {
            return Ok(());
        };
        let errno = rustix::io::Errno::from_raw_os_error(errno);
        Err(match step {
            ArtifactStorageStep::TempCreate | ArtifactStorageStep::NewShardOpen => {
                classify_open(errno)
            }
            _ => classify_errno(errno),
        })
    }

    /// The held descriptor for the shard `digest` lives in, opened below the
    /// held `objects` on first use and shared thereafter. `None` when the shard
    /// does not exist and `create` is false; with `create`, the shard is one that
    /// [`Self::shard_directories`] gives. A shard swapped for another
    /// owner-only directory after first use is not consulted again: the bytes
    /// and the reference committed against them stay in the directory this
    /// store holds.
    pub(super) fn shard_directory(
        &self,
        digest: &str,
        create: bool,
    ) -> Result<Option<Arc<File>>, StorageError> {
        if create {
            return Ok(self.shard_directories(&[digest])?.pop());
        }
        let name = &digest[..2];
        let mut shards = self
            .shard_directories
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(shard) = shards.get(name) {
            return Ok(Some(Arc::clone(shard)));
        }
        let shard = match open_secure_directory(&self.objects_directory, name) {
            Err(StorageError::Other(source)) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(None);
            }
            other => Self::hold_shard(&mut shards, name, other?)?,
        };
        self.object_tree_unsynced.store(true, Ordering::Relaxed);
        Ok(Some(shard))
    }

    /// The shard directories of `digests` in order. Every missing shard is created, with the new shards' syncs issued together. The objects directory is synced once, behind the creation or behind the opens of shards this handle did not create, so a reference may commit through each shard returned.
    pub(super) fn shard_directories(
        &self,
        digests: &[&str],
    ) -> Result<Vec<Arc<File>>, StorageError> {
        let mut shards = self
            .shard_directories
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut missing: Vec<&str> = digests
            .iter()
            .map(|digest| &digest[..2])
            .filter(|name| !shards.contains_key(*name))
            .collect();
        missing.sort_unstable();
        missing.dedup();
        let mut absent = Vec::new();
        for name in missing {
            match open_secure_directory(&self.objects_directory, name) {
                Ok(directory) => {
                    Self::hold_shard(&mut shards, name, directory)?;
                    self.object_tree_unsynced.store(true, Ordering::Relaxed);
                }
                Err(StorageError::Other(source))
                    if source.kind() == std::io::ErrorKind::NotFound =>
                {
                    absent.push(name);
                }
                Err(error) => return Err(error),
            }
        }
        if !absent.is_empty() {
            let created = create_secure_directories(
                &self.objects_directory,
                &absent,
                |_rename| {
                    #[cfg(feature = "test-support")]
                    self.storage_step(match _rename {
                        false => ArtifactStorageStep::NewShardOpen,
                        true => ArtifactStorageStep::NewShardRename,
                    })?;
                    Ok(())
                },
                || self.sync_object_tree(),
            )?;
            for (name, directory) in absent.into_iter().zip(created) {
                Self::hold_shard(&mut shards, name, directory)?;
            }
        } else if self.object_tree_unsynced.load(Ordering::Relaxed) {
            self.sync_object_tree()?;
        }
        Ok(digests
            .iter()
            .map(|digest| Arc::clone(&shards[&digest[..2]]))
            .collect())
    }

    fn sync_object_tree(&self) -> Result<(), StorageError> {
        #[cfg(feature = "test-support")]
        self.storage_step(ArtifactStorageStep::ObjectTreeSync)?;
        sync_directory(&self.objects_directory)?;
        self.object_tree_unsynced.store(false, Ordering::Relaxed);
        Ok(())
    }

    /// Caches `directory` as shard `name`.
    fn hold_shard(
        shards: &mut std::collections::BTreeMap<String, Arc<File>>,
        name: &str,
        directory: File,
    ) -> Result<Arc<File>, StorageError> {
        let shard = Arc::new(directory);
        // A shard renamed to another two-character name would be reached here
        // under that name while its objects keep the digests of the name it was
        // created under. The directory this store already holds is the only
        // identity it trusts, so an inode retained under another name is refused
        // rather than opened twice.
        let identity = directory_identity(&shard)?;
        for held in shards.values() {
            if directory_identity(held)? == identity {
                return Err(StorageError::Other(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "shard directory is already held under another name",
                )));
            }
        }
        shards.insert(name.to_string(), Arc::clone(&shard));
        Ok(shard)
    }

    pub(super) fn cas_is_failed(&self) -> bool {
        self.cas_latch.get().is_some()
    }

    /// Latches the store with no recorded cause; a latch already set keeps the cause it holds.
    pub(super) fn latch_cas_failure(&self) {
        let _ = self.cas_latch.set(None);
    }

    /// Whether the artifact store has latched: from the latch (a failed storage call, or a usage count that disagrees
    /// with a walk) until the store is opened again, each new artifact ingest is refused; a stored batch receipt replays.
    pub fn artifact_ingestion_fail_closed(&self) -> bool {
        self.cas_is_failed()
    }

    /// The storage failure that latched the artifact store, where the store's own mapping latched it: the line of this
    /// crate that mapped it (one of two for the steps of a batch ingest, which share two mapping closures) and the system's
    /// words for it. `None` while the store is not latched, and for a latch that no mapped failure set (the latch
    /// sites outside `map_cas_storage_error`); a mapped failure behind such a latch names nothing.
    pub fn artifact_latch_cause(&self) -> Option<&str> {
        self.cas_latch.get().and_then(Option::as_deref)
    }

    #[track_caller]
    pub(super) fn map_cas_storage_error(
        &self,
        error: StorageError,
        non_capacity_kind: ArtifactErrorKind,
    ) -> ArtifactError {
        match error {
            StorageError::Exhausted(_) => ArtifactError::new(ArtifactErrorKind::StorageExhausted),
            StorageError::NoDescriptor(_) => ArtifactError::new(non_capacity_kind),
            StorageError::Other(source) => {
                let at = std::panic::Location::caller();
                self.cas_latch
                    .get_or_init(|| Some(format!("{}:{}: {source}", at.file(), at.line())));
                ArtifactError::new(non_capacity_kind)
            }
        }
    }
}

pub(super) fn read_capped(source: impl std::io::Read) -> std::io::Result<Option<Vec<u8>>> {
    let limit = u64::try_from(MAX_PAYLOAD_BYTES)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut bytes = Vec::new();
    source.take(limit).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_PAYLOAD_BYTES {
        return Ok(None);
    }
    Ok(Some(bytes))
}

/// How `evidence_id` stands against a producer's claim that it is the
/// exact-retained artifact `artifact_digest`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExactEvidence {
    Missing,
    DigestMismatch,
    NotExact,
    Bound,
}

/// Judges `evidence_id` against `artifact_digest` from the live row
/// (`as_of: None`) or the row as it stood at a snapshot. Descriptors and
/// causality records share this rule so the two cannot drift.
pub(crate) fn exact_evidence(
    tx: &rusqlite::Transaction<'_>,
    evidence_id: &str,
    artifact_digest: &str,
    as_of: Option<i64>,
) -> Result<ExactEvidence, KernelError> {
    use crate::CachedSql;
    use rusqlite::OptionalExtension;
    let stored: Option<(String, Vec<u8>)> = match as_of {
        None => tx.query_row_cached(
            "SELECT artifact_digest,redaction_metadata FROM evidence_meta
             WHERE evidence_id=?1 AND invalidated_commit_seq IS NULL",
            [evidence_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ),
        Some(requested) => tx.query_row_cached(
            "SELECT artifact_digest,redaction_metadata FROM evidence_meta
             WHERE evidence_id=?1 AND created_commit_seq<=?2
               AND (invalidated_commit_seq IS NULL OR ?2<invalidated_commit_seq)",
            rusqlite::params![evidence_id, requested],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ),
    }
    .optional()
    .map_err(crate::map_sqlite)?;
    Ok(match stored {
        None => ExactEvidence::Missing,
        Some((digest, _)) if digest != artifact_digest => ExactEvidence::DigestMismatch,
        Some((_, redactions)) if !is_exact_retention(&redactions) => ExactEvidence::NotExact,
        Some(_) => ExactEvidence::Bound,
    })
}

/// Where the object of the artifact `digest` stands, as a row's `artifact_reference` tells it.
fn artifact_reference(digest: &str) -> String {
    format!("objects/{}/{}", &digest[..2], &digest[2..])
}

pub(crate) fn is_artifact_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod error_kind_tests {
    use super::ArtifactErrorKind;

    #[test]
    fn all_names_every_variant_once() {
        for kind in ArtifactErrorKind::ALL {
            // The wildcard-free match forces a new arm, and with it a review
            // of `ALL`, whenever a variant is added.
            match kind {
                ArtifactErrorKind::PayloadTooLarge
                | ArtifactErrorKind::Capacity
                | ArtifactErrorKind::StorageExhausted
                | ArtifactErrorKind::IngestionFailClosed
                | ArtifactErrorKind::ReAdmissionBlocked
                | ArtifactErrorKind::MissingObject
                | ArtifactErrorKind::CorruptObject
                | ArtifactErrorKind::ReferenceUnavailable
                | ArtifactErrorKind::ReferenceCommit
                | ArtifactErrorKind::AlignmentRebuild
                | ArtifactErrorKind::ReclaimInProgress
                | ArtifactErrorKind::UnredactableSecret
                | ArtifactErrorKind::ScanIncomplete
                | ArtifactErrorKind::DetectionLimit
                | ArtifactErrorKind::TextFieldTooLong
                | ArtifactErrorKind::InvalidInput
                | ArtifactErrorKind::OperationKeyReused
                | ArtifactErrorKind::StorageConstraint
                | ArtifactErrorKind::PurgeIntent
                | ArtifactErrorKind::PurgeUnlinkPending
                | ArtifactErrorKind::ExactBytesRewritten
                | ArtifactErrorKind::UnsupportedShape
                | ArtifactErrorKind::DigestCollision => {}
            }
        }
        for (index, kind) in ArtifactErrorKind::ALL.iter().enumerate() {
            assert!(!ArtifactErrorKind::ALL[..index].contains(kind));
        }
    }
}

#[cfg(test)]
mod lattice_tests {
    use super::ProviderEgress;
    use crate::envelope::Sensitivity;

    #[test]
    fn sensitivity_merge_keeps_the_more_restrictive_class() {
        use Sensitivity::{Normal, Secret, Sensitive};
        for (left, right, expected) in [
            (Normal, Normal, Normal),
            (Normal, Sensitive, Sensitive),
            (Normal, Secret, Secret),
            (Sensitive, Normal, Sensitive),
            (Sensitive, Sensitive, Sensitive),
            (Sensitive, Secret, Secret),
            (Secret, Normal, Secret),
            (Secret, Sensitive, Secret),
            (Secret, Secret, Secret),
        ] {
            assert_eq!(left.restrictive(right), expected, "{left:?} + {right:?}");
        }
    }

    #[test]
    fn egress_merge_keeps_the_more_restrictive_class() {
        use ProviderEgress::{LocalOnly, RemoteAllowed};
        for (left, right, expected) in [
            (RemoteAllowed, RemoteAllowed, RemoteAllowed),
            (RemoteAllowed, LocalOnly, LocalOnly),
            (LocalOnly, RemoteAllowed, LocalOnly),
            (LocalOnly, LocalOnly, LocalOnly),
        ] {
            assert_eq!(left.restrictive(right), expected, "{left:?} + {right:?}");
        }
    }

    #[test]
    fn unrecognized_stored_classes_read_back_restrictive() {
        assert_eq!(Sensitivity::from_stored("internal"), Sensitivity::Secret);
        assert_eq!(
            ProviderEgress::from_stored("internal"),
            ProviderEgress::LocalOnly
        );
    }
}
