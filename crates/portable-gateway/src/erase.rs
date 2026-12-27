//! The erase of one memory: an operator's `kernel.commit` of one `erase_decision`, for the workspace or the existing
//! project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the operation and
//! its answers in Section 7.15.

use portable_contract::{BindRequest, CONTRACT_VERSION, Refusal};
use serde_json::{Value, json};

use crate::identity::{Identity, tagged_digest};
use crate::route::{self, Failure, Wire};
use crate::seed::{Intent, SOURCE_KIND, commit, rejection, worded};
use crate::{AVAILABLE, GatewayConfig, MEMORY_SOURCE, word};

/// The domain tag of the digest an erase's operation key is taken from.
const ERASE_TAG: &[u8] = b"eidnara.erase.v1";

/// The producer of an erase, and the principal of its Bind.
const PRODUCER: &str = "eidnara-host";

/// The audit cause of an erase, and the host session and the request id of its Bind.
const CAUSE: &str = "workspace_erase_record";

/// One erase, as an operator orders it. It has no `Debug`, since no log line may hold its values.
pub struct RecordErase {
    pub workspace: String,
    /// A directory of an existing project, which alone then names the project.
    pub directory: Option<String>,
    /// The object id of any revision of the memory.
    pub key: String,
    /// Who ordered the erase; the daemon stores it.
    pub operator: String,
}

impl RecordErase {
    /// Sends the erase over a route of its own and returns the member `erase` of the daemon's answer, which says
    /// `done` or `pending` of an applied erase. The error is the operator's line for every other end: it says whether
    /// this call wrote nothing or its outcome is unknown, and settles nothing of an earlier call's. None of the erase's
    /// values is put into it; a reason of the daemon's stands in it only where it is a word. The same erase is the same
    /// request on each call, so the daemon applies it once and answers anew. The connection is as a [`seed`](crate::seed)
    /// call's: a busy connect is tried again, and the return starts the connection's end.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Value, String> {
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
        let daemon = Wire::new(config.connection_file());
        let (route, _) = route::open(&daemon, config, &identity)
            .await
            .map_err(|(refusal, _cause)| refused(&refusal))?;
        let operation = json!({
            "op": "erase_decision",
            "object_id": self.key,
            "operator_id": self.operator,
        });
        let intent = Intent {
            producer: PRODUCER,
            operation_key: &self.operation_key(),
            actor: "operator",
            cause: CAUSE,
        };
        let answer = commit(&route, &intent, SOURCE_KIND, operation).await;
        route.close().await;
        applied(answer)
    }

    fn operation_key(&self) -> String {
        let digest = tagged_digest(ERASE_TAG, &[&self.key, &self.operator]);
        format!("erase-{digest}")
    }
}

fn refused_with(word: &str) -> String {
    format!("erase refused with {word}; nothing was written")
}

/// The member `erase` of an answer that applied the erase, or the operator's line. The daemon decides `invalid` and
/// `conflict` before it writes; an `unavailable` answer can stand behind a commit, and so can an answer of any other
/// form, so each of those leaves the outcome unknown.
fn applied(answer: Result<Value, Failure>) -> Result<Value, String> {
    let unknown = |kind: &str, reason: &str| {
        let reason = worded(reason);
        format!(
            "erase outcome unknown ({kind}: {reason}); the erase may be applied, so run the same command again"
        )
    };
    let mut answer = answer.map_err(|failure| match failure {
        Failure::NoEffect(code) if code == "host.invalid_params" => {
            "erase rejected (host.invalid_params); nothing was written; a daemon older than this command answers so"
                .to_owned()
        }
        Failure::NoEffect(code) => refused_with(&worded(&code)),
        Failure::Unknown(code) => unknown(&worded(&code), ""),
    })?;
    if let Some((kind, reason)) = rejection(&answer) {
        return Err(if (kind, reason) == ("invalid", "not_found") {
            "no memory of that workspace or project has that key; nothing was written".to_owned()
        } else {
            let reason = worded(reason);
            format!("erase rejected ({kind}: {reason}); nothing was written")
        });
    }
    let state = &answer["state"];
    match (state["kind"].as_str(), answer["erase"]["state"].as_str()) {
        (Some(AVAILABLE), Some("done" | "pending")) => Ok(answer["erase"].take()),
        (Some(kind @ ("unavailable" | "invalid" | "conflict")), _) => {
            Err(unknown(kind, state["reason"].as_str().unwrap_or_default()))
        }
        _ => Err(unknown("unrecognized_answer", "")),
    }
}
