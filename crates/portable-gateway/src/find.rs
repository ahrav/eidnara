//! Find over the workspace's memory: a scan of the daemon's ungated read at one pinned snapshot, the expiry rule,
//! the reference ranking, the cut at the limit, one chain lookup that maps each result to its key, and a read of
//! the results' heads at the tip that leaves out a record hidden since the scan read it.
//!
//! A Find has one budget and two parts. The first page, the chain lookups and the reads of the heads are the part
//! every answer needs; each later page only widens what the answer ranks. The scan therefore ends while the
//! budget still holds what the answer's own calls took before ([`Taken`]), and a deadline that ends a scan
//! answers the ranked, checked top of the rows read so far.

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Counted, Coverage, FindRequest, FindResult, Freshness, Gap, KEY_BYTES, Label,
    MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, expired,
    matched_terms, query_terms, rank_counted,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::route::{CallFailed, DAEMON_PAGE_ROWS, Daemon, NextPage, Rows};
use crate::{AVAILABLE, MEMORY_DOMAIN, MEMORY_SOURCE};

/// The scan bound a gateway has unless it is given another: a scan ranks this many rows of the binding's memory at most, and stops with `scan_bound` at the next one.
pub const DEFAULT_SCAN_BOUND: usize = 131_072;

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
    /// The gateway starts the deadline budget before sampling wall time for expiry. The gateway clamps wall time to
    /// `0..=u64::MAX` milliseconds since `UNIX_EPOCH`.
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

/// The rows a scan asks of its first page; each later page asks twice the rows of the one before it, up to the
/// daemon's own page, as a TCP sender opens its window, so a short budget reads some rows where the daemon's own
/// page would outlast it.
const FIRST_PAGE_ROWS: usize = 512;

/// The least the bound of [`Taken`] stands over its smoothed time, beside a quarter of that time: what a process
/// may lose between two readings of its clock, as the timer's sum has the clock's granularity as its floor.
const GRANULARITY: Duration = Duration::from_millis(4);

/// What the answer's own calls behind a scan took in this gateway's Finds, the chain lookups and the reads of the
/// heads together, kept as TCP keeps its retransmission timer (RFC 6298, section 2): a smoothed time and a
/// smoothed deviation from it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Taken(Option<(Duration, Duration)>);

impl Taken {
    /// Takes one measured time in: the first sets the time and half of it as the deviation; each later one moves
    /// the deviation a quarter of the way to its distance from the time, then the time an eighth of the way to it.
    fn observe(&mut self, took: Duration) {
        self.0 = Some(match self.0 {
            None => (took, took / 2),
            Some((time, deviation)) => (
                (time * 7 + took) / 8,
                (deviation * 3 + time.abs_diff(took)) / 4,
            ),
        });
    }

    /// The time the calls are given: the smoothed time and, over it, four deviations, a quarter of the time or
    /// [`GRANULARITY`], whichever is most; `None` before a first measurement.
    fn bound(self) -> Option<Duration> {
        self.0
            .map(|(time, deviation)| time + (deviation * 4).max(time / 4).max(GRANULARITY))
    }
}

/// A page of `kernel.read`, with the members the scan uses; the others are ignored. An answer that holds no page,
/// as one whose state is not available, does not decode.
#[derive(Deserialize)]
struct Page {
    state: State,
    known_as_of: u64,
    rows: Vec<Row>,
    truncated: bool,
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
    pub(crate) source_id: String,
    pub(crate) source_kind: String,
    pub(crate) source_revision: i64,
}

impl Page {
    fn well_formed(&self) -> bool {
        self.state.kind == AVAILABLE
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
    /// Whether the contract serves the row: a memory-domain decision with a revision in `0..=MAX_REVISION`, a source kind
    /// of at most `MAX_SOURCE_KIND_BYTES`, a lineage (`source_id`) of at most `MAX_LINEAGE_BYTES`, and decision
    /// text fields of at most `MAX_TEXT_FIELD_BYTES` each.
    pub(crate) fn in_contract(&self) -> bool {
        let object = &self.object;
        let text = |field: &String| field.len() <= MAX_TEXT_FIELD_BYTES;
        object.domain_id == MEMORY_DOMAIN
            && u64::try_from(object.source_revision).is_ok_and(|revision| revision <= MAX_REVISION)
            && object.source_kind.len() <= MAX_SOURCE_KIND_BYTES
            && object.source_id.len() <= MAX_LINEAGE_BYTES
            && self.decision.as_ref().is_some_and(|decision| {
                text(&decision.decision_kind)
                    && text(&decision.payload.summary)
                    && text(&decision.payload.rationale)
            })
    }
}

/// An answer of `kernel.chain`, with the members Find uses.
#[derive(Deserialize)]
struct Chains {
    state: State,
    chains: Vec<Chain>,
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Chain {
    Resolved {
        first_id: String,
        head_id: String,
        head_live: bool,
    },
    /// The walk passed a bound of the lookup; the request's row total depends on the ids asked beside the id.
    Unresolved,
    /// `absent`: the id leads to no key.
    #[serde(other)]
    Absent,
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

/// The time a Find has left at the clock's present instant.
struct Budget<'a> {
    deadline: Instant,
    clock: &'a Clock,
}

impl Budget<'_> {
    fn left(&self) -> Duration {
        self.deadline.saturating_duration_since((self.clock)())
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
/// coverage. The scan stops at the first page that is not truncated, at the first row of the binding's memory
/// past `scan_bound` such rows, or where its time ends.
///
/// The first page has the whole budget, since no answer stands without one. Behind it the scan's time ends
/// before the budget does, by what the answer's calls are held: the bound `answers` has for them, a quarter of
/// what the first page took until a Find of this gateway has measured them, and half of the budget left behind
/// the first page at most. A later page is sent only where the scan's time left holds the longest page of this
/// Find and a quarter over it: a page that its limit cuts runs on in the daemon, and the answer's calls would
/// wait behind it. Matching stops at the row where the scan's time ends.
///
/// Coverage is `complete` only when the last page read was not truncated, and `partial` with the first cause met
/// otherwise; a scan its time ends is `partial` with `deadline` over the rows it matched. A first page that is
/// not read, and a daemon lost at any call, answer `unavailable`. An answer that is not made before the budget
/// ends holds no results. The rows [`keys`] leaves out are not replaced from below the limit.
pub(crate) async fn search<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    answers: &Mutex<Taken>,
    request: &FindRequest,
    received: Received,
    scan_bound: usize,
) -> (Vec<FindResult>, Coverage) {
    let terms = query_terms(&request.query);
    if terms.is_empty() {
        return (Vec::new(), COMPLETE);
    }
    let Some(deadline) = received
        .at
        .checked_add(Duration::from_millis(request.deadline_ms.into()))
    else {
        return (Vec::new(), Coverage::Unavailable);
    };
    let budget = Budget { deadline, clock };
    let mut scan = Budget { deadline, clock };
    let mut longest = Duration::ZERO;
    // The rows the next page asks for, and how many times the rows of the longest page so far that is.
    let (mut page_rows, mut growth) = (FIRST_PAGE_ROWS, 1u32);
    let limit = usize::try_from(request.limit).unwrap_or(usize::MAX);
    let mut kept: Vec<Memory> = Vec::new();
    let mut memories_read = 0usize;
    let mut cursor: Option<NextPage> = None;
    let gap = loop {
        let rows = match &cursor {
            None => Rows::Tip,
            Some(_) if scan.left() < (longest + longest / 4) * growth => {
                break Some(Gap::Deadline);
            }
            Some(next) => Rows::Next(next),
        };
        let sent = clock();
        let Ok(page) = page(daemon, route, &budget, scan.left(), page_rows, rows).await else {
            return (Vec::new(), Coverage::Unavailable);
        };
        let Some(page) = page.filter(|page| page.follows(cursor.as_ref())) else {
            if cursor.is_none() {
                return (Vec::new(), Coverage::Unavailable);
            }
            break Some(scan.gap());
        };
        longest = longest.max(clock().saturating_duration_since(sent));
        // A page that held all the rows asked of it was cut by that bound, so twice the rows take about twice the
        // time; a page the daemon bounds otherwise says nothing of a longer one.
        let wider = (page_rows * 2).min(DAEMON_PAGE_ROWS);
        growth = if page.rows.len() == page_rows && wider > page_rows {
            2
        } else {
            1
        };
        page_rows = wider;
        if cursor.is_none() {
            let measured = answers
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .bound();
            let held = measured.unwrap_or(longest / 4).min(budget.left() / 2);
            scan.deadline = deadline.checked_sub(held).unwrap_or(received.at);
        }
        let last = page.rows.last().map(|row| NextPage {
            as_of: page.known_as_of,
            created_commit_seq: row.object.created_commit_seq,
            object_id: row.object.object_id.clone(),
        });
        let mut stopped = None;
        for row in page.rows {
            if scan.left().is_zero() {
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
            kept.extend(Memory::of(row, &terms, received.unix_ms));
        }
        kept = best(limit, kept);
        if stopped.is_some() {
            break stopped;
        }
        if !page.truncated {
            break None;
        }
        if last.is_none() {
            break Some(Gap::ReadInterrupted);
        }
        cursor = last;
    };
    let asked = (!kept.is_empty() && !budget.left().is_zero()).then(|| clock());
    let Ok((results, unkeyed)) = keys(daemon, route, &budget, kept).await else {
        return (Vec::new(), Coverage::Unavailable);
    };
    // The calls' time counts where they made the answer, and where they outlasted the budget; calls that the
    // daemon failed with time left say nothing of what an answer takes.
    if let Some(asked) = asked.filter(|_| !results.is_empty() || budget.left().is_zero()) {
        answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .observe(clock().saturating_duration_since(asked));
    }
    let gap = gap.or(unkeyed);
    if budget.left().is_zero() {
        return (Vec::new(), partial(gap.unwrap_or(Gap::Deadline)));
    }
    (results, gap.map_or(COMPLETE, partial))
}

/// The daemon was lost during a Find: a call's connection ended while the budget lasted, or the daemon no longer accepts the route's root. The whole Find then answers
/// `unavailable`, on a later call as on the first.
struct Lost;

/// The answer of a `kernel.read` for `rows` within `limit`: `None` when `limit` is no time, the call outlasts it,
/// the daemon answers it with an error, or the answer holds no page.
async fn page<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    limit: Duration,
    max_rows: usize,
    rows: Rows<'_>,
) -> Result<Option<Page>, Lost> {
    if limit.is_zero() {
        return Ok(None);
    }
    let answer = daemon.read_at_most(route, rows, max_rows, limit).await;
    decoded(budget, answer, Page::well_formed)
}

/// A call's answer decoded and kept where `keep` holds, as [`page`] reads one; [`Lost`] for a call whose connection ended
/// with time left.
fn decoded<T: DeserializeOwned>(
    budget: &Budget<'_>,
    answer: Result<Vec<u8>, CallFailed>,
    keep: impl Fn(&T) -> bool,
) -> Result<Option<T>, Lost> {
    match answer {
        Ok(body) => match serde_json::from_slice::<T>(&body) {
            Ok(value) if keep(&value) => Ok(Some(value)),
            _ if refuses_root(&body) => Err(Lost),
            _ => Ok(None),
        },
        Err(CallFailed::Unanswered) if !budget.left().is_zero() => Err(Lost),
        Err(_) => Ok(None),
    }
}

/// The results of `kept`: each with its own chain's first id as its key, the revision it was read at and its
/// label, as long as its record is still served.
///
/// One chain lookup gives each memory's first id and its chain's head, and the ids it answers `unresolved` are
/// asked again in one request of their own, since the lookup's row total counts the ids asked beside them; a read
/// at the tip of the heads by id, on the surface the scan read, tells which heads are served. That read is one call
/// unless the heads pass the byte budget of one answer: a truncated answer is followed by a read of the heads it
/// left out, while it served one, at the first answer's `known_as_of`. A memory the lookups leave no key for, whose first id is no key of the contract's
/// length, whose head is another object or is not live or whose head no read serves is left out with the gap `read_interrupted`; a first
/// lookup or a read of the heads that the daemon fails or that outlasts the budget leaves out all of them, with
/// that gap or `deadline`, after the first cause met, and a call whose connection ends with time left is [`Lost`].
async fn keys<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    kept: Vec<Memory>,
) -> Result<(Vec<FindResult>, Option<Gap>), Lost> {
    if kept.is_empty() {
        return Ok((Vec::new(), None));
    }
    let ids: Vec<&str> = kept
        .iter()
        .map(|memory| memory.object_id.as_str())
        .collect();
    let Some(mut chains) = lookup(daemon, route, budget, &ids).await? else {
        return Ok((Vec::new(), Some(budget.gap())));
    };
    let unresolved: Vec<usize> = (0..chains.len())
        .filter(|&position| matches!(chains[position], Chain::Unresolved))
        .collect();
    if !unresolved.is_empty() {
        let again: Vec<&str> = unresolved.iter().map(|&position| ids[position]).collect();
        if let Some(answers) = lookup(daemon, route, budget, &again).await? {
            for (position, chain) in unresolved.into_iter().zip(answers) {
                chains[position] = chain;
            }
        }
    }
    let mut gap = None;
    let mut keyed = Vec::with_capacity(kept.len());
    for (memory, chain) in kept.into_iter().zip(chains) {
        match chain {
            Chain::Resolved {
                first_id,
                head_id,
                head_live: true,
            } if head_id == memory.object_id
                && (KEY_BYTES.0..=KEY_BYTES.1).contains(&first_id.len()) =>
            {
                keyed.push(Keyed {
                    memory,
                    first_id,
                    served: None,
                });
            }
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    if !served(daemon, route, budget, &mut keyed).await? {
        let left_out = keyed.iter().any(|keyed| keyed.served == Some(None));
        let first = gap.or(left_out.then_some(Gap::ReadInterrupted));
        return Ok((Vec::new(), first.or(Some(budget.gap()))));
    }
    let mut results = Vec::with_capacity(keyed.len());
    for keyed in keyed {
        match keyed.served {
            Some(Some(labeled)) => results.push(FindResult {
                source: MEMORY_SOURCE.to_owned(),
                key: keyed.first_id,
                revision: keyed.memory.revision,
                label: labeled.then_some(Label::Inferred),
            }),
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    Ok((results, gap))
}

/// The entries of one `kernel.chain` for `ids`, while the budget lasts: `None` when no time is left, the call
/// outlasts it, the daemon answers it with an error, or the answer does not hold one entry for each id.
async fn lookup<D: Daemon>(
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
    /// A read by id determines whether the daemon serves the head.
    served: Option<Option<bool>>,
}

async fn served<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    keyed: &mut [Keyed],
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
        let Some(heads) = page(daemon, route, budget, budget.left(), DAEMON_PAGE_ROWS, rows)
            .await?
            .filter(|heads| as_of.is_none_or(|as_of| as_of == heads.known_as_of))
        else {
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
            let same = head.in_contract() && revision == Ok(keyed.memory.revision);
            keyed.served = Some(same.then_some(head.labeled));
            progressed = true;
        }
        if !heads.truncated || !progressed {
            return Ok(true);
        }
    }
}
