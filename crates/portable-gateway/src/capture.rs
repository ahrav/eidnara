//! A `capture` on the route of Bind's own workspace: each of its three forms is at most one step of the daemon's one
//! capture queue, and the daemon's word for the step is read as an outcome of the contract. The model work is the host's,
//! so no step names a model.

use portable_contract::{
    Author, CaptureForm, CaptureOutcome, CaptureRequest, LeasedWork, OfferForm, Part, ResultForm,
    WorkForm,
};
use serde::Deserialize;

use crate::Received;
use crate::find::{Budget, Clock, Met};
use crate::identity::tagged_digest;
use crate::route::{CallFailed, CaptureStep, Daemon, HandedIn};

/// The domain tag of the digest in a part's message id.
const PART_TAG: &[u8] = b"eidnara.portable.part.v1";

/// How long the daemon holds a lease, from the answer that gives it out.
pub const LEASE_MS: u64 = 180_000;

/// Answers `request`, which its binding allows, within the budget that starts at `received`. An `offer` with no part to
/// queue is `accepted`, and a `result` whose `work_id` has not the form of a lease of the daemon's is `expired`, each with
/// no call.
pub(crate) async fn capture<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    met: &Met,
    request: &CaptureRequest,
    received: Received,
) -> CaptureOutcome {
    let budget = Budget::starting(received.at, request.deadline_ms, clock, met);
    let Some(budget) = budget.filter(|budget| !budget.left().is_zero()) else {
        return CaptureOutcome::Unavailable;
    };
    let messages: Vec<HandedIn<'_>>;
    let step = match &request.form {
        CaptureForm::Offer(OfferForm { parts }) => {
            messages = (parts.iter())
                .filter_map(|part| handed_in(part, received.unix_ms))
                .collect();
            if messages.is_empty() {
                return CaptureOutcome::Accepted;
            }
            CaptureStep::HandIn(&messages)
        }
        CaptureForm::Work(WorkForm {}) => CaptureStep::Next,
        CaptureForm::Result(ResultForm { work_id, output }) => {
            if !is_lease(work_id) {
                return CaptureOutcome::Expired;
            }
            CaptureStep::Submit {
                lease: work_id,
                output,
            }
        }
    };
    let left = budget.left();
    if left.is_zero() {
        return CaptureOutcome::Unavailable;
    }
    // An answer that came is read whatever time is left: that of a `work` alone holds the name of its lease.
    let outcome = match daemon.capture(route, step, left).await {
        Ok(answer) => (serde_json::from_slice::<StepAnswer>(&answer).ok())
            .and_then(|answer| answer.outcome(step)),
        Err(CallFailed::RouteEnded | CallFailed::Unanswered) => {
            budget.lose();
            None
        }
        // `unavailable` is the contract's one word for a step that took no effect and for one that may have.
        Err(CallFailed::Answered | CallFailed::InvalidParams) => None,
    };
    outcome.unwrap_or(CaptureOutcome::Unavailable)
}

/// The message that hands `part` in: `None` for a part of `tool`, of which nothing is kept, and for one of white space
/// alone, which the daemon does not take. The id follows from the part's `id` and `by`, so a part that is handed in again
/// is the same message to the queue, and it is never of the form by which the daemon knows a fragment of a message.
fn handed_in(part: &Part, created_at_ms: u64) -> Option<HandedIn<'_>> {
    let role = match part.by {
        Author::User => "user",
        Author::Assistant => "assistant",
        Author::Tool => return None,
    };
    (!part.text.trim().is_empty()).then(|| HandedIn {
        id: format!("part-{}", tagged_digest(PART_TAG, &[&part.id, role])),
        role,
        text: &part.text,
        created_at_ms,
    })
}

/// Whether `work_id` has the form of the daemon's lease tokens. The daemon refuses a submission under any other as
/// malformed.
fn is_lease(work_id: &str) -> bool {
    let is_digit = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    work_id.len() == 32 && work_id.bytes().all(is_digit)
}

/// What the gateway reads of the daemon's answer to a step. The daemon's counts are none of it.
#[derive(Deserialize)]
struct StepAnswer {
    state: String,
    lease: Option<String>,
    system: Option<String>,
    prompt: Option<String>,
    max_output_tokens: Option<u64>,
}

impl StepAnswer {
    /// The outcome of `step`; `None` where it is `unavailable`, as for a full queue, a store that failed and a session that
    /// the queue still knows under another root. So is the `pending` of an output: the daemon still settles the lease, or it
    /// met a failure behind which part of the output may be stored.
    fn outcome(self, step: CaptureStep<'_>) -> Option<CaptureOutcome> {
        Some(match (step, self.state.as_str()) {
            (_, "disabled") => CaptureOutcome::Denied,
            (CaptureStep::HandIn(_), "accepted") => CaptureOutcome::Accepted,
            (CaptureStep::Next, "work") => CaptureOutcome::Work(LeasedWork {
                work_id: self.lease?,
                system: self.system?,
                prompt: self.prompt?,
                max_output_tokens: self.max_output_tokens?,
                lease_ms: LEASE_MS,
            }),
            (CaptureStep::Next, "ready" | "pending" | "stale") => CaptureOutcome::Idle,
            (CaptureStep::Submit { .. }, "processed") => CaptureOutcome::Taken,
            (CaptureStep::Submit { .. }, "stale") => CaptureOutcome::Expired,
            _ => return None,
        })
    }
}
