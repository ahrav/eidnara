//! `kernel.chain`: which correction chain each named object belongs to, for
//! the bound project alone. The route reads on a pooled reader inside the
//! kernel store's read preview, so a lookup appends nothing to the commit log.
//!
//! The answer holds one entry for each position of `ids`, in request order,
//! so a repeated id is answered at each of its positions. An entry applies
//! the bound project's scope test alone: a surface's visibility is
//! `kernel.read`'s, so a caller serves or names a head once `kernel.read`
//! returns its row.

use std::time::{Duration, Instant};

use host_runtime::RouteHandle;
use kernel::{Envelope, KernelError, ObjectState, SupersessionPredecessor};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::commit::scoped_object_state;
use super::project::ScopeFilter;
use super::{KernelOutcome, blocking, kernel_response, state_only};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;

const OPERATION: &str = "kernel.chain";

/// Ids per request; a list outside 1 to this many is refused as invalid
/// parameters before any store work, the form `kernel.read` refuses an id
/// filter over its bound with.
pub const MAX_CHAIN_IDS: usize = 64;

/// Hops one walk takes, for each id and each direction, before the id answers
/// `unresolved`.
pub const MAX_CHAIN_HOPS: usize = 1024;

/// Registry rows the walks of one request read, past which the id being
/// walked and each remaining id of the bound project answer `unresolved`. A
/// backward step reads every row whose link names the object, and each later
/// fold into it adds one, so the hop bound alone leaves a request's reads
/// unbounded. A load of an object a walk steps onto is one row, and so is each
/// row a backward step reads. An id of a chain of `L` links with no fold or
/// merge rows, named `k` links from its first id, reads `3L + k` rows, at most
/// 4,095 within [`MAX_CHAIN_HOPS`], so 64 such ids fit the total.
pub const MAX_CHAIN_ROWS: usize = MAX_CHAIN_IDS * 4 * MAX_CHAIN_HOPS;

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
    /// A walk passed its hop bound, or the request's walks passed their row
    /// total; the entry carries no chain fact. The hop bound's cause stands
    /// until the chain changes. The row total's depends on the other ids of
    /// the request, and stands for an id asked alone once the rows that link
    /// to one member of its chain pass the total.
    Unresolved,
    Resolved {
        first_id: String,
        head_id: String,
        head_first_id: String,
        head_revision: i64,
        head_live: bool,
    },
}

/// Why a walk ended short of its end.
enum Stop {
    Outside,
    HopBound,
    RowsSpent,
    Kernel(KernelError),
}

impl From<KernelError> for Stop {
    fn from(error: KernelError) -> Self {
        Self::Kernel(error)
    }
}

#[derive(Clone, Copy)]
enum Direction {
    /// Along the supersession link, to the object that has none.
    Forward,
    /// While exactly one object was superseded into the current one by the
    /// commit that created it. That count is fixed once the creating commit
    /// closes, so a first id never changes.
    Backward,
}

/// The walks' bounds: hops for each walk, and the rows left to the request.
pub(crate) struct Bounds {
    pub(crate) max_hops: usize,
    pub(crate) rows: usize,
}

impl Bounds {
    /// Charges one row, or stops the walk when none is left.
    fn charge(&mut self) -> Result<(), Stop> {
        self.rows = self.rows.checked_sub(1).ok_or(Stop::RowsSpent)?;
        Ok(())
    }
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

/// Walks from `start` in `direction` to the walk's end. Each object the walk
/// steps onto is scope-tested, and its load is one row of the request's total.
fn walk(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    start: ObjectState,
    direction: Direction,
) -> Result<ObjectState, Stop> {
    let mut current = start;
    let mut hops = 0;
    loop {
        let next = match direction {
            Direction::Forward => current.object.superseded_by.clone(),
            Direction::Backward => match envelope.sole_supersession_predecessor(
                &current.object.object_id,
                current.object.created_commit_seq,
                &mut bounds.rows,
            )? {
                SupersessionPredecessor::Sole(previous) => Some(previous),
                SupersessionPredecessor::NotSole => None,
                SupersessionPredecessor::RowsSpent => return Err(Stop::RowsSpent),
            },
        };
        let Some(next) = next else {
            return Ok(current);
        };
        if hops == bounds.max_hops {
            return Err(Stop::HopBound);
        }
        bounds.charge()?;
        hops += 1;
        current = in_project(envelope, filter, &next)?.ok_or(Stop::Outside)?;
    }
}

/// The resolved entry of `named`: its head, then its own first id, then the
/// head's.
fn resolve(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    named: ObjectState,
) -> Result<ChainEntry, Stop> {
    let head = walk(envelope, filter, bounds, named.clone(), Direction::Forward)?;
    let same = head.object.object_id == named.object.object_id;
    let first_id = walk(envelope, filter, bounds, named, Direction::Backward)?
        .object
        .object_id;
    let head_first_id = if same {
        first_id.clone()
    } else {
        walk(envelope, filter, bounds, head.clone(), Direction::Backward)?
            .object
            .object_id
    };
    Ok(ChainEntry::Resolved {
        first_id,
        head_id: head.object.object_id,
        head_first_id,
        head_revision: head.object.source_revision,
        head_live: head.object.invalidated_commit_seq.is_none(),
    })
}

/// The entries of `ids` in request order. Each id's scope test comes before
/// any walk, also once the row total is spent, so a foreign id answers
/// `absent` wherever it stands in the request.
pub(crate) fn chain_entries(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    ids: &[String],
    mut bounds: Bounds,
) -> Result<Vec<ChainEntry>, KernelError> {
    let mut spent = false;
    ids.iter()
        .map(|object_id| {
            let Some(named) = in_project(envelope, filter, object_id)? else {
                return Ok(ChainEntry::Absent);
            };
            if spent {
                return Ok(ChainEntry::Unresolved);
            }
            match resolve(envelope, filter, &mut bounds, named) {
                Ok(entry) => Ok(entry),
                Err(Stop::Outside) => Ok(ChainEntry::Absent),
                Err(Stop::HopBound) => Ok(ChainEntry::Unresolved),
                Err(Stop::RowsSpent) => {
                    spent = true;
                    Ok(ChainEntry::Unresolved)
                }
                Err(Stop::Kernel(error)) => Err(error),
            }
        })
        .collect()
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
            let bounds = Bounds {
                max_hops: MAX_CHAIN_HOPS,
                rows: MAX_CHAIN_ROWS,
            };
            store.preview(Instant::now() + READER_WAIT, |preview| {
                chain_entries(preview, &mut filter, &parsed.ids, bounds)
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

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
