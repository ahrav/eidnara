//! The count of one workspace's memories and its state for an operator: one `kernel.project.show` for the workspace or the
//! existing project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the method in
//! Section 7.19 and the state in Section 7.20.

use serde::Serialize;
use serde_json::Value;

use crate::delete::{
    Archived, ProjectAtPath, archived, names_another, not_opened, operator_bind, ordered,
    tell_opened,
};
use crate::identity::{Identity, shared_scope};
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
    /// The name of [`MemoryOrder::project`](crate::MemoryOrder::project).
    pub project: Option<String>,
}

/// What a workspace holds and its state, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Shown {
    memories: u64,
    /// The wire's `kept_for_one_principal`, under the operator's word.
    kept_for_one_person: u64,
    /// `open` where no archive stands, zeros among them; it does not say that the workspace exists.
    state: &'static str,
    /// The operator who archived the workspace, as given, and the time in UTC; neither where it is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    operator: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<String>,
    /// The root that the directory resolved to, where one was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<String>,
    /// The name under which `eidnara projects` lists that root's project while the store keeps no path for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    project: Option<String>,
    /// The last delete that took a memory of the workspace's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    deleted: Option<Deleted>,
    /// The file that the daemon reads for the workspace and that turns its memory off.
    #[serde(skip_serializing_if = "Option::is_none")]
    memory_off: Option<String>,
}

/// The operator who deleted a workspace's memory, as given, and the time in UTC.
#[derive(Serialize)]
struct Deleted {
    operator: String,
    at: String,
}

impl WorkspaceShow {
    /// Sends the read over a route of its own, with `opened` called as [`MemoryOrder::send`](crate::MemoryOrder::send)
    /// calls it. The error is the word of a refusal, of a daemon that was not reached or of an answer without the two
    /// numbers or the state, or `another_project` with the root's name where that is not [`Self::project`]. A fixed
    /// word stands as it is, also where the workspace's id is spelled like it; the daemon is sent the id in digests
    /// alone and cannot repeat it. No word holds a path. The connection is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(
        &self,
        config: &GatewayConfig,
        opened: impl FnOnce(&str, Option<ProjectAtPath>),
    ) -> Result<Shown, String> {
        let bind = operator_bind(ACT, &self.workspace, self.directory.as_deref());
        let identity = Identity::of(&bind).map_err(|_| word(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = (route::open(&daemon, config, &identity).await)
            .map_err(|failed| not_opened(&failed))?;
        let project = shared_scope(&root);
        if names_another(self.project.as_deref(), &root) {
            route.close().await;
            return Err(format!(
                "another_project, since the list of projects names that folder's project {project}"
            ));
        }
        tell_opened(
            config,
            &route,
            &self.workspace,
            self.directory.as_deref(),
            opened,
        )
        .await;
        let answer = route.request(&route.body("kernel.project.show")).await;
        route.close().await;
        let told = answer.as_ref().ok();
        let deleted = told.and_then(|answer| ordered(&answer["deleted"]));
        let deleted = deleted.map(|(operator, at)| Deleted { operator, at });
        let memory_off =
            told.and_then(|answer| answer["memory_off_by"].as_str().map(str::to_owned));
        let (memories, kept_for_one_person, archived) =
            held(answer).map_err(|reason| worded(&reason))?;
        let (operator, at) = archived.unzip();
        Ok(Shown {
            memories,
            kept_for_one_person,
            state: if at.is_some() { "archived" } else { "open" },
            operator,
            at,
            root: (self.directory.is_some()).then(|| root.to_string_lossy().into_owned()),
            project: (self.directory.is_some()).then_some(project),
            deleted,
            memory_off,
        })
    }
}

/// The two numbers of an `available` answer and who archived the workspace when, or why there is no answer.
pub(crate) fn held(answer: Result<Value, Failure>) -> Result<(u64, u64, Option<Archived>), String> {
    let answer = answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| code)?;
    let state = &answer["state"];
    let number = |member: &str| answer[member].as_u64();
    let numbers = (number("memories"), number("kept_for_one_principal"));
    match (numbers, archived(&answer["archive"])) {
        ((Some(memories), Some(kept)), Some(archived)) if state["kind"] == AVAILABLE => {
            Ok((memories, kept, archived))
        }
        _ => Err(state["reason"]
            .as_str()
            .unwrap_or("unrecognized_answer")
            .to_owned()),
    }
}
