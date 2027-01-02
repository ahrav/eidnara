//! Daemon-side kernel access: the `kernel.*` route family and the lifecycle
//! that owns the one [`KernelStore`] they share.
//!
//! `KernelOpenCoordinator` holds the store slot and its phase together so a
//! route can never observe a `Ready` phase with an empty slot, and `health()`
//! can read the phase from one atomic; an answer reads the store's memory too.

pub(crate) mod archive;
pub mod chain;
pub(crate) mod chain_memo;
pub mod commit;
pub mod dispute;
pub mod egress;
pub mod eligibility;
pub(crate) mod erase;
mod export;
pub mod health;
pub mod ingest;
pub(crate) mod kept_lists;
mod payload_terms;
pub(crate) mod project;
pub mod read;
mod reference;
pub mod serving;
mod show;
pub(crate) mod state;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use host_runtime::RouteHandle;
use kernel::{KernelError, KernelStore, ScopeListSlot};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio_util::{sync::CancellationToken, task::TaskTracker};

use crate::dispatch::PreparedOutcome;
use crate::transform_unit::{UnitOutcome, UnitRunner};
use crate::{HandlerCore, SessionBinding, StoreOpenPolicy, jittered_store_open_delay};
pub(crate) use project::{ProjectBinding, root_digest};
pub use state::{ConflictReason, InvalidReason, KernelOutcome, UnavailableReason};

/// Directory under the managed data directory holding `kernel.sqlite` and
/// `artifacts/`.
pub const KERNEL_DIRECTORY: &str = "kernel";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelState {
    Starting,
    Ready,
    Unavailable,
}

impl serde::Serialize for KernelState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl KernelState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Ready => "ready",
            Self::Unavailable => "unavailable",
        }
    }
}

/// Identifies why the coordinator entered the `Unavailable` phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnavailableKind {
    /// The store failed to open, lost its lease, or is shut down.
    Store,
    /// This build cannot use the store or the configured backend.
    Unsupported,
}

impl From<UnavailableKind> for UnavailableReason {
    fn from(kind: UnavailableKind) -> Self {
        match kind {
            UnavailableKind::Store => Self::StoreUnavailable,
            UnavailableKind::Unsupported => Self::StoreUnsupported,
        }
    }
}

/// Encodes the lifecycle phase and unavailable reason together so readers
/// cannot observe values from different transitions.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Starting = 0,
    Ready = 1,
    UnavailableStore = 2,
    UnavailableUnsupported = 3,
}

impl Phase {
    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Ready,
            2 => Self::UnavailableStore,
            3 => Self::UnavailableUnsupported,
            _ => Self::Starting,
        }
    }

    fn unavailable(kind: UnavailableKind) -> Self {
        match kind {
            UnavailableKind::Store => Self::UnavailableStore,
            UnavailableKind::Unsupported => Self::UnavailableUnsupported,
        }
    }

    fn state(self) -> KernelState {
        match self {
            Self::Starting => KernelState::Starting,
            Self::Ready => KernelState::Ready,
            Self::UnavailableStore | Self::UnavailableUnsupported => KernelState::Unavailable,
        }
    }

    fn unavailable_kind(self) -> Option<UnavailableKind> {
        match self {
            Self::Starting | Self::Ready => None,
            Self::UnavailableStore => Some(UnavailableKind::Store),
            Self::UnavailableUnsupported => Some(UnavailableKind::Unsupported),
        }
    }
}

/// The claims of capture work that wait for the store's open at a time. The daemon declares them to the host.
pub(crate) const OPEN_WAITS: usize = 16;

pub(crate) struct KernelOpenCoordinator {
    phase: AtomicU8,
    /// Wakes whoever waits in [`Self::open_ended`].
    opened: tokio::sync::Notify,
    /// Admits those that wait there: each holds a task of the host's general pool, which other requests need.
    open_waits: tokio::sync::Semaphore,
    /// Also serializes phase transitions against health publication, so a
    /// sample cannot overwrite the block a concurrent transition published.
    slot: Mutex<Option<Arc<KernelStore>>>,
    health: health::KernelHealthProjection,
    /// Derived from the store in the slot, so it is emptied whenever the slot
    /// changes hands.
    eligibility_cache: Mutex<eligibility::VerdictCache>,
    /// What `kernel.chain` has walked. Nothing clears it when the slot changes
    /// hands: it follows the Kernel history of the store a lookup reads, and
    /// the first lookup under another history starts it empty.
    chain_memo: chain_memo::ChainMemo,
    /// The lists of deliverable rows that passes read last. Nothing clears them when the slot changes hands: a list
    /// answers for the Kernel history it was read from alone.
    kept_lists: kept_lists::KeptLists,
    /// Staged artifact uploads never outlive the store they were begun
    /// against, so they are dropped whenever the slot changes hands.
    uploads: Mutex<ingest::UploadCoordinator>,
    #[cfg(test)]
    pub(crate) page_stage_observer: Mutex<Option<ingest::PageStageObserver>>,
    background_sampler: AtomicBool,
    /// Whether the deployment provisions a kernel at all. A backend that
    /// cannot host one reports `unavailable` on the routes without pulling
    /// daemon health down, since nothing is missing that was promised.
    expected: AtomicBool,
    /// The canonical memory reader's last recorded verdict and its count of verdict changes, which each logged line carries as `verdict_seq`.
    memory_read_report: crate::canonical_memory::ReadReport,
    /// Whether a search lifecycle owner runs the claim consumer, so its descriptors reach the search projection and its lag counts toward a read's freshness.
    claims_feed_search: AtomicBool,
}

impl KernelOpenCoordinator {
    pub(crate) fn new() -> Self {
        Self {
            phase: AtomicU8::new(Phase::Starting as u8),
            opened: tokio::sync::Notify::new(),
            open_waits: tokio::sync::Semaphore::new(OPEN_WAITS),
            slot: Mutex::new(None),
            health: health::KernelHealthProjection::new(),
            eligibility_cache: Mutex::new(eligibility::VerdictCache::default()),
            chain_memo: chain_memo::ChainMemo::new(chain_memo::MEMO_ENTRIES),
            kept_lists: kept_lists::KeptLists::default(),
            uploads: Mutex::new(ingest::UploadCoordinator::default()),
            #[cfg(test)]
            page_stage_observer: Mutex::new(None),
            background_sampler: AtomicBool::new(true),
            expected: AtomicBool::new(true),
            memory_read_report: crate::canonical_memory::ReadReport::default(),
            claims_feed_search: AtomicBool::new(false),
        }
    }

    /// Records that a search lifecycle owner runs the claim consumer from now on.
    pub(crate) fn set_claims_feed_search(&self) {
        self.claims_feed_search.store(true, Ordering::Release);
    }

    /// Whether a search lifecycle owner runs the claim consumer on this host. The review worker runs it where this is false.
    pub(crate) fn claims_feed_search(&self) -> bool {
        self.claims_feed_search.load(Ordering::Acquire)
    }

    /// The registered consumers a gated read and the health block leave out of their lag: [`serving::unserved_consumers`] for this host.
    pub(crate) fn unserved_consumers(&self) -> &'static [&'static str] {
        serving::unserved_consumers(self.claims_feed_search())
    }

    pub(crate) fn memory_read_report(&self) -> &crate::canonical_memory::ReadReport {
        &self.memory_read_report
    }

    pub(crate) fn set_expected(&self, expected: bool) {
        self.expected.store(expected, Ordering::Release);
    }

    /// Whether this deployment provisions a kernel; one that does not holds no captured sources.
    pub(crate) fn expected(&self) -> bool {
        self.expected.load(Ordering::Acquire)
    }

    /// Whether `block` downgrades the daemon's health status; never for a
    /// deployment that does not provision a kernel.
    pub(crate) fn health_degrades(&self, block: &health::KernelHealthBlock) -> bool {
        self.expected.load(Ordering::Acquire) && block.degrades_health()
    }

    pub(crate) fn uploads(&self) -> std::sync::MutexGuard<'_, ingest::UploadCoordinator> {
        self.uploads.lock().expect("upload coordinator mutex")
    }

    fn try_uploads(&self) -> Option<std::sync::MutexGuard<'_, ingest::UploadCoordinator>> {
        match self.uploads.try_lock() {
            Ok(uploads) => Some(uploads),
            Err(std::sync::TryLockError::WouldBlock) => None,
            Err(std::sync::TryLockError::Poisoned(_)) => panic!("upload coordinator mutex"),
        }
    }

    pub(crate) fn eligibility_cache(&self) -> std::sync::MutexGuard<'_, eligibility::VerdictCache> {
        self.eligibility_cache
            .lock()
            .expect("eligibility cache mutex")
    }

    pub(crate) fn chain_memo(&self) -> &chain_memo::ChainMemo {
        &self.chain_memo
    }

    pub(crate) fn kept_lists(&self) -> &kept_lists::KeptLists {
        &self.kept_lists
    }

    /// The last published health block; reads one atomic pointer.
    pub(crate) fn health_block(&self) -> Arc<health::PublishedBlock> {
        self.health.load()
    }

    #[cfg(feature = "test-support")]
    pub(crate) fn expire_health_for_test(&self) {
        self.health.expire();
    }

    /// Publishes `block` only while the phase is still `Ready`, under the same
    /// lock `mark_unavailable` holds, so the two can never interleave; a phase
    /// change wins and is republished instead.
    pub(crate) fn publish_if_ready(
        &self,
        block: health::KernelHealthBlock,
        sampled: Instant,
    ) -> bool {
        let _slot = self.slot.lock().expect("kernel store slot mutex");
        if self.phase() != Phase::Ready {
            self.publish_phase();
            return false;
        }
        self.health.publish(block, sampled);
        true
    }

    fn phase(&self) -> Phase {
        Phase::from_u8(self.phase.load(Ordering::Acquire))
    }

    pub(crate) fn state(&self) -> KernelState {
        self.phase().state()
    }

    /// Waits until the store is no longer starting, whether it opened or not. No later phase leads back there. With
    /// [`OPEN_WAITS`] others waiting it waits for nothing.
    pub(crate) async fn open_ended(&self) {
        let Ok(_waits) = self.open_waits.try_acquire() else {
            return;
        };
        // Made ahead of the look at the phase, so that a change behind the look wakes it.
        let opened = self.opened.notified();
        if self.phase() == Phase::Starting {
            opened.await;
        }
    }

    pub(crate) fn background_sampler_enabled(&self) -> bool {
        self.background_sampler.load(Ordering::Acquire)
    }

    #[cfg(feature = "test-support")]
    pub(crate) fn disable_background_sampler(&self) {
        self.background_sampler.store(false, Ordering::Release);
    }

    /// The store a route may use, or the typed outcome the route must answer
    /// with instead. The guard is released before returning so no caller holds
    /// the slot across blocking kernel work.
    pub(crate) fn kernel_store(&self) -> Result<Arc<KernelStore>, KernelOutcome> {
        match self.phase() {
            Phase::Starting => Err(KernelOutcome::unavailable(UnavailableReason::StoreStarting)),
            Phase::UnavailableStore | Phase::UnavailableUnsupported => {
                Err(KernelOutcome::unavailable(self.unavailable_reason()))
            }
            Phase::Ready => self
                .slot
                .lock()
                .expect("kernel store slot mutex")
                .clone()
                .ok_or(KernelOutcome::unavailable(
                    UnavailableReason::StoreUnavailable,
                )),
        }
    }

    pub(crate) fn unavailable_reason(&self) -> UnavailableReason {
        self.phase()
            .unavailable_kind()
            .unwrap_or(UnavailableKind::Store)
            .into()
    }

    /// Slot first, then phase: a reader that sees `Ready` finds the store.
    ///
    /// Unlike `mark_unavailable`, `install` does not republish the health
    /// block: `Ready` reaches health only from a sample that carries measured
    /// facts.
    fn install(&self, store: KernelStore) {
        self.eligibility_cache().clear();
        self.uploads().clear();
        let mut slot = self.slot.lock().expect("kernel store slot mutex");
        *slot = Some(Arc::new(store));
        self.phase.store(Phase::Ready as u8, Ordering::Release);
        self.opened.notify_waiters();
    }

    /// Phase first, then slot: a reader that still sees `Ready` may finish
    /// with the old store, and nothing observes `Unavailable` with a live slot.
    /// `slot` stays locked through the publish, so a concurrent sample cannot
    /// publish `Ready` afterward.
    pub(crate) fn mark_unavailable(&self, kind: UnavailableKind) {
        let mut slot = self.slot.lock().expect("kernel store slot mutex");
        self.phase
            .store(Phase::unavailable(kind) as u8, Ordering::Release);
        *slot = None;
        self.eligibility_cache().clear();
        self.uploads().clear();
        self.publish_phase();
        self.opened.notify_waiters();
    }

    /// Opens the kernel store under `root`, waiting through a held lease and trying again
    /// where [`open_failure_may_pass`] says so, as the cache store does, and publishes the result. An I/O
    /// failure behind which [`directories_of_another_mode`] finds one is terminal. Terminal open
    /// failures classify through the same mapping routes use, so the health
    /// surface and a route caller name the same reason. `before_ready` takes each project's
    /// stored archive ahead of the moment at which a route finds the store ready.
    pub(crate) async fn open_with(
        &self,
        root: PathBuf,
        policy: StoreOpenPolicy,
        cancel: CancellationToken,
        before_ready: impl FnOnce(archive::Archives),
    ) {
        // The paused test clock moves this `Instant`; `std::time::Instant` would
        // hold the window open forever under `start_paused`.
        let started = tokio::time::Instant::now();
        let mut backoff = policy.initial_backoff;
        let mut attempt = 0usize;
        let mut waiting = false;
        let mut unread_told = false;
        loop {
            if cancel.is_cancelled() {
                self.mark_unavailable(UnavailableKind::Store);
                return;
            }
            let opened = open_once(root.clone()).await;
            // No later attempt passes a directory of another mode, since the open narrows none of the three. Behind the
            // window the end is certain, and the look waits until it is published.
            let in_window = started.elapsed() < policy.wait_window;
            let mut of_another_mode = None;
            if in_window && matches!(opened, Err(KernelError::Io)) {
                of_another_mode = directories_of_another_mode(&root).await;
            }
            match opened {
                Ok((store, archives)) => {
                    if cancel.is_cancelled() {
                        self.mark_unavailable(UnavailableKind::Store);
                        return;
                    }
                    before_ready(archives);
                    self.install(health::observed(store));
                    if attempt > 0 {
                        reportln!(
                            "daemon: kernel store opened after {:.2}s",
                            started.elapsed().as_secs_f64()
                        );
                    }
                    return;
                }
                Err(error)
                    if of_another_mode.is_none()
                        && open_failure_may_pass(error)
                        && started.elapsed() < policy.wait_window =>
                {
                    // A store that SQLite cannot read costs the start the whole window where it is damaged, so its first
                    // such attempt is told behind a wait for a lease as well.
                    let unread = error == KernelError::Unread && !unread_told;
                    unread_told |= unread;
                    if unread || (error != KernelError::Held && attempt == 0) {
                        let line = open_attempt_line(&root, policy.wait_window, error).await;
                        reportln!("{line}");
                    }
                    if error == KernelError::Held && !waiting {
                        waiting = true;
                        reportln!(
                            "daemon: kernel store lease held; waiting up to {}s for predecessor exit",
                            policy.wait_window.as_secs()
                        );
                    }
                    let delay = jittered_store_open_delay(backoff, policy.max_backoff, attempt)
                        .min(policy.wait_window.saturating_sub(started.elapsed()));
                    tokio::select! {
                        _ = cancel.cancelled() => {
                            self.mark_unavailable(UnavailableKind::Store);
                            return;
                        }
                        _ = tokio::time::sleep(delay) => {}
                    }
                    backoff = backoff.saturating_mul(2).min(policy.max_backoff);
                    attempt = attempt.saturating_add(1);
                }
                Err(error) => {
                    let elapsed = started.elapsed();
                    // Ahead of the looks below, one of which reads the whole store once more.
                    self.mark_unavailable(open_failure_kind(error));
                    if !in_window && error == KernelError::Io {
                        of_another_mode = directories_of_another_mode(&root).await;
                    }
                    // A refusal by the record answers this class alone. Behind another error, as a held lease, another
                    // process may be running the store, and the question would mean nothing.
                    let refused = if error == KernelError::Inconclusive {
                        let root = root.clone();
                        let refusal = move || kernel::store_refused_by_its_record(&root);
                        tokio::task::spawn_blocking(refusal).await.ok().flatten()
                    } else {
                        None
                    };
                    let line = last_failure_line(&root, elapsed, error, refused).await;
                    reportln!("{line}{}", of_another_mode.unwrap_or_default());
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
impl KernelOpenCoordinator {
    pub(crate) async fn open(
        &self,
        root: PathBuf,
        policy: StoreOpenPolicy,
        cancel: CancellationToken,
    ) {
        self.open_with(root, policy, cancel, |_| {}).await;
    }
}

/// Whether a later attempt may open the store behind `error`: another process holds its lease or a lock on it, or a call
/// on its files or of the engine failed. The engine fails on a damaged store too, and alike at each attempt.
/// [`KernelError::is_retryable`] leaves the failed calls out: it speaks of a request to an open store.
fn open_failure_may_pass(error: KernelError) -> bool {
    matches!(
        error,
        KernelError::Held | KernelError::Io | KernelError::Busy | KernelError::Unread
    )
}

/// Every terminal open error is either a store this build cannot use or a
/// store that may open next time; a held lease past the wait window is the
/// latter.
fn open_failure_kind(error: KernelError) -> UnavailableKind {
    match KernelOutcome::from(error) {
        KernelOutcome::Unavailable {
            reason: UnavailableReason::StoreUnsupported,
        } => UnavailableKind::Unsupported,
        KernelOutcome::Available
        | KernelOutcome::Stale { .. }
        | KernelOutcome::Abstained { .. }
        | KernelOutcome::Unavailable { .. }
        | KernelOutcome::Conflict { .. }
        | KernelOutcome::Invalid { .. } => UnavailableKind::Store,
    }
}

/// The log's line for the first failed attempt to open the store under `root`, which is tried again for `window`.
async fn open_attempt_line(root: &Path, window: Duration, error: KernelError) -> String {
    format!(
        "daemon: kernel store open attempt failed: {error}; trying again for up to {}s{}",
        window.as_secs(),
        unwritable_files(root, error).await
    )
}

/// [`open_failure_line`] with what [`unwritable_files`] adds at its end.
async fn last_failure_line(
    root: &Path,
    elapsed: Duration,
    error: KernelError,
    by: Option<[PathBuf; 2]>,
) -> String {
    open_failure_line(root, elapsed, error, by) + &unwritable_files(root, error).await
}

/// What a line adds at its end behind an open that answered [`KernelError::Io`]: each regular file among
/// `kernel.sqlite`, `kernel.sqlite-wal` and `kernel.sqlite-shm` for which the process lacks write access, with its
/// mode. Empty where there is none, and for every other error. The metadata calls run on the blocking pool: on a
/// runtime worker they would hold it while a volume stalls.
async fn unwritable_files(root: &Path, error: KernelError) -> String {
    use rustix::{fs::Access, io::Errno};
    use std::os::unix::fs::PermissionsExt as _;
    if error != KernelError::Io {
        return String::new();
    }
    let root = root.to_path_buf();
    let look = move || {
        // The store refuses a root that is a link, whatever the modes of the files behind it.
        if !std::fs::symlink_metadata(&root).is_ok_and(|found| found.is_dir()) {
            return String::new();
        }
        let files = ["kernel.sqlite", "kernel.sqlite-wal", "kernel.sqlite-shm"]
            .iter()
            .filter_map(|name| {
                let path = root.join(name);
                let found = std::fs::symlink_metadata(&path).ok()?;
                if !found.is_file() {
                    return None;
                }
                let refused = matches!(
                    rustix::fs::access(&path, Access::WRITE_OK),
                    Err(Errno::ACCESS | Errno::PERM | Errno::ROFS)
                );
                let mode = found.permissions().mode() & 0o7777;
                refused.then(|| format!("{path:?} (mode {mode:04o})"))
            })
            .collect::<Vec<_>>();
        if files.is_empty() {
            return String::new();
        }
        format!("; the daemon's user may not write {}", files.join(", "))
    };
    tokio::task::spawn_blocking(look).await.unwrap_or_default()
}

/// What the line of an open that answered [`KernelError::Io`] adds at its end for each directory of the artifact tree
/// under `root` that the store refuses for its mode, as a copy made without the modes leaves them, or `None` where there
/// is none. A directory of another user is left out, since the daemon's user cannot set its mode. The store opens the
/// directories in `objects` at their first use and refuses one of another mode there, behind an open that passed, and
/// such a copy leaves those so too, and the files in them, which the store refuses at a read: the line names what mends
/// both, without a look at them. The metadata calls run on the blocking pool, as those of [`unwritable_files`] do.
async fn directories_of_another_mode(root: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt as _;
    let root = root.to_path_buf();
    let look = move || {
        let mode_of_own = |path: &Path| {
            let found = std::fs::symlink_metadata(path).ok()?;
            let own = found.is_dir() && found.uid() == rustix::process::geteuid().as_raw();
            own.then(|| found.mode() & 0o7777)
        };
        let artifacts = root.join("artifacts");
        // The store refuses a link in the place of either, whatever the modes behind it.
        mode_of_own(&root).and(mode_of_own(&artifacts))?;
        let (objects, tmp) = (artifacts.join("objects"), artifacts.join("tmp"));
        let end = format!(
            "Each directory in {objects:?} must be 0700 as well, and each file in those 0600; run `chmod 700` on each \
             of the directories and `chmod 600` on each of the files. Then start the daemon again."
        );
        let refused = [artifacts, objects, tmp]
            .iter()
            .filter_map(|path| {
                // The store compares these nine bits alone.
                let mode = mode_of_own(path).filter(|mode| mode & 0o777 != 0o700)?;
                Some(format!(
                    "{path:?} has mode {mode:04o} and must be 0700. Run `chmod 700` on it."
                ))
            })
            .collect::<Vec<_>>();
        (!refused.is_empty()).then(|| format!("; {} {end}", refused.join(" ")))
    };
    tokio::task::spawn_blocking(look).await.ok().flatten()
}

/// The log's line for the kernel store under `root` whose open failed for good `elapsed` after it began: the error, the
/// store's file with its path escaped, and what the operator can do where this build cannot use the store and an empty
/// one would open. For a store that its record of acknowledged commits refuses, `by` holds the paths of the store's file
/// and of the record, and the line names both and the ways on, escaped alike and in that remedy's place.
fn open_failure_line(
    root: &Path,
    elapsed: Duration,
    error: KernelError,
    by: Option<[PathBuf; 2]>,
) -> String {
    let seconds = elapsed.as_secs_f64();
    let store = root.join("kernel.sqlite");
    let remedy = match error {
        KernelError::Foreign
        | KernelError::Inconclusive
        | KernelError::Unread
        | KernelError::IdentityMismatch
        | KernelError::CorruptCanonicalRow => {
            "; the file may still hold every row, so keep the kernel directory, and restore a backup where there is one \
             (docs/memory-reviewer-operations.md, section 5); to run without it, close every harness, stop the daemon, \
             move the kernel directory aside, then open a harness again, or start the daemon where no harness does; \
             the store then starts empty"
        }
        _ => "",
    };
    let line = format!("daemon: kernel store open failed after {seconds:.2}s: {error}");
    match by {
        Some([store, record]) => format!(
            "{line}: {store:?} does not hold every commit that {record:?} records as acknowledged, or that record is \
             damaged or cannot be read, as at another mode than 0600, which `chmod 600` mends; where this directory was \
             copied while a daemon ran, the copy is not whole: put a whole copy in its place; otherwise restore the \
             kernel directory from a backup, or remove {record:?} to accept the store as it stands, which gives up the \
             commits behind it; close every harness and stop the daemon first, move aside what is replaced, and see \
             docs/memory-reviewer-operations.md, section 5, for the two stores together and for what an older copy \
             brings back"
        ),
        None => format!("{line}: {store:?}{remedy}"),
    }
}

/// A worker panic is reported as a failed open rather than re-raised: the
/// open task owns the phase transition, and a panic would end it while the
/// phase still reads `Starting`.
async fn open_once(root: PathBuf) -> Result<(KernelStore, archive::Archives), KernelError> {
    let open = move || {
        let store = KernelStore::open(&root)?;
        let archives = archive::load(&store, "")?;
        Ok((store, archives))
    };
    match tokio::task::spawn_blocking(open).await {
        Ok(result) => result,
        Err(error) => {
            reportln!(
                "daemon: kernel store open worker failed: {}",
                crate::panic_words::how_it_ended(&error)
            );
            Err(KernelError::Fault)
        }
    }
}

/// The kernel root sits beside the cache store file under the managed data
/// directory.
pub(crate) fn kernel_root_for(sqlite_path: &str) -> PathBuf {
    Path::new(sqlite_path)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
        .join(KERNEL_DIRECTORY)
}

/// Every `kernel.*` response is `payload` plus a `state` field, so a client
/// parses one shape whatever the outcome; a non-available state carries an
/// otherwise empty payload.
pub(crate) fn kernel_response(state: &KernelOutcome, payload: Value) -> PreparedOutcome {
    let mut body = match payload {
        Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    body.insert(
        "state".to_string(),
        serde_json::to_value(state).expect("kernel outcome serializes"),
    );
    crate::respond(Value::Object(body))
}

pub(crate) fn state_only(state: KernelOutcome) -> PreparedOutcome {
    kernel_response(&state, json!({}))
}

/// The store and project binding a `kernel.*` route works against. Binding
/// failures answer through the shared management error codes; a project
/// mismatch or an unopened store answers with a typed kernel state.
pub(crate) struct RouteScope {
    pub(crate) store: Arc<KernelStore>,
    pub(crate) project: ProjectBinding,
    /// The root as the route bound it, without canonicalization; `project` holds the canonical form.
    pub(crate) project_root: std::path::PathBuf,
    /// The route's slot for the lists of scopes its requests read by.
    pub(crate) scope_lists: Arc<ScopeListSlot>,
    pub(crate) harness: String,
    pub(crate) archived: bool,
    pub(crate) context_capabilities: crate::context_capabilities::LatchedCapabilities,
}

impl HandlerCore {
    fn kernel_route_scope(
        &self,
        channel: RouteHandle,
        request: &Value,
        operation: &str,
    ) -> Result<RouteScope, PreparedOutcome> {
        self.scope_of(channel, self.checked_binding(channel, request, operation)?)
    }

    /// The binding of `channel`, once the request names the route's session and its project root.
    fn checked_binding(
        &self,
        channel: RouteHandle,
        request: &Value,
        operation: &str,
    ) -> Result<SessionBinding, PreparedOutcome> {
        let (_, binding) = self.management_binding(channel, request, operation)?;
        let Some(requested_root) = request.get("project_root").and_then(Value::as_str) else {
            return Err(crate::invalid_params_error(format!(
                "{operation} requires project_root"
            )));
        };
        if !binding.accepts_project_root(requested_root) {
            return Err(state_only(KernelOutcome::invalid(
                InvalidReason::ProjectMismatch,
            )));
        }
        Ok(binding)
    }

    /// `binding` with the open store, or the store's state where it is not open.
    fn scope_of(
        &self,
        channel: RouteHandle,
        binding: SessionBinding,
    ) -> Result<RouteScope, PreparedOutcome> {
        let store = self.kernel.kernel_store().map_err(state_only)?;
        // A route closed since its binding was read has no slot, and the request lists for itself alone.
        let bindings = self.bindings.lock().expect("bindings mutex");
        let archived = bindings.is_archived(binding.kernel_project.digest());
        let scope_lists = (bindings.by_route)
            .get(&channel)
            .map(|route| Arc::clone(&route.scope_lists))
            .unwrap_or_default();
        drop(bindings);
        Ok(RouteScope {
            store,
            scope_lists,
            project: binding.reader(),
            project_root: binding.project_root,
            harness: binding.harness,
            archived,
            context_capabilities: binding.context_capabilities,
        })
    }

    /// Binds the route scope, then parses the request body with the transport
    /// envelope removed. Request structs deny unknown fields, so a misspelled
    /// key is refused instead of falling back to a field default. It asks
    /// nothing of the memory switch: a call whose answer the switch decides binds
    /// through [`Self::kernel_memory_request`] or [`Self::kernel_request_behind_switch`],
    /// or asks [`SessionBinding::memory_on`] itself.
    pub(crate) fn kernel_request<T: DeserializeOwned>(
        &self,
        channel: RouteHandle,
        request: Value,
        operation: &str,
    ) -> Result<(RouteScope, T), PreparedOutcome> {
        let scope = self.kernel_route_scope(channel, &request, operation)?;
        let parsed = parse_request_body(request, operation)?;
        Ok((scope, parsed))
    }

    /// [`Self::kernel_request`] for a call that answers as over an empty store. The scope is `None` where memory is off in the
    /// configuration the route was opened with: the route then answers as a project with no memory. The handler's work
    /// for that answer reads neither the store nor its state; the waits it shares with other requests, for the bindings
    /// and for the host's output, stand outside it.
    pub(crate) fn kernel_memory_request<T: DeserializeOwned>(
        &self,
        channel: RouteHandle,
        request: Value,
        operation: &str,
    ) -> Result<(Option<RouteScope>, T), PreparedOutcome> {
        let (binding, memory_on) = self.memory_binding(channel, &request, operation)?;
        let scope = memory_on
            .then(|| self.scope_of(channel, binding))
            .transpose()?
            .filter(|scope| !scope.archived);
        let parsed = parse_request_body(request, operation)?;
        Ok((scope, parsed))
    }

    /// [`Self::kernel_request`] for a call that memory off refuses. On a route whose memory is off, `refusal`
    /// gives the answer once the `project_root` has passed, ahead of the store's state and the body; where it gives
    /// none, the request goes on as on a route whose memory is on.
    pub(crate) fn kernel_request_behind_switch<T: DeserializeOwned>(
        &self,
        channel: RouteHandle,
        request: Value,
        operation: &str,
        refusal: impl FnOnce(&SessionBinding) -> Option<PreparedOutcome>,
    ) -> Result<(RouteScope, T), PreparedOutcome> {
        let (binding, memory_on) = self.memory_binding(channel, &request, operation)?;
        if !memory_on && let Some(refused) = refusal(&binding) {
            return Err(refused);
        }
        let scope = self.scope_of(channel, binding)?;
        let parsed = parse_request_body(request, operation)?;
        Ok((scope, parsed))
    }

    /// [`Self::checked_binding`], and whether memory is on in the configuration the route was opened with, for the two
    /// forms above.
    fn memory_binding(
        &self,
        channel: RouteHandle,
        request: &Value,
        operation: &str,
    ) -> Result<(SessionBinding, bool), PreparedOutcome> {
        let binding = self.checked_binding(channel, request, operation)?;
        let memory_on = binding.memory_on();
        Ok((binding, memory_on))
    }
}

/// Keys the transport adds around every `kernel.*` body. They are removed
/// before the body is parsed so `deny_unknown_fields` judges only the route's
/// own fields.
const ENVELOPE_KEYS: [&str; 4] = ["method", "kind", "session_id", "project_root"];

fn parse_request_body<T: DeserializeOwned>(
    mut request: Value,
    operation: &str,
) -> Result<T, PreparedOutcome> {
    if let Some(fields) = request.as_object_mut() {
        for key in ENVELOPE_KEYS {
            fields.remove(key);
        }
    }
    serde_json::from_value::<T>(request)
        .map_err(|error| crate::invalid_params_error(format!("invalid {operation}: {error}")))
}

/// Blocking store jobs that a stop can give up its wait for: those of [`blocking`], the kernel facts sample, the
/// MemoryReviewer's side renewal, the embedding supervisor's slice and what a look at the user's file does with the store.
/// Such a job outlives the wait for it, and it
/// holds the store until it returns. All handlers of one process share the tracker.
pub(crate) static STORE_JOBS: LazyLock<TaskTracker> = LazyLock::new(TaskTracker::new);

/// The daemon holds its lifetime lock until all jobs tracked by `STORE_JOBS` finish.
/// Callers first stop every task that can start a job because the tracker accepts new jobs after `TaskTracker::close`.
pub async fn store_jobs_ended() {
    STORE_JOBS.close();
    STORE_JOBS.wait().await;
}

/// Runs kernel work off the async workers; a panic inside the store closure is
/// reported as an unavailable store rather than taking the handler down. Its message can quote what
/// the closure works on, a user's text among it, so the log says no more than that there was one.
/// An abandoned result releases its token after its value.
pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, KernelOutcome> {
    let token = STORE_JOBS.token();
    tokio::task::spawn_blocking(move || (host_runtime::redact_panics(work), token))
        .await
        .map(|(value, _)| value)
        .map_err(|_| KernelOutcome::unavailable(UnavailableReason::StoreUnavailable))
}

/// Starts one write through the request's tracker, not the detached store-job tracker.
pub(crate) async fn write_unit(
    runner: &dyn UnitRunner,
    work: impl FnOnce() -> PreparedOutcome + Send + 'static,
) -> Result<PreparedOutcome, KernelOutcome> {
    match runner
        .run_unit(Box::new(move || UnitOutcome::Terminal(work())))
        .await
    {
        Ok(UnitOutcome::Terminal(outcome)) => Ok(outcome),
        Ok(UnitOutcome::Continue(_)) | Err(_) => Err(KernelOutcome::unavailable(
            UnavailableReason::StoreUnavailable,
        )),
    }
}

const WRITE_GATE_POLL: Duration = Duration::from_millis(5);

/// Asks `try_lock` until it answers or `stopped` holds. A mutex keeps its poison policy, and a stop leaves no waiter or
/// guard behind.
pub(crate) fn wait_write_gate<T>(
    stopped: &dyn Fn() -> bool,
    mut try_lock: impl FnMut() -> Option<T>,
) -> Option<T> {
    while !stopped() {
        if let Some(held) = try_lock() {
            return (!stopped()).then_some(held);
        }
        std::thread::sleep(WRITE_GATE_POLL);
    }
    None
}

/// The host publishes its own `cancelled` terminal after draining; this is the local outcome.
pub(crate) fn stopped_write() -> PreparedOutcome {
    PreparedOutcome::Error {
        code: "cancelled".to_owned(),
        message: "request cancelled".to_owned(),
    }
}

/// `kernel.read`, `kernel.chain`, `kernel.project.show` and `kernel.project.export` use `READ_BUDGET_HORIZON` for both the remaining time and the ceiling of their request budgets.
/// A read of a live request ends when its work ends or its cancel signal is raised; behind this one-hour deadline it stops at its next
/// check of the budget (a wait for a reader, a limited statement's progress handler, the check behind a limited read). The budget
/// requires a deadline.
pub(crate) const READ_BUDGET_HORIZON: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Runs a read route's blocking work as one unit of its request through `runner`, under a request budget derived from the request's
/// cancel signal and kept for the request's length. The host joins the unit at cancel, route close and shutdown; a cancel, or the drop
/// of the handler the host aborts before it joins, raises the kernel interrupt of the budget `work` reads with, which each wait for a
/// pooled reader polls, as do the statements of the reads on the kernel's limited reader (the tip, a page's chunks, a read by ids,
/// scope terms, the decision payload sizes and the decisions, the gate's outbox lag, the lookup, a project's count and its export), so each of those statements ends
/// with the request. A unit that does not return answers `unavailable` with `store_unavailable`. If the request is cancelled before
/// the unit starts, the unit returns a stopped read before invoking `work`; a unit already waiting for a reader stops at that wait's
/// next check once the bridge raises the interrupt. A host answers a cancelled request with its own `cancelled` terminal after joining
/// the unit.
pub(crate) async fn read_unit(
    runner: &dyn crate::transform_unit::UnitRunner,
    work: impl FnOnce(&kernel::applicability::EvalBudget) -> PreparedOutcome + Send + 'static,
) -> PreparedOutcome {
    let Ok(budget) = crate::request_budget::RequestBudget::derive(
        runner.cancel_signal(),
        Some(READ_BUDGET_HORIZON.as_secs() * 1_000),
        Some(READ_BUDGET_HORIZON),
    ) else {
        return state_only(KernelOutcome::from(KernelError::Deadline));
    };
    let shared = budget.shared().clone();
    let unit = runner.run_unit(Box::new(move || {
        let stopped = shared
            .is_exhausted()
            .then(|| KernelOutcome::from(KernelError::Deadline));
        UnitOutcome::Terminal(stopped.map_or_else(|| work(shared.eval()), state_only))
    }));
    match budget.shared().bridge(unit).await {
        Ok(UnitOutcome::Terminal(outcome)) => outcome,
        Ok(UnitOutcome::Continue(_)) | Err(_) => state_only(KernelOutcome::unavailable(
            UnavailableReason::StoreUnavailable,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line for a store its record refuses names both files and the ways on; every other failed open keeps the
    /// line it had. A copy made without modes leaves the record of a whole store at such a mode: that store is refused
    /// with the same line, which names the mode it needs, and opens once the record has it.
    #[test]
    fn the_line_for_a_store_refused_by_its_record_names_both_files_and_both_ways_on() {
        let root = tempfile::tempdir().unwrap();
        drop(KernelStore::open(root.path()).unwrap());
        let record = root.path().join("acknowledged-commits");
        set_mode(&record, 0o644);
        let refused = KernelStore::open(root.path()).map(drop);
        assert_eq!(refused, Err(KernelError::Inconclusive));
        let by = kernel::store_refused_by_its_record(root.path());
        assert_eq!(by.map(|[_, record]| record), Some(record.clone()));
        set_mode(&record, 0o600);
        assert!(KernelStore::open(root.path()).is_ok());

        let line = |refused| {
            open_failure_line(
                Path::new("/k"),
                Duration::from_millis(1_250),
                KernelError::Inconclusive,
                refused,
            )
        };
        let error = "daemon: kernel store open failed after 1.25s: \
                     kernel store identity could not be established safely";
        let unrefused =
            format!("{error}: \"/k/kernel.sqlite\"; the file may still hold every row, so keep ");
        assert!(line(None).starts_with(&unrefused), "{}", line(None));
        assert_eq!(
            line(Some(["/k/kernel.sqlite", "/k/record"].map(PathBuf::from))),
            format!(
                "{error}: \"/k/kernel.sqlite\" does not hold every commit that \"/k/record\" records as \
                 acknowledged, or that record is damaged or cannot be read, as at another mode than 0600, which \
                 `chmod 600` mends; where this directory was copied while a daemon ran, the copy is not whole: put a \
                 whole copy in its place; otherwise restore the kernel directory from a backup, or remove \
                 \"/k/record\" to accept the store as it stands, which gives up the commits behind it; close every \
                 harness and stop the daemon first, move aside what is replaced, and see \
                 docs/memory-reviewer-operations.md, section 5, for the two stores together and for what an older \
                 copy brings back"
            )
        );
    }

    fn policy(wait_window: Duration) -> StoreOpenPolicy {
        StoreOpenPolicy {
            wait_window,
            ..StoreOpenPolicy::default()
        }
    }

    /// The line of a failed open keeps its first words and names the store's file on one line, whatever the data root's
    /// path holds. It says what the operator can do for the five errors that an empty store would not meet, the backup
    /// ahead of the empty store, and for no other error.
    #[test]
    fn the_line_of_a_failed_open_names_the_store_and_a_remedy_where_one_is_known() {
        let line = |root: &str, error| {
            open_failure_line(Path::new(root), Duration::from_millis(1_250), error, None)
        };
        let remedy = "; the file may still hold every row, so keep the kernel directory, and restore a backup where \
                      there is one (docs/memory-reviewer-operations.md, section 5); to run without it, close every \
                      harness, stop the daemon, move the kernel directory aside, then open a harness again, or start the daemon where no harness does; the store then starts \
                      empty";
        for error in KernelError::ALL.iter().copied() {
            let remedied = matches!(
                error,
                KernelError::Foreign
                    | KernelError::Inconclusive
                    | KernelError::Unread
                    | KernelError::IdentityMismatch
                    | KernelError::CorruptCanonicalRow
            );
            assert_eq!(
                line("/data/kernel", error),
                format!(
                    "daemon: kernel store open failed after 1.25s: {error}: \"/data/kernel/kernel.sqlite\"{}",
                    if remedied { remedy } else { "" }
                )
            );
        }
        assert_eq!(
            line("/data\nroot/kernel", KernelError::Io),
            "daemon: kernel store open failed after 1.25s: kernel store I/O failed: \
             \"/data\\nroot/kernel/kernel.sqlite\""
        );
    }

    /// A root whose store's file has mode 0400, beside a log that can be written and a link in the wal-index's place.
    /// Its path holds a line break. The third value is the store's file as a line of the log names it, up to the closing
    /// quote, so that a sidecar's suffix can follow.
    fn read_only_root() -> (tempfile::TempDir, PathBuf, String) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("data\nroot");
        std::fs::create_dir(&root).unwrap();
        let store = root.join("kernel.sqlite");
        std::fs::write(&store, b"").unwrap();
        std::fs::write(root.join("kernel.sqlite-wal"), b"").unwrap();
        std::os::unix::fs::symlink(&store, root.join("kernel.sqlite-shm")).unwrap();
        set_mode(&store, 0o400);
        let named = format!("\"{}/data\\nroot/kernel.sqlite", dir.path().display());
        (dir, root, named)
    }

    async fn failure_line(root: &Path, error: KernelError) -> String {
        last_failure_line(root, Duration::from_millis(1_250), error, None).await
    }

    /// Behind an I/O failure the line ends with the files of the store that the daemon's user may not write, each with
    /// its mode, and with nothing where there is none. The line of another error does not change.
    #[tokio::test]
    async fn the_line_of_a_refused_open_names_the_file_its_user_may_not_write() {
        if rustix::process::geteuid().is_root() {
            return; // Root may write a file of any mode.
        }
        let (dir, root, named) = read_only_root();
        let failed = format!(
            "daemon: kernel store open failed after 1.25s: kernel store I/O failed: {named}\""
        );
        let and = |files: &str| format!("{failed}; the daemon's user may not write {files}");
        let store = format!("{named}\" (mode 0400)");
        assert_eq!(failure_line(&root, KernelError::Io).await, and(&store));
        for error in KernelError::ALL.iter().copied() {
            if error != KernelError::Io {
                assert_eq!(unwritable_files(&root, error).await, "", "{error:?}");
            }
        }
        let linked = dir.path().join("linked");
        std::os::unix::fs::symlink(&root, &linked).unwrap();
        let refused = KernelStore::open(&linked).map(drop);
        assert_eq!(refused, Err(KernelError::Io));
        assert_eq!(unwritable_files(&linked, KernelError::Io).await, "");

        let (log, index) = (
            root.join("kernel.sqlite-wal"),
            root.join("kernel.sqlite-shm"),
        );
        std::fs::remove_file(&index).unwrap();
        std::fs::write(&index, b"").unwrap();
        set_mode(&log, 0o440);
        set_mode(&index, 0o460);
        let index_named = format!("{named}-shm\" (mode 0460)");
        let sidecars = format!("{named}-wal\" (mode 0440), {index_named}");
        let all = format!("{store}, {sidecars}");
        assert_eq!(failure_line(&root, KernelError::Io).await, and(&all));
        set_mode(&root.join("kernel.sqlite"), 0o600);
        assert_eq!(failure_line(&root, KernelError::Io).await, and(&sidecars));
        set_mode(&log, 0o600);
        assert_eq!(
            failure_line(&root, KernelError::Io).await,
            and(&index_named)
        );
        set_mode(&index, 0o600);
        assert_eq!(failure_line(&root, KernelError::Io).await, failed);
    }

    /// The line of the first failed attempt, a minute ahead of the last one's, names the same files.
    #[tokio::test]
    async fn the_line_of_a_failed_attempt_names_the_file_its_user_may_not_write() {
        if rustix::process::geteuid().is_root() {
            return; // Root may write a file of any mode.
        }
        let (_dir, root, named) = read_only_root();
        let line = || open_attempt_line(&root, Duration::from_secs(60), KernelError::Io);
        let attempted = "daemon: kernel store open attempt failed: kernel store I/O failed; \
                         trying again for up to 60s";
        assert_eq!(
            line().await,
            format!("{attempted}; the daemon's user may not write {named}\" (mode 0400)")
        );
        set_mode(&root.join("kernel.sqlite"), 0o600);
        assert_eq!(line().await, attempted);
    }

    /// Opens a kernel store in a fresh directory and returns both, so the
    /// returned store holds the directory's lease until dropped.
    fn held_root() -> (tempfile::TempDir, KernelStore) {
        let dir = tempfile::tempdir().unwrap();
        let holder = KernelStore::open(dir.path()).unwrap();
        assert!(
            matches!(KernelStore::open(dir.path()), Err(KernelError::Held)),
            "a second opener in the same process must see Held"
        );
        (dir, holder)
    }

    /// `wait_for_first_backoff` resolves after the spawned opener's first `open_once` has failed for a cause that may pass and it parks in its first backoff `select!`.
    ///
    /// The paused clock does not auto-advance during a `spawn_blocking` task, and the opener's backoff timer lies past this 1ms deadline.
    /// The runtime therefore cannot reach this deadline before the opener is parked.
    async fn wait_for_first_backoff() {
        tokio::time::sleep(Duration::from_millis(1)).await;
    }

    #[tokio::test]
    async fn an_abandoned_result_counts_as_a_store_job_until_it_has_dropped() {
        struct Reservation(std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>);
        impl Drop for Reservation {
            fn drop(&mut self) {
                let _ = self.0.send(());
                let _ = self.1.recv();
            }
        }
        let (abandon, abandoned) = std::sync::mpsc::channel::<()>();
        let (dropping, drops) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel();
        let request = blocking(move || {
            let _ = abandoned.recv();
            Reservation(dropping, held)
        });
        let waited = tokio::time::timeout(Duration::ZERO, request).await;
        assert!(waited.is_err(), "the request drops its wait");
        abandon.send(()).unwrap();
        drops.recv_timeout(Duration::from_secs(20)).unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(200), store_jobs_ended())
                .await
                .is_err(),
            "the store jobs ended while the abandoned result still dropped"
        );
        release.send(()).unwrap();
        tokio::time::timeout(Duration::from_secs(20), store_jobs_ended())
            .await
            .expect("the store jobs end once the result has dropped");
    }

    #[tokio::test(start_paused = true)]
    async fn a_held_lease_past_the_wait_window_is_store_unavailable() {
        let (dir, _holder) = held_root();
        let coordinator = KernelOpenCoordinator::new();
        let started = tokio::time::Instant::now();
        coordinator
            .open(
                dir.path().to_path_buf(),
                policy(Duration::from_secs(60)),
                CancellationToken::new(),
            )
            .await;
        assert_eq!(coordinator.state(), KernelState::Unavailable);
        assert_eq!(
            coordinator.unavailable_reason(),
            UnavailableReason::StoreUnavailable
        );
        assert!(coordinator.kernel_store().is_err());
        // Exactly the window: the final backoff is clamped to the remaining window, so the opener never sleeps past the configured wait.
        // Without the clamp the jittered backoffs would overshoot to 60.79s.
        assert_eq!(started.elapsed(), Duration::from_secs(60));
        let block = &coordinator.health_block().block;
        assert_eq!(block.kernel_state, KernelState::Unavailable);
        assert_eq!(
            block.unavailable_reason,
            Some(UnavailableReason::StoreUnavailable)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn cancelling_a_waiting_open_is_store_unavailable() {
        let (dir, _holder) = held_root();
        let coordinator = Arc::new(KernelOpenCoordinator::new());
        let cancel = CancellationToken::new();
        let task = tokio::spawn({
            let coordinator = Arc::clone(&coordinator);
            let cancel = cancel.clone();
            let root = dir.path().to_path_buf();
            async move {
                coordinator
                    .open(root, policy(Duration::from_secs(60)), cancel)
                    .await
            }
        });
        wait_for_first_backoff().await;
        assert_eq!(coordinator.state(), KernelState::Starting);
        let cancelled_at = tokio::time::Instant::now();
        cancel.cancel();
        task.await.unwrap();
        // Cancellation interrupted the backoff: no timer had to fire for the opener to finish, so the clock never auto-advanced.
        // If the opener only noticed the token after its sleep, this would read 249ms.
        assert_eq!(cancelled_at.elapsed(), Duration::ZERO);
        assert_eq!(coordinator.state(), KernelState::Unavailable);
        assert_eq!(
            coordinator.unavailable_reason(),
            UnavailableReason::StoreUnavailable
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_lease_released_during_the_wait_opens_the_store() {
        let (dir, holder) = held_root();
        let coordinator = Arc::new(KernelOpenCoordinator::new());
        let started = tokio::time::Instant::now();
        let task = tokio::spawn({
            let coordinator = Arc::clone(&coordinator);
            let root = dir.path().to_path_buf();
            async move {
                coordinator
                    .open(
                        root,
                        policy(Duration::from_secs(60)),
                        CancellationToken::new(),
                    )
                    .await
            }
        });
        wait_for_first_backoff().await;
        assert_eq!(coordinator.state(), KernelState::Starting);
        drop(holder);
        task.await.unwrap();
        assert_eq!(coordinator.state(), KernelState::Ready);
        assert!(coordinator.kernel_store().is_ok());
        // The store opened on the retry after the first 250ms backoff, not on the initial attempt.
        assert_eq!(started.elapsed(), Duration::from_millis(250));
    }

    fn root_below_a_parent() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("context");
        let root = parent.join(KERNEL_DIRECTORY);
        drop(KernelStore::open(&root).unwrap());
        (dir, parent, root)
    }

    fn set_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_parent_unreadable_for_a_moment_opens_the_store_on_the_next_attempt() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (_dir, parent, root) = root_below_a_parent();
        set_mode(&parent, 0o000);
        let coordinator = Arc::new(KernelOpenCoordinator::new());
        let started = tokio::time::Instant::now();
        let task = tokio::spawn({
            let coordinator = Arc::clone(&coordinator);
            async move {
                coordinator
                    .open(
                        root,
                        policy(Duration::from_secs(60)),
                        CancellationToken::new(),
                    )
                    .await
            }
        });
        wait_for_first_backoff().await;
        let while_unreadable = coordinator.state();
        set_mode(&parent, 0o700);
        assert_eq!(
            while_unreadable,
            KernelState::Starting,
            "the open ended at its first failed attempt"
        );
        task.await.unwrap();
        assert_eq!(coordinator.state(), KernelState::Ready);
        assert_eq!(started.elapsed(), Duration::from_millis(250));
    }

    #[tokio::test(start_paused = true)]
    async fn a_store_file_read_only_for_a_moment_is_named_and_opens_on_the_next_attempt() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (_dir, _parent, root) = root_below_a_parent();
        let (store, log) = (root.join("kernel.sqlite"), root.join("kernel.sqlite-wal"));
        set_mode(&store, 0o400);
        let coordinator = Arc::new(KernelOpenCoordinator::new());
        let started = tokio::time::Instant::now();
        let task = tokio::spawn({
            let (coordinator, root) = (Arc::clone(&coordinator), root.clone());
            let window = policy(Duration::from_secs(60));
            async move {
                coordinator
                    .open(root, window, CancellationToken::new())
                    .await
            }
        });
        wait_for_first_backoff().await;
        assert_eq!(coordinator.state(), KernelState::Starting);
        assert_eq!(
            unwritable_files(&root, KernelError::Io).await,
            format!("; the daemon's user may not write {store:?} (mode 0400), {log:?} (mode 0400)")
        );
        set_mode(&store, 0o600);
        task.await.unwrap();
        assert_eq!(coordinator.state(), KernelState::Ready);
        assert_eq!(started.elapsed(), Duration::from_millis(250));
    }

    #[tokio::test(start_paused = true)]
    async fn a_parent_that_stays_unreadable_is_store_unavailable_at_the_window() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (_dir, parent, root) = root_below_a_parent();
        set_mode(&parent, 0o000);
        let coordinator = KernelOpenCoordinator::new();
        let started = tokio::time::Instant::now();
        let open = coordinator.open(
            root,
            policy(Duration::from_secs(60)),
            CancellationToken::new(),
        );
        let ended = tokio::time::timeout(Duration::from_secs(120), open).await;
        set_mode(&parent, 0o700);
        ended.expect("the open ends at its window");
        assert_eq!(coordinator.state(), KernelState::Unavailable);
        assert_eq!(
            coordinator.unavailable_reason(),
            UnavailableReason::StoreUnavailable
        );
        assert_eq!(started.elapsed(), Duration::from_secs(60));
    }

    /// Opens the store while its parent directory is unreadable for `unreadable`, and says when the open ended and in
    /// which state.
    async fn open_behind_a_parent_unreadable_for(
        parent: PathBuf,
        root: PathBuf,
        unreadable: Duration,
    ) -> (Duration, KernelState, UnavailableReason) {
        set_mode(&parent, 0o000);
        let coordinator = Arc::new(KernelOpenCoordinator::new());
        let started = tokio::time::Instant::now();
        let task = tokio::spawn({
            let coordinator = Arc::clone(&coordinator);
            async move {
                coordinator
                    .open(root, StoreOpenPolicy::default(), CancellationToken::new())
                    .await
            }
        });
        tokio::time::sleep(unreadable).await;
        let while_unreadable = coordinator.state();
        set_mode(&parent, 0o700);
        assert_eq!(while_unreadable, KernelState::Starting);
        task.await.unwrap();
        (
            started.elapsed(),
            coordinator.state(),
            coordinator.unavailable_reason(),
        )
    }

    /// The pauses double from a quarter of a second to one second: the attempts stand at 0, 250, 790 and 1790 ms, the
    /// second pause being 540 ms by its jitter. A cause that goes a millisecond behind an attempt is met by the next.
    #[tokio::test(start_paused = true)]
    async fn the_pauses_between_the_attempts_double_up_to_one_second() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        for (unreadable, opened) in [(1, 250), (251, 790), (791, 1790)] {
            let (_dir, parent, root) = root_below_a_parent();
            let unreadable = Duration::from_millis(unreadable);
            let (ended, state, _) =
                open_behind_a_parent_unreadable_for(parent, root, unreadable).await;
            assert_eq!(
                (ended, state),
                (Duration::from_millis(opened), KernelState::Ready)
            );
        }
    }

    /// An open that is tried again ends at the first attempt that meets a cause no later one can pass, with that
    /// cause's reason and not the first one's.
    #[tokio::test(start_paused = true)]
    async fn a_foreign_file_met_behind_a_failed_attempt_ends_the_open_there() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (_dir, parent, root) = root_below_a_parent();
        std::fs::write(root.join("kernel.sqlite"), [b'x'; 200]).unwrap();
        let unreadable = Duration::from_millis(1);
        assert_eq!(
            open_behind_a_parent_unreadable_for(parent, root, unreadable).await,
            (
                Duration::from_millis(250),
                KernelState::Unavailable,
                UnavailableReason::StoreUnsupported
            )
        );
    }

    /// Overwrites `length` bytes of the store's file under `root` from `at`, and answers what the file held.
    fn overwrite(root: &Path, at: u32, length: usize) -> Vec<u8> {
        use std::os::unix::fs::FileExt as _;
        let store = root.join("kernel.sqlite");
        let whole = std::fs::read(&store).unwrap();
        let file = std::fs::File::options().write(true).open(&store).unwrap();
        file.write_all_at(&vec![0x5a; length], at.into()).unwrap();
        whole
    }

    /// SQLite's words for a damaged store are its words for some failed reads of a whole one, so an open that meets them
    /// is tried for its whole window. The log says at the first such attempt, here behind one that met another cause,
    /// that it tries again, and the last line of a store that stays so has the remedy of one that this build cannot
    /// use. Fails an open that ends at those words, and one that tells of its first failed attempt alone.
    #[tokio::test(start_paused = true)]
    async fn a_store_that_sqlite_fails_to_read_is_tried_for_the_whole_window_and_told_at_its_first_attempt()
     {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (dir, parent, root) = root_below_a_parent();
        // The schema's page, behind the file's own header.
        overwrite(&root, 100, 3_996);
        let log = dir.path().join("log");
        let standard_error = crate::tests::StandardErrorIn::file(&log);
        let unreadable = Duration::from_millis(1);
        assert_eq!(
            open_behind_a_parent_unreadable_for(parent, root.clone(), unreadable).await,
            (
                Duration::from_secs(60),
                KernelState::Unavailable,
                UnavailableReason::StoreUnsupported
            )
        );
        let words = "kernel store identity could not be established safely (SQLite failed to read the store, as it does \
                     where the file is damaged or a read of the disk fails)";
        let told = standard_error.lines(2, "SQLite failed to read").await;
        let [attempt, ended] = told.as_slice() else {
            panic!("two lines: {told:?}");
        };
        assert_eq!(
            *attempt,
            format!(
                "daemon: kernel store open attempt failed: {words}; trying again for up to 60s"
            )
        );
        let store = root.join("kernel.sqlite");
        let failed =
            format!("daemon: kernel store open failed after 60.00s: {words}: {store:?}; the file");
        assert!(ended.starts_with(&failed), "{ended}");
        assert!(ended.ends_with("the store then starts empty"), "{ended}");
    }

    /// The store opens however late in the window its reads pass, and until then a request is answered as one that came
    /// while the store starts. Fails an open that tries once more and no further.
    #[tokio::test(start_paused = true)]
    async fn a_store_that_sqlite_fails_to_read_for_half_the_window_opens_behind_it() {
        let (dir, _parent, root) = root_below_a_parent();
        let whole = overwrite(&root, 100, 3_996);
        let log = dir.path().join("log");
        let standard_error = crate::tests::StandardErrorIn::file(&log);
        let coordinator = Arc::new(KernelOpenCoordinator::new());
        let (opener, opened) = (Arc::clone(&coordinator), root.clone());
        let task = tokio::spawn(async move {
            let window = policy(Duration::from_secs(60));
            opener.open(opened, window, CancellationToken::new()).await
        });
        tokio::time::sleep(Duration::from_secs(30)).await;
        assert_eq!(coordinator.state(), KernelState::Starting);
        std::fs::write(root.join("kernel.sqlite"), whole).unwrap();
        task.await.unwrap();
        assert_eq!(coordinator.state(), KernelState::Ready);
        let told = standard_error.lines(1, "SQLite failed to read").await;
        assert_eq!(told.len(), 1, "{told:?}");
    }

    /// A verdict on what was read ends the open at its first attempt with the line of a store that this build cannot
    /// use: the schema of another baseline, and a page that SQLite's check read and found damaged.
    #[tokio::test(start_paused = true)]
    async fn a_store_of_another_baseline_and_one_with_a_damaged_page_end_the_open_at_its_first_attempt()
     {
        let another_baseline = |root: &Path| {
            let store = rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap();
            store.execute_batch("CREATE TABLE later(id)").unwrap();
        };
        let damaged_page = |root: &Path| {
            let store = rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap();
            let of = "SELECT rootpage FROM sqlite_schema WHERE name='commit_log'";
            let page: u32 = store.query_row(of, [], |row| row.get(0)).unwrap();
            drop(store);
            overwrite(root, (page - 1) * 4_096, 4_096);
        };
        type Change = fn(&Path);
        let cases: [(Change, KernelError); 2] = [
            (another_baseline, KernelError::IdentityMismatch),
            (damaged_page, KernelError::Inconclusive),
        ];
        for (change, error) in cases {
            let (dir, _parent, root) = root_below_a_parent();
            change(&root);
            let log = dir.path().join("log");
            let standard_error = crate::tests::StandardErrorIn::file(&log);
            let coordinator = KernelOpenCoordinator::new();
            let started = tokio::time::Instant::now();
            let window = policy(Duration::from_secs(60));
            coordinator
                .open(root.clone(), window, CancellationToken::new())
                .await;
            assert_eq!(started.elapsed(), Duration::ZERO, "{error}");
            assert_eq!(
                coordinator.unavailable_reason(),
                UnavailableReason::StoreUnsupported
            );
            let store = format!("{:?}", root.join("kernel.sqlite"));
            let line = standard_error.lines(1, &store).await.remove(0);
            let failed =
                format!("daemon: kernel store open failed after 0.00s: {error}: {store}; ");
            assert!(line.starts_with(&failed), "{line}");
            assert!(line.ends_with("the store then starts empty"), "{line}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_foreign_file_ends_the_open_at_its_first_attempt() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("kernel.sqlite"), [b'x'; 200]).unwrap();
        let coordinator = KernelOpenCoordinator::new();
        let started = tokio::time::Instant::now();
        coordinator
            .open(
                dir.path().to_path_buf(),
                policy(Duration::from_secs(60)),
                CancellationToken::new(),
            )
            .await;
        assert_eq!(
            coordinator.unavailable_reason(),
            UnavailableReason::StoreUnsupported
        );
        assert_eq!(started.elapsed(), Duration::ZERO);
    }

    /// The directories of the artifact tree that a copy left at another mode end the open at its first attempt, with a
    /// line that names each, its mode and the command that mends it. They keep their modes, and the store opens once the
    /// operator has run the command. Directories behind a link, which the store refuses as a link, are not named, and
    /// neither is one with the bit of a group's directory, which the store takes.
    ///
    /// Fails an open that tries again, one that narrows a directory, one that looks for the bits of other users alone,
    /// and a line that names the store's file alone, or one directory of three.
    #[tokio::test(start_paused = true)]
    async fn a_kernel_directory_of_another_mode_ends_the_open_at_once_by_name() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let mode_of = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o7777;
        let tree = ["artifacts", "artifacts/objects", "artifacts/tmp"];
        let cases = [
            (&tree[..1], 0o755, "0755"),
            (&tree, 0o755, "0755"),
            (&tree[1..2], 0o2755, "2755"),
            (&tree[2..], 0o500, "0500"),
        ];
        for (of_another_mode, mode, mode_named) in cases {
            let (dir, _parent, root) = root_below_a_parent();
            let directories: Vec<_> = of_another_mode.iter().map(|name| root.join(name)).collect();
            for directory in &directories {
                set_mode(directory, mode);
                assert_eq!(mode_of(directory), mode, "{directory:?}");
            }
            let named: Vec<_> = directories
                .iter()
                .map(|directory| {
                    format!(
                        "{directory:?} has mode {mode_named} and must be 0700. Run `chmod 700` on it."
                    )
                })
                .collect();
            let log = dir.path().join("log");
            let standard_error = crate::tests::StandardErrorIn::file(&log);
            let coordinator = KernelOpenCoordinator::new();
            let started = tokio::time::Instant::now();
            let window = policy(Duration::from_secs(60));
            coordinator
                .open(root.clone(), window, CancellationToken::new())
                .await;
            assert_eq!(started.elapsed(), Duration::ZERO, "one attempt");
            let store = format!("{:?}", root.join("kernel.sqlite"));
            let objects = root.join("artifacts/objects");
            assert_eq!(
                standard_error.lines(1, &store).await,
                [format!(
                    "daemon: kernel store open failed after 0.00s: kernel store I/O failed: {store}; {} Each directory \
                     in {objects:?} must be 0700 as well, and each file in those 0600; run `chmod 700` on each of the \
                     directories and `chmod 600` on each of the files. Then start the daemon again.",
                    named.join(" ")
                )]
            );
            assert_eq!(coordinator.state(), KernelState::Unavailable);
            let block = coordinator.health_block().reported().0;
            let reason = block.unavailable_reason;
            assert_eq!(reason, Some(UnavailableReason::StoreUnavailable));
            for directory in &directories {
                assert_eq!(mode_of(directory), mode, "{directory:?}");
            }

            let linked = dir.path().join("linked");
            symlink(&root, &linked).unwrap();
            assert_eq!(directories_of_another_mode(&linked).await, None);
            let (artifacts, moved) = (root.join("artifacts"), dir.path().join("moved"));
            std::fs::rename(&artifacts, &moved).unwrap();
            symlink(&moved, &artifacts).unwrap();
            assert_eq!(directories_of_another_mode(&root).await, None);
            std::fs::remove_file(&artifacts).unwrap();
            std::fs::rename(&moved, &artifacts).unwrap();
            for directory in &directories {
                set_mode(directory, 0o2700);
                assert_eq!(mode_of(directory), 0o2700, "{directory:?}");
            }
            assert_eq!(directories_of_another_mode(&root).await, None);
            assert!(KernelStore::open(&root).is_ok());
        }
    }

    /// The look at the directories runs behind each failed attempt, not behind the first alone: here the first meets a
    /// parent that hides them.
    #[tokio::test(start_paused = true)]
    async fn a_directory_of_another_mode_met_behind_a_failed_attempt_ends_the_open_there() {
        if rustix::process::geteuid().is_root() {
            return;
        }
        let (_dir, parent, root) = root_below_a_parent();
        set_mode(&root.join("artifacts"), 0o755);
        let unreadable = Duration::from_millis(1);
        assert_eq!(
            open_behind_a_parent_unreadable_for(parent, root, unreadable).await,
            (
                Duration::from_millis(250),
                KernelState::Unavailable,
                UnavailableReason::StoreUnavailable
            )
        );
    }

    /// The artifact tree of a Kernel directory as a copy made without modes leaves it, with one stored artifact: every
    /// directory of the tree is at 0755, the one in `objects` that holds the object among them, and the object at 0644.
    /// The open ends with its line, and the store that opens once each command of the line has been run reads the
    /// artifact. The store opens a directory in `objects` at its first use alone: with the three directories of the open
    /// mended and no more, it opens and finds no object, and with the object alone at 0644 it finds none either. The test
    /// shows both first.
    ///
    /// Fails a line that names the three directories alone, or the directories and no file.
    #[tokio::test(start_paused = true)]
    async fn the_line_of_an_artifact_tree_copied_without_modes_mends_its_shards_and_files() {
        use sha2::Digest as _;
        let (dir, _parent, root) = root_below_a_parent();
        let intent = |key: &str| kernel::CommitIntent {
            producer: "kernel-routes-test".to_owned(),
            operation_key: key.to_owned(),
            request_digest: format!("{:x}", sha2::Sha256::digest(key.as_bytes())),
            actor: "test".to_owned(),
            cause: "proof".to_owned(),
        };
        let store = KernelStore::open(&root).unwrap();
        let domain = |envelope: &mut kernel::Envelope<'_>| {
            envelope.insert_domain(kernel::DomainSpec {
                domain_id: "domain".to_owned(),
                object_id: "domain-object".to_owned(),
                name: "fixture".to_owned(),
                source_kind: "fixture".to_owned(),
                source_id: "domain".to_owned(),
                source_revision: 1,
                sensitivity: kernel::Sensitivity::Normal,
            })?;
            Ok(String::new())
        };
        store.commit(intent("domain"), domain).unwrap();
        let payload = b"made up for this test".to_vec();
        let stored = store.ingest_artifact(kernel::ArtifactIngestRequest {
            intent: intent("artifact"),
            payload: payload.clone(),
            evidence_id: "evidence".to_owned(),
            object_id: "evidence-object".to_owned(),
            object_kind: "evidence".to_owned(),
            domain_id: "domain".to_owned(),
            source_kind: "conversation".to_owned(),
            source_id: "src/artifact".to_owned(),
            source_revision: 1,
            media_type: "text/plain".to_owned(),
            retention_class: "canonical".to_owned(),
            retain_until: None,
            asserted_sensitivity: kernel::Sensitivity::Normal,
            provider_egress: kernel::ProviderEgress::RemoteAllowed,
            provenance: None,
        });
        let stored = stored.unwrap();
        drop(store);
        let objects = root.join("artifacts/objects");
        let three = [
            root.join("artifacts"),
            objects.clone(),
            root.join("artifacts/tmp"),
        ];
        let holder = objects.join(&stored.digest[..2]);
        let object = holder.join(&stored.digest[2..]);
        assert!(object.is_file());
        for (holder_mode, object_mode) in [(0o755, 0o600), (0o700, 0o644)] {
            set_mode(&holder, holder_mode);
            set_mode(&object, object_mode);
            let store = KernelStore::open(&root).unwrap();
            let read = store.read_artifact(&stored).map_err(|error| error.kind());
            assert_eq!(read, Err(kernel::ArtifactErrorKind::MissingObject));
        }
        set_mode(&holder, 0o755);
        three
            .iter()
            .for_each(|directory| set_mode(directory, 0o755));

        let log = dir.path().join("log");
        let standard_error = crate::tests::StandardErrorIn::file(&log);
        let window = policy(Duration::from_secs(60));
        let coordinator = KernelOpenCoordinator::new();
        coordinator
            .open(root.clone(), window, CancellationToken::new())
            .await;
        let store = format!("{:?}", root.join("kernel.sqlite"));
        let line = standard_error.lines(1, &store).await.remove(0);
        drop(standard_error);
        // The commands of the line, read from it: each quoted path, with the words ahead of it and behind it.
        let parts: Vec<&str> = line.split('"').collect();
        for path in (1..parts.len() - 1).step_by(2) {
            let (ahead, behind) = (parts[path - 1], parts[path + 1]);
            let path = Path::new(parts[path]);
            if behind.starts_with(" has mode 0755 and must be 0700. Run `chmod 700` on it.") {
                set_mode(path, 0o700);
            }
            if ahead.ends_with("Each directory in ")
                && behind.starts_with(
                    " must be 0700 as well, and each file in those 0600; run `chmod 700` on each of the directories \
                     and `chmod 600` on each of the files.",
                )
            {
                for entry in std::fs::read_dir(path).unwrap() {
                    let directory = entry.unwrap().path();
                    set_mode(&directory, 0o700);
                    for entry in std::fs::read_dir(&directory).unwrap() {
                        set_mode(&entry.unwrap().path(), 0o600);
                    }
                }
            }
        }
        assert!(line.ends_with(" Then start the daemon again."), "{line}");
        let store = KernelStore::open(&root).unwrap();
        assert_eq!(store.read_artifact(&stored).unwrap(), payload);
    }

    /// Runs `open` on `root` and says whether it asked the record's refusal behind its mark of an unavailable store.
    /// The runtime has one thread for blocking work, and the test orders that thread's queue: a gate, the store's
    /// open, a hold, and behind them the question, if the open asks it. The hold stands until the test has looked,
    /// so an open that asks stands at that await with the store marked, and one that asks nothing ends in the poll
    /// that marks it.
    fn asks_the_record_behind_its_mark(root: &Path) -> bool {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .max_blocking_threads(1)
            .build()
            .unwrap();
        runtime.block_on(async {
            let coordinator = Arc::new(KernelOpenCoordinator::new());
            let (opener, root) = (Arc::clone(&coordinator), root.to_path_buf());
            let (window, cancel) = (policy(Duration::ZERO), CancellationToken::new());
            let (open_gate, gate) = std::sync::mpsc::channel::<()>();
            let gated = tokio::task::spawn_blocking(move || gate.recv());
            let (polled, first_poll) = tokio::sync::oneshot::channel();
            let task = tokio::spawn(async move {
                // Sent in the poll that puts the store's open on the blocking thread's queue.
                let _ = polled.send(());
                opener.open(root, window, cancel).await
            });
            first_poll.await.unwrap();
            let (release, held) = std::sync::mpsc::channel::<()>();
            let hold = tokio::task::spawn_blocking(move || held.recv());
            drop(open_gate);
            let unavailable = || coordinator.state() == KernelState::Unavailable;
            // An open that marked the store behind its question would stand here until the hold ends.
            let gives_up = Instant::now() + Duration::from_secs(10);
            while !(task.is_finished() || unavailable() || Instant::now() > gives_up) {
                tokio::task::yield_now().await;
            }
            let (ended, marked) = (task.is_finished(), unavailable());
            drop(release);
            task.await.unwrap();
            let _ = (gated.await, hold.await);
            assert!(
                ended || marked,
                "the open neither ended nor marked the store"
            );
            assert!(unavailable());
            marked && !ended
        })
    }

    /// The arm for an open that failed. A store that its record refuses reads unavailable ahead of the question that
    /// gives the line its two paths, so a route that asks during that read is answered `unavailable` and not
    /// `store_starting`. An open that failed in another class asks nothing: behind a held lease another process may
    /// be running the store, and here its record would name it; nor does a store file that is no store's ask. A mark
    /// behind the question, and a question behind a failure of another class, each fail here. An I/O failure behind the
    /// window is marked ahead of the looks that its line needs, too.
    #[test]
    fn a_refused_store_reads_unavailable_ahead_of_the_question_only_inconclusive_asks() {
        let damage = |root: &Path| {
            std::fs::write(root.join("acknowledged-commits"), [7; 32]).unwrap();
        };
        let refused = tempfile::tempdir().unwrap();
        drop(KernelStore::open(refused.path()).unwrap());
        damage(refused.path());
        assert!(kernel::store_refused_by_its_record(refused.path()).is_some());
        let opened = KernelStore::open(refused.path()).map(drop);
        assert_eq!(opened, Err(KernelError::Inconclusive));
        assert!(asks_the_record_behind_its_mark(refused.path()));

        let (held, _holder) = held_root();
        damage(held.path());
        assert!(!asks_the_record_behind_its_mark(held.path()));

        let foreign = tempfile::tempdir().unwrap();
        std::fs::write(foreign.path().join("kernel.sqlite"), [0x5a; 8192]).unwrap();
        let opened = KernelStore::open(foreign.path()).map(drop);
        assert_eq!(opened, Err(KernelError::Foreign));
        assert!(!asks_the_record_behind_its_mark(foreign.path()));

        let of_another_mode = tempfile::tempdir().unwrap();
        drop(KernelStore::open(of_another_mode.path()).unwrap());
        set_mode(&of_another_mode.path().join("artifacts"), 0o755);
        assert!(asks_the_record_behind_its_mark(of_another_mode.path()));
    }

    #[test]
    fn open_failure_kind_names_exactly_the_unsupported_errors() {
        // Only these errors map to Unsupported; every other KernelError variant
        // maps to Store, so a new variant is checked without being listed.
        let unsupported = [
            KernelError::EngineUnsupported,
            KernelError::Foreign,
            KernelError::Inconclusive,
            KernelError::Unread,
            KernelError::IdentityMismatch,
            KernelError::CorruptCanonicalRow,
        ];
        for error in KernelError::ALL {
            let expected = if unsupported.contains(error) {
                UnavailableKind::Unsupported
            } else {
                UnavailableKind::Store
            };
            assert_eq!(open_failure_kind(*error), expected, "{error:?}");
        }
        for error in unsupported {
            assert!(KernelError::ALL.contains(&error), "{error:?} not in ALL");
        }
    }

    #[test]
    fn an_open_tries_again_for_exactly_a_held_lease_a_failed_call_and_a_lock() {
        let may_pass = [
            KernelError::Held,
            KernelError::Io,
            KernelError::Busy,
            KernelError::Unread,
        ];
        for error in KernelError::ALL {
            assert_eq!(
                open_failure_may_pass(*error),
                may_pass.contains(error),
                "{error:?}"
            );
        }
    }

    #[test]
    fn an_unexpected_kernel_reports_unavailable_without_degrading_health() {
        let coordinator = KernelOpenCoordinator::new();
        coordinator.mark_unavailable(UnavailableKind::Unsupported);
        let block = coordinator.health_block().reported().0;
        assert_eq!(block.kernel_state, KernelState::Unavailable);
        assert!(coordinator.health_degrades(&block));

        coordinator.set_expected(false);
        let block = coordinator.health_block().reported().0;
        assert_eq!(block.kernel_state, KernelState::Unavailable);
        assert!(!coordinator.health_degrades(&block));
        assert!(coordinator.kernel_store().is_err());
    }

    fn state_of(outcome: PreparedOutcome) -> Value {
        let PreparedOutcome::Response(output) = outcome else {
            panic!("a read unit answers a kernel state");
        };
        let mut bytes = Vec::new();
        output.measure().unwrap().write_to(&mut bytes).unwrap();
        serde_json::from_slice::<Value>(&bytes).unwrap()["state"].clone()
    }

    fn store_unavailable() -> Value {
        json!({"kind": "unavailable", "reason": "store_unavailable"})
    }

    /// R4: a unit that panics answers `unavailable` with `store_unavailable`, as the bare helper's join error does,
    /// and not the internal error the query route answers.
    #[tokio::test]
    async fn a_read_unit_that_panics_answers_store_unavailable() {
        let runner = crate::transform_unit::DetachedRunner::default();
        let outcome = read_unit(&runner, |_| panic!("the read unit panics")).await;
        assert_eq!(state_of(outcome), store_unavailable());
    }

    /// A unit a closing route refuses never runs and answers `unavailable` with `store_unavailable`.
    #[tokio::test]
    async fn a_read_unit_a_closing_route_refuses_answers_store_unavailable() {
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        gate.close();
        let runner = crate::transform_unit::DetachedRunner {
            gate: Some(gate),
            ..Default::default()
        };
        let ran = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&ran);
        let outcome = read_unit(&runner, move |_| {
            flag.store(true, Ordering::SeqCst);
            state_only(KernelOutcome::Available)
        })
        .await;
        assert_eq!(state_of(outcome), store_unavailable());
        assert!(!ran.load(Ordering::SeqCst));
    }

    /// No read of a live request ends at a time bound it could reach: the unit's budget runs out an hour after the
    /// read starts, the horizon the lead adopted, and not earlier.
    #[tokio::test]
    async fn a_read_units_budget_runs_out_an_hour_after_the_read_starts() {
        let runner = crate::transform_unit::DetachedRunner::default();
        let started = std::time::Instant::now();
        let (deadline_tx, deadline) = std::sync::mpsc::channel();
        read_unit(&runner, move |budget| {
            deadline_tx.send(budget.deadline()).unwrap();
            state_only(KernelOutcome::Available)
        })
        .await;
        let deadline = deadline.recv().unwrap().expect("the budget has a deadline");
        assert!(
            deadline >= started + Duration::from_secs(59 * 60),
            "{:?}",
            deadline - started
        );
        assert!(
            deadline <= started + Duration::from_secs(61 * 60),
            "{:?}",
            deadline - started
        );
    }

    /// A request cancelled before its unit is submitted reads nothing: no unit runs.
    #[tokio::test]
    async fn a_read_cancelled_before_its_unit_runs_no_unit() {
        let runner = crate::transform_unit::DetachedRunner {
            cancel_before_step: true,
            ..Default::default()
        };
        let outcome = read_unit(&runner, |_| state_only(KernelOutcome::Available)).await;
        assert_eq!(
            state_of(outcome),
            json!({"kind": "unavailable", "reason": "store_busy"})
        );
        assert_eq!(runner.units.load(Ordering::SeqCst), 0);
    }

    /// A unit that starts behind its request's cancel reads the request's cancel signal at its start and runs no
    /// work, answering `store_busy`. The handler is left unpolled from the cancel until the unit has ended, so the
    /// handler's bridge has not raised the kernel's flag by then: a unit that asked that flag alone runs its work.
    #[tokio::test]
    async fn a_unit_started_after_its_request_is_cancelled_runs_no_work() {
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let runner = crate::transform_unit::DetachedRunner {
            gate: Some(Arc::clone(&gate)),
            ..Default::default()
        };
        let ran = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&ran);
        let mut handler = Box::pin(read_unit(&runner, move |_| {
            flag.store(true, Ordering::SeqCst);
            state_only(KernelOutcome::Available)
        }));
        tokio::select! {
            biased;
            _ = &mut handler => panic!("the unit answered before its gate opened"),
            () = tokio::task::yield_now() => {}
        }
        assert_eq!(runner.units.load(Ordering::SeqCst), 1);
        runner.cancel.cancel();
        gate.add_permits(1);
        // The unit owns the other handle to `ran` until it has run, with or without its work.
        tokio::time::timeout(Duration::from_secs(10), async {
            while Arc::strong_count(&ran) > 1 {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        })
        .await
        .expect("the unit runs once its gate opens");
        assert_eq!(
            state_of(handler.await),
            json!({"kind": "unavailable", "reason": "store_busy"})
        );
        assert!(!ran.load(Ordering::SeqCst));
    }

    /// The budget a unit reads with is raised when its request is cancelled, and when the handler's future is
    /// dropped with its request never cancelled, as a host drops a handler it aborts.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_read_units_budget_is_raised_by_a_cancel_and_by_the_handlers_drop() {
        for drop_handler in [false, true] {
            let runner = crate::transform_unit::DetachedRunner::default();
            let (started_tx, started) = tokio::sync::oneshot::channel();
            let (stopped_tx, stopped) = std::sync::mpsc::channel();
            let handler = read_unit(&runner, move |budget| {
                let _ = started_tx.send(());
                let waited = Instant::now();
                while !budget.is_exhausted() && waited.elapsed() < Duration::from_secs(10) {
                    std::thread::sleep(Duration::from_millis(1));
                }
                stopped_tx.send(budget.is_exhausted()).unwrap();
                state_only(KernelOutcome::Available)
            });
            let mut handler = Box::pin(handler);
            tokio::select! {
                _ = &mut handler => panic!("the unit answered before it was stopped"),
                started = started => started.unwrap(),
            }
            if drop_handler {
                drop(handler);
            } else {
                runner.cancel.cancel();
                handler.await;
            }
            let raised = tokio::task::spawn_blocking(move || stopped.recv().unwrap())
                .await
                .unwrap();
            assert!(
                raised,
                "drop_handler {drop_handler}: the unit's budget is raised"
            );
        }
    }
}

// Placed after the test module so the cited lines above keep their numbers.
/// Whether `id` is an id one of the daemon's own writers derives: an id
/// under one of the verifier's prefixes
/// ([`crate::attestation_verifier::attest::ID_PREFIXES`]), which the verifier
/// derives from `(model decision, oid)`, an id of the named-file recorder
/// ([`crate::named_files::is_reserved_id`]), an id of the block-order
/// marks ([`crate::block_order::is_reserved_id`]), an id of a host's
/// reference ([`reference::is_reserved_id`]), an id of a source
/// publication's evidence, of a capture job's anchor, of a captured file or
/// of a memory's classification, or an id a route derives for a row of its own: a
/// scope's under [`project::SCOPE_ID_PREFIX`] or a domain's under
/// [`commit::DOMAIN_OBJECT_PREFIX`], each made by the first commit that needs
/// it. `kernel.commit` and artifact ingest refuse a caller's row under one,
/// whether or not the id is held: it would occupy the writer's id for good.
#[allow(clippy::items_after_test_module)]
pub(crate) fn is_writer_reserved_id(id: &str) -> bool {
    crate::attestation_verifier::attest::ID_PREFIXES
        .iter()
        .any(|prefix| id.starts_with(prefix))
        || crate::named_files::is_reserved_id(id)
        || crate::block_order::is_reserved_id(id)
        || reference::is_reserved_id(id)
        || id.starts_with(crate::harness_sources::EVIDENCE_ID_PREFIX)
        || id.starts_with(crate::memory_capture::cite::ANCHOR_OBJECT_ID_PREFIX)
        || id.starts_with(crate::memory_reviewer::project_text::CAPTURE_OBJECT_ID_PREFIX)
        || id.starts_with(crate::CLASSIFICATION_ID_PREFIX)
        || id.starts_with(project::SCOPE_ID_PREFIX)
        || id.starts_with(commit::DOMAIN_OBJECT_PREFIX)
}

/// Whether `domain_id` is a domain whose records the daemon alone writes
/// and changes: the named-file recorder's, the block-order judging's, or
/// that of the hosts' references, which two operations of `kernel.commit`
/// of their own reach.
/// `kernel.commit` refuses a caller's row in one and a caller's change of
/// one of its rows, artifact ingest refuses an artifact that names one, and
/// the search projection publishes none of its rows.
pub(crate) fn is_daemon_record_domain(domain_id: &str) -> bool {
    [
        crate::named_files::DOMAIN_ID,
        crate::block_order::DOMAIN_ID,
        reference::DOMAIN_ID,
    ]
    .contains(&domain_id)
}
