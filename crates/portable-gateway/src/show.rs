//! The count of one workspace's memories, its state and the orders that changed it, for an operator: one
//! `kernel.project.show` for the workspace or the existing project a Bind names. It is no operation of the contract.
//! `docs/host-wire-protocol.md` states the method in Section 7.19 and the state in Section 7.20.

use std::time::{Duration, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;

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
    /// What the store holds of the operator's orders that changed the workspace, oldest first; absent where it holds none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    orders: Vec<Order>,
    /// How many older orders the line leaves out; absent where it leaves none out.
    #[serde(skip_serializing_if = "Option::is_none")]
    earlier_orders: Option<u64>,
}

/// One order of an operator that changed the workspace: `archive`, `restore`, `erase` or `delete`, the operator as the
/// order gave it, the time in UTC to the second, and for an erase and a delete how many stored texts it replaced there.
#[derive(Serialize)]
struct Order {
    act: String,
    operator: String,
    at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    texts: Option<u64>,
}

/// The wire's `orders` and `earlier_orders` in the line's form: none where the answer has no such member, as that of a
/// workspace that no order changed, and `None` for a member that is not whole.
fn orders(answer: &Value) -> Option<(Vec<Order>, Option<u64>)> {
    let listed = match &answer["orders"] {
        Value::Null => return Some((Vec::new(), None)),
        listed => listed.as_array()?,
    };
    let order = |order: &Value| {
        let at = Duration::from_millis(order["at_ms"].as_u64()?);
        Some(Order {
            act: order["act"].as_str()?.to_owned(),
            operator: order["operator_id"].as_str()?.to_owned(),
            at: host_runtime::utc_time(UNIX_EPOCH + at),
            texts: order["texts"].as_u64(),
        })
    };
    let listed = listed.iter().map(order).collect::<Option<Vec<_>>>()?;
    let earlier = answer["earlier_orders"].as_u64()?;
    Some((listed, (earlier > 0).then_some(earlier)))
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
        let bind = operator_bind(ACT, &self.workspace, self.directory.as_deref());
        let identity = Identity::of(&bind).map_err(|_| word(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = (route::open(&daemon, config, &identity).await)
            .map_err(|failed| not_opened(&failed))?;
        let answer = route.request(&route.body("kernel.project.show")).await;
        route.close().await;
        let (memories, kept_for_one_person, archived, (orders, earlier_orders)) =
            held(answer).map_err(|reason| worded(&reason))?;
        let (operator, at) = archived.unzip();
        Ok(Shown {
            memories,
            kept_for_one_person,
            state: if at.is_some() { "archived" } else { "open" },
            operator,
            at,
            root: (self.directory.is_some()).then(|| root.to_string_lossy().into_owned()),
            orders,
            earlier_orders,
        })
    }
}

/// What an `available` answer holds: the two numbers, who archived the workspace when, and the orders.
type Held = (u64, u64, Option<Archived>, (Vec<Order>, Option<u64>));

/// The two numbers of an `available` answer, who archived the workspace when and the orders that changed it, or why
/// there is no answer.
fn held(answer: Result<Value, Failure>) -> Result<Held, String> {
    let answer = answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| code)?;
    let state = &answer["state"];
    let number = |member: &str| answer[member].as_u64();
    let numbers = (number("memories"), number("kept_for_one_principal"));
    match (numbers, archived(&answer["archive"]), orders(&answer)) {
        ((Some(memories), Some(kept)), Some(archived), Some(orders))
            if state["kind"] == AVAILABLE =>
        {
            Ok((memories, kept, archived, orders))
        }
        _ => Err(state["reason"]
            .as_str()
            .unwrap_or("unrecognized_answer")
            .to_owned()),
    }
}
