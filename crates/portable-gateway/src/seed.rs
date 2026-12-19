//! The seeding function: test memory written through the daemon's existing `kernel.commit` with the values the
//! memory tool sends. It is no operation of the contract, which defines no write.

use host_runtime::RequestOptions;
use portable_contract::{BindRequest, Refusal};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::identity::{Statement as Identity, tagged_digest};
use crate::{GatewayConfig, Route, internal_session};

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statement<'a> {
    /// A new memory at revision 1, named `name` within the workspace's session.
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

/// The memory a statement wrote, or retired.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Written {
    pub object_id: String,
    pub revision: u64,
}

/// Why a statement wrote nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The workspace's identity or the daemon connection is refused as Bind would refuse it.
    Refused(Refusal),
    /// The daemon did not commit the statement; the words say what it answered, or that no answer came.
    NotCommitted(String),
}

/// Writes one statement for the workspace `bind` names, under the root and the session Bind derives for it, and
/// returns the written memory's object id and revision.
///
/// The commit carries the memory tool's producer, source kind, domain and lineage, the category as the decision
/// kind, the text as the summary and an empty rationale. Ids and the operation key derive from the session and
/// the statement, so a repeated statement replays the first commit.
pub async fn seed(
    config: &GatewayConfig,
    bind: &BindRequest,
    statement: &Statement<'_>,
) -> Result<Written, SeedError> {
    let root = Identity::of(bind)
        .and_then(|identity| identity.project_root(config))
        .map_err(SeedError::Refused)?;
    let session = internal_session(&bind.workspace, &bind.principal, &bind.host_session);
    let route = Route::open(&config.connection_file, root, session)
        .await
        .ok_or(SeedError::Refused(Refusal::DaemonUnreachable))?;
    let (operation, writer, key, written) = operation(&route.session, statement);
    let answer = commit(&route, operation, writer, &key).await;
    route.close().await;
    answer.map(|()| written)
}

/// The operation a statement commits, its writer, and the memory it names; the ids derive from `session` and the
/// statement, so they differ between workspaces, principals and host sessions.
fn operation<'a>(session: &str, statement: &Statement<'a>) -> (Value, &'a str, String, Written) {
    match *statement {
        Statement::Put {
            name,
            category,
            text,
            writer,
        } => {
            let key = tagged_digest(SEED_TAG, &[session, "put", name]);
            let (spec, written) = decision(&key, category, text, 1);
            (
                json!({"op": "insert_decision", "spec": spec}),
                writer,
                key,
                written,
            )
        }
        Statement::Correct {
            predecessor,
            category,
            text,
            writer,
        } => {
            let revision = predecessor.revision + 1;
            let key = tagged_digest(
                SEED_TAG,
                &[
                    session,
                    "correct",
                    &predecessor.object_id,
                    &revision.to_string(),
                ],
            );
            let (spec, written) = decision(&key, category, text, revision);
            let operation = json!({
                "op": "supersede_decision",
                "replaced_object_id": predecessor.object_id,
                "spec": spec,
            });
            (operation, writer, key, written)
        }
        Statement::Retire { memory, writer } => {
            let key = tagged_digest(SEED_TAG, &[session, "retire", &memory.object_id]);
            let operation = json!({"op": "retire_decision", "object_id": memory.object_id});
            (operation, writer, key, memory.clone())
        }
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

/// Sends one operation through `route`'s `kernel.commit` under the operation key `key`.
async fn commit(route: &Route, operation: Value, writer: &str, key: &str) -> Result<(), SeedError> {
    let operations = json!([operation]);
    let request_digest = format!("{:x}", Sha256::digest(operations.to_string().as_bytes()));
    let body = json!({
        "method": "kernel.commit",
        "session_id": route.session,
        "project_root": route.project_root,
        "intent": {
            "producer": PRODUCER,
            "operation_key": key,
            "request_digest": request_digest,
            "actor": writer,
            "cause": CAUSE,
        },
        "tokens": [],
        "operations": operations,
        "source_kind": SOURCE_KIND,
    });
    let response = route
        .client
        .request(
            route.route,
            body.to_string().into_bytes(),
            RequestOptions::default(),
        )
        .await
        .map_err(|error| SeedError::NotCommitted(error.code().to_owned()))?;
    let answer: Value = serde_json::from_slice(&response.body)
        .map_err(|_| SeedError::NotCommitted("unparsed_answer".to_owned()))?;
    let state = &answer["state"];
    if state["kind"] == "available" {
        return Ok(());
    }
    let word = |field: &str| state[field].as_str().unwrap_or("none").to_owned();
    Err(SeedError::NotCommitted(format!(
        "{}: {}",
        word("kind"),
        word("reason")
    )))
}
