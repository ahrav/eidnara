//! The portable gateway's Find at its deadline, on the real clock against the fixture daemon: what the Finds that
//! their deadline ended leave behind in the daemon.
//!
//! The contract says of a Find's deadline that work stops at it with exactly one answer, and its client rules
//! that version 1 needs no cancel message because the provider stops its work at the deadline. The gateway does
//! answer at the deadline. The page read it sent is cancelled on the wire, and the daemon's `kernel.read` goes on
//! reading that page on a blocking thread, holding one of the kernel store's two readers, after the request is
//! gone. A caller that sends Finds with a short deadline one after another thus queues page reads faster than the
//! daemon works them off, and every other reader of the daemon waits behind them: the product's own plugins and
//! the gateways of other workspaces.
//!
//! The test fails on that wait. Found by the outside seat `outside-attack-load` (h10) of the portable memory
//! interface campaign, whose load harness and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use portable_contract::{BindBody, BindRequest, FindBody, FindRequest};
use portable_gateway::{Gateway, GatewayConfig, Received, unmapped_root};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use support::direct_host::{FixtureProcess, wait_for_store};

/// The rows of the searched workspace: a quarter of one page of `kernel.read`, written in eight commits.
const ROWS: usize = 2_048;

/// The Finds sent one after another, each with the contract's shortest deadline of 1 ms.
const FINDS: usize = 512;

/// The contract's grace: a client waits this long past a deadline for a provider's answer.
const GRACE: Duration = Duration::from_millis(250);

/// A route a plugin opens at `root`, with harness `opencode`.
async fn plugin_route(client: &Client, root: &Path, session: &str) -> ClientRoute {
    let identity = RouteIdentity {
        project_root: root.to_path_buf(),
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

/// One request through `route` with a limit of a minute, decoded, and the time its answer took.
async fn timed(client: &Client, route: ClientRoute, body: &Value) -> (Value, Duration) {
    let options = RequestOptions {
        timeout: Duration::from_secs(60),
        ..RequestOptions::default()
    };
    let sent = Instant::now();
    let response = client
        .request(route, serde_json::to_vec(body).unwrap(), options)
        .await
        .expect("the daemon answers");
    let took = sent.elapsed();
    let answer: Value = serde_json::from_slice(&response.body).unwrap();
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    (answer, took)
}

/// Writes the memories `from..to` of the workspace at `root` in one commit, as a plugin's memory tool writes.
async fn put(client: &Client, route: ClientRoute, root: &Path, name: &str, from: usize, to: usize) {
    let operations: Vec<Value> = (from..to)
        .map(|index| {
            json!({"op": "insert_decision", "spec": {
                "decision_id": format!("dec-{name}-{index}"),
                "object_id": format!("{name}-{index}"),
                "domain_id": "memory",
                "decision_kind": "DECISION",
                "payload": {"summary": format!("needle {index} {}", "storage kernel window ".repeat(16)), "rationale": ""},
                "source_id": "eidnara_memory",
                "source_revision": 1,
            }})
        })
        .collect();
    let digest = format!(
        "{:x}",
        Sha256::digest(serde_json::to_string(&operations).unwrap().as_bytes())
    );
    let body = json!({
        "method": "kernel.commit",
        "session_id": "plugin-session",
        "project_root": root.to_str().unwrap(),
        "intent": {
            "producer": "plugin",
            "operation_key": format!("{name}-{from}"),
            "request_digest": digest,
            "actor": "agent:opencode",
            "cause": "eidnara_memory",
        },
        "tokens": [],
        "operations": operations,
        "source_kind": "assistant",
    });
    timed(client, route, &body).await;
}

/// 512 Finds with a deadline of 1 ms each answer `unavailable` within the deadline and the contract's grace, and
/// once the last of them has answered, a plugin's read of one row of another workspace is answered within its
/// earlier time and the same grace.
///
/// The wrong daemon this rejects is the one that reads on for a request that is gone: there the read of one row,
/// which took a few milliseconds before the Finds, waits for seconds behind their page reads.
#[tokio::test]
async fn finds_ended_by_their_deadline_leave_no_work_in_the_daemon() {
    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    let readiness = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
        .await;
    wait_for_store(&client, readiness, "readiness").await;

    let searched = unmapped_root("ws-searched");
    let writer = plugin_route(&client, &searched, "plugin-session").await;
    for from in (0..ROWS).step_by(256) {
        put(&client, writer, &searched, "searched", from, from + 256).await;
    }
    let other = unmapped_root("ws-other");
    let reader = plugin_route(&client, &other, "plugin-session").await;
    put(&client, reader, &other, "other", 0, 1).await;
    let one_row = json!({
        "method": "kernel.read",
        "session_id": "plugin-session",
        "project_root": other.to_str().unwrap(),
        "surface": "explicit_search",
        "gated": false,
        "object_ids": ["other-0"],
    });
    let mut before = Duration::ZERO;
    for _ in 0..5 {
        let (read, took) = timed(&client, reader, &one_row).await;
        assert_eq!(read["rows"].as_array().map(Vec::len), Some(1), "{read}");
        before = before.max(took);
    }

    let mut gateway = Gateway::new(GatewayConfig::new(fixture.connection_file()));
    let bound = gateway
        .bind(&BindRequest {
            request_id: "b-1".to_owned(),
            versions: vec![1],
            workspace: "ws-searched".to_owned(),
            principal: "p-1".to_owned(),
            host_session: "s-1".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: None,
            existing_project: false,
        })
        .await;
    let BindBody::Bound { handle, .. } = bound.body else {
        panic!("Bind was refused: {bound:?}");
    };
    let mut slowest = Duration::ZERO;
    for index in 0..FINDS {
        let request = FindRequest {
            request_id: format!("f-{index}"),
            handle: handle.clone(),
            query: "needle".to_owned(),
            sources: vec!["memory".to_owned()],
            limit: 10,
            deadline_ms: 1,
            candidates: None,
        };
        let sent = Instant::now();
        let answer = gateway.find(&request, Received::now()).await;
        slowest = slowest.max(sent.elapsed());
        let FindBody::Found { results, .. } = &answer.body else {
            panic!("Find was refused: {answer:?}");
        };
        assert!(
            results.is_empty(),
            "a page of {ROWS} rows was read within 1 ms"
        );
    }
    assert!(
        slowest <= Duration::from_millis(1) + GRACE,
        "a Find with a deadline of 1 ms answered after {slowest:?}"
    );

    let (read, after) = timed(&client, reader, &one_row).await;
    assert_eq!(read["rows"].as_array().map(Vec::len), Some(1), "{read}");
    gateway.close().await;
    assert!(
        after <= before + GRACE,
        "a plugin's read of one row took {after:?} once {FINDS} Finds with a deadline of 1 ms had answered, and \
         {before:?} at most before them: the daemon was still reading the pages of Finds that had ended"
    );
}
