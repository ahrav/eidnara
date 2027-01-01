//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them,
//! and whether the project is archived.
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
struct ShowRequest {
    /// Outside seat h529's prototype: where it is `true`, the answer holds in place of its numbers the level of the
    /// references that the route's reader handed in, as `references`: the digest in `level` and how many stand in
    /// `count`. Such an ask counts no memory, so its cost is not the project's.
    #[serde(default)]
    references: bool,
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
        let (scope, ShowRequest { references }) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        read_unit(entry.runner, move |budget| {
            if references {
                // Taken ahead of the store's reader, as a commit of a reference takes them ahead of its writer.
                let shelf = super::reference::levels_of(&scope.store);
                let mut levels = super::reference::held(&shelf);
                let read = scope.store.preview_within_budget(budget, |preview| {
                    super::reference::level_at(&mut levels, preview, &scope.project)
                });
                drop(levels);
                return match read {
                    Ok((_, level)) => kernel_response(
                        &KernelOutcome::Available,
                        json!({"references": {"level": level.hex(), "count": level.count()}}),
                    ),
                    Err(error) => state_only(KernelOutcome::from(error)),
                };
            }
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let project = scope.project.scope();
                let count = preview.count_project_decisions(project, MEMORY_DOMAIN_ID)?;
                let archive = super::archive::state_in(preview, scope.project.digest())?;
                Ok((count, archive))
            });
            match counted {
                Ok((_, (count, archive))) => kernel_response(
                    &KernelOutcome::Available,
                    json!({
                        "memories": count.live,
                        "kept_for_one_principal": count.kept_for_one_principal,
                        "archive": archive,
                    }),
                ),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
