//! Find over the workspace's memory: a scan of the daemon's ungated read at one pinned snapshot, the expiry rule,
//! the reference ranking, the cut at the limit, one chain lookup that maps each result to its key, and a read of
//! the results' heads at the tip that leaves out a record hidden since the scan read it. The module also holds the
//! daemon's answers as the gateway decodes them, the rule of which rows the contract serves, and the budgeted
//! calls, which Read shares.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Counted, Coverage, FindRequest, FindResult, Freshness, Gap, KEY_BYTES, Label,
    MAX_LINEAGE_BYTES, MAX_REVISION, MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, expired,
    matched_terms, query_terms, rank_counted,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::MEMORY_SOURCE;
use crate::route::{CallFailed, Daemon, NextPage, Rows};

/// The scan bound a gateway has unless it is given another: a scan that has read this many rows or more and has
/// more to read stops. Sixteen full pages hold this many rows.
pub const DEFAULT_SCAN_BOUND: usize = 131_072;

/// The kernel domain of the plugins' memory.
const MEMORY_DOMAIN: &str = "memory";

/// The instant a request was received: on the gateway's clock, where its deadline starts, and as wall time, which
/// decides what has expired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Received {
    pub at: Instant,
    /// Milliseconds since 1970-01-01T00:00:00Z.
    pub unix_ms: u64,
}

impl Received {
    /// The present instant on both clocks.
    pub fn now() -> Self {
        let unix_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| {
                u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
            });
        Self {
            at: Instant::now(),
            unix_ms,
        }
    }
}

/// The clock the gateway measures its deadlines on.
pub(crate) type Clock = std::sync::Arc<dyn Fn() -> Instant + Send + Sync>;

/// A page of `kernel.read`, with the members the gateway uses; the others are ignored. An answer that holds no
/// page, as one whose state is not available, does not decode.
#[derive(Deserialize)]
pub(crate) struct Page {
    state: State,
    known_as_of: i64,
    pub(crate) rows: Vec<Row>,
    truncated: bool,
}

#[derive(Deserialize)]
struct State {
    kind: String,
}

#[derive(Deserialize)]
pub(crate) struct Row {
    pub(crate) decision: Option<Decision>,
    labeled: bool,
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
    created_commit_seq: i64,
    domain_id: String,
    pub(crate) object_id: String,
    source_revision: i64,
    pub(crate) source_kind: String,
    /// The lineage the writer named.
    pub(crate) source_id: String,
}

impl Row {
    /// The row's stored revision where the contract serves the row as a memory: a decision of the memory domain
    /// whose revision, source kind, lineage and three text fields lie within the contract's bounds. Find returns
    /// no other row, and Read answers any other head `missing`.
    pub(crate) fn served_revision(&self) -> Option<u64> {
        let decision = self.decision.as_ref()?;
        let texts = [
            &decision.decision_kind,
            &decision.payload.summary,
            &decision.payload.rationale,
        ];
        let within = self.object.domain_id == MEMORY_DOMAIN
            && self.object.source_kind.len() <= MAX_SOURCE_KIND_BYTES
            && self.object.source_id.len() <= MAX_LINEAGE_BYTES
            && texts.iter().all(|text| text.len() <= MAX_TEXT_FIELD_BYTES);
        u64::try_from(self.object.source_revision)
            .ok()
            .filter(|revision| within && *revision <= MAX_REVISION)
    }

    /// The label the row is served with: `inferred` for a row the read labels, else none.
    pub(crate) fn label(&self) -> Option<Label> {
        self.labeled.then_some(Label::Inferred)
    }
}

/// An answer of `kernel.chain`, with the members the gateway uses.
#[derive(Deserialize)]
struct Chains {
    state: State,
    chains: Vec<Chain>,
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(crate) enum Chain {
    Resolved {
        /// The first id of the asked id's own chain: Find's key for the row it read.
        first_id: String,
        head_id: String,
        /// The first id of the head's own chain: the record's current key.
        head_first_id: String,
        head_live: bool,
    },
    /// The walk passed a bound of the lookup; the request's row total depends on the ids asked beside the id.
    Unresolved,
    /// `absent`: the id leads to no key.
    Absent,
    /// A state word this gateway does not know, which no answer reads as proof that a record is gone.
    #[serde(other)]
    Unknown,
}

/// The state word of an answer the daemon served.
const AVAILABLE: &str = "available";

/// A memory the scan keeps: what ranks it, and what its result carries.
struct Memory {
    /// How many of the query's terms its summary, a line feed and its rationale contain.
    matched: usize,
    recency: u64,
    object_id: String,
    revision: u64,
    label: Option<Label>,
}

impl Memory {
    /// The row's memory where the scan keeps it: a memory the contract serves, that has not expired at `unix_ms`
    /// and that contains at least one of `terms`.
    fn of(row: Row, terms: &[String], unix_ms: u64) -> Option<Self> {
        let revision = row.served_revision()?;
        let label = row.label();
        let decision = row.decision?;
        let payload = decision.payload;
        if expired(&decision.decision_kind, &payload.summary, unix_ms) {
            return None;
        }
        let text = format!("{}\n{}", payload.summary, payload.rationale);
        let matched = matched_terms(terms, &text);
        (matched > 0).then(|| Self {
            matched,
            recency: u64::try_from(row.object.created_commit_seq).unwrap_or(0),
            object_id: row.object.object_id,
            revision,
            label,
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

/// The time an operation has left at the clock's present instant.
pub(crate) struct Budget<'a> {
    deadline: Instant,
    clock: &'a Clock,
}

impl<'a> Budget<'a> {
    /// The budget of a request received at `received` with `deadline_ms`, measured on `clock`.
    pub(crate) fn new(clock: &'a Clock, received: Instant, deadline_ms: u32) -> Self {
        Self {
            deadline: received + Duration::from_millis(deadline_ms.into()),
            clock,
        }
    }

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

/// Where the scan's next page starts: the first page's snapshot and the last row read.
struct Cursor {
    as_of: i64,
    created_commit_seq: i64,
    object_id: String,
}

impl Cursor {
    fn next_page(&self) -> Rows<'_> {
        Rows::Next(NextPage {
            as_of: self.as_of,
            created_commit_seq: self.created_commit_seq,
            object_id: &self.object_id,
        })
    }
}

/// Searches the workspace's memory on `route` for `request`, and answers the results and the memory source's
/// coverage. The scan stops at the first page that is not truncated, or once it has read `scan_bound` rows or
/// more with more to read.
///
/// Coverage is `complete` only when the last page read was not truncated, and `partial` with the first cause met
/// otherwise; a first page that is not read, and a daemon lost at any call, answer `unavailable`. The budget is
/// checked before each call and before each row is matched, so work stops at the deadline within the matching of
/// one row, with no result. The rows [`keys`] leaves out are not replaced from below the limit.
pub(crate) async fn search<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    request: &FindRequest,
    received: Received,
    scan_bound: usize,
) -> (Vec<FindResult>, Coverage) {
    let complete = Coverage::Complete {
        freshness: Freshness::Current,
    };
    let terms = query_terms(&request.query);
    if terms.is_empty() {
        return (Vec::new(), complete);
    }
    let budget = Budget::new(clock, received.at, request.deadline_ms);
    let limit = usize::try_from(request.limit).unwrap_or(usize::MAX);
    let mut kept: Vec<Memory> = Vec::new();
    let mut rows_read = 0usize;
    let mut cursor: Option<Cursor> = None;
    let gap = loop {
        let rows = cursor.as_ref().map_or(Rows::Tip, Cursor::next_page);
        let Ok(page) = page(daemon, route, &budget, rows).await else {
            return (Vec::new(), Coverage::Unavailable);
        };
        let Some(page) = page else {
            if cursor.is_none() {
                return (Vec::new(), Coverage::Unavailable);
            }
            break Some(budget.gap());
        };
        rows_read = rows_read.saturating_add(page.rows.len());
        let as_of = cursor
            .as_ref()
            .map_or(page.known_as_of, |cursor| cursor.as_of);
        let last = page.rows.last().map(|row| Cursor {
            as_of,
            created_commit_seq: row.object.created_commit_seq,
            object_id: row.object.object_id.clone(),
        });
        for row in page.rows {
            if budget.left().is_zero() {
                let gap = Gap::Deadline;
                return (
                    Vec::new(),
                    Coverage::Partial {
                        gap,
                        freshness: Freshness::Current,
                    },
                );
            }
            kept.extend(Memory::of(row, &terms, received.unix_ms));
        }
        kept = best(limit, kept);
        if !page.truncated {
            break None;
        }
        if last.is_none() {
            break Some(Gap::ReadInterrupted);
        }
        if rows_read >= scan_bound {
            break Some(Gap::ScanBound);
        }
        cursor = last;
    };
    let Ok((results, unkeyed)) = keys(daemon, route, &budget, kept).await else {
        return (Vec::new(), Coverage::Unavailable);
    };
    let coverage = match gap.or(unkeyed) {
        None => complete,
        Some(gap) => Coverage::Partial {
            gap,
            freshness: Freshness::Current,
        },
    };
    (results, coverage)
}

/// The daemon was lost during an operation: a call got no answer while the budget lasted. A Find then answers
/// `unavailable`, on a later call as on the first, and so does a Read.
pub(crate) struct Lost;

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
    decoded(budget, answer, |page: &Page| page.state.kind == AVAILABLE)
}

/// A call's answer decoded and kept where `keep` holds, as [`page`] reads one; [`Lost`] for a call that got no answer
/// with time left.
fn decoded<T: DeserializeOwned>(
    budget: &Budget<'_>,
    answer: Result<Vec<u8>, CallFailed>,
    keep: impl Fn(&T) -> bool,
) -> Result<Option<T>, Lost> {
    match answer {
        Ok(body) => Ok(serde_json::from_slice::<T>(&body).ok().filter(keep)),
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
/// left out, while it served one. A memory the lookups leave no key for, whose first id is no key of the contract's
/// length, whose head is not live or whose head no read serves is left out with the gap `read_interrupted`; a first
/// lookup or a read of the heads that the daemon fails or that outlasts the budget leaves out all of them, with
/// that gap or `deadline`, after the first cause met, and a call that gets no answer with time left is [`Lost`]. A
/// memory corrected since it was read keeps its own first id and the revision it was read at.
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
                ..
            } if (KEY_BYTES.0..=KEY_BYTES.1).contains(&first_id.len()) => {
                keyed.push(Keyed {
                    memory,
                    first_id,
                    head_id,
                    served: false,
                });
            }
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    loop {
        let unread: Vec<&str> = keyed
            .iter()
            .filter(|keyed| !keyed.served)
            .map(|keyed| keyed.head_id.as_str())
            .collect();
        if unread.is_empty() {
            break;
        }
        let Some(heads) = page(daemon, route, budget, Rows::Objects(&unread)).await? else {
            return Ok((Vec::new(), gap.or(Some(budget.gap()))));
        };
        let mut progressed = false;
        for keyed in keyed.iter_mut().filter(|keyed| !keyed.served) {
            if heads
                .rows
                .iter()
                .any(|row| row.object.object_id == keyed.head_id)
            {
                keyed.served = true;
                progressed = true;
            }
        }
        if !heads.truncated || !progressed {
            break;
        }
    }
    let mut results = Vec::with_capacity(keyed.len());
    for keyed in keyed {
        if keyed.served {
            results.push(FindResult {
                source: MEMORY_SOURCE.to_owned(),
                key: keyed.first_id,
                revision: keyed.memory.revision,
                label: keyed.memory.label,
            });
        } else {
            gap = Some(Gap::ReadInterrupted);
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

/// A memory the chain lookup gave a key and a live head, and whether a read at the tip served that head.
struct Keyed {
    memory: Memory,
    first_id: String,
    head_id: String,
    served: bool,
}
