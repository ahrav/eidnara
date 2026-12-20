//! Find over the workspace's memory: a scan of the daemon's ungated read at one pinned snapshot, the expiry rule,
//! the reference ranking, the cut at the limit, a chain lookup that maps each result to its key, with a further
//! lookup for ids the first left `unresolved`, and a read of the results' heads at the tip that leaves out a record
//! hidden since the scan read it. Read shares the decoded answers, the rule of the rows the contract serves and the
//! budgeted calls.

use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Counted, Coverage, FindRequest, FindResult, Freshness, Gap, KEY_BYTES, Label,
    MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, expires_at,
    matched_in_lowered, query_terms, rank_counted,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::route::{CallFailed, Daemon, NextPage, Rows};
use crate::{AVAILABLE, MEMORY_DOMAIN, MEMORY_SOURCE};

/// The scan bound a gateway has unless it is given another: a scan ranks this many rows of the binding's memory at
/// most, and stops with `scan_bound` at the next one.
pub const DEFAULT_SCAN_BOUND: usize = 131_072;

/// The most rows one page of the daemon's read holds.
const PAGE_ROWS: usize = 8_192;

/// A bound for the bytes a binding holds of one scan between Finds, for a gateway that is given no other: the
/// rows of a scan at [`DEFAULT_SCAN_BOUND`] whose lowered text averages about 1,900 bytes a row.
pub const DEFAULT_HELD_BYTES: usize = 256 * 1024 * 1024;

const DECISION: &str = "decision";

/// The instant a request was received: on the gateway's clock, where its deadline starts, and as wall time, which
/// decides what has expired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Received {
    pub at: Instant,
    /// Milliseconds since 1970-01-01T00:00:00Z.
    pub unix_ms: u64,
}

impl Received {
    /// The instant a request is received, read now. The deadline's clock is read first, so the budget starts before
    /// wall time is sampled for expiry. Wall time is the milliseconds since `UNIX_EPOCH`: 0 for a clock set before
    /// it, and `u64::MAX` for a count that does not fit.
    pub fn now() -> Self {
        let at = Instant::now();
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
            });
        Self { at, unix_ms }
    }
}

/// The clock the gateway measures its deadlines on.
pub(crate) type Clock = std::sync::Arc<dyn Fn() -> Instant + Send + Sync>;

/// A page of `kernel.read`, with the members the scan uses; the others are ignored. An answer that holds no page,
/// as one whose state is not available, does not decode.
#[derive(Deserialize)]
pub(crate) struct Page {
    state: State,
    known_as_of: u64,
    pub(crate) rows: Vec<Row>,
    pub(crate) truncated: bool,
}

#[derive(Deserialize)]
struct State {
    kind: String,
    #[serde(default)]
    reason: Option<String>,
}

#[derive(Deserialize)]
struct Refusal {
    state: State,
}

fn refuses_root(body: &[u8]) -> bool {
    serde_json::from_slice::<Refusal>(body).is_ok_and(|answer| {
        answer.state.kind == "invalid" && answer.state.reason.as_deref() == Some("project_mismatch")
    })
}

#[derive(Deserialize)]
pub(crate) struct Row {
    #[serde(deserialize_with = "Option::deserialize")]
    pub(crate) decision: Option<Decision>,
    pub(crate) labeled: bool,
    pub(crate) object: Object,
    /// The row's mark on the surface read: `visible`, `labeled` or `hidden`.
    pub(crate) visibility: String,
}

#[derive(Deserialize)]
pub(crate) struct Decision {
    pub(crate) decision_kind: String,
    pub(crate) payload: Payload,
}

#[derive(Deserialize)]
pub(crate) struct Payload {
    pub(crate) summary: String,
    pub(crate) rationale: String,
}

#[derive(Deserialize)]
pub(crate) struct Object {
    pub(crate) created_commit_seq: u64,
    pub(crate) domain_id: String,
    pub(crate) object_id: String,
    pub(crate) object_kind: String,
    pub(crate) sensitivity: String,
    pub(crate) source_id: String,
    pub(crate) source_kind: String,
    pub(crate) source_revision: i64,
}

impl Page {
    /// The shape every page has, a scan's and a read by id alike: the state is `available`, the page holds no more
    /// rows than the read route serves in one, `known_as_of` fits the daemon's signed sequence, a row carries a
    /// decision exactly when its object is one, and no row was created after the state the page was read at.
    fn well_formed(&self) -> bool {
        self.state.kind == AVAILABLE
            && self.rows.len() <= PAGE_ROWS
            && i64::try_from(self.known_as_of).is_ok()
            && self.rows.iter().all(|row| {
                (row.object.object_kind == DECISION) == row.decision.is_some()
                    && row.object.created_commit_seq <= self.known_as_of
            })
    }

    /// Whether the page continues a scan after the row `after` names: its `known_as_of` equals `after.as_of`, and
    /// its rows follow `after`'s row and each other in serving order (`created_commit_seq` descending, then
    /// `object_id` ascending). A first page, with `after` as `None`, needs its rows in serving order alone.
    fn follows(&self, after: Option<&NextPage>) -> bool {
        if after.is_some_and(|next| next.as_of != self.known_as_of) {
            return false;
        }
        let mut previous = after.map(|next| (next.created_commit_seq, next.object_id.as_str()));
        self.rows.iter().all(|row| {
            let position = (row.object.created_commit_seq, row.object.object_id.as_str());
            let ordered = previous
                .is_none_or(|(seq, id)| position.0 < seq || (position.0 == seq && position.1 > id));
            previous = Some(position);
            ordered
        })
    }
}

impl Row {
    /// Whether the scan ranks the row: a memory-domain decision that the surface marks `visible` with its `labeled`
    /// flag unset or `labeled` with it set, whose class is `normal` or `sensitive`, with a revision in
    /// `0..=MAX_REVISION`, a source kind of at most `MAX_SOURCE_KIND_BYTES`, a lineage (`source_id`) of at most
    /// `MAX_LINEAGE_BYTES`, and decision text fields of at most `MAX_TEXT_FIELD_BYTES` each. The row's own object id is
    /// not tested: the contract bounds the key, a chain's first id, and a corrected record's head has another id.
    pub(crate) fn ranks(&self) -> bool {
        let object = &self.object;
        let text = |field: &String| field.len() <= MAX_TEXT_FIELD_BYTES;
        object.domain_id == MEMORY_DOMAIN
            && matches!(self.visibility.as_str(), "visible" | "labeled")
            && self.labeled == (self.visibility == "labeled")
            && matches!(object.sensitivity.as_str(), "normal" | "sensitive")
            && revision_in_contract(object.source_revision)
            && object.source_kind.len() <= MAX_SOURCE_KIND_BYTES
            && object.source_id.len() <= MAX_LINEAGE_BYTES
            && self.decision.as_ref().is_some_and(|decision| {
                text(&decision.decision_kind)
                    && text(&decision.payload.summary)
                    && text(&decision.payload.rationale)
            })
    }

    /// Whether the contract serves the row and the gateway names it to the daemon: a row the scan ranks
    /// ([`Row::ranks`]) whose object id [`named`] admits.
    pub(crate) fn in_contract(&self) -> bool {
        self.ranks() && named(&self.object.object_id)
    }

    /// The label Find and Read answer the row with: `inferred` for a row the read marks, and none for any other.
    /// The read's mark does not say which caution the store holds the record under, so a stale or a disputed
    /// record is answered `inferred` as well.
    pub(crate) fn label(&self) -> Option<Label> {
        self.labeled.then_some(Label::Inferred)
    }
}

/// Whether a stored `source_revision` is a revision of the contract: `0..=MAX_REVISION`.
pub(crate) fn revision_in_contract(source_revision: i64) -> bool {
    u64::try_from(source_revision).is_ok_and(|revision| revision <= MAX_REVISION)
}

/// Whether the gateway names the object id `id` in a chain lookup and in a read of the heads: an id of a key's
/// length. A record never corrected has its object id as its key, so the bound leaves out no such record that the
/// contract serves, and it bounds the bytes of the two requests, which name at most 32 ids.
fn named(id: &str) -> bool {
    (KEY_BYTES.0..=KEY_BYTES.1).contains(&id.len())
}

/// An answer of `kernel.chain`, with the members Find uses.
#[derive(Deserialize)]
struct Chains {
    state: State,
    chains: Vec<Chain>,
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum Chain {
    Resolved {
        first_id: String,
        head_id: String,
        /// The first id of the head's own chain: the record's current key, which Read names.
        head_first_id: String,
        /// The head's stored `source_revision`, which Read holds to the contract's range before it reads the head and
        /// which the head's row must then hold.
        head_revision: i64,
        head_live: bool,
    },
    /// The walk passed a bound of the lookup; the request's row total depends on the ids asked beside the id.
    Unresolved,
    /// `absent`: the id leads to no key.
    Absent,
    /// A state word this gateway does not know: Find leaves the id out with `read_interrupted`, and Read answers
    /// `unavailable`, since no answer reads it as proof that a record is gone.
    #[serde(other)]
    Unknown,
}

const COMPLETE: Coverage = Coverage::Complete {
    freshness: Freshness::Current,
};

fn partial(gap: Gap) -> Coverage {
    Coverage::Partial {
        gap,
        freshness: Freshness::Current,
    }
}

/// A memory the scan keeps: what ranks it, and what its result carries.
struct Memory {
    /// How many of the query's terms its summary, a line feed and its rationale contain.
    matched: usize,
    recency: u64,
    object_id: String,
    revision: u64,
}

/// A row the scan ranks, as every query reads it: the text a query's terms are counted in, the instant its expiry
/// holds from, and what its result carries. Nothing of it depends on a Find's query, limit or instant, so a
/// binding that holds scans keeps it, in [`RankedRows`], for the Finds behind the one that read it.
#[derive(Clone, Copy)]
struct Ranked<'a> {
    /// The row's summary, a line feed and its rationale, lowered as the reference ranking lowers them.
    lowered: &'a str,
    /// The instant the expiry rule holds from, for a rejected approach whose summary names one.
    expires_at: Option<u64>,
    recency: u64,
    object_id: &'a str,
    revision: u64,
}

/// The strings of one row's [`Ranked`], as the scan made them.
struct RankedRow {
    lowered: String,
    expires_at: Option<u64>,
    recency: u64,
    object_id: String,
    revision: u64,
}

impl RankedRow {
    fn of(row: Row) -> Option<Self> {
        if !row.ranks() {
            return None;
        }
        let revision = u64::try_from(row.object.source_revision).ok()?;
        let decision = row.decision?;
        let Payload {
            summary: mut text,
            rationale,
        } = decision.payload;
        let expires_at = expires_at(&decision.decision_kind, &text);
        text.reserve_exact(1 + rationale.len());
        text.push('\n');
        text.push_str(&rationale);
        let mut object_id = row.object.object_id;
        // An id the gateway does not name is kept for its place in the rank alone, which its first bytes past a
        // key's length decide against every id that is named.
        object_id.truncate(object_id.floor_char_boundary(KEY_BYTES.1 + 4));
        Some(Self {
            lowered: text.to_lowercase(),
            expires_at,
            recency: row.object.created_commit_seq,
            object_id,
            revision,
        })
    }

    fn ranked(&self) -> Ranked<'_> {
        Ranked {
            lowered: &self.lowered,
            expires_at: self.expires_at,
            recency: self.recency,
            object_id: &self.object_id,
            revision: self.revision,
        }
    }
}

impl Ranked<'_> {
    /// The row as a Find received at `unix_ms` keeps it for `terms`: `None` where it has expired by then or holds
    /// no term.
    fn memory(self, terms: &[String], unix_ms: u64) -> Option<Memory> {
        if self.expires_at.is_some_and(|at| at <= unix_ms) {
            return None;
        }
        let matched = matched_in_lowered(terms, self.lowered);
        (matched > 0).then(|| Memory {
            matched,
            recency: self.recency,
            object_id: self.object_id.to_owned(),
            revision: self.revision,
        })
    }
}

/// Where one row of [`RankedRows`] ends in the two buffers, and its numbers.
struct Slot {
    text_end: usize,
    id_end: usize,
    expires_at: Option<u64>,
    recency: u64,
    revision: u64,
}

/// The rows a scan ranked, in serving order: their lowered texts end to end in one buffer, their ids in another,
/// and a slot for each row. A held scan is then three allocations whatever its rows, where a string a row would
/// leave two allocations a row between the ones each later scan makes and frees.
#[derive(Default)]
struct RankedRows {
    text: String,
    ids: String,
    slots: Vec<Slot>,
}

impl RankedRows {
    fn push(&mut self, row: Ranked<'_>) {
        self.text.push_str(row.lowered);
        self.ids.push_str(row.object_id);
        self.slots.push(Slot {
            text_end: self.text.len(),
            id_end: self.ids.len(),
            expires_at: row.expires_at,
            recency: row.recency,
            revision: row.revision,
        });
    }

    /// The bytes the rows hold: each row's text and id, and its slot. While a scan adds rows, a buffer's
    /// allocation can be up to twice its content; [`RankedRows::fitted`] ends that.
    fn bytes(&self) -> usize {
        self.text.len() + self.ids.len() + self.slots.len() * size_of::<Slot>()
    }

    /// The same rows in allocations of their content's size.
    fn fitted(mut self) -> Self {
        self.text.shrink_to_fit();
        self.ids.shrink_to_fit();
        self.slots.shrink_to_fit();
        self
    }

    /// The buffers with no row in them, for the scan that reads the store again: it fills memory the rows before
    /// it already took.
    fn emptied(mut self) -> Self {
        self.text.clear();
        self.ids.clear();
        self.slots.clear();
        self
    }

    fn iter(&self) -> impl Iterator<Item = Ranked<'_>> {
        let (mut text_start, mut id_start) = (0, 0);
        self.slots.iter().map(move |slot| {
            let row = Ranked {
                lowered: &self.text[text_start..slot.text_end],
                expires_at: slot.expires_at,
                recency: slot.recency,
                object_id: &self.ids[id_start..slot.id_end],
                revision: slot.revision,
            };
            (text_start, id_start) = (slot.text_end, slot.id_end);
            row
        })
    }
}

/// The rows one scan ranked, held in the gateway for the Finds behind it.
///
/// The kernel's commit sequence is append-only, and a read at one sequence serves one state, so the rows a scan
/// read at `snapshot` are the rows any scan reads at `snapshot`. A later Find asks the daemon for the store's tip
/// with one read that names no row: where the tip is still `snapshot`, the held rows are the state a scan of
/// that instant would read, and the Find ranks them and reads no page they came from; where the tip has moved, by
/// a commit of any project, the Find scans as a gateway that holds nothing does.
pub(crate) struct Held {
    /// The sequence of the store's latest commit when the scan read its first page.
    snapshot: u64,
    /// The rows the scan ranked so far, in serving order: the scan bound of them at most.
    rows: RankedRows,
    at: At,
}

/// Where a held scan stands.
enum At {
    /// The scan read the store's last page: its rows are every row a scan of its snapshot ranks.
    End,
    /// The scan met its scan bound behind its rows.
    Bound,
    /// The deadline, or a call that got no answer, cut the scan behind this row. A Find behind it, with the tip
    /// unmoved, reads on from there at the scan's snapshot, so the pages of one state are read over several Finds
    /// and none of them twice.
    Behind(NextPage),
}

/// What a binding holds between Finds: nothing, or the rows of its last whole scan, within a bound on their bytes.
pub(crate) struct HeldScan {
    /// The most bytes of [`RankedRows::bytes`] the held rows take.
    max_bytes: usize,
    held: Mutex<Option<Held>>,
}

impl HeldScan {
    pub(crate) fn within(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            held: Mutex::new(None),
        }
    }
}

/// The cell's content. No guard is held across a call to the daemon: a Find takes the held scan out and puts it
/// back.
fn held_in(cell: &HeldScan) -> std::sync::MutexGuard<'_, Option<Held>> {
    cell.held
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// What a Find takes out of its binding's cell.
enum Taken {
    /// The cell held nothing, or the read of the tip got no answer in the budget, which leaves the scan held.
    Nothing,
    /// The store's tip is still the held scan's snapshot: the Find ranks the scan.
    Standing(Held),
    /// The tip has moved, which ends the held scan: its buffers, emptied, for the scan that follows.
    Moved(RankedRows),
}

/// Takes the held scan out of `cell` and reads the store's tip, with one read that names no row, to say whether
/// the scan still stands.
async fn taken<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    cell: &HeldScan,
) -> Result<Taken, Lost> {
    let Some(held) = held_in(cell).take() else {
        return Ok(Taken::Nothing);
    };
    let tip = Rows::Objects {
        ids: &[],
        as_of: None,
    };
    match page(daemon, route, budget, tip).await? {
        Some(tip) if tip.rows.is_empty() && !tip.truncated && tip.known_as_of == held.snapshot => {
            Ok(Taken::Standing(held))
        }
        Some(_) => Ok(Taken::Moved(held.rows.emptied())),
        None => {
            *held_in(cell) = Some(held);
            Ok(Taken::Nothing)
        }
    }
}

/// The best `limit` of `memories`, in rank order.
fn best(limit: usize, memories: Vec<Memory>) -> Vec<Memory> {
    let counted: Vec<Counted<'_>> = memories
        .iter()
        .map(|memory| Counted {
            matched: memory.matched,
            recency: memory.recency,
            id: memory.object_id.as_bytes(),
        })
        .collect();
    let order = rank_counted(limit, &counted);
    let mut slots: Vec<Option<Memory>> = memories.into_iter().map(Some).collect();
    order
        .into_iter()
        .filter_map(|position| slots[position].take())
        .collect()
}

/// The time a Find or a Read has left at the clock's present instant, and the gateway's mark of a lost daemon.
pub(crate) struct Budget<'a> {
    deadline: Instant,
    clock: &'a Clock,
    /// [`Budget::lose`] sets this mark when a call finds its connection ended.
    lost: &'a AtomicBool,
}

impl<'a> Budget<'a> {
    /// The one budget of a request received at `received` on `clock`, which ends `deadline_ms` later and marks
    /// `lost` where a call finds its connection ended; `None` where the clock holds no such instant.
    pub(crate) fn starting(
        received: Instant,
        deadline_ms: u32,
        clock: &'a Clock,
        lost: &'a AtomicBool,
    ) -> Option<Self> {
        let deadline = received.checked_add(Duration::from_millis(deadline_ms.into()))?;
        Some(Self {
            deadline,
            clock,
            lost,
        })
    }

    pub(crate) fn left(&self) -> Duration {
        self.deadline.saturating_duration_since((self.clock)())
    }

    /// A call invokes `lose` when it finds its connection closed.
    fn lose(&self) -> Lost {
        self.lost.store(true, Ordering::Relaxed);
        Lost(())
    }

    /// The gap of a call that failed or was not sent: `deadline` when the budget has ended, else `read_interrupted`.
    fn gap(&self) -> Gap {
        if self.left().is_zero() {
            Gap::Deadline
        } else {
            Gap::ReadInterrupted
        }
    }
}

/// What bounds the scans of one binding: the rows of its memory that one scan ranks at most, and the binding's held
/// scan, where its gateway holds scans.
#[derive(Clone, Copy)]
pub(crate) struct Scans<'a> {
    pub(crate) bound: usize,
    pub(crate) held: Option<&'a HeldScan>,
}

/// Searches the workspace's memory on `route` for `request`, and answers the results and the memory source's
/// coverage. The scan stops at the first page that is not truncated, or at the first row of the binding's memory past
/// `scans.bound` such rows.
///
/// Coverage is `complete` only when the last page read was not truncated, and `partial` with the first cause met
/// otherwise; a first page that is not read, and a daemon lost at a call whatever time is left, answer `unavailable`.
/// `search` checks the budget once the query's terms are read, before matching each row and after `keys` returns. A
/// query with no term reads no row: it answers `complete` while the budget lasts and `unavailable` once it is spent. On
/// expiry behind a page, `search` returns empty results, with `deadline` unless an earlier cause set the gap. A kept
/// row whose object id the gateway does not name ([`named`]) is left out ahead of the lookup with `read_interrupted`.
/// Neither such a row nor one [`keys`] leaves out is replaced from below the limit.
///
/// With `scans.held`, a search behind a held scan first reads the store's tip ([`taken`]). Where the tip is the
/// held scan's snapshot, the search ranks the held rows in place of the pages they came from, and that read is its
/// first page: a budget that ends before its answer is `unavailable`, and one that ends while the held rows are
/// ranked is `partial` with `deadline`. A held scan that read the store's last page or met its scan bound needs no
/// page, and the search goes on to the keys and the heads as a scan does, with the gap `scan_bound` where the bound
/// was met. A held scan that was cut goes on behind its last row, at its snapshot. Where the tip has moved, or
/// nothing is held, the search scans from the tip. A scan that ends at the store's last page or at its scan bound
/// is held, within the cell's bytes; so is one that the deadline or an unanswered call cut, with the row it goes
/// on behind, and that Find answers as a cut scan answers today.
pub(crate) async fn search<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    lost: &AtomicBool,
    request: &FindRequest,
    received: Received,
    scans: Scans<'_>,
) -> (Vec<FindResult>, Coverage) {
    let Scans {
        bound: scan_bound,
        held,
    } = scans;
    let terms = query_terms(&request.query);
    let Some(budget) = Budget::starting(received.at, request.deadline_ms, clock, lost) else {
        return (Vec::new(), Coverage::Unavailable);
    };
    if terms.is_empty() {
        let decided = if budget.left().is_zero() {
            Coverage::Unavailable
        } else {
            COMPLETE
        };
        return (Vec::new(), decided);
    }
    let limit = usize::try_from(request.limit).unwrap_or(usize::MAX);
    let taken = match held {
        Some(cell) => match taken(daemon, route, &budget, cell).await {
            Ok(taken) => taken,
            Err(Lost(())) => return (Vec::new(), Coverage::Unavailable),
        },
        None => Taken::Nothing,
    };
    let (standing, emptied) = match taken {
        Taken::Standing(held) => (Some(held), None),
        Taken::Moved(emptied) => (None, Some(emptied)),
        Taken::Nothing => (None, None),
    };
    let mut kept: Vec<Memory> = Vec::new();
    // The rows this Find's scan ranks, while a binding that holds scans can still hold them. A scan behind a held
    // scan that the tip ended fills that scan's buffers.
    let mut ranked: Option<RankedRows> = held.map(|_| emptied.unwrap_or_default());
    let mut memories_read = 0usize;
    let mut cursor: Option<NextPage> = None;
    let mut read_ids: HashSet<String> = HashSet::new();
    let mut snapshot = None;
    // What a held scan that needs no further page says of the scan.
    let mut scanned = None;
    if let (Some(cell), Some(standing)) = (held, standing) {
        // The held rows are ranked a page's rows at a time, as a scan ranks them. A Find that its deadline ends
        // here leaves them held as they were: the deadline says nothing of the rows.
        let mut in_time = true;
        for (position, row) in standing.rows.iter().enumerate() {
            if budget.left().is_zero() {
                in_time = false;
                break;
            }
            kept.extend(row.memory(&terms, received.unix_ms));
            if (position + 1) % PAGE_ROWS == 0 {
                kept = best(limit, kept);
            }
        }
        kept = best(limit, kept);
        if !in_time {
            *held_in(cell) = Some(standing);
            return (Vec::new(), partial(Gap::Deadline));
        }
        match standing.at {
            At::End | At::Bound => {
                let gap = matches!(standing.at, At::Bound).then_some(Gap::ScanBound);
                scanned = Some((gap, standing.snapshot));
                *held_in(cell) = Some(standing);
            }
            At::Behind(next) => {
                // The scan goes on behind its last row: the rows it ranked count against the scan bound, and
                // their ids are the ids no later page may serve again.
                memories_read = standing.rows.slots.len();
                read_ids.extend(
                    standing
                        .rows
                        .iter()
                        .filter(|row| named(row.object_id))
                        .map(|row| row.object_id.to_owned()),
                );
                snapshot = Some(standing.snapshot);
                cursor = Some(next);
                ranked = Some(standing.rows);
            }
        }
    }
    let (gap, snapshot) = if let Some(scanned) = scanned {
        scanned
    } else {
        // The last row this Find's scan took in, where a scan that is cut goes on from.
        let mut done: Option<(u64, String)> = None;
        // Whether the scan ended at a page the gateway refused, which no later Find goes on behind.
        let mut refused = false;
        let gap = loop {
            let rows = cursor.as_ref().map_or(Rows::Tip, Rows::Next);
            let Ok(page) = page(daemon, route, &budget, rows).await else {
                return (Vec::new(), Coverage::Unavailable);
            };
            let answered = page.is_some();
            let page = page.filter(|page| {
                let mut on_page = HashSet::new();
                page.follows(cursor.as_ref())
                    && page.rows.iter().all(|row| {
                        // An id is one row of a scan: every id of a page is held for the page, and the ids the
                        // gateway names, of the binding's memory alone, across pages, within the scan bound and a
                        // key's length.
                        let id = &row.object.object_id;
                        on_page.insert(id) && (!row.in_contract() || read_ids.insert(id.clone()))
                    })
            });
            let Some(page) = page else {
                if cursor.is_none() {
                    return (Vec::new(), Coverage::Unavailable);
                }
                refused = answered;
                break Some(budget.gap());
            };
            snapshot.get_or_insert(page.known_as_of);
            let last = page.rows.last().map(|row| NextPage {
                as_of: page.known_as_of,
                created_commit_seq: row.object.created_commit_seq,
                object_id: row.object.object_id.clone(),
            });
            let (mut bound_met, mut cut) = (false, false);
            for row in page.rows {
                if budget.left().is_zero() {
                    cut = true;
                    break;
                }
                if row.ranks() {
                    if memories_read >= scan_bound {
                        bound_met = true;
                        break;
                    }
                    memories_read += 1;
                }
                let place = done.get_or_insert_default();
                place.0 = row.object.created_commit_seq;
                place.1.clone_from(&row.object.object_id);
                let Some(row) = RankedRow::of(row) else {
                    continue;
                };
                let row = row.ranked();
                kept.extend(row.memory(&terms, received.unix_ms));
                ranked = ranked.and_then(|mut rows| {
                    rows.push(row);
                    (rows.bytes() <= held.map_or(0, |cell| cell.max_bytes)).then_some(rows)
                });
            }
            if cut {
                break Some(Gap::Deadline);
            }
            kept = best(limit, kept);
            if bound_met {
                break Some(Gap::ScanBound);
            }
            if !page.truncated {
                break None;
            }
            if last.is_none() {
                refused = true;
                break Some(Gap::ReadInterrupted);
            }
            cursor = last;
        };
        let Some(snapshot) = snapshot else {
            return (Vec::new(), Coverage::Unavailable);
        };
        // A scan that read to the store's last page or to its scan bound read every row a scan of its snapshot
        // ranks. One that its deadline or an unanswered call cut is held with the place it goes on from: the last
        // row it took in, or the row it set out behind where it took in none. One that ended at a page the
        // gateway refused holds nothing.
        if let (Some(cell), Some(rows)) = (held, ranked) {
            let at = match gap {
                None => Some(At::End),
                Some(Gap::ScanBound) => Some(At::Bound),
                Some(_) if refused => None,
                Some(_) => done
                    .map(|(created_commit_seq, object_id)| NextPage {
                        as_of: snapshot,
                        created_commit_seq,
                        object_id,
                    })
                    .or(cursor)
                    .map(At::Behind),
            };
            if let Some(at) = at {
                let rows = match at {
                    At::Behind(_) => rows,
                    At::End | At::Bound => rows.fitted(),
                };
                *held_in(cell) = Some(Held { snapshot, rows, at });
            }
        }
        (gap, snapshot)
    };
    // A kept row whose id the gateway does not name has no lookup to give its key: the row may be the head of a
    // record whose key the contract serves, so it is left out as a row whose lookup is `unresolved`.
    let ranked = kept.len();
    kept.retain(|memory| named(&memory.object_id));
    let gap = gap.or((kept.len() < ranked).then_some(Gap::ReadInterrupted));
    let Ok((results, unkeyed)) = keys(daemon, route, &budget, kept, snapshot).await else {
        return (Vec::new(), Coverage::Unavailable);
    };
    let gap = gap.or(unkeyed);
    if budget.left().is_zero() {
        return (Vec::new(), partial(gap.unwrap_or(Gap::Deadline)));
    }
    (results, gap.map_or(COMPLETE, partial))
}

/// [`Lost`] indicates that a Find or Read call detected a closed connection, or an answer read while the budget
/// lasted says the daemon refused the route's root; the whole operation then answers `unavailable`. A closed
/// connection also marks the gateway lost through [`Budget::lose`]; a refused root leaves the gateway serving.
pub(crate) struct Lost(());

/// The answer of a `kernel.read` for `rows`, while the budget lasts: `None` when no time is left, the call outlasts
/// it, the daemon answers it with an error, or the answer holds no page.
pub(crate) async fn page<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    rows: Rows<'_>,
) -> Result<Option<Page>, Lost> {
    let left = budget.left();
    if left.is_zero() {
        return Ok(None);
    }
    let answer = daemon.read(route, rows, left).await;
    decoded(budget, answer, Page::well_formed)
}

/// A call's answer decoded and kept where `keep` holds, as [`page`] reads one; [`Lost`] for a call whose root the
/// daemon refuses while the budget lasts, and for a call whose connection ended, whatever time is left, which also
/// marks the gateway lost: such a call comes only from the codes of an ended connection, so it shows a loss before
/// the answer. A call that failed while the connection stands, and a body that arrives after the budget ended,
/// whatever it holds, are no answer and leave the deadline's rule to decide.
fn decoded<T: DeserializeOwned>(
    budget: &Budget<'_>,
    answer: Result<Vec<u8>, CallFailed>,
    keep: impl Fn(&T) -> bool,
) -> Result<Option<T>, Lost> {
    match answer {
        Ok(_) if budget.left().is_zero() => Ok(None),
        Ok(body) => match serde_json::from_slice::<T>(&body) {
            Ok(value) if keep(&value) => Ok(Some(value)),
            _ if refuses_root(&body) => Err(Lost(())),
            _ => Ok(None),
        },
        Err(CallFailed::Unanswered) => Err(budget.lose()),
        Err(CallFailed::Answered) => Ok(None),
    }
}

/// The results of `kept`: each with its own chain's first id as its key, the revision it was read at and its
/// label, as long as its record is still served.
///
/// One chain lookup gives each memory's first id and its chain's head. The lookup's row total counts the ids asked
/// beside an id, so the ids it answers `unresolved` behind its first id are asked again in a request of their own, and
/// so on while one of them stands behind another; the first id of a request had the whole total, and its `unresolved`
/// is final, so a Find sends at most one lookup for each kept row. A further lookup is sent only while the time left is
/// at least twice the longest lookup's time so far, so it does not take the time the read of the heads needs, and none
/// is sent once the budget is spent. A read at the tip of the heads by id, on the surface the scan read, tells which
/// heads are served. That read is one call unless the heads pass the byte budget of one answer: a truncated answer is
/// followed by a read of the heads it left out, while it served one, at the first answer's `known_as_of`.
///
/// A memory the lookups leave no key for, whose first id is no key of the contract's length, whose head is another
/// object or is not live, or whose head no read serves as the row the scan ranked, is left out with the gap
/// `read_interrupted`. A first lookup or a read of the heads that the daemon fails or that outlasts the budget leaves
/// out all of them, and a further lookup that does, or that a spent budget keeps unsent, leaves out the ids it would
/// ask for, with `read_interrupted` or, where the budget ended, `deadline`; the first cause met stays. A call whose
/// connection ends is [`Lost`].
async fn keys<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    kept: Vec<Memory>,
    snapshot: u64,
) -> Result<(Vec<FindResult>, Option<Gap>), Lost> {
    if kept.is_empty() {
        return Ok((Vec::new(), None));
    }
    let ids: Vec<&str> = kept
        .iter()
        .map(|memory| memory.object_id.as_str())
        .collect();
    let mut left = budget.left();
    let Some(mut chains) = lookup(daemon, route, budget, &ids).await? else {
        return Ok((Vec::new(), Some(budget.gap())));
    };
    let mut took = left.saturating_sub(budget.left());
    let unresolved =
        |chains: &[Chain], position: &usize| matches!(chains[*position], Chain::Unresolved);
    let mut again: Vec<usize> = (1..ids.len())
        .filter(|position| unresolved(&chains, position))
        .collect();
    let mut retry_gap = None;
    while !again.is_empty() {
        left = budget.left();
        if left.is_zero() || left < took.saturating_mul(2) {
            retry_gap = left.is_zero().then_some(Gap::Deadline);
            break;
        }
        let asked: Vec<&str> = again.iter().map(|&position| ids[position]).collect();
        let Some(answers) = lookup(daemon, route, budget, &asked).await? else {
            retry_gap = Some(budget.gap());
            break;
        };
        took = took.max(left.saturating_sub(budget.left()));
        for (&position, chain) in again.iter().zip(answers) {
            chains[position] = chain;
        }
        again.remove(0);
        again.retain(|position| unresolved(&chains, position));
    }
    let mut gap = None;
    let mut keyed = Vec::with_capacity(kept.len());
    for (position, (memory, chain)) in kept.into_iter().zip(chains).enumerate() {
        match chain {
            Chain::Resolved {
                first_id,
                head_id,
                head_live: true,
                ..
            } if head_id == memory.object_id
                && (KEY_BYTES.0..=KEY_BYTES.1).contains(&first_id.len()) =>
            {
                keyed.push(Keyed {
                    memory,
                    first_id,
                    served: None,
                });
            }
            // The lookup that would have settled the id got no answer: its gap is that lookup's.
            Chain::Unresolved if retry_gap.is_some() && again.contains(&position) => {}
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    gap = gap.or(retry_gap);
    if !served(daemon, route, budget, &mut keyed, snapshot).await? {
        let left_out = keyed.iter().any(|keyed| keyed.served == Some(None));
        let first = gap.or(left_out.then_some(Gap::ReadInterrupted));
        return Ok((Vec::new(), first.or(Some(budget.gap()))));
    }
    let mut results = Vec::with_capacity(keyed.len());
    for keyed in keyed {
        match keyed.served {
            Some(Some(label)) => results.push(FindResult {
                source: MEMORY_SOURCE.to_owned(),
                key: keyed.first_id,
                revision: keyed.memory.revision,
                label,
            }),
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    Ok((results, gap))
}

/// The entries of one `kernel.chain` for `ids`, while the budget lasts: `None` when no time is left, the call
/// outlasts it, the daemon answers it with an error, or the answer does not hold one entry for each id.
pub(crate) async fn lookup<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    ids: &[&str],
) -> Result<Option<Vec<Chain>>, Lost> {
    let left = budget.left();
    if left.is_zero() {
        return Ok(None);
    }
    let answer = daemon.chain(route, ids, left).await;
    let chains = decoded(budget, answer, |answer: &Chains| {
        answer.state.kind == AVAILABLE && answer.chains.len() == ids.len()
    })?;
    Ok(chains.map(|answer| answer.chains))
}

/// The chain lookup supplies the memory's key and live head.
struct Keyed {
    memory: Memory,
    first_id: String,
    /// What a read by id says of the head: nothing yet, that the daemon no longer serves it as it was scanned, or
    /// the label it is served with.
    served: Option<Option<Option<Label>>>,
}

/// Reads the heads of `keyed` by id at the tip and marks each one the daemon serves, with its label, or as left
/// out; `false` when a read fails. An answer of the heads counts only where it stands at a state no older than the
/// scan's `snapshot`, or at the first answer's state for a later read, and serves each id at most once and no id it
/// was not asked for. A head confirms its result only as the row the scan ranked: within the contract, at the
/// ranked revision and created by the same commit, since an object's creating commit and revision never change.
async fn served<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    keyed: &mut [Keyed],
    snapshot: u64,
) -> Result<bool, Lost> {
    let mut as_of = None;
    loop {
        let unread: Vec<&str> = keyed
            .iter()
            .filter(|keyed| keyed.served.is_none())
            .map(|keyed| keyed.memory.object_id.as_str())
            .collect();
        if unread.is_empty() {
            return Ok(true);
        }
        let rows = Rows::Objects {
            ids: &unread,
            as_of,
        };
        let asked: HashSet<&str> = unread.iter().copied().collect();
        let Some(heads) = page(daemon, route, budget, rows).await?.filter(|heads| {
            let mut ids = HashSet::new();
            as_of.map_or(heads.known_as_of >= snapshot, |as_of| {
                as_of == heads.known_as_of
            }) && heads.rows.iter().all(|row| {
                let id = row.object.object_id.as_str();
                asked.contains(id) && ids.insert(id)
            })
        }) else {
            return Ok(false);
        };
        as_of = Some(heads.known_as_of);
        let mut progressed = false;
        for keyed in keyed.iter_mut().filter(|keyed| keyed.served.is_none()) {
            let id = keyed.memory.object_id.as_str();
            let Some(head) = heads.rows.iter().find(|row| row.object.object_id == id) else {
                continue;
            };
            let revision = u64::try_from(head.object.source_revision);
            let same = head.in_contract()
                && revision == Ok(keyed.memory.revision)
                && head.object.created_commit_seq == keyed.memory.recency;
            keyed.served = Some(same.then(|| head.label()));
            progressed = true;
        }
        if !heads.truncated || !progressed {
            return Ok(true);
        }
    }
}
