//! What waits of one person in a workspace's capture queues, dropped at an operator's order: the parts that hosts handed
//! in through the contract and the messages that Pi and OpenCode queued, under that person's name, of which no model has
//! made a memory. It is no operation of the contract. The daemon's own `memory.capture.drop` does the work, the method
//! behind a plugin's `drop-waiting`, on routes that name the person, so nothing of another person's and no memory is
//! touched.

use serde::Serialize;
use serde_json::{Value, json};

use crate::delete::{names_another, not_opened, operator_bind, refused_another};
use crate::identity::Identity;
use crate::route::{self, Failure, Route, Wire};
use crate::seed::worded;
use crate::{GatewayConfig, word};
use portable_contract::Refusal;

/// The host session and the request id of the drop's Bind.
const ACT: &str = "workspace_drop_waiting";

/// The harnesses beside the gateway's own whose sessions queue what a person typed. The daemon keeps a queue for each
/// harness, and its drop takes the queue of the route's own.
const PLUGINS: [&str; 2] = ["pi", "opencode"];

/// One drop of what waits under one person's name. It has no `Debug`, since no log line may hold its values.
pub struct WaitingDrop {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// A directory of an existing project, which alone then names the project.
    pub directory: Option<String>,
    /// The person whose waiting parts go, by the name that the host gives in Bind or that the user file sets, in 1 to
    /// 256 bytes with no NUL.
    pub principal: String,
}

/// What a drop found and took, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Dropped {
    /// The parts and messages that waited under the person's name when the command asked, over every harness.
    waited: u64,
    /// Those of them that the drop took; one that a model settled between the count and the drop is not among them.
    dropped: u64,
    state: &'static str,
}

/// Counts what waits in the queue of `route`'s harness and drops what it counted: the two numbers.
async fn drop_on(route: &Route) -> Result<(u64, u64), String> {
    let ask = |preview: bool, through: Option<&Value>| {
        let mut body = route.body("memory.capture.drop");
        body["all"] = json!(false);
        body["preview"] = json!(preview);
        if let Some(through) = through {
            body["through"] = through.clone();
        }
        body
    };
    let said = |answer: Result<Value, Failure>| {
        answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| worded(&code))
    };
    let number = |answer: &Value, state: &str| {
        let count = answer["count"]
            .as_u64()
            .filter(|_| answer["state"] == state);
        count.ok_or_else(|| worded(answer["state"].as_str().unwrap_or("unrecognized_answer")))
    };
    let counted = said(route.request(&ask(true, None)).await)?;
    let waited = number(&counted, "waiting")?;
    if waited == 0 {
        return Ok((0, 0));
    }
    let dropped = said(route.request(&ask(false, counted.get("through"))).await)?;
    Ok((waited, number(&dropped, "dropped")?))
}

impl WaitingDrop {
    /// Counts what waits over routes of its own that name the person, one for each harness, and drops what it counted.
    /// The error is the word of a refusal, of a daemon that was not reached or of an answer that is neither a count nor a
    /// drop; a queue that was dropped ahead of the one that failed stays dropped, and the same command takes the rest.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Dropped, String> {
        let mut bind = operator_bind(ACT, &self.workspace, self.directory.as_deref());
        bind.principal.clone_from(&self.principal);
        let identity = Identity::named(&bind).map_err(|_| word(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = (route::open(&daemon, config, &identity).await)
            .map_err(|failed| not_opened(&failed))?;
        if self.directory.is_some() && names_another(&self.workspace, &root) {
            route.close().await;
            return Err(refused_another("drop", &root));
        }
        let mut done = drop_on(&route).await;
        for harness in PLUGINS {
            let Ok((waited, dropped)) = done else { break };
            done = match route.beside_as(harness, Some(&self.principal)).await {
                Ok(beside) => {
                    (drop_on(&beside).await).map(|(more, taken)| (waited + more, dropped + taken))
                }
                Err(_) => Err(word(&Refusal::DaemonUnreachable)),
            };
        }
        // The end of the first route's client ends every route of the connection.
        route.close().await;
        let (waited, dropped) = done?;
        Ok(Dropped {
            waited,
            dropped,
            state: "done",
        })
    }
}
