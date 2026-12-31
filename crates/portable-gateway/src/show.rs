//! The count of one workspace's memories and its state for an operator: one `kernel.project.show` for the workspace or the
//! existing project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the method in
//! Section 7.19 and the state in Section 7.20.

use serde::Serialize;
use serde_json::{Value, json};

use crate::delete::{Archived, archived, not_opened, operator_bind};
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
    /// Prototype of the outside seat h458: a position of the store that the operator or a host kept from an earlier
    /// read, as its id, its commit sequence and its chain; the read then says what it is to the store that stands.
    pub kept: Option<(String, i64, String)>,
    /// A position of the workspace's own that was kept, as the store's id, the workspace's count and its chain.
    pub kept_own: Option<(String, i64, String)>,
    /// The principal whose reader's position the read prints as the workspace's own, as a binding of version 2 under
    /// that name is given it on its bound line; with none it is the position of the records that every principal of
    /// the workspace reads.
    pub principal: Option<String>,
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
    /// Prototype of the outside seat h458: the store's position, as its id, its commit sequence and the digest
    /// chained over its commits, and what the kept position is to it where one was given: `continues`, `behind`,
    /// `diverged` or `other_store`. A daemon that answers none prints none.
    #[serde(skip_serializing_if = "Option::is_none")]
    store: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kept: Option<String>,
    /// The workspace's own position: the count of the commits that changed one of its records and the digest chained
    /// over those alone, and what the kept one is to it where one was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    own_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    own_chain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    kept_own: Option<String>,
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
        let identity = match &self.principal {
            Some(principal) => {
                bind.principal.clone_from(principal);
                Identity::named(&bind)
            }
            None => Identity::of(&bind),
        };
        let identity = identity.map_err(|_| word(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = (route::open(&daemon, config, &identity).await)
            .map_err(|failed| not_opened(&failed))?;
        let mut body = route.body("kernel.project.show");
        if let Some((store, seq, chain)) = &self.kept {
            body["kept"] = json!({"store": store, "seq": seq, "chain": chain});
        }
        if let Some((store, count, chain)) = &self.kept_own {
            body["kept_own"] = json!({"store": store, "count": count, "chain": chain});
        }
        let answer = route.request(&body).await;
        route.close().await;
        let text = |answer: &Result<Value, Failure>, pointer: &str| {
            let found = answer.as_ref().ok()?.pointer(pointer)?;
            found.as_str().map(str::to_owned)
        };
        let (store, chain) = (
            text(&answer, "/position/store"),
            text(&answer, "/position/chain"),
        );
        let position =
            (answer.as_ref().ok()).and_then(|answer| answer.pointer("/position/seq")?.as_i64());
        let kept = text(&answer, "/kept");
        let own_count =
            (answer.as_ref().ok()).and_then(|answer| answer.pointer("/own/count")?.as_i64());
        let (own_chain, kept_own) = (text(&answer, "/own/chain"), text(&answer, "/kept_own"));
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
            store,
            position,
            chain,
            kept,
            own_count,
            own_chain,
            kept_own,
        })
    }
}

/// The two numbers of an `available` answer and who archived the workspace when, or why there is no answer.
fn held(answer: Result<Value, Failure>) -> Result<(u64, u64, Option<Archived>), String> {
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
