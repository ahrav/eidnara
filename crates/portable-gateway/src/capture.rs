//! A `capture` on the route of Bind's own workspace: each of its three forms is at most one step of the daemon's one
//! capture queue, and the daemon's word for the step is read as an outcome of the contract. The model work is the host's,
//! so no step names a model.

use portable_contract::{
    Author, CaptureBody, CaptureForm, CaptureOutcome, CaptureRequest, LeasedWork, OfferForm, Part,
    Refusal, ResultForm, Retention, WorkForm, WorkOutcome, WorkResult,
};
use serde::{Deserialize, Deserializer, Serialize};

use crate::Received;
use crate::find::{Budget, Clock, Met};
use crate::identity::tagged_digest;
use crate::route::{CallFailed, CaptureStep, Daemon, HandedIn};

/// The domain tag of the digest in a part's message id.
const PART_TAG: &[u8] = b"eidnara.portable.part.v1";

/// How long the daemon holds a lease, from the answer that gives it out.
pub const LEASE_MS: u64 = 180_000;

/// What an `offer` is answered for the classes of the sources that its parts name, ahead of any call: `None` where it may
/// be taken in. A source that a binding may not hand parts in of has no class, and one of those is `denied` whatever the
/// others are; else any class but `durable` refuses the `offer`.
pub(crate) fn unkept(classes: impl IntoIterator<Item = Option<Retention>>) -> Option<CaptureBody> {
    let mut refused = None;
    for class in classes {
        match class {
            None => return Some(CaptureBody::Answered(CaptureOutcome::Denied)),
            Some(Retention::Durable) => {}
            Some(_) => {
                let refusal = Refusal::UnsupportedUse;
                refused = Some(CaptureBody::Refused { refusal });
            }
        }
    }
    refused
}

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
        CaptureForm::Result(ResultForm { work_id, result }) => {
            if !is_lease(work_id) {
                return CaptureOutcome::Expired;
            }
            CaptureStep::Submit {
                lease: work_id,
                result: match result {
                    WorkResult::Output(output) => Ok(output),
                    WorkResult::Outcome(outcome) => Err(submitted(*outcome)),
                },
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

/// The daemon's word for a leased piece that has no output. Its `model_failed` alone counts towards the failures behind
/// which the queue gives a source up.
fn submitted(outcome: WorkOutcome) -> &'static str {
    match outcome {
        WorkOutcome::Refused => "model_failed",
        WorkOutcome::Cancelled => "cancelled",
        WorkOutcome::Failed => "provider_unavailable",
    }
}

/// Whether `work_id` has the form of the daemon's lease tokens. The daemon refuses a submission under any other as
/// malformed.
fn is_lease(work_id: &str) -> bool {
    let is_digit = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    work_id.len() == 32 && work_id.bytes().all(is_digit)
}

/// A prompt of the daemon's, by the members that it has: that of an extraction, or that of one of the two readings of a
/// message. Each text in one is opaque.
#[derive(Deserialize, Serialize)]
#[serde(untagged, deny_unknown_fields)]
enum Prompt {
    Extraction {
        existing_memories: Vec<ShownMemory>,
        messages: Vec<Message>,
    },
    ChangeReading {
        delivered: Vec<Delivered>,
        message: String,
    },
    Reading {
        message: String,
    },
}

/// A stored memory as a host is shown it: what the daemon's route tells of its place in the store is read and left out.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ShownMemory {
    can_replace: bool,
    category: String,
    content: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    contested: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    current_work: bool,
    id: String,
    user_statement: bool,
    #[serde(default, deserialize_with = "told", skip_serializing)]
    created_commit_seq: Option<i64>,
    #[serde(default, deserialize_with = "told", skip_serializing)]
    source_revision: Option<i64>,
}

/// A number that stands in the prompt, where `null` is none.
fn told<'de, D: Deserializer<'de>>(number: D) -> Result<Option<i64>, D::Error> {
    i64::deserialize(number).map(Some)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Message {
    id: String,
    role: Role,
    text: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    User,
    Assistant,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Delivered {
    id: String,
    text: String,
}

/// The daemon's `prompt` as the gateway hands it to a contract host, whom no answer may tell a position in the store. One
/// with nothing to leave out stands byte for byte. `None` for a prompt that has not a form that the gateway knows.
pub fn for_a_host(prompt: String) -> Option<String> {
    let known = serde_json::from_str(&prompt).ok()?;
    match &known {
        Prompt::Extraction {
            existing_memories, ..
        } if (existing_memories.iter()).any(|memory| {
            memory.created_commit_seq.is_some() || memory.source_revision.is_some()
        }) =>
        {
            serde_json::to_string(&known).ok()
        }
        _ => Some(prompt),
    }
}

/// What the gateway reads of the daemon's answer to a step. The daemon's counts are none of it.
#[derive(Deserialize)]
struct StepAnswer {
    state: String,
    lease: Option<String>,
    system: Option<String>,
    prompt: Option<String>,
    max_output_tokens: Option<u64>,
    /// Whether the daemon dropped a submit since an earlier one under its lease is still being settled.
    #[serde(default)]
    settling: bool,
}

impl StepAnswer {
    /// The outcome of `step`; `None` where it is `unavailable`, as for a full queue, a store that failed and a session that
    /// the queue still knows under another root. So is the `pending` of an output: the daemon still settles the lease, or it
    /// met a failure behind which part of the output may be stored. Behind an outcome `pending` says that the lease is over
    /// and its sources wait, and `processed` that a reading of one is settled. An outcome that the daemon dropped, since an
    /// earlier `result` under the lease is still being settled, is `unavailable` as well: that one decides what is stored
    /// and whether the lease ends.
    fn outcome(self, step: CaptureStep<'_>) -> Option<CaptureOutcome> {
        Some(match (step, self.state.as_str()) {
            (_, "disabled") => CaptureOutcome::Denied,
            (CaptureStep::HandIn(_), "accepted") => CaptureOutcome::Accepted,
            (CaptureStep::Next, "work") => CaptureOutcome::Work(LeasedWork {
                work_id: self.lease?,
                system: self.system?,
                prompt: for_a_host(self.prompt?)?,
                max_output_tokens: self.max_output_tokens?,
                lease_ms: LEASE_MS,
            }),
            (CaptureStep::Next, "ready" | "pending" | "stale") => CaptureOutcome::Idle,
            (CaptureStep::Submit { .. }, "processed") => CaptureOutcome::Taken,
            (CaptureStep::Submit { result: Err(_), .. }, "pending") if !self.settling => {
                CaptureOutcome::Taken
            }
            (CaptureStep::Submit { .. }, "stale") => CaptureOutcome::Expired,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parts_source_is_taken_refused_or_denied_by_its_class_alone() {
        let (durable, reference) = (Some(Retention::Durable), Some(Retention::Reference));
        let transient = Some(Retention::Transient);
        let denied = Some(CaptureBody::Answered(CaptureOutcome::Denied));
        let refusal = Refusal::UnsupportedUse;
        let refused = Some(CaptureBody::Refused { refusal });
        for (classes, answer) in [
            (vec![], None),
            (vec![durable, durable], None),
            (vec![reference], refused.clone()),
            (vec![transient], refused.clone()),
            (vec![transient, durable], refused.clone()),
            (vec![durable, reference], refused),
            (vec![None], denied.clone()),
            (vec![None, transient], denied.clone()),
            (vec![transient, None], denied.clone()),
            (vec![durable, None], denied),
        ] {
            assert_eq!(unkept(classes.clone()), answer, "{classes:?}");
        }
    }
}
