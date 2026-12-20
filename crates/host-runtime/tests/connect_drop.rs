//! A connect that its caller drops at any suspension leaves no connection of
//! the daemon taken: after each drop another client connects to a host of one
//! connection within the probe's budget.

#![cfg(unix)]

mod support;

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientError};
use support::TestHost;
use tokio::task::coop;

const PROBE_BUDGET: Duration = Duration::from_secs(10);
/// Tokio's cooperative budget per poll of a task, the root of `block_on` among them.
const COOP_BUDGET: usize = 128;

enum Stop {
    Dropped { behind_spawns: bool },
    Completed(Result<Client, ClientError>),
}

/// Polls `connect` with one unit of cooperative budget a poll, so a budgeted
/// leaf that completes is followed by a yield at the next. It drops `connect`
/// at its `before_stop`-th suspension ahead of the writer and reader spawns,
/// or, once they have run, at its `behind_stop`-th suspension behind them.
struct DropAt<F> {
    connect: Option<Pin<Box<F>>>,
    before_stop: usize,
    behind_stop: usize,
    before: usize,
    behind: usize,
    tasks_before: usize,
}

impl<F: Future<Output = Result<Client, ClientError>>> Future for DropAt<F> {
    type Output = Stop;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Stop> {
        for _ in 1..COOP_BUDGET {
            ready!(coop::poll_proceed(cx)).made_progress();
        }
        assert!(
            coop::has_budget_remaining(),
            "the budget per poll is smaller than {COOP_BUDGET}"
        );
        // An unspent unit is restored when its guard drops without progress.
        let last = ready!(coop::poll_proceed(cx));
        assert!(
            !coop::has_budget_remaining(),
            "the budget per poll is larger than {COOP_BUDGET}"
        );
        drop(last);

        let this = &mut *self;
        let connect = this.connect.as_mut().expect("polled after its stop");
        if let Poll::Ready(result) = connect.as_mut().poll(cx) {
            this.connect = None;
            return Poll::Ready(Stop::Completed(result));
        }
        let alive = tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks();
        let behind_spawns = alive >= this.tasks_before + 2;
        let (count, stop) = if behind_spawns {
            (&mut this.behind, this.behind_stop)
        } else {
            (&mut this.before, this.before_stop)
        };
        *count += 1;
        if *count < stop {
            return Poll::Pending;
        }
        this.connect = None;
        Poll::Ready(Stop::Dropped { behind_spawns })
    }
}

/// Retries a connect to the one-connection host until it succeeds, which it
/// does only once the daemon has the dropped connect's connection back.
async fn probe(path: &Path, stop: &str) -> Duration {
    let started = Instant::now();
    loop {
        match Client::connect(path).await {
            Ok(client) => {
                client.close().await.expect("probe closes");
                return started.elapsed();
            }
            Err(_) if started.elapsed() < PROBE_BUDGET => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(error) => panic!(
                "a connect dropped at {stop} left its connection taken past {PROBE_BUDGET:?}: \
                 {error}"
            ),
        }
    }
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

    // The sweep walks the suspensions ahead of the spawns until a run reaches
    // them, then walks the ones behind them until a run completes.
    let (mut before_stop, mut behind_stop) = (1, 1);
    let (mut stops_before, mut stops_behind) = (0, 0);
    let mut longest_probe = Duration::ZERO;
    // A probe's close returns before the daemon has reclaimed it, so a run
    // that starts at once can be refused after authentication; it took no
    // connection and runs again at the same stop.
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
            before_stop,
            behind_stop,
            before: 0,
            behind: 0,
            tasks_before: client_runtime.metrics().num_alive_tasks(),
        });
        let name = match stop {
            Stop::Dropped {
                behind_spawns: false,
            } => {
                stops_before += 1;
                before_stop += 1;
                format!("suspension {stops_before} ahead of the spawns")
            }
            Stop::Dropped {
                behind_spawns: true,
            } => {
                stops_behind += 1;
                before_stop = usize::MAX;
                behind_stop += 1;
                format!("suspension {stops_behind} behind the spawns")
            }
            Stop::Completed(Ok(client)) => {
                client_runtime
                    .block_on(client.close())
                    .expect("client closes");
                break;
            }
            Stop::Completed(Err(_)) if Instant::now() < refused_until => {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            Stop::Completed(Err(error)) => panic!("a connect run kept failing: {error}"),
        };
        longest_probe = longest_probe.max(client_runtime.block_on(probe(&path, &name)));
        refused_until = Instant::now() + PROBE_BUDGET;
    }
    // Both slot awaits follow the spawns, and with one unit a poll each yields.
    assert_eq!(
        stops_behind, 2,
        "the sweep did not stop at both slot awaits"
    );
    assert!(
        stops_before > 0,
        "the sweep stopped at no earlier suspension"
    );
    eprintln!(
        "{stops_before} stops ahead of the spawns, {stops_behind} behind them, \
         longest probe {longest_probe:?}"
    );
    host_runtime.block_on(host.shutdown_gracefully());
}
