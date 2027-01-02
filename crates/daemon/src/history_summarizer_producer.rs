//! This module provides the ModelExecution session client for the history_summarizer writer.
//!
//! `host_runtime::Client` owns transport, authentication, correlation, liveness, and route epochs.
//! This module interprets only ModelExecution request and stream payloads.

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use async_trait::async_trait;
use host_runtime::model_execution::backend::{self, Harness};
use host_runtime::model_execution::config::MAX_SEND_BODY_BYTES;
use host_runtime::model_execution::protocol::{
    ErrorScope, RequestError, STATUS_CANCELLED, STATUS_COMPLETED, STATUS_FAILED, STATUS_MISSING,
    STATUS_QUEUED, STATUS_RUNNING,
};
use host_runtime::model_execution::supervisor::{SessionKey, Supervisor};
use host_runtime::model_execution::usage::UsageReceipt;
use host_runtime::{
    CLIENT_CANCEL_QUEUE_FRAMES, CLIENT_CLEANUP_QUEUE_FRAMES, CLIENT_HANDSHAKE_TIMEOUT, CallError,
    Client, ClientError, ClientRoute, EIDNARA_LAUNCH_NONCE_ENV, EIDNARA_MODULE_ID_ENV,
    RequestOptions, ResponseStream, RouteHandle, RouteIdentity, RouteTarget, SendOutcome,
    StreamItem, TargetKind,
};
use serde_json::{Value, json};
use tokio::{runtime::Handle, task::JoinHandle};
use tokio_util::sync::CancellationToken;

use crate::json_string::push_json_string;

const DEFAULT_RUNNER_MODULE_ID: &str = "model_execution";
pub(crate) const HISTORY_SUMMARIZER_MAX_OUTPUT_TOKENS: u32 = 32_000;
const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const DEFAULT_AWAIT_TIMEOUT: Duration = Duration::from_secs(600);
const RECOVERY_REDRAIN_TIMEOUT: Duration = Duration::from_secs(60);

pub const ERROR_CLASS_WIRE_SET: [&str; 4] = [
    ErrorClass::Transient.as_wire_str(),
    ErrorClass::Permanent.as_wire_str(),
    ErrorClass::AuthRequired.as_wire_str(),
    ErrorClass::ContextOverflow.as_wire_str(),
];

static DEPRECATED_HEURISTIC_USES: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    Transient,
    Permanent,
    AuthRequired,
    ContextOverflow,
}

impl ErrorClass {
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::Transient => "transient",
            Self::Permanent => "permanent",
            Self::AuthRequired => "auth_required",
            Self::ContextOverflow => "context_overflow",
        }
    }

    /// Parses a wire string. The `"auth"` alias is accepted inbound only;
    /// [`Self::as_wire_str`] never emits it.
    pub fn from_wire(s: &str) -> Option<Self> {
        match s {
            "transient" => Some(Self::Transient),
            "permanent" => Some(Self::Permanent),
            "auth_required" | "auth" => Some(Self::AuthRequired),
            "context_overflow" => Some(Self::ContextOverflow),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorClassification {
    pub class: ErrorClass,
    pub retry_after_secs: Option<u64>,
    /// Whether the selected credential source, not the model, failed. A source failure
    /// reached no model.
    pub scope: ErrorScope,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistorySummarizerSendOutcome {
    NotSent,
    OutcomeUnknown,
    Terminal,
}

impl From<SendOutcome> for HistorySummarizerSendOutcome {
    fn from(value: SendOutcome) -> Self {
        match value {
            SendOutcome::NotSent => Self::NotSent,
            SendOutcome::OutcomeUnknown => Self::OutcomeUnknown,
            SendOutcome::Terminal => Self::Terminal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistorySummarizerCallFailure {
    pub outcome: HistorySummarizerSendOutcome,
    pub code: String,
    pub message: String,
    classification: Option<ErrorClassification>,
    class_field_present: bool,
}

impl HistorySummarizerCallFailure {
    pub fn untagged(
        outcome: HistorySummarizerSendOutcome,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            outcome,
            code: code.into(),
            message: message.into(),
            classification: None,
            class_field_present: false,
        }
    }

    pub fn tagged(
        code: impl Into<String>,
        message: impl Into<String>,
        class: ErrorClass,
        retry_after_secs: Option<u64>,
    ) -> Self {
        Self {
            outcome: HistorySummarizerSendOutcome::Terminal,
            code: code.into(),
            message: message.into(),
            classification: Some(ErrorClassification {
                class,
                retry_after_secs,
                scope: ErrorScope::Model,
            }),
            class_field_present: true,
        }
    }

    pub const fn classification(&self) -> Option<ErrorClassification> {
        self.classification
    }

    pub const fn has_class_field(&self) -> bool {
        self.class_field_present
    }
}

impl From<CallError> for HistorySummarizerCallFailure {
    fn from(error: CallError) -> Self {
        Self::untagged(
            error.outcome().into(),
            error.code().to_owned(),
            error.message().to_owned(),
        )
    }
}

/// The code of a send refused here because its request is over the host's bound in bytes.
pub(crate) const OVER_HOST_BOUND_CODE: &str = "request_over_host_bound";

/// The code of a send refused here because its model is not in `provider/model` form.
pub(crate) const INVALID_MODEL_CODE: &str = "invalid_model";

/// The code of a wait that ended at the harness's limit, which is the failure's message, in milliseconds.
const HARNESS_LIMIT: &str = "harness_limit_ms";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistorySummarizerClientFailure {
    pub code: String,
    pub message: String,
}

impl From<ClientError> for HistorySummarizerClientFailure {
    fn from(error: ClientError) -> Self {
        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DeprecatedHeuristicDecision {
    pub retryable_model_failure: bool,
    pub abort_or_overflow: bool,
}

pub fn deprecated_heuristic_uses() -> u64 {
    DEPRECATED_HEURISTIC_USES.load(Ordering::Relaxed)
}

// Consumed by the history_summarizer module's tests.
#[cfg(test)]
pub(crate) fn reset_deprecated_heuristic_uses_for_test() {
    DEPRECATED_HEURISTIC_USES.store(0, Ordering::Relaxed);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunHandle {
    pub run_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProducerOutput {
    pub text: String,
    pub length_capped: bool,
    /// The model id the host's `answering_model` unit named for the run's answer, when the harness reports one.
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunState {
    Terminal,
    Active,
    Missing { detail: Option<String> },
}

/// [`RouteIdentity::provider_addresses`] as the daemon holds it for its own calls. An address can hold a secret, so it prints
/// their number alone.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct StatedAddresses(pub BTreeMap<String, String>);

/// What a route showed of its harness, its claims or its addresses, for a call of another route: none of it where that one
/// is of another harness (`is_own` is false), of which it would say something untrue.
pub(crate) fn shown_by<Shown: Clone + Default>(is_own: bool, shown: &Shown) -> Shown {
    is_own.then_some(shown).cloned().unwrap_or_default()
}

impl std::fmt::Debug for StatedAddresses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.len().fmt(f)
    }
}

#[derive(Debug, Clone)]
pub struct HistorySummarizerProducerConfig {
    pub project_root: PathBuf,
    pub harness: String,
    pub module_id: String,
    pub request_timeout: Duration,
    pub await_timeout: Duration,
    pub cancellation: Option<CancellationToken>,
    pub credential_fingerprints: BTreeMap<String, String>,
    pub provider_addresses: StatedAddresses,
}

impl HistorySummarizerProducerConfig {
    pub fn new(project_root: impl Into<PathBuf>, harness: impl Into<String>) -> Self {
        Self {
            project_root: project_root.into(),
            harness: harness.into(),
            module_id: DEFAULT_RUNNER_MODULE_ID.to_owned(),
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
            await_timeout: DEFAULT_AWAIT_TIMEOUT,
            cancellation: None,
            credential_fingerprints: BTreeMap::new(),
            provider_addresses: StatedAddresses::default(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum HistorySummarizerProducerError {
    #[error("host client {}: {}", .0.code, .0.message)]
    Client(HistorySummarizerClientFailure),
    #[error("history_summarizer call {} ({:?}): {}", .0.code, .0.outcome, .0.message)]
    Call(HistorySummarizerCallFailure),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("session.send did not return an active run_id")]
    MissingRunId,
    #[error("history_summarizer producer has no bound session")]
    MissingSession,
    #[error("subscribe stream ended before the run terminal control unit")]
    UnexpectedStreamEnd,
    #[error("history_summarizer producer timed out")]
    TimedOut,
    #[error("runner protocol violation: {0}")]
    Protocol(String),
    #[error(
        "session.send outcome is unknown across replay fence (daemon_changed={daemon_changed}, identity_changed={identity_changed})"
    )]
    CrossIncarnationUnknown {
        daemon_changed: bool,
        identity_changed: bool,
    },
    #[error("{message}", message = cleanup_failed_message(operation, primary.as_deref(), cleanup))]
    CleanupFailed {
        operation: &'static str,
        primary: Option<Box<HistorySummarizerProducerError>>,
        #[source]
        cleanup: Box<HistorySummarizerProducerError>,
    },
    #[error("run {run_id} failed: {detail}")]
    RunFailed {
        run_id: String,
        detail: String,
        classification: Option<ErrorClassification>,
        class_field_present: bool,
    },
    #[error("run {expected} received terminal control unit after RunStarted {found:?}")]
    TerminalRunMismatch {
        expected: String,
        found: Option<String>,
    },
    #[error("{message}", message = run_paused_message(run_id, reason.as_deref()))]
    RunPaused {
        run_id: String,
        reason: Option<String>,
        classification: Option<ErrorClassification>,
        class_field_present: bool,
    },
}

impl HistorySummarizerProducerError {
    /// `host_runtime::Client` prefixes every host-supplied terminal code with `host.`;
    /// these are the three the daemon branches on.
    pub(crate) const HOST_CODE_PREFIX: &'static str = "host.";
    pub(crate) const UNKNOWN_MODULE_CODE: &'static str = "host.unknown_module";
    pub(crate) const IDEMPOTENCY_CONFLICT_CODE: &'static str = "host.idempotency_conflict";
    pub(crate) const CREDENTIAL_UNAVAILABLE_CODE: &'static str = "host.credential_unavailable";

    pub fn context_overflow(message: impl Into<String>) -> Self {
        Self::Call(HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::Terminal,
            "context_overflow",
            message,
        ))
    }

    /// A request of `bytes` that was not sent, since the host takes none of more than [`MAX_SEND_BODY_BYTES`].
    pub(crate) fn over_host_bound(bytes: usize) -> Self {
        Self::Call(HistorySummarizerCallFailure {
            outcome: HistorySummarizerSendOutcome::NotSent,
            ..HistorySummarizerCallFailure::tagged(
                OVER_HOST_BOUND_CODE,
                format!("the request takes {bytes} bytes, over the host's {MAX_SEND_BODY_BYTES}"),
                ErrorClass::ContextOverflow,
                None,
            )
        })
    }

    /// The wait for a run's answer ended at `limit`, which the session's harness sets on a whole request to the provider. It is told as a provider that is busy, so a firing asks its next model.
    pub(crate) fn harness_limit(limit: Duration) -> Self {
        let millis = limit.as_millis().to_string();
        Self::tagged_call(HARNESS_LIMIT, millis, ErrorClass::Transient, None)
    }

    /// The limit of [`Self::harness_limit`] in milliseconds, where this is such an end.
    pub(crate) fn harness_limit_ms(&self) -> Option<u32> {
        match self {
            Self::Call(failure) if failure.code == HARNESS_LIMIT => failure.message.parse().ok(),
            _ => None,
        }
    }

    pub fn aborted(message: impl Into<String>) -> Self {
        Self::Call(HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::Terminal,
            "aborted",
            message,
        ))
    }

    pub fn tagged_call(
        code: impl Into<String>,
        message: impl Into<String>,
        class: ErrorClass,
        retry_after_secs: Option<u64>,
    ) -> Self {
        Self::Call(HistorySummarizerCallFailure::tagged(
            code,
            message,
            class,
            retry_after_secs,
        ))
    }

    pub fn classification(&self) -> Option<ErrorClassification> {
        match self {
            Self::Call(failure) => failure.classification(),
            Self::RunFailed { classification, .. } | Self::RunPaused { classification, .. } => {
                *classification
            }
            Self::CleanupFailed {
                primary: Some(primary),
                ..
            } => primary.classification(),
            _ => None,
        }
    }

    pub fn has_class_field(&self) -> bool {
        match self {
            Self::Call(failure) => failure.has_class_field(),
            Self::RunFailed {
                class_field_present,
                ..
            }
            | Self::RunPaused {
                class_field_present,
                ..
            } => *class_field_present,
            Self::CleanupFailed {
                primary: Some(primary),
                ..
            } => primary.has_class_field(),
            _ => false,
        }
    }

    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Call(failure) => Some(&failure.code),
            Self::CleanupFailed {
                primary: Some(primary),
                ..
            } => primary.code(),
            _ => None,
        }
    }

    /// Returns the request send outcome when this error followed a send attempt.
    ///
    /// `None` denotes a transport or client error and must not be treated as `NotSent`.
    pub fn send_outcome(&self) -> Option<HistorySummarizerSendOutcome> {
        match self {
            Self::Call(failure) => Some(failure.outcome),
            Self::CleanupFailed {
                primary: Some(primary),
                ..
            } => primary.send_outcome(),
            _ => None,
        }
    }

    pub fn is_unknown_module(&self) -> bool {
        self.code() == Some(Self::UNKNOWN_MODULE_CODE)
    }

    /// The host answered the request with its own terminal error frame.
    pub fn is_host_terminal(&self) -> bool {
        self.send_outcome() == Some(HistorySummarizerSendOutcome::Terminal)
            && self
                .code()
                .is_some_and(|code| code.starts_with(Self::HOST_CODE_PREFIX))
    }

    /// The client ended the request at the limit that the caller gave it. An answer of the host is terminal, whatever its
    /// code.
    fn is_own_deadline(&self) -> bool {
        self.code() == Some("deadline_expired")
            && self.send_outcome() != Some(HistorySummarizerSendOutcome::Terminal)
    }

    /// The host refused the send for the credential of the provider it names, or for where the session calls it. No model ran, and a chain ends here: the text
    /// goes to no other provider for it, since the user has not asked for that.
    pub(crate) fn is_credential_refusal(&self) -> bool {
        self.is_host_terminal() && self.code() == Some(Self::CREDENTIAL_UNAVAILABLE_CODE)
    }

    /// No model saw the request: it was not sent, or the host refused it ahead of a run, as [`Self::is_credential_refusal`]
    /// says or because it cannot run the harness. It asks that of a new run alone, so a first try made none either.
    pub(crate) fn is_unsent(&self) -> bool {
        self.send_outcome() == Some(HistorySummarizerSendOutcome::NotSent)
            || self.is_credential_refusal()
            || (self.is_host_terminal() && self.code() == Some("host.harness_unavailable"))
    }

    /// The host says that the run ended ahead of any word to a model: no connection to the provider came to stand, the harness could not run or knows no such model, or its credential source failed.
    pub(crate) fn ran_no_model(&self) -> bool {
        let host_says_so = |detail: &str| {
            backend::is_provider_unreached(detail)
                || detail.contains(backend::HARNESS_UNAVAILABLE_DETAIL)
                || detail.starts_with(backend::PI_NO_MODEL_MESSAGE)
        };
        matches!(self, Self::RunFailed { detail, .. } if host_says_so(detail))
            || (self.classification())
                .is_some_and(|found| found.scope == ErrorScope::CredentialSource)
    }

    pub fn is_idempotency_conflict(&self) -> bool {
        self.code() == Some(Self::IDEMPOTENCY_CONFLICT_CODE)
    }

    pub fn is_cross_incarnation_unknown(&self) -> bool {
        match self {
            Self::CrossIncarnationUnknown { .. } => true,
            Self::CleanupFailed {
                primary: Some(primary),
                ..
            } => primary.is_cross_incarnation_unknown(),
            _ => false,
        }
    }

    pub(crate) fn deprecated_heuristic_decision(&self) -> DeprecatedHeuristicDecision {
        record_deprecated_heuristic_use(self.heuristic_log_code());
        self.heuristic_decision()
    }

    fn heuristic_decision(&self) -> DeprecatedHeuristicDecision {
        match self {
            Self::CleanupFailed {
                primary: Some(primary),
                ..
            } => primary.heuristic_decision(),
            Self::Call(failure) => DeprecatedHeuristicDecision {
                retryable_model_failure: retryable_code(&failure.code)
                    || retryable_code(&failure.message),
                abort_or_overflow: abort_or_overflow(&failure.code)
                    || abort_or_overflow(&failure.message),
            },
            Self::RunFailed { detail, .. } => DeprecatedHeuristicDecision {
                retryable_model_failure: retryable_code(detail),
                abort_or_overflow: abort_or_overflow(detail),
            },
            _ => DeprecatedHeuristicDecision {
                retryable_model_failure: false,
                abort_or_overflow: false,
            },
        }
    }

    fn heuristic_log_code(&self) -> &str {
        match self {
            Self::Call(failure) => &failure.code,
            Self::RunFailed { .. } => "run_failed",
            Self::RunPaused { .. } => "run_paused",
            Self::TimedOut => "timed_out",
            Self::CleanupFailed { .. } => "cleanup_failed",
            Self::CrossIncarnationUnknown { .. } => "cross_incarnation_unknown",
            _ => "producer_error",
        }
    }
}

fn record_deprecated_heuristic_use(code: &str) {
    DEPRECATED_HEURISTIC_USES.fetch_add(1, Ordering::Relaxed);
    reportln!("[daemon] untagged producer error (deprecated heuristic used): code={code}");
}

fn retryable_code(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.contains("retry")
        || s.contains("transient")
        || s.contains("rate_limit")
        || s.contains("provider_unavailable")
        || s.contains("overloaded")
}

fn abort_or_overflow(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.contains("abort")
        || s.contains("cancel")
        || s.contains("context_overflow")
        || s.contains("overflow")
}

fn cleanup_failed_message(
    operation: &str,
    primary: Option<&HistorySummarizerProducerError>,
    cleanup: &HistorySummarizerProducerError,
) -> String {
    match primary {
        Some(primary) => format!("{primary} ({operation} cleanup also failed: {cleanup})"),
        None => format!("{operation} cleanup failed after success: {cleanup}"),
    }
}

fn run_paused_message(run_id: &str, reason: Option<&str>) -> String {
    match reason {
        Some(reason) => format!("run {run_id} paused: {reason}"),
        None => format!("run {run_id} paused"),
    }
}

pub fn with_cleanup<T>(
    primary: Result<T, HistorySummarizerProducerError>,
    cleanup: Result<(), HistorySummarizerProducerError>,
    operation: &'static str,
) -> Result<T, HistorySummarizerProducerError> {
    match (primary, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Ok(_), Err(cleanup)) => Err(HistorySummarizerProducerError::CleanupFailed {
            operation,
            primary: None,
            cleanup: Box::new(cleanup),
        }),
        (Err(primary), cleanup) => Err(attach_cleanup(primary, cleanup, operation)),
    }
}

pub fn attach_cleanup(
    primary: HistorySummarizerProducerError,
    cleanup: Result<(), HistorySummarizerProducerError>,
    operation: &'static str,
) -> HistorySummarizerProducerError {
    match cleanup {
        Ok(()) => primary,
        Err(cleanup) => HistorySummarizerProducerError::CleanupFailed {
            operation,
            primary: Some(Box::new(primary)),
            cleanup: Box::new(cleanup),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemanticIdentity {
    project_root: PathBuf,
    harness: String,
    session: String,
}

#[async_trait]
trait ProducerStream: Send {
    async fn next(&mut self) -> Result<Option<StreamItem>, HistorySummarizerProducerError>;
}

struct ManagedStream(ResponseStream);

#[async_trait]
impl ProducerStream for ManagedStream {
    async fn next(&mut self) -> Result<Option<StreamItem>, HistorySummarizerProducerError> {
        self.0.next().await.map_err(map_call_error)
    }
}

#[async_trait]
trait ProducerConnection: Send + Sync {
    fn daemon_id(&self) -> [u8; 16];
    async fn open_route(
        &self,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> Result<RouteHandle, HistorySummarizerProducerError>;
    async fn request(
        &self,
        route: RouteHandle,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<Vec<u8>, HistorySummarizerProducerError>;
    async fn request_stream(
        &self,
        route: RouteHandle,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<Box<dyn ProducerStream>, HistorySummarizerProducerError>;
    /// Closing a route the connection no longer tracks returns `Ok(())`,
    /// matching the client's idempotent close, so cleanup after a cancelled
    /// open or a closed connection cannot fail spuriously.
    async fn close_route(&self, route: RouteHandle) -> Result<(), HistorySummarizerProducerError>;
    async fn close(&self) -> Result<(), HistorySummarizerProducerError>;
}

/// `host_runtime::Client` fences every route to the connection generation that
/// opened it and hands out a [`ClientRoute`], while this trait speaks in wire
/// [`RouteHandle`]s so a fake connection can mint them; `routes` recovers the
/// fenced route behind each handle. On `request` and `request_stream`, a handle
/// it never opened, or one already closed, fails the way the client fails a
/// route from another generation: a `route_not_live` call error whose outcome
/// is `NotSent`.
struct ManagedConnection {
    daemon_id: [u8; 16],
    /// This run's part in the connection, until it lets go of it.
    client: Mutex<Option<Arc<Client>>>,
    shared: OwnConnection,
    /// Where the tasks of the connection run.
    runtime: Handle,
    routes: Mutex<HashMap<RouteHandle, ClientRoute>>,
}

fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
    held.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The one connection of all the runs of this daemon, each with routes of its own on it. The host keeps a place for it
/// (`HostLimits::own_connections`), so a run finds one while each terminal has its own, and takes none from them. The
/// first run dials it, and the last one closes it. A connection that has ended is dialed anew by the next run, so a
/// fault of it ends the runs that are on it and no others.
#[derive(Clone)]
pub struct OwnConnection(Arc<Shared>);

struct Shared {
    connection_file: PathBuf,
    /// The connection that stands, with the runtime that dialed it.
    standing: tokio::sync::Mutex<Option<(Weak<Client>, Handle)>>,
    closing: tokio::sync::Semaphore,
}

/// The routes of the connection that are closed at once. The `Goodbye` of each stands in one of the client's places for
/// cleanup until it is out, and one that finds no place ends the connection under every run. The cancels of the runs can
/// hold sixteen of those places. Four are left for the routes that the host opens for a run that has gone by then.
const ROUTES_CLOSED_AT_ONCE: usize = 8;
const _: () =
    assert!(ROUTES_CLOSED_AT_ONCE + 4 <= CLIENT_CLEANUP_QUEUE_FRAMES - CLIENT_CANCEL_QUEUE_FRAMES);

impl OwnConnection {
    pub fn new(connection_file: impl Into<PathBuf>) -> Self {
        Self(Arc::new(Shared {
            connection_file: connection_file.into(),
            standing: tokio::sync::Mutex::new(None),
            closing: tokio::sync::Semaphore::new(ROUTES_CLOSED_AT_ONCE),
        }))
    }

    /// Gives one run its part in the connection. All that can stand in its way spends the two seconds of one connect:
    /// another run that dials, the last one's close, and its own dial. A run that has no part by then has sent nothing.
    async fn take_part(&self) -> Result<ManagedConnection, HistorySummarizerProducerError> {
        let found = tokio::time::timeout(CLIENT_HANDSHAKE_TIMEOUT, self.find_or_dial()).await;
        let (client, runtime) = match found {
            Ok(Ok(found)) => found,
            // A dial that began at once can meet its own deadline of two seconds first.
            Ok(Err(error)) if error.code() != "handshake_timeout" => {
                return Err(map_client_error(error));
            }
            Ok(Err(_)) | Err(_) => {
                return Err(HistorySummarizerProducerError::Call(
                    HistorySummarizerCallFailure::untagged(
                        HistorySummarizerSendOutcome::NotSent,
                        "connect_timeout",
                        "the daemon's own connection did not come in time",
                    ),
                ));
            }
        };
        Ok(ManagedConnection {
            daemon_id: client.daemon_id(),
            client: Mutex::new(Some(client)),
            shared: self.clone(),
            runtime,
            routes: Mutex::new(HashMap::new()),
        })
    }

    async fn find_or_dial(&self) -> Result<(Arc<Client>, Handle), ClientError> {
        let mut standing = self.0.standing.lock().await;
        let found = standing
            .as_ref()
            .and_then(|(client, runtime)| Some((client.upgrade()?, runtime.clone())));
        if let Some(found) = found.filter(|(client, _)| client.is_live()) {
            return Ok(found);
        }
        let client = Arc::new(Client::connect_own(&self.0.connection_file).await?);
        let runtime = Handle::current();
        *standing = Some((Arc::downgrade(&client), runtime.clone()));
        Ok((client, runtime))
    }

    async fn close_route(&self, client: &Client, route: ClientRoute) -> Result<(), ClientError> {
        let _turn = self.0.closing.acquire().await.expect("it is never closed");
        client.close_route(route).await
    }

    /// Ends one run's part in the connection: closes its `routes`, and the connection where no other run has a part in it.
    async fn let_go(
        &self,
        client: Arc<Client>,
        routes: HashMap<RouteHandle, ClientRoute>,
    ) -> Result<(), ClientError> {
        let mut result = Ok(());
        for route in routes.into_values() {
            result = result.and(self.close_route(&client, route).await);
        }
        // Under the lock no run takes part, and each that lets go drops its part before the next one counts. The wait for
        // it has no deadline of its own: whoever holds the lock dials for two seconds or closes for five at the most.
        let standing = self.0.standing.lock().await;
        if Arc::strong_count(&client) == 1 {
            result = result.and(client.close().await);
        }
        drop(client);
        drop(standing);
        result
    }
}

/// A run that is dropped, as a cancelled one is, leaves routes that nobody else closes.
impl Drop for ManagedConnection {
    fn drop(&mut self) {
        drop(self.let_go());
    }
}

impl ManagedConnection {
    /// Lets go of the connection in a task of its own, so a run that is cancelled in the middle of that leaves no route
    /// behind. The task runs where the connection does, wherever the run is dropped. `None` where it has let go before.
    fn let_go(&self) -> Option<JoinHandle<Result<(), ClientError>>> {
        let client = lock(&self.client).take()?;
        let routes = std::mem::take(&mut *self.routes());
        let shared = self.shared.clone();
        let ended = async move { shared.let_go(client, routes).await };
        Some(self.runtime.spawn(ended))
    }

    fn client(&self) -> Result<Arc<Client>, HistorySummarizerProducerError> {
        lock(&self.client).clone().ok_or_else(|| {
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::NotSent,
                "client_closed",
                "the run has let go of its connection",
            ))
        })
    }

    fn routes(&self) -> MutexGuard<'_, HashMap<RouteHandle, ClientRoute>> {
        lock(&self.routes)
    }

    fn fenced_route(
        &self,
        route: RouteHandle,
    ) -> Result<ClientRoute, HistorySummarizerProducerError> {
        self.routes().get(&route).copied().ok_or_else(|| {
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::NotSent,
                "route_not_live",
                "route is not live on this generation",
            ))
        })
    }
}

#[async_trait]
impl ProducerConnection for ManagedConnection {
    fn daemon_id(&self) -> [u8; 16] {
        self.daemon_id
    }

    async fn open_route(
        &self,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> Result<RouteHandle, HistorySummarizerProducerError> {
        let route = self
            .client()?
            .open_route(target, identity)
            .await
            .map_err(map_call_error)?;
        self.routes().insert(route.handle(), route);
        Ok(route.handle())
    }

    async fn request(
        &self,
        route: RouteHandle,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<Vec<u8>, HistorySummarizerProducerError> {
        let route = self.fenced_route(route)?;
        self.client()?
            .request(route, body, options)
            .await
            .map(|response| response.body)
            .map_err(map_call_error)
    }

    async fn request_stream(
        &self,
        route: RouteHandle,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<Box<dyn ProducerStream>, HistorySummarizerProducerError> {
        let route = self.fenced_route(route)?;
        self.client()?
            .request_stream(route, body, options)
            .await
            .map(|stream| Box::new(ManagedStream(stream)) as Box<dyn ProducerStream>)
            .map_err(map_call_error)
    }

    async fn close_route(&self, route: RouteHandle) -> Result<(), HistorySummarizerProducerError> {
        // The client's own `close_route` is idempotent and its `close` drains
        // every route, so a handle absent from the map is already closed.
        // Failing it as `route_not_live` would turn cleanup after a cancelled
        // open into a spurious error.
        let Some(fenced) = self.routes().get(&route).copied() else {
            return Ok(());
        };
        let client = self.client()?;
        self.shared
            .close_route(&client, fenced)
            .await
            .map_err(map_client_error)?;
        // Forgotten only once the client has closed it, so a failed close stays retryable.
        self.routes().remove(&route);
        Ok(())
    }

    async fn close(&self) -> Result<(), HistorySummarizerProducerError> {
        let Some(ended) = self.let_go() else {
            return Ok(());
        };
        match ended.await {
            Ok(result) => result.map_err(map_client_error),
            Err(ended) => match ended.try_into_panic() {
                Ok(panic) => std::panic::resume_unwind(panic),
                // The runtime has ended, and the connection with it.
                Err(_) => Ok(()),
            },
        }
    }
}

struct Reconnected {
    connection: Box<dyn ProducerConnection>,
    identity: SemanticIdentity,
}

#[async_trait]
trait ProducerConnector: Send + Sync {
    async fn connect(&self) -> Result<Box<dyn ProducerConnection>, HistorySummarizerProducerError>;

    async fn reconnect(
        &self,
        identity: &SemanticIdentity,
    ) -> Result<Reconnected, HistorySummarizerProducerError>;
}

struct ManagedConnector {
    own: OwnConnection,
}

#[async_trait]
impl ProducerConnector for ManagedConnector {
    async fn connect(&self) -> Result<Box<dyn ProducerConnection>, HistorySummarizerProducerError> {
        Ok(Box::new(self.own.take_part().await?))
    }

    async fn reconnect(
        &self,
        identity: &SemanticIdentity,
    ) -> Result<Reconnected, HistorySummarizerProducerError> {
        Ok(Reconnected {
            connection: self.connect().await?,
            identity: identity.clone(),
        })
    }
}

fn map_call_error(error: CallError) -> HistorySummarizerProducerError {
    HistorySummarizerProducerError::Call(error.into())
}

/// The failure a connection reports for the host's terminal error `code`, by the conversion a real
/// connection's failures take.
#[cfg(test)]
pub(crate) fn host_terminal_for_test(code: &str) -> HistorySummarizerProducerError {
    let body = json!({ "code": code, "message": "for the host's own log" }).to_string();
    map_call_error(CallError::host_terminal_for_test(body.as_bytes()).expect("a host error body"))
}

fn map_client_error(error: ClientError) -> HistorySummarizerProducerError {
    HistorySummarizerProducerError::Client(error.into())
}

/// The host scopes handler state by the `RouteIdentity` a route was opened with,
/// and session-level methods such as `session.delete` carry no session in their
/// body, so a handle opened for one session must never carry another session's
/// requests.
#[derive(Debug, Clone)]
struct BoundRoute {
    session: String,
    handle: RouteHandle,
}

pub struct HistorySummarizerProducer {
    config: HistorySummarizerProducerConfig,
    connector: Arc<dyn ProducerConnector>,
    connection: Box<dyn ProducerConnection>,
    session_id: Option<String>,
    command_route: Option<BoundRoute>,
    subscribe_route: Option<BoundRoute>,
    usage_supervisor: Option<Arc<Supervisor>>,
}

/// `text` with a space in the place of each NUL. What a tool printed can hold one, and a chunk shows it. The host refuses
/// a prompt that holds a NUL, and says nothing of the chunk by that, so the same one would be refused at each firing.
/// Every other character goes out as it is, since the answer is held against the text that the chunk was made of.
fn without_nul(text: &str) -> Cow<'_, str> {
    if text.contains('\0') {
        Cow::Owned(text.replace('\0', " "))
    } else {
        Cow::Borrowed(text)
    }
}

/// Appends `system` as a JSON string. Every firing sends the same summarizer system prompt, so
/// its escaped form is built once and copied.
fn push_json_system(out: &mut Vec<u8>, system: &str) {
    use crate::history_summarizer_prompt::HISTORY_SUMMARIZER_SYSTEM_PROMPT;
    static ESCAPED_SUMMARIZER_SYSTEM: OnceLock<Vec<u8>> = OnceLock::new();
    if std::ptr::eq(system, HISTORY_SUMMARIZER_SYSTEM_PROMPT)
        || system == HISTORY_SUMMARIZER_SYSTEM_PROMPT
    {
        out.extend_from_slice(ESCAPED_SUMMARIZER_SYSTEM.get_or_init(|| {
            let mut escaped = Vec::new();
            push_json_string(&mut escaped, HISTORY_SUMMARIZER_SYSTEM_PROMPT);
            escaped
        }));
    } else {
        push_json_string(out, system);
    }
}

/// Writes the frame a `serde_json::Map` of these fields serializes to: keys in sorted order and
/// `system` omitted when empty.
pub(crate) fn session_send_frame(
    system: &str,
    prompt: &str,
    provider: &str,
    model_name: &str,
    max_output_tokens: u32,
) -> Result<Vec<u8>, serde_json::Error> {
    let text_len = system.len() + prompt.len() + provider.len() + model_name.len();
    let mut frame = Vec::with_capacity(text_len + text_len / 8 + 256);
    frame.extend_from_slice(
        br#"{"method":"session.send","params":{"generation":{"max_output_tokens":"#,
    );
    serde_json::to_writer(&mut frame, &max_output_tokens)?;
    frame.extend_from_slice(br#"},"model":{"model":"#);
    push_json_string(&mut frame, model_name);
    frame.extend_from_slice(br#","provider":"#);
    push_json_string(&mut frame, provider);
    frame.extend_from_slice(br#"},"prompt":"#);
    push_json_string(&mut frame, prompt);
    if !system.is_empty() {
        frame.extend_from_slice(br#","system":"#);
        push_json_system(&mut frame, system);
    }
    frame.extend_from_slice(br#","tools":[]}}"#);
    Ok(frame)
}

impl HistorySummarizerProducer {
    /// Connects over `own`, on which the other runs of this daemon are.
    pub async fn connect_over(
        config: HistorySummarizerProducerConfig,
        own: OwnConnection,
    ) -> Result<Self, HistorySummarizerProducerError> {
        Self::connect_with(config, Arc::new(ManagedConnector { own })).await
    }

    async fn connect_with(
        config: HistorySummarizerProducerConfig,
        connector: Arc<dyn ProducerConnector>,
    ) -> Result<Self, HistorySummarizerProducerError> {
        let connection = connector.connect().await?;
        Ok(Self {
            config,
            connector,
            connection,
            session_id: None,
            command_route: None,
            subscribe_route: None,
            usage_supervisor: None,
        })
    }

    pub(crate) fn with_usage_supervisor(mut self, supervisor: Option<Arc<Supervisor>>) -> Self {
        self.usage_supervisor = supervisor;
        self
    }

    /// Adopts an acknowledged run from the same supervisor this daemon serves. The key is
    /// the producer's actual route identity, not an accounting field in a request.
    pub(crate) fn claim_usage_receipt(&self, run_id: &str) -> Option<UsageReceipt> {
        let (supervisor, key) = self.own_session()?;
        supervisor.claim_usage(&key, run_id)
    }

    /// The bound session at the host, where the host is this process.
    fn own_session(&self) -> Option<(Arc<Supervisor>, SessionKey)> {
        let supervisor = self.usage_supervisor.clone()?;
        let identity = self.semantic_identity().ok()?;
        let key = SessionKey {
            project_root: identity.project_root,
            harness: Harness::parse(&identity.harness)?,
            session: identity.session,
            principal: None,
        };
        Some((supervisor, key))
    }

    pub fn bind_session(&mut self, session_id: impl Into<String>) {
        self.session_id = Some(session_id.into());
    }

    pub async fn start(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        self.start_with_generation(
            session_id,
            system,
            prompt,
            model,
            HISTORY_SUMMARIZER_MAX_OUTPUT_TOKENS,
        )
        .await
    }

    pub async fn start_with_generation(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        max_output_tokens: u32,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        self.start_with_generation_gated(
            session_id,
            system,
            prompt,
            model,
            max_output_tokens,
            &|| true,
        )
        .await
    }

    /// [`Self::start_with_generation`] under a send gate. `gate` is asked once the command route is open, just before each send of the request's bytes: the first send and the replay of a send whose outcome is unknown. A refused first send queues nothing and fails as `NotSent`. A refused replay resends nothing and returns the first send's unknown outcome, since that send may have reached the host.
    pub async fn start_with_generation_gated(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        max_output_tokens: u32,
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        // Route admission does not observe cancellation, so check before opening a route.
        // `NotSent` is valid here because no frame has been queued.
        if self.stop_requested() {
            return Err(HistorySummarizerProducerError::Call(
                HistorySummarizerCallFailure::untagged(
                    HistorySummarizerSendOutcome::NotSent,
                    "cancelled",
                    "history_summarizer firing was cancelled before it started".to_owned(),
                ),
            ));
        }
        self.bind_session(session_id.to_owned());
        let (provider, model_name) = model
            .split_once('/')
            .filter(|(provider, name)| !provider.is_empty() && !name.is_empty())
            .ok_or_else(|| {
                HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                    HistorySummarizerSendOutcome::NotSent,
                    INVALID_MODEL_CODE,
                    format!("model '{model}' is not in canonical provider/model form"),
                ))
            })?;
        let (system, prompt) = (without_nul(system), without_nul(prompt));
        let frozen = session_send_frame(&system, &prompt, provider, model_name, max_output_tokens)?;
        // A piece is measured in tokens, and one of ruled lines or of tables can hold 25 bytes in each. The host
        // refuses such a request for every model alike, so a shorter piece is needed.
        if frozen.len() > MAX_SEND_BODY_BYTES {
            return Err(HistorySummarizerProducerError::over_host_bound(
                frozen.len(),
            ));
        }
        let frozen_identity = self.semantic_identity()?;
        let frozen_daemon = self.connection.daemon_id();
        let response = match self.send_frozen_once(&frozen, gate).await {
            Ok(Some(response)) => response,
            Ok(None) => return Err(send_refused()),
            Err(error) if is_outcome_unknown(&error) && !self.stop_requested() => {
                self.replay_frozen_once(frozen_daemon, frozen_identity, &frozen, error, gate)
                    .await?
            }
            Err(error) => return Err(error),
        };
        let run_id = response
            .get("run_id")
            .and_then(Value::as_str)
            .or_else(|| {
                response
                    .get("result")
                    .and_then(|result| result.get("run_id"))
                    .and_then(Value::as_str)
            })
            .ok_or(HistorySummarizerProducerError::MissingRunId)?;
        Ok(RunHandle {
            run_id: run_id.to_owned(),
        })
    }

    pub async fn await_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.await_output_with_timeout(run_id, self.config.await_timeout)
            .await
    }

    pub async fn await_output_with_timeout(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.subscribe_from_start(run_id, timeout).await
    }

    pub async fn redrain_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.redrain_output_with_timeout(run_id, RECOVERY_REDRAIN_TIMEOUT)
            .await
    }

    pub async fn redrain_output_with_timeout(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.subscribe_from_start(run_id, timeout).await
    }

    pub async fn status(
        &mut self,
        run_id: &str,
    ) -> Result<RunState, HistorySummarizerProducerError> {
        let route = self.ensure_command_route().await?;
        let response = self
            .unary_json(
                route,
                json!({ "method": "run.status", "params": { "run_id": run_id } }),
            )
            .await?;
        classify_run_state(run_id, &response)
    }

    /// Ends the run and waits until it is over. Where the host is this process, it is asked without a route, a connection or a place among its command callbacks, so none of these refuses the end: a run that waits in the host's queue is over at once, and only the end of a harness's child is waited for.
    pub async fn cancel(&mut self, run_id: &str) -> Result<(), HistorySummarizerProducerError> {
        if let Some(supervisor) = &self.usage_supervisor {
            let ended = tokio::time::timeout(self.config.request_timeout, supervisor.end(run_id));
            let ended = ended
                .await
                .map_err(|_| HistorySummarizerProducerError::TimedOut)?;
            return work_is_over(ended, run_id).map_err(own_host_error);
        }
        let route = self.ensure_command_route().await?;
        self.unary_json(
            route,
            json!({ "method": "run.cancel", "params": { "run_id": run_id } }),
        )
        .await?;
        Ok(())
    }

    /// Ends the run of `session_id` where the answer to its send was lost, and has the host refuse that send if it is still under way.
    pub async fn end_session(
        &mut self,
        session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError> {
        self.bind_session(session_id.to_owned());
        let Some((supervisor, key)) = self.own_session() else {
            return self.purge_session(session_id).await;
        };
        let ended = tokio::time::timeout(self.config.request_timeout, supervisor.end_session(&key));
        let ended = ended
            .await
            .map_err(|_| HistorySummarizerProducerError::TimedOut)?;
        work_is_over(ended, session_id).map_err(own_host_error)
    }

    pub async fn purge_session(
        &mut self,
        session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError> {
        self.bind_session(session_id.to_owned());
        let budget = self.config.request_timeout;
        let purge = async {
            let delete = async {
                if let Some((supervisor, key)) = self.own_session() {
                    return supervisor.purge(&key).await.map_err(own_host_error);
                }
                let route = self.ensure_command_route().await?;
                self.unary_json(route, json!({ "method": "session.delete", "params": {} }))
                    .await
                    .map(|_| ())
            }
            .await;
            let close = self.close().await;
            with_cleanup(delete, close, "close")
        };
        match tokio::time::timeout(budget, purge).await {
            Ok(result) => result,
            Err(_) => Err(HistorySummarizerProducerError::TimedOut),
        }
    }

    pub async fn close_attempt(&mut self) -> Result<(), HistorySummarizerProducerError> {
        self.close_routes().await
    }

    pub async fn close(&mut self) -> Result<(), HistorySummarizerProducerError> {
        self.close_routes_and_connection().await
    }

    /// Sends `frozen` on the command route and returns the response, or `None` when `gate`, asked once the route is open and before any byte is queued, refuses the send.
    async fn send_frozen_once(
        &mut self,
        frozen: &[u8],
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<Option<Value>, HistorySummarizerProducerError> {
        let route = self.ensure_command_route().await?;
        if !gate() {
            return Ok(None);
        }
        let response = self
            .connection
            .request(
                route,
                frozen.to_vec(),
                self.request_options(self.config.request_timeout),
            )
            .await?;
        Ok(Some(serde_json::from_slice(&response)?))
    }

    /// Replays one frozen request after reconnecting to the same daemon and identity.
    ///
    /// Recovery aborts, a replay `gate` refuses and a replay that queued nothing among
    /// them, return `ambiguous` unchanged because the original request may have reached
    /// the host. Reporting `NotSent` would permit an unsafe retry.
    async fn replay_frozen_once(
        &mut self,
        frozen_daemon: [u8; 16],
        frozen_identity: SemanticIdentity,
        frozen: &[u8],
        ambiguous: HistorySummarizerProducerError,
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<Value, HistorySummarizerProducerError> {
        // Let go of the connection before reconnecting, since the host keeps one place for all runs of this daemon.
        // Where another run is on it still and it counts as live, the reconnect gets that same connection. This
        // ordering also completes cleanup if reconnecting fails.
        if let Err(error) = self.close_routes_and_connection().await {
            reportln!("daemon: history_summarizer replay cleanup failed: {error}");
        }

        // Cleanup, reconnect, and route opening do not observe cancellation.
        // Recheck between each phase to avoid opening a route after cancellation.
        if self.stop_requested() {
            return Err(ambiguous);
        }

        let reconnected = match self.connector.reconnect(&frozen_identity).await {
            Ok(reconnected) => reconnected,
            Err(error) => {
                // Preserve the original `OutcomeUnknown`; the frozen request may have committed.
                reportln!("daemon: history_summarizer replay reconnect failed: {error}");
                return Err(ambiguous);
            }
        };
        let daemon_changed = reconnected.connection.daemon_id() != frozen_daemon;
        let identity_changed = reconnected.identity != frozen_identity;
        self.connection = reconnected.connection;

        if daemon_changed || identity_changed {
            return Err(HistorySummarizerProducerError::CrossIncarnationUnknown {
                daemon_changed,
                identity_changed,
            });
        }
        // The `stop_requested` check after reconnect is the last check before `send_frozen_once` can open a route.
        if self.stop_requested() {
            return Err(ambiguous);
        }
        // A replay error classifies the replay alone, and the first send may have committed.
        // A replay that fails as the caller stops, or that queued nothing (`NotSent`), returns
        // `ambiguous`, so the request is never reported as safe to send again.
        match self.send_frozen_once(frozen, gate).await {
            Ok(Some(response)) => Ok(response),
            Ok(None) => Err(ambiguous),
            Err(error)
                if self.stop_requested()
                    || error.send_outcome() == Some(HistorySummarizerSendOutcome::NotSent) =>
            {
                Err(ambiguous)
            }
            Err(error) => Err(error),
        }
    }

    async fn ensure_command_route(
        &mut self,
    ) -> Result<RouteHandle, HistorySummarizerProducerError> {
        self.ensure_route(|producer| &mut producer.command_route)
            .await
    }

    async fn ensure_subscribe_route(
        &mut self,
    ) -> Result<RouteHandle, HistorySummarizerProducerError> {
        self.ensure_route(|producer| &mut producer.subscribe_route)
            .await
    }

    /// Reuses the route cached in `slot` only when it was opened for the bound session.
    /// A route opened for a different session is closed before a replacement opens.
    ///
    /// A failed close leaves the stale route in `slot` so the next attempt retries it
    /// instead of leaking host route capacity behind a replacement.
    async fn ensure_route(
        &mut self,
        slot: fn(&mut Self) -> &mut Option<BoundRoute>,
    ) -> Result<RouteHandle, HistorySummarizerProducerError> {
        let session = self
            .session_id
            .clone()
            .ok_or(HistorySummarizerProducerError::MissingSession)?;
        if let Some(cached) = slot(self).take() {
            if cached.session == session {
                let handle = cached.handle;
                *slot(self) = Some(cached);
                return Ok(handle);
            }
            if let Err(error) = self.connection.close_route(cached.handle).await {
                *slot(self) = Some(cached);
                return Err(error);
            }
        }
        let route = self.open_bound_route().await?;
        let handle = route.handle;
        *slot(self) = Some(route);
        Ok(handle)
    }

    /// Cancellation ends this run's part in the connection, invalidating handles cached in
    /// `command_route` and `subscribe_route`; stale handles fail with
    /// `route_not_live` on the next call, not with a cancellation error.
    async fn open_bound_route(&self) -> Result<BoundRoute, HistorySummarizerProducerError> {
        let semantic = self.semantic_identity()?;
        let session = semantic.session.clone();
        let open = self.connection.open_route(
            RouteTarget {
                module_id: self.config.module_id.clone(),
                kind: TargetKind::ManagementSurface,
            },
            RouteIdentity {
                project_root: semantic.project_root,
                harness: semantic.harness,
                session: semantic.session,
                principal: None,
                consumer_module_id: nonempty_env(EIDNARA_MODULE_ID_ENV),
                consumer_launch_nonce: nonempty_env(EIDNARA_LAUNCH_NONCE_ENV),
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: self.config.credential_fingerprints.clone(),
                provider_addresses: self.config.provider_addresses.0.clone(),
            },
        );
        let handle = match self.config.cancellation.clone() {
            None => open.await?,
            Some(cancellation) => {
                tokio::select! {
                    biased;
                    () = cancellation.cancelled() => {
                        if let Err(error) = self.connection.close().await {
                            reportln!("daemon: history_summarizer cancelled route-open cleanup failed: {error}");
                        }
                        return Err(HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                            HistorySummarizerSendOutcome::NotSent,
                            "cancelled",
                            "history_summarizer route open was cancelled".to_owned(),
                        )));
                    }
                    route = open => route?,
                }
            }
        };
        Ok(BoundRoute { session, handle })
    }

    async fn unary_json(
        &self,
        route: RouteHandle,
        body: Value,
    ) -> Result<Value, HistorySummarizerProducerError> {
        let body = serde_json::to_vec(&body)?;
        let response = self
            .connection
            .request(
                route,
                body,
                self.request_options(self.config.request_timeout),
            )
            .await?;
        Ok(serde_json::from_slice(&response)?)
    }

    async fn subscribe_from_start(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        match tokio::time::timeout(timeout, self.subscribe_and_drain(run_id, timeout)).await {
            Ok(result) => result,
            Err(_) => Err(HistorySummarizerProducerError::TimedOut),
        }
    }

    async fn subscribe_and_drain(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        let route = self.ensure_subscribe_route().await?;
        let body = serde_json::to_vec(&json!({
            "method": "session.subscribe",
            "params": { "from": "start" },
        }))?;
        let drained = async {
            let mut stream = self
                .connection
                .request_stream(route, body, self.request_options(timeout))
                .await?;
            drain_subscribe(&mut *stream, run_id).await
        }
        .await;
        // The request has the same limit as the wait around it, and either can end first.
        drained.map_err(|error| {
            if error.is_own_deadline() {
                HistorySummarizerProducerError::TimedOut
            } else {
                error
            }
        })
    }

    /// Closes the cached routes without closing the connection.
    ///
    /// A route stays cached when its close fails, matching `ManagedConnection::close_route`,
    /// which keeps a failed route live so a later `close_attempt` can retry it.
    async fn close_routes(&mut self) -> Result<(), HistorySummarizerProducerError> {
        let mut first_error = None;
        if let Some(route) = self.subscribe_route.take()
            && let Err(error) = self.connection.close_route(route.handle).await
        {
            self.subscribe_route = Some(route);
            first_error.get_or_insert(error);
        }
        if let Some(route) = self.command_route.take()
            && let Err(error) = self.connection.close_route(route.handle).await
        {
            self.command_route = Some(route);
            first_error.get_or_insert(error);
        }
        first_error.map_or(Ok(()), Err)
    }

    /// The close ends every route that this run opened, so the cached handles are
    /// cleared even when a route close or the connection close reports an error.
    async fn close_routes_and_connection(&mut self) -> Result<(), HistorySummarizerProducerError> {
        let mut result = self.close_routes().await;
        if let Err(error) = self.connection.close().await
            && result.is_ok()
        {
            result = Err(error);
        }
        self.command_route = None;
        self.subscribe_route = None;
        result
    }

    fn semantic_identity(&self) -> Result<SemanticIdentity, HistorySummarizerProducerError> {
        Ok(SemanticIdentity {
            project_root: self.config.project_root.clone(),
            harness: self.config.harness.clone(),
            session: self
                .session_id
                .clone()
                .ok_or(HistorySummarizerProducerError::MissingSession)?,
        })
    }

    fn request_options(&self, timeout: Duration) -> RequestOptions {
        RequestOptions {
            timeout,
            cancellation: self.config.cancellation.clone(),
            binary: false,
        }
    }

    fn stop_requested(&self) -> bool {
        self.config
            .cancellation
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
    }
}

async fn drain_subscribe(
    stream: &mut dyn ProducerStream,
    run_id: &str,
) -> Result<ProducerOutput, HistorySummarizerProducerError> {
    let mut text = String::new();
    let mut last_run_started: Option<String> = None;
    let mut length_capped = false;
    let mut model = None;
    while let Some(item) = stream.next().await? {
        let event: Value = serde_json::from_slice(&item.body)?;
        let Some(unit) = control_unit(&event) else {
            continue;
        };
        if is_run_started_unit(unit) {
            last_run_started = unit_run_id(unit).map(ToOwned::to_owned);
        }
        let terminal = is_terminal_unit(unit);
        if !terminal && unit_run_id(unit).is_some_and(|id| id != run_id) {
            continue;
        }
        if is_paused_unit(unit) && unit_run_id(unit) == Some(run_id) {
            let info = unit_error_info(unit);
            return Err(HistorySummarizerProducerError::RunPaused {
                run_id: run_id.to_owned(),
                reason: paused_reason(unit).map(ToOwned::to_owned),
                classification: info.classification,
                class_field_present: info.class_field_present,
            });
        }
        if let Some(piece) = unit_text(unit) {
            text.push_str(&piece);
        }
        if unit_is_length_capped(unit) {
            length_capped = true;
        }
        if let Some(named) = unit_answering_model(unit) {
            // The last unit names the model of the answer the run settles on.
            model = Some(named.to_owned());
        }
        if terminal {
            if last_run_started.as_deref() != Some(run_id) {
                return Err(HistorySummarizerProducerError::TerminalRunMismatch {
                    expected: run_id.to_owned(),
                    found: last_run_started,
                });
            }
            if is_error_unit(unit) {
                let info = unit_error_info(unit);
                return Err(HistorySummarizerProducerError::RunFailed {
                    run_id: run_id.to_owned(),
                    detail: info.detail.unwrap_or_else(|| "run failed".to_owned()),
                    classification: info.classification,
                    class_field_present: info.class_field_present,
                });
            }
            return Ok(ProducerOutput {
                text,
                length_capped,
                model,
            });
        }
    }
    Err(HistorySummarizerProducerError::UnexpectedStreamEnd)
}

fn own_host_error(error: RequestError) -> HistorySummarizerProducerError {
    HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
        HistorySummarizerSendOutcome::Terminal,
        error.code,
        error.message,
    ))
}

/// What the end of `run` by this process's own host says of its work. An end that is not proven outranks what the run left on the disk, so behind those two verdicts the work is over.
pub(crate) fn work_is_over(ended: Result<(), RequestError>, run: &str) -> Result<(), RequestError> {
    match ended {
        Err(left) if matches!(left.code, "cleanup_unconfirmed" | "record_unconfirmed") => {
            reportln!("daemon: run {run} has ended: {}", left.message);
            Ok(())
        }
        ended => ended,
    }
}

fn nonempty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

/// The failure of a request its send gate refused before any byte was queued.
pub(crate) fn send_refused() -> HistorySummarizerProducerError {
    HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
        HistorySummarizerSendOutcome::NotSent,
        "send_refused",
        "the caller's send gate refused the request before it was sent".to_owned(),
    ))
}

fn is_outcome_unknown(error: &HistorySummarizerProducerError) -> bool {
    matches!(
        error,
        HistorySummarizerProducerError::Call(HistorySummarizerCallFailure {
            outcome: HistorySummarizerSendOutcome::OutcomeUnknown,
            ..
        })
    )
}

fn classify_run_state(
    run_id: &str,
    value: &Value,
) -> Result<RunState, HistorySummarizerProducerError> {
    let value = value.get("result").unwrap_or(value);
    let response_run_id = value.get("run_id").and_then(Value::as_str);
    if response_run_id != Some(run_id) {
        return Err(HistorySummarizerProducerError::Protocol(format!(
            "run.status answered for run {response_run_id:?}, not {run_id}"
        )));
    }
    let Some(state) = value.get("state").and_then(Value::as_str) else {
        return Err(HistorySummarizerProducerError::Protocol(
            "run.status response has no state string".to_owned(),
        ));
    };
    match state {
        STATUS_QUEUED | STATUS_RUNNING => Ok(RunState::Active),
        STATUS_COMPLETED | STATUS_FAILED | STATUS_CANCELLED => Ok(RunState::Terminal),
        STATUS_MISSING => Ok(RunState::Missing {
            detail: value
                .get("detail")
                .or_else(|| value.get("last_error"))
                .and_then(Value::as_str)
                .map(ToOwned::to_owned),
        }),
        other => Err(HistorySummarizerProducerError::Protocol(format!(
            "undocumented run state {other:?}"
        ))),
    }
}

fn control_unit(event: &Value) -> Option<&Value> {
    let kind = event.get("kind").and_then(Value::as_str);
    if kind == Some("display") {
        return None;
    }
    Some(event.get("unit").unwrap_or(event))
}

fn unit_type(unit: &Value) -> Option<&str> {
    unit.get("type")
        .or_else(|| unit.get("kind"))
        .and_then(Value::as_str)
}

fn unit_run_id(unit: &Value) -> Option<&str> {
    unit.get("run_id")
        .or_else(|| unit.get("runId"))
        .and_then(Value::as_str)
}

fn unit_text(unit: &Value) -> Option<String> {
    if !unit_type(unit).is_some_and(|kind| kind.eq_ignore_ascii_case("assistant_message")) {
        return None;
    }
    if let Some(blocks) = unit
        .get("message")
        .and_then(|message| message.get("content"))
        .and_then(Value::as_array)
    {
        let text: String = blocks
            .iter()
            .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect();
        return (!text.is_empty()).then_some(text);
    }
    unit.get("text")
        .or_else(|| unit.get("content"))
        .or_else(|| unit.get("message").and_then(|message| message.get("text")))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn is_terminal_unit(unit: &Value) -> bool {
    if is_error_unit(unit) {
        return true;
    }
    unit_type(unit)
        .map(str::to_ascii_lowercase)
        .is_some_and(|kind| {
            matches!(
                kind.as_str(),
                "run_finished" | "terminal" | "run_terminal" | "finished"
            )
        })
}

fn is_run_started_unit(unit: &Value) -> bool {
    unit_type(unit)
        .map(str::to_ascii_lowercase)
        .is_some_and(|kind| kind == "run_started" || kind == "runstarted")
}

fn unit_answering_model(unit: &Value) -> Option<&str> {
    (unit.get("type").and_then(Value::as_str) == Some("answering_model"))
        .then(|| unit.get("model").and_then(Value::as_str))
        .flatten()
}

fn unit_is_length_capped(unit: &Value) -> bool {
    unit.get("finish_reason")
        .or_else(|| unit.get("finishReason"))
        .and_then(Value::as_str)
        .is_some_and(|reason| {
            matches!(
                reason.to_ascii_lowercase().as_str(),
                "length" | "max_tokens" | "max_output_tokens"
            )
        })
}

fn is_paused_unit(unit: &Value) -> bool {
    unit_type(unit).is_some_and(|kind| kind.eq_ignore_ascii_case("paused"))
}

fn paused_reason(unit: &Value) -> Option<&str> {
    unit.get("reason")
        .or_else(|| unit.get("detail"))
        .and_then(Value::as_str)
}

fn is_error_unit(unit: &Value) -> bool {
    unit_type(unit)
        .map(str::to_ascii_lowercase)
        .is_some_and(|kind| kind == "error" || kind == "run_error")
}

#[derive(Debug, Default)]
struct UnitErrorInfo {
    detail: Option<String>,
    classification: Option<ErrorClassification>,
    class_field_present: bool,
}

fn unit_error_info(unit: &Value) -> UnitErrorInfo {
    if let Some(error) = unit.get("error") {
        let (classification, class_field_present) = classification_from_object(error);
        let detail = error
            .get("message")
            .and_then(Value::as_str)
            .or_else(|| unit.get("detail").and_then(Value::as_str))
            .or_else(|| unit.get("message").and_then(Value::as_str))
            .map(ToOwned::to_owned)
            .or_else(|| error.as_str().map(ToOwned::to_owned))
            .or_else(|| Some(error.to_string()));
        return UnitErrorInfo {
            detail,
            classification,
            class_field_present,
        };
    }

    let detail = unit
        .get("detail")
        .or_else(|| unit.get("message"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let (classification, class_field_present) = detail
        .as_deref()
        .and_then(classification_from_json_text)
        .unwrap_or((None, false));
    UnitErrorInfo {
        detail,
        classification,
        class_field_present,
    }
}

fn classification_from_json_text(s: &str) -> Option<(Option<ErrorClassification>, bool)> {
    serde_json::from_str::<Value>(s)
        .ok()
        .map(|value| classification_from_object(&value))
}

fn classification_from_object(value: &Value) -> (Option<ErrorClassification>, bool) {
    if !value.is_object() {
        return (None, false);
    }
    let Ok(scope) = ErrorScope::decode(value) else {
        return (None, true);
    };
    let Some(class_value) = value.get("class") else {
        return (None, false);
    };
    let Some(class) = class_value.as_str().and_then(ErrorClass::from_wire) else {
        return (None, true);
    };
    (
        Some(ErrorClassification {
            class,
            retry_after_secs: value
                .get("retry_after_secs")
                .and_then(retry_after_secs_from_value),
            scope,
        }),
        true,
    )
}

fn retry_after_secs_from_value(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| {
        value
            .as_f64()
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| value.ceil() as u64)
    })
}

#[cfg(test)]
pub(crate) mod host_tests;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};
    use std::sync::Mutex;

    /// The `session.send` encoding the producer used before `session_send_frame`: a
    /// `serde_json::Map` of the same fields.
    fn value_tree_frame(
        system: &str,
        prompt: &str,
        provider: &str,
        model_name: &str,
        max_output_tokens: u32,
    ) -> Vec<u8> {
        let mut params = serde_json::Map::new();
        params.insert("prompt".into(), json!(prompt));
        params.insert(
            "model".into(),
            json!({ "provider": provider, "model": model_name }),
        );
        params.insert("tools".into(), json!([]));
        params.insert(
            "generation".into(),
            json!({ "max_output_tokens": max_output_tokens }),
        );
        if !system.is_empty() {
            params.insert("system".into(), json!(system));
        }
        serde_json::to_vec(&json!({ "method": "session.send", "params": params })).unwrap()
    }

    #[test]
    fn the_session_send_frame_matches_the_value_tree_encoding() {
        use crate::history_summarizer_prompt::HISTORY_SUMMARIZER_SYSTEM_PROMPT as SYSTEM;
        let every_ascii: String = (0u8..=0x7f).map(char::from).collect();
        let texts = [
            String::new(),
            "plain".to_owned(),
            every_ascii.clone(),
            every_ascii.repeat(3),
            "\\\\\"\"\\n\u{2028}\u{2029}\u{7f}\u{80}\u{ff}\u{fffd}\u{10ffff}\u{1f642}\u{a7}"
                .to_owned(),
            "a\\".repeat(97),
            "\"".repeat(65),
            format!(
                "{}\n{}\u{1f}{}\"",
                "x".repeat(15),
                "y".repeat(16),
                "z".repeat(33)
            ),
            format!("{}\t\r\u{0}\u{1}\u{8}\u{c}\u{b}", "\u{e9}".repeat(41)),
            SYSTEM[..SYSTEM.floor_char_boundary(SYSTEM.len() / 3)].to_owned(),
            // Equal to the summarizer prompt at another address, so the frame takes the
            // content comparison instead of the pointer check.
            SYSTEM.to_owned(),
        ];
        let limits = [0, 1, HISTORY_SUMMARIZER_MAX_OUTPUT_TOKENS, u32::MAX];
        let names = ["", "provider", "pro\"vider\\\n", "\u{65e5}\u{672c}"];
        let systems = texts.iter().map(String::as_str).chain([SYSTEM]);
        for (i, system) in systems.enumerate() {
            for (j, prompt) in texts.iter().enumerate() {
                let limit = limits[(i + j) % limits.len()];
                let provider = names[i % names.len()];
                let model = names[(j + 1) % names.len()];
                assert_eq!(
                    session_send_frame(system, prompt, provider, model, limit).unwrap(),
                    value_tree_frame(system, prompt, provider, model, limit),
                    "system #{i}, prompt #{j}"
                );
            }
        }

        let alphabet: Vec<char> = "ab \"\\\n\t\r\u{0}\u{1f}\u{7f}\u{e9}\u{65e5}\u{1f642}<>&'/"
            .chars()
            .collect();
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for round in 0..2_000 {
            let len = (next() % 300) as usize;
            let text: String = (0..len)
                .map(|_| alphabet.get((next() % 48) as usize).copied().unwrap_or('q'))
                .collect();
            let system = if round % 3 == 0 { "" } else { text.as_str() };
            assert_eq!(
                session_send_frame(system, &text, "p", "m", 7).unwrap(),
                value_tree_frame(system, &text, "p", "m", 7),
                "{text:?}"
            );
        }
    }

    #[derive(Clone)]
    struct FakeConnection {
        daemon_id: [u8; 16],
        state: Arc<Mutex<FakeState>>,
    }

    #[derive(Default)]
    struct FakeState {
        requests: Vec<Vec<u8>>,
        identities: Vec<RouteIdentity>,
        responses: VecDeque<Result<Vec<u8>, HistorySummarizerProducerError>>,
        opened_routes: Vec<RouteHandle>,
        closed_routes: Vec<RouteHandle>,
        // Routes opened on this connection and not yet closed, mirroring
        // `ManagedConnection`'s handle map so the fake exercises the same
        // close-route liveness contract.
        live_routes: HashSet<RouteHandle>,
        close_route_errors: VecDeque<HistorySummarizerProducerError>,
        close_calls: usize,
        next_channel: u16,
        stall_stream: bool,
        stream_error: Option<HistorySummarizerProducerError>,
        cancel_on_close: Option<CancellationToken>,
        cancel_on_open_route: Option<CancellationToken>,
    }

    #[async_trait]
    impl ProducerConnection for FakeConnection {
        fn daemon_id(&self) -> [u8; 16] {
            self.daemon_id
        }

        async fn open_route(
            &self,
            _target: RouteTarget,
            identity: RouteIdentity,
        ) -> Result<RouteHandle, HistorySummarizerProducerError> {
            let cancel = self.state.lock().unwrap().cancel_on_open_route.take();
            if let Some(cancel) = cancel {
                cancel.cancel();
                tokio::task::yield_now().await;
            }
            let mut state = self.state.lock().unwrap();
            state.identities.push(identity);
            state.next_channel += 1;
            let route = RouteHandle {
                channel: state.next_channel,
                epoch: u32::from(state.next_channel),
            };
            state.opened_routes.push(route);
            state.live_routes.insert(route);
            Ok(route)
        }

        async fn request(
            &self,
            _route: RouteHandle,
            body: Vec<u8>,
            _options: RequestOptions,
        ) -> Result<Vec<u8>, HistorySummarizerProducerError> {
            let mut state = self.state.lock().unwrap();
            state.requests.push(body);
            state
                .responses
                .pop_front()
                .unwrap_or_else(|| Ok(br#"{"run_id":"run-default"}"#.to_vec()))
        }

        async fn request_stream(
            &self,
            _route: RouteHandle,
            _body: Vec<u8>,
            _options: RequestOptions,
        ) -> Result<Box<dyn ProducerStream>, HistorySummarizerProducerError> {
            let mut state = self.state.lock().unwrap();
            if state.stall_stream {
                return Ok(Box::new(StallingStream));
            }
            let ends = state.stream_error.take().map(Err);
            Ok(Box::new(FakeStream(ends.into_iter().collect())))
        }

        async fn close_route(
            &self,
            route: RouteHandle,
        ) -> Result<(), HistorySummarizerProducerError> {
            let mut state = self.state.lock().unwrap();
            // Mirrors `ManagedConnection`: a route this connection no longer
            // tracks is already closed.
            if !state.live_routes.contains(&route) {
                return Ok(());
            }
            if let Some(error) = state.close_route_errors.pop_front() {
                state.closed_routes.push(route);
                return Err(error);
            }
            state.live_routes.remove(&route);
            state.closed_routes.push(route);
            Ok(())
        }

        async fn close(&self) -> Result<(), HistorySummarizerProducerError> {
            let cancel = {
                let mut state = self.state.lock().unwrap();
                state.close_calls += 1;
                state.live_routes.clear();
                state.cancel_on_close.take()
            };
            if let Some(cancel) = cancel {
                cancel.cancel();
            }
            Ok(())
        }
    }

    struct FakeStream(VecDeque<Result<Option<StreamItem>, HistorySummarizerProducerError>>);

    #[async_trait]
    impl ProducerStream for FakeStream {
        async fn next(&mut self) -> Result<Option<StreamItem>, HistorySummarizerProducerError> {
            self.0.pop_front().unwrap_or(Ok(None))
        }
    }

    struct StallingStream;

    #[async_trait]
    impl ProducerStream for StallingStream {
        async fn next(&mut self) -> Result<Option<StreamItem>, HistorySummarizerProducerError> {
            std::future::pending().await
        }
    }

    struct FakeConnector {
        initial: FakeConnection,
        reconnects: Mutex<VecDeque<(FakeConnection, Option<SemanticIdentity>)>>,
        reconnect_calls: AtomicU64,
    }

    #[async_trait]
    impl ProducerConnector for FakeConnector {
        async fn connect(
            &self,
        ) -> Result<Box<dyn ProducerConnection>, HistorySummarizerProducerError> {
            Ok(Box::new(self.initial.clone()))
        }

        async fn reconnect(
            &self,
            identity: &SemanticIdentity,
        ) -> Result<Reconnected, HistorySummarizerProducerError> {
            self.reconnect_calls.fetch_add(1, Ordering::SeqCst);
            let Some((connection, override_identity)) = self.reconnects.lock().unwrap().pop_front()
            else {
                return Err(HistorySummarizerProducerError::Client(
                    HistorySummarizerClientFailure {
                        code: "connect_failed".to_owned(),
                        message: "no host to dial".to_owned(),
                    },
                ));
            };
            Ok(Reconnected {
                connection: Box::new(connection),
                identity: override_identity.unwrap_or_else(|| identity.clone()),
            })
        }
    }

    fn unknown() -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::OutcomeUnknown,
            "connection_retired",
            "outcome unknown",
        ))
    }

    fn cancelled_unknown() -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::OutcomeUnknown,
            "cancelled",
            "request was cancelled",
        ))
    }

    fn terminal(code: &str) -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::Terminal,
            code,
            "terminal",
        ))
    }

    fn connection(
        daemon: u8,
        responses: impl IntoIterator<Item = Result<Vec<u8>, HistorySummarizerProducerError>>,
    ) -> FakeConnection {
        FakeConnection {
            daemon_id: [daemon; 16],
            state: Arc::new(Mutex::new(FakeState {
                responses: responses.into_iter().collect(),
                ..FakeState::default()
            })),
        }
    }

    async fn producer(
        initial: FakeConnection,
        reconnect: Option<(FakeConnection, Option<SemanticIdentity>)>,
    ) -> (HistorySummarizerProducer, Arc<FakeConnector>) {
        let connector = Arc::new(FakeConnector {
            initial,
            reconnects: Mutex::new(reconnect.into_iter().collect()),
            reconnect_calls: AtomicU64::new(0),
        });
        let config = HistorySummarizerProducerConfig {
            request_timeout: Duration::from_secs(1),
            await_timeout: Duration::from_secs(1),
            ..HistorySummarizerProducerConfig::new("/project", "opencode")
        };
        let connected = HistorySummarizerProducer::connect_with(config, connector.clone())
            .await
            .unwrap();
        (connected, connector)
    }

    #[tokio::test]
    async fn a_model_without_a_provider_or_a_name_is_refused_unsent() {
        let first = connection(1, [Ok(br#"{"run_id":"run-1"}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        for model in ["gpt-6", "/gpt-6", "openai/", "/"] {
            let error = producer
                .start("session", "", "prompt", model)
                .await
                .expect_err("it is no provider/model");
            assert_eq!(error.code(), Some(INVALID_MODEL_CODE), "{model}");
            assert_eq!(
                error.send_outcome(),
                Some(HistorySummarizerSendOutcome::NotSent),
                "{model}"
            );
        }
        assert!(state.lock().unwrap().requests.is_empty());

        producer
            .start("session", "", "prompt", "openrouter/a/b")
            .await
            .unwrap();
        let sent: Value = serde_json::from_slice(&state.lock().unwrap().requests[0]).unwrap();
        assert_eq!(
            sent["params"]["model"],
            json!({"provider": "openrouter", "model": "a/b"})
        );
    }

    #[tokio::test]
    async fn start_opens_expected_identity_and_sends_once() {
        let first = connection(1, [Ok(br#"{"run_id":"run-1"}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let (mut producer, connector) = producer(first, None).await;
        let handle = producer
            .start("session-1", "system", "prompt", "provider/model")
            .await
            .unwrap();
        assert_eq!(handle.run_id, "run-1");
        assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 0);
        let state = state.lock().unwrap();
        assert_eq!(state.requests.len(), 1);
        assert_eq!(state.identities.len(), 1);
        assert_eq!(state.identities[0].project_root, PathBuf::from("/project"));
        assert_eq!(state.identities[0].harness, "opencode");
        assert_eq!(state.identities[0].session, "session-1");
        let body: Value = serde_json::from_slice(&state.requests[0]).unwrap();
        assert_eq!(body["method"], "session.send");
        assert_eq!(body["params"]["prompt"], "prompt");
    }

    /// Every run of the daemon's goes through here: a summary, a sorting, a review. The host's own check says whether
    /// it takes the request. A terminal's colours, a backspace and DEL go out with it.
    #[tokio::test]
    async fn a_prompt_goes_out_with_a_space_for_each_nul_that_a_tool_printed() {
        use host_runtime::model_execution::protocol::{Request, parse_request};
        let every: String = (0u8..=0x1f).map(char::from).collect();
        let texts = [
            ("", "a\0b"),
            ("s\0", "\u{1b}[31mred\0\0\u{8}\u{7f}"),
            (every.as_str(), every.as_str()),
        ];
        for (system, prompt) in texts {
            let first = connection(1, [Ok(br#"{"run_id":"run-1"}"#.to_vec())]);
            let state = Arc::clone(&first.state);
            let (mut producer, _) = producer(first, None).await;
            producer
                .start("session-1", system, prompt, "provider/model")
                .await
                .unwrap();
            let body = state.lock().unwrap().requests[0].clone();
            let Ok(Request::Send(sent)) = parse_request(&body, false) else {
                panic!("the host refuses {prompt:?}");
            };
            assert_eq!(sent.prompt, prompt.replace('\0', " "));
            assert_eq!(sent.system.unwrap_or_default(), system.replace('\0', " "));
        }
    }

    /// All but a NUL goes out by the byte: tabs and each end of a line, letters and signs of two, three and four bytes,
    /// a zero width joiner, and the control characters that a terminal acts on, which the host takes.
    #[tokio::test]
    async fn a_prompt_without_a_nul_goes_out_as_it_is() {
        let prompt = concat!(
            "\t- Straße, naïve\r\n\tκόσμος 日本語\n\u{1b}[31mred\u{1b}[0m\u{8}\u{1}\u{1f}",
            "\u{1f469}\u{200d}\u{1f4bb} \u{1f642} \u{7f}\u{85}\u{a0}\u{2028}<&>\"\\ §7§\n"
        );
        assert!(matches!(without_nul(prompt), Cow::Borrowed(text) if text == prompt));
        let first = connection(1, [Ok(br#"{"run_id":"run-1"}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer
            .start("session-1", prompt, prompt, "provider/model")
            .await
            .unwrap();
        let sent = state.lock().unwrap().requests[0].clone();
        let limit = HISTORY_SUMMARIZER_MAX_OUTPUT_TOKENS;
        assert!(sent == value_tree_frame(prompt, prompt, "provider", "model", limit));
    }

    /// A request of more bytes than the host takes never goes out, and says so. One of just as many goes out, and the host
    /// takes it.
    #[tokio::test]
    async fn a_request_over_the_hosts_bound_is_not_sent_and_asks_for_a_shorter_one() {
        use host_runtime::model_execution::protocol::parse_request;
        let beside = value_tree_frame("", "", "provider", "model", 64).len();
        for over in [0, 1] {
            let prompt = "=".repeat(MAX_SEND_BODY_BYTES - beside + over);
            let first = connection(1, [Ok(br#"{"run_id":"run-1"}"#.to_vec())]);
            let state = Arc::clone(&first.state);
            let (mut producer, _) = producer(first, None).await;
            let started = producer
                .start_with_generation("session", "", &prompt, "provider/model", 64)
                .await;
            let sent = state.lock().unwrap().requests.clone();
            if over == 0 {
                assert_eq!(started.unwrap().run_id, "run-1");
                assert_eq!(sent[0].len(), MAX_SEND_BODY_BYTES);
                assert!(parse_request(&sent[0], false).is_ok());
            } else {
                let refused = started.unwrap_err();
                assert_eq!(refused.code(), Some(OVER_HOST_BOUND_CODE));
                let class = refused.classification().unwrap().class;
                assert_eq!(class, ErrorClass::ContextOverflow);
                assert_eq!(
                    refused.send_outcome(),
                    Some(HistorySummarizerSendOutcome::NotSent)
                );
                assert!(sent.is_empty());
            }
        }
    }

    #[tokio::test]
    async fn same_daemon_and_identity_resends_exact_bytes_once() {
        let first = connection(7, [Err(unknown())]);
        let second = connection(7, [Ok(br#"{"run_id":"run-2"}"#.to_vec())]);
        let first_state = Arc::clone(&first.state);
        let second_state = Arc::clone(&second.state);
        let (mut producer, connector) = producer(first, Some((second, None))).await;
        let handle = producer
            .start("session-2", "system", "prompt", "provider/model")
            .await
            .unwrap();
        assert_eq!(handle.run_id, "run-2");
        assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 1);
        let first = first_state.lock().unwrap();
        let second = second_state.lock().unwrap();
        assert_eq!(first.requests.len(), 1);
        assert_eq!(second.requests.len(), 1);
        assert_eq!(first.requests[0], second.requests[0]);
    }

    /// A producer whose first connection is lost behind its first request. It sends that again over a second one, where
    /// the run is `run-2`, and `cancelled` is cancelled while the route for it opens. The second value tells the methods
    /// asked over each connection, with the run that each names.
    pub(crate) async fn a_producer_that_sends_its_start_again(
        cancelled: CancellationToken,
    ) -> (HistorySummarizerProducer, impl Fn() -> [Vec<String>; 2]) {
        let first = connection(7, [Err(unknown())]);
        let second = connection(7, [Ok(br#"{"run_id":"run-2"}"#.to_vec())]);
        second.state.lock().unwrap().cancel_on_open_route = Some(cancelled);
        let states = [Arc::clone(&first.state), Arc::clone(&second.state)];
        let (producer, _connector) = producer(first, Some((second, None))).await;
        let asked = move || {
            states.each_ref().map(|state| {
                let asked = |body: &Vec<u8>| {
                    let body: Value = serde_json::from_slice(body).unwrap();
                    let run = body["params"]["run_id"].as_str().unwrap_or("no run");
                    format!("{} {run}", body["method"].as_str().unwrap())
                };
                state.lock().unwrap().requests.iter().map(asked).collect()
            })
        };
        (producer, asked)
    }

    #[tokio::test]
    async fn second_unknown_outcome_stops_without_third_attempt() {
        let first = connection(7, [Err(unknown())]);
        let second = connection(7, [Err(unknown())]);
        let first_state = Arc::clone(&first.state);
        let second_state = Arc::clone(&second.state);
        let (mut producer, connector) = producer(first, Some((second, None))).await;

        assert!(
            producer
                .start("session", "", "prompt", "provider/model")
                .await
                .is_err()
        );

        assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 1);
        assert_eq!(first_state.lock().unwrap().requests.len(), 1);
        assert_eq!(second_state.lock().unwrap().requests.len(), 1);
    }

    #[tokio::test]
    async fn changed_daemon_returns_typed_unknown_without_resend() {
        let first = connection(1, [Err(unknown())]);
        let second = connection(2, []);
        let second_state = Arc::clone(&second.state);
        let (mut producer, connector) = producer(first, Some((second, None))).await;
        let error = producer
            .start("session", "", "prompt", "provider/model")
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            HistorySummarizerProducerError::CrossIncarnationUnknown {
                daemon_changed: true,
                identity_changed: false
            }
        ));
        assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 1);
        assert!(second_state.lock().unwrap().requests.is_empty());
    }

    #[tokio::test]
    async fn any_semantic_identity_change_prevents_resend() {
        for field in ["project", "harness", "session"] {
            let first = connection(3, [Err(unknown())]);
            let second = connection(3, []);
            let second_state = Arc::clone(&second.state);
            let mut changed = SemanticIdentity {
                project_root: PathBuf::from("/project"),
                harness: "opencode".to_owned(),
                session: "session".to_owned(),
            };
            match field {
                "project" => changed.project_root = PathBuf::from("/other"),
                "harness" => changed.harness = "claude-code".to_owned(),
                "session" => changed.session = "other-session".to_owned(),
                _ => unreachable!(),
            }
            let (mut producer, _) = producer(first, Some((second, Some(changed)))).await;
            let error = producer
                .start("session", "", "prompt", "provider/model")
                .await
                .unwrap_err();
            assert!(matches!(
                error,
                HistorySummarizerProducerError::CrossIncarnationUnknown {
                    daemon_changed: false,
                    identity_changed: true
                }
            ));
            assert!(second_state.lock().unwrap().requests.is_empty(), "{field}");
        }
    }

    #[tokio::test]
    async fn not_sent_and_terminal_failures_are_never_replayed() {
        for failure in [
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::NotSent,
                "correlation_exhausted",
                "not sent",
            )),
            terminal("host.idempotency_conflict"),
        ] {
            let first = connection(1, [Err(failure)]);
            let state = Arc::clone(&first.state);
            let (mut producer, connector) = producer(first, None).await;
            assert!(
                producer
                    .start("session", "", "prompt", "provider/model")
                    .await
                    .is_err()
            );
            assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 0);
            assert_eq!(state.lock().unwrap().requests.len(), 1);
        }
    }

    #[tokio::test]
    async fn caller_cancellation_prevents_replay_but_transport_loss_still_replays() {
        async fn start_with_token(
            token: Option<CancellationToken>,
        ) -> (
            Arc<FakeConnector>,
            Arc<Mutex<FakeState>>,
            Arc<Mutex<FakeState>>,
            Result<RunHandle, HistorySummarizerProducerError>,
        ) {
            let first = connection(9, [Err(cancelled_unknown())]);
            let first_state = Arc::clone(&first.state);
            let second = connection(9, [Ok(br#"{"run_id":"replayed"}"#.to_vec())]);
            let second_state = Arc::clone(&second.state);
            let connector = Arc::new(FakeConnector {
                initial: first,
                reconnects: Mutex::new(VecDeque::from(vec![(second, None)])),
                reconnect_calls: AtomicU64::new(0),
            });
            let config = HistorySummarizerProducerConfig {
                request_timeout: Duration::from_secs(1),
                await_timeout: Duration::from_secs(1),
                cancellation: token,
                ..HistorySummarizerProducerConfig::new("/project", "opencode")
            };
            let mut producer = HistorySummarizerProducer::connect_with(config, connector.clone())
                .await
                .unwrap();
            let result = producer
                .start("session", "", "prompt", "provider/model")
                .await;
            (connector, first_state, second_state, result)
        }

        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let (connector, first_state, replay_state, result) =
            start_with_token(Some(cancelled)).await;
        let error = result.expect_err("a cancelled start does not succeed");
        assert_eq!(
            error.send_outcome(),
            Some(HistorySummarizerSendOutcome::NotSent),
            "a firing cancelled before it started queued nothing: {error:?}"
        );
        assert!(
            first_state.lock().unwrap().requests.is_empty(),
            "a pre-cancelled firing must not send session.send at all"
        );
        assert!(
            first_state.lock().unwrap().opened_routes.is_empty(),
            "a pre-cancelled firing must not bind a route"
        );
        assert_eq!(
            connector.reconnect_calls.load(Ordering::SeqCst),
            0,
            "a cancelled caller must not trigger connection setup"
        );
        assert!(
            replay_state.lock().unwrap().requests.is_empty(),
            "a cancelled caller must not have its request resent"
        );

        for token in [None, Some(CancellationToken::new())] {
            let (connector, _first_state, replay_state, result) = start_with_token(token).await;
            assert_eq!(result.expect("transport loss replays").run_id, "replayed");
            assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 1);
            assert_eq!(replay_state.lock().unwrap().requests.len(), 1);
        }
    }

    /// A replay the connection reports as not sent says nothing of the first send, whose outcome is unknown: the start fails with that unknown outcome, so no caller reads the request as safe to send again.
    #[tokio::test]
    async fn a_replay_that_was_not_sent_leaves_the_first_send_ambiguous() {
        let first = connection(9, [Err(cancelled_unknown())]);
        let second = connection(
            9,
            [Err(HistorySummarizerProducerError::Call(
                HistorySummarizerCallFailure::untagged(
                    HistorySummarizerSendOutcome::NotSent,
                    "correlation_exhausted",
                    "not sent",
                ),
            ))],
        );
        let replay_state = Arc::clone(&second.state);
        let (mut producer, connector) = producer(first, Some((second, None))).await;
        let error = producer
            .start("session", "", "prompt", "provider/model")
            .await
            .expect_err("a failed replay does not start a run");
        assert!(
            is_outcome_unknown(&error),
            "the first send may have reached the host: {error:?}"
        );
        assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            replay_state.lock().unwrap().requests.len(),
            1,
            "the replay was attempted once"
        );
    }

    #[tokio::test]
    async fn a_cancellation_during_replay_setup_stops_before_dialing() {
        let cancelled = CancellationToken::new();
        let first = connection(9, [Err(cancelled_unknown())]);
        first.state.lock().unwrap().cancel_on_close = Some(cancelled.clone());
        let second = connection(9, [Ok(br#"{"run_id":"replayed"}"#.to_vec())]);
        let second_state = Arc::clone(&second.state);
        let connector = Arc::new(FakeConnector {
            initial: first,
            reconnects: Mutex::new(VecDeque::from(vec![(second, None)])),
            reconnect_calls: AtomicU64::new(0),
        });
        let config = HistorySummarizerProducerConfig {
            request_timeout: Duration::from_secs(1),
            await_timeout: Duration::from_secs(1),
            cancellation: Some(cancelled),
            ..HistorySummarizerProducerConfig::new("/project", "opencode")
        };
        let mut producer = HistorySummarizerProducer::connect_with(config, connector.clone())
            .await
            .unwrap();

        let error = producer
            .start("session", "", "prompt", "provider/model")
            .await
            .expect_err("a cancelled replay does not succeed");
        assert!(
            is_outcome_unknown(&error),
            "the frozen request may already have been delivered, so the abort must \
             stay ambiguous rather than reporting the cancellation as NotSent: {error:?}"
        );
        assert_eq!(
            connector.reconnect_calls.load(Ordering::SeqCst),
            0,
            "a token that fires during replay cleanup must prevent the dial"
        );
        assert!(
            second_state.lock().unwrap().opened_routes.is_empty(),
            "no route may be bound for a cancelled replay"
        );
    }

    #[tokio::test]
    async fn a_failed_replay_reconnect_keeps_the_send_ambiguous() {
        let first = connection(9, [Err(cancelled_unknown())]);
        let connector = Arc::new(FakeConnector {
            initial: first,
            reconnects: Mutex::new(VecDeque::new()),
            reconnect_calls: AtomicU64::new(0),
        });
        let config = HistorySummarizerProducerConfig {
            request_timeout: Duration::from_secs(1),
            await_timeout: Duration::from_secs(1),
            ..HistorySummarizerProducerConfig::new("/project", "opencode")
        };
        let mut producer = HistorySummarizerProducer::connect_with(config, connector.clone())
            .await
            .unwrap();

        let error = producer
            .start("session", "", "prompt", "provider/model")
            .await
            .expect_err("a replay that cannot dial does not succeed");
        assert_eq!(
            connector.reconnect_calls.load(Ordering::SeqCst),
            1,
            "the replay did attempt the dial"
        );
        assert!(
            is_outcome_unknown(&error),
            "the dial failure must not replace the ambiguous send classification: {error:?}"
        );
        assert_eq!(
            error.send_outcome(),
            Some(HistorySummarizerSendOutcome::OutcomeUnknown),
            "a consumer asking whether the request was sent must still get the ambiguous answer"
        );
    }

    /// A gated start asks its gate just before each send of the request's bytes. A gate that refuses the first send queues nothing; one that refuses the replay of a send whose outcome is unknown resends nothing and leaves the first send ambiguous.
    #[tokio::test]
    async fn a_send_gate_is_asked_before_each_send_and_a_refused_replay_resends_nothing() {
        let first = connection(1, [Ok(br#"{"run_id":"run-1"}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let (mut refused, _connector) = producer(first, None).await;
        let error = refused
            .start_with_generation_gated("session", "", "prompt", "provider/model", 64, &|| false)
            .await
            .expect_err("a refused send does not start a run");
        assert_eq!(
            error.send_outcome(),
            Some(HistorySummarizerSendOutcome::NotSent),
            "{error:?}"
        );
        assert!(state.lock().unwrap().requests.is_empty());

        let first = connection(9, [Err(cancelled_unknown())]);
        let first_state = Arc::clone(&first.state);
        let second = connection(9, [Ok(br#"{"run_id":"replayed"}"#.to_vec())]);
        let replay_state = Arc::clone(&second.state);
        let (mut replaying, connector) = producer(first, Some((second, None))).await;
        let asked = AtomicU64::new(0);
        let gate = || asked.fetch_add(1, Ordering::SeqCst) == 0;
        let error = replaying
            .start_with_generation_gated("session", "", "prompt", "provider/model", 64, &gate)
            .await
            .expect_err("a refused replay does not start a run");
        assert!(
            is_outcome_unknown(&error),
            "the first send may have reached the host: {error:?}"
        );
        assert_eq!(
            asked.load(Ordering::SeqCst),
            2,
            "once per send of the bytes"
        );
        assert_eq!(first_state.lock().unwrap().requests.len(), 1);
        assert_eq!(connector.reconnect_calls.load(Ordering::SeqCst), 1);
        assert!(
            replay_state.lock().unwrap().requests.is_empty(),
            "a refused replay resends nothing"
        );
    }

    #[tokio::test]
    async fn a_cancellation_during_route_open_abandons_it_and_closes_the_connection() {
        let cancelled = CancellationToken::new();
        let first = connection(9, [Ok(br#"{"run_id":"unreachable"}"#.to_vec())]);
        first.state.lock().unwrap().cancel_on_open_route = Some(cancelled.clone());
        let state = Arc::clone(&first.state);
        let connector = Arc::new(FakeConnector {
            initial: first,
            reconnects: Mutex::new(VecDeque::new()),
            reconnect_calls: AtomicU64::new(0),
        });
        let config = HistorySummarizerProducerConfig {
            request_timeout: Duration::from_secs(1),
            await_timeout: Duration::from_secs(1),
            cancellation: Some(cancelled),
            ..HistorySummarizerProducerConfig::new("/project", "opencode")
        };
        let mut producer = HistorySummarizerProducer::connect_with(config, connector.clone())
            .await
            .unwrap();

        let error = producer
            .start("session", "", "prompt", "provider/model")
            .await
            .expect_err("a cancelled route open does not start a run");
        assert_eq!(
            error.send_outcome(),
            Some(HistorySummarizerSendOutcome::NotSent),
            "nothing of the caller's request was queued: {error:?}"
        );
        let state = state.lock().unwrap();
        assert!(
            state.requests.is_empty(),
            "no session.send may follow an abandoned route open"
        );
        assert!(
            state.close_calls >= 1,
            "the abandoned open must be settled by closing the connection, since \
             the host may bind a route this client can never name"
        );
    }

    #[tokio::test]
    async fn close_after_a_cancelled_route_open_stays_idempotent() {
        let cancelled = CancellationToken::new();
        let first = connection(9, [Ok(br#"{"run_id":"run"}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let connector = Arc::new(FakeConnector {
            initial: first,
            reconnects: Mutex::new(VecDeque::new()),
            reconnect_calls: AtomicU64::new(0),
        });
        let config = HistorySummarizerProducerConfig {
            request_timeout: Duration::from_secs(1),
            await_timeout: Duration::from_secs(1),
            cancellation: Some(cancelled.clone()),
            ..HistorySummarizerProducerConfig::new("/project", "opencode")
        };
        let mut producer = HistorySummarizerProducer::connect_with(config, connector.clone())
            .await
            .unwrap();
        producer.bind_session("session");
        producer.ensure_command_route().await.unwrap();

        // The cancelled subscribe open ends the run's part in the connection, which retires
        // the command route the producer still holds a handle to.
        state.lock().unwrap().cancel_on_open_route = Some(cancelled);
        producer
            .ensure_subscribe_route()
            .await
            .expect_err("a cancelled route open does not yield a route");
        assert!(state.lock().unwrap().close_calls >= 1);

        producer.close_attempt().await.expect(
            "closing a route the connection already retired is idempotent, \
             not a route_not_live error",
        );
    }

    #[tokio::test]
    async fn close_releases_subscription_and_command_routes() {
        let first = connection(1, [Ok(br#"{"run_id":"run"}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer.bind_session("session");
        producer.ensure_command_route().await.unwrap();
        producer.ensure_subscribe_route().await.unwrap();
        producer.close().await.unwrap();
        let state = state.lock().unwrap();
        assert_eq!(
            state.opened_routes.iter().copied().collect::<HashSet<_>>(),
            state.closed_routes.iter().copied().collect::<HashSet<_>>()
        );
        assert_eq!(
            state.closed_routes,
            vec![
                RouteHandle {
                    channel: 2,
                    epoch: 2,
                },
                RouteHandle {
                    channel: 1,
                    epoch: 1,
                },
            ]
        );
        assert_eq!(state.close_calls, 1);
    }

    #[tokio::test]
    async fn attempt_cleanup_reopens_exact_routes_without_closing_connection() {
        let first = connection(
            1,
            [
                Ok(br#"{"run_id":"run-1"}"#.to_vec()),
                Ok(br#"{"run_id":"run-2"}"#.to_vec()),
            ],
        );
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer
            .start("session", "", "prompt-1", "provider/model-a")
            .await
            .unwrap();
        producer.ensure_subscribe_route().await.unwrap();
        producer.close_attempt().await.unwrap();
        assert_eq!(state.lock().unwrap().close_calls, 0);

        producer
            .start("session", "", "prompt-2", "provider/model-b")
            .await
            .unwrap();
        producer.ensure_subscribe_route().await.unwrap();
        producer.close().await.unwrap();

        let state = state.lock().unwrap();
        assert_eq!(state.opened_routes.len(), 4);
        assert_eq!(
            state.opened_routes.iter().copied().collect::<HashSet<_>>(),
            state.closed_routes.iter().copied().collect::<HashSet<_>>()
        );
        assert_eq!(state.close_calls, 1);
    }

    #[tokio::test]
    async fn first_route_close_failure_does_not_skip_second_route_or_client_close() {
        let first = connection(1, []);
        first
            .state
            .lock()
            .unwrap()
            .close_route_errors
            .push_back(terminal("close_failed"));
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer.bind_session("session");
        producer.ensure_command_route().await.unwrap();
        producer.ensure_subscribe_route().await.unwrap();

        assert!(producer.close().await.is_err());

        let state = state.lock().unwrap();
        assert_eq!(state.opened_routes.len(), 2);
        assert_eq!(
            state.opened_routes.iter().copied().collect::<HashSet<_>>(),
            state.closed_routes.iter().copied().collect::<HashSet<_>>()
        );
        assert_eq!(
            state.closed_routes,
            vec![
                RouteHandle {
                    channel: 2,
                    epoch: 2,
                },
                RouteHandle {
                    channel: 1,
                    epoch: 1,
                },
            ],
            "first route failure must not skip exact second route"
        );
        assert_eq!(state.close_calls, 1);
    }

    #[tokio::test]
    async fn a_failed_route_close_stays_cached_for_the_next_close_attempt() {
        let first = connection(1, []);
        first
            .state
            .lock()
            .unwrap()
            .close_route_errors
            .push_back(terminal("close_failed"));
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer.bind_session("session");
        let command = producer.ensure_command_route().await.unwrap();
        let subscribe = producer.ensure_subscribe_route().await.unwrap();

        assert!(producer.close_attempt().await.is_err());
        assert_eq!(
            state.lock().unwrap().live_routes,
            HashSet::from([subscribe]),
            "the connection keeps the failed route live"
        );

        // The failed handle is served again, so no replacement route consumes host capacity.
        assert_eq!(producer.ensure_subscribe_route().await.unwrap(), subscribe);
        assert_eq!(state.lock().unwrap().opened_routes.len(), 2);

        producer
            .close_attempt()
            .await
            .expect("the retried close succeeds once the injected failure is spent");
        let state = state.lock().unwrap();
        assert!(state.live_routes.is_empty());
        assert_eq!(
            state.closed_routes,
            vec![subscribe, command, subscribe],
            "the failed subscribe close is retried; the command close is not repeated"
        );
        assert_eq!(state.close_calls, 0);
    }

    #[tokio::test]
    async fn rebinding_the_session_closes_routes_opened_for_the_previous_session() {
        let first = connection(1, [Ok(br#"{"ok":true}"#.to_vec())]);
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer.bind_session("session-a");
        let stale = producer.ensure_command_route().await.unwrap();

        producer.purge_session("session-b").await.unwrap();

        let state = state.lock().unwrap();
        let sessions: Vec<&str> = state
            .identities
            .iter()
            .map(|i| i.session.as_str())
            .collect();
        assert_eq!(
            sessions,
            vec!["session-a", "session-b"],
            "session.delete must travel on a route whose identity names session-b"
        );
        assert_eq!(
            state.closed_routes.first(),
            Some(&stale),
            "session-a's route is closed before session-b's route opens"
        );
        assert_eq!(state.requests.len(), 1);
        let delete: Value = serde_json::from_slice(&state.requests[0]).unwrap();
        assert_eq!(delete["method"], "session.delete");
    }

    #[tokio::test]
    async fn rebinding_to_the_same_session_reuses_cached_routes() {
        let first = connection(
            1,
            [
                Ok(br#"{"run_id":"run-1"}"#.to_vec()),
                Ok(br#"{"run_id":"run-2"}"#.to_vec()),
            ],
        );
        let state = Arc::clone(&first.state);
        let (mut producer, _) = producer(first, None).await;
        producer
            .start("session", "", "prompt-1", "provider/model")
            .await
            .unwrap();
        producer
            .start("session", "", "prompt-2", "provider/model")
            .await
            .unwrap();
        assert_eq!(state.lock().unwrap().opened_routes.len(), 1);
    }

    #[test]
    fn an_error_unit_with_an_unknown_scope_is_never_classified_as_a_model_error() {
        let permanent = Some(ErrorClassification {
            class: ErrorClass::Permanent,
            retry_after_secs: None,
            scope: ErrorScope::Model,
        });
        assert_eq!(
            classification_from_object(&json!({"class": "permanent"})),
            (permanent, true)
        );
        assert_eq!(
            classification_from_object(&json!({"class": "permanent", "scope": "model"})),
            (permanent, true)
        );
        assert_eq!(
            classification_from_object(&json!({
                "class": "transient", "scope": "credential_source", "retry_after_secs": 60,
            })),
            (
                Some(ErrorClassification {
                    class: ErrorClass::Transient,
                    retry_after_secs: Some(60),
                    scope: ErrorScope::CredentialSource,
                }),
                true
            ),
            "a credential_source unit keeps its typed class, retry and scope"
        );
        for scope in [json!("bogus"), json!(7), json!(null)] {
            assert_eq!(
                classification_from_object(&json!({"class": "permanent", "scope": scope})),
                (None, true)
            );
        }
    }

    #[test]
    fn unknown_module_is_recognized_under_the_host_code_prefix() {
        let host_terminal = |code: &str| {
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::Terminal,
                code,
                "host returned a terminal error (message redacted)",
            ))
        };
        assert!(host_terminal("host.unknown_module").is_unknown_module());
        assert!(!host_terminal("host.target_unavailable").is_unknown_module());
        assert!(
            !host_terminal("unknown_module").is_unknown_module(),
            "an unprefixed code did not come from the host's route-open terminal"
        );
        assert!(host_terminal("host.idempotency_conflict").is_idempotency_conflict());
        assert!(!host_terminal("idempotency_conflict").is_idempotency_conflict());
    }

    #[test]
    fn run_state_mapping_is_closed_over_known_states() {
        for state in ["queued", "running"] {
            assert_eq!(
                classify_run_state("run", &json!({"run_id":"run", "state":state})).unwrap(),
                RunState::Active
            );
        }
        for state in ["completed", "failed", "cancelled"] {
            assert_eq!(
                classify_run_state("run", &json!({"run_id":"run", "state":state})).unwrap(),
                RunState::Terminal
            );
        }
        let paused = classify_run_state("run", &json!({"run_id":"run", "state":"paused"}))
            .expect_err("undocumented state is rejected");
        assert!(
            matches!(&paused, HistorySummarizerProducerError::Protocol(detail) if detail == "undocumented run state \"paused\""),
            "{paused:?}"
        );
        let mismatch = classify_run_state("run", &json!({"run_id":"other", "state":"missing"}))
            .expect_err("run_id mismatch is rejected");
        assert!(
            matches!(&mismatch, HistorySummarizerProducerError::Protocol(detail) if detail == "run.status answered for run Some(\"other\"), not run"),
            "{mismatch:?}"
        );
    }

    #[tokio::test]
    async fn an_attempt_that_outlives_its_budget_reports_timed_out() {
        let connection = connection(1, [Ok(br#"{"run_id":"run"}"#.to_vec())]);
        connection.state.lock().unwrap().stall_stream = true;
        let (mut producer, _) = producer(connection, None).await;
        producer.bind_session("session");

        let error = tokio::time::timeout(
            Duration::from_secs(5),
            producer.await_output_with_timeout("run", Duration::from_millis(20)),
        )
        .await
        .expect("the attempt's own bound must end the wait")
        .expect_err("a stalled subscription cannot complete");
        assert!(
            matches!(error, HistorySummarizerProducerError::TimedOut),
            "expected TimedOut, got {error:?}"
        );
    }

    /// The timer of the request and that of the wait around it have one length. Where the request's ends first, the run
    /// has met its limit all the same. An answer of the host is none, whatever its code.
    #[tokio::test]
    async fn an_attempt_whose_own_request_expires_first_reports_timed_out() {
        use HistorySummarizerSendOutcome::{NotSent, OutcomeUnknown, Terminal};
        for (outcome, code, timed_out) in [
            (OutcomeUnknown, "deadline_expired", true),
            (NotSent, "deadline_expired", true),
            (Terminal, "deadline_expired", false),
            (OutcomeUnknown, "cancelled", false),
        ] {
            let connection = connection(1, []);
            connection.state.lock().unwrap().stream_error =
                Some(HistorySummarizerProducerError::Call(
                    HistorySummarizerCallFailure::untagged(outcome, code, "request stopped"),
                ));
            let (mut producer, _) = producer(connection, None).await;
            producer.bind_session("session");
            let error = producer
                .await_output("run")
                .await
                .expect_err("the subscription ends with an error");
            assert_eq!(
                matches!(error, HistorySummarizerProducerError::TimedOut),
                timed_out,
                "{outcome:?} {code}: {error:?}"
            );
        }
    }

    /// Only the host's own terminal answer says that no model ran. The same code on a send whose end nobody knows does not.
    #[test]
    fn a_send_is_refused_for_its_credential_by_the_hosts_answer_alone() {
        use HistorySummarizerSendOutcome::{NotSent, OutcomeUnknown, Terminal};
        let code = host_runtime::model_execution::protocol::CREDENTIAL_UNAVAILABLE_CODE;
        let refused = host_terminal_for_test(code);
        assert!(refused.is_credential_refusal());
        let wrapped = attach_cleanup(refused, Err(terminal("closed")), "close");
        assert!(wrapped.is_credential_refusal(), "{wrapped:?}");
        let of_call = |outcome, code: &str| {
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                outcome,
                code,
                "no host answer",
            ))
        };
        let code_here = HistorySummarizerProducerError::CREDENTIAL_UNAVAILABLE_CODE;
        for unsent in [
            wrapped,
            host_terminal_for_test("harness_unavailable"),
            of_call(NotSent, "any"),
        ] {
            assert!(unsent.is_unsent(), "{unsent:?}");
        }
        for sent in [
            of_call(OutcomeUnknown, "host.harness_unavailable"),
            host_terminal_for_test("internal_error"),
        ] {
            assert!(!sent.is_unsent(), "{sent:?}");
        }
        for other in [
            host_terminal_for_test("harness_unavailable"),
            of_call(Terminal, code),
            of_call(OutcomeUnknown, code_here),
            of_call(NotSent, code_here),
        ] {
            assert!(!other.is_credential_refusal(), "{other:?}");
        }
    }

    #[test]
    fn error_class_wire_strings_match_pinned_contract_set() {
        assert_eq!(ErrorClass::Transient.as_wire_str(), "transient");
        assert_eq!(ErrorClass::Permanent.as_wire_str(), "permanent");
        assert_eq!(ErrorClass::AuthRequired.as_wire_str(), "auth_required");
        assert_eq!(
            ErrorClass::ContextOverflow.as_wire_str(),
            "context_overflow"
        );
        assert_eq!(
            ERROR_CLASS_WIRE_SET,
            [
                "transient",
                "permanent",
                "auth_required",
                "context_overflow"
            ]
        );
        for class in [
            ErrorClass::Transient,
            ErrorClass::Permanent,
            ErrorClass::AuthRequired,
            ErrorClass::ContextOverflow,
        ] {
            assert_eq!(ErrorClass::from_wire(class.as_wire_str()), Some(class));
        }
        assert_eq!(
            ErrorClass::from_wire("auth"),
            Some(ErrorClass::AuthRequired)
        );
        assert_eq!(ErrorClass::from_wire("unknown"), None);
    }

    #[test]
    fn error_class_wire_set_accepts_every_producer_class() {
        use host_runtime::model_execution::backend::ErrorClass as ProducerErrorClass;
        for producer_class in [
            ProducerErrorClass::Transient,
            ProducerErrorClass::Permanent,
            ProducerErrorClass::AuthRequired,
            ProducerErrorClass::ContextOverflow,
        ] {
            let wire = producer_class.as_wire_str();
            let decoded = ErrorClass::from_wire(wire).unwrap_or_else(|| {
                panic!("producer class {wire:?} must decode, not silently declassify")
            });
            assert_eq!(decoded.as_wire_str(), wire);
        }
    }

    fn stream_of(events: impl IntoIterator<Item = Value>) -> FakeStream {
        FakeStream(
            events
                .into_iter()
                .map(|event| {
                    Ok(Some(StreamItem {
                        body: serde_json::to_vec(&event).expect("event serializes"),
                        binary: false,
                    }))
                })
                .collect(),
        )
    }

    #[tokio::test]
    async fn every_error_spelling_terminates_the_drain_with_its_classification() {
        for kind in ["error", "run_error"] {
            let mut stream = stream_of([
                json!({"type": "run_started", "run_id": "r1"}),
                json!({"type": "assistant_message", "run_id": "r1", "text": "partial"}),
                json!({
                    "type": kind,
                    "run_id": "r1",
                    "error": {"message": "model is busy", "class": "transient", "retry_after_secs": 4},
                }),
            ]);

            let error = drain_subscribe(&mut stream, "r1")
                .await
                .expect_err("an error unit ends the run");
            match error {
                HistorySummarizerProducerError::RunFailed {
                    run_id,
                    detail,
                    classification,
                    class_field_present,
                } => {
                    assert_eq!(run_id, "r1");
                    assert_eq!(detail, "model is busy");
                    assert!(class_field_present);
                    assert_eq!(
                        classification,
                        Some(ErrorClassification {
                            class: ErrorClass::Transient,
                            retry_after_secs: Some(4),
                            scope: ErrorScope::Model,
                        })
                    );
                }
                other => panic!("{kind} produced {other:?} instead of RunFailed"),
            }
        }
    }

    #[tokio::test]
    async fn a_successful_drain_returns_text_and_the_length_cap() {
        let mut stream = stream_of([
            json!({"type": "run_started", "run_id": "r1"}),
            json!({"type": "assistant_message", "run_id": "r1", "text": "first "}),
            json!({"type": "assistant_message", "run_id": "r1", "text": "second", "finish_reason": "max_tokens"}),
            json!({"type": "run_finished", "run_id": "r1"}),
        ]);

        let output = drain_subscribe(&mut stream, "r1")
            .await
            .expect("terminal unit completes the run");
        assert_eq!(output.text, "first second");
        assert!(
            output.length_capped,
            "the cap travels with the text it truncated"
        );
        assert_eq!(output.model, None);
    }

    /// A producer that holds an answer to its requested model reads the id from the run's own `answering_model` unit; another run's unit names another answer.
    #[tokio::test]
    async fn a_drain_returns_the_model_the_run_names_for_its_answer() {
        let mut stream = stream_of([
            json!({"type": "run_started", "run_id": "r1"}),
            json!({"type": "answering_model", "run_id": "r0", "model": "another-run"}),
            json!({"type": "answering_model", "run_id": "r1", "model": "prov-model-1"}),
            json!({"type": "assistant_message", "run_id": "r1", "text": "answer"}),
            json!({"type": "run_finished", "run_id": "r1"}),
        ]);

        let output = drain_subscribe(&mut stream, "r1")
            .await
            .expect("terminal unit completes the run");
        assert_eq!(output.text, "answer");
        assert_eq!(output.model.as_deref(), Some("prov-model-1"));
    }
}
