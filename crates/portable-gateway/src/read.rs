//! Read of one memory by its key and the revision the caller holds: one chain lookup of the key, a read of the
//! head at the tip unless the lookup reports it as hidden, and only then the comparison of keys and revisions. The
//! head is read first so a key whose
//! head the binding may not see never answers `changed`, which would name a revision; this costs one read on the
//! `changed` path. The crate's documentation states what Read serves and its residuals.

use std::time::Instant;

use portable_contract::{
    Attribution, KEY_BYTES, Label, MAX_REVISION, MemoryContent, Pair, Provenance, ReadOutcome,
    ReadRequest,
};

use crate::find::{Budget, Chain, Clock, Met, Row, Source, lookup, names_fit, page, since};
use crate::route::{Daemon, Rows};

/// Answers `request` from `source`, as [`Gateway::read`](crate::Gateway::read) states, within the budget that starts
/// at `received`. If the budget has ended when [`judged`] returns, `read` returns `ReadOutcome::Unavailable`. Where it
/// `tells_since`, the records taken behind the pair stand beside `content` and `changed` ([`since`]): they are asked for
/// behind the outcome, so what was taken between the two is among them.
pub(crate) async fn read<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    clock: &Clock,
    met: &Met,
    request: &ReadRequest,
    received: Instant,
    tells_since: bool,
) -> (ReadOutcome, Option<Vec<Pair>>) {
    let Some(budget) = Budget::starting(received, request.deadline_ms, clock, met) else {
        return (ReadOutcome::Unavailable, None);
    };
    let pair = (request.key.as_str(), request.revision);
    let outcome = judged(daemon, source, &budget, pair)
        .await
        .map(|(outcome, _)| outcome)
        .filter(|_| !budget.left().is_zero())
        .unwrap_or(ReadOutcome::Unavailable);
    let since = match outcome {
        ReadOutcome::Content { .. } | ReadOutcome::Changed { .. } if tells_since => {
            since(daemon, source, &budget, pair).await
        }
        _ => None,
    };
    (outcome, since)
}

/// What a Read of a pair gives, and beside `content` the object id of the head it was read from, which a
/// [`write`](crate::write) names to the daemon, and the corrections on the way from the record's first version to that
/// head, as the lookup counted them. Beside another outcome the two say nothing.
pub(crate) type Judged = (ReadOutcome, (String, u64));

/// The outcome of a Read of `pair`, a key and a revision, or `None` where it is `unavailable`. A head whose read returns a complete page with no
/// row is looked up once more: the same head answers `missing`, and a head that moved is read and answered from its
/// row under the current key that lookup names. That lookup holds the moved head to the first's checks in
/// [`resolve`]: a head that is not live, that the lookup reports as hidden, whose current key passes a key's bounds or
/// whose revision lies outside the contract's range answers `missing` with no read. Where the moved head's read
/// returns no row either, a third lookup
/// decides by the same rule: the moved head again, or no such head, answers `missing`, from one state; another live
/// head that it does not report as hidden answers `unavailable`, since the record moved twice during the Read.
/// Nothing is read after the third lookup.
/// A head's read that [`head_row`] takes as no evidence answers `unavailable` with no further lookup, and so does a
/// head's row at another revision than the lookup it follows names, since one id has one stored revision. So does a
/// row the contract serves with the labeled mark where that lookup gave no caution ([`at_revision`]).
pub(crate) async fn judged<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    pair: (&str, u64),
) -> Option<Judged> {
    const MISSING: Judged = (ReadOutcome::Missing, (String::new(), 0));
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
    let hops = head.hops;
    (row.object.source_revision == head.revision && !unworded)
        .then(|| (compare(pair, source, head, row), (head_id, hops)))
}

/// What one lookup of a key gives.
enum Resolved {
    /// The key leads to no record, or to a head that is not live, that the lookup reports as hidden, whose key passes
    /// the contract's bound or whose revision lies outside the contract's range.
    Missing,
    Head(Head),
}

/// A live head; a single lookup supplies its `id`, `current_key`, stored `revision`, `hops` and `caution`.
struct Head {
    id: String,
    /// The first id of the head's own chain.
    current_key: String,
    revision: i64,
    /// The corrections on the way from `current_key` to the head.
    hops: u64,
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
    let mut chains = lookup(daemon, source, budget, &[key], true).await.ok()??;
    match chains.pop()? {
        Chain::Resolved {
            head_id,
            head_first_id,
            head_revision,
            head_hops,
            head_live: true,
            head_hidden: false,
            caution,
            ..
        } if (KEY_BYTES.0..=KEY_BYTES.1).contains(&head_first_id.len())
            && u64::try_from(head_revision).is_ok_and(|revision| revision <= MAX_REVISION) =>
        {
            Some(Resolved::Head(Head {
                id: head_id,
                current_key: head_first_id,
                revision: head_revision,
                hops: head_hops,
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
/// [`Payload::answered`](crate::find::Payload::answered) gives them, with the label that
/// [`Payload::label`](crate::find::Payload::label) gives the row by `caution`, the word of the lookup that resolved the key to this head, and with the
/// scope, the author and the applicability that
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
    let label = decision.payload.label(row.labeled, caution);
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
            label,
            scope,
            author,
            applies_to,
        },
    }
}
