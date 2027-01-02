//! The answer to `host.projects` (`docs/host-wire-protocol.md` Section 7.24).

use std::collections::BTreeMap;

use serde_json::json;

use crate::control::OP_HOST_PROJECTS;
use crate::wire::MAX_CONTROL_BODY_LEN;

/// A project of the list. The managed client refuses the whole answer where a digest or a count is of another form.
#[derive(Clone, Default, serde::Serialize)]
pub struct StoredProject {
    /// 64 lowercase hexadecimal digits.
    pub digest: String,
    /// `None` where the stores hold no session root of the digest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// `present` or `absent`, beside a `path` alone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub directory: Option<&'static str>,
    /// The stored memories, never below zero.
    pub memories: i64,
    /// The pending capture sources by their harness.
    pub waiting: BTreeMap<String, i64>,
    /// The archive that stands for the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive: Option<StandingArchive>,
}

/// Who archived a project, as the command gave it, and when, in milliseconds since the Unix epoch.
#[derive(Clone, serde::Serialize)]
pub struct StandingArchive {
    pub operator_id: String,
    pub at_ms: i64,
}

/// The projects of the data root in the order of their digests, and how many are left out behind them.
#[derive(Clone, Default)]
pub struct ProjectList {
    pub projects: Vec<StoredProject>,
    pub more: usize,
}

/// Of `list` the answer holds the first projects whose objects fit the bound of a channel-0 body, and it counts the
/// others in `more`. With no list it says that there is none.
pub(crate) fn response_json(list: Option<ProjectList>) -> String {
    let Some(ProjectList { projects, more }) = list else {
        return json!({"op": OP_HOST_PROJECTS, "state": "unavailable"}).to_string();
    };
    let all = more + projects.len();
    let answer = |held: &[StoredProject]| {
        let more = all - held.len();
        json!({"op": OP_HOST_PROJECTS, "state": "available", "projects": held, "more": more})
            .to_string()
    };
    // The body's bytes but for the digits of `more`, which can lose one with each project held. A comma stands ahead of
    // each object but the first.
    let digits = |more: usize| more.to_string().len();
    let (mut held, mut bytes) = (0, answer(&[]).len() - digits(all) - 1);
    for project in &projects {
        bytes += json!(project).to_string().len() + 1;
        if bytes + digits(all - held - 1) > MAX_CONTROL_BODY_LEN as usize {
            break;
        }
        held += 1;
    }
    answer(&projects[..held])
}
