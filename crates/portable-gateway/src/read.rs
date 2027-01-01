//! Read of one memory by its key and the revision the caller holds: one chain lookup of the key, a read of the
//! head at the tip, and only then the comparison of keys and revisions. The head is read first so a key whose
//! head the binding may not see never answers `changed`, which would name a revision; this costs one read on the
//! `changed` path. The crate's documentation states what Read serves and its residuals.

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
        .map(|(outcome, _, _)| outcome)
        .filter(|_| !budget.left().is_zero())
        .unwrap_or(ReadOutcome::Unavailable)
}

/// What a Read of a pair gives, and beside `content` the object id of the head it was read from, which a
/// [`write`](crate::write) names to the daemon, and the snapshot that the head's read was served at, which a write
/// with a basis hands on as the token's. Beside another outcome the id and the snapshot say nothing.
pub(crate) type Judged = (ReadOutcome, String, u64);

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
    const MISSING: Judged = (ReadOutcome::Missing, String::new(), 0);
    let Resolved::Head(head) = resolve(daemon, source, budget, pair.0).await? else {
        return Some(MISSING);
    };
    if let Some((row, as_of)) = head_row(daemon, source, budget, &head.id).await? {
        return at_revision(pair, source, head, row, as_of);
    }
    let Resolved::Head(moved) = resolve(daemon, source, budget, pair.0).await? else {
        return Some(MISSING);
    };
    if moved.id == head.id {
        return Some(MISSING);
    }
    if let Some((row, as_of)) = head_row(daemon, source, budget, &moved.id).await? {
        return at_revision(pair, source, moved, row, as_of);
    }
    let Resolved::Head(again) = resolve(daemon, source, budget, pair.0).await? else {
        return Some(MISSING);
    };
    (again.id == moved.id).then_some(MISSING)
}

/// `head_row` reads `head_id` at the tip, and gives beside the row the snapshot that the page was served at.
/// `Some(None)` means a complete page holds no row. Read answers
/// `unavailable` on an outer `None`: the read failed, outlasted the budget or lost the daemon, its answer holds no
/// page, a truncated page holds no row, or the page holds what a read of one id cannot give, a row of another id
/// or more than one row, and so is no evidence of the head.
async fn head_row<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    head_id: &str,
) -> Option<Option<(Row, u64)>> {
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
    let as_of = page.known_as_of;
    let mut rows = page.rows.into_iter();
    match (rows.next(), rows.next()) {
        (Some(row), None) if row.object.object_id == head_id => Some(Some((row, as_of))),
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
    as_of: u64,
) -> Option<Judged> {
    let unworded = head.caution.is_none() && row.labeled && row.ranks();
    let head_id = head.id.clone();
    (row.object.source_revision == head.revision && !unworded)
        .then(|| (compare(pair, source, head, row), head_id, as_of))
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

/// What a lookup's entry for a key gives; `None` where Read answers `unavailable`.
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

/// The heads of `pairs`, each with the snapshot it was read at, where one lookup of their keys and one read of their
/// heads show that a Read of each pair answers `content`: every key leads to a live head, the one whole page holds each
/// head's row once, and [`at_revision`] answers `content` for each. `None` says nothing of the pairs: a call failed, or
/// one of them reads otherwise or cannot be judged from the two calls, and the caller judges each pair by [`judged`].
pub(crate) async fn all_current<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    pairs: &[(&str, u64)],
) -> Option<Vec<(String, u64)>> {
    let keys: Vec<&str> = pairs.iter().map(|pair| pair.0).collect();
    let chains = lookup(daemon, source, budget, &keys).await.ok()??;
    let mut heads = Vec::with_capacity(chains.len());
    for chain in chains {
        let Resolved::Head(head) = resolved(chain)? else {
            return None;
        };
        heads.push(head);
    }
    let ids: Vec<&str> = heads.iter().map(|head| &*head.id).collect();
    let rows = Rows::Objects {
        ids: &ids,
        as_of: None,
    };
    let page = page(daemon, source, budget, rows).await.ok()??;
    if !page.is_whole() || page.rows.len() != heads.len() {
        return None;
    }
    let as_of = page.known_as_of;
    let mut rows = page.rows;
    let mut current = Vec::with_capacity(heads.len());
    for (pair, head) in pairs.iter().zip(heads) {
        let at = (rows.iter()).position(|row| row.object.object_id == head.id)?;
        let row = rows.swap_remove(at);
        let (ReadOutcome::Content { .. }, id, as_of) =
            at_revision(*pair, source, head, row, as_of)?
        else {
            return None;
        };
        current.push((id, as_of));
    }
    Some(current)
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
