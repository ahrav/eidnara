//! The seeding function: test memory written through the daemon's existing `kernel.commit` with the memory tool's
//! producer and domain and the memory each statement names. It is no operation of the contract, which defines no
//! write.

use std::fmt;
use std::path::Path;

use portable_contract::{BindRequest, CONTRACT_VERSION, MAX_REVISION, Refusal};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::identity::tagged_digest;
use crate::route::{self, Failure, Route, Wire};
use crate::{AVAILABLE, GatewayConfig, MEMORY_DOMAIN, MEMORY_SOURCE, word};

/// The producer of every seeded commit, as the plugins' kernel client writes.
const PRODUCER: &str = "plugin";

/// The source kind of a seeded retirement, and of every memory [`SeedMemory::tool`] names, as the memory tool
/// writes.
const SOURCE_KIND: &str = "assistant";

/// The lineage every memory the tool writes names.
const LINEAGE: &str = "eidnara_memory";

/// The audit cause of every seeded commit.
const CAUSE: &str = "portable_seed";

/// The domain tag of the digest seeded ids and operation keys are taken from.
const SEED_TAG: &[u8] = b"eidnara.portable.seed.v1";

/// The text of a seeded memory and the names its writer gives it. The seeding function writes each as given,
/// also past the contract's bounds where the daemon stores it (a source kind is a word of the daemon's table), so a
/// test can build a record the contract does not serve.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SeedMemory<'a> {
    /// The decision kind.
    pub category: &'a str,
    /// The decision's summary: the memory's text.
    pub summary: &'a str,
    /// The decision's rationale.
    pub rationale: &'a str,
    /// The commit's source kind, a word the daemon's table of source kinds holds, such as `assistant` or `user`.
    pub source_kind: &'a str,
    /// The decision's `source_id`.
    pub lineage: &'a str,
}

impl<'a> SeedMemory<'a> {
    /// A memory as the memory tool writes one: `category` and `summary`, an empty rationale, the source kind
    /// `assistant` and the lineage `eidnara_memory`. A correction of a memory of another source kind or lineage
    /// names both to keep them, as the memory tool keeps the predecessor's.
    pub fn tool(category: &'a str, summary: &'a str) -> Self {
        Self {
            category,
            summary,
            rationale: "",
            source_kind: SOURCE_KIND,
            lineage: LINEAGE,
        }
    }
}

/// One write of test memory. The writer is recorded as the commit's actor.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SeedStatement<'a> {
    /// A new memory at revision 1, named `name` within the workspace's root and session.
    Put {
        name: &'a str,
        memory: SeedMemory<'a>,
        writer: &'a str,
    },
    /// A supersession of `predecessor` at the next revision, served under a new object id, with the source kind
    /// and on the lineage `memory` names; the memory tool keeps the predecessor's of both.
    Correct {
        predecessor: &'a Written,
        memory: SeedMemory<'a>,
        writer: &'a str,
    },
    /// A retirement of `memory`, which invalidates it. It commits with the source kind `assistant`, as the memory
    /// tool's retirement does.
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

/// The memory a statement wrote, or retired. A correct writes at `revision` plus one whatever the stored row holds,
/// so a predecessor is a value the seeding function returned.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Written {
    pub object_id: String,
    pub revision: u64,
}

/// Why a statement may not have been written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The workspace's identity or the daemon connection is refused as Bind would refuse it; nothing was written.
    Refused(Refusal),
    /// Nothing was sent, or the daemon answered that it wrote nothing; the words name the daemon's answer or the
    /// gateway's own reason, such as `seeding_marker_absent`.
    Rejected(String),
    /// The commit may have taken effect; sending the statement again replays it.
    Unknown(String),
}

impl fmt::Display for SeedError {
    /// The refusal word as the contract spells it, the daemon's words, or the client's code, with what each
    /// tells the caller.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => {
                write!(f, "refused with {}; nothing was written", word(refusal))
            }
            Self::Rejected(words) => write!(f, "rejected ({words}); nothing was written"),
            Self::Unknown(code) => write!(
                f,
                "outcome unknown ({code}); sending the statement again replays it"
            ),
        }
    }
}

/// Writes one statement for the workspace `bind` names, under the root and the session Bind derives for it, and
/// returns the written memory's object id and revision.
///
/// The commit carries the memory tool's producer and domain, the statement's source kind and lineage, its
/// category as the decision kind, and its summary and rationale. Ids and the operation key derive from the root, the
/// session and the statement, so a repeated statement replays the first commit, and one that reuses a name with
/// other content is rejected. A correct whose predecessor stands at the contract's highest revision is rejected
/// before anything is sent.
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
    let wire = Wire::new(config.connection_file());
    let (route, _) = route::open(&wire, config, bind)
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
struct Commit<'a> {
    operation: Value,
    key: String,
    written: Written,
    source_kind: &'a str,
}

/// The commit of `statement` on `route`. Ids and keys derive from the route's root and session, so they differ
/// between workspaces, principals, host sessions and roots: an object id is unique across the whole store. A
/// correct's predecessor stands below `MAX_REVISION`, which `seed` checks first.
fn commit_of<'a>(route: &Route, statement: &SeedStatement<'a>) -> Commit<'a> {
    let root = route.project_root().to_string_lossy();
    let digest = |parts: &[&str]| {
        let mut all = vec![root.as_ref(), route.session()];
        all.extend_from_slice(parts);
        tagged_digest(SEED_TAG, &all)
    };
    match *statement {
        SeedStatement::Put { name, memory, .. } => {
            let key = digest(&["put", name]);
            let (spec, written) = decision(&key, &memory, 1);
            let operation = json!({"op": "insert_decision", "spec": spec});
            Commit {
                operation,
                key,
                written,
                source_kind: memory.source_kind,
            }
        }
        SeedStatement::Correct {
            predecessor,
            memory,
            ..
        } => {
            let revision = predecessor.revision + 1;
            let key = digest(&["correct", &predecessor.object_id, &revision.to_string()]);
            let (spec, written) = decision(&key, &memory, revision);
            let operation = json!({
                "op": "supersede_decision",
                "replaced_object_id": predecessor.object_id,
                "spec": spec,
            });
            Commit {
                operation,
                key,
                written,
                source_kind: memory.source_kind,
            }
        }
        SeedStatement::Retire { memory, .. } => Commit {
            operation: json!({"op": "retire_decision", "object_id": memory.object_id}),
            key: digest(&["retire", &memory.object_id]),
            written: memory.clone(),
            source_kind: SOURCE_KIND,
        },
    }
}

/// The decision spec of `memory`, as the memory tool writes one, with ids taken from `key`.
fn decision(key: &str, memory: &SeedMemory<'_>, revision: u64) -> (Value, Written) {
    let object_id = format!("mem_{}", &key[..32]);
    let spec = json!({
        "decision_id": format!("dec_{}", &key[..32]),
        "object_id": object_id,
        "domain_id": MEMORY_DOMAIN,
        "decision_kind": memory.category,
        "payload": {"summary": memory.summary, "rationale": memory.rationale},
        "source_id": memory.lineage,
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
async fn send(route: &Route, commit: &Commit<'_>, writer: &str) -> Result<(), SeedError> {
    let operations = json!([commit.operation]);
    let digested = json!({"operations": operations, "source_kind": commit.source_kind});
    let request_digest = format!("{:x}", Sha256::digest(digested.to_string().as_bytes()));
    let mut body = route.body("kernel.commit");
    body["intent"] = json!({
        "producer": PRODUCER,
        "operation_key": commit.key,
        "request_digest": request_digest,
        "actor": writer,
        "cause": CAUSE,
    });
    body["tokens"] = json!([]);
    body["operations"] = operations;
    body["source_kind"] = json!(commit.source_kind);
    let answer = route
        .request(&body)
        .await
        .map_err(|failure| match failure {
            Failure::NoEffect(code) => SeedError::Rejected(code),
            Failure::Unknown(code) => SeedError::Unknown(code),
        })?;
    let state = &answer["state"];
    if state["kind"] == AVAILABLE {
        return Ok(());
    }
    let word = |field: &str| state[field].as_str().unwrap_or("none").to_owned();
    Err(SeedError::Rejected(format!(
        "{}: {}",
        word("kind"),
        word("reason")
    )))
}

/// The file whose presence in the data root's managed directory lets the seeding mode act.
const SEEDING_MARKER: &str = "portable-seeding.marker";

/// The principal and the writer of every statement of the seeding mode. Every principal of a workspace reads the
/// workspace's whole memory, so a Bind of any principal reads what the mode writes.
const SEED_PRINCIPAL: &str = "portable-seeder";

/// The host session of every statement of the seeding mode, and its Bind's request id.
const SEED_SESSION: &str = "portable-seed";

/// The word of a statement refused for want of the marker file.
const NO_MARKER: &str = "seeding_marker_absent";

const FOREIGN_PUBLICATION: &str = "seeding_publication_foreign";

const SETUP_SOCKET: &str = "setup.sock";

/// Whether a regular file named [`SEEDING_MARKER`] stands in `managed_dir`, and the connection file `config` names
/// is the one of that managed directory's runtime directory, so the marker and the daemon belong to one data root.
/// A link of that name does not count; a link among the directories above it reaches no daemon either, since the
/// internal client opens each directory on the way to the connection file without following a link.
fn marked(config: &GatewayConfig, managed_dir: &Path) -> bool {
    let connection_file = managed_dir
        .join(host_runtime::RUNTIME_DIR_NAME)
        .join(host_runtime::CONNECTION_FILE_NAME);
    config.connection_file() == connection_file
        && std::fs::symlink_metadata(managed_dir.join(SEEDING_MARKER))
            .is_ok_and(|metadata| metadata.is_file())
}

fn foreign(managed_dir: &Path) -> bool {
    let runtime_dir = managed_dir.join(host_runtime::RUNTIME_DIR_NAME);
    host_runtime::read_connection_file(runtime_dir.join(host_runtime::CONNECTION_FILE_NAME))
        .is_ok_and(|info| Path::new(&info.setup_socket) != runtime_dir.join(SETUP_SOCKET))
}

/// The one statement of the seeding mode: a workspace as a Bind names it, and one write, given as a JSON object
/// such as
///
/// ```json
/// {"workspace":"ws-1","write":{"put":{"name":"first","memory":{"category":"FACT","summary":"text",
///  "rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}
/// ```
///
/// with `directory` and `existing_project` beside `workspace` as Bind takes them, and `correct` with a
/// `predecessor` and a `memory`, or `retire` with a `memory`, in place of `put`; a predecessor and a retired memory
/// are an object id and a revision, as [`Written`] encodes. It holds memory text, so it has no `Debug`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedLine {
    workspace: String,
    directory: Option<String>,
    #[serde(default)]
    existing_project: bool,
    write: SeedWrite,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum SeedWrite {
    Put {
        name: String,
        memory: SeedText,
    },
    Correct {
        predecessor: Written,
        memory: SeedText,
    },
    Retire {
        memory: Written,
    },
}

/// A memory's text and the names its writer gives it, as [`SeedMemory`] holds them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedText {
    category: String,
    summary: String,
    rationale: String,
    source_kind: String,
    lineage: String,
}

impl SeedText {
    fn memory(&self) -> SeedMemory<'_> {
        SeedMemory {
            category: &self.category,
            summary: &self.summary,
            rationale: &self.rationale,
            source_kind: &self.source_kind,
            lineage: &self.lineage,
        }
    }
}

impl SeedLine {
    /// The statement `text` encodes, or the reason it encodes none: the kind of the decoding error and its place,
    /// and no part of `text`, which can hold memory text.
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| {
            format!(
                "the statement does not decode: a {:?} error at line {} column {}",
                error.classify(),
                error.line(),
                error.column()
            )
        })
    }

    /// Writes the statement through [`seed`] for its workspace, as the principal and host session the mode binds
    /// as, where the marker file `portable-seeding.marker` stands in `managed_dir`, the managed directory under the
    /// data root whose runtime directory holds the connection file `config` names. Otherwise nothing is sent, and
    /// the statement is rejected with `seeding_marker_absent`.
    pub async fn seed(
        &self,
        config: &GatewayConfig,
        managed_dir: &Path,
    ) -> Result<Written, SeedError> {
        if !marked(config, managed_dir) {
            return Err(SeedError::Rejected(NO_MARKER.to_owned()));
        }
        if foreign(managed_dir) {
            return Err(SeedError::Rejected(FOREIGN_PUBLICATION.to_owned()));
        }
        let bind = BindRequest {
            request_id: SEED_SESSION.to_owned(),
            versions: vec![CONTRACT_VERSION],
            workspace: self.workspace.clone(),
            principal: SEED_PRINCIPAL.to_owned(),
            host_session: SEED_SESSION.to_owned(),
            sources: vec![MEMORY_SOURCE.to_owned()],
            operations: Vec::new(),
            directory: self.directory.clone(),
            existing_project: self.existing_project,
        };
        let statement = match &self.write {
            SeedWrite::Put { name, memory: text } => SeedStatement::Put {
                name,
                memory: text.memory(),
                writer: SEED_PRINCIPAL,
            },
            SeedWrite::Correct {
                predecessor,
                memory: text,
            } => SeedStatement::Correct {
                predecessor,
                memory: text.memory(),
                writer: SEED_PRINCIPAL,
            },
            SeedWrite::Retire { memory } => SeedStatement::Retire {
                memory,
                writer: SEED_PRINCIPAL,
            },
        };
        seed(config, &bind, &statement).await
    }
}
