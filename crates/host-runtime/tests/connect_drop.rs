//! A connect that its caller drops at any suspension leaves no connection of
//! the daemon taken: after each drop another client connects to a host of one
//! connection within the probe's budget.

#![cfg(unix)]

mod support;

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientError};
use support::TestHost;
use tokio::task::coop;

const PROBE_BUDGET: Duration = Duration::from_secs(10);
/// The interval at which a connect the daemon refused is tried again.
const RETRY_INTERVAL: Duration = Duration::from_millis(20);
/// Five of `peer_released_ring`'s 10 ms looks for a peer's release of its rings.
const RECLAIM_PAUSE: Duration = Duration::from_millis(50);
/// Tokio's cooperative budget per poll of a task, the root of `block_on` among them.
const COOP_BUDGET: usize = 128;
/// A connect spawns its writer and its reader task.
const CONNECT_TASKS: usize = 2;
/// Discovery, dial, authentication, ring grant, bridge start and commit each
/// yield at least once ahead of the spawns.
const CONNECT_PHASES: usize = 6;

enum Stop {
    DroppedAhead,
    DroppedBehind,
    Completed {
        result: Result<Client, ClientError>,
        behind: usize,
    },
}

/// Polls `connect` with one unit of cooperative budget a poll, so a budgeted
/// leaf that completes is followed by a yield at the next. It counts the polls
/// that end with the unit spent and drops `connect` at its `ahead_stop`-th
/// such yield ahead of the writer and reader spawns or, once they have run on
/// the fresh runtime, at its `behind_stop`-th yield behind them. A setup read
/// that finds stale readiness spends a unit of its own, so the count ahead of
/// the spawns can differ between runs by one for each such read, and a stop
/// there can be skipped or repeated; behind them no await waits on I/O.
struct DropAt<F> {
    connect: Option<Pin<Box<F>>>,
    ahead_stop: usize,
    behind_stop: usize,
    ahead: usize,
    behind: usize,
}

/// Spends all but one unit of the poll's cooperative budget, and fails loudly
/// when the budget is not the size the sweep assumes.
fn leave_one_unit(cx: &mut Context<'_>) {
    for _ in 1..COOP_BUDGET {
        let Poll::Ready(unit) = coop::poll_proceed(cx) else {
            panic!("the budget per poll is smaller than {COOP_BUDGET}");
        };
        unit.made_progress();
    }
    // An unspent unit is restored when its guard drops without progress.
    let last = coop::poll_proceed(cx);
    assert!(
        last.is_ready() && !coop::has_budget_remaining(),
        "the budget per poll is not {COOP_BUDGET}"
    );
    drop(last);
    assert!(
        coop::has_budget_remaining(),
        "an unspent unit was not restored"
    );
}

impl<F: Future<Output = Result<Client, ClientError>>> Future for DropAt<F> {
    type Output = Stop;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Stop> {
        leave_one_unit(cx);
        let this = &mut *self;
        let connect = this.connect.as_mut().expect("polled after its stop");
        if let Poll::Ready(result) = connect.as_mut().poll(cx) {
            this.connect = None;
            return Poll::Ready(Stop::Completed {
                result,
                behind: this.behind,
            });
        }
        if coop::has_budget_remaining() {
            return Poll::Pending;
        }
        let alive = tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks();
        let (count, stop, dropped) = if alive >= CONNECT_TASKS {
            (&mut this.behind, this.behind_stop, Stop::DroppedBehind)
        } else {
            (&mut this.ahead, this.ahead_stop, Stop::DroppedAhead)
        };
        *count += 1;
        if *count < stop {
            return Poll::Pending;
        }
        this.connect = None;
        Poll::Ready(dropped)
    }
}

/// Retries a connect to the one-connection host until it succeeds, which it
/// does only once the daemon has the dropped connect's connection back, and
/// then waits for every task of the client's runtime to end.
async fn probe(path: &Path, stop: &str) -> Duration {
    let started = Instant::now();
    loop {
        match Client::connect(path).await {
            Ok(client) => {
                client.close().await.expect("probe closes");
                break;
            }
            Err(_) if started.elapsed() < PROBE_BUDGET => {
                tokio::time::sleep(RETRY_INTERVAL).await;
            }
            Err(error) => panic!(
                "a connect dropped at {stop} left its connection taken past {PROBE_BUDGET:?}: \
                 {error}"
            ),
        }
    }
    let took = started.elapsed();
    let metrics = tokio::runtime::Handle::current().metrics();
    while metrics.num_alive_tasks() > 0 {
        assert!(
            started.elapsed() < PROBE_BUDGET,
            "a task of the connect dropped at {stop} outlived its owner"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    took
}

#[test]
fn a_connect_dropped_at_each_suspension_returns_its_connection() {
    let host_runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("host runtime");
    let host = host_runtime.block_on(TestHost::start_with(|config| {
        config.limits.max_connections = 1
    }));
    let path = host.publication_path();

    // The sweep walks the yields ahead of the spawns until a run reaches them,
    // then the ones behind them until a run completes; counted apart, a run
    // that reaches the spawns sooner cannot skip a slot await.
    let (mut stops_ahead, mut stops_behind) = (0, 0);
    let mut longest_probe = Duration::ZERO;
    // A probe's close returns before the daemon has reclaimed it, so a run
    // that starts at once can be refused after authentication. A refused run
    // that ends in an error took no connection and runs again at the same
    // stop; one dropped between authentication and reading the refusal is not
    // told apart from a granted one.
    let mut refused_until = Instant::now() + PROBE_BUDGET;
    loop {
        // The client's runtime stays alive through the probe, so tasks a drop
        // leaves behind keep running and keep their connection as they would
        // in a caller's process.
        let client_runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("client runtime");
        let stop = client_runtime.block_on(DropAt {
            connect: Some(Box::pin(Client::connect(&path))),
            ahead_stop: if stops_behind == 0 {
                stops_ahead + 1
            } else {
                usize::MAX
            },
            behind_stop: stops_behind + 1,
            ahead: 0,
            behind: 0,
        });
        let name = match stop {
            Stop::DroppedAhead => {
                stops_ahead += 1;
                format!("yield {stops_ahead} ahead of the spawns")
            }
            Stop::DroppedBehind => {
                stops_behind += 1;
                format!("yield {stops_behind} behind the spawns")
            }
            Stop::Completed {
                result: Ok(client),
                behind,
            } => {
                // Both slot awaits follow the spawns, and with one unit a
                // poll each yields.
                assert_eq!(
                    behind, 2,
                    "an undisturbed connect did not yield at both slot awaits"
                );
                client_runtime
                    .block_on(client.close())
                    .expect("client closes");
                break;
            }
            Stop::Completed { result: Err(_), .. } if Instant::now() < refused_until => {
                std::thread::sleep(RETRY_INTERVAL);
                continue;
            }
            Stop::Completed {
                result: Err(error), ..
            } => panic!("a connect run kept failing: {error}"),
        };
        longest_probe = longest_probe.max(client_runtime.block_on(probe(&path, &name)));
        // The pause usually covers the daemon's reclamation of the probe.
        std::thread::sleep(RECLAIM_PAUSE);
        refused_until = Instant::now() + PROBE_BUDGET;
    }
    assert_eq!(
        stops_behind, 2,
        "the sweep did not stop at both slot awaits"
    );
    assert!(
        stops_ahead >= CONNECT_PHASES,
        "the sweep stopped at fewer earlier suspensions than the connect's phases"
    );
    eprintln!(
        "{stops_ahead} stops ahead of the spawns, {stops_behind} behind them, \
         longest probe {longest_probe:?}"
    );
    host_runtime.block_on(host.shutdown_gracefully());
}
