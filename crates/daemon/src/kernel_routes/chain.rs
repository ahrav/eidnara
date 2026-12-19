//! `kernel.chain`: which correction chain each named object belongs to, for
//! the bound project alone. The route reads on a pooled reader inside the
//! kernel store's read preview, so a lookup appends nothing to the commit log.

use std::time::{Duration, Instant};

use host_runtime::RouteHandle;
use kernel::{Envelope, KernelError, ObjectState};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::commit::scoped_object_state;
use super::project::ScopeFilter;
use super::{KernelOutcome, blocking, kernel_response, state_only};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;

const OPERATION: &str = "kernel.chain";

/// Ids per request, the bound `kernel.read` puts on its id filter.
pub const MAX_CHAIN_IDS: usize = 64;

/// Hops one walk takes, for each id and each direction, before the id answers
/// `unresolved`.
pub const MAX_CHAIN_HOPS: usize = 1024;

/// How long the route waits for a pooled reader.
const READER_WAIT: Duration = Duration::from_secs(5);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainRequest {
    ids: Vec<String>,
}

/// One requested id's answer. `Absent` is the answer for an id the registry
/// never held, an id outside the bound project, and an id whose chain steps
/// outside it, so no entry tells one of them from another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum ChainEntry {
    Absent,
    /// A walk passed its bound; the entry carries no chain fact.
    Unresolved,
    Resolved {
        first_id: String,
        head_id: String,
        head_first_id: String,
        head_revision: i64,
        head_live: bool,
    },
}

/// How one walk ended.
enum Walk {
    Reached(ObjectState),
    Outside,
    PastBound,
}

/// The object when it passes the bound project's scope test, else `None`. The
/// test reports an unwritten or foreign object as `NotFound`, which here
/// answers for this id alone instead of refusing the request.
fn in_project(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
) -> Result<Option<ObjectState>, KernelError> {
    match scoped_object_state(envelope, filter, object_id) {
        Ok(state) => Ok(Some(state)),
        Err(KernelError::NotFound) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Follows the supersession link from `start` to the object that has none,
/// or stops after `max_hops` hops.
fn head_of(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    start: ObjectState,
    max_hops: usize,
) -> Result<Walk, KernelError> {
    let mut current = start;
    for _ in 0..max_hops {
        let Some(next) = current.object.superseded_by.as_deref() else {
            return Ok(Walk::Reached(current));
        };
        match in_project(envelope, filter, next)? {
            Some(state) => current = state,
            None => return Ok(Walk::Outside),
        }
    }
    Ok(match current.object.superseded_by {
        None => Walk::Reached(current),
        Some(_) => Walk::PastBound,
    })
}

/// Steps back from `start` while exactly one object was superseded into the
/// current one by the commit that created it, or stops after `max_hops` hops.
/// That count is fixed once the creating commit closes, so a first id never
/// changes.
fn first_of(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    start: ObjectState,
    max_hops: usize,
) -> Result<Walk, KernelError> {
    let mut current = start;
    let mut hops = 0;
    loop {
        let Some(previous) = envelope.sole_supersession_predecessor(
            &current.object.object_id,
            current.object.created_commit_seq,
        )?
        else {
            return Ok(Walk::Reached(current));
        };
        if hops == max_hops {
            return Ok(Walk::PastBound);
        }
        hops += 1;
        match in_project(envelope, filter, &previous)? {
            Some(state) => current = state,
            None => return Ok(Walk::Outside),
        }
    }
}

/// The chain `object_id` belongs to, each walk bounded at `max_hops` hops.
/// The scope test comes before any walk and covers every object a walk steps
/// onto.
pub(crate) fn chain_entry(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
    max_hops: usize,
) -> Result<ChainEntry, KernelError> {
    let Some(named) = in_project(envelope, filter, object_id)? else {
        return Ok(ChainEntry::Absent);
    };
    let head = match head_of(envelope, filter, named.clone(), max_hops)? {
        Walk::Reached(head) => head,
        Walk::Outside => return Ok(ChainEntry::Absent),
        Walk::PastBound => return Ok(ChainEntry::Unresolved),
    };
    let same = head.object.object_id == named.object.object_id;
    let first_id = match first_of(envelope, filter, named, max_hops)? {
        Walk::Reached(first) => first.object.object_id,
        Walk::Outside => return Ok(ChainEntry::Absent),
        Walk::PastBound => return Ok(ChainEntry::Unresolved),
    };
    let head_first_id = if same {
        first_id.clone()
    } else {
        match first_of(envelope, filter, head.clone(), max_hops)? {
            Walk::Reached(first) => first.object.object_id,
            Walk::Outside => return Ok(ChainEntry::Absent),
            Walk::PastBound => return Ok(ChainEntry::Unresolved),
        }
    };
    Ok(ChainEntry::Resolved {
        first_id,
        head_id: head.object.object_id,
        head_first_id,
        head_revision: head.object.source_revision,
        head_live: head.object.invalidated_commit_seq.is_none(),
    })
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_chain(
        &self,
        channel: RouteHandle,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, parsed) = match self.kernel_request::<ChainRequest>(channel, request, OPERATION)
        {
            Ok(bound) => bound,
            Err(outcome) => return outcome,
        };
        if parsed.ids.is_empty() || parsed.ids.len() > MAX_CHAIN_IDS {
            return crate::invalid_params_error(format!(
                "{OPERATION} ids must name 1 to {MAX_CHAIN_IDS} objects"
            ));
        }
        let store = scope.store;
        let project = scope.project;
        let result = blocking(move || {
            let mut filter = ScopeFilter::new(&project);
            store.preview(Instant::now() + READER_WAIT, |preview| {
                parsed
                    .ids
                    .iter()
                    .map(|id| chain_entry(preview, &mut filter, id, MAX_CHAIN_HOPS))
                    .collect::<Result<Vec<_>, _>>()
            })
        })
        .await;
        match result {
            Ok(Ok((_, chains))) => {
                kernel_response(&KernelOutcome::Available, json!({ "chains": chains }))
            }
            Ok(Err(error)) => state_only(KernelOutcome::from(error)),
            Err(outcome) => state_only(outcome),
        }
    }
}
