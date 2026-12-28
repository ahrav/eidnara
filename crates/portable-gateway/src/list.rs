//! A prototype of the outside seat h181 (explore, fields) and no part of the contract: one request `list` under a
//! binding whose Bind listed `list` among its `operations` and `memory` among its `sources`. It answers the keys of
//! the binding's own memory in the store's serving order, newest first, a page at a time, so that a host that is to
//! copy or mirror a workspace's memory reads all of it by a cursor and not by guessing queries. It reads what Find's
//! scan reads, with no query: pages of the daemon's `kernel.read`, and a `kernel.chain` lookup for the keys.
//!
//! The line, of which every member but `after` is required:
//!
//! ```json
//! {"list":{"request_id":"l-1","handle":"…","limit":256,"deadline_ms":5000}}
//! {"list":{"request_id":"l-2","handle":"…","limit":256,"deadline_ms":5000,"after":"…"}}
//! ```
//!
//! The answer holds `request_id` and `outcome`:
//!
//! - `listed`, with `records`, each a `key`, a `revision` and, where the store serves the record with a caution, a
//!   `label`, as a Find's result holds them; and `next` where rows stand behind the last one read. A caller sends
//!   `next` back as `after`; a page can hold fewer records than `limit`, also none, while `next` is set. Every page
//!   behind the first is read at the first page's state of the store, so a record written meanwhile is in no page.
//! - `denied`: the handle or the binding does not allow the list. Nothing was read.
//! - `unavailable`: no page could be read or keyed within the deadline.
//!
//! A row the contract does not serve by its portable fields is left out, as Find leaves it out. The prototype does
//! not confirm a head by a second read as Find does, and answers `unavailable` where a chain lookup settles nothing.

use portable_contract::{
    DEADLINE_MS, HANDLE_BYTES, KEY_BYTES, Label, MAX_REVISION, REQUEST_ID_BYTES,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::find::{Budget, Chain, Source, lookup, page};
use crate::route::{Daemon, NextPage, Rows};
use crate::{Gateway, MEMORY_SOURCE, Received};

/// The word of Bind's `operations` by which a host allows a binding to list.
pub(crate) const LIST: &str = "list";

/// The records one answer holds.
const LIMIT: (usize, usize) = (1, 1024);

/// The ids one chain lookup names, the daemon's bound.
const CHAIN_IDS: usize = 64;

/// The bytes an `after` holds.
const AFTER_BYTES: (usize, usize) = (1, 1024);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    list: ListRequest,
}

/// One `list` as its line holds it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListRequest {
    pub(crate) request_id: String,
    handle: String,
    limit: usize,
    pub(crate) deadline_ms: u32,
    #[serde(default)]
    after: Option<String>,
}

/// The `list` that `line` holds, where it is one in shape and in its ranges; any other line is the contract
/// decoder's to refuse.
pub(crate) fn decode(line: &[u8]) -> Option<ListRequest> {
    let Line { list } = serde_json::from_slice(line).ok()?;
    let value: Value = serde_json::from_slice(line).ok()?;
    let plain = (value.get(LIST)?.as_object()?.values()).all(|member| !member.is_null());
    let within = |text: &str, bounds: (usize, usize)| (bounds.0..=bounds.1).contains(&text.len());
    let ranges = within(&list.request_id, REQUEST_ID_BYTES)
        && within(&list.handle, HANDLE_BYTES)
        && (LIMIT.0..=LIMIT.1).contains(&list.limit)
        && (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&list.deadline_ms)
        && (list.after.as_deref()).is_none_or(|after| within(after, AFTER_BYTES));
    (plain && ranges).then_some(list)
}

/// A position as an `after` holds it: the state the list reads at, and the last row read.
fn position(after: &str) -> Option<NextPage> {
    let mut parts = after.splitn(3, ':');
    let as_of = parts.next()?.parse().ok()?;
    let created_commit_seq = parts.next()?.parse().ok()?;
    let object_id = parts.next()?.to_owned();
    Some(NextPage {
        as_of,
        created_commit_seq,
        object_id,
    })
}

fn after(next: &NextPage) -> String {
    format!(
        "{}:{}:{}",
        next.as_of, next.created_commit_seq, next.object_id
    )
}

/// One listed record.
pub(crate) struct Listed {
    key: String,
    revision: u64,
    label: Option<Label>,
}

/// What a list answers, beside its request id.
pub(crate) enum Outcome {
    Listed {
        records: Vec<Listed>,
        next: Option<String>,
    },
    Denied,
    Unavailable,
}

impl Outcome {
    pub(crate) fn word(&self) -> &'static str {
        match self {
            Self::Listed { .. } => "listed",
            Self::Denied => "denied",
            Self::Unavailable => "unavailable",
        }
    }

    /// The answer line's object.
    pub(crate) fn answer(&self, request_id: &str) -> Value {
        let mut answer = json!({"request_id": request_id, "outcome": self.word()});
        if let Self::Listed { records, next } = self {
            let records: Vec<Value> = (records.iter())
                .map(|record| {
                    let mut entry = json!({"key": record.key, "revision": record.revision});
                    if let Some(label) = record.label {
                        entry["label"] = json!(label);
                    }
                    entry
                })
                .collect();
            answer["records"] = json!(records);
            if let Some(next) = next {
                answer["next"] = json!(next);
            }
        }
        answer
    }
}

impl<D: Daemon> Gateway<D> {
    /// Answers a `list` received at `received`, as the module states.
    pub(crate) async fn list(&self, request: &ListRequest, received: Received) -> Outcome {
        let (daemon, clock, met) = (&self.daemon, &self.clock, &self.met);
        let Some(binding) = (self.binding.as_ref()).filter(|binding| {
            binding.is_named(&request.handle) && binding.lists_list && binding.lists(MEMORY_SOURCE)
        }) else {
            return Outcome::Denied;
        };
        let cursor = match request.after.as_deref().map(position) {
            None => None,
            Some(Some(next)) => Some(next),
            Some(None) => return Outcome::Denied,
        };
        let Some(budget) = Budget::starting(received.at, request.deadline_ms, clock, met) else {
            return Outcome::Unavailable;
        };
        let source = Source {
            name: MEMORY_SOURCE,
            route: &binding.route,
            is_own: true,
        };
        let rows = (cursor.as_ref()).map_or(Rows::Tip(None), |next| Rows::Next(next, None));
        let Ok(Some(page)) = page(daemon, &source, &budget, rows).await else {
            return Outcome::Unavailable;
        };
        let as_of = page.as_of();
        let behind = page.read_on_from(cursor.as_ref());
        // The rows this answer takes: up to `limit` that the contract serves, and every other row among them.
        let mut taken: Vec<(u64, String, bool)> = Vec::new();
        let mut served = 0;
        let mut rest = false;
        for row in &page.rows {
            if served == request.limit {
                rest = true;
                break;
            }
            let ranks = row.ranks();
            served += usize::from(ranks);
            let object = &row.object;
            taken.push((object.created_commit_seq, object.object_id.clone(), ranks));
        }
        let next = if rest {
            (taken.last()).map(|(created_commit_seq, object_id, _)| NextPage {
                as_of,
                created_commit_seq: *created_commit_seq,
                object_id: object_id.clone(),
            })
        } else if page.truncated {
            behind
        } else {
            None
        };
        let ids: Vec<&str> = (taken.iter())
            .filter(|(_, _, ranks)| *ranks)
            .map(|(_, id, _)| id.as_str())
            .collect();
        let mut records = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(CHAIN_IDS) {
            let Ok(Some(chains)) = lookup(daemon, &source, &budget, chunk).await else {
                return Outcome::Unavailable;
            };
            for (id, chain) in chunk.iter().zip(chains) {
                match chain {
                    Chain::Resolved {
                        head_id,
                        head_first_id,
                        head_revision,
                        head_live: true,
                        caution,
                        ..
                    } if head_id == *id
                        && (KEY_BYTES.0..=KEY_BYTES.1).contains(&head_first_id.len()) =>
                    {
                        if let Some(revision) = u64::try_from(head_revision)
                            .ok()
                            .filter(|revision| *revision <= MAX_REVISION)
                        {
                            records.push(Listed {
                                key: head_first_id,
                                revision,
                                label: caution,
                            });
                        }
                    }
                    Chain::Unresolved | Chain::Unknown => return Outcome::Unavailable,
                    Chain::Resolved { .. } | Chain::Absent => {}
                }
            }
        }
        if budget.left().is_zero() {
            return Outcome::Unavailable;
        }
        Outcome::Listed {
            records,
            next: next.as_ref().map(after),
        }
    }
}
