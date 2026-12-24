//! A route's open whose config files do not answer is refused at the daemon's own bound, off the runtime's threads,
//! while the daemon, its standing routes and the opens of other projects go on.
//!
//! The tests hold a tier's read at the reader the handler is built with. The refusals run under a shortened bound;
//! the host runtime's bind callback keeps its own.

#![cfg(unix)]

mod support;

use std::io::{BufRead as _, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{read_request, route_identity};
use host_runtime::{BindOutcome, CompositeComponent, RouteHandle, RouteTarget, TargetKind};
use serde_json::json;
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, state_kind};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// The shortened bound of a route's open.
const BOUND: Duration = Duration::from_secs(2);

/// A held read goes on by itself after this long, so work that waits it out ends the test as late.
const HOLD: Duration = Duration::from_secs(30);

/// What work beside a held read may take.
const PROMPT: Duration = Duration::from_secs(15);

/// Holds the tier reads it names until it is released or dropped, and tells of each of them.
struct Gate {
    closed: Arc<(Mutex<bool>, Condvar)>,
    read: mpsc::UnboundedReceiver<()>,
}

impl Gate {
    /// A daemon with one route bound, whose later tier reads `names` picks are held.
    async fn close(
        names: fn(Option<&Path>) -> bool,
        bound: Option<Duration>,
    ) -> (Arc<KernelDaemon>, Self) {
        let closed = Arc::new((Mutex::new(false), Condvar::new()));
        let (told, mut read) = mpsc::unbounded_channel();
        let gate = Arc::clone(&closed);
        let daemon = KernelDaemon::start_with(StartOptions {
            before_tier_read: Some(Box::new(move |root| {
                let (closed, released) = &*gate;
                if names(root) {
                    let closed = closed.lock().unwrap();
                    let _ = told.send(());
                    drop(released.wait_timeout_while(closed, HOLD, |closed| *closed));
                }
            })),
            open_load_bound: bound,
            ..StartOptions::default()
        })
        .await;
        // The reads of the first route's open.
        while read.try_recv().is_ok() {}
        *closed.0.lock().unwrap() = true;
        (Arc::new(daemon), Self { closed, read })
    }

    fn release(&self) {
        *self.closed.0.lock().unwrap() = false;
        self.closed.1.notify_all();
    }
}

impl Drop for Gate {
    fn drop(&mut self) {
        self.release();
    }
}

fn is_held_project(root: Option<&Path>) -> bool {
    root.is_some_and(|root| {
        root.file_name()
            .unwrap()
            .as_encoded_bytes()
            .starts_with(b"held")
    })
}

fn project(daemon: &KernelDaemon, name: &str) -> PathBuf {
    let root = daemon.data_home().join(name);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn route(channel: u16) -> RouteHandle {
    RouteHandle { channel, epoch: 1 }
}

/// Opens a route of `root` on a runtime thread: the outcome and the time it took.
fn open(
    daemon: &Arc<KernelDaemon>,
    channel: u16,
    root: &Path,
) -> JoinHandle<(BindOutcome, Duration)> {
    let daemon = Arc::clone(daemon);
    let identity = route_identity(root, "pi", &format!("session-{channel}"));
    let began = Instant::now();
    tokio::spawn(async move {
        let outcome = daemon.handler().bind(route(channel), identity).await;
        (outcome, began.elapsed())
    })
}

/// The time the refusal took.
fn refused((outcome, took): (BindOutcome, Duration)) -> Duration {
    // The host sends an empty code as `bind_rejected`.
    assert!(
        matches!(&outcome, BindOutcome::Reject { code, .. } if code.is_empty()),
        "the open is refused with no code of its own"
    );
    took
}

fn bound((outcome, took): (BindOutcome, Duration)) {
    assert!(matches!(outcome, BindOutcome::Accept), "the open binds");
    assert!(took < PROMPT, "the open took {took:?}");
}

/// The route bound at the daemon's start answers a read, on a runtime thread.
async fn standing_route_is_served(daemon: &Arc<KernelDaemon>) {
    let daemon = Arc::clone(daemon);
    let began = Instant::now();
    let read = tokio::spawn(async move { daemon.read("explicit_search", None, None).await });
    assert_eq!(state_kind(&read.await.unwrap()), "available");
    assert!(
        began.elapsed() < PROMPT,
        "the read took {:?}",
        began.elapsed()
    );
}

fn turn_memory_off(root: &Path) {
    std::fs::create_dir(root.join(".eidnara")).unwrap();
    let tier = json!({ "memory": { "enabled": false } }).to_string();
    std::fs::write(root.join(".eidnara/eidnara.jsonc"), tier).unwrap();
}

/// The route serves under a project tier that turns memory off.
async fn assert_memory_is_off(daemon: &KernelDaemon, channel: u16) {
    let memory = json!({ "name": "eidnara_memory", "arguments": { "action": "get" } });
    let answer = daemon.call_on(route(channel), memory).await.to_string();
    let refusal = "memory is disabled for this project";
    assert!(answer.contains(refusal), "route {channel}: {answer}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn opens_of_a_held_root_are_refused_at_their_own_bound_and_alone() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let held = project(&daemon, "held");
    let first = open(&daemon, 21, &held);
    gate.read.recv().await.unwrap();

    bound(open(&daemon, 31, &project(&daemon, "other")).await.unwrap());
    let joined = open(&daemon, 22, &held);
    standing_route_is_served(&daemon).await;
    assert!(refused(first.await.unwrap()) >= BOUND);
    assert!(
        refused(joined.await.unwrap()) >= BOUND,
        "it waits its own bound"
    );
    let at_once = refused(open(&daemon, 23, &held).await.unwrap());
    assert!(at_once < BOUND, "behind the bound it took {at_once:?}");
    assert!(gate.read.try_recv().is_err(), "one load read for the root");

    gate.release();
    // A new open is refused at once until the late load has ended.
    let began = Instant::now();
    while let (BindOutcome::Reject { .. }, _) = open(&daemon, 24, &held).await.unwrap() {
        assert!(began.elapsed() < PROMPT, "no open binds behind the release");
    }
    for channel in 21..=23 {
        let read = read_request(
            &held,
            &format!("session-{channel}"),
            "explicit_search",
            None,
        );
        let PreparedOutcome::Error { code, .. } = daemon.outcome_on(route(channel), read).await
        else {
            panic!("the late load published route {channel}");
        };
        assert_eq!(code, "route_unbound");
    }
    let read = read_request(&held, "session-24", "explicit_search", None);
    let answer = daemon.call_on(route(24), read).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    // Nor does the late load serve a later open its config.
    turn_memory_off(&held);
    bound(open(&daemon, 25, &held).await.unwrap());
    assert_memory_is_off(&daemon, 25).await;
    daemon.handler().shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_joined_open_binds_where_the_load_answers_inside_its_own_bound() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let held = project(&daemon, "held");
    let began = Instant::now();
    let first = open(&daemon, 21, &held);
    gate.read.recv().await.unwrap();
    while began.elapsed() < BOUND / 2 {
        standing_route_is_served(&daemon).await;
    }
    let joined = open(&daemon, 22, &held);
    refused(first.await.unwrap());
    gate.release();
    bound(joined.await.unwrap());
    assert!(gate.read.try_recv().is_err(), "one load read for both");
    daemon.handler().shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_opens_of_one_root_share_a_load_and_each_binds_its_own_route() {
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let root = project(&daemon, "held");
    turn_memory_off(&root);

    let bind = |channel, session| {
        let identity = route_identity(&root, "pi", session);
        daemon.handler().bind(route(channel), identity)
    };
    // `biased` polls in order, so the second open has joined the held load by the time it is released.
    let (first, second, ()) = tokio::join!(biased; bind(21, "first"), bind(22, "second"), async {
        gate.read.recv().await.unwrap();
        gate.release();
    });
    assert!(gate.read.try_recv().is_err(), "one load read for both");
    for (outcome, channel, session) in [(first, 21, "first"), (second, 22, "second")] {
        assert!(matches!(outcome, BindOutcome::Accept), "{session}");
        let read = read_request(&root, session, "explicit_search", None);
        let answer = daemon.call_on(route(channel), read).await;
        assert_eq!(state_kind(&answer), "available", "{session}: {answer}");
        // The project's tier is in force before the route's first request.
        assert_memory_is_off(&daemon, channel).await;
    }
    daemon.handler().shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_held_loads_of_four_roots_park_none_of_four_runtime_threads() {
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let opens: Vec<_> = (21..=24)
        .map(|channel| {
            open(
                &daemon,
                channel,
                &project(&daemon, &format!("held-{channel}")),
            )
        })
        .collect();
    for _ in &opens {
        gate.read.recv().await.unwrap();
    }
    bound(open(&daemon, 31, &project(&daemon, "other")).await.unwrap());
    standing_route_is_served(&daemon).await;
    gate.release();
    for open in opens {
        open.await.unwrap();
    }
    daemon.handler().shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_user_tier_refuses_an_open_at_the_bound_and_leaves_the_standing_route_served() {
    const CHILD: &str = "EIDNARA_TEST_HELD_USER_TIER_CHILD";
    const REFUSED: &str = "daemon: refused a route's open: ";
    if std::env::var_os(CHILD).is_none() {
        // The daemon's log is the process's standard error, so the test runs in a process of its own.
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture"])
            .arg("a_held_user_tier_refuses_an_open_at_the_bound_and_leaves_the_standing_route_served")
            .env(CHILD, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let (mut stderr, mut log) = (BufReader::new(child.stderr.take().unwrap()), String::new());
        while !log.contains(REFUSED) && stderr.read_line(&mut log).unwrap() > 0 {}
        drop(child.stdin.take());
        stderr.read_to_string(&mut log).unwrap();
        let output = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "{stdout}\n{log}"
        );
        let refusals: Vec<_> = (log.lines())
            .filter_map(|line| line.strip_prefix(REFUSED))
            .collect();
        let [line] = refusals[..] else {
            panic!("one line for the refused open: {log}");
        };
        // The line holds the root, the bound and the load's age, and nothing else.
        let (root, age) = (line.split_once("/other\" did not load within 2s; that load began "))
            .unwrap_or_else(|| panic!("{line}"));
        assert!(root.starts_with("the config and the root of \"/"), "{line}");
        let age: f64 = age.strip_suffix("s ago").unwrap().parse().unwrap();
        assert!(age >= BOUND.as_secs_f64(), "{line}");
        return;
    }
    let (daemon, mut gate) = Gate::close(|root| root.is_none(), Some(BOUND)).await;
    let opened = open(&daemon, 21, &project(&daemon, "other"));
    gate.read.recv().await.unwrap();
    standing_route_is_served(&daemon).await;
    let took = refused(opened.await.unwrap());
    assert!((BOUND..3 * BOUND).contains(&took), "refused after {took:?}");
    gate.release();
    daemon.handler().shutdown().await.unwrap();
    // A thread writes the log and its queue ends with the process, so the process stays until the parent, which has read the line, closes its input.
    let (ended, input) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        ended.send(std::io::copy(&mut std::io::stdin(), &mut std::io::sink()))
    });
    let _ = input.recv_timeout(HOLD);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_handlers_shutdown_does_not_wait_for_a_held_load() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let opened = open(&daemon, 21, &project(&daemon, "held"));
    gate.read.recv().await.unwrap();
    refused(opened.await.unwrap());
    let began = Instant::now();
    daemon.handler().shutdown().await.unwrap();
    assert!(began.elapsed() < PROMPT, "it took {:?}", began.elapsed());
}

/// Under the bound the daemon ships, which has to stand below the 30 s of the host's bind callback, whose expiry ends the host.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hosts_client_gets_one_bind_rejected_and_the_host_goes_on() {
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let host = Host::start(Arc::clone(&daemon), None).await;
    let target = RouteTarget {
        module_id: CompositeComponent::manifest(daemon.handler()).module_id,
        kind: TargetKind::ToolProvider,
    };
    let identity = route_identity(&project(&daemon, "held"), "pi", "session-held");
    let began = Instant::now();
    let refusal = watchdog(host.client.open_route(target, identity)).await;
    // A client that opened again on the code would do so until its own deadline of 30 s.
    assert_eq!(refusal.unwrap_err().code(), "host.bind_rejected");
    assert!(began.elapsed() < PROMPT, "it took {:?}", began.elapsed());
    gate.read.recv().await.unwrap();

    let read = read_request(daemon.project(), SESSION, "explicit_search", None);
    let body = serde_json::to_vec(&read).unwrap();
    let answer = watchdog(host.client.request(host.route, body, Default::default())).await;
    let answer = serde_json::from_slice(&answer.unwrap().body).unwrap();
    assert_eq!(state_kind(&answer), "available", "{answer}");
    // `stop` fails where the host tripped its fatal latch.
    host.stop().await;
}
