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

/// The deadline of each request of the watch and of the rounds before the peers: above the bound and its margin, within the contract's 5,000 ms. Beside two
/// stopped peers the time allowed passes it, so there the contract's cap is the bound a round meets.
const DEADLINE_MS: u32 = 5_000;

/// A deadline that ends inside the stall, well under the bound.
const SHORT_DEADLINE_MS: u32 = 500;

/// The child process of the tests below; see [`ask_and_stop`].
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "the child process of this file's stopped-peer tests"]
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

/// A Find of the small workspace's one record and a Read of it, each with the deadline: the Find's answer and
/// the Read's outcome word.
async fn asked(gateway: &Gateway, handle: &str, deadline_ms: u32) -> (Value, String) {
    let find = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: "deploy".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 4,
        deadline_ms,
        candidates: None,
    };
    let found = gateway.find(&find, Received::now()).await;
    let read = ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: "mem-small".to_owned(),
        revision: 1,
        deadline_ms,
    };
    let read = serde_json::to_value(gateway.read(&read, Instant::now()).await).unwrap();
    (
        serde_json::to_value(found).unwrap(),
        read["outcome"].as_str().unwrap_or_default().to_owned(),
    )
}

/// The Find's answer while the daemon serves the binding: the one record, with `complete` coverage.
fn served() -> (Value, String) {
    served_telling("none")
}

/// Whether `round` was served beside a stopped peer. Its look for a waiting message can stand in the stall for as long as
/// it may take, which the answer then says.
fn is_served(round: &(Value, String)) -> bool {
    [served(), served_telling("unknown")].contains(round)
}

fn served_telling(waiting: &str) -> (Value, String) {
    let found = json!({
        "request_id": "f-1",
        "results": [{"source": "memory", "key": "mem-small", "revision": 1, "label": "inferred"}],
        "sources": [{"source": "memory", "outcome": "complete", "freshness": "current", "waiting": {"outcome": waiting}}],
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
    i32::try_from(id)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .is_some_and(|id| rustix::process::test_kill_process(id).is_ok())
}

/// A fixture daemon with both workspaces filled, and a gateway bound to the small one and served.
struct BoundGateway {
    fixture: FixtureProcess,
    writer: host_runtime::Client,
    /// Holds the gateways' home directories, `home` and `home-2`.
    scratch: tempfile::TempDir,
    watched: Gateway,
    handle: String,
}

async fn bound_gateway() -> BoundGateway {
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
    let asked_at = Instant::now();
    let mut before = asked(&watched, &handle, DEADLINE_MS).await;
    if before != served() && asked_at.elapsed() >= Duration::from_millis(DEADLINE_MS.into()) {
        // A round that ran out its deadline, as behind a pause of the machine, is asked once more.
        eprintln!("the round before the peer ran out its deadline: {before:?}");
        before = asked(&watched, &handle, DEADLINE_MS).await;
    }
    assert_eq!(before, served(), "before the peer");
    BoundGateway {
        fixture,
        writer,
        scratch,
        watched,
        handle,
    }
}

/// Starts `peers` stopped peers, and returns them with the count of ended connections before them. The count is the
/// same once they stand stopped: the teardown of none has completed as the watch begins. A peer whose writer has
/// retired and whose teardown still runs is not counted yet. The rule retires no writer until its oldest frame has
/// stood for the bound, so a start is taken only where the count is read within half the bound of the peers' stop;
/// the other half is for the age that frame had at the stop, a moment for a peer that read until then. A pause of the
/// machine there can lose one of two peers, or any peer that has yet to be answered; that start is made again.
async fn stopped_peers(
    fixture: &FixtureProcess,
    writer: &host_runtime::Client,
    peers: u32,
) -> (Vec<StoppedPeer>, u64) {
    for start in 1..=3 {
        let before = ended_connections(writer).await;
        let started = StoppedPeer::start_together(
            "a_peer_asks_for_pages_and_stops",
            &fixture.connection_file(),
            peers,
        )
        .await;
        let after = ended_connections(writer).await;
        let stood = started.as_ref().map(|(_, stopping)| stopping.elapsed());
        if let Some((stopped, _)) = started
            && after == before
            && let Some(stood) = stood
            && stood < STALL_BOUND / 2
        {
            eprintln!("start {start} is taken: the count was read {stood:?} behind the stop");
            return (stopped, before);
        }
        eprintln!(
            "start {start} is not taken: stopped for {stood:?} (None where a peer read no answer), ended connections {before}, then {after}"
        );
        // The next start's count begins behind the dropped peers' ends; a peer that never connected adds none.
        let _ = tokio::time::timeout(Duration::from_secs(10), async {
            while ended_connections(writer).await < before + u64::from(peers) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await;
    }
    panic!("in each of three starts a peer was lost, or may have been, before the watch began");
}

/// A gateway bound to a workspace of one small record is asked every quarter second while a peer client of the
/// daemon stays stopped with up to sixteen page answers of another workspace that it never reads, and a second gateway
/// binds beside it. Every Find and Read is served, none takes longer than the stall bound and its margin, and the Bind
/// is bound within the same time. The daemon closes the stopped peer's connection and that one alone.
///
/// A daemon that lets a stopped reader keep the shared budget until its 30 s frame deadline fails here: the
/// requests of those seconds go unserved to their deadline. The Bind is held to its upper bound alone; in one run each
/// on an x86-64 host it took 1.76 s with the stall rule and 29.76 s without it.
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
    let BoundGateway {
        fixture,
        writer,
        scratch,
        watched,
        handle,
    } = bound_gateway().await;
    let (mut stopped, ended_before) = stopped_peers(&fixture, &writer, peers).await;
    let within = STALL_BOUND * peers + MARGIN;
    let begun = Instant::now();
    let mut late = Some(gateway(&fixture, &scratch.path().join("home-2")));
    let mut bind = None;
    let (mut rounds, mut unserved, mut longest) = (0u32, Vec::new(), Duration::ZERO);
    while begun.elapsed() < WATCH {
        let at = Instant::now();
        let round = asked(&watched, &handle, DEADLINE_MS);
        tokio::pin!(round);
        let answers = loop {
            tokio::select! {
                answers = &mut round => break answers,
                // A round unanswered for this long is taken to stand in the stall: the second gateway binds.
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
        if !is_served(&answers) {
            unserved.push((at - begun, answers));
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    // The daemon counts a connection once its teardown is through, so the last one may still be on its way.
    let mut ended = None;
    let _ = tokio::time::timeout(STALL_BOUND, async {
        while ended < Some(u64::from(peers)) {
            tokio::time::sleep(Duration::from_millis(10)).await;
            ended = Some(ended_connections(&writer).await - ended_before);
        }
    })
    .await;
    let (late, bind_took, bound) = bind
        .expect("a round met the stall")
        .await
        .expect("the Bind's task joins");
    // Each stopped peer's process stands to the end of the watch, by its own status; the probe by
    // signal finds it too, which is the control for the probe, and finds none once they are dropped.
    let peer_ids: Vec<u32> = stopped.iter().map(StoppedPeer::id).collect();
    assert!(
        stopped.iter_mut().all(StoppedPeer::stands)
            && peer_ids.iter().all(|id| process_exists(*id)),
        "each stopped peer's process stands to the end of the watch"
    );
    drop(stopped);
    assert!(
        !peer_ids.iter().any(|id| process_exists(*id)),
        "dropping a stopped peer kills its process and reaps it"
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
        Some(u64::from(peers)),
        "the daemon closes each stopped peer's connection, and no gateway's"
    );
    eprintln!("{rounds} rounds, the longest {longest:?}; the Bind took {bind_took:?}");
}

/// Requests whose deadline is shorter than the stall: beside a stopped peer rounds of them go unserved, and rounds
/// asked behind the daemon's count of that peer's end are served on the same binding. A daemon that closes the
/// connection of a request given up while its answer waits on the budget serves this binding no more; four rounds at a
/// time give up many. Where every round was served up to the peer's end, as behind a pause of the machine that aged its
/// answers past the bound, another peer is started.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_binding_whose_requests_expire_inside_the_stall_is_served_behind_it() {
    let BoundGateway {
        fixture,
        writer,
        scratch: _scratch,
        watched,
        handle,
    } = bound_gateway().await;
    let round = || asked(&watched, &handle, SHORT_DEADLINE_MS);
    'start: for _ in 0..3 {
        let (_stopped, before) = stopped_peers(&fixture, &writer, 1).await;
        let begun = Instant::now();
        let mut unserved = 0;
        loop {
            // Read ahead of the rounds, so that they are asked behind the peer's counted end.
            let retired = ended_connections(&writer).await > before;
            let (a, b, c, d) = tokio::join!(round(), round(), round(), round());
            let missed = [a, b, c, d]
                .iter()
                .filter(|round| !is_served(round))
                .count();
            unserved += missed;
            assert!(
                begun.elapsed() < Duration::from_secs(20),
                "no rounds are served behind the peer's retirement; {unserved} went unserved, {missed} of the last four"
            );
            if retired && missed == 0 {
                if unserved == 0 {
                    eprintln!("the peer was retired with every round served; another is started");
                    continue 'start;
                }
                watched.close().await;
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
    panic!("beside each of three stopped peers every round was served");
}
