//! The count of one workspace's memories and its state for an operator: one `kernel.project.show` for the workspace or the
//! existing project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the method in
//! Section 7.19 and the state in Section 7.20.

use serde::Serialize;
use serde_json::{Value, json};

use crate::delete::{Archived, archived, bound, not_opened, operator_bind};
use crate::identity::shared_scope;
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
    /// The person whose part is counted too, as [`MemoryOrder::principal`](crate::MemoryOrder::principal) names one.
    pub principal: Option<String>,
}

/// What a workspace holds and its state, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Shown {
    memories: u64,
    /// The wire's `kept_for_one_principal`, under the operator's word.
    kept_for_one_person: u64,
    /// The wire's `principal`, under the operator's word: what is there of the person asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    person: Option<Value>,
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

impl WorkspaceShow {
    /// Sends the read over a route of its own. The error is the word of a refusal, of a daemon that was not reached or of an
    /// answer without the two numbers or the state. A fixed word stands as it is, also where the workspace's id is spelled like it;
    /// the daemon is sent the id in digests alone and cannot repeat it. No word holds a path. The connection is as a
    /// [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Shown, String> {
        let mut bind = operator_bind(ACT, &self.workspace, self.directory.as_deref());
        let identity = bound(&mut bind, self.principal.as_deref());
        let identity = identity.map_err(|_| word(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = (route::open(&daemon, config, &identity).await)
            .map_err(|failed| not_opened(&failed))?;
        let read = counted(&route, self.principal.is_some()).await;
        route.close().await;
        let ((memories, kept_for_one_person, archived), person) =
            read.map_err(|reason| worded(&reason))?;
        let (operator, at) = archived.unzip();
        Ok(Shown {
            memories,
            kept_for_one_person,
            person,
            state: if at.is_some() { "archived" } else { "open" },
            operator,
            at,
            root: (self.directory.is_some()).then(|| root.to_string_lossy().into_owned()),
            project: (self.directory.is_some()).then(|| shared_scope(&root)),
        })
    }
}

/// What [`held`] reads of the count on `route`, and with `own` what is there of the person that the route names.
pub(crate) async fn counted(route: &Route, own: bool) -> Result<(Held, Option<Value>), String> {
    let mut body = route.body("kernel.project.show");
    if own {
        body["own"] = json!(true);
    }
    let answer = route.request(&body).await;
    let count = |name| answer.as_ref().ok()?["principal"][name].as_u64();
    let counts = ["kept", "written_for_all", "waiting"].map(count);
    let held = held(answer)?;
    let person = match counts {
        _ if !own => None,
        [Some(kept), Some(written), Some(waiting)] => {
            Some(json!({"kept": kept, "written_for_all": written, "waiting": waiting}))
        }
        _ => return Err("unrecognized_answer".to_owned()),
    };
    Ok((held, person))
}

type Held = (u64, u64, Option<Archived>);

/// The two numbers of an `available` answer and who archived the workspace when, or why there is no answer.
pub(crate) fn held(answer: Result<Value, Failure>) -> Result<Held, String> {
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
