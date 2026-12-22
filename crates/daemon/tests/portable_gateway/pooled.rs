//! The pooled gateway of the outside seat h72 against the fixture daemon: more bound gateways than the daemon has
//! connections, each served, and what a pooled gateway answers while the daemon has no connection to give.

use std::time::Duration;

use portable_contract::{FindRequest, ReadRequest, Refusal};
use portable_gateway::{Gateway, Pooled, Received, Wire, Written};
use serde_json::{Value, json};

use super::support::direct_host::{Launch, wait_for_store};
use super::support::gateway_process::{self, GatewayProcess, gateway_command};
use super::{Daemon, TargetKind, bind_request, handle_of, put, refusal_of, seeded};

/// A Find of `query` through `gateway`, with a deadline of `deadline_ms` from now, as the answer's JSON.
async fn find(
    gateway: &Gateway<Pooled<Wire>>,
    handle: &str,
    query: &str,
    deadline_ms: u32,
) -> Value {
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms,
        candidates: None,
    };
    serde_json::to_value(gateway.find(&request, Received::now()).await).unwrap()
}

/// The one result of `memory`, which the store serves as inferred since the seed wrote it as the assistant's.
fn result_of(memory: &Written) -> Value {
    json!([{"source": "memory", "key": memory.object_id, "revision": memory.revision, "label": "inferred"}])
}

fn report(outcome: Value) -> Value {
    let mut report = json!({"source": "memory"});
    for (member, value) in outcome.as_object().unwrap() {
        report[member] = value.clone();
    }
    json!([report])
}

/// The daemon admits five connections and the fixture's own client holds one. Eight pooled gateways are bound, each
/// gives its connection back, and the daemon then holds the fixture's connection alone; each gateway's Find and
/// Read are answered from its own workspace, on a connection it takes for them, and behind them the daemon again
/// holds one. A ninth gateway that keeps its connection, as release 1's does, binds beside the eight.
///
/// Planted, each failing this test: a pooled gateway that keeps its connection (the daemon never releases the
/// first gateway's); one that asks for a connection once and no more (a Find right behind another gateway's
/// give-back meets a daemon that has not yet released that connection and answers `unavailable`).
#[tokio::test]
async fn eight_pooled_gateways_are_bound_and_served_on_a_daemon_of_five_connections() {
    let daemon = Daemon::start().await;
    let mut bound = Vec::new();
    for index in 0..8 {
        let workspace = format!("ws-{index}");
        let text = format!("pooled memory number{index}");
        let memory = seeded(&daemon, &workspace, &put("m", &text)).await;
        let mut gateway = Gateway::pooled(daemon.config());
        let request = bind_request("b-1", &[1], &workspace, "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        gateway.idle().await;
        daemon.await_live_connections(1).await;
        bound.push((gateway, handle, memory));
    }
    assert_eq!(daemon.live_connections().await, 1);

    let mut holder = daemon.gateway();
    handle_of(
        &holder
            .bind(&bind_request("b-1", &[1], "ws-holder", "p-1"))
            .await,
    );
    for (index, (gateway, handle, memory)) in bound.iter().enumerate() {
        // Every workspace holds the word `pooled`, so a route under another root answers another memory.
        let answer = find(gateway, handle, "pooled", 5_000).await;
        assert_eq!(answer["results"], result_of(memory), "{index}: {answer}");
        let complete = json!({"outcome": "complete", "freshness": "current"});
        assert_eq!(answer["sources"], report(complete), "{index}: {answer}");
        let request = ReadRequest {
            request_id: "r-1".to_owned(),
            handle: handle.clone(),
            source: "memory".to_owned(),
            key: memory.object_id.clone(),
            revision: memory.revision,
            deadline_ms: 5_000,
        };
        let read = gateway.read(&request, std::time::Instant::now()).await;
        let read = serde_json::to_value(read).unwrap();
        assert_eq!(read["outcome"], "content", "{index}: {read}");
        let summary = format!("pooled memory number{index}");
        assert_eq!(read["content"]["summary"], summary, "{index}: {read}");
        assert_eq!(
            daemon.live_connections().await,
            3,
            "the fixture's, the holder's and this gateway's"
        );
        gateway.idle().await;
        daemon.await_live_connections(2).await;
    }
    holder.close().await;
    for (gateway, ..) in bound {
        gateway.close().await;
    }
}

/// What a pooled gateway's client sees at the daemon's bound. Four gateways that keep their connections hold the
/// daemon's last four. A pooled gateway bound before them, which gave its connection back, answers a Find with
/// `unavailable` once its deadline has passed and stays in service; a Bind of another pooled gateway answers
/// `daemon_busy`, as every Bind does there; and once one holder has closed, the same Find is answered.
///
/// Planted, each failing this test: a pooled gateway that keeps its connection; one that asks for a connection
/// once and answers before its deadline while a connection may still come free.
#[tokio::test]
async fn at_the_daemons_bound_a_pooled_gateway_is_unavailable_until_a_connection_is_free() {
    let daemon = Daemon::start().await;
    let memory = seeded(&daemon, "ws-pooled", &put("m", "pooled memory")).await;
    let mut pooled = Gateway::pooled(daemon.config());
    let handle = handle_of(
        &pooled
            .bind(&bind_request("b-1", &[1], "ws-pooled", "p-1"))
            .await,
    );
    pooled.idle().await;
    daemon.await_live_connections(1).await;
    let mut holders = Vec::new();
    for index in 0..4 {
        let mut holder = daemon.gateway();
        let request = bind_request("b-1", &[1], &format!("ws-holder-{index}"), "p-1");
        handle_of(&holder.bind(&request).await);
        holders.push(holder);
    }

    let started = std::time::Instant::now();
    let answer = find(&pooled, &handle, "pooled", 300).await;
    assert!(
        started.elapsed() >= Duration::from_millis(300),
        "the Find waited for a connection through its deadline"
    );
    assert_eq!(answer["results"], json!([]), "{answer}");
    assert_eq!(
        answer["sources"],
        report(json!({"outcome": "unavailable"})),
        "{answer}"
    );
    let mut further = Gateway::pooled(daemon.config());
    let refused = further
        .bind(&bind_request("b-1", &[1], "ws-further", "p-1"))
        .await;
    assert_eq!(refusal_of(&refused), Refusal::DaemonBusy);

    holders.pop().unwrap().close().await;
    let answer = find(&pooled, &handle, "pooled", 5_000).await;
    assert_eq!(answer["results"], result_of(&memory), "{answer}");
    let complete = json!({"outcome": "complete", "freshness": "current"});
    assert_eq!(answer["sources"], report(complete), "{answer}");
    pooled.close().await;
    for holder in holders {
        holder.close().await;
    }
}

/// A daemon stopped and started again under one data root. A pooled gateway that held no connection across the
/// restart answers its next Find from the daemon started again, under the handle and the scope it was bound with;
/// a gateway that kept its connection, bound to the same workspace, answers `unavailable`, as release 1's does once
/// its daemon is lost.
///
/// Planted and failing this test: a pooled gateway that keeps its connection (its Find answers `unavailable`).
#[tokio::test]
async fn a_pooled_gateway_with_no_connection_is_served_by_its_daemon_started_again() {
    let daemon = Daemon::start().await;
    let memory = seeded(&daemon, "ws-pooled", &put("m", "pooled memory")).await;
    let request = bind_request("b-1", &[1], "ws-pooled", "p-1");
    let mut pooled = Gateway::pooled(daemon.config());
    let handle = handle_of(&pooled.bind(&request).await);
    pooled.idle().await;
    let mut held = daemon.gateway();
    let held_handle = handle_of(&held.bind(&request).await);
    let config = daemon.config();

    let Daemon {
        fixture,
        client,
        scratch,
        _state: state,
    } = daemon;
    client.close().await.expect("client closes");
    fixture.shutdown();
    let fixture = Launch::at(state.path().to_path_buf())
        .config_home(&scratch.path().join("config-home"))
        .start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
        .await;
    wait_for_store(&client, route, "readiness").await;
    assert_eq!(
        config.connection_file(),
        fixture.connection_file(),
        "the daemon started again publishes at the same path"
    );

    let answer = find(&pooled, &handle, "pooled", 5_000).await;
    assert_eq!(answer["results"], result_of(&memory), "{answer}");
    let complete = json!({"outcome": "complete", "freshness": "current"});
    assert_eq!(answer["sources"], report(complete), "{answer}");
    let lost = FindRequest {
        request_id: "f-1".to_owned(),
        handle: held_handle,
        query: "pooled".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 32,
        deadline_ms: 5_000,
        candidates: None,
    };
    let answer = serde_json::to_value(held.find(&lost, Received::now()).await).unwrap();
    assert_eq!(answer["results"], json!([]), "{answer}");
    assert_eq!(
        answer["sources"],
        report(json!({"outcome": "unavailable"})),
        "{answer}"
    );
    pooled.close().await;
    held.close().await;
    client.close().await.expect("client closes");
    drop(fixture);
}

/// The `gateway` subcommand with its idle setting, as processes: six of them, each with `EIDNARA_GATEWAY_IDLE_MS`
/// at 0, are bound at one time on a daemon of five connections whose fixture holds one, and behind their Binds the
/// daemon holds the fixture's connection alone. Each then finds and reads its own workspace's memory over its
/// pipes, and exits 0 at the end of its input. A seventh process with the variable unset keeps its connection, as
/// release 1's gateway does.
///
/// Planted, each failing this test: a binary that does not read the variable (the fifth Bind answers
/// `daemon_busy`); a binary that gives its connection back with the variable unset (the daemon holds one
/// connection where the seventh process keeps a second).
#[tokio::test]
async fn six_gateway_processes_with_the_idle_setting_are_served_on_a_daemon_of_five_connections() {
    let daemon = Daemon::start().await;
    // The seeding helper counts the connections that end around its own, so every seed comes before a gateway.
    let mut seeds = Vec::new();
    for index in 0..6 {
        let workspace = format!("ws-process-{index}");
        let text = format!("pooled process memory number{index}");
        let memory = seeded(&daemon, &workspace, &put("m", &text)).await;
        seeds.push((workspace, text, memory));
    }
    let mut processes = Vec::new();
    for (workspace, text, memory) in seeds {
        let mut command = gateway_command(daemon.fixture.root(), &[]);
        command.env("EIDNARA_GATEWAY_IDLE_MS", "0");
        let mut process = GatewayProcess::spawn(command);
        let bound = process.exchange(&gateway_process::bind("b-1", &workspace));
        let handle = gateway_process::handle_of(&bound, "b-1");
        processes.push((process, handle, memory, text));
    }
    daemon.await_live_connections(1).await;

    let mut keeper = GatewayProcess::start(daemon.fixture.root(), &[]);
    let bound = keeper.exchange(&gateway_process::bind("b-1", "ws-keeper"));
    gateway_process::handle_of(&bound, "b-1");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        daemon.live_connections().await,
        2,
        "the fixture's and the keeper's"
    );

    for (process, handle, memory, text) in &mut processes {
        let found = process.exchange(&gateway_process::find("f-1", handle, "pooled"));
        assert_eq!(found["results"], result_of(memory), "{found}");
        let complete = json!({"outcome": "complete", "freshness": "current"});
        assert_eq!(found["sources"], report(complete), "{found}");
        let read = gateway_process::read("r-1", handle, &memory.object_id, memory.revision);
        let read = process.exchange(&read);
        assert_eq!(read["outcome"], "content", "{read}");
        assert_eq!(read["content"]["summary"], text.as_str(), "{read}");
    }
    for (process, ..) in processes {
        let (status, left, _) = process.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()));
    }
    let (status, left, _) = keeper.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()));
}
