//! `kernel.since`: the memories of the bound project that the store took behind one revision of a record, the oldest
//! first. No link joins a statement to one that it corrects where nobody named that one, and the order of the store's
//! commits is what is left to find it by.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.25.

use std::ops::ControlFlow;
use std::sync::Arc;

use kernel::applicability::EvalBudget;
use kernel::{KernelError, KernelStore, Preview, ScopeListSlot, Surface};
use portable_contract::{KEY_BYTES, MAX_SINCE};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::chain::{ChainEntry, LOOKUP, chain_entries};
use super::chain_memo::ChainMemo;
use super::project::{ProjectBinding, ScopeFilter};
use super::read::{decision_can_be_named, row_can_be_named};
use super::{KernelOutcome, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SinceRequest {
    object_id: String,
    revision: i64,
}

#[derive(Serialize)]
struct Named {
    first_id: String,
    revision: i64,
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_since(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let bound = self.kernel_memory_request(entry.route, request, "kernel.since");
        let (scope, asked): (_, SinceRequest) = match bound {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        let told = |since: Option<Vec<Named>>| {
            let members = since.map_or(json!({}), |since| json!({ "since": since }));
            kernel_response(&KernelOutcome::Available, members)
        };
        let Some(scope) = scope else {
            return told(None);
        };
        let kernel = Arc::clone(&self.kernel);
        read_unit(entry.runner, move |budget| {
            let route = (&*scope.store, &scope.project, &*scope.scope_lists);
            match since(route, asked, kernel.chain_memo(), budget) {
                Ok(since) => told(since),
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}

/// The first [`MAX_SINCE`] memories that the store took behind the revision asked for and that the rules of a Find of the
/// portable gateway on the route admit ([`row_can_be_named`]), each by its chain's first id and its revision; `None` where
/// the project holds no such decision or a chain passes the bound of a lookup of its own. All of it is read at one state.
fn since(
    (store, project, lists): (&KernelStore, &ProjectBinding, &ScopeListSlot),
    asked: SinceRequest,
    memo: &ChainMemo,
    budget: &EvalBudget,
) -> Result<Option<Vec<Named>>, KernelError> {
    let mut filter = ScopeFilter::new(project);
    let read = |preview: &mut Preview<'_>| {
        let (preview, now_ms) = (&*preview, u64::try_from(crate::now_ms()).unwrap_or(0));
        let memo = memo.of(project, preview);
        let chain = |filter: &mut ScopeFilter, id: &str| {
            let ids = [id.to_owned()];
            chain_entries(preview, filter, lists, &ids, LOOKUP, Some(&memo), false)
                .map(|entries| entries.into_iter().next().unwrap_or(ChainEntry::Absent))
        };
        let entry = chain(&mut filter, &asked.object_id)?;
        let Some(behind) = start_of(preview, &mut filter, entry, asked.revision)? else {
            return Ok(None);
        };
        let (mut named, mut is_told) = (Vec::new(), true);
        let is_held = preview.visible_decisions_behind(
            Surface::ExplicitSearch,
            &behind,
            project.scope_term(),
            project.scope(),
            &project.scope_id(),
            lists,
            |row| {
                if budget.is_exhausted() {
                    return Err(KernelError::Deadline);
                }
                if !row_can_be_named(&row, project) {
                    return Ok(ControlFlow::Continue(()));
                }
                let id = &row.object.object_id;
                let decision = preview.decisions_for_objects_in_commit(std::slice::from_ref(id))?;
                let decision = decision.into_iter().next();
                let decision = decision.ok_or(KernelError::CorruptCanonicalRow)?;
                if !decision_can_be_named(&row, decision, now_ms) {
                    return Ok(ControlFlow::Continue(()));
                }
                match chain(&mut filter, id)? {
                    ChainEntry::Resolved { first_id, .. }
                        if (KEY_BYTES.0..=KEY_BYTES.1).contains(&first_id.len()) =>
                    {
                        let revision = row.object.source_revision;
                        named.push(Named { first_id, revision });
                    }
                    // A Find names neither: no answer can carry the key, or the record leads out of the project.
                    ChainEntry::Resolved { .. } | ChainEntry::Absent => {}
                    ChainEntry::Unresolved => is_told = false,
                }
                let is_last = !is_told || named.len() == MAX_SINCE;
                Ok(match is_last {
                    true => ControlFlow::Break(()),
                    false => ControlFlow::Continue(()),
                })
            },
        )?;
        Ok((is_held && is_told).then_some(named))
    };
    store
        .preview_within_budget(budget, read)
        .map(|(_, since)| since)
}

/// The first object at `revision` on the way from the first id of the chain of `entry` to its head, or that first id
/// where none stands at it: behind that one everything stands that was taken behind a later revision. `None` where the
/// entry does not resolve, or the way leads over an object outside the project, which a replayed lookup can pass over.
fn start_of(
    preview: &Preview<'_>,
    filter: &mut ScopeFilter,
    entry: ChainEntry,
    revision: i64,
) -> Result<Option<String>, KernelError> {
    let ChainEntry::Resolved {
        first_id,
        head_id,
        head_first_id,
        head_revision,
        ..
    } = entry
    else {
        return Ok(None);
    };
    // Revisions rise along a chain, and not where it leads into another one.
    if head_revision == revision && head_first_id == first_id {
        return Ok(Some(head_id));
    }
    let mut next = Some(first_id.clone());
    while let Some(id) = next.take()
        && let Some(row) = preview.supersession_row(&id)?
    {
        if !filter.matches_in(preview, row.scope_id.as_deref())? {
            return Ok(None);
        }
        if row.source_revision == revision {
            return Ok(Some(id));
        }
        next = row.superseded_by;
    }
    Ok(Some(first_id))
}
