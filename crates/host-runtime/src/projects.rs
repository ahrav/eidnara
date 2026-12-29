//! The answer to `host.projects` (`docs/host-wire-protocol.md` Section 7.20).

use std::collections::BTreeMap;

use serde_json::json;

use crate::control::OP_HOST_PROJECTS;
use crate::wire::MAX_CONTROL_BODY_LEN;

#[derive(Clone, Default, serde::Serialize)]
pub struct StoredProject {
    pub digest: String,
    /// `None` where the stores hold no session root of the digest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// `present` or `absent`, beside a `path` alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directory: Option<&'static str>,
    pub memories: i64,
    /// The pending capture sources by their harness.
    pub waiting: BTreeMap<String, i64>,
}

/// The projects of the data root in the order of their digests, and how many are left out behind them.
#[derive(Clone, Default)]
pub struct ProjectList {
    pub projects: Vec<StoredProject>,
    pub more: usize,
}

/// Of `list` the answer holds the first projects whose objects fit the bound of a channel-0 body, and it counts the
/// others in `more`. With no list it says that there is none.
pub(crate) fn response_json(list: Option<ProjectList>) -> Vec<u8> {
    let encoded = |body| serde_json::to_vec(&body).expect("a project list serializes");
    let Some(ProjectList { projects, more }) = list else {
        return encoded(json!({"op": OP_HOST_PROJECTS, "state": "unavailable"}));
    };
    let answer = |held: &[StoredProject]| {
        let more = more + projects.len() - held.len();
        encoded(
            json!({"op": OP_HOST_PROJECTS, "state": "available", "projects": held, "more": more}),
        )
    };
    // With no project held `more` is at its longest. A comma stands ahead of each object but the first.
    let mut room = MAX_CONTROL_BODY_LEN as usize + 1 - answer(&[]).len();
    let fits = |project: &&StoredProject| {
        let object = serde_json::to_vec(project).expect("a project serializes");
        let left = room.checked_sub(object.len() + 1);
        room = left.unwrap_or(0);
        left.is_some()
    };
    let held = projects.iter().take_while(fits).count();
    answer(&projects[..held])
}
