//! A route's open whose config files do not answer is refused at the daemon's own bound, off the runtime's threads,
//! while the daemon, its standing routes and the opens of other projects go on.
//!
//! The tests hold a tier's read at the reader the handler is built with. The refusals run under a shortened bound,
//! but for the one through a host, which runs under the daemon's own; the host's bind callback keeps its 30 s.

#![cfg(unix)]

mod support;

use std::io::{BufRead as _, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{read_request, route_identity, sha256_hex};
use host_runtime::ring_transport::PublishHook;
use host_runtime::wire::FrameType;
use host_runtime::{BindOutcome, CompositeComponent, RouteHandle, RouteTarget, TargetKind};
use serde_json::json;
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, state_kind};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// Set in the process that [`in_a_process`] starts.
const CHILD: &str = "EIDNARA_TEST_ROUTE_OPEN_CHILD";

/// The shortened bound of a route's open.
const BOUND: Duration = Duration::from_secs(2);

/// A held read goes on by itself after this long, so work that waits it out ends the test as late.
const HOLD: Duration = Duration::from_secs(30);

/// What work beside a held read may take.
const PROMPT: Duration = Duration::from_secs(15);

/// Holds the tier reads it names until it is released or dropped, and tells of each of them.
struct Gate {
    /// How many of them may pass.
    passes: Arc<(Mutex<usize>, Condvar)>,
    read: mpsc::UnboundedReceiver<()>,
}

impl Gate {
    /// A daemon with one route bound, whose later tier reads `names` picks are held.
    async fn close(
        names: fn(Option<&Path>) -> bool,
        bound: Option<Duration>,
    ) -> (Arc<KernelDaemon>, Self) {
        let passes = Arc::new((Mutex::new(usize::MAX), Condvar::new()));
        let (told, mut read) = mpsc::unbounded_channel();
        let gate = Arc::clone(&passes);
        let daemon = KernelDaemon::start_with(StartOptions {
            before_tier_read: Some(Box::new(move |root| {
                let (passes, released) = &*gate;
                if names(root) {
                    let passes = passes.lock().unwrap();
                    let _ = told.send(());
                    let held = released.wait_timeout_while(passes, HOLD, |passes| *passes == 0);
                    let mut passes = held.unwrap().0;
                    *passes = passes.saturating_sub(1);
                }
            })),
            open_load_bound: bound,
            ..StartOptions::default()
        })
        .await;
        // The reads of the first route's open.
        while read.try_recv().is_ok() {}
        *passes.0.lock().unwrap() = 0;
        (Arc::new(daemon), Self { passes, read })
    }

    /// Waits until a load reaches a tier read it names.
    async fn reached(&mut self) {
        let read = tokio::time::timeout(PROMPT, self.read.recv()).await;
        read.expect("a load reaches its tier read").unwrap();
    }

    fn release(&self) {
        self.let_pass(usize::MAX);
    }

    fn let_pass(&self, reads: usize) {
        *self.passes.0.lock().unwrap() = reads;
        self.passes.1.notify_all();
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

/// Whether the route serves under a config that has memory on.
async fn assert_memory_is(on: bool, daemon: &KernelDaemon, channel: u16) {
    let memory = json!({ "name": "eidnara_memory", "arguments": { "action": "get" } });
    let answer = daemon.call_on(route(channel), memory).await.to_string();
    let expected = if on {
        "memory reads are served from canonical kernel state"
    } else {
        "memory is disabled for this project"
    };
    assert!(answer.contains(expected), "route {channel}: {answer}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn opens_of_a_held_root_are_refused_at_their_own_bound_and_alone() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let held = project(&daemon, "held");
    let first = open(&daemon, 21, &held);
    gate.reached().await;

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
    assert_memory_is(true, &daemon, 24).await;
    turn_memory_off(&held);
    bound(open(&daemon, 25, &held).await.unwrap());
    assert_memory_is(false, &daemon, 25).await;
    daemon.handler().shutdown().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_joined_open_binds_where_the_load_answers_inside_its_own_bound() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let held = project(&daemon, "held");
    let began = Instant::now();
    let first = open(&daemon, 21, &held);
    gate.reached().await;
    while began.elapsed() < BOUND / 2 {
        standing_route_is_served(&daemon).await;
    }
    let joined = open(&daemon, 22, &held);
    refused(first.await.unwrap());
    assert!(gate.read.try_recv().is_err(), "one load runs for both");
    gate.release();
    bound(joined.await.unwrap());
    daemon.handler().shutdown().await.unwrap();
}

/// Runs `test` in a process of its own under `config_home`, and returns its log up to its end once the log holds `until`.
fn in_a_process(test: &str, config_home: &Path, until: &str) -> String {
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--nocapture", test])
        .env("XDG_CONFIG_HOME", config_home)
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let mut log = String::new();
    while !log.contains(until) && stderr.read_line(&mut log).unwrap() > 0 {}
    drop(child.stdin.take());
    stderr.read_to_string(&mut log).unwrap();
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let passed = output.status.success() && stdout.contains("1 passed");
    assert!(passed, "{stdout}\n{log}");
    log
}

/// The second open finds the first one's load at its project tier, behind its read of the user's. It waits for it, and binds with the user's tier as it stood when it came.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_open_beside_a_running_load_binds_with_what_stood_when_it_came() {
    if std::env::var_os(CHILD).is_none() {
        let config_home = tempfile::tempdir().unwrap();
        let test = "an_open_beside_a_running_load_binds_with_what_stood_when_it_came";
        in_a_process(test, config_home.path(), "");
        return;
    }
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let root = project(&daemon, "held");
    let bind = |channel| {
        let identity = route_identity(&root, "pi", &format!("session-{channel}"));
        daemon.handler().bind(route(channel), identity)
    };
    let config_home = PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap());
    // `biased` polls in order, so the edit and the later opens stand behind the first load's read of the user's tier.
    let (first, (second, third)) = tokio::join!(biased; bind(21), async {
        gate.reached().await;
        let user = config_home.join("eidnara");
        std::fs::create_dir(&user).unwrap();
        let tier = json!({ "memory": { "enabled": false } }).to_string();
        std::fs::write(user.join("eidnara.jsonc"), tier).unwrap();
        let (second, third, ()) = tokio::join!(biased; bind(22), bind(23), async {
            assert!(gate.read.try_recv().is_err(), "one load runs for the root");
            // The load behind the first one is held until both later opens wait for it.
            gate.let_pass(1);
            gate.reached().await;
            assert!(gate.read.try_recv().is_err(), "the later two share a load");
            gate.release();
        });
        (second, third)
    });
    for (outcome, channel) in [(first, 21), (second, 22), (third, 23)] {
        assert!(matches!(outcome, BindOutcome::Accept), "route {channel}");
        assert_memory_is(channel == 21, &daemon, channel).await;
        let session = format!("session-{channel}");
        let read = read_request(&root, &session, "explicit_search", None);
        let answer = daemon.call_on(route(channel), read).await;
        assert_eq!(state_kind(&answer), "available", "{session}: {answer}");
    }
    assert!(gate.read.try_recv().is_err(), "two loads read for the root");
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
        gate.reached().await;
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
    const REFUSED: &str = "daemon: refused a route's open: ";
    if std::env::var_os(CHILD).is_none() {
        // The daemon's log is the process's standard error.
        let config_home = tempfile::tempdir().unwrap();
        let test =
            "a_held_user_tier_refuses_an_open_at_the_bound_and_leaves_the_standing_route_served";
        let log = in_a_process(test, config_home.path(), REFUSED);
        let refusals: Vec<_> = (log.lines())
            .filter_map(|line| line.strip_prefix(REFUSED))
            .collect();
        let [line] = refusals[..] else {
            panic!("one line for the refused open: {log}");
        };
        // The line holds the bound and the load's age, and as every line of the log no byte of the project's directory, which the client sent.
        let age = line
            .strip_prefix(
                "the config and the root of its project did not load within 2s; that load began ",
            )
            .unwrap_or_else(|| panic!("{line}"));
        assert!(!log.contains("harborzq"), "{log}");
        let age: f64 = age.strip_suffix("s ago").unwrap().parse().unwrap();
        assert!(age >= BOUND.as_secs_f64(), "{line}");
        return;
    }
    let (daemon, mut gate) = Gate::close(|root| root.is_none(), Some(BOUND)).await;
    let opened = open(&daemon, 21, &project(&daemon, "harborzq"));
    gate.reached().await;
    standing_route_is_served(&daemon).await;
    let took = refused(opened.await.unwrap());
    assert!((BOUND..3 * BOUND).contains(&took), "refused after {took:?}");
    gate.release();
    // The user's tier answers again, and so does the next Bind.
    bound(open(&daemon, 22, &project(&daemon, "fresh")).await.unwrap());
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
    gate.reached().await;
    refused(opened.await.unwrap());
    let began = Instant::now();
    daemon.handler().shutdown().await.unwrap();
    assert!(began.elapsed() < PROMPT, "it took {:?}", began.elapsed());
    // Nor does the load keep the handler's state, whose stores hold their leases while a reference stands.
    let state = Arc::downgrade(&daemon.handler().core_for_test());
    drop(daemon);
    assert!(state.upgrade().is_none(), "the held load keeps the handler");
}

/// The runtime stalls past the bound while the load answers: the opens come late to the answer, and are refused as opens whose load did not answer.
#[tokio::test]
async fn an_answer_that_an_open_comes_to_behind_its_bound_binds_nothing() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let held = project(&daemon, "held");
    let bind = |channel| {
        let identity = route_identity(&held, "pi", &format!("session-{channel}"));
        daemon.handler().bind(route(channel), identity)
    };
    let (first, second, ()) = tokio::join!(biased; bind(21), bind(22), async {
        gate.reached().await;
        gate.release();
        // The stall of the runtime's one thread.
        std::thread::sleep(BOUND);
    });
    for outcome in [first, second] {
        refused((outcome, BOUND));
    }
    assert!(gate.read.try_recv().is_err(), "a late open starts no load");
    daemon.handler().shutdown().await.unwrap();
}

/// The two paths compare equal in Rust, and as they do not resolve, each is a project of its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_spellings_of_a_root_that_does_not_resolve_share_no_load() {
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let gone = daemon.data_home().join("gone");
    let roots = [gone.join("held"), gone.join("./held")];
    assert_eq!(roots[0], roots[1]);
    let opens = [21, 22].map(|channel| open(&daemon, channel, &roots[usize::from(channel) - 21]));
    gate.reached().await;
    gate.reached().await;
    gate.release();
    for opened in opens {
        bound(opened.await.unwrap());
    }
    let digest = |channel| daemon.handler().project_digest_for_test(route(channel));
    for (channel, root) in [21, 22].into_iter().zip(&roots) {
        let expected = sha256_hex(root.as_os_str().as_encoded_bytes());
        assert_eq!(digest(channel), Some(expected), "{root:?}");
    }
    daemon.handler().shutdown().await.unwrap();
}

/// A load that panics behind its refused open is gone, and the root's next open binds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_late_load_that_panics_refuses_no_later_open() {
    let (fail, failing) = std::sync::mpsc::channel::<()>();
    let once = Mutex::new(Some(failing));
    let daemon = KernelDaemon::start_with(StartOptions {
        before_tier_read: Some(Box::new(move |root| {
            let held = is_held_project(root).then(|| once.lock().unwrap().take());
            if let Some(failing) = held.flatten() {
                let _ = failing.recv_timeout(HOLD);
                panic!("the load fails");
            }
        })),
        open_load_bound: Some(BOUND),
        ..StartOptions::default()
    })
    .await;
    let (daemon, began) = (Arc::new(daemon), Instant::now());
    let held = project(&daemon, "held");
    refused(open(&daemon, 21, &held).await.unwrap());
    fail.send(()).unwrap();
    while let (BindOutcome::Reject { .. }, _) = open(&daemon, 22, &held).await.unwrap() {
        assert!(began.elapsed() < PROMPT, "no open binds behind the panic");
    }
    daemon.handler().shutdown().await.unwrap();
}

/// `/proc/thread-self` resolves to the directory of the thread that asks, so a route of that root names the thread its open resolved it on.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn an_opens_root_is_resolved_on_no_runtime_thread() {
    let daemon = Arc::new(KernelDaemon::start().await);
    let root = Path::new("/proc/thread-self");
    let digest = |thread: &Path| sha256_hex(thread.as_os_str().as_encoded_bytes());
    let runtime = digest(&root.canonicalize().unwrap());
    bound(open(&daemon, 21, root).await.unwrap());
    // The pool keeps a thread for ten seconds behind its last work.
    let threads: Vec<String> = std::fs::read_dir(root.canonicalize().unwrap().parent().unwrap())
        .unwrap()
        .map(|thread| digest(&thread.unwrap().path()))
        .collect();
    let resolved = daemon.handler().project_digest_for_test(route(21)).unwrap();
    assert_ne!(resolved, runtime, "the runtime's one thread resolved it");
    assert!(threads.contains(&resolved), "a thread of this process did");
    daemon.handler().shutdown().await.unwrap();
}

/// Under the bound the daemon ships, which has to stand below the 30 s of the host's bind callback, whose expiry ends the host.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hosts_client_gets_one_bind_rejected_and_the_host_goes_on() {
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let refusals = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&refusals);
    let hook: PublishHook = Arc::new(move |kind, channel| {
        if kind == FrameType::Error && channel == 0 {
            counted.fetch_add(1, Ordering::SeqCst);
        }
    });
    let host = Host::start(Arc::clone(&daemon), Some(hook)).await;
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
    gate.reached().await;

    let read = read_request(daemon.project(), SESSION, "explicit_search", None);
    let body = serde_json::to_vec(&read).unwrap();
    let answer = watchdog(host.client.request(host.route, body, Default::default())).await;
    let answer = serde_json::from_slice(&answer.unwrap().body).unwrap();
    assert_eq!(state_kind(&answer), "available", "{answer}");
    // `stop` fails where the host tripped its fatal latch.
    host.stop().await;
    assert_eq!(refusals.load(Ordering::SeqCst), 1, "the client asked once");
}
