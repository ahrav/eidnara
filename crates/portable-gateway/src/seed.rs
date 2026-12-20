//! The seeding function: test memory written through the daemon's existing `kernel.commit` with the values the
//! memory tool sends. It is no operation of the contract, which defines no write.

use std::fmt;

use portable_contract::{BindRequest, MAX_REVISION, Refusal};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::GatewayConfig;
use crate::identity::{Identity, tagged_digest};
use crate::route::{Failure, Route};

/// The producer of every seeded commit, as the plugins' kernel client writes.
const PRODUCER: &str = "plugin";

/// The source kind of every seeded commit, as the memory tool writes.
const SOURCE_KIND: &str = "assistant";

/// The kernel domain of every memory the tool writes.
const DOMAIN: &str = "memory";

/// The lineage every memory the tool writes names.
const LINEAGE: &str = "eidnara_memory";

/// The audit cause of every seeded commit.
const CAUSE: &str = "portable_seed";

/// The domain tag of the digest seeded ids and operation keys are taken from.
const SEED_TAG: &[u8] = b"eidnara.portable.seed.v1";

/// One write of test memory. The writer is recorded as the commit's actor.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SeedStatement<'a> {
    /// A new memory at revision 1, named `name` within the workspace's root and session.
    Put {
        name: &'a str,
        category: &'a str,
        text: &'a str,
        writer: &'a str,
    },
    /// A supersession of `predecessor` on its lineage at the next revision, served under a new object id.
    Correct {
        predecessor: &'a Written,
        category: &'a str,
        text: &'a str,
        writer: &'a str,
    },
    /// A retirement of `memory`, which invalidates it.
    Retire {
        memory: &'a Written,
        writer: &'a str,
    },
}

impl fmt::Debug for SeedStatement<'_> {
    /// Names the statement's kind alone: its name and text are memory a log line must not hold.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::Put { .. } => "Put",
            Self::Correct { .. } => "Correct",
            Self::Retire { .. } => "Retire",
        };
        f.debug_struct(kind).finish_non_exhaustive()
    }
}

/// The memory a statement wrote, or retired. A correct writes on the memory tool's lineage at `revision` plus one
/// whatever the stored row holds, so a predecessor is a value the seeding function returned.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Written {
    pub object_id: String,
    pub revision: u64,
}

/// Why a statement may not have been written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The workspace's identity or the daemon connection is refused as Bind would refuse it; nothing was sent.
    Refused(Refusal),
    /// Nothing was sent, or the daemon answered that it wrote nothing; the words say what it answered.
    Rejected(String),
    /// The commit may have taken effect.
    Unknown(String),
}

/// Writes one statement for the workspace `bind` names, under the root and the session Bind derives for it, and
/// returns the written memory's object id and revision.
///
/// The commit carries the memory tool's producer, source kind, domain and lineage, the category as the decision
/// kind, the text as the summary and an empty rationale. Ids and the operation key derive from the root, the
/// session and the statement, so a repeated statement replays the first commit, and one that reuses a name with
/// other content is rejected. A replayed Put answers the memory its first commit wrote and writes nothing, so its
/// answer holds also where that memory has since been corrected or retired. A correct whose predecessor stands at
/// the contract's highest revision is rejected before anything is sent.
pub async fn seed(
    config: &GatewayConfig,
    bind: &BindRequest,
    statement: &SeedStatement<'_>,
) -> Result<Written, SeedError> {
    if let SeedStatement::Correct { predecessor, .. } = statement
        && predecessor.revision >= MAX_REVISION
    {
        return Err(SeedError::Rejected("revision_out_of_range".to_owned()));
    }
    let identity = Identity::of(bind).map_err(SeedError::Refused)?;
    let route = Route::open(config, &identity, bind)
        .await
        .map_err(SeedError::Refused)?;
    let commit = commit_of(&route, statement);
    let answer = send(&route, &commit, writer_of(statement))
        .await
        .map(|()| commit.written);
    route.close().await;
    answer
}

/// The writer a statement names.
fn writer_of<'a>(statement: &SeedStatement<'a>) -> &'a str {
    let (SeedStatement::Put { writer, .. }
    | SeedStatement::Correct { writer, .. }
    | SeedStatement::Retire { writer, .. }) = *statement;
    writer
}

/// One commit of a statement: its operation, its operation key, and the memory it names.
struct Commit {
    operation: Value,
    key: String,
    written: Written,
}

/// The commit of `statement` on `route`. Ids and keys derive from the route's root and session, so they differ
/// between workspaces, principals, host sessions and roots: an object id is unique across the whole store. A
/// correct's predecessor stands below `MAX_REVISION`, which `seed` checks first.
fn commit_of(route: &Route, statement: &SeedStatement<'_>) -> Commit {
    let root = route.project_root().to_string_lossy();
    let digest = |parts: &[&str]| {
        let mut all = vec![root.as_ref(), route.session()];
        all.extend_from_slice(parts);
        tagged_digest(SEED_TAG, &all)
    };
    match *statement {
        SeedStatement::Put {
            name,
            category,
            text,
            ..
        } => {
            let key = digest(&["put", name]);
            let (spec, written) = decision(&key, category, text, 1);
            let operation = json!({"op": "insert_decision", "spec": spec});
            Commit {
                operation,
                key,
                written,
            }
        }
        SeedStatement::Correct {
            predecessor,
            category,
            text,
            ..
        } => {
            let revision = predecessor.revision + 1;
            let key = digest(&["correct", &predecessor.object_id, &revision.to_string()]);
            let (spec, written) = decision(&key, category, text, revision);
            let operation = json!({
                "op": "supersede_decision",
                "replaced_object_id": predecessor.object_id,
                "spec": spec,
            });
            Commit {
                operation,
                key,
                written,
            }
        }
        SeedStatement::Retire { memory, .. } => Commit {
            operation: json!({"op": "retire_decision", "object_id": memory.object_id}),
            key: digest(&["retire", &memory.object_id]),
            written: memory.clone(),
        },
    }
}

/// A memory decision as the memory tool writes it, with ids taken from `key`.
fn decision(key: &str, category: &str, text: &str, revision: u64) -> (Value, Written) {
    let object_id = format!("mem_{}", &key[..32]);
    let spec = json!({
        "decision_id": format!("dec_{}", &key[..32]),
        "object_id": object_id,
        "domain_id": DOMAIN,
        "decision_kind": category,
        "payload": {"summary": text, "rationale": ""},
        "source_id": LINEAGE,
        "source_revision": revision,
    });
    (
        spec,
        Written {
            object_id,
            revision,
        },
    )
}

/// Sends `commit` through the route's `kernel.commit` with `writer` as its actor.
async fn send(route: &Route, commit: &Commit, writer: &str) -> Result<(), SeedError> {
    let operations = json!([commit.operation]);
    let fingerprint = json!({"actor": writer, "operations": &operations});
    let request_digest = format!("{:x}", Sha256::digest(fingerprint.to_string().as_bytes()));
    let body = json!({
        "method": "kernel.commit",
        "session_id": route.session(),
        "project_root": route.project_root().to_string_lossy(),
        "intent": {
            "producer": PRODUCER,
            "operation_key": commit.key,
            "request_digest": request_digest,
            "actor": writer,
            "cause": CAUSE,
        },
        "tokens": [],
        "operations": operations,
        "source_kind": SOURCE_KIND,
    });
    outcome_of(route.request(&body).await)
}

/// An `available` state confirms the commit only when `receipt.commit_seq` is a `u64` and `receipt.replayed` is a
/// boolean; an `unavailable`, `conflict` or `invalid` state with its reason is a rejection, and every other
/// answer leaves the outcome unknown.
fn outcome_of(answer: Result<Value, Failure>) -> Result<(), SeedError> {
    let answer = answer.map_err(|failure| match failure {
        Failure::NoEffect(code) => SeedError::Rejected(code),
        Failure::Unknown(code) => SeedError::Unknown(code),
    })?;
    let state = &answer["state"];
    let receipt = &answer["receipt"];
    match (state["kind"].as_str(), state["reason"].as_str()) {
        (Some("available"), _)
            if receipt["commit_seq"].is_u64() && receipt["replayed"].is_boolean() =>
        {
            Ok(())
        }
        (Some(kind @ ("unavailable" | "conflict" | "invalid")), Some(reason)) => {
            Err(SeedError::Rejected(format!("{kind}: {reason}")))
        }
        _ => Err(SeedError::Unknown("unrecognized_answer".to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_receipt_shows_a_write_and_only_a_defined_state_shows_none() {
        let available = json!({"state": {"kind": "available"}, "receipt": {"commit_seq": 7, "replayed": false}});
        assert_eq!(outcome_of(Ok(available)), Ok(()));
        let reused = json!({"state": {"kind": "invalid", "reason": "operation_key_reused"}});
        assert_eq!(
            outcome_of(Ok(reused)),
            Err(SeedError::Rejected(
                "invalid: operation_key_reused".to_owned()
            ))
        );
        let unknown = || Err(SeedError::Unknown("unrecognized_answer".to_owned()));
        for answer in [
            json!({"state": {"kind": "available"}}),
            json!({"state": {"kind": "available"}, "receipt": {"commit_seq": -1, "replayed": false}}),
            json!({"state": {"kind": "invalid"}}),
            json!({"state": {"kind": "stale", "reason": "lag"}}),
            json!({"receipt": {"commit_seq": 7, "replayed": false}}),
        ] {
            assert_eq!(outcome_of(Ok(answer.clone())), unknown(), "{answer}");
        }
        assert_eq!(
            outcome_of(Err(Failure::NoEffect("host.server_busy".to_owned()))),
            Err(SeedError::Rejected("host.server_busy".to_owned()))
        );
        assert_eq!(
            outcome_of(Err(Failure::Unknown("deadline_expired".to_owned()))),
            Err(SeedError::Unknown("deadline_expired".to_owned()))
        );
    }
}
