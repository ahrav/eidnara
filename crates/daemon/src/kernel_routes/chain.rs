//! `kernel.chain`: which correction chain each named object belongs to, for
//! the bound project alone. The route reads on a pooled reader inside the
//! kernel store's read preview, so a lookup appends nothing to the commit log.
//!
//! The answer holds one entry for each position of `ids`, in request order,
//! so a repeated id is answered at each of its positions. An entry's walks
//! apply the bound project's scope test alone: a surface's visibility is
//! `kernel.read`'s, so a caller serves or names a head once `kernel.read`
//! returns its row. A resolved entry also names its head's caution and, where
//! the request asks, whether the surface serves no row of the head, read at
//! the same state; `head_caution` states the order of its reads.
//!
//! A lookup takes what earlier lookups walked from the daemon's memo
//! (`chain_memo`) and reads the links added since. Such a replay
//! answers what the walk would answer and spends the rows it would read, so
//! on a store the kernel's writers wrote a request's answer depends on the
//! store alone and never on what was looked up before; `chain_memo` states
//! what a replay reads again and what it rests on. The head's caution is
//! read anew in every request.

use std::sync::atomic::{AtomicBool, Ordering};

use context_core::redaction::reject_secret_text;
use host_runtime::reportln;
use kernel::{
    Disposition, Envelope, KernelError, Preview, ScopeListSlot, ScopesThatCanMatch,
    SupersessionPredecessor, SupersessionPredecessors, SupersessionRow, Surface, SurfaceVisibility,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::chain_memo::{Ahead, Back, MEMO_PROBE_HOPS, ProjectMemo, note_scope};
use super::commit::names_bound_project;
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

/// Registry rows the walks of one request are charged, past which the id
/// being walked and each remaining id of the bound project answer
/// `unresolved`. The rows are those the walks read with nothing remembered: a
/// walk replayed from the memo, and the part of the head's backward walk that
/// the named id's own walk covered, are charged the same rows unread. A
/// backward step reads every row whose link names the object, and each later
/// fold into it adds one, so the hop bound alone leaves a request's reads
/// unbounded. An object a walk steps onto is one row, and so is each
/// predecessor of a merge a backward step meets, for its scope test, and
/// each linked row a backward step examines; a linked row met with
/// no row left ends the request's walks uncounted. The total bounds rows,
/// not time: a row costs more the wider the ids it holds. An id is charged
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
/// The corrections that the portable contract's release 1 promises to follow, at which the portable gateway refuses
/// a further `correct`: the count that the figures of the promise above are worked from.
const PROMISED_CORRECTIONS: usize = portable_contract::RELEASE_1_CORRECTIONS_BOUND as usize;
const _: () = assert!(
    4 * PROMISED_CORRECTIONS - 1 + 4 * 20 + 2_065 <= MAX_CHAIN_ROWS
        // One hop more than the count, for a record merged into the first id, still fits a walk.
        && PROMISED_CORRECTIONS < MAX_CHAIN_HOPS,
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
    /// Whether each resolved entry is to say `head_hidden`; absent, none does.
    #[serde(default)]
    head_hidden: bool,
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
/// ([`chain_entries`]). On a route whose memory is off each id answers
/// `absent`, and no walk runs.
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
        /// The hops of the head's own backward walk, from the head to
        /// `head_first_id`: the corrections on the way from the record's first
        /// version to its head.
        head_hops: usize,
        /// Whether the head has no invalidating commit.
        head_live: bool,
        /// Whether the explicit-search surface serves no row of the live head, as
        /// [`head_standing`] reads it for a request that asks; left out otherwise.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        head_hidden: bool,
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

/// The caution of the head `head_id`, read at the preview's state, in this
/// order. A head that is not live has none. The explicit-search surface is
/// read by the head's id alone, since the walk has scope-tested it, and that
/// read omits every id the redactor flags. A live head whose id the redactor
/// flags has `disputed`; the redactor flag takes precedence over
/// `kernel.read`. If the read returns no row for any other head, that head
/// has no caution. Unlabeled and hidden heads have no caution. A labeled head
/// has `disputed` where the loader refuses the head's latest own admission
/// under another policy revision or a class word this build does not know,
/// whatever disposition that admission stores. Otherwise, [`caution`] maps the
/// admission's word to the head's caution. Any other error of the admission's
/// read fails the request.
///
/// Each read falls outside the walks' row total: none for a head that is not
/// live, one for a head with no row or no label, and two for a labeled head.
/// The explicit-search read runs a second statement over any approvals named
/// by the head's latest own and lineage admissions.
pub(crate) fn head_caution(
    envelope: &Envelope<'_>,
    head_id: &str,
    head: &SupersessionRow,
) -> Result<Option<Caution>, KernelError> {
    head_standing(envelope, head_id, head).map(|(_, caution)| caution)
}

/// Whether the explicit-search surface serves no row of the head `head_id`,
/// and the head's caution, by the reads and in the order that
/// [`head_caution`] states. The first holds for a live head whose id the
/// redactor does not flag and that the read by its id gives no row for or a
/// row the surface hides: on a store with no admission dated past its tip, a
/// `kernel.read` of the id at the tip serves no row of it.
fn head_standing(
    envelope: &Envelope<'_>,
    head_id: &str,
    head: &SupersessionRow,
) -> Result<(bool, Option<Caution>), KernelError> {
    if head.invalidated_commit_seq.is_some() {
        return Ok((false, None));
    }
    let Some(row) = envelope.served_rows_for(&[head_id], None)?.remove(head_id) else {
        let is_flagged = reject_secret_text(head_id).is_err();
        return Ok((!is_flagged, is_flagged.then_some(Caution::Disputed)));
    };
    let served = row.visibility(Surface::ExplicitSearch);
    let disposition = if served == SurfaceVisibility::Labeled {
        match envelope.subject_admission(head_id) {
            Ok(own) => own.map(|(own, _)| own.disposition),
            Err(KernelError::AdmissionPolicy) => return Ok((false, Some(Caution::Disputed))),
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    let is_hidden = served == SurfaceVisibility::Hidden;
    Ok((is_hidden, caution(served, disposition)))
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
#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    pub(crate) max_hops: usize,
    pub(crate) rows: usize,
    pub(crate) reply_bytes: usize,
}

/// The head a forward walk found.
struct Head {
    id: String,
    row: SupersessionRow,
    /// Hops from the named id.
    hops: usize,
    /// The scopes of the objects the walk stepped onto.
    scopes: Vec<String>,
    /// The member the memo held ahead of the named id, which the walk went on
    /// from.
    replayed_to: Option<String>,
}

/// The walks of one request: its snapshot, the bound project's scope test,
/// the bounds left to it, and the project's memo where the request has one.
struct Walks<'a, 'tx> {
    envelope: &'a Preview<'tx>,
    filter: &'a mut ScopeFilter,
    bounds: Bounds,
    memo: Option<&'a ProjectMemo<'a>>,
    /// The ids of the scopes that the route's own records stand under
    /// ([`ScopeFilter::own_scope_ids`]).
    own_scopes: Vec<String>,
    /// The route's slot for the lists of scopes its requests read by.
    lists: &'a ScopeListSlot,
    /// The scopes that can name the bound project, taken from the slot at the
    /// request's first id that the project's own scope does not hold; within,
    /// `None` where the slot keeps no lists for the request's snapshot.
    listed_scopes: Option<Option<ScopesThatCanMatch<'a>>>,
    /// Whether the request asks each resolved entry to say `head_hidden`.
    asked: bool,
}

impl Walks<'_, '_> {
    /// Whether a scope that can name the bound project may hold `object_id`,
    /// asked of no registry row, decision or observation: the route's own
    /// scopes, of which every decision and observation a route writes for it
    /// names one, by their ids, so also where their terms are damaged,
    /// and where those miss each listed scope, the scopes whose project term
    /// the listing does not rule out. `true` also where the slot keeps no
    /// lists, which leaves the id to the read by the id and its scope test.
    fn may_be_held(&mut self, object_id: &str) -> Result<bool, KernelError> {
        for own_scope in &self.own_scopes {
            if self.envelope.scope_holds_object(own_scope, object_id)? {
                return Ok(true);
            }
        }
        let scopes = match &self.listed_scopes {
            Some(scopes) => scopes,
            None => {
                let term = self.filter.scope_term();
                let listed = self.envelope.scopes_that_can_match(term, self.lists)?;
                self.listed_scopes.insert(listed)
            }
        };
        scopes
            .as_ref()
            .map_or(Ok(true), |scopes| scopes.hold_object(object_id))
    }

    /// The supersession columns of `object_id` when it passes the bound
    /// project's scope test, else `None`: on a store whose scopes and registry
    /// rows load, an unwritten or foreign object, and an object of a row with
    /// no scope, answer for this id alone instead of refusing the request, as
    /// the `NotFound` of the commit route's scoped object-state test would. The
    /// test is that route's, on the scope the kernel reads for both.
    ///
    /// Where the slot keeps lists of scopes, the id is read only once
    /// [`Self::may_be_held`] finds it under the project's own scope or a listed
    /// one, so an id another project holds under a scope the list leaves out
    /// takes the seeks of an id nobody wrote, but for finding the id's own
    /// index entry. The list can also leave out a further scope of the project
    /// whose project value is damaged, and an id under one left out answers as
    /// one nobody wrote.
    fn in_project(&mut self, object_id: &str) -> Result<Option<SupersessionRow>, KernelError> {
        if !self.may_be_held(object_id)? {
            return Ok(None);
        }
        let Some(row) = self.envelope.supersession_row(object_id)? else {
            return Ok(None);
        };
        let scope_id = row.scope_id.as_deref();
        Ok(names_bound_project(self.envelope, self.filter, scope_id)?.then_some(row))
    }

    /// Whether each of `scopes`, the scopes a remembered walk tested, names
    /// the bound project in this request's snapshot. A scope whose terms do
    /// not load counts as one that does not: the walk itself then meets it
    /// where it would have.
    fn scopes_pass(&mut self, scopes: &[String]) -> bool {
        scopes.iter().all(|scope_id| {
            matches!(
                names_bound_project(self.envelope, self.filter, Some(scope_id)),
                Ok(true)
            )
        })
    }

    /// The member the memo holds ahead of `named_id`, with its columns and the
    /// hops to it, where replaying the walk to it is what this request's walk
    /// would do: the reader's snapshot holds the walk's links, the hops fit
    /// the hop bound and the rows left, each scope on the way passes, and the
    /// member itself, read now, passes the scope test. The memo holds such a
    /// member under a first id: the one the named id's backward walk is known
    /// to end at (`own`), or the named id itself.
    fn known_ahead(
        &mut self,
        named_id: &str,
        own: Option<&Back>,
    ) -> Result<Option<(Ahead, usize, SupersessionRow)>, KernelError> {
        let Some(memo) = self.memo else {
            return Ok(None);
        };
        let (first_id, behind) = own.map_or((named_id, 0), |own| (&own.first_id, own.hops));
        let tip = self.envelope.commit_seq() - 1;
        let usable = |ahead: &Ahead| {
            ahead.known_at <= tip
                && ahead.hops > behind
                && ahead.hops - behind <= self.bounds.max_hops.min(self.bounds.rows)
        };
        let Some(ahead) = memo.ahead(first_id).filter(usable) else {
            return Ok(None);
        };
        if !self.scopes_pass(&ahead.scopes) {
            return Ok(None);
        }
        let row = self.in_project(&ahead.to)?;
        Ok(row.map(|row| {
            let hops = ahead.hops - behind;
            (ahead, hops, row)
        }))
    }

    /// Whether the way from `object_id` leads to nothing that the project is
    /// served: to an object outside it, to a retired one or to one that no
    /// surface serves. It is walked to its end by the objects' own rows, past
    /// the hop bound and uncharged, until the request's budget ends. A scope of
    /// the project's own that does not load is taken for one that names it, as
    /// damage there is the project's to be told of. A way that comes back to an
    /// object it has passed has no end.
    fn leads_to_nothing_served(&mut self, object_id: &str) -> Result<bool, KernelError> {
        let mut id = object_id.to_string();
        let mut passed = id.clone();
        for hops in 1_usize.. {
            let Some(row) = self.envelope.superseded_typed_row(&id)? else {
                return Ok(true);
            };
            match names_bound_project(self.envelope, self.filter, row.scope_id.as_deref()) {
                Ok(false) => return Ok(true),
                Err(KernelError::Deadline) => return Err(KernelError::Deadline),
                Ok(true) | Err(_) => {}
            }
            let Some(next) = row.superseded_by else {
                return Ok(row.is_invalidated || self.envelope.is_hidden_everywhere(&id)?);
            };
            id = next;
            if id == passed {
                break;
            }
            if hops.is_power_of_two() {
                passed.clone_from(&id);
            }
        }
        Ok(true)
    }

    /// The entry of an id whose own walks met `error`. Where the way from it
    /// leads to nothing served, a request that asks for `head_hidden` is told
    /// of it as of an id never written, and the damage is the log's.
    fn past_damage(
        &mut self,
        object_id: &str,
        error: KernelError,
    ) -> Result<ChainEntry, KernelError> {
        if !self.asked || error == KernelError::Deadline {
            return Err(error);
        }
        match self.leads_to_nothing_served(object_id) {
            Ok(true) => {
                tell_of_damage(error);
                Ok(ChainEntry::Absent)
            }
            Err(KernelError::Deadline) => Err(KernelError::Deadline),
            Ok(false) | Err(_) => Err(error),
        }
    }

    /// The entry of an id that a bound leaves without its walks' ends. Where
    /// the way from it leads to nothing served, a request that asks for
    /// `head_hidden` is told of no bound, as for an id never written.
    fn past_a_bound(&mut self, object_id: &str) -> Result<ChainEntry, KernelError> {
        if !self.asked {
            return Ok(ChainEntry::Unresolved);
        }
        match self.leads_to_nothing_served(object_id) {
            Ok(true) => Ok(ChainEntry::Absent),
            Err(KernelError::Deadline) => Err(KernelError::Deadline),
            Ok(false) | Err(_) => Ok(ChainEntry::Unresolved),
        }
    }

    /// Walks from `named` along the supersession link to the object that has
    /// none, the head. Each step onto an object is charged one row of the
    /// request's total, whether or not [`Self::in_project`] finds the object
    /// and reads it. Where the memo holds a member ahead of the named id
    /// ([`Self::known_ahead`]), the walk charges the hops to that member, loads
    /// it and goes on from it over the links added since.
    fn walk_to_head(
        &mut self,
        named_id: &str,
        named: SupersessionRow,
        own: Option<&Back>,
    ) -> Result<Head, Stop> {
        let mut head = Head {
            id: named_id.to_string(),
            row: named,
            hops: 0,
            scopes: Vec::new(),
            replayed_to: None,
        };
        let replay = match head.row.superseded_by {
            Some(_) => self.known_ahead(named_id, own)?,
            None => None,
        };
        if let Some((ahead, hops, row)) = replay {
            self.bounds.rows -= hops;
            self.memo.inspect(|memo| memo.replayed());
            head = Head {
                id: ahead.to.clone(),
                row,
                hops,
                scopes: ahead.scopes,
                replayed_to: Some(ahead.to),
            };
        }
        while let Some(next) = head.row.superseded_by.take() {
            if head.hops == self.bounds.max_hops {
                return Err(Stop::HopBound);
            }
            head.hops += 1;
            self.bounds.rows = self.bounds.rows.checked_sub(1).ok_or(Stop::Spent)?;
            head.row = self.in_project(&next)?.ok_or(Stop::Outside)?;
            note_scope(&mut head.scopes, head.row.scope_id.as_deref());
            head.id = next;
        }
        Ok(head)
    }

    /// What is known of the backward walk from `object_id`, which a walk
    /// stands on after `hops` hops with `predecessors` read as the objects
    /// its creating commit superseded into it, where taking the known walk is
    /// what the walk on would do: the rows left cover the known walk's, the
    /// hops of the two fit the hop bound together, the predecessors just
    /// read are as many as the known walk stepped onto or ended at and each
    /// passes the scope test, and each scope the known walk tested passes.
    /// Where one of these does not hold, the walk goes on and meets the row
    /// total, the hop bound or a foreign member where it would have.
    /// `walked` holds the walks the request has at hand, each with whether
    /// the memo gave it; the memo is asked about the objects of a walk's
    /// first [`MEMO_PROBE_HOPS`] hops. Returns the walk and whether the memo
    /// gave it.
    fn known_back(
        &mut self,
        object_id: &str,
        hops: usize,
        predecessors: &[SupersessionPredecessor],
        walked: &[(&str, &Back, bool)],
    ) -> Option<(Back, bool)> {
        let (back, remembered) = match walked.iter().find(|(id, ..)| *id == object_id) {
            Some((_, back, remembered)) => ((*back).clone(), *remembered),
            None if hops <= MEMO_PROBE_HOPS => (self.memo?.back(object_id)?, true),
            None => return None,
        };
        let fits = back.rows <= self.bounds.rows
            && hops + back.hops <= self.bounds.max_hops
            && (back.hops > 0) == (predecessors.len() == 1)
            && (back.hops > 0 || back.rows == predecessors.len())
            && predecessors.iter().all(|predecessor| {
                let scope_id = predecessor.scope_id.as_deref();
                matches!(
                    names_bound_project(self.envelope, self.filter, scope_id),
                    Ok(true)
                )
            })
            && self.scopes_pass(&back.scopes);
        fits.then_some((back, remembered))
    }

    /// Walks back from `object_id`, created at `created_commit_seq`, while
    /// exactly one object was superseded into the current one by the commit
    /// that created it, to the id the walk ends at, the first id. That count
    /// is fixed once the creating commit closes, so a first id never changes.
    /// Each step examines, and the row total counts, each row whose link
    /// names the current object, whatever its scope, until the total runs
    /// out: on a store the daemon wrote these are the bound project's rows,
    /// because the commit route admits a supersession only between objects
    /// that pass the same project's scope test. A writer that links objects
    /// of two projects would let another project's rows spend this total. The
    /// object the walk steps onto, and each predecessor of a merge, which ends
    /// the walk, is one more row of the total and is scope-tested, since the
    /// first id rests on each of them; the kernel's read of the linked rows
    /// returns their scopes, so the walk loads none of them again.
    ///
    /// Where the backward walk from the object the walk stands on is known
    /// ([`Self::known_back`]), the walk reads the rows that link to that
    /// object, as it would anyway, and then takes the known walk's end and
    /// charges its rows in place of walking the same links again: it answers
    /// and spends what the walk on would.
    fn walk_to_first_id(
        &mut self,
        object_id: &str,
        created_commit_seq: i64,
        walked: &[(&str, &Back, bool)],
    ) -> Result<Back, Stop> {
        let mut current = (object_id.to_string(), created_commit_seq);
        let mut hops = 0;
        let mut scopes = Vec::new();
        let mut rows_after_own_links = None;
        loop {
            let SupersessionPredecessors::Read(mut predecessors) = self
                .envelope
                .supersession_predecessors(&current.0, Some(current.1), &mut self.bounds.rows)?
            else {
                return Err(Stop::Spent);
            };
            let after = *rows_after_own_links.get_or_insert(self.bounds.rows);
            let known = (!predecessors.is_empty())
                .then(|| self.known_back(&current.0, hops, &predecessors, walked))
                .flatten();
            if let Some((known, remembered)) = known {
                self.bounds.rows -= known.rows;
                if remembered {
                    self.memo.inspect(|memo| memo.replayed());
                }
                for scope_id in &known.scopes {
                    note_scope(&mut scopes, Some(scope_id));
                }
                return Ok(Back {
                    first_id: known.first_id,
                    hops: hops + known.hops,
                    rows: after - self.bounds.rows,
                    scopes,
                });
            }
            let sole = predecessors.len() == 1;
            if sole && hops == self.bounds.max_hops {
                return Err(Stop::HopBound);
            }
            for predecessor in &predecessors {
                self.bounds.rows = self.bounds.rows.checked_sub(1).ok_or(Stop::Spent)?;
                let scope_id = predecessor.scope_id.as_deref();
                if !names_bound_project(self.envelope, self.filter, scope_id)? {
                    return Err(Stop::Outside);
                }
                note_scope(&mut scopes, scope_id);
            }
            let Some(predecessor) = predecessors.pop().filter(|_| sole) else {
                return Ok(Back {
                    first_id: current.0,
                    hops,
                    rows: after - self.bounds.rows,
                    scopes,
                });
            };
            hops += 1;
            current = (predecessor.object_id, predecessor.created_commit_seq);
        }
    }

    /// The resolved entry of `named_id`: its head, then its own first id,
    /// then the head's, then the head's caution. The head's backward walk
    /// takes the named id's own walk where it steps onto the named id, and
    /// the walk the memo knows from the member it went on from, where it
    /// steps onto that one. What the walks found is learned for the lookups
    /// that follow.
    fn resolve(&mut self, named_id: &str, named: SupersessionRow) -> Result<ChainEntry, Stop> {
        let created = named.created_commit_seq;
        let named_scope = named.scope_id.clone();
        let memo = self.memo.filter(|_| named.superseded_by.is_some());
        let known = memo.and_then(|memo| memo.back(named_id));
        let head = self.walk_to_head(named_id, named, known.as_ref())?;
        let walked: Vec<_> = known.iter().map(|known| (named_id, known, true)).collect();
        let own = self.walk_to_first_id(named_id, created, &walked)?;
        let head_back = if head.id == named_id {
            None
        } else {
            let replayed_to = head.replayed_to.as_deref().filter(|to| *to != head.id);
            let behind = replayed_to.and_then(|to| Some((to, self.memo?.back(to)?)));
            let mut walked = vec![(named_id, &own, false)];
            walked.extend(behind.iter().map(|(to, back)| (*to, back, true)));
            Some(self.walk_to_first_id(&head.id, head.row.created_commit_seq, &walked)?)
        };
        let (head_hidden, caution) = head_standing(self.envelope, &head.id, &head.row)?;
        if let Some(memo) = self.memo {
            self.learn(
                memo,
                named_id,
                named_scope.as_deref(),
                &head,
                &own,
                head_back.as_ref(),
            );
        }
        Ok(ChainEntry::Resolved {
            head_hops: head_back.as_ref().map_or(own.hops, |back| back.hops),
            head_first_id: head_back.map_or_else(|| own.first_id.clone(), |back| back.first_id),
            first_id: own.first_id,
            head_id: head.id,
            head_revision: head.row.source_revision,
            head_live: head.row.invalidated_commit_seq.is_none(),
            head_hidden: self.asked && head_hidden,
            caution,
        })
    }

    /// Keeps what a lookup's walks found: the backward walks of the named id
    /// and of its head, where they charged a row, and the head as the member
    /// ahead of the named id's first id, where the walk found it past the
    /// member the memo held.
    fn learn(
        &self,
        memo: &ProjectMemo<'_>,
        named_id: &str,
        named_scope: Option<&str>,
        head: &Head,
        own: &Back,
        head_back: Option<&Back>,
    ) {
        for (object_id, back) in [(named_id, Some(own)), (head.id.as_str(), head_back)] {
            if let Some(back) = back.filter(|back| back.rows > 0) {
                memo.learn_back(object_id, back);
            }
        }
        if head.hops > 0 && head.replayed_to.as_deref() != Some(head.id.as_str()) {
            let mut scopes = head.scopes.clone();
            note_scope(&mut scopes, named_scope);
            for scope_id in &own.scopes {
                note_scope(&mut scopes, Some(scope_id));
            }
            let ahead = Ahead {
                to: head.id.clone(),
                hops: own.hops + head.hops,
                known_at: self.envelope.commit_seq() - 1,
                scopes,
            };
            memo.learn_ahead(&own.first_id, ahead);
        }
    }
}

/// The entries of `ids` in request order, read from `preview`. Each id's
/// scope test comes before any walk, also once the row total or the reply's
/// byte cap is spent, so on a store whose scopes and registry rows load a
/// foreign id answers `absent` wherever it stands in the request. On a store
/// the kernel's writers wrote the answer is the same with a memo and with
/// none. The lookup
/// takes a preview and no envelope of a commit, so what it learns for the
/// memo is committed state. A memo taken for another history than
/// `preview`'s is left unread and learns nothing: the lookup walks.
/// `lists` is the route's slot for the lists of scopes its requests read by.
/// Unless `asked`, the request's `head_hidden`, no entry says that member.
pub(crate) fn chain_entries(
    preview: &Preview<'_>,
    filter: &mut ScopeFilter,
    lists: &ScopeListSlot,
    ids: &[String],
    bounds: Bounds,
    memo: Option<&ProjectMemo<'_>>,
    asked: bool,
) -> Result<Vec<ChainEntry>, KernelError> {
    let mut walks = Walks {
        envelope: preview,
        own_scopes: filter.own_scope_ids(),
        filter,
        bounds,
        memo: memo.filter(|memo| memo.reads(preview)),
        lists,
        listed_scopes: None,
        asked,
    };
    let mut spent = false;
    ids.iter()
        .map(|object_id| {
            let named = match walks.in_project(object_id) {
                Ok(Some(named)) => named,
                Ok(None) => return Ok(ChainEntry::Absent),
                Err(error) => return walks.past_damage(object_id, error),
            };
            if spent {
                return walks.past_a_bound(object_id);
            }
            let entry = walks.resolve(object_id, named).and_then(|entry| {
                let encoded = crate::dispatch::measure_serialize(&entry).unwrap_or(usize::MAX);
                let left = walks.bounds.reply_bytes.checked_sub(encoded);
                walks.bounds.reply_bytes = left.ok_or(Stop::Spent)?;
                Ok(entry)
            });
            match entry {
                Ok(entry) => Ok(entry),
                Err(Stop::Outside) => Ok(ChainEntry::Absent),
                Err(Stop::HopBound) => walks.past_a_bound(object_id),
                Err(Stop::Spent) => {
                    spent = true;
                    walks.past_a_bound(object_id)
                }
                Err(Stop::Kernel(error)) => walks.past_damage(object_id, error),
            }
        })
        .collect()
}

/// Tells the daemon's log, once in the process, of a record that failed a
/// lookup and that its project is not served: the lookup's answer says
/// nothing of it.
fn tell_of_damage(error: KernelError) {
    static TOLD: AtomicBool = AtomicBool::new(false);
    if !TOLD.swap(true, Ordering::Relaxed) {
        reportln!(
            "daemon: the kernel store holds a record that does not read ({error}); no answer names it, and a later one is not reported until the daemon starts again"
        );
    }
}

impl HandlerCore {
    pub(crate) async fn handle_kernel_chain(
        &self,
        entry: &PassEntry<'_>,
        request: Value,
    ) -> PreparedOutcome {
        let (scope, parsed) =
            match self.kernel_memory_request::<ChainRequest>(entry.route, request, OPERATION) {
                Ok(bound) => bound,
                Err(outcome) => return outcome,
            };
        if parsed.ids.is_empty() || parsed.ids.len() > MAX_CHAIN_IDS {
            return crate::invalid_params_error(format!(
                "{OPERATION} ids must name 1 to {MAX_CHAIN_IDS} objects"
            ));
        }
        let Some(scope) = scope else {
            let chains = vec![ChainEntry::Absent; parsed.ids.len()];
            return kernel_response(&KernelOutcome::Available, json!({ "chains": chains }));
        };
        let store = scope.store;
        let project = scope.project;
        let lists = scope.scope_lists;
        let kernel = std::sync::Arc::clone(&self.kernel);
        // The lookup is one unit of the request: its wait for a reader and each statement of its walks end with
        // the request. A walk stops soon after the bridge raises the request's interrupt, however long its chain: its
        // reads are cached prepared statements, and the reader's progress handler counts steps across a statement's
        // runs, so each read stops within the handler's interval of its own steps once the interrupt is raised.
        read_unit(entry.runner, move |budget| {
            lookup(
                &store,
                &project,
                &lists,
                &parsed.ids,
                parsed.head_hidden,
                kernel.chain_memo(),
                budget,
            )
        })
        .await
    }
}

/// The lookup's answer for `ids` in `project`: [`chains_then`] with nothing read behind the entries.
fn lookup(
    store: &kernel::KernelStore,
    project: &super::ProjectBinding,
    lists: &ScopeListSlot,
    ids: &[String],
    asked: bool,
    memo: &super::chain_memo::ChainMemo,
    budget: &kernel::applicability::EvalBudget,
) -> PreparedOutcome {
    let route = (store, project, lists);
    match chains_then(route, (ids, asked), memo, budget, |_, chains| Ok(chains)) {
        Ok((_, chains)) => kernel_response(&KernelOutcome::Available, json!({ "chains": chains })),
        Err(error) => state_only(KernelOutcome::from(error)),
    }
}

/// What `then` makes of the entries of `ids` in the project, and the commit that both were read at: they are read under
/// `budget` inside one preview, with what `memo` holds of that preview's history.
/// `asked` is the request's `head_hidden`, as [`chain_entries`] takes it.
pub(crate) fn chains_then<T>(
    (store, project, lists): (&kernel::KernelStore, &super::ProjectBinding, &ScopeListSlot),
    (ids, asked): (&[String], bool),
    memo: &super::chain_memo::ChainMemo,
    budget: &kernel::applicability::EvalBudget,
    then: impl FnOnce(&Preview<'_>, Vec<ChainEntry>) -> Result<T, KernelError>,
) -> Result<(i64, T), KernelError> {
    let mut filter = ScopeFilter::new(project);
    let bounds = Bounds {
        max_hops: MAX_CHAIN_HOPS,
        rows: MAX_CHAIN_ROWS,
        reply_bytes: MAX_CHAIN_REPLY_BYTES,
    };
    store.preview_within_budget(budget, |preview| {
        let memo = memo.of(project, preview);
        let chains = chain_entries(preview, &mut filter, lists, ids, bounds, Some(&memo), asked)?;
        then(preview, chains)
    })
}

#[cfg(test)]
#[path = "chain_tests.rs"]
mod tests;
