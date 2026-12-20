//! Find over the workspace's memory: a scan of the daemon's ungated read at one pinned snapshot, the expiry rule,
//! the reference ranking, the cut at the limit, and one chain lookup that maps each result to its key.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Coverage, FindRequest, FindResult, Freshness, Gap, KEY_BYTES, Label, MAX_REVISION, RankEntry,
    expired, query_terms, rank,
};
use serde::Deserialize;

use crate::MEMORY_SOURCE;
use crate::route::{Daemon, NextPage};

/// The rows one Find reads at most, unless the gateway is given another bound: sixteen full pages.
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

/// A page of `kernel.read`, with the members the scan uses; the others are ignored.
#[derive(Deserialize)]
struct Page {
    state: State,
    #[serde(default)]
    known_as_of: i64,
    #[serde(default)]
    rows: Vec<Row>,
    #[serde(default)]
    truncated: bool,
}

#[derive(Deserialize)]
struct State {
    kind: String,
}

#[derive(Deserialize)]
struct Row {
    decision: Option<Decision>,
    labeled: bool,
    object: Object,
}

#[derive(Deserialize)]
struct Decision {
    decision_kind: String,
    payload: Payload,
}

#[derive(Deserialize)]
struct Payload {
    summary: String,
    rationale: String,
}

#[derive(Deserialize)]
struct Object {
    created_commit_seq: i64,
    domain_id: String,
    object_id: String,
    source_revision: i64,
}

/// An answer of `kernel.chain`, with the members Find uses.
#[derive(Deserialize)]
struct Chains {
    state: State,
    #[serde(default)]
    chains: Vec<Chain>,
}

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Chain {
    Resolved {
        first_id: String,
    },
    /// `absent` and `unresolved`: the id leads to no key.
    #[serde(other)]
    Unkeyed,
}

/// The state word of an answer the daemon served.
const AVAILABLE: &str = "available";

/// A memory the scan keeps: what ranks it, and what its result carries.
struct Memory {
    /// The summary, a line feed and the rationale.
    text: String,
    recency: u64,
    object_id: String,
    revision: u64,
    labeled: bool,
}

impl Memory {
    /// The row's memory where the scan keeps it: a memory decision whose stored revision is within the contract's
    /// range and that has not expired at `unix_ms`.
    fn of(row: Row, unix_ms: u64) -> Option<Self> {
        let decision = row.decision?;
        let revision = u64::try_from(row.object.source_revision)
            .ok()
            .filter(|revision| *revision <= MAX_REVISION)?;
        let payload = decision.payload;
        if row.object.domain_id != MEMORY_DOMAIN
            || expired(&decision.decision_kind, &payload.summary, unix_ms)
        {
            return None;
        }
        Some(Self {
            text: format!("{}\n{}", payload.summary, payload.rationale),
            recency: u64::try_from(row.object.created_commit_seq).unwrap_or(0),
            object_id: row.object.object_id,
            revision,
            labeled: row.labeled,
        })
    }
}

/// The best `limit` of `memories` for `query`, in rank order.
fn best(query: &str, limit: usize, memories: Vec<Memory>) -> Vec<Memory> {
    let entries: Vec<RankEntry<'_>> = memories
        .iter()
        .map(|memory| RankEntry {
            text: &memory.text,
            recency: memory.recency,
            id: memory.object_id.as_bytes(),
        })
        .collect();
    let order = rank(query, limit, &entries);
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

/// Searches the workspace's memory on `route` for `request`, with at most `scan_bound` rows read, and answers
/// the results and the memory source's coverage.
///
/// Coverage is `complete` only when the last page read was not truncated, and `partial` with the first cause met
/// otherwise; a first page that is not read answers `unavailable`. The rows a chain lookup leaves no key for are
/// left out, and their places are not filled from below the limit.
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
    if query_terms(&request.query).is_empty() {
        return (Vec::new(), complete);
    }
    let budget = Budget {
        deadline: received.at + Duration::from_millis(request.deadline_ms.into()),
        clock,
    };
    let limit = usize::try_from(request.limit).unwrap_or(usize::MAX);
    let mut kept: Vec<Memory> = Vec::new();
    let mut rows_read = 0usize;
    let mut next: Option<(i64, i64, String)> = None;
    let gap = loop {
        let page = match budget.left() {
            left if left.is_zero() => None,
            left => {
                let next = next.as_ref().map(|(as_of, seq, id)| NextPage {
                    as_of: *as_of,
                    created_commit_seq: *seq,
                    object_id: id,
                });
                daemon
                    .read(route, next, left)
                    .await
                    .ok()
                    .and_then(|body| serde_json::from_slice::<Page>(&body).ok())
                    .filter(|page| page.state.kind == AVAILABLE)
            }
        };
        let Some(page) = page else {
            if next.is_none() {
                return (Vec::new(), Coverage::Unavailable);
            }
            break Some(budget.gap());
        };
        rows_read = rows_read.saturating_add(page.rows.len());
        let as_of = next.as_ref().map_or(page.known_as_of, |(as_of, ..)| *as_of);
        let last = page.rows.last().map(|row| {
            (
                as_of,
                row.object.created_commit_seq,
                row.object.object_id.clone(),
            )
        });
        kept.extend(
            page.rows
                .into_iter()
                .filter_map(|row| Memory::of(row, received.unix_ms)),
        );
        kept = best(&request.query, limit, kept);
        if !page.truncated {
            break None;
        }
        if last.is_none() {
            break Some(Gap::ReadInterrupted);
        }
        if rows_read >= scan_bound {
            break Some(Gap::ScanBound);
        }
        next = last;
    };
    let (results, unkeyed) = keys(daemon, route, &budget, kept).await;
    let coverage = match gap.or(unkeyed) {
        None => complete,
        Some(gap) => Coverage::Partial {
            gap,
            freshness: Freshness::Current,
        },
    };
    (results, coverage)
}

/// The results of `kept` through one chain lookup: each with its own chain's first id as its key, the revision
/// it was read at and its label. A memory the lookup leaves no key for, or whose first id is no key of the
/// contract's length, is left out with the gap `read_interrupted`; a lookup that fails leaves out all of them.
async fn keys<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    kept: Vec<Memory>,
) -> (Vec<FindResult>, Option<Gap>) {
    if kept.is_empty() {
        return (Vec::new(), None);
    }
    let ids: Vec<&str> = kept
        .iter()
        .map(|memory| memory.object_id.as_str())
        .collect();
    let chains = match budget.left() {
        left if left.is_zero() => None,
        left => daemon
            .chain(route, &ids, left)
            .await
            .ok()
            .and_then(|body| serde_json::from_slice::<Chains>(&body).ok())
            .filter(|answer| answer.state.kind == AVAILABLE && answer.chains.len() == ids.len()),
    };
    let Some(answer) = chains else {
        return (Vec::new(), Some(budget.gap()));
    };
    let mut gap = None;
    let mut results = Vec::with_capacity(kept.len());
    for (memory, chain) in kept.into_iter().zip(answer.chains) {
        match chain {
            Chain::Resolved { first_id }
                if (KEY_BYTES.0..=KEY_BYTES.1).contains(&first_id.len()) =>
            {
                results.push(FindResult {
                    source: MEMORY_SOURCE.to_owned(),
                    key: first_id,
                    revision: memory.revision,
                    label: memory.labeled.then_some(Label::Inferred),
                });
            }
            _ => gap = Some(Gap::ReadInterrupted),
        }
    }
    (results, gap)
}
