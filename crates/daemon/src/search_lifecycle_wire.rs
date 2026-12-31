//! The context application protocol's search lifecycle operations: the operator surface for the search projection's lifecycle record.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::HandlerCore;
use crate::dispatch::{PreparedOutcome, PreparedOutput};
use crate::kernel_routes::blocking;
use crate::projection_lifecycle::{ControlState, LifecycleIntent};
use crate::search_lifecycle_owner::{Abandoned, SearchLifecycleOwner};
use host_runtime::RouteHandle;
use kernel::applicability::EvalBudget;

pub(crate) const STATUS: &str = "search.lifecycle.status";
pub(crate) const REBUILD: &str = "search.lifecycle.rebuild";
pub(crate) const DISABLE: &str = "search.lifecycle.disable";
pub(crate) const RECOVER: &str = "search.lifecycle.recover";
pub(crate) const ABANDON: &str = "search.lifecycle.abandon";

const OPERATION_BUDGET: std::time::Duration = std::time::Duration::from_secs(20);
pub(crate) const REASON_CHARS: usize = 512;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecoverRequest {
    authorization_ref: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AbandonRequest {
    operator_id: String,
    reason: String,
}

fn response(body: Value) -> PreparedOutcome {
    PreparedOutcome::Response(PreparedOutput::json(body))
}

fn terminal(code: &str) -> PreparedOutcome {
    response(json!({ "kind": "terminal", "terminal": code }))
}

/// `reason` cut to its first `REASON_CHARS` characters.
fn bounded(reason: &str) -> &str {
    let end = reason
        .char_indices()
        .map(|(index, _)| index)
        .nth(REASON_CHARS)
        .unwrap_or(reason.len());
    &reason[..end]
}

fn refused(reason: impl std::fmt::Display) -> PreparedOutcome {
    let reason = reason.to_string();
    response(json!({ "kind": "terminal", "terminal": "refused", "reason": bounded(&reason) }))
}

/// The budget includes time spent waiting for a blocking worker.
fn budget() -> EvalBudget {
    EvalBudget::new(
        Some(std::time::Instant::now() + OPERATION_BUDGET),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    )
}

struct CancelOnDrop(EvalBudget);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

fn operation(intent: &LifecycleIntent, state: &str) -> Value {
    json!({
        "state": state,
        "transition": intent.transition,
        "cause": intent.cause,
        "attempt_id": intent.attempt_id,
        "consumer_id": intent.consumer.consumer_id,
        "generation_id": intent.consumer.generation_id,
        "recovery_target": intent.recovery_target.map(|target| target.commit_seq),
        "episodes": {
            "allowance": intent.episodes.allowance,
            "consumed": intent.episodes.consumed,
            "deadline": intent.episodes.deadline,
        },
    })
}

fn record_json(record: &ControlState) -> Value {
    match record {
        ControlState::Absent => json!({ "state": "absent" }),
        ControlState::Intent(intent) => operation(intent, "intent"),
        ControlState::Current(intent) => operation(intent, "current"),
        ControlState::Disabled(disabled) => json!({
            "state": "disabled",
            "consumer_id": disabled.handoff.as_deref().map(|handoff| &handoff.consumer.consumer_id),
            "through": disabled.through,
            "deregistered": disabled.deregistered,
        }),
        ControlState::Unavailable(reason) => json!({ "state": "unavailable", "reason": reason }),
    }
}

impl HandlerCore {
    fn bind_search_lifecycle<T: serde::de::DeserializeOwned>(
        &self,
        channel: RouteHandle,
        request: Value,
        operation: &str,
    ) -> Result<(Arc<SearchLifecycleOwner>, T), PreparedOutcome> {
        let (_, parsed) = self.kernel_request::<T>(channel, request, operation)?;
        let owner = self
            .lifecycle_owner()
            .ok_or_else(|| terminal("unavailable"))?;
        Ok((owner, parsed))
    }

    pub(crate) async fn handle_search_lifecycle_status(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (owner, Empty {}) = match self.bind_search_lifecycle(channel, request, STATUS) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let admission = match owner.admission_state() {
            Ok(()) => json!({ "state": "admitted" }),
            Err(reason) => json!({ "state": "refused", "reason": reason }),
        };
        let record = record_json(&owner.lifecycle_record());
        // The tip read waits for one of the kernel's pooled readers, so it runs off the async workers.
        let budget = budget();
        // The drop guard propagates request cancellation to the blocking progress read's budget.
        let _cancel = CancelOnDrop(budget.clone());
        let Ok((progress, tip)) = blocking(move || owner.progress(&budget)).await else {
            return terminal("unavailable");
        };
        let lag = tip
            .zip(progress.checkpoint)
            .map(|(tip, checkpoint)| tip.saturating_sub(checkpoint).max(0));
        response(json!({
            "kind": "status",
            "record": record,
            "admission": admission,
            "progress": {
                "tip": tip,
                "checkpoint": progress.checkpoint,
                "lag_commits": lag,
                "rebuilds": {
                    "recorded": progress.rebuilds_recorded,
                    "completed": progress.rebuilds_completed,
                    "renewed": progress.rebuilds_renewed,
                },
                "blocked": progress.blocked_text().as_deref().map(bounded),
            },
        }))
    }

    pub(crate) async fn handle_search_lifecycle_rebuild(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (owner, Empty {}) = match self.bind_search_lifecycle(channel, request, REBUILD) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let budget = budget();
        match blocking(move || owner.request_operator_rebuild(crate::now_ms(), &budget)).await {
            Ok(Ok(Some(recorded))) => response(json!({
                "kind": "recorded",
                "attempt_id": recorded.intent.attempt_id,
                "replayed": recorded.replayed,
            })),
            Ok(Ok(None)) => terminal("not_current"),
            Ok(Err(error)) => refused(error),
            Err(_) => terminal("unavailable"),
        }
    }

    pub(crate) async fn handle_search_lifecycle_disable(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (owner, Empty {}) = match self.bind_search_lifecycle(channel, request, DISABLE) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        match owner.disable(&budget(), &mut |_| {}).await {
            Ok(()) => response(json!({
                "kind": "disabled",
                "record": record_json(&owner.lifecycle_record()),
            })),
            Err(error) => match owner.lifecycle_record() {
                // The disable persists its record and closes admission before its cleanup, so over a Disabled record the error is the cleanup's and the request was not refused.
                record @ ControlState::Disabled(_) => {
                    let reason = error.to_string();
                    response(json!({
                        "kind": "disabled",
                        "record": record_json(&record),
                        "reason": bounded(&reason),
                    }))
                }
                _ => refused(error),
            },
        }
    }

    pub(crate) async fn handle_search_lifecycle_recover(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (owner, RecoverRequest { authorization_ref }) =
            match self.bind_search_lifecycle(channel, request, RECOVER) {
                Ok(bound) => bound,
                Err(outcome) => return outcome,
            };
        let budget = budget();
        match blocking(move || {
            owner.request_authorized_recovery(&authorization_ref, crate::now_ms(), &budget)
        })
        .await
        {
            Ok(Ok(Some(recorded))) => response(json!({
                "kind": "recorded",
                "attempt_id": recorded.intent.attempt_id,
                "replayed": recorded.replayed,
            })),
            Ok(Ok(None)) => terminal("not_disabled"),
            Ok(Err(error)) => refused(error),
            Err(_) => terminal("unavailable"),
        }
    }

    pub(crate) async fn handle_search_lifecycle_abandon(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (
            owner,
            AbandonRequest {
                operator_id,
                reason,
            },
        ) = match self.bind_search_lifecycle(channel, request, ABANDON) {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let abandoner = Arc::clone(&owner);
        let budget = budget();
        let abandon_budget = budget.clone();
        let abandoned = blocking(move || {
            abandoner.abandon_disabled_consumer(
                &operator_id,
                &reason,
                crate::now_ms(),
                &abandon_budget,
            )
        })
        .await;
        match abandoned {
            Ok(Ok(Some(Abandoned {
                consumer_id,
                settled,
            }))) => {
                let record = match settled {
                    Some(record) => ControlState::Disabled(record),
                    None => match owner.disable(&budget, &mut |_| {}).await {
                        Ok(()) => owner.lifecycle_record(),
                        Err(error) => return refused(error),
                    },
                };
                response(json!({
                    "kind": "abandoned",
                    "consumer_id": consumer_id,
                    "record": record_json(&record),
                }))
            }
            Ok(Ok(None)) => terminal("nothing_to_abandon"),
            Ok(Err(error)) => refused(error),
            Err(_) => terminal("unavailable"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{REASON_CHARS, bounded};
    use crate::claim_sources::ClaimBlocked;
    use crate::search_lifecycle_owner::{ProjectionProgress, claim_blocked_texts};

    /// The status's `blocked` is the claim-source slice's reason alone, that reason ahead of the lifecycle slice's
    /// where both stand, and `null` where neither does; cut at 512 characters, the claim-source reason and the first
    /// failure it names stand whole ahead of a long lifecycle reason.
    #[test]
    fn blocked_puts_the_claim_source_reason_ahead_of_a_long_lifecycle_reason() {
        let claims = "blocked: Publish { object_id: \"mem_1\", error: Artifact(IngestionFailClosed) }; the \
                      artifact store latched at crates/kernel/src/cas/ingest.rs:421: Input/output error (os error 5)";
        let lifecycle = format!("did not advance: {}", "x".repeat(600));
        let mut progress = ProjectionProgress::default();
        assert_eq!(progress.blocked_text(), None);
        progress.blocked = Some(lifecycle.clone());
        assert_eq!(progress.blocked_text(), Some(lifecycle.clone()));
        progress.claim_sources = Some(claims.to_owned());
        let joined = progress.blocked_text().unwrap();
        let reported = bounded(&joined);
        assert_eq!(reported.chars().count(), REASON_CHARS);
        assert!(reported.starts_with(&format!("claim sources {claims}; did not advance: ")));
        progress.blocked = None;
        assert_eq!(
            progress.blocked_text(),
            Some(format!("claim sources {claims}"))
        );
    }

    /// A blocked end that holds an object id of 512 characters is cut in the status ahead of the first failure, which
    /// stands whole at the end of the 512 characters the wire keeps, with and without a lifecycle reason behind it;
    /// the log's text holds the end whole. Characters are counted, not bytes. An implementation that appends the
    /// latch clause to the whole end loses the failure to the wire's cut.
    #[test]
    fn a_long_blocked_end_is_cut_ahead_of_the_first_failure() {
        let cause = "crates/kernel/src/cas/ingest.rs:422: Input/output error (os error 5)";
        let latch = format!("; the artifact store latched at {cause}");
        for id in ["m".repeat(512), "\u{e9}".repeat(512)] {
            let end = ClaimBlocked::DecisionUnreadable {
                object_id: id.clone(),
                commit_seq: 7,
            };
            let (log, status) = claim_blocked_texts(&end, Some(cause));
            assert_eq!(
                log,
                format!(
                    "blocked: DecisionUnreadable {{ object_id: \"{id}\", commit_seq: 7 }}{latch}"
                )
            );
            let mut progress = ProjectionProgress::default();
            progress.claim_sources = Some(status);
            for lifecycle in [None, Some(format!("did not advance: {}", "x".repeat(600)))] {
                progress.blocked = lifecycle;
                let joined = progress.blocked_text().unwrap();
                let reported = bounded(&joined);
                assert_eq!(reported.chars().count(), REASON_CHARS);
                let head: String = id.chars().take(8).collect();
                assert!(reported.starts_with(&format!(
                    "claim sources blocked: DecisionUnreadable {{ object_id: \"{head}"
                )));
                assert!(reported.ends_with(&latch), "{reported}");
            }
        }
        // A latch with no recorded cause, and a store with no latch, add no clause: the end alone is cut.
        let end = ClaimBlocked::DecisionUnreadable {
            object_id: "m".repeat(512),
            commit_seq: 7,
        };
        let (log, status) = claim_blocked_texts(&end, None);
        assert!(log.ends_with("\", commit_seq: 7 }") && !log.contains("latched"));
        assert_eq!(
            status.chars().count(),
            REASON_CHARS - "claim sources ".len()
        );
        assert!(log.starts_with(&status));
        // A short end is the same text in the log and in the status.
        let (log, status) = claim_blocked_texts(&ClaimBlocked::UnknownConsumer, Some(cause));
        assert_eq!(log, format!("blocked: UnknownConsumer{latch}"));
        assert_eq!(status, log);
    }
}
