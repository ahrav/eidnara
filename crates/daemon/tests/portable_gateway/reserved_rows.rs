//! The rows a route makes for itself, against a caller's row under their ids. A commit's first write for a project
//! makes the project's scope row under `project:` and the digest of its root, and a commit's first write in a domain
//! makes the domain's row under `domain:` and the domain's id. `kernel.commit` refuses a caller's row under an id of
//! the verifier, the named-file recorder and the block-order marks, since such a row would occupy the writer's id
//! for good; these tests hold it to the same for the ids the route itself derives. The caller here is a client on a
//! plugin's route that names its own object id, which the product's plugins and the seeding function never do.

use std::path::Path;

use portable_gateway::{seed, unmapped_root};
use serde_json::{Value, json};

use super::{ALPHA_ROOT, BETA_SCOPE, Daemon, bind_request, insert_decision, put, scope_of, seeded};

/// The daemon's answer to a decision under `object_id`, with `extra` in its spec, committed through a plugin's
/// route of the workspace `ws-alpha`.
async fn written_under(daemon: &Daemon, object_id: &str, extra: Value) -> Value {
    let alpha = Path::new(ALPHA_ROOT);
    let route = daemon.route(alpha, "opencode", "plugin-session").await;
    let operation = insert_decision(object_id, "a caller's row", extra);
    let answer = daemon
        .commit_answer(route, alpha, "plugin-session", object_id, vec![operation])
        .await;
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer
}

/// A workspace's first write stands whatever a route of another workspace committed before it. The control is a
/// third workspace, which no row names and which writes behind the same commit.
#[tokio::test]
async fn a_row_of_another_route_under_a_workspaces_scope_id_does_not_stop_its_first_write() {
    let daemon = Daemon::start().await;
    written_under(&daemon, BETA_SCOPE, json!({})).await;
    let config = daemon.config();
    let memory = put("m", "the first memory of the workspace");
    let control = seed(
        &config,
        &bind_request("s", &[1], "ws-gamma", "p-1"),
        &memory,
    )
    .await;
    assert!(control.is_ok(), "{control:?}");
    let first = seed(&config, &bind_request("s", &[1], "ws-beta", "p-1"), &memory).await;
    assert!(
        first.is_ok(),
        "the workspace writes nothing behind another route's row: {first:?}"
    );
}

/// The answer to a row under a scope's id does not tell a workspace that has written from one that has not.
#[tokio::test]
async fn a_row_under_a_scope_id_answers_alike_for_a_written_and_an_unwritten_workspace() {
    let daemon = Daemon::start().await;
    seeded(
        &daemon,
        "ws-gamma",
        &put("m", "kept by a workspace that has written"),
    )
    .await;
    let written = scope_of(&unmapped_root("ws-gamma"));
    let standing = written_under(&daemon, &written, json!({})).await;
    let unwritten = written_under(&daemon, BETA_SCOPE, json!({})).await;
    assert_eq!(
        standing["state"], unwritten["state"],
        "a written workspace: {standing}; an unwritten one: {unwritten}"
    );
}

/// On a store that holds no memory yet, the first memory of any workspace stands whatever row a route committed
/// under the id of the memory domain's row. The control is the caller's own domain, whose row the commit made.
#[tokio::test]
async fn a_row_of_a_route_under_the_memory_domains_id_does_not_stop_every_memory() {
    let daemon = Daemon::start().await;
    let answer = written_under(&daemon, "domain:memory", json!({"domain_id": "other"})).await;
    let config = daemon.config();
    if answer["state"]["kind"] == "available" {
        let again = written_under(&daemon, "another-row", json!({"domain_id": "other"})).await;
        assert_eq!(again["state"]["kind"], "available", "{again}");
    }
    let memory = put("m", "the first memory of the store");
    let first = seed(&config, &bind_request("s", &[1], "ws-beta", "p-1"), &memory).await;
    assert!(
        first.is_ok(),
        "no workspace writes a memory behind a route's row: {first:?}"
    );
}
