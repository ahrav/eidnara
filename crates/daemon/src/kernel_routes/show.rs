//! `kernel.project.show`: how many memories the store holds for the bound project, those of every principal among them,
//! and whether the project is archived; and on request what it holds of the one principal that the route names.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.19.

use std::time::Instant;

use kernel::KernelError;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{
    InvalidReason, KernelOutcome, READ_BUDGET_HORIZON, kernel_response, read_unit, state_only,
};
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
            let reader = &scope.project;
            let person = (reader.principal_term().zip(reader.principal())).filter(|_| own);
            // Ahead of the Kernel's snapshot: a message that becomes a memory between the two reads is counted twice, and never
            // left out.
            let (stop, deadline) = (budget.clone(), budget.deadline());
            let deadline = deadline.unwrap_or_else(|| Instant::now() + READ_BUDGET_HORIZON);
            let waiting = messages.and_then(|store| {
                let stop = move || stop.is_exhausted();
                let waiting = store.waiting_of_reader(&reader.reader_key(), deadline, stop);
                waiting.ok()
            });
            if own && waiting.is_none() {
                return state_only(KernelOutcome::from(KernelError::Io));
            }
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let project = reader.scope();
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
                    if let Some(waiting) = waiting {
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
