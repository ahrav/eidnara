//! The host route of a review request: one prepared system text and prompt sent through the History Summarizer's producer factory to the host's model execution.
//!
//! The host runs the harness's child with the deployment's own credential source, so a review reaches the model the deployment already reaches, under the credentials the harness holds, whether they are keys, a profile, or a refreshed token. The request names its `provider/model` at dispatch and the host runs exactly that pair. The answer is the run's assistant text and whether the output cap cut it. Each send runs in a session of its own that is purged when the send ends, whatever its outcome.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use host_runtime::model_execution::backend::PLAIN_SYSTEM_DIRECTIVE;
use host_runtime::model_execution::backend::is_content_doubt;
use host_runtime::model_execution::subprocess::is_connection_lost;
use memory_store::memory_reviewer_ledger::{MAX_PROVIDER_BYTES, ResponseAllowance};
use sha2::{Digest, Sha256};
use tokio::time::Instant;

use super::broker::check_json;
use super::model_request::{AssistantText, ResponseAccounting, SendError};
use super::model_response::StopReason;
use crate::HistorySummarizerProducerFactory;
use crate::history_summarizer::{HistorySummarizerProducerDriver, start_effect_proven};
use crate::history_summarizer_producer::{
    ErrorClass, HistorySummarizerProducerError, StatedAddresses,
};
use crate::model_usage::{self, AttachedCall, Call, ModelUsage, ProjectKind};

/// The credential an attempt marker names for a request the host carries: the host's own credential source, held by the host and its harness child.
pub const HOST_CREDENTIAL_ID: &str = "host-model-execution";
/// The harness whose child's transcript carries no model id.
const OPENCODE_HARNESS: &str = "opencode";
/// Every child session of a review request starts with this prefix.
pub const CHILD_SESSION_PREFIX: &str = "eidnara-memory_reviewer:";
/// The longest a request waits for its session's deletion before it returns.
const DELETION_WAIT: std::time::Duration = std::time::Duration::from_secs(2);
/// The time before an attempt's deadline at which a request stops waiting for its session's deletion, so the attempt's terminal is recorded inside the deadline.
const DELETION_MARGIN: std::time::Duration = std::time::Duration::from_secs(1);

/// One bound route's way to the model: the producer factory, the route facts a producer connects under, and the `provider/model` every request names.
pub struct HostExecution {
    factory: Arc<dyn HistorySummarizerProducerFactory>,
    project_root: PathBuf,
    harness: String,
    credential_fingerprints: BTreeMap<String, String>,
    provider_addresses: StatedAddresses,
    model_ref: String,
    identity: String,
    model_usage: Option<(Arc<ModelUsage>, String)>,
}

/// The hosted answer and its separate whole-answer validation credit.
pub(crate) struct HostAnswer {
    pub(super) text: AssistantText,
    pub(super) usage: Option<Call>,
}

impl std::fmt::Debug for HostExecution {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "HostExecution({})", self.identity)
    }
}

/// The child session of one send and the producer that can delete it. The session holds the prompt and the answer, so it is deleted when the send ends, whatever ends it. The deletion runs as a task of its own: it finishes after an attempt's deadline has passed and after a cancellation dropped the request, and the attempt's terminal never waits on it past the deadline.
struct ChildSession {
    producer: Option<Box<dyn HistorySummarizerProducerDriver + Send>>,
    session: String,
    usage: Option<AttachedCall>,
}

impl ChildSession {
    fn producer(&mut self) -> &mut (dyn HistorySummarizerProducerDriver + Send) {
        self.producer
            .as_deref_mut()
            .expect("the producer is held until the session is deleted")
    }

    /// Starts the deletion and returns its task; `None` once it has started.
    fn delete(&mut self) -> Option<tokio::task::JoinHandle<()>> {
        let mut producer = self.producer.take()?;
        let session = std::mem::take(&mut self.session);
        let usage = self.usage.take();
        let runtime = tokio::runtime::Handle::try_current().ok()?;
        Some(runtime.spawn(async move {
            let _ = producer.purge_session(&session).await;
            // Keep the receipt through the existing cleanup even if the waiting review is gone.
            drop(usage);
        }))
    }

    /// Deletes the session and waits a short while for the deletion, always ending [`DELETION_MARGIN`] before `deadline`. The attempt's terminal is recorded after this returns and the ledger takes it only before the deadline, so a slow deletion is left to its own task.
    async fn end(mut self, deadline: Instant) {
        if let Some(deletion) = self.delete() {
            let _ =
                tokio::time::timeout_at(deletion_wait_until(Instant::now(), deadline), deletion)
                    .await;
        }
    }
}

impl Drop for ChildSession {
    fn drop(&mut self) {
        self.delete();
    }
}

/// When a request stops waiting for its session's deletion: [`DELETION_WAIT`] after `now`, and no later than [`DELETION_MARGIN`] before the attempt's `deadline`.
fn deletion_wait_until(now: Instant, deadline: Instant) -> Instant {
    (now + DELETION_WAIT).min(deadline.checked_sub(DELETION_MARGIN).unwrap_or(deadline))
}

/// The waits behind the first and the second send that ended as [`SendError::Transient`]. A refusal of 13 seconds ends inside them with one of a memory review's four attempts left for its proposal.
const RESEND_WAITS: [Duration; 2] = [Duration::from_secs(5), Duration::from_secs(10)];

/// How long to wait before the next send, behind a send that ended as [`SendError::Transient`] and `refusals` such sends ahead of it, with `left` of the refused send's deadline to go. `None` past the last of [`RESEND_WAITS`] and where the wait would not end inside that deadline.
pub(super) fn resend_wait(refusals: usize, left: Duration) -> Option<Duration> {
    let wait = *RESEND_WAITS.get(refusals)?;
    (wait < left).then_some(wait)
}

/// The waits that a test's task asked for.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct Waits {
    /// Each wait at its production length, in order.
    pub(crate) asked: std::sync::Mutex<Vec<Duration>>,
    pub(crate) begun: tokio::sync::Notify,
    /// Whether a wait does not end by itself.
    pub(crate) endless: bool,
    /// How far each wait moves the clock that this task's reviews read.
    pub(crate) steps_ms: i64,
    pub(crate) moved_ms: std::sync::atomic::AtomicI64,
}

#[cfg(test)]
tokio::task_local! {
    pub(crate) static WAITS: Arc<Waits>;
}

/// Waits before a review's next send: a hundredth of the time in this crate's other tests.
pub(super) fn pause(wait: Duration) -> tokio::time::Sleep {
    #[cfg(test)]
    let endless = WAITS.try_with(|waits| {
        waits.asked.lock().unwrap().push(wait);
        waits.begun.notify_one();
        waits.moved_ms.fetch_add(waits.steps_ms, Ordering::SeqCst);
        waits.endless
    });
    #[cfg(test)]
    let wait = match endless {
        Ok(true) => Duration::from_secs(86_400),
        _ => wait / 100,
    };
    tokio::time::sleep(wait)
}

/// The wall clock as a review reads it. A test's waits move it for their own task, so that the tests beside it keep theirs.
pub(super) fn now_ms() -> i64 {
    #[cfg(test)]
    if let Ok(moved) = WAITS.try_with(|waits| waits.moved_ms.load(Ordering::SeqCst)) {
        return crate::now_ms() + moved;
    }
    crate::now_ms()
}

/// A failed host request. A request that the host refuses ahead of a run, for the session's credential or address or for the harness, was not sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostFailure {
    pub error: SendError,
    /// Whether the request left the daemon for a run, which bounds a caller's attempts.
    pub sent: bool,
    /// Whether a model can have seen the request: it was sent, and nothing that the host said of it rules a model out.
    pub reached: bool,
}

impl HostExecution {
    /// The host route for `model_ref`, a canonical `provider/model`, under `harness`. [`SendError::Endpoint`] names a model reference outside that form or an identity longer than the attempt ledger's provider bound.
    pub fn new(
        factory: Arc<dyn HistorySummarizerProducerFactory>,
        project_root: PathBuf,
        harness: String,
        credential_fingerprints: BTreeMap<String, String>,
        provider_addresses: StatedAddresses,
        model_ref: String,
    ) -> Result<Self, SendError> {
        let canonical = model_ref
            .split_once('/')
            .is_some_and(|(provider, model)| !provider.is_empty() && !model.is_empty());
        let identity = format!("host-model-execution/{harness}/{model_ref}");
        if !canonical || harness.is_empty() || identity.len() > MAX_PROVIDER_BYTES {
            return Err(SendError::Endpoint);
        }
        Ok(Self {
            factory,
            project_root,
            harness,
            credential_fingerprints,
            provider_addresses,
            model_ref,
            identity,
            model_usage: None,
        })
    }

    pub(crate) fn with_model_usage(
        mut self,
        usage: Option<&Arc<ModelUsage>>,
        project: &str,
    ) -> Self {
        self.model_usage = usage.map(|usage| (Arc::clone(usage), project.to_owned()));
        self
    }

    /// The provider identity an attempt marker and an approval record: the host route, the harness whose child runs the request, and the `provider/model` it names.
    pub fn identity(&self) -> &str {
        &self.identity
    }

    /// The `provider/model` every request of this route names.
    pub fn model_ref(&self) -> &str {
        &self.model_ref
    }

    /// The model an answer must name for its text to be released, in any spelling that `is_requested_model` takes: the `model` of the route's `provider/model`.
    pub fn expected_model(&self) -> &str {
        self.model_ref
            .split_once('/')
            .map_or(self.model_ref.as_str(), |(_, model)| model)
    }

    /// Whether an answer that reports `reported` came from the model the route names. An OpenCode child's transcript carries no model id; there the dispatch, which names the pair, is the binding. On every other harness an answer without a model id is held.
    pub fn answered_by_requested(&self, reported: Option<&str>) -> bool {
        match reported {
            Some(model) => is_requested_model(self.expected_model(), model),
            None => self.harness == OPENCODE_HARNESS,
        }
    }

    /// The child session of one attempt: a digest of the job, its receipt generation, and the attempt index, so each attempt runs in a session of its own.
    pub fn child_session(job: &str, generation: u64, attempt_index: u32) -> String {
        let mut hasher = Sha256::new();
        hasher.update(job.as_bytes());
        hasher.update([0]);
        hasher.update(generation.to_le_bytes());
        hasher.update([0]);
        hasher.update(attempt_index.to_le_bytes());
        let digest = format!("{:x}", hasher.finalize());
        format!("{CHILD_SESSION_PREFIX}{}", &digest[..16])
    }

    /// Runs one request to its text. The wait ends at `deadline`; the text is charged against `allowance` and passes the render check of a JSON text ([`check_json`]) before it is released, and `accounting` records what was read whatever the outcome. An answer from another model than the route names returns at once with empty text and the reported model, whatever its body, so the caller's model check closes review.
    pub(crate) async fn complete(
        &self,
        session: &str,
        (system, prompt): (&str, &str),
        max_tokens: u32,
        deadline: Instant,
        allowance: ResponseAllowance,
        accounting: &mut ResponseAccounting,
    ) -> Result<HostAnswer, HostFailure> {
        self.complete_gated(
            session,
            (system, prompt),
            max_tokens,
            deadline,
            allowance,
            accounting,
            &|| true,
        )
        .await
    }

    /// [`Self::complete_gated`], sent again behind a run that ended as [`SendError::Transient`], inside the same `deadline` and at most twice ([`resend_wait`]). For a request that has no attempt marker: a marker stands for one send. A further send carries the same bytes in a session of its own, named by the count of sends ahead of it. A request that fails behind a refused send was sent, also where its last send was not, and a model can have seen it where one can have seen any of its sends.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn complete_resending(
        &self,
        session: &str,
        text: (&str, &str),
        max_tokens: u32,
        deadline: Instant,
        allowance: ResponseAllowance,
        accounting: &mut ResponseAccounting,
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<HostAnswer, HostFailure> {
        let (mut refusals, mut seen) = (0, false);
        loop {
            let named = match refusals {
                0 => session.to_owned(),
                _ => format!("{session}-{refusals}"),
            };
            let answered = self
                .complete_gated(
                    &named, text, max_tokens, deadline, allowance, accounting, gate,
                )
                .await;
            let Err(failure) = answered else {
                return answered;
            };
            seen |= failure.reached;
            let left = deadline.saturating_duration_since(Instant::now());
            let transient = failure.error == SendError::Transient;
            let Some(wait) = resend_wait(refusals, left).filter(|_| transient) else {
                return Err(HostFailure {
                    sent: failure.sent || refusals > 0,
                    reached: seen,
                    ..failure
                });
            };
            refusals += 1;
            pause(wait).await;
        }
    }

    /// [`Self::complete`], with `gate` asked just before each send of the request's bytes, once the producer's command route is open: before the first send, and again before the replay the producer makes of a send whose outcome is unknown. A gate that refuses the first send sends nothing and returns an unsent [`SendError::EgressCheck`]; a gate that answers past `deadline` sends nothing and returns an unsent [`SendError::Deadline`]. A refused replay resends nothing, and the request fails as sent, since the first send may have reached the host. A send that the host refuses ahead of a run is an unsent [`SendError::NotReady`], and so is a start whose route the host does not open; one whose route is still to open at `deadline` is an unsent [`SendError::Deadline`].
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn complete_gated(
        &self,
        session: &str,
        (system, prompt): (&str, &str),
        max_tokens: u32,
        deadline: Instant,
        allowance: ResponseAllowance,
        accounting: &mut ResponseAccounting,
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<HostAnswer, HostFailure> {
        let unsent = |error| HostFailure {
            error,
            sent: false,
            reached: false,
        };
        let remaining = || deadline.saturating_duration_since(Instant::now());
        if remaining().is_zero() {
            return Err(unsent(SendError::Deadline));
        }
        let connect = self.factory.connect(
            &self.project_root,
            &self.harness,
            &self.credential_fingerprints,
            &self.provider_addresses,
        );
        let mut child = match tokio::time::timeout(remaining(), connect).await {
            Ok(Ok(producer)) => ChildSession {
                producer: Some(producer),
                session: session.to_string(),
                usage: None,
            },
            Ok(Err(_)) => return Err(unsent(SendError::Connect)),
            Err(_) => return Err(unsent(SendError::Deadline)),
        };
        // A review's references carry their own times, and the labels state them; the harness's line about today's date would sit beside them as a second clock. The directive asks the harness for the system text as written.
        let system = if system.is_empty() {
            String::new()
        } else {
            format!("{PLAIN_SYSTEM_DIRECTIVE}{system}")
        };
        // Why a send was held back: the caller's gate refused it, or the gate answered past the deadline, which leaves no time to send in.
        let (refused, late) = (AtomicBool::new(false), AtomicBool::new(false));
        let sends = AtomicUsize::new(0);
        let send_gate = || {
            if !gate() {
                refused.store(true, Ordering::Relaxed);
                return false;
            }
            if remaining().is_zero() {
                late.store(true, Ordering::Relaxed);
                return false;
            }
            sends.fetch_add(1, Ordering::Relaxed);
            true
        };
        let pending = self.model_usage.as_ref().and_then(|(usage, project)| {
            let sent = system.len().saturating_add(prompt.len()) as u64;
            usage.prepare_project_sized(project, ProjectKind::Review, sent)
        });
        let started = tokio::time::timeout(
            remaining(),
            child.producer().start_with_generation_gated(
                session,
                &system,
                prompt,
                &self.model_ref,
                max_tokens,
                &send_gate,
            ),
        )
        .await;
        let handle = match started {
            Ok(Ok(handle)) => handle,
            Ok(Err(error)) => {
                let sends = sends.load(Ordering::Relaxed);
                let sent = sends > 0 && !error.is_unsent();
                // No send went out where the route did not open. A refusal of a repeated send says nothing of the first, and the host can cancel its answer to a send whose run it has begun.
                let proven = start_effect_proven(&error) && error.code() != Some("host.cancelled");
                let reached = sent && (sends > 1 || !proven);
                child.end(deadline).await;
                return Err(HostFailure {
                    error: if sent {
                        SendError::Transport
                    } else if refused.load(Ordering::Relaxed) {
                        SendError::EgressCheck
                    } else if late.load(Ordering::Relaxed) {
                        SendError::Deadline
                    } else {
                        SendError::NotReady
                    },
                    sent,
                    reached,
                });
            }
            Err(_) => {
                let sent = sends.load(Ordering::Relaxed) > 0;
                child.end(deadline).await;
                return Err(HostFailure {
                    error: SendError::Deadline,
                    sent,
                    reached: sent,
                });
            }
        };
        let attached = model_usage::attach(pending, || {
            child.producer().claim_usage_receipt(&handle.run_id)
        });
        child.usage = attached;
        let output = child
            .producer()
            .await_output_with_timeout(&handle.run_id, remaining())
            .await;
        let usage = child.usage.as_mut().and_then(AttachedCall::settle);
        child.end(deadline).await;
        let sent = |error| HostFailure {
            error,
            sent: true,
            reached: true,
        };
        // The provider ended the response itself without an answer, as a content filter does. The same request meets the same stop again, so the attempt reads as the model declining, which settles the review on this request.
        if let Err(HistorySummarizerProducerError::RunFailed { detail, .. }) = &output
            && host_runtime::model_execution::backend::is_provider_stop(detail)
        {
            return Ok(HostAnswer {
                text: AssistantText {
                    text: String::new(),
                    stop_reason: Some(StopReason::Refusal),
                    model: None,
                    accounting: *accounting,
                },
                usage,
            });
        }
        let output = output.map_err(|error| {
            let class = error.classification().map(|classified| classified.class);
            let reached = !error.ran_no_model();
            let failure = sent(match error {
                HistorySummarizerProducerError::TimedOut => SendError::Deadline,
                HistorySummarizerProducerError::RunFailed { detail, .. }
                    if is_content_doubt(&detail) =>
                {
                    SendError::ContentDoubt
                }
                _ if class == Some(ErrorClass::AuthRequired) => SendError::AuthRequired,
                HistorySummarizerProducerError::RunFailed { detail, .. }
                    if is_connection_lost(&detail) =>
                {
                    SendError::Transient
                }
                _ if class == Some(ErrorClass::Transient) => SendError::Transient,
                _ => SendError::Transport,
            });
            HostFailure { reached, ..failure }
        })?;
        let bytes = output.text.len();
        // An answer from another model is told to the caller before its body is judged, with none of the body released, so the caller's model check closes review whatever the body holds.
        if !self.answered_by_requested(output.model.as_deref()) {
            let charged = |limit: u64| bytes.min(usize::try_from(limit).unwrap_or(usize::MAX));
            accounting.transport_bytes = charged(allowance.raw_response_bytes);
            accounting.decoded_text_bytes = charged(allowance.decoded_text_bytes);
            return Ok(HostAnswer {
                text: AssistantText {
                    text: String::new(),
                    stop_reason: Some(StopReason::EndTurn),
                    model: output.model,
                    accounting: *accounting,
                },
                usage,
            });
        }
        let over = |limit: u64| u64::try_from(bytes).unwrap_or(u64::MAX) > limit;
        if over(allowance.raw_response_bytes) || over(allowance.decoded_text_bytes) {
            // A response past the job's remainder spends the whole remainder, as the direct sender's collector records it.
            accounting.transport_bytes =
                usize::try_from(allowance.raw_response_bytes).unwrap_or(usize::MAX);
            accounting.decoded_text_bytes =
                usize::try_from(allowance.decoded_text_bytes).unwrap_or(usize::MAX);
            return Err(sent(SendError::ResponseTooLarge));
        }
        accounting.transport_bytes = bytes;
        accounting.decoded_text_bytes = bytes;
        // An answer the output cap cut before any visible text is a cut answer, which the caller reads by its stop reason. Any other empty answer is a failed request.
        if output.text.trim().is_empty() && !output.length_capped {
            return Err(sent(SendError::Transport));
        }
        check_json(&output.text).map_err(|_| sent(SendError::EgressCheck))?;
        Ok(HostAnswer {
            text: AssistantText {
                text: output.text,
                stop_reason: Some(if output.length_capped {
                    StopReason::MaxTokens
                } else {
                    StopReason::EndTurn
                }),
                model: output.model,
                accounting: *accounting,
            },
            usage,
        })
    }
}

/// Whether an answer under the model id `reported` is one of the model `requested`. A provider can put a region and a vendor ahead of a model's name, and a date and a version behind it: `claude-haiku-4-5` is `us.anthropic.claude-haiku-4-5-20251001-v1:0` on Bedrock. Two ids name one model where the names between these parts are the same to the letter, and each part that both ids carry is the same too. The region alone may differ: it says where a model runs, not which one it is. Pi takes a name in capital letters as well, and one with a thinking level behind it (`claude-haiku-4-5:high`), and answers under the id alone.
pub(crate) fn is_requested_model(requested: &str, reported: &str) -> bool {
    let reported = reported.to_ascii_lowercase();
    let without_level = requested
        .rsplit_once(':')
        .filter(|(_, level)| THINKING_LEVELS.contains(level))
        .map(|(name, _)| name);
    // Pi looks for the whole name first, too.
    [Some(requested), without_level]
        .into_iter()
        .flatten()
        .any(|requested| {
            let requested = requested.to_ascii_lowercase();
            ModelName::read(&requested).agrees_with(&ModelName::read(&reported))
        })
}

/// What Pi takes behind the colon of a model's name for the level of its thinking.
const THINKING_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// A model id, in small letters, in its parts.
struct ModelName<'a> {
    vendor: Option<&'a str>,
    name: &'a str,
    /// `20251001`, also where the id writes `2025-10-01`.
    date: Option<u32>,
    /// The two numbers of `-v1:0`. `gpt-oss-120b-1:0` has no `v`; behind a digit such a number belongs to the name, as `claude-fable-5-1` is another model than `claude-fable-5`. Without the second number only `-v1` is a version: any other `-v2` belongs to a name.
    version: Option<u32>,
    revision: Option<u32>,
}

impl<'a> ModelName<'a> {
    fn read(id: &'a str) -> Self {
        let (mut name, mut vendor) = (id, None);
        // A region and a vendor hold no digit, and each name that has a point of its own holds one ahead of it, as `gpt-5.4` does.
        for _ in 0..2 {
            let Some((ahead, behind)) = name.split_once('.') else {
                break;
            };
            let is_word = |byte: u8| byte.is_ascii_lowercase() || byte == b'-';
            if ahead.is_empty() || !ahead.bytes().all(is_word) {
                break;
            }
            (vendor, name) = (Some(ahead), behind);
        }
        let (mut version, mut revision) = (None, None);
        if let Some((ahead, behind)) = name.rsplit_once('-') {
            if let Some((first, second)) = behind.split_once(':') {
                let marked = first.strip_prefix('v');
                let is_version =
                    marked.is_some() || !ahead.ends_with(|last: char| last.is_ascii_digit());
                if let Some(first) = number(marked.unwrap_or(first)).filter(|_| is_version)
                    && let Some(second) = number(second)
                {
                    (name, version, revision) = (ahead, Some(first), Some(second));
                }
            } else if behind == "v1" {
                (name, version) = (ahead, Some(1));
            }
        }
        let mut date = None;
        for length in ["-20251001".len(), "-2025-10-01".len()] {
            let split = name.len().checked_sub(length);
            if let Some((ahead, behind)) = split.and_then(|at| name.split_at_checked(at))
                && let Some(found) = behind.strip_prefix('-').and_then(date_number)
            {
                (name, date) = (ahead, Some(found));
                break;
            }
        }
        Self {
            vendor,
            name,
            date,
            version,
            revision,
        }
    }

    /// Whether the names are the same and no part that both carry differs.
    fn agrees_with(&self, other: &Self) -> bool {
        fn agree<Part: PartialEq>(one: Option<Part>, other: Option<Part>) -> bool {
            one.zip(other).is_none_or(|(one, other)| one == other)
        }
        self.name == other.name
            && agree(self.vendor, other.vendor)
            && agree(self.date, other.date)
            && agree(self.version, other.version)
            && agree(self.revision, other.revision)
    }
}

/// The date of `20251001` or `2025-10-01` as one number of eight digits.
fn date_number(text: &str) -> Option<u32> {
    let parts: Vec<&str> = text.split('-').collect();
    match parts.as_slice() {
        [day] if day.len() == 8 => number(day),
        [year, month, day] if (year.len(), month.len(), day.len()) == (4, 2, 2) => {
            number(&parts.concat())
        }
        _ => None,
    }
}

fn number(text: &str) -> Option<u32> {
    let is_digits = text.bytes().all(|byte| byte.is_ascii_digit());
    text.parse().ok().filter(|_| is_digits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The waits are five and ten seconds, none stands behind a third refusal, and none leaves the next send no time.
    #[test]
    fn no_wait_passes_the_deadline_and_none_stands_behind_a_third_refusal() {
        let seconds = Duration::from_secs;
        let millisecond = Duration::from_millis(1);
        for (refusals, left, wait) in [
            (0, seconds(90), Some(seconds(5))),
            (1, seconds(85), Some(seconds(10))),
            (2, seconds(75), None),
            (0, seconds(5) + millisecond, Some(seconds(5))),
            (0, seconds(5), None),
            (1, seconds(10), None),
        ] {
            assert_eq!(resend_wait(refusals, left), wait, "{refusals} {left:?}");
        }
    }

    /// Pairs of ids that name one model, and pairs that do not, whichever of the two was asked for.
    #[test]
    fn two_ids_name_one_model_where_no_part_of_them_disagrees() {
        const HAIKU: &str = "claude-haiku-4-5";
        for (one, other) in [
            (HAIKU, HAIKU),
            (HAIKU, "claude-haiku-4-5-20251001"),
            (HAIKU, "Claude-Haiku-4-5"),
            (HAIKU, "us.anthropic.claude-haiku-4-5-20251001-v1:0"),
            (
                "claude-haiku-4-5-20251001",
                "anthropic.claude-haiku-4-5-20251001-v1:0",
            ),
            ("claude-opus-4-6", "us.anthropic.claude-opus-4-6-v1"),
            (
                "anthropic.claude-opus-4-6-v1",
                "global.anthropic.claude-opus-4-6-v1:0",
            ),
            (
                "us.anthropic.claude-sonnet-5",
                "apac.anthropic.claude-sonnet-5",
            ),
            ("gpt-4o", "gpt-4o-2024-08-06"),
            ("gpt-4o-20240806", "gpt-4o-2024-08-06"),
            ("gpt-5.4", "us.openai.gpt-5.4"),
            ("openai.gpt-oss-120b", "us-gov.openai.gpt-oss-120b-1:0"),
            ("v3.2", "deepseek.v3.2"),
        ] {
            assert!(is_requested_model(one, other), "{one} and {other}");
            assert!(is_requested_model(other, one), "{other} and {one}");
        }
        for (one, other) in [
            ("claude-opus-4-6", "claude-opus-4-5"),
            (
                "claude-opus-4-6",
                "us.anthropic.claude-opus-4-5-20251101-v1:0",
            ),
            ("gpt-4o", "gpt-4o-mini"),
            ("gpt-5", "gpt-5.4"),
            (HAIKU, "claude-haiku-4-5-fast"),
            (HAIKU, "claude-haiku-4-5-fast-20251001"),
            ("claude-haiku-4-5-20251001", "claude-haiku-4-5-20260101"),
            ("gpt-4o-2024-08-06", "gpt-4o-2024-11-20"),
            (
                "anthropic.claude-sonnet-4-5-v1:0",
                "anthropic.claude-sonnet-4-5-v2:0",
            ),
            (
                "anthropic.claude-sonnet-4-5-v1:0",
                "anthropic.claude-sonnet-4-5-v1:1",
            ),
            ("nvidia.nemotron-nano-12b", "nvidia.nemotron-nano-12b-v2"),
            ("claude-fable-5", "anthropic.claude-fable-5-1:0"),
            ("openai.gpt-oss-20b", "google.gpt-oss-20b"),
            (HAIKU, "claude-haiku-4-5-2025100"),
            (HAIKU, "claude-haiku-4-5-202510011"),
            (HAIKU, "claude-haiku-4-520251001"),
            (HAIKU, "claude-haiku-4-5-2025-1001"),
            (HAIKU, "claude-haiku-4-5-"),
            (HAIKU, "claude-haiku-4-5-é20251001"),
            (HAIKU, ""),
        ] {
            assert!(!is_requested_model(one, other), "{one} and {other}");
            assert!(!is_requested_model(other, one), "{other} and {one}");
        }
        // A thinking level is of the name that was asked for, and no part of the id that answers.
        for (asked, answers) in [
            ("claude-haiku-4-5:high", true),
            ("us.anthropic.claude-haiku-4-5-20251001-v1:0:off", true),
            ("claude-haiku-4-5:fast", false),
            ("claude-opus-4-5:high", false),
        ] {
            assert_eq!(is_requested_model(asked, HAIKU), answers, "{asked}");
            assert!(!is_requested_model(HAIKU, asked), "{asked}");
            assert!(is_requested_model(asked, asked), "{asked}");
        }
    }

    /// A request waits a short while for its session's deletion and never into the last second before its attempt's deadline, where the ledger still takes the attempt's terminal.
    #[test]
    fn the_wait_for_a_sessions_deletion_ends_before_the_attempt_deadline() {
        let now = Instant::now();
        let seconds = std::time::Duration::from_secs;
        assert_eq!(
            deletion_wait_until(now, now + seconds(30)),
            now + DELETION_WAIT,
            "a deadline far off leaves the whole wait"
        );
        assert_eq!(
            deletion_wait_until(now, now + seconds(2)),
            now + seconds(2) - DELETION_MARGIN,
            "a near deadline ends the wait one margin before it"
        );
        assert!(deletion_wait_until(now, now + DELETION_MARGIN) <= now);
    }
}
