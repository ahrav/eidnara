//! Two bound gateways beside a client of the same daemon that is stopped with answers it never reads, on the real
//! clock against the fixture daemon.
//!
//! The contract answers `unavailable` for a request the provider cannot work, and tells a caller to send it again
//! later. It keeps workspaces apart, and names one exception to what a binding can tell of another's records:
//! time. The daemon encodes every answer under one byte budget that all its connections share, the size of one
//! largest frame (64 MiB), and it retires a connection that takes no frame for 30 s. A client that asked for more
//! answers than its own connection holds and is then stopped (a job-control stop, a debugger, a frozen container)
//! keeps that budget for those 30 s: the answer that no longer fits waits at the head of the budget's queue, and
//! every other connection's answer waits behind it, whatever its size. For that time each Find and each Read of
//! every gateway, on any workspace, runs its whole deadline and answers `unavailable`, and so does a plugin's
//! request; the gateway's calls end at their limit with the connection standing, so it stays up.
//!
//! The test fails on the requests that were not served. Found by the outside seat `outside-attack-faults` (h12)
//! of the portable memory interface campaign; its probes and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::io::BufRead as _;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use portable_contract::{BindBody, BindRequest, FindRequest, ReadRequest};
use portable_gateway::{Gateway, GatewayConfig, Received, unmapped_root};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::direct_host::{FixtureProcess, wait_for_store};

/// The workspace whose memory is larger than two pages of `kernel.read`.
const LARGE: &str = "ws-large";

/// The workspace of one small record, which the watched gateway is bound to.
const SMALL: &str = "ws-small";

/// The rows of the large workspace, each of one 480 KiB text: 17 of them pass a page's 8 MiB.
const LARGE_ROWS: usize = 40;

/// The first pages the peer asks for at once before it stops: 16 answers of about 8 MiB each.
const PEER_REQUESTS: usize = 16;

/// The variable that makes [`a_peer_asks_for_pages_and_stops`] act, with the daemon's connection file.
const PEER_CONNECTION_FILE: &str = "EIDNARA_TEST_STOPPED_PEER_CONNECTION_FILE";

/// How long the test asks beside the stopped peer: past the 30 s at which the daemon retires it.
const WATCH: Duration = Duration::from_secs(36);

const DEADLINE_MS: u32 = 2_000;

/// A route a plugin opens on the workspace's root, with harness `opencode`.
async fn plugin_route(client: &Client, workspace: &str, session: &str) -> ClientRoute {
    let identity = RouteIdentity {
        project_root: unmapped_root(workspace),
        harness: "opencode".to_owned(),
        session: session.to_owned(),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
    };
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    client
        .open_route(target, identity)
        .await
        .expect("plugin route opens")
}

fn body(method: &str, workspace: &str, session: &str) -> Value {
    json!({
        "method": method,
        "session_id": session,
        "project_root": unmapped_root(workspace).to_str().unwrap(),
    })
}

/// Writes one memory of `summary` as the memory tool commits it.
async fn put(client: &Client, route: ClientRoute, workspace: &str, name: &str, summary: &str) {
    let operations = json!([{"op": "insert_decision", "spec": {
        "decision_id": format!("dec-{name}"),
        "object_id": format!("mem-{name}"),
        "domain_id": "memory",
        "decision_kind": "DECISION",
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }}]);
    let mut commit = body("kernel.commit", workspace, "writer");
    commit["intent"] = json!({
        "producer": "plugin",
        "operation_key": format!("put-{name}"),
        "request_digest": format!("{:x}", Sha256::digest(operations.to_string().as_bytes())),
        "actor": "agent:test",
        "cause": "eidnara_memory",
    });
    commit["tokens"] = json!([]);
    commit["operations"] = operations;
    commit["source_kind"] = json!("assistant");
    let answer = client
        .request(
            route,
            serde_json::to_vec(&commit).unwrap(),
            RequestOptions::default(),
        )
        .await
        .expect("the commit is answered");
    let answer: Value = serde_json::from_slice(&answer.body).unwrap();
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
}

/// The child process of the test below, which starts this test binary with `--ignored` and
/// [`PEER_CONNECTION_FILE`] set: a plugin's client that asks for [`PEER_REQUESTS`] first pages of the large
/// workspace at once, prints a line, and stops its own process before it has read their answers. Without the
/// variable it does nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "the child process of a_stopped_client_with_unread_answers_leaves_other_bindings_served"]
async fn a_peer_asks_for_pages_and_stops() {
    let Some(connection_file) = std::env::var_os(PEER_CONNECTION_FILE) else {
        return;
    };
    let client = Arc::new(
        Client::connect(&connection_file)
            .await
            .expect("the peer connects"),
    );
    let route = plugin_route(&client, LARGE, "peer").await;
    let mut page = body("kernel.read", LARGE, "peer");
    page["surface"] = json!("explicit_search");
    page["gated"] = json!(false);
    let page = serde_json::to_vec(&page).unwrap();
    for _ in 0..PEER_REQUESTS {
        let (client, page) = (Arc::clone(&client), page.clone());
        tokio::spawn(async move {
            let options = RequestOptions {
                timeout: Duration::from_secs(600),
                ..RequestOptions::default()
            };
            let _ = client.request(route, page, options).await;
        });
    }
    tokio::time::sleep(Duration::from_millis(3)).await;
    println!("the peer asked");
    let stopped = Command::new("kill")
        .args(["-STOP", &std::process::id().to_string()])
        .status()
        .expect("kill runs");
    assert!(stopped.success());
    tokio::time::sleep(Duration::from_secs(600)).await;
}

fn bind_request() -> BindRequest {
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![1],
        workspace: SMALL.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

/// A Find of the small workspace's one record and a Read of it, each with [`DEADLINE_MS`]: the Find's answer and
/// the Read's outcome word.
async fn asked(gateway: &Gateway, handle: &str) -> (Value, String) {
    let find = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: "deploy".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 4,
        deadline_ms: DEADLINE_MS,
        candidates: None,
    };
    let found = gateway.find(&find, Received::now()).await;
    let read = ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: "mem-small".to_owned(),
        revision: 1,
        deadline_ms: DEADLINE_MS,
    };
    let read = serde_json::to_value(gateway.read(&read, Instant::now()).await).unwrap();
    (
        serde_json::to_value(found).unwrap(),
        read["outcome"].as_str().unwrap_or_default().to_owned(),
    )
}

/// The Find's answer while the daemon serves the binding: the one record, with `complete` coverage.
fn served() -> (Value, String) {
    let found = json!({
        "request_id": "f-1",
        "results": [{"source": "memory", "key": "mem-small", "revision": 1, "label": "inferred"}],
        "sources": [{"source": "memory", "outcome": "complete", "freshness": "current"}],
    });
    (found, "content".to_owned())
}

/// A gateway bound to a workspace of one small record is asked every quarter second, for 36 s, while a peer
/// client of the daemon stays stopped with sixteen page answers of another workspace that it never reads. Each
/// Find and Read is served: no workspace's binding depends on whether another client reads its answers.
///
/// A daemon that funds every connection's answers from one shared budget, and lets a stopped reader keep it
/// until a 30 s write deadline, fails here: every request of those 30 s answers `unavailable` at its deadline.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stopped_client_with_unread_answers_leaves_other_bindings_served() {
    let fixture = FixtureProcess::start();
    let writer = fixture.client().await;
    let readiness = fixture
        .open_route(&writer, "context", TargetKind::ToolProvider, "readiness")
        .await;
    wait_for_store(&writer, readiness, "readiness").await;
    let large = plugin_route(&writer, LARGE, "writer").await;
    let filler = "z".repeat(480 * 1024);
    for index in 0..LARGE_ROWS {
        let (name, summary) = (format!("large-{index}"), format!("{index:04} {filler}"));
        put(&writer, large, LARGE, &name, &summary).await;
    }
    let small = plugin_route(&writer, SMALL, "writer").await;
    put(
        &writer,
        small,
        SMALL,
        "small",
        "deploy only after the smoke test",
    )
    .await;

    let scratch = tempfile::tempdir().expect("scratch directory");
    std::fs::create_dir(scratch.path().join("home")).expect("home directory");
    let config = GatewayConfig::new(fixture.connection_file())
        .with_home(Some(scratch.path().join("home")))
        .with_reserved_probe(scratch.path().join("no-reserved-path"));
    let mut gateway = Gateway::new(config);
    let handle = match gateway.bind(&bind_request()).await.body {
        BindBody::Bound { handle, .. } => handle,
        BindBody::Refused { refusal, .. } => panic!("Bind refused with {refusal:?}"),
    };
    assert_eq!(asked(&gateway, &handle).await, served(), "before the peer");

    let mut peer = Command::new(std::env::current_exe().expect("this test binary"))
        .args([
            "--exact",
            "a_peer_asks_for_pages_and_stops",
            "--ignored",
            "--nocapture",
        ])
        .env(PEER_CONNECTION_FILE, fixture.connection_file())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the peer starts");
    let output = peer.stdout.take().expect("the peer's output");
    let asked_line = tokio::task::spawn_blocking(move || {
        std::io::BufReader::new(output)
            .lines()
            .map_while(Result::ok)
            .any(|line| line.contains("the peer asked"))
    });
    assert!(asked_line.await.unwrap(), "the peer asked for its pages");

    let begun = Instant::now();
    let (mut rounds, mut unserved) = (0u32, Vec::new());
    while begun.elapsed() < WATCH {
        let at = begun.elapsed();
        let answers = asked(&gateway, &handle).await;
        rounds += 1;
        if answers != served() {
            unserved.push((at, begun.elapsed(), answers));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let _ = Command::new("kill")
        .args(["-CONT", &peer.id().to_string()])
        .status();
    let _ = peer.kill();
    let _ = peer.wait();
    gateway.close().await;

    let span = unserved
        .first()
        .zip(unserved.last())
        .map(|(first, last)| (first.0, last.1));
    let example = unserved
        .first()
        .map(|(_, _, (found, read))| format!("the Find {found} and the Read {read}"));
    assert!(
        unserved.is_empty(),
        "{} of {rounds} rounds of a Find and a Read were not served, between {span:?} after the peer stopped; \
         the first answered {example:?}",
        unserved.len()
    );
}
