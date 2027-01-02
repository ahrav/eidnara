//! The answer to `host.projects`, and the request and the answer of `host.project.export_page`
//! (`docs/host-wire-protocol.md` Sections 7.24 and 7.26).

use std::collections::BTreeMap;

use serde_json::json;

use crate::control::{OP_HOST_PROJECT_EXPORT_PAGE, OP_HOST_PROJECTS};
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

/// What `host.project.export_page` asks for.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ProjectPage {
    /// The digest of the project's root, as [`StoredProject::digest`] gives it.
    pub project: String,
    /// The object id of the row behind which the page begins and the `snapshot` of the answer that held it, or two
    /// empty strings for the first page.
    pub after: String,
    pub snapshot: String,
}

/// `answer` is the JSON object of the handler. With none the answer says that the store is unavailable.
pub(crate) fn page_json(answer: Option<Vec<u8>>) -> Vec<u8> {
    let unavailable = || {
        let state = json!({"kind": "unavailable", "reason": "store_unavailable"});
        json!({ "state": state }).to_string().into_bytes()
    };
    let answer = answer.unwrap_or_else(unavailable);
    let head = format!("{{\"op\":\"{OP_HOST_PROJECT_EXPORT_PAGE}\",\"answer\":");
    [head.as_bytes(), &answer, b"}"].concat()
}
