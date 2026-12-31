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
    /// that stands. The wire document does not state it, nor the two members below.
    #[serde(default)]
    kept: Option<Kept>,
    /// A position of the project's own that the caller kept, to be held against the project in the store that stands.
    #[serde(default)]
    kept_own: Option<KeptOwn>,
    /// `true` asks for the positions alone, with no count of the project's memories, as a gateway asks at Bind.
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptOwn {
    store: String,
    count: i64,
    chain: String,
}

/// Prototype of the outside seat h458: the store's position, the project's own, and what each kept one is to it.
fn positions(
    preview: &kernel::Preview<'_>,
    project: &kernel::ProjectScope,
    kept: Option<&kernel::StorePosition>,
    kept_own: Option<&kernel::ProjectPosition>,
) -> Result<Value, kernel::KernelError> {
    let position = preview.store_position()?;
    let own = preview.project_position(project)?;
    let held = kept.map(|kept| preview.kept_position(kept)).transpose()?;
    let held_own = kept_own
        .map(|kept| preview.kept_project_position(project, kept))
        .transpose()?;
    Ok(json!({
        "position": {"store": position.store, "seq": position.seq, "chain": position.chain},
        "own": {"count": own.count, "chain": own.chain},
        "kept": held.map(kernel::KeptPosition::word),
        "kept_own": held_own.map(kernel::KeptPosition::word),
    }))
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
        let (scope, asked) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let ShowRequest {
            kept,
            kept_own,
            only_position,
        } = asked;
        let kept =
            kept.map(|Kept { store, seq, chain }| kernel::StorePosition { store, seq, chain });
        let kept_own = kept_own.map(
            |KeptOwn {
                 store,
                 count,
                 chain,
             }| kernel::ProjectPosition {
                store,
                count,
                chain,
            },
        );
        // The spelling that the route was opened with can lead to another project than the caller resolved it to, and
        // the caller prints the root that it named beside the numbers.
        if scope.project.root().to_str() != named.as_str() {
            return state_only(KernelOutcome::invalid(InvalidReason::ProjectMismatch));
        }
        read_unit(entry.runner, move |budget| {
            let counted = scope.store.preview_within_budget(budget, |preview| {
                let project = scope.project.scope();
                let mut answer = positions(preview, project, kept.as_ref(), kept_own.as_ref())?;
                if !only_position {
                    let count = preview.count_project_decisions(project, MEMORY_DOMAIN_ID)?;
                    let archive = super::archive::state_in(preview, scope.project.digest())?;
                    answer["memories"] = json!(count.live);
                    answer["kept_for_one_principal"] = json!(count.kept_for_one_principal);
                    answer["archive"] = json!(archive);
                }
                Ok(answer)
            });
            match counted {
                Ok((_, answer)) => kernel_response(&KernelOutcome::Available, answer),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}
