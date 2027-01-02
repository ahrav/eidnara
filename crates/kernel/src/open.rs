use context_core::canonical_json::is_lower_hex;
use lease::{FileLeaseStore, HeldFileLease, LeaseError, LeaseKey, protect_file};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior};
use rustix::fs::{Advice, OFlags};
use std::fmt;
use std::fs::{self, File};
use std::io::{ErrorKind, Read, Sink, sink};
use std::num::NonZeroU64;
use std::os::unix::fs::FileExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use super::schema::{
    KERNEL_APPLICATION_ID, KERNEL_FORMAT_EPOCH, apply_kernel_schema, kernel_schema_digest,
    kernel_schema_object_inventory,
};
use crate::commit_record::{COMMIT_RECORD_NAME, CommitRecord};
use crate::durable_fs::sync_directory;
use crate::pooled::{PooledConnection, SlotState};
use crate::sqlite_runtime::{
    SqliteEngineIdentity, compute_marker_digest, evaluate_sqlite_runtime_gate,
    probe_sqlite_engine_identity_off_path,
};
use crate::{CachedSql, current_time_ms, map_sqlite, map_sqlite_to_io};

const BUSY_TIMEOUT_MS: i64 = 5_000; // No shorter than the daemon's `PREVIEW_WAIT`, which relies on it.
const PREPARED_STATEMENT_CACHE_CAPACITY: usize = 128;
const READ_POOL_SIZE: usize = 2;
/// The bytes of the database file each pooled reader may memory-map (`PRAGMA mmap_size`), so eligibility judgments read the
/// pages they visit from the shared page cache without one `pread` per page. SQLite caps the value at the library's
/// compile-time limit, which `.cargo/config.toml` sets to the same 16 GiB.
const READER_MMAP_BYTES: i64 = 0x4_0000_0000;
const WRITER_ACQUIRE_POLL: std::time::Duration = std::time::Duration::from_millis(1);
/// How long a maintenance pass waits at the truncation that the store owes: for the writer, and then, holding it, for a
/// reader or a lock. The next pass tries again. It bounds those waits alone: the copy of the log's pages and the syncs
/// run under the writer with no bound.
const OWED_TRUNCATION_WAIT: Duration = Duration::from_millis(25);
pub(crate) const SQL_BUDGET_PROGRESS_STEPS: i32 = 1_000;
const RESTORE_MARKER_SUFFIX: &str = ".restore";
const SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";
/// The first bytes of a rollback journal, by SQLite's file format.
const JOURNAL_MAGIC: &[u8] = &[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
/// The page size of every database this build's SQLite makes; a journal's header takes a sector of 512 bytes.
const PAGE_BYTES: usize = 4_096;
/// The change counter of a database behind its first transaction.
const FIRST_CHANGE: [u8; 4] = [0, 0, 0, 1];

/// Redacted failure classes returned by kernel-store operations.
///
/// Variants intentionally omit paths, SQL text, and underlying error details.
#[derive(Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum KernelError {
    #[error("kernel store is held by another writer")]
    Held,
    #[error("SQLite engine is unsupported for the kernel store")]
    EngineUnsupported,
    /// The file is not SQLite, or its `application_id` is not the Eidnara id.
    /// Every Eidnara store shares that id, so a sibling family such as the
    /// memory store passes this check and is refused as `Inconclusive` when its
    /// schema lacks `kernel_format_marker`.
    #[error("kernel store path contains a foreign database family")]
    Foreign,
    #[error("kernel store identity could not be established safely")]
    Inconclusive,
    /// SQLite failed a call of the identity check, and with another word than an I/O failure, a lack of memory or a lock.
    /// It says so of a damaged store, and behind some failed reads of a whole one too.
    #[error(
        "kernel store identity could not be established safely (SQLite failed to read the store, as it does where the \
         file is damaged or a read of the disk fails)"
    )]
    Unread,
    #[error("kernel store I/O failed")]
    Io,
    #[error("kernel store lock was not acquired before the busy timeout")]
    Busy,
    #[error("kernel store identity does not match this build")]
    IdentityMismatch,
    #[error("kernel store writer fence was lost")]
    FenceLost,
    #[error("kernel operation conflicts with an existing receipt")]
    Conflict,
    #[error("kernel canonical row is corrupt or missing")]
    CorruptCanonicalRow,
    #[error("kernel operation input is invalid")]
    InvalidInput,
    #[error("kernel admission classification or transition is invalid")]
    AdmissionPolicy,
    /// A preview refuses a later admission that depends on authority an earlier admission in the same preview changed. A commit runs the authority cascade over that change before judging the later admission; the preview does not simulate the cascade, so it refuses rather than judge against authority the commit would already have revised.
    #[error("kernel preview rests on an authority an earlier previewed admission changed")]
    PreviewAuthorityChanged,
    #[error("kernel snapshot is newer than the committed tip")]
    FutureSnapshot,
    #[error("kernel object was not found")]
    NotFound,
    #[error("outbox checkpoint is invalid")]
    InvalidCheckpoint,
    #[error("outbox pruning requires at least one consumer")]
    NoRequiredConsumers,
    #[error("outbox consumer has not reached the commit-log tip")]
    ConsumerPending,
    #[error("kernel operation hit an injected fault")]
    Fault,
    #[error("kernel operation exceeded its deadline")]
    Deadline,
    #[error("backup destination is not a private local directory")]
    UnsafeDestination,
    #[error("backup artifact failed verification")]
    InvalidBackup,
    #[error("restore source failed verification")]
    InvalidRestore,
}

impl KernelError {
    /// Lists every variant so tests can verify exhaustive error partitions.
    #[cfg(any(test, feature = "test-support"))]
    pub const ALL: &'static [KernelError] = &[
        Self::Held,
        Self::EngineUnsupported,
        Self::Foreign,
        Self::Inconclusive,
        Self::Unread,
        Self::Io,
        Self::Busy,
        Self::IdentityMismatch,
        Self::FenceLost,
        Self::Conflict,
        Self::CorruptCanonicalRow,
        Self::InvalidInput,
        Self::AdmissionPolicy,
        Self::PreviewAuthorityChanged,
        Self::FutureSnapshot,
        Self::NotFound,
        Self::InvalidCheckpoint,
        Self::NoRequiredConsumers,
        Self::ConsumerPending,
        Self::Fault,
        Self::Deadline,
        Self::UnsafeDestination,
        Self::InvalidBackup,
        Self::InvalidRestore,
    ];

    /// Returns true only when retrying the unchanged request is valid.
    pub fn is_retryable(self) -> bool {
        matches!(self, Self::Busy | Self::Held)
    }
}

impl fmt::Debug for KernelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Exclusive writer lease plus pooled SQLite connections for one kernel family.
///
/// One process owns the writer lease.
/// Mutations serialize through `writer`, while reads rotate across a fixed query-only pool.
/// A restore that cannot recover the original family, or cannot remove its marker, poisons both paths until the store is reopened.
/// Any other restore leaves both paths usable.
pub struct KernelStore {
    // Fields drop in declaration order. The writer closes behind the readers, as the family's last connection: SQLite
    // then moves the log into `kernel.sqlite` and removes it, which a read-only connection that closes last cannot
    // do. SQLite reports no failure of that move; the log then stays, and the record guards it. The record is synced
    // behind that, and a failure of its sync leaves it a lower bound.
    pub(super) readers: Vec<Mutex<Connection>>,
    writer: Mutex<Connection>,
    pub(super) commit_record: Mutex<CommitRecord>,
    pub(super) purge_intent_log: Mutex<File>,
    #[cfg(feature = "test-support")]
    writer_wait_polls: AtomicUsize,
    /// What [`Self::plain_writer_requests_for_test`] reads.
    #[cfg(feature = "test-support")]
    plain_writer_requests: AtomicUsize,
    /// What the writer's slot and each reader's slot remember between hand-outs: `reader_slots[i]` is that of
    /// `readers[i]`.
    writer_slot: Mutex<SlotState>,
    reader_slots: Vec<Mutex<SlotState>>,
    /// The device and inode of the store file the pool's connections are open on, recorded at the open and again
    /// by a restore: a replacement is refused where the held root's entry is another file.
    store_file: Mutex<(u64, u64)>,
    #[cfg(feature = "test-support")]
    writer_replacements: crate::pooled::ReplacementCounters,
    #[cfg(feature = "test-support")]
    reader_replacements: crate::pooled::ReplacementCounters,
    next_reader: AtomicUsize,
    // Distinct from mutex poisoning, which `PoisonError::into_inner` recovers: this
    // records that a restore left the choice of the family to the next open.
    poisoned: AtomicBool,
    /// The artifact store's latch, set once for the store's life: `Some(None)` for a latch with no recorded cause,
    /// `Some(Some(cause))` where the store's own mapping latched it, the cause being the place in this crate that mapped
    /// the failure and the system's words for it, which hold no path.
    pub(super) cas_latch: std::sync::OnceLock<Option<String>>,
    pub(super) commit_refusals: crate::commit_refusal::CommitRefusals,
    /// The ids of the ingestion reservations whose removal did not commit, which the next artifact write owes. A batch
    /// owes its own from their commit on, under the writer lock; ahead of an artifact write no ingest holds one.
    pub(super) owed_reservations: Mutex<std::collections::BTreeSet<String>>,
    /// Where [`KernelStore::reclaim_ended`] stands.
    pub(super) ended_artifacts: Mutex<crate::cas::gc::EndedArtifacts>,
    /// Artifacts that reached the staging step on this store. A refusal decided before
    /// admission leaves the count unchanged, which is what a test observes to show that no
    /// temporary file was ever created for it.
    #[cfg(feature = "test-support")]
    pub(super) staged_artifacts: std::sync::atomic::AtomicUsize,
    /// Payloads this store scanned as the build before this one did.
    #[cfg(feature = "test-support")]
    pub(super) earlier_payload_scans: std::sync::atomic::AtomicUsize,
    pub(super) artifact_cap: u64,
    /// Bytes below `objects`, seeded by the walk before startup recovery and kept
    /// current under the writer lock by every publication and unlink.
    pub(super) artifact_usage: Mutex<crate::cas::ArtifactUsage>,
    #[cfg(feature = "test-support")]
    pub(super) artifact_census_walks: std::sync::atomic::AtomicUsize,
    #[cfg(feature = "test-support")]
    pub(super) reconciliation_hook: Mutex<Option<crate::cas::ReconciliationHook>>,
    #[cfg(feature = "test-support")]
    pub(super) storage_step_hooks: Mutex<crate::cas::StorageStepHooks>,
    /// The store root and the artifact tree's `objects` and `tmp` children, opened `NOFOLLOW` when the store opened
    /// and held for its lifetime. Every later directory open resolves below one of them rather than re-resolving a
    /// pathname a same-UID process could have swapped.
    pub(super) root_directory: File,
    pub(super) objects_directory: File,
    pub(super) tmp_directory: File,
    /// Shard directories below `objects`, each opened `NOFOLLOW` on first use
    /// and held for the store's lifetime. Reclamation never removes a shard, so
    /// a held descriptor never goes stale, and every publication, read, and
    /// unlink of a digest resolves through the same directory.
    pub(super) shard_directories: Mutex<std::collections::BTreeMap<String, std::sync::Arc<File>>>,
    /// Whether this handle has opened a shard it did not create since it last synced `objects_directory`: the entry of
    /// such a shard may not be durable. Read and written under the lock of `shard_directories`.
    pub(super) object_tree_unsynced: AtomicBool,
    lease_epoch: u64,
    /// Advances when an artifact's stored classification changes without a
    /// commit-log row, so a reader keyed on the tip alone can still tell that
    /// its egress facts are stale.
    pub(super) classification_generation: AtomicU64,
    /// Distinguishes handles whose lease epochs and database identities coincide, so a captured
    /// `CommitReadRequest` identifies one handle.
    pub(super) open_nonce: i64,
    /// Advances when a restore installs a different database under this handle, so a
    /// `CommitReadRequest` captured against the displaced history is refused.
    pub(super) restore_generation: AtomicU64,
    /// Whether a truncation of the log is owed: from the open on, since the build before this one can have ended with
    /// one unpaid, and from each [`Self::owe_log_truncation`], until a truncating checkpoint leaves the log empty.
    truncation_owed: AtomicBool,
    /// The writer's `data_version` at the look that found the decision rows in the order of their commits
    /// ([`Self::look_at_row_order`]), or -1, which is none.
    in_order_at: AtomicI64,
    /// Outbox payload rows selected by this store's `read_complete_commits` calls.
    #[cfg(feature = "test-support")]
    pub(super) materialized_outbox_rows: AtomicUsize,
    #[cfg(feature = "test-support")]
    pub(super) verified_object_reads: AtomicUsize,
    /// `controlled_acquisitions` counts pooled connections whose busy allowance and progress handler use a caller budget.
    #[cfg(feature = "test-support")]
    pub(super) controlled_acquisitions: AtomicUsize,
    /// `plain_reader_acquisitions` counts attempts to take a reader whose statements run on the plain connection,
    /// through the plain lock or under a budget that bounds the wait alone.
    #[cfg(feature = "test-support")]
    pub(super) plain_reader_acquisitions: AtomicUsize,
    /// The decision rows that each matching walk of this store may step to, where a test set a budget of them.
    #[cfg(feature = "test-support")]
    pub(super) matching_walk_rows: AtomicUsize,
    pub(super) db_path: PathBuf,
    // Fields drop in declaration order, so `_lease` must stay last: it releases
    // the file lock only after every connection field above it has closed.
    _lease: HeldFileLease,
}

impl fmt::Debug for KernelStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KernelStore")
            .field("lease_epoch", &self.lease_epoch)
            .field("read_pool_size", &self.readers.len())
            .finish_non_exhaustive()
    }
}

#[must_use = "dropping the guard immediately closes the window before the change runs"]
pub struct ClassificationChange<'a> {
    generation: &'a AtomicU64,
    /// The test hook's window holds the writer lock like a production opener,
    /// so no opener can move the generation while the window is open; the
    /// guard drops after `Drop` restores an even generation.
    #[cfg(feature = "test-support")]
    _writer: Option<std::sync::MutexGuard<'a, Connection>>,
}

impl Drop for ClassificationChange<'_> {
    fn drop(&mut self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
}

impl KernelStore {
    /// Opens, validates, or bootstraps the kernel store below `root`.
    ///
    /// Opening acquires the exclusive writer lease, resumes interrupted restore
    /// work, rolls back the journal of an interrupted first open, validates
    /// SQLite identity, activates WAL, stamps the writer fence, and runs
    /// artifact recovery. The calling process must hold no other connection to the
    /// store's file, under whatever name, while it opens: the header's read and the
    /// read ahead of the page check each close a descriptor of that file, which
    /// drops every SQLite lock the process holds on it. Beside the database it can remove what has the form of a killed restore's leftovers, whoever made it: an unlocked file `kernel.sqlite.restore-<number>.tmp`, and an unlocked directory `kernel.sqlite.restore-<number>` of mode 0700 that holds nothing but files of the database's names. A copy to keep belongs outside `root`. Failures use redacted [`KernelError`] classes. A
    /// structurally valid kernel family with a different build identity is
    /// refused with [`KernelError::IdentityMismatch`]; foreign or inconclusive
    /// content is left untouched. A link in the place of the store's file, an
    /// entry seen there to be no regular file, and a file that holds bytes but too
    /// few for a header are inconclusive too ([`KernelError::Inconclusive`]). Where
    /// the read of the store's header fails otherwise, or the engine
    /// reports that an I/O failure, a lack of memory or a lock stopped a check
    /// of the identity, that is no verdict on the store and answers
    /// [`KernelError::Io`] or [`KernelError::Busy`]. A family that stands below its
    /// record of acknowledged commits, as one whose log was lost does, is
    /// inconclusive, and so is one beside a record that cannot be read or that
    /// holds bytes and no whole position; an empty record reads as none.
    /// For each of the three, [`store_refused_by_its_record`] answers the same
    /// two paths, the store's file and the record's, and `None` beside a record
    /// that refuses nothing: it does not say which of the three it is. The record,
    /// `acknowledged-commits`, belongs to the family: a root whose store file is
    /// moved aside or replaced by hand is refused while the store there stands
    /// below the record that was left.
    /// It is a lower bound behind a power cut, it compares a commit position and
    /// no page, and a store with no record opens as it stands.
    ///
    /// One family is emptied and made as a new store: an unused store of this
    /// build, or the part of one that a cut let through, beside the journal a
    /// first open writes for its schema, whose header says the database held no
    /// page before its transaction. The part is known by its first page: pages
    /// of 4,096 bytes, the change counter of a database's first transaction,
    /// and this build's format epoch, count of pages and count of schema
    /// changes, in a file shorter than that count of pages. That is the limit:
    /// the part of another build's first open passes where its first page holds
    /// all of these, and so does a `VACUUM INTO` copy that was cut short, where
    /// the copy counts as many pages and its source's schema takes one change
    /// fewer. A restore cut inside its own switch to WAL is resumed by its
    /// marker ahead of any such rollback.
    ///
    /// The open answers [`KernelError::Io`] where a directory that holds the
    /// name of `root`, or the name of an ancestor that this open makes, cannot
    /// be opened for reading and synced: a commit answered there could go with
    /// that name behind a power cut.
    pub fn open(root: impl AsRef<Path>) -> Result<Self, KernelError> {
        let identity =
            probe_sqlite_engine_identity_off_path().map_err(|_| KernelError::EngineUnsupported)?;
        Self::open_with_engine_identity_and_cap(root, &identity, super::cas::DEFAULT_ARTIFACT_CAP)
    }

    fn open_with_engine_identity_and_cap(
        root: impl AsRef<Path>,
        identity: &SqliteEngineIdentity,
        artifact_cap: u64,
    ) -> Result<Self, KernelError> {
        if !evaluate_sqlite_runtime_gate(identity).is_empty() {
            return Err(KernelError::EngineUnsupported);
        }
        Self::open_supported(root, artifact_cap, None)
    }

    /// Opens with `hook` run at each [`OpenPhase`], the points at which a
    /// pathname-resolved open could be pointed at another directory.
    #[cfg(feature = "test-support")]
    pub fn open_with_hook_for_test(
        root: impl AsRef<Path>,
        mut hook: impl FnMut(OpenPhase),
    ) -> Result<Self, KernelError> {
        let identity =
            probe_sqlite_engine_identity_off_path().map_err(|_| KernelError::EngineUnsupported)?;
        if !evaluate_sqlite_runtime_gate(&identity).is_empty() {
            return Err(KernelError::EngineUnsupported);
        }
        Self::open_supported(root, super::cas::DEFAULT_ARTIFACT_CAP, Some(&mut hook))
    }

    /// Has `prepare` run once on the read-only connection of this thread's next classification of an existing store, by
    /// an open or by [`store_refused_by_its_record`], ahead of the connection's first statement on the store. It stays
    /// set until then; the check of a cut first open for an unused store runs without it.
    #[cfg(feature = "test-support")]
    pub fn before_next_classification_for_test(prepare: impl FnOnce(&Connection) + 'static) {
        BEFORE_CLASSIFICATION.set(Some(Box::new(prepare)));
    }

    #[cfg(feature = "test-support")]
    pub fn open_with_engine_identity_for_test(
        root: impl AsRef<Path>,
        identity: &SqliteEngineIdentity,
    ) -> Result<Self, KernelError> {
        Self::open_with_engine_identity_and_cap(root, identity, super::cas::DEFAULT_ARTIFACT_CAP)
    }

    #[cfg(feature = "test-support")]
    pub fn open_with_artifact_cap_for_test(
        root: impl AsRef<Path>,
        artifact_cap: u64,
    ) -> Result<Self, KernelError> {
        let identity =
            probe_sqlite_engine_identity_off_path().map_err(|_| KernelError::EngineUnsupported)?;
        Self::open_with_engine_identity_and_cap(root, &identity, artifact_cap)
    }

    fn open_supported(
        root: impl AsRef<Path>,
        artifact_cap: u64,
        mut hook: Option<&mut dyn FnMut(OpenPhase)>,
    ) -> Result<Self, KernelError> {
        use std::os::unix::fs::MetadataExt as _;
        // The lease, the layout, and every SQLite connection below resolve `root` by
        // pathname. Holding the directory open from the moment its mode was set lets
        // the end of the open prove that all of them resolved the same directory.
        let (root, root_directory) = prepare_root(root.as_ref())?;
        let db_path = root.join("kernel.sqlite");
        let lease_store = FileLeaseStore::new(root.join("leases")).map_err(|_| KernelError::Io)?;
        let lease_key = LeaseKey::new("eidnara-kernel", "sqlite", "kernel");
        // The floor of 0 takes a lease file a power cut left empty. Its low epoch fences
        // nothing yet: a lease not above the durable fence is raised above it below.
        let mut lease = lease_store
            .acquire_above(&lease_key, 0)
            .map_err(map_lease_error)?;
        // The lease was taken by pathname. It fences the database of the directory
        // that pathname named at the time; if that is no longer the held root, the
        // lease covers nothing this open is about to touch.
        assert_root_unchanged(&root_directory, &root)?;
        let artifact_directories = super::cas::prepare_layout(&root_directory)?;

        let marker_name = restore_marker_path(&db_path)
            .file_name()
            .ok_or(KernelError::Io)?
            .to_os_string();
        let marker_present = match rustix::fs::statat(
            &root_directory,
            &marker_name,
            rustix::fs::AtFlags::SYMLINK_NOFOLLOW,
        ) {
            Ok(_) => true,
            Err(rustix::io::Errno::NOENT) => false,
            Err(_) => return Err(KernelError::Io),
        };
        if marker_present {
            let root = root_directory.try_clone().map_err(|_| KernelError::Io)?;
            super::backup::resume_restore(&db_path, root)?;
        } else {
            super::backup::reap_orphan_restore_recovery(&db_path, &root_directory)?;
        }
        let census = super::cas::ArtifactCensus::start(&artifact_directories.objects);

        // The database is opened by pathname below, so the root is checked once
        // more before the pathname is used for anything that could write.
        assert_root_unchanged(&root_directory, &root)?;
        if let Some(first_open) = CutFirstOpen::find(&root_directory, &db_path) {
            let hook = hook
                .as_mut()
                .map(|hook| &mut **hook as &mut dyn FnMut(OpenPhase));
            first_open.roll_back(&root_directory, &root, &db_path, hook)?;
        }
        CommitRecord::clear_cut_publication(&root_directory);
        let recorded = CommitRecord::position(&root_directory);
        let header = inspect_header(&db_path)?;
        if matches!(header, HeaderState::Pristine) && recorded? > Some(0) {
            // A store file that is gone is a store below its record.
            return Err(KernelError::Inconclusive);
        }
        if let Some(hook) = hook.as_mut() {
            hook(OpenPhase::BeforeDatabaseOpen);
        }
        let mut writer = match header {
            HeaderState::Pristine => bootstrap(
                &root_directory,
                &db_path,
                hook.as_mut()
                    .map(|hook| &mut **hook as &mut dyn FnMut(OpenPhase)),
            )?,
            HeaderState::Kernel => match classify_existing_family(&db_path, read_through)? {
                OpenIdentity::Exact { highest_commit } => {
                    if recorded? > Some(highest_commit.max(0)) {
                        // Ahead of the writer, whose close would move what is left of a damaged log into the store.
                        return Err(KernelError::Inconclusive);
                    }
                    // A root replacement during the classification would redirect the pathname-based mode changes below
                    // to the replacement directory.
                    assert_root_unchanged(&root_directory, &root)?;
                    // SQLite sidecars inherit the store file's mode. Opening a read-only store can leave a read-only
                    // sidecar that blocks writes even after the store file becomes writable again. This sets no mode in
                    // a family refused above. An entry of another kind is left to the writer, and so is a file with
                    // more than one name, since all names share the inode's permission bits.
                    for suffix in ["-wal", "-shm"] {
                        let sidecar = suffix_path(&db_path, suffix);
                        if fs::symlink_metadata(&sidecar)
                            .is_ok_and(|found| found.is_file() && found.nlink() == 1)
                        {
                            // Where the mode cannot be set, as on another user's file, the writer decides.
                            let _ = protect_file(&sidecar);
                        }
                    }
                    // The store is known by here to be this build's, so a failed call is no verdict on it.
                    let conn = open_writer(&db_path).map_err(|_| KernelError::Io)?;
                    apply_preclassification_profile(&conn).map_err(|_| KernelError::Io)?;
                    conn
                }
                OpenIdentity::Mismatch => return Err(KernelError::IdentityMismatch),
            },
        };
        if let Some(hook) = hook.as_mut() {
            hook(OpenPhase::BeforeFirstWrite);
        }
        // SQLite resolved `db_path` by name. Before the first write through the
        // connection, the file that pathname reaches is compared with the
        // `kernel.sqlite` entry of the held root: a root renamed and replaced
        // since the lease was taken would have handed SQLite the replacement, and
        // stamping that with this store's epoch would fence a database the lease
        // does not cover and rewrite rows no lease of ours protects.
        super::backup::assert_same_file(
            &root_directory,
            std::ffi::OsStr::new("kernel.sqlite"),
            &db_path,
            KernelError::Io,
        )?;

        activate_wal(&writer)?;
        // The lease directory is a mutable child of the root, so its epochs alone
        // do not prove exclusivity: a fresh `leases` directory swapped in beside a
        // running writer issues epochs from one again. The durable fence is the
        // record that survives that. A lease whose epoch does not exceed the fence
        // the database already carries is not the lease that last fenced it, so it
        // is raised above that fence, under the lock it holds since before the census
        // and the restore marker were read; the stamp then only ever raises the
        // fence, and a database another writer has fenced higher since is refused.
        let durable = durable_fence_epoch(&writer)?;
        // The raise would write an epoch into the lease file that no fence row can hold,
        // and the store would stay refused behind a repaired row.
        if durable >= i64::MAX as u64 {
            return Err(KernelError::IdentityMismatch);
        }
        if lease.epoch() <= durable {
            lease.raise_above(durable).map_err(map_lease_error)?;
        }
        let lease_epoch = lease.epoch();
        raise_writer_fence(&mut writer, lease_epoch)?;
        // Behind the fence's commit, which syncs the log: a commit that recovery read from a log a killed writer never
        // synced is on the disk ahead of a record of it. Inside a transaction that holds the fence, so that no later
        // opener has restored another family into the root.
        let commit_record = {
            let tx = super::retention::begin_fenced_write(&mut writer, lease_epoch)?;
            CommitRecord::open(&root_directory, Self::tip_on(&tx)?)?
        };
        let open_nonce: i64 = writer
            .query_row("SELECT random()", [], |row| row.get(0))
            .map_err(|_| KernelError::Io)?;
        // A store written by the parent build retains a digest of pre-redaction
        // candidate input, so it is rewritten before the store is handed out.
        super::envelope::strip_legacy_candidate_verifiers(&mut writer, lease_epoch)?;
        // SQLite sidecars inherit the main file's mode, so those created after the
        // first pass are owner-only. The second pass reapplies mode 0600 after the
        // readers open the store.
        harden_family(&db_path)?;
        let readers = open_read_pool(&db_path)?;
        harden_family(&db_path)?;
        let purge_intent_log =
            super::durable_fs::open_or_create_append_file(&root_directory, "purge-intent.jsonl")
                .map_err(|_| KernelError::Io)?;
        // A root renamed away and replaced after the lease was acquired would leave the connections above inside the
        // replacement while the held lease still fences the original, so a second opener could take the
        // replacement's lease and write the same database under another epoch. Refusing the open when the root no
        // longer resolves to the held directory closes that window.
        assert_root_unchanged(&root_directory, &root)?;

        let store = Self {
            writer: Mutex::new(writer),
            commit_record: Mutex::new(commit_record),
            purge_intent_log: Mutex::new(purge_intent_log),
            #[cfg(feature = "test-support")]
            writer_wait_polls: AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            plain_writer_requests: AtomicUsize::new(0),
            writer_slot: Mutex::default(),
            reader_slots: readers.iter().map(|_| Mutex::default()).collect(),
            store_file: Mutex::new(regular_entry_identity(
                &root_directory,
                std::ffi::OsStr::new("kernel.sqlite"),
            )?),
            #[cfg(feature = "test-support")]
            writer_replacements: crate::pooled::ReplacementCounters::default(),
            #[cfg(feature = "test-support")]
            reader_replacements: crate::pooled::ReplacementCounters::default(),
            readers,
            next_reader: AtomicUsize::new(0),
            poisoned: AtomicBool::new(false),
            cas_latch: std::sync::OnceLock::new(),
            commit_refusals: crate::commit_refusal::CommitRefusals::default(),
            owed_reservations: Mutex::default(),
            ended_artifacts: Mutex::default(),
            #[cfg(feature = "test-support")]
            staged_artifacts: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            earlier_payload_scans: std::sync::atomic::AtomicUsize::new(0),
            artifact_cap,
            artifact_usage: Mutex::new(crate::cas::ArtifactUsage::default()),
            #[cfg(feature = "test-support")]
            artifact_census_walks: std::sync::atomic::AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            reconciliation_hook: Mutex::new(None),
            #[cfg(feature = "test-support")]
            storage_step_hooks: Mutex::default(),
            root_directory,
            objects_directory: artifact_directories.objects,
            tmp_directory: artifact_directories.tmp,
            shard_directories: Mutex::new(std::collections::BTreeMap::new()),
            object_tree_unsynced: AtomicBool::new(false),
            lease_epoch,
            classification_generation: AtomicU64::new(0),
            open_nonce,
            restore_generation: AtomicU64::new(0),
            truncation_owed: AtomicBool::new(true),
            in_order_at: AtomicI64::new(-1),
            #[cfg(feature = "test-support")]
            materialized_outbox_rows: AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            verified_object_reads: AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            controlled_acquisitions: AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            plain_reader_acquisitions: AtomicUsize::new(0),
            #[cfg(feature = "test-support")]
            matching_walk_rows: AtomicUsize::new(usize::MAX),
            db_path,
            _lease: lease,
        };
        store.seed_artifact_usage(census);
        let seeded_walk = store.held_artifact_usage();
        // A purge unlink that cannot complete keeps its pending row for maintenance
        // to retry; refusing to open over it would take the whole store offline
        // for one object, so the count is not an open failure.
        store.recover_interrupted_work(seeded_walk)?;
        (store.look_at_row_order(&*store.lock_writer_as_it_stands()?))
            .map_err(super::map_sqlite)?;
        Ok(store)
    }

    /// Finishes work an earlier process left behind in the database this store
    /// now serves: expired staging leases, abandoned ingestion reservations, and
    /// purges that committed but never unlinked their bytes. Runs when a store
    /// opens and again after a restore that installed its backup and removed its marker, since the
    /// restored history carries its own interrupted work. Then reconciles the
    /// counted artifact usage with a walk of the object tree. Returns how many
    /// pending purge unlinks could not be completed.
    ///
    /// `seeded_walk` is the count from the walk `open` takes before recovery.
    /// A recovery that leaves the count equal to it skips the reconciliation
    /// walk; `None` always reconciles.
    ///
    /// Reclaiming an expired lease keeps every row; deleting aged runs is left to an
    /// explicit call, so opening a store is not a destructive act.
    pub(super) fn recover_interrupted_work(
        &self,
        seeded_walk: Option<u64>,
    ) -> Result<usize, KernelError> {
        self.abandon_expired_staging_runs(crate::current_time_ms())?;
        let unfinished_purges = self.run_artifact_recovery(crate::current_time_ms())?;
        if seeded_walk.is_none() || self.held_artifact_usage() != seeded_walk {
            self.reconcile_artifact_usage();
        }
        Ok(unfinished_purges)
    }

    /// Returns the lease epoch stamped into writer-fence transactions.
    pub fn lease_epoch(&self) -> u64 {
        self.lease_epoch
    }

    /// A panic in a caller's closure drops the guard mid-unwind and poisons the
    /// mutex, so recovering the guard keeps one caught panic from disabling every
    /// later write. Dropping a rusqlite `Transaction` rolls it back, so the
    /// recovered connection has no in-flight statement.
    pub(super) fn lock_writer(&self) -> Result<PooledConnection<'_>, KernelError> {
        #[cfg(feature = "test-support")]
        self.plain_writer_requests.fetch_add(1, Ordering::SeqCst);
        self.hand_out_writer(self.lock_writer_as_it_stands()?, None, None)
    }

    /// Looks whether the decision rows of the database that `writer` was opened on stand in the order of their
    /// commits, for [`Self::rows_known_in_order`]. The caller holds the lease, and the one writer under it appends
    /// each later row with the newest commit, so what a look finds holds until another connection writes.
    fn look_at_row_order(&self, writer: &Connection) -> rusqlite::Result<()> {
        self.in_order_at.store(-1, Ordering::SeqCst);
        // Read ahead of the look, so a write between the two counts as one behind both.
        let version = data_version(writer)?;
        if !super::admission::rows_out_of_order(writer)? {
            self.in_order_at.store(version, Ordering::SeqCst);
        }
        Ok(())
    }

    /// Whether the decision rows of each snapshot taken ahead of this call are known to stand in the order of their
    /// commits: the look found them so, and no connection but the writer has written since, which the writer's own
    /// tells. `false` while the writer is out, and this waits for none: behind its commit another connection can
    /// write before it is back, so no look that it made itself would answer for that write. `false` too where the
    /// writer fails to tell: the error marks it as one of any other use does, for its next hand-out to replace it.
    pub(super) fn rows_known_in_order(&self) -> bool {
        let writer = match self.writer.try_lock() {
            Ok(writer) => writer,
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return false,
        };
        let writer = PooledConnection::new(writer, &self.writer_slot);
        let now = data_version(&writer).map_err(super::map_sqlite);
        now == Ok(self.in_order_at.load(Ordering::SeqCst))
    }

    /// The writer as it stands, for a restore, which installs new connections itself: a replacement here would
    /// refuse the restore over the damaged family it is there to displace.
    pub(super) fn lock_writer_as_it_stands(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, Connection>, KernelError> {
        if self.poisoned.load(Ordering::Acquire) {
            return Err(KernelError::InvalidRestore);
        }
        let writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        if self.poisoned.load(Ordering::Acquire) {
            return Err(KernelError::InvalidRestore);
        }
        Ok(writer)
    }

    /// For a restore that installed new connections under all their locks: clears every slot's mark, which was
    /// the displaced connection's, and records the installed store file. The slots keep their last replacement's
    /// time. A file that cannot be read records no file, and every later replacement is refused. The order of the
    /// installed rows is looked up on `writer`; where that fails, each page looks for itself.
    pub(super) fn connections_installed(&self, writer: &Connection) {
        let _ = self.look_at_row_order(writer);
        for slot in std::iter::once(&self.writer_slot).chain(&self.reader_slots) {
            slot.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clear_mark();
        }
        let name = self.db_path.file_name();
        let installed =
            name.and_then(|name| regular_entry_identity(&self.root_directory, name).ok());
        *self
            .store_file
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = installed.unwrap_or_default();
    }

    #[cfg(feature = "test-support")]
    pub fn writer_is_free_for_test(&self) -> bool {
        self.writer.try_lock().is_ok()
    }

    /// Requests so far for the writer through the plain lock, each counted as it is made, ahead of its wait.
    #[cfg(feature = "test-support")]
    pub fn plain_writer_requests_for_test(&self) -> usize {
        self.plain_writer_requests.load(Ordering::SeqCst)
    }

    /// Failed acquisitions of the writer mutex or the cancellable SQLite BEGIN, before retrying.
    #[cfg(feature = "test-support")]
    pub fn writer_wait_polls_for_test(&self) -> usize {
        self.writer_wait_polls.load(Ordering::SeqCst)
    }

    fn note_writer_wait(&self) {
        #[cfg(feature = "test-support")]
        self.writer_wait_polls.fetch_add(1, Ordering::SeqCst);
    }

    /// `Mutex::lock` has no timeout, so a bounded caller polls instead of
    /// blocking behind an operation that may outlive its own budget.
    pub(crate) fn lock_writer_within(
        &self,
        limit: &AcquireLimit,
    ) -> Result<PooledConnection<'_>, KernelError> {
        self.lock_writer_with_stop(limit, None)
    }

    pub(super) fn lock_writer_with_stop(
        &self,
        limit: &AcquireLimit,
        stopped: Option<&dyn Fn() -> bool>,
    ) -> Result<PooledConnection<'_>, KernelError> {
        let check = || {
            limit.check()?;
            check_direct_stop(stopped)
        };
        let (_, writer) =
            self.acquire_within(std::slice::from_ref(&self.writer), 0, check, || {
                self.note_writer_wait();
            })?;
        let writer = self.hand_out_writer(writer, Some(limit), stopped);
        // Check again after replacement, whatever it answered.
        check()?;
        writer
    }

    /// Marks all later connection acquisition as an invalid restore.
    pub(super) fn poison(&self) {
        self.poisoned.store(true, Ordering::Release);
    }

    /// Takes no lock, so it sees only a poisoning that ended ahead of the call.
    pub(super) fn is_poisoned(&self) -> bool {
        self.poisoned.load(Ordering::Acquire)
    }

    /// Reader counterpart of [`Self::lock_writer_within`], over the whole pool:
    /// one long-running reader does not decide the outcome.
    pub(crate) fn lock_reader_within(
        &self,
        limit: &AcquireLimit,
    ) -> Result<PooledConnection<'_>, KernelError> {
        #[cfg(feature = "test-support")]
        self.plain_reader_acquisitions
            .fetch_add(1, Ordering::SeqCst);
        let start = self.next_reader.fetch_add(1, Ordering::Relaxed);
        let (index, reader) = self.acquire_within(&self.readers, start, || limit.check(), || {})?;
        let reader = self.hand_out_reader(index, reader);
        limit.check()?;
        reader
    }

    /// Hands out the writer, first replaced where a use met an error of the corrupt class; see
    /// [`Self::replacement_writer`]. A hand-out under a `limit` replaces under it.
    fn hand_out_writer<'a>(
        &'a self,
        writer: std::sync::MutexGuard<'a, Connection>,
        limit: Option<&AcquireLimit>,
        stopped: Option<&dyn Fn() -> bool>,
    ) -> Result<PooledConnection<'a>, KernelError> {
        let replace = || self.replacement_writer(limit, stopped);
        #[cfg(feature = "test-support")]
        let replace = || self.writer_replacements.count(replace);
        PooledConnection::hand_out(writer, &self.writer_slot, replace)
    }

    /// Hands out the reader of slot `index`, first replaced where a use met an error of the corrupt class through the
    /// pool's own opener, and checked to be the store file of the held root before it reads a record. The check runs
    /// ahead of the open as well, which would wait on a pipe put at the pathname. The opener's statements read no
    /// page and wait on no lock.
    fn hand_out_reader<'a>(
        &'a self,
        index: usize,
        reader: std::sync::MutexGuard<'a, Connection>,
    ) -> Result<PooledConnection<'a>, KernelError> {
        let replace = || {
            self.assert_held_store_file()?;
            let reader = open_reader(&self.db_path).map_err(|_| KernelError::Io)?;
            self.assert_held_store_file()?;
            Ok(reader)
        };
        #[cfg(feature = "test-support")]
        let replace = || self.reader_replacements.count(replace);
        PooledConnection::hand_out(reader, &self.reader_slots[index], replace)
    }

    /// Fails with [`KernelError::Io`] unless the held root's entry of the store's name is the regular file recorded
    /// at the open or at the last restore and the root's pathname still names the held root, whose files then stand
    /// beside the store's pathname. The engine opens by pathname and no descriptor of its own is compared, so the
    /// check bounds what a pathname can reach and not which file the engine opened. A link is no regular file.
    fn assert_held_store_file(&self) -> Result<(), KernelError> {
        let name = self.db_path.file_name().ok_or(KernelError::Io)?;
        let recorded = *self
            .store_file
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if regular_entry_identity(&self.root_directory, name)? != recorded {
            return Err(KernelError::Io);
        }
        let root = self.db_path.parent().ok_or(KernelError::Io)?;
        assert_root_unchanged(&self.root_directory, root)
    }

    /// A writer to stand in for one that met wrong bytes, under the lease the store holds for its life, which is
    /// not acquired again. It is opened as at the store's open with the kernel's profile, but with no create flag;
    /// checked, ahead of the open and behind it, to be the store file of the held root; refused where the engine
    /// opened its main file for reading alone (a log it cannot write fails the fence's read) or where the file is not
    /// in the log mode, which is read and never set; set to
    /// full synchronous; its durable fence read for equality with the store's epoch, as every mutation checks it;
    /// and checked once more to be the held root's file, now that its log is open. The open's raise of the fence,
    /// the family's classification, the legacy rewrite, recovery and the settling write of a refused commit do not
    /// run, so the replacement writes no byte to the database or its log; like any reader it may set a read mark in
    /// the log's `-shm` index. A fence that names another epoch answers [`KernelError::FenceLost`]; every other failed step
    /// answers [`KernelError::Io`], where a mutation's own check answers a fence it cannot read as lost, so that
    /// inside a standing fault the use answers as an unavailable store. The new connection is dropped on any
    /// failure. Under a `limit` with control the statements run with no busy wait of the engine's, which polls no
    /// limit, and a busy lock is tried again under the limit, as a bounded use's first statement is: a limit that
    /// stops answers [`KernelError::Deadline`]. The fence is read inside a write transaction that is rolled back,
    /// which shows that the engine can write the log and writes no byte of it.
    fn replacement_writer(
        &self,
        limit: Option<&AcquireLimit>,
        stopped: Option<&dyn Fn() -> bool>,
    ) -> Result<Connection, KernelError> {
        let limit = limit.filter(|limit| limit.has_control() || stopped.is_some());
        let started = Instant::now();
        // The new connection's `data_version` says nothing of what was written ahead of its open.
        self.in_order_at.store(-1, Ordering::SeqCst);
        self.assert_held_store_file()?;
        let writer = Connection::open_with_flags(
            &self.db_path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
                | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(|_| KernelError::Io)?;
        apply_preclassification_profile(&writer).map_err(|_| KernelError::Io)?;
        if limit.is_some() {
            writer
                .busy_timeout(std::time::Duration::ZERO)
                .map_err(|_| KernelError::Io)?;
        }
        self.assert_held_store_file()?;
        // The engine opens a file it may not write for reading alone, where `BEGIN IMMEDIATE` below still succeeds.
        if writer
            .is_readonly(rusqlite::MAIN_DB)
            .map_err(|_| KernelError::Io)?
        {
            return Err(KernelError::Io);
        }
        let mode: String = replacement_step(limit, stopped, started, || {
            writer.query_row("PRAGMA journal_mode", [], |row| row.get(0))
        })?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(KernelError::Io);
        }
        writer
            .pragma_update(None, "synchronous", "FULL")
            .map_err(|_| KernelError::Io)?;
        replacement_step(limit, stopped, started, || {
            writer.execute_batch("BEGIN IMMEDIATE")
        })?;
        let durable = durable_fence_epoch(&writer).map_err(|_| KernelError::Io);
        writer
            .execute_batch("ROLLBACK")
            .map_err(|_| KernelError::Io)?;
        if durable? != self.lease_epoch {
            return Err(KernelError::FenceLost);
        }
        self.assert_held_store_file()?;
        if limit.is_some() {
            writer
                .pragma_update(None, "busy_timeout", BUSY_TIMEOUT_MS)
                .map_err(|_| KernelError::Io)?;
        }
        Ok(writer)
    }

    /// Runs a truncating checkpoint of the write-ahead log on the writer and returns whether it was held back by no
    /// one and left the log file empty. The wait for the writer ends at `deadline`; the checkpoint itself waits for a
    /// reader or a lock no longer than the store's busy wait. One that was held back is not tried again here; the
    /// caller repeats, and where the truncation is owed the store's maintenance does, in each call that meets the
    /// condition of [`Self::run_staging_maintenance`]. One that left the held root's log empty pays what is owed.
    ///
    /// # Errors
    ///
    /// Returns [`KernelError::Deadline`] when `deadline` passed ahead of the checkpoint and [`KernelError::Io`] when
    /// it could not run or the held root's log could not be opened, synced or measured. Where that log was empty it
    /// returns [`KernelError::Io`] too when the store's name no longer leads to the held root and its store file;
    /// `Ok(false)` says nothing of where that name leads.
    pub fn checkpoint_truncate(&self, deadline: Instant) -> Result<bool, KernelError> {
        self.truncate_log(deadline, None)
    }

    /// Marks a truncation of the log as owed, for the caller whose commit overwrote text that the log or the store's
    /// file can still hold. A store owes one from its open on as well. [`Self::run_staging_maintenance`] says when it
    /// is tried, until a truncating checkpoint leaves the log empty.
    pub fn owe_log_truncation(&self) {
        self.truncation_owed.store(true, Ordering::Release);
    }

    /// Whether a truncation of the log is owed ([`Self::owe_log_truncation`]), for a caller that reports it.
    pub fn owes_log_truncation(&self) -> bool {
        self.truncation_owed.load(Ordering::Acquire)
    }

    /// Tries the truncation once where it is owed and the maintenance call that asks counted no failed candidate, by the
    /// rule at the head of that call. It waits no longer than [`OWED_TRUNCATION_WAIT`] for the writer and then for a
    /// reader or a lock. A try that fails or is held back leaves it owed.
    pub(super) fn pay_owed_truncation(&self, failed_candidates: usize) {
        if failed_candidates == 0 && self.truncation_owed.load(Ordering::Acquire) {
            let wait = OWED_TRUNCATION_WAIT;
            let _ = self.truncate_log(Instant::now() + wait, Some(wait));
        }
    }

    /// [`Self::checkpoint_truncate`], which waits for a reader or a lock no longer than `wait` where one is given, and
    /// puts the writer's own wait back behind the checkpoint, whatever it answered.
    fn truncate_log(&self, deadline: Instant, wait: Option<Duration>) -> Result<bool, KernelError> {
        #[cfg(feature = "test-support")]
        self.storage_step(crate::ArtifactStorageStep::LogTruncate)
            .map_err(|_| KernelError::Io)?;
        let writer = self.lock_writer_within(&AcquireLimit::until(deadline))?;
        let saved = wait.map(|wait| -> rusqlite::Result<Duration> {
            let read: i32 = writer.query_row("PRAGMA busy_timeout", [], |row| row.get(0))?;
            writer.busy_timeout(wait)?;
            Ok(Duration::from_millis(u64::try_from(read).unwrap_or(0)))
        });
        let saved = saved.transpose().map_err(super::map_sqlite)?;
        let held_back = writer.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0));
        // By the engine's own setter, which prepares no statement, and ahead of the checkpoint's answer.
        let restored = saved.map_or(Ok(()), |saved| writer.busy_timeout(saved));
        restored.map_err(super::map_sqlite)?;
        if held_back.map_err(super::map_sqlite)? {
            return Ok(false);
        }
        // SQLite does not sync the truncation, and a power cut could bring the frames back. The log is opened as the
        // held root's entry, whatever stands under the root's name by now. The writer holds the log open, so an entry
        // that is gone or is no regular file is not the file it truncated. The length is read ahead of the writer's
        // release, so no later commit of this store stands in the log.
        let name = self.db_path.file_name().ok_or(KernelError::Io)?;
        let log = open_regular_at(&self.root_directory, &suffix_path(Path::new(name), "-wal"))
            .and_then(|log| log.sync_all().and_then(|()| log.metadata()));
        let emptied = log.map(|log| log.len() == 0).map_err(|_| KernelError::Io)?;
        if emptied {
            // A root that stands in the held one's place answers `Io` and pays nothing. An entry of the log's name
            // that alone was replaced inside the held root is not told from the log.
            self.assert_held_store_file()?;
            // Cleared ahead of the writer's release: a commit that overwrites behind this truncation comes behind the
            // clearing too, and what it marks as owed stays.
            self.truncation_owed.store(false, Ordering::Release);
            #[cfg(feature = "test-support")]
            self.storage_step(crate::ArtifactStorageStep::LogTruncated)
                .map_err(|_| KernelError::Io)?;
        }
        Ok(emptied)
    }

    /// Opens a window in which stored artifact classification may change.
    ///
    /// The generation is odd while the returned guard lives and even again
    /// once it drops, whether or not the change succeeded, so a reader that
    /// observed the same even value on both sides of its snapshot knows the
    /// classification it read was not changing underneath it.
    pub(super) fn begin_classification_change(&self) -> ClassificationChange<'_> {
        self.classification_generation
            .fetch_add(1, Ordering::SeqCst);
        ClassificationChange {
            generation: &self.classification_generation,
            #[cfg(feature = "test-support")]
            _writer: None,
        }
    }

    /// Holds the classification window open without changing any artifact, so
    /// every eligibility snapshot taken meanwhile has no reusable generation.
    /// Every opener holds the writer lock, so this hook takes it too: a
    /// production change waits behind the held window instead of overlapping
    /// it. A second window from the holder's own thread would wait on itself,
    /// so it is refused before the lock; the check and the increment are one
    /// atomic update, so two racing holders cannot both pass.
    #[cfg(feature = "test-support")]
    pub fn hold_classification_change_for_test(&self) -> ClassificationChange<'_> {
        assert!(
            self.classification_generation
                .load(Ordering::SeqCst)
                .is_multiple_of(2),
            "a classification window is already open"
        );
        let writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        self.classification_generation
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |generation| {
                generation.is_multiple_of(2).then_some(generation + 1)
            })
            .expect("a classification window is already open");
        ClassificationChange {
            generation: &self.classification_generation,
            _writer: Some(writer),
        }
    }

    /// Polls `candidates` from `start` until one is free or `check` says stop,
    /// so every bounded acquisition shares one poison-check order and one
    /// backoff. Answers the index of the candidate it took with its guard.
    fn acquire_within<'pool>(
        &self,
        candidates: &'pool [Mutex<Connection>],
        start: usize,
        check: impl Fn() -> Result<(), KernelError>,
        on_wait: impl Fn(),
    ) -> Result<(usize, std::sync::MutexGuard<'pool, Connection>), KernelError> {
        loop {
            if self.poisoned.load(Ordering::Acquire) {
                return Err(KernelError::InvalidRestore);
            }
            for offset in 0..candidates.len() {
                check()?;
                let index = (start + offset) % candidates.len();
                let guard = match candidates[index].try_lock() {
                    Ok(guard) => guard,
                    Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
                    Err(TryLockError::WouldBlock) => continue,
                };
                if self.poisoned.load(Ordering::Acquire) {
                    return Err(KernelError::InvalidRestore);
                }
                check()?;
                return Ok((index, guard));
            }
            check()?;
            on_wait();
            std::thread::sleep(WRITER_ACQUIRE_POLL);
        }
    }

    pub(super) fn lock_reader(&self) -> Result<PooledConnection<'_>, KernelError> {
        if let Some(limit) = READS_WITHIN.with_borrow(Clone::clone) {
            return self.lock_reader_within(&limit)?.held_to(limit);
        }
        if self.poisoned.load(Ordering::Acquire) {
            return Err(KernelError::InvalidRestore);
        }
        #[cfg(feature = "test-support")]
        self.plain_reader_acquisitions
            .fetch_add(1, Ordering::SeqCst);
        let index = self.next_reader.fetch_add(1, Ordering::Relaxed) % self.readers.len();
        let reader = self.readers[index]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.poisoned.load(Ordering::Acquire) {
            return Err(KernelError::InvalidRestore);
        }
        self.hand_out_reader(index, reader)
    }

    /// Holds every reader connection for `duration`, so a deadline-bounded read
    /// path can be observed returning at its own bound. `held` is passed once
    /// every reader is locked, so the caller waiting on it starts the bounded
    /// read against a fully occupied pool.
    #[cfg(feature = "test-support")]
    pub fn hold_readers_for_test(&self, held: &std::sync::Barrier, duration: std::time::Duration) {
        self.with_readers_held_for_test(|| {
            held.wait();
            std::thread::sleep(duration);
        });
    }

    #[cfg(feature = "test-support")]
    pub fn with_readers_held_for_test<T>(&self, operation: impl FnOnce() -> T) -> T {
        let guards = self
            .readers
            .iter()
            .map(|reader| reader.lock().unwrap_or_else(PoisonError::into_inner))
            .collect::<Vec<_>>();
        let result = operation();
        drop(guards);
        result
    }

    /// Each pooled reader's `PRAGMA mmap_size`, so a test can check the readers a restore installs.
    #[cfg(feature = "test-support")]
    pub fn reader_mmap_sizes_for_test(&self) -> Vec<i64> {
        self.readers
            .iter()
            .map(|reader| {
                reader
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .query_row("PRAGMA mmap_size", [], |row| row.get(0))
                    .unwrap_or(-1)
            })
            .collect()
    }

    #[cfg(feature = "test-support")]
    pub fn invalidate_writer_fence_for_test(&self) -> Result<(), KernelError> {
        let writer = self.lock_writer()?;
        writer
            .execute(
                "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
                [],
            )
            .map_err(|_| KernelError::Io)?;
        Ok(())
    }

    #[allow(
        dead_code,
        reason = "connection ownership is restricted to kernel mutation modules"
    )]
    pub(crate) fn with_writer<T>(
        &self,
        operation: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> Result<T, KernelError> {
        let mut writer = self.hand_out_writer(
            self.writer.lock().unwrap_or_else(PoisonError::into_inner),
            None,
            None,
        )?;
        // `BEGIN IMMEDIATE` blocks a competing writer until this transaction ends.
        // The fence check and the mutation are therefore atomic.
        let tx = writer
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| KernelError::Io)?;
        let durable_epoch: i64 = tx
            .query_row(
                "SELECT writer_epoch FROM writer_fence WHERE id=0",
                [],
                |row| row.get(0),
            )
            .map_err(|_| KernelError::FenceLost)?;
        if u64::try_from(durable_epoch).ok() != Some(self.lease_epoch) {
            return Err(KernelError::FenceLost);
        }
        let value = operation(&tx).map_err(|_| KernelError::Io)?;
        tx.commit().map_err(|_| KernelError::Io)?;
        Ok(value)
    }

    #[allow(
        dead_code,
        reason = "connection ownership is restricted to kernel query modules"
    )]
    pub(crate) fn with_reader<T>(
        &self,
        operation: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, KernelError> {
        let index = self.next_reader.fetch_add(1, Ordering::Relaxed) % self.readers.len();
        // Recovering a poisoned reader guard keeps its pool slot usable.
        // `Transaction::Drop` rolls back after a closure panic.
        let reader = self.readers[index]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let mut reader = self.hand_out_reader(index, reader)?;
        // After its first read, the transaction keeps one snapshot for the
        // closure. Several reads therefore observe one consistent state.
        let tx = reader.transaction().map_err(map_sqlite_to_io)?;
        let value = operation(&tx).map_err(map_sqlite_to_io)?;
        tx.commit().map_err(map_sqlite_to_io)?;
        Ok(value)
    }
}

enum HeaderState {
    Pristine,
    Kernel,
}

/// `Path::exists` maps every error to `false`; only `NotFound` counts as absence.
fn entry_exists(path: &Path) -> Result<bool, KernelError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(KernelError::Io),
    }
}

/// A zero-length main file has never held a committed page.
///
/// A `-journal` does not prevent treating an empty main file as pristine.
fn classify_empty_family(path: &Path) -> Result<HeaderState, KernelError> {
    if entry_exists(&suffix_path(path, "-wal"))? || entry_exists(&suffix_path(path, "-shm"))? {
        return Err(KernelError::Inconclusive);
    }
    Ok(HeaderState::Pristine)
}

fn inspect_header(path: &Path) -> Result<HeaderState, KernelError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return classify_empty_family(path),
        Err(_) => return Err(KernelError::Io),
    };
    if !metadata.is_file() {
        return Err(KernelError::Inconclusive);
    }
    if metadata.len() == 0 {
        return classify_empty_family(path);
    }
    if metadata.len() < 100 {
        return Err(KernelError::Inconclusive);
    }
    // An entry swapped in behind the check above is no link to follow and no FIFO to wait on.
    classify_header(&read_header(path).map_err(map_unread_header)?)
}

/// The answer to a failed [`read_header`]. A link, an entry that the read found to be no regular file, and a file too
/// short for a header are no store's file; any other failure is one of the read and says nothing of what the file
/// holds.
fn map_unread_header(error: std::io::Error) -> KernelError {
    let link = error.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error());
    // The kind alone would take a call that failed with `EINVAL` as well.
    let irregular = error.kind() == ErrorKind::InvalidInput && error.raw_os_error().is_none();
    if link || irregular || error.kind() == ErrorKind::UnexpectedEof {
        return KernelError::Inconclusive;
    }
    KernelError::Io
}

/// The answer of the identity check to a failed call of the engine. An I/O failure, a lack of memory and a lock are
/// failures of the call and no verdict on the store, which can open once they are gone. SQLite hands out some failed
/// reads as a corrupt store, an `EIO` that ends a running statement among them, so every other failure of the engine is
/// [`KernelError::Unread`], which a later open tells apart. An error that the engine did not give, as a value of
/// another type than the column's, is a verdict on what was read.
fn map_unread_identity(error: rusqlite::Error) -> KernelError {
    use rusqlite::ffi::ErrorCode;
    match error.sqlite_error_code() {
        Some(ErrorCode::SystemIoFailure | ErrorCode::OutOfMemory) => KernelError::Io,
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => KernelError::Busy,
        Some(_) => KernelError::Unread,
        None => KernelError::Inconclusive,
    }
}

/// The main file at `path`, opened to read: a link in the file's own place is refused, and a FIFO is not waited on. The
/// opened entry is refused where it is no regular file: it may have taken the file's place since the check of its kind.
fn open_main_file(path: &Path) -> std::io::Result<File> {
    open_regular_at(rustix::fs::CWD, path)
}

/// [`open_main_file`] for `path` as an entry of `directory`, whatever stands under that directory's own name.
fn open_regular_at(directory: impl std::os::fd::AsFd, path: &Path) -> std::io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let mode = rustix::fs::Mode::empty();
    let file = File::from(rustix::fs::openat(directory, path, flags, mode)?);
    if !file.metadata()?.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    Ok(file)
}

/// The first 100 bytes of the file at `path`, SQLite's database header.
fn read_header(path: &Path) -> std::io::Result<[u8; 100]> {
    let mut header = [0_u8; 100];
    open_main_file(path)?.read_exact(&mut header)?;
    Ok(header)
}

/// Reads the main file once from its start to the length it had at its open, in pieces of 1 MiB, and returns what took
/// them, a [`Sink`] for the open: where memory holds the file, the check that follows finds its pages in the page
/// cache. Where no log with content stands beside the file, the read ends with the pages that the file's header counts
/// where that comes first ([`database_end`]): SQLite reads no page past them, and a tail that some tool left there is
/// a hole as long as the tool chose. Beside a log the header's count ends nothing. The log can hold a newer first page
/// with a larger count, and the file can hold pages past its own count, which a checkpoint wrote while the first page
/// stayed behind, because the checkpoint was cut or because a reader held it back. A connection that rebuilds the
/// log's index reads those pages from the log; one that joins an index another connection keeps reads them from the
/// file, and the lease keeps no plain SQLite connection of another process off the store.
///
/// `quick_check` reads the pages of the database's trees in the trees' order, one page to a read at scattered
/// offsets. With the file out of the cache such reads mostly wait for the device one by one, where reads in the file's
/// order let the system read ahead of them. The `-wal` is left out, since SQLite reads it in order itself where it
/// rebuilds the log's index.
///
/// The read names the bytes ahead of each piece to the system ([`read_advised`]) by `posix_fadvise`, so that the
/// system can work on the file ahead of the piece that is taken. A failed advice is passed over, and the advice does
/// not stand in for the reads: the system may bring a part of what an advice names, and the read takes every byte up
/// to its end whatever an advice brought.
fn read_through<W: std::io::Write + Default>(path: &Path) -> std::io::Result<W> {
    let file = open_main_file(path)?;
    let mut length = file.metadata()?.len();
    // A log that cannot be looked at counts as one with content.
    let no_log = match fs::symlink_metadata(suffix_path(path, "-wal")) {
        Ok(log) => log.len() == 0,
        Err(error) => error.kind() == ErrorKind::NotFound,
    };
    if no_log {
        length = length.min(database_end(&file)?);
    }
    read_advised(&file, length, |at, bytes, advice| {
        let _ = rustix::fs::fadvise(&file, at, Some(bytes), advice);
    })
}

/// Takes `length` bytes of `file` in pieces of 1 MiB into what it returns. Ahead of each piece it has `advise` name
/// the bytes not yet named up to [`ASKED_AHEAD`] past the piece's start, or up to `length` where that comes first, in
/// the file's order, each range of [`ADVICE_BYTES`] at most and each as `WILLNEED`.
fn read_advised<W: std::io::Write + Default>(
    file: impl Read,
    length: u64,
    mut advise: impl FnMut(u64, NonZeroU64, Advice),
) -> std::io::Result<W> {
    let mut file = file.take(length);
    let mut taken = W::default();
    let mut piece = vec![0_u8; 1 << 20];
    let mut advised = 0;
    loop {
        let ahead = length.min(length - file.limit() + ASKED_AHEAD);
        while let Some(bytes) = NonZeroU64::new(ADVICE_BYTES.min(ahead - advised)) {
            advise(advised, bytes, Advice::WillNeed);
            advised += bytes.get();
        }
        match file.read(&mut piece) {
            Ok(0) => return Ok(taken),
            Ok(count) => taken.write_all(&piece[..count])?,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

/// How far past the start of the piece it is about to take [`read_advised`] has named the file to the system: a fixed
/// distance, 64 advices of [`ADVICE_BYTES`], chosen on one Linux volume and read from no device. The count of advices
/// says nothing of how many requests a device works on at once.
const ASKED_AHEAD: u64 = 8 << 20;

/// The most bytes that one advice of [`read_advised`] names. On Linux an advice that names more than the larger of
/// the device's readahead window and its largest request is cut there, and its rest is not read ahead unless the file
/// system widens it; 128 KiB is the least readahead window that Linux gives a device where nothing has set another,
/// so an advice of this size is not cut there. Where a device takes larger requests, advices of this size can make
/// more requests of it than the reads alone would, which may cost time on a volume that is held to a count of
/// requests in a second.
const ADVICE_BYTES: u64 = 128 << 10;

/// Where the database in `file` ends by its header's page size and count of pages, for a file that has no log with
/// content beside it. SQLite goes by that count where it is not 0 and the header's two change counters agree, and by
/// the file's length otherwise; so does this, which then gives no bound, as it gives none for a page size that SQLite
/// refuses. A header that cannot be read is an error, which ends the read ahead.
fn database_end(file: &File) -> std::io::Result<u64> {
    let mut header = [0_u8; 100];
    file.read_exact_at(&mut header, 0)?;
    // A page size of 65,536 bytes is written as 1; the others that SQLite takes are the powers of two from 512 on.
    let page = match u16::from_be_bytes([header[16], header[17]]) {
        1 => 65_536,
        bytes if bytes >= 512 && bytes.is_power_of_two() => u64::from(bytes),
        _ => return Ok(u64::MAX),
    };
    let pages = u32::from_be_bytes([header[28], header[29], header[30], header[31]]);
    if pages == 0 || header[24..28] != header[92..96] {
        return Ok(u64::MAX);
    }
    Ok(u64::from(pages) * page)
}

/// The state of a main file whose first 100 bytes, SQLite's database header, are the first of `header`.
fn classify_header(header: &[u8]) -> Result<HeaderState, KernelError> {
    if &header[..16] != SQLITE_HEADER {
        return Err(KernelError::Foreign);
    }
    let application_id =
        u32::from_be_bytes(header[68..72].try_into().map_err(|_| KernelError::Io)?);
    if application_id != KERNEL_APPLICATION_ID {
        return Err(KernelError::Foreign);
    }
    Ok(HeaderState::Kernel)
}

/// A family with every mark of a first open that its process's end cut inside one of its two rollback-mode
/// transactions, held by the descriptors that the main file's page 1 and the journal were read through.
struct CutFirstOpen {
    main: File,
    journal: File,
}

impl CutFirstOpen {
    /// The family below `root`, where it has these marks: no `-wal` and no `-shm`; a main file and a journal that are
    /// their owner's alone, with one link, as the first open makes them; the kernel's header on pages of 4,096 bytes;
    /// and a journal of the shape that one of the two transactions writes, which names no other file. Beside the
    /// switch's journal the main file is this build's schema with no commit and an unstamped fence. Beside the
    /// schema's it is that, or the part of it that the cut let through, known by the marks that [`KernelStore::open`]
    /// names.
    fn find(root: &File, path: &Path) -> Option<Self> {
        let absent = |suffix| entry_exists(&suffix_path(path, suffix)).is_ok_and(|exists| !exists);
        if !absent("-wal") || !absent("-shm") {
            return None;
        }
        let open = |name| super::durable_fs::open_regular_nofollow(root, name).ok();
        let (journal, main) = (open("kernel.sqlite-journal")?, open("kernel.sqlite")?);
        let (mut page, mut bytes) = ([0_u8; PAGE_BYTES], Vec::new());
        main.read_exact_at(&mut page, 0).ok()?;
        // Every count below is in pages of `PAGE_BYTES`, so a file of another page size is no first open of this build's.
        if page[16..18] != (PAGE_BYTES as u16).to_be_bytes() {
            return None;
        }
        // The bound passes the longest journal that is taken, the switch's of 4,616 bytes, so that a longer journal
        // is read as longer and is not cut to that shape.
        (&journal).take(8_192).read_to_end(&mut bytes).ok()?;
        // A journal that ends in the magic names another file, which SQLite follows and removes. A first open's names
        // none; page 1's last bytes and the record's checksum could still spell one inside the switch's journal.
        if !matches!(classify_header(&page), Ok(HeaderState::Kernel))
            || bytes.ends_with(JOURNAL_MAGIC)
        {
            return None;
        }
        // A page cut short counts as a page, as SQLite counts it, so it makes the file longer than the journal says.
        let length = main.metadata().ok()?.len();
        let pages = u32::try_from(length.div_ceil(PAGE_BYTES as u64)).ok()?;
        // A main file that cannot be told to be unused is left to the classification, which refuses it while its
        // journal stands.
        let unused = || is_unused_store(path).unwrap_or(false);
        let marked = if bytes == first_open_journal(&bytes, 0, None) {
            // SQLite writes a transaction's new pages in order, and page 1 names their final count, so a cut among
            // the schema's leaves a file shorter than its own header says. Page 1 is this build's by what its header
            // holds: the format epoch, and the counts of pages and of schema changes that this build's schema takes.
            // A copy that SQLite writes of a whole database has the first change counter too, but not its source's
            // count of schema changes: `VACUUM INTO` adds one to that, and a backup into a new file counts one.
            let expected = expected_identity().ok()?;
            let epoch = i32::try_from(KERNEL_FORMAT_EPOCH).ok()?;
            let cut_short = page[24..28] == FIRST_CHANGE
                && page[28..32] == expected.schema_pages.to_be_bytes()
                && page[40..44] == expected.schema_changes.to_be_bytes()
                && page[60..64] == epoch.to_be_bytes()
                && pages < expected.schema_pages;
            cut_short || unused()
        } else {
            bytes == first_open_journal(&bytes, pages, Some(page)) && unused()
        };
        marked.then_some(Self { main, journal })
    }

    /// Rolls the journal back through a writer's connection. The schema's leads back to an empty main file and the
    /// switch's to the schema in rollback mode; the open takes either from there.
    ///
    /// The connection resolves the main file by name when it opens and the journal at its first read, which writes.
    /// Between the two, the marks are read once more and both names are held to the files that carried them at the
    /// first reading. A change that neither shows at that check is not seen.
    fn roll_back(
        &self,
        root: &File,
        root_path: &Path,
        path: &Path,
        hook: Option<&mut dyn FnMut(OpenPhase)>,
    ) -> Result<(), KernelError> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|_| KernelError::Io)?;
        if let Some(hook) = hook {
            hook(OpenPhase::BeforeFirstOpenRollback);
        }
        assert_root_unchanged(root, root_path)?;
        Self::find(root, path).ok_or(KernelError::Io)?;
        for (name, file) in [
            ("kernel.sqlite", &self.main),
            ("kernel.sqlite-journal", &self.journal),
        ] {
            super::backup::assert_entry_is_descriptor(root, name.as_ref(), file)
                .map_err(|_| KernelError::Io)?;
        }
        conn.query_row("SELECT COUNT(*) FROM sqlite_schema", [], |_| Ok(()))
            .map_err(|_| KernelError::Io)
    }
}

/// The journal that a transaction of the first open writes, with the nonce of `journal`: SQLite's header in a sector
/// of zeros, and for the switch to WAL, which finds a main file of `pages` pages, the record of page 1. `page` is the
/// main file's page 1, which the record equals outside the fields that the switch writes; those it holds as the
/// schema's transaction, the database's first, left them. One of them is taken from `journal` like the nonce and held
/// to no value: the version of the SQLite that wrote page 1 last, since the schema's transaction may have run under
/// another library than the switch, or than this open. The record's checksum is SQLite's: the nonce and every 200th
/// byte of the page, from its end. The record of a journal equal to this writes back nothing but those fields. Such
/// a journal names another file only where its last bytes, which are page 1's and the checksum's, spell the magic
/// behind a name; [`CutFirstOpen::find`] refuses that one.
fn first_open_journal(journal: &[u8], pages: u32, page: Option<[u8; PAGE_BYTES]>) -> Vec<u8> {
    let nonce = journal.get(12..16).and_then(|nonce| nonce.try_into().ok());
    let nonce = nonce.map_or(0, u32::from_be_bytes);
    let records = u32::from(page.is_some());
    let mut expected = JOURNAL_MAGIC.to_vec();
    for field in [records, nonce, pages, 512, PAGE_BYTES as u32] {
        expected.extend(field.to_be_bytes());
    }
    expected.resize(512, 0);
    let Some(mut page) = page else {
        return expected;
    };
    // The versions of the format, the change counter, and the counter and SQLite's version at the last write.
    page[18..20].copy_from_slice(&[1, 1]);
    page[24..28].copy_from_slice(&FIRST_CHANGE);
    page[92..96].copy_from_slice(&FIRST_CHANGE);
    if let Some(version) = journal.get(612..616) {
        page[96..100].copy_from_slice(version);
    }
    let sum = |sum: u32, byte: &u8| sum.wrapping_add(u32::from(*byte));
    let checksum = page.iter().rev().skip(199).step_by(200).fold(nonce, sum);
    expected.extend(1_u32.to_be_bytes());
    expected.extend(page);
    expected.extend(checksum.to_be_bytes());
    expected
}

/// Whether the main file alone is this build's schema with no commit and an unstamped writer fence. `immutable`
/// ignores the journal and changes no byte. The two small reads come first and can only refuse: they tell a used store
/// apart ahead of the classification, which reads every page.
fn is_unused_store(path: &Path) -> Result<bool, KernelError> {
    let mut conn =
        open_for_classification(storage::immutable_uri(path), OpenFlags::SQLITE_OPEN_URI)?;
    let unused: bool = conn
        .query_row(
            "SELECT writer_epoch=-1 AND NOT EXISTS(SELECT 1 FROM commit_log) FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .map_err(map_unread_identity)?;
    Ok(unused
        && matches!(
            classify_open_kernel(&mut conn, expected_identity()?)?,
            OpenIdentity::Exact { .. }
        ))
}

struct ExpectedIdentity {
    digest: String,
    inventory: Vec<(String, String)>,
    /// SQLite's count of the schema's changes behind the transaction that installs it.
    schema_changes: u32,
    /// The pages of the database behind that transaction.
    schema_pages: u32,
}

static EXPECTED_IDENTITY: LazyLock<Option<ExpectedIdentity>> = LazyLock::new(|| {
    let mut conn = Connection::open_in_memory().ok()?;
    apply_kernel_schema(&mut conn, "00000000000000000000000000000000", 0).ok()?;
    Some(ExpectedIdentity {
        digest: kernel_schema_digest(&conn).ok()?,
        inventory: kernel_schema_object_inventory(&conn).ok()?,
        schema_changes: conn
            .query_row("PRAGMA schema_version", [], |row| row.get(0))
            .ok()?,
        schema_pages: conn
            .query_row("PRAGMA page_count", [], |row| row.get(0))
            .ok()?,
    })
});

fn expected_identity() -> Result<&'static ExpectedIdentity, KernelError> {
    EXPECTED_IDENTITY.as_ref().ok_or(KernelError::Io)
}

/// The lowercase SHA-256 the shipped Kernel schema installs and every open checks against: the identity a deployment record names when it binds itself to one baseline.
pub fn kernel_baseline_digest() -> Result<&'static str, KernelError> {
    expected_identity().map(|identity| identity.digest.as_str())
}

/// Classification must leave the database and its `-wal` byte-identical.
///
/// The `Foreign`, `Inconclusive` and `Unread` outcomes promise untouched durable content.
/// Journal recovery and WAL checkpointing would both break that promise.
///
/// A read-only open may recreate a missing `-shm`; it contains no durable data.
/// SQLite rebuilds the `-shm` from the `-wal` on demand. Where no `-wal` stands,
/// it makes one of no bytes, which reads as none.
///
/// A standing `-journal` that is no regular file is refused here: SQLite opens it by name, and would wait on a FIFO
/// that has no writer. The check is made again behind the read below, and then of the main file too.
///
/// One journal is rolled back ahead of this: the journal of a first open that its process's end cut ([`CutFirstOpen`]).
/// A cut first open holds no commit, since a store takes its first commit behind the switch to WAL, the database's
/// second transaction, which such a journal shows unfinished.
///
/// `read_ahead` reads the main file through ahead of the check. It runs behind that refusal, so a refused family costs
/// no read, and ahead of the connection, since closing a descriptor of the file drops this process's SQLite locks on
/// it. A read that fails changes no verdict: the check opens the path for itself and answers for the file it finds
/// there. Where the check answers [`KernelError::Unread`], a failed read of the main file here, or of the log behind
/// the check, says that the disk and not the store is at fault, and the answer is [`KernelError::Io`].
fn classify_existing_family(
    path: &Path,
    read_ahead: impl FnOnce(&Path) -> std::io::Result<Sink>,
) -> Result<OpenIdentity, KernelError> {
    let journal = suffix_path(path, "-journal");
    let irregular = |entry: &Path| fs::symlink_metadata(entry).is_ok_and(|found| !found.is_file());
    if irregular(&journal) {
        return Err(KernelError::Inconclusive);
    }
    let read = read_ahead(path);
    // The read of a file out of the page cache can take seconds, and SQLite opens both names anew.
    if irregular(path) || irregular(&journal) {
        return Err(KernelError::Inconclusive);
    }
    let identity = open_for_classification(path, OpenFlags::empty()).and_then(|mut conn| {
        #[cfg(feature = "test-support")]
        if let Some(prepare) = BEFORE_CLASSIFICATION.take() {
            prepare(&conn);
        }
        classify_open_kernel(&mut conn, expected_identity()?)
    });
    let failed = |read: std::io::Result<Sink>| {
        read.is_err_and(|error| {
            error.kind() != ErrorKind::NotFound && map_unread_header(error) == KernelError::Io
        })
    };
    let read_log = || {
        let mut log = open_main_file(&suffix_path(path, "-wal"))?;
        std::io::copy(&mut log, &mut sink()).map(|_| sink())
    };
    match identity {
        Err(KernelError::Unread) if failed(read) || failed(read_log()) => Err(KernelError::Io),
        identity => identity,
    }
}

#[cfg(feature = "test-support")]
type BeforeClassification = Box<dyn FnOnce(&Connection)>;

#[cfg(feature = "test-support")]
thread_local! {
    /// What [`KernelStore::before_next_classification_for_test`] left for [`classify_existing_family`].
    static BEFORE_CLASSIFICATION: std::cell::Cell<Option<BeforeClassification>> =
        const { std::cell::Cell::new(None) };
}

/// A read-only connection to a family whose identity is not yet known; `flags` adds to the read-only open's own.
fn open_for_classification(
    name: impl AsRef<Path>,
    flags: OpenFlags,
) -> Result<Connection, KernelError> {
    let conn = Connection::open_with_flags(
        name,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX | flags,
    )
    .map_err(map_unread_identity)?;
    conn.pragma_update(None, "query_only", "ON")
        .map_err(map_unread_identity)?;
    conn.pragma_update(None, "trusted_schema", "OFF")
        .map_err(map_unread_identity)?;
    conn.pragma_update(None, "busy_timeout", BUSY_TIMEOUT_MS)
        .map_err(map_unread_identity)?;
    Ok(conn)
}

enum OpenIdentity {
    Exact { highest_commit: i64 },
    Mismatch,
}

/// Where an open of `root` is refused because its store stands below its record of acknowledged commits, or because
/// that record is damaged: the paths of the store's file and of the record. Writes to neither. The store opens again
/// with its directory restored from a backup, or with the record removed, which gives up the commits behind it. To be
/// asked behind an open that answered [`KernelError::Inconclusive`]: the record is read first,
/// so a running store that commits between the two reads is not named, and one that restores there can be. The
/// calling process must hold no connection to the store: the header's read closes a descriptor of its file, which
/// drops every SQLite lock the process holds on it.
pub fn store_refused_by_its_record(root: &Path) -> Option<[PathBuf; 2]> {
    let store = root.join("kernel.sqlite");
    let recorded = CommitRecord::position(&open_root_directory(root).ok()?);
    let highest_commit = match inspect_header(&store).ok()? {
        HeaderState::Pristine => 0,
        // No read ahead: this asks under no lease, and an open that failed at the check or behind it made the read.
        HeaderState::Kernel => match classify_existing_family(&store, |_| Ok(sink())).ok()? {
            OpenIdentity::Exact { highest_commit } => highest_commit,
            OpenIdentity::Mismatch => return None,
        },
    };
    let refused = recorded.map_or_else(
        |error| error == KernelError::Inconclusive,
        |position| position > Some(highest_commit.max(0)),
    );
    refused.then(|| [store, root.join(COMMIT_RECORD_NAME)])
}

struct FormatMarker {
    epoch: i64,
    incarnation: String,
    schema_digest: String,
    created_at: i64,
    marker_digest: String,
}

/// Verifies page integrity, foreign keys, format marker, and schema identity.
///
/// Returns `IdentityMismatch` only for a structurally valid kernel family with
/// different identity. Failed integrity or marker checks are inconclusive, and so is a page that `integrity_check`
/// reports as unread. A failed call of the engine answers as [`map_unread_identity`] says.
pub(super) fn verify_exact_identity(conn: &mut Connection) -> Result<(), KernelError> {
    let integrity_check: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(map_unread_identity)?;
    if integrity_check != "ok" {
        return Err(KernelError::Inconclusive);
    }
    // `integrity_check` validates page structure, not references, so a family
    // written with `foreign_keys=OFF` can pass it while holding dangling rows.
    let foreign_key_violations: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .map_err(map_unread_identity)?;
    if foreign_key_violations != 0 {
        return Err(KernelError::Inconclusive);
    }
    match classify_open_kernel(conn, expected_identity()?)? {
        OpenIdentity::Exact { .. } => Ok(()),
        OpenIdentity::Mismatch => Err(KernelError::IdentityMismatch),
    }
}

fn classify_open_kernel(
    conn: &mut Connection,
    expected: &ExpectedIdentity,
) -> Result<OpenIdentity, KernelError> {
    let tx = conn.transaction().map_err(map_unread_identity)?;
    let quick_check: String = tx
        .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
        .map_err(map_unread_identity)?;
    if quick_check != "ok" {
        return Err(
            unread_page(&quick_check).map_or(KernelError::Inconclusive, map_unread_identity)
        );
    }
    let marker = read_valid_marker(&tx)?;
    let application_id: u32 = tx
        .query_row("PRAGMA application_id", [], |row| row.get(0))
        .map_err(map_unread_identity)?;
    let user_version: i64 = tx
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(map_unread_identity)?;
    let inventory = kernel_schema_object_inventory(&tx).map_err(map_unread_identity)?;
    let digest = kernel_schema_digest(&tx).map_err(map_unread_identity)?;
    let exact = application_id == KERNEL_APPLICATION_ID
        && user_version == KERNEL_FORMAT_EPOCH
        && marker.epoch == KERNEL_FORMAT_EPOCH
        && marker.schema_digest == expected.digest
        && digest == expected.digest
        && inventory == expected.inventory;
    let identity = if exact {
        OpenIdentity::Exact {
            highest_commit: crate::commit_read::tip(&tx).map_err(map_unread_identity)?,
        }
    } else {
        OpenIdentity::Mismatch
    };
    tx.commit().map_err(map_unread_identity)?;
    Ok(identity)
}

/// The engine's error behind the `report` of a `quick_check` that stopped at a page it could not read. SQLite answers
/// it as a row of text beside the findings on pages it did read: with the error's code for a page of a tree, and with
/// none for an overflow or a free page, whose number it has found to be in the file by then; that row is taken as a
/// failed read. A store of this build has no pointer map. In one that another tool set to auto-vacuum, the row
/// `Failed to read ptrmap key=<n>` stands for a failed read and for a bad entry alike, and is left as a finding.
fn unread_page(report: &str) -> Option<rusqlite::Error> {
    // The check of the pages alone begins its row so. The other rows hold names that the store chose.
    let report = report.strip_prefix("*** in database main ***\n")?;
    let code = match report.rsplit_once("unable to get the page. error code=") {
        Some((_, code)) => code.parse().ok()?,
        None if report.contains(": failed to get page ") => rusqlite::ffi::SQLITE_IOERR,
        None => return None,
    };
    Some(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(code),
        None,
    ))
}

fn read_valid_marker(conn: &Connection) -> Result<FormatMarker, KernelError> {
    let present: Option<i64> = conn
        .query_row(
            "SELECT 1 FROM sqlite_schema WHERE type='table' AND name='kernel_format_marker'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(map_unread_identity)?;
    if present.is_none() {
        return Err(KernelError::Inconclusive);
    }
    // A lookalike table has no singleton constraint, so `LIMIT 2` detects multiple
    // rows.
    let mut statement = conn
        .prepare(
            "SELECT format_epoch,database_incarnation_id,schema_digest,created_at,marker_digest
             FROM kernel_format_marker
             WHERE length(database_incarnation_id)=32
               AND length(schema_digest)=64
               AND length(marker_digest)=64
             LIMIT 2",
        )
        .map_err(map_unread_identity)?;
    let rows = statement
        .query_map([], |row| {
            Ok(FormatMarker {
                epoch: row.get(0)?,
                incarnation: row.get(1)?,
                schema_digest: row.get(2)?,
                created_at: row.get(3)?,
                marker_digest: row.get(4)?,
            })
        })
        .map_err(map_unread_identity)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(map_unread_identity)?;
    let [marker] = rows.as_slice() else {
        return Err(KernelError::Inconclusive);
    };
    if !is_lower_hex(&marker.incarnation, 32)
        || !is_lower_hex(&marker.schema_digest, 64)
        || !is_lower_hex(&marker.marker_digest, 64)
        || marker.epoch < 1
        || marker.created_at < 0
    {
        return Err(KernelError::Inconclusive);
    }
    let expected_marker_digest = compute_marker_digest(
        marker.epoch,
        &marker.incarnation,
        &marker.schema_digest,
        marker.created_at,
    );
    if marker.marker_digest != expected_marker_digest {
        return Err(KernelError::Inconclusive);
    }
    Ok(FormatMarker {
        epoch: marker.epoch,
        incarnation: marker.incarnation.clone(),
        schema_digest: marker.schema_digest.clone(),
        created_at: marker.created_at,
        marker_digest: marker.marker_digest.clone(),
    })
}

pub(super) fn database_incarnation_id_via(conn: &Connection) -> Result<String, KernelError> {
    checked_database_incarnation_id(
        conn.query_row_cached(
            "SELECT database_incarnation_id FROM kernel_format_marker WHERE singleton=1",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(map_sqlite)?,
    )
}

/// The stored database identity, refused as `CorruptCanonicalRow` when the marker row is absent or the identity is not 32 lowercase hex digits.
pub(super) fn checked_database_incarnation_id(
    stored: Option<String>,
) -> Result<String, KernelError> {
    stored
        .filter(|incarnation| is_lower_hex(incarnation, 32))
        .ok_or(KernelError::CorruptCanonicalRow)
}

pub(super) fn open_writer(path: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

/// Creates the database for a pristine root and applies the schema.
///
/// The file is created below the held root descriptor, so it can only land in
/// the directory the lease covers, and the descriptor is held through the
/// bootstrap. SQLite is then opened without the create flag: it must find the
/// file the pathname reaches, and both the root's entry and that pathname are
/// compared with the held descriptor before any schema is written, so neither a
/// root swapped in between nor a file swapped under the same name can receive
/// a database, not even an empty one.
fn bootstrap(
    root_directory: &File,
    path: &Path,
    mut hook: Option<&mut dyn FnMut(OpenPhase)>,
) -> Result<Connection, KernelError> {
    let name = path.file_name().ok_or(KernelError::Io)?;
    let name_str = name.to_str().ok_or(KernelError::Io)?;
    let created = match super::durable_fs::create_new_file_rw(root_directory, name_str) {
        Ok(file) => file,
        // A pristine root may already hold an empty file from an interrupted
        // earlier bootstrap; opening the existing entry identifies it the same way.
        Err(super::durable_fs::StorageError::Other(source))
            if source.kind() == ErrorKind::AlreadyExists =>
        {
            super::durable_fs::open_regular_nofollow(root_directory, name_str)
                .map_err(|_| KernelError::Io)?
        }
        Err(_) => return Err(KernelError::Io),
    };
    if let Some(hook) = hook.as_mut() {
        hook(OpenPhase::AfterDatabaseCreated);
    }
    let bound = || {
        super::backup::assert_entry_is_descriptor(root_directory, name, &created)
            .map_err(|_| KernelError::Io)?;
        super::backup::assert_same_file(root_directory, name, path, KernelError::Io)
    };
    bound()?;
    let mut conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|_| KernelError::Io)?;
    bound()?;
    apply_preclassification_profile(&conn).map_err(|_| KernelError::Io)?;
    let incarnation: String = conn
        .query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))
        .map_err(|_| KernelError::Io)?;
    apply_kernel_schema(&mut conn, &incarnation, current_time_ms()).map_err(|_| KernelError::Io)?;
    Ok(conn)
}

pub(super) fn apply_preclassification_profile(conn: &Connection) -> rusqlite::Result<()> {
    conn.set_prepared_statement_cache_capacity(PREPARED_STATEMENT_CACHE_CAPACITY);
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "trusted_schema", "OFF")?;
    conn.pragma_update(None, "busy_timeout", BUSY_TIMEOUT_MS)?;
    // REPLACE deletes the conflicting row, which fires its BEFORE DELETE trigger
    // only when recursive_triggers is ON.
    conn.pragma_update(None, "recursive_triggers", "ON")?;
    // Set for every write and not for an erase alone: a delete or a shorter update ahead of the erase would else
    // leave a copy of a text that no later statement reaches. `FAST` leaves a page that joins the free list as it is.
    // One kind of copy outlasts the setting: where balancing repacks a page or moves a row to another, the gap can keep one.
    conn.pragma_update(None, "secure_delete", "ON")?;
    Ok(())
}

/// `PRAGMA journal_mode` returns the mode now in effect rather than failing.
///
/// Readers depend on WAL for snapshot isolation, so the returned mode is checked.
pub(super) fn activate_wal(conn: &Connection) -> Result<(), KernelError> {
    let mode: String = conn
        .query_row("PRAGMA journal_mode=WAL", [], |row| row.get(0))
        .map_err(|_| KernelError::Io)?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(KernelError::Io);
    }
    conn.pragma_update(None, "synchronous", "FULL")
        .map_err(|_| KernelError::Io)
}

/// Atomically stamps `epoch` into the singleton writer-fence row.
///
/// Values outside SQLite's signed integer range or a missing singleton row
/// return `IdentityMismatch`, and a failed call of the engine `Io`.
/// The writer epoch the database carries; `0` for a database no writer has
/// fenced yet, so any acquired lease epoch exceeds it.
fn durable_fence_epoch(conn: &Connection) -> Result<u64, KernelError> {
    let durable: i64 = conn
        .query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .map_err(|error| match error.sqlite_error_code() {
            Some(_) => KernelError::Io,
            None => KernelError::IdentityMismatch,
        })?;
    Ok(u64::try_from(durable).unwrap_or(0))
}

/// Raises the durable fence to `epoch` for a database this open is taking over.
/// Refuses with `Held` when the database already carries an epoch at or above
/// it: another writer fenced it more recently, and its lease, not this one, is
/// the one the database honors.
fn raise_writer_fence(conn: &mut Connection, epoch: u64) -> Result<(), KernelError> {
    let epoch = i64::try_from(epoch).map_err(|_| KernelError::IdentityMismatch)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| KernelError::Io)?;
    let raised = tx
        .execute(
            "UPDATE writer_fence SET writer_epoch=?1 WHERE id=0 AND writer_epoch<?1",
            [epoch],
        )
        .map_err(|_| KernelError::Io)?;
    if raised != 1 {
        return Err(KernelError::Held);
    }
    tx.commit().map_err(|_| KernelError::Io)
}

/// Sets the durable fence to `epoch` regardless of what the database carried.
/// Only a restore does this: the installed family came from a backup whose
/// fence belongs to another history, and the lease this store holds is the one
/// that governs it from here on.
pub(super) fn stamp_writer_fence(conn: &mut Connection, epoch: u64) -> Result<(), KernelError> {
    let epoch = i64::try_from(epoch).map_err(|_| KernelError::IdentityMismatch)?;
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| KernelError::Io)?;
    if tx
        .execute(
            "UPDATE writer_fence SET writer_epoch=?1 WHERE id=0",
            [epoch],
        )
        .map_err(|_| KernelError::Io)?
        != 1
    {
        return Err(KernelError::IdentityMismatch);
    }
    tx.commit().map_err(|_| KernelError::Io)
}

/// A pooled reader: query-only, with the kernel profile and [`READER_MMAP_BYTES`] of memory-mapped reads, opened
/// through no link. The pool at open, the readers a restore installs and the replacement of a marked reader all
/// come from here.
pub(super) fn open_reader(path: &Path) -> Result<Connection, KernelError> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(super::map_sqlite)?;
    conn.pragma_update(None, "query_only", "ON")
        .map_err(super::map_sqlite)?;
    apply_preclassification_profile(&conn).map_err(super::map_sqlite)?;
    conn.pragma_update(None, "mmap_size", READER_MMAP_BYTES)
        .map_err(super::map_sqlite)?;
    let query_only: i64 = conn
        .query_row("PRAGMA query_only", [], |row| row.get(0))
        .map_err(super::map_sqlite)?;
    if query_only != 1 {
        return Err(KernelError::Io);
    }
    Ok(conn)
}

/// A number that changes on `connection` once another connection has committed a write, and not by its own commits.
fn data_version(connection: &Connection) -> rusqlite::Result<i64> {
    connection.query_row_cached("PRAGMA data_version", [], |row| row.get(0))
}

fn open_read_pool(path: &Path) -> Result<Vec<Mutex<Connection>>, KernelError> {
    (0..READ_POOL_SIZE)
        .map(|_| {
            open_reader(path)
                .map(Mutex::new)
                .map_err(|_| KernelError::Io)
        })
        .collect()
}

pub(super) fn family_sidecars(path: &Path) -> [PathBuf; 3] {
    [
        suffix_path(path, "-wal"),
        suffix_path(path, "-shm"),
        suffix_path(path, "-journal"),
    ]
}

/// Restricts the main database and existing SQLite sidecars to private access.
pub(super) fn harden_family(path: &Path) -> Result<(), KernelError> {
    protect_file(path).map_err(|_| KernelError::Io)?;
    for sidecar in family_sidecars(path) {
        protect_file(&sidecar).map_err(|_| KernelError::Io)?;
    }
    Ok(())
}

pub(super) fn restore_marker_path(path: &Path) -> PathBuf {
    suffix_path(path, RESTORE_MARKER_SUFFIX)
}

/// `Path::display` replaces non-UTF-8 bytes, which would name a different file.
pub(super) fn suffix_path(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Canonicalizing after creation gives every spelling of one directory one name;
/// `read_valid_restore_marker` compares the marker's `database_path` against
/// the live path by value. The returned descriptor is the directory whose mode
/// was set, so the caller can hold that directory rather than reopen the name.
///
/// Each directory made here and the root have a durable name before anything is
/// made below them: see [`make_named`].
fn prepare_root(root: &Path) -> Result<(PathBuf, File), KernelError> {
    // The path above a relative root such as `.` is empty, and nothing opens or makes it.
    let root = &std::path::absolute(root).map_err(|_| KernelError::Io)?;
    // The ancestors alone are created under the process umask; the root is created
    // owner-only by `prepare_private_dir`.
    let missing: Vec<&Path> = (root.ancestors().skip(1))
        .take_while(|path| !path.exists())
        .collect();
    for path in missing.into_iter().rev() {
        make_named(path, || match fs::create_dir(path) {
            Err(_) if !path.is_dir() => Err(KernelError::Io),
            _ => Ok(()),
        })?;
    }
    // A root that stands goes the same way: its maker may have ended before the
    // sync.
    let directory = make_named(root, || prepare_private_dir(root))?;
    let canonical = fs::canonicalize(root).map_err(|_| KernelError::Io)?;
    Ok((canonical, directory))
}

/// Makes the directory `path` with `make` and syncs the directory that holds its
/// name. A power cut keeps a name only once the directory that holds it is synced,
/// and takes every synced file below a name it loses.
///
/// The holder is opened ahead of `make` too, so where it cannot be read nothing is made
/// that the next open would take for a synced directory. The one synced is the `..` of
/// what stands at `path` behind `make`: it holds the name also where `path` ends in `..`
/// itself, or where the first was moved meanwhile.
fn make_named<T>(
    path: &Path,
    make: impl FnOnce() -> Result<T, KernelError>,
) -> Result<T, KernelError> {
    // The dot refuses a holder that is no directory; the open of a FIFO would wait.
    File::open(path.parent().unwrap_or(path).join(".")).map_err(|_| KernelError::Io)?;
    let made = make()?;
    let holder = File::open(path.join("..")).map_err(|_| KernelError::Io)?;
    sync_directory(&holder).map_err(|_| KernelError::Io)?;
    Ok(made)
}

/// A point during `KernelStore::open` at which a test hook runs. The open path
/// names it in every build; only the hook entry points are feature-gated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenPhase {
    /// After a cut first open has been recognized and the connection that rolls
    /// it back is open, before that connection's checks and its first read.
    BeforeFirstOpenRollback,
    /// After the root has been checked and the database pathname inspected,
    /// before the store's own connection opens or creates it.
    BeforeDatabaseOpen,
    /// During a pristine bootstrap, after the database file exists below the
    /// held root and before SQLite opens it.
    AfterDatabaseCreated,
    /// After the writer connection is open, before the first write through it.
    BeforeFirstWrite,
}

/// The device and inode of the regular file `name` names in `directory`; a link or any other entry is an error.
pub(crate) fn regular_entry_identity(
    directory: &File,
    name: &std::ffi::OsStr,
) -> Result<(u64, u64), KernelError> {
    let entry = rustix::fs::statat(directory, name, rustix::fs::AtFlags::SYMLINK_NOFOLLOW)
        .map_err(|_| KernelError::Io)?;
    if !rustix::fs::FileType::from_raw_mode(entry.st_mode).is_file() {
        return Err(KernelError::Io);
    }
    Ok((entry.st_dev, entry.st_ino))
}

/// Opens a store root pathname with `DIRECTORY | NOFOLLOW`.
fn open_root_directory(root: &Path) -> Result<File, KernelError> {
    rustix::fs::open(
        root,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::DIRECTORY
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map(File::from)
    .map_err(|_| KernelError::Io)
}

/// Fails with `Io` unless `root` still names the directory `held` is open on.
fn assert_root_unchanged(held: &File, root: &Path) -> Result<(), KernelError> {
    use std::os::unix::fs::MetadataExt;
    let held = held.metadata().map_err(|_| KernelError::Io)?;
    let current = fs::symlink_metadata(root).map_err(|_| KernelError::Io)?;
    if held.dev() != current.dev() || held.ino() != current.ino() {
        return Err(KernelError::Io);
    }
    Ok(())
}

/// Creates `path` owner-only if absent, then opens it `DIRECTORY | NOFOLLOW` and
/// checks and sets its mode through that one descriptor. A pathname the check
/// read and a pathname the mode change wrote could name different directories
/// after a replacement in between; the descriptor cannot.
fn prepare_private_dir(path: &Path) -> Result<File, KernelError> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
    // The umask would leave a readable window between `create_dir` and `chmod`.
    match fs::DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(_) => return Err(KernelError::Io),
    }
    let directory = open_root_directory(path)?;
    let metadata = directory.metadata().map_err(|_| KernelError::Io)?;
    // Tightening the mode of a directory another user owns would hand that
    // user, not this process, exclusive control of the store's entries, so
    // ownership is checked before any mode change, as the artifact and backup
    // directories already require.
    if metadata.uid() != rustix::process::geteuid().as_raw() {
        return Err(KernelError::Io);
    }
    if metadata.permissions().mode() & 0o777 != 0o700 {
        rustix::fs::fchmod(&directory, rustix::fs::Mode::RWXU).map_err(|_| KernelError::Io)?;
    }
    Ok(directory)
}

fn map_lease_error(error: LeaseError) -> KernelError {
    match error {
        LeaseError::Held { .. } => KernelError::Held,
        LeaseError::Io(_) => KernelError::Io,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A holder that is moved between its open and the creation leaves the new directory under another one, whose sync
    /// is the one that keeps the name.
    #[cfg(feature = "test-support")]
    #[test]
    fn a_directory_made_under_a_holder_moved_meanwhile_is_kept_by_a_sync_of_the_new_one() {
        use std::os::unix::fs::MetadataExt as _;
        let dir = tempfile::tempdir().unwrap();
        let [holder, moved] = ["holder", "moved"].map(|name| dir.path().join(name));
        fs::create_dir(&holder).unwrap();
        let path = holder.join("made");
        make_named(&path, || {
            fs::rename(&holder, &moved).unwrap();
            fs::create_dir_all(&path).map_err(|_| KernelError::Io)
        })
        .unwrap();
        let second = fs::metadata(&holder).unwrap();
        let synced = crate::durable_fs::last_synced_directory_for_test();
        assert_eq!(synced, Some((second.dev(), second.ino())));
    }

    /// The header is read through no link and without a wait: a link or a FIFO put in the main file's place behind
    /// the check of its kind is refused at once.
    #[test]
    fn the_header_is_read_through_no_link_and_without_waiting_on_a_fifo() {
        let dir = tempfile::tempdir().unwrap();
        let [file, link, fifo] = ["file", "link", "fifo"].map(|name| dir.path().join(name));
        fs::write(&file, [7_u8; 100]).unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let owner = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
        rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, owner).unwrap();

        assert_eq!(read_header(&file).ok(), Some([7_u8; 100]));
        assert!(read_header(&link).is_err());
        // A read that waits on the FIFO never answers, so it runs on a thread of its own.
        let (answer, answered) = std::sync::mpsc::channel();
        std::thread::spawn(move || answer.send(read_header(&fifo).is_err()));
        let waited = std::time::Duration::from_secs(30);
        assert_eq!(answered.recv_timeout(waited), Ok(true));
    }

    /// The read ahead of the page check takes the main file's bytes up to the length it had at the open. A link or a
    /// FIFO put in the file's place behind the check of its kind is refused: neither followed nor waited on. The
    /// pattern's header holds two change counters that differ, so its count of pages bounds nothing here.
    #[test]
    fn the_read_ahead_of_the_check_takes_the_file_to_its_length_and_refuses_a_link_and_a_fifo() {
        let dir = tempfile::tempdir().unwrap();
        let [file, link, fifo] = ["file", "link", "fifo"].map(|name| dir.path().join(name));
        let bytes: Vec<u8> = (0..2_500_000_u32).map(|at| (at % 251) as u8).collect();
        fs::write(&file, &bytes).unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        let owner = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
        rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, owner).unwrap();

        let taken: Vec<u8> = read_through(&file).unwrap();
        assert!(taken == bytes, "the read took other bytes than the file's");
        assert!(read_through::<Sink>(&link).is_err());
        // A regular file of length 0 that has bytes to read stands for one that grows behind its open.
        let grown = Path::new("/proc/self/stat");
        assert!(!fs::read(grown).unwrap().is_empty());
        assert_eq!(read_through::<Vec<u8>>(grown).unwrap(), b"");
        // A read that waits on the FIFO never answers, so it runs on a thread of its own.
        let (answer, answered) = std::sync::mpsc::channel();
        std::thread::spawn(move || answer.send(read_through::<Sink>(&fifo).is_err()));
        let waited = std::time::Duration::from_secs(30);
        assert_eq!(answered.recv_timeout(waited), Ok(true));
    }

    /// The read ahead of the page check ends with the pages that the file's header counts, where no log stands beside
    /// the file and SQLite goes by that count: it is not 0, the header's change counter stands in its "version valid
    /// for" field too, and the page size is one that SQLite takes. SQLite reads no page of such a file past those
    /// pages, so a tail there, a hole of any length among them, is not read. Where SQLite goes by the file's length
    /// the read does too, and a count past the file's end bounds nothing.
    #[test]
    fn the_read_ahead_of_the_check_ends_with_the_pages_that_the_header_counts() {
        const WRITTEN: usize = 100_000;
        // The page size as the header holds it, the change counter, the count of pages, the counter that the count
        // is valid for, and the bytes that the read takes.
        let cases: [(&str, u16, u32, u32, u32, usize); 10] = [
            ("three pages of 4,096 bytes", 4_096, 7, 3, 7, 12_288),
            ("three pages of 8,192 bytes", 8_192, 7, 3, 7, 24_576),
            ("one page of 65,536 bytes", 1, 7, 1, 7, 65_536),
            ("a count of no page", 4_096, 7, 0, 7, WRITTEN),
            ("a count of another change", 4_096, 8, 3, 7, WRITTEN),
            (
                "a count of a change that differs above its last byte",
                4_096,
                0x0100_0007,
                3,
                7,
                WRITTEN,
            ),
            ("a count past the end", 4_096, 7, 0x0100_0001, 7, WRITTEN),
            ("pages of no byte", 0, 7, 3, 7, WRITTEN),
            ("pages of 256 bytes", 256, 7, 3, 7, WRITTEN),
            (
                "pages of a size that is no power of two",
                1_000,
                7,
                3,
                7,
                WRITTEN,
            ),
        ];
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("file");
        for (case, page, change, pages, valid_for, taken) in cases {
            let mut bytes: Vec<u8> = (0..WRITTEN).map(|at| (at % 251) as u8).collect();
            bytes[16..18].copy_from_slice(&page.to_be_bytes());
            bytes[24..28].copy_from_slice(&change.to_be_bytes());
            bytes[28..32].copy_from_slice(&pages.to_be_bytes());
            bytes[92..96].copy_from_slice(&valid_for.to_be_bytes());
            fs::write(&file, &bytes).unwrap();
            let read: Vec<u8> = read_through(&file).unwrap();
            assert!(read == bytes[..taken], "{case}: {} bytes read", read.len());
        }
    }

    /// A header that cannot be read ends the read ahead, which then takes nothing: the file's length stands in for a
    /// count that the header does not give, and not for a header that gave none.
    #[test]
    fn the_read_ahead_of_the_check_ends_where_the_header_cannot_be_read() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("file");
        fs::write(&file, [7; 99]).unwrap();
        let short = read_through::<Vec<u8>>(&file).unwrap_err();
        assert_eq!(short.kind(), ErrorKind::UnexpectedEof);
        fs::write(&file, [7; 100]).unwrap();
        let unread = fs::OpenOptions::new().write(true).open(&file).unwrap();
        assert!(database_end(&unread).is_err());
    }

    /// Beside a log with content the header's count ends nothing, and the read takes the file to its length. Here a
    /// reader holds a checkpoint back: the pages that the first growth appended reach the file, and the first page,
    /// which the change behind the reader's snapshot wrote again, stays in the log, so the file is longer than the
    /// pages that its own header counts.
    #[test]
    fn the_read_ahead_of_the_check_takes_the_file_to_its_length_beside_a_log() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store");
        let writer = Connection::open(&path).unwrap();
        let grown =
            "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; CREATE TABLE grown(value);
            PRAGMA wal_checkpoint(TRUNCATE); INSERT INTO grown VALUES(zeroblob(200000));";
        writer.execute_batch(grown).unwrap();
        let reader = Connection::open(&path).unwrap();
        reader
            .execute_batch("BEGIN; SELECT count(*) FROM grown;")
            .unwrap();
        let held_back = "CREATE TABLE other(value); PRAGMA wal_checkpoint(PASSIVE);";
        writer.execute_batch(held_back).unwrap();

        let length = fs::metadata(&path).unwrap().len();
        let counted = database_end(&File::open(&path).unwrap()).unwrap();
        assert!(
            counted < length,
            "the header counts {counted} bytes of a file of {length}"
        );
        let read: Vec<u8> = read_through(&path).unwrap();
        assert_eq!(read.len() as u64, length);
        drop(reader);
    }

    /// The read names each byte up to its bound to the system once, in the file's order and as `WILLNEED`, in ranges
    /// of `ADVICE_BYTES` at most. When it takes a piece, the ranges named so far end `ASKED_AHEAD` past the piece's
    /// start, or at the bound where that comes first. Both hold with whole pieces and with reads that give fewer bytes
    /// than were asked, by a count that is no whole number of advices. The reader has no end, as a file that is longer
    /// than the bound has none there.
    #[test]
    fn the_read_ahead_of_the_check_names_each_byte_to_its_bound_once_and_a_window_ahead_of_each_piece()
     {
        struct Pieces<'a> {
            most: usize,
            bound: u64,
            given: u64,
            named: &'a std::cell::Cell<u64>,
        }
        impl Read for Pieces<'_> {
            fn read(&mut self, piece: &mut [u8]) -> std::io::Result<usize> {
                let ahead = self.bound.min(self.given + ASKED_AHEAD);
                assert_eq!(
                    self.named.get(),
                    ahead,
                    "ahead of the piece at {}",
                    self.given
                );
                let count = piece.len().min(self.most);
                self.given += count as u64;
                Ok(count)
            }
        }
        // Past the first window, and no whole number of advices.
        let bound = ASKED_AHEAD + (3 << 20) + 4_097;
        for most in [usize::MAX, 100_000] {
            let named = std::cell::Cell::new(0);
            let (given, named) = (0, &named);
            let file = Pieces {
                most,
                bound,
                given,
                named,
            };
            let taken: Vec<u8> = read_advised(file, bound, |at, bytes, advice| {
                assert_eq!((at, advice), (named.get(), Advice::WillNeed));
                assert!(bytes.get() <= ADVICE_BYTES);
                named.set(at + bytes.get());
            })
            .unwrap();
            assert_eq!((taken.len() as u64, named.get()), (bound, bound));
        }
    }

    /// A FIFO that holds the bytes of a header is refused by its kind, and no byte of it is taken.
    #[test]
    fn a_fifo_that_holds_bytes_is_neither_read_as_a_header_nor_drained() {
        let dir = tempfile::tempdir().unwrap();
        let fifo = dir.path().join("fifo");
        let owner = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
        rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, owner).unwrap();
        let flags = OFlags::RDWR | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let mut held = File::from(rustix::fs::open(&fifo, flags, owner).unwrap());
        std::io::Write::write_all(&mut held, &[7; 100]).unwrap();

        assert!(read_header(&fifo).is_err());
        assert!(read_through::<Sink>(&fifo).is_err());
        let mut left = [0; 100];
        held.read_exact(&mut left).unwrap();
        assert_eq!(left, [7; 100]);
    }

    /// The classification runs the read it is given behind the refusal of a `-journal` that is no regular file and
    /// ahead of its connection, and gives the same answer behind a read that failed. A link or a FIFO put in the main
    /// file's or the journal's place during the read is refused.
    #[test]
    fn the_classification_reads_ahead_behind_its_refusal_and_ignores_a_failed_read() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        drop(KernelStore::open(&root).unwrap());
        let store = root.join("kernel.sqlite");
        let journal = suffix_path(&store, "-journal");

        let mut read = false;
        let failed = |_: &Path| {
            read = true;
            Err(ErrorKind::Other.into())
        };
        assert!(matches!(
            classify_existing_family(&store, failed),
            Ok(OpenIdentity::Exact { .. })
        ));
        assert!(read, "the classification made no read");

        // A connection opened ahead of the read would answer for the store that stood there before it.
        let aside = dir.path().join("aside");
        let replaced = |_: &Path| {
            fs::rename(&store, &aside)?;
            fs::write(&store, [0x5a; 8192]).map(|()| sink())
        };
        let refused = classify_existing_family(&store, replaced);
        assert!(matches!(refused, Err(KernelError::Unread)));
        // The same words of SQLite's behind a read that the system refused are those of the disk.
        let unreadable = |_: &Path| Err(rustix::io::Errno::IO.into());
        let refused = classify_existing_family(&store, unreadable);
        assert!(matches!(refused, Err(KernelError::Io)));
        fs::rename(&aside, &store).unwrap();

        // An entry put in either name's place during the read is refused as one that stood there before it.
        let linked = |_: &Path| {
            fs::rename(&store, &aside)?;
            std::os::unix::fs::symlink(&aside, &store).map(|()| sink())
        };
        let refused = classify_existing_family(&store, linked);
        assert!(matches!(refused, Err(KernelError::Inconclusive)));
        fs::rename(&aside, &store).unwrap();
        // SQLite waits on a FIFO in the journal's place, so that classification runs on a thread of its own.
        let (answer, answered) = std::sync::mpsc::channel();
        let (path, fifo) = (store.clone(), journal.clone());
        std::thread::spawn(move || {
            let owner = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
            let blocked = |_: &Path| {
                rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, owner)?;
                Ok(sink())
            };
            answer.send(classify_existing_family(&path, blocked).err())
        });
        let waited = std::time::Duration::from_secs(30);
        let refused = answered.recv_timeout(waited);
        assert_eq!(refused, Ok(Some(KernelError::Inconclusive)));

        let refused = classify_existing_family(&store, |_| panic!("a refused family was read"));
        assert!(matches!(refused, Err(KernelError::Inconclusive)));
    }

    /// A failed call of the engine is a verdict on the store only where the engine gives one: an I/O failure, a lack
    /// of memory and a lock are answered as themselves, by the primary code.
    #[test]
    fn the_identity_check_answers_a_failed_call_by_its_primary_code() {
        use rusqlite::ffi;
        for (code, answer) in [
            (ffi::SQLITE_IOERR, KernelError::Io),
            (ffi::SQLITE_IOERR_READ, KernelError::Io),
            (ffi::SQLITE_NOMEM, KernelError::Io),
            (ffi::SQLITE_BUSY, KernelError::Busy),
            (ffi::SQLITE_BUSY_RECOVERY, KernelError::Busy),
            (ffi::SQLITE_LOCKED, KernelError::Busy),
            (ffi::SQLITE_CORRUPT, KernelError::Unread),
            (ffi::SQLITE_NOTADB, KernelError::Unread),
            (ffi::SQLITE_CANTOPEN, KernelError::Unread),
            (ffi::SQLITE_ERROR, KernelError::Unread),
        ] {
            let error = rusqlite::Error::SqliteFailure(ffi::Error::new(code), None);
            assert_eq!(map_unread_identity(error), answer, "code {code}");
        }
        let no_row = rusqlite::Error::QueryReturnedNoRows;
        assert_eq!(map_unread_identity(no_row), KernelError::Inconclusive);
    }

    /// The rows are those of the bundled SQLite 3.51.3. The three that a failed read of a store of this build gives are
    /// of a page of the free list, of a tree, or of a long value, the last taken from the engine here over a log that
    /// ends ahead of the value. A row that names a finding, an error that is no failed read, the row of a pointer map,
    /// which does not tell the two apart, and a row that has the words in a name of the store's are no such row.
    #[test]
    fn a_quick_check_that_could_not_read_a_page_is_no_finding() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("long.sqlite");
        let holder = Connection::open(&path).unwrap();
        holder
            .execute_batch(
                "PRAGMA journal_mode=WAL; CREATE TABLE long(value); INSERT INTO long VALUES(zeroblob(60000));
                 PRAGMA wal_checkpoint(TRUNCATE); UPDATE long SET value=randomblob(60000);",
            )
            .unwrap();
        // The log's header and its first frame, which holds the row's own page.
        let log = suffix_path(&path, "-wal");
        let log = fs::OpenOptions::new().write(true).open(log).unwrap();
        log.set_len(32 + 24 + PAGE_BYTES as u64).unwrap();
        let long_value: String = Connection::open(&path)
            .unwrap()
            .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
            .unwrap();
        assert!(
            long_value.contains(" cell 0: failed to get page "),
            "{long_value}"
        );

        let row = |text: &str| format!("*** in database main ***\n{text}");
        for (report, expected) in [
            (long_value, Some(KernelError::Io)),
            (
                row("Freelist: failed to get page 265"),
                Some(KernelError::Io),
            ),
            (
                row("Tree 193 page 193: unable to get the page. error code=266"),
                Some(KernelError::Io),
            ),
            (
                row("Tree 193 page 193: unable to get the page. error code=11"),
                Some(KernelError::Unread),
            ),
            (row("Tree 5 page 210 cell 3: invalid page number 900"), None),
            (
                row("Tree 5 page 210: btreeInitPage() returns error code 11"),
                None,
            ),
            (row("Failed to read ptrmap key=3"), None),
            ("row 1 missing from index idx_commit_log".to_owned(), None),
            (
                "CHECK constraint failed in t: failed to get page 1".to_owned(),
                None,
            ),
            (
                "CHECK constraint failed in t: unable to get the page. error code=266".to_owned(),
                None,
            ),
        ] {
            assert_eq!(
                unread_page(&report).map(map_unread_identity),
                expected,
                "{report}"
            );
        }
    }

    /// The commit position is the last read of the identity check. An error of the engine there that is no failed read
    /// is told as the other statements' are, and not as a reader's of an open store.
    #[test]
    fn a_commit_position_that_the_engine_refuses_to_read_is_no_io_failure() {
        use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        drop(KernelStore::open(&root).unwrap());
        let mut conn =
            open_for_classification(root.join("kernel.sqlite"), OpenFlags::empty()).unwrap();
        let expected = expected_identity().unwrap();
        assert!(matches!(
            classify_open_kernel(&mut conn, expected),
            Ok(OpenIdentity::Exact { .. })
        ));
        conn.authorizer(Some(|context: AuthContext<'_>| match context.action {
            AuthAction::Read {
                table_name: "commit_log",
                ..
            } => Authorization::Deny,
            _ => Authorization::Allow,
        }))
        .unwrap();
        assert_eq!(
            classify_open_kernel(&mut conn, expected).map(drop),
            Err(KernelError::Unread)
        );
    }

    /// A link or a FIFO in the main file's place and a file cut below a header are no store's file; a file that cannot be
    /// read may be one.
    #[test]
    fn a_failed_read_of_the_header_is_told_from_a_file_without_one() {
        let failed = |errno: rustix::io::Errno| map_unread_header(errno.into());
        assert_eq!(failed(rustix::io::Errno::ACCESS), KernelError::Io);
        assert_eq!(failed(rustix::io::Errno::IO), KernelError::Io);
        assert_eq!(failed(rustix::io::Errno::INVAL), KernelError::Io);
        let dir = tempfile::tempdir().unwrap();
        let short = dir.path().join("short");
        fs::write(&short, [7_u8; 99]).unwrap();
        let error = read_header(&short).unwrap_err();
        assert_eq!(map_unread_header(error), KernelError::Inconclusive);
        // The file behind the link has a header, so the link alone is what the read refuses.
        let (long, link) = (dir.path().join("long"), dir.path().join("link"));
        fs::write(&long, [7_u8; 100]).unwrap();
        assert!(read_header(&long).is_ok());
        std::os::unix::fs::symlink(&long, &link).unwrap();
        let error = read_header(&link).unwrap_err();
        assert_eq!(map_unread_header(error), KernelError::Inconclusive);
        let fifo = dir.path().join("fifo");
        let owner = rustix::fs::Mode::RUSR | rustix::fs::Mode::WUSR;
        rustix::fs::mkfifoat(rustix::fs::CWD, &fifo, owner).unwrap();
        assert_eq!(
            read_header(&fifo).map_err(map_unread_header),
            Err(KernelError::Inconclusive)
        );
    }

    #[test]
    fn all_lists_every_variant() {
        // The exhaustive match stops compiling when a variant is added, which
        // points at `ALL` as the list to extend.
        for error in KernelError::ALL {
            match error {
                KernelError::Held
                | KernelError::EngineUnsupported
                | KernelError::Foreign
                | KernelError::Inconclusive
                | KernelError::Unread
                | KernelError::Io
                | KernelError::Busy
                | KernelError::IdentityMismatch
                | KernelError::FenceLost
                | KernelError::Conflict
                | KernelError::CorruptCanonicalRow
                | KernelError::InvalidInput
                | KernelError::AdmissionPolicy
                | KernelError::PreviewAuthorityChanged
                | KernelError::FutureSnapshot
                | KernelError::NotFound
                | KernelError::InvalidCheckpoint
                | KernelError::NoRequiredConsumers
                | KernelError::ConsumerPending
                | KernelError::Fault
                | KernelError::Deadline
                | KernelError::UnsafeDestination
                | KernelError::InvalidBackup
                | KernelError::InvalidRestore => {}
            }
        }
        let mut names: Vec<_> = KernelError::ALL.iter().map(|e| e.to_string()).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), KernelError::ALL.len(), "duplicate in ALL");
    }

    #[test]
    fn owned_read_connections_are_query_only() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .with_reader(|connection| {
                assert_eq!(
                    connection.query_row("PRAGMA query_only", [], |row| row.get::<_, i64>(0))?,
                    1
                );
                Ok(())
            })
            .unwrap();
    }

    /// `with_reader` takes the pool's readers in turn, so two reads cover both.
    #[test]
    fn pooled_readers_memory_map_the_database() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        for _ in 0..READ_POOL_SIZE {
            store
                .with_reader(|connection| {
                    assert_eq!(
                        connection.query_row("PRAGMA mmap_size", [], |row| row.get::<_, i64>(0))?,
                        READER_MMAP_BYTES
                    );
                    Ok(())
                })
                .unwrap();
        }
    }

    #[test]
    fn stale_writer_fence_blocks_the_operation() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .with_writer(|connection| {
                connection.execute(
                    "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
        let mut called = false;
        let error = store
            .with_writer(|_| {
                called = true;
                Ok(())
            })
            .unwrap_err();
        assert_eq!(error, KernelError::FenceLost);
        assert!(!called);
    }

    #[test]
    fn failed_writer_operation_leaves_no_partial_write() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        let error = store
            .with_writer(|tx| -> rusqlite::Result<()> {
                tx.execute(
                    "INSERT INTO commit_log(
                         transaction_id,writer_epoch,producer,operation_key,request_digest,
                         recorded_at,actor,cause
                     ) VALUES('t1',1,'fixture','t1','',1,'actor','cause')",
                    [],
                )?;
                Err(rusqlite::Error::InvalidQuery)
            })
            .unwrap_err();
        assert_eq!(error, KernelError::Io);
        store
            .with_reader(|tx| {
                assert_eq!(
                    tx.query_row("SELECT COUNT(*) FROM commit_log", [], |row| row
                        .get::<_, i64>(0))?,
                    0
                );
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn store_connections_run_delete_triggers_for_replace() {
        // The schema-level guard test drives a connection built by
        // `apply_kernel_connection_profile`, so it cannot observe the pragmas
        // `KernelStore` sets on its own writer.
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .with_writer(|tx| {
                assert_eq!(
                    tx.query_row("PRAGMA recursive_triggers", [], |row| row.get::<_, i64>(0))?,
                    1
                );
                tx.execute(
                    "INSERT INTO commit_log(
                         transaction_id,writer_epoch,producer,operation_key,request_digest,
                         recorded_at,actor,cause
                     ) VALUES('t1',1,'fixture','t1','',1,'actor','cause')",
                    [],
                )?;
                Ok(())
            })
            .unwrap();

        let commit_seq = store
            .with_reader(|tx| {
                tx.query_row("SELECT commit_seq FROM commit_log", [], |row| {
                    row.get::<_, i64>(0)
                })
            })
            .unwrap();

        for verb in ["INSERT OR REPLACE", "REPLACE"] {
            let error = store
                .with_writer(|tx| {
                    tx.execute(
                        &format!(
                            "{verb} INTO commit_log(
                                 commit_seq,transaction_id,writer_epoch,producer,operation_key,
                                 request_digest,recorded_at,actor,cause
                             ) VALUES(?1,'hijack',1,'fixture','hijack','',1,'attacker','rewrite')"
                        ),
                        [commit_seq],
                    )?;
                    Ok(())
                })
                .unwrap_err();
            assert_eq!(error, KernelError::Io, "{verb} must be refused");
        }

        store
            .with_reader(|tx| {
                assert_eq!(
                    tx.query_row("SELECT actor FROM commit_log", [], |row| row
                        .get::<_, String>(0))?,
                    "actor"
                );
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn a_private_dir_is_prepared_through_the_descriptor_it_returns() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("store");
        fs::create_dir(&root).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();

        let held = prepare_private_dir(&root).unwrap();
        let by_descriptor = held.metadata().unwrap();
        let by_name = fs::symlink_metadata(&root).unwrap();
        assert_eq!(by_descriptor.permissions().mode() & 0o777, 0o700);
        assert_eq!(
            (by_descriptor.dev(), by_descriptor.ino()),
            (by_name.dev(), by_name.ino()),
            "the descriptor is the directory the pathname named"
        );
    }

    #[test]
    fn a_symlinked_root_is_refused_and_its_target_left_alone() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("elsewhere");
        fs::create_dir(&target).unwrap();
        fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();
        let root = dir.path().join("store");
        std::os::unix::fs::symlink(&target, &root).unwrap();

        assert_eq!(prepare_private_dir(&root).unwrap_err(), KernelError::Io);
        assert_eq!(
            fs::symlink_metadata(&target).unwrap().permissions().mode() & 0o777,
            0o755,
            "a symlink at the root pathname must not have its target's mode changed"
        );
    }

    #[test]
    fn a_root_replaced_while_open_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("store");
        fs::create_dir(&root).unwrap();
        let held = open_root_directory(&root).unwrap();
        assert_root_unchanged(&held, &root).unwrap();

        // The same pathname now names a different directory.
        fs::rename(&root, dir.path().join("moved-away")).unwrap();
        fs::create_dir(&root).unwrap();
        assert_eq!(
            assert_root_unchanged(&held, &root).unwrap_err(),
            KernelError::Io
        );

        // A symlink at the pathname is not the held directory either.
        fs::remove_dir(&root).unwrap();
        std::os::unix::fs::symlink(dir.path().join("moved-away"), &root).unwrap();
        assert_eq!(
            assert_root_unchanged(&held, &root).unwrap_err(),
            KernelError::Io
        );
        assert_eq!(open_root_directory(&root).unwrap_err(), KernelError::Io);
    }
}

thread_local! {
    /// The limit that [`reads_within`] holds this thread's reads to.
    static READS_WITHIN: std::cell::RefCell<Option<AcquireLimit>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `work` with the reads that it makes on this thread by functions that take no budget held to `budget`: at its
/// deadline or interrupt the wait for a pooled reader ends with [`KernelError::Deadline`], and a statement that is under
/// way fails. It is for a read made of many such functions, which end one after the other then. A read under a budget of
/// its own keeps that one, and a write is not held.
pub fn reads_within<T>(budget: &crate::applicability::EvalBudget, work: impl FnOnce() -> T) -> T {
    struct Before(Option<AcquireLimit>);
    impl Drop for Before {
        fn drop(&mut self) {
            READS_WITHIN.set(self.0.take());
        }
    }
    let _before = Before(READS_WITHIN.replace(Some(budget.acquire_limit())));
    work()
}

/// When a bounded caller stops waiting for a connection.
///
/// A deadline and a cooperative interrupt are separate mechanisms: a caller can
/// arm either, both, or only the interrupt, and an interrupt-only caller still
/// has to be able to stop. This carries them as plain values so the store's
/// acquisition path does not depend on the applicability engine's budget type.
#[derive(Debug, Clone, Default)]
pub(crate) struct AcquireLimit {
    deadline: Option<Instant>,
    interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// A second flag whose raising also stops the wait and is copied into `interrupt`.
    parent: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
}

impl AcquireLimit {
    /// Checks after a read catch exhaustion between progress callbacks, including for negative answers.
    pub(crate) fn check(&self) -> Result<(), KernelError> {
        if self.should_stop() {
            Err(KernelError::Deadline)
        } else {
            Ok(())
        }
    }

    pub(crate) fn run<T, E: From<KernelError>>(
        &self,
        operation: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        self.check()?;
        operation()
    }

    /// A budget without a deadline still carries a cancellation flag and needs polling.
    fn has_control(&self) -> bool {
        self.deadline.is_some() || self.interrupt.is_some()
    }

    pub(crate) fn new(
        deadline: Option<Instant>,
        interrupt: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    ) -> Self {
        Self {
            deadline,
            interrupt,
            parent: None,
        }
    }

    pub(crate) fn with_parent(
        mut self,
        parent: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    ) -> Self {
        self.parent = parent;
        self
    }

    pub(crate) fn until(deadline: Instant) -> Self {
        Self::new(Some(deadline), None)
    }

    /// Pooled connections outlive one scan; the guard clears the handler on
    /// every exit path.
    pub(crate) fn install_progress_handler(
        self,
        connection: &Connection,
        steps: i32,
    ) -> Result<ProgressInterrupt<'_>, KernelError> {
        self.set_progress_handler(connection, steps)?;
        Ok(ProgressInterrupt { connection })
    }

    pub(crate) fn set_progress_handler(
        self,
        connection: &Connection,
        steps: i32,
    ) -> Result<(), KernelError> {
        connection
            .progress_handler(steps, Some(move || self.should_stop()))
            .map_err(|_| KernelError::Io)
    }

    /// Raises the interrupt when the deadline passes, so one crossing stops
    /// every waiter sharing the flag rather than only the one that noticed.
    pub(crate) fn should_stop(&self) -> bool {
        if self
            .interrupt
            .as_ref()
            .is_some_and(|interrupt| interrupt.load(Ordering::Relaxed))
        {
            return true;
        }
        if self
            .parent
            .as_ref()
            .is_some_and(|parent| parent.load(Ordering::Relaxed))
        {
            if let Some(interrupt) = &self.interrupt {
                interrupt.store(true, Ordering::Relaxed);
            }
            return true;
        }
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            if let Some(interrupt) = &self.interrupt {
                interrupt.store(true, Ordering::Relaxed);
            }
            return true;
        }
        false
    }
}

/// Clears the progress handler `AcquireLimit::install_progress_handler` set
/// when dropped.
pub(crate) struct ProgressInterrupt<'c> {
    connection: &'c Connection,
}

impl Drop for ProgressInterrupt<'_> {
    fn drop(&mut self) {
        let _ = self.connection.progress_handler(0, None::<fn() -> bool>);
    }
}

/// Owns per-operation SQL limits and restores connection settings before mutex guard release.
pub(crate) struct LimitedConnection<'a> {
    connection: PooledConnection<'a>,
    limit: AcquireLimit,
    busy_timeout_ms: Option<i64>,
}

impl KernelStore {
    #[cfg(feature = "test-support")]
    pub fn controlled_acquisitions_for_test(&self) -> usize {
        self.controlled_acquisitions.load(Ordering::SeqCst)
    }

    /// The writer's replacements so far: those started, and those of them that put a writer into service.
    #[cfg(feature = "test-support")]
    pub fn writer_replacements_for_test(&self) -> (usize, usize) {
        self.writer_replacements.read()
    }

    /// The pooled readers' replacements so far, over every slot: those started, and those of them that put a reader
    /// into service.
    #[cfg(feature = "test-support")]
    pub fn reader_replacements_for_test(&self) -> (usize, usize) {
        self.reader_replacements.read()
    }

    /// Attempts so far to take a reader whose statements run on the plain connection, through the plain lock or under a
    /// budget that bounds the wait alone: a read that took every reader on the limited reader leaves it where it stood.
    #[cfg(feature = "test-support")]
    pub fn plain_reader_acquisitions_for_test(&self) -> usize {
        self.plain_reader_acquisitions.load(Ordering::SeqCst)
    }

    pub(crate) fn reader_with_limit(
        &self,
        limit: &AcquireLimit,
    ) -> Result<LimitedConnection<'_>, KernelError> {
        let connection = if limit.has_control() {
            let (index, reader) = self.acquire_within(
                &self.readers,
                self.next_reader.fetch_add(1, Ordering::Relaxed),
                || limit.check(),
                || {},
            )?;
            // Handed out as `lock_reader_within` hands a reader out, without its count of a plain acquisition.
            let reader = self.hand_out_reader(index, reader);
            limit.check()?;
            reader?
        } else {
            self.lock_reader()?
        };
        self.limited_connection(connection, limit)
    }

    pub(crate) fn writer_with_limit(
        &self,
        limit: &AcquireLimit,
    ) -> Result<LimitedConnection<'_>, KernelError> {
        let connection = if limit.has_control() {
            self.lock_writer_within(limit)?
        } else {
            self.lock_writer()?
        };
        self.limited_connection(connection, limit)
    }

    pub(crate) fn limited_connection<'a>(
        &self,
        connection: PooledConnection<'a>,
        limit: &AcquireLimit,
    ) -> Result<LimitedConnection<'a>, KernelError> {
        let access = LimitedConnection::new(connection, limit)?;
        #[cfg(feature = "test-support")]
        if access.busy_timeout_ms.is_some() {
            self.controlled_acquisitions.fetch_add(1, Ordering::SeqCst);
        }
        Ok(access)
    }
}

impl<'a> LimitedConnection<'a> {
    fn new(connection: PooledConnection<'a>, limit: &AcquireLimit) -> Result<Self, KernelError> {
        limit.check()?;
        let busy_timeout_ms = if limit.has_control() {
            Some(
                connection
                    .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
                    .map_err(super::map_sqlite)?,
            )
        } else {
            None
        };
        let access = Self {
            connection,
            limit: limit.clone(),
            busy_timeout_ms,
        };
        if limit.has_control() {
            // SQLite's built-in busy sleep does not poll cancellation.
            access
                .connection
                .busy_timeout(std::time::Duration::ZERO)
                .map_err(super::map_sqlite)?;
            limit
                .clone()
                .set_progress_handler(&access.connection, SQL_BUDGET_PROGRESS_STEPS)?;
        }
        Ok(access)
    }

    pub(crate) fn transaction(
        &mut self,
        behavior: TransactionBehavior,
    ) -> Result<LimitedTransaction<'_>, KernelError> {
        let started = Instant::now();
        loop {
            self.limit.check()?;
            // The mutable receiver excludes another transaction while BEGIN retries through a shared borrow.
            match Transaction::new_unchecked(&self.connection, behavior) {
                Ok(tx) => {
                    return Ok(LimitedTransaction {
                        tx: Some(tx),
                        connection: &self.connection,
                        limit: &self.limit,
                        busy_timeout_ms: self.busy_timeout_ms,
                    });
                }
                Err(error)
                    if self.limit.has_control()
                        && error.sqlite_error_code()
                            == Some(rusqlite::ffi::ErrorCode::DatabaseBusy) =>
                {
                    busy_backoff(&self.limit, self.busy_timeout_ms, started)?;
                }
                Err(error) => return Err(super::map_sqlite(error)),
            }
        }
    }
}

fn check_direct_stop(stopped: Option<&dyn Fn() -> bool>) -> Result<(), KernelError> {
    if stopped.is_some_and(|stop| stop()) {
        Err(KernelError::Deadline)
    } else {
        Ok(())
    }
}

/// Runs one statement of a writer's replacement. A busy lock fails a replacement with no limit after the
/// engine's busy timeout. Under `limit`, it is tried again until that timeout, the limit, or `stopped` ends the wait.
fn replacement_step<T>(
    limit: Option<&AcquireLimit>,
    stopped: Option<&dyn Fn() -> bool>,
    started: Instant,
    statement: impl Fn() -> rusqlite::Result<T>,
) -> Result<T, KernelError> {
    loop {
        check_direct_stop(stopped)?;
        match (statement(), limit) {
            (Ok(value), _) => return Ok(value),
            (Err(error), Some(limit))
                if error.sqlite_error_code() == Some(rusqlite::ffi::ErrorCode::DatabaseBusy) =>
            {
                check_direct_stop(stopped)?;
                busy_backoff(limit, Some(BUSY_TIMEOUT_MS), started).map_err(|stop| match stop {
                    KernelError::Deadline => stop,
                    _ => KernelError::Io,
                })?;
            }
            (Err(_), _) => return Err(KernelError::Io),
        }
    }
}

impl KernelStore {
    /// Polls for the SQLite writer lock while the caller still wants to start a write.
    /// Restores the connection's busy timeout before the admitted transaction runs.
    pub(crate) fn begin_immediate_until<'c>(
        &self,
        connection: &'c Connection,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Transaction<'c>, KernelError> {
        struct RestoreBusy<'c>(&'c Connection, std::time::Duration);
        impl Drop for RestoreBusy<'_> {
            fn drop(&mut self) {
                let _ = self.0.busy_timeout(self.1);
            }
        }

        let timeout_ms: i32 = connection
            .query_row("PRAGMA busy_timeout", [], |row| row.get(0))
            .map_err(super::map_sqlite)?;
        let timeout = std::time::Duration::from_millis(u64::try_from(timeout_ms).unwrap_or(0));
        connection
            .busy_timeout(std::time::Duration::ZERO)
            .map_err(super::map_sqlite)?;
        let _restore = RestoreBusy(connection, timeout);
        let started = Instant::now();
        while !stopped() {
            match Transaction::new_unchecked(connection, TransactionBehavior::Immediate) {
                Ok(tx) if !stopped() => return Ok(tx),
                Ok(_) => break,
                Err(error)
                    if error.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy)
                        && started.elapsed() < timeout =>
                {
                    self.note_writer_wait();
                    std::thread::sleep(WRITER_ACQUIRE_POLL);
                }
                Err(error) => return Err(super::map_sqlite(error)),
            }
        }
        Err(KernelError::Deadline)
    }
}

/// One wait between tries at a busy SQLite lock: [`KernelError::Deadline`] once `limit` says stop, and
/// [`KernelError::Busy`] once the tries have lasted the reader's own busy timeout since `started`.
fn busy_backoff(
    limit: &AcquireLimit,
    busy_timeout_ms: Option<i64>,
    started: Instant,
) -> Result<(), KernelError> {
    limit.check()?;
    if busy_timeout_ms.is_some_and(|timeout| {
        started.elapsed().as_millis() >= u128::try_from(timeout).unwrap_or(0)
    }) {
        return Err(KernelError::Busy);
    }
    std::thread::sleep(WRITER_ACQUIRE_POLL);
    Ok(())
}

pub(crate) struct LimitedTransaction<'a> {
    tx: Option<Transaction<'a>>,
    connection: &'a Connection,
    limit: &'a AcquireLimit,
    busy_timeout_ms: Option<i64>,
}

impl LimitedTransaction<'_> {
    /// Runs `first`, the statement that takes a deferred transaction's read lock, again while it answers
    /// [`KernelError::Busy`]. A limited reader's busy timeout is zero, so the wait SQLite's busy handler makes
    /// on a plain reader is made here, with the limit asked between tries: the statement is tried for as long
    /// as the reader's own busy timeout, and a wait the limit stops answers [`KernelError::Deadline`].
    pub(crate) fn retry_busy<T>(
        &self,
        mut first: impl FnMut() -> Result<T, KernelError>,
    ) -> Result<T, KernelError> {
        let started = Instant::now();
        loop {
            match first() {
                Err(KernelError::Busy) if self.limit.has_control() => {
                    busy_backoff(self.limit, self.busy_timeout_ms, started)?;
                }
                result => return result,
            }
        }
    }

    pub(crate) fn commit(mut self) -> Result<(), KernelError> {
        self.limit.check()?;
        if self.limit.has_control() {
            // COMMIT may make writes durable. Cancellation must not interrupt it or hide its outcome.
            self.connection
                .progress_handler(0, None::<fn() -> bool>)
                .map_err(super::map_sqlite)?;
        }
        self.tx
            .take()
            .expect("transaction is live until commit or drop")
            .commit()
            .map_err(super::map_sqlite)
    }
}

impl<'a> std::ops::Deref for LimitedTransaction<'a> {
    type Target = Transaction<'a>;

    fn deref(&self) -> &Self::Target {
        self.tx
            .as_ref()
            .expect("transaction is live until commit or drop")
    }
}

impl Drop for LimitedTransaction<'_> {
    fn drop(&mut self) {
        if self.limit.has_control() {
            // Rollback is cleanup, not cancellable work; an interrupted ROLLBACK can leave a transaction open.
            let _ = self.connection.progress_handler(0, None::<fn() -> bool>);
        }
        drop(self.tx.take());
        if self.limit.has_control() {
            let _ = self
                .limit
                .clone()
                .set_progress_handler(self.connection, SQL_BUDGET_PROGRESS_STEPS);
        }
    }
}

impl std::ops::Deref for LimitedConnection<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.connection
    }
}

impl Drop for LimitedConnection<'_> {
    fn drop(&mut self) {
        if let Some(timeout) = self.busy_timeout_ms {
            let _ = self.connection.progress_handler(0, None::<fn() -> bool>);
            // `PRAGMA busy_timeout = N` sets the timeout through `sqlite3_busy_timeout`; calling it directly prepares no statement. SQLite stores the timeout as an `int`, so the clamp keeps every stored value.
            let _ = self
                .connection
                .busy_timeout(std::time::Duration::from_millis(
                    timeout.clamp(0, i64::from(i32::MAX)).unsigned_abs(),
                ));
        }
    }
}

#[cfg(feature = "test-support")]
impl KernelStore {
    pub fn hold_first_reader_for_test(
        &self,
        held: &std::sync::Barrier,
        duration: std::time::Duration,
    ) {
        let guard = self.readers[0]
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        held.wait();
        std::thread::sleep(duration);
        drop(guard);
    }

    pub fn db_path_for_test(&self) -> &Path {
        &self.db_path
    }

    /// Whether every pooled reader is free at once and outside a transaction, asked without waiting: a read that
    /// kept a reader, or left one in its transaction, fails it though the other reader serves every later read.
    pub fn readers_are_free_for_test(&self) -> bool {
        self.readers
            .iter()
            .all(|reader| reader.try_lock().is_ok_and(|reader| reader.is_autocommit()))
    }

    /// The writer's `foreign_keys`, `trusted_schema`, `recursive_triggers`, `busy_timeout`, `synchronous` and
    /// `secure_delete`, so a test can check the profile of a writer that was replaced.
    pub fn writer_profile_for_test(&self) -> [i64; 6] {
        let writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let setting = |name| writer.query_row(&format!("PRAGMA {name}"), [], |row| row.get(0));
        [
            "foreign_keys",
            "trusted_schema",
            "recursive_triggers",
            "busy_timeout",
            "synchronous",
            "secure_delete",
        ]
        .map(|name| setting(name).unwrap_or(-1))
    }
}

#[cfg(test)]
#[path = "budget_tests.rs"]
mod budget_tests;
