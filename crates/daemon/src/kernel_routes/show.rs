//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them,
//! whether capture's queue holds a message of it, and whether the project is archived.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.19.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{InvalidReason, KernelOutcome, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::canonical_memory::MEMORY_DOMAIN_ID;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowRequest {}

impl HandlerCore {
    /// It asks nothing of the memory switch, since a project whose memory is off keeps what it holds.
    pub(crate) async fn handle_kernel_project_show(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let named = request["project_root"].clone();
        let bound = self.kernel_request(entry.route, request, "kernel.project.show");
        let (scope, ShowRequest {}) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        let memory = self.store();
        read_unit(entry.runner, move |budget| {
            let holds = || {
                let (store, deadline, budget) =
                    (memory.as_ref()?, budget.deadline()?, budget.clone());
                let stop = move || budget.is_exhausted();
                let held = store.project_holds_captures(scope.project.digest(), deadline, stop);
                held.ok()
            };
            // Ahead of the count: a message that becomes a memory meanwhile is told of by one of the two.
            let ahead = holds();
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
                    // One can have come since that look, and the last memory have gone ahead of the count.
                    let is_empty = ahead == Some(false) && count.live == 0;
                    if let Some(holds) = if is_empty { holds() } else { ahead } {
                        answer["holds_messages"] = json!(holds);
                    }
                    kernel_response(&KernelOutcome::Available, answer)
                }
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
