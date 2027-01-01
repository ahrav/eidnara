//! Read of one memory by its key and the revision the caller holds: one chain lookup of the key, a read of the
//! head at the tip, and only then the comparison of keys and revisions. The head is read first so a key whose
//! head the binding may not see never answers `changed`, which would name a revision; this costs one read on the
//! `changed` path. The crate's documentation states what Read serves and its residuals.

use std::collections::HashMap;
use std::time::Instant;

use portable_contract::{
    Attribution, KEY_BYTES, Label, MAX_REVISION, MemoryContent, Provenance, ReadOutcome,
    ReadRequest,
};

use crate::find::{Budget, Chain, Clock, Met, Row, Source, lookup, names_fit, page};
use crate::route::{Daemon, Rows};

/// Answers `request` from `source`, as [`Gateway::read`](crate::Gateway::read) states, within the budget that starts
/// at `received`. If the budget has ended when [`judged`] returns, `read` returns `ReadOutcome::Unavailable`.
pub(crate) async fn read<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    clock: &Clock,
    met: &Met,
    request: &ReadRequest,
    received: Instant,
) -> ReadOutcome {
    let Some(budget) = Budget::starting(received, request.deadline_ms, clock, met) else {
        return ReadOutcome::Unavailable;
    };
    judged(daemon, source, &budget, (&request.key, request.revision))
        .await
        .map(|(outcome, _)| outcome)
        .filter(|_| !budget.left().is_zero())
        .unwrap_or(ReadOutcome::Unavailable)
}

/// What a Read of a pair gives, and beside `content` the object id of the head it was read from, which a
/// [`write`](crate::write) names to the daemon. Beside another outcome the id says nothing.
pub(crate) type Judged = (ReadOutcome, String);

/// The outcome of a Read of `pair`, a key and a revision, or `None` where it is `unavailable`. A head whose read returns a complete page with no
/// row is looked up once more: the same head answers `missing`, and a head that moved is read and answered from its
/// row under the current key that lookup names. That lookup holds the moved head to the first's checks in
/// [`resolve`]: a head that is not live, whose current key passes a key's bounds or whose revision lies outside the
/// contract's range answers `missing` with no read. Where the moved head's read returns no row either, a third lookup
/// decides by the same rule: the moved head again, or no live head, answers `missing`, from one state; another live
/// head answers `unavailable`, since the record moved twice during the Read. Nothing is read after the third lookup.
/// A head's read that [`head_row`] takes as no evidence answers `unavailable` with no further lookup, and so does a
/// head's row at another revision than the lookup it follows names, since one id has one stored revision. So does a
/// row the contract serves with the labeled mark where that lookup gave no caution ([`at_revision`]).
pub(crate) async fn judged<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    pair: (&str, u64),
) -> Option<Judged> {
    const MISSING: Judged = (ReadOutcome::Missing, String::new());
    let Resolved::Head(head) = resolve(daemon, source, budget, pair.0).await? else {
        return Some(MISSING);
    };
    if let Some(row) = head_row(daemon, source, budget, &head.id).await? {
        return at_revision(pair, source, head, row);
    }
    let Resolved::Head(moved) = resolve(daemon, source, budget, pair.0).await? else {
        return Some(MISSING);
    };
    if moved.id == head.id {
        return Some(MISSING);
    }
    if let Some(row) = head_row(daemon, source, budget, &moved.id).await? {
        return at_revision(pair, source, moved, row);
    }
    let Resolved::Head(again) = resolve(daemon, source, budget, pair.0).await? else {
        return Some(MISSING);
    };
    (again.id == moved.id).then_some(MISSING)
}

/// `head_row` reads `head_id` at the tip. `Some(None)` means a complete page holds no row. Read answers
/// `unavailable` on an outer `None`: the read failed, outlasted the budget or lost the daemon, its answer holds no
/// page, a truncated page holds no row, or the page holds what a read of one id cannot give, a row of another id
/// or more than one row, and so is no evidence of the head.
async fn head_row<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    head_id: &str,
) -> Option<Option<Row>> {
    let heads = [head_id];
    let page = page(
        daemon,
        source,
        budget,
        Rows::Objects {
            ids: &heads,
            as_of: None,
        },
    )
    .await
    .ok()??;
    let is_whole = page.is_whole();
    let mut rows = page.rows.into_iter();
    match (rows.next(), rows.next()) {
        (Some(row), None) if row.object.object_id == head_id => Some(Some(row)),
        (None, _) if is_whole => Some(None),
        _ => None,
    }
}

/// The outcome for the head `row` that a read served after a lookup named `head` at its `revision`: `None` where
/// the two reads saw two states, else what [`compare`] answers. They did where the row stands at another revision,
/// which no state of the store gives, and where the contract serves the row and it carries the labeled mark while
/// the lookup gave no caution: the lookup read the head hidden or served with no label, and no word for its label
/// was read.
fn at_revision<R>(
    pair: (&str, u64),
    source: &Source<'_, R>,
    head: Head,
    row: Row,
) -> Option<Judged> {
    let unworded = head.caution.is_none() && row.labeled && row.ranks();
    let head_id = head.id.clone();
    (row.object.source_revision == head.revision && !unworded)
        .then(|| (compare(pair, source, head, row), head_id))
}

/// What one lookup of a key gives.
enum Resolved {
    /// The key leads to no record, or to a head that is not live, whose key passes the contract's bound or whose
    /// revision lies outside the contract's range.
    Missing,
    Head(Head),
}

/// A live head; a single lookup supplies its `id`, `current_key`, stored `revision` and `caution`.
struct Head {
    id: String,
    /// The first id of the head's own chain.
    current_key: String,
    revision: i64,
    caution: Option<Label>,
}

/// One chain lookup of `key`; `None` where Read answers `unavailable`: the lookup failed or outlasted the
/// budget, the daemon was lost, the key's walk passed a bound of the lookup, or the answer holds a state the
/// gateway does not know.
async fn resolve<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    key: &str,
) -> Option<Resolved> {
    let mut chains = lookup(daemon, source, budget, &[key]).await.ok()??;
    resolved(chains.pop()?)
}

/// What one entry of a chain lookup gives, as [`resolve`] reads it; `None` where Read answers `unavailable`.
fn resolved(chain: Chain) -> Option<Resolved> {
    match chain {
        Chain::Resolved {
            head_id,
            head_first_id,
            head_revision,
            head_live: true,
            caution,
            ..
        } if (KEY_BYTES.0..=KEY_BYTES.1).contains(&head_first_id.len())
            && u64::try_from(head_revision).is_ok_and(|revision| revision <= MAX_REVISION) =>
        {
            Some(Resolved::Head(Head {
                id: head_id,
                current_key: head_first_id,
                revision: head_revision,
                caution,
            }))
        }
        Chain::Unresolved | Chain::Unknown => None,
        Chain::Resolved { .. } | Chain::Absent => Some(Resolved::Missing),
    }
}

/// The outcome for the head `row` the read served under `current_key`: `missing` for a row the contract does not
/// serve by its portable fields ([`Row::ranks`]), or that stores a name out of its bounds ([`names_fit`]); `changed` naming the current key and the head's revision where
/// `pair` names another key or another revision; else the content of that same row, its texts as
/// [`Payload::answered`](crate::find::Payload::answered) gives them, labeled with `caution`, the word of the lookup
/// that resolved the key to this head, with the scope, the author and the applicability that
/// [`Source::take_attribution`](crate::find::Source::take_attribution) reads from it. The head's own object id is no key
/// and its length is not tested: the key is `current_key`, which [`resolve`] holds to a key's bounds.
fn compare<R>(pair: (&str, u64), source: &Source<'_, R>, head: Head, row: Row) -> ReadOutcome {
    let Head {
        current_key,
        caution,
        ..
    } = head;
    let revision = u64::try_from(row.object.source_revision).ok();
    let (true, Some(revision), Some(mut decision)) = (row.ranks(), revision, row.decision) else {
        return ReadOutcome::Missing;
    };
    let attribution = source
        .take_attribution(&row.scope_id, &mut decision.payload)
        .unwrap_or(Attribution::WORKSPACE);
    if !names_fit(&attribution) {
        return ReadOutcome::Missing;
    }
    if pair != (current_key.as_str(), revision) {
        return ReadOutcome::Changed {
            key: current_key,
            revision,
        };
    }
    let Attribution {
        scope,
        author,
        applies_to,
    } = attribution;
    let (summary, rationale) = decision.payload.answered();
    ReadOutcome::Content {
        revision,
        content: MemoryContent {
            category: decision.decision_kind,
            summary,
            rationale,
        },
        provenance: Provenance {
            source_kind: row.object.source_kind,
            lineage: row.object.source_id,
            label: caution,
            scope,
            author,
            applies_to,
        },
    }
}

/// What a Read of a pair that a binding was answered `content` for would answer now, less its text (prototype of the
/// outside seat h572).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Standing {
    /// `content`: the pair still names the record's current key and revision, under the label that Read would answer.
    Current(Option<Label>),
    /// `changed`, with the pair that Read would name.
    Changed { key: String, revision: u64 },
    /// `missing`.
    Missing,
}

impl Standing {
    fn of(judged: Option<Judged>) -> Option<Self> {
        match judged?.0 {
            ReadOutcome::Content { provenance, .. } => Some(Self::Current(provenance.label)),
            ReadOutcome::Changed { key, revision } => Some(Self::Changed { key, revision }),
            ReadOutcome::Missing => Some(Self::Missing),
            _ => None,
        }
    }
}

/// The most pairs one lookup and one read of heads take, as `kernel.chain` and a read by id take ids.
const STANDING_IDS: usize = 64;

/// For each of `pairs`, what a Read of it would answer now, less its text; `None` where that Read would answer
/// `unavailable`, or the budget ended first. Beside them, the oldest state that a read of the heads was answered at,
/// `None` where no such read was used.
///
/// Each 64 pairs take one chain lookup of their keys and one read of the heads that it names, at the tip, and each
/// head's row is then judged as [`judged`] judges it ([`at_revision`], [`compare`]). A pair is judged by a Read's own
/// calls instead ([`judged`]) where that is not enough to answer as a Read does: its key's walk passed a bound of
/// the shared lookup, its head is another pair's too, or the read of the heads holds no row for its head, which
/// moved, is not served, or was left out of a truncated page.
pub(crate) async fn standing<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    pairs: &[(&str, u64)],
) -> (Vec<Option<Standing>>, Option<u64>) {
    enum Interim {
        Missing,
        Head(Head),
        Alone,
    }
    let mut standings = Vec::with_capacity(pairs.len());
    let mut oldest: Option<u64> = None;
    for chunk in pairs.chunks(STANDING_IDS) {
        let keys: Vec<&str> = chunk.iter().map(|pair| pair.0).collect();
        let Ok(Some(chains)) = lookup(daemon, source, budget, &keys).await else {
            standings.extend(chunk.iter().map(|_| None));
            continue;
        };
        let mut ids: Vec<String> = Vec::new();
        let interims: Vec<Interim> = (chains.into_iter())
            .map(|chain| match resolved(chain) {
                None => Interim::Alone,
                Some(Resolved::Missing) => Interim::Missing,
                Some(Resolved::Head(head)) if ids.contains(&head.id) => Interim::Alone,
                Some(Resolved::Head(head)) => {
                    ids.push(head.id.clone());
                    Interim::Head(head)
                }
            })
            .collect();
        let mut rows: HashMap<String, Row> = HashMap::new();
        let mut is_read = ids.is_empty();
        if !ids.is_empty() {
            let heads: Vec<&str> = ids.iter().map(String::as_str).collect();
            let asked = Rows::Objects {
                ids: &heads,
                as_of: None,
            };
            if let Ok(Some(page)) = page(daemon, source, budget, asked).await {
                is_read = true;
                oldest = Some(oldest.map_or(page.state(), |at| at.min(page.state())));
                for row in page.rows {
                    rows.insert(row.object.object_id.clone(), row);
                }
            }
        }
        for (pair, interim) in chunk.iter().zip(interims) {
            let standing = match interim {
                _ if !is_read => None,
                Interim::Missing => Some(Standing::Missing),
                Interim::Head(head) => match rows.remove(&head.id) {
                    Some(row) => Standing::of(at_revision(*pair, source, head, row)),
                    None => Standing::of(judged(daemon, source, budget, *pair).await),
                },
                Interim::Alone => Standing::of(judged(daemon, source, budget, *pair).await),
            };
            standings.push(standing.filter(|_| !budget.left().is_zero()));
        }
    }
    (standings, oldest)
}
