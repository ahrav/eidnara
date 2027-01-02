//! `kernel.since`: the memories of the bound project that the store took behind one revision of a record, the oldest
//! first. No link joins a statement to one that it corrects where nobody named that one, and the order of the store's
//! commits is what is left to find it by.
//!
//! `docs/host-wire-protocol.md` states the method and its answer in Section 7.25.

use std::sync::Arc;

use kernel::applicability::EvalBudget;
use kernel::{KernelError, KernelStore, Preview, ScopeListSlot, Surface};
use portable_contract::MAX_SINCE;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::chain::{ChainEntry, chains_then};
use super::chain_memo::ChainMemo;
use super::project::ProjectBinding;
use super::read::{RowSelection, can_be_named, read_visible_page};
use super::{KernelOutcome, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::canonical_memory::MEMORY_DOMAIN_ID;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SinceRequest {
    object_id: String,
    revision: i64,
}

#[derive(Serialize)]
struct Pair {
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
        let told = |since: Option<Vec<Pair>>| {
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

/// The first [`MAX_SINCE`] memories that the store took behind the revision asked for and that a Find of the portable
/// gateway on the route can name ([`can_be_named`]), each by its chain's first id and its revision; `None` where the
/// project holds no such object or a chain does not resolve. They are read at the state at which the object asked for was.
fn since(
    route @ (store, project, lists): (&KernelStore, &ProjectBinding, &ScopeListSlot),
    asked: SinceRequest,
    memo: &ChainMemo,
    budget: &EvalBudget,
) -> Result<Option<Vec<Pair>>, KernelError> {
    let named = [asked.object_id];
    let (at, place) = chains_then(route, (&named, false), memo, budget, |preview, chains| {
        let [ChainEntry::Resolved { .. }] = chains[..] else {
            return Ok(None);
        };
        place_of(preview, &named[0], asked.revision)
    })?;
    let Some(mut place) = place else {
        return Ok(None);
    };
    let now_ms = u64::try_from(crate::now_ms()).unwrap_or(0);
    let (mut ids, mut revisions) = (Vec::new(), Vec::new());
    loop {
        let places = store.decisions_behind_within_budget(
            at,
            &place,
            MAX_SINCE,
            project.scope_term(),
            project.scope(),
            &project.scope_id(),
            lists,
            budget,
        )?;
        let is_last = places.len() < MAX_SINCE;
        let taken: Vec<String> = places.iter().map(|(_, id)| id.clone()).collect();
        let mut served = read_visible_page(
            store,
            project,
            Surface::ExplicitSearch,
            Some(at),
            RowSelection::Objects(&taken),
            None,
            (MAX_SINCE, usize::MAX),
            false,
            Some(budget),
            Some(lists),
        )?;
        if served.truncated {
            return Ok(None);
        }
        for id in taken {
            let row = served.rows.iter().find(|row| row.object.object_id == id);
            let row = row.filter(|row| row.object.domain_id == MEMORY_DOMAIN_ID);
            if let Some((row, decision)) = row.zip(served.decisions.remove(&id))
                && can_be_named(row, decision, now_ms)
            {
                ids.push(id);
                revisions.push(row.object.source_revision);
            }
        }
        match places.into_iter().next_back() {
            Some(last) if !is_last && ids.len() < MAX_SINCE => place = last,
            _ => break,
        }
    }
    ids.truncate(MAX_SINCE);
    if ids.is_empty() {
        return Ok(Some(Vec::new()));
    }
    // A first id never changes, so a later state gives the same one.
    let (_, chains) = chains_then(route, (&ids, false), memo, budget, |_, chains| Ok(chains))?;
    let pairs = chains.into_iter().zip(revisions);
    let pairs = pairs.map(|(chain, revision)| match chain {
        ChainEntry::Resolved { first_id, .. } => Some(Pair { first_id, revision }),
        ChainEntry::Absent | ChainEntry::Unresolved => None,
    });
    Ok(pairs.collect())
}

/// The place, by commit and object id, of the first object at `revision` on the way from `object_id` to its head, or of
/// `object_id` where none stands at it: behind that one everything stands that was taken behind a later revision. The
/// way resolved at this state, so it ends and steps onto the project's objects alone.
fn place_of(
    preview: &Preview<'_>,
    object_id: &str,
    revision: i64,
) -> Result<Option<(i64, String)>, KernelError> {
    let (mut first, mut next) = (None, Some(object_id.to_owned()));
    while let Some(id) = next.take()
        && let Some(row) = preview.supersession_row(&id)?
    {
        let place = (row.created_commit_seq, id);
        if row.source_revision == revision {
            return Ok(Some(place));
        }
        first.get_or_insert(place);
        next = row.superseded_by;
    }
    Ok(first)
}
