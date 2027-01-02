//! What an operator does to one workspace's memory as a whole, or to what it keeps for one person: a `kernel.commit` of
//! one `erase_project`, or of one `archive_project`, for the workspace or the existing project a Bind names. None is an
//! operation of the contract.
//! `docs/host-wire-protocol.md` states the first and its answers in Section 7.17, and the second in the section on
//! archiving a project's memory.

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use portable_contract::{BindRequest, CONTRACT_VERSION, Malformed, Refusal};
use serde_json::{Value, json};

use crate::identity::{Identity, is_listed_name, shared_scope, tagged_digest};
use crate::route::{self, Cause, Failure, NotOpened, Route, Wire};
use crate::seed::{Intent, SOURCE_KIND, WITHHELD, commit_within, committed, rejection, worded};
use crate::{AVAILABLE, GatewayConfig, MEMORY_SOURCE, word};

/// The producer of an order, of an erase and of an import's commits, and the principal of the Bind that [`operator_bind`]
/// gives an operator's act.
pub(crate) const PRODUCER: &str = "eidnara-host";

/// The request's `deadline_ms`, an erase's too, behind which the daemon starts no batch and nothing of what follows the
/// last one: no commit of the claims, no artifact and no checkpoint. Until 5 seconds ahead of it the daemon waits for its
/// claim consumer. The client waits 30 seconds for the answer; the rest of them is for a step that has begun by then, the
/// last reads and the way back.
pub(crate) const DEADLINE_MS: u64 = 25_000;

/// What an order does to the memory it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryAct {
    Delete,
    /// Deletes what the workspace keeps for the order's `principal` alone.
    DeletePerson,
    Archive,
    Restore,
}

impl MemoryAct {
    /// The act in the operator's lines and in the operation key.
    fn word(self) -> &'static str {
        match self {
            Self::Delete | Self::DeletePerson => "delete",
            Self::Archive => "archive",
            Self::Restore => "restore",
        }
    }

    /// The audit cause, and the host session and the request id of the Bind.
    fn cause(self) -> &'static str {
        match self {
            Self::Delete => "workspace_delete_memory",
            Self::DeletePerson => "workspace_delete_person",
            Self::Archive => "workspace_archive",
            Self::Restore => "workspace_restore",
        }
    }

    /// What the act does to a memory: the words ahead of the memory's name and those behind it.
    fn does(self) -> [&'static str; 2] {
        match self {
            Self::Delete => ["take", ""],
            Self::DeletePerson => ["take", ", as far as it is kept for that person alone"],
            Self::Archive => ["take", " out of use"],
            Self::Restore => ["bring back", ""],
        }
    }

    fn operation(self, operator: &str) -> Value {
        match self {
            Self::Delete => json!({"op": "erase_project", "operator_id": operator}),
            Self::DeletePerson => {
                json!({"op": "erase_project", "operator_id": operator, "own": true})
            }
            Self::Archive | Self::Restore => json!({
                "op": "archive_project",
                "operator_id": operator,
                "archived": self == Self::Archive,
            }),
        }
    }

    /// The line that an answer gives the operator, and whether the act is done, or the line of an act that is done and whose
    /// state another order has changed since; `None` where the answer does not establish how the act went.
    fn settled(self, answer: &Value) -> Option<Result<(Settled, bool), String>> {
        let nothing = |list: &Value| list.as_array().is_some_and(Vec::is_empty);
        if committed(answer).is_none() || !nothing(&answer["tokens"]) || !nothing(&answer["merged"])
        {
            return None;
        }
        match (self, archived(&answer["archive"])) {
            (Self::Delete | Self::DeletePerson, _) => {
                let erase = &answer["erase"];
                let done = erase["state"] == "done";
                let pending = erase["state"] == "pending" && erase["cause"].is_string();
                // What a person's delete found is unread where its deadline ended it, and told in every other answer.
                let told = match erase.get("found") {
                    _ if self == Self::Delete => true,
                    Some(found) => found.is_boolean() && erase["cause"] != "records",
                    None => pending && erase["cause"] == "records",
                };
                let whole = (done || pending) && told && nothing(&erase["joined"]);
                whole.then(|| Ok((Settled::Erase(erase.clone()), done)))
            }
            (Self::Archive, Some(Some((_, at)))) => {
                let state = "archived";
                Some(Ok((Settled::Archived { state, at }, true)))
            }
            (Self::Restore, Some(None)) => Some(Ok((Settled::Open { state: "open" }, true))),
            (_, Some(_)) => Some(Err(format!(
                "{} applied, and another order has changed the state since; read it with `workspace show`",
                self.word()
            ))),
            _ => None,
        }
    }
}

/// The operator's JSON line of an act that is done or has begun: a delete's the member `erase` as the daemon sent it, and
/// for one person the member `person` too, what was there of them ahead of the act, as `workspace show` prints it.
#[derive(serde::Serialize)]
#[serde(untagged)]
pub enum Settled {
    Erase(Value),
    Archived { state: &'static str, at: String },
    Open { state: &'static str },
}

/// Who archived a workspace, and when, in UTC to the second.
pub(crate) type Archived = (String, String);

/// What the member `archive` of an answer says: `None` where it says nothing whole, and nobody where the workspace is open.
pub(crate) fn archived(archive: &Value) -> Option<Option<Archived>> {
    match archive["state"].as_str()? {
        "open" => Some(None),
        "archived" => {
            let at = Duration::from_millis(archive["at_ms"].as_u64()?);
            let operator = archive["operator_id"].as_str()?.to_owned();
            Some(Some((operator, host_runtime::utc_time(UNIX_EPOCH + at))))
        }
        _ => None,
    }
}

/// One act on a whole memory, as an operator orders it. It has no `Debug`, since no log line may hold its values.
pub struct MemoryOrder {
    pub act: MemoryAct,
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project. A directory below a checkout's root is
    /// refused: a harness can keep a memory of its own under it, and the root's is another. So is a path that the kernel
    /// follows to another directory than a Bind does.
    pub directory: Option<String>,
    /// The person that a [`MemoryAct::DeletePerson`] is for, by the name that the host gives in Bind or that the user file
    /// sets, in 1 to 256 bytes with no NUL: the order's route names it. That act needs it, and every other is refused with one.
    pub principal: Option<String>,
    /// Who ordered it, in 1 to 512 bytes that are not all blank. The daemon stores it with an archive, a restore and each
    /// memory that a delete takes; where a delete takes messages alone, only the operation key's digest holds it.
    pub operator: String,
}

impl MemoryOrder {
    /// Sends the order over a route of its own and returns the operator's JSON line, a delete's the member `erase` as the
    /// daemon sent it, and whether the act is done. The error is the operator's line for every other end. What
    /// [`RecordErase::send`](crate::RecordErase::send) says of an erase's lines, its values and the connection holds here, but that the refusal of a directory below a checkout's
    /// root, and of one whose path leads elsewhere, names both. A repeat with the same values is the same request to the
    /// daemon, and yet it acts again: a delete takes every memory stored, and every message captured, since the last one,
    /// and an archive or a restore sets its state where another order changed it since.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<(Settled, bool), String> {
        let act = self.act;
        // An order that names a person for any other act, or none for this one, can have meant another act than it says.
        if self.principal.is_some() != (act == MemoryAct::DeletePerson) {
            return Err(refused_with(act.word(), &word(&Refusal::MalformedRequest)));
        }
        let words = (act.word(), act.cause(), act.does());
        let (directory, principal) = (self.directory.as_deref(), self.principal.as_deref());
        let route = open_for(config, words, &self.workspace, directory, principal).await?;
        let mut values = vec![&*self.workspace, &self.operator];
        values.extend(principal);
        // What is there of the person ahead of the act is a part of its line. Where no count comes nothing is deleted.
        let mut person = None;
        if act == MemoryAct::DeletePerson {
            person = match crate::show::counted(&route, true).await {
                Ok((_, person)) => person,
                Err(reason) => {
                    route.close().await;
                    return begun(act, Err(Failure::NoEffect(reason)), &values);
                }
            };
        }
        let operation = act.operation(&self.operator);
        let tag = format!("eidnara.{}.v1", act.word());
        let digest = tagged_digest(tag.as_bytes(), &[&self.operator]);
        let intent = Intent {
            producer: PRODUCER,
            operation_key: &format!("{}-{digest}", act.word()),
            actor: "operator",
            cause: act.cause(),
        };
        let deadline = Some(DEADLINE_MS);
        let answer = commit_within(&route, &intent, SOURCE_KIND, vec![operation], deadline).await;
        route.close().await;
        let (mut settled, done) = begun(act, answer, &values)?;
        if let (Settled::Erase(erase), Some(person)) = (&mut settled, person) {
            erase["person"] = person;
        }
        Ok((settled, done))
    }
}

/// An act on a whole memory in the operator's lines, its audit cause, and what it does in the words around the memory's
/// name.
pub(crate) type Words = (&'static str, &'static str, [&'static str; 2]);

/// The route of an operator's act on the memory of the workspace or of the existing project at `directory`, which names
/// `principal` where the act is for one, or the act's line for a refusal.
pub(crate) async fn open_for(
    config: &GatewayConfig,
    words @ (act, cause, _): Words,
    workspace: &str,
    directory: Option<&str>,
    principal: Option<&str>,
) -> Result<Route, String> {
    let mut bind = operator_bind(cause, workspace, directory);
    let identity = bound(&mut bind, principal)
        .map_err(|_| refused_with(act, &word(&Refusal::MalformedRequest)))?;
    if let (Some(given), Some(root)) = (directory, identity.root_above(config)) {
        return Err(refused_below(words, Path::new(given), &root));
    }
    let daemon = Wire::new(config.connection_file());
    let (route, root) = (route::open(&daemon, config, &identity).await)
        .map_err(|failed| refused_with(act, &not_opened(&failed)))?;
    // A Bind applies `..` ahead of each link, and the directory can be another one since the check above. So behind the
    // open the path as it was given has to lead to the root that the route serves.
    if let Some(given) = directory
        && std::fs::canonicalize(given).ok().as_ref() != Some(&root)
    {
        route.close().await;
        return Err(refused_elsewhere(words, Path::new(given), &root));
    }
    if directory.is_some() && names_another(workspace, &root) {
        route.close().await;
        return Err(refused_another(act, &root));
    }
    Ok(route)
}

/// The identity of the operator's `bind`, whose route names `principal` where the act is for one person.
pub(crate) fn bound<'a>(
    bind: &'a mut BindRequest,
    principal: Option<&str>,
) -> Result<Identity<'a>, Malformed> {
    let Some(principal) = principal else {
        return Identity::of(bind);
    };
    principal.clone_into(&mut bind.principal);
    Identity::named(bind)
}

/// Whether `workspace` is a name of the list of projects ([`is_listed_name`]) and not that of the project at `root`.
/// Beside a directory such a name says which project is meant, and an act on another one would answer for it.
pub(crate) fn names_another(workspace: &str, root: &Path) -> bool {
    is_listed_name(workspace) && workspace != shared_scope(root)
}

/// The refusal of a directory whose project the list names otherwise than the workspace does. It names the root by its
/// name in the list alone, so that it holds no value of the act's.
pub(crate) fn refused_another(act: &str, root: &Path) -> String {
    let listed = shared_scope(root);
    format!(
        "{act} refused: the list of projects names that folder's project {listed}, and --workspace holds another name of the list; nothing was written"
    )
}

/// The Bind of the operator's act `act` on the workspace, or on the existing project at `directory`.
pub(crate) fn operator_bind(act: &str, workspace: &str, directory: Option<&str>) -> BindRequest {
    BindRequest {
        request_id: act.to_owned(),
        versions: vec![CONTRACT_VERSION],
        workspace: workspace.to_owned(),
        principal: PRODUCER.to_owned(),
        host_session: act.to_owned(),
        sources: vec![MEMORY_SOURCE.to_owned()],
        operations: vec!["read".to_owned()],
        directory: directory.map(str::to_owned),
        existing_project: directory.is_some(),
    }
}

/// The word for a route that did not open: Bind's refusal, but the daemon of another build by its own.
pub(crate) fn not_opened((refusal, cause): &NotOpened) -> String {
    match cause {
        Some(cause @ Cause::AnotherBuild) => word(cause),
        _ => word(refusal),
    }
}

/// The refusal of `given`, a directory below `root`, since it can have meant the memory of another directory. A delete
/// cannot be taken back.
fn refused_below((act, _, [does, behind]): Words, given: &Path, root: &Path) -> String {
    let [given, root] = [given, root].map(one_line);
    format!(
        "{act} refused: {given} is inside {root}, and the {act} would {does} all memory of {root}{behind}; give that folder if you mean it; nothing was written"
    )
}

/// The refusal of `given`, a path that leads to another directory than `root`, for which the route was opened.
fn refused_elsewhere((act, _, [does, behind]): Words, given: &Path, root: &Path) -> String {
    let [given, root] = [given, root].map(one_line);
    format!(
        "{act} refused: {given} does not lead to {root}, whose memory the {act} would {does}{behind}; give the folder by its own path, without a link or ..; nothing was written"
    )
}

/// `path` in a line, with `?` for each control character, as `eidnara-host` writes every path that it names.
fn one_line(path: &Path) -> String {
    path.to_string_lossy().replace(char::is_control, "?")
}

pub(crate) fn refused_with(act: &str, word: &str) -> String {
    format!("{act} refused with {word}; nothing was written")
}

/// What an answer says whose act was done or has begun, or the operator's line for another end. As for an erase, the
/// daemon decides `invalid` and `conflict` before it writes, every other answer without a whole member leaves the
/// outcome unknown, and no line of an error holds one of `values`.
fn begun(
    act: MemoryAct,
    answer: Result<Value, Failure>,
    values: &[&str],
) -> Result<(Settled, bool), String> {
    let may_have = match act {
        MemoryAct::Delete | MemoryAct::DeletePerson => "begun",
        MemoryAct::Archive | MemoryAct::Restore => "been written",
    };
    let word = act.word();
    let said = |text: &str| {
        worded(if values.contains(&text) {
            WITHHELD
        } else {
            text
        })
    };
    let unknown = |kind: &str, reason: &str| {
        let reason = said(reason);
        format!(
            "{word} outcome unknown ({kind}: {reason}); the {word} may have {may_have}, so run the same command again"
        )
    };
    let answer = answer.map_err(|failure| match failure {
        Failure::NoEffect(code) if code == "host.invalid_params" => {
            format!(
                "{word} rejected (host.invalid_params); nothing was written; a daemon older than this command answers so"
            )
        }
        Failure::NoEffect(code) => refused_with(word, &said(&code)),
        Failure::Unknown(code) => unknown(&said(&code), WITHHELD),
    })?;
    if let Some((kind, reason)) = rejection(&answer) {
        let reason = said(reason);
        return Err(format!(
            "{word} rejected ({kind}: {reason}); nothing was written"
        ));
    }
    if answer["state"]["kind"] == AVAILABLE
        && let Some(settled) = act.settled(&answer)
    {
        return settled;
    }
    let state = &answer["state"];
    match state["kind"].as_str() {
        Some(kind @ ("unavailable" | "invalid" | "conflict")) => {
            Err(unknown(kind, state["reason"].as_str().unwrap_or(WITHHELD)))
        }
        _ => Err(unknown("unrecognized_answer", WITHHELD)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An archive and a restore that overtook each other are each answered with the state that stands, and the command
    /// that ordered the other one says that it is done and that the state has changed since, and asks for no second run.
    #[test]
    fn an_answer_establishes_the_act_whose_state_it_gives_and_no_other() {
        let archived = json!({"state": "archived", "operator_id": "operator-1", "at_ms": 7_999});
        let open = json!({"state": "open"});
        let nameless = json!({"state": "archived", "at_ms": 7});
        let settled = |act: MemoryAct, archive: &Value| {
            act.settled(&json!({
                "state": {"kind": "available"},
                "receipt": {"commit_seq": 7, "replayed": true},
                "known_as_of": 7, "tokens": [], "merged": [], "archive": archive,
            }))
        };
        let (archive, restore) = (MemoryAct::Archive, MemoryAct::Restore);
        let line = |line: &str| Some(Ok((line.to_owned(), true)));
        let printed = |act: MemoryAct, archive: &Value| {
            let settled = settled(act, archive)?;
            Some(settled.map(|(line, done)| (serde_json::to_string(&line).unwrap(), done)))
        };
        let told = r#"{"state":"archived","at":"1970-01-01T00:00:07Z"}"#;
        assert_eq!(printed(archive, &archived), line(told));
        assert_eq!(printed(restore, &open), line(r#"{"state":"open"}"#));
        for (act, other) in [(archive, &open), (restore, &archived)] {
            let since = "another order has changed the state since; read it with `workspace show`";
            let done = Some(Err(format!("{} applied, and {since}", act.word())));
            assert_eq!(printed(act, other), done, "{act:?} {other}");
        }
        for act in [archive, restore] {
            assert_eq!(printed(act, &nameless), None, "{act:?}");
        }
        assert_eq!(printed(MemoryAct::Delete, &open), None);
    }
}
