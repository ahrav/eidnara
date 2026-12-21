//! `connect_at` selects drop points by counting pending polls that end with
//! the cooperative budget spent.

mod support;

use std::path::Path;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientError};
use support::TestHost;
use tokio::task::coop;

const PROBE_BUDGET: Duration = Duration::from_secs(10);
const RETRY_INTERVAL: Duration = Duration::from_millis(20);
/// A connect spawns its writer and its reader task.
const CONNECT_TASKS: usize = 2;
/// Discovery, dial, authentication, ring grant, bridge start and commit each
/// yield at least once ahead of the spawns.
const CONNECT_PHASES: usize = 6;
/// `leave_one_unit` uses this bound to terminate the drain loop even when the
/// budget is unconstrained.
const MAX_BUDGET_DRAIN: usize = 1 << 16;

enum Stop {
    DroppedAhead,
    DroppedBehind,
    Completed {
        result: Result<Client, ClientError>,
        behind: usize,
    },
}

/// Spends all but one unit of the poll's cooperative budget, and fails loudly
/// when the poll starts with none or with an unconstrained budget.
fn leave_one_unit(cx: &mut Context<'_>) {
    for _ in 0..MAX_BUDGET_DRAIN {
        let Poll::Ready(unit) = coop::poll_proceed(cx) else {
            panic!("the poll began with no cooperative budget");
        };
        if !coop::has_budget_remaining() {
            // Dropping the guard before `made_progress` restores the last unit.
            drop(unit);
            assert!(
                coop::has_budget_remaining(),
                "an unspent unit was not restored"
            );
            return;
        }
        unit.made_progress();
    }
    panic!("the cooperative budget did not empty within {MAX_BUDGET_DRAIN} units");
}

/// Polls a connect with one unit of cooperative budget a poll, so a budgeted
/// leaf that completes is followed by a yield at the next. It counts the polls
/// that return `Pending` with the unit spent: toward `behind_stop` if the
/// runtime reports at least `CONNECT_TASKS` live tasks, else toward
/// `ahead_stop`, and drops the connect when a count reaches its stop.
async fn connect_at(path: &Path, ahead_stop: usize, behind_stop: usize) -> Stop {
    let mut connect = std::pin::pin!(Client::connect(path));
    let (mut ahead, mut behind) = (0, 0);
    std::future::poll_fn(|cx| {
        leave_one_unit(cx);
        if let Poll::Ready(result) = connect.as_mut().poll(cx) {
            return Poll::Ready(Stop::Completed { result, behind });
        }
        if coop::has_budget_remaining() {
            return Poll::Pending;
        }
        let alive = tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks();
        let (count, stop, dropped) = if alive >= CONNECT_TASKS {
            (&mut behind, behind_stop, Stop::DroppedBehind)
        } else {
            (&mut ahead, ahead_stop, Stop::DroppedAhead)
        };
        *count += 1;
        if *count < stop {
            Poll::Pending
        } else {
            Poll::Ready(dropped)
        }
    })
    .await
}

async fn probe(path: &Path, stop: &str) -> (Duration, u64) {
    let started = Instant::now();
    let mut refusal = None;
    let deadline = tokio::time::Instant::from_std(started + PROBE_BUDGET);
    let connected = tokio::time::timeout_at(deadline, async {
        loop {
            match Client::connect(path).await {
                Ok(client) => break client,
                Err(error) => refusal = Some(error),
            }
            tokio::time::sleep(RETRY_INTERVAL).await;
        }
    })
    .await;
    let took = started.elapsed();
    let client = match connected {
        Ok(client) if took <= PROBE_BUDGET => client,
        _ => panic!(
            "a connect dropped at {stop} left its connection taken past {PROBE_BUDGET:?}: \
             {refusal:?}"
        ),
    };
    let status = client
        .host_status()
        .await
        .expect("probe reads the host's status");
    let peer_deaths = status.shared_memory["peer_death"]["observed"]
        .as_u64()
        .expect("the host reports its peer deaths");
    client.close().await.expect("probe closes");
    let drained_by = Instant::now() + PROBE_BUDGET;
    let metrics = tokio::runtime::Handle::current().metrics();
    while metrics.num_alive_tasks() > 0 {
        assert!(
            Instant::now() < drained_by,
            "a task of the connect dropped at {stop} outlived its owner"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    (took, peer_deaths)
}

#[test]
fn a_connect_dropped_at_each_suspension_returns_its_connection() {
    let host_runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("host runtime");

    let (mut stops_ahead, mut stops_behind) = (0, 0);
    let mut longest_probe = Duration::ZERO;
    loop {
        // Each run gets a host of its own, so the probe waits on that run's
        // connection alone. One handshake permit, held past the probe's budget
        // by a setup socket a drop left open, holds the probe out.
        let host = host_runtime.block_on(TestHost::start_with(|config| {
            config.limits.max_connections = 1;
            config.limits.max_handshakes = 1;
            config.timing.auth_deadline = 2 * PROBE_BUDGET;
            config.timing.transport_setup_deadline = 2 * PROBE_BUDGET;
        }));
        let path = host.publication_path();
        // The client's runtime stays alive through the probe, so tasks a drop
        // leaves behind can still hold the host's only connection during the
        // probe.
        let client_runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("client runtime");
        let ahead_stop = if stops_behind == 0 {
            stops_ahead + 1
        } else {
            usize::MAX
        };
        let stop = client_runtime.block_on(connect_at(&path, ahead_stop, stops_behind + 1));
        let (name, dropped_behind) = match stop {
            Stop::DroppedAhead => {
                stops_ahead += 1;
                (format!("yield {stops_ahead} ahead of the spawns"), false)
            }
            Stop::DroppedBehind => {
                stops_behind += 1;
                (format!("yield {stops_behind} behind the spawns"), true)
            }
            Stop::Completed { result, behind } => {
                let client = result.expect("an undisturbed connect completes");
                assert_eq!(
                    behind, 2,
                    "an undisturbed connect did not yield at both slot awaits"
                );
                let refused = client_runtime
                    .block_on(Client::connect(&path))
                    .expect_err("the host admitted a second connection while one was held");
                assert_eq!(refused.code(), "setup_failed");
                client_runtime
                    .block_on(client.close())
                    .expect("client closes");
                host_runtime.block_on(host.shutdown_gracefully());
                break;
            }
        };
        let (took, peer_deaths) = client_runtime.block_on(probe(&path, &name));
        longest_probe = longest_probe.max(took);
        if dropped_behind {
            assert_eq!(
                peer_deaths, 0,
                "the connect dropped at {name} closed its setup socket without a goodbye"
            );
        }
        host_runtime.block_on(host.shutdown_gracefully());
    }
    assert_eq!(
        stops_behind, 2,
        "the sweep did not stop at both slot awaits"
    );
    assert!(
        stops_ahead >= CONNECT_PHASES,
        "the sweep stopped at fewer yields ahead of the spawns than the connect's phases"
    );
    eprintln!(
        "{stops_ahead} stops ahead of the spawns, {stops_behind} behind them, \
         longest probe {longest_probe:?}"
    );
}
