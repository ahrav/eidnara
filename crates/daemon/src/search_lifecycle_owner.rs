//! The daemon's owner of the search projection lifecycle. One owner per data home holds the admission owner, the selection manager, and the running identity, and advances the durable lifecycle record one bounded slice at a time: a recorded rebuild or authorized recovery is built, selected, and completed across scheduled slices; a completed record is reopened and revalidated once and judged on its coverage after that; a disabled record admits nothing. Every slice first refreshes admission with what the daemon has actually opened: the selected family's own coverage once one is open, the unregistered observation before then, and no coverage at all for a selected family that refuses to be read. Readers pin the selected family through the owner and revalidate canonical authorization at use. An absent record with installed admission records is registered by the slice loop as a first build; a Current family whose files have held the text of an ended row for [`ENDED_TEXT_STANDS`] is rebuilt by it too; every other rebuild or recovery of a sound family starts from an explicit request, and a restart resumes the record it finds as recorded. A rebuild whose deadline passes, or whose recording the wall clock steps back past, before it stages a seed is renewed by the slice loop with a fresh allowance and deadline under a bounded backoff. A Current family catches up in the same slices: the construction hold outlives completion, so each slice applies the commits since the family's checkpoint under that hold and acknowledges them. A slice whose catch-up hold no longer extends, whose selected family is damaged, or whose running identity differs from the selected seed's in a rebuilt dimension reports the rebuild cause, and the slice loop records the replacement through the next registered consumer; the family serves within the freshness limit until the replacement is selected. A slice that finds the family at the tip also checks that its hold is of the running lease, so the first slice after a restart asks for the rebuild, and reclaims one bounded slice of the family's obsolete message rows. Embedding maintenance runs one supervisor at a time, rotated round-robin across the bound projects the daemon reports through a roster, each for a fixed tenure of slices; a slice that finds the tenure over or the roster changed hands the supervisor back to the loop, which joins it before the next slice starts the next one.

use std::collections::BTreeMap;
use std::num::{NonZeroU32, NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use host_runtime::local_embeddings::{LocalEmbeddingsComponent, LocalEmbeddingsStatus};
use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactDestination, CommitPageBounds, KernelStore, ProjectScope, SourceHoldAdmission,
    SourceHoldBinding, SourceHoldBounds, SourceHoldError, SourcePageBounds,
};
use retrieval::batch::{BatchBounds, VectorGeneration};
use retrieval::coverage::{CoverageBounds, CoverageReport};
use retrieval::dispatch::EpisodeGrant;
use retrieval::{PersistBounds, ProjectionError, ProjectionIdentity};
use tokio_util::sync::CancellationToken;

use crate::claim_sources::{
    ClaimMaterializer, ClaimProgress, ClaimSliceBounds, Expiring, MaterializationEnd,
    MaterializationReport,
};
use crate::coverage::ProjectionCoverage;
use crate::embedding_dispatch::{DispatchBounds, InputEnvelope, LaneIdentity};
use crate::embedding_supervisor::{DrainReport, Maintained, SliceBounds, Unresolved};
use crate::message_cleanup::{CleanupBounds, MessageCleanup};
use crate::panic_words::how_it_ended;
use crate::projection_admission::{
    AdmissionInputs, Closed, InputRefusal, ProjectionAdmission, Refresh, SelectedProjection,
};
use crate::projection_gates::{
    Denial, EntryPoint, Gate, InvalidationIdentity, ProjectionHook, RuntimeManifest,
};
use crate::projection_lifecycle::{
    Cause, ConsumerBinding, ControlState, DisabledIntent, IntentRefusal, LifecycleIntent,
    LifecycleRequest, MAX_RECORD_BYTES, ProjectionLifecycle, Recorded, Transition,
};
#[cfg(feature = "test-support")]
use crate::search_catchup::EpisodeEvent;
use crate::search_catchup::{
    Blocked, CatchUpConsumer, EpisodeBounds, EpisodeEnd, EpisodeReport, SearchCatchUp,
};
use crate::search_replacement::selection::disable::{DisableEvent, MaintenanceHandle, cleanup_end};
use crate::search_replacement::selection::recovery::{RecoveryFailure, RecoveryProgress};
use crate::search_replacement::selection::retirement::DISPOSITION_ROW_BYTES;
use crate::search_replacement::selection::{
    SearchReader, SearchSelection, damages_family, family_damage,
};
use crate::search_replacement::{BuildError, ReplacementSpec, RetirementBounds};
use crate::search_seed::SeedBounds;

/// The construction contract every occurrence tuple and lineage identifier follows; a revision rebuilds the projection.
pub const IDENTITY_CONTRACT_VERSION: &str = "search-projection-identity-v5";
/// The source policy that selects classes, representations, and spans; a revision rebuilds the projection.
pub const PROJECTION_POLICY_VERSION: &str = "source-policy.v1";
/// How far before the record's deadline a slice bounded by it must end, so a later wall-clock read of that deadline cannot land before the bound.
const DEADLINE_MARGIN_MS: u64 = 1_000;
/// The largest occurrence tuple the identity contract admits: seven identity fields of at most 512 bytes each, with their names, the class, revision, representation, and span framing.
const MAX_TUPLE_BYTES: u64 = 4096;
/// How long the scheduler waits after a slice that did not advance the record, so a blocked record is retried without spinning.
pub const SLICE_IDLE: Duration = Duration::from_secs(5);
/// How long a repeated report of one kind waits before its changed detail is printed again.
const REPORT_REPEAT_INTERVAL: Duration = Duration::from_secs(60);
/// How often a budgeted wait for the manager retries while a slice holds it.
const LOCK_POLL: Duration = Duration::from_millis(1);
/// The longest spacing between two renewal attempts of a rebuild that has not reached Current. The spacing doubles from `SLICE_IDLE` and reaches this cap at the eighth attempt; from then on a rebuild that keeps expiring for a persistent cause is attempted at most once per cap interval, and one whose cause clears is attempted again within it.
const RENEWAL_BACKOFF_CAP: Duration = Duration::from_secs(600);
/// How long the search files keep the text of a row that ended before the owner has them built anew: this long, or this many times what the last rebuild took with the embedding of its rows, whichever is longer. Rows that end one behind another share one rebuild, and rebuilds that succeed take about a tenth of the daemon's time at most.
pub const ENDED_TEXT_STANDS: (Duration, u32) = (Duration::from_secs(60 * 60), 10);

/// What the owner keeps of the family of one recorded attempt, to have it built anew behind the end of a row.
struct FamilyTime {
    /// The attempt and its deadline, which a renewal moves.
    attempt: (String, i64),
    /// What its rebuild took so far, by the process's own clock: its build, and behind it each time between two slices in which a row of the build got its vector. Rows that nobody embeds, as those of a project that is not open, cost none.
    took: Duration,
    /// The newest row of the build; `None` while it goes on.
    built: Option<i64>,
    /// The newest vector of a row of the build.
    vector: i64,
    /// Whether the manifest would refuse a rebuild, which queues every row at once.
    too_large: bool,
    seen: Instant,
    /// When a slice first found that it had taken up the end of a row.
    ended: Option<Instant>,
}

/// What a slice finds of a family that is built, by rowid: its newest row, its newest vector and the row of that one.
#[derive(Clone, Copy)]
struct Newest {
    row: i64,
    vector: i64,
    vector_row: i64,
}

impl FamilyTime {
    /// What is kept of the attempt of a record, begun at `now` where `kept` is of another or the record was renewed.
    fn of<'t>(
        kept: &'t mut Option<Self>,
        (attempt, deadline): (&str, i64),
        now: Instant,
    ) -> &'t mut Self {
        kept.take_if(|time| time.attempt.0 != attempt || time.attempt.1 != deadline);
        kept.get_or_insert_with(|| Self {
            attempt: (attempt.to_owned(), deadline),
            took: Duration::ZERO,
            built: Some(0),
            vector: 0,
            too_large: false,
            seen: now,
            ended: None,
        })
    }

    /// Takes up what a slice finds at `now`: `None` for a family that is being built.
    fn look(&mut self, now: Instant, found: Option<Newest>) {
        let embedded = (self.built.zip(found)).is_some_and(|(built, newest)| {
            newest.vector > self.vector && newest.vector_row <= built
        });
        if self.built.is_none() || embedded {
            self.took += now - self.seen;
        }
        self.built = match (self.built, found) {
            (_, None) => None,
            (None, Some(newest)) => Some(newest.row),
            (built, Some(_)) => built,
        };
        if let Some(newest) = found {
            self.vector = self.vector.max(newest.vector);
        }
        self.seen = now;
    }

    fn due(&self, now: Instant, (least, times): (Duration, u32)) -> bool {
        let stands = least.max(self.took.saturating_mul(times));
        !self.too_large && self.ended.is_some_and(|at| now - at >= stands)
    }
}

/// What one catch-up found and did.
struct CatchUp {
    /// The checkpoint of a family at the kernel tip that its consumer has acknowledged.
    acknowledged_tip: Option<i64>,
    /// The episode of a family that was not.
    report: Option<EpisodeReport>,
    /// The family ahead of that episode.
    coverage: CoverageReport,
}
/// Owner slices one project's supervisor runs before the next bound project takes over.
pub const MAINTENANCE_TENURE_SLICES: u32 = 4;
/// The consumer a registered projection reads the kernel through.
pub const REGISTERED_CONSUMER: &str = "search-projection";
/// Episodes a registration rebuild may consume before its record must be renewed.
const REGISTRATION_ALLOWANCE: u32 = 3;

/// One claim-source slice examines at most 64 decisions or one commit page of at most 64 commits, 65,536 rows, and 64 MiB of payload, and ends within `SLICE_IDLE`. The row and byte bounds admit any commit the daemon's own routes and producers write, so no ordinary commit blocks the runner as oversized. A page applies in batches of up to 64 items, fewer after a slice runs out of budget before completing one.
pub const CLAIM_SLICE_BOUNDS: ClaimSliceBounds = ClaimSliceBounds {
    decisions: NonZeroUsize::new(64).expect("nonzero"),
    decision_bytes: NonZeroU64::new(1024 * 1024).expect("nonzero"),
    commits: CommitPageBounds {
        max_commits: NonZeroUsize::new(64).expect("nonzero"),
        max_rows: NonZeroUsize::new(65_536).expect("nonzero"),
        max_payload_bytes: NonZeroU64::new(64 * 1024 * 1024).expect("nonzero"),
    },
    batch: NonZeroUsize::new(64).expect("nonzero"),
};
/// A slice that exhausted its budget before completing any decision or commit halves the next slice's batch, down to one item, so a store too slow for a whole batch within `SLICE_IDLE` still advances; a slice that advanced doubles it back toward `CLAIM_SLICE_BOUNDS.batch`.
fn next_claim_batch(batch: NonZeroUsize, report: &MaterializationReport) -> NonZeroUsize {
    let next = match report.end {
        MaterializationEnd::Exhausted if !report.advanced() => batch.get() / 2,
        _ if report.advanced() => batch.get().saturating_mul(2),
        _ => batch.get(),
    };
    NonZeroUsize::new(next.min(CLAIM_SLICE_BOUNDS.batch.get())).unwrap_or(NonZeroUsize::MIN)
}

/// One slice of message cleanup inspects at most four pages of 64 tombstones, each page in its own transaction.
const MESSAGE_CLEANUP_BOUNDS: CleanupBounds = CleanupBounds {
    page_rows: NonZeroUsize::new(64).expect("nonzero"),
    max_pages: NonZeroUsize::new(4).expect("nonzero"),
    max_reclaimed: NonZeroUsize::new(256).expect("nonzero"),
};

/// The daemon's own projection serves local reads, so maintenance judges eligibility for local egress; a remote destination would retire every non-normal row as provider-sensitive.
const MAINTENANCE_DESTINATION: ArtifactDestination = ArtifactDestination::Local;

const KERNEL_UNREADABLE: &str = "kernel_unreadable";

/// The bound projects maintenance rotates across, each under the project digest that orders the rotation, read at each slice so bindings take effect at the next one.
pub type ProjectRoster = Arc<dyn Fn() -> Vec<(String, ProjectScope)> + Send + Sync>;

/// Why a slice could not derive a projection identity or a bounded specification from the daemon's inputs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SpecRefusal {
    #[error("the local embeddings lane is not ready: {0}")]
    LaneNotReady(&'static str),
    #[error(transparent)]
    Inputs(#[from] InputRefusal),
    #[error("limit {0} is too small to bound a slice")]
    TooSmall(&'static str),
    #[error("limit {0} does not fit its bound")]
    LimitRange(&'static str),
    #[error("the kernel incarnation could not be read: {0}")]
    Kernel(String),
}

impl SpecRefusal {
    /// Status surfaces use these stable codes to identify refusal categories. Absent records yield `None`, which the gate reports as `no_manifest`.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            Self::LaneNotReady(_) => Some("lane_not_ready"),
            Self::Inputs(refusal) => refusal.code(),
            Self::TooSmall(_) | Self::LimitRange(_) => Some("limits_unbounded"),
            Self::Kernel(_) => Some(KERNEL_UNREADABLE),
        }
    }
}

/// Why `prepare` produced no identity: the records refused, or a manager with a running supervisor must be joined before it can be replaced.
enum Unprepared {
    Refused(SpecRefusal),
    Rotate(MaintenanceHandle),
}

/// What one scheduled slice found or did.
#[derive(Debug)]
pub enum SliceOutcome {
    /// Admission stays closed because the daemon cannot derive an identity or bounds.
    Closed(SpecRefusal),
    /// No lifecycle record and no selected family.
    Unregistered,
    /// The recorded operation advanced: a replacement was selected, or the record reached Current.
    Advanced(RecoveryProgress),
    /// The selected family is Current, revalidated, and at the kernel tip.
    Current,
    /// The selected family is Current and this slice applied commits toward the tip; `ReachedTarget` means it got there.
    CaughtUp(EpisodeReport),
    /// The record is disabled, a disable is reconciling, or the owner is shut down; only explicit recovery reopens a disabled record.
    Disabled,
    /// A supervisor must be joined before the slice can go on: its tenure ended, its project left the roster, or the family it maintained is being replaced. The loop stops it and runs the next slice without idling.
    RotateMaintenance(MaintenanceHandle),
    /// The record could not be trusted.
    Unavailable(String),
    /// The recorded operation did not advance in this slice; the record stays as it was.
    Blocked(String),
    /// The active record's renewal is due: it is renewable, and its deadline has passed or the wall clock stepped back past its recording. The records stay installed with no coverage, and the loop renews the record through [`SearchLifecycleOwner::renew_expired_rebuild`].
    Expired,
    /// The selected Current family needs a replacement for `Cause`: its catch-up hold cannot extend or is of an earlier lease, its database is damaged, or the running identity differs from the one it was built under; or the family is sound and its files have held the text of an ended row for as long as [`ENDED_TEXT_STANDS`] lets them. The loop records the rebuild after the slice releases the manager.
    Rebuild(Cause),
}

/// The selection manager and what holds it.
#[derive(Default)]
enum Managed {
    #[default]
    None,
    Selection(Box<SearchSelection>),
    /// A disable took the manager to reconcile across an await; slices and pins see nothing until it returns.
    Disabling,
    /// The owner shut down; nothing takes or rebuilds the manager again. A manager whose supervisor did not drain within the grace stays here so its task, reader, and native work remain owned.
    ShutDown(Option<Box<SearchSelection>>),
}

/// One owner per data home.
pub struct SearchLifecycleOwner {
    home: PathBuf,
    kernel: Arc<KernelStore>,
    local_embeddings: LocalEmbeddingsComponent,
    admission: ProjectionAdmission,
    managed: Mutex<Managed>,
    roster: ProjectRoster,
    /// Woken when a disable hands the manager back, so a shutdown that found the manager disabling can retry.
    disabled: tokio::sync::Notify,
    /// Woken when a request or renewal is recorded, so the slice loop's idle wait ends and the record is observed with its time still ahead of it; when a renewal finds a renewable record no longer due, so the next slice judges it at once; and when a request finds a supervisor running under records a reload replaced, or a renewal finds any supervisor running, so the next slice rotates or hands it back. A persisted disable also wakes it, so the next slice observes the disable.
    requested: tokio::sync::Notify,
    /// The project digest whose supervisor ran last, how many slices it has had, and the bounds it started under; `None` before the first tenure.
    /// The tenant, its slice count, the bounds its supervisor runs under, and the `B_recovery_ms` those bounds were derived from.
    tenure: Mutex<Option<(String, u32, SliceBounds, u64)>>,
    #[cfg(feature = "test-support")]
    drain_grace_override: Mutex<Option<Duration>>,
    #[cfg(feature = "test-support")]
    slice_tap: Mutex<Option<SliceTap>>,
    /// The drain grace the last readable manifest approved, kept for a stop whose records are gone.
    /// The `physical_drain_ms` last read from records that named the identity they were read under, with that identity.
    last_grace: Mutex<Option<(ProjectionIdentity, Duration)>>,
    /// Where the canonical-claim source runner stands; a restart begins its bootstrap again.
    claims: Mutex<ClaimProgress>,
    /// The approaches whose descriptors the claim-source runner retires behind their expiry.
    claims_expiring: Expiring,
    /// A restart rebuilds the family whatever stood here.
    family_time: Mutex<Option<FamilyTime>>,
    #[cfg(feature = "test-support")]
    ended_text_override: Mutex<Option<(Duration, u32)>>,
    /// The occurrence id message cleanup continues after; `None` starts a pass over the tombstones. The scan wraps, so a cursor kept across a replaced family skips rows for one pass at most.
    message_cleanup_cursor: Mutex<Option<String>>,
    /// Set by a test that drives the materializer itself; no slice runs while it holds.
    claims_paused: Arc<std::sync::atomic::AtomicBool>,
    /// The batch size of the next claim-source slice, at most `CLAIM_SLICE_BOUNDS.batch`.
    claim_batch: std::sync::atomic::AtomicUsize,
    /// `preparation_refused` preserves the last slice's [`SpecRefusal::code`] so status can report the refusal while the gate reports `no_manifest`.
    preparation_refused: Mutex<Option<&'static str>>,
    /// What the slices of this daemon process observed and recorded, for the status surface.
    progress: Mutex<ProjectionProgress>,
    /// Makes the directory sync after the next authorized recovery's record rename fail once, on every selection this owner creates.
    #[cfg(feature = "test-support")]
    /// `(armed, _)`: while armed, the directory sync after the next record rename in a recovery write fails once, on whichever selection this owner created.
    recovery_sync_failure: Arc<std::sync::atomic::AtomicBool>,
}

/// How far the selected family trails the kernel and what the slice loop did about it, since this daemon process started. The status surface reports it, so an operator or a test harness reads the projection's lag and its rebuild outcomes without parsing the log.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectionProgress {
    /// The commit the selected family had applied when the owner last observed it, in a slice or while recording a request or renewal; `None` until a selected family is observed, and again once an observation finds none it can read or a slice finds the record disabled, a disable reconciling, or the owner shut down.
    pub checkpoint: Option<i64>,
    /// First builds and rebuilds the slice loop recorded.
    pub rebuilds_recorded: u64,
    /// Builds that reached Current, whoever recorded them.
    pub rebuilds_completed: u64,
    /// Renewals of a rebuild whose deadline lapsed.
    pub rebuilds_renewed: u64,
    /// The reason the last slice gave for leaving the record or its Current family where it was, followed by the reason the last observation of the selected family failed when it did, or the refusal of the recording that slice asked for; `None` after a slice that advanced the record, found the family current or caught it up, or found the home unregistered or disabled, and from the time the loop writes the recording a slice asked for until the next slice ends. A slice that hands a supervisor back for joining leaves the earlier value when that supervisor drains, whatever its catch-up episode found, and reports the failed drain when it does not. The status reports it behind the claim-source slice's reason, through [`Self::blocked_text`].
    pub blocked: Option<String>,
    /// Why the last observation of the selected family failed; `None` after an observation that succeeded or expected no selected family, and after a slice that found the record disabled. Any other slice that ends before its observation keeps the value, as it keeps `checkpoint`.
    unobserved: Option<String>,
    /// The blocked end of the claim-source runner's last change page, or else of its last reconcile or scan page, as the log line `claim sources <reason>` names it; `None` once the last page of each kind ended otherwise, and after a slice of a paused runner. A slice that failed and lifecycle slices leave it alone.
    pub(crate) claim_sources: Option<String>,
    /// The attempt this process's slice loop last recorded or renewed, and when, on the monotonic clock.
    building: Option<(String, Instant)>,
}

impl ProjectionProgress {
    /// The status's `blocked`: the last claim-source slice's blocked end, ahead of [`Self::blocked`] where both stand, so
    /// a bound on the text's length cuts the lifecycle's reason before the claim sources'.
    pub fn blocked_text(&self) -> Option<String> {
        match (&self.claim_sources, &self.blocked) {
            (Some(claims), Some(lifecycle)) => Some(format!("claim sources {claims}; {lifecycle}")),
            (Some(claims), None) => Some(format!("claim sources {claims}")),
            (None, lifecycle) => lifecycle.clone(),
        }
    }
}

#[cfg(feature = "test-support")]
type SliceTap = Arc<dyn Fn(&SliceEvent) + Send + Sync>;

/// A point a slice passes that a test may observe or hold.
#[cfg(feature = "test-support")]
#[derive(Debug, Clone, Copy)]
pub enum SliceEvent {
    /// The slice is about to take the manager under this deadline, fixed before the wait.
    Waiting {
        deadline: Option<Instant>,
    },
    /// The records and identity are read and the manager synced; admission is not yet refreshed. Carries the slice budget's deadline.
    Prepared {
        deadline: Option<Instant>,
    },
    Episode(EpisodeEvent),
    /// Message cleanup moved its cursor behind a page, which may have reclaimed nothing, and has not admitted the next one. The page that ends a pass over the tombstones sends no event.
    MessageCleanupPage,
    /// A handed-back supervisor's drain begins under the grace given.
    Draining(Duration),
    /// The slice loop is cancelled and waits for the slice under way, which a test may still hold.
    Cancelled,
    /// The slice loop enters its idle wait, which a wake of the owner's `requested` signal ends early.
    Idle,
    /// A request has taken its entry clock reading and is about to wait for the manager.
    RequestEntered,
    /// An abandonment has read the Disabled record that authorizes it and the kernel's snapshot, and is about to release its consumer through the kernel.
    AbandonmentAuthorized,
}

/// Puts the manager a disable took back unless the owner shut down meanwhile, whether the disable finished or its future was dropped.
struct Restore<'a> {
    owner: &'a SearchLifecycleOwner,
    selection: Option<Box<SearchSelection>>,
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        let mut managed = self.owner.lock();
        if let (Managed::Disabling, Some(selection)) = (&*managed, self.selection.take()) {
            *managed = Managed::Selection(selection);
        }
        drop(managed);
        self.owner.disabled.notify_waiters();
    }
}

/// Why a shutdown did not release the manager.
#[derive(Debug, thiserror::Error)]
pub enum ShutdownUnresolved {
    #[error(transparent)]
    Drain(#[from] Unresolved),
    #[error("a disable was still reconciling after the grace period")]
    Disabling,
    #[error("a reader or request still held the manager after the grace period")]
    Held,
}

impl SearchLifecycleOwner {
    pub fn for_home(
        home: &Path,
        kernel: Arc<KernelStore>,
        local_embeddings: LocalEmbeddingsComponent,
    ) -> Self {
        Self {
            home: home.to_owned(),
            kernel,
            local_embeddings,
            admission: ProjectionAdmission::for_home(home),
            managed: Mutex::new(Managed::None),
            roster: Arc::new(Vec::new),
            tenure: Mutex::new(None),
            disabled: tokio::sync::Notify::new(),
            requested: tokio::sync::Notify::new(),
            #[cfg(feature = "test-support")]
            drain_grace_override: Mutex::new(None),
            #[cfg(feature = "test-support")]
            slice_tap: Mutex::new(None),
            last_grace: Mutex::new(None),
            claims: Mutex::new(ClaimProgress::default()),
            claims_expiring: Expiring::default(),
            family_time: Mutex::new(None),
            #[cfg(feature = "test-support")]
            ended_text_override: Mutex::new(None),
            message_cleanup_cursor: Mutex::new(None),
            claims_paused: Arc::default(),
            claim_batch: std::sync::atomic::AtomicUsize::new(CLAIM_SLICE_BOUNDS.batch.get()),
            preparation_refused: Mutex::new(None),
            progress: Mutex::new(ProjectionProgress::default()),
            #[cfg(feature = "test-support")]
            recovery_sync_failure: Arc::default(),
        }
    }

    /// Observes slice points and catch-up episode events on the slice thread, before the owner acts on them, so a test can hold a slice at a boundary.
    #[cfg(feature = "test-support")]
    pub fn tap_slice_events_for_test(&self, tap: impl Fn(&SliceEvent) + Send + Sync + 'static) {
        *self.slice_tap.lock().unwrap_or_else(|p| p.into_inner()) = Some(Arc::new(tap));
    }

    /// Ends the slice loop's idle wait as a recorded request does, so a test meets the next slice at once.
    #[cfg(feature = "test-support")]
    pub fn wake_slices_for_test(&self) {
        self.requested.notify_one();
    }

    /// The directory sync after the next authorized recovery's record rename fails once, leaving that record's durability unknown for a replay to reconcile.
    /// Arms one failure of the directory sync after the next record rename in a recovery write, leaving that record's durability unknown for a replay to reconcile.
    #[cfg(feature = "test-support")]
    pub fn fail_next_recovery_directory_sync_for_test(&self) {
        self.recovery_sync_failure
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// A new selection manager for `identity` under `bounds`, carrying this owner's test hooks.
    #[cfg(not(feature = "test-support"))]
    fn new_selection(
        &self,
        identity: ProjectionIdentity,
        bounds: CoverageBounds,
    ) -> SearchSelection {
        SearchSelection::new(&self.home, identity, bounds)
    }

    /// A new selection manager for `identity` under `bounds`, carrying this owner's test hooks: the barrier after a record rename moves an armed sync failure into the sync's own flag, once.
    #[cfg(feature = "test-support")]
    fn new_selection(
        &self,
        identity: ProjectionIdentity,
        bounds: CoverageBounds,
    ) -> SearchSelection {
        let armed = Arc::clone(&self.recovery_sync_failure);
        let fail = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = Arc::clone(&fail);
        SearchSelection::new(&self.home, identity, bounds)
            .with_recovery_write_barrier_for_test(move |event| {
                if event == crate::projection_lifecycle::WriteBarrier::AfterRename
                    && armed.swap(false, std::sync::atomic::Ordering::AcqRel)
                {
                    fail.store(true, std::sync::atomic::Ordering::Release);
                }
            })
            .with_recovery_directory_sync_failure_for_test(flag)
    }

    #[cfg(feature = "test-support")]
    fn tap(&self, event: SliceEvent) {
        let tap = self
            .slice_tap
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone();
        if let Some(tap) = tap {
            tap(&event);
        }
    }

    /// Replaces the manifest's drain grace so a test can observe an unresolved drain without a manifest that no retirement could admit.
    #[cfg(feature = "test-support")]
    pub fn set_drain_grace_for_test(&self, grace: Duration) {
        *self
            .drain_grace_override
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Some(grace);
    }

    /// Supplies the bound projects maintenance rotates across; without one, no supervisor starts.
    pub fn with_roster(mut self, roster: ProjectRoster) -> Self {
        self.roster = roster;
        self
    }

    /// The lane the daemon's families are built under; a query embedded by it lives in the same vector space as the stored rows.
    pub fn embeddings(&self) -> &LocalEmbeddingsComponent {
        &self.local_embeddings
    }

    pub fn admission(&self) -> &ProjectionAdmission {
        &self.admission
    }

    fn lock(&self) -> MutexGuard<'_, Managed> {
        self.managed.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Takes the manager within `budget`; a slice holds it across its whole work, so a reader waits only as long as its own budget allows.
    fn lock_within(&self, budget: &EvalBudget) -> Result<MutexGuard<'_, Managed>, BuildError> {
        loop {
            match self.try_lock(budget)? {
                Some(guard) => return Ok(guard),
                None => std::thread::sleep(LOCK_POLL),
            }
        }
    }

    /// `lock_within` for an async caller: the wait yields to the runtime instead of sleeping its worker.
    async fn lock_within_async(
        &self,
        budget: &EvalBudget,
    ) -> Result<MutexGuard<'_, Managed>, BuildError> {
        loop {
            // The attempt's result is dropped before the wait, so no guard is alive across the await and the future stays `Send`.
            if let Some(guard) = self.try_lock(budget)? {
                return Ok(guard);
            }
            tokio::time::sleep(LOCK_POLL).await;
        }
    }

    /// `lock_within_async` that takes a free manager at once whatever `budget` says, so a grace of nothing still releases an uncontended manager; a held one is waited for within `budget`.
    async fn lock_free_or_within_async(
        &self,
        budget: &EvalBudget,
    ) -> Result<MutexGuard<'_, Managed>, BuildError> {
        // The free attempt's guard is returned or dropped before the wait, so none is alive across the await.
        if let Some(guard) = self.try_lock_free() {
            return Ok(guard);
        }
        self.lock_within_async(budget).await
    }

    /// The manager if no one holds it, whatever any budget says.
    fn try_lock_free(&self) -> Option<MutexGuard<'_, Managed>> {
        match self.managed.try_lock() {
            Ok(guard) => Some(guard),
            Err(std::sync::TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
            Err(std::sync::TryLockError::WouldBlock) => None,
        }
    }

    /// One attempt at the manager: the guard, `None` while another holder has it and `budget` still allows waiting, or `Expired`.
    fn try_lock(&self, budget: &EvalBudget) -> Result<Option<MutexGuard<'_, Managed>>, BuildError> {
        // An operation whose budget is already over gets no manager even when it is free, so it cannot act past its deadline.
        if budget.is_exhausted() {
            return Err(BuildError::Expired);
        }
        match self.managed.try_lock() {
            Ok(guard) => Ok(Some(guard)),
            Err(std::sync::TryLockError::Poisoned(poisoned)) => Ok(Some(poisoned.into_inner())),
            Err(std::sync::TryLockError::WouldBlock) if budget.is_exhausted() => {
                Err(BuildError::Expired)
            }
            Err(std::sync::TryLockError::WouldBlock) => Ok(None),
        }
    }

    /// The identity the daemon runs with: the ready lane's model, tokenizer, dimension, and epoch; the manifest's limit protocol; and the kernel's incarnation. The manifest supplies only the protocol version, so its identity fields are still judged against this one.
    fn identity(
        &self,
        manifest: &RuntimeManifest,
        budget: &EvalBudget,
    ) -> Result<ProjectionIdentity, SpecRefusal> {
        let lane = match self.local_embeddings.status() {
            LocalEmbeddingsStatus::Ready(lane) => LaneIdentity::from(&lane),
            LocalEmbeddingsStatus::Idle | LocalEmbeddingsStatus::Starting => {
                return Err(SpecRefusal::LaneNotReady("starting"));
            }
            LocalEmbeddingsStatus::Disabled { .. } => {
                return Err(SpecRefusal::LaneNotReady("disabled"));
            }
            LocalEmbeddingsStatus::Failing { .. } => {
                return Err(SpecRefusal::LaneNotReady("failing"));
            }
        };
        let kernel_incarnation_id = self
            .kernel
            .database_incarnation_id_within_budget(budget)
            .map_err(|error| SpecRefusal::Kernel(error.to_string()))?;
        Ok(ProjectionIdentity {
            schema_version: retrieval::SCHEMA_VERSION,
            kernel_incarnation_id,
            projection_policy_version: PROJECTION_POLICY_VERSION.to_owned(),
            identity_contract_version: IDENTITY_CONTRACT_VERSION.to_owned(),
            limit_manifest_protocol_version: manifest.protocol_version.clone(),
            embedding_model: lane.embedding_model,
            tokenizer_fingerprint: lane.tokenizer_fingerprint,
            // The lexical analysis contract this build carries; the projection refuses any other.
            analysis_identity: retrieval::lexical::AnalysisIdentity::current()
                .as_str()
                .to_owned(),
            vector_dimension: lane
                .vector_dimension
                .ok_or(SpecRefusal::LimitRange("vector_dimension"))?,
            generation_epoch: lane.generation_epoch,
        })
    }

    /// Reads the records, derives the identity and coverage bounds, and syncs the manager to both. A refusal leaves no manager for another identity or other bounds behind, except one whose supervisor still runs: that manager is kept and its supervisor handed back for joining, so replacing it never detaches running work.
    fn prepare(
        &self,
        managed: &mut Managed,
        budget: &EvalBudget,
        slice_started: Instant,
    ) -> Result<(AdmissionInputs, ProjectionIdentity, EvalBudget), Unprepared> {
        let prepared = AdmissionInputs::read(&self.home)
            .map_err(SpecRefusal::from)
            .and_then(|inputs| {
                let slice = Duration::from_millis(
                    nonzero_u64(
                        "supervisor_slice_ms",
                        limit(inputs.manifest(), "supervisor_slice_ms")?,
                    )?
                    .get(),
                );
                // The bound runs from the slice's start, so time spent waiting for the manager is not granted again here, and it only shortens the deadline fixed before the manager was taken.
                let budget = budget.bounded_by(slice_started + slice);
                // A slice that both records are there for is the index's need of the model, and this is the one place of the daemon that names it. A home without the records never loads it, and a request that reads the identity finds the lane as it is.
                self.local_embeddings.require();
                let identity = self.identity(inputs.manifest(), &budget)?;
                let bounds = coverage_bounds(inputs.manifest())?;
                Ok((inputs, identity, bounds, budget))
            });
        let live = match &mut *managed {
            Managed::Selection(current) => current.maintenance(),
            _ => None,
        };
        *self
            .preparation_refused
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) =
            prepared.as_ref().err().and_then(SpecRefusal::code);
        let (inputs, identity, bounds, budget) = match prepared {
            Ok(prepared) => {
                self.remember_grace(&prepared.0, &prepared.1);
                prepared
            }
            Err(refusal) => {
                if let Some(handle) = live {
                    return Err(Unprepared::Rotate(handle));
                }
                *managed = Managed::None;
                return Err(Unprepared::Refused(refusal));
            }
        };
        if matches!(&*managed, Managed::Selection(current) if *current.identity() != identity || current.bounds() != bounds)
        {
            if let Some(handle) = live {
                return Err(Unprepared::Rotate(handle));
            }
            *managed = Managed::None;
        }
        if matches!(*managed, Managed::None) {
            *managed = Managed::Selection(Box::new(self.new_selection(identity.clone(), bounds)));
        }
        Ok((inputs, identity, budget))
    }

    fn close_refused(&self, refusal: SpecRefusal) -> SliceOutcome {
        self.close_gate(refusal.code());
        SliceOutcome::Closed(refusal)
    }

    fn close_gate(&self, code: Option<&'static str>) {
        *self
            .preparation_refused
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = code;
        let _ = self.admission.refresh(None);
    }

    /// Runs one bounded claim-source slice, or nothing while paused, so memories present before startup and every later decision change reach the search projection's source descriptors, less the rejected approaches that expired a day ago, whose descriptors it retires. The slice ends within `SLICE_IDLE` and within `budget`; publication runs with local-only egress and grants no search admission.
    ///
    /// # Errors
    ///
    /// Returns the kernel's error when a read or commit fails without a durable fact to reconcile against.
    pub fn run_claim_slice(
        &self,
        budget: &EvalBudget,
        now: i64,
    ) -> Result<Option<MaterializationReport>, kernel::KernelError> {
        let budget = budget.bounded_by(Instant::now() + SLICE_IDLE);
        let mut progress = self.claims.lock().unwrap_or_else(|p| p.into_inner());
        if self
            .claims_paused
            .load(std::sync::atomic::Ordering::Acquire)
        {
            return Ok(None);
        }
        let batch = NonZeroUsize::new(self.claim_batch.load(std::sync::atomic::Ordering::Relaxed))
            .unwrap_or(NonZeroUsize::MIN);
        let bounds = ClaimSliceBounds {
            batch,
            ..CLAIM_SLICE_BOUNDS
        };
        let report = ClaimMaterializer::new(&self.kernel, kernel::ProviderEgress::LocalOnly)
            .with_expiring(&self.claims_expiring)
            .run_slice(&mut progress, bounds, &budget, now)?;
        self.claim_batch.store(
            next_claim_batch(batch, &report).get(),
            std::sync::atomic::Ordering::Relaxed,
        );
        Ok(Some(report))
    }

    /// The first call permanently pauses the claim-source runner and attempts to release the claim consumer within `SLICE_IDLE`; a consumer behind the tip stays registered at shutdown.
    pub fn release_claim_sources(&self, now: i64) {
        let mut progress = self.claims.lock().unwrap_or_else(|p| p.into_inner());
        if self
            .claims_paused
            .swap(true, std::sync::atomic::Ordering::AcqRel)
        {
            return;
        }
        let budget = EvalBudget::new(Some(Instant::now() + SLICE_IDLE), Arc::default());
        let bounds = ClaimSliceBounds {
            batch: NonZeroUsize::new(self.claim_batch.load(std::sync::atomic::Ordering::Relaxed))
                .unwrap_or(NonZeroUsize::MIN),
            ..CLAIM_SLICE_BOUNDS
        };
        match ClaimMaterializer::new(&self.kernel, kernel::ProviderEgress::LocalOnly)
            .with_expiring(&self.claims_expiring)
            .release(&mut progress, bounds, &budget, now)
        {
            Ok(true) => {}
            Ok(false) if *progress == ClaimProgress::Unregistered => {}
            Ok(false) => reportln!(
                "daemon: claim sources stay registered: the consumer trails the tip at shutdown"
            ),
            Err(error) => reportln!("daemon: claim sources stay registered: {error}"),
        }
    }

    /// Shares `paused` as the claim-source runner's pause flag.
    pub fn with_claims_paused(mut self, paused: Arc<std::sync::atomic::AtomicBool>) -> Self {
        self.claims_paused = paused;
        self
    }

    /// Stops the claim-source runner once any slice in flight returns, so a test can drive the materializer itself.
    #[cfg(feature = "test-support")]
    pub fn pause_claim_sources(&self) {
        let _progress = self.claims.lock().unwrap_or_else(|p| p.into_inner());
        self.claims_paused
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// Where the claim-source runner stands.
    #[cfg(feature = "test-support")]
    pub fn claim_progress(&self) -> ClaimProgress {
        self.claims
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    /// Records the first build of an absent projection under the installed records, so a qualified installation registers and maintains its projection automatically. The attempt identity names the kernel incarnation; the slice loop calls this only while the record is absent.
    ///
    /// A record written with `Cause::Registration` is unreadable to a build that predates the cause, so rolling such a home back to an older binary requires removing the record.
    ///
    /// Missing, refused, or identity-mismatched records, a lane that is not ready, and limits that cannot bound the build refuse here and record nothing; admission stays closed with the refusal visible in the request's error.
    ///
    /// # Errors
    ///
    /// Returns the [`BuildError`] [`Self::request`] returns.
    pub fn register_projection(
        &self,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Recorded>, BuildError> {
        let inputs = AdmissionInputs::read(&self.home)
            .map_err(|_| IntentRefusal::Denied(Denial::NoManifest))?;
        let identity = self
            .identity(inputs.manifest(), budget)
            .map_err(|_| IntentRefusal::Denied(Denial::EvidenceIdentity))?;
        let attempt_id = format!("registration-{}", identity.kernel_incarnation_id);
        let request = bounded_rebuild(
            &inputs,
            identity,
            RebuildTarget {
                selected_generation: "unregistered".to_owned(),
                consumer_id: REGISTERED_CONSUMER.to_owned(),
                attempt_id,
                cause: Cause::Registration,
            },
            now,
        )?;
        self.request(&request, now, budget)
    }

    /// Records the replacement of the selected Current family for `cause`, sized as a registration is: the rebuild reads through the next registered consumer, names the Current seed as the generation it replaces, and takes its attempt identity from that consumer. A record that is no longer Current, including the Intent an earlier call recorded, records nothing.
    ///
    /// # Errors
    ///
    /// Returns the [`BuildError`] [`Self::request`] returns.
    pub fn request_rebuild(
        &self,
        cause: Cause,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Recorded>, BuildError> {
        let ControlState::Current(current) = ProjectionLifecycle::read_at(&self.home) else {
            return Ok(None);
        };
        self.rebuild_current(&current, cause, now, budget)
    }

    /// Records the replacement of `current`, the Current record the caller read, for `cause`, as [`Self::request_rebuild`] describes.
    fn rebuild_current(
        &self,
        current: &LifecycleIntent,
        cause: Cause,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Recorded>, BuildError> {
        let selected_generation = current
            .staged_seed_digest
            .clone()
            .ok_or(BuildError::Invalid("the Current record names no seed"))?;
        let inputs = AdmissionInputs::read(&self.home)
            .map_err(|_| IntentRefusal::Denied(Denial::NoManifest))?;
        let identity = self
            .identity(inputs.manifest(), budget)
            .map_err(|_| IntentRefusal::Denied(Denial::EvidenceIdentity))?;
        let consumer_id = next_consumer_id(&current.consumer.consumer_id);
        let request = bounded_rebuild(
            &inputs,
            identity,
            RebuildTarget {
                selected_generation,
                attempt_id: format!("rebuild-{consumer_id}"),
                consumer_id,
                cause,
            },
            now,
        )?;
        self.request(&request, now, budget)
    }

    /// Renews the active record when its renewal is due (see [`LifecycleIntent::renewal_due`]), for another attempt: the record keeps its attempt identity and consumer binding and takes an allowance of the same size with nothing consumed and a deadline one `B_recovery_ms` from now. Returns `None` for any other record. The records and lane are read and admission is refreshed on the selected family first, as a request does, so the renewal is admitted on the evidence a slice of the renewed record installs; a refused write installs the records with no coverage again, as a slice over the expired record does. A `B_recovery_ms` within `DEADLINE_MARGIN_MS` is refused before anything is installed, since no slice could start inside the renewed deadline. A record whose renewal is no longer due at the clock read just before the write, as when a clock-step lead decays during the waits, records nothing and leaves the records installed with no coverage for the next slice to judge.
    ///
    /// # Errors
    ///
    /// Returns a [`BuildError`] when the owner is disabled or shut down, the records or lane are unavailable, the record names another kernel incarnation, the manifest cannot bound the renewed attempt or leaves it no time past the start margin, an embedding supervisor is still running (the loop is woken so the next slice hands it back), admission is closed, or the lifecycle refuses the write.
    pub fn renew_expired_rebuild(
        &self,
        budget: &EvalBudget,
    ) -> Result<Option<LifecycleIntent>, BuildError> {
        let mut managed = self.lock_within(budget)?;
        // The admissions this call makes are judged as lifecycle work: a family that trails the kernel past the freshness limit is still caught up, rebuilt, and completed, while readers and maintenance on other threads stay refused.
        let _work = self.admission.gate().lifecycle_work();
        if matches!(*managed, Managed::Disabling | Managed::ShutDown(_)) {
            return Err(BuildError::Invalid("the owner is disabled or shut down"));
        }
        let ControlState::Intent(expired) = ProjectionLifecycle::read_at(&self.home) else {
            return Ok(None);
        };
        let now = crate::now_ms();
        if !expired.renewal_due(now) {
            // A renewable record that stopped being due, as when a clock-step lead decayed, wakes the loop to judge it now.
            if expired.renewable() {
                self.requested.notify_one();
            }
            return Ok(None);
        }
        let inputs = AdmissionInputs::read(&self.home)
            .map_err(|_| IntentRefusal::Denied(Denial::NoManifest))?;
        let identity = self
            .identity(inputs.manifest(), budget)
            .map_err(|_| IntentRefusal::Denied(Denial::EvidenceIdentity))?;
        if identity.kernel_incarnation_id != expired.kernel_incarnation_id {
            return Err(BuildError::Invalid(
                "the record names another kernel incarnation",
            ));
        }
        let bound = replacement_spec(
            inputs.manifest(),
            identity.clone(),
            expired.transition,
            expired.episodes.allowance,
            &expired.consumer.generation_id,
        )
        .and_then(|_| coverage_bounds(inputs.manifest()))
        .and_then(|_| limit(inputs.manifest(), expired.transition.duration_limit()));
        let bound = match bound {
            Ok(bound) => bound,
            // The refusal is the manifest's, so the gate closes as a slice's preparation would close it.
            Err(refusal) => {
                self.close_gate(refusal.code());
                return Err(BuildError::Invalid(
                    "manifest limits cannot bound the request",
                ));
            }
        };
        if bound <= DEADLINE_MARGIN_MS {
            return Err(BuildError::Invalid(
                "the renewed deadline leaves no time past the start margin",
            ));
        }
        // A slice hands a running supervisor back before it reports the record expired; a renewal that still finds one refuses and wakes the loop, so admission never renews while a supervisor takes grants.
        if let Managed::Selection(selection) = &mut *managed
            && selection.maintenance().is_some()
        {
            self.requested.notify_one();
            return Err(BuildError::Invalid(
                "an embedding supervisor is running; retry after the next slice hands it back",
            ));
        }
        let selection = match &*managed {
            Managed::Selection(selection) => Some(&**selection),
            _ => None,
        };
        if let Refresh::Closed(_) = self.refresh(&inputs, selection, &identity, budget) {
            return Err(BuildError::Invalid("admission is closed"));
        }
        // The record is stamped at a clock read after the waits above and after the lifecycle handle opens, so the renewed attempt gets its whole bound; a renewal the waits made no longer due records nothing.
        let renew = || -> Result<Option<LifecycleIntent>, BuildError> {
            let lifecycle = ProjectionLifecycle::open(&self.home)?;
            let now = crate::now_ms();
            if !expired.renewal_due(now) {
                // The record is active again; the gate stays as the expired slice left it until the next slice, which the loop is woken for, judges it.
                self.install_without_coverage(&inputs, &identity);
                self.requested.notify_one();
                return Ok(None);
            }
            Ok(Some(lifecycle.renew_expired(
                self.admission.gate(),
                &expired,
                now.saturating_add(i64::try_from(bound).unwrap_or(i64::MAX)),
                now,
            )?))
        };
        let renewed = renew()
            .inspect_err(|_| self.install_without_coverage(&inputs, &identity))?
            .inspect(|_| self.requested.notify_one());
        Ok(renewed)
    }

    /// Refuses when a supervisor still runs under an identity or coverage bounds other than `inputs` and `identity` yield: admission closes and the slice loop is woken to rotate the supervisor.
    fn refuse_stale_supervisor(
        &self,
        managed: &mut Managed,
        inputs: &AdmissionInputs,
        identity: &ProjectionIdentity,
    ) -> Result<(), BuildError> {
        if let Managed::Selection(selection) = managed
            && selection.maintenance().is_some()
            && (*selection.identity() != *identity
                || coverage_bounds(inputs.manifest()).ok() != Some(selection.bounds()))
        {
            self.close_gate(None);
            self.requested.notify_one();
            return Err(BuildError::Invalid(
                "maintenance runs under records a reload replaced; retry after the next slice rotates it",
            ));
        }
        Ok(())
    }

    /// Installs `inputs` with no coverage, so every hook is denied while a cleanup keeps the evidence the records approve.
    fn install_without_coverage(&self, inputs: &AdmissionInputs, identity: &ProjectionIdentity) {
        let _ = self.admission.refresh_with(
            inputs.clone(),
            SelectedProjection {
                identity,
                coverage: None,
            },
        );
    }

    /// The lifecycle record as the slice loop reads it, for the operator surface.
    pub fn lifecycle_record(&self) -> ControlState {
        ProjectionLifecycle::read_at(&self.home)
    }

    /// The progress this process observed, and the kernel tip read now, so the lag describes what a reader meets at this moment; the tip is `None` when the kernel cannot be read within `budget`. The tip read waits for a kernel reader, so an async caller runs this on the blocking pool.
    pub fn progress(&self, budget: &EvalBudget) -> (ProjectionProgress, Option<i64>) {
        let progress = self.lock_progress().clone();
        (progress, self.kernel.tip_within_budget(budget).ok())
    }

    fn lock_progress(&self) -> MutexGuard<'_, ProjectionProgress> {
        self.progress
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Keeps an observation of the selected family: the commit it had applied, or why it could not be read.
    fn observed(&self, checkpoint: Result<i64, String>) {
        let mut progress = self.lock_progress();
        match checkpoint {
            Ok(checkpoint) => {
                progress.checkpoint = Some(checkpoint);
                progress.unobserved = None;
            }
            Err(reason) => {
                progress.checkpoint = None;
                progress.unobserved = Some(reason);
            }
        }
    }

    /// Records that no selected family was observed and none was expected, so the status reports no checkpoint and no coverage failure.
    fn unobserved_by_design(&self) {
        let mut progress = self.lock_progress();
        progress.checkpoint = None;
        progress.unobserved = None;
    }

    /// Keeps what a slice's outcome says about the record for the status surface, and logs a build that reached Current, so a log reader sees each rebuild's end as well as its start. The logged time is monotonic and covers the attempt this process's slice loop recorded or renewed; any other completed attempt logs `unknown`.
    fn observe_outcome(&self, outcome: &SliceOutcome) {
        let completed = matches!(outcome, SliceOutcome::Advanced(RecoveryProgress::Current));
        let building = {
            let mut progress = self.lock_progress();
            progress.blocked = stalled(outcome).map(|(_, detail)| match &progress.unobserved {
                Some(reason) => format!("{detail}; coverage: {reason}"),
                None => detail,
            });
            if !completed {
                return;
            }
            progress.rebuilds_completed += 1;
            progress.building.take()
        };
        if let ControlState::Current(record) = self.lifecycle_record() {
            let elapsed = building
                .filter(|(attempt, _)| *attempt == record.attempt_id)
                .map_or_else(
                    || "unknown".to_owned(),
                    |(_, since)| since.elapsed().as_millis().to_string(),
                );
            reportln!(
                "daemon: search lifecycle rebuild completed: attempt={} consumer={} cause={:?} target={} elapsed_ms={elapsed}",
                record.attempt_id,
                record.consumer.consumer_id,
                record.cause,
                record
                    .recovery_target
                    .map_or_else(|| "none".to_owned(), |target| target.commit_seq.to_string()),
            );
        }
    }

    /// Counts a recording the slice loop wrote and starts the clock that attempt's completion is logged against.
    fn count_recording(&self, recording: Recording, attempt_id: &str) {
        let mut progress = self.lock_progress();
        match recording {
            Recording::Renewal => progress.rebuilds_renewed += 1,
            Recording::Registration | Recording::Rebuild(_) => progress.rebuilds_recorded += 1,
        }
        progress.building = Some((attempt_id.to_owned(), Instant::now()));
        // The slice's reason asked for this recording, so it no longer describes the record.
        progress.blocked = None;
    }

    /// Keeps the refusal of a recording the last slice asked for, so the status surface shows why no build started.
    fn refused_recording(&self, refusal: String) {
        self.lock_progress().blocked = Some(refusal);
    }

    /// Records an operator's rebuild of the Current family through the next registered consumer, under the bounds a slice's rebuild takes; `None` when the record is not Current.
    ///
    /// # Errors
    ///
    /// Returns the [`BuildError`] [`Self::request`] returns.
    pub fn request_operator_rebuild(
        &self,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Recorded>, BuildError> {
        match ProjectionLifecycle::read_at(&self.home) {
            // A retry after a lost answer finds the rebuild already recorded and reports it as a replay.
            ControlState::Intent(intent)
                if intent.transition == Transition::Rebuilding
                    && intent.cause == Cause::OperatorRequest =>
            {
                let _synced = ProjectionLifecycle::open(&self.home)?;
                Ok(Some(Recorded {
                    intent,
                    replayed: true,
                }))
            }
            ControlState::Current(current) => {
                self.rebuild_current(&current, Cause::OperatorRequest, now, budget)
            }
            _ => Ok(None),
        }
    }

    /// Records an authorized recovery under `authorization_ref`, using the current selection and the manifest's recovery bounds; `None` when the record is not Disabled. Recovery reads through the consumer registered by an unfinished construction, or otherwise through the consumer after the disabled consumer. Starting recovery requires explicit authorization through this entry point.
    ///
    /// # Errors
    ///
    /// Returns [`IntentRefusal::InvalidAuthorization`] for a malformed reference, and otherwise the [`BuildError`] [`Self::request`] returns.
    pub fn request_authorized_recovery(
        &self,
        authorization_ref: &str,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Recorded>, BuildError> {
        if !retrieval::dispatch::valid_authorization_ref(authorization_ref) {
            return Err(IntentRefusal::InvalidAuthorization.into());
        }
        let disabled = match ProjectionLifecycle::read_at(&self.home) {
            ControlState::Disabled(disabled) => disabled,
            // A retry after a lost answer finds this authorization's recovery already recorded and reports it as a replay.
            ControlState::Intent(intent)
                if intent.transition == Transition::AuthorizedRecovery
                    && intent.authorization_ref.as_deref() == Some(authorization_ref) =>
            {
                if self
                    .admission
                    .gate()
                    .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
                    .is_err_and(|denial| denial == Denial::RecoveryRequired)
                {
                    self.request(&intent.replay_request(), now, budget)?;
                }
                return Ok(Some(Recorded {
                    intent,
                    replayed: true,
                }));
            }
            _ => return Ok(None),
        };
        let selected_generation =
            match host_runtime::generation::GenerationStore::open(Some(&self.home))?
                .read_search_current()?
            {
                host_runtime::generation::CurrentProfile::Current(digest) => digest,
                _ => "unregistered".to_owned(),
            };
        let inputs = AdmissionInputs::read(&self.home)
            .map_err(|_| IntentRefusal::Denied(Denial::NoManifest))?;
        let identity = self
            .identity(inputs.manifest(), budget)
            .map_err(|_| IntentRefusal::Denied(Denial::EvidenceIdentity))?;
        let (consumer_id, attempt_id) = match disabled.handoff.as_deref() {
            // Recovery must read through the unfinished construction's registered consumer; `disabled.recorded_at` distinguishes the recovery attempt from the construction attempt.
            Some(handoff)
                if handoff.staged_seed_digest.as_deref() != Some(selected_generation.as_str())
                    && self
                        .kernel
                        .outbox_consumer_checkpoint_within_budget(
                            budget,
                            &handoff.consumer.consumer_id,
                        )?
                        .is_some() =>
            {
                let consumer_id = handoff.consumer.consumer_id.clone();
                let attempt_id = format!("recovery-{consumer_id}-{}", disabled.recorded_at);
                (consumer_id, attempt_id)
            }
            handoff => {
                let consumer_id =
                    next_consumer_id(handoff.map_or(REGISTERED_CONSUMER, |handoff| {
                        handoff.consumer.consumer_id.as_str()
                    }));
                let attempt_id = format!("recovery-{consumer_id}");
                (consumer_id, attempt_id)
            }
        };
        let mut request = bounded_request(
            &inputs,
            identity,
            Transition::AuthorizedRecovery,
            RebuildTarget {
                selected_generation,
                attempt_id,
                consumer_id,
                cause: Cause::DisabledRecovery,
            },
            now,
        )?;
        request.authorization_ref = Some(authorization_ref.to_owned());
        // An authorized recovery records its intent through the selection rather than as a returned record.
        self.request(&request, now, budget)?;
        match ProjectionLifecycle::read_at(&self.home) {
            ControlState::Intent(intent) if intent.attempt_id == request.attempt_id => {
                Ok(Some(Recorded {
                    intent,
                    replayed: false,
                }))
            }
            _ => Err(BuildError::Invalid(
                "the authorized recovery was not recorded",
            )),
        }
    }

    /// Explicit operator abandonment releases the Disabled record's consumer through the kernel's audited `ConsumerAbandonment`, recording `operator_id` and `reason` and returning [`Abandoned`], which says whether the disable's cleanup is still the caller's to run. Eligibility requires the disable to have released the local family, recorded its prefix, and left deregistration pending; only the kernel release of a consumer behind its tip remains. A retry replays the same kernel commit. An eligible record with an already-absent consumer needs no other commit. Ineligible records return `None`. The manager lock spans the record read through the kernel release and the mark, ordering a recovery intent recorded under the manager before or after the abandonment. After release, the consumer's absence refuses recovery until the record is marked deregistered, by the disable's cleanup inside its envelope and without that cleanup from `DEADLINE_MARGIN_MS` ahead of the envelope's end.
    ///
    /// # Errors
    ///
    /// Returns [`BuildError::Invalid`] if `operator_id` or `reason` is empty after trimming or exceeds 512 bytes, and, with nothing released, if the record has no cleanup envelope, which a repeated disable gives it. Returns [`BuildError::Expired`] if acquiring the manager exhausts `budget`. Propagates the kernel's abandonment refusal. Returns [`BuildError::Mutation`] with [`ProjectionError::IdentityMismatch`], and nothing released, if the record names another kernel. An error can also follow the release and leave the record unmarked; a retry goes on from there, unless it finds the consumer registered again, which it refuses. A kernel restored between the call's first and last reading is refused as well, and a retry reads it anew.
    pub fn abandon_disabled_consumer(
        &self,
        operator_id: &str,
        reason: &str,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Abandoned>, BuildError> {
        if [operator_id, reason]
            .iter()
            .any(|field| field.trim().is_empty() || field.len() > ABANDONMENT_FIELD_BYTES)
        {
            return Err(BuildError::Invalid(
                "operator_id and reason must be nonempty and at most 512 bytes",
            ));
        }
        let _managed = self.lock_within(budget)?;
        let ControlState::Disabled(disabled) = ProjectionLifecycle::read_at(&self.home) else {
            return Ok(None);
        };
        let (Some(handoff), Some(_), false) = (
            disabled.handoff.as_deref(),
            disabled.through,
            disabled.deregistered,
        ) else {
            return Ok(None);
        };
        // Only the envelope's presence is asked ahead of the release; the time it leaves is read behind it.
        if disabled.episodes.is_none() {
            return Err(BuildError::Invalid("missing cleanup envelope"));
        }
        // Opening syncs the directory, so the record that authorizes the release is durable ahead of it. A disable in flight does not hold the manager and may have changed the record since.
        let lifecycle = ProjectionLifecycle::open(&self.home)?;
        if lifecycle.read() != ControlState::Disabled(disabled.clone()) {
            return Err(IntentRefusal::Disabled.into());
        }
        let consumer = handoff.consumer.consumer_id.clone();
        // As the disable's cleanup does, another kernel than the record's is refused ahead of any write to it: its consumer can have the same name. The release, and the reading that the mark rests on, are refused in another history than this snapshot's.
        let snapshot = || {
            self.kernel
                .capture_consumer_tip_within_budget(budget, &consumer)
        };
        let ahead = snapshot()?;
        if ahead.database_incarnation_id != handoff.kernel_incarnation_id {
            return Err(ProjectionError::IdentityMismatch.into());
        }
        let history = ahead.target.incarnation;
        #[cfg(feature = "test-support")]
        self.tap(SliceEvent::AbandonmentAuthorized);
        if ahead.consumer_checkpoint.is_some() {
            self.kernel.commit_within_budget(
                budget,
                kernel::CommitIntent {
                    producer: "search-operator".to_owned(),
                    operation_key: format!("abandon-{consumer}"),
                    request_digest: abandonment_digest(&consumer, operator_id, reason),
                    actor: "operator".to_owned(),
                    cause: "operator consumer abandonment".to_owned(),
                },
                |envelope| {
                    self.kernel.require_incarnation(history)?;
                    envelope.abandon_outbox_consumer(
                        &consumer,
                        kernel::ConsumerAbandonment {
                            operator_id: operator_id.to_owned(),
                            reason: reason.to_owned(),
                            abandoned_at: now,
                            barrier_id: None,
                        },
                    )?;
                    Ok(String::new())
                },
            )?;
        }
        let behind = snapshot()?;
        if behind.target.incarnation != history {
            return Err(ProjectionError::IdentityMismatch.into());
        }
        // A consumer registered again behind its abandonment is not released by the replay of that commit.
        if behind.consumer_checkpoint.is_some() {
            return Err(BuildError::Invalid(
                "abandoned consumer is registered again",
            ));
        }
        // The disable's cleanup runs only while more than DEADLINE_MARGIN_MS of its envelope remains; from there on this call marks the record itself. The envelope is read behind the release, whose wait can use it up.
        let cleanup_follows = match cleanup_end(&disabled) {
            Ok(end) => end > Instant::now() + Duration::from_millis(DEADLINE_MARGIN_MS),
            Err(BuildError::Expired) => false,
            Err(error) => return Err(error),
        };
        if cleanup_follows {
            return Ok(Some(Abandoned {
                consumer_id: consumer,
                settled: None,
            }));
        }
        let mut settled = disabled.clone();
        settled.deregistered = true;
        lifecycle.update_disabled(&disabled, &settled)?;
        Ok(Some(Abandoned {
            consumer_id: consumer,
            settled: Some(settled),
        }))
    }

    /// Refreshes admission from the records and the daemon's current observation, then advances the lifecycle record one step. The slice ends within the manifest's `supervisor_slice_ms`, within `budget`, and, for an active record, within that record's own deadline.
    pub fn run_slice(&self, budget: &EvalBudget) -> SliceOutcome {
        // The manifest's slice bound runs from here, across the wait for the manager and the slice's work, and within the caller's budget; a cancelled slice returns rather than outliving its caller's cancellation. The bound is read before the manager is held, so a held manager cannot delay reading it.
        let slice_started = Instant::now();
        // A zero bound is not applied here: preparation refuses it, and that refusal needs the manager.
        let slice = AdmissionInputs::read(&self.home)
            .ok()
            .and_then(|inputs| limit(inputs.manifest(), "supervisor_slice_ms").ok())
            .filter(|slice_ms| *slice_ms > 0)
            .map_or(SLICE_IDLE, Duration::from_millis);
        let wait = budget.bounded_by(slice_started + slice);
        #[cfg(feature = "test-support")]
        self.tap(SliceEvent::Waiting {
            deadline: wait.deadline(),
        });
        let mut managed = match self.lock_within(&wait) {
            Ok(managed) => managed,
            Err(_) => return SliceOutcome::Blocked("the manager is held".to_owned()),
        };
        // The admissions this call makes are judged as lifecycle work: a family that trails the kernel past the freshness limit is still caught up, rebuilt, and completed, while readers and maintenance on other threads stay refused.
        let _work = self.admission.gate().lifecycle_work();
        if matches!(*managed, Managed::Disabling | Managed::ShutDown(_)) {
            self.unobserved_by_design();
            return SliceOutcome::Disabled;
        }
        let (inputs, identity, budget) = match self.prepare(&mut managed, &wait, slice_started) {
            Ok(prepared) => prepared,
            Err(Unprepared::Rotate(handle)) => {
                let _ = self.admission.refresh(None);
                return SliceOutcome::RotateMaintenance(handle);
            }
            Err(Unprepared::Refused(refusal)) => return self.close_refused(refusal),
        };
        #[cfg(feature = "test-support")]
        self.tap(SliceEvent::Prepared {
            deadline: budget.deadline(),
        });
        let Managed::Selection(selection) = &mut *managed else {
            self.unobserved_by_design();
            return SliceOutcome::Disabled;
        };
        // `ProjectionLifecycle::open` syncs and locks the lifecycle directory; a probe that decides only whether to write must not.
        let control = ProjectionLifecycle::read_at(&self.home);
        let blocked = |closed: Closed| SliceOutcome::Blocked(closed.to_string());
        let (intent, completed) = match control {
            ControlState::Absent => {
                return match self.refresh(&inputs, Some(selection), &identity, &budget) {
                    Refresh::Installed(_) => SliceOutcome::Unregistered,
                    Refresh::Closed(closed) => blocked(closed),
                };
            }
            ControlState::Disabled(_) => {
                let refreshed = self.refresh(&inputs, Some(selection), &identity, &budget);
                // A disabled record serves no family, so the status reports no checkpoint whether or not the refresh read the kernel.
                self.unobserved_by_design();
                return match refreshed {
                    Refresh::Installed(_) => SliceOutcome::Disabled,
                    Refresh::Closed(closed) => blocked(closed),
                };
            }
            ControlState::Unavailable(reason) => {
                let _ = self.admission.refresh(None);
                return SliceOutcome::Unavailable(reason);
            }
            ControlState::Intent(intent) => (intent, false),
            ControlState::Current(intent) => (intent, true),
        };
        if !completed {
            let mut kept = self.family_time.lock().unwrap_or_else(|p| p.into_inner());
            let attempt = (&intent.attempt_id[..], intent.episodes.deadline);
            FamilyTime::of(&mut kept, attempt, slice_started).look(slice_started, None);
        }
        // Work on an active record ends within the record's own deadline and starts only outside the margin before it; a completed record is revalidated under the slice's bound alone. A record whose deadline has passed, or whose renewal is due, is observed under nothing, but the records stay installed with no coverage so a cleanup keeps its evidence while every hook is denied; the loop renews a record whose renewal is due, and any other expired record waits for the operator.
        let now = crate::now_ms();
        let renewal_due = !completed && intent.renewal_due(now);
        let deadline_at = (!completed).then(|| {
            let until = u64::try_from(intent.episodes.deadline.saturating_sub(now)).unwrap_or(0);
            Instant::now() + Duration::from_millis(until)
        });
        let budget = match deadline_at {
            Some(at) if renewal_due || at <= Instant::now() => {
                self.install_without_coverage(&inputs, &identity);
                if !renewal_due {
                    return SliceOutcome::Blocked("the record's deadline has passed".to_owned());
                }
                // A supervisor still running is handed back first, so the renewal that follows refreshes admission with no supervisor taking grants before the renewed record is durable.
                return match selection.maintenance() {
                    Some(handle) => SliceOutcome::RotateMaintenance(handle),
                    None => SliceOutcome::Expired,
                };
            }
            Some(at) => budget.bounded_by(at),
            None => budget,
        };
        let spec = match replacement_spec(
            inputs.manifest(),
            identity.clone(),
            intent.transition,
            intent.episodes.allowance,
            &intent.consumer.generation_id,
        ) {
            Ok(spec) => spec,
            Err(refusal) => return self.close_refused(refusal),
        };
        // An active record's own duration is charged against the transition's bound, as recovery charges it; a record a reloaded bound no longer fits is refused by every slice, so the records are installed with no coverage, as for an expired record: ordinary hooks are denied while a cleanup keeps its evidence.
        if !completed && let Err(denial) = duration_within_bound(inputs.manifest(), &intent) {
            self.install_without_coverage(&inputs, &identity);
            return SliceOutcome::Blocked(denial.to_string());
        }
        // A supervisor whose bounds the manifest no longer yields is handed back before the gate renews on that manifest: renewal would cancel its grant and at once issue the next one, under which its loop would run a slice on the old bounds until the rotation reached it. The next slice, with no supervisor, installs the manifest and starts one under its bounds.
        if completed
            && selection.holds_operation(&intent)
            && let Some(live) = selection.maintenance()
            && self.tenure_outdated(inputs.manifest(), &spec)
        {
            return SliceOutcome::RotateMaintenance(live);
        }
        // Hooks are judged on this slice's observation before the record decides anything, so an expired or blocked record cannot leave the previous slice's evidence installed.
        if let Refresh::Closed(closed) = self.refresh(&inputs, Some(selection), &identity, &budget)
        {
            return blocked(closed);
        }
        if completed && selection.holds_operation(&intent) {
            // The family was reopened and revalidated when this owner first held it; a later slice judges it on its coverage and kernel without reopening it.
            return match selection.check_selected(&self.kernel, self.admission.gate(), &budget) {
                Ok(()) => {
                    self.settle_current(selection, &inputs, &spec, &intent, &identity, &budget)
                }
                Err(error) => refused(selection, &error, &identity),
            };
        }
        // Measured again here: the refresh above may have waited, and the margin is from the deadline, not from the read.
        let budget = match deadline_at {
            Some(at) => match at.checked_sub(Duration::from_millis(DEADLINE_MARGIN_MS)) {
                Some(start_by) if start_by > Instant::now() => budget.bounded_by(start_by),
                _ => return SliceOutcome::Blocked("the record's deadline has passed".to_owned()),
            },
            None => budget,
        };
        if let Some(handle) = selection.maintenance() {
            return SliceOutcome::RotateMaintenance(handle);
        }
        let progress = selection.recover_slice(
            &self.kernel,
            self.admission.gate(),
            &spec,
            &budget,
            &mut |_| {},
        );
        match progress {
            Ok(progress) => {
                // The family the slice opened or selected is what later hooks are judged against.
                let _ = self.refresh(&inputs, Some(selection), &identity, &budget);
                if !(completed && progress == RecoveryProgress::Current) {
                    return SliceOutcome::Advanced(progress);
                }
                self.settle_current(selection, &inputs, &spec, &intent, &identity, &budget)
            }
            Err(RecoveryFailure::Build(mut failure)) => {
                // Cleanup runs under the same budget; a deferred cleanup keeps its owner's locks until the next slice retries.
                let cleanup = failure.cleanup(&budget).err();
                SliceOutcome::Blocked(with_followup(&failure.error, "cleanup", cleanup))
            }
            Err(RecoveryFailure::Selection(failure)) => SliceOutcome::Blocked(with_followup(
                &failure.error,
                "reconcile",
                failure.reconcile(selection, &budget).err(),
            )),
            Err(RecoveryFailure::Blocked(error)) if completed => {
                refused(selection, &error, &identity)
            }
            Err(RecoveryFailure::Blocked(error)) => SliceOutcome::Blocked(error.to_string()),
        }
    }

    /// Reports a Current family: `Current` at the kernel tip under a hold of the running lease, `CaughtUp` after one catch-up episode toward the tip with admission refreshed on the family the episode moved, `RotateMaintenance` when the tenant's supervisor must be joined first, or `Rebuild` where its hold is lost or an ended text has stood for its time. Maintenance is reconciled whether or not the episode advanced, so a family whose hold is dead still rotates; a maintenance start that fails after an episode ran leaves that episode's report in place. At the tip, message cleanup runs last, so a cleanup that waits out the slice's budget costs maintenance nothing.
    fn settle_current(
        &self,
        selection: &mut SearchSelection,
        inputs: &AdmissionInputs,
        spec: &ReplacementSpec,
        intent: &LifecycleIntent,
        identity: &ProjectionIdentity,
        budget: &EvalBudget,
    ) -> SliceOutcome {
        // A catch-up that is refused ahead of the hold's extension does not say that the hold is of an earlier lease, and at the tip none asks.
        let of_earlier_lease = !selection.hold_is_of_lease(self.kernel.lease_epoch());
        let caught_up = self.catch_up(
            selection,
            spec,
            &intent.consumer.consumer_id,
            identity,
            budget,
        );
        let ended_text_due =
            self.ended_text_due(selection, intent, spec, caught_up.as_ref().ok(), budget);
        let (acknowledged_tip, report) = match caught_up {
            Ok(caught_up) => (caught_up.acknowledged_tip, caught_up.report),
            Err(_) if of_earlier_lease || ended_text_due => (None, None),
            Err(error) => return SliceOutcome::Blocked(error.to_string()),
        };
        if report.is_some() {
            let _ = self.refresh(inputs, Some(selection), identity, budget);
        }
        let hold_lost = of_earlier_lease
            || report
                .as_ref()
                .is_some_and(|report| catch_up_hold_lost(&report.end));
        let outcome = match self.maintain(selection, inputs.manifest(), spec, budget) {
            Ok(Some(handle)) => SliceOutcome::RotateMaintenance(handle),
            // Maintenance is attempted again next slice; the replacement it would maintain is recorded now.
            Ok(None) | Err(_) if hold_lost => SliceOutcome::Rebuild(Cause::CatchUpHoldLost),
            Ok(None) | Err(_) if ended_text_due => SliceOutcome::Rebuild(Cause::EndedText),
            Ok(None) => report.map_or(SliceOutcome::Current, SliceOutcome::CaughtUp),
            // The episode's progress decides the loop's next step; maintenance is attempted again next slice.
            Err(error) => report.map_or_else(
                || SliceOutcome::Blocked(error.to_string()),
                SliceOutcome::CaughtUp,
            ),
        };
        if let Some(checkpoint) = acknowledged_tip {
            self.clean_messages(selection, checkpoint, budget);
        }
        outcome
    }

    /// Whether the family that `current` selected has held the text of an ended row for as long as [`ENDED_TEXT_STANDS`] lets it. A tombstone tells of one, and so does a deletion that stops the catch-up; a later slice's message cleanup can take the tombstone, and the text stays in a freed page, and in the seed where the row stood when that was built, so the first sight of one counts for as long as the family is selected. A catch-up that failed tells nothing new. A family with more rows to embed than the manifest lets wait at once is never due: its rebuild would be refused, and it serves as it stands.
    fn ended_text_due(
        &self,
        selection: &SearchSelection,
        current: &LifecycleIntent,
        spec: &ReplacementSpec,
        caught_up: Option<&CatchUp>,
        budget: &EvalBudget,
    ) -> bool {
        let stands = ENDED_TEXT_STANDS;
        #[cfg(feature = "test-support")]
        let stands = (self.ended_text_override.lock())
            .unwrap_or_else(|p| p.into_inner())
            .unwrap_or(stands);
        let newest = (selection.selected_projection().zip(budget.deadline())).and_then(
            |(projection, deadline)| {
                let sql = "SELECT (SELECT ifnull(max(rowid),0) FROM occurrences),
                                  ifnull(max(v.rowid),0),
                                  ifnull((SELECT o.rowid FROM occurrences o WHERE o.occurrence_id=v.occurrence_id),0)
                           FROM (SELECT rowid,occurrence_id FROM occurrence_vectors ORDER BY rowid DESC LIMIT 1) v";
                let newest = projection.read_within(deadline, |conn| {
                    Ok(conn.query_row(sql, [], |row| {
                        let (row, vector, vector_row) = (row.get(0)?, row.get(1)?, row.get(2)?);
                        Ok(Newest {
                            row,
                            vector,
                            vector_row,
                        })
                    })?)
                });
                newest.ok()
            },
        );
        let now = Instant::now();
        let mut kept = self.family_time.lock().unwrap_or_else(|p| p.into_inner());
        let attempt = (&current.attempt_id[..], current.episodes.deadline);
        let time = FamilyTime::of(&mut kept, attempt, now);
        if newest.is_some() {
            time.look(now, newest);
        }
        if let Some(CatchUp {
            report, coverage, ..
        }) = caught_up
        {
            let deletion = report.as_ref().is_some_and(|report| {
                let end = &report.end;
                matches!(
                    end,
                    EpisodeEnd::Blocked(Blocked::DeletionUnpropagated { .. })
                )
            });
            if deletion || coverage.classes.iter().any(|class| class.tombstoned > 0) {
                time.ended.get_or_insert(now);
            }
            let dense: usize = (coverage.classes.iter())
                .map(|class| class.dense_required)
                .sum();
            time.too_large = dense > spec.episode.batch.max_pending.get();
        }
        time.due(now, stands)
    }

    /// Sets how long the text of ended rows stands in the search files before the owner has them built anew.
    #[cfg(feature = "test-support")]
    pub fn set_ended_text_stands_for_test(&self, stands: (Duration, u32)) {
        *(self.ended_text_override.lock()).unwrap_or_else(|p| p.into_inner()) = Some(stands);
    }

    /// What the rebuild of the selected family has taken so far.
    #[cfg(feature = "test-support")]
    pub fn rebuild_took_for_test(&self) -> Option<Duration> {
        let kept = self.family_time.lock().unwrap_or_else(|p| p.into_inner());
        kept.as_ref().map(|time| time.took)
    }

    /// Runs one bounded slice of message cleanup over the selected family, whose checkpoint `acknowledged_through` the family's consumer has acknowledged. The budget ends the waits and is asked ahead of each page's read and write; a page whose transaction is open runs to its commit. The slice reports nothing: a denied hook, an ended budget, or a refused read leaves the rows to a later slice, and an error that shows damage quarantines the family, so the next slice reports its corruption.
    fn clean_messages(
        &self,
        selection: &SearchSelection,
        acknowledged_through: i64,
        budget: &EvalBudget,
    ) {
        let Some(projection) = selection.selected_projection() else {
            return;
        };
        let mut cursor = self
            .message_cleanup_cursor
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        let mut cleanup = MessageCleanup::new(
            &projection,
            selection.identity().kernel_incarnation_id.clone(),
            acknowledged_through,
        )
        .resuming(cursor.take());
        #[cfg(feature = "test-support")]
        {
            cleanup = cleanup.with_after_page_for_test(|| self.tap(SliceEvent::MessageCleanupPage));
        }
        let cleaned = cleanup.run_slice(self.admission.gate(), MESSAGE_CLEANUP_BOUNDS, budget);
        *cursor = cleanup.cursor().map(str::to_owned);
        if let Err(error) = cleaned.map_err(BuildError::from)
            && let Some(kind) = family_damage(&error)
        {
            projection.enter_quarantine(kind, &error);
        }
    }

    /// Applies the commits since the selected family's checkpoint under the hold that checkpoint names, one episode toward the tip, and acknowledges them. Returns the selected checkpoint when it is at the kernel tip and the consumer has acknowledged it, and otherwise the episode's report, with the coverage read ahead of either; an unacknowledged prefix runs the episode, whose reconciliation acknowledges it. The hold binding is the running lease, so a family built in an earlier incarnation reports its dead hold as a blocked episode. At the tip no episode asks for the hold, and one that is refused earlier does not reach it, so `settle_current` also judges the hold by the lease it was captured under.
    fn catch_up(
        &self,
        selection: &SearchSelection,
        spec: &ReplacementSpec,
        consumer_id: &str,
        identity: &ProjectionIdentity,
        budget: &EvalBudget,
    ) -> Result<CatchUp, BuildError> {
        let coverage = selection.observe_selected(budget)?;
        let checkpoint = coverage.checkpoint.clone();
        let local = checkpoint.checkpoint_commit_seq;
        if local >= self.kernel.tip_within_budget(budget)?
            && self
                .kernel
                .outbox_consumer_checkpoint_within_budget(budget, consumer_id)?
                .is_some_and(|acknowledged| acknowledged >= local)
        {
            return Ok(CatchUp {
                acknowledged_tip: Some(local),
                report: None,
                coverage,
            });
        }
        let reader = selection.pin(&self.kernel, self.admission.gate(), budget)?;
        let grants = self.admission.gate().admit_all(
            &[
                ProjectionHook::EmbeddingBootstrap,
                ProjectionHook::GitDurableRows,
            ],
            EntryPoint::Dispatch,
        )?;
        let expected = InvalidationIdentity::from(identity);
        for grant in &grants {
            self.admission
                .gate()
                .check_limits(grant, &expected, &spec.catchup_page_charges())?;
        }
        let consumer = CatchUpConsumer {
            binding: SourceHoldBinding {
                consumer_id: reader.consumer().consumer_id.clone(),
                lease_epoch: self.kernel.lease_epoch(),
                source_policy_version: identity.projection_policy_version.clone(),
            },
            hold_id: checkpoint.hold_id,
            kernel_incarnation_id: identity.kernel_incarnation_id.clone(),
            generation_id: Some(reader.consumer().generation_id.clone()),
        };
        // The caller's cancellation reaches the linked budget directly; the callback cancels only `episode`, leaving the caller's `budget` unmodified.
        let episode = budget.linked();
        let report = SearchCatchUp::new(&self.kernel, reader.projection())
            .with_budget(episode.clone())
            .run_episode(&consumer, &spec.episode, crate::now_ms(), &mut |event| {
                #[cfg(feature = "test-support")]
                self.tap(SliceEvent::Episode(event));
                #[cfg(not(feature = "test-support"))]
                let _ = event;
                if grants.iter().any(|grant| grant.invalidated.is_cancelled()) {
                    episode.cancel();
                }
            })?;
        Ok(CatchUp {
            acknowledged_tip: None,
            report: Some(report),
            coverage,
        })
    }

    /// Keeps one supervisor maintaining the selected family for the current tenant. A running tenant within its tenure and still on the roster is left alone; one past its tenure or off the roster, whose episode grant has expired, or whose bounds the manifest no longer yields is handed back for joining; with none running, the next roster project in sorted order after the last tenant starts through [`SearchSelection::start_maintenance`], which admits and charges it. No roster means no maintenance.
    fn maintain(
        &self,
        selection: &mut SearchSelection,
        manifest: &RuntimeManifest,
        spec: &ReplacementSpec,
        budget: &EvalBudget,
    ) -> Result<Option<MaintenanceHandle>, BuildError> {
        let roster: BTreeMap<String, ProjectScope> = (self.roster)().into_iter().collect();
        let mut tenure = self.tenure.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(live) = selection.maintenance() {
            let Some((tenant, slices, started, _)) = tenure.as_mut() else {
                return Ok(Some(live));
            };
            *slices += 1;
            // A lone project keeps its supervisor; rotating it would only pay a restart. An expired episode grant restarts its supervisor regardless of roster membership; bounds the manifest no longer yields hand it back before the gate renews, in `run_slice`.
            let over = *slices >= MAINTENANCE_TENURE_SLICES && roster.len() > 1;
            let expired = crate::now_ms() >= started.dispatch.grant.deadline;
            let bound = roster.get(tenant.as_str()) == Some(&*live.scope);
            return Ok((over || expired || !bound).then_some(live));
        }
        let last = tenure.as_ref().map(|(tenant, _, _, _)| tenant.as_str());
        let Some((next, scope)) = last
            .and_then(|last| {
                roster
                    .range::<str, _>((std::ops::Bound::Excluded(last), std::ops::Bound::Unbounded))
                    .next()
            })
            .or_else(|| roster.iter().next())
        else {
            return Ok(None);
        };
        let reader = selection.pin(&self.kernel, self.admission.gate(), budget)?;
        let bounds = maintenance_bounds(manifest, spec).map_err(|refusal| {
            BuildError::Invalid(match refusal {
                SpecRefusal::TooSmall(_) => "manifest limits cannot bound maintenance",
                _ => "maintenance bounds",
            })
        })?;
        selection.start_maintenance(
            Maintained {
                gate: Arc::clone(self.admission.gate()),
                kernel: Arc::clone(&self.kernel),
                projection: Arc::clone(reader.projection()),
                local_embeddings: Arc::new(self.local_embeddings.clone()),
                project: scope.clone(),
                destination: MAINTENANCE_DESTINATION,
            },
            bounds,
            Arc::new(crate::now_ms),
            tokio::sync::mpsc::unbounded_channel().0,
            budget,
        )?;
        let recovery_ms = limit(manifest, "B_recovery_ms")
            .map_err(|_| BuildError::Invalid("manifest limits cannot bound maintenance"))?;
        *tenure = Some((next.clone(), 0, bounds, recovery_ms));
        Ok(None)
    }

    /// Whether the manifest no longer yields the bounds the live supervisor started under. The grant's deadline is an instant derived from `B_recovery_ms` at the start, so that limit is compared on its own.
    fn tenure_outdated(&self, manifest: &RuntimeManifest, spec: &ReplacementSpec) -> bool {
        let tenure = self.tenure.lock().unwrap_or_else(|p| p.into_inner());
        tenure.as_ref().is_some_and(|(_, _, started, recovery_ms)| {
            !maintenance_bounds(manifest, spec).is_ok_and(|fresh| {
                without_grant_deadline(fresh) == without_grant_deadline(*started)
            }) || limit(manifest, "B_recovery_ms").ok() != Some(*recovery_ms)
        })
    }

    /// Keeps the records' `physical_drain_ms` for a stop whose records are gone or disagree by then. Records that do not both name `identity`, as during a partial reload, are not an approved grace and leave the last one in place.
    fn remember_grace(&self, inputs: &AdmissionInputs, identity: &ProjectionIdentity) {
        if !inputs.applies_to(identity) {
            return;
        }
        if let Ok(grace) = limit(inputs.manifest(), "physical_drain_ms") {
            *self.last_grace.lock().unwrap_or_else(|p| p.into_inner()) =
                Some((identity.clone(), Duration::from_millis(grace)));
        }
    }

    /// The drain grace maintenance stops are given: the records' `physical_drain_ms` when they still name the identity the last approved grace was read under, otherwise that last approved grace, or one slice when none was ever read.
    fn drain_grace(&self) -> Duration {
        #[cfg(feature = "test-support")]
        if let Some(grace) = *self
            .drain_grace_override
            .lock()
            .unwrap_or_else(|p| p.into_inner())
        {
            return grace;
        }
        let remembered = self
            .last_grace
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone();
        if let (Ok(inputs), Some((identity, _))) = (AdmissionInputs::read(&self.home), &remembered)
        {
            self.remember_grace(&inputs, identity);
        }
        self.last_grace
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .as_ref()
            .map_or(SLICE_IDLE, |(_, grace)| *grace)
    }

    /// Joins the supervisor a slice handed back. A resolved drain frees the slot for the next tenant; an unresolved one leaves the supervisor owned by its task and reported.
    pub async fn stop_maintenance(
        &self,
        handle: &MaintenanceHandle,
    ) -> Result<DrainReport, Unresolved> {
        let grace = self.drain_grace();
        #[cfg(feature = "test-support")]
        self.tap(SliceEvent::Draining(grace));
        handle.stop(grace).await
    }

    /// The supervisor still running on the selected family, if any.
    pub fn maintenance(&self) -> Option<MaintenanceHandle> {
        match &mut *self.lock() {
            Managed::Selection(selection) | Managed::ShutDown(Some(selection)) => {
                selection.maintenance()
            }
            _ => None,
        }
    }

    /// Refreshes admission from the records the slice read and the selected family's coverage, with no coverage when that family cannot be read, or from the unregistered observation at `tip` when no family is selected. Coverage is read outside gate admission so a denial does not block the next observation.
    fn refresh(
        &self,
        inputs: &AdmissionInputs,
        selection: Option<&SearchSelection>,
        identity: &ProjectionIdentity,
        budget: &EvalBudget,
    ) -> Refresh {
        // The tip is read at the observation, so a slice that just committed to the kernel is judged against the tip it moved.
        let tip = match self.kernel.tip_within_budget(budget) {
            Ok(tip) => tip,
            Err(_) => {
                *self
                    .preparation_refused
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(KERNEL_UNREADABLE);
                self.admission.gate().close();
                return Refresh::Closed(Closed::NoProjection);
            }
        };
        // Admission treats an absent selection, an identity mismatch, or a quarantined selected family as unregistered, allowing bootstrap rebuilds for the requested identity.
        let coverage = match selection {
            Some(selection)
                if selection.has_selected()
                    && !selection.selected_quarantined()
                    && *selection.identity() == *identity
                    && !selection.selected_over_another_kernel(&self.kernel, budget) =>
            {
                let observed = selection.observe_selected(budget);
                self.observed(
                    observed
                        .as_ref()
                        .map(|report| report.checkpoint.checkpoint_commit_seq)
                        .map_err(ToString::to_string),
                );
                observed
                    .ok()
                    .map(|report| ProjectionCoverage::unjudged(report, tip))
            }
            _ => {
                // No family is observed here by design: the home is unregistered, or its selection is quarantined, under another identity, or over another kernel, and the slice names that cause itself.
                self.unobserved_by_design();
                Some(ProjectionCoverage::unregistered(identity, tip))
            }
        };
        self.admission.refresh_with(
            inputs.clone(),
            SelectedProjection {
                identity,
                coverage: coverage.as_ref(),
            },
        )
    }

    /// Records a rebuild request, or begins an authorized recovery, without running a slice. A request naming another kernel incarnation, one made while the admission records or the lane are unavailable, or one the installed manifest's limits cannot bound, is refused before anything is recorded.
    ///
    /// # Errors
    ///
    /// Returns the lifecycle's refusal or the selection's build error.
    pub fn request(
        &self,
        request: &LifecycleRequest,
        now: i64,
        budget: &EvalBudget,
    ) -> Result<Option<Recorded>, BuildError> {
        // A slice holds the manager across its whole work, so the wait for it is the request's own budget, like everything after it.
        let entered = Instant::now();
        #[cfg(feature = "test-support")]
        self.tap(SliceEvent::RequestEntered);
        let mut managed = self.lock_within(budget)?;
        // The admissions this call makes are judged as lifecycle work: a family that trails the kernel past the freshness limit is still caught up, rebuilt, and completed, while readers and maintenance on other threads stay refused.
        let _work = self.admission.gate().lifecycle_work();
        // The records and lane are read now rather than trusted from the evidence an earlier slice installed; unavailable ones close the gate and refuse the request.
        let inputs = match AdmissionInputs::read(&self.home) {
            Ok(inputs) => inputs,
            Err(refusal) => {
                self.close_gate(SpecRefusal::from(refusal).code());
                return Err(IntentRefusal::Denied(Denial::NoManifest).into());
            }
        };
        let identity = match self.identity(inputs.manifest(), budget) {
            Ok(identity) => identity,
            Err(refusal) => {
                self.close_gate(refusal.code());
                return Err(IntentRefusal::Denied(Denial::EvidenceIdentity).into());
            }
        };
        // What a slice prepares under is checked first: a manifest with no slice bound or no coverage bounds would leave the recorded request to slices that all refuse it. That refusal is the manifest's, and closes the gate as a slice's would, since the earlier grants belong to a manifest that is gone.
        let slice_bound = limit(inputs.manifest(), "supervisor_slice_ms")
            .and_then(|slice_ms| nonzero_u64("supervisor_slice_ms", slice_ms));
        if let Err(refusal) = slice_bound.and_then(|_| coverage_bounds(inputs.manifest())) {
            self.close_gate(refusal.code());
            return Err(BuildError::Invalid(
                "manifest limits cannot bound the request",
            ));
        }
        // A supervisor still running under the identity or bounds a reload replaced is not re-admitted under the new records: admission closes, the slice loop is woken to rotate it, and the request is refused until then.
        self.refuse_stale_supervisor(&mut managed, &inputs, &identity)?;
        // The records just read are installed before the request's own sizing is judged, so a refused request still leaves the gate on the current records rather than on the evidence the last slice installed or, before the first slice, on its initial closed state; a reload that changed them cancels the earlier grants here.
        let selection = match &*managed {
            Managed::Selection(selection) => Some(&**selection),
            _ => None,
        };
        if let Refresh::Closed(closed) = self.refresh(&inputs, selection, &identity, budget) {
            return Err(BuildError::Invalid(match closed {
                Closed::ShutDown => "the owner is shut down",
                _ => "admission is closed",
            }));
        }
        // Whether the manifest still bounds the operation already recorded, as its next slice would check. A replacement that fits the reduced limits may replace what no longer does; a request that does not fit either, or one refused for another reason, leaves the gate as that slice would: closed over an operation the manifest cannot bound, and on the records with no coverage over an active record past its duration bound, so a cleanup keeps its envelope.
        let recorded = ProjectionLifecycle::read_at(&self.home);
        let spec_refusal = |current: &LifecycleIntent| {
            replacement_spec(
                inputs.manifest(),
                identity.clone(),
                current.transition,
                current.episodes.allowance,
                &current.consumer.generation_id,
            )
            .err()
        };
        let current_fit = match &recorded {
            ControlState::Intent(current) if let Some(refusal) = spec_refusal(current) => {
                RecordFit::Unbounded(refusal.code())
            }
            // An active record's duration is charged as its slices charge it; a completed record's construction is history.
            ControlState::Intent(current)
                if duration_within_bound(inputs.manifest(), current).is_err() =>
            {
                RecordFit::OverDuration
            }
            ControlState::Current(current) if let Some(refusal) = spec_refusal(current) => {
                RecordFit::Unbounded(refusal.code())
            }
            // An unreadable record is what the next slice closes admission on.
            ControlState::Unavailable(_) => RecordFit::Unbounded(None),
            _ => RecordFit::Fits,
        };
        let leave_gate_as_a_slice_would = || match current_fit {
            RecordFit::Fits => {}
            RecordFit::OverDuration => {
                self.install_without_coverage(&inputs, &identity);
            }
            RecordFit::Unbounded(code) => {
                self.close_gate(code);
            }
        };
        // Judged after the records are installed, so a request for another kernel still leaves the gate on the current records rather than on the evidence a reload replaced; over a recorded operation those records cannot bound, the gate the last slice closed stays closed.
        if self.kernel.database_incarnation_id_within_budget(budget)?
            != request.kernel_incarnation_id
        {
            leave_gate_as_a_slice_would();
            return Err(BuildError::Invalid(
                "the request names another kernel incarnation",
            ));
        }
        // A replay of the recorded intent reconciles that record's durability rather than recording anything new, so its time left is not judged here.
        let replay =
            matches!(&recorded, ControlState::Intent(existing) if existing.is_replay_of(request));
        // The replacement bounds depend on this request's allowance and generation, so their refusal is the request's alone.
        if replacement_spec(
            inputs.manifest(),
            identity.clone(),
            request.transition,
            request.allowance,
            &request.consumer.generation_id,
        )
        .is_err()
        {
            leave_gate_as_a_slice_would();
            return Err(BuildError::Invalid(
                "manifest limits cannot bound the request",
            ));
        }
        // The time left is judged, and the record stamped, at the clock as it stands after the waits above, not the caller's reading before them: a wait for a held manager can spend most of a short deadline.
        let now =
            now.saturating_add(i64::try_from(entered.elapsed().as_millis()).unwrap_or(i64::MAX));
        // A request with no time past the start margin would be recorded only for every slice to refuse it inside the margin until it expires.
        let duration = u64::try_from(request.deadline.saturating_sub(now)).unwrap_or(0);
        let bound = limit(inputs.manifest(), request.transition.duration_limit())
            .map_err(|_| BuildError::Invalid("manifest limits cannot bound the request"))?;
        if duration <= DEADLINE_MARGIN_MS && !replay {
            leave_gate_as_a_slice_would();
            return Err(BuildError::Invalid(
                "the request's deadline leaves no time past the start margin",
            ));
        }
        if duration > bound {
            leave_gate_as_a_slice_would();
            return Err(BuildError::Invalid(
                "the request's deadline lies past its transition's bound",
            ));
        }
        let recorded = match request.transition {
            Transition::Rebuilding => {
                let lifecycle = ProjectionLifecycle::open(&self.home)?;
                Some(lifecycle.record_at(
                    self.admission.gate(),
                    request,
                    now,
                    EntryPoint::Explicit,
                )?)
            }
            Transition::AuthorizedRecovery => {
                let Managed::Selection(selection) = &mut *managed else {
                    return Err(BuildError::Invalid(
                        "no slice has run under the current identity",
                    ));
                };
                selection.begin_authorized_recovery(
                    &self.kernel,
                    self.admission.gate(),
                    request,
                    budget,
                )?;
                None
            }
        };
        // The slice loop's idle wait ends now, so the record is not first seen after an idle period has spent its time.
        self.requested.notify_one();
        Ok(recorded)
    }

    /// The search admission a status surface reports, judged as a reader's pin judges it: the gate's hook admission and, while no slice holds the manager, the selected family's limits. The gate reads its durable stop record as every admission does. Records the last slice refused to read report their [`InputRefusal::code`].
    ///
    /// # Errors
    ///
    /// Returns the [`Denial::code`] of the refusal.
    pub fn admission_state(&self) -> Result<(), &'static str> {
        let gate = self.admission.gate();
        let selected = self.try_lock_free().and_then(|managed| match &*managed {
            Managed::Selection(selection) => Some(selection.admit_selected_hooks(gate)),
            _ => None,
        });
        let verdict = match selected {
            Some(admitted) => admitted.map_err(|error| refusal_code(&error).unwrap_or("no_family")),
            None => gate
                .admit(ProjectionHook::EmbeddingBootstrap, EntryPoint::Reload)
                .map(|_| ())
                .map_err(|denial| denial.code()),
        };
        verdict.map_err(|code| self.named_refusal(code))
    }

    /// `false` when no family is selected, so [`Self::pin`] would refuse; `true` when one is, or when a slice or another reader has the manager and the answer is not known. It reads memory alone and never waits, so an async caller may ask; it admits nothing.
    pub fn may_hold_family(&self) -> bool {
        self.try_lock_free().is_none_or(
            |managed| matches!(&*managed, Managed::Selection(selection) if selection.has_selected()),
        )
    }

    pub fn pin_refusal(&self, error: &BuildError) -> &'static str {
        refusal_code(error)
            .map(|code| self.named_refusal(code))
            .or_else(|| self.admission_state().err())
            .unwrap_or("family_refused")
    }

    /// A recorded refusal code preserves the specific cause behind `no_manifest`.
    fn named_refusal(&self, code: &'static str) -> &'static str {
        match code {
            "no_manifest" => self
                .preparation_refused
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .unwrap_or(code),
            code => code,
        }
    }

    /// Pins the selected family for one reader. Freshness is judged on the coverage the last slice observed, so a reader can trail the kernel by the commits that arrived since that slice on top of `catchup_lag_commits`; the next slice observes the family again.
    ///
    /// # Errors
    ///
    /// Returns the selection's error, including unavailability when no family is selected or no slice has run.
    pub fn pin(&self, budget: &EvalBudget) -> Result<SearchReader, BuildError> {
        let managed = self.lock_within(budget)?;
        let Managed::Selection(selection) = &*managed else {
            return Err(BuildError::Invalid("search unavailable; no slice has run"));
        };
        selection.pin(&self.kernel, self.admission.gate(), budget)
    }

    /// Closes admission, persists the disabled intent, then reconciles the disabled family within the manifest's cleanup envelope; a home with no lifecycle record has no family, so its persisted stop completes the disable. Admission is closed before any filesystem write. A dropped future leaves the persisted intent for a later disable to reconcile.
    ///
    /// # Errors
    ///
    /// Returns the selection's error; the persisted intent stays for a later disable or restart to reconcile.
    pub async fn disable(
        &self,
        budget: &EvalBudget,
        observer: &mut (dyn FnMut(DisableEvent) + Send),
    ) -> Result<(), BuildError> {
        let mut restore = Restore {
            owner: self,
            selection: {
                // A slice or reader holding the manager is waited for only within the disable's budget.
                let mut managed = self.lock_within_async(budget).await?;
                match std::mem::take(&mut *managed) {
                    Managed::Selection(selection) => {
                        *managed = Managed::Disabling;
                        Some(selection)
                    }
                    other => {
                        *managed = other;
                        return Err(BuildError::Invalid("search unavailable; no slice has run"));
                    }
                }
            },
        };
        let selection = restore.selection.as_mut().expect("taken above");
        selection.begin_disable(self.admission.gate(), observer)?;
        let ControlState::Disabled(disabled) = ProjectionLifecycle::open(&self.home)?.read() else {
            return Err(BuildError::Invalid("disable did not persist"));
        };
        // The notification wakes the idle slice loop to observe the persisted disable.
        self.requested.notify_one();
        // A stop with nothing to reconcile is complete; only cleanup needs the manifest's bounds, so the records are read after this.
        let Some(intent) = disabled.handoff.as_deref() else {
            return Ok(());
        };
        let inputs = AdmissionInputs::read(&self.home)
            .map_err(|_| BuildError::Invalid("admission records refused"))?;
        let spec = replacement_spec(
            inputs.manifest(),
            selection.identity().clone(),
            intent.transition,
            intent.episodes.allowance,
            &intent.consumer.generation_id,
        )
        .map_err(|_| BuildError::Invalid("manifest limits cannot bound the cleanup"))?;
        selection
            .reconcile_disabled(&self.kernel, self.admission.gate(), &spec, budget, observer)
            .await
            .map(|_| ())
    }

    /// Closes admission for good, joins the running supervisor within the drain grace, and releases the selection manager; the durable record and every kernel obligation stay for the next start. A disable still reconciling is waited for within that same grace, which the drain that follows shares, and otherwise reported, with the manager left to it. A supervisor that does not drain in time keeps its manager, so its task and native work stay owned, and the unresolved drain is returned. Idempotent, and a disable that returns afterwards restores nothing.
    pub async fn shutdown(&self) -> Result<(), ShutdownUnresolved> {
        self.admission.close();
        // One grace covers both the wait for a disable and the drain of the supervisor it hands back.
        let deadline = Instant::now() + self.drain_grace();
        let taken = loop {
            // Registered before the manager is inspected, so a disable that finishes in between still wakes the wait.
            let handed_back = self.disabled.notified();
            // A free manager is taken at once, whatever the grace; a held one is waited for only within the grace, and the wait yields the worker.
            let within_grace = EvalBudget::new(
                Some(deadline),
                Arc::new(std::sync::atomic::AtomicBool::new(false)),
            );
            let taken = {
                let Ok(mut managed) = self.lock_free_or_within_async(&within_grace).await else {
                    return Err(ShutdownUnresolved::Held);
                };
                match std::mem::take(&mut *managed) {
                    Managed::Disabling => {
                        *managed = Managed::Disabling;
                        None
                    }
                    Managed::Selection(selection) | Managed::ShutDown(Some(selection)) => {
                        *managed = Managed::ShutDown(None);
                        Some(Some(selection))
                    }
                    _ => {
                        *managed = Managed::ShutDown(None);
                        Some(None)
                    }
                }
            };
            match taken {
                Some(taken) => break taken,
                None => {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero()
                        || tokio::time::timeout(remaining, handed_back).await.is_err()
                    {
                        return Err(ShutdownUnresolved::Disabling);
                    }
                }
            }
        };
        let Some(mut selection) = taken else {
            return Ok(());
        };
        let Some(handle) = selection.maintenance() else {
            return Ok(());
        };
        let outcome = handle
            .stop(deadline.saturating_duration_since(Instant::now()))
            .await;
        if outcome.is_err() {
            *self.lock() = Managed::ShutDown(Some(selection));
        }
        outcome.map(|_| ()).map_err(ShutdownUnresolved::from)
    }
}

fn with_followup(error: &BuildError, step: &str, followup: Option<BuildError>) -> String {
    match followup {
        Some(followup) => format!("{error}; {step}: {followup}"),
        None => error.to_string(),
    }
}

/// Whether a catch-up episode ended because the family's source hold cannot cover the next window under the running lease: the hold is bound to another lease, or it is missing, released, expired, or degraded. A hold error that a retry may clear ends the episode without a rebuild.
pub(crate) fn catch_up_hold_lost(end: &EpisodeEnd) -> bool {
    matches!(
        end,
        EpisodeEnd::Blocked(Blocked::HoldExtension(
            SourceHoldError::BindingMismatch | SourceHoldError::Invalid(_)
        ))
    )
}

/// The admission code a selection refusal carries when the gate refused it: the records, the evidence, the observation, or the limits the last slice installed.
fn refusal_code(error: &BuildError) -> Option<&'static str> {
    match error {
        BuildError::Denied(denial) | BuildError::Intent(IntentRefusal::Denied(denial)) => {
            Some(denial.code())
        }
        _ => None,
    }
}

/// The outcome of a Current family's refusal: the rebuild its cause earns, or the refusal itself.
fn refused(
    selection: &SearchSelection,
    error: &BuildError,
    running: &ProjectionIdentity,
) -> SliceOutcome {
    let quarantined = selection.selected_quarantined();
    rebuild_cause(selection, quarantined, error, running).map_or_else(
        || SliceOutcome::Blocked(error.to_string()),
        SliceOutcome::Rebuild,
    )
}

/// The cause a Current family's refusal earns a rebuild for: `Corruption` when the family's own database or rows are damaged, the first differing identity dimension when the running identity differs from the one the selected seed was built under, and `None` for every other refusal, including a family built over another kernel.
fn rebuild_cause(
    selection: &SearchSelection,
    quarantined: bool,
    error: &BuildError,
    running: &ProjectionIdentity,
) -> Option<Cause> {
    if quarantined || damages_family(error) {
        return Some(Cause::Corruption);
    }
    if !matches!(
        error,
        BuildError::Mutation(ProjectionError::IdentityMismatch)
    ) {
        return None;
    }
    let stored = selection.selected_seed_identity()?;
    if stored == *running {
        return Some(Cause::KernelRestored);
    }
    identity_mismatch_cause(&stored, running)
}

/// The cause naming the first dimension in which `stored` differs from `running`; `None` when both name another kernel or agree on every dimension a rebuild changes.
fn identity_mismatch_cause(
    stored: &ProjectionIdentity,
    running: &ProjectionIdentity,
) -> Option<Cause> {
    if stored.kernel_incarnation_id != running.kernel_incarnation_id {
        return None;
    }
    [
        (
            stored.schema_version != running.schema_version,
            Cause::SchemaMismatch,
        ),
        (
            stored.analysis_identity != running.analysis_identity,
            Cause::AnalysisMismatch,
        ),
        (
            stored.tokenizer_fingerprint != running.tokenizer_fingerprint,
            Cause::TokenizerMismatch,
        ),
        (
            stored.embedding_model != running.embedding_model
                || stored.vector_dimension != running.vector_dimension
                || stored.generation_epoch != running.generation_epoch,
            Cause::EmbeddingModelMismatch,
        ),
        (
            stored.projection_policy_version != running.projection_policy_version,
            Cause::ProjectionPolicyMismatch,
        ),
        (
            stored.identity_contract_version != running.identity_contract_version,
            Cause::IdentityContractMismatch,
        ),
        (
            stored.limit_manifest_protocol_version != running.limit_manifest_protocol_version,
            Cause::LimitProtocolMismatch,
        ),
    ]
    .into_iter()
    .find_map(|(differs, cause)| differs.then_some(cause))
}

/// The consumer a replacement of the family read through `existing` registers: the registered consumer with the next numeric suffix, so consecutive replacements never share a consumer and a replayed request derives the same one.
fn next_consumer_id(existing: &str) -> String {
    let next = existing
        .strip_prefix(REGISTERED_CONSUMER)
        .and_then(|suffix| suffix.strip_prefix('-'))
        .and_then(|ordinal| ordinal.parse::<u64>().ok())
        .map_or(1, |ordinal| ordinal.saturating_add(1));
    format!("{REGISTERED_CONSUMER}-{next}")
}

/// An abandoned consumer, and whether the disable is settled behind its release.
#[derive(Debug)]
pub struct Abandoned {
    pub consumer_id: String,
    /// The record as the abandonment marked it. A recovery may follow at once, so the caller runs no disable behind it. `None` leaves the disable's cleanup to the caller.
    pub settled: Option<DisabledIntent>,
}

/// What a rebuild replaces, which consumer it reads through, and why.
struct RebuildTarget {
    selected_generation: String,
    consumer_id: String,
    attempt_id: String,
    cause: Cause,
}

/// A rebuild request for `target` under the largest allowance up to `REGISTRATION_ALLOWANCE` the manifest bounds, with the transition's whole duration bound from `now`.
fn bounded_rebuild(
    inputs: &AdmissionInputs,
    identity: ProjectionIdentity,
    target: RebuildTarget,
    now: i64,
) -> Result<LifecycleRequest, BuildError> {
    bounded_request(inputs, identity, Transition::Rebuilding, target, now)
}

/// A `transition` request for `target` under the largest allowance up to `REGISTRATION_ALLOWANCE` the manifest bounds, with the transition's whole duration bound from `now` and no authorization.
fn bounded_request(
    inputs: &AdmissionInputs,
    identity: ProjectionIdentity,
    transition: Transition,
    target: RebuildTarget,
    now: i64,
) -> Result<LifecycleRequest, BuildError> {
    let RebuildTarget {
        selected_generation,
        consumer_id,
        attempt_id,
        cause,
    } = target;
    let bound = limit(inputs.manifest(), transition.duration_limit())
        .map_err(|_| BuildError::Invalid("manifest limits cannot bound the request"))?;
    let generation_id = format!("gen-{}", identity.generation_epoch);
    let allowance = (1..=REGISTRATION_ALLOWANCE)
        .rev()
        .find(|allowance| {
            replacement_spec(
                inputs.manifest(),
                identity.clone(),
                transition,
                *allowance,
                &generation_id,
            )
            .is_ok()
        })
        .unwrap_or(1);
    Ok(LifecycleRequest {
        transition,
        selected_generation,
        kernel_incarnation_id: identity.kernel_incarnation_id,
        consumer: ConsumerBinding {
            consumer_id,
            generation_id,
        },
        cause,
        attempt_id,
        recovery_target: None,
        allowance,
        deadline: now.saturating_add(i64::try_from(bound).unwrap_or(i64::MAX)),
        authorization_ref: None,
    })
}

/// Bytes an abandonment's `operator_id` or `reason` may carry before the kernel redacts and stores it.
const ABANDONMENT_FIELD_BYTES: usize = 512;

/// The request digest of an abandonment: its consumer, operator, and reason, each length-prefixed, so a retry with the same fields replays and different fields conflict.
fn abandonment_digest(consumer: &str, operator_id: &str, reason: &str) -> String {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    for part in [consumer, operator_id, reason] {
        hasher.update((part.len() as u64).to_be_bytes());
        hasher.update(part.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// How the manifest bounds the operation already recorded, as judged at a request.
#[derive(Clone, Copy)]
enum RecordFit {
    Fits,
    /// An active record's duration exceeds its transition's bound; the records still bound a cleanup.
    OverDuration,
    /// The manifest cannot bound the recorded operation, with the refusal's code, or the record is unreadable.
    Unbounded(Option<&'static str>),
}

/// Charges an active record's own duration, its deadline less the clock it was recorded at, against its transition's bound in `manifest`, as recovery charges it at every admission.
fn duration_within_bound(
    manifest: &RuntimeManifest,
    intent: &LifecycleIntent,
) -> Result<(), Denial> {
    let limit_name = intent.transition.duration_limit();
    let observed = u64::try_from(intent.episodes.deadline.saturating_sub(intent.recorded_at))
        .unwrap_or(u64::MAX);
    let max = limit(manifest, limit_name)
        .map_err(|_| Denial::Failed(Gate::Resource, format!("limit {limit_name} is absent")))?;
    if observed <= max {
        Ok(())
    } else {
        Err(Denial::LimitExceeded {
            limit: limit_name.to_owned(),
            observed,
            max,
        })
    }
}

fn limit(manifest: &RuntimeManifest, name: &'static str) -> Result<u64, SpecRefusal> {
    manifest
        .limits
        .get(name)
        .copied()
        .ok_or(SpecRefusal::TooSmall(name))
}

fn nonzero_usize(name: &'static str, value: u64) -> Result<NonZeroUsize, SpecRefusal> {
    usize::try_from(value)
        .ok()
        .and_then(NonZeroUsize::new)
        .ok_or(SpecRefusal::TooSmall(name))
}

fn nonzero_u64(name: &'static str, value: u64) -> Result<NonZeroU64, SpecRefusal> {
    NonZeroU64::new(value).ok_or(SpecRefusal::TooSmall(name))
}

/// The bounds with the grant deadline cleared, so two derivations of the same manifest compare equal.
fn without_grant_deadline(mut bounds: SliceBounds) -> SliceBounds {
    bounds.dispatch.grant.deadline = 0;
    bounds
}

/// Supervisor slice bounds within the limits `start_maintenance` charges: `embedding_recovery_attempts`, `pending_count`, `supervisor_slice_ms`, and `local_transaction_rows`. The episode deadline is the recovery bound from now, and a result is awaited for one lease before the pass moves on.
fn maintenance_bounds(
    manifest: &RuntimeManifest,
    spec: &ReplacementSpec,
) -> Result<SliceBounds, SpecRefusal> {
    let slice_ms = limit(manifest, "supervisor_slice_ms")?;
    let lease_ms = limit(manifest, "lease_duration_ms")?;
    let retry_after =
        i64::try_from(lease_ms).map_err(|_| SpecRefusal::LimitRange("lease_duration_ms"))?;
    // A recovery bound of nothing would start every supervisor on an expired grant.
    let recovery_ms =
        i64::try_from(nonzero_u64("B_recovery_ms", limit(manifest, "B_recovery_ms")?)?.get())
            .map_err(|_| SpecRefusal::LimitRange("B_recovery_ms"))?;
    Ok(SliceBounds {
        dispatch: DispatchBounds {
            max_jobs: spec.episode.batch.max_pending,
            grant: EpisodeGrant {
                allowance: u32::try_from(limit(manifest, "embedding_recovery_attempts")?)
                    .ok()
                    .and_then(NonZeroU32::new)
                    .ok_or(SpecRefusal::TooSmall("embedding_recovery_attempts"))?,
                deadline: crate::now_ms().saturating_add(recovery_ms),
            },
            retry_after,
            result_wait: Duration::from_millis(lease_ms.min(slice_ms / 2)),
            input: InputEnvelope {
                bytes: nonzero_u64(
                    "embedding_input_bytes",
                    limit(manifest, "embedding_input_bytes")?,
                )?
                .get(),
                tokens: nonzero_u64(
                    "embedding_input_tokens",
                    limit(manifest, "embedding_input_tokens")?,
                )?
                .get(),
            },
        },
        sweep_candidates: nonzero_usize(
            "local_transaction_rows",
            limit(manifest, "local_transaction_rows")? / 10,
        )?,
        slice: Duration::from_millis(slice_ms),
        idle: SLICE_IDLE,
    })
}

/// Each `OccurrenceClass` receives one live and one tombstone share of `local_transaction_rows`, so `CoverageBounds::max_rows` fits the limit; a live share also stays within `export_page_rows`.
fn coverage_bounds(manifest: &RuntimeManifest) -> Result<CoverageBounds, SpecRefusal> {
    let shares = 2 * OccurrenceClass::ALL.len() as u64;
    let per_class = nonzero_usize(
        "local_transaction_rows",
        limit(manifest, "local_transaction_rows")? / shares,
    )?;
    Ok(CoverageBounds {
        max_live_per_class: nonzero_usize(
            "export_page_rows",
            (per_class.get() as u64).min(limit(manifest, "export_page_rows")?),
        )?,
        max_tombstoned_per_class: per_class,
    })
}

/// The replacement specification the manifest's named limits bound. `ReplacementSpec::admit`, the retirement admission, and the cleanup admission charge aggregates of these bounds against the same limits, so each bound is sized so that its aggregate fits: a page and a batch each take half of a shared byte limit, rows split between the batch and the page, one record's bytes are reserved on top of a window and a retirement, the seed and the capture share the disk limit across the episode allowance, and checkpoint attempts divide the retry limit by that allowance. A limit too small to fit any positive bound refuses the specification instead of recording work that every slice would then deny.
fn replacement_spec(
    manifest: &RuntimeManifest,
    identity: ProjectionIdentity,
    transition: Transition,
    allowance: u32,
    generation_id: &str,
) -> Result<ReplacementSpec, SpecRefusal> {
    let allowance = u64::from(allowance.max(1));
    // A slice of no duration could run nothing recorded under these bounds.
    nonzero_u64(
        "supervisor_slice_ms",
        limit(manifest, "supervisor_slice_ms")?,
    )?;
    let local_bytes = limit(manifest, "local_transaction_bytes")?;
    let quarter_local = local_bytes / 4;
    let half_rows = nonzero_usize(
        "local_transaction_rows",
        limit(manifest, "local_transaction_rows")? / 2,
    )?;
    let page_rows = nonzero_usize(
        "export_page_rows",
        limit(manifest, "export_page_rows")?.min(half_rows.get() as u64),
    )?;
    let row_bytes = nonzero_u64(
        "export_row_standalone_encoded_bytes",
        limit(manifest, "export_row_standalone_encoded_bytes")?,
    )?;
    let page_encoded = nonzero_u64(
        "export_page_encoded_bytes",
        limit(manifest, "export_page_encoded_bytes")?.min(row_bytes.get()),
    )?;
    let half_decoded = limit(manifest, "export_live_decoded_bytes")? / 2;
    let source_bytes = nonzero_usize(
        "catchup_batch_source_bytes",
        limit(manifest, "catchup_batch_source_bytes")?
            .min(half_decoded)
            .min(quarter_local),
    )?;
    // A backfill pass obsoletes every terminal candidate it selected in one transaction, one row each, so the pending bound also fits the rows one transaction may mutate.
    let pending_width = ReplacementSpec::pending_row_width(generation_id);
    let max_pending = nonzero_usize(
        "pending_count",
        limit(manifest, "pending_count")?
            .min(limit(manifest, "pending_bytes")? / pending_width)
            .min(quarter_local / pending_width)
            .min(half_rows.get() as u64),
    )?;
    let tuple_bytes = nonzero_usize(
        "export_row_standalone_encoded_bytes",
        row_bytes.get().min(MAX_TUPLE_BYTES),
    )?;
    let batch_rows = nonzero_usize(
        "local_transaction_bytes",
        (half_rows.get() as u64).min(quarter_local / tuple_bytes.get() as u64),
    )?;
    // The commit page's payload and the window's exported source are both charged against `catchup_batch_encoded_bytes`, so each takes half.
    let two_per_row = nonzero_usize(
        "local_transaction_rows",
        (batch_rows.get() as u64).saturating_mul(2),
    )?;
    let commit_bytes = nonzero_u64(
        "catchup_batch_encoded_bytes",
        limit(manifest, "catchup_batch_encoded_bytes")? / 2,
    )?;
    // A window's encoded source and a retirement's censused bytes are each charged with one record's bytes on top.
    let with_record = (local_bytes / 2)
        .checked_sub(MAX_RECORD_BYTES)
        .ok_or(SpecRefusal::LimitRange("local_transaction_bytes"))?;
    let window_encoded = nonzero_u64(
        "local_transaction_bytes",
        commit_bytes.get().min(with_record),
    )?;
    let obligation_bytes = nonzero_u64("local_transaction_bytes", with_record.min(quarter_local))?;
    let disk = limit(manifest, "capture_disk_bytes")?;
    let source_disk = nonzero_u64("capture_disk_bytes", disk / 4)?;
    let seed_bytes = (disk / 2 / (allowance + 2))
        .checked_sub(MAX_RECORD_BYTES)
        .filter(|bytes| *bytes > 0)
        .ok_or(SpecRefusal::LimitRange("capture_disk_bytes"))?;
    // Checkpoint attempts spend the retry allowance and their waits spend half the episode bound, both across the episode allowance: one attempt's wait is the lease duration capped so one attempt per episode fits, and the attempts are as many as both limits afford. A limit that cannot afford one attempt per episode refuses the specification.
    let duration_limit = transition.duration_limit();
    let wait_bound = limit(manifest, duration_limit)? / 2 / allowance;
    let attempt_wait_ms = limit(manifest, "lease_duration_ms")?.min(wait_bound);
    if attempt_wait_ms == 0 {
        return Err(SpecRefusal::LimitRange(duration_limit));
    }
    let checkpoint_attempts = u32::try_from(
        (limit(manifest, "retry_attempts")? / allowance).min(wait_bound / attempt_wait_ms),
    )
    .ok()
    .and_then(NonZeroU32::new)
    .ok_or(SpecRefusal::LimitRange("retry_attempts"))?;
    // The kernel refuses a hold lifetime past its own maximum at every capture.
    let hold_expiry = nonzero_u64(
        "capture_hold_expiry_ms",
        limit(manifest, "capture_hold_expiry_ms")?,
    )?;
    if hold_expiry.get() > kernel::MAX_SOURCE_HOLD_LIFETIME_MS {
        return Err(SpecRefusal::LimitRange("capture_hold_expiry_ms"));
    }
    let admission = SourceHoldAdmission {
        max_references: nonzero_usize(
            "capture_reference_count",
            limit(manifest, "capture_reference_count")?,
        )?,
        max_encoded_bytes: source_disk,
    };
    let generation = VectorGeneration {
        generation_id: generation_id.to_owned(),
        embedding_model: identity.embedding_model.clone(),
        tokenizer_fingerprint: identity.tokenizer_fingerprint.clone(),
        vector_dimension: identity.vector_dimension,
        generation_epoch: identity.generation_epoch,
    };
    Ok(ReplacementSpec {
        capture: SourceHoldBounds {
            admission,
            max_descriptor_rows: half_rows,
            expiry_ms: hold_expiry,
        },
        episode: EpisodeBounds {
            commits: CommitPageBounds {
                max_commits: nonzero_usize(
                    "catchup_batch_commits",
                    limit(manifest, "catchup_batch_commits")?,
                )?,
                // A window never holds more rows than one batch admits, so it can always be applied.
                max_rows: batch_rows,
                max_payload_bytes: commit_bytes,
            },
            hold_admission: admission,
            source_page: SourcePageBounds {
                max_rows: page_rows,
                max_encoded_bytes: page_encoded,
                max_decoded_bytes: nonzero_u64("export_live_decoded_bytes", half_decoded)?,
                max_row_bytes: nonzero_u64(
                    "export_row_standalone_encoded_bytes",
                    row_bytes.get().min(page_encoded.get()),
                )?,
            },
            // Every page that continues a window admits at least one row, so a window within its row allowance spans at most `batch_rows` pages whether its pages end on rows or on bytes.
            max_source_pages: batch_rows,
            max_source_encoded_bytes: window_encoded,
            batch: BatchBounds {
                persist: PersistBounds {
                    max_records: batch_rows,
                    max_payload_bytes: nonzero_usize("local_transaction_bytes", local_bytes)?,
                    max_tuple_bytes: tuple_bytes,
                },
                max_source_bytes: source_bytes,
                // A row created and invalidated inside one window is two mutations.
                max_local_mutations: two_per_row,
                max_pending,
            },
        },
        seed: SeedBounds {
            checkpoint_attempts,
            attempt_wait: Duration::from_millis(attempt_wait_ms),
            max_bytes: seed_bytes,
        },
        // A retirement charges rows for deleting a superseded receipt and disposition set and writing their replacements, plus the censused bytes and one record.
        retirement: RetirementBounds {
            max_obligations: nonzero_usize(
                "local_transaction_rows",
                (half_rows.get() as u64 - 1).min(quarter_local / DISPOSITION_ROW_BYTES),
            )?,
            max_obligation_bytes: obligation_bytes,
        },
        identity,
        generation,
    })
}

/// Runs one slice after another until `cancel` fires. A slice runs on the blocking pool because it holds SQLite and filesystem work; cancellation cancels the slice's budget and waits for the slice to return, so no slice is left running detached. A slice that advanced the record or applied commits runs the next one without waiting; every other outcome idles first, and a wake of the owner's `requested` signal, such as a recorded request or renewal, ends the idle wait. A supervisor a slice hands back is drained here unless `cancel` fires first, in which case the drain is left to [`SearchLifecycleOwner::shutdown`] so one grace covers it. A panicking slice closes admission and ends the loop, since its state is no longer known.
pub async fn run_slices(owner: Arc<SearchLifecycleOwner>, cancel: CancellationToken) {
    run_slice_loop(Arc::clone(&owner), cancel).await;
    let releasing = Arc::clone(&owner);
    if let Err(join) =
        tokio::task::spawn_blocking(move || releasing.release_claim_sources(crate::now_ms())).await
    {
        reportln!(
            "daemon: claim source release ended abnormally: {}",
            how_it_ended(&join)
        );
    }
}

/// When the slice loop may next attempt to renew a rebuild whose renewal is due. The first attempt runs at once, including the first after a restart. Every attempt, whether it records a renewal, is refused, or finds the record no longer due, spaces the next one from it by `SLICE_IDLE` doubled per earlier attempt, up to `RENEWAL_BACKOFF_CAP`, and the spacing runs alongside the renewed record's own `B_recovery_ms`. A record that reaches Current starts the schedule again.
#[derive(Debug)]
struct RenewalSchedule {
    attempts: u32,
    next: Instant,
}

impl RenewalSchedule {
    fn new(now: Instant) -> Self {
        Self {
            attempts: 0,
            next: now,
        }
    }

    fn due(&self, now: Instant) -> bool {
        now >= self.next
    }

    /// Records an attempt at `now` and returns how many this schedule has recorded.
    fn attempted(&mut self, now: Instant) -> u32 {
        let spacing = SLICE_IDLE
            .saturating_mul(1_u32.checked_shl(self.attempts).unwrap_or(u32::MAX))
            .min(RENEWAL_BACKOFF_CAP);
        self.attempts = self.attempts.saturating_add(1);
        self.next = now + spacing;
        self.attempts
    }
}

async fn run_slice_loop(owner: Arc<SearchLifecycleOwner>, cancel: CancellationToken) {
    let mut reporter = SliceReporter::default();
    let mut registration_reporter = SliceReporter::default();
    let mut claim_report = None;
    // The blocked end of the last change page and of the last reconcile or scan page, which alternate while the runner reconciles and scans. A page replaces its own kind's reason alone, a slice that failed (it has its detail) none, and a paused runner's slice, which reports nothing, clears both.
    let mut claim_blocked = [None, None];
    let mut renewals = RenewalSchedule::new(Instant::now());
    loop {
        // One claim-source slice runs before each lifecycle slice, so a large source backlog advances a bounded page at a time and every lifecycle slice still runs.
        let budget = EvalBudget::new(None, Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let claim_owner = Arc::clone(&owner);
        let claim_budget = budget.clone();
        let mut claims = tokio::task::spawn_blocking(move || {
            claim_owner.run_claim_slice(&claim_budget, crate::now_ms())
        });
        let claimed = tokio::select! {
            biased;
            outcome = &mut claims => outcome,
            () = cancel.cancelled() => {
                budget.cancel();
                claims.await
            }
        };
        let mut page = None;
        let (claims_continue, detail, blocked) = match claimed {
            Ok(Ok(None)) => (false, None, None),
            Ok(Ok(Some(report))) => {
                page = Some(usize::from(report.scan));
                // A blocked end names the first storage failure, where the store's own mapping latched it.
                let texts = match &report.end {
                    MaterializationEnd::Blocked(end) => Some(claim_blocked_texts(
                        end,
                        owner.kernel.artifact_latch_cause(),
                    )),
                    _ => None,
                };
                let (detail, blocked) = texts.unzip();
                (report.advanced(), detail, blocked)
            }
            Ok(Err(error)) => (false, Some(format!("failed: {error}")), None),
            Err(join) => (
                false,
                Some(format!("slice ended abnormally: {}", how_it_ended(&join))),
                None,
            ),
        };
        if let Some(page) = page {
            claim_blocked[page] = blocked;
        } else if detail.is_none() {
            claim_blocked = [None, None];
        }
        owner.lock_progress().claim_sources = claim_blocked.iter().flatten().next().cloned();
        // A repeated report is printed once, so a runner held at one commit does not flood the log.
        if detail != claim_report {
            if let Some(detail) = &detail {
                reportln!("daemon: claim sources {detail}");
            }
            claim_report = detail;
        }
        if cancel.is_cancelled() {
            return;
        }
        let budget = EvalBudget::new(None, Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let slice_owner = Arc::clone(&owner);
        let slice_budget = budget.clone();
        let mut slice = tokio::task::spawn_blocking(move || slice_owner.run_slice(&slice_budget));
        let outcome = tokio::select! {
            biased;
            outcome = &mut slice => outcome,
            () = cancel.cancelled() => {
                budget.cancel();
                #[cfg(feature = "test-support")]
                owner.tap(SliceEvent::Cancelled);
                slice.await
            }
        };
        let outcome = match outcome {
            Ok(SliceOutcome::RotateMaintenance(handle)) => {
                // Once cancelled, the drain is left to `shutdown`, whose grace then covers it alone.
                let stopped = tokio::select! {
                    biased;
                    () = cancel.cancelled() => return,
                    stopped = owner.stop_maintenance(&handle) => stopped,
                };
                match stopped {
                    Ok(_) => continue,
                    Err(unresolved) => {
                        SliceOutcome::Blocked(format!("maintenance did not drain: {unresolved}"))
                    }
                }
            }
            Ok(outcome) => outcome,
            Err(join) => {
                reportln!(
                    "daemon: search lifecycle slice ended abnormally: {}",
                    how_it_ended(&join)
                );
                owner.admission().close();
                return;
            }
        };
        if let Some(report) = reporter.report(&outcome, Instant::now()) {
            reportln!("daemon: search lifecycle {report}");
        }
        owner.observe_outcome(&outcome);
        if cancel.is_cancelled() {
            return;
        }
        if matches!(
            &outcome,
            SliceOutcome::Current
                | SliceOutcome::CaughtUp(_)
                | SliceOutcome::Advanced(RecoveryProgress::Current)
        ) {
            renewals = RenewalSchedule::new(Instant::now());
            registration_reporter = SliceReporter::default();
        }
        // An unregistered home with installed records records its first build, a Current family that needs a replacement records its rebuild, and an expired rebuild is renewed once its backoff has passed; the next slice starts any of them.
        let recording = match outcome {
            SliceOutcome::Unregistered => Some(Recording::Registration),
            SliceOutcome::Rebuild(cause) => Some(Recording::Rebuild(cause)),
            SliceOutcome::Expired if renewals.due(Instant::now()) => Some(Recording::Renewal),
            _ => None,
        };
        let registered = match recording {
            Some(recording) => {
                let recorded =
                    record_if_admitted(&owner, &cancel, &mut registration_reporter, recording)
                        .await;
                if recording == Recording::Renewal {
                    let attempts = renewals.attempted(Instant::now());
                    if let Some(recorded) = &recorded {
                        reportln!(
                            "daemon: search lifecycle renewed expired rebuild: attempt={} consumer={} cause={:?} renewal_attempts={attempts} deadline={}",
                            recorded.attempt_id,
                            recorded.consumer.consumer_id,
                            recorded.cause,
                            recorded.episodes.deadline
                        );
                    }
                }
                // A recording that succeeds ends the run of refusals, so the first refusal of a later stall is printed.
                if let Some(recorded) = &recorded {
                    registration_reporter = SliceReporter::default();
                    owner.count_recording(recording, &recorded.attempt_id);
                }
                recorded.is_some()
            }
            None => false,
        };
        let advanced = claims_continue
            || registered
            || match &outcome {
                SliceOutcome::Advanced(_) => true,
                SliceOutcome::CaughtUp(report) => report.batches_applied > 0,
                _ => false,
            };
        if advanced {
            continue;
        }
        #[cfg(feature = "test-support")]
        owner.tap(SliceEvent::Idle);
        tokio::select! {
            () = cancel.cancelled() => return,
            () = tokio::time::sleep(SLICE_IDLE) => {}
            () = owner.requested.notified() => {}
        }
    }
}

/// A blocked claim-source end as the log line and as the status carry it: `blocked: <end>`, and behind it, where the
/// store recorded its first failure, `; the artifact store latched at <cause>`. The log's text holds the end whole.
/// The status's holds the end cut to the characters that leave room for its own prefix and for the latch clause
/// inside the wire's bound on `progress.blocked`, so a long object id shortens the end and not the first failure;
/// a cause longer than the bound is still cut by the wire.
pub(crate) fn claim_blocked_texts(
    end: &dyn std::fmt::Debug,
    cause: Option<&str>,
) -> (String, String) {
    let end = format!("blocked: {end:?}");
    let latch = cause
        .map(|cause| format!("; the artifact store latched at {cause}"))
        .unwrap_or_default();
    // `ProjectionProgress::blocked_text` puts `claim sources ` ahead of the text.
    let taken = "claim sources ".len() + latch.chars().count();
    let room = crate::search_lifecycle_wire::REASON_CHARS.saturating_sub(taken);
    let kept: String = end.chars().take(room).collect();
    (format!("{end}{latch}"), format!("{kept}{latch}"))
}

/// What the slice loop records after a slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Recording {
    /// The first build of an unregistered home.
    Registration,
    /// The replacement of the Current family for this cause.
    Rebuild(Cause),
    /// The renewal of an expired rebuild.
    Renewal,
}

/// Writes `recording` on the blocking pool and returns the record written. A refusal repeats at the next slice that asks for the recording, or for a renewal at the next attempt its schedule allows; `reporter` prints an identical refusal once until the run of refusals ends, and a refusal whose detail changes once per repeat interval.
async fn record_if_admitted(
    owner: &Arc<SearchLifecycleOwner>,
    cancel: &CancellationToken,
    reporter: &mut SliceReporter,
    recording: Recording,
) -> Option<LifecycleIntent> {
    let register_owner = Arc::clone(owner);
    let budget = EvalBudget::new(None, Arc::new(std::sync::atomic::AtomicBool::new(false)));
    let register_budget = budget.bounded_by(Instant::now() + SLICE_IDLE);
    let mut registration = tokio::task::spawn_blocking(move || {
        let now = crate::now_ms();
        match recording {
            Recording::Registration => register_owner
                .register_projection(now, &register_budget)
                .map(|recorded| recorded.map(|recorded| recorded.intent)),
            Recording::Rebuild(cause) => register_owner
                .request_rebuild(cause, now, &register_budget)
                .map(|recorded| recorded.map(|recorded| recorded.intent)),
            Recording::Renewal => register_owner.renew_expired_rebuild(&register_budget),
        }
    });
    let registration = tokio::select! {
        biased;
        outcome = &mut registration => outcome,
        () = cancel.cancelled() => {
            budget.cancel();
            registration.await
        }
    };
    match registration {
        Ok(Ok(recorded)) => recorded,
        Ok(Err(error)) => {
            let refused = SliceOutcome::Blocked(match recording {
                Recording::Registration => format!("registration refused: {error}"),
                Recording::Rebuild(cause) => format!("{cause:?} rebuild refused: {error}"),
                Recording::Renewal => format!("expired rebuild renewal refused: {error}"),
            });
            if let Some((_, detail)) = stalled(&refused) {
                // The status surface and the log carry the same text for the refusal.
                owner.refused_recording(detail);
            }
            if let Some(report) = reporter.report(&refused, Instant::now()) {
                reportln!("daemon: search lifecycle {report}");
            }
            None
        }
        Err(join) => {
            reportln!(
                "daemon: search registration ended abnormally: {}",
                how_it_ended(&join)
            );
            None
        }
    }
}

/// The kind of a reported slice outcome; a report's detail may embed a moving value, so repeats are judged by kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReportKind {
    Blocked,
    Unavailable,
    Closed,
    CatchUpBlocked,
    Rebuild,
    Expired,
}

/// Decides which slice outcomes reach the log: the first report after an outcome that is not one, a change of kind, and a repeat of the same kind with different detail once per `REPORT_REPEAT_INTERVAL`. A reason that embeds a moving value, such as the kernel tip, would otherwise print on every slice.
#[derive(Default)]
struct SliceReporter {
    last: Option<(ReportKind, String, Instant)>,
}

/// The log text of a slice that found its record's renewal due.
const EXPIRED_REPORT: &str =
    "rebuild expired: its deadline passed or the wall clock stepped back past its recording";

/// The kind and text of a slice outcome that left the record or its Current family where it was, or `None` for an outcome that advanced the record, found the family current or caught it up, handed work back, or found the home unregistered or disabled.
fn stalled(outcome: &SliceOutcome) -> Option<(ReportKind, String)> {
    Some(match outcome {
        SliceOutcome::Blocked(reason) => {
            (ReportKind::Blocked, format!("did not advance: {reason}"))
        }
        SliceOutcome::Unavailable(reason) => (
            ReportKind::Unavailable,
            format!("did not advance: {reason}"),
        ),
        SliceOutcome::Closed(refusal) => {
            (ReportKind::Closed, format!("admission closed: {refusal}"))
        }
        SliceOutcome::CaughtUp(EpisodeReport {
            end: EpisodeEnd::Blocked(blocked),
            ..
        }) => (
            ReportKind::CatchUpBlocked,
            format!("catch-up blocked: {blocked:?}"),
        ),
        SliceOutcome::Rebuild(cause) => {
            (ReportKind::Rebuild, format!("rebuild required: {cause:?}"))
        }
        SliceOutcome::Expired => (ReportKind::Expired, EXPIRED_REPORT.to_owned()),
        SliceOutcome::Unregistered
        | SliceOutcome::Advanced(_)
        | SliceOutcome::Current
        | SliceOutcome::CaughtUp(_)
        | SliceOutcome::RotateMaintenance(_)
        | SliceOutcome::Disabled => return None,
    })
}

impl SliceReporter {
    fn report(&mut self, outcome: &SliceOutcome, now: Instant) -> Option<String> {
        let Some((kind, detail)) = stalled(outcome) else {
            self.last = None;
            return None;
        };
        let print = match &self.last {
            Some((last_kind, last_detail, printed_at)) if *last_kind == kind => {
                *last_detail != detail && now.duration_since(*printed_at) >= REPORT_REPEAT_INTERVAL
            }
            _ => true,
        };
        if !print {
            return None;
        }
        self.last = Some((kind, detail.clone(), now));
        Some(detail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection_gates::REQUIRED_LIMITS;

    fn claim_report(end: MaterializationEnd, scanned: usize) -> MaterializationReport {
        MaterializationReport {
            target: 0,
            bootstrapped: 0,
            scanned,
            acknowledged_through: 0,
            commits_consumed: 0,
            published: 0,
            replayed: 0,
            retired: 0,
            exclusions: Vec::new(),
            scan: false,
            end,
        }
    }

    /// README.md and docs/search-projection.md promise an hour, or ten times what the last rebuild took. It took its build, from the first slice that saw the attempt to the first that saw it complete, and each time in which a row of the build got its vector: not the time in which nobody embedded, and not that of a row that came later, however long one of the build waits. A renewed attempt begins anew.
    #[test]
    fn an_ended_text_stands_an_hour_or_ten_times_the_last_rebuild() {
        let start = Instant::now();
        let at = |seconds| start + Duration::from_secs(seconds);
        // The build leaves rows 1 to 20.
        let newest = |vector, vector_row| {
            let row = 20.max(vector_row);
            Some(Newest {
                row,
                vector,
                vector_row,
            })
        };
        let mut kept = None;
        let time = FamilyTime::of(&mut kept, ("rebuild", 1), at(0));
        for (seconds, found, took) in [
            (0, None, 0),
            (100, None, 100),
            (400, newest(0, 0), 400),
            (1_000, newest(0, 0), 400),
            (1_060, newest(5, 20), 460),
            (1_200, newest(5, 20), 460),
            (1_300, newest(6, 21), 460),
        ] {
            time.look(at(seconds), found);
            assert_eq!(time.took, Duration::from_secs(took), "at {seconds}");
        }
        assert!(!time.due(at(1_000_000), ENDED_TEXT_STANDS), "nothing ended");
        time.ended = Some(at(1_300));
        assert!(!time.due(at(1_300 + 4_599), ENDED_TEXT_STANDS));
        assert!(time.due(at(1_300 + 4_600), ENDED_TEXT_STANDS));

        let renewed = FamilyTime::of(&mut kept, ("rebuild", 2), at(1_400));
        renewed.look(at(1_400), None);
        renewed.look(at(1_700), newest(0, 0));
        renewed.ended = Some(at(1_700));
        assert!(!renewed.due(at(1_700 + 3_599), ENDED_TEXT_STANDS));
        assert!(renewed.due(at(1_700 + 3_600), ENDED_TEXT_STANDS));
        renewed.too_large = true;
        assert!(!renewed.due(at(1_000_000), ENDED_TEXT_STANDS));
    }

    #[test]
    fn a_claim_batch_halves_after_an_empty_exhausted_slice_and_regrows_after_progress() {
        let full = CLAIM_SLICE_BOUNDS.batch;
        let mut batch = full;
        let mut sizes = Vec::new();
        for _ in 0..8 {
            batch = next_claim_batch(batch, &claim_report(MaterializationEnd::Exhausted, 0));
            sizes.push(batch.get());
        }
        assert_eq!(sizes, [32, 16, 8, 4, 2, 1, 1, 1]);
        batch = next_claim_batch(batch, &claim_report(MaterializationEnd::Exhausted, 1));
        assert_eq!(
            batch.get(),
            2,
            "an exhausted slice that completed work regrows"
        );
        batch = next_claim_batch(batch, &claim_report(MaterializationEnd::Continues, 0));
        assert_eq!(batch.get(), 4);
        for _ in 0..8 {
            batch = next_claim_batch(batch, &claim_report(MaterializationEnd::Continues, 0));
        }
        assert_eq!(batch, full, "growth stops at the slice bound");
        let reached = next_claim_batch(batch, &claim_report(MaterializationEnd::ReachedTarget, 0));
        assert_eq!(reached, full, "an idle slice keeps the batch");
    }

    const LIMIT: u64 = 1_000_000;

    fn blocked(reason: &str) -> SliceOutcome {
        SliceOutcome::Blocked(reason.to_owned())
    }

    fn test_identity() -> ProjectionIdentity {
        ProjectionIdentity {
            schema_version: retrieval::SCHEMA_VERSION,
            kernel_incarnation_id: "kernel".to_owned(),
            projection_policy_version: PROJECTION_POLICY_VERSION.to_owned(),
            identity_contract_version: IDENTITY_CONTRACT_VERSION.to_owned(),
            limit_manifest_protocol_version: "protocol".to_owned(),
            embedding_model: "model".to_owned(),
            tokenizer_fingerprint: "tokenizer".to_owned(),
            analysis_identity: retrieval::lexical::AnalysisIdentity::current()
                .as_str()
                .to_owned(),
            vector_dimension: 4,
            generation_epoch: 1,
        }
    }

    fn manifest(identity: &ProjectionIdentity) -> RuntimeManifest {
        RuntimeManifest {
            protocol_version: identity.limit_manifest_protocol_version.clone(),
            identity: InvalidationIdentity::from(identity),
            limits: REQUIRED_LIMITS
                .into_iter()
                .map(|name| (name.to_owned(), LIMIT))
                .collect(),
            enabled: Default::default(),
            compressed_activation: false,
            packing: None,
        }
    }

    fn spec(
        manifest: &RuntimeManifest,
        identity: ProjectionIdentity,
    ) -> Result<ReplacementSpec, SpecRefusal> {
        replacement_spec(manifest, identity, Transition::Rebuilding, 3, "generation")
    }

    #[test]
    fn maintenance_limits_that_do_not_fit_the_clock_refuse_the_bounds() {
        for name in ["lease_duration_ms", "B_recovery_ms"] {
            let identity = test_identity();
            let mut manifest = manifest(&identity);
            manifest.limits.insert(name.to_owned(), u64::MAX);
            let spec = spec(&manifest, identity).unwrap();
            assert_eq!(
                maintenance_bounds(&manifest, &spec).err(),
                Some(SpecRefusal::LimitRange(name)),
                "{name}"
            );
        }
    }

    /// An authorized recovery's specification is bounded by `B_authorized_recovery_ms`, so its maintenance bounds are what refuse a zero `B_recovery_ms`.
    #[test]
    fn a_zero_recovery_bound_refuses_the_maintenance_bounds() {
        let identity = test_identity();
        let mut manifest = manifest(&identity);
        manifest.limits.insert("B_recovery_ms".to_owned(), 0);
        let spec = replacement_spec(
            &manifest,
            identity,
            Transition::AuthorizedRecovery,
            3,
            "generation",
        )
        .unwrap();
        assert_eq!(
            maintenance_bounds(&manifest, &spec).err(),
            Some(SpecRefusal::TooSmall("B_recovery_ms"))
        );
    }

    /// A backfill pass obsoletes every terminal candidate it selected in one transaction, one row each, so the pending bound fits the rows a transaction may mutate.
    #[test]
    fn the_pending_bound_fits_the_transaction_rows() {
        let identity = test_identity();
        let mut manifest = manifest(&identity);
        manifest
            .limits
            .insert("local_transaction_rows".to_owned(), 20);
        let spec = spec(&manifest, identity).unwrap();
        assert!(
            spec.episode.batch.max_pending.get() <= 10,
            "{}",
            spec.episode.batch.max_pending
        );
    }

    #[test]
    fn a_zero_supervisor_slice_refuses_the_specification() {
        let identity = test_identity();
        let mut manifest = manifest(&identity);
        manifest.limits.insert("supervisor_slice_ms".to_owned(), 0);
        assert_eq!(
            spec(&manifest, identity).err(),
            Some(SpecRefusal::TooSmall("supervisor_slice_ms"))
        );
    }

    #[test]
    fn a_hold_expiry_past_the_kernel_maximum_refuses_the_specification() {
        let identity = test_identity();
        let mut manifest = manifest(&identity);
        manifest.limits.insert(
            "capture_hold_expiry_ms".to_owned(),
            kernel::MAX_SOURCE_HOLD_LIFETIME_MS + 1,
        );
        assert_eq!(
            spec(&manifest, identity).err(),
            Some(SpecRefusal::LimitRange("capture_hold_expiry_ms"))
        );
    }

    #[test]
    fn the_catch_up_encoded_byte_charges_fit_their_limit_together() {
        let identity = test_identity();
        let spec = spec(&manifest(&identity), identity).unwrap();
        let charged: u64 = spec
            .catchup_page_charges()
            .iter()
            .filter(|(name, _)| *name == "catchup_batch_encoded_bytes")
            .map(|(_, bytes)| bytes)
            .sum();
        assert!(charged <= LIMIT, "{charged} > {LIMIT}");
    }

    #[test]
    fn each_rebuilt_identity_dimension_names_its_own_cause_and_another_kernel_names_none() {
        let running = test_identity();
        let changed = |change: fn(&mut ProjectionIdentity)| {
            let mut stored = running.clone();
            change(&mut stored);
            identity_mismatch_cause(&stored, &running)
        };
        assert_eq!(identity_mismatch_cause(&running, &running), None);
        assert_eq!(
            changed(|stored| stored.schema_version += 1),
            Some(Cause::SchemaMismatch)
        );
        assert_eq!(
            changed(|stored| stored.analysis_identity.push('x')),
            Some(Cause::AnalysisMismatch)
        );
        assert_eq!(
            changed(|stored| stored.tokenizer_fingerprint.push('x')),
            Some(Cause::TokenizerMismatch)
        );
        for change in [
            (|stored: &mut ProjectionIdentity| stored.embedding_model.push('x'))
                as fn(&mut ProjectionIdentity),
            |stored| stored.vector_dimension += 1,
            |stored| stored.generation_epoch += 1,
        ] {
            assert_eq!(changed(change), Some(Cause::EmbeddingModelMismatch));
        }
        assert_eq!(
            changed(|stored| stored.projection_policy_version.push('x')),
            Some(Cause::ProjectionPolicyMismatch)
        );
        assert_eq!(
            changed(|stored| stored.identity_contract_version.push('x')),
            Some(Cause::IdentityContractMismatch)
        );
        assert_eq!(
            changed(|stored| stored.limit_manifest_protocol_version.push('x')),
            Some(Cause::LimitProtocolMismatch)
        );
        assert_eq!(
            changed(|stored| {
                stored.kernel_incarnation_id.push('x');
                stored.tokenizer_fingerprint.push('x');
            }),
            None
        );
    }

    #[test]
    fn the_first_differing_dimension_names_the_cause() {
        let running = test_identity();
        let mut stored = running.clone();
        stored.schema_version += 1;
        stored.tokenizer_fingerprint.push('x');
        stored.identity_contract_version.push('x');
        assert_eq!(
            identity_mismatch_cause(&stored, &running),
            Some(Cause::SchemaMismatch)
        );
    }

    #[test]
    fn only_a_hold_that_cannot_cover_the_window_is_lost() {
        use kernel::SourceHoldInvalidity;
        let ended = |error| EpisodeEnd::Blocked(Blocked::HoldExtension(error));
        for lost in [
            SourceHoldError::BindingMismatch,
            SourceHoldError::Invalid(SourceHoldInvalidity::Missing),
            SourceHoldError::Invalid(SourceHoldInvalidity::Released),
            SourceHoldError::Invalid(SourceHoldInvalidity::Expired),
            SourceHoldError::Invalid(SourceHoldInvalidity::PurgeDegraded),
            SourceHoldError::Invalid(SourceHoldInvalidity::MissingBytes),
        ] {
            assert!(catch_up_hold_lost(&ended(lost)), "{lost:?}");
        }
        for retried in [
            SourceHoldError::VerificationChanged,
            SourceHoldError::HoldLimitReached,
            SourceHoldError::Kernel(kernel::KernelError::Deadline),
        ] {
            assert!(!catch_up_hold_lost(&ended(retried)), "{retried:?}");
        }
        assert!(!catch_up_hold_lost(&EpisodeEnd::ReachedTarget));
        assert!(!catch_up_hold_lost(&EpisodeEnd::Blocked(
            Blocked::Cancelled
        )));
    }

    #[test]
    fn each_replacement_reads_through_the_next_registered_consumer() {
        assert_eq!(next_consumer_id(REGISTERED_CONSUMER), "search-projection-1");
        assert_eq!(
            next_consumer_id("search-projection-1"),
            "search-projection-2"
        );
        assert_eq!(
            next_consumer_id("search-projection-41"),
            "search-projection-42"
        );
        assert_eq!(next_consumer_id("search-lifecycle"), "search-projection-1");
    }

    #[test]
    fn a_report_of_one_kind_with_moving_detail_repeats_once_per_interval() {
        let mut reporter = SliceReporter::default();
        let start = Instant::now();
        assert!(
            reporter
                .report(&blocked("snapshot 10 exceeds 9"), start)
                .is_some()
        );
        assert!(
            reporter
                .report(&blocked("snapshot 10 exceeds 9"), start)
                .is_none()
        );
        assert!(
            reporter
                .report(&blocked("snapshot 11 exceeds 9"), start + SLICE_IDLE)
                .is_none(),
            "a moving value in the reason does not print every slice"
        );
        assert!(
            reporter
                .report(
                    &blocked("snapshot 12 exceeds 9"),
                    start + REPORT_REPEAT_INTERVAL
                )
                .is_some(),
            "the same kind prints again once the interval has passed"
        );
    }

    #[test]
    fn a_change_of_kind_or_an_intervening_advance_prints_at_once() {
        let mut reporter = SliceReporter::default();
        let start = Instant::now();
        assert!(reporter.report(&blocked("stuck"), start).is_some());
        assert!(
            reporter
                .report(&SliceOutcome::Unavailable("corrupt".to_owned()), start)
                .is_some()
        );
        assert!(reporter.report(&SliceOutcome::Current, start).is_none());
        assert!(
            reporter.report(&blocked("stuck"), start).is_some(),
            "a report after an outcome that is not one prints"
        );
    }

    #[test]
    fn an_expired_record_is_reported_once_until_another_outcome_intervenes() {
        let mut reporter = SliceReporter::default();
        let start = Instant::now();
        assert_eq!(
            reporter.report(&SliceOutcome::Expired, start).as_deref(),
            Some(
                "rebuild expired: its deadline passed or the wall clock stepped back past its recording"
            )
        );
        assert!(
            reporter
                .report(&SliceOutcome::Expired, start + REPORT_REPEAT_INTERVAL)
                .is_none()
        );
        assert!(reporter.report(&SliceOutcome::Current, start).is_none());
        assert!(reporter.report(&SliceOutcome::Expired, start).is_some());
    }

    /// The first attempt is due at once; each attempt spaces the next by `SLICE_IDLE` doubled per earlier attempt, up to the cap; a fresh schedule, as a record that reached Current starts, is due at once again.
    #[test]
    fn renewal_attempts_double_their_spacing_to_the_cap_and_restart_at_current() {
        let start = Instant::now();
        let mut schedule = RenewalSchedule::new(start);
        assert!(schedule.due(start));
        assert_eq!(schedule.attempted(start), 1);
        assert!(!schedule.due(start + SLICE_IDLE - Duration::from_millis(1)));
        assert!(schedule.due(start + SLICE_IDLE));
        let second = start + SLICE_IDLE;
        assert_eq!(schedule.attempted(second), 2);
        assert!(!schedule.due(second + SLICE_IDLE * 2 - Duration::from_millis(1)));
        assert!(schedule.due(second + SLICE_IDLE * 2));
        let mut at = second;
        for _ in 0..40 {
            schedule.attempted(at);
            at += RENEWAL_BACKOFF_CAP;
        }
        assert!(!schedule.due(at - Duration::from_millis(1)));
        assert!(schedule.due(at), "the spacing stops growing at the cap");
        let current = at - Duration::from_secs(1);
        let schedule = RenewalSchedule::new(current);
        assert!(schedule.due(current));
    }
}
