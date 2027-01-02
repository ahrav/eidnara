//! The blocking-pool placement of a transform pass.
//!
//! A pass's store work, its commit included, runs as units on the blocking pool. A unit is
//! one closure the request's runner executes through [`host_runtime::RequestCtx::run_blocking`],
//! so the host joins it on cancel and on route close and raises the panic-redaction guard on
//! its thread. The handler awaits each unit and decides what follows from what the unit
//! returned; a unit that cannot finish, because its thread panicked or the runtime stopped,
//! settles the request as an internal error rather than as an unavailable store.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use host_runtime::{BlockingWorkFailed, CancelSignal, RequestCtx};
use tokio::sync::OwnedSemaphorePermit;
#[cfg(any(test, feature = "test-support"))]
use tokio_util::sync::CancellationToken;

use crate::dispatch::PreparedOutcome;
use crate::metered_decode::ResidentMeter;
use crate::{
    HandlerCore, PassEnv, PreparedHistorySummarizerAction, RequestEntryProbe, TransformedPass,
};

/// Runs one unit of a pass off the async workers. The request's context is the runner in
/// production; tests supply one that runs the unit on a bare blocking thread.
pub(crate) trait UnitRunner: Send + Sync {
    /// Submits `work` when called, not when the future is first polled, and resolves with
    /// what the work returned or with why it produced nothing.
    fn run_unit(
        &self,
        work: Box<dyn FnOnce() -> UnitOutcome + Send>,
    ) -> Pin<Box<dyn Future<Output = Result<UnitOutcome, BlockingWorkFailed>> + Send + 'static>>;

    /// The request's cancellation, for a unit to read at its head before it does any work.
    fn cancel_signal(&self) -> CancelSignal;

    /// Whether an operator's command sent the request, by the hello of its connection.
    fn is_command(&self) -> bool {
        false
    }
}

impl UnitRunner for RequestCtx {
    fn run_unit(
        &self,
        work: Box<dyn FnOnce() -> UnitOutcome + Send>,
    ) -> Pin<Box<dyn Future<Output = Result<UnitOutcome, BlockingWorkFailed>> + Send + 'static>>
    {
        Box::pin(self.run_blocking(work))
    }

    fn cancel_signal(&self) -> CancelSignal {
        RequestCtx::cancel_signal(self)
    }

    fn is_command(&self) -> bool {
        RequestCtx::is_command(self)
    }
}

#[cfg(any(test, feature = "test-support"))]
#[derive(Default)]
pub(crate) struct DetachedRunner {
    pub(crate) cancel: CancellationToken,
    pub(crate) cancel_before_step: bool,
    pub(crate) units: Arc<std::sync::atomic::AtomicUsize>,
    /// A submitted unit waits in its own task for one permit from this gate before it runs; a closed gate refuses it as `RouteClosing`.
    pub(crate) gate: Option<Arc<tokio::sync::Semaphore>>,
}

#[cfg(any(test, feature = "test-support"))]
async fn join_blocking(
    joined: tokio::task::JoinHandle<UnitOutcome>,
) -> Result<UnitOutcome, BlockingWorkFailed> {
    match joined.await {
        Ok(outcome) => Ok(outcome),
        Err(join) if join.is_panic() => Err(BlockingWorkFailed::Panicked),
        Err(_) => Err(BlockingWorkFailed::RuntimeStopped),
    }
}

#[cfg(any(test, feature = "test-support"))]
impl UnitRunner for DetachedRunner {
    fn run_unit(
        &self,
        work: Box<dyn FnOnce() -> UnitOutcome + Send>,
    ) -> Pin<Box<dyn Future<Output = Result<UnitOutcome, BlockingWorkFailed>> + Send + 'static>>
    {
        self.units.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let Some(gate) = self.gate.clone() else {
            return Box::pin(join_blocking(tokio::task::spawn_blocking(work)));
        };
        // Submitted when called: the waiting task owns `work`, so a dropped future leaves the unit to run once the gate opens.
        let waiting = tokio::spawn(async move {
            match gate.acquire().await {
                Ok(_permit) => join_blocking(tokio::task::spawn_blocking(work)).await,
                Err(_) => Err(BlockingWorkFailed::RouteClosing),
            }
        });
        Box::pin(async move {
            waiting
                .await
                .unwrap_or(Err(BlockingWorkFailed::RuntimeStopped))
        })
    }

    fn cancel_signal(&self) -> CancelSignal {
        if self.cancel_before_step {
            self.cancel.cancel();
        }
        CancelSignal::observing(self.cancel.clone())
    }
}

/// What a request brings to the routing arms: the daemon's shared state, the route, the
/// body's probe, the meter that charged the decode, the runner for the pass's units, and the
/// instants that open the daemon's stage ledger.
pub(crate) struct PassEntry<'a> {
    pub(crate) core: &'a Arc<HandlerCore>,
    pub(crate) route: host_runtime::RouteHandle,
    pub(crate) probe: Option<&'a RequestEntryProbe>,
    pub(crate) meter: &'a ResidentMeter<'a>,
    pub(crate) runner: &'a dyn UnitRunner,
    pub(crate) clock: PassClock,
}

/// The two instants the daemon's stage ledger starts from: `received_at` when the handler took
/// the body, and `admitted_at` once the byte cap, the admission charge, and the lane probe have
/// run. The `admit` stage is the span between them; `lane_gate_and_decode` starts at
/// `admitted_at`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PassClock {
    pub(crate) received_at: std::time::Instant,
    pub(crate) admitted_at: std::time::Instant,
}

#[cfg(any(test, feature = "test-support"))]
impl PassClock {
    /// A clock for an entry that has no admission step of its own: both instants are now.
    pub(crate) fn now() -> Self {
        let now = std::time::Instant::now();
        Self {
            received_at: now,
            admitted_at: now,
        }
    }
}

/// What a unit hands back to the handler.
pub(crate) enum UnitOutcome {
    /// The pass settled; this is its outcome.
    Terminal(PreparedOutcome),
    Continue(Box<PassContinuation>),
}

pub(crate) struct PassContinuation {
    pub(crate) pass: TransformedPass,
    pub(crate) action: PreparedHistorySummarizerAction,
    pub(crate) env: Arc<PassEnv>,
}

pub(crate) enum HistorySummarizerFollowup {
    Unchanged,
    Published,
    Failed,
}

/// The environment drops this hold after its request fields, so charges cover their lifetime.
pub(crate) struct PassHold {
    pub(crate) _charges: Arc<[host_runtime::wire::ByteCharge]>,
    pub(crate) _page_apply: Option<Arc<PageApplyGuard>>,
    /// Last, so a waiting same-session pass wakes only after the page phase is released.
    pub(crate) _lane: SessionPass,
}

/// Keeps a paged session's `Applying` phase until the pass has settled or has been given up.
/// The page lane holds one clone to disarm after `finish_apply`; the pass holds another, so
/// the phase is released after the last unit's thread has finished, never while it may still
/// be committing. The lineage rule's job that reads the window holds one too, so the staged
/// bytes stay counted until it is over.
pub(crate) struct PageApplyGuard {
    core: Arc<HandlerCore>,
    session_id: String,
    transform_id: String,
    finished: std::sync::atomic::AtomicBool,
}

impl PageApplyGuard {
    pub(crate) fn new(core: Arc<HandlerCore>, session_id: String, transform_id: String) -> Self {
        Self {
            core,
            session_id,
            transform_id,
            finished: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// `finish_apply` ran; the drop has nothing to release.
    pub(crate) fn disarm(&self) {
        self.finished
            .store(true, std::sync::atomic::Ordering::Release);
    }
}

impl Drop for PageApplyGuard {
    fn drop(&mut self) {
        if self.finished.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        self.core
            .transform_pages
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .release_applying(&self.session_id, &self.transform_id);
    }
}

/// The cap matches the serving runtime's worker count rather than the blocking pool's much larger limit.
/// Permits cover executing units, their store-lock waits, and a first unit's half-second wait for the named-file history reader, but not async history_summarizer waits.
pub(crate) const TRANSFORM_UNITS_AT_ONCE: usize = 4;

pub(crate) const TRANSFORM_WAITERS_AT_MOST: usize = 12;

pub(crate) const TRANSFORM_ADMISSION_PERMITS: usize =
    TRANSFORM_UNITS_AT_ONCE + TRANSFORM_WAITERS_AT_MOST;

/// The permit a unit holds while it runs.
pub(crate) type UnitPermit = OwnedSemaphorePermit;

pub(crate) type AdmissionPermit = OwnedSemaphorePermit;

/// Per-session transform lanes (spec D3): at most one active and one waiting pass per session
/// id, whatever route carries it. A session has an entry while it has an active pass; the value
/// is the waiting pass's wake-up, which the active pass's [`SessionPass`] fires as it drops. Join
/// and hand-off both happen under this one lock, so passes activate in the order they joined.
#[derive(Default)]
pub(crate) struct SessionLanes(
    pub(crate)  std::sync::Mutex<
        std::collections::HashMap<String, Option<tokio::sync::oneshot::Sender<()>>>,
    >,
);

/// One pass's place in its session lane. It rides in the pass's [`PassHold`], so it is released
/// after the last unit's thread and the pass's emergency waits and final settlement finish,
/// never while a unit may still commit. Detached work the pass starts (the history_summarizer
/// firing's publication, checkpoint fragment writes) outlives it and is fenced by its own
/// publication checks, not by the lane.
pub(crate) struct SessionPass {
    lanes: Arc<SessionLanes>,
    session_id: String,
    /// `Some` while the pass waits; the lane is handed over by a send on it.
    waiting: Option<tokio::sync::oneshot::Receiver<()>>,
}

impl SessionLanes {
    /// Joins the session's lane without waiting; `None` when it already holds two passes.
    pub(crate) fn join(self: &Arc<Self>, session_id: &str) -> Option<SessionPass> {
        let mut lanes = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let waiting = match lanes.entry(session_id.to_string()) {
            std::collections::hash_map::Entry::Vacant(lane) => {
                lane.insert(None);
                None
            }
            std::collections::hash_map::Entry::Occupied(mut lane) if lane.get().is_none() => {
                let (wake, waiting) = tokio::sync::oneshot::channel();
                *lane.get_mut() = Some(wake);
                Some(waiting)
            }
            std::collections::hash_map::Entry::Occupied(_) => return None,
        };
        Some(SessionPass {
            lanes: Arc::clone(self),
            session_id: session_id.to_string(),
            waiting,
        })
    }
}

impl SessionPass {
    /// Waits, abortably, until the pass is the session's active pass.
    pub(crate) async fn activate(mut self) -> Self {
        if let Some(waiting) = self.waiting.as_mut() {
            // Only this pass's own Drop drops the sender unsent, so the wait ends in a hand-off.
            let handed_off = waiting.await;
            debug_assert!(
                handed_off.is_ok(),
                "a waiting lane sender was dropped unsent"
            );
        }
        self.waiting = None;
        self
    }
}

impl Drop for SessionPass {
    fn drop(&mut self) {
        let mut lanes = self
            .lanes
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A waiter dropped after its hand-off was sent is the active pass.
        let active = self
            .waiting
            .as_mut()
            .is_none_or(|waiting| waiting.try_recv().is_ok());
        let Some(wake) = lanes.get_mut(&self.session_id) else {
            return;
        };
        if !active {
            *wake = None;
            return;
        }
        if wake.take().is_some_and(|wake| wake.send(()).is_ok()) {
            return;
        }
        lanes.remove(&self.session_id);
    }
}

#[cfg(any(test, feature = "test-support"))]
impl crate::Handler {
    /// [`crate::Handler::dispatch_value_for_test_observed`] for a request that `cancel` can cancel at any time.
    pub async fn dispatch_value_for_test_cancellable(
        &self,
        route: host_runtime::RouteHandle,
        request: serde_json::Value,
        cancel: CancellationToken,
    ) -> (PreparedOutcome, usize) {
        let runner = DetachedRunner {
            cancel,
            ..Default::default()
        };
        let units = Arc::clone(&runner.units);
        let outcome = self.dispatch_value_on(route, request, runner).await;
        (outcome, units.load(std::sync::atomic::Ordering::SeqCst))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use host_runtime::BlockingWorkFailed;

    use super::{DetachedRunner, UnitOutcome, UnitRunner};

    fn runner(gate: &Arc<tokio::sync::Semaphore>) -> DetachedRunner {
        DetachedRunner {
            gate: Some(Arc::clone(gate)),
            ..Default::default()
        }
    }

    fn work(ran: &Arc<AtomicBool>) -> Box<dyn FnOnce() -> UnitOutcome + Send> {
        let ran = Arc::clone(ran);
        Box::new(move || {
            ran.store(true, Ordering::SeqCst);
            UnitOutcome::Terminal(crate::dispatch::PreparedOutcome::Streamed)
        })
    }

    /// The gated unit is submitted when `run_unit` is called, as the trait requires, so it runs once the gate opens even when its caller dropped the returned future.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_gated_unit_is_submitted_at_the_call_and_runs_after_its_future_is_dropped() {
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        let ran = Arc::new(AtomicBool::new(false));
        drop(runner(&gate).run_unit(work(&ran)));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!ran.load(Ordering::SeqCst), "the gate holds the unit");
        gate.add_permits(1);
        let started = std::time::Instant::now();
        while !ran.load(Ordering::SeqCst) {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "the submitted unit runs once the gate opens"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// A closed gate grants no permit, so the unit it guards is refused unrun.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_closed_gate_refuses_the_unit_without_running_it() {
        let gate = Arc::new(tokio::sync::Semaphore::new(0));
        gate.close();
        let ran = Arc::new(AtomicBool::new(false));
        let outcome = runner(&gate).run_unit(work(&ran)).await;
        assert!(matches!(outcome, Err(BlockingWorkFailed::RouteClosing)));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(!ran.load(Ordering::SeqCst));
    }
}
