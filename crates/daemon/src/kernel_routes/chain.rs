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
use kernel::{Envelope, KernelError, SupersessionPredecessors, SupersessionRow};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::commit::names_bound_project;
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
/// `unresolved`. A product writer grows a chain by ordinary work (the
/// failed-command recorder supersedes a command's live record at each later
/// failure it records), and what the method promises inside its bounds is
/// narrower than the bounds: every id resolves when it is asked first in a
/// request where the corrections from its own first id to the head it leads
/// to number at most 65,000, merges on the way included, each of up to 20
/// records, and its own entry fits the reply's byte cap
/// ([`MAX_CHAIN_REPLY_BYTES`]). A merge on the way is one correction of each
/// record it merges, and so is a fold; behind a fold the head belongs to a
/// chain with a first id of its own, and the corrections from that first id to
/// the head number at most 65,000 as well. Later folds into the members a
/// backward walk crosses spend the rows left over, each up to twice (see
/// [`MAX_CHAIN_ROWS`]).
pub const MAX_CHAIN_HOPS: usize = 65_536;

/// Registry rows the walks of one request read, past which the id being
/// walked and each remaining id of the bound project answer `unresolved`. A
/// backward step reads every row whose link names the object, and each later
/// fold into it adds one, so the hop bound alone leaves a request's reads
/// unbounded. A load of an object a walk steps onto is one row, and so is the
/// load of each predecessor of a merge a backward step meets, for its scope
/// test, and each linked row a backward step examines; a linked row met with
/// no row left ends the request's walks uncounted. The total bounds rows and
/// loads, not time: a row costs more the wider the ids it holds. An id reads
/// one row for each correction from it forward to its head, two for each from
/// it back to its own first id, and, unless it is its own head, two for each
/// from the head back to the head's first id; a first id made by merging `p`
/// records adds `2p` to each backward walk that reaches it. So an id of a
/// chain of `L` links with no fold or merge rows, named `k < L` links from its
/// first id, reads `3L + k` rows, and its head `2L`. And every id resolves
/// when it is asked first in a request where the corrections from its own
/// first id to the head it leads to number at most 65,000, merges on the way
/// included, each of up to 20 records, and, behind a fold on the way, those
/// from the head's first id to the head number no more, and its own entry
/// fits the reply's byte cap ([`MAX_CHAIN_REPLY_BYTES`]): no walk passes 65,000
/// hops, and the id reads at most 260,079 rows, one forward, 129,998 back and
/// 130,000 back from the head, with 40 at each first id. A row folded later
/// into a member costs one more row on each backward walk that crosses the
/// member, a fold on the way among them, and the 2,065 rows left hold such
/// rows.
pub const MAX_CHAIN_ROWS: usize = 262_144;

// The costliest member of a plain chain at the hop bound, the one below its
// head, reads `4L - 1` rows; the promise's costliest id reads 260,079 rows and
// leaves 2,065 for later folds, and a record merged into a first id that
// 65,000 corrections follow, one correction past the promise, walks 65,001
// hops.
const _: () = assert!(
    4 * MAX_CHAIN_HOPS <= MAX_CHAIN_ROWS,
    "a plain chain at the hop bound must resolve from each member asked first"
);
const _: () = assert!(
    4 * 65_000 - 1 + 4 * 20 + 2_065 <= MAX_CHAIN_ROWS && 65_001 <= MAX_CHAIN_HOPS,
    "the documented promise and the rows it leaves for later folds must fit the row total, and its walks the hop bound"
);

/// The bytes the resolved entries of one reply take, encoded as JSON: one
/// eighth of the wire cap, the share `kernel.read` gives its rows. The entry
/// that passes it and each remaining id of the bound project answer
/// `unresolved`, each after its own scope test.
pub const MAX_CHAIN_REPLY_BYTES: usize = crate::dispatch::MAX_WIRE_BODY_BYTES / 8;

/// How long the route waits for a pooled reader.
const READER_WAIT: Duration = Duration::from_secs(5);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainRequest {
    ids: Vec<String>,
}

/// One requested id's answer. `Absent` is the answer for an id the registry
/// never held, an id outside the bound project or of a row with no scope, and
/// an id whose chain steps outside it, also through a predecessor of a merge,
/// so no entry tells one of them from another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum ChainEntry {
    Absent,
    /// A walk passed its hop bound, or the request's walks passed their row
    /// total, or the reply's entries passed its byte cap; the entry carries no
    /// chain fact. A stop of the named id's forward walk or of its own
    /// backward walk at the hop bound stands for good, since a chain only
    /// grows; one of the head's backward walk can end when a later fold or
    /// merge changes what stands behind the head the id leads to. The row
    /// total's and the byte cap's causes depend on the ids before it in the
    /// request, and stand for an id asked alone once the rows its own walks
    /// read, or its own entry's bytes, pass the total or the cap.
    Unresolved,
    /// The id's chain. `head_first_id` is where the final head's own backward
    /// walk ends. It differs from `first_id` only where the way from the named
    /// id to that head crosses a merge or a fold: the head's backward walk then
    /// ends past the last of them, at that merge's survivor or at the first id
    /// of the chain the fold's survivor belongs to.
    Resolved {
        /// The first id of the named id's own chain.
        first_id: String,
        /// The final id in the named id's supersession chain.
        head_id: String,
        /// The first id of the head's chain.
        head_first_id: String,
        /// The head's `source_revision`.
        head_revision: i64,
        /// Whether the head has no invalidating commit. Whether a read surface
        /// serves it is `kernel.read`'s.
        head_live: bool,
    },
}

/// Why a walk ended short of its end, or why a resolved entry did not fit the
/// reply. `Outside` and `HopBound` settle the id being walked alone, as
/// `absent` and as `unresolved`; `Spent` answers `unresolved` for that id and
/// leaves each later id of the bound project `unresolved` too; a kernel error
/// fails the request.
enum Stop {
    Outside,
    HopBound,
    /// The request's row total or the reply's byte cap ran out; it holds for
    /// the rest of the request.
    Spent,
    Kernel(KernelError),
}

impl From<KernelError> for Stop {
    fn from(error: KernelError) -> Self {
        Self::Kernel(error)
    }
}

/// The walks' bounds: hops for each walk, the rows left to the request, and
/// the bytes left for JSON-encoded entries from `Ok` results of `resolve`.
pub(crate) struct Bounds {
    pub(crate) max_hops: usize,
    pub(crate) rows: usize,
    pub(crate) reply_bytes: usize,
}

/// The supersession columns of `object_id` when it passes the bound project's
/// scope test, else `None`: an unwritten or foreign object, and an object of a
/// row with no scope, answer for this id alone instead of refusing the
/// request, as the `NotFound` of the commit route's scoped object-state test
/// would. The test is that route's, on the scope the kernel reads for both.
fn in_project(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    object_id: &str,
) -> Result<Option<SupersessionRow>, KernelError> {
    let Some(row) = envelope.supersession_row(object_id)? else {
        return Ok(None);
    };
    Ok(names_bound_project(envelope, filter, row.scope_id.as_deref())?.then_some(row))
}

/// Walks from `named` along the supersession link to the object that has
/// none, the head, and returns its id and columns. Each object the walk steps
/// onto is scope-tested, and its load is one row of the request's total.
fn walk_to_head(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    named_id: &str,
    named: SupersessionRow,
) -> Result<(String, SupersessionRow), Stop> {
    let mut current = (named_id.to_string(), named);
    let mut hops = 0;
    while let Some(next) = current.1.superseded_by.take() {
        if hops == bounds.max_hops {
            return Err(Stop::HopBound);
        }
        hops += 1;
        bounds.rows = bounds.rows.checked_sub(1).ok_or(Stop::Spent)?;
        let row = in_project(envelope, filter, &next)?.ok_or(Stop::Outside)?;
        current = (next, row);
    }
    Ok(current)
}

/// Where the backward walk from an object ends, in how many hops, and the
/// rows it charges after the rows that link to the object itself.
struct Back {
    first_id: String,
    hops: usize,
    rows: usize,
}

/// Walks back from `object_id`, created at `created_commit_seq`, while exactly
/// one object was superseded into the current one by the commit that created
/// it, to the id the walk ends at, the first id. That count is fixed once the
/// creating commit closes, so a first id never changes. Each step
/// examines, and the row total counts, each row whose link names the current
/// object, whatever its scope, until the total runs out: on a store the daemon
/// wrote these are the bound project's rows, because the commit route admits a
/// supersession only between objects that pass the same project's scope test.
/// A writer that links objects of two projects would let another project's
/// rows spend this total. The object the walk steps onto, and each
/// predecessor of a merge, which ends the walk, is one more row of the total
/// and is scope-tested, since the first id rests on each of them; the kernel's
/// read of the linked rows returns their scopes, so the walk loads none of
/// them again.
///
/// `walked` names an object this request has walked back from and what that
/// walk found. A walk that steps onto it reads the rows that link to it, as
/// it would anyway, and then takes the earlier walk's end and charges its
/// rows in place of walking the same links again, where its own hops and the
/// earlier walk's fit the hop bound together; it answers and spends what the
/// walk on would.
fn walk_to_first_id(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    object_id: &str,
    created_commit_seq: i64,
    walked: Option<(&str, &Back)>,
) -> Result<Back, Stop> {
    let mut current = (object_id.to_string(), created_commit_seq);
    let mut hops = 0;
    let mut rows_after_own_links = None;
    loop {
        let SupersessionPredecessors::Read(mut predecessors) =
            envelope.supersession_predecessors(&current.0, current.1, &mut bounds.rows)?
        else {
            return Err(Stop::Spent);
        };
        let after = *rows_after_own_links.get_or_insert(bounds.rows);
        if let Some((_, back)) =
            walked.filter(|(id, back)| *id == current.0 && hops + back.hops <= bounds.max_hops)
        {
            bounds.rows = bounds.rows.checked_sub(back.rows).ok_or(Stop::Spent)?;
            return Ok(Back {
                first_id: back.first_id.clone(),
                hops: hops + back.hops,
                rows: after - bounds.rows,
            });
        }
        let sole = predecessors.len() == 1;
        if sole && hops == bounds.max_hops {
            return Err(Stop::HopBound);
        }
        for predecessor in &predecessors {
            bounds.rows = bounds.rows.checked_sub(1).ok_or(Stop::Spent)?;
            if !names_bound_project(envelope, filter, predecessor.scope_id.as_deref())? {
                return Err(Stop::Outside);
            }
        }
        let Some(predecessor) = predecessors.pop().filter(|_| sole) else {
            return Ok(Back {
                first_id: current.0,
                hops,
                rows: after - bounds.rows,
            });
        };
        hops += 1;
        current = (predecessor.object_id, predecessor.created_commit_seq);
    }
}

/// The resolved entry of `named_id`: its head, then its own first id, then
/// the head's.
fn resolve(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    named_id: &str,
    named: SupersessionRow,
) -> Result<ChainEntry, Stop> {
    let created = named.created_commit_seq;
    let (head_id, head) = walk_to_head(envelope, filter, bounds, named_id, named)?;
    let own = walk_to_first_id(envelope, filter, bounds, named_id, created, None)?;
    let head_first_id = if head_id == named_id {
        own.first_id.clone()
    } else {
        let walked = Some((named_id, &own));
        walk_to_first_id(
            envelope,
            filter,
            bounds,
            &head_id,
            head.created_commit_seq,
            walked,
        )?
        .first_id
    };
    Ok(ChainEntry::Resolved {
        first_id: own.first_id,
        head_id,
        head_first_id,
        head_revision: head.source_revision,
        head_live: head.invalidated_commit_seq.is_none(),
    })
}

/// The entries of `ids` in request order. Each id's scope test comes before
/// any walk, also once the row total or the reply's byte cap is spent, so a
/// foreign id answers `absent` wherever it stands in the request.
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
            let entry =
                resolve(envelope, filter, &mut bounds, object_id, named).and_then(|entry| {
                    let encoded = crate::dispatch::measure_serialize(&entry).unwrap_or(usize::MAX);
                    bounds.reply_bytes =
                        bounds.reply_bytes.checked_sub(encoded).ok_or(Stop::Spent)?;
                    Ok(entry)
                });
            match entry {
                Ok(entry) => Ok(entry),
                Err(Stop::Outside) => Ok(ChainEntry::Absent),
                Err(Stop::HopBound) => Ok(ChainEntry::Unresolved),
                Err(Stop::Spent) => {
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
                reply_bytes: MAX_CHAIN_REPLY_BYTES,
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
