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
    /// Prototype of the outside seat h458: a position of the store that the caller kept, to be held against the store
    /// that stands. The wire document does not state it.
    #[serde(default)]
    kept: Option<Kept>,
    /// Prototype of the outside seat h458: `true` asks for the store's position alone, with no count of the
    /// project's memories, as a gateway asks at Bind.
    #[serde(default)]
    only_position: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    store: String,
    seq: i64,
    chain: String,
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
        let (
            scope,
            ShowRequest {
                kept,
                only_position,
            },
        ) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let kept =
            kept.map(|Kept { store, seq, chain }| kernel::StorePosition { store, seq, chain });
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        read_unit(entry.runner, move |budget| {
            if only_position {
                let read = scope.store.preview_within_budget(budget, |preview| {
                    let position = preview.store_position()?;
                    let held = (kept.as_ref())
                        .map(|kept| preview.kept_position(kept))
                        .transpose()?;
                    Ok((position, held))
                });
                return match read {
                    Ok((_, (position, held))) => kernel_response(
                        &KernelOutcome::Available,
                        json!({
                            "position": {"store": position.store, "seq": position.seq, "chain": position.chain},
                            "kept": held.map(kernel::KeptPosition::word),
                        }),
                    ),
                    Err(error) => state_only(KernelOutcome::from(error)),
                };
            }
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let project = scope.project.scope();
                let count = preview.count_project_decisions(project, MEMORY_DOMAIN_ID)?;
                let archive = super::archive::state_in(preview, scope.project.digest())?;
                let position = preview.store_position()?;
                let held = (kept.as_ref())
                    .map(|kept| preview.kept_position(kept))
                    .transpose()?;
                Ok((count, archive, position, held))
            });
            match counted {
                Ok((_, (count, archive, position, held))) => kernel_response(
                    &KernelOutcome::Available,
                    json!({
                        "memories": count.live,
                        "kept_for_one_principal": count.kept_for_one_principal,
                        "archive": archive,
                        "position": {"store": position.store, "seq": position.seq, "chain": position.chain},
                        "kept": held.map(kernel::KeptPosition::word),
                    }),
                ),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
