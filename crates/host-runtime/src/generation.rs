//! The store content-addresses generations and atomically selects one current profile.
//!
//! The store uses `${dataDir}/eidnara/lifecycle/` for its persisted state.
//!
//! ```text
//! lifecycle/
//!   generations/<payload-manifest-digest>/   staged payload files + manifest.json
//!   generations/tmp-<random>/                incomplete staging temps, and generations whose removal was cut
//!   current-profile.json                     {"schema":1,"current":"<digest>"}
//! ```
//!
//! The generation name is the SHA-256 digest of canonical manifest bytes.
//! The manifest commits the target tuple and the U8 release-contract digest.
//! The manifest commits the U9 input-lock digest and every file's path, mode, size, and hash.
//! Callers must hold `transaction.lock` before mutating the store.
//! This module validates persisted bytes but does not serialize mutations.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rustix::fd::OwnedFd;
use rustix::fs::{AtFlags, Mode, OFlags, fsync, mkdirat, openat, renameat, unlinkat};
use sha2::Digest;

use crate::file_mode::raw_mode;
use crate::instance::{
    InstanceError, S_IFDIR, S_IFLNK, S_IFMT, S_IFREG, flock_exclusive_bounded, hex, io_err,
    is_safe_ancestor, is_secure_regular, mode_bits, open_secure_dir_existing, owner_uid,
    read_all_fd, repair_owner_access, secure_runtime_dir,
};
use crate::lifecycle::{LifecycleTransactionLock, is_canonical_payload_digest, lifecycle_dir_path};
use crate::store_fs::{
    HARDENED_DIR_FLAGS, MAX_PATH_COMPONENTS, hash_copy, hash_copy_from, is_stale_mtime,
    is_temp_name, open_created_dir, open_or_create_parents, open_rel_nofollow,
    path_names_descriptor, read_dir_names, read_dir_names_partitioned, rename_no_replace,
    same_snapshot,
};

pub const GENERATIONS_DIR_NAME: &str = "generations";

pub const CURRENT_PROFILE_NAME: &str = "current-profile.json";
pub const SEARCH_PROFILE_NAME: &str = "search-profile.json";
pub const VECTOR_PROFILE_NAME: &str = "vector-profile.json";
/// The manifest target of a generation the vector selector may name: a composition that lists its members in [`MEMBERS_FILE_NAME`]; `select_vector` refuses any other.
pub const VECTOR_SELECTION_TARGET: &str = "vector-composition";
/// A manifest-listed file naming the digests a generation requires retained while it is selected; an owner selector that names such a generation protects every member.
pub const MEMBERS_FILE_NAME: &str = "members.json";

/// Selectors a daemon component owns. Each names one generation the store must retain, and each is quarantined on its own when its schema is unknown.
const OWNER_PROFILE_NAMES: [&str; 2] = [SEARCH_PROFILE_NAME, VECTOR_PROFILE_NAME];

/// One step of a selector replacement, reported in execution order: the temp write and its sync, the rename over the selector, and the lifecycle root's sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileEvent {
    /// Before the selector temp is created and written.
    BeforeTempWrite,
    /// After the selector temp was written and before its `fsync`.
    BeforeTempSync,
    /// After the selector temp's `fsync` returned.
    AfterTempSync,
    BeforeRename,
    AfterRename,
    BeforeDirectorySync,
    AfterDirectorySync,
}

/// One step of [`GenerationStore::stage_observed`], reported to its observer in execution order. Paths are relative to the staged generation root.
///
/// A `Before*` event fires before its operation runs and an `After*` event fires after it returned; an observer error at a `Before*` event stands in for that operation failing, and at an `After*` event for a failure reported after it completed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageEvent {
    /// Before the source for this manifest path is opened and copied.
    BeforeCopy(String),
    /// After every byte of this manifest path was copied; the copy is unsynced until its group's sync.
    AfterCopy(String),
    /// Before `manifest.json` is created and written.
    BeforeManifestWrite,
    /// After `manifest.json` was written; it is unsynced until the last group's sync.
    AfterManifestWrite,
    /// Before one group of copied files is fsynced together. The value is the group's index: groups hold up to eight outputs in copy order, and the last group ends with `manifest.json`.
    BeforeFileSyncs(usize),
    /// After every `fsync` in the group returned.
    AfterFileSyncs(usize),
    /// Before a nested staged directory's `fsync`; directories sync deepest first.
    BeforeDirectorySync(String),
    AfterDirectorySync(String),
    /// Before the staging temp root's `fsync`.
    BeforeRootSync,
    AfterRootSync,
    /// Before the temp is renamed to its digest name.
    BeforeRename,
    /// After the rename returned and published the digest name.
    AfterRename,
    /// Before the repair path atomically exchanges a corrupt, unprotected occupant of the digest name with the temp.
    BeforeExchange,
    /// After the exchange returned: the digest name holds the temp's content and the temp name holds the former occupant.
    AfterExchange,
    /// Before a `fsync` of the generations directory.
    BeforeGenerationsSync,
    AfterGenerationsSync,
}

/// The observer [`GenerationStore::stage_observed`] reports each [`StageEvent`] to; an `Err` cuts staging at that event.
pub type StageObserver<'a> = dyn FnMut(StageEvent) -> Result<(), rustix::io::Errno> + 'a;

/// Classifies a failed syscall's errno: `ENOSPC` and `EDQUOT` are storage exhaustion, any other errno is a payload fault carrying `detail`.
///
/// The syscall's errno is the quota signal because `statvfs` reports filesystem free blocks, not the caller's remaining quota.
fn classify_errno(errno: rustix::io::Errno, detail: &'static str) -> GenerationError {
    match errno {
        rustix::io::Errno::NOSPC | rustix::io::Errno::DQUOT => GenerationError::InsufficientStorage,
        _ => invalid(detail),
    }
}

/// Runs the stage observer at `event` and classifies its errno with [`classify_errno`], the classifier the store's write, sync, and rename sites use.
fn observe(observer: &mut StageObserver<'_>, event: StageEvent) -> Result<(), GenerationError> {
    observer(event).map_err(|e| classify_errno(e, "staging step failed"))
}

/// The `files` array excludes `manifest.json` because its bytes produce the generation digest.
pub const GENERATION_MANIFEST_NAME: &str = "manifest.json";

const CHECKS_DIR_NAME: &str = "generation-checks";
const MAX_CHECK_BYTES: usize = 128;
pub const DEFERRED_MODEL: &str = "payload/model/gte-modernbert-base-f32/model.onnx";
pub const DEFERRED_ORT: &str = "payload/ort/libonnxruntime.so";
pub const EMBEDDING_BUNDLE: &str = "payload/model/gte-modernbert-base-f32/manifest.json";

/// Staging temps are `tmp-` followed by exactly 16 lowercase hex digits; `prune` removes only
/// that exact shape, so a foreign name that merely starts with `tmp-` survives.
pub const STAGING_TEMP_PREFIX: &str = "tmp-";

/// The random name of a staging temp draws 8 random bytes, so it carries 16 hex digits.
const STAGING_TEMP_HEX_LEN: usize = 16;

/// `prune` reclaims a leftover profile temp only once it is older than this.
pub const STALE_PROFILE_TEMP_AFTER: Duration = crate::store_fs::STALE_TEMP_AFTER;

const PROFILE_TEMP_PREFIX: &str = ".current-profile.json.";
const PROFILE_TEMP_SUFFIX: &str = ".tmp";

fn is_staging_temp_name(name: &str) -> bool {
    is_temp_name(name, STAGING_TEMP_PREFIX, STAGING_TEMP_HEX_LEN)
}

fn is_profile_temp_name(name: &str) -> bool {
    name.strip_suffix(PROFILE_TEMP_SUFFIX)
        .is_some_and(|stem| is_temp_name(stem, PROFILE_TEMP_PREFIX, STAGING_TEMP_HEX_LEN))
}

/// Manifest and lifecycle-evidence readers each cap input at 1 MiB.
pub const MAX_MANIFEST_BYTES: usize = 1024 * 1024;

/// Heap bytes [`GenerationStore::validate`] and [`ValidatedGeneration::open_verified_file`] hold while they hash one file; the buffer is released before they return.
pub const FILE_HASH_BUFFER_BYTES: usize = crate::store_fs::HASH_BUFFER_BYTES;

/// Holds the exclusive lock on a store's directory of generations, by which [`GenerationStore::holds_live_staging`] knows
/// that somebody writes here. It is given back by the unlock and not by a close: a process that is forked meanwhile has
/// the descriptor too until its `exec`.
struct Writing<'a>(&'a OwnedFd);

impl Drop for Writing<'_> {
    fn drop(&mut self) {
        let _ = rustix::fs::flock(self.0, rustix::fs::FlockOperation::Unlock);
    }
}

/// Capacity preflight reserves 1 MiB for metadata that coexists until rename.
const CAPACITY_FIXED_OVERHEAD_BYTES: u64 = 1024 * 1024;

/// Capacity preflight reserves `max(256 MiB, ceil(required * 10%))`.
const CAPACITY_RESERVE_FLOOR_BYTES: u64 = 256 * 1024 * 1024;

/// Each `GenerationError` variant maps to exactly one closed v1 reason.
/// Callers must not derive externally visible classifications finer than the bounded static detail.
#[derive(Debug)]
pub enum GenerationError {
    /// `InsufficientStorage` leaves trusted selectors unchanged and removes the owned temp after preflight failure or post-preflight `ENOSPC`.
    ///
    /// Exception: when the failure is the `fsync` after `replace_profile_at`'s rename, the selector
    /// has been renamed but its durability is unproven. Retrying re-promotes the same digest.
    InsufficientStorage,
    /// `NativePayloadInvalid` leaves `current` unchanged and selects no other generation after validation, staging-identity, exchange-repair, or checked-arithmetic failure.
    ///
    /// Exception: a post-rename `fsync` failure in `replace_profile_at`, `promote_temp` or `rename_to_temp` reports
    /// this variant after the namespace change; the renamed entry's durability is unproven.
    NativePayloadInvalid {
        detail: &'static str,
    },
    /// The file of a payload, or the record that selects one, at this path has this many names. A write under another one
    /// changes the file, and a new install leaves that name as it is, so this is no invalid payload.
    OtherNames(PathBuf, u64),
    /// `UnsupportedStateSchema` preserves and quarantines a profile or manifest with an unknown schema, then aborts the requested mutation or selection.
    UnsupportedStateSchema,
    Instance(InstanceError),
}

impl std::fmt::Display for GenerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InsufficientStorage => write!(f, "insufficient storage for staging"),
            Self::NativePayloadInvalid { detail } => {
                write!(f, "native payload invalid: {detail}")
            }
            Self::OtherNames(path, names) => {
                write!(f, "{} has {names} names and must have one", path.display())
            }
            Self::UnsupportedStateSchema => write!(f, "unsupported persisted state schema"),
            Self::Instance(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for GenerationError {}

impl From<InstanceError> for GenerationError {
    fn from(err: InstanceError) -> Self {
        Self::Instance(err)
    }
}

fn invalid(detail: &'static str) -> GenerationError {
    GenerationError::NativePayloadInvalid { detail }
}

/// The helper preserves storage-exhaustion classification for `fsync` failures.
///
/// Delayed-allocation filesystems can report exhaustion from `fsync` because they assign blocks at writeback rather than from `write`.
fn fsync_preserving_storage<Fd: rustix::fd::AsFd>(
    fd: Fd,
    detail: &'static str,
) -> Result<(), GenerationError> {
    fsync(fd).map_err(|e| classify_errno(e, detail))
}

/// `GenerationManifest::files` paths are relative, contain no parent segments, and are unique and sorted in canonical encoding.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestFile {
    pub path: String,
    pub mode: u32,
    pub size: u64,
    pub sha256: String,
}

/// `GenerationManifest` serializes fields in declaration order.
/// The `inputs_lock_sha256` a debug launcher records for a payload staged without a manifest
/// digest; such a generation cites no production inputs lock.
pub const UNQUALIFIED_INPUTS_LOCK_SHA256: &str = "unqualified-dev-inputs";

/// `files` is sorted by path, making the encoding deterministic.
/// `GenerationManifest`'s SHA-256 names the generation.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationManifest {
    pub schema: u32,
    pub target: String,
    pub release_contract_sha256: String,
    pub inputs_lock_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_payload_manifest_sha256: Option<String>,
    pub files: Vec<ManifestFile>,
}

impl GenerationManifest {
    /// The manifest that staging `sources` under `meta` would write, by the size and the hash that each source names;
    /// `None` where one names none. No source is opened, so this says nothing of what the sources hold.
    pub fn expected(meta: &StageMeta, sources: &[SourceSpec]) -> Option<Self> {
        let files = sources.iter().map(|spec| {
            Some(ManifestFile {
                path: spec.rel_path.clone(),
                mode: spec.staged_mode(),
                size: spec.expected_size?,
                sha256: spec.expected_sha256.clone()?,
            })
        });
        Some(Self::from_files(meta, files.collect::<Option<_>>()?))
    }

    pub fn from_files(meta: &StageMeta, mut files: Vec<ManifestFile>) -> Self {
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Self {
            schema: 1,
            target: meta.target.clone(),
            release_contract_sha256: meta.release_contract_sha256.clone(),
            inputs_lock_sha256: meta.inputs_lock_sha256.clone(),
            source_payload_manifest_sha256: Some(meta.source_payload_manifest_sha256.clone()),
            files,
        }
    }

    pub fn canonical_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("manifest serialization cannot fail")
    }

    pub fn digest(&self) -> String {
        hex(&sha2::Sha256::digest(self.canonical_bytes()))
    }
}

enum SchemaDecode<T> {
    Valid(T),
    UnknownSchema,
    Malformed,
}

fn decode_with_schema<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> SchemaDecode<T> {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return SchemaDecode::Malformed;
    };
    match value.get("schema").and_then(serde_json::Value::as_u64) {
        Some(1) => {}
        Some(_) => return SchemaDecode::UnknownSchema,
        None => return SchemaDecode::Malformed,
    }
    match serde_json::from_value::<T>(value) {
        Ok(decoded) => SchemaDecode::Valid(decoded),
        Err(_) => SchemaDecode::Malformed,
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct WireProfile {
    schema: u32,
    current: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CurrentProfile {
    Absent,
    Current(String),
    /// Unknown persisted schemas are preserved byte-for-byte, cannot be selected, and block mutations until their references are known.
    Quarantined,
}

/// Staging consumes each source through a no-follow descriptor and verifies metadata before and after copying.
/// Staging always creates an independent, owner-only, single-link copy.
#[derive(Debug, Clone)]
pub struct SourceSpec {
    /// The destination path is relative to the generation.
    pub rel_path: String,
    pub source: PathBuf,
    pub executable: bool,
    /// `expected_size` is present only for production package sources.
    pub expected_size: Option<u64>,
    /// `expected_sha256` is an optional release-manifest SHA-256 for production package sources.
    pub expected_sha256: Option<String>,
}

impl SourceSpec {
    /// The mode of the staged copy, which its manifest entry records.
    fn staged_mode(&self) -> u32 {
        if self.executable { 0o700 } else { 0o600 }
    }
}

/// `StageMeta` stores non-file identity inputs committed by the staged manifest.
#[derive(Debug, Clone)]
pub struct StageMeta {
    pub target: String,
    pub release_contract_sha256: String,
    pub inputs_lock_sha256: String,
    pub source_payload_manifest_sha256: String,
}

/// The retained directory descriptor pins the validated tree against pathname replacement.
/// `manifest` contains the exact decoded canonical content.
pub struct ValidatedGeneration {
    pub digest: String,
    pub manifest: GenerationManifest,
    dir: OwnedFd,
    full_check: bool,
    /// The descriptors [`GenerationStore::validate_streaming`] opened, one slot per manifest file in manifest order; empty after [`GenerationStore::validate`].
    retained: Vec<Retained>,
}

/// A descriptor validation opened; `streamed` while its hash is left to a [`StreamedFile`].
struct Retained {
    fd: Option<OwnedFd>,
    streamed: bool,
}

/// Heap bytes a generation from [`GenerationStore::validate_streaming`] holds per manifest file for its retained descriptors.
pub const RETAINED_FILE_BYTES: usize = size_of::<Retained>();

/// A generation [`GenerationStore::validate_streaming`] validated except the hashes of its streamed files. [`Self::finish`] checks those hashes and is the only way to the [`ValidatedGeneration`].
pub struct PendingGeneration {
    generation: ValidatedGeneration,
}

/// A streamed file read once from its start; every byte read is hashed, and [`PendingGeneration::finish`] hashes the rest and checks the whole against the manifest.
pub struct StreamedFile {
    fd: OwnedFd,
    index: usize,
    hasher: sha2::Sha256,
    read: u64,
    size: u64,
}

impl StreamedFile {
    /// Fills `into` with the file's next bytes.
    ///
    /// # Errors
    ///
    /// A read failure, or a file that ends before `into` is full.
    pub fn read_exact(&mut self, mut into: &mut [u8]) -> std::io::Result<()> {
        while !into.is_empty() {
            let count = match rustix::io::read(&self.fd, &mut *into) {
                Err(rustix::io::Errno::INTR) => continue,
                result => result?,
            };
            if count == 0 {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            self.hasher.update(&into[..count]);
            self.read += count as u64;
            into = &mut into[count..];
        }
        Ok(())
    }

    /// The manifest-declared size the file was checked against.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The bytes from the current offset to the manifest size.
    ///
    /// # Errors
    ///
    /// A read failure, or a file shorter than its manifest size.
    pub fn read_rest(&mut self) -> Result<Vec<u8>, GenerationError> {
        let rest = usize::try_from(self.size.saturating_sub(self.read))
            .map_err(|_| invalid("file too large to read"))?;
        let mut bytes = vec![0u8; rest];
        self.read_exact(&mut bytes)
            .map_err(|_| invalid("verified file read failed"))?;
        Ok(bytes)
    }
}

impl PendingGeneration {
    pub fn manifest(&self) -> &GenerationManifest {
        &self.generation.manifest
    }

    /// The stream of streamed `rel_path`, from its start. Each stream is taken once.
    pub fn stream(&mut self, rel_path: &str) -> Result<StreamedFile, GenerationError> {
        let generation = &mut self.generation;
        let index = generation
            .manifest
            .files
            .iter()
            .position(|file| file.path == rel_path)
            .ok_or_else(|| invalid("file is not named by the manifest"))?;
        let slot = &mut generation.retained[index];
        let fd = slot
            .fd
            .take_if(|_| slot.streamed)
            .ok_or_else(|| invalid("file is not streamed or its stream was taken"))?;
        Ok(StreamedFile {
            fd,
            index,
            hasher: sha2::Sha256::new(),
            read: 0,
            size: generation.manifest.files[index].size,
        })
    }

    /// Hashes the bytes each stream has not read and every streamed file no stream was taken for, then checks each streamed file's size and hash against the manifest. The descriptors return to the generation rewound, for [`ValidatedGeneration::take_verified_file`].
    ///
    /// # Errors
    ///
    /// A streamed file whose bytes diverge from the manifest, or whose stream was taken and not returned.
    pub fn finish(
        mut self,
        streams: impl IntoIterator<Item = StreamedFile>,
    ) -> Result<ValidatedGeneration, GenerationError> {
        let generation = &mut self.generation;
        for stream in streams {
            settle(
                generation,
                stream.index,
                stream.fd,
                stream.hasher,
                stream.read,
            )?;
        }
        for index in 0..generation.retained.len() {
            let slot = &mut generation.retained[index];
            if let Some(fd) = slot.fd.take_if(|_| slot.streamed) {
                settle(generation, index, fd, sha2::Sha256::new(), 0)?;
            }
        }
        if generation.retained.iter().any(|slot| slot.streamed) {
            return Err(invalid("file stream taken and not returned"));
        }
        Ok(self.generation)
    }
}

/// Hashes streamed file `index` from `fd`'s offset, continuing `hasher` past the `read` bytes before it, checks the whole against the manifest, and retains the rewound descriptor as hashed.
fn settle(
    generation: &mut ValidatedGeneration,
    index: usize,
    fd: OwnedFd,
    hasher: sha2::Sha256,
    read: u64,
) -> Result<(), GenerationError> {
    let entry = &generation.manifest.files[index];
    let (total, sha256) = hash_copy_from(&fd, None, entry.size, hasher, read).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            invalid("file grew past its manifest size")
        } else {
            invalid("file read failed")
        }
    })?;
    if total != entry.size || sha256 != entry.sha256 {
        return Err(invalid("file hash diverges from the manifest"));
    }
    rustix::fs::seek(&fd, rustix::fs::SeekFrom::Start(0))
        .map_err(|_| invalid("file rewind after verification failed"))?;
    generation.retained[index] = Retained {
        fd: Some(fd),
        streamed: false,
    };
    Ok(())
}

/// The wire shape of [`MEMBERS_FILE_NAME`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireMembers {
    pub schema: u32,
    pub members: Vec<String>,
}

/// The members a manifest-listed members file names, after the file is rehashed against its entry; empty when the manifest lists none.
fn read_members(
    dir: &OwnedFd,
    manifest: &GenerationManifest,
) -> Result<Vec<String>, GenerationError> {
    let Some(entry) = manifest
        .files
        .iter()
        .find(|file| file.path == MEMBERS_FILE_NAME)
    else {
        return Ok(Vec::new());
    };
    if entry.size > MAX_MANIFEST_BYTES as u64 {
        return Err(invalid("members file exceeds size limit"));
    }
    let fd =
        open_rel_file(dir, MEMBERS_FILE_NAME).ok_or_else(|| invalid("members file missing"))?;
    verify_file_against_entry(&fd, entry)?;
    let bytes = read_all_fd(&fd, MAX_MANIFEST_BYTES).map_err(|_| invalid("members read failed"))?;
    match decode_with_schema::<WireMembers>(&bytes) {
        SchemaDecode::Valid(members) => {
            if members
                .members
                .iter()
                .any(|digest| !is_canonical_payload_digest(digest))
            {
                return Err(invalid("members name a noncanonical digest"));
            }
            let mut distinct = BTreeSet::new();
            if !members.members.iter().all(|digest| distinct.insert(digest)) {
                return Err(invalid("members repeat a digest"));
            }
            Ok(members.members)
        }
        SchemaDecode::UnknownSchema => Err(GenerationError::UnsupportedStateSchema),
        SchemaDecode::Malformed => Err(invalid("members file is corrupt")),
    }
}

/// A shared lock pins the directory; `prune` and `discard_unselected` skip directories they cannot
/// exclusively lock.
fn pin_dir(dir: &OwnedFd) -> Result<(), GenerationError> {
    rustix::fs::flock(dir, rustix::fs::FlockOperation::NonBlockingLockShared)
        .map_err(|_| invalid("generation is being reclaimed"))
}

/// The retained descriptor holds the shared lock. `manifest` is decoded canonical content; the
/// files it lists are unhashed until [`GenerationStore::validate`] runs.
pub struct PinnedGeneration {
    pub digest: String,
    pub manifest: GenerationManifest,
    dir: OwnedFd,
}

impl PinnedGeneration {
    /// Returns the members file's digests verified against the manifest entry; returns an empty vector when the manifest lists no members file.
    ///
    /// # Errors
    ///
    /// A members file the manifest names but that fails its hash, has an unknown schema, or names a noncanonical digest.
    pub fn members(&self) -> Result<Vec<String>, GenerationError> {
        read_members(&self.dir, &self.manifest)
    }
}

impl ValidatedGeneration {
    /// Whether `validate` ran for this startup, rather than reusing a recorded check.
    pub fn has_full_start_check(&self) -> bool {
        self.full_check
    }

    /// The digests this generation requires retained, read through the retained descriptor; empty when the manifest lists no members file.
    ///
    /// # Errors
    ///
    /// A members file the manifest names but that fails its hash, exceeds the metadata size limit, has an unknown schema, names a noncanonical digest, or repeats a digest.
    pub fn members(&self) -> Result<Vec<String>, GenerationError> {
        read_members(&self.dir, &self.manifest)
    }

    pub fn pin(&self) -> Result<(), GenerationError> {
        pin_dir(&self.dir)
    }

    /// In-process loaders may use the descriptor-rooted path only while `ValidatedGeneration` remains alive.
    ///
    /// The retained descriptor pins the validated directory inode against pathname replacement.
    /// The retained descriptor does not re-prove file contents on later opens; same-UID writers
    /// can modify owner-writable retained files in place after validation. Loaders that resolve
    /// imports by pathname cannot rehash every opened file; callers needing content proof use
    /// [`Self::open_verified_file`].
    ///
    /// `descriptor_root_path` supports directory traversal only on Linux.
    pub fn descriptor_root_path(&self) -> PathBuf {
        crate::harness_closure::descriptor_path(self.dir.as_raw_fd())
    }

    /// Returns file bytes only when their length equals the manifest entry size.
    pub fn read_verified_file(&self, rel_path: &str) -> Result<Vec<u8>, GenerationError> {
        let fd = self.open_verified_file(rel_path)?;
        let size = self
            .manifest
            .files
            .iter()
            .find(|file| file.path == rel_path)
            .map_or(0, |file| file.size);
        let cap = usize::try_from(size).map_err(|_| invalid("file too large to read"))?;
        let mut bytes = Vec::with_capacity(cap);
        // One byte of slack distinguishes a file that grew after verification from one that matched.
        let mut reader = std::io::Read::take(std::fs::File::from(fd), size.saturating_add(1));
        std::io::Read::read_to_end(&mut reader, &mut bytes)
            .map_err(|_| invalid("verified file read failed"))?;
        if bytes.len() != cap {
            return Err(invalid("file size diverges from the manifest"));
        }
        Ok(bytes)
    }

    /// The descriptor [`GenerationStore::validate_streaming`] hashed for `rel_path`, rewound, with its shape checked again; its bytes are not hashed a second time. Each descriptor is taken once.
    ///
    /// # Errors
    ///
    /// A path the generation retains no descriptor for, a descriptor already taken, or a shape that diverges from the manifest.
    pub fn take_verified_file(&mut self, rel_path: &str) -> Result<OwnedFd, GenerationError> {
        let index = self
            .manifest
            .files
            .iter()
            .position(|file| file.path == rel_path)
            .ok_or_else(|| invalid("file is not named by the manifest"))?;
        let fd = self
            .retained
            .get_mut(index)
            .and_then(|slot| slot.fd.take_if(|_| !slot.streamed))
            .ok_or_else(|| invalid("file descriptor is not retained"))?;
        check_file_shape(&fd, &self.manifest.files[index])?;
        Ok(fd)
    }

    /// `open_verified_file` opens a manifest-listed file through the retained directory descriptor and rechecks its shape and hash.
    pub fn open_verified_file(&self, rel_path: &str) -> Result<OwnedFd, GenerationError> {
        let entry = self
            .manifest
            .files
            .iter()
            .find(|file| file.path == rel_path)
            .ok_or_else(|| invalid("file is not named by the manifest"))?;
        let fd = open_rel_file(&self.dir, rel_path).ok_or_else(|| invalid("file missing"))?;
        verify_file_against_entry(&fd, entry)?;
        Ok(fd)
    }
}

fn allocation_rounded(size: u64) -> Option<u64> {
    const BLOCK: u64 = 4096;
    size.checked_add(BLOCK - 1).map(|n| (n / BLOCK) * BLOCK)
}

/// The R46 check uses checked arithmetic and requires `available >= required + max(256 MiB, ceil(required * 10%))`.
pub fn capacity_satisfied(available: u64, required: u64) -> Option<bool> {
    let tenth = required.div_ceil(10);
    let reserve = tenth.max(CAPACITY_RESERVE_FLOOR_BYTES);
    let needed = required.checked_add(reserve)?;
    Some(available >= needed)
}

/// `None` means overflow or an impossible manifest size.
pub fn required_stage_bytes(sizes: &[u64]) -> Option<u64> {
    let mut total = CAPACITY_FIXED_OVERHEAD_BYTES;
    for size in sizes {
        total = total.checked_add(allocation_rounded(*size)?)?;
    }
    Some(total)
}

/// `None` means absent; hostile shapes surface as `None` too and fail the caller's stricter checks.
fn open_rel_file(dir: &OwnedFd, rel: &str) -> Option<OwnedFd> {
    open_rel_nofollow(dir, rel, false).ok()
}

fn verify_file_against_entry(fd: &OwnedFd, entry: &ManifestFile) -> Result<(), GenerationError> {
    check_file_shape(fd, entry)?;
    let (total, sha256) = hash_copy(fd, None, entry.size).map_err(|e| {
        if e.kind() == std::io::ErrorKind::InvalidData {
            invalid("file grew past its manifest size")
        } else {
            invalid("file read failed")
        }
    })?;
    if total != entry.size || sha256 != entry.sha256 {
        return Err(invalid("file hash diverges from the manifest"));
    }
    // The hash advanced `fd`'s offset, so rewind before returning it to callers.
    rustix::fs::seek(fd, rustix::fs::SeekFrom::Start(0))
        .map_err(|_| invalid("file rewind after verification failed"))?;
    Ok(())
}

/// Refuses a file of this user that has more than one name. One that has none any more is left to the caller's checks.
#[allow(clippy::unnecessary_cast)]
fn refuse_other_names(fd: &OwnedFd, stat: &rustix::fs::Stat) -> Result<(), GenerationError> {
    let is_own_file = mode_bits(stat) & S_IFMT == S_IFREG && stat.st_uid == owner_uid();
    if !is_own_file || stat.st_nlink <= 1 {
        return Ok(());
    }
    let opened = crate::harness_closure::descriptor_path(fd.as_raw_fd());
    let path = std::fs::read_link(opened).unwrap_or_default();
    Err(GenerationError::OtherNames(path, stat.st_nlink as u64))
}

/// Checks type, owner, link count, mode, and size against `entry`; the bytes are not read.
fn check_file_shape(fd: &OwnedFd, entry: &ManifestFile) -> Result<(), GenerationError> {
    // The stager emits only `0o600` and `0o700`; a set-ID or sticky bit in a manifest names
    // permission semantics no generation can legitimately carry.
    if entry.mode & !0o777 != 0 {
        return Err(invalid("manifest mode carries special permission bits"));
    }
    let stat = rustix::fs::fstat(fd).map_err(|_| invalid("file stat failed"))?;
    let mode = mode_bits(&stat);
    if (mode & S_IFMT) != S_IFREG {
        return Err(invalid("file is not a regular file"));
    }
    refuse_other_names(fd, &stat)?;
    if stat.st_uid != owner_uid() || stat.st_nlink != 1 || (mode & 0o077) != 0 {
        return Err(invalid("file is not owner-only single-link"));
    }
    // Masking with `0o7777` keeps set-ID and sticky bits in the comparison, so a retained file
    // that gained one diverges from its manifest mode.
    if (mode & 0o7777) != entry.mode {
        return Err(invalid("file mode diverges from the manifest"));
    }
    if stat.st_size as u64 != entry.size {
        return Err(invalid("file size diverges from the manifest"));
    }
    Ok(())
}

pub struct GenerationStore {
    root: PathBuf,
    root_fd: OwnedFd,
    generations_fd: OwnedFd,
}

impl std::fmt::Debug for GenerationStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GenerationStore")
            .field("root", &self.root)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct PruneReport {
    pub removed_generations: usize,
    pub removed_temps: usize,
    pub removed_profile_temps: usize,
    pub quarantined: usize,
    /// Generations this pass would have removed but for a reader's shared lock; a pinned generation that is also protected is not counted, since protection alone keeps it.
    pub retained_pinned: usize,
    /// Manifest-declared bytes of those generations: what this pass could not reclaim because readers hold it.
    pub retained_bytes: u64,
}

impl GenerationStore {
    /// version-neutral `transaction.lock`.
    pub fn open(data_dir_override: Option<&Path>) -> Result<Self, GenerationError> {
        let root = lifecycle_dir_path(data_dir_override)?;
        // `mkdir` can traverse a symlinked intermediate after `EEXIST`, allowing mutations outside the data root.
        let root_fd = secure_runtime_dir(&root)?;
        validate_lifecycle_root_fd(&root_fd, &root)?;
        let created = match mkdirat(&root_fd, GENERATIONS_DIR_NAME, Mode::from_raw_mode(0o700)) {
            Ok(()) => true,
            Err(rustix::io::Errno::EXIST) => false,
            Err(e) => return Err(io_err("mkdir_generations", &root, e).into()),
        };
        // Because umask can clear owner bits, restore the requested mode before opening a newly created directory; never chmod an existing path.
        if created {
            open_created_dir(&root_fd, GENERATIONS_DIR_NAME)
                .map_err(|e| io_err("chmod_generations", &root, e))?;
            // The parent's fsync makes the new entry durable; later store fsyncs cover only its contents.
            fsync(&root_fd).map_err(|e| io_err("fsync_lifecycle_root", &root, e))?;
        }
        let generations_fd = open_or_repair_child_dir(&root_fd, GENERATIONS_DIR_NAME)
            .map_err(|e| io_err("repair_generations", &root, e))?
            .ok_or_else(|| invalid("generations directory failed security checks"))?;
        Ok(Self {
            root,
            root_fd,
            generations_fd,
        })
    }

    /// `Ok(None)` only when a store component is missing.
    /// Existing roots must satisfy the same ownership and ancestor checks as [`Self::open`].
    /// An insecure existing root returns an error rather than being silently accepted.
    ///
    pub fn open_probe(data_dir_override: Option<&Path>) -> Result<Option<Self>, GenerationError> {
        let root = lifecycle_dir_path(data_dir_override)?;
        let Some(root_fd) = open_secure_dir_existing(&root)? else {
            // A missing store has no staged generation and is not a trust failure.
            return Ok(None);
        };
        validate_lifecycle_root_fd(&root_fd, &root)?;
        let Some(generations_fd) = open_child_dir_existing(
            &root_fd,
            GENERATIONS_DIR_NAME,
            "generations directory failed security checks",
        )?
        else {
            return Ok(None);
        };
        Ok(Some(Self {
            root,
            root_fd,
            generations_fd,
        }))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn read_current(&self) -> Result<CurrentProfile, GenerationError> {
        self.read_profile(CURRENT_PROFILE_NAME)
    }

    pub fn read_search_current(&self) -> Result<CurrentProfile, GenerationError> {
        self.read_profile(SEARCH_PROFILE_NAME)
    }

    pub fn read_vector_current(&self) -> Result<CurrentProfile, GenerationError> {
        self.read_profile(VECTOR_PROFILE_NAME)
    }

    /// The digest every owner selector names, plus every member such a generation requires retained, plus how many owner selectors are quarantined.
    /// A selected generation whose manifest or members file cannot be read has unknown members, so its selector counts as quarantined: its own digest stays protected and no generation is reclaimed.
    fn owner_selections(&self) -> Result<(BTreeSet<String>, usize), GenerationError> {
        let mut selected = BTreeSet::new();
        let mut quarantined = 0;
        for name in OWNER_PROFILE_NAMES {
            match self.read_profile(name)? {
                CurrentProfile::Current(digest) => {
                    match self.members_of(&digest) {
                        Ok(members) => selected.extend(members),
                        Err(_) => quarantined += 1,
                    }
                    selected.insert(digest);
                }
                CurrentProfile::Quarantined => quarantined += 1,
                CurrentProfile::Absent => {}
            }
        }
        Ok((selected, quarantined))
    }

    /// The members `digest` requires retained, from its manifest and members file alone; the other listed files are not opened.
    fn members_of(&self, digest: &str) -> Result<Vec<String>, GenerationError> {
        let (dir, manifest) = self.open_manifest(digest)?;
        read_members(&dir, &manifest)
    }

    /// Members named by any complete generation in `digests`, so a member is never reclaimed before every record that names it is; a record of unknown schema may name members this build cannot read, so it counts as quarantined.
    /// A record whose members cannot be read is also quarantined when it is retained anyway: a reader pins it, or its manifest carries an unknown schema behind a directory mode this build rejects.
    fn named_members(&self, digests: &[String]) -> (BTreeSet<String>, bool) {
        let mut members = BTreeSet::new();
        let mut quarantined = false;
        for digest in digests {
            match self.members_of(digest) {
                Ok(found) => members.extend(found),
                Err(GenerationError::UnsupportedStateSchema) => quarantined = true,
                Err(_) => {
                    let pinned = matches!(
                        lock_for_reclamation(&self.generations_fd, digest),
                        Err(Reclamation::Pinned)
                    );
                    if pinned || self.is_quarantined_schema(digest) {
                        quarantined = true;
                    }
                }
            }
        }
        (members, quarantined)
    }

    fn read_profile(&self, name: &str) -> Result<CurrentProfile, GenerationError> {
        let fd = match openat(
            &self.root_fd,
            name,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        ) {
            Ok(fd) => fd,
            Err(rustix::io::Errno::NOENT) => return Ok(CurrentProfile::Absent),
            Err(_) => return Err(invalid("current profile failed security checks")),
        };
        let stat = rustix::fs::fstat(&fd).map_err(|_| invalid("current profile stat failed"))?;
        refuse_other_names(&fd, &stat)?;
        if !is_secure_regular(&stat) || mode_bits(&stat) & 0o7777 != 0o600 {
            return Err(invalid("current profile failed security checks"));
        }
        // An oversized profile cannot be decoded to learn its schema, so it is quarantined rather
        // than reported corrupt, matching the manifest cap in `validate_in_dir`.
        if stat.st_size as u64 > MAX_MANIFEST_BYTES as u64 {
            return Ok(CurrentProfile::Quarantined);
        }
        let bytes = read_all_fd(&fd, MAX_MANIFEST_BYTES)
            .map_err(|_| invalid("current profile read failed"))?;
        match decode_with_schema::<WireProfile>(&bytes) {
            SchemaDecode::Valid(profile) => {
                if !is_canonical_payload_digest(&profile.current) {
                    return Err(invalid("current profile names a noncanonical digest"));
                }
                Ok(CurrentProfile::Current(profile.current))
            }
            SchemaDecode::UnknownSchema => Ok(CurrentProfile::Quarantined),
            SchemaDecode::Malformed => Err(invalid("current profile is corrupt")),
        }
    }

    /// Failed validation never selects another generation.
    pub fn validate(&self, digest: &str) -> Result<ValidatedGeneration, GenerationError> {
        let mut generation = self.validate_keeping(digest, false, &|_| false)?;
        generation.full_check = true;
        Ok(generation)
    }

    /// Fully validates a startup generation. A rejection retires any earlier advisory check without changing the validation error.
    pub fn validate_full_start(
        &self,
        digest: &str,
    ) -> Result<ValidatedGeneration, GenerationError> {
        self.validate(digest).inspect_err(|_| {
            if cfg!(target_os = "linux")
                && is_canonical_payload_digest(digest)
                && let Err(error) = self.forget_start_check(digest)
            {
                let _ = writeln!(
                    std::io::stderr(),
                    "eidnara-host: could not forget the generation check: {error}"
                );
            }
        })
    }

    /// An advisory check for managed startup only. The embedding loader must verify the two deferred files before use.
    pub fn validate_checked_start(&self, digest: &str) -> Option<ValidatedGeneration> {
        if !cfg!(target_os = "linux") || !is_canonical_payload_digest(digest) {
            return None;
        }
        let dir = open_child_dir(&self.generations_fd, digest)?;
        let checks = open_child_dir(&self.root_fd, CHECKS_DIR_NAME)?;
        let file = open_rel_file(&checks, &format!("{digest}.v1"))?;
        let stat = rustix::fs::fstat(&file).ok()?;
        if !is_secure_regular(&stat)
            || mode_bits(&stat) & 0o7777 != 0o600
            || read_all_fd(&file, MAX_CHECK_BYTES).ok()? != checked_bytes(digest, &dir).ok()?
        {
            return None;
        }
        let generation = self
            .validate_opened(digest, dir, false, &|path| {
                matches!(path, DEFERRED_MODEL | DEFERRED_ORT)
            })
            .ok()?;
        has_embedding_pins(&generation.manifest).then_some(generation)
    }

    /// Records only an ordinary start's completed full check, never a shape check or incomplete stream.
    pub fn remember_start_check(
        &self,
        generation: &ValidatedGeneration,
        transaction: &LifecycleTransactionLock,
    ) -> Result<(), GenerationError> {
        if !generation.full_check
            || !cfg!(target_os = "linux")
            || !has_embedding_pins(&generation.manifest)
        {
            return Ok(());
        }
        if !transaction.is_exclusive() || !is_canonical_payload_digest(&generation.digest) {
            return Err(invalid(
                "start check needs the exclusive transaction and generation identity",
            ));
        }
        self.ensure_mutable()?;
        let digest = &generation.digest;
        let bytes = checked_bytes(digest, &generation.dir)?;
        let named = open_child_dir(&self.generations_fd, digest)
            .ok_or_else(|| invalid("checked generation moved"))?;
        if checked_bytes(digest, &named)? != bytes {
            return Err(invalid("checked generation moved"));
        }
        match mkdirat(&self.root_fd, CHECKS_DIR_NAME, Mode::from_raw_mode(0o700)) {
            Ok(()) => {
                open_created_dir(&self.root_fd, CHECKS_DIR_NAME)
                    .map_err(|e| classify_errno(e, "generation-checks directory chmod failed"))?;
            }
            Err(rustix::io::Errno::EXIST) => {}
            Err(e) => {
                return Err(classify_errno(
                    e,
                    "generation-checks directory creation failed",
                ));
            }
        }
        let dir = open_or_repair_child_dir(&self.root_fd, CHECKS_DIR_NAME)
            .map_err(|e| classify_errno(e, "generation-checks directory repair failed"))?
            .ok_or_else(|| invalid("generation-checks directory failed security checks"))?;
        // A previous mkdir may have stopped before syncing the entry in its parent.
        fsync_preserving_storage(
            &self.root_fd,
            "generation-checks directory publication failed",
        )?;
        self.replace_record_at(&dir, &format!("{digest}.v1"), &bytes, &mut |_| Ok(()))
    }

    /// Forgets the advisory check, not the generation. A racing recheck can lose only its optimization.
    pub fn forget_start_check(&self, digest: &str) -> Result<(), GenerationError> {
        if !is_canonical_payload_digest(digest) {
            return Err(invalid("generation digest is noncanonical"));
        }
        let Some(dir) = open_child_dir_existing(
            &self.root_fd,
            CHECKS_DIR_NAME,
            "generation-checks directory failed security checks",
        )?
        else {
            return Ok(());
        };
        match unlinkat(&dir, format!("{digest}.v1").as_str(), AtFlags::empty()) {
            Ok(()) => fsync_preserving_storage(&dir, "start check unlink sync failed"),
            Err(rustix::io::Errno::NOENT) => Ok(()),
            Err(e) => Err(classify_errno(e, "start check unlink failed")),
        }
    }

    /// [`Self::validate`] that keeps open the descriptor it opened for each manifest file, so [`ValidatedGeneration::take_verified_file`] reads a file without hashing it again. Each file in `streamed` has its shape checked and its hash left to the [`StreamedFile`] the caller reads it through, so each of its bytes is read once.
    pub fn validate_streaming(
        &self,
        digest: &str,
        streamed: &[&str],
    ) -> Result<PendingGeneration, GenerationError> {
        let generation = self.validate_keeping(digest, true, &|path| streamed.contains(&path))?;
        Ok(PendingGeneration { generation })
    }

    /// [`Self::validate_streaming`] with every manifest file streamed: validation checks every manifest file's shape and defers hashing to its [`StreamedFile`] reader.
    pub fn validate_streaming_all(
        &self,
        digest: &str,
    ) -> Result<PendingGeneration, GenerationError> {
        let generation = self.validate_keeping(digest, true, &|_| true)?;
        Ok(PendingGeneration { generation })
    }

    fn validate_keeping(
        &self,
        digest: &str,
        retain: bool,
        is_streamed: &dyn Fn(&str) -> bool,
    ) -> Result<ValidatedGeneration, GenerationError> {
        if !is_canonical_payload_digest(digest) {
            return Err(invalid("generation digest is noncanonical"));
        }
        let Some(dir) = open_child_dir(&self.generations_fd, digest) else {
            return Err(invalid("generation directory is missing or insecure"));
        };
        self.validate_opened(digest, dir, retain, is_streamed)
    }

    fn validate_opened(
        &self,
        digest: &str,
        dir: OwnedFd,
        retain: bool,
        is_streamed: &dyn Fn(&str) -> bool,
    ) -> Result<ValidatedGeneration, GenerationError> {
        let (manifest, retained) = self.validate_in_dir(&dir, digest, retain, is_streamed)?;
        Ok(ValidatedGeneration {
            digest: digest.to_owned(),
            manifest,
            dir,
            full_check: false,
            retained,
        })
    }

    /// The manifest alone: its bytes hash to `digest` and are canonical, but the files it lists are not opened. Cheap enough to run on every prune.
    pub fn manifest(&self, digest: &str) -> Result<GenerationManifest, GenerationError> {
        self.open_manifest(digest).map(|(_, manifest)| manifest)
    }

    /// Reads the manifest as [`Self::manifest`] does, then takes the reader's shared lock on the directory; the listed files are not opened.
    ///
    /// # Errors
    ///
    /// A noncanonical digest, a directory that is missing or fails its security checks, a manifest that does not hash to `digest`, or a generation another holder has locked for reclamation.
    pub fn pin(&self, digest: &str) -> Result<PinnedGeneration, GenerationError> {
        let (dir, manifest) = self.open_manifest(digest)?;
        pin_dir(&dir)?;
        Ok(PinnedGeneration {
            digest: digest.to_owned(),
            manifest,
            dir,
        })
    }

    /// This is a discovery read, not proof that the complete generation is valid. Call [`Self::validate`] before using it as a generation.
    ///
    /// # Errors
    ///
    /// Invalid manifest or path, an unlisted file, a file above the metadata limit, or a shape, size, hash, or read failure.
    pub fn read_manifest_file(
        &self,
        digest: &str,
        rel_path: &str,
    ) -> Result<Vec<u8>, GenerationError> {
        validate_rel_path(rel_path)?;
        let (dir, manifest) = self.open_manifest(digest)?;
        let entry = manifest
            .files
            .iter()
            .find(|file| file.path == rel_path)
            .ok_or_else(|| invalid("file is not named by the manifest"))?;
        if entry.size > MAX_MANIFEST_BYTES as u64 {
            return Err(invalid("metadata file exceeds size limit"));
        }
        let fd = open_rel_file(&dir, rel_path).ok_or_else(|| invalid("file missing"))?;
        verify_file_against_entry(&fd, entry)?;
        read_all_fd(&fd, entry.size as usize).map_err(|_| invalid("metadata file read failed"))
    }

    fn open_manifest(
        &self,
        digest: &str,
    ) -> Result<(OwnedFd, GenerationManifest), GenerationError> {
        if !is_canonical_payload_digest(digest) {
            return Err(invalid("generation digest is noncanonical"));
        }
        let Some(dir) = open_child_dir(&self.generations_fd, digest) else {
            return Err(invalid("generation directory is missing or insecure"));
        };
        let manifest = Self::read_manifest_in_dir(&dir, digest)?;
        Ok((dir, manifest))
    }

    fn read_manifest_in_dir(
        dir: &OwnedFd,
        digest: &str,
    ) -> Result<GenerationManifest, GenerationError> {
        let manifest_fd = open_rel_file(dir, GENERATION_MANIFEST_NAME)
            .ok_or_else(|| invalid("generation manifest is missing"))?;
        let stat = rustix::fs::fstat(&manifest_fd).map_err(|_| invalid("manifest stat failed"))?;
        refuse_other_names(&manifest_fd, &stat)?;
        // Payload files and directories require exact modes; the manifest is held to the same rule.
        if !is_secure_regular(&stat) || mode_bits(&stat) & 0o7777 != 0o600 {
            return Err(invalid("generation manifest failed security checks"));
        }
        // Oversized manifests are preserved and never exchange-repaired, matching `is_quarantined_schema`.
        if stat.st_size as u64 > MAX_MANIFEST_BYTES as u64 {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        let bytes = read_all_fd(&manifest_fd, MAX_MANIFEST_BYTES)
            .map_err(|_| invalid("generation manifest read failed"))?;
        let manifest = match decode_with_schema::<GenerationManifest>(&bytes) {
            SchemaDecode::Valid(manifest) => manifest,
            SchemaDecode::UnknownSchema => return Err(GenerationError::UnsupportedStateSchema),
            SchemaDecode::Malformed => return Err(invalid("generation manifest is corrupt")),
        };
        if hex(&sha2::Sha256::digest(&bytes)) != digest {
            return Err(invalid("manifest bytes do not hash to the generation name"));
        }
        // The code requires `manifest.digest()` to equal the generation directory digest; otherwise noncanonical manifest encodings create multiple identities for one logical manifest.
        if manifest.canonical_bytes() != bytes {
            return Err(invalid("manifest is not canonically encoded"));
        }
        let mut sorted = manifest.files.clone();
        sorted.sort_by(|a, b| a.path.cmp(&b.path));
        if sorted != manifest.files {
            return Err(invalid("manifest files are not sorted by path"));
        }
        Ok(manifest)
    }

    fn validate_in_dir(
        &self,
        dir: &OwnedFd,
        digest: &str,
        retain: bool,
        is_streamed: &dyn Fn(&str) -> bool,
    ) -> Result<(GenerationManifest, Vec<Retained>), GenerationError> {
        let manifest = Self::read_manifest_in_dir(dir, digest)?;
        let mut expected: BTreeSet<String> = BTreeSet::new();
        let mut retained = Vec::with_capacity(if retain { manifest.files.len() } else { 0 });
        for entry in &manifest.files {
            // The same path rules the stager enforces bound length and depth before the walk.
            validate_rel_path(&entry.path)?;
            if !expected.insert(entry.path.clone()) {
                return Err(invalid("manifest lists a duplicate path"));
            }
            let fd = open_rel_file(dir, &entry.path)
                .ok_or_else(|| invalid("manifest-listed file is missing"))?;
            let streamed = is_streamed(&entry.path);
            if streamed {
                check_file_shape(&fd, entry)?;
            } else {
                verify_file_against_entry(&fd, entry)?;
            }
            if retain {
                retained.push(Retained {
                    fd: Some(fd),
                    streamed,
                });
            }
        }
        let mut found: BTreeSet<String> = BTreeSet::new();
        walk_generation_tree(dir, "", &expected, &mut found)?;
        for path in &found {
            if path != GENERATION_MANIFEST_NAME && !expected.contains(path) {
                return Err(invalid("generation contains an unlisted file"));
            }
        }
        for path in &expected {
            if !found.contains(path) {
                return Err(invalid("manifest-listed file is missing"));
            }
        }
        Ok((manifest, retained))
    }

    pub fn available_bytes(&self) -> Result<u64, GenerationError> {
        let stat =
            rustix::fs::fstatvfs(&self.generations_fd).map_err(|_| invalid("statvfs failed"))?;
        // `f_bavail` counts `f_frsize` units; `f_bsize` is the preferred I/O transfer size.
        // Using a 64 KiB or 128 KiB `f_bsize` with a 4 KiB fragment size would overstate capacity and admit staging runs that cannot fit.
        let unit = if stat.f_frsize != 0 {
            stat.f_frsize
        } else {
            stat.f_bsize
        };
        Ok(stat.f_bavail.saturating_mul(unit))
    }

    /// The method atomically replaces the current profile with the staged generation's digest.
    /// `protected` is used only for same-digest exchange repair.
    ///
    /// The method returns `InsufficientStorage` before creating a temp directory or after post-preflight `ENOSPC`; it removes the temp directory and preserves selectors in the latter case.
    /// The method returns `UnsupportedStateSchema` when the existing profile is quarantined.
    /// The method returns `NativePayloadInvalid` for identity and validation faults, leaving the profile unchanged.
    pub fn stage_and_promote(
        &self,
        sources: &[SourceSpec],
        meta: &StageMeta,
        protected: &BTreeSet<String>,
    ) -> Result<String, GenerationError> {
        self.stage_and_promote_observed(sources, meta, protected, &mut |_| Ok(()), &mut |_| Ok(()))
    }

    /// The store reads as written to until the generation is the current one.
    fn stage_and_promote_observed(
        &self,
        sources: &[SourceSpec],
        meta: &StageMeta,
        protected: &BTreeSet<String>,
        observer: &mut StageObserver<'_>,
        profile_observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<String, GenerationError> {
        let _writing = self.writing();
        let digest = self.stage_marked(sources, meta, protected, observer)?;
        self.replace_profile_at(CURRENT_PROFILE_NAME, &digest, profile_observer)?;
        self.verify_named_identity()?;
        Ok(digest)
    }

    /// A writer that cannot take the lock goes on, and a look does not see it.
    fn writing(&self) -> Option<Writing<'_>> {
        let locked = flock_exclusive_bounded(&self.generations_fd, &self.root, "flock_staging");
        locked.is_ok().then(|| Writing(&self.generations_fd))
    }

    /// Stages and publishes the generation directory under its digest without touching the current profile. Nothing selects the staged generation, so `prune` reclaims it unless a later `prune` call names the returned digest in its own protected set; `protected` here only keeps an existing corrupt occupant of the target digest from exchange repair, as in [`Self::stage_and_promote`]. A repeated staging of the same bytes finds the valid occupant and publishes nothing twice. The caller holds `transaction.lock`, as for every mutation of the store.
    ///
    /// The method returns `InsufficientStorage`, `UnsupportedStateSchema`, and `NativePayloadInvalid` as [`Self::stage_and_promote`] does.
    pub fn stage(
        &self,
        sources: &[SourceSpec],
        meta: &StageMeta,
        protected: &BTreeSet<String>,
    ) -> Result<String, GenerationError> {
        self.stage_observed(sources, meta, protected, &mut |_| Ok(()))
    }

    /// Runs [`Self::stage`] and reports each [`StageEvent`] to `observer` before or after its step. An observer error stops staging at that step with the error class the store gives that errno at a syscall, carrying the detail `staging step failed`: the temp is removed when the cut precedes the rename, and the published digest directory stays for `prune` when it follows.
    pub fn stage_observed(
        &self,
        sources: &[SourceSpec],
        meta: &StageMeta,
        protected: &BTreeSet<String>,
        observer: &mut StageObserver<'_>,
    ) -> Result<String, GenerationError> {
        let _writing = self.writing();
        self.stage_marked(sources, meta, protected, observer)
    }

    /// [`Self::stage_observed`] for a caller that holds [`Self::writing`].
    fn stage_marked(
        &self,
        sources: &[SourceSpec],
        meta: &StageMeta,
        protected: &BTreeSet<String>,
        observer: &mut StageObserver<'_>,
    ) -> Result<String, GenerationError> {
        self.ensure_mutable()?;
        // The preflight records each source's absolute path and inode snapshot; the copy reopens by that path and rejects a changed snapshot, so only one descriptor is open at a time.
        // One working directory is captured for the whole batch so a concurrent `chdir` cannot
        // resolve two relative sources against different directories.
        let cwd =
            std::env::current_dir().map_err(|_| invalid("working directory is unavailable"))?;
        let mut preflighted = Vec::with_capacity(sources.len());
        let mut sizes = Vec::with_capacity(sources.len());
        for spec in sources {
            let source = preflight_source(spec, &cwd)?;
            sizes.push(source.stat.st_size as u64);
            preflighted.push(source);
        }
        let required =
            required_stage_bytes(&sizes).ok_or_else(|| invalid("manifest size overflow"))?;
        let available = self.available_bytes()?;
        match capacity_satisfied(available, required) {
            Some(true) => {}
            Some(false) => return Err(GenerationError::InsufficientStorage),
            None => return Err(invalid("capacity arithmetic overflow")),
        }

        let (temp_name, temp_fd) = self.create_staging_temp()?;
        let result = self.stage_into_temp(&temp_fd, sources, &preflighted, meta, observer);
        let manifest = match result {
            Ok(manifest) => manifest,
            Err(err) => {
                let _ = remove_tree(&self.generations_fd, &temp_name);
                return Err(err);
            }
        };
        let digest = manifest.digest();
        if let Err(err) = self.promote_temp(&temp_name, &digest, protected, observer) {
            let _ = remove_tree(&self.generations_fd, &temp_name);
            return Err(err);
        }
        // A tree renamed away during the copy holds the published object detached from the named store; the digest must not be reported for it.
        self.verify_named_identity()?;
        Ok(digest)
    }

    /// The caller uses `confirm_staged` to confirm `digest` after a staging attempt with an uncertain outcome, such as a failure after the rename or a crash, under its exclusive `transaction`. For a valid generation, `confirm_staged` syncs the generations directory, reports [`StageEvent::BeforeGenerationsSync`] and [`StageEvent::AfterGenerationsSync`] to `observer` around the sync, and returns it. Repeated confirmations validate and sync the existing generation. A missing generation or a validation failure returns `None` with no event, except that `UnsupportedStateSchema` propagates as an error.
    ///
    /// The `fsync` makes the directory entry durable against an operating-system crash. After an earlier failed `fsync` on this store's descriptor, device durability remains uncertain.
    ///
    /// # Errors
    ///
    /// A shared `transaction`; `UnsupportedStateSchema` for a quarantined deployment profile or an occupant of an unknown manifest schema; a replaced store; or the generations-directory sync failure.
    pub fn confirm_staged(
        &self,
        digest: &str,
        transaction: &LifecycleTransactionLock,
        observer: &mut StageObserver<'_>,
    ) -> Result<Option<ValidatedGeneration>, GenerationError> {
        self.confirm_for_start(digest, transaction, observer, false)
    }

    /// Preserves staging confirmation and syncs; only ordinary start may use the advisory check.
    pub fn confirm_for_start(
        &self,
        digest: &str,
        transaction: &LifecycleTransactionLock,
        observer: &mut StageObserver<'_>,
        checked_start: bool,
    ) -> Result<Option<ValidatedGeneration>, GenerationError> {
        if !transaction.is_exclusive() {
            return Err(invalid(
                "staging confirmation requires the exclusive lifecycle transaction",
            ));
        }
        self.ensure_mutable()?;
        let validated = match checked_start
            .then(|| self.validate_checked_start(digest))
            .flatten()
        {
            Some(generation) => generation,
            None => match self.valid_occupant(digest)? {
                Some(generation) => generation,
                None => return Ok(None),
            },
        };
        self.sync_generations(observer)?;
        self.verify_named_identity()?;
        Ok(Some(validated))
    }

    /// A quarantined profile blocks mutation because its references are uncertain, and a replaced store holds only detached writes.
    fn ensure_mutable(&self) -> Result<(), GenerationError> {
        if self.read_current()? == CurrentProfile::Quarantined {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        self.verify_named_identity()
    }

    /// The generation that the store names `digest`, where it validates. An occupant of an unknown manifest schema is an error, because only its quarantine preserves it.
    fn valid_occupant(&self, digest: &str) -> Result<Option<ValidatedGeneration>, GenerationError> {
        match self.validate_full_start(digest) {
            Ok(validated) => Ok(Some(validated)),
            Err(GenerationError::UnsupportedStateSchema) => {
                Err(GenerationError::UnsupportedStateSchema)
            }
            Err(_) => Ok(None),
        }
    }

    /// Syncs the generations directory, reporting [`StageEvent::BeforeGenerationsSync`] and [`StageEvent::AfterGenerationsSync`] around it.
    fn sync_generations(&self, observer: &mut StageObserver<'_>) -> Result<(), GenerationError> {
        observe(observer, StageEvent::BeforeGenerationsSync)?;
        fsync_preserving_storage(&self.generations_fd, "generations fsync failed")?;
        observe(observer, StageEvent::AfterGenerationsSync)
    }

    /// The named `lifecycle` and `generations` directories must still resolve to the retained
    /// descriptors; a store renamed and replaced after `open` holds only detached writes.
    fn verify_named_identity(&self) -> Result<(), GenerationError> {
        let root_ok = path_names_descriptor(&self.root, &self.root_fd)
            .map_err(|_| invalid("lifecycle root identity check failed"))?;
        let generations_ok =
            path_names_descriptor(&self.root.join(GENERATIONS_DIR_NAME), &self.generations_fd)
                .map_err(|_| invalid("generations directory identity check failed"))?;
        if !root_ok || !generations_ok {
            return Err(invalid("lifecycle store was replaced under the mutator"));
        }
        Ok(())
    }

    fn create_staging_temp(&self) -> Result<(String, OwnedFd), GenerationError> {
        let temp_name = staging_temp_name()?;
        mkdirat(
            &self.generations_fd,
            temp_name.as_str(),
            Mode::from_raw_mode(0o700),
        )
        .map_err(|e| classify_errno(e, "staging temp creation failed"))?;
        // `mkdirat` rejects `EEXIST`, so success proves this call created the entry and the pathname `chmod` cannot follow a planted symlink.
        // A failure after creation must remove the entry here, because the caller never learns
        // the name and repeated attempts would otherwise accumulate `tmp-*` directories.
        let opened = open_created_dir(&self.generations_fd, &temp_name)
            .map_err(|_| invalid("staging temp chmod failed"))
            .and_then(|temp_fd| {
                open_child_dir(&self.generations_fd, &temp_name)
                    .map(|_| temp_fd)
                    .ok_or_else(|| invalid("staging temp failed security checks"))
            });
        match opened {
            Ok(temp_fd) => Ok((temp_name, temp_fd)),
            Err(err) => {
                let _ = remove_tree(&self.generations_fd, &temp_name);
                Err(err)
            }
        }
    }

    fn stage_into_temp(
        &self,
        temp_fd: &OwnedFd,
        sources: &[SourceSpec],
        preflighted: &[PreflightSource],
        meta: &StageMeta,
        observer: &mut StageObserver<'_>,
    ) -> Result<GenerationManifest, GenerationError> {
        let mut files = Vec::with_capacity(sources.len());
        let mut written = Vec::with_capacity(sources.len() + 1);
        let mut groups = 0;
        let mut seen = BTreeSet::new();
        // The code fsyncs each directory that receives an entry because fsyncing a file does not persist its parent entry.
        let mut dirs: BTreeSet<String> = BTreeSet::new();
        for (spec, source) in sources.iter().zip(preflighted) {
            validate_rel_path(&spec.rel_path)?;
            if !seen.insert(spec.rel_path.clone()) {
                return Err(invalid("duplicate staged path"));
            }
            observe(observer, StageEvent::BeforeCopy(spec.rel_path.clone()))?;
            let (entry, output) = copy_source_into(temp_fd, spec, source, &mut dirs)?;
            observe(observer, StageEvent::AfterCopy(spec.rel_path.clone()))?;
            files.push(entry);
            written.push(output);
            if written.len() == crate::store_fs::CONCURRENT_SYNCS {
                sync_group(&written, groups, observer)?;
                groups += 1;
                written.clear();
            }
        }
        let manifest = GenerationManifest::from_files(meta, files);
        let bytes = manifest.canonical_bytes();
        // The validator cannot revalidate manifests larger than `MAX_MANIFEST_BYTES`, so staging rejects them before promotion.
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(invalid("staged manifest exceeds the manifest size cap"));
        }
        observe(observer, StageEvent::BeforeManifestWrite)?;
        written.push(
            crate::store_fs::write_new_file_unsynced(
                temp_fd,
                GENERATION_MANIFEST_NAME,
                &bytes,
                0o600,
            )
            .map_err(|e| storage_or(e, "file write failed"))?,
        );
        observe(observer, StageEvent::AfterManifestWrite)?;
        // Every staged file and the manifest are durable before any directory that names them is synced; the temp stays unnamed by the store until promotion, so the file syncs need no order among themselves.
        sync_group(&written, groups, observer)?;
        // The code fsyncs directories deepest-first so each directory's entries are durable before its entry in its parent.
        for rel in dirs.iter().rev() {
            let dir = open_rel_nofollow(temp_fd, rel, true)
                .map_err(|_| invalid("staged directory reopen failed"))?;
            observe(observer, StageEvent::BeforeDirectorySync(rel.clone()))?;
            fsync_preserving_storage(&dir, "staged directory fsync failed")?;
            observe(observer, StageEvent::AfterDirectorySync(rel.clone()))?;
        }
        observe(observer, StageEvent::BeforeRootSync)?;
        fsync_preserving_storage(temp_fd, "staging temp fsync failed")?;
        observe(observer, StageEvent::AfterRootSync)?;
        Ok(manifest)
    }

    /// For an invalid, unprotected target, `promote_temp` atomically exchanges the temp and revalidates the promoted target before deleting the exchanged orphan.
    ///
    /// `renameat` can replace an empty target directory, bypassing the protected-target check.
    ///
    /// A "generations fsync failed" error after a successful rename means the digest is named
    /// by the store but its durability is unproven.
    fn promote_temp(
        &self,
        temp_name: &str,
        digest: &str,
        protected: &BTreeSet<String>,
        observer: &mut StageObserver<'_>,
    ) -> Result<(), GenerationError> {
        observe(observer, StageEvent::BeforeRename)?;
        let result = rename_no_replace(&self.generations_fd, temp_name, digest)
            .map_err(|e| classify_errno(e, "generation rename failed"))?;
        if result {
            observe(observer, StageEvent::AfterRename)?;
            self.sync_generations(observer)?;
            // A same-UID writer can alter a staged file between its copy and this rename.
            self.validate_full_start(digest)?;
            return Ok(());
        }
        // A valid target occupant wins; cleanup attempts to remove the temp. A prior run may
        // have crashed between its rename and fsync, so the occupant's dirent is made durable
        // before the profile names it. An unsupported manifest schema is quarantined because
        // exchange would delete bytes that `prune` preserves.
        if self.valid_occupant(digest)?.is_some() {
            let _ = remove_tree(&self.generations_fd, temp_name);
            self.sync_generations(observer)?;
            return Ok(());
        }
        if protected.contains(digest) {
            return Err(match self.validate(digest) {
                Err(named @ GenerationError::OtherNames(..)) => named,
                _ => invalid("corrupt digest target is protected"),
            });
        }
        let (selected, quarantined) = self.owner_selections()?;
        if quarantined > 0 {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        if selected.contains(digest) {
            return Err(invalid("corrupt owner selection is protected"));
        }
        let (named, named_quarantined) = self.named_members(&self.digests()?);
        if named_quarantined {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        if named.contains(digest) {
            return Err(invalid(
                "corrupt member of a retained composition is protected",
            ));
        }
        let _pin = lock_for_reclamation(&self.generations_fd, digest).map_err(|err| match err {
            Reclamation::Pinned => invalid("corrupt generation is pinned"),
            Reclamation::Unopenable(err) => err,
        })?;
        observe(observer, StageEvent::BeforeExchange)?;
        exchange_dirs(&self.generations_fd, temp_name, digest)?;
        observe(observer, StageEvent::AfterExchange)?;
        self.sync_generations(observer)?;
        self.validate_full_start(digest)?;
        let _ = remove_tree(&self.generations_fd, temp_name);
        Ok(())
    }

    /// Points the search selector at a generation. A shared `transaction` is refused before any read, so only the exclusive transaction holder changes a selector.
    pub fn select_search(
        &self,
        digest: &str,
        transaction: &LifecycleTransactionLock,
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<(), GenerationError> {
        self.select_owner(SEARCH_PROFILE_NAME, digest, None, transaction, observer)
    }

    /// Points the vector selector at a composition. A generation whose manifest target is not [`VECTOR_SELECTION_TARGET`] belongs to another owner and is refused, and a composition whose members are not all present and valid is refused, so the selector never exposes a partial set.
    /// The store checks inventory, sizes, modes, and hashes; the daemon's semantic verification of the composition and its members precedes this call and is not repeated here.
    /// A shared `transaction` is refused before any read, as for [`Self::select_search`].
    pub fn select_vector(
        &self,
        digest: &str,
        transaction: &LifecycleTransactionLock,
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<(), GenerationError> {
        self.select_owner(
            VECTOR_PROFILE_NAME,
            digest,
            Some(VECTOR_SELECTION_TARGET),
            transaction,
            observer,
        )
    }

    fn select_owner(
        &self,
        name: &str,
        digest: &str,
        target: Option<&str>,
        transaction: &LifecycleTransactionLock,
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<(), GenerationError> {
        if !transaction.is_exclusive() {
            return Err(invalid(
                "selector change requires the exclusive lifecycle transaction",
            ));
        }
        self.verify_named_identity()?;
        if self.read_profile(name)? == CurrentProfile::Quarantined {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        let validated = self.validate(digest)?;
        if target.is_some_and(|target| validated.manifest.target != target) {
            return Err(invalid("generation belongs to another owner"));
        }
        for member in validated.members()? {
            self.validate(&member)
                .map_err(|_| invalid("composition member is not a valid generation"))?;
        }
        self.replace_profile_at(name, digest, observer)?;
        self.verify_named_identity()
    }

    /// Whether a generation is written here at this moment, up to where it is the current one. Its writer holds the exclusive lock on the directory of generations, so a temp that was cut off does not count, whoever holds the store's other locks. `false` also where nobody can tell. Not for the store of the writer itself, whose lock this look would give back.
    pub fn holds_live_staging(&self) -> bool {
        use rustix::fs::{FlockOperation, flock};
        let shared = flock(&self.generations_fd, FlockOperation::NonBlockingLockShared);
        if shared.is_ok() {
            let _ = flock(&self.generations_fd, FlockOperation::Unlock);
        }
        shared == Err(rustix::io::Errno::WOULDBLOCK)
    }

    /// Every complete generation the store holds, by digest, in name order; temps and foreign names are omitted.
    pub fn digests(&self) -> Result<Vec<String>, GenerationError> {
        let (entries, _) = read_dir_names_partitioned(&self.generations_fd)
            .map_err(|_| invalid("directory listing failed"))?;
        Ok(canonical_digests(&entries))
    }

    /// Re-reads the deployment selector and syncs the directory that names it. A start that uses the current generation as it
    /// stands renames no selector, so this closes the cut that an earlier start left between its rename and its sync.
    pub fn reconcile_current(
        &self,
        _transaction: &LifecycleTransactionLock,
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<CurrentProfile, GenerationError> {
        self.reconcile_owner(CURRENT_PROFILE_NAME, observer)
    }

    pub fn reconcile_search(
        &self,
        _transaction: &LifecycleTransactionLock,
    ) -> Result<CurrentProfile, GenerationError> {
        self.reconcile_owner(SEARCH_PROFILE_NAME, &mut |_| Ok(()))
    }

    pub fn reconcile_vector(
        &self,
        _transaction: &LifecycleTransactionLock,
    ) -> Result<CurrentProfile, GenerationError> {
        self.reconcile_owner(VECTOR_PROFILE_NAME, &mut |_| Ok(()))
    }

    /// Re-reads one owner selector and syncs the root, closing a cut between the selector's rename and its directory sync.
    fn reconcile_owner(
        &self,
        name: &str,
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<CurrentProfile, GenerationError> {
        self.verify_named_identity()?;
        let current = self.read_profile(name)?;
        observer(ProfileEvent::BeforeDirectorySync)?;
        fsync_preserving_storage(&self.root_fd, "lifecycle root fsync failed")?;
        observer(ProfileEvent::AfterDirectorySync)?;
        Ok(current)
    }

    /// A failed write or rename unlinks this attempt's temp; a crash leaves it for
    /// `sweep_stale_profile_temps`. A failed post-rename `fsync` returns after the selector
    /// has already been renamed; its durability is unproven.
    fn replace_profile_at(
        &self,
        name: &str,
        digest: &str,
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<(), GenerationError> {
        let profile = WireProfile {
            schema: 1,
            current: digest.to_owned(),
        };
        let bytes = serde_json::to_vec(&profile).expect("profile serialization cannot fail");
        self.replace_record_at(&self.root_fd, name, &bytes, observer)
    }

    fn replace_record_at(
        &self,
        directory: &OwnedFd,
        name: &str,
        bytes: &[u8],
        observer: &mut dyn FnMut(ProfileEvent) -> Result<(), GenerationError>,
    ) -> Result<(), GenerationError> {
        let mut suffix = [0u8; 8];
        getrandom::getrandom(&mut suffix)
            .map_err(|_| GenerationError::Instance(InstanceError::Random))?;
        let temp_name = format!("{PROFILE_TEMP_PREFIX}{}{PROFILE_TEMP_SUFFIX}", hex(&suffix));
        let mut write_and_rename = || {
            observer(ProfileEvent::BeforeTempWrite)?;
            let temp =
                crate::store_fs::write_new_file_unsynced(&self.root_fd, &temp_name, bytes, 0o600)
                    .map_err(|e| storage_or(e, "file write failed"))?;
            observer(ProfileEvent::BeforeTempSync)?;
            fsync_preserving_storage(&temp, "record temp fsync failed")?;
            observer(ProfileEvent::AfterTempSync)?;
            observer(ProfileEvent::BeforeRename)?;
            renameat(&self.root_fd, temp_name.as_str(), directory, name)
                .map_err(|e| classify_errno(e, "record rename failed"))
        };
        let result = write_and_rename();
        if result.is_err() {
            let _ = unlinkat(&self.root_fd, temp_name.as_str(), AtFlags::empty());
        }
        result?;
        observer(ProfileEvent::AfterRename)?;
        observer(ProfileEvent::BeforeDirectorySync)?;
        fsync_preserving_storage(directory, "record directory fsync failed")?;
        observer(ProfileEvent::AfterDirectorySync)?;
        Ok(())
    }

    fn sweep_stale_profile_temps(&self) -> Result<usize, GenerationError> {
        let mut removed = 0;
        // Non-UTF-8 names cannot be a profile temp; skipping them keeps the sweep going.
        let (names, _) = read_dir_names_partitioned(&self.root_fd)
            .map_err(|_| invalid("directory listing failed"))?;
        for name in names {
            if !is_profile_temp_name(&name) {
                continue;
            }
            let Ok(stat) =
                rustix::fs::statat(&self.root_fd, name.as_str(), AtFlags::SYMLINK_NOFOLLOW)
            else {
                continue;
            };
            if (mode_bits(&stat) & S_IFMT) != S_IFREG || stat.st_uid != owner_uid() {
                continue;
            }
            if is_stale_mtime(stat.st_mtime)
                && unlinkat(&self.root_fd, name.as_str(), AtFlags::empty()).is_ok()
            {
                removed += 1;
            }
        }
        Ok(removed)
    }

    /// `is_quarantined_schema` decodes only the manifest because every non-quarantined outcome is removable.
    fn is_quarantined_schema(&self, digest: &str) -> bool {
        // Only ownership gates this open: a future-schema generation with a directory mode the
        // current schema rejects must still be recognized and preserved.
        let Ok(dir) = crate::store_fs::open_dir_for_removal(&self.generations_fd, digest) else {
            return false;
        };
        let Some(manifest_fd) = open_rel_file(&dir, GENERATION_MANIFEST_NAME) else {
            return false;
        };
        // The code quarantines manifests above the read cap because deletion could remove a future-format generation; other read failures are removable.
        match rustix::fs::fstat(&manifest_fd) {
            Ok(stat) if stat.st_size as u64 > MAX_MANIFEST_BYTES as u64 => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
        let Ok(bytes) = read_all_fd(&manifest_fd, MAX_MANIFEST_BYTES) else {
            return false;
        };
        matches!(
            decode_with_schema::<GenerationManifest>(&bytes),
            SchemaDecode::UnknownSchema
        )
    }

    /// Removes one unselected object matching `expected`, and every staging temp. The caller's `transaction` is exclusive; a shared one is refused before anything changes.
    /// The object loses its name before its files go, so a removal that was cut leaves a temp, which the same call takes when it is sent again. `Ok` says that the digest's name is gone: a temp that cannot be removed is reported and fails nothing.
    /// Missing objects are reconciled from the generation directory, independently of source files.
    /// Supply every live reference in `protected`; exclude an owned abort candidate only after proving it unpinned under the lock.
    pub fn discard_unselected(
        &self,
        expected: &GenerationManifest,
        transaction: &LifecycleTransactionLock,
        protected: &BTreeSet<String>,
    ) -> Result<(), GenerationError> {
        require_exclusive(transaction)?;
        self.verify_named_identity()?;
        let digest = expected.digest();
        if protected.contains(&digest) {
            return Err(invalid("generation is protected"));
        }
        match self.read_current()? {
            CurrentProfile::Current(current) if current == digest => {
                return Err(invalid("generation is selected"));
            }
            CurrentProfile::Quarantined => return Err(GenerationError::UnsupportedStateSchema),
            _ => {}
        }
        let (selected, quarantined) = self.owner_selections()?;
        if quarantined > 0 {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        if selected.contains(&digest) {
            return Err(invalid("owner generation is selected"));
        }
        let (named, named_quarantined) = self.named_members(&self.digests()?);
        if named_quarantined {
            return Err(GenerationError::UnsupportedStateSchema);
        }
        if named.contains(&digest) {
            return Err(invalid("generation is a member of a retained composition"));
        }
        // While this call runs, a reader that opened the directory ahead of the rename is refused its lock.
        let _pin = match rustix::fs::statat(
            &self.generations_fd,
            digest.as_str(),
            AtFlags::SYMLINK_NOFOLLOW,
        ) {
            Err(rustix::io::Errno::NOENT) => None,
            Err(_) => return Err(invalid("generation lookup failed")),
            Ok(_) => {
                let validated = self.validate(&digest)?;
                rustix::fs::flock(
                    &validated.dir,
                    rustix::fs::FlockOperation::NonBlockingLockExclusive,
                )
                .map_err(|_| invalid("generation is pinned"))?;
                if validated.manifest != *expected {
                    return Err(invalid("generation does not match owned manifest"));
                }
                self.rename_to_temp(&digest)?;
                Some(validated)
            }
        };
        self.remove_staging_temps(transaction)
            .map(|left| report_left_temps(&left))
    }

    /// Renames the entry `digest` to a fresh staging-temp name, syncs the rename, and answers that name. `prune` removes it, and `discard_unselected` leaves it to its sweep. The digest's name leaves in this one step, so a process that ends inside the removal leaves a temp and no part of a generation under a digest. The caller holds the directory's exclusive lock, which stays with the renamed directory while the caller holds it.
    ///
    /// An overlay mount that redirects no directory answers `EXDEV` for one of a lower layer. That one is removed under its own name, and the answered name holds nothing.
    fn rename_to_temp(&self, digest: &str) -> Result<String, GenerationError> {
        let temp_name = staging_temp_name()?;
        match rename_no_replace(&self.generations_fd, digest, &temp_name) {
            Ok(true) => {}
            Ok(false) => return Err(invalid("generation retirement name is taken")),
            Err(rustix::io::Errno::XDEV) => remove_tree(&self.generations_fd, digest)?,
            Err(e) => return Err(classify_errno(e, "generation retirement rename failed")),
        }
        #[cfg(test)]
        tests::behind_retirement_rename(self, &temp_name)?;
        fsync(&self.generations_fd).map_err(|_| invalid("generations fsync failed"))?;
        Ok(temp_name)
    }

    /// Removes each staging temp and syncs the removals. Under the exclusive `transaction` no stager is live, so a temp that stands is what a stager or a removal that was cut left. A temp that cannot be removed does not stop the sweep: the names of those left are answered, for [`report_left_temps`].
    ///
    /// # Errors
    ///
    /// A shared `transaction`, a quarantined deployment profile, a replaced store, and a failure to list or sync the generations directory.
    pub fn remove_staging_temps(
        &self,
        transaction: &LifecycleTransactionLock,
    ) -> Result<Vec<String>, GenerationError> {
        require_exclusive(transaction)?;
        self.ensure_mutable()?;
        let (mut names, _) = read_dir_names_partitioned(&self.generations_fd)
            .map_err(|_| invalid("directory listing failed"))?;
        // A removal that was cut may not have synced its rename, and the digest's name must not come back over a part of the files.
        fsync(&self.generations_fd).map_err(|_| invalid("generations fsync failed"))?;
        #[cfg(test)]
        tests::ahead_of_the_sweep(self);
        names.retain(|name| {
            is_staging_temp_name(name) && remove_tree(&self.generations_fd, name).is_err()
        });
        fsync(&self.generations_fd).map_err(|_| invalid("generations fsync failed"))?;
        self.verify_named_identity().map(|()| names)
    }

    /// `prune` removes complete generations outside `protected` and owned incomplete staging temps.
    /// `prune` itself protects the current profile target, the owner selections and the members that they name.
    /// `prune`'s caller holds `transaction.lock` and supplies the digests that the store cannot read: every coherent
    /// lock-held lifecycle digest, the active candidate and the pins of other planes.
    /// `prune` preserves entries with unknown manifest schemas or foreign names.
    /// `prune` returns `UnsupportedStateSchema` when the current profile is quarantined.
    /// A quarantined owner profile may name any digest, so `prune` then counts it as quarantined
    /// and removes only temps, which no selector can reference; a selected generation whose members
    /// cannot be read, or any generation of unknown schema, is treated the same way. A member named
    /// by any complete record survives the pass its record is reclaimed in. Every owner selector
    /// gates every caller, as the search selector already did.
    /// One unremovable entry does not stop the sweep: every reclaimable entry is removed first,
    /// then the first removal error is returned.
    pub fn prune(&self, protected: &BTreeSet<String>) -> Result<PruneReport, GenerationError> {
        let mut protected = protected.clone();
        let mut report = PruneReport::default();
        let (selected, quarantined_owners) = self.owner_selections()?;
        protected.extend(selected);
        report.quarantined += quarantined_owners;
        let owner_quarantined = quarantined_owners > 0;
        match self.read_current()? {
            CurrentProfile::Absent => {}
            CurrentProfile::Current(digest) => {
                protected.insert(digest);
            }
            CurrentProfile::Quarantined => return Err(GenerationError::UnsupportedStateSchema),
        }
        let mut first_error = None;
        // `prune` enumerates `generations_fd` instead of its pathname so a replacement directory cannot select retained-store deletions.
        // `prune` removes through `generations_fd` so a replaced pathname cannot redirect deletions.
        // A non-UTF-8 name is neither a temp nor a digest; it is preserved like any foreign name.
        let (entries, unnamed) = read_dir_names_partitioned(&self.generations_fd)
            .map_err(|_| invalid("directory listing failed"))?;
        report.quarantined += unnamed;
        let (named, named_quarantined) = self.named_members(&canonical_digests(&entries));
        protected.extend(named);
        let owner_quarantined = owner_quarantined || named_quarantined;
        if named_quarantined {
            report.quarantined += 1;
        }
        // A removal that was cut may not have synced its rename; see `remove_staging_temps`.
        fsync(&self.generations_fd).map_err(|_| invalid("generations fsync failed"))?;
        for name in entries {
            if is_staging_temp_name(&name) {
                match remove_tree(&self.generations_fd, &name) {
                    Ok(()) => report.removed_temps += 1,
                    Err(err) => {
                        first_error.get_or_insert(err);
                    }
                }
                continue;
            }
            if !is_canonical_payload_digest(&name) {
                report.quarantined += 1;
                continue;
            }
            if owner_quarantined || protected.contains(&name) {
                continue;
            }
            let pin = match lock_for_reclamation(&self.generations_fd, &name) {
                Ok(pin) => pin,
                Err(Reclamation::Pinned) => {
                    report.retained_pinned += 1;
                    // A pinned generation's manifest may be unreadable; it is still retained, only its bytes are unknown.
                    if let Ok(manifest) = self.manifest(&name) {
                        let declared = manifest
                            .files
                            .iter()
                            .fold(0u64, |total, file| total.saturating_add(file.size));
                        report.retained_bytes = report.retained_bytes.saturating_add(declared);
                    }
                    continue;
                }
                Err(Reclamation::Unopenable(err)) => {
                    first_error.get_or_insert(err);
                    continue;
                }
            };
            // An unprotected generation's contents affect pruning only through its manifest schema.
            if self.is_quarantined_schema(&name) {
                report.quarantined += 1;
            } else {
                // Behind the rename no later pass meets the digest, so its check goes first. A file or a link goes in one step under its own name, behind the removal's check of its owner.
                let _ = self.forget_start_check(&name);
                let own = Ok(name.clone());
                let renamed = pin.as_ref().map_or(own, |_| self.rename_to_temp(&name));
                match renamed.and_then(|temp| remove_tree(&self.generations_fd, &temp)) {
                    Ok(()) => report.removed_generations += 1,
                    Err(err) => {
                        first_error.get_or_insert(err);
                    }
                }
            }
        }
        fsync(&self.generations_fd).map_err(|_| invalid("generations fsync failed"))?;
        report.removed_profile_temps = self.sweep_stale_profile_temps()?;
        if report.removed_profile_temps > 0 {
            fsync(&self.root_fd).map_err(|_| invalid("lifecycle root fsync failed"))?;
        }
        self.verify_named_identity()?;
        match first_error {
            Some(err) => Err(err),
            None => Ok(report),
        }
    }
}

fn staging_temp_name() -> Result<String, GenerationError> {
    let mut suffix = [0u8; 8];
    getrandom::getrandom(&mut suffix)
        .map_err(|_| GenerationError::Instance(InstanceError::Random))?;
    Ok(format!("{STAGING_TEMP_PREFIX}{}", hex(&suffix)))
}

fn require_exclusive(transaction: &LifecycleTransactionLock) -> Result<(), GenerationError> {
    let exclusive = transaction.is_exclusive().then_some(());
    exclusive.ok_or_else(|| invalid("removal requires the exclusive transaction"))
}

/// Reports the temps that [`GenerationStore::remove_staging_temps`] left, where it left any, as one line that names them and no path.
pub fn report_left_temps(left: &[String]) {
    if !left.is_empty() {
        crate::reportln!(
            "search rebuild: a leftover staging directory could not be removed and is left; an erase can answer pending until it is gone ({})",
            left.join(", ")
        );
    }
}

fn has_embedding_pins(manifest: &GenerationManifest) -> bool {
    [DEFERRED_MODEL, DEFERRED_ORT, EMBEDDING_BUNDLE]
        .iter()
        .all(|path| manifest.files.iter().any(|file| file.path == *path))
}

fn checked_bytes(digest: &str, dir: &OwnedFd) -> Result<Vec<u8>, GenerationError> {
    let stat = rustix::fs::fstat(dir).map_err(|_| invalid("checked generation stat failed"))?;
    Ok(format!("{digest} {} {}\n", stat.st_dev, stat.st_ino).into_bytes())
}

fn canonical_digests(entries: &[String]) -> Vec<String> {
    let mut digests: Vec<String> = entries
        .iter()
        .filter(|name| is_canonical_payload_digest(name))
        .cloned()
        .collect();
    digests.sort();
    digests
}

fn validate_rel_path(rel: &str) -> Result<(), GenerationError> {
    if rel.is_empty() || rel.len() > 4096 {
        return Err(invalid("staged path length is invalid"));
    }
    if rel.split('/').count() > MAX_PATH_COMPONENTS {
        return Err(invalid("staged path is too deep"));
    }
    for component in rel.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return Err(invalid("staged path has an invalid component"));
        }
    }
    if rel == GENERATION_MANIFEST_NAME {
        return Err(invalid("staged path collides with the manifest name"));
    }
    Ok(())
}

fn storage_or(e: std::io::Error, detail: &'static str) -> GenerationError {
    match e.raw_os_error() {
        Some(code) => classify_errno(rustix::io::Errno::from_raw_os_error(code), detail),
        None => invalid(detail),
    }
}

/// Opens or creates every parent of `rel_path` component by component and records each prefix
/// in `dirs` so the caller can fsync it before promotion. Returns the pinned final parent and
/// the basename to create under it.
fn ensure_parent_dirs(
    temp_fd: &OwnedFd,
    rel_path: &str,
    dirs: &mut BTreeSet<String>,
) -> Result<(OwnedFd, String), GenerationError> {
    let (parent, basename) = open_or_create_parents(temp_fd, rel_path).map_err(|e| match e {
        rustix::io::Errno::PERM => invalid("staging directory failed security checks"),
        e => classify_errno(e, "staging directory creation failed"),
    })?;
    let mut prefix = String::new();
    for component in rel_path.split('/').take(rel_path.matches('/').count()) {
        if !prefix.is_empty() {
            prefix.push('/');
        }
        prefix.push_str(component);
        dirs.insert(prefix.clone());
    }
    Ok((parent, basename))
}

struct PreflightSource {
    /// Absolute at preflight time, so a later `chdir` cannot redirect the reopen.
    path: PathBuf,
    /// `fstat` snapshot taken through the preflight descriptor.
    stat: rustix::fs::Stat,
}

/// Opens one source, checks it is a regular file whose size matches `expected_size` when
/// specified, and returns its snapshot. The descriptor is closed on return so a generation with
/// more files than the descriptor limit can still be preflighted.
fn preflight_source(spec: &SourceSpec, cwd: &Path) -> Result<PreflightSource, GenerationError> {
    let path = if spec.source.is_absolute() {
        spec.source.clone()
    } else {
        cwd.join(&spec.source)
    };
    let (_, stat) = open_source_file(&path)?;
    if spec
        .expected_size
        .is_some_and(|size| size != stat.st_size as u64)
    {
        return Err(invalid("staging source size differs from payload manifest"));
    }
    Ok(PreflightSource { path, stat })
}

fn open_source_file(path: &Path) -> Result<(OwnedFd, rustix::fs::Stat), GenerationError> {
    let fd = openat(
        rustix::fs::CWD,
        path,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .map_err(|_| invalid("staging source open failed"))?;
    let stat = rustix::fs::fstat(&fd).map_err(|_| invalid("source stat failed"))?;
    if (mode_bits(&stat) & S_IFMT) != S_IFREG {
        return Err(invalid("staging source is not a regular file"));
    }
    Ok((fd, stat))
}

fn sync_staged(files: &[OwnedFd]) -> Result<(), GenerationError> {
    crate::store_fs::fsync_all(files).map_err(|e| classify_errno(e, "staging output fsync failed"))
}

/// Syncs one group of staged outputs together, reporting [`StageEvent::BeforeFileSyncs`] and [`StageEvent::AfterFileSyncs`] with the group's index around it.
fn sync_group(
    files: &[OwnedFd],
    group: usize,
    observer: &mut StageObserver<'_>,
) -> Result<(), GenerationError> {
    observe(observer, StageEvent::BeforeFileSyncs(group))?;
    sync_staged(files)?;
    observe(observer, StageEvent::AfterFileSyncs(group))
}

/// The copy reopens the preflighted path and fails if the source's identity or timestamps
/// differ from the preflight snapshot or change before the copy completes.
fn copy_source_into(
    temp_fd: &OwnedFd,
    spec: &SourceSpec,
    source: &PreflightSource,
    dirs: &mut BTreeSet<String>,
) -> Result<(ManifestFile, OwnedFd), GenerationError> {
    let (source_fd, before) = open_source_file(&source.path)?;
    if !same_snapshot(&source.stat, &before) {
        return Err(invalid("staging source changed since preflight"));
    }
    let (source_fd, before) = (&source_fd, &before);
    let (parent, basename) = ensure_parent_dirs(temp_fd, &spec.rel_path, dirs)?;
    let mode = spec.staged_mode();
    let dest_fd = openat(
        &parent,
        basename.as_str(),
        OFlags::CREATE | OFlags::EXCL | OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(raw_mode(mode)),
    )
    .map_err(|e| classify_errno(e, "staging output creation failed"))?;
    rustix::fs::fchmod(&dest_fd, Mode::from_raw_mode(raw_mode(mode)))
        .map_err(|_| invalid("staging output chmod failed"))?;

    let (total, sha256) =
        hash_copy(source_fd, Some(&dest_fd), before.st_size as u64).map_err(|e| {
            if e.kind() == std::io::ErrorKind::InvalidData {
                invalid("staging source grew during copy")
            } else {
                storage_or(e, "staging output write failed")
            }
        })?;

    let after = rustix::fs::fstat(source_fd).map_err(|_| invalid("source stat failed"))?;
    if !same_snapshot(before, &after) || total != before.st_size as u64 {
        return Err(invalid("staging source mutated during copy"));
    }
    let dest_stat = rustix::fs::fstat(&dest_fd).map_err(|_| invalid("output stat failed"))?;
    if dest_stat.st_nlink != 1 || dest_stat.st_uid != owner_uid() {
        return Err(invalid("staging output is not owner-only single-link"));
    }
    if spec
        .expected_sha256
        .as_deref()
        .is_some_and(|expected| expected != sha256)
    {
        return Err(invalid("staging source hash differs from payload manifest"));
    }
    Ok((
        ManifestFile {
            path: spec.rel_path.clone(),
            mode,
            size: total,
            sha256,
        },
        dest_fd,
    ))
}

fn remove_tree(parent: &OwnedFd, name: &str) -> Result<(), GenerationError> {
    crate::store_fs::remove_tree(parent, name).map_err(|_| invalid("entry removal failed"))
}

fn exchange_dirs(dir: &OwnedFd, a: &str, b: &str) -> Result<(), GenerationError> {
    crate::store_fs::exchange_dirs(dir, a, b)
        .map_err(|e| classify_errno(e, "atomic digest-target exchange failed"))
}

/// A lifecycle root is an owned directory whose ancestry cannot be replaced under the process.
fn validate_lifecycle_root_fd(fd: &OwnedFd, path: &Path) -> Result<(), GenerationError> {
    let stat = rustix::fs::fstat(fd).map_err(|e| io_err("fstat_lifecycle_root", path, e))?;
    let mode = mode_bits(&stat);
    if (mode & S_IFMT) != S_IFDIR || stat.st_uid != owner_uid() {
        return Err(invalid("lifecycle root failed security checks"));
    }
    if !is_safe_ancestor(&stat) {
        return Err(invalid("lifecycle root failed security checks"));
    }
    Ok(())
}

fn open_child_dir(parent: &OwnedFd, name: &str) -> Option<OwnedFd> {
    let fd = crate::store_fs::open_dir_for_removal(parent, name).ok()?;
    let stat = rustix::fs::fstat(&fd).ok()?;
    if (mode_bits(&stat) & 0o7777) != 0o700 {
        return None;
    }
    Some(fd)
}

/// Recovers an owner-only directory left with masked owner permissions before its creator finished.
fn open_or_repair_child_dir(parent: &OwnedFd, name: &str) -> rustix::io::Result<Option<OwnedFd>> {
    if let Some(dir) = open_child_dir(parent, name) {
        return Ok(Some(dir));
    }
    let stat = rustix::fs::statat(parent, name, AtFlags::SYMLINK_NOFOLLOW)?;
    if mode_bits(&stat) & 0o7000 != 0 {
        return Ok(None);
    }
    let repaired = repair_owner_access(parent, std::ffi::OsStr::new(name), S_IFDIR, 0o700)?;
    Ok(repaired.then(|| open_child_dir(parent, name)).flatten())
}

/// Why an existing generation could not be locked for reclamation.
enum Reclamation {
    /// A reader holds the shared pin; the entry is retained without error.
    Pinned,
    /// The entry could not be opened for locking; `prune` reports it as its first failure.
    Unopenable(GenerationError),
}

/// Takes the exclusive reclamation lock on `name` whatever its mode bits, so a reader's shared
/// pin is honored on a directory whose mode no longer validates. `Ok(None)` when `name` is
/// absent or is not a directory: a file or symlink cannot hold a reader's directory pin, and
/// `remove_tree` checks its ownership before unlinking it.
fn lock_for_reclamation(parent: &OwnedFd, name: &str) -> Result<Option<OwnedFd>, Reclamation> {
    let fd = match crate::store_fs::open_dir_for_removal(parent, name) {
        Ok(fd) => fd,
        Err(rustix::io::Errno::NOENT | rustix::io::Errno::NOTDIR | rustix::io::Errno::LOOP) => {
            return Ok(None);
        }
        Err(_) => {
            return Err(Reclamation::Unopenable(invalid(
                "generation cannot be opened for reclamation",
            )));
        }
    };
    rustix::fs::flock(&fd, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .map_err(|_| Reclamation::Pinned)?;
    Ok(Some(fd))
}

/// `open_child_dir_existing` returns `Ok(None)` only when `name` is absent; it returns `Err` when an existing entry fails the directory trust predicate.
fn open_child_dir_existing(
    parent: &OwnedFd,
    name: &str,
    refusal: &'static str,
) -> Result<Option<OwnedFd>, GenerationError> {
    match openat(parent, name, HARDENED_DIR_FLAGS, Mode::empty()) {
        Ok(_) => {}
        Err(rustix::io::Errno::NOENT) => return Ok(None),
        Err(_) => return Err(invalid(refusal)),
    }
    open_child_dir(parent, name)
        .map(Some)
        .ok_or_else(|| invalid(refusal))
}

/// Every directory must be an ancestor of at least one manifest-listed file. Without that rule an
/// extra empty directory would pass validation, and two trees with different observable layouts
/// would share one content digest.
fn walk_generation_tree(
    dir: &OwnedFd,
    prefix: &str,
    expected: &BTreeSet<String>,
    found: &mut BTreeSet<String>,
) -> Result<(), GenerationError> {
    let names = read_dir_names(dir).map_err(|_| invalid("directory listing failed"))?;
    for name in names {
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        // Non-following metadata uses the entry's type rather than its target's.
        let stat = rustix::fs::statat(dir, name.as_str(), AtFlags::SYMLINK_NOFOLLOW)
            .map_err(|_| invalid("generation entry stat failed"))?;
        match mode_bits(&stat) & S_IFMT {
            S_IFLNK => return Err(invalid("generation contains a symlink")),
            S_IFDIR => {
                let dir_prefix = format!("{rel}/");
                // Keys sharing `dir_prefix` are contiguous in the sorted set, so the first key at
                // or after it decides membership in O(log n).
                let listed = expected
                    .range(dir_prefix.clone()..)
                    .next()
                    .is_some_and(|path| path.starts_with(&dir_prefix));
                if !listed {
                    return Err(invalid("generation contains an unlisted directory"));
                }
                let child = open_child_dir(dir, &name)
                    .ok_or_else(|| invalid("generation subdirectory failed security checks"))?;
                walk_generation_tree(&child, &rel, expected, found)?;
            }
            S_IFREG => {
                found.insert(rel);
            }
            _ => return Err(invalid("generation contains a non-regular entry")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::unix::fs::PermissionsExt;
    use std::time::SystemTime;

    fn store_at(root: &Path) -> GenerationStore {
        GenerationStore::open(Some(root)).expect("open store")
    }

    fn write_new_file(
        dir: &OwnedFd,
        name: &str,
        bytes: &[u8],
        mode: u32,
    ) -> Result<(), GenerationError> {
        crate::store_fs::write_new_file_unsynced(dir, name, bytes, mode)
            .map(drop)
            .map_err(|e| storage_or(e, "file write failed"))
    }

    #[test]
    fn the_errno_classifier_maps_exhaustion_to_insufficient_storage_and_keeps_the_site_detail() {
        /// `None` is `InsufficientStorage`; `Some(detail)` is a payload fault with that detail.
        fn class(err: GenerationError) -> Option<&'static str> {
            match err {
                GenerationError::InsufficientStorage => None,
                GenerationError::NativePayloadInvalid { detail } => Some(detail),
                other => panic!("unexpected class {other:?}"),
            }
        }
        let detail = "staging output fsync failed";
        for (errno, expected) in [
            (rustix::io::Errno::NOSPC, None),
            (rustix::io::Errno::DQUOT, None),
            (rustix::io::Errno::IO, Some(detail)),
            (rustix::io::Errno::PERM, Some(detail)),
        ] {
            assert_eq!(class(classify_errno(errno, detail)), expected, "{errno:?}");
            let io = std::io::Error::from_raw_os_error(errno.raw_os_error());
            assert_eq!(class(storage_or(io, detail)), expected, "{errno:?} via io");
        }
        assert_eq!(
            class(storage_or(std::io::Error::other("no errno"), detail)),
            Some(detail)
        );
        for (errno, expected) in [
            (rustix::io::Errno::DQUOT, None),
            (rustix::io::Errno::IO, Some("staging step failed")),
        ] {
            let mut cut = |_| Err(errno);
            let observed = observe(&mut cut, StageEvent::BeforeRootSync).unwrap_err();
            assert_eq!(class(observed), expected, "observer {errno:?}");
        }
        // A pipe rejects `fsync` with `EINVAL`, so a batched sync reports the staging output detail.
        let (reader, _writer) = rustix::pipe::pipe().expect("pipe");
        assert_eq!(
            class(sync_staged(&[reader]).unwrap_err()),
            Some("staging output fsync failed")
        );
    }

    #[test]
    fn a_manifest_without_a_source_digest_round_trips() {
        let manifest = br#"{"schema":1,"target":"linux-x64-gnu","release_contract_sha256":"aa","inputs_lock_sha256":"bb","files":[]}"#;
        let decoded = match decode_with_schema::<GenerationManifest>(manifest) {
            SchemaDecode::Valid(manifest) => manifest,
            SchemaDecode::UnknownSchema | SchemaDecode::Malformed => {
                panic!("a manifest without a source digest decodes")
            }
        };
        assert_eq!(decoded.source_payload_manifest_sha256, None);
        assert_eq!(decoded.canonical_bytes(), manifest);
    }

    fn meta() -> StageMeta {
        StageMeta {
            target: "linux-x64-gnu".to_owned(),
            release_contract_sha256: "a".repeat(64),
            inputs_lock_sha256: "b".repeat(64),
            source_payload_manifest_sha256: "unqualified-dev-manifest".to_owned(),
        }
    }

    fn write_source(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("write source");
        path
    }

    /// The writer's own lock tells it, up to where the generation is the current one, and it goes with the writer.
    #[test]
    fn a_staging_is_live_only_while_it_is_written() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let is_live = || {
            let probe = GenerationStore::open_probe(Some(root.path())).expect("probe");
            probe.expect("store").holds_live_staging()
        };
        let cut_off = store.root().join("generations/tmp-0123456789abcdef");
        std::fs::create_dir(&cut_off).expect("a copy that was cut off");
        std::fs::set_permissions(&cut_off, std::fs::Permissions::from_mode(0o700)).expect("mode");
        assert!(!is_live());
        for is_cut in [true, false] {
            let steps = std::cell::Cell::new(0);
            let is_seen = |at: &dyn std::fmt::Debug| {
                assert!(is_live(), "{at:?}");
                steps.set(steps.get() + 1);
            };
            let staged = store.stage_and_promote_observed(
                &sources_in(src.path()),
                &meta(),
                &BTreeSet::new(),
                &mut |event| {
                    is_seen(&event);
                    if event == StageEvent::BeforeGenerationsSync {
                        // It has its name now, and a reader can pin it.
                        let named = store.digests().expect("digests").remove(0);
                        assert!(store.pin(&named).is_ok());
                    }
                    if is_cut && event == StageEvent::BeforeRootSync {
                        Err(rustix::io::Errno::IO)
                    } else {
                        Ok(())
                    }
                },
                &mut |event| {
                    is_seen(&event);
                    Ok(())
                },
            );
            assert_eq!(staged.is_err(), is_cut);
            assert!(steps.get() > 0);
            // The unlock gives it back at once, whoever has the descriptor still.
            assert!(!is_live());
        }
        store
            .stage_observed(
                &sources_in(src.path()),
                &meta(),
                &BTreeSet::new(),
                &mut |event| {
                    assert!(is_live(), "{event:?}");
                    Ok(())
                },
            )
            .expect("a staging without a promotion");
        assert!(!is_live());
    }

    fn sources_in(dir: &Path) -> Vec<SourceSpec> {
        vec![
            SourceSpec {
                rel_path: "bin/eidnara-host".to_owned(),
                source: write_source(dir, "launcher", b"#binary-bytes"),
                executable: true,
                expected_size: None,
                expected_sha256: None,
            },
            SourceSpec {
                rel_path: "notices.txt".to_owned(),
                source: write_source(dir, "notices", b"notice text"),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            },
        ]
    }

    fn stage_default(store: &GenerationStore, src: &Path) -> String {
        store
            .stage_and_promote(&sources_in(src), &meta(), &BTreeSet::new())
            .expect("stage")
    }

    #[test]
    fn stage_validate_and_read_current_roundtrip() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());

        assert_eq!(store.read_current().expect("read"), CurrentProfile::Absent);
        let digest = stage_default(&store, src.path());
        assert!(is_canonical_payload_digest(&digest));
        assert_eq!(
            store.read_current().expect("read"),
            CurrentProfile::Current(digest.clone())
        );

        let validated = store.validate(&digest).expect("validate");
        assert_eq!(validated.manifest.files.len(), 2);
        assert_eq!(validated.manifest.digest(), digest);
        let fd = validated
            .open_verified_file("bin/eidnara-host")
            .expect("verified open");
        drop(fd);

        let bin = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join(&digest)
            .join("bin/eidnara-host");
        let meta = std::fs::metadata(&bin).expect("stat");
        assert_eq!(meta.permissions().mode() & 0o7777, 0o700);

        let again = stage_default(&store, src.path());
        assert_eq!(again, digest);
    }

    #[test]
    fn each_sync_group_is_reported_after_its_copies_and_the_last_ends_with_the_manifest() {
        let sync = crate::store_fs::CONCURRENT_SYNCS;
        for count in [1, sync, sync * 2 + 3] {
            let root = tempfile::tempdir().expect("root");
            let src = tempfile::tempdir().expect("src");
            let store = store_at(root.path());
            let sources: Vec<SourceSpec> = (0..count)
                .map(|index| SourceSpec {
                    rel_path: format!("part/{index:02}.txt"),
                    source: write_source(src.path(), &format!("source-{index}"), b"bytes"),
                    executable: false,
                    expected_size: None,
                    expected_sha256: None,
                })
                .collect();
            let mut trace = Vec::new();
            store
                .stage_observed(&sources, &meta(), &BTreeSet::new(), &mut |event| {
                    trace.push(event);
                    Ok(())
                })
                .expect("stage");
            let mut expected = Vec::new();
            for index in 0..count {
                let rel = format!("part/{index:02}.txt");
                expected.push(StageEvent::BeforeCopy(rel.clone()));
                expected.push(StageEvent::AfterCopy(rel));
                if (index + 1) % sync == 0 {
                    expected.push(StageEvent::BeforeFileSyncs(index / sync));
                    expected.push(StageEvent::AfterFileSyncs(index / sync));
                }
            }
            expected.extend([
                StageEvent::BeforeManifestWrite,
                StageEvent::AfterManifestWrite,
                StageEvent::BeforeFileSyncs(count / sync),
                StageEvent::AfterFileSyncs(count / sync),
                StageEvent::BeforeDirectorySync("part".to_owned()),
                StageEvent::AfterDirectorySync("part".to_owned()),
                StageEvent::BeforeRootSync,
                StageEvent::AfterRootSync,
                StageEvent::BeforeRename,
                StageEvent::AfterRename,
                StageEvent::BeforeGenerationsSync,
                StageEvent::AfterGenerationsSync,
            ]);
            assert_eq!(trace, expected, "{count} files");
        }
    }

    #[test]
    fn a_stage_of_more_files_than_one_sync_group_validates_every_file() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let count = crate::store_fs::CONCURRENT_SYNCS * 2 + 3;
        let sources: Vec<SourceSpec> = (0..count)
            .map(|index| SourceSpec {
                rel_path: format!("part/{index:02}.txt"),
                source: write_source(
                    src.path(),
                    &format!("source-{index}"),
                    format!("bytes {index}").as_bytes(),
                ),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            })
            .collect();
        let digest = store
            .stage_and_promote(&sources, &meta(), &BTreeSet::new())
            .expect("stage");
        let validated = store.validate(&digest).expect("validate");
        assert_eq!(validated.manifest.files.len(), count);
        for index in 0..count {
            drop(
                validated
                    .open_verified_file(&format!("part/{index:02}.txt"))
                    .expect("verified open"),
            );
        }
    }

    #[test]
    fn undecodable_generations_survive_prune_after_a_successor() {
        type Tamper = fn(&[u8]) -> Vec<u8>;
        let future_schema: Tamper = |original| {
            let mut value: serde_json::Value = serde_json::from_slice(original).expect("json");
            value["schema"] = 7.into();
            serde_json::to_vec(&value).expect("encode")
        };
        let oversized: Tamper = |_| {
            // The capped read fails before schema decoding on a manifest past `MAX_MANIFEST_BYTES`.
            let mut oversized = br#"{"schema":2,"unknown_future_field":true,"pad":""#.to_vec();
            oversized.resize(oversized.len() + MAX_MANIFEST_BYTES, b'x');
            oversized.extend_from_slice(br#""}"#);
            assert!(oversized.len() > MAX_MANIFEST_BYTES);
            oversized
        };
        for (label, tamper, directory_mode) in [
            (
                "future schema behind a read-only directory",
                future_schema,
                Some(0o500),
            ),
            ("oversized manifest", oversized, None),
        ] {
            let root = tempfile::tempdir().expect("root");
            let src = tempfile::tempdir().expect("src");
            let store = store_at(root.path());
            let digest = stage_default(&store, src.path());
            let gen_dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
            let manifest_path = gen_dir.join(GENERATION_MANIFEST_NAME);
            let tampered = tamper(&std::fs::read(&manifest_path).expect("read"));
            std::fs::write(&manifest_path, &tampered).expect("write");
            if let Some(mode) = directory_mode {
                std::fs::set_permissions(&gen_dir, std::fs::Permissions::from_mode(mode))
                    .expect("mode");
            }

            store
                .stage_and_promote(
                    &[SourceSpec {
                        rel_path: "bin/eidnara-host".to_owned(),
                        source: write_source(
                            src.path(),
                            "launcher-successor",
                            b"#successor-binary",
                        ),
                        executable: true,
                        expected_size: None,
                        expected_sha256: None,
                    }],
                    &meta(),
                    &BTreeSet::new(),
                )
                .expect("stage successor");
            let report = store.prune(&BTreeSet::new()).expect("prune");
            if directory_mode.is_some() {
                std::fs::set_permissions(&gen_dir, std::fs::Permissions::from_mode(0o700))
                    .expect("restore");
            }
            assert_eq!(report.removed_generations, 0, "{label}");
            assert_eq!(report.quarantined, 1, "{label}");
            assert_eq!(
                std::fs::read(&manifest_path).expect("manifest still there"),
                tampered,
                "{label}: an undecodable manifest must be preserved byte-for-byte"
            );
        }
    }

    #[test]
    fn a_staged_path_deeper_than_the_component_bound_is_rejected() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let deep = vec!["d"; MAX_PATH_COMPONENTS].join("/") + "/leaf";
        let spec = vec![SourceSpec {
            rel_path: deep,
            source: write_source(src.path(), "leaf", b"x"),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        assert!(matches!(
            store.stage_and_promote(&spec, &meta(), &BTreeSet::new()),
            Err(GenerationError::NativePayloadInvalid {
                detail: "staged path is too deep"
            })
        ));
    }

    /// Writes through pinned descriptors land in a detached tree once `lifecycle` is renamed
    /// and replaced, so mutators must fail rather than report success.
    #[test]
    fn a_replaced_lifecycle_tree_fails_the_mutation_rather_than_reporting_success() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        stage_default(&store, src.path());

        let lifecycle = store.root().to_path_buf();
        let detached = lifecycle.with_file_name("lifecycle-detached");
        std::fs::rename(&lifecycle, &detached).expect("detach the lifecycle tree");
        std::fs::create_dir_all(lifecycle.join(GENERATIONS_DIR_NAME)).expect("replacement tree");
        for dir in [&lifecycle, &lifecycle.join(GENERATIONS_DIR_NAME)] {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).expect("mode");
        }

        let successor = vec![SourceSpec {
            rel_path: "bin/eidnara-host".to_owned(),
            source: write_source(src.path(), "launcher-next", b"#next-binary"),
            executable: true,
            expected_size: None,
            expected_sha256: None,
        }];
        assert!(matches!(
            store.stage_and_promote(&successor, &meta(), &BTreeSet::new()),
            Err(GenerationError::NativePayloadInvalid {
                detail: "lifecycle store was replaced under the mutator"
            })
        ));
        assert!(matches!(
            store.stage(&successor, &meta(), &BTreeSet::new()),
            Err(GenerationError::NativePayloadInvalid {
                detail: "lifecycle store was replaced under the mutator"
            })
        ));
        assert!(matches!(
            store.prune(&BTreeSet::new()),
            Err(GenerationError::NativePayloadInvalid {
                detail: "lifecycle store was replaced under the mutator"
            })
        ));
        assert!(
            !lifecycle.join(CURRENT_PROFILE_NAME).exists(),
            "the replacement tree gained no profile"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn descriptor_root_survives_generation_path_replacement() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let validated = store.validate(&digest).expect("validate");
        let descriptor_path = validated.descriptor_root_path().join("bin/eidnara-host");
        let expected = std::fs::read(&descriptor_path).expect("descriptor bytes");

        let generation_path = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let moved = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join("moved-generation");
        std::fs::rename(&generation_path, moved).expect("rename generation");
        std::fs::create_dir_all(generation_path.join("bin")).expect("replacement tree");
        std::fs::write(
            generation_path.join("bin/eidnara-host"),
            b"malicious replacement",
        )
        .expect("replacement bytes");

        assert_eq!(
            std::fs::read(descriptor_path).expect("retained descriptor bytes"),
            expected
        );
    }

    #[test]
    fn capacity_accounting_is_checked_and_exact() {
        // Exact boundary: available == required + reserve passes.
        let required = 1024 * 1024 * 1024u64;
        let reserve = (required.div_ceil(10)).max(CAPACITY_RESERVE_FLOOR_BYTES);
        assert_eq!(capacity_satisfied(required + reserve, required), Some(true));
        // `available == required + reserve - 1` fails.
        assert_eq!(
            capacity_satisfied(required + reserve - 1, required),
            Some(false)
        );
        assert_eq!(
            capacity_satisfied(CAPACITY_RESERVE_FLOOR_BYTES + 4096 - 1, 4096),
            Some(false)
        );
        assert_eq!(capacity_satisfied(u64::MAX, u64::MAX - 1), None);
        assert!(required_stage_bytes(&[u64::MAX]).is_none());
        assert!(required_stage_bytes(&[u64::MAX / 2, u64::MAX / 2]).is_none());
        let small = required_stage_bytes(&[1, 4096, 4097]).expect("small sums");
        assert_eq!(small, CAPACITY_FIXED_OVERHEAD_BYTES + 4096 + 4096 + 8192);
    }

    #[test]
    fn validation_rejects_every_tampered_shape() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let gen_dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        let expect_invalid = |store: &GenerationStore| {
            assert!(matches!(
                store.validate(&digest),
                Err(GenerationError::NativePayloadInvalid { .. })
            ));
        };

        let bin = gen_dir.join("bin/eidnara-host");
        let saved = std::fs::read(&bin).expect("read");
        let mut flipped = saved.clone();
        flipped[0] ^= 1;
        std::fs::write(&bin, &flipped).expect("write");
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).expect("mode");
        expect_invalid(&store);
        std::fs::write(&bin, &saved).expect("restore");
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).expect("mode");
        store
            .validate(&digest)
            .expect("restored generation validates");

        std::fs::write(gen_dir.join("extra"), b"x").expect("extra");
        expect_invalid(&store);
        std::fs::remove_file(gen_dir.join("extra")).expect("remove extra");

        // An empty directory adds nothing to the found set, so only an explicit ancestor check
        // can reject it; otherwise two trees with different layouts share one digest.
        std::fs::create_dir(gen_dir.join("empty-dir")).expect("empty dir");
        assert!(matches!(
            store.validate(&digest),
            Err(GenerationError::NativePayloadInvalid {
                detail: "generation contains an unlisted directory"
            })
        ));
        std::fs::remove_dir(gen_dir.join("empty-dir")).expect("remove empty dir");
        std::fs::create_dir(gen_dir.join("bin/nested")).expect("nested empty dir");
        assert!(matches!(
            store.validate(&digest),
            Err(GenerationError::NativePayloadInvalid {
                detail: "generation contains an unlisted directory"
            })
        ));
        std::fs::remove_dir(gen_dir.join("bin/nested")).expect("remove nested empty dir");
        store
            .validate(&digest)
            .expect("generation validates once the extra directories are gone");

        // Owner-only but not `0o700`: a read-only or sticky directory is still a different tree.
        for mode in [0o500, 0o1700] {
            std::fs::set_permissions(gen_dir.join("bin"), std::fs::Permissions::from_mode(mode))
                .expect("dir mode");
            assert!(
                matches!(
                    store.validate(&digest),
                    Err(GenerationError::NativePayloadInvalid {
                        detail: "generation subdirectory failed security checks"
                    })
                ),
                "directory mode {mode:o} must not validate"
            );
        }
        std::fs::set_permissions(gen_dir.join("bin"), std::fs::Permissions::from_mode(0o700))
            .expect("restore dir mode");
        std::fs::set_permissions(&gen_dir, std::fs::Permissions::from_mode(0o500))
            .expect("root dir mode");
        assert!(matches!(
            store.validate(&digest),
            Err(GenerationError::NativePayloadInvalid {
                detail: "generation directory is missing or insecure"
            })
        ));
        std::fs::set_permissions(&gen_dir, std::fs::Permissions::from_mode(0o700))
            .expect("restore root dir mode");

        let manifest_path = gen_dir.join(GENERATION_MANIFEST_NAME);
        std::fs::set_permissions(&manifest_path, std::fs::Permissions::from_mode(0o700))
            .expect("manifest mode");
        assert!(
            matches!(
                store.validate(&digest),
                Err(GenerationError::NativePayloadInvalid {
                    detail: "generation manifest failed security checks"
                })
            ),
            "an owner-only manifest mode other than 0600 must not validate"
        );
        std::fs::set_permissions(&manifest_path, std::fs::Permissions::from_mode(0o600))
            .expect("restore manifest mode");
        store
            .validate(&digest)
            .expect("generation validates again with the manifest mode restored");

        // Loose mode.
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).expect("mode");
        expect_invalid(&store);
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).expect("mode");

        // A set-user-ID bit keeps the owner-only shape but is never a mode the stager emits.
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o4700)).expect("mode");
        assert!(matches!(
            store.validate(&digest),
            Err(GenerationError::NativePayloadInvalid {
                detail: "file mode diverges from the manifest"
            })
        ));
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).expect("mode");

        let alias = gen_dir.join("alias-link");
        std::fs::hard_link(&bin, &alias).expect("link");
        assert!(matches!(
            store.validate(&digest),
            Err(GenerationError::OtherNames(_, 2))
        ));
        std::fs::remove_file(&alias).expect("unlink");

        // Symlink substitution.
        std::fs::remove_file(gen_dir.join("notices.txt")).expect("remove");
        std::os::unix::fs::symlink(&bin, gen_dir.join("notices.txt")).expect("symlink");
        expect_invalid(&store);

        // Missing file.
        std::fs::remove_file(gen_dir.join("notices.txt")).expect("remove symlink");
        expect_invalid(&store);
    }

    #[test]
    fn unknown_schemas_are_quarantined_and_block_mutation() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let gen_dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        let manifest_path = gen_dir.join(GENERATION_MANIFEST_NAME);
        let mut value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&manifest_path).expect("read")).expect("json");
        value["schema"] = 7.into();
        let quarantined_bytes = serde_json::to_vec(&value).expect("encode");
        std::fs::write(&manifest_path, &quarantined_bytes).expect("write");
        assert!(matches!(
            store.validate(&digest),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        let successor = vec![SourceSpec {
            rel_path: "bin/eidnara-host".to_owned(),
            source: write_source(src.path(), "launcher-b", b"#successor-binary"),
            executable: true,
            expected_size: None,
            expected_sha256: None,
        }];
        store
            .stage_and_promote(&successor, &meta(), &BTreeSet::new())
            .expect("stage successor");
        let report = store.prune(&BTreeSet::new()).expect("prune");
        assert_eq!(report.removed_generations, 0);
        assert_eq!(report.quarantined, 1);
        assert_eq!(
            std::fs::read(&manifest_path).expect("reread"),
            quarantined_bytes,
            "quarantined bytes must be preserved exactly"
        );

        let profile_path = store.root().join(CURRENT_PROFILE_NAME);
        let profile_bytes = br#"{"schema":9,"future":"state"}"#.to_vec();
        std::fs::write(&profile_path, &profile_bytes).expect("write profile");
        assert_eq!(
            store.read_current().expect("read"),
            CurrentProfile::Quarantined
        );
        assert!(matches!(
            store.stage_and_promote(&sources_in(src.path()), &meta(), &BTreeSet::new()),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        assert!(matches!(
            store.prune(&BTreeSet::new()),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        assert_eq!(
            std::fs::read(&profile_path).expect("reread profile"),
            profile_bytes
        );

        // A profile past the read cap cannot reveal its schema; it is quarantined, not corrupt.
        let oversized = vec![b' '; MAX_MANIFEST_BYTES + 1];
        std::fs::write(&profile_path, &oversized).expect("write oversized profile");
        assert_eq!(
            store.read_current().expect("read oversized"),
            CurrentProfile::Quarantined
        );
        assert!(matches!(
            store.prune(&BTreeSet::new()),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        assert_eq!(
            std::fs::read(&profile_path)
                .expect("reread oversized profile")
                .len(),
            oversized.len()
        );
    }

    /// Only the exact `tmp-<16 hex>` shape is a staging temp, and a name that is not UTF-8 is
    /// neither a temp nor a digest. Both are preserved as foreign entries and neither aborts
    /// the sweep.
    #[test]
    fn prune_preserves_lookalike_temps_and_non_utf8_names() {
        use std::os::unix::ffi::OsStrExt;

        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let obsolete = stage_default(&store, src.path());
        store
            .stage_and_promote(
                &[SourceSpec {
                    rel_path: "bin/eidnara-host".to_owned(),
                    source: write_source(src.path(), "launcher-new", b"#successor-binary"),
                    executable: true,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &meta(),
                &BTreeSet::new(),
            )
            .expect("stage successor");
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        let lookalike = generations.join("tmp-backup");
        std::fs::create_dir(&lookalike).expect("lookalike temp");
        std::fs::write(lookalike.join("keep"), b"operator state").expect("lookalike content");
        let uppercase = generations.join("tmp-DEADBEEF00000000");
        std::fs::create_dir(&uppercase).expect("uppercase lookalike");
        let unnamed = generations.join(std::ffi::OsStr::from_bytes(b"\xff\xfe-not-utf8"));
        std::fs::create_dir(&unnamed).expect("non-utf8 entry");

        let report = store
            .prune(&BTreeSet::new())
            .expect("prune sweeps past foreign names");
        assert_eq!(report.removed_temps, 0);
        assert_eq!(report.removed_generations, 1);
        assert_eq!(report.quarantined, 3);
        assert!(
            lookalike.join("keep").is_file(),
            "a tmp- lookalike is preserved"
        );
        assert!(
            uppercase.is_dir(),
            "uppercase hex is not a store-created temp"
        );
        assert!(unnamed.is_dir(), "a non-UTF-8 name is preserved");
        assert!(!generations.join(&obsolete).exists());
    }

    /// A crash between `mkdirat` and `chmodat` under a restrictive umask can leave the
    /// `generations` directory itself without owner access; `open` must repair it rather than
    /// fail on every restart, while a wider mode is still refused.
    #[test]
    fn a_crash_left_generations_directory_is_repaired_on_reopen() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        drop(store);

        std::fs::set_permissions(&generations, std::fs::Permissions::from_mode(0o000))
            .expect("mode 000");
        let reopened = GenerationStore::open(Some(root.path())).expect("reopen repairs mode 000");
        assert_eq!(
            std::fs::metadata(&generations)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        reopened
            .validate(&digest)
            .expect("generation still validates");
        drop(reopened);

        std::fs::set_permissions(&generations, std::fs::Permissions::from_mode(0o755))
            .expect("mode 755");
        assert!(
            matches!(
                GenerationStore::open(Some(root.path())),
                Err(GenerationError::NativePayloadInvalid { .. })
            ),
            "a group- or world-accessible generations directory is refused, not repaired"
        );
        std::fs::set_permissions(&generations, std::fs::Permissions::from_mode(0o700))
            .expect("restore");
    }

    /// A manifest mode with set-ID bits passes owner and byte-equality checks when the file has
    /// matching bits, so the manifest mode itself must be bounded to `0o777`.
    #[test]
    fn a_manifest_recording_special_permission_bits_is_rejected() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        let bytes = std::fs::read(dir.join(GENERATION_MANIFEST_NAME)).expect("manifest");
        let mut manifest: GenerationManifest = serde_json::from_slice(&bytes).expect("decode");
        let bin = manifest
            .files
            .iter_mut()
            .find(|file| file.path == "bin/eidnara-host")
            .expect("launcher entry");
        bin.mode = 0o4700;
        let rewritten = manifest.canonical_bytes();
        let renamed = manifest.digest();
        std::fs::write(dir.join(GENERATION_MANIFEST_NAME), &rewritten).expect("write");
        std::fs::set_permissions(
            dir.join("bin/eidnara-host"),
            std::fs::Permissions::from_mode(0o4700),
        )
        .expect("setuid mode");
        let target = store.root().join(GENERATIONS_DIR_NAME).join(&renamed);
        std::fs::rename(&dir, &target).expect("rename to the new byte hash");

        assert!(matches!(
            store.validate(&renamed),
            Err(GenerationError::NativePayloadInvalid {
                detail: "manifest mode carries special permission bits"
            })
        ));
    }

    /// A crash between `mkdirat` and `chmodat` under a restrictive umask leaves an empty
    /// `tmp-*` directory that cannot be opened for traversal. `prune` must still reclaim it and
    /// keep sweeping the entries sorted after it.
    #[test]
    fn an_unopenable_empty_staging_temp_is_still_pruned() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let obsolete = stage_default(&store, src.path());
        let current = store
            .stage_and_promote(
                &[SourceSpec {
                    rel_path: "bin/eidnara-host".to_owned(),
                    source: write_source(src.path(), "launcher-new", b"#successor-binary"),
                    executable: true,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &meta(),
                &BTreeSet::new(),
            )
            .expect("stage successor");
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        let blocked = generations.join("tmp-0000000000000000");
        std::fs::create_dir(&blocked).expect("blocked temp");
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).expect("mode");

        let report = store
            .prune(&BTreeSet::new())
            .expect("prune reclaims the mode-000 temp");
        assert_eq!(report.removed_temps, 1);
        assert_eq!(report.removed_generations, 1);
        assert!(!blocked.exists(), "the empty unopenable temp is removed");
        assert!(!generations.join(&obsolete).exists());
        assert!(store.validate(&current).is_ok());
    }

    #[test]
    fn owned_discard_is_idempotent_and_never_removes_current_or_other_generations() {
        let root = tempfile::tempdir().unwrap();
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        let current = stage_default(&store, src.path());
        let current_manifest = store.validate(&current).unwrap().manifest;
        let owned = store
            .stage(
                &[SourceSpec {
                    rel_path: "seed".to_owned(),
                    source: write_source(src.path(), "seed", b"owned-seed"),
                    executable: false,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &meta(),
                &BTreeSet::new(),
            )
            .unwrap();
        let owned_manifest = store.validate(&owned).unwrap().manifest;
        let other = store
            .stage(
                &[SourceSpec {
                    rel_path: "other".to_owned(),
                    source: write_source(src.path(), "other", b"other-seed"),
                    executable: false,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &meta(),
                &BTreeSet::new(),
            )
            .unwrap();
        let empty = BTreeSet::new();
        assert!(
            store
                .discard_unselected(&current_manifest, &transaction, &empty)
                .is_err()
        );
        let protected = BTreeSet::from([owned.clone()]);
        assert!(matches!(
            store.discard_unselected(&owned_manifest, &transaction, &protected),
            Err(GenerationError::NativePayloadInvalid {
                detail: "generation is protected"
            })
        ));
        store.validate(&owned).unwrap();
        let profile_path = store.root().join(CURRENT_PROFILE_NAME);
        let profile = std::fs::read(&profile_path).unwrap();
        std::fs::write(&profile_path, br#"{"schema":99}"#).unwrap();
        assert!(matches!(
            store.discard_unselected(&owned_manifest, &transaction, &empty),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        store.validate(&owned).unwrap();
        std::fs::write(&profile_path, &profile).unwrap();
        let manifest_path = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join(&owned)
            .join(GENERATION_MANIFEST_NAME);
        let mut wrong_manifest = owned_manifest.clone();
        wrong_manifest.target = "different-target".to_owned();
        let wrong_bytes = wrong_manifest.canonical_bytes();
        std::fs::write(&manifest_path, &wrong_bytes).unwrap();
        assert!(
            store
                .discard_unselected(&owned_manifest, &transaction, &empty)
                .is_err()
        );
        assert_eq!(std::fs::read(&manifest_path).unwrap(), wrong_bytes);
        std::fs::write(&manifest_path, owned_manifest.canonical_bytes()).unwrap();
        store
            .discard_unselected(&owned_manifest, &transaction, &empty)
            .unwrap();
        store
            .discard_unselected(&owned_manifest, &transaction, &empty)
            .unwrap();
        assert!(store.validate(&owned).is_err());
        store.validate(&current).unwrap();
        store.validate(&other).unwrap();
    }

    type BehindRename = fn(&GenerationStore, &str) -> Result<(), GenerationError>;

    thread_local! {
        /// What a test of this thread runs behind the rename of a generation that is removed, with the temp's name.
        static BEHIND_RENAME: std::cell::Cell<Option<BehindRename>> = const { std::cell::Cell::new(None) };
        /// What a test of this thread runs once, between a sweep's first sync and its first removal.
        static AHEAD_OF_SWEEP: std::cell::Cell<Option<fn(&GenerationStore)>> = const { std::cell::Cell::new(None) };
    }

    pub(super) fn ahead_of_the_sweep(store: &GenerationStore) {
        if let Some(run) = AHEAD_OF_SWEEP.take() {
            run(store);
        }
    }

    pub(super) fn behind_retirement_rename(
        store: &GenerationStore,
        temp_name: &str,
    ) -> Result<(), GenerationError> {
        BEHIND_RENAME
            .get()
            .map_or(Ok(()), |run| run(store, temp_name))
    }

    /// Every name under the store's `generations`, in order.
    fn names(store: &GenerationStore) -> Vec<String> {
        let mut names = read_dir_names(&store.generations_fd).unwrap();
        names.sort();
        names
    }

    /// Stages the one file `name` and selects it for nothing.
    fn stage_one(store: &GenerationStore, src: &Path, name: &str) -> String {
        let sources = [SourceSpec {
            rel_path: name.to_owned(),
            source: write_source(src, name, name.as_bytes()),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        store.stage(&sources, &meta(), &BTreeSet::new()).unwrap()
    }

    /// Plants the staging temp `tmp-<hex>` with a file in a directory of its own, and answers that directory.
    fn plant_temp(store: &GenerationStore, hex: &str) -> PathBuf {
        let temp = store.root().join(GENERATIONS_DIR_NAME);
        let inner = temp.join(format!("{STAGING_TEMP_PREFIX}{hex}")).join("in");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(inner.join("search.sqlite"), b"ended text").unwrap();
        inner
    }

    /// A removal that ends behind its rename, with none to all of the generation's files gone, leaves a temp and nothing
    /// under the digest, and the same removal sent again leaves neither; so does one that is not cut. The renamed directory
    /// still refuses a reader's lock, and does so until an uncut discard has removed it. It rejects a removal under the
    /// digest's own name, a replay that finds the digest gone and leaves the temp for the next stager, a discard without the
    /// lock on the directory, a prune that renames without it, and a prune that leaves the start check of a digest that no
    /// later pass meets.
    #[test]
    fn a_removal_cut_behind_its_rename_ends_when_it_is_sent_again() {
        let files = ["bin/eidnara-host", "notices.txt", GENERATION_MANIFEST_NAME];
        let cuts = [None].into_iter().chain((0..=files.len()).map(Some));
        for (by_prune, cut) in cuts.flat_map(|cut| [(false, cut), (true, cut)]) {
            let case = format!("prune {by_prune}, cut {cut:?}");
            let (root, src) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
            let transaction =
                LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
            let store = store_at(root.path());
            let none = BTreeSet::new();
            let sources = sources_in(src.path());
            let replaced = store.stage(&sources, &meta(), &none).unwrap();
            let manifest = store.validate(&replaced).unwrap().manifest;
            let kept = store.stage_and_promote(&sources[1..], &meta(), &none);
            let kept = kept.unwrap();
            let check = store.root().join(CHECKS_DIR_NAME);
            crate::store_fs::create_owned_dir(&store.root_fd, CHECKS_DIR_NAME).unwrap();
            let check = check.join(format!("{replaced}.v1"));
            std::fs::write(&check, b"").unwrap();
            let remove = || match by_prune {
                false => store.discard_unselected(&manifest, &transaction, &none),
                true => store.prune(&none).map(drop),
            };

            if let Some(gone) = cut {
                BEHIND_RENAME.set(Some(|store, temp_name| {
                    let renamed = open_child_dir(&store.generations_fd, temp_name).unwrap();
                    assert!(pin_dir(&renamed).is_err(), "a reader locks {temp_name}");
                    Err(invalid("cut behind the rename"))
                }));
                let ended = remove();
                BEHIND_RENAME.set(None);
                assert!(
                    matches!(
                        ended,
                        Err(GenerationError::NativePayloadInvalid {
                            detail: "cut behind the rename"
                        })
                    ),
                    "{case}: {ended:?}"
                );
                let mut left = names(&store);
                left.retain(|name| *name != kept);
                let [temp] = &left[..] else {
                    panic!("{case}: {left:?}");
                };
                assert!(is_staging_temp_name(temp), "{case}: {temp}");
                let temp = store.root().join(GENERATIONS_DIR_NAME).join(temp);
                for file in &files[..gone] {
                    std::fs::remove_file(temp.join(file)).unwrap();
                }
            }
            if cut.is_none() && !by_prune {
                AHEAD_OF_SWEEP.set(Some(|store| {
                    let temp = names(store).into_iter().find(|it| is_staging_temp_name(it));
                    let renamed = open_child_dir(&store.generations_fd, &temp.unwrap()).unwrap();
                    assert!(pin_dir(&renamed).is_err(), "a reader locks the temp");
                }));
            }
            remove().unwrap_or_else(|error| panic!("{case}: {error}"));
            assert!(AHEAD_OF_SWEEP.take().is_none(), "{case}");
            assert_eq!(names(&store), std::slice::from_ref(&kept), "{case}");
            assert!(!by_prune || !check.exists(), "{case}");
            store.validate(&kept).unwrap();
        }
    }

    /// The sweep takes each staging temp and nothing else, and neither it nor a discard changes a name under a shared
    /// transaction, nor the sweep beside a deployment profile of an unknown form. It rejects a sweep that takes an
    /// unselected generation or a name of another form, one that a caller beside a live stager can run, and one that
    /// changes a store that `prune` leaves alone.
    #[test]
    fn the_sweep_takes_temps_alone_and_only_under_the_exclusive_transaction() {
        let (root, src) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let store = store_at(root.path());
        let exclusive = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let current = stage_default(&store, src.path());
        let seed = stage_one(&store, src.path(), "search.sqlite");
        let selected = store.select_search(&seed, &exclusive, &mut |_| Ok(()));
        selected.unwrap();
        let unselected = stage_one(&store, src.path(), "unselected");
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        for foreign in [
            "tmp-backup",
            "tmp-DEADBEEF00000000",
            "tmp-0123456789abcdef0",
        ] {
            std::fs::create_dir(generations.join(foreign)).unwrap();
        }
        let kept = names(&store);
        plant_temp(&store, "0123456789abcdef");
        plant_temp(&store, "fedcba9876543210");
        let all = names(&store);
        assert_eq!(all.len(), kept.len() + 2);

        drop(exclusive);
        let shared = LifecycleTransactionLock::acquire_shared(Some(root.path()));
        let shared = shared.unwrap().expect("the shared lock");
        assert!(store.remove_staging_temps(&shared).is_err());
        let manifest = store.validate(&unselected).unwrap().manifest;
        let discarded = store.discard_unselected(&manifest, &shared, &BTreeSet::new());
        assert!(discarded.is_err());
        assert_eq!(names(&store), all);
        drop(shared);

        let exclusive = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let profile_path = store.root().join(CURRENT_PROFILE_NAME);
        let profile = std::fs::read(&profile_path).unwrap();
        std::fs::write(&profile_path, br#"{"schema":99}"#).unwrap();
        assert!(matches!(
            store.remove_staging_temps(&exclusive),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        assert_eq!(names(&store), all);
        std::fs::write(&profile_path, &profile).unwrap();
        let left = store.remove_staging_temps(&exclusive).unwrap();
        assert_eq!((left, names(&store)), (Vec::new(), kept));
        for digest in [current, seed, unselected] {
            store.validate(&digest).unwrap();
        }
    }

    /// Beside a temp that cannot be removed the sweep takes the later ones and hands back the name of that one, and a
    /// discard still removes its generation. It rejects a sweep that ends at the first failure or hides it, and a discard
    /// that fails for a temp.
    #[test]
    fn a_temp_that_cannot_be_removed_is_handed_back_and_stops_no_removal() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (root, src) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let store = store_at(root.path());
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let unselected = stage_one(&store, src.path(), "unselected");
        let manifest = store.validate(&unselected).unwrap().manifest;
        for hex in ["0123456789abcdef", "fedcba9876543210", "00112233aabbccdd"] {
            plant_temp(&store, hex);
        }
        // The sweep takes the names in the order of their listing, so the first of them is the one that stays.
        let (listed, _) = read_dir_names_partitioned(&store.generations_fd).unwrap();
        let stuck = listed.into_iter().find(|name| is_staging_temp_name(name));
        let stuck = stuck.unwrap();
        let inner = store.root().join(GENERATIONS_DIR_NAME).join(&stuck);
        let inner = inner.join("in");
        std::fs::set_permissions(&inner, std::fs::Permissions::from_mode(0o500)).unwrap();

        let left = store.remove_staging_temps(&transaction).unwrap();
        assert_eq!(left, std::slice::from_ref(&stuck));
        let mut both = [stuck.clone(), unselected];
        both.sort();
        assert_eq!(names(&store), both);
        let discarded = store.discard_unselected(&manifest, &transaction, &BTreeSet::new());
        discarded.unwrap();
        assert_eq!(names(&store), [stuck]);

        std::fs::set_permissions(&inner, std::fs::Permissions::from_mode(0o700)).unwrap();
        let left = store.remove_staging_temps(&transaction).unwrap();
        assert_eq!((left, names(&store)), (Vec::new(), Vec::new()));
    }

    /// A generation that production renamed and then cannot remove: the discard ends well with the digest's name gone and
    /// the files under a temp's name, and the same call sent again takes them once they can go. It rejects a discard that
    /// fails for its own temp.
    #[test]
    fn a_generation_that_cannot_be_removed_behind_its_rename_is_left_as_a_temp() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (root, src) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let store = store_at(root.path());
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let none = BTreeSet::new();
        let digest = store
            .stage(&sources_in(src.path()), &meta(), &none)
            .unwrap();
        let manifest = store.validate(&digest).unwrap().manifest;
        BEHIND_RENAME.set(Some(|store, temp_name| {
            let bin = store.root().join(GENERATIONS_DIR_NAME).join(temp_name);
            std::fs::set_permissions(bin.join("bin"), std::fs::Permissions::from_mode(0o500))
                .unwrap();
            Ok(())
        }));
        let discarded = store.discard_unselected(&manifest, &transaction, &none);
        BEHIND_RENAME.set(None);
        discarded.unwrap();
        let left = names(&store);
        assert!(
            left.len() == 1 && is_staging_temp_name(&left[0]),
            "{left:?}"
        );
        let bin = store.root().join(GENERATIONS_DIR_NAME).join(&left[0]);
        let bin = bin.join("bin");
        assert!(bin.join("eidnara-host").is_file());
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
        let discarded = store.discard_unselected(&manifest, &transaction, &none);
        discarded.unwrap();
        assert_eq!(names(&store), Vec::<String>::new());
    }

    /// A sweep whose store is replaced under it is an error and no empty list, which a disable takes for a clean store.
    #[test]
    fn a_sweep_of_a_store_that_is_replaced_under_it_is_refused() {
        let root = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        AHEAD_OF_SWEEP.set(Some(|store| {
            let generations = store.root().join(GENERATIONS_DIR_NAME);
            std::fs::rename(&generations, store.root().join("aside")).unwrap();
            std::fs::create_dir(&generations).unwrap();
            std::fs::set_permissions(&generations, std::fs::Permissions::from_mode(0o700)).unwrap();
            plant_temp(store, "0123456789abcdef");
        }));
        let swept = store.remove_staging_temps(&transaction);
        assert!(
            AHEAD_OF_SWEEP.take().is_none(),
            "the store was not replaced"
        );
        let refused = matches!(
            swept,
            Err(GenerationError::NativePayloadInvalid {
                detail: "lifecycle store was replaced under the mutator"
            })
        );
        assert!(refused, "{swept:?}");
    }

    /// A file or a link under a digest's name is unlinked under that name, behind the check of its owner. It rejects a
    /// prune that gives an entry of a foreign owner a temp's name, which each later sweep would report.
    #[test]
    fn prune_renames_no_file_or_link_under_a_digests_name() {
        let root = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        std::fs::write(generations.join("a".repeat(64)), b"").unwrap();
        std::os::unix::fs::symlink("nowhere", generations.join("b".repeat(64))).unwrap();
        BEHIND_RENAME.set(Some(|_, _| Err(invalid("renamed"))));
        let pruned = store.prune(&BTreeSet::new());
        BEHIND_RENAME.set(None);
        assert_eq!(pruned.unwrap().removed_generations, 2);
        assert_eq!(names(&store), Vec::<String>::new());
    }

    #[test]
    fn pruning_protects_current_lockheld_and_candidate_digests() {
        let root = tempfile::tempdir().expect("root");
        let src_a = tempfile::tempdir().expect("src a");
        let src_b = tempfile::tempdir().expect("src b");
        let store = store_at(root.path());

        let digest_a = stage_default(&store, src_a.path());
        let spec_b = vec![SourceSpec {
            rel_path: "bin/eidnara-host".to_owned(),
            source: write_source(src_b.path(), "launcher", b"#different-binary"),
            executable: true,
            expected_size: None,
            expected_sha256: None,
        }];
        let digest_b = store
            .stage_and_promote(&spec_b, &meta(), &BTreeSet::new())
            .expect("stage b");
        assert_ne!(digest_a, digest_b);

        std::fs::create_dir(
            store
                .root()
                .join(GENERATIONS_DIR_NAME)
                .join("tmp-deadbeef00000000"),
        )
        .expect("temp");
        std::fs::create_dir(store.root().join(GENERATIONS_DIR_NAME).join("not-a-digest"))
            .expect("foreign");

        let mut protected = BTreeSet::new();
        protected.insert(digest_a.clone());
        let report = store.prune(&protected).expect("prune");
        assert_eq!(report.removed_generations, 0);
        assert_eq!(report.removed_temps, 1);
        assert_eq!(report.quarantined, 1);
        assert!(store.validate(&digest_a).is_ok());
        assert!(store.validate(&digest_b).is_ok());

        let report = store.prune(&BTreeSet::new()).expect("prune again");
        assert_eq!(report.removed_generations, 1);
        assert!(store.validate(&digest_a).is_err());
        assert!(store.validate(&digest_b).is_ok());
        assert_eq!(
            store.read_current().expect("read"),
            CurrentProfile::Current(digest_b)
        );
        assert!(
            store
                .root()
                .join(GENERATIONS_DIR_NAME)
                .join("not-a-digest")
                .exists()
        );
    }

    #[test]
    fn same_digest_corrupt_target_is_repaired_only_by_validated_exchange() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let gen_dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        // invalid occupant.
        let bin = gen_dir.join("bin/eidnara-host");
        let mut bytes = std::fs::read(&bin).expect("read");
        bytes[0] ^= 1;
        std::fs::write(&bin, &bytes).expect("corrupt");
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).expect("mode");
        assert!(store.validate(&digest).is_err());

        let mut protected = BTreeSet::new();
        protected.insert(digest.clone());
        assert!(matches!(
            store.stage_and_promote(&sources_in(src.path()), &meta(), &protected),
            Err(GenerationError::NativePayloadInvalid { .. })
        ));
        assert!(store.validate(&digest).is_err(), "target left untouched");

        let repaired = store
            .stage_and_promote(&sources_in(src.path()), &meta(), &BTreeSet::new())
            .expect("repair");
        assert_eq!(repaired, digest);
        store.validate(&digest).expect("repaired target validates");
        let leftovers: Vec<_> = std::fs::read_dir(store.root().join(GENERATIONS_DIR_NAME))
            .expect("dir")
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(STAGING_TEMP_PREFIX)
            })
            .collect();
        assert!(leftovers.is_empty(), "no staging temp survives repair");
    }

    #[test]
    fn interrupted_staging_leaves_the_old_profile_complete() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());

        let temp = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join("tmp-0123456789abcdef");
        std::fs::create_dir(&temp).expect("temp");
        std::fs::write(temp.join("partial"), b"torn").expect("partial");
        assert_eq!(
            store.read_current().expect("read"),
            CurrentProfile::Current(digest.clone())
        );
        store.validate(&digest).expect("old generation is complete");

        // committed profile.
        std::fs::write(
            store.root().join(".current-profile.json.99999.tmp"),
            b"{\"torn\":true}",
        )
        .expect("profile temp");
        assert_eq!(
            store.read_current().expect("read"),
            CurrentProfile::Current(digest)
        );
    }

    #[test]
    fn sources_are_descriptor_validated_and_hardlinks_stage_independent_bytes() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());

        let real = write_source(src.path(), "real", b"bytes");
        let link = src.path().join("sym");
        std::os::unix::fs::symlink(&real, &link).expect("symlink");
        let symlink_spec = vec![SourceSpec {
            rel_path: "bin/x".to_owned(),
            source: link,
            executable: true,
            expected_size: None,
            expected_sha256: None,
        }];
        assert!(matches!(
            store.stage_and_promote(&symlink_spec, &meta(), &BTreeSet::new()),
            Err(GenerationError::NativePayloadInvalid { .. })
        ));

        let traversal = vec![SourceSpec {
            rel_path: "../escape".to_owned(),
            source: real.clone(),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        assert!(
            store
                .stage_and_promote(&traversal, &meta(), &BTreeSet::new())
                .is_err()
        );

        let cache_link = src.path().join("cache-hardlink");
        std::fs::hard_link(&real, &cache_link).expect("hardlink");
        let spec = vec![SourceSpec {
            rel_path: "bin/x".to_owned(),
            source: cache_link,
            executable: true,
            expected_size: None,
            expected_sha256: None,
        }];
        let digest = store
            .stage_and_promote(&spec, &meta(), &BTreeSet::new())
            .expect("stage from hardlink");
        let staged = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join(&digest)
            .join("bin/x");
        let staged_meta = std::fs::metadata(&staged).expect("stat");
        use std::os::unix::fs::MetadataExt;
        assert_eq!(staged_meta.nlink(), 1);
        std::fs::write(&real, b"mutated-after-staging").expect("mutate");
        store
            .validate(&digest)
            .expect("staged bytes are independent");
    }

    /// A file with other names is told by its own path and their number, and only such a file: wrong bytes behind one name,
    /// and a directory, whose link count is above one always, stay an invalid payload. Rejects a store that reads on
    /// beside another name, and one that tells it as damage.
    #[test]
    fn a_file_with_other_names_is_told_by_its_path_and_how_many_names_it_has() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(&root.path().canonicalize().expect("canonical root"));
        let digest = stage_default(&store, src.path());
        let generation = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let judge = || store.read_current().and_then(|_| store.validate(&digest));
        let named = || match judge() {
            Err(GenerationError::OtherNames(path, names)) => Some((path, names)),
            judged => {
                judged.expect("a whole generation");
                None
            }
        };
        let profile = store.root().join(CURRENT_PROFILE_NAME);
        for file in [
            profile.clone(),
            generation.join(GENERATION_MANIFEST_NAME),
            generation.join("bin/eidnara-host"),
        ] {
            let others = [1, 2].map(|name| root.path().join(format!("other-{name}")));
            assert_eq!(named(), None);
            std::fs::hard_link(&file, &others[0]).expect("a second name");
            assert_eq!(named(), Some((file.clone(), 2)));
            std::fs::hard_link(&file, &others[1]).expect("a third name");
            assert_eq!(named(), Some((file.clone(), 3)));
            for other in others {
                std::fs::remove_file(other).expect("the other name goes");
            }
        }
        assert_eq!(named(), None);

        std::fs::write(generation.join("notices.txt"), b"NOTICES").expect("wrong bytes");
        let damaged = judge().map(drop);
        assert!(
            matches!(damaged, Err(GenerationError::NativePayloadInvalid { .. })),
            "{damaged:?}"
        );
        std::fs::remove_file(&profile).expect("the profile goes");
        std::fs::create_dir(&profile).expect("a directory in its place");
        let misplaced = store.read_current();
        assert!(
            matches!(misplaced, Err(GenerationError::NativePayloadInvalid { .. })),
            "{misplaced:?}"
        );
    }

    /// A start that brings the payload replaces a file with other names by one of its own, and the other names keep the old
    /// file. Where a daemon runs from the generation, nothing is replaced, and the answer is the file and not damage.
    #[test]
    fn staging_replaces_a_file_with_other_names_unless_the_generation_is_protected() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(&root.path().canonicalize().expect("canonical root"));
        let digest = stage_default(&store, src.path());
        let generation = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let file = generation.join("notices.txt");
        let other = root.path().join("other");
        std::fs::hard_link(&file, &other).expect("a second name");
        let stage = |protected: &[&str]| {
            let protected = protected
                .iter()
                .map(|digest| (*digest).to_owned())
                .collect();
            store.stage_and_promote(&sources_in(src.path()), &meta(), &protected)
        };

        let kept = stage(&[&digest]);
        assert!(
            matches!(&kept, Err(GenerationError::OtherNames(path, 2)) if *path == file),
            "{kept:?}"
        );
        assert_eq!(stage(&[]).expect("staged anew"), digest);
        store.validate(&digest).expect("a file of its own");
        std::fs::write(&other, b"another day").expect("a write at the other name");
        store.validate(&digest).expect("no write reaches it");

        std::fs::write(&file, b"wrong bytes").expect("damage");
        let damaged = stage(&[&digest]);
        assert!(
            matches!(
                damaged,
                Err(GenerationError::NativePayloadInvalid {
                    detail: "corrupt digest target is protected"
                })
            ),
            "{damaged:?}"
        );
    }

    /// `verify_file_against_entry` must rewind its returned descriptor after hashing its duplicate.
    /// A duplicated descriptor shares the open file description's offset.
    /// Without rewinding, callers read zero bytes from a non-empty verified file.
    #[test]
    fn verified_open_returns_a_readable_descriptor() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let validated = store.validate(&digest).expect("validate");

        let fd = validated
            .open_verified_file("bin/eidnara-host")
            .expect("verified open");
        let mut file = std::fs::File::from(fd);
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).expect("read verified file");
        assert_eq!(bytes, b"#binary-bytes");
    }

    #[test]
    fn manifest_file_discovery_checks_only_the_named_bounded_file() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        std::fs::write(dir.join("bin/eidnara-host"), b"corrupt").unwrap();
        assert!(store.validate(&digest).is_err());
        assert_eq!(
            store.read_manifest_file(&digest, "notices.txt").unwrap(),
            b"notice text"
        );
        for path in ["missing", "../notices.txt", "/notices.txt"] {
            assert!(store.read_manifest_file(&digest, path).is_err(), "{path}");
        }
        std::fs::write(dir.join("notices.txt"), b"NOTICE TEXT").unwrap();
        assert!(matches!(
            store.read_manifest_file(&digest, "notices.txt"),
            Err(GenerationError::NativePayloadInvalid {
                detail: "file hash diverges from the manifest"
            })
        ));

        for size in [MAX_MANIFEST_BYTES, MAX_MANIFEST_BYTES + 1] {
            let sources = [SourceSpec {
                rel_path: "metadata".to_owned(),
                source: write_source(src.path(), "metadata", &vec![b'x'; size]),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            }];
            let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
            let result = store.read_manifest_file(&digest, "metadata");
            if size == MAX_MANIFEST_BYTES {
                assert_eq!(result.unwrap(), vec![b'x'; size]);
            } else {
                assert!(matches!(
                    result,
                    Err(GenerationError::NativePayloadInvalid {
                        detail: "metadata file exceeds size limit"
                    })
                ));
            }
        }
    }

    #[test]
    fn an_oversized_members_file_is_refused_by_its_manifest_size_before_it_is_hashed() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let sources = [SourceSpec {
            rel_path: MEMBERS_FILE_NAME.to_owned(),
            source: write_source(src.path(), "members", &vec![b'x'; MAX_MANIFEST_BYTES + 1]),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        assert!(matches!(
            store.validate(&digest).unwrap().members(),
            Err(GenerationError::NativePayloadInvalid {
                detail: "members file exceeds size limit"
            })
        ));
    }

    #[test]
    fn a_members_file_that_repeats_a_digest_is_refused() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let member = stage_default(&store, src.path());
        let members = serde_json::to_vec(&WireMembers {
            schema: 1,
            members: vec![member.clone(), member],
        })
        .unwrap();
        let sources = [SourceSpec {
            rel_path: MEMBERS_FILE_NAME.to_owned(),
            source: write_source(src.path(), "members", &members),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        assert!(matches!(
            store.validate(&digest).unwrap().members(),
            Err(GenerationError::NativePayloadInvalid {
                detail: "members repeat a digest"
            })
        ));
    }

    #[test]
    fn a_future_schema_record_behind_a_rejected_directory_mode_still_protects_its_members() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let member = stage_default(&store, src.path());
        let members = serde_json::to_vec(&WireMembers {
            schema: 1,
            members: vec![member.clone()],
        })
        .unwrap();
        let sources = [SourceSpec {
            rel_path: MEMBERS_FILE_NAME.to_owned(),
            source: write_source(src.path(), "members", &members),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        let record = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        // Another selection leaves both the record and its member unprotected by any selector.
        let successor = vec![SourceSpec {
            rel_path: "bin/eidnara-host".to_owned(),
            source: write_source(src.path(), "launcher-b", b"#successor-binary"),
            executable: true,
            expected_size: None,
            expected_sha256: None,
        }];
        store
            .stage_and_promote(&successor, &meta(), &BTreeSet::new())
            .unwrap();

        let record_dir = store.root().join(GENERATIONS_DIR_NAME).join(&record);
        let manifest_path = record_dir.join(GENERATION_MANIFEST_NAME);
        let mut value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
        value["schema"] = 7.into();
        std::fs::write(&manifest_path, serde_json::to_vec(&value).unwrap()).unwrap();
        std::fs::set_permissions(&record_dir, std::fs::Permissions::from_mode(0o750)).unwrap();

        let report = store.prune(&BTreeSet::new()).unwrap();
        assert_eq!(report.removed_generations, 0);
        assert!(report.quarantined >= 1);
        assert!(
            store.validate(&member).is_ok(),
            "the member the record may name stays"
        );
        assert!(matches!(
            store.discard_unselected(
                &store.manifest(&member).unwrap(),
                &LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap(),
                &BTreeSet::new()
            ),
            Err(GenerationError::UnsupportedStateSchema)
        ));
    }

    #[test]
    fn verified_file_reads_return_whole_payloads_above_the_metadata_limit() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        // Larger than the metadata cap and not a multiple of any read chunk.
        let payload: Vec<u8> = (0..(3 * MAX_MANIFEST_BYTES + 17))
            .map(|i| (i % 251) as u8)
            .collect();
        let sources = [SourceSpec {
            rel_path: "rows.f32".to_owned(),
            source: write_source(src.path(), "rows", &payload),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        let generation = store.validate(&digest).unwrap();
        assert_eq!(generation.read_verified_file("rows.f32").unwrap(), payload);
        assert!(generation.read_verified_file("missing").is_err());
        assert!(matches!(
            store.read_manifest_file(&digest, "rows.f32"),
            Err(GenerationError::NativePayloadInvalid {
                detail: "metadata file exceeds size limit"
            })
        ));

        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let mut grown = payload.clone();
        grown.push(0);
        std::fs::write(dir.join("rows.f32"), &grown).unwrap();
        assert!(generation.read_verified_file("rows.f32").is_err());
    }

    #[test]
    fn retained_descriptors_are_taken_once_and_rechecked_for_shape() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let payload: Vec<u8> = (0..(MAX_MANIFEST_BYTES + 5))
            .map(|i| (i % 249) as u8)
            .collect();
        let sources = ["codes.int8", "rows.f32"].map(|name| SourceSpec {
            rel_path: name.to_owned(),
            source: write_source(src.path(), name, &payload),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        });
        let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let retained = || {
            store
                .validate_streaming(&digest, &[])
                .and_then(|pending| pending.finish([]))
                .unwrap()
        };

        let mut generation = retained();
        assert_eq!(
            read_all(generation.take_verified_file("rows.f32").unwrap()),
            payload
        );
        assert!(
            generation.take_verified_file("rows.f32").is_err(),
            "a descriptor is taken once"
        );
        assert!(generation.take_verified_file("missing").is_err());

        // The retained descriptor's shape is checked when it is taken, not only when it was hashed.
        let mut generation = retained();
        let codes = dir.join("codes.int8");
        std::fs::set_permissions(&codes, std::fs::Permissions::from_mode(0o640)).unwrap();
        assert!(generation.take_verified_file("codes.int8").is_err());
        std::fs::set_permissions(&codes, std::fs::Permissions::from_mode(0o600)).unwrap();

        // A path renamed over after validation leaves the hashed inode unlinked, which the shape check refuses.
        let mut generation = retained();
        let replacement = dir.join("replacement");
        std::fs::write(&replacement, &payload).unwrap();
        std::fs::set_permissions(&replacement, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::rename(&replacement, dir.join("rows.f32")).unwrap();
        assert!(generation.take_verified_file("rows.f32").is_err());

        // A file grown after validation diverges from its manifest size.
        let mut generation = retained();
        std::fs::OpenOptions::new()
            .append(true)
            .open(&codes)
            .and_then(|mut file| std::io::Write::write_all(&mut file, &[0]))
            .unwrap();
        assert!(generation.take_verified_file("codes.int8").is_err());

        // Plain validation retains nothing to take.
        std::fs::write(&codes, &payload).unwrap();
        let mut generation = store.validate(&digest).unwrap();
        assert!(generation.take_verified_file("codes.int8").is_err());
    }

    fn read_all(fd: OwnedFd) -> Vec<u8> {
        let mut bytes = Vec::new();
        std::fs::File::from(fd).read_to_end(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn streamed_files_are_hashed_as_read_and_checked_when_validation_finishes() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let payload: Vec<u8> = (0..(MAX_MANIFEST_BYTES + 5))
            .map(|i| (i % 241) as u8)
            .collect();
        let sources = ["codes.int8", "rows.f32"].map(|name| SourceSpec {
            rel_path: name.to_owned(),
            source: write_source(src.path(), name, &payload),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        });
        let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        let rows = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join(&digest)
            .join("rows.f32");

        // A stream read in part is hashed to its end, and its descriptor returns rewound.
        let mut pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        assert!(
            pending.stream("codes.int8").is_err(),
            "a hashed file has no stream"
        );
        let mut stream = pending.stream("rows.f32").unwrap();
        assert!(
            pending.stream("rows.f32").is_err(),
            "a stream is taken once"
        );
        let mut head = vec![0u8; 1000];
        stream.read_exact(&mut head).unwrap();
        assert_eq!(head, payload[..1000]);
        assert_eq!(stream.size(), payload.len() as u64);
        let mut generation = pending.finish([stream]).unwrap();
        assert_eq!(
            read_all(generation.take_verified_file("rows.f32").unwrap()),
            payload
        );
        assert_eq!(
            read_all(generation.take_verified_file("codes.int8").unwrap()),
            payload
        );

        // The rest of a stream is the bytes up to its manifest size.
        let mut pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        let mut stream = pending.stream("rows.f32").unwrap();
        stream.read_exact(&mut head).unwrap();
        assert_eq!(stream.read_rest().unwrap(), payload[1000..]);
        assert!(pending.finish([stream]).is_ok());

        // A streamed file read to its end, or never streamed, verifies; a stream cannot read past the file.
        let mut pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        let mut stream = pending.stream("rows.f32").unwrap();
        let mut all = vec![0u8; payload.len()];
        stream.read_exact(&mut all).unwrap();
        assert_eq!(
            stream.read_exact(&mut [0u8]).unwrap_err().kind(),
            std::io::ErrorKind::UnexpectedEof
        );
        assert!(pending.finish([stream]).is_ok());
        let pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        assert!(pending.finish([]).is_ok());

        // A stream taken and dropped leaves its file unhashed, so validation cannot finish.
        let mut pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        drop(pending.stream("rows.f32").unwrap());
        assert!(pending.finish([]).is_err());

        // A streamed file's bytes are proven only when validation finishes.
        let mut changed = payload.clone();
        changed[payload.len() - 1] ^= 1;
        std::fs::write(&rows, &changed).unwrap();
        assert!(store.validate(&digest).is_err());
        let mut pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        let mut stream = pending.stream("rows.f32").unwrap();
        stream.read_exact(&mut head).unwrap();
        assert!(pending.finish([stream]).is_err());
        let pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
        assert!(pending.finish([]).is_err());

        // A file that grows after validation fails to finish, whether its stream was read to the end or not.
        for read_first in [true, false] {
            std::fs::write(&rows, &payload).unwrap();
            let mut pending = store.validate_streaming(&digest, &["rows.f32"]).unwrap();
            let mut stream = pending.stream("rows.f32").unwrap();
            std::fs::OpenOptions::new()
                .append(true)
                .open(&rows)
                .and_then(|mut file| std::io::Write::write_all(&mut file, &[0]))
                .unwrap();
            if read_first {
                stream.read_rest().unwrap();
            }
            assert!(
                matches!(
                    pending.finish([stream]),
                    Err(GenerationError::NativePayloadInvalid {
                        detail: "file grew past its manifest size"
                    })
                ),
                "read first: {read_first}"
            );
        }
    }

    /// Persisted manifest bytes must equal the canonical serialization of the decoded manifest.
    /// Otherwise, raw-byte and canonical-form hashes give one manifest different generation identities.
    /// The generation directory name hashes the raw manifest bytes.
    /// `manifest.digest()` hashes the manifest's canonical serialization.
    #[test]
    fn noncanonically_encoded_manifests_are_rejected() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        // Reserializing through `serde_json::Value` sorts keys and can change their declaration order.
        // Renaming the generation to the hash of the reserialized bytes preserves digest binding.
        let canonical = std::fs::read(dir.join(GENERATION_MANIFEST_NAME)).expect("manifest");
        let value: serde_json::Value = serde_json::from_slice(&canonical).expect("decode");
        let reordered = serde_json::to_vec(&value).expect("reencode");
        assert_ne!(reordered, canonical, "key order must actually differ");
        let renamed = hex(&sha2::Sha256::digest(&reordered));
        std::fs::write(dir.join(GENERATION_MANIFEST_NAME), &reordered).expect("write");
        let target = store.root().join(GENERATIONS_DIR_NAME).join(&renamed);
        std::fs::rename(&dir, &target).expect("rename to the new byte hash");

        let Err(err) = store.validate(&renamed) else {
            panic!("a noncanonically encoded manifest must be refused");
        };
        assert!(matches!(err, GenerationError::NativePayloadInvalid { .. }));
    }

    /// `renameat` can replace an existing empty directory; protected digests must be refused before rename.
    /// after it.
    #[test]
    fn an_empty_protected_digest_target_is_never_replaced() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        std::fs::remove_dir_all(&dir).expect("remove");
        std::fs::create_dir(&dir).expect("recreate empty");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).expect("mode");

        let protected: BTreeSet<String> = [digest.clone()].into_iter().collect();
        let err = store
            .stage_and_promote(&sources_in(src.path()), &meta(), &protected)
            .expect_err("a protected corrupt occupant is untouched");
        assert!(matches!(err, GenerationError::NativePayloadInvalid { .. }));
        assert!(dir.is_dir(), "the protected occupant must still be there");
        assert_eq!(
            std::fs::read_dir(&dir).expect("read").count(),
            0,
            "the occupant is preserved as found, not repaired"
        );
    }

    #[test]
    fn nested_staged_directories_survive_validation() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let specs = vec![
            SourceSpec {
                rel_path: "a/b/c/deep".to_owned(),
                source: write_source(src.path(), "deep", b"deep bytes"),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            },
            SourceSpec {
                rel_path: "a/b/sibling".to_owned(),
                source: write_source(src.path(), "sibling", b"sibling bytes"),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            },
        ];
        let digest = store
            .stage_and_promote(&specs, &meta(), &BTreeSet::new())
            .expect("stage nested");
        let validated = store.validate(&digest).expect("validate nested");
        assert_eq!(validated.manifest.files.len(), 2);
    }

    /// `validate` rejects a symlink by its own entry type so a link to an empty directory cannot pass as an empty subtree.
    #[test]
    fn a_symlink_to_a_directory_fails_validation() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let empty = src.path().join("empty-target");
        std::fs::create_dir(&empty).expect("empty target");
        std::os::unix::fs::symlink(&empty, dir.join("linked")).expect("symlink");

        let Err(err) = store.validate(&digest) else {
            panic!("a symlink inside a generation must be refused");
        };
        assert!(matches!(err, GenerationError::NativePayloadInvalid { .. }));
    }

    /// An existing untrusted store must be distinguished from an absent store; reporting it as unstaged would prescribe payload installation instead of investigation.
    #[test]
    fn probe_separates_an_absent_store_from_an_insecure_one() {
        let root = tempfile::tempdir().expect("root");
        assert!(
            GenerationStore::open_probe(Some(root.path()))
                .expect("absent probe")
                .is_none(),
            "an uncreated store is absence, not a trust failure"
        );

        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        stage_default(&store, src.path());
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        std::fs::set_permissions(&generations, std::fs::Permissions::from_mode(0o707))
            .expect("widen mode");

        let Err(err) = GenerationStore::open_probe(Some(root.path())) else {
            panic!("an insecure generations directory must fail closed");
        };
        assert!(matches!(err, GenerationError::NativePayloadInvalid { .. }));
    }

    /// Opening a store whose `generations` name is a symlink must fail closed
    /// `umask` normalization may run only when `mkdirat` created the entry, because it operates by pathname.
    /// `umask` normalization may run only when `mkdirat` created the entry.
    #[test]
    fn a_symlinked_generations_name_is_rejected_without_mutating_its_target() {
        let root = tempfile::tempdir().expect("root");
        let outside = tempfile::tempdir().expect("outside");
        let victim = outside.path().join("victim");
        std::fs::create_dir(&victim).expect("victim");
        std::fs::set_permissions(&victim, std::fs::Permissions::from_mode(0o755)).expect("mode");

        let lifecycle = root.path().join("eidnara").join("lifecycle");
        std::fs::create_dir_all(&lifecycle).expect("lifecycle root");
        std::os::unix::fs::symlink(&victim, lifecycle.join(GENERATIONS_DIR_NAME)).expect("symlink");

        let Err(err) = GenerationStore::open(Some(root.path())) else {
            panic!("a symlinked generations name must fail closed");
        };
        assert!(matches!(err, GenerationError::NativePayloadInvalid { .. }));
        assert_eq!(
            std::fs::metadata(&victim)
                .expect("victim still there")
                .permissions()
                .mode()
                & 0o777,
            0o755,
            "the symlink target's mode must be untouched"
        );
    }

    /// The quarantined occupant is excluded from `protected`, so the quarantine rule alone must prevent exchange-repair.
    #[test]
    fn undecodable_digest_occupants_are_never_repaired() {
        let mut oversized = br#"{"schema":2,"pad":""#.to_vec();
        oversized.resize(oversized.len() + MAX_MANIFEST_BYTES, b'x');
        oversized.extend_from_slice(br#""}"#);
        for (label, occupant) in [
            (
                "unknown schema",
                br#"{"schema":2,"unknown_future_field":true}"#.to_vec(),
            ),
            ("oversized manifest", oversized),
        ] {
            let root = tempfile::tempdir().expect("root");
            let src = tempfile::tempdir().expect("src");
            let store = store_at(root.path());
            let digest = stage_default(&store, src.path());
            let manifest = store
                .root()
                .join(GENERATIONS_DIR_NAME)
                .join(&digest)
                .join(GENERATION_MANIFEST_NAME);
            std::fs::write(&manifest, &occupant).expect("quarantine the occupant");

            assert!(
                matches!(
                    store.validate(&digest),
                    Err(GenerationError::UnsupportedStateSchema)
                ),
                "{label}"
            );
            // The same sources reproduce `digest`, so promotion targets the quarantined occupant.
            let err = store
                .stage_and_promote(&sources_in(src.path()), &meta(), &BTreeSet::new())
                .expect_err("a quarantined occupant must not be repaired");
            assert!(
                matches!(err, GenerationError::UnsupportedStateSchema),
                "{label}: {err:?}"
            );
            assert_eq!(
                std::fs::read(&manifest).expect("occupant still there"),
                occupant,
                "{label}: quarantined bytes must be preserved exactly"
            );
        }
    }

    #[test]
    fn confirm_staged_confirms_only_a_valid_occupant_under_the_exclusive_transaction() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let confirm = |transaction: &LifecycleTransactionLock, digest: &str| {
            let mut events = Vec::new();
            let result = store.confirm_staged(digest, transaction, &mut |event| {
                events.push(event);
                Ok(())
            });
            let result = result.map(|confirmed| confirmed.is_some());
            (result, events)
        };
        // The exclusive acquisition creates the coordination root the shared probe needs.
        drop(LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap());
        let shared = LifecycleTransactionLock::acquire_shared(Some(root.path()))
            .expect("probe")
            .expect("shared lock");
        let (result, events) = confirm(&shared, &digest);
        assert!(
            matches!(result, Err(GenerationError::NativePayloadInvalid { .. })),
            "{result:?}"
        );
        assert!(events.is_empty(), "a shared transaction confirms nothing");
        drop(shared);
        let exclusive = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();

        let (result, events) = confirm(&exclusive, &digest);
        assert!(matches!(result, Ok(true)), "{result:?}");
        assert_eq!(
            events,
            [
                StageEvent::BeforeGenerationsSync,
                StageEvent::AfterGenerationsSync
            ]
        );

        let missing = "0".repeat(64);
        let (result, events) = confirm(&exclusive, &missing);
        assert!(matches!(result, Ok(false)), "{result:?}");
        assert!(events.is_empty(), "a missing generation is not synced");

        let gen_dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        let bin = gen_dir.join("bin/eidnara-host");
        let mut bytes = std::fs::read(&bin).expect("read");
        bytes[0] ^= 1;
        std::fs::write(&bin, &bytes).expect("corrupt");
        let (result, events) = confirm(&exclusive, &digest);
        assert!(matches!(result, Ok(false)), "{result:?}");
        assert!(events.is_empty(), "a corrupt occupant is left to repair");

        let manifest = gen_dir.join(GENERATION_MANIFEST_NAME);
        let occupant = br#"{"schema":2,"unknown_future_field":true}"#.to_vec();
        std::fs::write(&manifest, &occupant).expect("quarantine the occupant");
        let (result, events) = confirm(&exclusive, &digest);
        assert!(
            matches!(result, Err(GenerationError::UnsupportedStateSchema)),
            "{result:?}"
        );
        assert!(events.is_empty());
        assert_eq!(std::fs::read(&manifest).expect("occupant"), occupant);

        let other = tempfile::tempdir().expect("other root");
        let other_src = tempfile::tempdir().expect("other src");
        let other_store = store_at(other.path());
        let valid = stage_default(&other_store, other_src.path());
        let profile = other_store.root().join(CURRENT_PROFILE_NAME);
        std::fs::write(&profile, br#"{"schema":9,"future":"state"}"#).expect("profile");
        let other_tx = LifecycleTransactionLock::acquire_exclusive(Some(other.path())).unwrap();
        let mut events = Vec::new();
        let result = other_store.confirm_staged(&valid, &other_tx, &mut |event| {
            events.push(event);
            Ok(())
        });
        let result = result.map(|confirmed| confirmed.is_some());
        assert!(
            matches!(result, Err(GenerationError::UnsupportedStateSchema)),
            "a quarantined profile blocks confirmation: {result:?}"
        );
        assert!(events.is_empty());
    }

    fn age_past_stale_threshold(path: &Path) {
        let old = SystemTime::now() - STALE_PROFILE_TEMP_AFTER * 2;
        let secs = old
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("epoch")
            .as_secs();
        let stamp = rustix::fs::Timespec {
            tv_sec: secs as _,
            tv_nsec: 0,
        };
        rustix::fs::utimensat(
            rustix::fs::CWD,
            path,
            &rustix::fs::Timestamps {
                last_access: stamp,
                last_modification: stamp,
            },
            AtFlags::SYMLINK_NOFOLLOW,
        )
        .expect("age entry");
    }

    /// `prune` reclaims a stale profile temp and leaves younger and unrelated temps alone.
    #[test]
    fn prune_sweeps_stale_profile_temps_only() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        stage_default(&store, src.path());

        let stale = store.root().join(format!(
            "{PROFILE_TEMP_PREFIX}0011223344556677{PROFILE_TEMP_SUFFIX}"
        ));
        std::fs::write(&stale, b"{\"torn\":true}").expect("stale temp");
        age_past_stale_threshold(&stale);
        let live = store.root().join(format!(
            "{PROFILE_TEMP_PREFIX}8899aabbccddeeff{PROFILE_TEMP_SUFFIX}"
        ));
        std::fs::write(&live, b"{\"torn\":true}").expect("live temp");
        let unrelated = store.root().join(".other.tmp");
        std::fs::write(&unrelated, b"x").expect("unrelated temp");
        age_past_stale_threshold(&unrelated);

        let report = store.prune(&BTreeSet::new()).expect("prune");
        assert_eq!(report.removed_profile_temps, 1);
        assert!(!stale.exists(), "the stale profile temp is reclaimed");
        assert!(
            live.exists(),
            "a young profile temp may belong to a live writer"
        );
        assert!(unrelated.exists(), "only profile temps are swept");
        assert!(matches!(
            store.read_current().expect("read"),
            CurrentProfile::Current(_)
        ));
    }

    #[test]
    fn search_profile_does_not_repoint_host_and_pins_exclude_prune_and_exchange() {
        let root = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        let host = stage_default(&store, src.path());
        let host_bytes = std::fs::read(store.root().join(CURRENT_PROFILE_NAME)).unwrap();
        let sources = [SourceSpec {
            rel_path: "search.sqlite".to_owned(),
            source: write_source(src.path(), "search", b"seed"),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        let search = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        store
            .select_search(&search, &transaction, &mut |_| Ok(()))
            .unwrap();
        assert_eq!(
            std::fs::read(store.root().join(CURRENT_PROFILE_NAME)).unwrap(),
            host_bytes
        );
        assert_eq!(store.read_current().unwrap(), CurrentProfile::Current(host));
        let pin = store.validate(&search).unwrap();
        pin.pin().unwrap();
        store
            .select_search(&pin.digest, &transaction, &mut |_| Ok(()))
            .unwrap();
        store.prune(&BTreeSet::new()).unwrap();
        assert!(
            store
                .discard_unselected(&pin.manifest, &transaction, &BTreeSet::new())
                .is_err()
        );
        std::fs::remove_file(store.root().join(SEARCH_PROFILE_NAME)).unwrap();
        store.prune(&BTreeSet::new()).unwrap();
        assert!(
            store
                .discard_unselected(&pin.manifest, &transaction, &BTreeSet::new())
                .is_err()
        );
        std::fs::write(
            store
                .root()
                .join(GENERATIONS_DIR_NAME)
                .join(&search)
                .join("search.sqlite"),
            b"bad",
        )
        .unwrap();
        assert!(store.stage(&sources, &meta(), &BTreeSet::new()).is_err());
        drop(pin);
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap().removed_generations,
            1
        );
    }

    #[test]
    fn prune_removes_an_owned_file_or_symlink_occupying_a_generation_name() {
        let root = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        stage_default(&store, src.path());
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        let file = generations.join("a".repeat(64));
        let link = generations.join("b".repeat(64));
        std::fs::write(&file, b"not a directory").unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        store.prune(&BTreeSet::new()).unwrap();
        assert!(!file.exists());
        assert!(std::fs::symlink_metadata(&link).is_err());
    }

    #[test]
    fn prune_reports_an_unopenable_generation_and_still_removes_the_others() {
        use std::os::unix::fs::PermissionsExt;
        if rustix::process::geteuid().is_root() {
            return;
        }
        let root = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        stage_default(&store, src.path());
        let mut staged = Vec::new();
        for (name, bytes) in [("first", b"one".as_slice()), ("second", b"two".as_slice())] {
            let sources = [SourceSpec {
                rel_path: "search.sqlite".to_owned(),
                source: write_source(src.path(), name, bytes),
                executable: false,
                expected_size: None,
                expected_sha256: None,
            }];
            staged.push(store.stage(&sources, &meta(), &BTreeSet::new()).unwrap());
        }
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        // `prune` visits entries in enumeration order; the unopenable one must come first.
        let (names, _) =
            crate::store_fs::read_dir_names_partitioned(&store.generations_fd).unwrap();
        let first = names.iter().find(|name| staged.contains(name)).unwrap();
        let later = staged.iter().find(|name| *name != first).unwrap();
        let unopenable = generations.join(first);
        std::fs::set_permissions(&unopenable, std::fs::Permissions::from_mode(0o000)).unwrap();
        let result = store.prune(&BTreeSet::new());
        std::fs::set_permissions(&unopenable, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(result.is_err(), "{result:?}");
        assert!(unopenable.join("search.sqlite").is_file());
        assert!(!generations.join(later).exists());
    }

    #[test]
    fn directory_mode_corruption_does_not_bypass_live_generation_pins() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        stage_default(&store, src.path());
        let sources = [SourceSpec {
            rel_path: "search.sqlite".to_owned(),
            source: write_source(src.path(), "search", b"seed"),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        }];
        let search = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        let pin = store.validate(&search).unwrap();
        pin.pin().unwrap();
        let home = store.root().join(GENERATIONS_DIR_NAME).join(&search);
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o1700)).unwrap();
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap().removed_generations,
            0
        );
        assert!(home.join("search.sqlite").is_file());
        assert!(store.stage(&sources, &meta(), &BTreeSet::new()).is_err());
        assert!(home.join("search.sqlite").is_file());
        drop(pin);
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap().removed_generations,
            1
        );
    }

    #[test]
    fn a_manifest_only_pin_holds_a_generation_against_prune_without_proving_its_files() {
        let root = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        let member = stage_default(&store, src.path());
        let members = serde_json::to_vec(&WireMembers {
            schema: 1,
            members: vec![member.clone()],
        })
        .unwrap();
        let record = store
            .stage(
                &[
                    SourceSpec {
                        rel_path: MEMBERS_FILE_NAME.to_owned(),
                        source: write_source(src.path(), "members", &members),
                        executable: false,
                        expected_size: None,
                        expected_sha256: None,
                    },
                    SourceSpec {
                        rel_path: "record.json".to_owned(),
                        source: write_source(src.path(), "record", b"{\"record\":true}"),
                        executable: false,
                        expected_size: None,
                        expected_sha256: None,
                    },
                ],
                &meta(),
                &BTreeSet::new(),
            )
            .unwrap();
        assert!(store.pin("not-a-digest").is_err());
        assert!(store.pin(&"0".repeat(64)).is_err(), "an absent generation");

        // The pin reads only the manifest: a payload corrupted afterwards is still pinned, and it is `validate` that refuses it.
        std::fs::write(
            store
                .root()
                .join(GENERATIONS_DIR_NAME)
                .join(&record)
                .join("record.json"),
            b"{\"record\":false}",
        )
        .unwrap();
        let pin = store.pin(&record).unwrap();
        assert_eq!(pin.digest, record);
        assert_eq!(pin.members().unwrap(), vec![member.clone()]);
        assert!(store.validate(&record).is_err());
        let record_bytes: u64 = pin.manifest.files.iter().map(|file| file.size).sum();

        let report = store.prune(&BTreeSet::new()).unwrap();
        assert_eq!(
            (
                report.removed_generations,
                report.retained_pinned,
                report.retained_bytes
            ),
            (0, 1, record_bytes)
        );
        assert!(
            rustix::fs::flock(
                open_child_dir(&store.generations_fd, &record).unwrap(),
                rustix::fs::FlockOperation::NonBlockingLockExclusive
            )
            .is_err(),
            "a competing exclusive lock fails while the pin lives"
        );
        drop(pin);
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap().removed_generations,
            1
        );
    }

    /// A generation holding only a manifest; its declared sizes have no files behind them.
    fn write_manifest_only(store: &GenerationStore, sizes: &[u64]) -> String {
        let manifest = GenerationManifest {
            schema: 1,
            target: meta().target,
            release_contract_sha256: meta().release_contract_sha256,
            inputs_lock_sha256: meta().inputs_lock_sha256,
            source_payload_manifest_sha256: None,
            files: sizes
                .iter()
                .enumerate()
                .map(|(index, size)| ManifestFile {
                    path: format!("file-{index}"),
                    mode: 0o600,
                    size: *size,
                    sha256: "0".repeat(64),
                })
                .collect(),
        };
        let digest = manifest.digest();
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);
        std::fs::create_dir(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        let path = dir.join(GENERATION_MANIFEST_NAME);
        std::fs::write(&path, manifest.canonical_bytes()).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        digest
    }

    #[test]
    fn retained_bytes_saturate_on_manifests_whose_declared_sizes_overflow() {
        let root = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        // One generation overflows on its own; the other two overflow only when added together.
        let alone = write_manifest_only(&store, &[u64::MAX, 1]);
        let first = write_manifest_only(&store, &[u64::MAX - 1]);
        let second = write_manifest_only(&store, &[2, 3]);
        let pins: Vec<PinnedGeneration> = [&alone, &first, &second]
            .into_iter()
            .map(|digest| store.pin(digest).unwrap())
            .collect();

        let report = store.prune(&BTreeSet::new()).unwrap();
        assert_eq!(report.removed_generations, 0);
        assert_eq!(report.retained_pinned, 3);
        assert_eq!(report.retained_bytes, u64::MAX);
        drop(pins);
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap().removed_generations,
            3
        );
    }

    #[test]
    fn unknown_search_selector_schema_blocks_selection_and_reclamation() {
        let root = tempfile::tempdir().unwrap();
        let src = tempfile::tempdir().unwrap();
        let store = store_at(root.path());
        let digest = stage_default(&store, src.path());
        let other = store
            .stage(
                &[SourceSpec {
                    rel_path: "other".to_owned(),
                    source: write_source(src.path(), "other", b"other"),
                    executable: false,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &meta(),
                &BTreeSet::new(),
            )
            .unwrap();
        let profile = std::fs::read(store.root().join(CURRENT_PROFILE_NAME)).unwrap();
        write_new_file(
            &store.root_fd,
            SEARCH_PROFILE_NAME,
            br#"{"schema":999,"current":"unknown"}"#,
            0o600,
        )
        .unwrap();
        let transaction = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        assert_eq!(
            store.read_search_current().unwrap(),
            CurrentProfile::Quarantined
        );
        assert!(matches!(
            store.select_search(&digest, &transaction, &mut |_| Ok(())),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        let staging_temp = store
            .root()
            .join(GENERATIONS_DIR_NAME)
            .join(format!("{STAGING_TEMP_PREFIX}0011223344556677"));
        std::fs::create_dir(&staging_temp).unwrap();
        let profile_temp = store.root().join(format!(
            "{PROFILE_TEMP_PREFIX}0011223344556677{PROFILE_TEMP_SUFFIX}"
        ));
        std::fs::write(&profile_temp, b"{\"torn\":true}").unwrap();
        age_past_stale_threshold(&profile_temp);
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap(),
            PruneReport {
                quarantined: 1,
                removed_temps: 1,
                removed_profile_temps: 1,
                removed_generations: 0,
                retained_pinned: 0,
                retained_bytes: 0,
            }
        );
        assert!(!staging_temp.exists());
        assert!(!profile_temp.exists());
        assert_eq!(
            std::fs::read(store.root().join(CURRENT_PROFILE_NAME)).unwrap(),
            profile
        );
        store.validate(&other).unwrap();
        store.validate(&digest).unwrap();
        // Each quarantined owner selector is one entry needing intervention, so two count as two.
        write_new_file(
            &store.root_fd,
            VECTOR_PROFILE_NAME,
            br#"{"schema":999,"current":"unknown"}"#,
            0o600,
        )
        .unwrap();
        assert_eq!(
            store.prune(&BTreeSet::new()).unwrap(),
            PruneReport {
                quarantined: 2,
                removed_temps: 0,
                removed_profile_temps: 0,
                removed_generations: 0,
                retained_pinned: 0,
                retained_bytes: 0,
            }
        );
        store.validate(&other).unwrap();
        store.validate(&digest).unwrap();
        std::fs::write(
            store.root().join(CURRENT_PROFILE_NAME),
            br#"{"schema":999,"current":"unknown"}"#,
        )
        .unwrap();
        assert!(matches!(
            store.prune(&BTreeSet::new()),
            Err(GenerationError::UnsupportedStateSchema)
        ));
        store.validate(&other).unwrap();
        store.validate(&digest).unwrap();
    }

    #[test]
    fn streaming_every_file_checks_shape_and_defers_each_hash_to_finish() {
        let root = tempfile::tempdir().expect("root");
        let src = tempfile::tempdir().expect("src");
        let store = store_at(root.path());
        let sources = [
            ("a.json", b"first".as_slice()),
            ("b.json", b"second".as_slice()),
        ]
        .map(|(name, bytes)| SourceSpec {
            rel_path: name.to_owned(),
            source: write_source(src.path(), name, bytes),
            executable: false,
            expected_size: None,
            expected_sha256: None,
        });
        let digest = store.stage(&sources, &meta(), &BTreeSet::new()).unwrap();
        let dir = store.root().join(GENERATIONS_DIR_NAME).join(&digest);

        let mut pending = store.validate_streaming_all(&digest).unwrap();
        assert_eq!(pending.manifest().files.len(), 2);
        let mut stream = pending.stream("a.json").unwrap();
        assert_eq!(stream.read_rest().unwrap(), b"first");
        let mut generation = pending.finish([stream]).unwrap();
        assert_eq!(
            read_all(generation.take_verified_file("b.json").unwrap()),
            b"second"
        );

        // Bytes changed in place keep the file's shape, so validation succeeds and only finishing refuses them.
        std::fs::write(dir.join("b.json"), b"SECOND").unwrap();
        let pending = store.validate_streaming_all(&digest).unwrap();
        assert_eq!(pending.manifest().files[1].path, "b.json");
        assert!(matches!(
            pending.finish([]),
            Err(GenerationError::NativePayloadInvalid {
                detail: "file hash diverges from the manifest"
            })
        ));
        std::fs::write(dir.join("b.json"), b"second").unwrap();

        // Shape and inventory are still checked before any stream is handed out.
        std::fs::write(dir.join("b.json"), b"second!").unwrap();
        assert!(store.validate_streaming_all(&digest).is_err());
        std::fs::write(dir.join("b.json"), b"second").unwrap();
        std::fs::write(dir.join("stray"), b"x").unwrap();
        assert!(store.validate_streaming_all(&digest).is_err());
    }
}
