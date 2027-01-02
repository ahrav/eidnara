//! The count of one workspace's memories and its state for an operator: one `kernel.project.show` for the workspace or the
//! existing project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the method in
//! Section 7.19 and the state in Section 7.20.

use std::collections::BTreeSet;

use serde::Serialize;
use serde_json::Value;

use crate::delete::{Archived, archived, close_named, not_opened, open_named, operator_bind};
use crate::identity::{Identity, shared_scope};
use crate::route::{self, Failure, Route, Wire};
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
    /// The persons whose own memories are counted beside the workspace's. The daemon counts a memory that is kept for one
    /// person on a route that names the person alone, so one of any other person is in neither number.
    pub principals: BTreeSet<String>,
}

/// What a workspace holds and its state, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Shown {
    /// The workspace's own and those of the persons that the read names.
    memories: u64,
    /// The wire's `kept_for_one_principal` of each person that the read names, added up, under the operator's word.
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
}

/// The two numbers of a workspace and who archived it when.
type Counted = (u64, u64, Option<Archived>);

/// How often a count that names persons is taken again where the workspace changes under it.
const COUNTS: usize = 4;

impl WorkspaceShow {
    /// Sends the read over a route of its own, and one for each person beside it. The error is the word of a refusal, of a
    /// daemon that was not reached, of an answer without the two numbers or the state, or of a workspace that changed under
    /// each count. A fixed word stands as it is, also where the workspace's id is spelled like it; the daemon is sent the id
    /// in digests alone and cannot repeat it. No word holds a path. The connection is as a [`seed`](crate::seed) call's.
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
        let counted = self.settled(config, &route).await;
        route.close().await;
        let (memories, kept_for_one_person, archived) = counted?;
        let (operator, at) = archived.unzip();
        Ok(Shown {
            memories,
            kept_for_one_person,
            state: if at.is_some() { "archived" } else { "open" },
            operator,
            at,
            root: (self.directory.is_some()).then(|| root.to_string_lossy().into_owned()),
            project: (self.directory.is_some()).then(|| shared_scope(&root)),
        })
    }

    /// The first count that the next one repeats, where the read names a person: the numbers come from several answers, and
    /// those of two times would be of a workspace that never stood so.
    async fn settled(&self, config: &GatewayConfig, route: &Route) -> Result<Counted, String> {
        let mut counted = self.counted(config, route).await?;
        if self.principals.is_empty() {
            return Ok(counted);
        }
        for _ in 0..COUNTS {
            let again = self.counted(config, route).await?;
            if again == counted {
                return Ok(counted);
            }
            counted = again;
        }
        Err("workspace_changed".to_owned())
    }

    /// The two numbers of `route`, which names nobody, with those of each person's own, and who archived the workspace when.
    async fn counted(&self, config: &GatewayConfig, route: &Route) -> Result<Counted, String> {
        let read = async |route: &Route| {
            let answer = route.request(&route.body("kernel.project.show")).await;
            held(answer).map_err(|reason| worded(&reason))
        };
        let (mut memories, mut kept, archived) = read(route).await?;
        let bound = (ACT, &*self.workspace, self.directory.as_deref());
        for name in &self.principals {
            let named = open_named(config, route, bound, [&**name]).await?;
            let answer = read(&named[&**name]).await;
            close_named(config, named).await;
            let (_, own, _) = answer?;
            memories += own;
            kept += own;
        }
        Ok((memories, kept, archived))
    }
}

/// The two numbers of an `available` answer and who archived the workspace when, or why there is no answer.
pub(crate) fn held(answer: Result<Value, Failure>) -> Result<Counted, String> {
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
