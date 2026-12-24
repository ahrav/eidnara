//! `mirror.pull` on a route of another project. The daemon's rule for a route is that its binding supplies the
//! project, since a crafted request could otherwise read another project's memory. `mirror.pull` takes a domain
//! and a cursor, reads no binding, and answers the change feed of the notes domain for every project of the store.
//! This test holds it to the route's project: a route answers nothing of a note that a session of another project
//! wrote. The caller is a client on a route that names the method, which no code of the product's plugins does.

use std::path::Path;

use serde_json::{Value, json};

use super::{ALPHA_ROOT, Daemon};
use crate::support::direct_host::{request_json, try_request_json};

/// The words of the other project's note, its session and its directory's name.
const KEPT: [&str; 3] = [
    "kept-in-the-other-project",
    "ses-of-the-other-project",
    "checkout-of-the-other-project",
];

/// What a `mirror.pull` of the notes domain on `route` answers, an error among it, as text.
async fn pulled(daemon: &Daemon, root: &Path, harness: &str, session: &str) -> String {
    let route = daemon.route(root, harness, session).await;
    let pull = json!({"method": "mirror.pull", "domain": "notes", "cursor": 0, "limit": 1000});
    let answer = match try_request_json(&daemon.client, route, pull).await {
        Ok(page) => page.to_string(),
        Err(error) => format!("{error:?}"),
    };
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer
}

/// A session of one project writes a note. A plugin's route of another project and a route of the kind a gateway
/// opens, at an unmapped workspace's root, are answered nothing of it. The control is the writing session's own
/// read of its notes, which holds the note.
#[tokio::test]
async fn a_route_pulls_nothing_of_a_note_another_projects_session_wrote() {
    let daemon = Daemon::start().await;
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    let (ours, theirs) = (scratch.join("checkout-ours"), scratch.join(KEPT[2]));
    for checkout in [&ours, &theirs] {
        std::fs::create_dir_all(checkout.join(".git")).unwrap();
    }
    let writer = daemon.route(&theirs, "opencode", KEPT[1]).await;
    let note = |arguments: Value| json!({"name": "eidnara_note", "arguments": arguments});
    let write = note(json!({"action": "write", "content": KEPT[0], "command_id": "c-1"}));
    let written = request_json(&daemon.client, writer, write).await;
    assert_eq!(written["isError"], false, "{written}");
    let own = request_json(&daemon.client, writer, note(json!({"action": "read"}))).await;
    assert!(own.to_string().contains(KEPT[0]), "{own}");

    let routes = [
        (
            "a plugin's route of another project",
            ours.as_path(),
            "opencode",
        ),
        ("a gateway's kind of route", Path::new(ALPHA_ROOT), "cli"),
    ];
    let mut told = Vec::new();
    for (what, root, harness) in routes {
        let answer = pulled(&daemon, root, harness, "ses-ours").await;
        let held: Vec<&str> = KEPT
            .into_iter()
            .filter(|kept| answer.contains(kept))
            .collect();
        if !held.is_empty() {
            told.push(format!("{what} was answered {held:?}"));
        }
    }
    assert!(told.is_empty(), "{told:?}");
}
