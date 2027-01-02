//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them,
//! and whether the project is archived.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.19.

use serde::Deserialize;
use serde_json::{Value, json};

use super::ingest::refused_with_memory_off;
use super::{InvalidReason, KernelOutcome, ProjectBinding, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::canonical_memory::MEMORY_DOMAIN_ID;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowRequest {
    /// A directory below the route's root, relative to it, whose own project is answered for in the place of the route's.
    #[serde(default)]
    folder: String,
}

impl HandlerCore {
    /// It asks nothing of the memory switch, since a project whose memory is off keeps what it holds. Of a `folder` a route
    /// whose memory is off is told nothing.
    pub(crate) async fn handle_kernel_project_show(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let named = request["project_root"].clone();
        let asks_folder = request.get("folder").is_some();
        let off = |it: &_| asks_folder.then(|| refused_with_memory_off(it)).flatten();
        let method = "kernel.project.show";
        let bound = self.kernel_request_behind_switch(entry.route, request, method, off);
        let (scope, ShowRequest { folder }) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        read_unit(entry.runner, move |budget| {
            let root = scope.project.root();
            let project = match &*folder {
                "" => scope.project.clone(),
                folder => ProjectBinding::new(&root.join(folder)),
            };
            if !project.root().starts_with(root) {
                return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
            }
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let count = preview.count_project_decisions(project.scope(), MEMORY_DOMAIN_ID)?;
                let archive = super::archive::state_in(preview, project.digest())?;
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
