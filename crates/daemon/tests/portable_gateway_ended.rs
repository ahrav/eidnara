//! What a peer that held its rings past the daemon's release grace costs the daemon once it has let go.
//!
//! The daemon has a fixed number of connections to give. It moves the charge of a connection whose peer still holds its
//! rings two seconds behind the connection's end to a quarantined bucket that counts against them. Each test makes such
//! peers against the fixture daemon, ends them, and counts how many gateways then bind beside the test's own
//! connection: as many as the daemon has connections left, so that one connection lost is one gateway refused.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::process::ExitStatusExt as _;
use std::time::{Duration, Instant};

use host_runtime::{Client, TargetKind};
use rustix::process::Signal;
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, wait_for_store};
use support::gateway_process::{GatewayProcess, bind, gateway_command};
use support::stopped_peer::{StoppedPeer, ask_and_stop, fill_workspaces};

const WORKSPACE: &str = "ws-ended";

/// How long the daemon has to give an ended peer's connection back.
const RELEASE: Duration = Duration::from_secs(10);

/// The member `name` of the charges `host.status` reads in `bucket`.
async fn charged(client: &Client, bucket: &str, name: &str) -> u64 {
    let status = client.host_status().await.expect("host.status");
    status.shared_memory["accounting"][bucket][name]
        .as_u64()
        .expect("host.status counts charges")
}

/// The connections whose charge the daemon holds quarantined.
async fn quarantined(client: &Client) -> u64 {
    charged(client, "quarantined", "client_instances").await
}

/// Waits until the test's own connection alone is charged as active, and fails with `end` past `bound`. A connection's
/// worker charge refunds last, behind its peer's release or the grace's end.
async fn await_release(client: &Client, bound: Duration, end: &str) {
    let deadline = Instant::now() + bound;
    loop {
        let instances = charged(client, "active", "client_instances").await;
        let workers = charged(client, "active", "workers").await;
        if (instances, workers) == (1, 1) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the daemon holds {instances} connections and {workers} workers {bound:?} behind {end}"
        );
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}

/// How many gateways fill the daemon's connections beside the test's own.
fn gateways_at_the_bound() -> usize {
    host_runtime::HostLimits::default().max_connections - 1
}

/// The Bind of the gateway `index`, for two workspaces in turn: one workspace has half of the connections at most.
fn bind_of(index: usize) -> Value {
    bind("b", &format!("{WORKSPACE}-{}", index % 2))
}

/// How many of those gateways, held open together, bind.
async fn bind_all(fixture: &FixtureProcess, client: &Client) -> usize {
    let mut gateways = Vec::new();
    let mut bound = 0;
    for index in 0..gateways_at_the_bound() {
        let mut process = GatewayProcess::start(fixture.root(), &[]);
        let answer = process.exchange(&bind_of(index));
        bound += usize::from(answer["handle"].is_string() && answer["refusal"].is_null());
        gateways.push(process);
    }
    for process in gateways {
        assert_eq!(process.finish().0, 0);
    }
    await_release(client, RELEASE, "the gateways' clean ends").await;
    bound
}

/// Fails unless every one of those gateways binds behind `peers`, with what `host.status` then reads.
async fn assert_all_bind(fixture: &FixtureProcess, client: &Client, peers: &str) {
    let all = gateways_at_the_bound();
    let left = bind_all(fixture, client).await;
    let status = client.host_status().await.expect("host.status");
    assert_eq!(
        left,
        all,
        "behind {peers}, the daemon binds {left} of {all} gateways; its status holds {} as quarantined and reads {}",
        status.shared_memory["accounting"]["quarantined"]["client_instances"],
        status.shared_memory["state"]
    );
}

/// A fixture daemon whose stores are open, and the test's own connection to it.
async fn ready_daemon() -> (FixtureProcess, Client) {
    let fixture = FixtureProcess::start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
        .await;
    wait_for_store(&client, route, "readiness").await;
    client.close_route(route).await.expect("route closes");
    (fixture, client)
}

/// Gateways that stand still inside their connect and then end cost the daemon none of its connections. As many as it
/// has places beside the test's own connection are held between the grant of their rings and their activation until it
/// has quarantined all of them, and one more Bind is then refused as busy: the daemon is full when they end. They end by
/// a kill, or, where `resumed`, they go on, read their Bind's answer, and end at the end of their input. A wrong daemon
/// this rejects: one that keeps a quarantined connection's charge once its peer has ended, so that fewer gateways bind
/// behind them than before.
async fn stalled_gateways_cost_no_connection(resumed: bool) {
    let (fixture, client) = ready_daemon().await;
    assert_all_bind(&fixture, &client, "no peer").await;

    let gate = fixture.root().join("activation-gate");
    let owner_only = rustix::fs::Mode::from_raw_mode(0o600);
    rustix::fs::mkfifoat(rustix::fs::CWD, &gate, owner_only).expect("mkfifo");
    let all = gateways_at_the_bound();
    let mut stalled = Vec::new();
    for index in 0..all {
        let mut command = gateway_command(fixture.root(), &[]);
        command.env("EIDNARA_ACTIVATION_GATE", &gate);
        let mut process = GatewayProcess::spawn(command);
        process.send(bind_of(index).to_string().as_bytes());
        stalled.push(process);
    }
    // The start of them all, the handshake's two seconds, and the two of the release grace.
    let deadline = Instant::now() + Duration::from_secs(40);
    while quarantined(&client).await < all as u64 {
        assert!(
            Instant::now() < deadline,
            "the daemon quarantines {} of {all} gateways held ahead of their activation",
            quarantined(&client).await
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let mut further = GatewayProcess::start(fixture.root(), &[]);
    let refused = further.exchange(&bind_of(all));
    assert_eq!(
        refused["refusal"], "daemon_busy",
        "a daemon with {all} quarantined connections beside the test's own has no place: {refused}"
    );
    assert_eq!(further.finish().0, 0);

    let ended = if resumed {
        // Each of them waits in its open of the gate, which a writer's open ends.
        drop(std::fs::File::options().write(true).open(&gate));
        for process in stalled {
            let _ = process.answer();
            assert_eq!(process.finish().0, 0);
        }
        "the gateways that stalled in their connect, went on and ended"
    } else {
        drop(stalled);
        "the gateways that stalled in their connect and were killed"
    };
    await_release(&client, RELEASE, ended).await;
    assert_all_bind(&fixture, &client, ended).await;
    client.close().await.expect("the client closes");
    fixture.shutdown();
}

#[tokio::test]
async fn a_gateway_that_stalled_in_its_connect_and_ended_costs_the_daemon_no_connection() {
    stalled_gateways_cost_no_connection(false).await;
}

#[tokio::test]
async fn a_gateway_that_stalled_in_its_connect_and_was_resumed_costs_the_daemon_no_connection() {
    stalled_gateways_cost_no_connection(true).await;
}

/// Servers of the tool mode that `SIGTERM` ended, which a harness sends and for which the mode has no handler, cost the
/// daemon none of its connections. As many as it has places beside the test's own connection are bound together, so the
/// launch of one more is refused as busy: it writes nothing on standard output and ends with status 3. A server whose
/// connection stayed charged behind the signal would leave fewer places than before.
#[tokio::test]
async fn tool_servers_that_a_signal_ended_cost_the_daemon_no_connection() {
    let (fixture, client) = ready_daemon().await;
    let launch = |index| bind_of(index)["bind"].to_string();
    let ping = json!({"jsonrpc": "2.0", "id": 1, "method": "ping"});
    let mut servers = Vec::new();
    for index in 0..gateways_at_the_bound() {
        let mut server = GatewayProcess::start(fixture.root(), &["--tools", &launch(index)]);
        let pong = json!({"jsonrpc": "2.0", "id": 1, "result": {}});
        assert_eq!(server.exchange(&ping), pong, "the server bound");
        servers.push(server);
    }
    let further = launch(gateways_at_the_bound());
    let further = GatewayProcess::start(fixture.root(), &["--tools", &further]);
    let (status, written, log) = further.finish();
    assert_eq!((status, written), (3, Vec::new()), "{log}");
    assert!(log.contains(r#""outcome":"daemon_busy""#), "{log}");

    for server in &mut servers {
        server.signal(Signal::TERM);
        let status = server.wait_for_exit("the server outlived the signal");
        assert_eq!(status.signal(), Some(Signal::TERM.as_raw()));
    }
    let ended = "the tool servers that a signal ended";
    await_release(&client, RELEASE, ended).await;
    assert_all_bind(&fixture, &client, ended).await;
    client.close().await.expect("the client closes");
    fixture.shutdown();
}

/// The child process of the test below; see [`ask_and_stop`].
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "the child process of a_reader_the_host_retired_costs_the_daemon_no_connection_once_it_has_ended"]
async fn stopped_reader() {
    ask_and_stop().await;
}

/// A reader that the host retired while it stood stopped with more answers owed than its ring takes, and that then
/// ended, costs the daemon none of its connections. The wrong daemon is the one of the tests above; this peer's
/// charge is quarantined in every run before it ends.
#[tokio::test]
async fn a_reader_the_host_retired_costs_the_daemon_no_connection_once_it_has_ended() {
    let (fixture, client) = ready_daemon().await;
    fill_workspaces(&client).await;
    assert_all_bind(&fixture, &client, "no peer").await;

    let reader = StoppedPeer::start("stopped_reader", &fixture.connection_file()).await;
    // The host retires a reader behind which nobody waits at its frame deadline of 30 s.
    await_release(&client, Duration::from_secs(60), "a stopped reader").await;
    let deadline = Instant::now() + RELEASE;
    while quarantined(&client).await != 1 {
        assert!(
            Instant::now() < deadline,
            "the stopped reader's charge is quarantined"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(reader);
    assert_all_bind(
        &fixture,
        &client,
        "a stopped reader that the host retired and that was then killed",
    )
    .await;
    client.close().await.expect("the client closes");
    fixture.shutdown();
}

/// The files that the daemon has open, counted with eight more connections than before, grow by no more than it counts
/// for each when it asks what its limit has to be, and the rest of it stays inside the room that it leaves for that.
#[tokio::test]
async fn a_connection_takes_no_more_files_than_the_daemon_counts_for_it() {
    const CONNECTIONS: u64 = 8;
    let (fixture, client) = ready_daemon().await;
    let descriptors = format!("/proc/{}/fd", fixture.pid());
    let open = || {
        let entries = std::fs::read_dir(&descriptors).expect("the daemon's descriptors");
        u64::try_from(entries.count()).expect("a count")
    };
    let before = open();
    let mut clients = Vec::new();
    for _ in 0..CONNECTIONS {
        let client = Client::connect(&fixture.connection_file()).await;
        clients.push(client.expect("a connection"));
    }
    let taken = open().saturating_sub(before);
    let counted = CONNECTIONS * host_runtime::OpenFiles::PER_CONNECTION;
    assert!(
        (CONNECTIONS * 6..=counted).contains(&taken),
        "{CONNECTIONS} connections take {taken} files, and the daemon counts {counted}"
    );
    assert!(
        before <= host_runtime::OpenFiles::BESIDE_CONNECTIONS,
        "the daemon with one connection has {before} files open"
    );
    clients.push(client);
    for client in clients {
        client.close().await.expect("the client closes");
    }
    fixture.shutdown();
}
