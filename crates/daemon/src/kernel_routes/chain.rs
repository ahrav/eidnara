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
//!
//! The route keeps a memo of where earlier walks led (`ChainMemo`), in the
//! daemon's memory alone, so a walk that reaches an object an earlier walk
//! started from takes that walk's result in place of its hops. The memo holds
//! ids and counts and nothing of a head's state: each request loads the head
//! it names and reads its revision, its liveness and its caution at its own
//! state. A jump is charged the hops and the rows of the walk it stands for,
//! so a request's entries are the plain walk's, under every bound.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use context_core::redaction::reject_secret_text;
use host_runtime::RouteHandle;
use kernel::{
    CommitReadIncarnation, Disposition, Envelope, KernelError, ObjectState,
    SupersessionPredecessors, Surface, SurfaceVisibility,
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

/// Jumps the memo holds before the one remembered first leaves.
const MEMO_JUMPS: usize = 16_384;

/// The bytes of an id a jump may hold, the most a key of the portable contract
/// has; a walk from or to a longer id is walked again each time.
const MEMO_ID_BYTES: usize = 512;

/// The scope ids a jump may rest on; a walk that rests on more is walked again
/// each time. A chain the commit route wrote rests on one, its project's.
const MEMO_SCOPES: usize = 4;

/// The bytes of one scope id a jump may hold; a project's scope id has 72.
const MEMO_SCOPE_BYTES: usize = 128;

/// Where a walk that ran to its end led and what it charged, for the walk
/// that next reaches its start.
#[derive(Debug, Clone)]
struct Jump {
    /// Backward, the first id the walk ended at. Forward, the object the walk
    /// ended at, which had no link then.
    to: String,
    /// The hops from the start to `to`, one at least.
    hops: usize,
    /// The rows of the request's total the hops charged. Forward, one for each
    /// hop, the load of the object it steps onto. Backward, what the walk
    /// charged behind its start's own predecessor read: for each hop the load
    /// of the object it steps onto and that object's predecessor read, and at
    /// the end the loads of a merge's predecessors.
    rows: usize,
    /// The scope id of each object the hops rest on: `to`, each object
    /// between, and each predecessor of a merge a backward walk ended at.
    scopes: Arc<[String]>,
}

/// The walks' memo: for one incarnation of the store and each project, where
/// the forward and the backward walk of that project's requests from an object
/// led.
///
/// A jump holds what neither the registry nor the kernel's writers take back.
/// The registry's triggers refuse a deleted row and a changed link or commit
/// sequence, so the hops forward from an object with a link stand, and so does
/// the one object that a commit superseded into the object it created. A
/// writer links a row only to a row that is live then, so the rows that link
/// to an object stand once it is invalidated, and every object a backward
/// walk steps onto is invalidated: its predecessor read charges the same rows
/// at each walk.
///
/// What does change is read at each use. The rows that link to a walk's start
/// are read and charged as they stand, since a live start can gain a fold. The
/// object a forward jump leads to is loaded, and the walk goes on from it
/// where it has gained a link. A scope's terms are the store's to change, so
/// a walk takes a jump only where the request's scope filter accepts each
/// scope id the jump rests on. A walk charges a jump's rows and hops to the
/// request as the hops themselves would, and a jump that passes a bound stops
/// the walk as that bound stops the plain one, so the entries of a request are
/// the plain walk's whatever the memo holds.
///
/// The memo belongs to the store in the coordinator's slot and is emptied when
/// the slot changes hands. A request that reads another incarnation than the
/// memo's, as a start or a restore leaves behind, empties it before its first
/// walk.
#[derive(Debug, Default)]
pub(crate) struct ChainMemo {
    incarnation: Option<CommitReadIncarnation>,
    /// By project digest, the forward and the backward jumps of that project's
    /// walks by start id, at the index of their [`Direction`].
    projects: HashMap<Arc<str>, [HashMap<String, Jump>; 2]>,
    /// The project and the start of each jump held, in the order first
    /// remembered.
    order: VecDeque<(Arc<str>, Direction, String)>,
    /// How many jumps walks have taken, so a test can tell a walk that took
    /// one from a walk that read each hop.
    #[cfg(test)]
    taken: usize,
}

impl ChainMemo {
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// Holds `jump` as `project`'s walk from `object_id`; a later walk of the
    /// project from the same start replaces it and keeps its place in the
    /// order.
    fn remember(&mut self, project: &Arc<str>, direction: Direction, object_id: &str, jump: Jump) {
        let jumps = &mut self.projects.entry(Arc::clone(project)).or_default()[direction as usize];
        if jumps.insert(object_id.to_owned(), jump).is_some() {
            return;
        }
        self.order
            .push_back((Arc::clone(project), direction, object_id.to_owned()));
        while self.order.len() > MEMO_JUMPS {
            let Some((project, direction, object_id)) = self.order.pop_front() else {
                break;
            };
            if let Some(jumps) = self.projects.get_mut(&project) {
                jumps[direction as usize].remove(&object_id);
                if jumps.iter().all(HashMap::is_empty) {
                    self.projects.remove(&project);
                }
            }
        }
    }

    /// The jumps held and the jumps taken so far.
    #[cfg(test)]
    pub(crate) fn held_and_taken(&self) -> (usize, usize) {
        (self.order.len(), self.taken)
    }
}

/// One request's use of the store's memo: the jumps of the bound project's
/// own walks, so no project's lookups shorten another's.
pub(crate) struct Recall<'a> {
    memo: &'a Mutex<ChainMemo>,
    project: Arc<str>,
}

impl<'a> Recall<'a> {
    /// The memo for a request of `project` that reads `incarnation`, emptied
    /// first where it holds another incarnation's jumps. The caller holds its
    /// reader from before this call to its last read, so no restore comes
    /// between the two.
    pub(crate) fn of(
        memo: &'a Mutex<ChainMemo>,
        incarnation: CommitReadIncarnation,
        project: &ProjectBinding,
    ) -> Self {
        let mut held = Self::lock(memo);
        if held.incarnation != Some(incarnation) {
            held.clear();
            held.incarnation = Some(incarnation);
        }
        Self {
            memo,
            project: Arc::from(project.digest()),
        }
    }

    /// A panic under the guard leaves whole jumps behind, since each change is
    /// one insert or one removal, so the memo stays usable.
    fn lock(memo: &Mutex<ChainMemo>) -> MutexGuard<'_, ChainMemo> {
        memo.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The jump the project's walks hold from `object_id` for a walk `hops`
    /// hops from its start, where the request's filter accepts each scope id
    /// it rests on and its hops and rows fit `bounds`. The verdicts were the
    /// project's own when the jump was left and are read again here, since a
    /// scope's terms are the store's to change.
    ///
    /// A jump whose rows alone pass what the request has left stops the walk
    /// as spent, and one whose hops alone pass the hop bound stops it at that
    /// bound: the hops it stands for charge those rows and take those hops,
    /// so the plain walk stops the same way, somewhere along them. Where both
    /// pass, the jump is not taken and the walk goes on hop by hop, so the
    /// bound it meets first decides.
    fn jump(
        &self,
        envelope: &Envelope<'_>,
        filter: &mut ScopeFilter,
        direction: Direction,
        object_id: &str,
        hops: usize,
        bounds: &Bounds,
    ) -> Result<Option<Jump>, Stop> {
        let held = Self::lock(self.memo)
            .projects
            .get(&*self.project)
            .and_then(|jumps| jumps[direction as usize].get(object_id))
            .cloned();
        let Some(jump) = held else {
            return Ok(None);
        };
        for scope_id in jump.scopes.iter() {
            let accepted = filter.matches(Some(scope_id), &mut |scope_id| {
                envelope.scope_terms(scope_id)
            })?;
            if !accepted {
                return Ok(None);
            }
        }
        let within_hops = hops.saturating_add(jump.hops) <= bounds.max_hops;
        match (within_hops, jump.rows <= bounds.rows) {
            (true, true) => {
                #[cfg(test)]
                {
                    Self::lock(self.memo).taken += 1;
                }
                Ok(Some(jump))
            }
            (true, false) => Err(Stop::Spent),
            (false, true) => Err(Stop::HopBound),
            (false, false) => Ok(None),
        }
    }

    /// Holds `jump` as the walk from `object_id`, where its ids and scope ids
    /// are within the memo's bounds.
    fn remember(&self, direction: Direction, object_id: &str, jump: Jump) {
        let held = object_id.len() <= MEMO_ID_BYTES
            && jump.to.len() <= MEMO_ID_BYTES
            && jump.scopes.len() <= MEMO_SCOPES
            && jump
                .scopes
                .iter()
                .all(|scope| scope.len() <= MEMO_SCOPE_BYTES);
        if held {
            Self::lock(self.memo).remember(&self.project, direction, object_id, jump);
        }
    }
}

/// Adds `scope_id` to the scope ids a walk rests on, once.
fn rest_on(rested: &mut Vec<String>, scope_id: Option<&String>) {
    if let Some(scope_id) = scope_id
        && !rested.contains(scope_id)
    {
        rested.push(scope_id.clone());
    }
}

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
/// on the head by its id alone, since the walk has scope-tested it, then the
/// head's own admission for a labeled head alone. A head that is not live has
/// none. Each read names the head alone and stands outside the walks' row
/// total.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

/// Walks forward from `start` ([`Direction::Forward`]) to the object that has
/// no link. Each object the walk steps onto is scope-tested, and its load is
/// one row of the request's total. Where `recall` holds the walk from an
/// object reached, the walk charges that walk's hops and rows and loads the
/// object it ended at, as the last of those rows, then goes on from it.
fn head_of(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    recall: Option<&Recall<'_>>,
    start: ObjectState,
) -> Result<ObjectState, Stop> {
    let start_id = start.object.object_id.clone();
    let mut rested = Vec::new();
    let mut current = start;
    let mut hops: usize = 0;
    while let Some(next) = current.object.superseded_by.clone() {
        let held = match recall {
            Some(recall) => {
                let from = &current.object.object_id;
                recall.jump(envelope, filter, Direction::Forward, from, hops, bounds)?
            }
            None => None,
        };
        let next = match held {
            Some(jump) => {
                hops += jump.hops;
                bounds.rows -= jump.rows - 1;
                for scope_id in jump.scopes.iter() {
                    rest_on(&mut rested, Some(scope_id));
                }
                jump.to
            }
            None => {
                if hops == bounds.max_hops {
                    return Err(Stop::HopBound);
                }
                hops += 1;
                next
            }
        };
        current = member(envelope, filter, bounds, &next)?;
        rest_on(&mut rested, current.scope_id.as_ref());
    }
    if let Some(recall) = recall
        && hops > 0
    {
        let jump = Jump {
            to: current.object.object_id.clone(),
            hops,
            rows: hops,
            scopes: rested.into(),
        };
        recall.remember(Direction::Forward, &start_id, jump);
    }
    Ok(current)
}

/// Walks backward from `start` ([`Direction::Backward`]) and answers the id
/// the walk ends at: `start`'s first id. Each object the walk steps onto, and
/// each predecessor of a merge it ends at, is scope-tested, and its load is
/// one row of the request's total. The rows that link to each object reached
/// are read and charged first, the start's among them. Where `recall` then
/// holds the walk from that object, the walk charges that walk's hops and
/// rows and ends at its first id.
fn first_id_of(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    recall: Option<&Recall<'_>>,
    start: ObjectState,
) -> Result<String, Stop> {
    let start_id = start.object.object_id.clone();
    let mut rested = Vec::new();
    let mut current = start;
    let mut hops: usize = 0;
    // The rows the request had left once the start's own predecessors were read.
    let mut left_behind_start = None;
    let first_id = loop {
        let Some(next) = sole_predecessor(envelope, filter, bounds, &current, &mut rested)? else {
            break current.object.object_id;
        };
        left_behind_start.get_or_insert(bounds.rows);
        let held = match recall {
            Some(recall) => {
                let from = &current.object.object_id;
                recall.jump(envelope, filter, Direction::Backward, from, hops, bounds)?
            }
            None => None,
        };
        if let Some(jump) = held {
            bounds.rows -= jump.rows;
            if hops == 0 {
                return Ok(jump.to);
            }
            hops += jump.hops;
            for scope_id in jump.scopes.iter() {
                rest_on(&mut rested, Some(scope_id));
            }
            break jump.to;
        }
        if hops == bounds.max_hops {
            return Err(Stop::HopBound);
        }
        hops += 1;
        current = member(envelope, filter, bounds, &next)?;
        rest_on(&mut rested, current.scope_id.as_ref());
    };
    if let (Some(recall), Some(left)) = (recall, left_behind_start) {
        let jump = Jump {
            to: first_id.clone(),
            hops,
            rows: left - bounds.rows,
            scopes: rested.into(),
        };
        recall.remember(Direction::Backward, &start_id, jump);
    }
    Ok(first_id)
}

/// The one object superseded into `current` by the commit that created it,
/// or `None` where that commit superseded none or several. The predecessors
/// of a merge end the walk, and each is loaded, counted and scope-tested
/// first, since the first id rests on each of them; `rested` gains the scope
/// id of each.
fn sole_predecessor(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    bounds: &mut Bounds,
    current: &ObjectState,
    rested: &mut Vec<String>,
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
        let predecessor = member(envelope, filter, bounds, object_id)?;
        rest_on(rested, predecessor.scope_id.as_ref());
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
    recall: Option<&Recall<'_>>,
    named: ObjectState,
) -> Result<ChainEntry, Stop> {
    let head = head_of(envelope, filter, bounds, recall, named.clone())?;
    let same = head.object.object_id == named.object.object_id;
    let first_id = first_id_of(envelope, filter, bounds, recall, named)?;
    let head_first_id = if same {
        first_id.clone()
    } else {
        first_id_of(envelope, filter, bounds, recall, head.clone())?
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
/// foreign id answers `absent` wherever it stands in the request. With
/// `recall`, a walk takes the jumps the memo holds and leaves its own.
pub(crate) fn chain_entries(
    envelope: &Envelope<'_>,
    filter: &mut ScopeFilter,
    ids: &[String],
    mut bounds: Bounds,
    recall: Option<&Recall<'_>>,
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
            let entry = resolve(envelope, filter, &mut bounds, recall, named).and_then(|entry| {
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
        let coordinator = self.kernel.clone();
        let result = blocking(move || {
            let mut filter = ScopeFilter::new(&project);
            let bounds = Bounds {
                max_hops: MAX_CHAIN_HOPS,
                rows: MAX_CHAIN_ROWS,
                reply_bytes: MAX_CHAIN_REPLY_BYTES,
            };
            store.preview(Instant::now() + READER_WAIT, |preview| {
                let recall = Recall::of(coordinator.chain_memo(), store.incarnation(), &project);
                chain_entries(preview, &mut filter, &parsed.ids, bounds, Some(&recall))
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
