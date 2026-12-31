//!
//! The boundary excludes private predecessor SDK types.
//! Handlers do not receive socket frames, credentials, correlations, or route allocation.
//! The host owns lifecycle transitions, terminal arbitration, and wire emission.

use std::collections::BTreeMap;
use std::future::Future;
use std::io;
use std::path::PathBuf;

use tokio_util::sync::CancellationToken;
use tokio_util::task::task_tracker::TaskTrackerToken;

use crate::config::HostInit;
use crate::projects::ProjectList;

///
/// The host retains `provides` as raw JSON so `catalog.list` returns it without lossy rewriting.
/// The host reads each entry's top-level `role` for admission.
#[derive(Debug, Clone)]
pub struct ManifestSnapshot {
    pub module_id: String,
    pub module_version: String,
    /// `provides` retains the complete manifest array, including tool schemas.
    pub provides: Vec<serde_json::Value>,
    /// `control_ops` lists only implemented module control operations.
    pub control_ops: Vec<String>,
}

/// What is left to ask for the reason why a host has no runner, `None` where it has one by then. It may read a small file,
/// but opens and hashes none of a runner. The host asks on a thread that it leaves behind where the answer takes longer
/// than a quarter of a second. A late answer serves later routes, and the shutdown does not wait for that thread. So the
/// question owns what the answer needs and nothing of the handler.
pub type RunnerQuestion = Box<dyn FnOnce() -> Option<&'static str> + Send>;

/// The host allocates each `(channel, epoch)` route before binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RouteHandle {
    pub channel: u16,
    pub epoch: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TargetKind {
    ToolProvider,
    ManagementSurface,
}

impl TargetKind {
    pub fn parse(kind: &str) -> Option<Self> {
        match kind {
            "tool_provider" => Some(Self::ToolProvider),
            "management_surface" => Some(Self::ManagementSurface),
            _ => None,
        }
    }
}

/// Each route uses its module's pending-request and handler-task permit class.
///
/// `ResourceDeclaration` fixes the route class for every module.
/// The host stores the class on each route at bind time and dispatch reads that stored value.
/// The host never parses application bodies to select a permit class.
/// Reserved work and general traffic use separate admission capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RouteClass {
    /// `General` draws on capacity remaining after every reservation.
    /// A zero-reservation handler uses only `General`.
    #[default]
    General,
    /// `Reserved` draws only on permits reserved for its module at startup.
    Reserved,
}

/// Modules declare reserved runtime resources before initialization.
///
/// Before handler initialization, the runtime sums declarations across all modules.
/// The runtime removes reserved pending and task slots from the configured general limits.
/// The runtime assigns reserved pending and task slots to a separate permit class.
/// The runtime subtracts retained resident bytes from the ingress pool alongside the resident catalog.
/// Startup rejects configurations that leave fewer than one general pending slot, one general task slot, or one maximum-size ingress body.
/// The all-zero declaration preserves single-pool behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceDeclaration {
    /// `reserved_handler_tasks` is deducted from `max_handler_tasks` for the module's reserved permit class.
    pub reserved_handler_tasks: usize,
    /// `reserved_pending_requests` is deducted from `max_pending_requests` for the module's reserved permit class.
    pub reserved_pending_requests: usize,
    /// `retained_resident_bytes` is deducted from ingress capacity; the module enforces its internal memory budget.
    pub retained_resident_bytes: u64,
    /// `general_task_hold_bound` limits general-pool handler tasks parked on internal admission.
    /// Parked tasks use the general pool.
    /// Startup sums `general_task_hold_bound` across modules.
    /// Startup rejects configurations whose parked tasks could consume every general slot.
    /// Consuming every general slot would let one module's waiting traffic starve other routes of dispatch capacity.
    /// `general_task_hold_bound = 0` declares no long-parked general tasks.
    pub general_task_hold_bound: usize,
    /// The permit class every route bound to this module dispatches under.
    pub route_class: RouteClass,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteTarget {
    pub module_id: String,
    pub kind: TargetKind,
}

/// `RouteIdentity` fields are unverified claims that scope handler state but never grant authority.
#[derive(Clone, PartialEq, Eq)]
pub struct RouteIdentity {
    pub project_root: PathBuf,
    pub harness: String,
    pub session: String,
    /// The principal on whose behalf the route is opened, where the request names one.
    pub principal: Option<String>,
    pub consumer_module_id: Option<String>,
    pub consumer_launch_nonce: Option<String>,
    pub consumer_capabilities: Vec<String>,
    pub admission_facts: Option<serde_json::Value>,
    pub credential_fingerprints: BTreeMap<String, String>,
    /// Where the caller's harness sends the calls of each provider that it states one for:
    /// [`crate::model_execution::provider_address::NOT_MOVED`], or an address, which can hold a secret.
    pub provider_addresses: BTreeMap<String, String>,
}

impl std::fmt::Debug for RouteIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // `Debug` exposes only structural metadata because identity claims may contain sensitive data.
        f.debug_struct("RouteIdentity")
            .field("project_root_len", &self.project_root.as_os_str().len())
            .field("harness_len", &self.harness.len())
            .field("session_len", &self.session.len())
            .field("principal", &self.principal.is_some())
            .field("consumer_module_id", &self.consumer_module_id.is_some())
            .field(
                "consumer_launch_nonce",
                &self.consumer_launch_nonce.is_some(),
            )
            .field("consumer_capabilities", &self.consumer_capabilities.len())
            .field("admission_facts", &self.admission_facts.is_some())
            .field(
                "credential_fingerprints",
                &self.credential_fingerprints.len(),
            )
            .field("provider_addresses", &self.provider_addresses.len())
            .finish()
    }
}

/// How the credential that a route claims for a provider differs from the host's credential.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialDifference {
    /// The route and the host hold different credentials for the provider, or the host holds none and another route of
    /// the harness claimed another one first.
    Differs,
    /// The route claims a credential for a provider that the host holds none for, the first one that an accepted route
    /// of its harness claimed for it.
    AbsentOnHost,
    /// The host holds a credential for a provider that the route claims none for.
    AbsentOnRoute,
}

/// The providers for which a route and the host do not hold the same credential. An empty map means that no provider differs.
pub type CredentialDifferences = BTreeMap<&'static str, CredentialDifference>;

/// How the entry of `identity.provider_addresses` that a route brings for a provider stands to the one that the host keeps
/// for the route's harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AddressDifference {
    /// The route brings no entry, whether the host keeps one or not.
    AbsentOnRoute,
    /// The route brings another entry than the one that the host keeps.
    Differs,
}

/// The providers for which a route's entry is missing or is not the kept one. An empty map does not say that the host
/// keeps an entry.
pub type AddressDifferences = BTreeMap<&'static str, AddressDifference>;

/// What the host found when it compared what a route shows with its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteDifferences {
    pub credentials: CredentialDifferences,
    pub addresses: AddressDifferences,
}

/// What turns a route's memory off. The first of several is the one that a route's answer names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryOffCause {
    /// The file gives no JSON object or cannot be looked up, and no object admitted from it stands in for it.
    UnreadFile,
    /// The file, or an earlier version that stands in for it, turns `memory.enabled` off.
    Switch,
}

/// Whose configuration file it is, in the order in which a route's answer names one of several with one cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryOffTier {
    User,
    Project,
    /// The project tier at the root of the checkout that holds the bound project.
    CheckoutRoot,
}

/// The configuration file that turns a route's memory off. The least of several is the one that a route's answer names.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct MemoryOff {
    pub cause: MemoryOffCause,
    pub tier: MemoryOffTier,
    /// The file's name, without a directory.
    pub file: String,
}

#[derive(Clone, PartialEq, Eq)]
pub enum BindOutcome {
    Accept,
    /// `Reject` prevents route publication and terminates the `route.open` correlation with an error.
    Reject {
        code: String,
        message: String,
    },
}

impl std::fmt::Debug for BindOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Handler-controlled rejection codes and messages may contain identity data, so diagnostics expose only lengths.
        match self {
            Self::Accept => f.write_str("Accept"),
            Self::Reject { code, message } => f
                .debug_struct("Reject")
                .field("code_len", &code.len())
                .field("message_len", &message.len())
                .finish(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Ok,
    Degraded,
    Failing,
}

impl HealthStatus {
    /// Wire spelling shared by `host.status` bodies, component reports, and the client decoder.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Degraded => "degraded",
            Self::Failing => "failing",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Ok, Self::Degraded, Self::Failing]
            .into_iter()
            .find(|status| status.as_str() == text)
    }
}

/// Client JSON operations do not expose the health snapshot.
/// (protocol §9.3).
#[derive(Debug, Clone)]
pub struct HealthReport {
    pub status: HealthStatus,
    pub detail: Option<String>,
    pub metrics: Option<serde_json::Value>,
}

impl HealthReport {
    pub fn ok() -> Self {
        Self {
            status: HealthStatus::Ok,
            detail: None,
            metrics: None,
        }
    }
}

///
/// `RequestCtx::reserve_output` must reserve output storage before allocation; preallocated `Vec`s cannot bypass host limits.
/// resident-byte budget:
///
/// ```compile_fail
/// # use host_runtime::RequestOutcome;
/// let _ = RequestOutcome::Response {
///     body: Vec::<u8>::new(),
///     binary: false,
/// };
/// ```
pub enum RequestOutcome {
    /// The `binary` flag has the same semantics as `RequestCtx::stream`.
    /// items.
    Response { body: OutputBuffer, binary: bool },
    /// An application failure causes the host to emit one canonical `Error` terminal.
    Error {
        code: String,
        message: String,
        /// The delay is advisory; callers may retry sooner.
        retry_after_ms: Option<u64>,
    },
    /// The host emits `StreamEnd` after items emitted through `RequestCtx::stream`.
    /// The host emits the `StreamEnd` terminal.
    Streamed,
}

impl RequestOutcome {
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Error {
            code: code.into(),
            message: message.into(),
            retry_after_ms: None,
        }
    }

    pub fn error_retry_after(
        code: impl Into<String>,
        message: impl Into<String>,
        retry_after_ms: u64,
    ) -> Self {
        Self::Error {
            code: code.into(),
            message: message.into(),
            retry_after_ms: Some(retry_after_ms),
        }
    }
}

impl std::fmt::Debug for RequestOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Handler-controlled error codes and messages can contain request or identity data; diagnostics expose only their lengths.
        // Handler-controlled error codes and messages can contain request or identity data; diagnostics expose only their lengths.
        // Protocol V24 diagnostics expose only error-code and message lengths, matching `OutputBuffer` and `RequestCtx`.
        match self {
            Self::Response { body, binary } => f
                .debug_struct("Response")
                .field("body", body)
                .field("binary", binary)
                .finish(),
            Self::Error {
                code,
                message,
                retry_after_ms,
            } => f
                .debug_struct("Error")
                .field("code_len", &code.len())
                .field("message_len", &message.len())
                .field("retry_after_ms", retry_after_ms)
                .finish(),
            Self::Streamed => f.write_str("Streamed"),
        }
    }
}

/// The semantic request body owns its resident-byte charge.
/// The host decodes or copies transport bytes before construction, so asynchronous handler work never retains a receive lease.
/// Asynchronous handler work never retains a receive lease.
pub struct InputBuffer {
    pub(crate) body: Vec<u8>,
    pub(crate) _charge: crate::wire::ByteCharge,
}

impl InputBuffer {
    pub fn len(&self) -> usize {
        self.body.len()
    }

    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.body
    }

    /// The observer outlives the buffer without retaining its charge or permitting budget mutation.
    #[cfg(feature = "test-support")]
    pub fn ingress_charge_for_test(&self) -> (usize, impl Fn() -> usize + Send + Sync + 'static) {
        (self._charge.bytes(), self._charge.observe_pool())
    }
}

impl std::ops::Deref for InputBuffer {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.body
    }
}

impl std::fmt::Debug for InputBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Application data stays out of diagnostics (protocol V24).
        f.debug_struct("InputBuffer")
            .field("len", &self.body.len())
            .finish()
    }
}

///
/// The host acquires the resident-byte charge before allocating this buffer.
/// The buffer's fixed maximum prevents writes from exceeding its reservation.
/// the charge moves with the body into the connection writer.
pub struct OutputBuffer {
    pub(crate) body: Vec<u8>,
    pub(crate) direct: Option<DirectOutput>,
    pub(crate) charge: crate::wire::ByteCharge,
    pub(crate) max_len: usize,
}

pub(crate) struct DirectOutput {
    pub(crate) len: usize,
    pub(crate) serializer: crate::frame_channel::DirectWrite,
}

pub(crate) enum OutputParts {
    Owned(Vec<u8>, crate::wire::ByteCharge),
    Direct(DirectOutput, crate::wire::ByteCharge),
}

impl std::fmt::Debug for OutputBuffer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Diagnostics expose only the reserved output length, not application data.
        // Diagnostics mirror `RequestCtx` by exposing only the body length.
        // policy.
        f.debug_struct("OutputBuffer")
            .field("len", &self.len())
            .field("max_len", &self.max_len)
            .field("direct", &self.direct.is_some())
            .finish()
    }
}

impl OutputBuffer {
    pub fn len(&self) -> usize {
        self.direct
            .as_ref()
            .map_or(self.body.len(), |body| body.len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn capacity(&self) -> usize {
        self.max_len
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.body
    }

    /// `OutputBuffer::append` appends bytes without allocating beyond the host reservation.
    pub fn extend_from_slice(&mut self, bytes: &[u8]) -> Result<(), StreamClosed> {
        if self.direct.is_some() || bytes.len() > self.max_len.saturating_sub(self.body.len()) {
            return Err(StreamClosed);
        }
        self.body.extend_from_slice(bytes);
        Ok(())
    }

    /// `OutputBuffer::resize` resizes within the fixed reservation without permitting further growth.
    pub fn resize(&mut self, new_len: usize, value: u8) -> Result<(), StreamClosed> {
        if self.direct.is_some() || new_len > self.max_len {
            return Err(StreamClosed);
        }
        self.body.resize(new_len, value);
        Ok(())
    }

    pub(crate) fn into_parts(self) -> OutputParts {
        match self.direct {
            Some(direct) => OutputParts::Direct(direct, self.charge),
            None => {
                // Charge resident allocation bytes, not written length: a small body must not keep
                // a large reservation's memory while its charge says otherwise.
                let mut body = self.body;
                let mut charge = self.charge;
                body.shrink_to(body.len() + crate::wire::HEADER_LEN);
                charge.shrink_to(body.capacity().max(body.len() + crate::wire::HEADER_LEN));
                OutputParts::Owned(body, charge)
            }
        }
    }
}

impl io::Write for OutputBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.extend_from_slice(bytes).map_err(|_| {
            io::Error::new(io::ErrorKind::WriteZero, "output reservation exhausted")
        })?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Dropping `RequestCtx` without returning an outcome leaves settlement to the host through cancellation or teardown.
/// Dropping `RequestCtx` without returning an outcome leaves settlement to the host through cancellation or teardown.
///
/// `RequestCtx` hides transport correlations and sockets.
/// credentials:
///
/// ```compile_fail
/// fn no_correlation(ctx: host_runtime::RequestCtx) { let _ = ctx.corr; }
/// ```
///
/// ```compile_fail
/// fn no_socket(ctx: host_runtime::RequestCtx) { let _ = ctx.socket; }
/// ```
///
/// ```compile_fail
/// fn no_credentials(ctx: host_runtime::RequestCtx) { let _ = ctx.credentials; }
/// ```
pub struct RequestCtx {
    pub route: RouteHandle,
    /// `RequestBody` owns an opaque semantic body; `binary` selects binary or JSON encoding.
    /// Retaining the body retains its ingress byte charge.
    pub body: InputBuffer,
    pub binary: bool,
    pub(crate) cancel: CancellationToken,
    pub(crate) stream: crate::dispatch::StreamSink,
    /// `scratch` funds request scratch and request-derived ownership.
    /// `scratch` is separate from the pool that charged `body`.
    /// `scratch` charges cannot stall another connection's frame admission.
    pub(crate) scratch: crate::wire::ByteBudget,
    /// The request, route, and host trackers retain this request's blocking work.
    pub(crate) work: WorkLedgers,
}

/// The trackers a request's blocking work is entered in.
#[derive(Clone)]
pub(crate) struct WorkLedgers {
    pub(crate) request: tokio_util::task::TaskTracker,
    pub(crate) route: tokio_util::task::TaskTracker,
    pub(crate) host: tokio_util::task::TaskTracker,
}

/// Blocking work that produced no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BlockingWorkFailed {
    /// The closure panicked; the redacting hook queued its diagnostic, which the log's writer can drop.
    Panicked,
    /// The runtime stopped before the work ran or before its result was delivered.
    RuntimeStopped,
    /// The route was already closing when the work was offered, so it was not run: work
    /// entered after the route's fence has drained would run outside every join.
    RouteClosing,
}

impl std::fmt::Display for BlockingWorkFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            BlockingWorkFailed::Panicked => "request blocking work panicked",
            BlockingWorkFailed::RuntimeStopped => "request blocking work was not run to a result",
            BlockingWorkFailed::RouteClosing => {
                "request blocking work was offered to a closing route"
            }
        })
    }
}

impl std::error::Error for BlockingWorkFailed {}

/// Hides the `CancellationToken` methods that can cancel or derive request tokens, so a
/// handler cannot settle its own request as cancelled.
///
/// ```compile_fail
/// fn no_cancel(signal: host_runtime::CancelSignal) { signal.cancel(); }
/// ```
///
/// ```compile_fail
/// fn no_guard(signal: host_runtime::CancelSignal) { let _ = signal.drop_guard(); }
/// ```
#[derive(Clone, Debug)]
pub struct CancelSignal {
    token: CancellationToken,
}

impl CancelSignal {
    /// A signal over `token`. The signal observes the token and cannot cancel it, so handing
    /// one out grants nothing beyond the read.
    #[cfg(feature = "test-support")]
    pub fn observing(token: CancellationToken) -> Self {
        Self { token }
    }

    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }

    /// The future resolves when the host requests cancellation; it borrows nothing, so a task
    /// that outlives the handler can hold it.
    pub fn cancelled(&self) -> impl Future<Output = ()> + Send + 'static {
        self.token.clone().cancelled_owned()
    }
}

impl RequestCtx {
    /// The future resolves when the host requests cancellation.
    /// The request may still complete because the host's first-terminal-wins arbiter selects the outcome.
    pub fn cancelled(&self) -> impl Future<Output = ()> + Send + '_ {
        self.cancel.cancelled()
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// A handle on this request's cancellation that owns no borrow, for work that runs where
    /// `cancelled()` cannot be awaited: a blocking closure checks it at its safe points, since
    /// the host cannot stop a thread that has started. The handle observes only; the host is
    /// the sole party that cancels a request.
    pub fn cancel_signal(&self) -> CancelSignal {
        CancelSignal {
            token: self.cancel.clone(),
        }
    }

    /// Reserves capacity and its resident-byte charge before allocating output.
    ///
    /// The returned buffer holds at most `max_len` body bytes and transfers its charge into a unary response or stream item.
    pub async fn reserve_output(&self, max_len: usize) -> Result<OutputBuffer, StreamClosed> {
        self.stream.reserve(max_len).await
    }

    /// `output_from_writer` reserves `exact_len` bytes and defers serialization.
    pub async fn output_from_writer(
        &self,
        exact_len: usize,
        serializer: impl FnOnce(&mut dyn io::Write) -> io::Result<()> + Send + 'static,
    ) -> Result<OutputBuffer, StreamClosed> {
        self.stream
            .reserve_direct(exact_len, Box::new(serializer))
            .await
    }

    /// [`Self::output_from_writer`] for a serializer the caller already boxed.
    pub async fn output_from_direct_write(
        &self,
        exact_len: usize,
        serializer: crate::frame_channel::DirectWrite,
    ) -> Result<OutputBuffer, StreamClosed> {
        self.stream.reserve_direct(exact_len, serializer).await
    }

    /// The reservation covers request-derived allocations, including parse scratch and owned trees decoded from `body`.
    /// The reservation covers state whose lifetime is the request rather than the response.
    ///
    /// `None` means the pool cannot cover the request now; reserve before allocating.
    /// Reserving after allocation lets the allocation escape the resident envelope.
    /// Concurrent requests can each exceed the envelope by their full allocation.
    /// The returned charge releases on drop; retain it while the charged bytes are resident.
    /// are live.
    pub fn try_reserve_resident(&self, bytes: usize) -> Option<crate::wire::ByteCharge> {
        self.scratch.try_charge(bytes)
    }

    /// The resident ceiling bounds `try_reserve_resident`.
    /// Reservations above the resident ceiling cannot be acquired.
    /// Callers treat requests above the resident ceiling as permanent rejection, not retryable backpressure.
    pub fn resident_capacity(&self) -> usize {
        self.scratch.capacity()
    }

    /// The stream queues one nonterminal `StreamData` item in order.
    /// The method returns `Err` after cancellation, terminal selection, or connection loss.
    /// After `Err`, `stream` cannot queue another item.
    pub async fn stream(&self, item: OutputBuffer, binary: bool) -> Result<(), StreamClosed> {
        self.stream.send(item, binary).await
    }

    /// Runs `work` on the blocking pool as this request's work.
    /// The blocking thread raises the redaction guard before invoking `work`.
    /// A panic in `work` is redacted and surfaces as [`BlockingWorkFailed::Panicked`].
    /// Route close and host shutdown join detached work.
    /// Dropping the returned future detaches the result, not the physical completion tokens.
    /// Captures dropped by `work` release their charges on return or unwind.
    /// Captures moved into the result release when their final owner drops them.
    ///
    /// The calling runtime submits work immediately, without polling the returned future.
    /// Calling this method outside a Tokio runtime panics.
    /// Started work must terminate on its own or observe [`cancel_signal`] at safe points.
    /// Work that outlives its route's close budget keeps that route closing with its channel
    /// reserved; the route's `cancelled` terminals and route-gone follow the end of the work, and
    /// the host stops with `HostError::LifecycleFatal` once such held work exceeds a fixed bound.
    /// The handler task is the intended caller.
    /// A surviving task can submit work after request cancellation has drained its ledger.
    /// Route close and host shutdown still join that late work.
    /// A closed route refuses new work with [`BlockingWorkFailed::RouteClosing`].
    ///
    /// [`cancel_signal`]: RequestCtx::cancel_signal
    pub fn run_blocking<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> impl Future<Output = Result<T, BlockingWorkFailed>> + Send + 'static {
        self.work.run_blocking(work)
    }
}

/// The one seam every piece of request-scoped blocking work enters: the request's private
/// input copy and every handler `run_blocking` call register in the same three trackers, so
/// cancellation, route close, and host shutdown join all of it.
impl WorkLedgers {
    pub(crate) fn run_blocking<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> impl Future<Output = Result<T, BlockingWorkFailed>> + Send + 'static {
        let (result_tx, result_rx) = tokio::sync::oneshot::channel();
        // Registration precedes the closed check so accepted work holds the drain open.
        let captured = BlockingTaskValue {
            value: RedactedValue(Some(work)),
            completion: (self.host.token(), self.request.token(), self.route.token()),
        };
        let join_work = (captured.completion.0.clone(), captured.completion.2.clone());
        if self.route.is_closed() {
            drop(join_work);
            drop(captured);
            drop(result_tx);
            return blocking_result(result_rx, BlockingWorkFailed::RouteClosing);
        }
        let blocking = tokio::task::spawn_blocking(move || {
            let mut captured = captured;
            let work = captured
                .value
                .0
                .take()
                .expect("blocking work is invoked once");
            let outcome = crate::panic_boundary::redact_sync(|| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
            });
            BlockingTaskValue {
                value: RedactedValue(Some(outcome)),
                completion: captured.completion,
            }
        });
        // Work and unobserved output retain tokens even if runtime shutdown drops the observer.
        let join_task = self.request.track_future(async move {
            let _join_work = join_work;
            if let Ok(mut output) = blocking.await {
                let outcome = output
                    .value
                    .0
                    .take()
                    .expect("blocking output is delivered once");
                crate::panic_boundary::redact_sync(|| {
                    let _ = result_tx.send(RedactedValue(Some(outcome)));
                });
            }
        });
        tokio::spawn(join_task);
        blocking_result(result_rx, BlockingWorkFailed::RuntimeStopped)
    }
}

// Field order keeps completion tokens alive while `value` is dropped.
struct BlockingTaskValue<T> {
    value: RedactedValue<T>,
    completion: (TaskTrackerToken, TaskTrackerToken, TaskTrackerToken),
}

#[derive(Debug)]
struct RedactedValue<T>(Option<T>);

impl<T> Drop for RedactedValue<T> {
    fn drop(&mut self) {
        crate::panic_boundary::drop_redacted(self.0.take());
    }
}

/// Resolves a blocking result from its channel; a channel with no sender reports `unrun`.
async fn blocking_result<T: Send + 'static>(
    result_rx: tokio::sync::oneshot::Receiver<RedactedValue<std::thread::Result<T>>>,
    unrun: BlockingWorkFailed,
) -> Result<T, BlockingWorkFailed> {
    let outcome = match result_rx.await {
        Ok(mut outcome) => outcome.0.take().expect("blocking outcome is consumed once"),
        Err(_) => return Err(unrun),
    };
    match outcome {
        Ok(value) => Ok(value),
        Err(payload) => {
            crate::panic_boundary::drop_redacted(payload);
            Err(BlockingWorkFailed::Panicked)
        }
    }
}

impl std::fmt::Debug for RequestCtx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The body is application data and must stay out of diagnostics
        // (protocol V24).
        f.debug_struct("RequestCtx")
            .field("route", &self.route)
            .field("body_len", &self.body.len())
            .field("binary", &self.binary)
            .finish()
    }
}

/// Output reservation or streaming cannot proceed after admission rejection, cancellation, terminal selection, or connection loss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamClosed;

impl std::fmt::Display for StreamClosed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "request output is no longer accepted")
    }
}

impl std::error::Error for StreamClosed {}

#[derive(Debug)]
pub struct InitError(pub String);

impl std::fmt::Display for InitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "handler initialization failed: {}", self.0)
    }
}

impl std::error::Error for InitError {}

/// The directly linked handler the host dispatches to. One implementation serves every
/// module in the static composite; the host owns the wire, routes, and lifecycle, and
/// calls these methods in the order the wire protocol fixes: `install_connection_key`,
/// `initialize`, `activate`, then `bind_compared`, `handle`, `route_gone`, and `health` until
/// `shutdown`.
pub trait HostHandler: Send + Sync + 'static {
    /// The immutable module manifests the host publishes through its catalog.
    fn manifests(&self) -> Vec<ManifestSnapshot>;

    /// Implementations return one immutable `ResourceDeclaration` for each `manifests` entry.
    /// The host reads declarations once before initialization, in manifest order.
    /// The default returns zero-reservation declarations for every module.
    /// Zero reservations preserve existing single-pool admission.
    fn resource_declarations(&self) -> Vec<ResourceDeclaration> {
        vec![ResourceDeclaration::default(); self.manifests().len()]
    }

    /// `install_connection_key` installs the incarnation bearer used for protocol-internal credential-row fingerprints.
    /// The host calls `install_connection_key` before component initialization or route binding.
    /// `_daemon_id` is the id under which this incarnation is recorded and published.
    fn install_connection_key(&self, _key: [u8; 32], _daemon_id: [u8; 16]) {}

    fn initialize(&self, init: HostInit) -> impl Future<Output = Result<(), InitError>> + Send;

    /// `activate` runs after transport publication and before request acceptance without gating readiness. For expected artifact faults, `activate` degrades the affected lane and returns `Ok(())`; `Err`, panic, and task loss are host-fatal. Because `shutdown` abandons unfinished activation, long-running work must use component-owned trackers drained by `shutdown`.
    fn activate(&self) -> impl Future<Output = Result<(), InitError>> + Send {
        async { Ok(()) }
    }

    /// [`Self::bind`], with the comparison of the credentials that `identity` claims and the addresses that it states with
    /// the host's, for the answer to its `route.open`. The host calls this one alone, so one that takes the place of the
    /// default binds the route itself. `None` means that the host compares nothing for the route's harness, or that the
    /// route was refused.
    /// A handler compares behind an accepted bind alone: the first claim for a provider that the host holds no credential
    /// for is remembered, and so is the first address under the host's own claim or under that one, and a route that was
    /// refused must set neither. It compares once, since another route can set one between two comparisons.
    fn bind_compared(
        &self,
        route: RouteHandle,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> impl Future<Output = (BindOutcome, Option<RouteDifferences>)> + Send {
        async move { (self.bind(route, target, identity).await, None) }
    }

    /// The question for the `harness_unavailable` subreason with which this host refuses every model call of the route's
    /// harness, for the answer to its `route.open`. `None` where the host has a runner, and for a harness that it does not
    /// know. This is asked on a worker for each route, so it reads no file.
    fn harness_unavailable(&self, _identity: &RouteIdentity) -> Option<RunnerQuestion> {
        None
    }

    /// The configuration file that turned the memory of the bound `route` off at its open, for the answer to that open.
    /// `None` where no file did, and for a route that has no memory.
    fn memory_off(&self, _route: RouteHandle) -> Option<MemoryOff> {
        None
    }

    fn bind(
        &self,
        route: RouteHandle,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> impl Future<Output = BindOutcome> + Send;

    fn handle(&self, ctx: RequestCtx) -> impl Future<Output = RequestOutcome> + Send;

    fn route_gone(&self, route: RouteHandle) -> impl Future<Output = ()> + Send;

    fn health(&self) -> impl Future<Output = HealthReport> + Send;

    /// The projects for `host.projects`, `None` where they cannot be listed. The host drops this future at `deadline`.
    /// What the handler has at work on another thread outlives it, and the handler bounds how much of that can stand.
    fn projects(
        &self,
        _deadline: std::time::Instant,
    ) -> impl Future<Output = Option<ProjectList>> + Send {
        async { None }
    }

    /// `shutdown` drains handler-owned work and releases handler-owned resources.
    /// The host awaits `shutdown` before releasing the single-instance fence.
    /// Awaiting `shutdown` prevents a successor from starting while handler-owned work remains; a `shutdown` that panics or is cancelled leaves the fence held until the process exits.
    ///
    /// `shutdown` runs at most once per incarnation and may run against a partially initialized handler.
    /// `shutdown` may run after `initialize` is interrupted.
    /// An interrupted `initialize` may already have handed work to handler-owned trackers.
    /// Only `shutdown` stops work held by handler-owned trackers.
    /// Implementations must tolerate partially initialized state by cancelling, closing, and draining existing resources.
    /// Implementations must not assert that initialization finished.
    fn shutdown(&self) -> impl Future<Output = ()> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{ByteBudget, HEADER_LEN};

    fn request_context() -> RequestCtx {
        let budget = ByteBudget::new(4096);
        let token = CancellationToken::new();
        let (writer, _queue) =
            crate::frame_channel::frame_sender(8, token.clone(), std::time::Duration::from_secs(1));
        let generation = std::sync::Arc::new(crate::connection::GenerationCore {
            id: 1,
            token,
            read_cancel: CancellationToken::new(),
            read_tasks: tokio_util::task::TaskTracker::new(),
            shutdown_complete: CancellationToken::new(),
            writer,
            pending: Default::default(),
            pings: Default::default(),
            busy_rejects: std::sync::Arc::new(tokio::sync::Semaphore::new(1)),
            terminal_credits: std::sync::Arc::new(tokio::sync::Semaphore::new(
                crate::config::TERMINAL_CREDITS_PER_CONNECTION,
            )),
            next_ping_corr: 1.into(),
        });
        let route = RouteHandle {
            channel: 1,
            epoch: 1,
        };
        let cancel = CancellationToken::new();
        RequestCtx {
            route,
            body: InputBuffer {
                body: Vec::new(),
                _charge: budget.try_charge(0).unwrap(),
            },
            binary: false,
            cancel: cancel.clone(),
            stream: crate::dispatch::StreamSink {
                settlement: crate::dispatch::Settlement::with_credit(None),
                generation,
                budget: budget.clone(),
                route,
                corr: 1,
                cancel,
            },
            scratch: budget,
            work: WorkLedgers {
                request: tokio_util::task::TaskTracker::new(),
                route: tokio_util::task::TaskTracker::new(),
                host: tokio_util::task::TaskTracker::new(),
            },
        }
    }

    #[test]
    fn buffered_result_destructor_during_unwind_preserves_first_panic() {
        struct PanicsOnDrop;
        impl Drop for PanicsOnDrop {
            fn drop(&mut self) {
                panic!("buffered destructor panic");
            }
        }
        let (tx, rx) = tokio::sync::oneshot::channel();
        assert!(tx.send(RedactedValue(Some(Ok(PanicsOnDrop)))).is_ok());
        let future = blocking_result(rx, BlockingWorkFailed::RuntimeStopped);
        let first = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _future = future;
            panic!("owner panic");
        }))
        .unwrap_err();
        assert_eq!(first.downcast_ref::<&str>().copied(), Some("owner panic"));
    }

    #[tokio::test]
    async fn unpolled_blocking_results_drop_under_redaction() {
        for panics in [false, true] {
            let ctx = request_context();
            let seen = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let capture = RecordsPollingOnDrop(seen.clone());
            let future = ctx.run_blocking(move || {
                if panics {
                    std::panic::panic_any(capture);
                }
                capture
            });
            ctx.work.request.close();
            ctx.work.request.wait().await;
            drop(future);
            assert!(
                seen.load(std::sync::atomic::Ordering::SeqCst),
                "buffered result dropped without redaction (panic={panics})"
            );
        }
    }

    #[tokio::test]
    async fn refused_blocking_captures_drop_under_redaction() {
        let ctx = request_context();
        ctx.work.route.close();
        let seen = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let capture = RecordsPollingOnDrop(seen.clone());
        let result = ctx.run_blocking(move || drop(capture)).await;
        assert_eq!(result, Err(BlockingWorkFailed::RouteClosing));
        assert!(
            seen.load(std::sync::atomic::Ordering::SeqCst),
            "refused capture dropped without redaction"
        );
    }

    /// `MAX_DEFERRED_WORK` counts route-tracker entries; a held `run_blocking` job holds two:
    /// its closure's completion token and its join task's clone.
    #[tokio::test]
    async fn a_held_blocking_job_holds_two_route_tracker_entries() {
        let ctx = request_context();
        let route = ctx.work.route.clone();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let (started, running) = std::sync::mpsc::channel();
        let result = ctx.run_blocking(move || {
            started.send(()).unwrap();
            let _ = held.recv();
        });
        tokio::task::spawn_blocking(move || {
            running
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap()
        })
        .await
        .unwrap();
        assert_eq!(route.len(), 2);
        drop(release);
        result.await.unwrap();
        route.close();
        tokio::time::timeout(std::time::Duration::from_secs(5), route.wait())
            .await
            .expect("the job's entries drain once it returns");
    }

    #[tokio::test]
    async fn stopping_submission_runtime_does_not_release_live_work_fences() {
        let ctx = request_context();
        let ledgers = ctx.work.clone();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let (started, running) = std::sync::mpsc::channel();
        let result = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .unwrap();
            let future: std::pin::Pin<
                Box<dyn Future<Output = Result<(), BlockingWorkFailed>> + Send>,
            > = {
                let _entered = runtime.enter();
                Box::pin(ctx.run_blocking(move || {
                    started.send(()).unwrap();
                    let _ = held.recv();
                }))
            };
            running
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap();
            runtime.shutdown_background();
            future
        })
        .join()
        .unwrap();
        assert_eq!(result.await, Err(BlockingWorkFailed::RuntimeStopped));
        ledgers.request.close();
        ledgers.route.close();
        let request_still_held = !ledgers.request.is_empty();
        let route_still_held = !ledgers.route.is_empty();
        drop(release);
        ledgers.request.wait().await;
        ledgers.route.wait().await;
        assert!(
            request_still_held && route_still_held,
            "runtime shutdown released fences while the closure was held"
        );
    }

    #[tokio::test]
    async fn secondary_runtime_shutdown_keeps_output_disposal_fenced_and_redacted() {
        struct HeldDrop {
            started: std::sync::mpsc::Sender<bool>,
            release: std::sync::mpsc::Receiver<()>,
        }
        impl Drop for HeldDrop {
            fn drop(&mut self) {
                self.started
                    .send(crate::panic_boundary::callback_is_polling())
                    .unwrap();
                let _ = self.release.recv();
            }
        }
        for panics in [false, true] {
            let ctx = request_context();
            let ledgers = ctx.work.clone();
            let (release_work, work_gate) = std::sync::mpsc::channel::<()>();
            let (work_started, running) = std::sync::mpsc::channel();
            let (drop_started, dropping) = std::sync::mpsc::channel();
            let (release_drop, drop_gate) = std::sync::mpsc::channel::<()>();
            let result = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .build()
                    .unwrap();
                let future: std::pin::Pin<
                    Box<dyn Future<Output = Result<HeldDrop, BlockingWorkFailed>> + Send>,
                > = {
                    let _entered = runtime.enter();
                    Box::pin(ctx.run_blocking(move || {
                        work_started.send(()).unwrap();
                        let _ = work_gate.recv();
                        let value = HeldDrop {
                            started: drop_started,
                            release: drop_gate,
                        };
                        if panics {
                            std::panic::panic_any(value);
                        }
                        value
                    }))
                };
                running
                    .recv_timeout(std::time::Duration::from_secs(5))
                    .unwrap();
                runtime.shutdown_background();
                future
            })
            .join()
            .unwrap();
            assert!(matches!(
                result.await,
                Err(BlockingWorkFailed::RuntimeStopped)
            ));
            ledgers.request.close();
            ledgers.route.close();
            ledgers.host.close();
            drop(release_work);
            let redacted = dropping
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap();
            let fenced = !ledgers.request.is_empty()
                && !ledgers.route.is_empty()
                && !ledgers.host.is_empty();
            drop(release_drop);
            ledgers.request.wait().await;
            ledgers.route.wait().await;
            ledgers.host.wait().await;
            assert!(
                fenced && redacted,
                "unobserved output disposal escaped ownership: fenced={fenced}, redacted={redacted}"
            );
        }
    }

    #[test]
    fn into_parts_returns_the_unused_output_reservation() {
        let budget = ByteBudget::new(1024);
        let max_len = 512;
        let charge = budget.try_charge(max_len + HEADER_LEN).expect("fits");
        let mut output = OutputBuffer {
            body: Vec::with_capacity(max_len + HEADER_LEN),
            direct: None,
            charge,
            max_len,
        };
        output.extend_from_slice(&[7; 100]).expect("within max_len");
        assert_eq!(budget.available(), 1024 - (max_len + HEADER_LEN));

        let OutputParts::Owned(body, charge) = output.into_parts() else {
            panic!("owned output");
        };
        assert_eq!(body.len(), 100);
        assert_eq!(
            charge.bytes(),
            100 + HEADER_LEN,
            "the frame keeps exactly its encoded size"
        );
        assert_eq!(
            budget.available(),
            1024 - (100 + HEADER_LEN),
            "the unused reservation is released immediately"
        );
        drop(charge);
        assert_eq!(budget.available(), 1024);
    }

    #[test]
    fn into_parts_never_grows_a_charge_below_the_encoded_size() {
        let budget = ByteBudget::new(1024);
        // A charge already smaller than the encoded frame stays unchanged.
        let charge = budget.try_charge(10).expect("fits");
        let mut output = OutputBuffer {
            body: Vec::new(),
            direct: None,
            charge,
            max_len: 64,
        };
        output.extend_from_slice(&[1; 64]).expect("within max_len");
        let OutputParts::Owned(_, charge) = output.into_parts() else {
            panic!("owned output");
        };
        assert_eq!(charge.bytes(), 10);
        assert_eq!(budget.available(), 1014);
    }

    #[test]
    fn into_parts_does_not_leave_a_large_allocation_behind_a_small_charge() {
        let budget = ByteBudget::new(1 << 20);
        let max_len = 1 << 16;
        let charge = budget.try_charge(max_len + HEADER_LEN).expect("fits");
        let mut output = OutputBuffer {
            body: Vec::with_capacity(max_len + HEADER_LEN),
            direct: None,
            charge,
            max_len,
        };
        output.extend_from_slice(&[1]).expect("within max_len");

        let OutputParts::Owned(body, charge) = output.into_parts() else {
            panic!("owned output");
        };
        assert_eq!(body.len(), 1);
        assert!(
            body.capacity() <= charge.bytes(),
            "resident capacity {} exceeds the {} bytes still charged",
            body.capacity(),
            charge.bytes()
        );
        assert!(
            body.capacity() < max_len,
            "the unused reservation's memory must be returned, not just its permits"
        );
        assert_eq!(budget.available(), (1 << 20) - charge.bytes());
    }

    /// A payload that records whether the redaction guard was active when it was dropped.
    struct RecordsPollingOnDrop(std::sync::Arc<std::sync::atomic::AtomicBool>);

    impl Drop for RecordsPollingOnDrop {
        fn drop(&mut self) {
            self.0.store(
                crate::panic_boundary::callback_is_polling(),
                std::sync::atomic::Ordering::SeqCst,
            );
        }
    }

    #[tokio::test]
    async fn a_blocking_panic_payload_is_dropped_under_the_redaction_guard() {
        let seen_polling = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let payload = RecordsPollingOnDrop(seen_polling.clone());
        let outcome = tokio::task::spawn_blocking(move || std::panic::panic_any(payload)).await;
        assert!(outcome.as_ref().is_err_and(|join| join.is_panic()));

        let (result_tx, result_rx) = tokio::sync::oneshot::channel();
        result_tx
            .send(RedactedValue(Some(
                outcome.map_err(tokio::task::JoinError::into_panic),
            )))
            .expect("receiver is held");
        let result = blocking_result::<()>(result_rx, BlockingWorkFailed::RuntimeStopped).await;
        assert_eq!(result, Err(BlockingWorkFailed::Panicked));
        assert!(
            seen_polling.load(std::sync::atomic::Ordering::SeqCst),
            "the panic payload was dropped outside the redaction guard"
        );
    }
}
