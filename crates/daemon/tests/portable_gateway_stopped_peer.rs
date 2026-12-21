//! Two bound gateways beside a client of the same daemon that is stopped with answers it never reads, on the real
//! clock against the fixture daemon.
//!
//! The contract answers `unavailable` for a request the provider cannot work, and tells a caller to send it again
//! later. It keeps workspaces apart, and names one exception to what a binding can tell of another's records:
//! time. The daemon encodes every answer under one byte budget that all its connections share, the size of one
//! largest frame (64 MiB). A client that asked for more answers than its own connection holds and is then stopped
//! (a job-control stop, a debugger, a frozen container) holds that budget: the answer that no longer fits waits at
//! the head of the budget's queue, and every other connection's answer waits behind it. The host retires such a
//! client once its oldest unwritten answer has stood for the stall bound (2 s) while another connection's answer
//! waits, so a Find, a Read or a Bind of another binding that meets the stall is served within that bound and one
//! retirement, where the daemon before kept the budget for its 30 s frame deadline.
//!
//! Found by the outside seat `outside-attack-faults` (h12) of the portable memory interface campaign; its probes
//! and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::time::{Duration, Instant};

use portable_contract::{BindBody, BindRequest, FindRequest, ReadRequest};
use portable_gateway::{Gateway, GatewayConfig, Received};
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, wait_for_store};
use support::stopped_peer::{SMALL, StoppedPeer, ask_and_stop, fill_workspaces};

/// The host's stall bound, at its default.
const STALL_BOUND: Duration = Duration::from_secs(2);

/// What a request beside the stall may take past the bound: one retirement, the request's own work on a debug
/// build, and a loaded machine's scheduling.
const MARGIN: Duration = Duration::from_millis(1_500);

/// How long the test asks beside the stopped peer: a few seconds past the bound.
const WATCH: Duration = Duration::from_secs(8);

/// Every request's deadline: above the bound and its margin, within the contract's 5,000 ms. Beside two
/// stopped peers the time allowed passes it, so there the contract's cap is the bound a round meets.
const DEADLINE_MS: u32 = 5_000;

/// The child process of the test below; see [`ask_and_stop`].
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "the child process of a_stopped_client_with_unread_answers_leaves_other_bindings_served"]
async fn a_peer_asks_for_pages_and_stops() {
    ask_and_stop().await;
}

fn bind_request(request_id: &str, host_session: &str) -> BindRequest {
    BindRequest {
        request_id: request_id.to_owned(),
        versions: vec![1],
        workspace: SMALL.to_owned(),
        principal: "p-1".to_owned(),
        host_session: host_session.to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

fn gateway(fixture: &FixtureProcess, home: &std::path::Path) -> Gateway {
    let config = GatewayConfig::new(fixture.connection_file())
        .with_home(Some(home.to_path_buf()))
        .with_reserved_probe(home.join("no-reserved-path"));
    Gateway::new(config)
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

/// The daemon's count of connection generations that ended.
async fn ended_connections(client: &host_runtime::Client) -> u64 {
    let status = client.host_status().await.expect("host status");
    status.shared_memory["reclamation"]["completed"]
        .as_u64()
        .expect("the count of ended connections")
}

/// Whether a process of this id exists, by a probe that sends no signal.
fn process_exists(id: u32) -> bool {
    std::process::Command::new("kill")
        .args(["-0", &id.to_string()])
        .stderr(std::process::Stdio::null())
        .status()
        .expect("kill runs")
        .success()
}

/// A gateway bound to a workspace of one small record is asked every quarter second while a peer client of the
/// daemon stays stopped with sixteen page answers of another workspace that it never reads, and a second gateway
/// binds into the stall. Every Find and Read is served, none takes longer than the stall bound and its margin, and
/// the Bind is bound within the same time. The daemon closes the stopped peer's connection and that one alone.
///
/// A daemon that lets a stopped reader keep the shared budget until its 30 s frame deadline fails here: the
/// requests of those seconds answer `unavailable` at their deadline, and the Bind waits out the 30 s.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stopped_client_with_unread_answers_leaves_other_bindings_served() {
    beside_stopped_peers(1).await;
}

/// The same beside two stopped peers: each holder is retired at the bound of its own frames, so a request waits
/// at most about twice the bound, and the daemon closes both peers' connections and no gateway's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_stopped_clients_leave_other_bindings_served_within_twice_the_bound() {
    beside_stopped_peers(2).await;
}

/// The watch beside `peers` stopped peers; each request is served within `peers` stall bounds and the margin.
async fn beside_stopped_peers(peers: u32) {
    let fixture = FixtureProcess::start();
    let writer = fixture.client().await;
    let readiness = fixture
        .open_route(
            &writer,
            "context",
            host_runtime::TargetKind::ToolProvider,
            "readiness",
        )
        .await;
    wait_for_store(&writer, readiness, "readiness").await;
    fill_workspaces(&writer).await;

    let scratch = tempfile::tempdir().expect("scratch directory");
    for home in ["home", "home-2"] {
        std::fs::create_dir(scratch.path().join(home)).expect("home directory");
    }
    let mut watched = gateway(&fixture, &scratch.path().join("home"));
    let handle = match watched.bind(&bind_request("b-1", "s-1")).await.body {
        BindBody::Bound { handle, .. } => handle,
        BindBody::Refused { refusal, .. } => panic!("Bind refused with {refusal:?}"),
    };
    assert_eq!(asked(&watched, &handle).await, served(), "before the peer");
    let ended_before = ended_connections(&writer).await;

    let mut stopped = Vec::new();
    for _ in 0..peers {
        stopped.push(
            StoppedPeer::start(
                "a_peer_asks_for_pages_and_stops",
                &fixture.connection_file(),
            )
            .await,
        );
    }
    let within = STALL_BOUND * peers + MARGIN;
    let begun = Instant::now();
    let mut late = Some(gateway(&fixture, &scratch.path().join("home-2")));
    let mut bind = None;
    let (mut rounds, mut unserved, mut longest) = (0u32, Vec::new(), Duration::ZERO);
    while begun.elapsed() < WATCH {
        let at = Instant::now();
        let round = asked(&watched, &handle);
        tokio::pin!(round);
        let answers = loop {
            tokio::select! {
                answers = &mut round => break answers,
                // A round unanswered for this long has met the stall: the second gateway binds into it.
                () = tokio::time::sleep(Duration::from_millis(200)), if late.is_some() => {
                    let mut late = late.take().expect("the second gateway");
                    bind = Some(tokio::spawn(async move {
                        let sent = Instant::now();
                        let bound = late.bind(&bind_request("b-2", "s-2")).await.body;
                        (late, sent.elapsed(), bound)
                    }));
                }
            }
        };
        longest = longest.max(at.elapsed());
        rounds += 1;
        if answers != served() {
            unserved.push((at - begun, answers));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let ended = ended_connections(&writer).await - ended_before;
    let (late, bind_took, bound) = bind
        .expect("a round met the stall")
        .await
        .expect("the Bind's task joins");
    // The stopped child is resumed and reaped by its drop: each process stands to the end of the watch, the
    // control that the probe sees a process, and none does once the peers are dropped.
    let peer_ids: Vec<u32> = stopped.iter().map(StoppedPeer::id).collect();
    assert!(
        peer_ids.iter().all(|id| process_exists(*id)),
        "each stopped peer's process stands to the end of the watch"
    );
    drop(stopped);
    assert!(
        !peer_ids.iter().any(|id| process_exists(*id)),
        "dropping a stopped peer resumes its process, kills it and reaps it"
    );
    late.close().await;
    watched.close().await;

    let example = unserved
        .first()
        .map(|(at, (found, read))| format!("at {at:?}, the Find {found} and the Read {read}"));
    assert!(
        unserved.is_empty(),
        "{} of {rounds} rounds of a Find and a Read were not served beside the stopped peer; the first {example:?}",
        unserved.len()
    );
    assert!(
        longest <= within,
        "the longest of {rounds} rounds took {longest:?}, past {peers} bounds of {STALL_BOUND:?} and the margin {MARGIN:?}"
    );
    assert!(
        matches!(bound, BindBody::Bound { .. }),
        "the Bind into the stall is bound: {bound:?}"
    );
    assert!(
        bind_took <= within,
        "the Bind into the stall took {bind_took:?}, past {peers} bounds and the margin"
    );
    assert_eq!(
        ended,
        u64::from(peers),
        "the daemon closes each stopped peer's connection, and no gateway's"
    );
    eprintln!("{rounds} rounds, the longest {longest:?}; the Bind took {bind_took:?}");
}
