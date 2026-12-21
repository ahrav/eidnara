//! Read of one memory by its key and the revision the caller holds: one chain lookup of the key, a read of the
//! head at the tip, and only then the comparison of keys and revisions. The head is read first so a key whose
//! head the binding may not see never answers `changed`, which would name a revision; this costs one read on the
//! `changed` path. The crate's documentation states what Read serves and its residuals.

use std::sync::atomic::AtomicBool;
use std::time::Instant;

use portable_contract::{KEY_BYTES, MemoryContent, Provenance, ReadOutcome, ReadRequest, Scope};

use crate::find::{Budget, Chain, Clock, Row, lookup, page, revision_in_contract};
use crate::route::{Daemon, Rows};

/// Answers `request` on `route`, as [`Gateway::read`](crate::Gateway::read) states, within the budget that starts
/// at `received`. If the budget has ended when `answer` returns, `read` returns `ReadOutcome::Unavailable`.
pub(crate) async fn read<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    clock: &Clock,
    lost: &AtomicBool,
    request: &ReadRequest,
    received: Instant,
) -> ReadOutcome {
    let Some(budget) = Budget::starting(received, request.deadline_ms, clock, lost) else {
        return ReadOutcome::Unavailable;
    };
    answer(daemon, route, &budget, request)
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
/// head's row at another revision than the lookup it follows names, since one id has one stored revision.
async fn answer<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    request: &ReadRequest,
) -> Option<ReadOutcome> {
    let Resolved::Head {
        head_id,
        current_key,
        revision,
    } = resolve(daemon, route, budget, &request.key).await?
    else {
        return Some(ReadOutcome::Missing);
    };
    if let Some(row) = head_row(daemon, route, budget, &head_id).await? {
        return at_revision(request, current_key, revision, row);
    }
    let Resolved::Head {
        head_id: moved,
        current_key,
        revision,
    } = resolve(daemon, route, budget, &request.key).await?
    else {
        return Some(ReadOutcome::Missing);
    };
    if moved == head_id {
        return Some(ReadOutcome::Missing);
    }
    if let Some(row) = head_row(daemon, route, budget, &moved).await? {
        return at_revision(request, current_key, revision, row);
    }
    let Resolved::Head { head_id: again, .. } =
        resolve(daemon, route, budget, &request.key).await?
    else {
        return Some(ReadOutcome::Missing);
    };
    (again == moved).then_some(ReadOutcome::Missing)
}

/// `head_row` reads `head_id` at the tip. `Some(None)` means a complete page holds no row. Read answers
/// `unavailable` on an outer `None`: the read failed, outlasted the budget or lost the daemon, its answer holds no
/// page, a truncated page holds no row, or the page holds what a read of one id cannot give, a row of another id
/// or more than one row, and so is no evidence of the head.
async fn head_row<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    head_id: &str,
) -> Option<Option<Row<'static>>> {
    let heads = [head_id];
    let rows = Rows::Objects {
        ids: &heads,
        as_of: None,
    };
    let mut body = Vec::new();
    let page = page(daemon, route, budget, rows, &mut body).await.ok()??;
    let mut rows = page.rows.into_iter();
    match (rows.next(), rows.next()) {
        (Some(row), None) if row.object.object_id == head_id => Some(Some(row.into_owned())),
        (None, _) if !page.truncated => Some(None),
        _ => None,
    }
}

/// The outcome for the head `row` that a read served after a lookup named the head at `revision`: `None` where the
/// row stands at another revision, which no state of the store gives, else what [`compare`] answers.
fn at_revision(
    request: &ReadRequest,
    current_key: String,
    revision: i64,
    row: Row<'static>,
) -> Option<ReadOutcome> {
    (row.object.source_revision == revision).then(|| compare(request, current_key, row))
}

/// What one lookup of a key gives.
enum Resolved {
    /// The key leads to no record, or to a head that is not live, whose key passes the contract's bound or whose
    /// revision lies outside the contract's range.
    Missing,
    /// The key leads to the live head `head_id` at the stored `revision`, whose own chain's first id is
    /// `current_key`.
    Head {
        head_id: String,
        current_key: String,
        revision: i64,
    },
}

/// One chain lookup of `key`; `None` where Read answers `unavailable`: the lookup failed or outlasted the
/// budget, the daemon was lost, the key's walk passed a bound of the lookup, or the answer holds a state the
/// gateway does not know.
async fn resolve<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    key: &str,
) -> Option<Resolved> {
    let mut chains = lookup(daemon, route, budget, &[key]).await.ok()??;
    match chains.pop()? {
        Chain::Resolved {
            head_id,
            head_first_id,
            head_revision,
            head_live: true,
            ..
        } if (KEY_BYTES.0..=KEY_BYTES.1).contains(&head_first_id.len())
            && revision_in_contract(head_revision) =>
        {
            Some(Resolved::Head {
                head_id,
                current_key: head_first_id,
                revision: head_revision,
            })
        }
        Chain::Unresolved | Chain::Unknown => None,
        Chain::Resolved { .. } | Chain::Absent => Some(Resolved::Missing),
    }
}

/// The outcome for the head `row` the read served under `current_key`: `missing` for a row the contract does not
/// serve by its portable fields ([`Row::ranks`]); `changed` naming the current key and the head's revision where
/// the request names another key or another revision; else the content of that same row. The head's own object id
/// is no key and its length is not tested: the key is `current_key`, which [`resolve`] holds to a key's bounds.
fn compare(request: &ReadRequest, current_key: String, row: Row<'static>) -> ReadOutcome {
    let revision = u64::try_from(row.object.source_revision).ok();
    let label = row.label();
    let (true, Some(revision), Some(decision)) = (row.ranks(), revision, row.decision) else {
        return ReadOutcome::Missing;
    };
    if request.key != current_key || request.revision != revision {
        return ReadOutcome::Changed {
            key: current_key,
            revision,
        };
    }
    ReadOutcome::Content {
        revision,
        content: MemoryContent {
            category: decision.decision_kind.into_owned(),
            summary: decision.payload.summary.into_owned(),
            rationale: decision.payload.rationale.into_owned(),
        },
        provenance: Provenance {
            source_kind: row.object.source_kind.into_owned(),
            lineage: row.object.source_id.into_owned(),
            label,
            scope: Scope::Workspace,
        },
    }
}
