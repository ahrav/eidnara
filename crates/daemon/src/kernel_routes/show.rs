//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them,
//! and whether the project is archived; and on request what it holds of the one principal that the route names.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.19.

use kernel::KernelError;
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
    /// Whether to count what is there of the route's principal too.
    #[serde(default)]
    own: bool,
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
        let (scope, ShowRequest { own }) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        if own && scope.project.principal().is_none() {
            return state_only(KernelOutcome::invalid(InvalidReason::InvalidInput));
        }
        let messages = self.store().filter(|_| own);
        read_unit(entry.runner, move |budget| {
            let person = scope
                .project
                .principal_term()
                .zip(scope.project.principal());
            let person = person.filter(|_| own);
            let queue = scope.project.reader_key();
            let waiting = messages.map(|store| store.memory_capture_status(&queue));
            let waiting = waiting.and_then(|status| Some(status.ok()?.pending));
            if own && waiting.is_none() {
                return state_only(KernelOutcome::from(KernelError::Io));
            }
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let project = scope.project.scope();
                let count = preview.count_project_decisions(project, MEMORY_DOMAIN_ID, person)?;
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
                    if own {
                        answer["principal"] = json!({
                            "kept": count.kept_for_person,
                            "written_for_all": count.written_by_person,
                            "waiting": waiting,
                        });
                    }
                    kernel_response(&KernelOutcome::Available, answer)
                }
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
