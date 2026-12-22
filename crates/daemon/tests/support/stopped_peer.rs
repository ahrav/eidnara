//! A client of a daemon that asks for more answers than its connection holds and is then stopped with them unread
//! (a job-control stop), and the workspaces it reads: one larger than two pages of `kernel.read`, and one of a
//! single small record.
//!
//! The peer is a child process of the test binary that uses it: the binary holds an ignored test that calls
//! [`ask_and_stop`], and [`StoppedPeer::start`] runs that test with [`PEER_CONNECTION_FILE`] set.

use std::io::BufRead as _;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// The workspace whose memory is larger than two pages of `kernel.read`.
pub const LARGE: &str = "ws-large";

/// The workspace of one small record.
pub const SMALL: &str = "ws-small";

/// The rows of the large workspace, each of one 480 KiB text: 17 of them pass a page's 8 MiB.
const LARGE_ROWS: usize = 40;

/// The first pages the peer asks for at once before it stops: 16 answers of about 8 MiB each.
const PEER_REQUESTS: usize = 16;

/// The variable that makes [`ask_and_stop`] act, with the daemon's connection file.
pub const PEER_CONNECTION_FILE: &str = "EIDNARA_TEST_STOPPED_PEER_CONNECTION_FILE";

/// A route a plugin opens on the workspace's root, with harness `opencode`.
pub async fn plugin_route(client: &Client, workspace: &str, session: &str) -> ClientRoute {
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

/// Fills [`LARGE`] past two pages and gives [`SMALL`] its one record, `mem-small`, through `client`.
pub async fn fill_workspaces(client: &Client) {
    let large = plugin_route(client, LARGE, "writer").await;
    let filler = "z".repeat(480 * 1024);
    for index in 0..LARGE_ROWS {
        let (name, summary) = (format!("large-{index}"), format!("{index:04} {filler}"));
        put(client, large, LARGE, &name, &summary).await;
    }
    let small = plugin_route(client, SMALL, "writer").await;
    put(
        client,
        small,
        SMALL,
        "small",
        "deploy only after the smoke test",
    )
    .await;
}

/// The child process's work: a plugin's client that asks for [`PEER_REQUESTS`] first pages of [`LARGE`] at once,
/// prints a line, and stops its own process before it has read their answers. Without [`PEER_CONNECTION_FILE`] it
/// does nothing.
pub async fn ask_and_stop() {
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

/// The stopped peer process. Dropping it resumes the process, kills it and reaps it, on every path out of a test.
pub struct StoppedPeer {
    child: Child,
}

impl StoppedPeer {
    /// The peer process's id, for a test that checks the process is gone once the peer is dropped.
    pub fn id(&self) -> u32 {
        self.child.id()
    }

    /// Runs the ignored test `child_test` of this test binary, which calls [`ask_and_stop`], against the daemon
    /// that publishes `connection_file`, and returns once the peer has asked for its pages.
    pub async fn start(child_test: &str, connection_file: &std::path::Path) -> Self {
        let child = Command::new(std::env::current_exe().expect("this test binary"))
            .args(["--exact", child_test, "--ignored", "--nocapture"])
            .env(PEER_CONNECTION_FILE, connection_file)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("the peer starts");
        let mut peer = Self { child };
        let output = peer.child.stdout.take().expect("the peer's output");
        let asked = tokio::task::spawn_blocking(move || {
            std::io::BufReader::new(output)
                .lines()
                .map_while(Result::ok)
                .any(|line| line.contains("the peer asked"))
        });
        assert!(asked.await.unwrap(), "the peer asked for its pages");
        peer
    }
}

impl Drop for StoppedPeer {
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .args(["-CONT", &self.child.id().to_string()])
            .status();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
