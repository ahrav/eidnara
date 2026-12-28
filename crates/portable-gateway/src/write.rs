//! A prototype of the outside seat h175 (explore, system) and no part of the contract: one request `write` of three
//! forms, `put`, `correct` and `retire`, under a binding of version 2 whose Bind listed `write` among its `operations`
//! and `memory` among its `sources`. It commits through the daemon's existing `kernel.commit`, as the seeding function
//! does, and keeps no table of its own: the commit's `operation_key` is a digest of the workspace's root, the
//! principal and the caller's `write_id`, so the Kernel's own receipt tells a retry for as long as the store stands,
//! whatever the host session, the gateway's process or the daemon's.
//!
//! The line, of which every member but the form is required and exactly one form is present:
//!
//! ```json
//! {"write":{"request_id":"w-1","handle":"…","write_id":"…","deadline_ms":5000,"put":{"category":"…","summary":"…","rationale":"…"}}}
//! {"write":{…,"correct":{"key":"…","revision":3,"category":"…","summary":"…","rationale":"…"}}}
//! {"write":{…,"retire":{"key":"…","revision":3}}}
//! ```
//!
//! No member names a workspace, a principal, a source or a scope: the binding gives all of them, and a line that holds
//! any other member does not decode here and is refused by the contract's decoder as the line of an operation that
//! the contract does not define.
//!
//! The answer holds `request_id` and `outcome`:
//!
//! - `written`, with `key` and `revision`: the put or the correction stands. A put answers a new key at revision 1, a
//!   correction the key it named at the revision above the one it named.
//! - `retired`: the retirement stands.
//! - `changed`, with `key` and `revision`: the pair a `correct` or a `retire` named is not current, and nothing was
//!   written.
//! - `missing`: the key leads to no record that the binding may write. Nothing was written.
//! - `conflict`: the `write_id` was used under this workspace and principal with other members. Nothing was written.
//! - `rejected`: the store refuses the write as it stands. Nothing was written.
//! - `denied`: the handle, the binding or the memory switch does not allow the write. Nothing was written.
//! - `unavailable`: the outcome is unknown, and the same line sent again under the same `write_id` settles it.
//!
//! A write that took effect and is sent again, with the same `write_id` and members, answers what the first answered
//! and takes no further effect: the receipt is asked for ahead of every check behind the binding's, by a preview of
//! `kernel.commit` with no operation, which writes nothing.

use portable_contract::{
    DEADLINE_MS, HANDLE_BYTES, KEY_BYTES, MAX_REVISION, MAX_TEXT_FIELD_BYTES, REQUEST_ID_BYTES,
    ReadOutcome, ReadRequest,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::find::{Budget, Source};
use crate::identity::tagged_digest;
use crate::route::{CallFailed, Daemon};
use crate::{
    AVAILABLE, Binding, CONTRACT_VERSION_2, Gateway, MEMORY_DOMAIN, MEMORY_SOURCE, Received,
};

/// The word of Bind's `operations` by which a host allows a binding to write.
pub(crate) const WRITE: &str = "write";

/// The producer of every commit of a write: a namespace of its own beside the plugins' and the seeding function's.
const PRODUCER: &str = "portable_write";

/// The source kind of every row a write stores: what a caller of the contract says is a model's statement, never the
/// user's.
const SOURCE_KIND: &str = "assistant";

/// The lineage of a memory a `put` starts.
const LINEAGE: &str = "portable_write";

/// The audit cause of every commit of a write.
const CAUSE: &str = "portable_write";

/// The domain tag of the digest that operation keys and object ids are taken from.
const WRITE_TAG: &[u8] = b"eidnara.portable.write.v1";

/// The label word a `put` may carry, for the move prototype of seat h181.
const STALE_LABEL: &str = "outdated";

/// The bytes a `write_id` holds.
const WRITE_ID_BYTES: (usize, usize) = (1, 128);

/// The bytes the three texts of one write hold together, under the daemon's bound of 1 MiB on a commit's request.
const MAX_WRITE_TEXT_BYTES: usize = 512 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    write: WriteRequest,
}

/// One `write` as its line holds it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WriteRequest {
    pub(crate) request_id: String,
    handle: String,
    write_id: String,
    pub(crate) deadline_ms: u32,
    #[serde(default)]
    put: Option<Text>,
    #[serde(default)]
    correct: Option<Correct>,
    #[serde(default)]
    retire: Option<Pair>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Text {
    category: String,
    summary: String,
    rationale: String,
    /// For the move prototype of seat h181: the label a Read of another store answered for the record. The one word a
    /// `put` takes is `outdated`, and the record it makes is then marked stale by a second commit of the same write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    label: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Correct {
    key: String,
    revision: u64,
    category: String,
    summary: String,
    rationale: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    key: String,
    revision: u64,
}

/// The form of a write, with the members the caller gave it.
enum Form<'a> {
    Put(&'a Text),
    Correct(&'a Correct),
    Retire(&'a Pair),
}

fn within(text: &str, bounds: (usize, usize)) -> bool {
    (bounds.0..=bounds.1).contains(&text.len())
}

/// The `write` that `line` holds, where it is one in shape and in its ranges; any other line is the contract
/// decoder's to refuse.
pub(crate) fn decode(line: &[u8]) -> Option<WriteRequest> {
    let Line { write } = serde_json::from_slice(line).ok()?;
    // The derive reads a struct from a list of its values and an absent member from `null`; the line holds neither.
    let value: Value = serde_json::from_slice(line).ok()?;
    let members = value.get(WRITE)?.as_object()?;
    let plain = members.values().all(|member| !member.is_null())
        && ["put", "correct", "retire"]
            .iter()
            .all(|form| members.get(*form).is_none_or(Value::is_object));
    let texts = |parts: [&str; 3]| {
        parts.iter().all(|part| part.len() <= MAX_TEXT_FIELD_BYTES)
            && parts.iter().map(|part| part.len()).sum::<usize>() <= MAX_WRITE_TEXT_BYTES
            && !parts[0].is_empty()
            && !parts[1].is_empty()
    };
    let pair = |key: &str, revision: u64| within(key, KEY_BYTES) && revision <= MAX_REVISION;
    let form = match (&write.put, &write.correct, &write.retire) {
        (Some(put), None, None) => {
            texts([&put.category, &put.summary, &put.rationale])
                && put
                    .label
                    .as_deref()
                    .is_none_or(|label| label == STALE_LABEL)
        }
        (None, Some(correct), None) => {
            pair(&correct.key, correct.revision)
                && correct.revision < MAX_REVISION
                && texts([&correct.category, &correct.summary, &correct.rationale])
        }
        (None, None, Some(retire)) => pair(&retire.key, retire.revision),
        _ => false,
    };
    let ranges = within(&write.request_id, REQUEST_ID_BYTES)
        && within(&write.handle, HANDLE_BYTES)
        && within(&write.write_id, WRITE_ID_BYTES)
        && (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&write.deadline_ms);
    (plain && form && ranges).then_some(write)
}

impl WriteRequest {
    fn form(&self) -> Form<'_> {
        match (&self.put, &self.correct, &self.retire) {
            (Some(put), ..) => Form::Put(put),
            (_, Some(correct), _) => Form::Correct(correct),
            (_, _, Some(retire)) => Form::Retire(retire),
            _ => unreachable!("a decoded write holds one form"),
        }
    }

    /// The digest the Kernel matches a repeated write by: over the form and the members the caller gave it, and
    /// over no id of the store, so a retry behind its own effect holds the digest of its first send.
    fn digest(&self) -> String {
        let members = match self.form() {
            Form::Put(put) => json!(["put", put]),
            Form::Correct(correct) => json!(["correct", correct]),
            Form::Retire(retire) => json!(["retire", retire]),
        };
        format!("{:x}", Sha256::digest(members.to_string().as_bytes()))
    }
}

/// What a write answers, beside its request id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    Written { key: String, revision: u64 },
    Retired,
    Changed { key: String, revision: u64 },
    Missing,
    Conflict,
    Rejected,
    Denied,
    Unavailable,
}

impl Outcome {
    pub(crate) fn word(&self) -> &'static str {
        match self {
            Self::Written { .. } => "written",
            Self::Retired => "retired",
            Self::Changed { .. } => "changed",
            Self::Missing => "missing",
            Self::Conflict => "conflict",
            Self::Rejected => "rejected",
            Self::Denied => "denied",
            Self::Unavailable => "unavailable",
        }
    }

    /// The answer line's object.
    pub(crate) fn answer(&self, request_id: &str) -> Value {
        let mut answer = json!({"request_id": request_id, "outcome": self.word()});
        if let Self::Written { key, revision } | Self::Changed { key, revision } = self {
            answer["key"] = json!(key);
            answer["revision"] = json!(revision);
        }
        answer
    }
}

/// What the Kernel says of a commit or of a preview that asks for its receipt.
enum Receipt {
    /// The commit stands: made by this call, or by an earlier one under the same key and digest.
    Stands,
    /// A preview found no receipt under the key.
    None,
    /// The key is held under another digest.
    Reused,
    /// The daemon refused the commit ahead of the write, with this reason.
    Refused(String),
    /// No answer that settles it.
    Unknown,
}

impl<D: Daemon> Gateway<D> {
    /// Answers a `write` received at `received`, as the module states.
    pub(crate) async fn write(&mut self, request: &WriteRequest, received: Received) -> Outcome {
        let (daemon, clock, met) = (&self.daemon, &self.clock, &self.met);
        let Some(binding) = (self.binding.as_mut()).filter(|binding| {
            binding.is_named(&request.handle)
                && binding.version == CONTRACT_VERSION_2
                && binding.lists_write
                && binding.lists(MEMORY_SOURCE)
        }) else {
            return Outcome::Denied;
        };
        let Some(budget) = Budget::starting(received.at, request.deadline_ms, clock, met) else {
            return Outcome::Unavailable;
        };
        // The daemon reads the memory switch as the route opens and at no later time, so one reading holds for the
        // binding's life.
        if binding.memory_on.is_none() {
            binding.memory_on = memory_on(daemon, &binding.route, &budget).await;
        }
        match binding.memory_on {
            Some(true) => {}
            Some(false) => return Outcome::Denied,
            None => return Outcome::Unavailable,
        }
        let binding: &Binding<D> = binding;
        let root = binding.project_root.to_string_lossy();
        let key = tagged_digest(
            WRITE_TAG,
            &[&root, &binding.scope.principal, &request.write_id],
        );
        let intent = json!({
            "producer": PRODUCER,
            "operation_key": key,
            "request_digest": request.digest(),
            "actor": binding.scope.principal,
            "cause": CAUSE,
        });
        let object_id = format!("mem_{}", &key[..32]);
        let spec = |text: [&str; 3], lineage: &str, revision: u64| {
            json!({
                "decision_id": format!("dec_{}", &key[..32]),
                "object_id": object_id,
                "domain_id": MEMORY_DOMAIN,
                "decision_kind": text[0],
                "payload": {"summary": text[1], "rationale": text[2]},
                "source_id": lineage,
                "source_revision": revision,
            })
        };
        // What the first send of this write answered, where it took effect.
        let first = match request.form() {
            Form::Put(_) => Outcome::Written {
                key: object_id.clone(),
                revision: 1,
            },
            Form::Correct(correct) => Outcome::Written {
                key: correct.key.clone(),
                revision: correct.revision + 1,
            },
            Form::Retire(_) => Outcome::Retired,
        };
        let route = &binding.route;
        let source = Source {
            name: MEMORY_SOURCE,
            route,
            is_own: true,
        };
        // The pair a correction or a retirement names, as a Read of it.
        let read = match request.form() {
            Form::Put(_) => None,
            Form::Correct(Correct { key, revision, .. }) | Form::Retire(Pair { key, revision }) => {
                Some(ReadRequest {
                    request_id: request.request_id.clone(),
                    handle: request.handle.clone(),
                    source: MEMORY_SOURCE.to_owned(),
                    key: key.clone(),
                    revision: *revision,
                    deadline_ms: request.deadline_ms,
                })
            }
        };
        let (operation, source_kind) = match request.form() {
            // A put's commit is its own receipt's lookup: the same key and digest replay it.
            Form::Put(put) => {
                let spec = spec([&put.category, &put.summary, &put.rationale], LINEAGE, 1);
                (
                    json!({"op": "insert_decision", "spec": spec}),
                    SOURCE_KIND.to_owned(),
                )
            }
            Form::Correct(_) | Form::Retire(_) => {
                // The receipt answers ahead of every check of the record: a write that took effect moved it.
                match receipt(daemon, route, &budget, &intent, None).await {
                    Receipt::Stands => return first,
                    Receipt::Reused => return Outcome::Conflict,
                    Receipt::None => {}
                    Receipt::Refused(_) | Receipt::Unknown => return Outcome::Unavailable,
                }
                let Some(read) = &read else {
                    unreachable!("a correction and a retirement name a pair")
                };
                let named = crate::read::pair(daemon, &source, &budget, read).await;
                let (head, provenance) = match named {
                    (ReadOutcome::Content { provenance, .. }, Some(head)) => (head, provenance),
                    (ReadOutcome::Unavailable, _) => return Outcome::Unavailable,
                    (stale, _) => {
                        // A write of the same key that landed between the first lookup and the record's read moved
                        // the record too, so the receipt is asked for once more before the pair is called stale.
                        return match receipt(daemon, route, &budget, &intent, None).await {
                            Receipt::Stands => first,
                            Receipt::Reused => Outcome::Conflict,
                            Receipt::None => match stale {
                                ReadOutcome::Changed { key, revision } => {
                                    Outcome::Changed { key, revision }
                                }
                                _ => Outcome::Missing,
                            },
                            Receipt::Refused(_) | Receipt::Unknown => Outcome::Unavailable,
                        };
                    }
                };
                match request.form() {
                    Form::Correct(correct) => {
                        // A successor keeps its predecessor's source kind and lineage, and a write stores no row of
                        // another kind than its own.
                        if provenance.source_kind != SOURCE_KIND {
                            return Outcome::Rejected;
                        }
                        let text = [&*correct.category, &*correct.summary, &*correct.rationale];
                        let spec = spec(text, &provenance.lineage, correct.revision + 1);
                        let operation = json!({
                            "op": "supersede_decision",
                            "replaced_object_id": head,
                            "spec": spec,
                        });
                        (operation, provenance.source_kind)
                    }
                    _ => (
                        json!({"op": "retire_decision", "object_id": head}),
                        SOURCE_KIND.to_owned(),
                    ),
                }
            }
        };
        let commit = Some((operation, source_kind.as_str()));
        match receipt(daemon, route, &budget, &intent, commit).await {
            // For the move prototype of seat h181: a put that carries the stale label marks the record it made, by a
            // second commit under a key of its own, so the same line sent again settles a mark whose answer was lost.
            Receipt::Stands if matches!(request.form(), Form::Put(Text { label: Some(_), .. })) => {
                let mark_key = tagged_digest(
                    WRITE_TAG,
                    &[&root, &binding.scope.principal, &request.write_id, "stale"],
                );
                let mark = json!({
                    "producer": PRODUCER,
                    "operation_key": mark_key,
                    "request_digest": request.digest(),
                    "actor": binding.scope.principal,
                    "cause": CAUSE,
                });
                let operation =
                    json!({"op": "disposition", "object_id": object_id, "event": "mark_stale"});
                match receipt(
                    daemon,
                    route,
                    &budget,
                    &mark,
                    Some((operation, SOURCE_KIND)),
                )
                .await
                {
                    Receipt::Stands => first,
                    _ => Outcome::Unavailable,
                }
            }
            Receipt::Stands => first,
            Receipt::Reused => Outcome::Conflict,
            // The record moved between the read of its pair and the commit, by another write: the pair is stale now,
            // and a read of it once more names the current one.
            Receipt::Refused(reason) if reason == "not_found" => match &read {
                Some(read) => match crate::read::pair(daemon, &source, &budget, read).await.0 {
                    ReadOutcome::Changed { key, revision } => Outcome::Changed { key, revision },
                    ReadOutcome::Missing => Outcome::Missing,
                    _ => Outcome::Unavailable,
                },
                None => Outcome::Rejected,
            },
            Receipt::Refused(_) => Outcome::Rejected,
            Receipt::None | Receipt::Unknown => Outcome::Unavailable,
        }
    }
}

/// Whether memory is on in the configuration `route` was opened with, read from a call that writes nothing:
/// `retrieval.query` answers `disabled` on a route whose memory is off, ahead of its body, and refuses a body with no
/// query as invalid on one whose memory is on. `None` where the call says neither.
async fn memory_on<D: Daemon>(daemon: &D, route: &D::Route, budget: &Budget<'_>) -> Option<bool> {
    let left = budget.left();
    if left.is_zero() {
        return None;
    }
    match daemon.call(route, "retrieval.query", json!({}), left).await {
        Err(CallFailed::InvalidParams) => Some(true),
        Ok(body) => {
            let answer: Value = serde_json::from_slice(&body).ok()?;
            (answer["terminal"] == "disabled").then_some(false)
        }
        Err(CallFailed::RouteEnded | CallFailed::Unanswered) => {
            let _ = budget.lose();
            None
        }
        Err(CallFailed::Answered) => None,
    }
}

/// One `kernel.commit` under `intent`: of `commit`, an operation and its source kind, or with none a preview with no
/// operation, which asks for the receipt under the intent's key and writes nothing.
async fn receipt<D: Daemon>(
    daemon: &D,
    route: &D::Route,
    budget: &Budget<'_>,
    intent: &Value,
    commit: Option<(Value, &str)>,
) -> Receipt {
    let left = budget.left();
    if left.is_zero() {
        return Receipt::Unknown;
    }
    let is_preview = commit.is_none();
    let (operations, source_kind) = match commit {
        Some((operation, source_kind)) => (vec![operation], source_kind),
        None => (Vec::new(), SOURCE_KIND),
    };
    let members = json!({
        "intent": intent,
        "tokens": [],
        "operations": operations,
        "source_kind": source_kind,
        "preview": is_preview,
        "deadline_ms": u64::try_from(left.as_millis()).unwrap_or(u64::MAX).max(1),
    });
    let answer = daemon.call(route, "kernel.commit", members, left).await;
    if let Err(CallFailed::RouteEnded | CallFailed::Unanswered) = answer {
        let _ = budget.lose();
    }
    let Ok(answer) = answer.map(|body| serde_json::from_slice::<Value>(&body)) else {
        return Receipt::Unknown;
    };
    let Ok(answer) = answer else {
        return Receipt::Unknown;
    };
    let (kind, reason) = (&answer["state"]["kind"], &answer["state"]["reason"]);
    let sequence = answer["receipt"]["commit_seq"].as_u64();
    match (kind.as_str(), reason.as_str()) {
        (Some(AVAILABLE), _) if sequence.is_some() => {
            // A correction that folded into a live decision kept that decision's text and not the write's.
            let folded = answer["merged"]
                .as_array()
                .is_some_and(|merged| !merged.is_empty());
            if folded {
                Receipt::Unknown
            } else {
                Receipt::Stands
            }
        }
        (Some(AVAILABLE), _) if is_preview => Receipt::None,
        (Some("invalid"), Some("operation_key_reused")) => Receipt::Reused,
        (Some("conflict" | "invalid"), Some(reason)) if reason != "internal" => {
            Receipt::Refused(reason.to_owned())
        }
        _ => Receipt::Unknown,
    }
}
