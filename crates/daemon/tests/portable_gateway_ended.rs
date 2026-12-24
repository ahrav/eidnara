//! What a peer that held its rings past the daemon's release grace costs the daemon once it has let go.
//!
//! The daemon has five connections to give. It moves the charge of a connection whose peer still holds its rings two
//! seconds behind the connection's end to a quarantined bucket that counts against the five. Each test makes such
//! peers against the fixture daemon, ends them, and counts how many of four gateways then bind beside the test's own
//! connection.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

mod support;

use std::time::{Duration, Instant};

use host_runtime::{Client, TargetKind};
use rustix::process::Signal;
use support::direct_host::{FixtureProcess, wait_for_store};
use support::gateway_process::{GatewayProcess, bind, handle_of};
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

/// How many of four gateways held open together bind: the connections the daemon has to give beside the test's own.
async fn bind_four(fixture: &FixtureProcess, client: &Client) -> usize {
    let mut gateways = Vec::new();
    let mut bound = 0;
    for _ in 0..4 {
        let mut process = GatewayProcess::start(fixture.root(), &[]);
        let answer = process.exchange(&bind("b", WORKSPACE));
        bound += usize::from(answer["handle"].is_string() && answer["refusal"].is_null());
        gateways.push(process);
    }
    for process in gateways {
        assert_eq!(process.finish().0, 0);
    }
    await_release(client, RELEASE, "four clean ends").await;
    bound
}

/// Fails unless all four gateways bind behind `peers`, with what `host.status` then reads.
async fn assert_four_bind(fixture: &FixtureProcess, client: &Client, peers: &str) {
    let left = bind_four(fixture, client).await;
    let status = client.host_status().await.expect("host.status");
    assert_eq!(
        left,
        4,
        "behind {peers}, the daemon binds {left} of four gateways; its status holds {} as quarantined and reads {}",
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

/// A gateway that stands still inside its connect for six seconds and then ends costs the daemon none of its
/// connections. Twelve gateways are stopped at instants spread over the middle of a Bind, from 45 to 70 percent of
/// the longest of ten timed Binds, so that some stand between the daemon's grant of their rings and their activation.
/// They end by a kill, or, where `resumed`, they are resumed, read their Bind's answer, bound or refused, and end at
/// the end of their input. A wrong daemon this rejects: one that keeps a quarantined connection's charge once its
/// peer has ended, so that every Bind answers `daemon_busy` behind the fourth such peer. The stops are made
/// again, each time earlier, where none met that window, until one gateway at least is quarantined.
async fn stalled_gateways_cost_no_connection(resumed: bool) {
    let (fixture, client) = ready_daemon().await;
    let mut bind_took = Duration::ZERO;
    for _ in 0..10 {
        let started = Instant::now();
        let mut process = GatewayProcess::start(fixture.root(), &[]);
        handle_of(&process.exchange(&bind("b", WORKSPACE)), "b");
        bind_took = bind_took.max(started.elapsed());
        assert_eq!(process.finish().0, 0);
        await_release(&client, RELEASE, "a clean end").await;
    }
    assert_four_bind(&fixture, &client, "ten clean ends").await;

    let mut stalled = Vec::new();
    for sweep in 0..5u32 {
        stalled.clear();
        for step in 0..12u32 {
            let mut process = GatewayProcess::start(fixture.root(), &[]);
            process.send(bind("b", WORKSPACE).to_string().as_bytes());
            std::thread::sleep(bind_took * (180 + 9 * step) / (400 + 60 * sweep));
            process.signal(Signal::STOP);
            stalled.push(process);
        }
        // Longer than the handshake's two seconds and the two of the release grace.
        tokio::time::sleep(Duration::from_secs(6)).await;
        if quarantined(&client).await > 0 {
            break;
        }
        assert!(sweep < 4, "no stop of five sweeps met the window");
    }
    let ended = if resumed {
        for process in &mut stalled {
            process.signal(Signal::CONT);
        }
        for process in stalled {
            let _ = process.answer();
            assert_eq!(process.finish().0, 0);
        }
        "twelve gateways that stalled in their connect, were resumed and ended"
    } else {
        drop(stalled);
        "twelve gateways that stalled in their connect and were killed"
    };
    await_release(&client, RELEASE, ended).await;
    assert_four_bind(&fixture, &client, ended).await;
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
    assert_four_bind(&fixture, &client, "no peer").await;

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
    assert_four_bind(
        &fixture,
        &client,
        "a stopped reader that the host retired and that was then killed",
    )
    .await;
    client.close().await.expect("the client closes");
    fixture.shutdown();
}
