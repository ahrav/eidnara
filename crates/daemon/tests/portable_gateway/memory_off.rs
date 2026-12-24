//! A mapped Bind beside the memory switch. The contract maps a workspace to "the memory that the product's explicit
//! memory tools use for a session started in that directory". Where the user's configuration or the project's own
//! sets `memory.enabled` to `false`, those tools use none: the plugins' kernel client answers `disabled` before any
//! call, and the daemon's memory tool answers "memory is disabled for this project". These tests hold the gateway
//! to the same: a Bind that maps such a project finds no record of it and reads none.

use std::path::Path;
use std::time::Instant;

use portable_contract::{FindRequest, ReadRequest};
use portable_gateway::{Gateway, Received};
use serde_json::{Value, json};

use super::{Daemon, handle_of, mapped};
use crate::support::direct_host::request_json;

/// The id and the text of the memory a plugin wrote while memory was on.
const KEPT: &str = "kept-before-the-switch";

/// The daemon's memory tool, as a plugin's session started at `root` reaches it behind a new route.
async fn memory_tool(daemon: &Daemon, root: &Path) -> String {
    let route = daemon.route(root, "opencode", "tool-session").await;
    let call = json!({"name": "eidnara_memory", "arguments": {"action": "get"}});
    let answer = request_json(&daemon.client, route, call).await.to_string();
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    answer
}

/// What a gateway newly bound to the project at `checkout` finds for a word of the kept memory, and what it reads
/// under the memory's key.
async fn served(daemon: &Daemon, request_id: &str, checkout: &Path) -> (Value, Value) {
    let mut gateway: Gateway = daemon.gateway();
    let handle = handle_of(
        &gateway
            .bind(&mapped(request_id, "ws-switch", checkout))
            .await,
    );
    let find = FindRequest {
        request_id: "f".to_owned(),
        handle: handle.clone(),
        query: "plugin".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5_000,
        candidates: None,
    };
    let found = serde_json::to_value(gateway.find(&find, Received::now()).await).unwrap();
    let read = ReadRequest {
        request_id: "r".to_owned(),
        handle,
        source: "memory".to_owned(),
        key: KEPT.to_owned(),
        revision: 1,
        deadline_ms: 5_000,
    };
    let content = serde_json::to_value(gateway.read(&read, Instant::now()).await).unwrap();
    let ended = daemon.ended_connections().await;
    gateway.close().await;
    daemon.await_ended_connections(ended + 1).await;
    (found, content)
}

/// A project a plugin wrote one memory in, served through a mapped Bind before `tier` holds the switch and not
/// after. The first Bind is the control that the memory is there to find, and the memory tool's answer the control
/// that the daemon read the switch for a route at this root.
async fn a_project_that_turns_memory_off_is_served_no_more(
    tier: fn(&Daemon, &Path) -> std::path::PathBuf,
) {
    let daemon = Daemon::start().await;
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    let checkout = scratch.join("checkout");
    std::fs::create_dir_all(checkout.join(".git")).unwrap();
    daemon.plugin_put(&checkout, KEPT).await;

    let (found, content) = served(&daemon, "b-on", &checkout).await;
    assert_eq!(found["results"][0]["key"], KEPT, "{found}");
    assert_eq!(content["outcome"], "content", "{content}");
    assert!(
        memory_tool(&daemon, &checkout)
            .await
            .contains("memory reads are served"),
        "the memory tool serves the project while memory is on"
    );

    let file = tier(&daemon, &checkout);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, r#"{ "memory": { "enabled": false } }"#).unwrap();
    let tool = memory_tool(&daemon, &checkout).await;
    assert!(
        tool.contains("memory is disabled for this project"),
        "{tool}"
    );

    let (found, content) = served(&daemon, "b-off", &checkout).await;
    assert_eq!(
        found["results"],
        json!([]),
        "found with memory off: {found}"
    );
    assert_ne!(
        content["outcome"], "content",
        "read with memory off: {content}"
    );
}

/// The project's own tier, `.eidnara/eidnara.jsonc` under its root, which may turn memory off for the project.
#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_whose_own_config_turns_memory_off() {
    a_project_that_turns_memory_off_is_served_no_more(|_, checkout| {
        checkout.join(".eidnara/eidnara.jsonc")
    })
    .await;
}

/// The user's tier under the configuration home, which turns memory off for every project.
#[tokio::test]
async fn a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_memory_off() {
    a_project_that_turns_memory_off_is_served_no_more(|daemon, _| {
        daemon
            .scratch
            .path()
            .join("config-home/eidnara/eidnara.jsonc")
    })
    .await;
}
