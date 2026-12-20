//! Find over the workspace's memory: a scan of the daemon's ungated read at one pinned snapshot, the expiry rule,
//! the reference ranking, the cut at the limit, a chain lookup that maps each result to its key, with a further
//! lookup for ids the first left `unresolved`, and a read of the results' heads at the tip that leaves out a record
//! hidden since the scan read it. Read shares the decoded answers, the rule of the rows the contract serves and the
//! budgeted calls.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Counted, Coverage, FindRequest, FindResult, Freshness, Gap, KEY_BYTES, Label,
    MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, expired,
    matched_terms, query_terms, rank_counted,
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
    /// Whether the contract serves the row: a memory-domain decision that the surface does not mark `hidden` and
    /// whose class is not `secret`, with an object id of a key's length, a revision in `0..=MAX_REVISION`, a source
    /// kind of at most `MAX_SOURCE_KIND_BYTES`, a lineage (`source_id`) of at most `MAX_LINEAGE_BYTES`, and decision
    /// text fields of at most `MAX_TEXT_FIELD_BYTES` each. The object id's bound also bounds the bytes of a chain
    /// lookup's and a heads read's request, which name at most 32 ids.
    pub(crate) fn in_contract(&self) -> bool {
        let object = &self.object;
        let text = |field: &String| field.len() <= MAX_TEXT_FIELD_BYTES;
        object.domain_id == MEMORY_DOMAIN
            && self.visibility != "hidden"
            && object.sensitivity != "secret"
            && (KEY_BYTES.0..=KEY_BYTES.1).contains(&object.object_id.len())
            && revision_in_contract(object.source_revision)
            && object.source_kind.len() <= MAX_SOURCE_KIND_BYTES
            && object.source_id.len() <= MAX_LINEAGE_BYTES
            && self.decision.as_ref().is_some_and(|decision| {
                text(&decision.decision_kind)
                    && text(&decision.payload.summary)
                    && text(&decision.payload.rationale)
            })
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
        /// The head's stored `source_revision`, which Read holds to the contract's range before it reads the head.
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
#[derive(Clone)]
struct Memory {
    /// How many of the query's terms its summary, a line feed and its rationale contain.
    matched: usize,
    recency: u64,
    object_id: String,
    revision: u64,
}

impl Memory {
    fn of(row: Row, terms: &[String], unix_ms: u64) -> Option<Self> {
        if !row.in_contract() {
            return None;
        }
        let revision = u64::try_from(row.object.source_revision).ok()?;
        let decision = row.decision?;
        let Payload {
            summary: mut text,
            rationale,
        } = decision.payload;
        if expired(&decision.decision_kind, &text, unix_ms) {
            return None;
        }
        text.reserve_exact(1 + rationale.len());
        text.push('\n');
        text.push_str(&rationale);
        let matched = matched_terms(terms, &text);
        (matched > 0).then_some(Self {
            matched,
            recency: row.object.created_commit_seq,
            object_id: row.object.object_id,
            revision,
        })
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

    /// The gap of a call that failed or was not sent: `deadline` when the budget has ended, else
    /// `read_interrupted`.
    fn gap(&self) -> Gap {
        if self.left().is_zero() {
            Gap::Deadline
        } else {
            Gap::ReadInterrupted
        }
    }
}

/// Searches the workspace's memory on `route` for `request`, and answers the results and the memory source's
/// coverage. The scan stops at the first page that is not truncated, or at the first row of the binding's memory past
/// `scan_bound` such rows.
///
/// Coverage is `complete` only when the last page read was not truncated, and `partial` with the first cause met
/// otherwise; a first page that is not read, and a daemon lost at a call while the budget lasts, answer
/// `unavailable`. `search` checks the budget before matching each row and after `keys` returns. On expiry, `search`
/// returns empty results, with `deadline` unless an earlier cause set the gap. The rows [`keys`] leaves out are not
/// replaced from below the limit.
pub(crate) async fn search<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    lost: &AtomicBool,
    request: &FindRequest,
    received: Received,
    scan_bound: usize,
) -> (Vec<FindResult>, Coverage) {
    let terms = query_terms(&request.query);
    if terms.is_empty() {
        return (Vec::new(), COMPLETE);
    }
    let Some(budget) = Budget::starting(received.at, request.deadline_ms, clock, lost) else {
        return (Vec::new(), Coverage::Unavailable);
    };
    let limit = usize::try_from(request.limit).unwrap_or(usize::MAX);
    let mut kept: Vec<Memory> = Vec::new();
    let mut memories_read = 0usize;
    let mut cursor: Option<NextPage> = None;
    let mut read_ids: HashSet<String> = HashSet::new();
    let mut snapshot = None;
    let gap = loop {
        let rows = cursor.as_ref().map_or(Rows::Tip, Rows::Next);
        let Ok(page) = page(daemon, route, &budget, rows).await else {
            return (Vec::new(), Coverage::Unavailable);
        };
        let page = page.filter(|page| {
            page.follows(cursor.as_ref())
                && page.rows.iter().all(|row| {
                    // An id is one row of a scan. The ids of the binding's memory alone are held, so the set stays
                    // within the scan bound and one page.
                    !row.in_contract() || read_ids.insert(row.object.object_id.clone())
                })
        });
        let Some(page) = page else {
            if cursor.is_none() {
                return (Vec::new(), Coverage::Unavailable);
            }
            break Some(budget.gap());
        };
        snapshot.get_or_insert(page.known_as_of);
        let last = page.rows.last().map(|row| NextPage {
            as_of: page.known_as_of,
            created_commit_seq: row.object.created_commit_seq,
            object_id: row.object.object_id.clone(),
        });
        let mut bound_met = false;
        for row in page.rows {
            if budget.left().is_zero() {
                return (Vec::new(), partial(Gap::Deadline));
            }
            if row.in_contract() {
                if memories_read >= scan_bound {
                    bound_met = true;
                    break;
                }
                memories_read += 1;
            }
            kept.extend(Memory::of(row, &terms, received.unix_ms));
        }
        kept = best(limit, kept);
        if bound_met {
            break Some(Gap::ScanBound);
        }
        if !page.truncated {
            break None;
        }
        if last.is_none() {
            break Some(Gap::ReadInterrupted);
        }
        cursor = last;
    };
    let Some(snapshot) = snapshot else {
        return (Vec::new(), Coverage::Unavailable);
    };
    let Ok((results, unkeyed)) = keys(daemon, route, &budget, kept, snapshot).await else {
        return (Vec::new(), Coverage::Unavailable);
    };
    let gap = gap.or(unkeyed);
    if budget.left().is_zero() {
        return (Vec::new(), partial(gap.unwrap_or(Gap::Deadline)));
    }
    (results, gap.map_or(COMPLETE, partial))
}

/// Where a held scan stands.
enum Position {
    /// The scan goes on behind this row, at the row's snapshot.
    Behind(NextPage),
    /// The scan read its last page at this snapshot, and only its answer is left to make.
    End { as_of: u64 },
}

/// A scan that a Find left unfinished and the gateway holds for a Find that names its token, as a database holds a
/// cursor between fetches and a kernel a file's offset behind a descriptor. It holds the best rows read so far and
/// the place the scan goes on from, at the first page's snapshot, so the Finds of one scan read one state and
/// judge expiry at one instant. The caller sees the token alone, which holds no store position.
///
/// A prototype of the outside seat h17 (lens explore, word fields); the finding states its limits.
pub(crate) struct Suspended {
    /// The scan's name to the caller: 256 random bits, made as a handle is, and the same for the scan's life.
    pub(crate) token: String,
    query: String,
    limit: u32,
    /// The wall time of the Find that began the scan.
    unix_ms: u64,
    kept: Vec<Memory>,
    at: Position,
}

impl Suspended {
    /// Whether `request` asks what the scan ranks: a held scan goes on only for its own query and limit.
    pub(crate) fn serves(&self, request: &FindRequest) -> bool {
        self.query == request.query && self.limit == request.limit
    }
}

/// [`search`], with a scan that outlives its Find: where the scan bound, the deadline or a failed later page ends
/// the work before the last page, the scan is returned for the gateway to hold, and a later call that is given it
/// goes on behind the last row it ranked and reads no row twice. Each call reads at most `scan_bound` rows of the
/// binding's memory and has its own budget. Each answer ranks every row the scan has read so far, so its results
/// are the top of a longer prefix of one state than the answer before it, and the call that reads the last page
/// answers what [`search`] answers with no scan bound and no deadline in its way.
///
/// A call ends with the `deadline` gap before its budget does where the time left does not hold another page as
/// long as its longest so far and a quarter over it: the page is the next call's, and the time left makes this
/// call's answer of the rows read.
///
/// `held` is a scan that [`Suspended::serves`] the request, or `None` for a new one. A scan is returned only with
/// a `partial` coverage. A scan whose first page stops before its first row is not held, since it has no row to go
/// on behind, and neither is a scan of a lost daemon.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn search_resumable<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    lost: &AtomicBool,
    request: &FindRequest,
    received: Received,
    scan_bound: usize,
    held: Option<Suspended>,
) -> (Vec<FindResult>, Coverage, Option<Suspended>) {
    let terms = query_terms(&request.query);
    if terms.is_empty() {
        return (Vec::new(), COMPLETE, None);
    }
    let Some(budget) = Budget::starting(received.at, request.deadline_ms, clock, lost) else {
        return (Vec::new(), Coverage::Unavailable, held);
    };
    let limit = usize::try_from(request.limit).unwrap_or(usize::MAX);
    let (token, unix_ms, mut kept, mut at) = match held {
        Some(held) => (Some(held.token), held.unix_ms, held.kept, Some(held.at)),
        None => (None, received.unix_ms, Vec::new(), None),
    };
    let mut memories_read = 0usize;
    let mut read_ids: HashSet<String> = HashSet::new();
    // The longest page call of this Find, and whether it has sent one.
    let mut longest_page = Duration::ZERO;
    let mut paged = false;
    let gap = loop {
        let cursor = match &at {
            Some(Position::End { .. }) => break None,
            Some(Position::Behind(next)) => Some(next),
            None => None,
        };
        let rows = cursor.map_or(Rows::Tip, Rows::Next);
        let left = budget.left();
        // A page that the time left cannot hold would be read by the daemon and dropped here, and the Find would
        // wait for it to the deadline's end. The scan is held, so the Find ends at once and the next one sends
        // that page: a later page is sent only where the time left holds the Find's longest page so far and a
        // quarter over it, the margin an earlier seat's prototype measured (h11). A Find's first page is always
        // sent.
        if paged && left < longest_page.saturating_add(longest_page / 4) {
            break Some(Gap::Deadline);
        }
        let Ok(page) = page(daemon, route, &budget, rows).await else {
            return (Vec::new(), Coverage::Unavailable, None);
        };
        longest_page = longest_page.max(left.saturating_sub(budget.left()));
        paged = true;
        let page = page.filter(|page| {
            page.follows(cursor)
                && page.rows.iter().all(|row| {
                    // An id is one row of a call's pages, as in `search`. Between the calls of a held scan the
                    // pages' order does that work: a page follows the last row ranked.
                    !row.in_contract() || read_ids.insert(row.object.object_id.clone())
                })
        });
        let Some(page) = page else {
            if at.is_none() {
                return (Vec::new(), Coverage::Unavailable, None);
            }
            break Some(budget.gap());
        };
        let as_of = page.known_as_of;
        let truncated = page.truncated;
        let mut stopped = None;
        // The last row this call ranked: the scan goes on behind it.
        let mut ranked: Option<(u64, String)> = None;
        for row in page.rows {
            if budget.left().is_zero() {
                stopped = Some(Gap::Deadline);
                break;
            }
            if row.in_contract() {
                if memories_read >= scan_bound {
                    stopped = Some(Gap::ScanBound);
                    break;
                }
                memories_read += 1;
            }
            match &mut ranked {
                Some((seq, id)) => {
                    *seq = row.object.created_commit_seq;
                    id.clear();
                    id.push_str(&row.object.object_id);
                }
                None => {
                    ranked = Some((row.object.created_commit_seq, row.object.object_id.clone()));
                }
            }
            kept.extend(Memory::of(row, &terms, unix_ms));
        }
        kept = best(limit, kept);
        let read_a_row = ranked.is_some();
        if let Some((created_commit_seq, object_id)) = ranked {
            at = Some(Position::Behind(NextPage {
                as_of,
                created_commit_seq,
                object_id,
            }));
        }
        if let Some(gap) = stopped {
            break Some(gap);
        }
        if !truncated {
            at = Some(Position::End { as_of });
            break None;
        }
        if !read_a_row {
            break Some(Gap::ReadInterrupted);
        }
    };
    let Some(at) = at else {
        return (Vec::new(), gap.map_or(Coverage::Unavailable, partial), None);
    };
    let (snapshot, rows_left) = match &at {
        Position::Behind(next) => (next.as_of, true),
        Position::End { as_of } => (*as_of, false),
    };
    let Ok((results, unkeyed)) = keys(daemon, route, &budget, kept.clone(), snapshot).await else {
        return (Vec::new(), Coverage::Unavailable, None);
    };
    let spent = budget.left().is_zero();
    // The scan is held while rows are left to read, and where its last answer was not made in time.
    let suspended = (rows_left || spent).then(|| Suspended {
        token: token.unwrap_or_else(crate::identity::new_handle),
        query: request.query.clone(),
        limit: request.limit,
        unix_ms,
        kept,
        at,
    });
    let gap = gap.or(unkeyed);
    if spent {
        return (Vec::new(), partial(gap.unwrap_or(Gap::Deadline)), suspended);
    }
    (results, gap.map_or(COMPLETE, partial), suspended)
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

/// A call's answer decoded and kept where `keep` holds, as [`page`] reads one; [`Lost`] for a call whose connection
/// ended with time left or whose root the daemon refuses; a connection that ended with no time left marks the
/// gateway lost and answers by the deadline's rule. A body that arrives after the budget ended is no answer,
/// whatever it holds.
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
        Err(CallFailed::Unanswered) if !budget.left().is_zero() => Err(budget.lose()),
        Err(CallFailed::Unanswered) => {
            // The mark alone: with no time left the call answers by the deadline's rule.
            let _ = budget.lose();
            Ok(None)
        }
        Err(CallFailed::Answered) => Ok(None),
    }
}

/// The results of `kept`: each with its own chain's first id as its key, the revision it was read at and its
/// label, as long as its record is still served.
///
/// One chain lookup gives each memory's first id and its chain's head. The lookup's row total counts the ids asked
/// beside an id, so the ids it answers `unresolved` behind its first id are asked again in a request of their own,
/// and so on while one of them stands behind another; the first id of a request had the whole total, and its
/// `unresolved` is final. A further lookup is sent only while twice the longest lookup's time is left, so it does
/// not take the time the read of the heads needs. A read at the tip of the heads by id, on the surface the scan
/// read, tells which heads are served. That read is one call unless the heads pass the byte budget of one answer: a
/// truncated answer is followed by a read of the heads it left out, while it served one, at the first answer's
/// `known_as_of`.
///
/// A memory the lookups leave no key for, whose first id is no key of the contract's length, whose head is another
/// object or is not live, or whose head no read serves as the row the scan ranked, is left out with the gap
/// `read_interrupted`. A first lookup or a read of the heads that the daemon fails or that outlasts the budget
/// leaves out all of them, and a further lookup that does leaves out the ids it asked for, with `read_interrupted`
/// or, where the budget ended, `deadline`; the first cause met stays. A call whose connection ends is [`Lost`].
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
    while !again.is_empty() && budget.left() >= took.saturating_mul(2) {
        let asked: Vec<&str> = again.iter().map(|&position| ids[position]).collect();
        left = budget.left();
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
