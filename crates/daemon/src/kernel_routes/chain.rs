//! `kernel.chain`: which correction chain each named object belongs to, for
//! the bound project alone. The route reads on a pooled reader inside the
//! kernel store's read preview, so a lookup appends nothing to the commit log.
//!
//! The answer holds one entry for each position of `ids`, in request order,
//! so a repeated id is answered at each of its positions. An entry's walks
//! apply the bound project's scope test alone: a surface's visibility is
//! `kernel.read`'s, so a caller serves or names a head once `kernel.read`
//! returns its row. A resolved entry also reads the explicit-search surface's
//! verdict on its head, at the same state, and names the head's caution where
//! that surface serves the head with a label.

use std::time::{Duration, Instant};

use context_core::redaction::reject_secret_text;
use host_runtime::RouteHandle;
use kernel::{
    Disposition, Envelope, KernelError, ObjectState, ScopeTermFilter, SupersessionPredecessors,
    Surface, SurfaceVisibility,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::commit::scoped_object_state;
use super::project::{ProjectBinding, ScopeFilter};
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
/// merge rows, named `k < L` links from its first id, reads `3L + k` rows, and
/// its head `2L`: at most 4,095 within [`MAX_CHAIN_HOPS`], so 64 such ids fit
/// the total.
pub const MAX_CHAIN_ROWS: usize = MAX_CHAIN_IDS * 4 * MAX_CHAIN_HOPS;

/// `MAX_CHAIN_REPLY_BYTES` caps the bytes per reply for JSON-encoded entries
/// from `Ok` results of `resolve`.
pub const MAX_CHAIN_REPLY_BYTES: usize = crate::dispatch::MAX_WIRE_BODY_BYTES / 8;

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
    /// until the chain changes. The row total's depends on the ids before it
    /// in the request, and stands for an id asked alone once the rows its own
    /// walks read pass the total.
    Unresolved,
    Resolved {
        /// The first id of the named id's own chain.
        first_id: String,
        /// The final id in the named id's supersession chain.
        head_id: String,
        /// The first id of the head's chain.
        head_first_id: String,
        /// The head's `source_revision`.
        head_revision: i64,
        head_live: bool,
        /// The head's caution, as the function `caution` maps it; left out for a head
        /// with no caution.
        #[serde(skip_serializing_if = "Option::is_none")]
        caution: Option<Caution>,
    },
}

/// The caution a label names: the portable contract's label words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Caution {
    Inferred,
    Outdated,
    Disputed,
}

/// The caution of a head the explicit-search surface serves as `served`,
/// whose own latest admission holds `disposition`: a head served with a label
/// is `disputed` where its own disposition is disputed, `outdated` where it is
/// stale, and `inferred` otherwise, as for a head active below verified
/// maturity or labeled through its lineage alone. A head served with no label
/// or hidden has none. No live head of a store the daemon wrote holds
/// `superseded`, so it has no word of its own.
pub(crate) fn caution(
    served: SurfaceVisibility,
    disposition: Option<Disposition>,
) -> Option<Caution> {
    if served != SurfaceVisibility::Labeled {
        return None;
    }
    Some(match disposition {
        Some(Disposition::Disputed) => Caution::Disputed,
        Some(Disposition::Stale) => Caution::Outdated,
        Some(
            Disposition::Active
            | Disposition::Superseded
            | Disposition::Rejected
            | Disposition::Contradicted
            | Disposition::Quarantined,
        )
        | None => Caution::Inferred,
    })
}

/// The caution of `head`, read at the preview's state: the surface's verdict
/// as the commit route takes it, then the head's own admission for a labeled
/// head alone. A head that is not live has none. Each read names the head
/// alone and stands outside the walks' row total.
fn head_caution(
    envelope: &Envelope<'_>,
    scope: ScopeTermFilter<'_>,
    head: &ObjectState,
) -> Result<Option<Caution>, KernelError> {
    if head.object.invalidated_commit_seq.is_some() {
        return Ok(None);
    }
    let head_id = head.object.object_id.as_str();
    let Some(row) = envelope
        .served_rows_for(&[head_id], Some(scope))?
        .remove(head_id)
    else {
        return Ok(reject_secret_text(head_id)
            .is_err()
            .then_some(Caution::Disputed));
    };
    let served = row.visibility(Surface::ExplicitSearch);
    let disposition = if served == SurfaceVisibility::Labeled {
        match envelope.subject_admission(head_id) {
            Ok(own) => own.map(|(own, _)| own.disposition),
            Err(KernelError::AdmissionPolicy) => return Ok(Some(Caution::Disputed)),
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    Ok(caution(served, disposition))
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
    /// closes, so a first id never changes. The step reads, and the row total
    /// counts, every row whose link names the current object, whatever its
    /// scope: on a store the daemon wrote these are the bound project's rows,
    /// because the commit route admits a supersession only between objects
    /// that pass the same project's scope test. A writer that links objects of
    /// two projects would let another project's rows spend this total.
    Backward,
}

/// The walks' bounds: hops for each walk, the rows left to the request, and
/// the bytes left for JSON-encoded entries from `Ok` results of `resolve`.
pub(crate) struct Bounds {
    pub(crate) max_hops: usize,
    pub(crate) rows: usize,
    pub(crate) reply_bytes: usize,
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
            Direction::Backward => {
                let SupersessionPredecessors::Read(predecessors) = envelope
                    .supersession_predecessors(
                        &current.object.object_id,
                        current.object.created_commit_seq,
                        &mut bounds.rows,
                    )?
                else {
                    return Err(Stop::RowsSpent);
                };
                match <[String; 1]>::try_from(predecessors) {
                    Ok([previous]) => Some(previous),
                    Err(merged) => {
                        for object_id in &merged {
                            member(envelope, filter, bounds, object_id)?;
                        }
                        None
                    }
                }
            }
        };
        let Some(next) = next else {
            return Ok(current);
        };
        if hops == bounds.max_hops {
            return Err(Stop::HopBound);
        }
        hops += 1;
        current = member(envelope, filter, bounds, &next)?;
    }
}

fn member(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    object_id: &str,
) -> Result<ObjectState, Stop> {
    bounds.rows = bounds.rows.checked_sub(1).ok_or(Stop::RowsSpent)?;
    in_project(envelope, filter, object_id)?.ok_or(Stop::Outside)
}

/// The resolved entry of `named`: its head, then its own first id, then the
/// head's, then the head's caution.
fn resolve(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    scope: ScopeTermFilter<'_>,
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
    let caution = head_caution(envelope, scope, &head)?;
    Ok(ChainEntry::Resolved {
        first_id,
        head_id: head.object.object_id,
        head_first_id,
        head_revision: head.object.source_revision,
        head_live: head.object.invalidated_commit_seq.is_none(),
        caution,
    })
}

/// The entries of `ids` in request order, for the bound `project`. Each id's
/// scope test comes before any walk, also once the row total is spent, so a
/// foreign id answers `absent` wherever it stands in the request.
pub(crate) fn chain_entries(
    envelope: &Envelope<'_>,
    project: &ProjectBinding,
    ids: &[String],
    mut bounds: Bounds,
) -> Result<Vec<ChainEntry>, KernelError> {
    let mut filter = ScopeFilter::new(project);
    let scope = project.scope_term();
    let mut spent = false;
    ids.iter()
        .map(|object_id| {
            let Some(named) = in_project(envelope, &mut filter, object_id)? else {
                return Ok(ChainEntry::Absent);
            };
            if spent {
                return Ok(ChainEntry::Unresolved);
            }
            let entry = match resolve(envelope, &mut filter, scope, &mut bounds, named) {
                Ok(entry) => entry,
                Err(Stop::Outside) => return Ok(ChainEntry::Absent),
                Err(Stop::HopBound) => return Ok(ChainEntry::Unresolved),
                Err(Stop::RowsSpent) => {
                    spent = true;
                    return Ok(ChainEntry::Unresolved);
                }
                Err(Stop::Kernel(error)) => return Err(error),
            };
            let encoded = serde_json::to_vec(&entry).map_or(usize::MAX, |bytes| bytes.len());
            match bounds.reply_bytes.checked_sub(encoded) {
                Some(left) => {
                    bounds.reply_bytes = left;
                    Ok(entry)
                }
                None => {
                    spent = true;
                    Ok(ChainEntry::Unresolved)
                }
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
            let bounds = Bounds {
                max_hops: MAX_CHAIN_HOPS,
                rows: MAX_CHAIN_ROWS,
                reply_bytes: MAX_CHAIN_REPLY_BYTES,
            };
            store.preview(Instant::now() + READER_WAIT, |preview| {
                chain_entries(preview, &project, &parsed.ids, bounds)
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
