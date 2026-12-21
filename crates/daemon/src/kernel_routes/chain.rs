//! `kernel.chain`: which correction chain each named object belongs to, for
//! the bound project alone. The route reads on a pooled reader inside the
//! kernel store's read preview, so a lookup appends nothing to the commit log.
//!
//! The answer holds one entry for each position of `ids`, in request order,
//! so a repeated id is answered at each of its positions. An entry's walks
//! apply the bound project's scope test alone: a surface's visibility is
//! `kernel.read`'s, so a caller serves or names a head once `kernel.read`
//! returns its row. A resolved entry also names its head's caution, read at
//! the same state; `head_caution` states the order of its reads.

use context_core::redaction::reject_secret_text;
use kernel::{
    Disposition, Envelope, KernelError, ObjectState, SupersessionPredecessors, Surface,
    SurfaceVisibility,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::commit::scoped_object_state;
use super::project::ScopeFilter;
use super::{KernelOutcome, kernel_response, read_unit, state_only};
use crate::HandlerCore;
use crate::dispatch::PreparedOutcome;
use crate::transform_unit::PassEntry;

const OPERATION: &str = "kernel.chain";

/// Ids per request; a list outside 1 to this many is refused as invalid
/// parameters before any store work, the form `kernel.read` refuses an id
/// filter over its bound with.
pub const MAX_CHAIN_IDS: usize = 64;

/// Hops one walk takes, for each id and each direction, before the id answers
/// `unresolved`. A product writer grows a chain by ordinary work (the
/// failed-command recorder supersedes a command's live record at each later
/// failure it records), and what the method promises inside its bounds is
/// narrower than the bounds: [`MAX_CHAIN_ROWS`] states the promise, under
/// which no walk passes 65,000 hops. A merge on the way is one correction of
/// each record it merges, and so is a fold; behind a fold the head belongs to
/// a chain with a first id of its own.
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
/// from the head's first id to the head number no more, the merge that made
/// its own first id and the one that made the head's first id each merged at
/// most 20 records, the latter also where it lies off the id's way behind a
/// fold, and its own entry fits the reply's byte cap
/// ([`MAX_CHAIN_REPLY_BYTES`]): no walk passes 65,000 hops, and the id reads
/// at most 260,079 rows before fold rows, one forward, 129,998 back and
/// 130,000 back from the head, with 40 at each first id. A row folded later
/// into a member costs one more row on each backward walk that crosses the
/// member, a fold on the way among them, and both backward walks share the
/// 2,065 rows left: every such id resolves with up to 1,032 fold rows on its
/// two backward walks, and the condition is sufficient, so an id outside it
/// that fits the bounds resolves too. The head of 64,999 corrections begun at
/// a merge of 20, folded into the head of 65,000 begun at another, reads
/// 260,080 rows.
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainRequest {
    ids: Vec<String>,
}

/// One requested id's answer. `Absent` is the answer for an id the registry
/// never held, an id outside the bound project or of a row with no scope, and
/// an id whose chain steps outside it, also through a predecessor of a merge,
/// so no `absent` entry tells one of them from another. An id of the bound
/// project whose chain steps outside it answers `absent` only where its walks
/// run. The walks share the request's row budget of [`MAX_CHAIN_ROWS`], and a
/// foreign or unwritten id draws zero rows. Such an id answers `unresolved`
/// when the walks require more rows than the request's shared row budget
/// allows, or when a preceding entry exceeds the row budget or the byte cap
/// ([`chain_entries`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum ChainEntry {
    Absent,
    /// A walk passed its hop bound, or the request's walks passed their row
    /// total, or the reply's entries passed its byte cap; the entry carries no
    /// chain fact. A stop of the named id's forward walk at the hop bound
    /// stands for good, since a chain only grows, and one of its own backward
    /// walk stands while its forward walk stays inside the project; one of the
    /// head's backward walk can end when a later fold or
    /// merge changes what stands behind the head the id leads to. The row
    /// total's and the byte cap's causes depend on the ids before it in the
    /// request. For an id asked alone, such a stop stands where the rows of its
    /// own walks, to its head and back to its own first id, pass the total, or
    /// the bytes of its own first id pass the cap, and can end where the rows
    /// or the bytes are its head's: those of the head's backward walk, and the
    /// head's members, which change once a later commit replaces, retires or
    /// relabels the head.
    ///
    /// The first walk that stops decides the entry, in the order forward, the
    /// named id's own backward walk, the head's backward walk. If the forward
    /// walk crosses into another project, it determines the entry as `absent`
    /// even when a backward walk would exceed the hop bound.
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
        /// The head's caution, as [`head_caution`] reads it; left out for a
        /// head with no caution.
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

/// The caution of `head`, read at the preview's state, in this order. A head
/// that is not live has none. The explicit-search surface is read by the
/// head's id alone, since the walk has scope-tested it, and that read omits
/// every id the redactor flags. A live head whose id the redactor flags has
/// `disputed`; the redactor flag takes precedence over `kernel.read`. If the
/// read returns no row for any other head, that head has no caution.
/// Unlabeled and hidden heads have no caution. A labeled head has `disputed`
/// where the loader refuses the head's latest own admission under another
/// policy revision or a class word this build does not know, whatever
/// disposition that admission stores. Otherwise, [`caution`] maps the
/// admission's word to the head's caution. Any other error of the admission's
/// read fails the request.
///
/// Each read falls outside the walks' row total: none for a head that is not
/// live, one for a head with no row or no label, and two for a labeled head.
/// The explicit-search read runs a second statement over any approvals named
/// by the head's latest own and lineage admissions.
fn head_caution(
    envelope: &Envelope<'_>,
    head: &ObjectState,
) -> Result<Option<Caution>, KernelError> {
    if head.object.invalidated_commit_seq.is_some() {
        return Ok(None);
    }
    let head_id = head.object.object_id.as_str();
    let Some(row) = envelope.served_rows_for(&[head_id], None)?.remove(head_id) else {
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

#[derive(Clone, Copy)]
enum Direction {
    /// Along the supersession link, to the object that has none.
    Forward,
    /// While exactly one object was superseded into the current one by the
    /// commit that created it. That count is fixed once the creating commit
    /// closes, so a first id never changes. The step examines, and the row
    /// total counts, each row whose link names the current object, whatever
    /// its scope, until the total runs out: on a store the daemon wrote these
    /// are the bound project's rows, because the commit route admits a
    /// supersession only between objects that pass the same project's scope
    /// test. A writer that links objects of two projects would let another
    /// project's rows spend this total.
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
/// test reports an unwritten or foreign object, and an object of a row with no
/// scope, as `NotFound`, which here answers for this id alone instead of
/// refusing the request.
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
/// steps onto, and each predecessor of a merge a backward step meets, is
/// scope-tested, and its load is one row of the request's total.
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
            Direction::Backward => sole_predecessor(envelope, filter, bounds, &current)?,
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

/// The one object superseded into `current` by the commit that created it,
/// or `None` where that commit superseded none or several. The predecessors
/// of a merge end the walk, and each is loaded, counted and scope-tested
/// first, since the first id rests on each of them.
fn sole_predecessor(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    current: &ObjectState,
) -> Result<Option<String>, Stop> {
    let SupersessionPredecessors::Read(mut predecessors) = envelope.supersession_predecessors(
        &current.object.object_id,
        current.object.created_commit_seq,
        &mut bounds.rows,
    )?
    else {
        return Err(Stop::Spent);
    };
    if predecessors.len() == 1 {
        return Ok(predecessors.pop());
    }
    for object_id in &predecessors {
        member(envelope, filter, bounds, object_id)?;
    }
    Ok(None)
}

/// Loads `object_id` for one row of the total and scope-tests it.
fn member(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    object_id: &str,
) -> Result<ObjectState, Stop> {
    bounds.rows = bounds.rows.checked_sub(1).ok_or(Stop::Spent)?;
    in_project(envelope, filter, object_id)?.ok_or(Stop::Outside)
}

/// The resolved entry of `named`: its head, then its own first id, then the
/// head's, then the head's caution.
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
    let caution = head_caution(envelope, &head)?;
    Ok(ChainEntry::Resolved {
        first_id,
        head_id: head.object.object_id,
        head_first_id,
        head_revision: head.object.source_revision,
        head_live: head.object.invalidated_commit_seq.is_none(),
        caution,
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
            let entry = resolve(envelope, filter, &mut bounds, named).and_then(|entry| {
                let encoded = crate::dispatch::measure_serialize(&entry).unwrap_or(usize::MAX);
                bounds.reply_bytes = bounds.reply_bytes.checked_sub(encoded).ok_or(Stop::Spent)?;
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
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, parsed) =
            match self.kernel_request::<ChainRequest>(entry.route, request, OPERATION) {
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
        // The lookup is one unit of the request: its wait for a reader and each statement of its walks end with
        // the request.
        read_unit(entry.runner, move |budget| {
            let mut filter = ScopeFilter::new(&project);
            let bounds = Bounds {
                max_hops: MAX_CHAIN_HOPS,
                rows: MAX_CHAIN_ROWS,
                reply_bytes: MAX_CHAIN_REPLY_BYTES,
            };
            let result = store.preview_within_budget(budget, |preview| {
                chain_entries(preview, &mut filter, &parsed.ids, bounds)
            });
            match result {
                Ok((_, chains)) => {
                    kernel_response(&KernelOutcome::Available, json!({ "chains": chains }))
                }
                Err(error) => state_only(KernelOutcome::from(error)),
            }
        })
        .await
    }
}

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
