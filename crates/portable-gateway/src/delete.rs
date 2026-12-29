//! The delete of one workspace's memory: an operator's `kernel.commit` of one `erase_project`, for the workspace or the
//! existing project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the
//! operation and its answers in Section 7.17.

use std::path::Path;

use portable_contract::{BindRequest, CONTRACT_VERSION, Refusal};
use serde_json::{Value, json};

use crate::identity::{Identity, tagged_digest};
use crate::route::{self, Cause, Failure, Wire};
use crate::seed::{Intent, SOURCE_KIND, WITHHELD, commit_within, committed, rejection, worded};
use crate::{AVAILABLE, GatewayConfig, MEMORY_SOURCE, word};

/// The domain tag of the digest a delete's operation key is taken from.
const DELETE_TAG: &[u8] = b"eidnara.delete.v1";

/// The producer of a delete, and the principal of its Bind.
const PRODUCER: &str = "eidnara-host";

/// The audit cause of a delete, and the host session and the request id of its Bind.
const CAUSE: &str = "workspace_delete_memory";

/// The request's `deadline_ms`, behind which the daemon starts no batch and nothing of what follows the last one: no
/// commit of the claims, no artifact and no checkpoint. The client waits 30 seconds for the answer; the rest of them is
/// for a step that has begun by then, the last reads and the way back.
const DEADLINE_MS: u64 = 25_000;

/// One delete, as an operator orders it. It has no `Debug`, since no log line may hold its values.
pub struct MemoryDelete {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project. A directory below a checkout's root is
    /// refused: a harness can keep a memory of its own under it, and the root's is another. So is a path that the kernel
    /// follows to another directory than a Bind does.
    pub directory: Option<String>,
    /// Who ordered the delete, in 1 to 512 bytes that are not all blank; the daemon stores it with each memory that the
    /// delete takes. Where it takes messages alone, only the operation key's digest holds it.
    pub operator: String,
}

impl MemoryDelete {
    /// Sends the delete over a route of its own and returns the member `erase` of the daemon's answer. The error is
    /// the operator's line for every other end. What [`RecordErase::send`](crate::RecordErase::send) says of an
    /// erase's lines, its values and the connection holds here, but that the refusal of a directory below a checkout's
    /// root, and of one whose path leads elsewhere, names both. A repeat with the same values is the same request to the
    /// daemon, and yet it deletes again: every memory stored, and every message captured, since the last call goes too.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Value, String> {
        self.send_and_forget(config, None).await
    }

    /// [`MemoryDelete::send`], which also removes the gateway's index of the workspace's references under `references`
    /// where the delete has begun. A prototype of the outside seat h224.
    ///
    /// # Panics
    ///
    /// As [`MemoryDelete::send`].
    pub async fn send_and_forget(
        &self,
        config: &GatewayConfig,
        references: Option<&Path>,
    ) -> Result<Value, String> {
        let refused = |refusal: &Refusal| refused_with(&word(refusal));
        let bind = BindRequest {
            request_id: CAUSE.to_owned(),
            versions: vec![CONTRACT_VERSION],
            workspace: self.workspace.clone(),
            principal: PRODUCER.to_owned(),
            host_session: CAUSE.to_owned(),
            sources: vec![MEMORY_SOURCE.to_owned()],
            operations: vec!["read".to_owned()],
            directory: self.directory.clone(),
            existing_project: self.directory.is_some(),
        };
        let identity = Identity::of(&bind).map_err(|_| refused(&Refusal::MalformedRequest))?;
        if let (Some(given), Some(root)) = (&self.directory, identity.root_above(config)) {
            return Err(refused_below(Path::new(given), &root));
        }
        let daemon = Wire::new(config.connection_file());
        let (route, root) = route::open(&daemon, config, &identity).await.map_err(
            |(refusal, cause)| match cause {
                Some(cause @ Cause::AnotherBuild) => refused_with(&word(&cause)),
                _ => refused(&refusal),
            },
        )?;
        // A Bind applies `..` ahead of each link, and the directory can be another one since the check above. So behind the
        // open the path as it was given has to lead to the root that the route serves.
        if let Some(given) = &self.directory
            && std::fs::canonicalize(given).ok().as_ref() != Some(&root)
        {
            route.close().await;
            return Err(refused_elsewhere(Path::new(given), &root));
        }
        let operation = json!({"op": "erase_project", "operator_id": self.operator});
        let digest = tagged_digest(DELETE_TAG, &[&self.operator]);
        let intent = Intent {
            producer: PRODUCER,
            operation_key: &format!("delete-{digest}"),
            actor: "operator",
            cause: CAUSE,
        };
        let deadline = Some(DEADLINE_MS);
        let answer = commit_within(&route, &intent, SOURCE_KIND, operation, deadline).await;
        route.close().await;
        let begun = begun(answer, &[&self.workspace, &self.operator])?;
        if let Some(directory) = references {
            crate::references::forget(directory, &root).map_err(|error| {
                let kind = error.kind();
                format!(
                    "the delete has begun, and the workspace's references were not removed: {kind}"
                )
            })?;
        }
        Ok(begun)
    }
}

/// The refusal of `given`, a directory below `root`. A delete cannot be taken back, so no memory goes for a directory that
/// can have meant another one.
fn refused_below(given: &Path, root: &Path) -> String {
    let [given, root] = [given, root].map(one_line);
    format!(
        "delete refused: {given} is inside {root}, and the delete would take all memory of {root}; give that folder if you mean it; nothing was written"
    )
}

/// The refusal of `given`, a path that leads to another directory than `root`, for which the route was opened.
fn refused_elsewhere(given: &Path, root: &Path) -> String {
    let [given, root] = [given, root].map(one_line);
    format!(
        "delete refused: {given} does not lead to {root}, whose memory the delete would take; give the folder by its own path, without a link or ..; nothing was written"
    )
}

/// `path` in a line, with `?` for each control character, as `eidnara-host` writes every path that it names.
fn one_line(path: &Path) -> String {
    path.to_string_lossy().replace(char::is_control, "?")
}

fn refused_with(word: &str) -> String {
    format!("delete refused with {word}; nothing was written")
}

/// The member `erase` of an answer whose delete has begun, or the operator's line. As for an erase, the daemon decides
/// `invalid` and `conflict` before it writes, every other answer without a whole delete leaves the outcome unknown, and
/// no line holds one of `values`.
fn begun(answer: Result<Value, Failure>, values: &[&str]) -> Result<Value, String> {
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
            "delete outcome unknown ({kind}: {reason}); the delete may have begun, so run the same command again"
        )
    };
    let mut answer = answer.map_err(|failure| match failure {
        Failure::NoEffect(code) if code == "host.invalid_params" => {
            "delete rejected (host.invalid_params); nothing was written; a daemon older than this command answers so"
                .to_owned()
        }
        Failure::NoEffect(code) => refused_with(&said(&code)),
        Failure::Unknown(code) => unknown(&said(&code), WITHHELD),
    })?;
    if let Some((kind, reason)) = rejection(&answer) {
        let reason = said(reason);
        return Err(format!(
            "delete rejected ({kind}: {reason}); nothing was written"
        ));
    }
    let state = &answer["state"];
    let erase = &answer["erase"];
    let nothing = |list: &Value| list.as_array().is_some_and(Vec::is_empty);
    let whole = committed(&answer).is_some()
        && [&answer["tokens"], &answer["merged"], &erase["joined"]]
            .into_iter()
            .all(nothing)
        && (erase["state"] == "done" || erase["state"] == "pending" && erase["cause"].is_string());
    match state["kind"].as_str() {
        Some(AVAILABLE) if whole => Ok(answer["erase"].take()),
        Some(kind @ ("unavailable" | "invalid" | "conflict")) => {
            Err(unknown(kind, state["reason"].as_str().unwrap_or(WITHHELD)))
        }
        _ => Err(unknown("unrecognized_answer", WITHHELD)),
    }
}
