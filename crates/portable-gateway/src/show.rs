//! The count of one workspace's memories for an operator: one `kernel.project.show` for the workspace or the existing
//! project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the method in
//! Section 7.19.

use serde::Serialize;
use serde_json::Value;

use crate::delete::{not_opened, operator_bind};
use crate::identity::Identity;
use crate::route::{self, Failure, Wire};
use crate::seed::worded;
use crate::{AVAILABLE, GatewayConfig, word};
use portable_contract::Refusal;

/// The host session and the request id of the read's Bind.
const ACT: &str = "workspace_show";

/// One read of what a workspace holds. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceShow {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// A directory of an existing project, which alone then names the project. One below a checkout's root names the
    /// project at that root, as in a Bind: the read takes nothing, so none is refused for it as a delete's is.
    pub directory: Option<String>,
}

/// What a workspace holds, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Shown {
    memories: u64,
    /// The wire's `kept_for_one_principal`, under the operator's word.
    kept_for_one_person: u64,
    /// `open` for every count of this build, zeros among them; it does not say that the workspace exists.
    state: &'static str,
    /// The root that the directory resolved to, where one was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<String>,
}

impl WorkspaceShow {
    /// Sends the read over a route of its own. The error is the word of a refusal, of a daemon that was not reached or of an
    /// answer without the two numbers. A fixed word stands as it is, also where the workspace's id is spelled like it;
    /// the daemon is sent the id in digests alone and cannot repeat it. No word holds a path. The connection is as a
    /// [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Shown, String> {
        let bind = operator_bind(ACT, &self.workspace, self.directory.as_deref());
        let identity = Identity::of(&bind).map_err(|_| word(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = (route::open(&daemon, config, &identity).await)
            .map_err(|failed| not_opened(&failed))?;
        let answer = route.request(&route.body("kernel.project.show")).await;
        route.close().await;
        let [memories, kept_for_one_person] = counted(answer).map_err(|reason| worded(&reason))?;
        Ok(Shown {
            memories,
            kept_for_one_person,
            state: "open",
            root: (self.directory.is_some()).then(|| root.to_string_lossy().into_owned()),
        })
    }
}

/// The two numbers of an `available` answer, or why there are none.
fn counted(answer: Result<Value, Failure>) -> Result<[u64; 2], String> {
    let answer = answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| code)?;
    let state = &answer["state"];
    let number = |member: &str| answer[member].as_u64();
    match (number("memories"), number("kept_for_one_principal")) {
        (Some(memories), Some(kept)) if state["kind"] == AVAILABLE => Ok([memories, kept]),
        _ => Err(state["reason"]
            .as_str()
            .unwrap_or("unrecognized_answer")
            .to_owned()),
    }
}
