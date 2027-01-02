//! The supervisor bounds process-local runs.
//!
//! The shared index lock linearizes deduplication, capacity release, and deletion across session and run-ID lookups.
//! Each `Run` lock is acquired after the index lock and is never held across an await.
//!
//! `Released` drops charges and permits after releasing the index lock because dropping `ByteCharge` acquires the budget waiter lock.
//! admission.
//!
//! Run state is process-local; after restart, every prior run ID resolves to `missing`.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use sha2::{Digest, Sha256};
use tokio::sync::{Notify, OwnedSemaphorePermit, Semaphore};
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::backend::{
    BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal, ChildRelease,
    ErrorClass, EventSink, Harness, LlmExecutionBackend, PI_NO_MODEL_MESSAGE, SinkStatus,
};
use super::config::{
    KEY_META_OVERHEAD_BYTES, ModelExecutionLimits, SESSION_IDENTITY_COPIES, TERMINAL_HEADROOM_BYTES,
};
use super::protocol::{self, ErrorScope, RequestError, SendRequest};
use super::subprocess;
use super::usage::{RunObservation, TokenUsage, UsageReceipt};
use crate::handler::RunnerQuestion;
use crate::wire::{ByteBudget, ByteCharge};

/// `SessionKey` scopes route claims and grants no authority beyond the authenticated host bearer.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SessionKey {
    pub project_root: std::path::PathBuf,
    pub harness: Harness,
    pub session: String,
    /// The person that the route names. The routes that name none share their sessions.
    pub principal: Option<String>,
}

impl std::fmt::Debug for SessionKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionKey")
            .field("project_root_len", &self.project_root.as_os_str().len())
            .field("harness", &self.harness)
            .field("session_len", &self.session.len())
            .field("principal_len", &self.principal.as_ref().map(String::len))
            .finish()
    }
}

impl SessionKey {
    /// Tombstones remain overcharged to keep the budget a ceiling.
    fn meta_bytes(&self) -> usize {
        self.project_root
            .as_os_str()
            .len()
            .saturating_add(self.session.len())
            .saturating_add(self.principal.as_ref().map_or(0, String::len))
            .saturating_mul(SESSION_IDENTITY_COPIES)
            .saturating_add(KEY_META_OVERHEAD_BYTES)
    }
}

/// The durable identity of one MemoryReviewer attempt run under the supervisor. It binds the task kind, the project and job, the receipt generation and attempt, and both store incarnations, so a run from another generation, attempt, or incarnation is a different key even when every other field matches.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct InternalRunKey {
    pub task_kind: String,
    pub project_digest: String,
    pub job_id: String,
    pub receipt_generation: u64,
    pub attempt: u32,
    pub kernel_incarnation: String,
    pub memstore_incarnation: String,
}

impl std::fmt::Debug for InternalRunKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InternalRunKey")
            .field("task_kind", &self.task_kind)
            .field("project_digest_len", &self.project_digest.len())
            .field("job_id_len", &self.job_id.len())
            .field("receipt_generation", &self.receipt_generation)
            .field("attempt", &self.attempt)
            .finish()
    }
}

impl InternalRunKey {
    fn meta_bytes(&self) -> usize {
        self.task_kind
            .len()
            .saturating_add(self.project_digest.len())
            .saturating_add(self.job_id.len())
            .saturating_add(self.kernel_incarnation.len())
            .saturating_add(self.memstore_incarnation.len())
            .saturating_mul(SESSION_IDENTITY_COPIES)
            .saturating_add(KEY_META_OVERHEAD_BYTES)
    }

    /// Every field is bounded so the key's retained charge stays within the derivation the budget was sized for.
    fn validate(&self) -> Result<(), RequestError> {
        let fields = [
            &self.task_kind,
            &self.project_digest,
            &self.job_id,
            &self.kernel_incarnation,
            &self.memstore_incarnation,
        ];
        if fields
            .iter()
            .any(|field| field.is_empty() || field.len() > MAX_INTERNAL_KEY_FIELD_BYTES)
        {
            return Err(app(
                "invalid_request",
                "an internal run key field is empty or too long",
            ));
        }
        Ok(())
    }
}

/// The index key. A public session and an internal run are different variants, so no string a public caller presents can name an internal run through status, cancel, delete, or subscribe.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum RunKey {
    Public(SessionKey),
    Internal(InternalRunKey),
}

impl RunKey {
    fn meta_bytes(&self) -> usize {
        match self {
            Self::Public(key) => key.meta_bytes(),
            Self::Internal(key) => key.meta_bytes(),
        }
    }

    fn is_public(&self, key: &SessionKey) -> bool {
        matches!(self, Self::Public(own) if own == key)
    }
}

/// The one-shot erased launch: given the run's event sink and cancellation token, it produces the backend future. The public path wraps the supervisor's backend and request in one; the MemoryReviewer supplies its own with its real dependencies.
pub type Launch = Box<dyn FnOnce(EventSink, CancellationToken) -> BackendFuture + Send + 'static>;

fn app(code: &'static str, message: &str) -> RequestError {
    RequestError {
        code,
        message: message.to_owned(),
    }
}

fn closed_error() -> RequestError {
    app("cancelled", "the host is shutting down")
}

const CUTOFF_MESSAGE: &str = "execution cutoff reached";
const SHUTDOWN_MESSAGE: &str = "host shutdown";
/// Longest an internal launch may run on after its token is cancelled before the supervisor aborts its task and reports the teardown unproven. Public backends keep their own cooperative teardown.
pub const INTERNAL_LAUNCH_ABORT_GRACE: Duration = Duration::from_secs(5);
/// Longest any one field of an [`InternalRunKey`] may be.
pub const MAX_INTERNAL_KEY_FIELD_BYTES: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Status {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Self::Queued => protocol::STATUS_QUEUED,
            Self::Running => protocol::STATUS_RUNNING,
            Self::Completed => protocol::STATUS_COMPLETED,
            Self::Failed => protocol::STATUS_FAILED,
            Self::Cancelled => protocol::STATUS_CANCELLED,
        }
    }
}

/// `finish` uses first-terminal-append-wins, so completion cannot overwrite cancellation.
enum TerminalOutcome {
    Backend(BackendTerminal),
    Cancelled { message: &'static str },
}

// Allows adoption after an early terminal, but never two accounting owners for one run.
enum ObservationSlot {
    Open,
    Watching(UsageReceipt),
    Ready(RunObservation),
    Taken,
}

impl ObservationSlot {
    fn claim(&mut self) -> Option<UsageReceipt> {
        let ready = match self {
            Self::Open => None,
            Self::Ready(observation) => Some(*observation),
            Self::Watching(_) | Self::Taken => return None,
        };
        let receipt = UsageReceipt::pending();
        if let Some(observation) = ready {
            receipt.settle(observation);
            *self = Self::Taken;
        } else {
            *self = Self::Watching(receipt.clone());
        }
        Some(receipt)
    }

    fn settle(&mut self, observation: RunObservation) {
        match self {
            Self::Open => *self = Self::Ready(observation),
            Self::Watching(receipt) => {
                receipt.settle(observation);
                *self = Self::Taken;
            }
            Self::Ready(_) | Self::Taken => {}
        }
    }
}

/// The part of the existing terminal headroom reserved for bounded usage metadata.
pub const USAGE_META_HEADROOM_BYTES: usize = 192;
const _: () = assert!(
    std::mem::size_of::<ObservationSlot>()
        + std::mem::size_of::<Option<TokenUsage>>()
        + 2 * std::mem::size_of::<bool>()
        + std::mem::size_of::<std::sync::OnceLock<RunObservation>>()
        + std::mem::size_of::<ChildRelease>()
        + std::mem::size_of::<std::sync::Weak<Run>>()
        + 4 * std::mem::size_of::<usize>()
        <= USAGE_META_HEADROOM_BYTES
);

struct RunState {
    status: Status,
    /// `Arc` lets subscribers clone replay frames without copying bytes; only a terminal append closes the log.
    /// Each replay frame retains its own byte charge while subscriber clones retain the frame.
    replay: Vec<Arc<ReplayFrame>>,
    /// Only backend-event bytes count toward `replay_bytes`; `run_started` and terminal units use pre-charged terminal headroom.
    replay_bytes: usize,
    started_appended: bool,
    terminal_appended: bool,
    usage: Option<TokenUsage>,
    child_released: bool,
    earlier_child_released: bool,
    observation: ObservationSlot,
    subscriber_count: usize,
    /// The run task has fully stopped (backend returned or never started).
    /// Cancel and delete wait for `work_done` so no backend work outlives their completion.
    /// completion (R10).
    work_done: bool,
    /// `work_unresolved` means the backend could not prove its process tree stopped; descendants may still execute a billable request.
    /// `work_done` does not prove descendants stopped; they may still execute a billable request.
    /// Cancel and delete report failure if descendants may still execute a billable request.
    work_unresolved: bool,
    /// `cleanup_unresolved` means the backend could not remove the run's private files; caller-private prompt material may remain on disk.
    /// The latch survives the cancellation terminal replacing the backend terminal that carried the failure text.
    cleanup_unresolved: bool,
    /// `record_unresolved` means the backend could not remove the run's crash-ownership record, which outlives the run in the registry.
    record_unresolved: bool,
    /// `purged` removes the run from both indices; subscribers detach instead of replaying its log.
    /// A subscriber-held frame retains its charge until the subscriber drops it.
    purged: bool,
    completed_at: Option<Instant>,
    /// The message of a committed cancellation terminal, so an internal handle can tell a cutoff from a coordinator cancel or a host shutdown.
    cancel_reason: Option<&'static str>,
    /// `run_permit` is held from admission through terminal commitment, enforcing the run cap.
    run_permit: Option<OwnedSemaphorePermit>,
    /// `base_charge` covers immutable request bytes, key metadata, and terminal headroom.
    /// `base_charge` shrinks to the retained remainder at terminal commitment.
    base_charge: ByteCharge,
}

/// `ReplayFrame` retains encoded bytes and their `ByteCharge`, so held frames remain accounted.
/// The `Arc` owns both the bytes and their charge, so purging releases only unheld frames.
/// Between `Subscription::next()` and the stream write, a subscriber-held frame remains charged.
/// The byte budget returns only when the last holder drops the frame.
pub struct ReplayFrame {
    bytes: Box<[u8]>,
    _charge: ByteCharge,
}

impl ReplayFrame {
    fn uncharged(bytes: Vec<u8>) -> Arc<Self> {
        Arc::new(Self {
            bytes: bytes.into(),
            _charge: ByteCharge::none(),
        })
    }
}

impl std::ops::Deref for ReplayFrame {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

impl std::fmt::Debug for ReplayFrame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReplayFrame")
            .field("len", &self.bytes.len())
            .finish()
    }
}

struct Run {
    run_id: String,
    key: RunKey,
    /// `fingerprint` is the SHA-256 of the exact `session.send` body bytes.
    /// byte-identical resend matches, anything else conflicts.
    fingerprint: [u8; 32],
    state: Mutex<RunState>,
    notify: Notify,
    cancel: CancellationToken,
}

/// A tombstone blocks session resurrection until retention expires and keeps its metadata charged.
struct Tombstone {
    created_at: Instant,
    _charge: ByteCharge,
}

enum SessionEntry {
    Live(Arc<Run>),
    Tombstone(Tombstone),
}

struct Index {
    sessions: HashMap<RunKey, SessionEntry>,
    runs: HashMap<String, Arc<Run>>,
    next_seq: u64,
    closed: bool,
}

/// `Released` detaches charges, permits, replay buffers, and tombstones under the index lock.
/// `Released` releases detached resources only after dropping the index lock to avoid waiter-lock nesting.
#[derive(Default)]
struct Released {
    charges: Vec<ByteCharge>,
    permits: Vec<OwnedSemaphorePermit>,
    replays: Vec<Vec<Arc<ReplayFrame>>>,
    tombstones: Vec<Tombstone>,
}

struct Inner {
    limits: ModelExecutionLimits,
    backend: Arc<dyn LlmExecutionBackend>,
    /// Each run ID includes a random per-incarnation fence, so a stale ID from a previous process resolves to `missing`, never a live run.
    /// (R11/KTD12).
    incarnation: String,
    index: Mutex<Index>,
    commands: Arc<Semaphore>,
    run_slots: Arc<Semaphore>,
    subscribers: Arc<Semaphore>,
    backends: Arc<Semaphore>,
    /// ModelExecution retains a nonblocking 64 MiB reservation.
    /// Ingress bodies and parser scratch use host charges.
    retained: ByteBudget,
    tracker: TaskTracker,
    closing: CancellationToken,
    /// Runs whose backend could not prove process-group teardown, counted once per run.
    /// The count survives terminal-cap eviction and retention expiry so `shutdown` cannot lose a verdict the index no longer holds.
    unresolved_runs: AtomicUsize,
    /// Runs whose backend could not remove their private files, counted once per run.
    /// The count survives terminal-cap eviction and retention expiry so shutdown reporting cannot lose the residue verdict.
    cleanup_unresolved_runs: AtomicUsize,
    /// Runs whose crash-ownership record could not be removed, counted once per run.
    record_unresolved_runs: AtomicUsize,
}

/// Tests use this read-only capacity snapshot to prove every permit and byte charge returns exactly to baseline across all failure paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupervisorMetrics {
    pub free_command_permits: usize,
    pub free_run_slots: usize,
    pub free_subscriber_permits: usize,
    pub free_backend_permits: usize,
    pub retained_bytes_available: usize,
    pub retained_bytes_capacity: usize,
    pub sessions: usize,
    pub live_runs: usize,
    pub tombstones: usize,
    /// Internal runs among `sessions` and `live_runs`.
    pub internal_runs: usize,
}

pub struct Supervisor {
    inner: Arc<Inner>,
}

/// Every index operation recovers the index lock from poisoning.
/// as `local_embeddings::jobs::JobTable::lock_jobs`.
fn lock_index(inner: &Inner) -> MutexGuard<'_, Index> {
    inner
        .index
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_run(run: &Run) -> MutexGuard<'_, RunState> {
    run.state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Supervisor {
    pub fn new(backend: Arc<dyn LlmExecutionBackend>) -> Self {
        Self::with_limits(backend, ModelExecutionLimits::default())
    }

    /// Tests use shrunken caps to reach eviction, overflow, and saturation without materializing production-sized state.
    pub fn with_limits(
        backend: Arc<dyn LlmExecutionBackend>,
        limits: ModelExecutionLimits,
    ) -> Self {
        let mut nonce = [0u8; 8];
        // `incarnation` prevents deterministic run-ID collisions when sequence numbers restart.
        getrandom::getrandom(&mut nonce).expect("OS entropy for the run incarnation");
        Self {
            inner: Arc::new(Inner {
                backend,
                incarnation: nonce.iter().map(|b| format!("{b:02x}")).collect(),
                index: Mutex::new(Index {
                    sessions: HashMap::new(),
                    runs: HashMap::new(),
                    next_seq: 1,
                    closed: false,
                }),
                commands: Arc::new(Semaphore::new(limits.max_command_callbacks)),
                run_slots: Arc::new(Semaphore::new(limits.max_active_runs)),
                subscribers: Arc::new(Semaphore::new(limits.max_total_subscribers)),
                backends: Arc::new(Semaphore::new(limits.max_backend_processes)),
                retained: ByteBudget::new(limits.max_retained_bytes),
                tracker: TaskTracker::new(),
                closing: CancellationToken::new(),
                unresolved_runs: AtomicUsize::new(0),
                cleanup_unresolved_runs: AtomicUsize::new(0),
                record_unresolved_runs: AtomicUsize::new(0),
                limits,
            }),
        }
    }

    /// [`super::backend::LlmExecutionBackend::missing_runner`] of the host's backend.
    pub fn missing_runner(&self, harness: Harness) -> Option<RunnerQuestion> {
        self.inner.backend.missing_runner(harness)
    }

    /// The host's backend, for a probe that can outlast its caller: it then keeps this and not the supervisor.
    pub(super) fn backend(&self) -> Arc<dyn LlmExecutionBackend> {
        Arc::clone(&self.inner.backend)
    }

    pub fn metrics(&self) -> SupervisorMetrics {
        let inner = &self.inner;
        let index = lock_index(inner);
        let tombstones = index
            .sessions
            .values()
            .filter(|entry| matches!(entry, SessionEntry::Tombstone(_)))
            .count();
        let internal_runs = index
            .sessions
            .keys()
            .filter(|key| matches!(key, RunKey::Internal(_)))
            .count();
        SupervisorMetrics {
            free_command_permits: inner.commands.available_permits(),
            free_run_slots: inner.run_slots.available_permits(),
            free_subscriber_permits: inner.subscribers.available_permits(),
            free_backend_permits: inner.backends.available_permits(),
            retained_bytes_available: inner.retained.available(),
            retained_bytes_capacity: inner.retained.capacity(),
            sessions: index.sessions.len(),
            live_runs: index.runs.len(),
            tombstones,
            internal_runs,
        }
    }

    /// One non-subscription command slot is held by RAII for the callback.
    /// `try_acquire` rejects immediately instead of waiting behind blocked settlement.
    fn command_permit(&self) -> Result<OwnedSemaphorePermit, RequestError> {
        Arc::clone(&self.inner.commands)
            .try_acquire_owned()
            .map_err(|_| app("queue_full", "command callback capacity is exhausted"))
    }

    ///
    /// Admission acquires the command permit, candidate active-run reservation, and retained-byte reservation before publishing both indices under the lock.
    /// `session.send` publishes neither index unless both reservations succeed.
    /// The spawned run task, not admission, waits for a backend permit.
    /// The stored fingerprint uses the exact request bytes in `body`.
    /// The stored fingerprint makes byte-identical retries idempotent.
    /// Resolves a `send` whose outcome is already fixed by the session's existing state — a byte-identical resend of a live run, a conflicting live run, a deletion tombstone, or a closed index — without admitting anything.
    /// These outcomes cannot create a new admission, so a caller must reach them even when the harness has become unavailable or the route's credential fingerprint is stale; availability and credential gates apply only to a genuinely new run.
    pub fn existing_session_outcome(
        &self,
        key: &SessionKey,
        body: &[u8],
    ) -> Option<Result<String, RequestError>> {
        let fingerprint: [u8; 32] = Sha256::digest(body).into();
        // Declared before the lock so releases drop after it, matching `send`.
        let mut released = Released::default();
        let mut index = lock_index(&self.inner);
        if index.closed {
            return Some(Err(closed_error()));
        }
        self.sweep_expired(&mut index, &mut released);
        match index.sessions.get(&RunKey::Public(key.clone())) {
            Some(SessionEntry::Live(run)) if run.fingerprint == fingerprint => {
                Some(Ok(run.run_id.clone()))
            }
            Some(SessionEntry::Live(_)) => Some(Err(app(
                "idempotency_conflict",
                "the session already holds a different immutable run",
            ))),
            Some(SessionEntry::Tombstone(_)) => Some(Err(app(
                "session_deleted",
                "the session was deleted and cannot be reused yet",
            ))),
            None => None,
        }
    }

    pub fn send(
        &self,
        key: &SessionKey,
        request: SendRequest,
        body: &[u8],
    ) -> Result<String, RequestError> {
        let inner = &self.inner;
        let _command = self.command_permit()?;
        let fingerprint: [u8; 32] = Sha256::digest(body).into();
        let base_bytes = request
            .retained_bytes()
            .saturating_add(key.meta_bytes())
            .saturating_add(TERMINAL_HEADROOM_BYTES);

        // Admission sweeps expired entries outside the lock and retries once under retained-byte pressure.
        let (run_permit, charge) = self.reserve(base_bytes);

        // Rust drops the guard before the candidate reservation because the candidate reservation is declared first.
        let mut released = Released::default();
        let mut index = lock_index(inner);
        if index.closed {
            return Err(closed_error());
        }
        self.sweep_expired(&mut index, &mut released);
        let run_key = RunKey::Public(key.clone());
        // Admission checks byte-identical requests for deduplication before checking capacity.
        // A resend of an existing run returns its ID even when every candidate reservation fails.
        match index.sessions.get(&run_key) {
            Some(SessionEntry::Live(run)) => {
                return if run.fingerprint == fingerprint {
                    Ok(run.run_id.clone())
                } else {
                    Err(app(
                        "idempotency_conflict",
                        "the session already holds a different immutable run",
                    ))
                };
            }
            Some(SessionEntry::Tombstone(_)) => {
                // A late send cannot resurrect a deleted session while its tombstone is retained.
                return Err(app(
                    "session_deleted",
                    "the session was deleted and cannot be reused yet",
                ));
            }
            None => {}
        }
        let Some(run_permit) = run_permit else {
            return Err(app("queue_full", "active-run capacity is exhausted"));
        };
        let Some(charge) = charge else {
            return Err(app("queue_full", "retained-byte capacity is exhausted"));
        };

        let run = self.admit(
            &mut index,
            run_key,
            fingerprint,
            run_permit,
            charge,
            base_bytes,
        );
        let run_id = run.run_id.clone();
        // Holding the index lock while spawning prevents shutdown from closing the tracker before every visible run task registers.
        // Shutdown sets `closed` under the index lock before closing the tracker.
        // The tracker drain waits for every run task registered while the index lock is held.
        let backend = Arc::clone(&inner.backend);
        let backend_request = BackendRequest {
            prompt: request.prompt,
            system: request.system,
            provider: request.provider,
            model: request.model,
            max_output_tokens: request.max_output_tokens,
            harness: key.harness,
            session: key.session.clone(),
            run_id: run_id.clone(),
        };
        self.spawn_run(
            run,
            Box::new(move |sink, cancel| backend.execute(backend_request, sink, cancel)),
            None,
        );
        Ok(run_id)
    }

    /// Publishes a queued run in both indices under the index lock the caller holds.
    fn admit(
        &self,
        index: &mut Index,
        key: RunKey,
        fingerprint: [u8; 32],
        run_permit: OwnedSemaphorePermit,
        mut charge: ByteCharge,
        base_bytes: usize,
    ) -> Arc<Run> {
        let seq = index.next_seq;
        index.next_seq += 1;
        let run_id = format!("model_execution-{}-{seq}", self.inner.incarnation);
        let run = Arc::new(Run {
            run_id: run_id.clone(),
            key: key.clone(),
            fingerprint,
            state: Mutex::new(RunState {
                status: Status::Queued,
                replay: Vec::new(),
                replay_bytes: 0,
                started_appended: false,
                terminal_appended: false,
                usage: None,
                child_released: false,
                earlier_child_released: false,
                observation: ObservationSlot::Open,
                subscriber_count: 0,
                work_done: false,
                work_unresolved: false,
                cleanup_unresolved: false,
                record_unresolved: false,
                purged: false,
                completed_at: None,
                cancel_reason: None,
                run_permit: Some(run_permit),
                base_charge: charge.split_or_take(base_bytes),
            }),
            notify: Notify::new(),
            cancel: CancellationToken::new(),
        });
        index
            .sessions
            .insert(key, SessionEntry::Live(Arc::clone(&run)));
        index.runs.insert(run_id, Arc::clone(&run));
        run
    }

    /// Whether `key` names a live or retained internal run, which [`Self::launch_internal`] would refuse. A launch that never reached its ledger row is retained like any other, so a caller allocating attempt keys probes past them.
    pub fn internal_run_exists(&self, key: &InternalRunKey) -> bool {
        lock_index(&self.inner)
            .sessions
            .contains_key(&RunKey::Internal(key.clone()))
    }

    /// Admits one MemoryReviewer attempt as an internal run and spawns its launch under the same run slots, backend permits, retained bytes, task tracker, and shutdown as public runs. `request_bytes` is the prepared request's retained size, charged like a public request; text the launch emits through its sink counts against the per-run replay cap but is not retained. The backend-permit wait ends at `cutoff`; a run that has not started by then terminates as cancelled without ever calling `launch`, and one that has started has its token cancelled at `cutoff`. An internal key admits exactly one run while that run is retained; a second launch under it is refused. No command permit is taken: internal admission must not consume the public callback budget, and the run slot is what bounds it.
    pub fn launch_internal(
        &self,
        key: InternalRunKey,
        request_bytes: usize,
        cutoff: Instant,
        launch: Launch,
    ) -> Result<InternalRun, RequestError> {
        key.validate()?;
        let inner = &self.inner;
        let base_bytes = request_bytes
            .saturating_add(key.meta_bytes())
            .saturating_add(TERMINAL_HEADROOM_BYTES);
        let (run_permit, charge) = self.reserve(base_bytes);
        let mut released = Released::default();
        let mut index = lock_index(inner);
        if index.closed {
            return Err(closed_error());
        }
        self.sweep_expired(&mut index, &mut released);
        let run_key = RunKey::Internal(key);
        if index.sessions.contains_key(&run_key) {
            return Err(app(
                "internal_run_exists",
                "the attempt identity already names a run",
            ));
        }
        let Some(run_permit) = run_permit else {
            return Err(app("queue_full", "active-run capacity is exhausted"));
        };
        let Some(charge) = charge else {
            return Err(app("queue_full", "retained-byte capacity is exhausted"));
        };
        // An internal key admits one run, so no request fingerprint is compared for it.
        let run = self.admit(
            &mut index, run_key, [0u8; 32], run_permit, charge, base_bytes,
        );
        self.spawn_run(Arc::clone(&run), launch, Some(cutoff));
        Ok(InternalRun {
            inner: Arc::clone(inner),
            run,
            cutoff,
        })
    }

    /// The candidate run slot and retained-byte reservation admission takes before the index lock, retrying the charge once after a pressure sweep.
    fn reserve(&self, base_bytes: usize) -> (Option<OwnedSemaphorePermit>, Option<ByteCharge>) {
        let inner = &self.inner;
        let run_permit = Arc::clone(&inner.run_slots).try_acquire_owned().ok();
        let charge = match inner.retained.try_charge(base_bytes) {
            Some(charge) => Some(charge),
            None => {
                self.pressure_sweep();
                inner.retained.try_charge(base_bytes)
            }
        };
        (run_permit, charge)
    }

    /// A known run reports its state verbatim; all other run IDs report `missing`.
    /// Foreign-incarnation, expired, evicted, deleted, and unknown run IDs report `missing`.
    pub fn status(&self, key: &SessionKey, run_id: &str) -> Result<&'static str, RequestError> {
        let _command = self.command_permit()?;
        let mut released = Released::default();
        let mut index = lock_index(&self.inner);
        if index.closed {
            return Err(closed_error());
        }
        self.sweep_expired(&mut index, &mut released);
        match index.runs.get(run_id) {
            // Run IDs are sequential within an incarnation; callers must not distinguish runs outside their bound session from unknown runs.
            // A leaked run ID makes adjacent IDs guessable, so runs outside the caller's bound session report `missing`.
            Some(run) if run.key.is_public(key) => Ok(lock_run(run).status.as_str()),
            _ => Ok(protocol::STATUS_MISSING),
        }
    }

    /// Lets the daemon's owning producer adopt the exact acknowledged run's observation once.
    /// The handle retains neither the run nor replay and never waits for a terminal. This is a
    /// local API; public `session.send` and `run.subscribe` do not claim an accounting owner.
    pub fn claim_usage(&self, key: &SessionKey, run_id: &str) -> Option<UsageReceipt> {
        let index = lock_index(&self.inner);
        if index.closed {
            return None;
        }
        let run = index
            .runs
            .get(run_id)
            .filter(|run| run.key.is_public(key))?;
        let mut state = lock_run(run);
        state.observation.claim()
    }

    /// A successful cancel resolves only after the run's task has fully stopped, so no backend work outlives it.
    /// An unknown, expired, or already-terminal run succeeds without effect.
    /// overwritten.
    pub async fn cancel(&self, key: &SessionKey, run_id: &str) -> Result<(), RequestError> {
        let _command = self.command_permit()?;
        self.stop(run_id, Some(key)).await
    }

    /// [`Self::cancel`] for the daemon itself, which wrote `run_id` down when the host took the run. A local API: it takes no place of the public command callbacks, so a host that is asked for too much at once refuses no end of a run, and one that waits for a backend permit never starts. It goes by the run ID alone, which no other run of any process has.
    pub async fn end(&self, run_id: &str) -> Result<(), RequestError> {
        self.stop(run_id, None).await
    }

    /// [`Self::end`] for a run whose ID the daemon was never told, since the answer to its send was lost. Each run has a session of its own. Where the session has no run yet it gets a tombstone, so a send that is still under way is refused when it arrives.
    pub async fn end_session(&self, key: &SessionKey) -> Result<(), RequestError> {
        let run_id = {
            let mut released = Released::default();
            let mut index = lock_index(&self.inner);
            if index.closed {
                return Err(closed_error());
            }
            self.sweep_expired(&mut index, &mut released);
            let run_key = RunKey::Public(key.clone());
            match index.sessions.get(&run_key) {
                Some(SessionEntry::Live(run)) => run.run_id.clone(),
                Some(SessionEntry::Tombstone(_)) => return Ok(()),
                None => {
                    let charge = self.inner.retained.try_charge(key.meta_bytes());
                    self.install_tombstone(&mut index, &run_key, charge, &mut released);
                    return Ok(());
                }
            }
        };
        self.end(&run_id).await
    }

    /// Installs an uncharged tombstone where `charge` is `None` rather than omit the deletion guard.
    fn install_tombstone(
        &self,
        index: &mut Index,
        run_key: &RunKey,
        charge: Option<ByteCharge>,
        released: &mut Released,
    ) {
        let tombstone = Tombstone {
            created_at: Instant::now(),
            _charge: charge.unwrap_or_else(ByteCharge::none),
        };
        let entry = SessionEntry::Tombstone(tombstone);
        index.sessions.insert(run_key.clone(), entry);
        // Run the terminal-session cap with the new tombstone protected so the cap cannot evict it.
        enforce_terminal_cap(&self.inner, index, "", Some(run_key), released);
    }

    async fn stop(&self, run_id: &str, key: Option<&SessionKey>) -> Result<(), RequestError> {
        let run = {
            let mut released = Released::default();
            let mut index = lock_index(&self.inner);
            if index.closed {
                return Err(closed_error());
            }
            self.sweep_expired(&mut index, &mut released);
            // A run outside the bound session cancels nothing and returns the unknown-run no-op.
            index
                .runs
                .get(run_id)
                .filter(|run| key.is_none_or(|key| run.key.is_public(key)))
                .cloned()
        };
        let Some(run) = run else { return Ok(()) };
        run.cancel.cancel();
        finish(
            &self.inner,
            &run,
            TerminalOutcome::Cancelled {
                message: "run cancelled",
            },
        );
        wait_work_done(&run).await;
        Self::settlement_error(&run)
    }

    /// Cancels a live run, waits for its task, purges replay and charges, and installs a bounded tombstone.
    /// Delete installs a bounded tombstone; a second delete has no effect.
    /// A replacement run admitted before delete installs its tombstone belongs to the deleted session, so delete cancels it too.
    pub async fn delete(&self, key: &SessionKey) -> Result<(), RequestError> {
        let _command = self.command_permit()?;
        self.purge(key).await
    }

    /// [`Self::delete`] for the daemon itself, as [`Self::end`] is its `cancel`: no place of the public command callbacks is taken.
    pub async fn purge(&self, key: &SessionKey) -> Result<(), RequestError> {
        let mut run = {
            let mut released = Released::default();
            let mut index = lock_index(&self.inner);
            if index.closed {
                return Err(closed_error());
            }
            self.sweep_expired(&mut index, &mut released);
            match index.sessions.get(&RunKey::Public(key.clone())) {
                Some(SessionEntry::Live(run)) => Arc::clone(run),
                // Deleting a tombstoned or nonexistent session succeeds without purging state.
                Some(SessionEntry::Tombstone(_)) | None => return Ok(()),
            }
        };
        let run_key = RunKey::Public(key.clone());
        // Reserve tombstone capacity before waiting so eviction cannot consume the deletion guard's budget.
        let mut reserved_tombstone = self.inner.retained.try_charge(key.meta_bytes());
        let mut settlement = SettlementFlags::default();
        // Each iteration needs a racing admission in the window between eviction and this lock reacquisition; the tombstone installed on exit closes that window.
        loop {
            run.cancel.cancel();
            finish(
                &self.inner,
                &run,
                TerminalOutcome::Cancelled {
                    message: "session deleted",
                },
            );
            wait_work_done(&run).await;
            settlement.absorb(&run);

            let mut released = Released::default();
            let mut index = lock_index(&self.inner);
            // Shutdown may have drained the index during the wait; never publish state into a closed index.
            // `reserved_tombstone` releases its bytes on drop.
            if index.closed {
                drop(index);
                return Err(closed_error());
            }
            // Only the delete that still owns `run` purges it, preventing double release.
            let same_run = matches!(
                index.sessions.get(&run_key),
                Some(SessionEntry::Live(current)) if Arc::ptr_eq(current, &run)
            );
            if same_run {
                if let Some(charge) = reserved_tombstone.take() {
                    released.charges.push(charge);
                }
                index.sessions.remove(&run_key);
                index.runs.remove(&run.run_id);
                let mut state = lock_run(&run);
                state.purged = true;
                // Splitting `state.base_charge` under the index lock prevents a budget gap while replacing the run with a tombstone.
                let tombstone_charge = state.base_charge.split_or_take(key.meta_bytes());
                released.charges.push(std::mem::replace(
                    &mut state.base_charge,
                    ByteCharge::none(),
                ));
                released.replays.push(std::mem::take(&mut state.replay));
                drop(state);
                index.sessions.insert(
                    run_key.clone(),
                    SessionEntry::Tombstone(Tombstone {
                        created_at: Instant::now(),
                        _charge: tombstone_charge,
                    }),
                );
                run.notify.notify_waiters();
                drop(index);
                break;
            }
            match index.sessions.get(&run_key) {
                None => {
                    // Install a tombstone if `run` was removed during `wait_work_done` so the deletion guard remains present.
                    // Use the reservation taken before the wait because the removed run's charges have already been released.
                    let charge = reserved_tombstone
                        .take()
                        .or_else(|| self.inner.retained.try_charge(key.meta_bytes()));
                    self.install_tombstone(&mut index, &run_key, charge, &mut released);
                    drop(index);
                    break;
                }
                // A concurrent delete already installed the deletion guard.
                Some(SessionEntry::Tombstone(_)) => {
                    if let Some(charge) = reserved_tombstone.take() {
                        released.charges.push(charge);
                    }
                    drop(index);
                    break;
                }
                // A replacement admitted after eviction removed `run` during the wait belongs to the deleted session; cancel it too.
                Some(SessionEntry::Live(replacement)) => {
                    run = Arc::clone(replacement);
                    drop(index);
                }
            }
        }
        // Retained bytes remain bounded whether tombstone charging succeeds or fails.
        settlement.error()
    }

    /// `work_done` proves only that the run task returned, not that the backend process tree stopped or its private files were removed.
    fn settlement_error(run: &Arc<Run>) -> Result<(), RequestError> {
        let mut flags = SettlementFlags::default();
        flags.absorb(run);
        flags.error()
    }

    /// Dropping `Subscription` does not cancel the run.
    pub fn subscribe(&self, key: &SessionKey) -> Result<Subscription, RequestError> {
        let total = Arc::clone(&self.inner.subscribers)
            .try_acquire_owned()
            .map_err(|_| app("queue_full", "total subscriber capacity is exhausted"))?;
        let mut released = Released::default();
        let mut index = lock_index(&self.inner);
        if index.closed {
            return Err(closed_error());
        }
        self.sweep_expired(&mut index, &mut released);
        let run = match index.sessions.get(&RunKey::Public(key.clone())) {
            Some(SessionEntry::Live(run)) => Arc::clone(run),
            Some(SessionEntry::Tombstone(_)) => {
                return Err(app("session_deleted", "the session was deleted"));
            }
            None => return Err(app("run_missing", "the session has no run to subscribe to")),
        };
        let mut state = lock_run(&run);
        if state.subscriber_count >= self.inner.limits.max_subscribers_per_run {
            // The total permit drops after the guards, so rejecting a run cannot leak a total slot.
            return Err(app(
                "queue_full",
                "per-run subscriber capacity is exhausted",
            ));
        }
        state.subscriber_count += 1;
        drop(state);
        drop(index);
        Ok(Subscription {
            run,
            cursor: 0,
            closing: self.inner.closing.clone(),
            _total: total,
        })
    }

    /// Drains everything:
    /// Shutdown cancels queued and running backend work, waits for all run tasks, wakes every subscriber, and releases retained state.
    /// After shutdown, the metrics snapshot equals the construction baseline.
    ///
    /// Returns the number of runs with unproven process-group teardown in `work_unresolved`.
    /// Local state is released even when process-group teardown is unproven.
    /// A drained supervisor does not prove that harness process trees stopped.
    /// The component must not report a clean shutdown while provider work may still be running.
    pub async fn shutdown(&self) -> usize {
        let inner = &self.inner;
        inner.closing.cancel();
        let runs: Vec<Arc<Run>> = {
            let mut index = lock_index(inner);
            index.closed = true;
            index.runs.values().cloned().collect()
        };
        for run in &runs {
            run.cancel.cancel();
        }
        inner.tracker.close();
        inner.tracker.wait().await;
        // Read after the tracker drain because every backend task has returned and each run's teardown verdict is final.
        // The counter, not the index, is authoritative: a run evicted by the terminal cap or expired by retention keeps its verdict here.
        let unresolved = inner.unresolved_runs.load(Ordering::Relaxed);
        let mut released = Released::default();
        let mut index = lock_index(inner);
        let sessions: Vec<RunKey> = index.sessions.keys().cloned().collect();
        for key in sessions {
            remove_session(&mut index, &key, &mut released);
        }
        debug_assert!(index.runs.is_empty(), "every run is session-owned");
        index.runs.clear();
        unresolved
    }

    /// Counts runs whose private files could not be removed, once per run.
    /// The counter is final only after `shutdown` drains the task tracker; the component reads it to refuse a clean shutdown while caller-private prompt material may remain on disk.
    pub fn cleanup_unresolved_runs(&self) -> usize {
        self.inner.cleanup_unresolved_runs.load(Ordering::Relaxed)
    }

    /// Counts runs whose crash-ownership record could not be removed, once per run.
    /// The counter is final only after `shutdown` drains the task tracker.
    pub fn record_unresolved_runs(&self) -> usize {
        self.inner.record_unresolved_runs.load(Ordering::Relaxed)
    }

    /// The sweep releases expired retained entries so their charges cannot wedge the budget.
    /// Release detached charges before retrying so their budget is available.
    fn pressure_sweep(&self) {
        let mut released = Released::default();
        let mut index = lock_index(&self.inner);
        self.sweep_expired(&mut index, &mut released);
    }

    fn sweep_expired(&self, index: &mut Index, released: &mut Released) {
        sweep_for(&self.inner, index, released);
        // Subscribers can pin every eviction, leaving retained state.
        // The sweep may evict every terminal entry.
        // An empty id matches no entry.
        enforce_terminal_cap(&self.inner, index, "", None, released);
    }

    /// Spawns the run task. `cutoff`, when present, bounds the wait for a backend permit, is rechecked once the permit is held, and cancels the launch's token if the launch is still running when it passes; a launch that ignores that token is aborted after [`INTERNAL_LAUNCH_ABORT_GRACE`]. Public runs pass no cutoff and keep their backends' cooperative teardown.
    fn spawn_run(&self, run: Arc<Run>, launch: Launch, cutoff: Option<Instant>) {
        let inner = Arc::clone(&self.inner);
        self.inner.tracker.spawn(async move {
            // `DoneGuard` marks `work_done` even if the task panics or is aborted.
            // cancel and delete waiters can never hang on a lost task.
            let _done = DoneGuard {
                run: Arc::clone(&run),
            };
            let cutoff_reached = async {
                match cutoff {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            };
            let permit = tokio::select! {
                biased;
                () = inner.closing.cancelled() => {
                    finish(&inner, &run, TerminalOutcome::Cancelled { message: SHUTDOWN_MESSAGE });
                    return;
                }
                () = run.cancel.cancelled() => {
                    finish(&inner, &run, TerminalOutcome::Cancelled { message: "run cancelled" });
                    return;
                }
                () = cutoff_reached => {
                    finish(&inner, &run, TerminalOutcome::Cancelled { message: CUTOFF_MESSAGE });
                    return;
                }
                permit = Arc::clone(&inner.backends).acquire_owned() => permit,
            };
            let Ok(_backend_permit) = permit else {
                finish(
                    &inner,
                    &run,
                    TerminalOutcome::Cancelled {
                        message: SHUTDOWN_MESSAGE,
                    },
                );
                return;
            };
            // The permit branch can win in the same poll that fires shutdown, cancellation, or the cutoff; the recheck keeps such a run from launching.
            if let Some(message) = stop_reason(&inner, &run, cutoff) {
                finish(&inner, &run, TerminalOutcome::Cancelled { message });
                return;
            }
            if !begin_running(&run) {
                // A queued cancelled or deleted run already has a committed terminal.
                // The committed terminal prevents the backend from starting.
                return;
            }
            // The task releases the request-byte charge when the backend task ends, not when a terminal commits.
            // A cancelled run can commit its terminal before backend teardown.
            // Releasing the charge early would admit replacements while the old prompt still occupies capacity.
            let _request_charge = {
                let mut state = lock_run(&run);
                state
                    .base_charge
                    .split_excess(run.key.meta_bytes().saturating_add(TERMINAL_HEADROOM_BYTES))
            };
            let sink_inner = Arc::clone(&inner);
            let sink_run = Arc::clone(&run);
            let dispatch_run = Arc::downgrade(&run);
            let sink = EventSink::new(Arc::new(move |event| {
                append_event(&sink_inner, &sink_run, event)
            }))
            .with_child_release(Arc::new(
                move |release: &mut dyn FnMut() -> bool| {
                    let Some(run) = dispatch_run.upgrade() else {
                        return false;
                    };
                    let mut state = lock_run(&run);
                    if state.terminal_appended || state.purged || run.cancel.is_cancelled() {
                        return false;
                    }
                    // Finish cannot settle as unsent between releasing the barrier and seeing its mark.
                    let released = release();
                    state.child_released |= released;
                    released
                },
            ));
            // The host runs the launch in a tracked task so panics become join errors.
            // Without join-error handling, a backend panic could leave the run `running` and retain its active-run slot.
            let backend_cancel = run.cancel.clone();
            let mut backend_task = inner
                .tracker
                .spawn(async move { launch(sink, backend_cancel).await });
            let joined = match cutoff {
                None => backend_task.await,
                Some(at) => {
                    // An internal launch is cancelled at its cutoff and, if it ignores its token, aborted after the grace period so shutdown and the coordinator never wait on it forever.
                    let cancel = run.cancel.clone();
                    let escalate = async {
                        tokio::select! {
                            () = cancel.cancelled() => {}
                            () = tokio::time::sleep_until(at) => cancel.cancel(),
                        }
                        tokio::time::sleep(INTERNAL_LAUNCH_ABORT_GRACE).await;
                    };
                    tokio::select! {
                        joined = &mut backend_task => joined,
                        () = escalate => {
                            backend_task.abort();
                            backend_task.await
                        }
                    }
                }
            };
            let terminal = match joined {
                Ok(terminal) => terminal,
                Err(join_error) => {
                    let message = if join_error.is_panic() {
                        "backend execution panicked"
                    } else {
                        "backend task was aborted"
                    };
                    // Unwinding drops the child, and `kill_on_drop` signals only the leader; descendants keep the process group.
                    // The retained registry record cannot be swept while this host is live, so teardown stays unproven.
                    BackendTerminal::FailedUnresolved(BackendError {
                        class: ErrorClass::Permanent,
                        message: message.to_owned(),
                        retry_after_secs: None,
                        provider_code: None,
                    })
                }
            };
            // A prior cancel or delete can commit a terminal before the backend exits.
            // After another terminal commits, `finish` cannot record `FailedUnresolved`.
            // `wait_work_done` must observe `work_unresolved` after backend exit.
            if matches!(terminal, BackendTerminal::FailedUnresolved(_)) {
                mark_unresolved(&inner, &mut lock_run(&run));
            }
            // A committed cancellation terminal replaces the backend terminal below, so a cleanup failure it carries must latch first.
            // Cancel, delete, and shutdown reporting read this latch.
            if subprocess::terminal_reports_cleanup_residue(&terminal) {
                mark_cleanup_unresolved(&inner, &mut lock_run(&run));
            }
            // A retained crash-ownership record outlives the run, so the same arbitration applies.
            if subprocess::terminal_reports_record_residue(&terminal) {
                mark_record_unresolved(&inner, &mut lock_run(&run));
            }
            // Cancellation must produce a `Cancelled` terminal even if the backend returns another terminal.
            // The token alone cannot say who cancelled it, so the reason is ranked from the supervisor's state.
            let outcome = if run.cancel.is_cancelled() {
                TerminalOutcome::Cancelled {
                    message: stop_reason(&inner, &run, cutoff).unwrap_or("run cancelled"),
                }
            } else {
                TerminalOutcome::Backend(terminal)
            };
            finish(&inner, &run, outcome);
            // `_backend_permit` drops here: the permit is held through reap.
        });
    }
}

/// A settlement operation can touch several runs for one session, so it accumulates their verdicts before ranking them.
#[derive(Default)]
struct SettlementFlags {
    work_unresolved: bool,
    cleanup_unresolved: bool,
    record_unresolved: bool,
}

impl SettlementFlags {
    fn absorb(&mut self, run: &Arc<Run>) {
        let state = lock_run(run);
        self.work_unresolved |= state.work_unresolved;
        self.cleanup_unresolved |= state.cleanup_unresolved;
        self.record_unresolved |= state.record_unresolved;
    }

    /// Unproven teardown outranks cleanup residue because live descendants can keep executing a billable request.
    /// Cleanup residue outranks a retained record because caller-private material is more sensitive than coordination state.
    /// Ranking runs after every verdict is absorbed, so one run's cleanup residue cannot hide another's unproven teardown.
    fn error(&self) -> Result<(), RequestError> {
        if self.work_unresolved {
            return Err(app(
                "teardown_unconfirmed",
                "the harness process group could not be confirmed stopped; \
                 work may still be running",
            ));
        }
        if self.cleanup_unresolved {
            return Err(app(
                "cleanup_unconfirmed",
                "the run's private files could not be removed; \
                 caller-private prompt material may remain on disk",
            ));
        }
        if self.record_unresolved {
            return Err(app(
                "record_unconfirmed",
                "the run's crash-ownership record could not be removed; \
                 it remains in the registry for a later sweep",
            ));
        }
        Ok(())
    }
}

/// Latches `work_unresolved` and counts the run once, so both the backend-return path and `finish` can report the same verdict without double counting.
fn mark_unresolved(inner: &Inner, state: &mut RunState) {
    if !state.work_unresolved {
        state.work_unresolved = true;
        inner.unresolved_runs.fetch_add(1, Ordering::Relaxed);
    }
}

/// Latches `cleanup_unresolved` and counts the run once; the counter keeps the residue verdict after the index drops the run.
fn mark_cleanup_unresolved(inner: &Inner, state: &mut RunState) {
    if !state.cleanup_unresolved {
        state.cleanup_unresolved = true;
        inner
            .cleanup_unresolved_runs
            .fetch_add(1, Ordering::Relaxed);
    }
}

fn mark_record_unresolved(inner: &Inner, state: &mut RunState) {
    if !state.record_unresolved {
        state.record_unresolved = true;
        inner.record_unresolved_runs.fetch_add(1, Ordering::Relaxed);
    }
}

/// `DoneGuard::drop` makes completion observable after a run-task panic or abort.
struct DoneGuard {
    run: Arc<Run>,
}

impl Drop for DoneGuard {
    fn drop(&mut self) {
        // The task releases the excess charge after terminal commitment when it exits.
        let excess = {
            let mut state = lock_run(&self.run);
            state.work_done = true;
            if state.terminal_appended {
                let retained = self
                    .run
                    .key
                    .meta_bytes()
                    .saturating_add(TERMINAL_HEADROOM_BYTES);
                Some(state.base_charge.split_excess(retained))
            } else {
                None
            }
        };
        drop(excess);
        self.run.notify.notify_waiters();
    }
}

/// Ranks the stop causes a run can carry. Shutdown takes precedence over the cutoff, which takes precedence over run cancellation.
fn stop_reason(inner: &Inner, run: &Run, cutoff: Option<Instant>) -> Option<&'static str> {
    if inner.closing.is_cancelled() {
        return Some(SHUTDOWN_MESSAGE);
    }
    if cutoff.is_some_and(|at| Instant::now() >= at) {
        return Some(CUTOFF_MESSAGE);
    }
    if run.cancel.is_cancelled() {
        return Some("run cancelled");
    }
    None
}

async fn wait_work_done(run: &Run) {
    loop {
        let notified = run.notify.notified();
        tokio::pin!(notified);
        // The caller registers the waiter before rechecking so a wake between the recheck and `await` cannot be lost.
        notified.as_mut().enable();
        if lock_run(run).work_done {
            return;
        }
        notified.await;
    }
}

/// `begin_running` returns `false` when a terminal already won; the backend must not start.
fn begin_running(run: &Run) -> bool {
    // `run_started` uses terminal headroom already reserved by `base_charge`; do not add a per-unit charge.
    let unit = ReplayFrame::uncharged(protocol::run_started_unit(&run.run_id));
    {
        let mut state = lock_run(run);
        if state.terminal_appended || state.purged {
            return false;
        }
        state.status = Status::Running;
        state.started_appended = true;
        state.replay.push(unit);
    }
    run.notify.notify_waiters();
    true
}

/// `append_reserved` appends an uncharged control unit from terminal headroom reserved by the run's base charge.
fn append_reserved(run: &Arc<Run>, unit: Vec<u8>) -> SinkStatus {
    let unit = ReplayFrame::uncharged(unit);
    {
        let mut state = lock_run(run);
        if state.terminal_appended || state.purged {
            return SinkStatus::Closed;
        }
        state.replay.push(unit);
    }
    run.notify.notify_waiters();
    SinkStatus::Accepted
}

fn note_usage(run: &Arc<Run>, tally: Option<TokenUsage>) -> SinkStatus {
    let mut state = lock_run(run);
    if state.terminal_appended || state.purged {
        return SinkStatus::Closed;
    }
    state.usage = tally;
    // None denotes a replacement attempt's boundary, not an unreported answer.
    if tally.is_none() && state.child_released {
        state.earlier_child_released = true;
        state.child_released = false;
    }
    SinkStatus::Accepted
}

/// `Closed` tells the backend not to send further events for the run.
fn append_event(inner: &Arc<Inner>, run: &Arc<Run>, event: BackendEvent) -> SinkStatus {
    let (text, finish_reason) = match event {
        BackendEvent::HarnessDispatch { harness } => {
            return append_reserved(run, protocol::harness_dispatch_unit(&run.run_id, harness));
        }
        // The unit is appended from the terminal headroom, which reserves room for one model id within the bound; a longer id is dropped and the answer stays unnamed.
        BackendEvent::AnsweringModel { model } => {
            if model.len() > protocol::MAX_ANSWERING_MODEL_BYTES {
                return SinkStatus::Accepted;
            }
            return append_reserved(run, protocol::answering_model_unit(&run.run_id, &model));
        }
        BackendEvent::ReportedUsage(tally) => return note_usage(run, Some(tally)),
        BackendEvent::AttemptReplaced => return note_usage(run, None),
        BackendEvent::AssistantText {
            text,
            finish_reason,
        } => (text, finish_reason),
    };
    let bytes: Box<[u8]> =
        protocol::assistant_message_unit(&run.run_id, &text, finish_reason).into();
    let len = bytes.len();
    let charge = match inner.retained.try_charge(len) {
        Some(charge) => Some(charge),
        None => {
            // On charge failure, `append_event` detaches expired entries under the index lock, releases them after unlocking, and retries once.
            let mut released = Released::default();
            {
                let mut index = lock_index(inner);
                sweep_for(inner, &mut index, &mut released);
            }
            drop(released);
            inner.retained.try_charge(len)
        }
    };
    let overflow: Option<(&'static str, ErrorClass)>;
    {
        let mut state = lock_run(run);
        if state.terminal_appended || state.purged {
            return SinkStatus::Closed;
        }
        if state
            .replay_bytes
            .saturating_add(len)
            .saturating_add(TERMINAL_HEADROOM_BYTES)
            > inner.limits.max_run_replay_bytes
        {
            // A deterministic re-failure on the same output is permanent.
            overflow = Some((
                "replay exceeded the per-run retained cap",
                ErrorClass::Permanent,
            ));
        } else if let Some(charge) = charge {
            state.replay_bytes += len;
            // `subscribe` resolves only public keys, so an internal run's text counts against the per-run cap and the budget check without being retained.
            if matches!(run.key, RunKey::Internal(_)) {
                drop(state);
                drop(charge);
                return SinkStatus::Accepted;
            }
            state.replay.push(Arc::new(ReplayFrame {
                bytes,
                _charge: charge,
            }));
            drop(state);
            run.notify.notify_waiters();
            return SinkStatus::Accepted;
        } else {
            // Aggregate pressure can clear as retention expires: transient.
            overflow = Some((
                "aggregate retained budget is exhausted",
                ErrorClass::Transient,
            ));
        }
    }
    let (message, class) = overflow.expect("both non-return branches set the overflow reason");
    // After one terminal failure stops the backend, later events find `terminal_appended` and cannot grow retained data.
    run.cancel.cancel();
    finish(
        inner,
        run,
        TerminalOutcome::Backend(BackendTerminal::Failed(BackendError {
            class,
            message: message.to_owned(),
            retry_after_secs: None,
            provider_code: None,
        })),
    );
    SinkStatus::Closed
}

/// `finish` commits only the first terminal, releases `run_permit` when present, releases request-byte excess only after `work_done`, and enforces the terminal-session cap.
/// The index-before-run order is the required lock hierarchy.
/// Resource destruction runs after both locks are released.
fn finish(inner: &Arc<Inner>, run: &Arc<Run>, outcome: TerminalOutcome) {
    let mut released = Released::default();
    let mut index = lock_index(inner);
    {
        let mut state = lock_run(run);
        if state.terminal_appended || state.purged {
            return;
        }
        let source_failed = matches!(
            &outcome,
            TerminalOutcome::Backend(BackendTerminal::SourceFailed(_))
        );
        let pi_refused_model = matches!(&run.key, RunKey::Public(key) if key.harness == Harness::Pi)
            && matches!(&outcome, TerminalOutcome::Backend(BackendTerminal::Failed(error))
                if error.message.starts_with(PI_NO_MODEL_MESSAGE));
        // A terminal proving the deciding attempt unsent does not undo an earlier child release.
        let unsent = !state.earlier_child_released
            && (!state.child_released || source_failed || pi_refused_model);
        let usage = state.usage.take().filter(|_| !unsent && !source_failed);
        // Cancellation while queued prevents `run_started` from being appended.
        // Replay stays well-formed by prepending `run_started` from reserved headroom.
        if !state.started_appended {
            state
                .replay
                .push(ReplayFrame::uncharged(protocol::run_started_unit(
                    &run.run_id,
                )));
            state.started_appended = true;
        }
        let (unit, status): (Vec<u8>, Status) = match &outcome {
            TerminalOutcome::Backend(BackendTerminal::Completed { finish_reason }) => (
                protocol::run_finished_unit(&run.run_id, *finish_reason, usage),
                Status::Completed,
            ),
            TerminalOutcome::Backend(BackendTerminal::Failed(error)) => (
                protocol::error_unit(&run.run_id, error, ErrorScope::Model, usage),
                Status::Failed,
            ),
            TerminalOutcome::Backend(BackendTerminal::SourceFailed(error)) => (
                protocol::error_unit(&run.run_id, error, ErrorScope::CredentialSource, None),
                Status::Failed,
            ),
            // `work_unresolved` prevents cancel and delete from reporting success while backend work may still run.
            TerminalOutcome::Backend(BackendTerminal::FailedUnresolved(error)) => {
                mark_unresolved(inner, &mut state);
                (
                    protocol::error_unit(&run.run_id, error, ErrorScope::Model, usage),
                    Status::Failed,
                )
            }
            TerminalOutcome::Cancelled { message } => (
                protocol::error_unit(
                    &run.run_id,
                    &BackendError {
                        class: ErrorClass::Permanent,
                        message: (*message).to_owned(),
                        retry_after_secs: None,
                        provider_code: None,
                    },
                    ErrorScope::Model,
                    usage,
                ),
                Status::Cancelled,
            ),
        };
        state.replay.push(ReplayFrame::uncharged(unit));
        state.terminal_appended = true;
        state.status = status;
        state.observation.settle(if unsent {
            RunObservation::Unsent
        } else {
            RunObservation::Observed(usage)
        });
        state.completed_at = Some(Instant::now());
        if let TerminalOutcome::Cancelled { message } = &outcome {
            state.cancel_reason = Some(message);
        }
        if let Some(permit) = state.run_permit.take() {
            released.permits.push(permit);
        }
        // The cleanup path releases queued-run request bytes only after terminal commit and `work_done`.
        // Releasing the charge before `work_done` could admit a replacement send while the parked task still owns `backend_request`.
        let retained = run.key.meta_bytes().saturating_add(TERMINAL_HEADROOM_BYTES);
        if state.work_done {
            released
                .charges
                .push(state.base_charge.split_excess(retained));
        }
    }
    enforce_terminal_cap(inner, &mut index, &run.run_id, None, &mut released);
    drop(index);
    run.notify.notify_waiters();
}

/// Evicts the oldest eligible terminal or tombstone sessions until the 256-session cap holds.
/// The just-committed run is protected from eviction during its own commit.
fn enforce_terminal_cap(
    inner: &Arc<Inner>,
    index: &mut Index,
    keep_run_id: &str,
    keep_key: Option<&RunKey>,
    released: &mut Released,
) {
    // The scan is O(sessions) per eviction: the cap plus at most one uncounted internal terminal per backend permit does not justify an ordered structure.
    loop {
        let mut retained = 0usize;
        // Internal terminals are evicted before any public entry, so MemoryReviewer churn cannot revoke a public deletion guard early. A run whose teardown is unproven goes behind the others, since the end of a run that is gone counts as confirmed. Within one class the oldest goes first.
        let mut oldest: Option<(RunKey, (bool, bool, Instant))> = None;
        for (key, entry) in &index.sessions {
            let (at, evictable, is_unproven) = match entry {
                SessionEntry::Tombstone(tombstone) => {
                    // `keep_key` prevents eviction of the delete operation's resurrection guard.
                    // Evicting the resurrection guard would undo the guard installed by the delete operation.
                    // installed.
                    (Some(tombstone.created_at), keep_key != Some(key), false)
                }
                SessionEntry::Live(run) => {
                    let state = lock_run(run);
                    if !state.terminal_appended {
                        continue;
                    }
                    // A terminal run whose task has not returned is not evictable.
                    // Eviction would release charges for state still held by the backend task.
                    // Backend permits bound the number of transiently unevictable runs.
                    // A returned run with `work_unresolved` is evictable; `Inner::unresolved_runs` keeps its verdict for `shutdown`.
                    let evictable =
                        state.work_done && state.subscriber_count == 0 && run.run_id != keep_run_id;
                    // An unevictable internal terminal is not counted either: counting it while it cannot be chosen would make room for it by evicting a public entry.
                    if !evictable && matches!(key, RunKey::Internal(_)) {
                        continue;
                    }
                    (state.completed_at, evictable, state.work_unresolved)
                }
            };
            retained += 1;
            if evictable && let Some(at) = at {
                let rank = (matches!(key, RunKey::Public(_)), is_unproven, at);
                if oldest.as_ref().is_none_or(|(_, best)| rank < *best) {
                    oldest = Some((key.clone(), rank));
                }
            }
        }
        if retained <= inner.limits.max_terminal_sessions {
            return;
        }
        let Some((key, _)) = oldest else {
            return;
        };
        remove_session(index, &key, released);
    }
}

/// A removed live run is marked `purged` so late subscribers detach instead of replaying a log whose charges were released.
fn remove_session(index: &mut Index, key: &RunKey, released: &mut Released) {
    let Some(entry) = index.sessions.remove(key) else {
        return;
    };
    match entry {
        SessionEntry::Tombstone(tombstone) => released.tombstones.push(tombstone),
        SessionEntry::Live(run) => {
            index.runs.remove(&run.run_id);
            let mut state = lock_run(&run);
            state.purged = true;
            released.charges.push(std::mem::replace(
                &mut state.base_charge,
                ByteCharge::none(),
            ));
            released.replays.push(std::mem::take(&mut state.replay));
            if let Some(permit) = state.run_permit.take() {
                released.permits.push(permit);
            }
            drop(state);
            run.notify.notify_waiters();
        }
    }
}

/// A subscriber mid-replay pins its run because releasing its `Arc` replay units early would detach accounting from resident bytes.
/// resident.
fn sweep_for(inner: &Arc<Inner>, index: &mut Index, released: &mut Released) {
    let now = Instant::now();
    let retention = inner.limits.terminal_retention;
    let expired: Vec<RunKey> = index
        .sessions
        .iter()
        .filter(|(_, entry)| match entry {
            SessionEntry::Tombstone(tombstone) => {
                now.saturating_duration_since(tombstone.created_at) >= retention
            }
            SessionEntry::Live(run) => {
                let state = lock_run(run);
                // teardown verdict.
                state.work_done
                    && state.subscriber_count == 0
                    && state
                        .completed_at
                        .is_some_and(|at| now.saturating_duration_since(at) >= retention)
            }
        })
        .map(|(key, _)| key.clone())
        .collect();
    for key in expired {
        remove_session(index, &key, released);
    }
}

/// The MemoryReviewer's handle on one internal run. It is the only way to address the run: public status, cancel, delete, and subscribe never see it.
pub struct InternalRun {
    inner: Arc<Inner>,
    run: Arc<Run>,
    cutoff: Instant,
}

/// How an internal run ended. `Lost` means the run's task stopped without committing a terminal, which only a panic or abort of the supervisor's own task can cause; launched work may still be live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InternalOutcome {
    Completed,
    Failed,
    /// Cancelled through [`InternalRun::cancel`].
    Cancelled,
    /// The execution cutoff passed before the launch started or while it was still running. A launch that returned before its token was cancelled reports its own terminal.
    Cutoff,
    /// The host shut down.
    Shutdown,
    Lost,
}

impl InternalRun {
    pub fn run_id(&self) -> &str {
        &self.run.run_id
    }

    /// Cancels the run and resolves once its task has fully stopped, so no launched work outlives the call. A run that already reached a terminal is unaffected. Dropping this future after the terminal committed loses only the completion proof; `settled` recovers it.
    pub async fn cancel(&self) -> Result<(), RequestError> {
        self.run.cancel.cancel();
        // The terminal this commits may win over the task's own, so it carries the same ranked reason: a cancel during shutdown or after the cutoff is still a shutdown or a cutoff.
        let message =
            stop_reason(&self.inner, &self.run, Some(self.cutoff)).unwrap_or("run cancelled");
        finish(
            &self.inner,
            &self.run,
            TerminalOutcome::Cancelled { message },
        );
        wait_work_done(&self.run).await;
        Supervisor::settlement_error(&self.run)
    }

    /// Resolves once the run's task has fully stopped, with how it ended. The launch's own result travels through whatever the launch captured; the supervisor reports only the terminal class.
    pub async fn settled(&self) -> InternalOutcome {
        wait_work_done(&self.run).await;
        let state = lock_run(&self.run);
        match state.status {
            Status::Completed => InternalOutcome::Completed,
            Status::Failed => InternalOutcome::Failed,
            Status::Cancelled => match state.cancel_reason {
                Some(CUTOFF_MESSAGE) => InternalOutcome::Cutoff,
                Some(SHUTDOWN_MESSAGE) => InternalOutcome::Shutdown,
                _ => InternalOutcome::Cancelled,
            },
            Status::Queued | Status::Running => InternalOutcome::Lost,
        }
    }

    /// The teardown, cleanup, and record verdicts a settled run carries, ranked as the public settlement operations rank them; `Ok` means every one is proven.
    pub fn residue(&self) -> Result<(), RequestError> {
        Supervisor::settlement_error(&self.run)
    }

    /// Whether the run's teardown could not be proven, so launched work may still be executing.
    pub fn work_unresolved(&self) -> bool {
        lock_run(&self.run).work_unresolved
    }
}

impl std::fmt::Debug for InternalRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InternalRun")
            .field("run_id", &self.run.run_id)
            .finish()
    }
}

/// Dropping a `Subscription` detaches only that waiter and never affects the run.
pub struct Subscription {
    run: Arc<Run>,
    cursor: usize,
    closing: CancellationToken,
    _total: OwnedSemaphorePermit,
}

impl Subscription {
    /// `Subscription::next` returns `None` after delivering the in-band terminal, after purge, or during shutdown.
    /// `Subscription::next` waits without polling while the run is still producing.
    /// A returned frame retains its byte charge, so its bytes remain accounted across concurrent purge.
    pub async fn next(&mut self) -> Option<Arc<ReplayFrame>> {
        loop {
            let notified = self.run.notify.notified();
            tokio::pin!(notified);
            // `Subscription::next` registers its notification before checking run state so an append between the check and await wakes the Subscription.
            notified.as_mut().enable();
            {
                let state = lock_run(&self.run);
                if state.purged {
                    return None;
                }
                if self.cursor < state.replay.len() {
                    let unit = Arc::clone(&state.replay[self.cursor]);
                    self.cursor += 1;
                    return Some(unit);
                }
                if state.terminal_appended {
                    return None;
                }
            }
            tokio::select! {
                () = &mut notified => {}
                () = self.closing.cancelled() => return None,
            }
        }
    }
}

impl std::fmt::Debug for Subscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscription")
            .field("run_id", &self.run.run_id)
            .field("cursor", &self.cursor)
            .finish()
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let mut state = lock_run(&self.run);
        state.subscriber_count = state.subscriber_count.saturating_sub(1);
    }
}
