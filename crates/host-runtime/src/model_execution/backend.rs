//!
//! The supervisor owns admission, identity, status, replay, and lifecycle.
//! Subprocess adapters and the deterministic test backend implement the same trait, so supervisor behavior never depends on which one runs.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use super::usage::TokenUsage;
use crate::handler::RunnerQuestion;

/// A closed enum rejects unsupported harnesses at bind instead of carrying them into a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Harness {
    OpenCode,
    Pi,
}

impl Harness {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "opencode" => Some(Self::OpenCode),
            "pi" => Some(Self::Pi),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::OpenCode => "opencode",
            Self::Pi => "pi",
        }
    }
}

/// The supervisor validates `session.send` and route identity before creating a `BackendRequest`.
#[derive(Clone)]
pub struct BackendRequest {
    pub prompt: String,
    pub system: Option<String>,
    pub provider: String,
    pub model: String,
    pub max_output_tokens: u64,
    pub harness: Harness,
    pub session: String,
    pub run_id: String,
}

impl std::fmt::Debug for BackendRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BackendRequest")
            .field("prompt_len", &self.prompt.len())
            .field("system_len", &self.system.as_ref().map(String::len))
            .field("provider_len", &self.provider.len())
            .field("model_len", &self.model.len())
            .field("max_output_tokens", &self.max_output_tokens)
            .field("harness", &self.harness)
            .field("run_id", &self.run_id)
            .finish()
    }
}

/// Provider spelling is preserved because `HistorySummarizerProducer` matches the wire string rather than a normalized finish-reason class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishReason {
    Completed,
    Length,
}

impl FinishReason {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Length => "length",
        }
    }
}

/// The producer/consumer error-class contract mirrors `ERROR_CLASS_WIRE_SET` in `daemon`'s history_summarizer producer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass {
    Transient,
    Permanent,
    AuthRequired,
    ContextOverflow,
}

impl ErrorClass {
    pub fn as_wire_str(self) -> &'static str {
        match self {
            Self::Transient => "transient",
            Self::Permanent => "permanent",
            Self::AuthRequired => "auth_required",
            Self::ContextOverflow => "context_overflow",
        }
    }
}

/// Producer policy consumes `BackendError`'s error class, retry metadata, and bounded provider diagnostics.
#[derive(Clone, PartialEq, Eq)]
pub struct BackendError {
    pub class: ErrorClass,
    /// Always host-authored, except for the id of the model Pi would have used in place of a name it does not have (`refused_model` in `pi.rs`) and for the `type` of an error event behind `OPENCODE_STREAM_ERROR_OPENING`:
    /// `BackendError::message` rides the wire into module state and caller logs, where provider output can echo prompt, memory-pool, or credential content.
    pub message: String,
    pub retry_after_secs: Option<u64>,
    /// (see `sanitized_provider_code`).
    pub provider_code: Option<String>,
}

impl std::fmt::Debug for BackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Provider output may echo prompt content, so diagnostics record only its length.
        f.debug_struct("BackendError")
            .field("class", &self.class)
            .field("message_len", &self.message.len())
            .field("retry_after_secs", &self.retry_after_secs)
            .field("provider_code", &self.provider_code)
            .finish()
    }
}

/// What a `BackendError::message` says between the harness's name and the subreason where the harness could not serve the run.
pub const HARNESS_UNAVAILABLE_DETAIL: &str = "harness_unavailable: ";

/// What a `BackendError::message` says between the harness's name and the number of seconds where the harness gave no answer within the run's time.
pub(crate) const TIMED_OUT_DETAIL: &str = " backend timed out after ";
/// What stands behind the harness's name in the message of a run that got no connection to its provider.
pub(crate) const UNREACHED_DETAIL: &str = " could not reach the provider";
/// What a `BackendError::message` says between the harness's name and the exit status where that status is all that the run left.
pub(crate) const EXIT_STATUS_DETAIL: &str = " backend exited with status ";

/// `BackendError::message` of an OpenCode run whose model provider rejected the request; a status code, when known, follows as ` (status N)`, and [`BEFORE_EXIT_1`] behind it.
pub(crate) const OPENCODE_PROVIDER_ERROR_MESSAGE: &str = "opencode provider reported an error";
/// The same for an error that the provider sent as an event of its answer's stream and that OpenCode gives as an `UnknownError`, without a status. The event's `type` follows, then `)`, and [`BEFORE_EXIT_1`] behind it. It opens with [`OPENCODE_PROVIDER_ERROR_MESSAGE`], by which [`is_provider_answer`] finds it.
pub(crate) const OPENCODE_STREAM_ERROR_OPENING: &str =
    "opencode provider reported an error inside its answer (";
/// The end of the message where OpenCode wrote the error to its output and then exited with 1, which it does behind each error of a session.
pub(crate) const BEFORE_EXIT_1: &str = " before it exited with status 1";
/// `BackendError::message` of a Pi run whose model provider rejected the request.
pub(crate) const PI_PROVIDER_ERROR_MESSAGE: &str = "pi assistant stopped with reason \"error\"";

/// A first line of `system` with which a caller asks that the model receive the rest of the text exactly as written, without the lines a harness adds about its own process, such as the current date. A caller whose evidence carries its own times asks for this. [`plain_system`] reads it, and each adapter removes it before the text reaches a harness. The Pi adapter sends the text as written. The OpenCode adapter sends it as the agent prompt, after which OpenCode appends its environment block with the working directory and the date.
pub const PLAIN_SYSTEM_DIRECTIVE: &str = "[eidnara: send this system text as written]\n";

/// Splits `system` into whether it opens with [`PLAIN_SYSTEM_DIRECTIVE`] and the text after the directive.
pub fn plain_system(system: &str) -> (bool, &str) {
    system
        .strip_prefix(PLAIN_SYSTEM_DIRECTIVE)
        .map_or((false, system), |rest| (true, rest))
}

/// `BackendError::message` of a Pi run whose provider completed the response under a stop outside end, length, and tool use, such as a content filter, and so returned no answer.
pub const PI_PROVIDER_STOP_MESSAGE: &str = "pi provider ended the response without an answer";
/// The same where the provider named the stop by a word that is known for its content filter.
pub const PI_CONTENT_FILTER_MESSAGE: &str = "pi provider's content filter ended the response";
/// The same of an OpenCode run, which exits with 1 behind it; `BEFORE_EXIT_1` follows then.
pub const OPENCODE_CONTENT_FILTER_MESSAGE: &str =
    "opencode provider's content filter ended the response";

/// What stands behind the harness's name in the message of a [`content_doubt`].
const CONTENT_DOUBT_DETAIL: &str =
    " provider reported an error that can be about the request's content";

/// Whether a `BackendError::message` is of a provider's error that can be about the request's content. Nobody knows that it is, so it is no stop by a content filter. But a review does not send the request again, and the history summarizer asks no further model in that firing. A part of a history that is shorter than the summarizer's halved budget goes out whole again.
pub fn is_content_doubt(message: &str) -> bool {
    message.contains(CONTENT_DOUBT_DETAIL)
}

/// The end of a run on such an error.
pub(crate) fn content_doubt(harness: Harness) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: format!("{}{CONTENT_DOUBT_DETAIL}", harness.as_str()),
        retry_after_secs: None,
        provider_code: None,
    })
}

/// Whether a run ended by a stop of the provider's or by such an error, which no other end of the same run replaces.
pub(crate) fn ends_for_content(terminal: &BackendTerminal) -> bool {
    matches!(terminal, BackendTerminal::Failed(error)
        if is_provider_stop(&error.message) || is_content_doubt(&error.message))
}

/// Whether a `BackendError::message` says the provider itself ended the response without an answer. The same request meets the same stop again, so a caller with a bounded number of requests settles on the first one. Pi 0.80.2 writes one text for every stop of a completed response outside end, length, tool use, and an Anthropic refusal, so this is also true of the few such stops a second request can pass.
pub fn is_provider_stop(message: &str) -> bool {
    message
        .strip_prefix(PI_PROVIDER_STOP_MESSAGE)
        .is_some_and(ends_or_reports_cleanup)
        || is_content_filter(message)
}

/// Whether a `BackendError::message` says that the provider's content filter ended the response.
pub fn is_content_filter(message: &str) -> bool {
    [PI_CONTENT_FILTER_MESSAGE, OPENCODE_CONTENT_FILTER_MESSAGE]
        .into_iter()
        .filter_map(|fixed| message.strip_prefix(fixed))
        .any(|rest| ends_or_reports_cleanup(rest.strip_prefix(BEFORE_EXIT_1).unwrap_or(rest)))
}

/// The opening of the `BackendError::message` of a run that named a model Pi does not have. The payload hook ends such a run ahead of its first request.
pub const PI_NO_MODEL_MESSAGE: &str = "pi has no model ";

/// Whether `rest`, the text after a fixed message, is empty or the `; additionally ...` decoration `merge_cleanup` and `merge_record_retained` append. The decoration reports host cleanup, so the fixed message before it still names the run's failure.
fn ends_or_reports_cleanup(rest: &str) -> bool {
    rest.is_empty() || rest.starts_with("; additionally ")
}

/// Whether a `BackendError::message` says that the model provider answered the call with an error or a stop. `ErrorClass::Permanent` also covers what the host or the harness lost by itself, such as a killed child, output that does not parse, or a connection that never stood, where no provider spoke. A child's exit status alone does not tell the two apart, so it is no answer.
pub fn is_provider_answer(message: &str) -> bool {
    if is_content_doubt(message) {
        return true;
    }
    [
        OPENCODE_PROVIDER_ERROR_MESSAGE,
        PI_PROVIDER_ERROR_MESSAGE,
        PI_PROVIDER_STOP_MESSAGE,
        PI_CONTENT_FILTER_MESSAGE,
        OPENCODE_CONTENT_FILTER_MESSAGE,
    ]
    .into_iter()
    .filter_map(|fixed| message.strip_prefix(fixed))
    .any(|rest| {
        let behind_the_status = rest
            .strip_prefix(" (status ")
            .or_else(|| message.strip_prefix(OPENCODE_STREAM_ERROR_OPENING))
            .and_then(|rest| rest.split_once(')'))
            .map_or(rest, |(_, rest)| rest);
        ends_or_reports_cleanup(
            behind_the_status
                .strip_prefix(BEFORE_EXIT_1)
                .unwrap_or(behind_the_status),
        )
    })
}

/// Whether the `BackendError::message` of an `ErrorClass::Transient` failure says that the provider had no answer for now: it answered with such an error, the run's time ended, or the harness exited and its stderr gave the class. The class also covers what the host lost by itself, such as a full spawn queue, an exit status that nobody could read, or an answer whose cleanup failed.
pub fn is_provider_unavailable(message: &str) -> bool {
    is_provider_answer(message)
        || is_run_timeout(message)
        || behind_harness_name(message).any(|rest| rest.starts_with(EXIT_STATUS_DETAIL))
}

/// Whether a `BackendError::message` is of an error event of a provider's stream. The event has no status, so `ErrorClass::Permanent` says only that its text names no other class, and not that the provider refused the call for good.
pub fn is_stream_error(message: &str) -> bool {
    message.starts_with(OPENCODE_STREAM_ERROR_OPENING)
}

/// Whether a `BackendError::message` says that no connection to the provider came to stand, as on a computer without a network. Nobody spoke, so it is no answer, and the call cost nothing.
pub fn is_provider_unreached(message: &str) -> bool {
    behind_harness_name(message).any(|rest| {
        rest.strip_prefix(UNREACHED_DETAIL)
            .map(|rest| rest.strip_prefix(BEFORE_EXIT_1).unwrap_or(rest))
            .is_some_and(ends_or_reports_cleanup)
    })
}

/// Whether a `BackendError::message` says that the run was ended by its time limit.
pub fn is_run_timeout(message: &str) -> bool {
    behind_harness_name(message).any(|rest| rest.starts_with(TIMED_OUT_DETAIL))
}

fn behind_harness_name(message: &str) -> impl Iterator<Item = &str> {
    [Harness::OpenCode, Harness::Pi]
        .into_iter()
        .filter_map(move |harness| message.strip_prefix(harness.as_str()))
}

/// Whether a `BackendError::message` names a failure the model provider reported about the request's content, as opposed to one the host raised while preparing, launching, or supervising the harness, or one about the configuration.
/// `ErrorClass::Permanent` covers all of these; a caller that reacts to the request's content needs the distinction, because a host or configuration failure recurs for any request until the environment changes.
/// Only an OpenCode terminal carrying a status from `CONTENT_REJECTION_STATUSES` qualifies. A Pi `"error"` stop drops the provider's text, and an OpenCode terminal without a status keeps only a text classification whose default is `Permanent`, and at the most the `type` of an error event, so neither separates a content refusal from an unknown model or an exhausted account.
/// A message that names exit status 1 behind the error does not qualify. The pinned OpenCode ends every such run with that status, and a provider answers with 400 to an empty account or an unknown model identifier as well, so counting it would let a lasting fault of the configuration publish placeholders over history.
pub fn is_provider_reported_failure(message: &str) -> bool {
    message
        .strip_prefix(OPENCODE_PROVIDER_ERROR_MESSAGE)
        .and_then(|rest| rest.strip_prefix(" (status "))
        .and_then(|rest| rest.split_once(')'))
        .is_some_and(|(status, rest)| {
            CONTENT_REJECTION_STATUSES.contains(&status) && ends_or_reports_cleanup(rest)
        })
}

/// Provider statuses that reject the request as sent: bad request, payload too large, unprocessable content.
const CONTENT_REJECTION_STATUSES: [&str; 3] = ["400", "413", "422"];

/// Every backend run resolves to exactly one terminal classification.
#[derive(Debug, Clone, PartialEq)]
pub enum BackendTerminal {
    Completed {
        finish_reason: FinishReason,
    },
    Failed(BackendError),
    /// Cancellation may leave descendants executing a billable request.
    /// Cancel and delete commit `BackendTerminal::Failed` when descendants may still be executing a billable request.
    /// `delete` must report failure rather than claim that the backend stopped.
    FailedUnresolved(BackendError),
    /// The selected credential source failed before any model child was dispatched, so the
    /// run had no model effect. The error unit carries `scope: credential_source`, and its
    /// message also reports any setup cleanup residue.
    SourceFailed(BackendError),
}

/// Assistant text is the only payload producers consume.
/// `finish_reason` carries a step-level length cap without becoming the run terminal.
#[derive(Debug, Clone, PartialEq)]
pub enum BackendEvent {
    HarnessDispatch {
        harness: Harness,
    },
    /// The model id the harness's deciding assistant message reports, so a producer can hold the answer to the model its request named.
    AnsweringModel {
        model: String,
    },
    /// The deciding answer's reported tally, independent of its replay-charged text.
    ReportedUsage(TokenUsage),
    /// A fallback is starting. Its report must not inherit the earlier attempt's tally.
    AttemptReplaced,
    AssistantText {
        text: String,
        finish_reason: Option<FinishReason>,
    },
}

/// `Closed` rejects further events after a terminal commits, replay overflows, or cancellation.
/// Cancellation tells the backend to stop producing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkStatus {
    Accepted,
    Closed,
}

/// Runs one nonblocking release step and records its success under the run's first-terminal lock.
pub(super) type ChildRelease = Arc<dyn Fn(&mut dyn FnMut() -> bool) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct EventSink {
    deliver: Arc<dyn Fn(BackendEvent) -> SinkStatus + Send + Sync>,
    child_release: Option<ChildRelease>,
}

impl EventSink {
    pub fn new(deliver: Arc<dyn Fn(BackendEvent) -> SinkStatus + Send + Sync>) -> Self {
        Self {
            deliver,
            child_release: None,
        }
    }

    pub(super) fn with_child_release(mut self, release: ChildRelease) -> Self {
        self.child_release = Some(release);
        self
    }

    pub(super) fn child_release(&self) -> Option<ChildRelease> {
        self.child_release.clone()
    }

    /// Marks the dispatch boundary for an in-process backend. If false, the run has ended;
    /// the backend must not dispatch the model work.
    pub fn mark_dispatched(&self) -> bool {
        self.child_release
            .as_ref()
            .is_none_or(|release| release(&mut || true))
    }

    pub fn emit(&self, event: BackendEvent) -> SinkStatus {
        (self.deliver)(event)
    }
}

impl std::fmt::Debug for EventSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EventSink")
    }
}

pub type BackendFuture = Pin<Box<dyn Future<Output = BackendTerminal> + Send + 'static>>;

///
/// Backends emit zero or more events through `events` and observe `cancel`.
/// An in-process backend marks its dispatch with `EventSink::mark_dispatched`, not a wire event.
/// After cancellation, control operations wait for this future to resolve.
/// The supervisor discards terminals returned after cancellation.
/// first-terminal-wins arbitration.
pub trait LlmExecutionBackend: Send + Sync + 'static {
    fn execute(
        &self,
        request: BackendRequest,
        events: EventSink,
        cancel: CancellationToken,
    ) -> BackendFuture;

    /// `unavailable_reason` returns the `harness_unavailable` subreason that every run on `harness` would fail with without executing anything.
    ///
    /// Hosts must report descriptor and closure reasons before credential reasons.
    /// When the descriptor is unavailable, report its reason before credential reasons so users receive `restart_with_supported_harness`.
    fn unavailable_reason(&self, _harness: Harness) -> Option<&'static str> {
        None
    }

    /// What the health of the host says of `harness`, which is asked twice a minute for as long as the host runs, and
    /// more often while it starts. A backend whose [`Self::unavailable_reason`] reads the whole closure answers `None`
    /// here from what it knows, and asks that question only where it can no longer say so. No call rests on this
    /// answer: each one asks the whole question ahead of its run.
    fn standing_reason(&self, harness: Harness) -> Option<&'static str> {
        self.unavailable_reason(harness)
    }

    /// The question for the `harness_unavailable` subreason of a host that has no runner for `harness` at this moment.
    /// `None` where it has one, whatever [`Self::unavailable_reason`] would find out about that. This is asked for each
    /// route on a worker, so it reads no file. The question may read a small one, but opens and hashes no closure, and it
    /// owns nothing of the backend ([`RunnerQuestion`]).
    fn missing_runner(&self, _harness: Harness) -> Option<RunnerQuestion> {
        None
    }

    /// The edit classes this host build can construct and account for on `harness`; the only authorization truth for suppression, replacement, and cross-step reuse.
    ///
    /// The default is closed. `unavailable_reason` defaults the other way, because `None` there means "available"; a backend that overrides nothing here offers no edit class, and consumer capability strings never widen this answer.
    fn context_capabilities(&self, _harness: Harness) -> ContextCapabilities {
        ContextCapabilities::NONE
    }

    /// The edit classes of a harness that this backend took in while the host ran, `None` for any other: one that is still
    /// missing, and one that the host had from its start, whatever its classes are. This is asked where a route binds, so
    /// it reads no file.
    fn taken_in_capabilities(&self, _harness: Harness) -> Option<ContextCapabilities> {
        None
    }
}

/// The gated edit classes. Append is not a class: every harness accepts an appended block, so it is never gated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditClass {
    Suppression,
    Replacement,
    CrossStepReuse,
}

impl EditClass {
    pub fn code(self) -> &'static str {
        match self {
            Self::Suppression => "suppression",
            Self::Replacement => "replacement",
            Self::CrossStepReuse => "cross_step_reuse",
        }
    }
}

/// Host-authored static data: which edit classes a harness adapter can construct and account for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ContextCapabilities {
    pub suppression: bool,
    pub replacement: bool,
    pub cross_step_reuse: bool,
}

impl ContextCapabilities {
    pub const NONE: Self = Self {
        suppression: false,
        replacement: false,
        cross_step_reuse: false,
    };

    pub fn allows(self, class: EditClass) -> bool {
        match class {
            EditClass::Suppression => self.suppression,
            EditClass::Replacement => self.replacement,
            EditClass::CrossStepReuse => self.cross_step_reuse,
        }
    }
}

/// OpenCode: whole-message suppression and replacement are the classes the recipe can construct and the accounting can bound; cross-step reuse has no defined semantics and stays off.
pub const OPENCODE_CONTEXT_CAPABILITIES: ContextCapabilities = ContextCapabilities {
    suppression: true,
    replacement: true,
    cross_step_reuse: false,
};

/// Pi registers no context hook and no revision token, so no class can be proven and the set stays empty.
pub const PI_CONTEXT_CAPABILITIES: ContextCapabilities = ContextCapabilities::NONE;

/// Routes each request to the backend for its harness. Holding one backend per harness
/// keeps the OpenCode and Pi adapters independently replaceable.
pub struct HarnessDispatchBackend {
    opencode: Arc<dyn LlmExecutionBackend>,
    pi: Arc<dyn LlmExecutionBackend>,
}

impl HarnessDispatchBackend {
    pub fn new(opencode: Arc<dyn LlmExecutionBackend>, pi: Arc<dyn LlmExecutionBackend>) -> Self {
        Self { opencode, pi }
    }
}

impl LlmExecutionBackend for HarnessDispatchBackend {
    fn execute(
        &self,
        request: BackendRequest,
        events: EventSink,
        cancel: CancellationToken,
    ) -> BackendFuture {
        let backend = match request.harness {
            Harness::OpenCode => Arc::clone(&self.opencode),
            Harness::Pi => Arc::clone(&self.pi),
        };
        backend.execute(request, events, cancel)
    }

    fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
        match harness {
            Harness::OpenCode => self.opencode.unavailable_reason(harness),
            Harness::Pi => self.pi.unavailable_reason(harness),
        }
    }

    fn standing_reason(&self, harness: Harness) -> Option<&'static str> {
        match harness {
            Harness::OpenCode => self.opencode.standing_reason(harness),
            Harness::Pi => self.pi.standing_reason(harness),
        }
    }

    fn missing_runner(&self, harness: Harness) -> Option<RunnerQuestion> {
        match harness {
            Harness::OpenCode => self.opencode.missing_runner(harness),
            Harness::Pi => self.pi.missing_runner(harness),
        }
    }

    fn context_capabilities(&self, harness: Harness) -> ContextCapabilities {
        match harness {
            Harness::OpenCode => self.opencode.context_capabilities(harness),
            Harness::Pi => self.pi.context_capabilities(harness),
        }
    }

    fn taken_in_capabilities(&self, harness: Harness) -> Option<ContextCapabilities> {
        match harness {
            Harness::OpenCode => self.opencode.taken_in_capabilities(harness),
            Harness::Pi => self.pi.taken_in_capabilities(harness),
        }
    }
}

pub(crate) fn harness_mismatch(expected: Harness, requested: Harness) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: format!(
            "backend for {} received a run bound to {}",
            expected.as_str(),
            requested.as_str()
        ),
        retry_after_secs: None,
        provider_code: None,
    })
}

pub(crate) fn dispatch_closed(harness: Harness) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: format!("{} run closed before subprocess dispatch", harness.as_str()),
        retry_after_secs: None,
        provider_code: None,
    })
}
