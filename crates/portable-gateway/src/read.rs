//! Read of one memory by its key and the revision the caller holds: one chain lookup of the key, a read of the
//! head at the tip, and only then the comparison of keys and revisions. The head is read first so a key whose
//! head the binding may not see never answers `changed`, which would name a revision; this costs one read on the
//! `changed` path. The crate's documentation states what Read serves and its residuals.

use std::time::Instant;

use portable_contract::{
    KEY_BYTES, Label, MAX_REVISION, MemoryContent, Provenance, ReadOutcome, ReadRequest, Scope,
};

use crate::find::{Budget, Chain, Clock, Met, Row, Source, lookup, page};
use crate::route::{Daemon, Rows};

/// Answers `request` from `source`, as [`Gateway::read`](crate::Gateway::read) states, within the budget that starts
/// at `received`. If the budget has ended when `answer` returns, `read` returns `ReadOutcome::Unavailable`.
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
    answer(daemon, source, &budget, request)
        .await
        .filter(|_| !budget.left().is_zero())
        .unwrap_or(ReadOutcome::Unavailable)
}

/// The outcome of `request`, or `None` where it is `unavailable`. A head whose read returns a complete page with no
/// row is looked up once more: the same head answers `missing`, and a head that moved is read and answered from its
/// row under the current key that lookup names. That lookup holds the moved head to the first's checks in
/// [`resolve`]: a head that is not live, whose current key passes a key's bounds or whose revision lies outside the
/// contract's range answers `missing` with no read. Where the moved head's read returns no row either, a third lookup
/// decides by the same rule: the moved head again, or no live head, answers `missing`, from one state; another live
/// head answers `unavailable`, since the record moved twice during the Read. Nothing is read after the third lookup.
/// A head's read that [`head_row`] takes as no evidence answers `unavailable` with no further lookup, and so does a
/// head's row at another revision than the lookup it follows names, since one id has one stored revision. So does a
/// row the contract serves with the labeled mark where that lookup gave no caution ([`at_revision`]).
async fn answer<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    request: &ReadRequest,
) -> Option<ReadOutcome> {
    let Resolved::Head(head) = resolve(daemon, source, budget, &request.key).await? else {
        return Some(ReadOutcome::Missing);
    };
    if let Some(row) = head_row(daemon, source, budget, &head.id).await? {
        return at_revision(request, head, row);
    }
    let Resolved::Head(moved) = resolve(daemon, source, budget, &request.key).await? else {
        return Some(ReadOutcome::Missing);
    };
    if moved.id == head.id {
        return Some(ReadOutcome::Missing);
    }
    if let Some(row) = head_row(daemon, source, budget, &moved.id).await? {
        return at_revision(request, moved, row);
    }
    let Resolved::Head(again) = resolve(daemon, source, budget, &request.key).await? else {
        return Some(ReadOutcome::Missing);
    };
    (again.id == moved.id).then_some(ReadOutcome::Missing)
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
    let mut rows = page.rows.into_iter();
    match (rows.next(), rows.next()) {
        (Some(row), None) if row.object.object_id == head_id => Some(Some(row)),
        (None, _) if !page.truncated => Some(None),
        _ => None,
    }
}

/// The outcome for the head `row` that a read served after a lookup named `head` at its `revision`: `None` where
/// the two reads saw two states, else what [`compare`] answers. They did where the row stands at another revision,
/// which no state of the store gives, and where the contract serves the row and it carries the labeled mark while
/// the lookup gave no caution: the lookup read the head hidden or served with no label, and no word for its label
/// was read.
fn at_revision(request: &ReadRequest, head: Head, row: Row) -> Option<ReadOutcome> {
    let unworded = head.caution.is_none() && row.labeled && row.ranks();
    (row.object.source_revision == head.revision && !unworded).then(|| compare(request, head, row))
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
    match chains.pop()? {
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
/// serve by its portable fields ([`Row::ranks`]); `changed` naming the current key and the head's revision where
/// the request names another key or another revision; else the content of that same row, its texts as
/// [`Payload::answered`](crate::find::Payload::answered) gives them, labeled with `caution`, the word of the lookup
/// that resolved the key to this head. The head's own object id is no key and its length is
/// not tested: the key is `current_key`, which [`resolve`] holds to a key's bounds.
fn compare(request: &ReadRequest, head: Head, row: Row) -> ReadOutcome {
    let Head {
        current_key,
        caution,
        ..
    } = head;
    let revision = u64::try_from(row.object.source_revision).ok();
    let (true, Some(revision), Some(decision)) = (row.ranks(), revision, row.decision) else {
        return ReadOutcome::Missing;
    };
    if request.key != current_key || request.revision != revision {
        return ReadOutcome::Changed {
            key: current_key,
            revision,
        };
    }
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
            scope: Scope::Workspace,
        },
    }
}

/// For the write prototype of seat h175: what a Read of `request`'s pair answers within `budget`, from one lookup of
/// the key and one read of its head, beside that head's object id where the lookup named a live one. A head that no
/// read serves answers `missing`, and a lookup or a read that settles nothing `unavailable`.
pub(crate) async fn pair<D: Daemon>(
    daemon: &D,
    source: &Source<'_, D::Route>,
    budget: &Budget<'_>,
    request: &ReadRequest,
) -> (ReadOutcome, Option<String>) {
    let head = match resolve(daemon, source, budget, &request.key).await {
        None => return (ReadOutcome::Unavailable, None),
        Some(Resolved::Missing) => return (ReadOutcome::Missing, None),
        Some(Resolved::Head(head)) => head,
    };
    let id = head.id.clone();
    let outcome = match head_row(daemon, source, budget, &id).await {
        Some(Some(row)) => at_revision(request, head, row),
        Some(None) => Some(ReadOutcome::Missing),
        None => None,
    };
    (outcome.unwrap_or(ReadOutcome::Unavailable), Some(id))
}
