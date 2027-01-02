//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them,
//! whether the project is archived and, on request, how many messages wait to be read for one.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.19.

use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};

use super::{InvalidReason, KernelOutcome, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::canonical_memory::MEMORY_DOMAIN_ID;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

/// How long the count of what waits can take, its wait for the memory store's connection among it.
const COUNT_TIME: Duration = Duration::from_secs(1);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowRequest {
    /// Whether to count what waits. A gateway reads each route that it opens without, so none waits for the store of messages.
    #[serde(default)]
    waiting: bool,
}

impl HandlerCore {
    /// It asks nothing of the memory switch, since a project whose memory is off keeps what it holds.
    pub(crate) async fn handle_kernel_project_show(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let named = request["project_root"].clone();
        let bound = self.kernel_request(entry.route, request, "kernel.project.show");
        let (scope, ShowRequest { waiting }) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        let messages = self.store();
        read_unit(entry.runner, move |budget| {
            // The answer names no count that the memory store does not give in time, and gives the Kernel's all the same.
            let count = |store: std::sync::Arc<memory_store::MemoryStore>| {
                let asked = budget.bounded_by(Instant::now() + COUNT_TIME);
                let deadline = asked.deadline()?;
                let is_over = move || asked.is_exhausted();
                (store.captures_waiting_in(scope.project.digest(), deadline, is_over)).ok()
            };
            let waiting = (waiting.then_some(messages).flatten()).and_then(count);
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let project = scope.project.scope();
                let count = preview.count_project_decisions(project, MEMORY_DOMAIN_ID)?;
                let archive = super::archive::state_in(preview, scope.project.digest())?;
                Ok((count, archive))
            });
            match counted {
                Ok((_, (count, archive))) => {
                    let mut answer = json!({
                        "memories": count.live,
                        "kept_for_one_principal": count.kept_for_one_principal,
                        "archive": archive,
                    });
                    if let Some(waiting) = waiting {
                        answer["waiting"] = json!(waiting);
                    }
                    kernel_response(&KernelOutcome::Available, answer)
                }
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
