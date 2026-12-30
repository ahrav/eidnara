//! The seeding function: test memory written through the daemon's existing `kernel.commit` with the memory tool's
//! producer and domain and the memory each statement names. It is no operation of the contract, whose `write` is
//! another request.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use host_runtime::{Client, ConnectionInfo};
use portable_contract::{BindRequest, CONTRACT_VERSION, MAX_REVISION, Refusal};
use serde::Deserialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::identity::{Identity, tagged_digest};
use crate::route::{self, Cause, Failure, Route, Unreachable, Wire};
use crate::{ANOTHER_BUILD, AVAILABLE, Daemon, GatewayConfig, MEMORY_DOMAIN, MEMORY_SOURCE, word};

/// The producer of every seeded commit, as the plugins' kernel client writes.
const PRODUCER: &str = "plugin";

/// The source kind of a seeded retirement, of every memory [`SeedMemory::tool`] names, as the memory tool writes, and
/// of an erase.
pub(crate) const SOURCE_KIND: &str = "assistant";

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

/// In whose name a statement is written, and who reads the record it writes. A statement in the name of the Bind's
/// principal has that principal as its writer, or is rejected with `writer_not_the_principal`. A retirement's standing
/// chooses its route and its key alone: the daemon retires the record of the object id where the route reads it and may
/// change it, and does not compare its scope with the standing. In a principal's name it refuses a correction or a
/// retirement of a record that every principal reads, unless the record is of the host memory tool's lineage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedStanding {
    /// In nobody's name: the route names no principal and the record no author. Every principal of the workspace reads it.
    Unnamed,
    /// In the name of the Bind's principal, which the route names and the daemon stores as the record's author. Every
    /// principal of the workspace reads it.
    Authored,
    /// In the name of the Bind's principal, who alone reads the record. A correction of such a record states this too; a
    /// retirement needs the route's principal alone, which [`Self::Authored`] names as well.
    Own,
}

/// One write of test memory. The writer is recorded as the commit's actor.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SeedStatement<'a> {
    /// A new memory at revision 1, named `name` within the workspace's root and the statement's [`SeedStanding`].
    Put {
        name: &'a str,
        memory: SeedMemory<'a>,
        writer: &'a str,
    },
    /// A supersession of `predecessor` at the next revision, served under a new object id, with the source kind
    /// and on the lineage `memory` names. Both must equal the predecessor's, since the kernel's `validate_successor`
    /// refuses a successor whose source kind or lineage differs.
    Correct {
        predecessor: &'a Written,
        memory: SeedMemory<'a>,
        writer: &'a str,
    },
    /// A retirement of `memory`, which invalidates it. It commits with the source kind `assistant`, as the memory
    /// tool's retirement does. The daemon retires by the object id: the revision is not sent, and the answer repeats it.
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

/// Why a statement may not have been written. `Refused` and `Rejected` speak of the call that answers them: that
/// call wrote nothing. Where an earlier call of the same statement answered [`SeedError::Unknown`], that call's
/// commit may still have taken effect, and a later `Refused` or `Rejected` does not settle it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeedError {
    /// The request is refused as Bind would refuse it: malformed for the contract's decoder, or its workspace's
    /// identity or the daemon connection refused; this call sent no commit, so it wrote nothing.
    Refused(Refusal),
    /// This call sent no commit, or the daemon answered `invalid` or `conflict`, which it decides before it writes:
    /// the call wrote nothing. The variant also holds a request the host refused before dispatching it
    /// (`host.server_busy`, `host.unknown_channel`), where a later call can pass, and a commit the daemon received and
    /// refused ahead of the write (`host.invalid_params`): the call wrote nothing. The words name the daemon's answer,
    /// the host's or the internal client's code, or the gateway's own reason, such as `seeding_marker_absent` or
    /// [`ANOTHER_BUILD`]. An `unavailable` answer is [`SeedError::Unknown`], since a commit the daemon could not finish
    /// may still be served after its next start.
    Rejected(String),
    /// The commit may have taken effect; sending the same statement again, under the same writer and the same standing, can
    /// settle it, as
    /// [`seed`] says.
    Unknown(String),
}

impl fmt::Display for SeedError {
    /// The refusal word as the contract spells it, the daemon's words, or the client's code, with what each
    /// tells the caller. "nothing was written" is said of the call the error answers, as the variants say.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => {
                write!(f, "refused with {}; nothing was written", word(refusal))
            }
            Self::Rejected(words) => write!(f, "rejected ({words}); nothing was written"),
            Self::Unknown(code) => write!(
                f,
                "outcome unknown ({code}); sending the statement again replays it, unless its memory was erased"
            ),
        }
    }
}

/// Writes one statement for the workspace `bind` names, under the root and the session Bind derives for it, in nobody's
/// name ([`SeedStanding::Unnamed`]), and
/// returns the written memory's object id and revision.
///
/// The commit carries the memory tool's producer and domain, the statement's source kind and lineage, its
/// category as the decision kind, and its summary and rationale. Ids and the operation key derive from the root and
/// the statement, and from no session, so a repeat from a later host session is the same statement. A repeated
/// statement replays the first commit where that commit was made, its receipt
/// is kept in the daemon's one store under the scope of the project the daemon admitted, and the repeat reaches that
/// scope under the same root
/// with the same statement and writer; where the first attempt made no commit, the repeat makes the
/// first write. Two workspace ids that map one existing project share its names. A build whose keys held the session
/// gave a statement another key: a Put under a name that such a build seeded writes a second memory, and the first
/// stays as it is, while a Correct or a Retire that it applied is rejected and writes nothing. A Retire that gives
/// another revision has another key: of a retired memory it is rejected with `not_found`. A receipt whose stored
/// result the daemon cannot read is answered with no token, which confirms nothing, so its statement stays unknown on
/// every resend. A mapped directory is resolved again on every call, so under another root a repeated Put writes a
/// new memory and settles nothing about the first, and a repeated Correct or Retire, whose memory belongs to the
/// first root's project, is rejected. Only a statement equal in every field replays: the commit's request digest
/// covers the operation, the source kind and the writer, so a statement that keeps its name, its predecessor or its
/// retired memory and changes its content, its source kind or its writer is rejected with `operation_key_reused`.
/// A replayed Put answers the memory its first commit wrote and writes nothing, so its answer holds also
/// where that memory has since been corrected or retired. Behind an erase of the memory, a repeat of a statement that
/// wrote a revision of it is rejected with `operation_key_reused`, also where it is equal in every field.
/// A request the contract's decoder would refuse is refused
/// with `malformed_request` first, and a correct whose predecessor stands at the contract's highest revision is
/// rejected next; neither sends anything.
///
/// # Panics
///
/// Panics where a call that goes on to the connection, whether or not a daemon answers there, runs outside a Tokio
/// runtime with its I/O and time drivers.
pub async fn seed(
    config: &GatewayConfig,
    bind: &BindRequest,
    statement: &SeedStatement<'_>,
) -> Result<Written, SeedError> {
    seed_as(config, bind, statement, SeedStanding::Unnamed).await
}

/// [`seed`] with the statement's standing. The object id and the operation key hold the author of a statement in a
/// principal's name, and of a principal's own record the scope word too, beside the root and the name; those of an
/// unnamed statement are the ones `seed` gives. So a repeated statement replays only under the standing of its first
/// send, and the statements of two authors under one name are two records.
///
/// # Panics
///
/// Panics where [`seed`] does.
pub async fn seed_as(
    config: &GatewayConfig,
    bind: &BindRequest,
    statement: &SeedStatement<'_>,
    standing: SeedStanding,
) -> Result<Written, SeedError> {
    let wire = Wire::new(config.connection_file());
    let open_route = async |root: &Path, session: &str, principal: Option<&str>| {
        wire.open(root, session, principal).await
    };
    seed_on(config, bind, statement, standing, None, open_route).await
}

/// [`seed_as`] through the route `open_route` opens at the root, the session and the principal the identity gives.
/// `generation` is the one that the statement states, if any; [`crate::generation`] says what it decides.
async fn seed_on(
    config: &GatewayConfig,
    bind: &BindRequest,
    statement: &SeedStatement<'_>,
    standing: SeedStanding,
    generation: Option<u64>,
    open_route: impl AsyncFnOnce(&Path, &str, Option<&str>) -> Result<Route, Unreachable> + Clone,
) -> Result<Written, SeedError> {
    let identity = match standing {
        SeedStanding::Unnamed => Identity::of(bind),
        SeedStanding::Authored | SeedStanding::Own => Identity::named(bind),
    };
    let identity = identity.map_err(|_| SeedError::Refused(Refusal::MalformedRequest))?;
    if let SeedStatement::Correct { predecessor, .. } = statement
        && predecessor.revision >= MAX_REVISION
    {
        return Err(SeedError::Rejected("revision_out_of_range".to_owned()));
    }
    if identity
        .route_principal()
        .is_some_and(|principal| principal != writer_of(statement))
    {
        return Err(SeedError::Rejected("writer_not_the_principal".to_owned()));
    }
    let (route, _) = route::open_with(config, &identity, open_route)
        .await
        .map_err(|(refusal, cause)| match cause {
            Some(Cause::AnotherBuild) => SeedError::Rejected(ANOTHER_BUILD.to_owned()),
            _ => SeedError::Refused(refusal),
        })?;
    // A statement that states a generation is of the workspace's present one, or it writes nothing. The refusal
    // names the present count, which is no text of a memory, so a writer that states 0 learns what to state.
    let generation = match generation {
        None => 0,
        Some(stated) => match crate::generation::present(config, route.project_root()) {
            Ok(present) if present == stated => stated,
            other => {
                route.close().await;
                let word = match other {
                    Ok(present) => format!("generation_is_{present}"),
                    Err(_) => "generation_unreadable".to_owned(),
                };
                return Err(SeedError::Rejected(word));
            }
        },
    };
    let write = commit_of(
        &route.project_root().to_string_lossy(),
        generation,
        &bind.principal,
        standing,
        statement,
    );
    let intent = Intent {
        producer: PRODUCER,
        operation_key: &write.key,
        actor: writer_of(statement),
        cause: CAUSE,
    };
    let answer = commit(&route, &intent, write.source_kind, write.operation).await;
    route.close().await;
    outcome_of(answer, &write.written.object_id).map(|()| write.written)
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

/// The commit of `statement` under `root`, a route's own, with the `standing` that `principal` gives it. Ids and keys
/// derive from the root, the statement's kind and the name, the predecessor with the revision, or the retired memory
/// with the revision its statement gives; behind these from the author where the statement names one, and from the scope
/// word where the author alone reads the record. They so differ between roots, since an object id is unique across the
/// whole store, and are equal in every host session. A correct's predecessor stands below `MAX_REVISION`, which `seed`
/// checks before the route opens. A `generation` above 0 stands in the digest behind the root, so the names of one
/// generation of a workspace are apart from those of every other; generation 0 gives the bytes that a build without
/// generations gives.
fn commit_of<'a>(
    root: &str,
    generation: u64,
    principal: &str,
    standing: SeedStanding,
    statement: &SeedStatement<'a>,
) -> Commit<'a> {
    let named: &[&str] = match standing {
        SeedStanding::Unnamed => &[],
        SeedStanding::Authored => &[principal],
        SeedStanding::Own => &[principal, "principal"],
    };
    let count = generation.to_string();
    // No statement's kind is the word `generation`, so no statement of generation 0 has the parts of a later one.
    let born: &[&str] = if generation == 0 {
        &[]
    } else {
        &["generation", &count]
    };
    let digest = |parts: &[&str]| tagged_digest(SEED_TAG, &[&[root], born, parts, named].concat());
    let is_own = standing == SeedStanding::Own;
    match *statement {
        SeedStatement::Put { name, memory, .. } => {
            let key = digest(&["put", name]);
            let (spec, written) = decision(&key, &memory, 1, is_own);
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
            let (spec, written) = decision(&key, &memory, revision, is_own);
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
            key: digest(&["retire", &memory.object_id, &memory.revision.to_string()]),
            written: memory.clone(),
            source_kind: SOURCE_KIND,
        },
    }
}

/// The decision spec of `memory`, as the memory tool writes one, with ids taken from `key`.
fn decision(key: &str, memory: &SeedMemory<'_>, revision: u64, is_own: bool) -> (Value, Written) {
    let object_id = format!("mem_{}", &key[..32]);
    let mut spec = json!({
        "decision_id": format!("dec_{}", &key[..32]),
        "object_id": object_id,
        "domain_id": MEMORY_DOMAIN,
        "decision_kind": memory.category,
        "payload": {"summary": memory.summary, "rationale": memory.rationale},
        "source_id": memory.lineage,
        "source_revision": revision,
    });
    if is_own {
        spec["principal_only"] = json!(true);
    }
    (
        spec,
        Written {
            object_id,
            revision,
        },
    )
}

/// `value` with the members of every object in the order of their names, nested ones too.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(members) => {
            let mut names: Vec<&String> = members.keys().collect();
            names.sort();
            let ordered = names
                .into_iter()
                .map(|name| (name.clone(), sorted(&members[name])));
            Value::Object(ordered.collect())
        }
        Value::Array(items) => Value::Array(items.iter().map(sorted).collect()),
        other => other.clone(),
    }
}

/// The digest the daemon matches a repeated commit by: the SHA-256 of the writer, the source kind and the operations
/// as JSON text with the members of every object in the order of their names, so the text does not depend on how the
/// JSON library orders a map in a build.
fn request_digest(writer: &str, source_kind: &str, operations: &Value) -> String {
    let fingerprint = sorted(&json!({
        "actor": writer,
        "operations": operations,
        "source_kind": source_kind,
    }));
    format!("{:x}", Sha256::digest(fingerprint.to_string().as_bytes()))
}

/// The members of a commit's intent that its writer chooses.
pub(crate) struct Intent<'a> {
    pub producer: &'a str,
    pub operation_key: &'a str,
    pub actor: &'a str,
    pub cause: &'a str,
}

/// [`commit_within`] with no deadline of its own, so that the daemon's stands.
pub(crate) async fn commit(
    route: &Route,
    intent: &Intent<'_>,
    source_kind: &str,
    operation: Value,
) -> Result<Value, Failure> {
    commit_within(route, intent, source_kind, operation, None).await
}

/// Sends `operation`, alone and with no token, through the route's `kernel.commit`, with `deadline_ms` where one is
/// given.
pub(crate) async fn commit_within(
    route: &Route,
    intent: &Intent<'_>,
    source_kind: &str,
    operation: Value,
    deadline_ms: Option<u64>,
) -> Result<Value, Failure> {
    let operations = Value::Array(vec![operation]);
    let mut body = route.body("kernel.commit");
    body["intent"] = json!({
        "producer": intent.producer,
        "operation_key": intent.operation_key,
        "request_digest": request_digest(intent.actor, source_kind, &operations),
        "actor": intent.actor,
        "cause": intent.cause,
    });
    body["tokens"] = json!([]);
    body["operations"] = operations;
    body["source_kind"] = json!(source_kind);
    if let Some(deadline_ms) = deadline_ms {
        body["deadline_ms"] = json!(deadline_ms);
    }
    route.request(&body).await
}

/// The sequence of the commit that an answer's receipt names, where the receipt is whole: `commit_seq` a `u64`,
/// `replayed` a boolean, the answer's `known_as_of` that same sequence, and its `tokens` and `merged` arrays, as the
/// daemon answers a commit and its replay.
pub(crate) fn committed(answer: &Value) -> Option<u64> {
    let receipt = &answer["receipt"];
    let sequence = receipt["commit_seq"].as_u64();
    let whole = receipt["replayed"].is_boolean()
        && answer["known_as_of"].as_u64() == sequence
        && answer["tokens"].is_array()
        && answer["merged"].is_array();
    sequence.filter(|_| whole)
}

/// The kind and the reason of an answer that rejected the commit, which the daemon decides before it writes: the state
/// `conflict` or `invalid` with a reason that is a non-empty string other than `internal`, where the answer carries
/// nothing a commit's answer carries: no `receipt`, `known_as_of`, `tokens`, `merged` or `erase` with a value.
pub(crate) fn rejection(answer: &Value) -> Option<(&str, &str)> {
    let state = &answer["state"];
    let bare = ["receipt", "known_as_of", "tokens", "merged", "erase"]
        .iter()
        .all(|member| answer[*member].is_null());
    match (state["kind"].as_str(), state["reason"].as_str()) {
        (Some(kind @ ("conflict" | "invalid")), Some(reason))
            if !reason.is_empty() && reason != "internal" && bare =>
        {
            Some((kind, reason))
        }
        _ => None,
    }
}

/// An `available` state confirms the commit only where the answer establishes it: `receipt.commit_seq` is a `u64`,
/// `receipt.replayed` a boolean, and `known_as_of` and each token's `known_as_of` that same sequence, as the daemon
/// answers a commit and its replay, and each token's `object_id` a non-blank string, as every token the daemon makes
/// holds one. It holds at least one token: every result the daemon can read names what it
/// touched, and a receipt whose result it cannot read, answered with none, confirms nothing. One of them names
/// `object_id`, the statement's memory, whether the receipt is a fresh commit's or a replay's: the daemon lists it
/// for every write it makes and again in the replay of that write, so a receipt whose tokens name another memory,
/// or none, is not this statement's write. One that folded the
/// predecessor into a live decision (`merged` a filled array, or a member that is no array) kept that decision's
/// content and not the statement's, and an answer with no `merged` member does not say whether it did: only an
/// empty array shows no fold, so the outcome of each is unknown. A `conflict` or
/// `invalid` state is a rejection only as [`rejection`] says; the reason is the daemon's,
/// kept as a diagnostic and compared with no list of the gateway's. An
/// `unavailable` state leaves the outcome unknown, since a repeated statement can find the first commit's receipt
/// and then fail to read it, and so does every other answer. A reason, and a failed call's code, is kept where it
/// is a word as [`worded`] says, and stands as `reason_withheld` otherwise.
fn outcome_of(answer: Result<Value, Failure>, object_id: &str) -> Result<(), SeedError> {
    let answer = answer.map_err(|failure| match failure {
        Failure::NoEffect(code) => SeedError::Rejected(worded(&code)),
        Failure::Unknown(code) => SeedError::Unknown(worded(&code)),
    })?;
    let state = &answer["state"];
    let sequence = committed(&answer);
    let confirmed = sequence.is_some()
        && answer["tokens"].as_array().is_some_and(|tokens| {
            tokens.iter().all(|token| {
                token["known_as_of"].as_u64() == sequence
                    && token["object_id"]
                        .as_str()
                        .is_some_and(|id| !id.trim().is_empty())
            }) && tokens.iter().any(|token| token["object_id"] == object_id)
        });
    let folded = match &answer["merged"] {
        Value::Null => None,
        Value::Array(merged) => Some(!merged.is_empty()),
        _ => Some(true),
    };
    if let Some((kind, reason)) = rejection(&answer) {
        return Err(SeedError::Rejected(format!("{kind}: {}", worded(reason))));
    }
    match (state["kind"].as_str(), state["reason"].as_str()) {
        (Some(AVAILABLE), _) if folded == Some(true) => {
            Err(SeedError::Unknown("merged".to_owned()))
        }
        (Some(AVAILABLE), _) if confirmed && folded == Some(false) => Ok(()),
        (Some("unavailable"), Some(reason)) => Err(SeedError::Unknown(format!(
            "unavailable: {}",
            worded(reason)
        ))),
        _ => Err(SeedError::Unknown("unrecognized_answer".to_owned())),
    }
}

/// `text` where it is a word: 1 to 64 bytes of ASCII lower-case letters, digits, `_`, `.` and `-`. Any other text,
/// which the daemon may have written free-form, is `reason_withheld`, so the outcome of a seeding or an erase prints
/// none of it.
pub(crate) fn worded(text: &str) -> String {
    let word = (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-'));
    if word { text } else { WITHHELD }.to_owned()
}

/// What stands in the place of a reason that is not printed.
pub(crate) const WITHHELD: &str = "reason_withheld";

// The module stays here, between the seeding function it tests and the seeding mode, so neither block moves.
#[allow(clippy::items_after_test_module)]
#[cfg(test)]
mod tests {
    use super::*;

    /// Every value below `value`, by its JSON pointer.
    fn pointers(value: &Value, at: &str, found: &mut Vec<String>) {
        for (name, inner) in value.as_object().into_iter().flatten() {
            let pointer = format!("{at}/{name}");
            pointers(inner, &pointer, found);
            found.push(pointer);
        }
    }

    /// The form that names a fault agrees with the decoder that judges: for each write, a whole statement written by
    /// hand decodes and holds no fault, and each of its members, once left out, null or a negative number, is the
    /// fault of a refused statement. The two members Bind takes as optional decode when left out, and so does `own`; an
    /// `own` statement with no `author` is refused by a rule of its own. An object with an
    /// unlisted member beside its own is refused and named without it. The decoder takes an object's members as an
    /// array too, each value as the member of its place, and the form reads the array as that object: a fault is the
    /// member the decoder refused, never the array it took, and the form's members stand in the order of the type's.
    #[test]
    fn the_form_of_a_statement_names_what_the_decoder_refuses() {
        let memory = json!({"category": "c", "summary": "s", "rationale": "r", "source_kind": "k",
            "lineage": "l"});
        let written = json!({"object_id": "o", "revision": 1});
        let refusal = |statement: &Value| SeedLine::parse(&statement.to_string()).err();
        let said = |fault: String| Some(format!("the statement does not decode: {fault}"));
        for write in [
            json!({"put": {"name": "n", "memory": memory}}),
            json!({"correct": {"predecessor": written, "memory": memory}}),
            json!({"retire": {"memory": written}}),
        ] {
            let whole = json!({"workspace": "w", "directory": "d", "existing_project": true, "write": write,
                "author": "a", "own": true});
            assert_eq!(refusal(&whole), None, "{whole}");
            let raw = serde_json::value::to_raw_value(&whole).unwrap();
            assert_eq!(STATEMENT.fault("", &raw), None, "{whole}");
            let mut found = vec![String::new()];
            pointers(&whole, "", &mut found);
            for pointer in found {
                let path = match pointer.strip_prefix('/') {
                    Some(names) => names.replace('/', "."),
                    None => "the statement".to_owned(),
                };
                let kind = match whole.pointer(&pointer).unwrap() {
                    Value::String(_) => "a string",
                    Value::Bool(_) => "true or false",
                    Value::Number(_) => "a whole number",
                    _ => "an object",
                };
                for wrong in [Value::Null, json!(-1)] {
                    let mut mistyped = whole.clone();
                    *mistyped.pointer_mut(&pointer).unwrap() = wrong;
                    assert_eq!(refusal(&mistyped), said(format!("{path} is not {kind}")));
                }
                let mut wider = whole.clone();
                let place = wider.pointer_mut(&pointer).unwrap();
                if let Some(members) = place.as_object_mut() {
                    members.insert("zebra".to_owned(), Value::Null);
                    let unlisted = format!("{path} holds a member its form does not list");
                    assert_eq!(refusal(&wider), said(unlisted));
                }
                let Some((parent, name)) = pointer.rsplit_once('/') else {
                    continue;
                };
                let mut short = whole.clone();
                let place = short.pointer_mut(parent).unwrap();
                place.as_object_mut().unwrap().remove(name);
                let expected = match path.as_str() {
                    "directory" | "existing_project" | "own" => None,
                    "author" => Some(OWN_WITHOUT_AUTHOR.to_owned()),
                    "write.put" | "write.correct" | "write.retire" => {
                        said("write holds not exactly one of put, correct and retire".to_owned())
                    }
                    _ => said(format!("{path} is required and missing")),
                };
                assert_eq!(refusal(&short), expected, "{path}");
            }
        }
        // Every object of a statement as an array decodes, each value into the member of its place in the decoder's
        // type, and holds no fault.
        let arrays = json!(["w", "d", true, {"correct": [["o", 1], ["c", "s", "r", "k", "l"]]}]);
        let raw = serde_json::value::to_raw_value(&arrays).unwrap();
        assert_eq!(STATEMENT.fault("", &raw), None);
        let decoded = SeedLine::parse(raw.get()).expect("the arrays decode");
        let SeedWrite::Correct {
            predecessor,
            memory: text,
        } = &decoded.write
        else {
            panic!("a correct: {arrays}");
        };
        let top = (
            decoded.workspace.as_str(),
            decoded.directory.as_deref(),
            decoded.existing_project,
        );
        assert_eq!(top, ("w", Some("d"), true));
        assert_eq!(
            (predecessor.object_id.as_str(), predecessor.revision),
            ("o", 1)
        );
        let SeedText {
            category,
            summary,
            rationale,
            source_kind,
            lineage,
        } = text;
        assert_eq!(
            [category, summary, rationale, source_kind, lineage],
            ["c", "s", "r", "k", "l"]
        );
        // A number at each place of a memory given as an array is the fault of that place's member, named by hand;
        // the put it stands in is an array too, which decodes with a memory of strings.
        let put = |text: Value| json!(["w", "d", true, {"put": ["n", text]}]);
        assert_eq!(refusal(&put(json!(["c", "s", "r", "k", "l"]))), None);
        let places = ["category", "summary", "rationale", "source_kind", "lineage"];
        for (place, name) in places.into_iter().enumerate() {
            let mut text = json!(["c", "s", "r", "k", "l"]);
            text[place] = json!(1);
            let put = put(text);
            let fault = format!("write.put.memory.{name} is not a string");
            assert_eq!(refusal(&put), said(fault), "{put}");
        }
        // A form that calls an array no object names the predecessor in the first row, which the decoder took.
        let retire =
            |memory: Value| json!({"workspace": "w", "write": {"retire": {"memory": memory}}});
        let short = json!({"category": "c", "summary": "s", "rationale": "r", "source_kind": "k"});
        for (statement, fault) in [
            (
                json!({"workspace": "w", "write": {"correct": {"predecessor": ["o", 1], "memory": short}}}),
                "write.correct.memory.lineage is required and missing",
            ),
            (
                retire(json!(["o", -1])),
                "write.retire.memory.revision is not a whole number",
            ),
            (
                retire(json!(["o"])),
                "write.retire.memory.revision is required and missing",
            ),
            (
                retire(json!(["o", 1, 2])),
                "write.retire.memory holds a member its form does not list",
            ),
            (
                json!({"workspace": "w", "write": ["retire", written]}),
                "write is not an object",
            ),
            (
                json!(["w", 1, true, {"retire": [["o", 1]]}]),
                "directory is not a string",
            ),
            // The decoder takes an optional member's absence at the end of an array, as in an object.
            (json!(["w"]), "write is required and missing"),
            // No text nested in an array's value is read either.
            (
                retire(json!([{"$serde_json::private::RawValue": "\"o\""}, 1])),
                "write.retire.memory.object_id is not a string",
            ),
        ] {
            assert_eq!(refusal(&statement), said(fault.to_owned()), "{statement}");
        }
    }

    /// Text the form finds no fault in keeps the decoder's kind and place: text that is no JSON, and a repeated
    /// member. Of two listed members at fault the first in the form's order is named, wherever the statement holds
    /// it, and a listed member is named ahead of an unlisted one; white space changes no reading. An object under
    /// `serde_json`'s private key is an object to the form, which reads no text inside it: a [`Value`] would read the
    /// string there as JSON again, and enough of them nested end the process.
    #[test]
    fn a_refusal_the_form_cannot_name_keeps_its_place_and_no_nested_text_is_read() {
        let write = r#""write":{"retire":{"memory":{"object_id":"o","revision":1}}}"#;
        for (members, reason) in [
            (
                r#""workspace":"w","workspace":"w""#,
                "a Data error at line 1 column 28",
            ),
            (r#""workspace":"w","#, "a Syntax error at line 1 column 18"),
            (r#""worksapce":"w""#, "workspace is required and missing"),
            (
                r#""existing_project":2,"workspace":1"#,
                "workspace is not a string",
            ),
            (
                r#" "workspace" : "w" , "existing_project" : false , "zebra" : 1 "#,
                "the statement holds a member its form does not list",
            ),
            (
                r#""workspace":{"$serde_json::private::RawValue":"\"w\""}"#,
                "workspace is not a string",
            ),
        ] {
            let refusal = SeedLine::parse(&format!("{{{members},{write}}}")).err();
            let said = format!("the statement does not decode: {reason}");
            assert_eq!(refusal, Some(said), "{members}");
        }
    }

    /// C9: the key and the request digest of a Put, a Correct and a Retire that name neither an author nor a scope. The
    /// key holds the root, the statement's kind and the parts that name it, and no session. The vectors
    /// are worked outside this crate: a key is `sha256sum` over the tag `eidnara.portable.seed.v1` and each part
    /// behind its length as eight big-endian bytes, and a digest is `sha256sum` over the fingerprint written out by
    /// hand with its members in the order of their names.
    #[test]
    fn the_key_and_the_request_digest_of_each_statement_are_fixed() {
        let root = "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";
        let digest_of = |commit: &Commit| {
            request_digest("agent:test", commit.source_kind, &json!([commit.operation]))
        };
        let put = commit_of(
            root,
            0,
            "p-1",
            SeedStanding::Unnamed,
            &SeedStatement::Put {
                name: "m",
                memory: SeedMemory::tool("DECISION", "kept"),
                writer: "agent:test",
            },
        );
        assert_eq!(
            put.key,
            "883e714f24d6fec8017bf62d6a0eab895f04780d66092c39fc4110746c7c8d8c"
        );
        assert_eq!(
            digest_of(&put),
            "371705626df04fbc4c86235018aeea5594cc51e2fd4a4253c5a411781231b5a4"
        );
        let correct = commit_of(
            root,
            0,
            "p-1",
            SeedStanding::Unnamed,
            &SeedStatement::Correct {
                predecessor: &put.written,
                memory: SeedMemory::tool("DECISION", "kept, corrected"),
                writer: "agent:test",
            },
        );
        assert_eq!(
            correct.key,
            "19f168edaeac08fed5d0c4983a5f0d15e815a59d2f43aede4fa62373a5902fd7"
        );
        assert_eq!(
            digest_of(&correct),
            "717faadb86b8e341712558152050f985b817de130aae11c90d457d109005285a"
        );
        let retire = commit_of(
            root,
            0,
            "p-1",
            SeedStanding::Unnamed,
            &SeedStatement::Retire {
                memory: &correct.written,
                writer: "agent:test",
            },
        );
        assert_eq!(
            retire.key,
            "37280a7f9de9aef437cdb8f7c88f32f9b5decce3354dc2c2262141c172a29106"
        );
        assert_eq!(
            digest_of(&retire),
            "86d4d1890e02d89799f74022b2d146bd94a3cb2122c6b36f08c630899f4c5e2a"
        );
        // The order a map is built in changes nothing of the text that is hashed.
        let unordered: Value =
            serde_json::from_str(r#"{"b": {"z": 1, "a": [{"y": 2, "x": 3}]}, "a": 0}"#).unwrap();
        assert_eq!(
            sorted(&unordered).to_string(),
            r#"{"a":0,"b":{"a":[{"x":3,"y":2}],"z":1}}"#
        );
    }

    /// A note in a principal's name has another key than an unnamed one of the same name, since its key holds the author
    /// behind the name, and a principal's own note a third, since its key holds the scope word too, and its spec the
    /// mark. A correction of each note and a retirement of that correction hold the same words behind their own parts.
    /// The vectors are worked as those above are.
    #[test]
    fn the_key_of_a_principals_note_holds_its_author_and_its_scope() {
        let root = "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";
        let statement = SeedStatement::Put {
            name: "m",
            memory: SeedMemory::tool("DECISION", "kept"),
            writer: "p-1",
        };
        for (standing, [key, correct, retire], digest) in [
            (
                SeedStanding::Authored,
                [
                    "557b9809a5741477307544d3285a2e0fae727c30cf5ce6bee91d7a382b2a8570",
                    "39cdcdfdf437f4f5d663d8d2a3d04ce4d5fa8e449ccc08273d0b351eb64fa72d",
                    "46f6e9474737c7c7385df11befae7e42e18f062ea8cae1236c98f1fe40606628",
                ],
                "3d2bff9e39e1081c90a1db985c2490e08e1fd4421275005f3f1979b9c0eb5c51",
            ),
            (
                SeedStanding::Own,
                [
                    "7ded4f93657d4591c9cdd9a40478eb977ccf56bf221abd9202668efdfb90a10a",
                    "5d4782c41cfa8c5046321c495ca357550f34aa2a7c6b9a6022bec03523e73ca1",
                    "a32a07c5dc86e0e843ceeb94d1b81a0ac4f7534dde45612e1a12ec306d475b4b",
                ],
                "3bccb24117d3af7e3e09086ce6e6160f07fff9e46783d4c54dfb1da14c553779",
            ),
        ] {
            let named = commit_of(root, 0, "p-1", standing, &statement);
            assert_eq!(named.key, key, "{standing:?}");
            assert_eq!(
                request_digest("p-1", named.source_kind, &json!([named.operation])),
                digest,
                "{standing:?}"
            );
            let corrected = SeedStatement::Correct {
                predecessor: &named.written,
                memory: SeedMemory::tool("DECISION", "kept, corrected"),
                writer: "p-1",
            };
            let corrected = commit_of(root, 0, "p-1", standing, &corrected);
            assert_eq!(corrected.key, correct, "{standing:?}");
            let retired = SeedStatement::Retire {
                memory: &corrected.written,
                writer: "p-1",
            };
            let retired = commit_of(root, 0, "p-1", standing, &retired);
            assert_eq!(retired.key, retire, "{standing:?}");
        }
    }

    /// The key of one put in generation 1 and in generation 2 of a root, as `sha256sum` gives it over the tag and the
    /// parts, each behind its length: the root, the word `generation`, the count, `put` and the name. The object id is
    /// taken from the key. It rejects a derivation that leaves the generation out, under which the receipt of a memory
    /// that a delete took would answer the next generation's statement, and one that counts every generation as one.
    #[test]
    fn a_later_generation_has_keys_of_its_own() {
        let root = "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";
        let put = SeedStatement::Put {
            name: "m",
            memory: SeedMemory::tool("DECISION", "kept"),
            writer: "agent:test",
        };
        for (generation, key) in [
            (
                1,
                "4597337e9e3fa989a336a8621f142839c8a34e50361f2e516ac776d6f8622c51",
            ),
            (
                2,
                "bca9265aa9fb9e58914774aa81e269911b1923da9726207e99b67b3fd58ce174",
            ),
        ] {
            let commit = commit_of(root, generation, "p-1", SeedStanding::Unnamed, &put);
            assert_eq!(commit.key, key, "generation {generation}");
            assert_eq!(commit.written.object_id, format!("mem_{}", &key[..32]));
        }
    }

    /// A commit's answer as the daemon shapes it, at sequence 7.
    fn committed(replayed: Value, tokens: Value) -> Value {
        json!({
            "state": {"kind": "available"},
            "receipt": {"commit_seq": 7, "replayed": replayed},
            "known_as_of": 7,
            "tokens": tokens,
            "merged": [],
        })
    }

    #[test]
    fn only_a_receipt_shows_a_write_and_only_a_defined_state_shows_none() {
        // The statement's memory is `mem_a` throughout.
        let outcome_of = |answer| outcome_of(answer, "mem_a");
        let touched = json!([{"object_id": "mem_a", "known_as_of": 7}]);
        assert_eq!(
            outcome_of(Ok(committed(json!(false), touched.clone()))),
            Ok(())
        );
        // A correct's fresh answer names its predecessor beside the memory it wrote.
        let superseded = json!([
            {"object_id": "mem_0", "known_as_of": 7},
            {"object_id": "mem_a", "known_as_of": 7},
        ]);
        assert_eq!(outcome_of(Ok(committed(json!(false), superseded))), Ok(()));
        assert_eq!(
            outcome_of(Ok(committed(json!(true), touched.clone()))),
            Ok(())
        );
        for (kind, reason) in [
            ("invalid", "operation_key_reused"),
            ("conflict", "superseded"),
        ] {
            let answer = json!({"state": {"kind": kind, "reason": reason}});
            assert_eq!(
                outcome_of(Ok(answer)),
                Err(SeedError::Rejected(format!("{kind}: {reason}")))
            );
        }
        // A reason that is no word, a sentence or 10,000 bytes of one letter, is printed as a fixed word, for an
        // `invalid` state as for a `conflict`.
        for kind in ["conflict", "invalid"] {
            for reason in [
                "the store said no, try later".to_owned(),
                "a".repeat(10_000),
            ] {
                let answer = json!({"state": {"kind": kind, "reason": reason}});
                assert_eq!(
                    outcome_of(Ok(answer)),
                    Err(SeedError::Rejected(format!("{kind}: reason_withheld")))
                );
            }
        }
        // So is an `unavailable` reason and a failed call's code: a word is 1 to 64 bytes of ASCII lower-case
        // letters, digits, `_`, `.` and `-`.
        let unavailable = Err(SeedError::Unknown(
            "unavailable: reason_withheld".to_owned(),
        ));
        for reason in ["the store said no", ""] {
            let answer = json!({"state": {"kind": "unavailable", "reason": reason}});
            assert_eq!(outcome_of(Ok(answer)), unavailable, "{reason:?}");
        }
        // One byte is a word, in a reason as in a code below.
        let one = json!({"state": {"kind": "unavailable", "reason": "x"}});
        assert_eq!(
            outcome_of(Ok(one)),
            Err(SeedError::Unknown("unavailable: x".to_owned()))
        );
        for code in [
            // Synthetic: the host client replaces an empty code with `remote_error` or `host.remote_error` ahead of
            // this mapper.
            String::new(),
            "é".to_owned(),
            "٣".to_owned(),
            "a b".to_owned(),
            "Busy".to_owned(),
            "a:b".to_owned(),
            "a".repeat(65),
        ] {
            assert_eq!(
                outcome_of(Err(Failure::Unknown(code.clone()))),
                Err(SeedError::Unknown("reason_withheld".to_owned())),
                "{code:?}"
            );
        }
        assert_eq!(
            outcome_of(Err(Failure::NoEffect("a b".to_owned()))),
            Err(SeedError::Rejected("reason_withheld".to_owned()))
        );
        for code in ["b".repeat(64), "e2-big".to_owned(), "x".to_owned()] {
            let kept = Err(SeedError::Rejected(code.clone()));
            assert_eq!(outcome_of(Err(Failure::NoEffect(code))), kept);
        }
        // A member that is null carries nothing.
        let nulls = json!({
            "state": {"kind": "conflict", "reason": "superseded"},
            "receipt": null,
            "tokens": null,
        });
        assert_eq!(
            outcome_of(Ok(nulls)),
            Err(SeedError::Rejected("conflict: superseded".to_owned()))
        );
        let mut later = committed(json!(false), touched.clone());
        later["known_as_of"] = json!(8);
        let other_token = committed(
            json!(false),
            json!([{"object_id": "mem_a", "known_as_of": 8}]),
        );
        let mut unparsed_seq = committed(json!(false), touched.clone());
        unparsed_seq["receipt"]["commit_seq"] = json!(-1);
        let mut no_tokens = committed(json!(false), touched.clone());
        no_tokens.as_object_mut().unwrap().remove("tokens");
        // Only an empty `merged` array says that no decision was folded into another.
        let mut no_merged = committed(json!(false), touched.clone());
        no_merged.as_object_mut().unwrap().remove("merged");
        let mut null_merged = committed(json!(false), touched.clone());
        null_merged["merged"] = Value::Null;
        let unknown = |word: &str| Err(SeedError::Unknown(word.to_owned()));
        for answer in [
            later,
            other_token,
            unparsed_seq,
            no_tokens,
            // A commit names the statement's memory, fresh or replayed: one that names another is not that write,
            // and neither is a replay whose one token names another memory or names none.
            committed(
                json!(false),
                json!([{"object_id": "mem_b", "known_as_of": 7}]),
            ),
            committed(
                json!(true),
                json!([{"object_id": "mem_b", "known_as_of": 7}]),
            ),
            committed(json!(true), json!([{"known_as_of": 7}])),
            // Every token names a memory: one with no `object_id`, or with one that is no string, beside the token
            // of the statement's memory is no answer the daemon makes, which a check of that one token alone takes.
            committed(
                json!(false),
                json!([{"object_id": "mem_a", "known_as_of": 7}, {"known_as_of": 7}]),
            ),
            committed(
                json!(true),
                json!([
                    {"object_id": 7, "known_as_of": 7},
                    {"object_id": "mem_a", "known_as_of": 7},
                ]),
            ),
            // An id that is empty or of white space alone names no memory, and the kernel refuses such an id.
            committed(
                json!(false),
                json!([
                    {"object_id": "mem_a", "known_as_of": 7},
                    {"object_id": "", "known_as_of": 7},
                ]),
            ),
            committed(
                json!(true),
                json!([
                    {"object_id": "  ", "known_as_of": 7},
                    {"object_id": "mem_a", "known_as_of": 7},
                ]),
            ),
            // A receipt with no sequence shows no commit, also where no `known_as_of` stands beside it.
            json!({
                "state": {"kind": "available"},
                "receipt": {"replayed": true},
                "tokens": [{"object_id": "mem_a"}],
                "merged": [],
            }),
            // An answer with no token, fresh or replayed, is the daemon's for a receipt it cannot read.
            committed(json!(false), json!([])),
            committed(json!(true), json!([])),
            no_merged,
            null_merged,
            committed(Value::Null, touched.clone()),
            committed(json!("false"), touched.clone()),
            json!({"state": {"kind": "available"}}),
            json!({"state": {"kind": "invalid"}}),
            json!({"state": {"kind": "invalid", "reason": "internal"}}),
            json!({"state": {"kind": "conflict", "reason": ""}}),
            json!({"state": {"kind": "invalid", "reason": 7}}),
            json!({"state": {"kind": "conflict", "reason": "superseded"}, "known_as_of": 7}),
            json!({"state": {"kind": "conflict", "reason": "superseded"}, "tokens": []}),
            json!({"state": {"kind": "invalid", "reason": "not_found"}, "merged": []}),
            json!({
                "state": {"kind": "invalid", "reason": "not_found"},
                "receipt": {"commit_seq": 7, "replayed": true},
            }),
            json!({"state": {"kind": "stale", "reason": "lag"}}),
            json!({"receipt": {"commit_seq": 7, "replayed": false}}),
        ] {
            assert_eq!(
                outcome_of(Ok(answer.clone())),
                unknown("unrecognized_answer"),
                "{answer}"
            );
        }
        let mut folded = committed(json!(false), touched);
        folded["merged"] = json!(["mem_b"]);
        assert_eq!(outcome_of(Ok(folded.clone())), unknown("merged"));
        folded["merged"] = json!("mem_b");
        assert_eq!(outcome_of(Ok(folded)), unknown("merged"));
        let busy = json!({"state": {"kind": "unavailable", "reason": "store_busy"}});
        assert_eq!(outcome_of(Ok(busy)), unknown("unavailable: store_busy"));
        assert_eq!(
            outcome_of(Err(Failure::NoEffect("host.server_busy".to_owned()))),
            Err(SeedError::Rejected("host.server_busy".to_owned()))
        );
        assert_eq!(
            outcome_of(Err(Failure::Unknown("deadline_expired".to_owned()))),
            unknown("deadline_expired")
        );
    }
}

/// The file whose presence, as a regular file, in the data root's managed directory lets the seeding mode act.
pub const SEEDING_MARKER: &str = "portable-seeding.marker";

/// The principal and the writer of every statement of the seeding mode that names no author. Every principal of a
/// workspace reads what the mode writes for it.
const SEED_PRINCIPAL: &str = "portable-seeder";

/// The host session of every statement of the seeding mode, and its Bind's request id.
const SEED_SESSION: &str = "portable-seed";

/// The word [`SeedError::Rejected`] holds for a statement refused for want of the marker file [`SEEDING_MARKER`], or
/// for a connection file of another managed directory than the marker's.
pub const NO_MARKER: &str = "seeding_marker_absent";

/// The word of a statement refused for the publication of the marked root: one that names another directory's setup
/// socket, and one that the client's discovery cannot read, since the latch refuses what it cannot check.
pub const FOREIGN_PUBLICATION: &str = "seeding_publication_foreign";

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
/// are an object id and a revision, as [`Written`] encodes. Behind `write`, `author` names the principal whose Bind
/// writes the statement, in whose name it stands as [`SeedStanding::Authored`] says, and `own` beside it, where it is
/// `true`, makes it that principal's own. It holds memory text, so it has no `Debug`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedLine {
    workspace: String,
    /// Bind's rule for a present member: a `null` is refused.
    #[serde(default, deserialize_with = "present")]
    directory: Option<String>,
    #[serde(default)]
    existing_project: bool,
    write: SeedWrite,
    #[serde(default, deserialize_with = "present")]
    author: Option<String>,
    #[serde(default)]
    own: bool,
    /// The generation of the workspace that the statement is written for; [`crate::generation`] says what it decides.
    #[serde(default, deserialize_with = "present")]
    generation: Option<u64>,
}

/// Decodes an optional member only from a value of its own type, so an explicit `null` is refused where that type takes
/// none, as the contract's decoder of Bind does, and is present where the type is raw text.
pub(crate) fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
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

/// The form of a value in the statement [`SeedLine`] decodes. It names the fault of a statement the decoder refused
/// and decides nothing: the decoder's own message can hold the statement's words, and names no member for a wrong
/// type. The decoder also takes an object's members as an array in the order of its type, which is this form's order,
/// and the form reads such an array as the object it stands for; a write is an object alone.
enum Form {
    Text,
    Flag,
    Whole,
    /// Each member's name, whether the object must hold it, and its form.
    Object(&'static [(&'static str, bool, Form)]),
    /// The write of a statement: an object that holds exactly one of its listed members.
    Write(&'static [(&'static str, bool, Form)]),
}

const REQUIRED: bool = true;
const OPTIONAL: bool = false;

const MEMORY: Form = Form::Object(&[
    ("category", REQUIRED, Form::Text),
    ("summary", REQUIRED, Form::Text),
    ("rationale", REQUIRED, Form::Text),
    ("source_kind", REQUIRED, Form::Text),
    ("lineage", REQUIRED, Form::Text),
]);

const WRITTEN: Form = Form::Object(&[
    ("object_id", REQUIRED, Form::Text),
    ("revision", REQUIRED, Form::Whole),
]);

const WRITE: Form = Form::Write(&[
    (
        "put",
        OPTIONAL,
        Form::Object(&[("name", REQUIRED, Form::Text), ("memory", REQUIRED, MEMORY)]),
    ),
    (
        "correct",
        OPTIONAL,
        Form::Object(&[
            ("predecessor", REQUIRED, WRITTEN),
            ("memory", REQUIRED, MEMORY),
        ]),
    ),
    (
        "retire",
        OPTIONAL,
        Form::Object(&[("memory", REQUIRED, WRITTEN)]),
    ),
]);

/// The form of [`SeedLine`]. A member added to a decoder's type is added to its table here too, at the place the
/// type holds it, since an array is read by place: the unit test holds the members its statements carry, so it does
/// not see an optional one that the decoder alone has.
const STATEMENT: Form = Form::Object(&[
    ("workspace", REQUIRED, Form::Text),
    ("directory", OPTIONAL, Form::Text),
    ("existing_project", OPTIONAL, Form::Flag),
    ("write", REQUIRED, WRITE),
    ("author", OPTIONAL, Form::Text),
    ("own", OPTIONAL, Form::Flag),
    ("generation", OPTIONAL, Form::Whole),
]);

impl Form {
    /// The first fault of `value`, which stands at `path`: the member by its path and the rule it broke. An object's
    /// listed members are read in the form's order, ahead of the unlisted ones, which are never named. The text is
    /// built from the form's own names alone.
    ///
    /// Each call reads one level of the text, so the recursion ends at the form's own depth. A [`Value`] of the text
    /// has no such end: it reads the string under [`RawValue`]'s private key as JSON text again, however deep.
    fn fault(&self, path: &str, value: &RawValue) -> Option<String> {
        let at = if path.is_empty() {
            "the statement"
        } else {
            path
        };
        let text = value.get();
        let (fits, kind) = match self {
            Self::Text => (text.starts_with('"'), "a string"),
            Self::Flag => (matches!(text, "true" | "false"), "true or false"),
            Self::Whole => (text.parse::<u64>().is_ok(), "a whole number"),
            Self::Object(_) => (text.starts_with(['{', '[']), "an object"),
            Self::Write(_) => (text.starts_with('{'), "an object"),
        };
        if !fits {
            return Some(format!("{at} is not {kind}"));
        }
        let (Self::Object(members) | Self::Write(members)) = self else {
            return None;
        };
        let held: BTreeMap<String, &RawValue> = if text.starts_with('[') {
            // A value past the last listed member stands under its place's number, which no form lists.
            let values: Vec<&RawValue> = serde_json::from_str(text).ok()?;
            let name = |at: usize| {
                let listed = members.get(at).map(|(name, ..)| (*name).to_owned());
                listed.unwrap_or_else(|| at.to_string())
            };
            (0..).map(name).zip(values).collect()
        } else {
            serde_json::from_str(text).ok()?
        };
        let is_held = |(name, ..): &&(&str, bool, Form)| held.contains_key(*name);
        let listed = members.iter().filter(is_held).count();
        if matches!(self, Self::Write(_)) && listed != 1 {
            return Some(format!(
                "{at} holds not exactly one of put, correct and retire"
            ));
        }
        let fault = members.iter().find_map(|(name, required, form)| {
            let inner = match path {
                "" => (*name).to_owned(),
                _ => format!("{path}.{name}"),
            };
            match held.get(*name) {
                Some(value) => form.fault(&inner, value),
                None => required.then(|| format!("{inner} is required and missing")),
            }
        });
        fault.or_else(|| {
            (held.len() > listed).then(|| format!("{at} holds a member its form does not list"))
        })
    }
}

/// The refusal of an `own` statement that names no `author`.
const OWN_WITHOUT_AUTHOR: &str = "the statement is its author's own and names no author";

impl SeedLine {
    /// The statement `text` encodes, or the reason it encodes none: the first member at fault by its path in the
    /// statement's form and the rule it broke, or, where the form finds no fault, as in text that is no JSON or
    /// repeats a member, the kind of the decoding error and its place. An `own` statement with no `author` is none. The
    /// reason holds no part of `text`, which can hold memory text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let line: Self = serde_json::from_str(text).map_err(|error| {
            let value: Option<&RawValue> = serde_json::from_str(text).ok();
            let fault = value.and_then(|value| STATEMENT.fault("", value));
            let reason = fault.unwrap_or_else(|| {
                format!(
                    "a {:?} error at line {} column {}",
                    error.classify(),
                    error.line(),
                    error.column()
                )
            });
            format!("the statement does not decode: {reason}")
        })?;
        if line.own && line.author.is_none() {
            return Err(OWN_WITHOUT_AUTHOR.to_owned());
        }
        Ok(line)
    }

    /// Writes the statement as [`seed_as`] does for its workspace, as the principal and host session the mode binds
    /// as, where the marker file `portable-seeding.marker` stands in `managed_dir`, the managed directory under the
    /// data root whose runtime directory holds the connection file `config` names. Otherwise nothing is sent, and
    /// the statement is rejected with `seeding_marker_absent`. Behind the marker, the client's one bounded discovery
    /// of the connection, inside its handshake deadline, is the latch's read: where it fails, or the publication it
    /// read names another setup socket than the one of that runtime directory, nothing is dialed and the statement
    /// is rejected with `seeding_publication_foreign`; otherwise the client dials what that same read names, and a
    /// dial that fails is refused with `daemon_unreachable`. The mode connects once: a connect that a running daemon
    /// answers with no connection is refused with `daemon_unreachable` at once, with none of [`seed`]'s retry.
    pub async fn seed(
        &self,
        config: &GatewayConfig,
        managed_dir: &Path,
    ) -> Result<Written, SeedError> {
        if self.own && self.author.is_none() {
            return Err(SeedError::Rejected(OWN_WITHOUT_AUTHOR.to_owned()));
        }
        let own_publication = route::own_publication(config.connection_file());
        if !marked(config, managed_dir) {
            return Err(SeedError::Rejected(NO_MARKER.to_owned()));
        }
        // An empty managed directory names no data root, though the paths joined to it name files of the working
        // directory.
        if std::path::absolute(managed_dir).is_err() {
            return Err(SeedError::Rejected(FOREIGN_PUBLICATION.to_owned()));
        }
        config.behind_the_latch();
        let accepted = AtomicBool::new(false);
        let writer = self.author.as_deref().unwrap_or(SEED_PRINCIPAL);
        let standing = match (&self.author, self.own) {
            (_, true) => SeedStanding::Own,
            (Some(_), false) => SeedStanding::Authored,
            (None, false) => SeedStanding::Unnamed,
        };
        let bind = BindRequest {
            request_id: SEED_SESSION.to_owned(),
            versions: vec![CONTRACT_VERSION],
            workspace: self.workspace.clone(),
            principal: writer.to_owned(),
            host_session: SEED_SESSION.to_owned(),
            sources: vec![MEMORY_SOURCE.to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: self.directory.clone(),
            existing_project: self.existing_project,
        };
        let statement = match &self.write {
            SeedWrite::Put { name, memory: text } => SeedStatement::Put {
                name,
                memory: text.memory(),
                writer,
            },
            SeedWrite::Correct {
                predecessor,
                memory: text,
            } => SeedStatement::Correct {
                predecessor,
                memory: text.memory(),
                writer,
            },
            SeedWrite::Retire { memory } => SeedStatement::Retire { memory, writer },
        };
        let accept = |info: &ConnectionInfo| {
            let own = own_publication(info);
            accepted.store(own, Ordering::Relaxed);
            config.behind_the_latch();
            own
        };
        let open_route = async |root: &Path, session: &str, principal: Option<&str>| {
            let connected = Client::connect_accepting(config.connection_file(), accept).await;
            // The mode connects once, also where the daemon is busy, and reports no cause.
            let client = connected.map_err(|_| Unreachable::Down(Cause::ConnectFailed))?;
            Route::opened(client, root, session, principal).await
        };
        let written = seed_on(
            config,
            &bind,
            &statement,
            standing,
            self.generation,
            open_route,
        )
        .await;
        match written {
            Err(SeedError::Refused(Refusal::DaemonUnreachable))
                if !accepted.load(Ordering::Relaxed) =>
            {
                Err(SeedError::Rejected(FOREIGN_PUBLICATION.to_owned()))
            }
            written => written,
        }
    }
}
