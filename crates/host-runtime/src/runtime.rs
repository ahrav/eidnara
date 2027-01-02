//! Host process lifecycle: acquires the instance, publishes the connection file, accepts
//! setup connections, and drives orderly or fatal shutdown.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex, RwLock};
use std::time::Duration;

use tokio::net::UnixListener;
use tokio::sync::Semaphore;
use tokio::task::{AbortHandle, JoinHandle};
use tokio::time::{Instant, timeout, timeout_at};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::config::{HostConfig, HostLimits, HostTiming, LivenessPolicy};
use crate::connection::{GenerationCore, run_connection};
use crate::dispatch::{
    RunnerAnswers, close_route_decision, force_close_all_routes, send_connection_goodbye,
};
use crate::handler::{
    HealthReport, HealthStatus, HostHandler, ResourceDeclaration, RouteClass, TargetKind,
};
use crate::instance::{ConnectionKey, InstanceError, InstanceGuard, SETUP_SOCKET_NAME};
use crate::routing::RouteRegistry;
use crate::wire::ByteBudget;

#[cfg(test)]
mod close_tests;
#[cfg(test)]
mod poll_time_tests;

/// HostError reports failures that prevent graceful completion.
#[derive(Debug)]
pub enum HostError {
    Config(crate::config::ConfigError),
    Instance(InstanceError),
    /// The host publishes no state when startup validation or handler initialization fails.
    /// published.
    InitFailed(String),
    /// A bind, route-gone, or health callback that panics or misses its deadline causes `HostError::LifecycleFatal`; shutdown is not graceful.
    /// Forced-shutdown work that does not stop, and deferred route closes holding more than
    /// `MAX_DEFERRED_WORK` route-tracker entries, cause it too.
    LifecycleFatal(String),
    /// If host tasks remain unreaped after aborts at the shutdown deadline, shutdown is not graceful.
    ShutdownDeadlineExpired,
    Io(std::io::Error),
}

impl std::fmt::Display for HostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Config(err) => write!(f, "invalid host configuration: {err}"),
            Self::Instance(err) => write!(f, "instance startup failed: {err}"),
            Self::InitFailed(msg) => write!(f, "handler initialization failed: {msg}"),
            Self::LifecycleFatal(msg) => write!(f, "fatal lifecycle callback failure: {msg}"),
            Self::ShutdownDeadlineExpired => {
                write!(f, "shutdown deadline expired before host tasks were reaped")
            }
            Self::Io(err) => write!(f, "host I/O failure: {err}"),
        }
    }
}

impl std::error::Error for HostError {}

/// FatalCell retains only the first host-fatal lifecycle error.
pub struct FatalCell {
    message: Mutex<Option<String>>,
}

impl FatalCell {
    fn new() -> Self {
        Self {
            message: Mutex::new(None),
        }
    }

    pub fn trip(&self, shutdown: &CancellationToken, message: String) {
        let mut slot = self.message.lock().expect("fatal lock");
        if slot.is_none() {
            *slot = Some(message);
        }
        drop(slot);
        shutdown.cancel();
    }

    fn take(&self) -> Option<String> {
        self.message.lock().expect("fatal lock").take()
    }
}

/// HostShared is generic over H so callback futures are statically dispatched.
pub struct HostShared<H> {
    pub handler: Arc<H>,
    pub limits: HostLimits,
    pub timing: HostTiming,
    pub liveness: Option<LivenessPolicy>,
    pub targets: crate::control::TargetIndex,
    pub catalog: crate::control::CatalogCache,
    /// health_snapshot stores the last completed sanitized component-health report.
    /// `host.status` reads health_snapshot without invoking a lifecycle callback.
    pub health_snapshot: RwLock<HealthReport>,
    pub ring: Arc<crate::ring_transport::RingTransport>,
    pub registry: RouteRegistry,
    /// Only inbound frame bodies may use this blocking budget because their lifetimes do not outlive the request.
    pub ingress_budget: ByteBudget,
    /// This budget funds request scratch and request-derived ownership that can outlive the creating request.
    pub scratch_budget: ByteBudget,
    pub egress_budget: ByteBudget,
    /// Dedicated encoding bytes for terminal and rejection bodies and the `host.shutdown` success
    /// response, sized per connection by `TERMINAL_RESERVED_BYTES_PER_CONNECTION`.
    pub terminal_budget: ByteBudget,
    /// General-class admission pools equal the configured limits minus all reserved-class declarations.
    /// Reserved work cannot draw from the general-class pools.
    pub pending_permits: Arc<Semaphore>,
    pub task_permits: Arc<Semaphore>,
    /// Checked declaration sums size reserved-class admission pools.
    /// Reserved pools have zero permits when no module declares a reservation.
    pub reserved_pending_permits: Arc<Semaphore>,
    pub reserved_task_permits: Arc<Semaphore>,
    pub handshake_permits: Arc<Semaphore>,
    pub connection_permits: Arc<Semaphore>,
    /// For clients of this process alone.
    pub own_permits: Arc<Semaphore>,
    /// One question at a time to the handler about a missing runner, for the answer to a `route.open`.
    pub runner_questions: Arc<Semaphore>,
    /// What such a question last said, for a route whose own one is late.
    pub runner_answers: Arc<RunnerAnswers>,
    pub tracker: TaskTracker,
    /// Route closes that run beside their connection's read loop (route `Goodbye` closes) and
    /// the deferred closes for work that outlived the close budget; graceful shutdown joins them
    /// before it fences read loops and sends connection `Goodbye`.
    pub deferred_closes: TaskTracker,
    /// Route trackers of deferred route closes; `deferred_work` sums their live entry counts.
    pub deferred_trackers: Mutex<Vec<TaskTracker>>,
    abort_handles: Mutex<AbortRegistry>,
    /// The shutdown-callback latch prevents abandon cleanup from spawning a second callback while the graceful callback still runs.
    shutdown_callback_ran: AtomicBool,
    /// `shutdown_callback_returned` stays unset after a callback panic or cancellation, so cleanup keeps the instance guard.
    shutdown_callback_returned: CancellationToken,
    pub shutdown: CancellationToken,
    /// `host.shutdown` uses a commit latch shared by every connection.
    pub shutdown_latch: Arc<crate::lifecycle::ShutdownLatch>,
    pub draining: AtomicBool,
    pub fatal: FatalCell,
    pub gen_counter: AtomicU64,
    pub connections: Mutex<HashMap<u64, Arc<GenerationCore>>>,
    pub auth_key: ConnectionKey,
    pub person: Option<crate::person::Person>,
    pub daemon_id: [u8; 16],
    pub daemon_ver: String,
    pub wire_digest: Option<String>,
}

impl<H: HostHandler> HostShared<H> {
    /// The host task tracker retains abort handles so forced shutdown can reap tasks missed by graceful draining.
    pub fn spawn_tracked<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let handle = self.tracker.spawn(future);
        let abort = handle.abort_handle();
        // The `is_finished` scan runs outside the lock; handles pushed by concurrent spawns in
        // the meantime stay in the registry and the pruned batch is appended to them.
        let batch = {
            let mut registry = self.abort_handles.lock().expect("abort lock");
            match registry.take_for_prune() {
                Some(batch) => batch,
                None => {
                    registry.push(abort);
                    return handle;
                }
            }
        };
        let pruned: Vec<AbortHandle> = batch.into_iter().filter(|h| !h.is_finished()).collect();
        let mut registry = self.abort_handles.lock().expect("abort lock");
        registry.restore_pruned(pruned);
        registry.push(abort);
        handle
    }

    /// The forced shutdown path's `abort_all` must not cancel an in-progress lifecycle callback; route-gone runs exactly once and completes before handler drop.
    /// with `lifecycle_callback_deadline`.
    pub fn spawn_lifecycle<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.tracker.spawn(future)
    }

    /// `lifecycle_callback_deadline` expiry trips the fatal latch; the host must terminate rather than continue.
    ///
    pub async fn lifecycle_join<T>(
        &self,
        what: &'static str,
        mut task: JoinHandle<T>,
    ) -> Result<T, LifecycleFailure<T>> {
        // `join_polls` stays at zero: this wait polls the `JoinHandle` through `within_timed`.
        let join_polls = crate::lifecycle_deadline::PollTime::default();
        match crate::lifecycle_deadline::within_timed(
            self.timing.lifecycle_callback_deadline,
            &mut task,
            &join_polls,
        )
        .await
        {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(join_err)) => {
                let kind = if join_err.is_panic() {
                    "panicked"
                } else {
                    "was aborted"
                };
                self.fatal
                    .trip(&self.shutdown, format!("{what} callback {kind}"));
                Err(LifecycleFailure { running: None })
            }
            Err(_) => {
                // `shared.tracker.wait()` reaps the detached task.
                task.abort();
                self.fatal
                    .trip(&self.shutdown, format!("{what} callback deadline expired"));
                Err(LifecycleFailure {
                    running: Some(task),
                })
            }
        }
    }

    /// Starts a route `Goodbye` close. The `deferred_closes` token is taken before the route
    /// turns Closing, so a graceful shutdown that finds the route Closing also waits for this
    /// close and any deferred close it hands off to.
    pub(crate) fn begin_goodbye_close(
        &self,
        handle: crate::handler::RouteHandle,
        gen_id: u64,
    ) -> (
        tokio_util::task::task_tracker::TaskTrackerToken,
        crate::routing::CloseDecision,
    ) {
        let fence = self.deferred_closes.token();
        (fence, self.registry.begin_close_owned(handle, gen_id))
    }

    /// Registers a deferred route's tracker and returns the live route-tracker entries across
    /// every deferred close, pruning trackers that have drained.
    pub(crate) fn defer_route_work(&self, tracker: &TaskTracker) -> usize {
        let mut trackers = self
            .deferred_trackers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        trackers.retain(|held| !held.is_empty());
        trackers.push(tracker.clone());
        trackers.iter().map(TaskTracker::len).sum()
    }

    /// Live route-tracker entries across every deferred close.
    #[cfg(test)]
    pub(crate) fn deferred_work(&self) -> usize {
        self.deferred_trackers
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(TaskTracker::len)
            .sum()
    }

    fn abort_all(&self) {
        self.abort_handles.lock().expect("abort lock").abort_all();
    }
}

/// Pruning at doubling thresholds amortizes cleanup.
/// Finished handles remain until a registration reaches `prune_at`.
struct AbortRegistry {
    handles: Vec<AbortHandle>,
    prune_at: usize,
    /// After `abort_all`, `push` and `restore_pruned` abort every arriving handle, so a batch
    /// that was out for pruning at that moment is not missed.
    aborted: bool,
}

const ABORT_PRUNE_FLOOR: usize = 64;

impl AbortRegistry {
    fn new() -> Self {
        Self {
            handles: Vec::new(),
            prune_at: ABORT_PRUNE_FLOOR,
            aborted: false,
        }
    }

    /// `prune_at` is unchanged until `restore_pruned`, so only one batch is out at a time.
    fn take_for_prune(&mut self) -> Option<Vec<AbortHandle>> {
        if self.handles.len() < self.prune_at {
            return None;
        }
        Some(std::mem::take(&mut self.handles))
    }

    fn restore_pruned(&mut self, pruned: Vec<AbortHandle>) {
        if self.aborted {
            for handle in &pruned {
                handle.abort();
            }
        }
        self.handles.extend(pruned);
        self.prune_at = (self.handles.len() * 2).max(ABORT_PRUNE_FLOOR);
    }

    fn push(&mut self, handle: AbortHandle) {
        if self.aborted {
            handle.abort();
        }
        self.handles.push(handle);
    }

    fn abort_all(&mut self) {
        self.aborted = true;
        for handle in &self.handles {
            handle.abort();
        }
    }
}

/// The instance guard of a cleanup that `run` does not wait for, held undropped beside the runtime that runs the cleanup.
/// `HeldLock` owns the lock's rule for those cleanups: a cleanup releases the instance lock only once it has run to its end behind a handler shutdown callback that returned.
/// The lock stands until the process exits where no runtime is current, where the runtime's drop cancels the cleanup, and behind a callback that panicked or was cancelled; a blocking job can still hold a store in each case.
/// `PrePublicationCleanup::finish`, the one cleanup that `run` waits for, applies the same rule inline.
struct HeldLock {
    guard: std::mem::ManuallyDrop<InstanceGuard>,
    runtime: tokio::runtime::Handle,
}

impl HeldLock {
    /// `guard` is held undropped ahead of the look for a runtime; `None` means no runtime can run a cleanup.
    fn hold(guard: InstanceGuard) -> Option<Self> {
        let guard = std::mem::ManuallyDrop::new(guard);
        let runtime = tokio::runtime::Handle::try_current().ok()?;
        Some(Self { guard, runtime })
    }

    /// Runs `cleanup`, which resolves to whether the shutdown callback returned, and releases the lock only behind `true`.
    fn release_behind(self, cleanup: impl Future<Output = bool> + Send + 'static) {
        let Self { guard, runtime } = self;
        runtime.spawn(async move {
            if cleanup.await {
                drop(std::mem::ManuallyDrop::into_inner(guard));
            }
        });
    }
}

/// The instance lock remains held until every tracked task finishes.
/// Abort-exempt lifecycle callbacks can retain the handler.
/// The cleanup task runs handler shutdown and waits without blocking `run`'s return.
/// The host waits for tracked callbacks and handler shutdown without deadlines to preserve the single-instance fence.
/// Otherwise, a successor acquiring the same data directory could initialize concurrently.
/// Dropping the runtime cancels the cleanup task while a blocking job of that runtime can still hold a store.
/// A cancelled cleanup task leaves `guard` undropped, so the instance lock stays held until the process exits.
fn retain_lock_until_drained<H: HostHandler>(shared: Arc<HostShared<H>>, guard: InstanceGuard) {
    if let Some(lock) = HeldLock::hold(guard) {
        lock.release_behind(async move {
            shared.tracker.wait().await;
            // A dispatch task that outlived the forced-close deadline left its route without
            // route-gone; every task has stopped now, so the sweep completes those routes.
            force_close_all_routes(&shared).await;
            run_handler_shutdown(&shared).await;
            if let Some(message) = shared.fatal.take() {
                crate::reportln!("eidnara-host: deferred handler shutdown failed: {message}");
            }
            shared.tracker.wait().await;
            shared.shutdown_callback_returned.cancelled().await;
            drop(shared);
            true
        });
    }
}

/// A lifecycle callback that produced no value.
pub struct LifecycleFailure<T> {
    /// `Some` holds the aborted task whose deadline expired; the callback may still execute inside a non-yielding poll that `abort` cannot interrupt.
    /// Awaiting the handle resolves once the callback has stopped.
    /// `None` means the callback has already stopped.
    pub running: Option<JoinHandle<T>>,
}

fn spawn_handler_shutdown<H: HostHandler>(handler: Arc<H>) -> JoinHandle<()> {
    tokio::spawn(async move {
        let callback = crate::panic_boundary::redact_sync(|| handler.shutdown());
        crate::panic_boundary::redact(callback).await;
    })
}

type InitTask = tokio_util::task::AbortOnDropHandle<Result<(), crate::handler::InitError>>;

/// Releasing the guard while this handler's code still runs would let a successor initialize against the same data directory.
struct PrePublicationCleanup<H: HostHandler> {
    guard: Option<InstanceGuard>,
    handler: Option<Arc<H>>,
    init: Option<InitTask>,
    shutdown: Option<JoinHandle<()>>,
}

impl<H: HostHandler> PrePublicationCleanup<H> {
    fn new(guard: InstanceGuard, handler: Arc<H>) -> Self {
        Self {
            guard: Some(guard),
            handler: Some(handler),
            init: None,
            shutdown: None,
        }
    }

    fn guard_mut(&mut self) -> &mut InstanceGuard {
        self.guard.as_mut().expect("armed startup cleanup")
    }

    fn handler(&self) -> &Arc<H> {
        self.handler.as_ref().expect("armed startup cleanup")
    }

    fn start_initialization(
        &mut self,
        init: crate::config::HostInit,
        polls: crate::lifecycle_deadline::PollTime,
    ) -> &mut InitTask {
        let handler = Arc::clone(self.handler());
        self.init
            .insert(tokio_util::task::AbortOnDropHandle::new(tokio::spawn(
                async move {
                    let callback = crate::panic_boundary::redact_sync(|| handler.initialize(init));
                    polls.timing(crate::panic_boundary::redact(callback)).await
                },
            )))
    }

    /// `Drop` aborts the in-flight initialization and defers guard release to the reaper.
    fn abandon_initialization(self) {
        drop(self);
    }

    async fn finish(mut self) {
        drop(self.init.take());
        if let Some(guard) = self.guard.as_mut() {
            guard.begin_stopping();
        }
        self.shutdown = Some(spawn_handler_shutdown(
            self.handler.take().expect("armed startup cleanup"),
        ));
        let shutdown = self.shutdown.as_mut().expect("started startup cleanup");
        let returned = shutdown.await.is_ok();
        drop(self.shutdown.take());
        // `HeldLock`'s rule, inline because `run` waits for this cleanup: a callback that panicked or was cancelled keeps the lock.
        if returned {
            drop(self.guard.take());
        } else {
            std::mem::forget(self.guard.take());
        }
    }

    fn disarm(mut self) -> (InstanceGuard, Arc<H>) {
        (
            self.guard.take().expect("armed startup cleanup"),
            self.handler.take().expect("armed startup cleanup"),
        )
    }
}

impl<H: HostHandler> Drop for PrePublicationCleanup<H> {
    fn drop(&mut self) {
        let Some(mut guard) = self.guard.take() else {
            return;
        };
        // Unwinding demotes the phase before draining shutdown.
        guard.begin_stopping();
        // `HeldLock` frees the lock only behind a shutdown callback that returned, as it does behind publication.
        if let Some(lock) = HeldLock::hold(guard) {
            let init = self.init.take();
            let shutdown = self.shutdown.take();
            let handler = self.handler.take();
            lock.release_behind(async move {
                if let Some(init) = init {
                    init.abort();
                    let _ = init.await;
                }
                let spawn = || spawn_handler_shutdown(handler.expect("armed startup cleanup"));
                shutdown.unwrap_or_else(spawn).await.is_ok()
            });
        }
    }
}

/// Cancelling `run` aborts host work because `TaskTracker` does not abort tracked tasks on drop.
/// When `run` is dropped, `AbandonGuard` moves cleanup to a spawned task; `disarm` suppresses cleanup after normal completion.
struct AbandonGuard<H: HostHandler> {
    inner: Option<(Arc<HostShared<H>>, InstanceGuard)>,
}

impl<H: HostHandler> AbandonGuard<H> {
    fn guard_mut(&mut self) -> &mut InstanceGuard {
        &mut self.inner.as_mut().expect("armed abandon guard").1
    }

    /// `disarm` returns `InstanceGuard` so normal completion drops the handler before releasing the lock.
    /// handler-then-lock drop.
    fn disarm(mut self) -> InstanceGuard {
        self.inner.take().expect("armed abandon guard").1
    }
}

impl<H: HostHandler> Drop for AbandonGuard<H> {
    fn drop(&mut self) {
        let Some((shared, mut guard)) = self.inner.take() else {
            return;
        };
        shared.shutdown.cancel();
        for generation in shared
            .connections
            .lock()
            .expect("connections lock")
            .values()
        {
            generation.read_cancel.cancel();
            generation.shutdown_complete.cancel();
            generation.token.cancel();
        }
        shared.abort_all();
        // `begin_stopping` changes the published phase to `stopping`.
        guard.begin_stopping();
        // `force_close_all_routes` completes route-gone callbacks before the handler drops.
        // `AbandonGuard` moves `InstanceGuard` into the cleanup task so the lock releases after route-gone callbacks.
        // If runtime shutdown cancels the cleanup task, `guard` keeps the instance lock held while blocking jobs run.
        if let Some(lock) = HeldLock::hold(guard) {
            lock.release_behind(async move {
                force_close_all_routes(&shared).await;
                shared.tracker.close();
                // `tracker.wait()` has no deadline because releasing the lock while an abort-exempt callback owns the handler permits concurrent initialization.
                shared.tracker.wait().await;
                // `run_handler_shutdown` runs after `tracker.wait()` because only `shutdown` stops and drains component-owned work.
                run_handler_shutdown(&shared).await;
                // The tracked callback task is never aborted; `InstanceGuard` must outlive a callback that exceeds its deadline.
                shared.tracker.wait().await;
                shared.shutdown_callback_returned.cancelled().await;
                drop(shared);
                true
            });
        }
    }
}

/// `Reservations` stores checked sums of module reservations and retained bytes.
struct Reservations {
    pending: usize,
    tasks: usize,
    /// `general_task_holds` is the checked sum of declared bounds on concurrently parked general-class handler tasks.
    general_task_holds: usize,
    retained_bytes: u64,
}

/// `build_target_index` validates manifests and declarations so catalog, admission, and permit accounting agree.
fn build_target_index(
    manifests: &[crate::handler::ManifestSnapshot],
    declarations: &[ResourceDeclaration],
) -> Result<(crate::control::TargetIndex, Reservations), HostError> {
    if manifests.is_empty() || manifests.len() > 3 {
        return Err(HostError::InitFailed(
            "the static profile requires one to three module manifests".to_owned(),
        ));
    }
    if declarations.len() != manifests.len() {
        return Err(HostError::InitFailed(
            "resource declarations do not match the manifest set".to_owned(),
        ));
    }
    let mut reservations = Reservations {
        pending: 0,
        tasks: 0,
        general_task_holds: 0,
        retained_bytes: 0,
    };
    let mut target_entries: Vec<(Box<str>, Vec<TargetKind>, RouteClass)> =
        Vec::with_capacity(manifests.len());
    for (manifest, declaration) in manifests.iter().zip(declarations) {
        if let Err(err) = crate::control::validate_manifest_module_id(&manifest.module_id) {
            return Err(HostError::InitFailed(err));
        }
        if target_entries
            .iter()
            .any(|(id, _, _)| id.as_ref() == manifest.module_id)
        {
            return Err(HostError::InitFailed(
                "duplicate module ID across startup manifests".to_owned(),
            ));
        }
        // General-class modules must reserve no permits, and reserved-class modules must reserve nonzero permits, to prevent unclaimable or cross-module permits.
        match declaration.route_class {
            RouteClass::General => {
                if declaration.reserved_pending_requests != 0
                    || declaration.reserved_handler_tasks != 0
                {
                    return Err(HostError::InitFailed(
                        "a general-class module declares reserved permits".to_owned(),
                    ));
                }
            }
            RouteClass::Reserved => {
                if declaration.reserved_pending_requests == 0
                    || declaration.reserved_handler_tasks == 0
                {
                    return Err(HostError::InitFailed(
                        "a reserved-class module declares no reserved permits".to_owned(),
                    ));
                }
            }
        }
        reservations.pending = reservations
            .pending
            .checked_add(declaration.reserved_pending_requests)
            .ok_or_else(|| {
                HostError::InitFailed("reserved pending-request sum overflows".to_owned())
            })?;
        reservations.tasks = reservations
            .tasks
            .checked_add(declaration.reserved_handler_tasks)
            .ok_or_else(|| {
                HostError::InitFailed("reserved handler-task sum overflows".to_owned())
            })?;
        reservations.general_task_holds = reservations
            .general_task_holds
            .checked_add(declaration.general_task_hold_bound)
            .ok_or_else(|| {
                HostError::InitFailed("general handler-task hold sum overflows".to_owned())
            })?;
        reservations.retained_bytes = reservations
            .retained_bytes
            .checked_add(declaration.retained_resident_bytes)
            .ok_or_else(|| {
                HostError::InitFailed("retained resident-byte sum overflows".to_owned())
            })?;
        let mut kinds = Vec::new();
        for entry in &manifest.provides {
            // Startup rejects catalog entries whose roles cannot route because they contradict route admission.
            let Some(kind) = entry
                .get("role")
                .and_then(|role| role.as_str())
                .and_then(TargetKind::parse)
            else {
                return Err(HostError::InitFailed(
                    "manifest advertises an unsupported role".to_owned(),
                ));
            };
            if kinds.contains(&kind) {
                return Err(HostError::InitFailed(
                    "manifest advertises a duplicate target pair".to_owned(),
                ));
            }
            kinds.push(kind);
        }
        if kinds.is_empty() {
            return Err(HostError::InitFailed(
                "manifest advertises no routable role".to_owned(),
            ));
        }
        target_entries.push((
            manifest.module_id.clone().into_boxed_str(),
            kinds,
            declaration.route_class,
        ));
    }
    if !target_entries
        .iter()
        .any(|(_, kinds, _)| kinds.contains(&TargetKind::ToolProvider))
    {
        return Err(HostError::InitFailed(
            "startup manifests do not advertise a tool_provider role".to_owned(),
        ));
    }
    Ok((
        crate::control::TargetIndex::new(target_entries),
        reservations,
    ))
}

///
/// After publication, `run` returns only after shutdown drains or a fatal failure.
/// After publication, `guard` drops only after `shared.tracker` drains.
/// The instance lock can stand until the process exits: a cleanup releases it only behind a `shutdown` callback that returned, and a cleanup that finds no runtime, or whose runtime drops under it, never releases it.
pub async fn run<H: HostHandler>(
    handler: H,
    config: HostConfig,
    shutdown: CancellationToken,
) -> Result<(), HostError> {
    run_with_publish_hook(handler, config, shutdown, None).await
}

/// Runs a host with a frame-publication observer used by transport contract
/// tests to hold a write before its completion hook fires.
#[doc(hidden)]
pub async fn run_with_publish_hook<H: HostHandler>(
    handler: H,
    mut config: HostConfig,
    shutdown: CancellationToken,
    publish_hook: Option<crate::ring_transport::PublishHook>,
) -> Result<(), HostError> {
    crate::panic_boundary::install();
    config.validate().map_err(HostError::Config)?;
    if let Some(person) = &config.person {
        person.check().map_err(HostError::Io)?;
    }
    // Async waiting prevents an executor thread from blocking a predecessor drain that releases the lock.
    // Each retry waits `LOCK_RETRY_DELAY`; exhausting `LOCK_RETRY_ATTEMPTS` returns `AlreadyRunning`.
    let mut guard = {
        let mut acquired = None;
        for attempt in 0..crate::instance::LOCK_RETRY_ATTEMPTS {
            match InstanceGuard::acquire(
                config.data_dir.as_deref(),
                &config.payload_manifest_digest,
            ) {
                Ok(guard) => {
                    acquired = Some(guard);
                    break;
                }
                Err(InstanceError::AlreadyRunning)
                    if attempt + 1 < crate::instance::LOCK_RETRY_ATTEMPTS =>
                {
                    tokio::time::sleep(crate::instance::LOCK_RETRY_DELAY).await;
                }
                Err(e) => return Err(HostError::Instance(e)),
            }
        }
        match acquired {
            Some(guard) => guard,
            None => return Err(HostError::Instance(InstanceError::AlreadyRunning)),
        }
    };
    if config.person.is_some() {
        guard.go_without_a_key();
    }
    guard
        .write_lifecycle_record(crate::lifecycle::LifecyclePhase::Starting)
        .map_err(HostError::Instance)?;

    let handler = Arc::new(handler);
    // The callback receives the bearer key; a panic inside it must not print its payload.
    let (key, daemon_id) = (*guard.key().bytes(), *guard.daemon_id());
    crate::panic_boundary::redact_sync(|| handler.install_connection_key(key, daemon_id));
    let manifests = crate::panic_boundary::redact_sync(|| handler.manifests());
    let declarations = crate::panic_boundary::redact_sync(|| handler.resource_declarations());
    let (targets, reservations) = build_target_index(&manifests, &declarations)?;
    // Reserved permits must leave one general task slot so unrelated routes can dispatch.
    if reservations.pending >= config.limits.max_pending_requests {
        return Err(HostError::InitFailed(
            "reserved pending requests leave no general pending slot".to_owned(),
        ));
    }
    if reservations.tasks >= config.limits.max_handler_tasks {
        return Err(HostError::InitFailed(
            "reserved handler tasks leave no general handler-task slot".to_owned(),
        ));
    }
    // Declared general task holds must leave one free general task slot to prevent one route from starving other routes.
    let general_task_slots = config.limits.max_handler_tasks - reservations.tasks;
    if reservations.general_task_holds >= general_task_slots {
        return Err(HostError::InitFailed(format!(
            "declared parked handler tasks ({}) leave no free general handler-task slot \
             ({general_task_slots} available); lower max_waiting_queries or raise \
             max_handler_tasks",
            reservations.general_task_holds
        )));
    }
    // Reject over-limit manifests during serialization before materializing a full catalog copy.
    let Ok(catalog) =
        crate::control::CatalogCache::new_bounded(&manifests, crate::wire::MAX_BODY_LEN as usize)
    else {
        return Err(HostError::InitFailed(
            "linked manifest catalog exceeds the frame limit".to_owned(),
        ));
    };
    // Startup requires `max_resident_bytes` to cover `catalog_resident`, `reservations.retained_bytes`, and `MIN_RESIDENT_BYTES` of ingress headroom.
    // `max_resident_bytes == resident_floor` succeeds; one byte less fails startup.
    let catalog_resident = catalog.resident_len() as u64;
    let terminal_reserved = config
        .limits
        .terminal_reserved_bytes()
        .map_err(|_| HostError::InitFailed("terminal encoding reserve overflows".to_owned()))?;
    let resident_floor = crate::config::MIN_RESIDENT_BYTES
        .saturating_add(catalog_resident)
        .saturating_add(reservations.retained_bytes);
    if config.limits.max_resident_bytes < resident_floor {
        return Err(HostError::InitFailed(
            "catalog and declared retained bytes leave no resident-byte headroom".to_owned(),
        ));
    }

    // Initialization failure or deadline expiration prevents publication.
    // `cleanup` owns `guard`, `handler`, and the initialization task; dropping `run` transfers them to a reaper instead of synchronously releasing `guard`.
    let mut cleanup = PrePublicationCleanup::new(guard, Arc::clone(&handler));
    {
        // Move `config.init` rather than cloning it so no second descriptor copy remains outside the byte budgets.
        let init = std::mem::take(&mut config.init);
        let init_polls = crate::lifecycle_deadline::PollTime::default();
        let init_task = cleanup.start_initialization(init, init_polls.clone());
        let joined = tokio::select! {
            biased;
            () = shutdown.cancelled() => None,
            joined = crate::lifecycle_deadline::within_timed(
                config.timing.lifecycle_callback_deadline,
                init_task,
                &init_polls,
            ) => {
                Some(joined)
            }
        };
        let Some(joined) = joined else {
            cleanup.abandon_initialization();
            return Err(HostError::InitFailed(
                "shutdown requested during initialization".to_owned(),
            ));
        };
        match joined {
            Ok(Ok(Ok(()))) => drop(cleanup.init.take()), // The handle is spent: a cleanup that polls it again panics.
            Ok(Ok(Err(err))) => {
                // `PrePublicationCleanup::finish` keeps `guard` held until shutdown stops work that failed initialization may have started.
                cleanup.finish().await;

                // Initialization errors report only the handler message length because the message may contain storage credentials or endpoints.
                return Err(HostError::InitFailed(format!(
                    "handler initialization failed ({} bytes of detail redacted)",
                    err.0.len()
                )));
            }
            Ok(Err(join_err)) => {
                // A panic after initialization starts handler-owned work requires the same shutdown cleanup as an initialization error.
                cleanup.finish().await;
                let kind = if join_err.is_panic() {
                    "panic"
                } else {
                    "abort"
                };
                return Err(HostError::InitFailed(format!("initialize {kind}")));
            }
            Err(_) => {
                cleanup.abandon_initialization();
                return Err(HostError::InitFailed(
                    "initialize deadline expired".to_owned(),
                ));
            }
        }
    }

    // After initialization runs, `PrePublicationCleanup` keeps `guard` until shutdown drains handler-owned work on every early return.
    drop(handler);
    let setup = async {
        // If shutdown occurs before publication, cleanup drains the initialized handler and the host exits successfully.
        if shutdown.is_cancelled() {
            return Ok(None);
        }
        // The door is open ahead of any publication, so a start that gets none has told no client of this host.
        let mut door = match &config.person {
            None => None,
            Some(person) => Some(
                crate::person::Door::open(&person.door, cleanup.guard_mut().dir())
                    .map_err(HostError::Instance)?,
            ),
        };
        let setup_socket = cleanup.guard_mut().dir_path().join(SETUP_SOCKET_NAME);
        let listener =
            crate::setup_socket::bind_owner_only(&setup_socket).map_err(HostError::Io)?;
        cleanup
            .guard_mut()
            .register_setup_socket(&setup_socket)
            .map_err(HostError::Instance)?;
        cleanup.guard_mut().wire_digest = config.published_wire_digest();
        cleanup
            .guard_mut()
            .publish(&setup_socket, &config.daemon_ver)
            .map_err(HostError::Instance)?;
        if let Some((opened, _)) = &mut door {
            let json = cleanup
                .guard_mut()
                .publication(&opened.socket(), &config.daemon_ver);
            let publish = |json: Vec<u8>| opened.publish(&json);
            json.and_then(publish).map_err(HostError::Instance)?;
        }
        let mut last_err = None;
        for delay in RUNNING_RECORD_RETRY_DELAYS {
            match cleanup
                .guard_mut()
                .write_lifecycle_record(crate::lifecycle::LifecyclePhase::Running)
            {
                Ok(()) => {
                    last_err = None;
                    break;
                }
                Err(err) => {
                    last_err = Some(err);
                    tokio::time::sleep(delay).await;
                }
            }
        }
        if let Some(err) = last_err {
            return Err(HostError::Instance(err));
        }
        Ok(Some((listener, setup_socket, door)))
    }
    .await;
    let (listener, setup_socket, door) = match setup {
        Ok(Some(listener)) => listener,
        Ok(None) => {
            cleanup.finish().await;
            return Ok(());
        }
        Err(err) => {
            cleanup.finish().await;
            return Err(err);
        }
    };

    let (guard, handler) = cleanup.disarm();

    let auth_key = ConnectionKey(*guard.key().bytes());
    let daemon_id = *guard.daemon_id();

    drop(manifests);

    let ring = crate::ring_transport::RingTransport::for_host(
        config.limits.max_connections,
        config.limits.own_connections,
    )
    .map_err(|err| HostError::InitFailed(err.to_string()))?;
    let ring = Arc::new(ring);
    if let Some(hook) = publish_hook {
        ring.set_publish_hook(hook);
    }
    let shared = Arc::new(HostShared {
        handler,
        limits: config.limits.clone(),
        timing: config.timing.clone(),
        liveness: config.liveness.clone(),
        targets,
        catalog,
        health_snapshot: RwLock::new(HealthReport {
            status: HealthStatus::Degraded,
            detail: None,
            metrics: Some(serde_json::json!({"components": {}})),
        }),
        ring,
        registry: RouteRegistry::new(config.limits.max_routes),
        ingress_budget: ByteBudget::new(
            config.limits.max_resident_bytes
                - crate::config::EGRESS_RESERVED_BYTES
                - crate::config::SCRATCH_RESERVED_BYTES
                - catalog_resident
                - reservations.retained_bytes,
        ),
        scratch_budget: ByteBudget::new(crate::config::SCRATCH_RESERVED_BYTES),
        egress_budget: ByteBudget::new(crate::config::EGRESS_RESERVED_BYTES),
        // Terminal and rejection bodies encode from their own slice so a saturated egress pool
        // never starves an error terminal, and the maximum-frame egress floor stays whole.
        terminal_budget: ByteBudget::new(terminal_reserved),
        pending_permits: Arc::new(Semaphore::new(
            config.limits.max_pending_requests - reservations.pending,
        )),
        task_permits: Arc::new(Semaphore::new(
            config.limits.max_handler_tasks - reservations.tasks,
        )),
        reserved_pending_permits: Arc::new(Semaphore::new(reservations.pending)),
        reserved_task_permits: Arc::new(Semaphore::new(reservations.tasks)),
        handshake_permits: Arc::new(Semaphore::new(config.limits.max_handshakes)),
        connection_permits: Arc::new(Semaphore::new(config.limits.max_connections)),
        own_permits: Arc::new(Semaphore::new(config.limits.own_connections)),
        runner_questions: Arc::new(Semaphore::new(1)),
        runner_answers: Arc::default(),
        tracker: TaskTracker::new(),
        deferred_closes: TaskTracker::new(),
        deferred_trackers: Mutex::new(Vec::new()),
        abort_handles: Mutex::new(AbortRegistry::new()),
        shutdown_callback_ran: AtomicBool::new(false),
        shutdown_callback_returned: CancellationToken::new(),
        shutdown: shutdown.clone(),
        shutdown_latch: Arc::new(crate::lifecycle::ShutdownLatch::new()),
        draining: AtomicBool::new(false),
        fatal: FatalCell::new(),
        gen_counter: AtomicU64::new(1),
        connections: Mutex::new(HashMap::new()),
        auth_key,
        person: config.person.clone(),
        daemon_id,
        daemon_ver: config.daemon_ver.clone(),
        wire_digest: config.published_wire_digest(),
    });

    let mut abandon_guard = AbandonGuard {
        inner: Some((Arc::clone(&shared), guard)),
    };
    spawn_activation_task(&shared);
    spawn_health_task(&shared);
    let (door, dialed) = door.unzip();
    tokio::join!(accept_loop(&shared, listener), async {
        if let Some(dialed) = dialed {
            accept_loop(&shared, dialed).await;
        }
    });
    drop(door);
    let _ = std::fs::remove_file(setup_socket);
    let graceful = shutdown_sequence(&shared, abandon_guard.guard_mut()).await;
    let guard = abandon_guard.disarm();

    // `shared` retains the final handler `Arc` until the tracker drains, so the handler drops before `guard` releases the lock.
    // steps 6-8).
    let fatal = shared.fatal.take();
    if graceful {
        drop(shared);
        drop(guard);
    } else {
        // If the tracker does not drain, a reaper retains the handler and lock because lifecycle callbacks may still own the handler.
        retain_lock_until_drained(shared, guard);
    }

    if let Some(message) = fatal {
        return Err(HostError::LifecycleFatal(message));
    }
    if !graceful {
        return Err(HostError::ShutdownDeadlineExpired);
    }
    Ok(())
}

/// The accept loop delays retries after failed `accept()` calls to avoid a tight loop while persistent resource exhaustion keeps the listener ready.
const ACCEPT_ERROR_BACKOFF: std::time::Duration = std::time::Duration::from_millis(100);

/// Retry delays keep a transient `running`-record write failure from leaving an expired
/// `starting` record that `lifecycle::classify` reports as `wedged`.
const RUNNING_RECORD_RETRY_DELAYS: [Duration; 3] = [
    Duration::from_millis(10),
    Duration::from_millis(50),
    Duration::from_millis(200),
];

/// Startup tracks the handler's post-publication activation without awaiting it because transport is already published.
/// The accept loop starts regardless of activation progress; an activation `Err`, panic, or task loss trips the fatal latch.
/// Shutdown abandons unfinished activation.
/// Shutdown abandons an unfinished activation future at the inner select.
fn spawn_activation_task<H: HostHandler>(shared: &Arc<HostShared<H>>) {
    let outer = Arc::clone(shared);
    let shared = Arc::clone(shared);
    outer.spawn_tracked(async move {
        let handler = Arc::clone(&shared.handler);
        let watchdog = Arc::clone(&shared);
        // Forced-shutdown `abort_all` does not report an in-flight activation as task loss.
        let task = shared.spawn_lifecycle(async move {
            let callback = crate::panic_boundary::redact_sync(|| handler.activate());
            tokio::select! {
                biased;
                () = watchdog.shutdown.cancelled() => {}
                result = crate::panic_boundary::redact(callback) => {
                    if let Err(err) = result {
                        // Handler-authored messages carry component detail; fatal diagnostics use bounded structure.
                        watchdog.fatal.trip(
                            &watchdog.shutdown,
                            format!(
                                "activation invariant failure ({} bytes of detail redacted)",
                                err.0.len()
                            ),
                        );
                    }
                }
            }
        });
        if task.await.is_err() {
            shared
                .fatal
                .trip(&shared.shutdown, "activation task lost".to_owned());
        }
    });
}

/// Accepts sockets until shutdown. Each accept result is synchronously
/// registered with the task tracker before the next await — the
/// accepted-socket linearization point — so shutdown always finds and closes
/// it (plan KTD10).
async fn accept_loop<H: HostHandler>(shared: &Arc<HostShared<H>>, listener: UnixListener) {
    loop {
        let accepted = tokio::select! {
            biased;
            () = shared.shutdown.cancelled() => return,
            accepted = listener.accept() => accepted,
        };
        let Ok((stream, _addr)) = accepted else {
            // EMFILE and ENFILE leave the listener ready; retrying without delay would spin a core, so back off while remaining responsive to shutdown.
            tokio::select! {
                biased;
                () = shared.shutdown.cancelled() => return,
                () = tokio::time::sleep(ACCEPT_ERROR_BACKOFF) => {}
            }
            continue;
        };
        // Ahead of any place and of the handshake, which proves nothing to a host without a key: a stranger gets neither.
        let caller = match &shared.person {
            None => Some(crate::person::Caller::Operator),
            Some(person) => person.caller_of(&stream),
        };
        let Some(caller) = caller else {
            continue;
        };
        // The host closes unauthenticated connections without reading when no permit is available.
        let Ok(permit) = shared.handshake_permits.clone().try_acquire_owned() else {
            drop(stream);
            continue;
        };
        let shared_conn = Arc::clone(shared);
        shared.spawn_tracked(async move {
            run_connection(shared_conn, stream, caller, permit).await;
        });
    }
}

fn activation_in_progress(report: &HealthReport) -> bool {
    use crate::control::{
        KERNEL_KEY, KERNEL_STATE_KEY, LOCAL_EMBEDDINGS_STATE_KEY, STATE_STARTING, STORAGE_STATE_KEY,
    };
    fn is_starting(metrics: &serde_json::Map<String, serde_json::Value>, key: &str) -> bool {
        metrics.get(key).and_then(serde_json::Value::as_str) == Some(STATE_STARTING)
    }
    crate::control::components(report).is_some_and(|components| {
        components.values().any(|component| {
            let metrics = component
                .get("metrics")
                .and_then(serde_json::Value::as_object);
            metrics.is_some_and(|metrics| {
                // A `starting` kernel block counts from any component here, while `host.status` reports the block only for `CONTEXT_COMPONENT`.
                is_starting(metrics, STORAGE_STATE_KEY)
                    || is_starting(metrics, LOCAL_EMBEDDINGS_STATE_KEY)
                    || metrics
                        .get(KERNEL_KEY)
                        .and_then(serde_json::Value::as_object)
                        .is_some_and(|kernel| is_starting(kernel, KERNEL_STATE_KEY))
            })
        })
    })
}

/// Internal health probes are neither routed requests nor client JSON operations (§9.3); callback failure is host-fatal.
fn spawn_health_task<H: HostHandler>(shared: &Arc<HostShared<H>>) {
    let shared = Arc::clone(shared);
    let shared_outer = Arc::clone(&shared);
    shared_outer.spawn_tracked(async move {
        loop {
            if shared.shutdown.is_cancelled() {
                return;
            }
            let handler = Arc::clone(&shared.handler);
            let deadline = shared.timing.lifecycle_callback_deadline;
            let watchdog = Arc::clone(&shared);
            // The probe is abort-exempt and self-bounded.
            // `abort_all` must not convert a healthy in-flight probe into `LifecycleFatal`; the internal deadline bounds the probe if the joining loop aborts.
            let probe = shared.spawn_lifecycle(async move {
                let callback = crate::panic_boundary::redact_sync(|| handler.health());
                tokio::select! {
                    biased;
                    // Shutdown cancels the informational probe.
                    // A probe that ignores shutdown keeps its tracker until the joining loop exits.
                    // shutdown budget.
                    () = watchdog.shutdown.cancelled() => None,
                    result = crate::lifecycle_deadline::within(
                        deadline,
                        crate::panic_boundary::redact(callback),
                    ) => {
                        match result {
                            Ok(report) => Some(report),
                            Err(_) => {
                                watchdog.fatal.trip(
                                    &watchdog.shutdown,
                                    "health callback deadline expired".to_owned(),
                                );
                                None
                            }
                        }
                    }
                }
            });
            // Degraded health-report storage does not make transport unready.
            let activation_in_progress = match shared.lifecycle_join("health", probe).await {
                Ok(Some(report)) => {
                    let activation_in_progress = activation_in_progress(&report);
                    *shared
                        .health_snapshot
                        .write()
                        .unwrap_or_else(std::sync::PoisonError::into_inner) = report;
                    activation_in_progress
                }
                Ok(None) => return,
                Err(_) => return,
            };
            let interval = if activation_in_progress {
                Duration::from_millis(50)
            } else {
                shared.timing.health_interval
            };
            tokio::select! {
                () = shared.shutdown.cancelled() => return,
                () = tokio::time::sleep(interval) => {}
            }
        }
    });
}

/// `shutdown_sequence` returns whether every host task was reaped before the shutdown deadline.
async fn shutdown_sequence<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    guard: &mut InstanceGuard,
) -> bool {
    let deadline = Instant::now() + shared.timing.shutdown_deadline;
    // The drain waits for each writer to finish, so it is a wait of the stall rule, also where no other connection
    // waits: a peer that leaves a frame with egress bytes, or its full pending set, unread for the stall bound is
    // retired then. The deadline above still ends the whole drain, and comes first for a frame taken late.
    let _drain = shared.egress_budget.wait_to_drain();

    // `accept_loop` has returned before shutdown freezes admission.
    // route opens and new routed dispatch observe `draining`.
    shared
        .draining
        .store(true, std::sync::atomic::Ordering::SeqCst);
    shared.registry.freeze_admission();

    // `begin_stopping` demotes the phase to `stopping` before removing the publication.
    // `begin_stopping` fences the phase demotion and publication removal while holding the instance lock.
    guard.begin_stopping();

    // `shutdown` settles each route's admitted work, emitting its terminals, before running each route's `route-gone` callback.
    // `shutdown` runs each route's `route-gone` before it fences read loops so `route-gone` can reject work admitted before admission froze.
    // `shutdown` fences and joins read-side producers only after every route drain reaches a terminal state.
    // Routes close concurrently, as in `close_generation`, so the drain is bounded by the slowest
    // route's settle plus `route-gone` rather than by their sum across every live route.
    let drain = async {
        let mut closes = tokio::task::JoinSet::new();
        for handle in shared.registry.all_routes() {
            let shared = Arc::clone(shared);
            closes.spawn(async move {
                let decision = shared.registry.begin_close(handle);
                close_route_decision(&shared, handle, decision).await;
            });
        }
        while closes.join_next().await.is_some() {}
        // Route `Goodbye` closes and the deferred closes they hand off to emit their routes'
        // `cancelled` terminals once the work stops, before read loops are fenced and
        // connection `Goodbye` is sent.
        shared.deferred_closes.close();
        shared.deferred_closes.wait().await;

        let generations: Vec<Arc<GenerationCore>> = shared
            .connections
            .lock()
            .expect("connections lock")
            .values()
            .cloned()
            .collect();

        for generation in &generations {
            generation.read_cancel.cancel();
            generation.read_tasks.close();
        }
        for generation in &generations {
            generation.read_tasks.wait().await;
        }

        send_connection_goodbyes(&generations, deadline).await;
        for generation in &generations {
            generation.token.cancel();
        }
        for generation in &generations {
            generation.shutdown_complete.cancel();
        }
    };
    let drained_in_time = timeout_at(deadline, drain).await.is_ok();

    if !drained_in_time {
        // Forced shutdown aborts tasks while preserving exactly-once `route-gone` and handler-drop ordering.
        shared.abort_all();
        force_close_all_routes(shared).await;
    }

    // `shutdown` closes `tracker` only after accepts, read loops, and dispatch loops stop so exiting connection tasks cannot race a late `Sockets` close.
    shared.shutdown.cancel();
    shared.tracker.close();
    if timeout_at(deadline, shared.tracker.wait()).await.is_err() {
        shared.abort_all();
        force_close_all_routes(shared).await;
        // `shutdown` waits up to `2 * lifecycle_callback_deadline` for the bind and `route-gone` callbacks before returning.
        // `shutdown` does not return while a callback owns the handler, because returning releases the instance lock.
        let lifecycle_chain = shared.timing.lifecycle_callback_deadline.saturating_mul(2);
        if timeout(lifecycle_chain, shared.tracker.wait())
            .await
            .is_err()
        {
            // `shutdown` trips the fatal latch if lifecycle callbacks exceed `2 * lifecycle_callback_deadline` rather than run shutdown concurrently.
            // Non-graceful shutdown retains the instance fence until `tracker` drains.
            shared.fatal.trip(
                &shared.shutdown,
                "lifecycle callback did not stop before handler shutdown".to_owned(),
            );
            return false;
        }
        // Routes whose dispatch tasks stopped only during this wait still owe route-gone.
        force_close_all_routes(shared).await;
        run_handler_shutdown(shared).await;
        return false;
    }
    run_handler_shutdown(shared).await && drained_in_time
}

async fn send_connection_goodbyes(generations: &[Arc<GenerationCore>], deadline: Instant) {
    let mut sends = tokio::task::JoinSet::new();
    for generation in generations {
        let generation = Arc::clone(generation);
        sends.spawn(async move { send_connection_goodbye(generation, deadline).await });
    }
    while sends.join_next().await.is_some() {}
}

/// Runs the handler shutdown callback exactly once, after route cleanup.
/// The callback is never aborted: a deadline overrun trips the fatal latch
/// and returns non-graceful while the still-tracked task keeps running, so
/// the handler stays owned until it actually stops.
async fn run_handler_shutdown<H: HostHandler>(shared: &Arc<HostShared<H>>) -> bool {
    // `run_handler_shutdown` uses first-caller-wins because abandon cleanup can run after a dropped `run` future while the original shutdown callback still runs.
    if shared
        .shutdown_callback_ran
        .swap(true, std::sync::atomic::Ordering::SeqCst)
    {
        return false;
    }
    let handler = Arc::clone(&shared.handler);
    let polls = crate::lifecycle_deadline::PollTime::default();
    let callback_polls = polls.clone();
    let returned = shared.shutdown_callback_returned.clone();
    let mut task = shared.spawn_lifecycle(async move {
        let callback = crate::panic_boundary::redact_sync(|| handler.shutdown());
        callback_polls
            .timing(crate::panic_boundary::redact(callback))
            .await;
        returned.cancel();
    });
    match crate::lifecycle_deadline::within_timed(
        shared.timing.lifecycle_callback_deadline,
        &mut task,
        &polls,
    )
    .await
    {
        Ok(Ok(())) => true,
        Ok(Err(join_err)) => {
            let kind = if join_err.is_panic() {
                "panicked"
            } else {
                "was aborted"
            };
            shared
                .fatal
                .trip(&shared.shutdown, format!("shutdown callback {kind}"));
            false
        }
        Err(_) => {
            shared.fatal.trip(
                &shared.shutdown,
                "shutdown callback deadline expired".to_owned(),
            );
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame_channel::{SenderQueue, frame_sender};
    use std::collections::HashMap;

    fn stalled_generation(id: u64) -> (Arc<GenerationCore>, SenderQueue) {
        let token = CancellationToken::new();
        let (writer, queue) = frame_sender(1, token.clone(), Duration::from_secs(1));
        (
            Arc::new(GenerationCore {
                id,
                caller: crate::person::Caller::Operator,
                token: token.clone(),
                read_cancel: token.child_token(),
                read_tasks: TaskTracker::new(),
                shutdown_complete: CancellationToken::new(),
                writer,
                pending: std::sync::Mutex::new(HashMap::new()),
                pings: std::sync::Mutex::new(HashMap::new()),
                busy_rejects: Arc::new(tokio::sync::Semaphore::new(1)),
                terminal_credits: Arc::new(tokio::sync::Semaphore::new(
                    crate::config::TERMINAL_CREDITS_PER_CONNECTION,
                )),
                next_ping_corr: std::sync::atomic::AtomicU64::new(1),
            }),
            queue,
        )
    }

    #[tokio::test(start_paused = true)]
    async fn stalled_generations_share_one_shutdown_goodbye_deadline() {
        let (first, mut first_queue) = stalled_generation(1);
        let (second, mut second_queue) = stalled_generation(2);
        let started = Instant::now();
        let deadline = started + Duration::from_millis(250);

        send_connection_goodbyes(&[first, second], deadline).await;

        assert_eq!(
            Instant::now().duration_since(started),
            Duration::from_millis(250)
        );
        for queue in [&mut first_queue, &mut second_queue] {
            let frame = queue.try_recv().expect("Goodbye was queued concurrently");
            assert_eq!(frame.bytes[4], crate::wire::FrameType::Goodbye as u8);
        }
    }

    #[test]
    fn activation_stays_in_progress_while_any_component_starts() {
        let report = |components: serde_json::Value| HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({ "components": components })),
        };
        let context = |metrics: serde_json::Value| {
            report(serde_json::json!({ "context": { "status": "ok", "metrics": metrics } }))
        };
        assert!(activation_in_progress(&context(
            serde_json::json!({ "storage_state": "starting" })
        )));
        assert!(activation_in_progress(&report(serde_json::json!({
            "local_embeddings": { "status": "ok", "metrics": { "local_embeddings_state": "starting" } }
        }))));
        // The kernel store opens after the cache store reports ready.
        assert!(activation_in_progress(&context(serde_json::json!({
            "storage_state": "ready",
            "kernel": { "kernel_state": "starting" },
        }))));
        assert!(!activation_in_progress(&context(serde_json::json!({
            "storage_state": "ready",
            "kernel": { "kernel_state": "ready" },
        }))));
        assert!(!activation_in_progress(&context(serde_json::json!({
            "storage_state": "unavailable",
            "kernel": { "kernel_state": "unavailable" },
        }))));
        assert!(
            !activation_in_progress(&context(serde_json::json!({
                "storage_state": "ready",
                "kernel": { "core_file_bytes": 4096 },
            }))),
            "a kernel block without `kernel_state` is not starting"
        );
        assert!(
            !activation_in_progress(&context(serde_json::json!({
                "storage_state": "ready",
                "kernel": "starting",
            }))),
            "a non-object kernel value is not a kernel block"
        );

        // One starting component keeps activation in progress while its siblings are ready.
        assert!(activation_in_progress(&report(serde_json::json!({
            "context": {
                "status": "ok",
                "metrics": { "storage_state": "ready", "kernel": { "kernel_state": "ready" } }
            },
            "local_embeddings": { "status": "ok", "metrics": { "local_embeddings_state": "starting" } },
        }))));
        assert!(!activation_in_progress(&report(serde_json::json!({
            "context": {
                "status": "ok",
                "metrics": { "storage_state": "ready", "kernel": { "kernel_state": "ready" } }
            },
            "local_embeddings": { "status": "ok", "metrics": { "local_embeddings_state": "ready" } },
        }))));
        // The scan is component-agnostic: a starting kernel block counts wherever the
        // handler reports it, even though `host.status` publishes the block only for `context`.
        assert!(
            activation_in_progress(&report(serde_json::json!({
                "context": { "status": "ok", "metrics": { "storage_state": "ready" } },
                "local_embeddings": {
                    "status": "ok",
                    "metrics": { "kernel": { "kernel_state": "starting" } }
                },
            }))),
            "a starting kernel block on a non-context component still counts"
        );

        assert!(!activation_in_progress(&HealthReport {
            status: crate::handler::HealthStatus::Ok,
            detail: None,
            metrics: None,
        }));
    }
}
