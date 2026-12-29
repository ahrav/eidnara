//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.19.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{KernelOutcome, kernel_response, read_unit, state_only};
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
        let bound = self.kernel_request(entry.route, request, "kernel.project.show");
        let (scope, ShowRequest {}) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        read_unit(entry.runner, move |budget| {
            let counted = scope.store.preview_within_budget(budget, |preview| {
                preview.count_project_decisions(scope.project.scope(), MEMORY_DOMAIN_ID)
            });
            match counted {
                Ok((_, count)) => kernel_response(
                    &KernelOutcome::Available,
                    json!({
                        "memories": count.live,
                        "kept_for_one_principal": count.kept_for_one_principal,
                    }),
                ),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
