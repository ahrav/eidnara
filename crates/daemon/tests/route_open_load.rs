//! A route's open whose config files do not answer is refused at the daemon's own bound, off the runtime's threads,
//! while the daemon, its standing routes and the opens of other projects go on.
//!
//! The tests hold a tier's read at the reader the handler is built with. The refusals run under a shortened bound,
//! but for the one through a host, which runs under the daemon's own; the host's bind callback keeps its 30 s.
//!
//! The last test runs the shipped `eidnara-host` and holds a status call of one project's config with `strace`,
//! which must be installed; it attaches to nothing, since the daemon is started under it.

#![cfg(unix)]

#[path = "route_open_load/save_gap.rs"]
mod save_gap;
mod support;

use std::io::{BufRead as _, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::task::Poll;
use std::time::{Duration, Instant};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::{read_request, route_identity, sha256_hex};
use host_runtime::ring_transport::PublishHook;
use host_runtime::wire::FrameType;
use host_runtime::{BindOutcome, Client, CompositeComponent, RouteHandle, RouteTarget, TargetKind};
use serde_json::json;
use support::in_process_host::{Host, watchdog};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, state_kind};
use support::log_time::text_of;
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

/// Opens a route of `root` on a runtime thread: the outcome and the time it took. The host remembers the first
/// credential that it compares, so the daemon asks for the comparison once it takes the route, and else never.
fn open(
    daemon: &Arc<KernelDaemon>,
    channel: u16,
    root: &Path,
) -> JoinHandle<(BindOutcome, Duration)> {
    let daemon = Arc::clone(daemon);
    let identity = route_identity(root, "pi", &format!("session-{channel}"));
    let began = Instant::now();
    tokio::spawn(async move {
        let mut is_compared = false;
        let compare = || {
            is_compared = true;
            None
        };
        let outcome = daemon
            .handler()
            .bind_compared(route(channel), identity, Default::default(), compare)
            .await;
        assert_eq!(is_compared, outcome == BindOutcome::Accept);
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

/// Writes a config that turns memory off into the new directory `tier`.
fn turn_memory_off(tier: &Path) {
    std::fs::create_dir(tier).unwrap();
    let off = json!({ "memory": { "enabled": false } }).to_string();
    std::fs::write(tier.join("eidnara.jsonc"), off).unwrap();
}

/// Whether the route serves under a config that has memory on.
async fn assert_memory_is(on: bool, daemon: &KernelDaemon, channel: u16) {
    let memory = json!({ "name": "eidnara_memory", "arguments": { "action": "get" } });
    let answer = daemon.call_on(route(channel), memory).await.to_string();
    let expected = if on {
        "memory reads are served from canonical kernel state"
    } else {
        "memory is off for this project"
    };
    assert!(answer.contains(expected), "route {channel}: {answer}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn opens_of_a_held_root_are_refused_at_their_own_bound_and_alone() {
    if std::env::var_os(CHILD).is_none() {
        let config_home = tempfile::tempdir().unwrap();
        let test = "opens_of_a_held_root_are_refused_at_their_own_bound_and_alone";
        in_a_process(test, config_home.path(), "", 0);
        return;
    }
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
    turn_memory_off(&held.join(".eidnara"));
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

/// Runs `test` in a process of its own under `config_home`, and returns its log up to its end once the log holds `until` `times` times.
fn in_a_process(test: &str, config_home: &Path, until: &str, times: usize) -> String {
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
    while log.matches(until).count() < times && stderr.read_line(&mut log).unwrap() > 0 {}
    drop(child.stdin.take());
    stderr.read_to_string(&mut log).unwrap();
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let passed = output.status.success() && stdout.contains("1 passed");
    assert!(passed, "{stdout}\n{log}");
    log
}

/// How often a future was woken.
struct Wakes {
    count: AtomicUsize,
    /// The task that polls the future, which each wake-up wakes as before.
    task: Mutex<Option<std::task::Waker>>,
}

impl std::task::Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
        if let Some(task) = &*self.task.lock().unwrap() {
            task.wake_by_ref();
        }
    }
}

/// `future`, and the count of its wake-ups.
fn counted<T>(future: impl Future<Output = T>) -> (impl Future<Output = T>, Arc<Wakes>) {
    let wakes = Arc::new(Wakes {
        count: AtomicUsize::new(0),
        task: Mutex::new(None),
    });
    let (own, polling) = (
        std::task::Waker::from(Arc::clone(&wakes)),
        Arc::clone(&wakes),
    );
    let mut future = Box::pin(future);
    let polled = std::future::poll_fn(move |context| {
        *polling.task.lock().unwrap() = Some(context.waker().clone());
        future
            .as_mut()
            .poll(&mut std::task::Context::from_waker(&own))
    });
    (polled, wakes)
}

/// The second open finds the first one's load at its project tier, behind its read of the user's. It waits for it, and binds with the user's tier as it stood when it came.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_open_beside_a_running_load_binds_with_what_stood_when_it_came() {
    if std::env::var_os(CHILD).is_none() {
        let config_home = tempfile::tempdir().unwrap();
        let test = "an_open_beside_a_running_load_binds_with_what_stood_when_it_came";
        in_a_process(test, config_home.path(), "", 0);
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
        turn_memory_off(&config_home.join("eidnara"));
        let ((second, second_woken), (third, third_woken)) = (counted(bind(22)), counted(bind(23)));
        let (second, third, ()) = tokio::join!(biased; second, third, async {
            assert!(gate.read.try_recv().is_err(), "one load runs for the root");
            let woken = || [&second_woken, &third_woken].map(|wakes| wakes.count.load(Ordering::SeqCst));
            let waiting = woken();
            // The load behind the first one is held until both later opens wait for it. The first load's answer wakes them one after the other, and the one woken first starts that load, so it can reach its read ahead of the other's wake-up.
            gate.let_pass(1);
            gate.reached().await;
            std::future::poll_fn(|_| {
                let both = woken().iter().zip(waiting).all(|(now, then)| *now > then);
                if both { Poll::Ready(()) } else { Poll::Pending }
            })
            .await;
            // Each of them is polled ahead of this, behind its wake-up.
            tokio::task::yield_now().await;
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
        let log = in_a_process(test, config_home.path(), REFUSED, 2);
        let refusals: Vec<_> = (log.lines())
            .filter_map(|line| text_of(line)?.strip_prefix(REFUSED))
            .collect();
        let [first, at_once] = refusals[..] else {
            panic!("one line for each refused open: {log}");
        };
        // Each line holds the bound and the load's age, and as every line of the log no byte of the project's directory, which the client sent.
        let age = |line: &str| -> f64 {
            let age = line
                .strip_prefix(
                    "the config and the root of its project did not load within 2s; that load began ",
                )
                .unwrap_or_else(|| panic!("{line}"));
            let age = age.strip_suffix("s ago").unwrap().parse();
            age.unwrap_or_else(|_| panic!("{line}"))
        };
        assert!(!log.contains("harborzq"), "{log}");
        assert!(age(first) > 1.0, "{first}");
        // The age is the load's: the second open waited for nothing, and its line tells of a load older than the first one's did.
        assert!(age(at_once) > age(first), "{log}");
        return;
    }
    let (daemon, mut gate) = Gate::close(|root| root.is_none(), Some(BOUND)).await;
    let root = project(&daemon, "harborzq");
    let opened = open(&daemon, 21, &root);
    gate.reached().await;
    // The load began ahead of this.
    let reading = tokio::time::Instant::now();
    standing_route_is_served(&daemon).await;
    let took = refused(opened.await.unwrap());
    assert!((BOUND..3 * BOUND).contains(&took), "refused after {took:?}");
    tokio::time::sleep_until(reading + BOUND).await;
    let at_once = refused(open(&daemon, 23, &root).await.unwrap());
    assert!(at_once < BOUND, "behind the bound it took {at_once:?}");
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

/// Polls an open of `root` until its load is held at a tier read, and stalls the runtime's one thread past the bound while `then` runs.
async fn stalled(
    daemon: &KernelDaemon,
    root: &Path,
    reached: impl Future<Output = ()>,
    then: impl FnOnce(),
) -> BindOutcome {
    let bind = daemon
        .handler()
        .bind(route(21), route_identity(root, "pi", "session-21"));
    let (outcome, ()) = tokio::join!(biased; bind, async {
        reached.await;
        then();
    });
    outcome
}

/// The answer's own time decides: one that was done inside the bound binds an open that the runtime polls behind it, and one done behind the bound binds none.
#[tokio::test]
async fn an_answer_binds_a_late_polled_open_where_it_was_done_inside_the_bound() {
    for in_time in [true, false] {
        let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
        let held = project(&daemon, "held");
        let passes = Arc::clone(&gate.passes);
        let release = || {
            *passes.0.lock().unwrap() = usize::MAX;
            passes.1.notify_all();
        };
        let outcome = stalled(&daemon, &held, gate.reached(), || {
            if in_time {
                release();
            }
            std::thread::sleep(BOUND);
            release();
            std::thread::sleep(BOUND / 8);
        })
        .await;
        assert_eq!(matches!(outcome, BindOutcome::Accept), in_time);
        daemon.handler().shutdown().await.unwrap();
    }
}

/// The second open came behind the first load's read. It waits for the load that follows, which is held, and is refused at its own bound, not at one that starts again with that load.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_open_that_waits_on_two_loads_has_one_bound() {
    let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
    let held = project(&daemon, "held");
    let first = open(&daemon, 21, &held);
    gate.reached().await;
    let began = Instant::now();
    let second = open(&daemon, 22, &held);
    while began.elapsed() < BOUND / 2 {
        standing_route_is_served(&daemon).await;
    }
    gate.let_pass(1);
    bound(first.await.unwrap());
    gate.reached().await;
    let took = refused(second.await.unwrap());
    assert!(
        (BOUND..BOUND * 5 / 4).contains(&took),
        "refused after {took:?}"
    );
    gate.release();
    daemon.handler().shutdown().await.unwrap();
}

/// The open's first load found no file under a held document that turns memory off, so a second one is due. Where the first answered at half the bound, the second one's read is held until the bound has passed; where it answered with less than the wait left, no second one begins. Either way the open is refused at the one bound from its arrival. An open that gives its second load a bound of its own, or the wait on top of the one bound, binds with it, and one that binds with its first load where the wait does not fit is not refused. In the last row a quarter of the wait is left behind the first answer: an open that sleeps its whole wait there is refused three quarters of the wait behind the bound, and the row takes a refusal up to half the wait behind it.
///
/// A last answer that comes much later than its row means is refused by those opens too, so such a row runs again. So does the last row where its refusal came later than that half.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_open_that_looks_twice_for_a_missing_file_has_one_bound() {
    let wait = daemon::REMOVAL_WAIT;
    // Each time is taken behind the open's arrival. So the wait does not fit behind the later answers, however soon they come, and the first load has the whole wait to give it in.
    for (answers, looks_twice) in [
        (BOUND / 2, true),
        (BOUND - wait, false),
        (BOUND - wait / 4, false),
    ] {
        for attempt in 1.. {
            let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
            let held = project(&daemon, "held");
            turn_memory_off(&held.join(".eidnara"));
            gate.let_pass(1);
            bound(open(&daemon, 21, &held).await.unwrap());
            gate.reached().await;
            std::fs::remove_file(held.join(".eidnara/eidnara.jsonc")).unwrap();
            let asked = Instant::now();
            let opened = open(&daemon, 22, &held);
            gate.reached().await;
            let began = Instant::now();
            while began.elapsed() < answers {
                standing_route_is_served(&daemon).await;
            }
            gate.let_pass(1);
            if looks_twice {
                gate.reached().await;
                while began.elapsed() < BOUND {
                    standing_route_is_served(&daemon).await;
                }
                gate.let_pass(1);
            }
            // Counted from ahead of the open's arrival, so the answer came no later behind it than this.
            let answered = asked.elapsed();
            let took = refused(opened.await.unwrap());
            assert!(
                (BOUND..BOUND * 5 / 4).contains(&took),
                "refused after {took:?}"
            );
            assert!(gate.read.try_recv().is_err(), "no further read began");
            gate.release();
            daemon.handler().shutdown().await.unwrap();
            let due = if looks_twice { BOUND } else { answers };
            // Only the last row leaves less than the wait and ends ahead of the bound.
            let slept_on = answers + wait > BOUND && took >= BOUND + wait / 2;
            if answered < due + wait / 2 && !slept_on {
                break;
            }
            assert!(
                attempt < 5,
                "due at {due:?}, the answer came at {answered:?}, refused after {took:?}"
            );
        }
    }
}

/// The first open misses the file and waits. The second one's load begins its look inside that wait and is held there until the first open has woken from the wait and found that load running. It binds with a load of its own behind that one, whose look finds the removal. An open that takes the running load's answer binds with the held document.
///
/// Both opens run in this task, and the first is polled ahead of the second. A second load that begins behind the wait tells nothing, so the row then runs again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_open_that_waits_to_look_again_takes_no_look_made_inside_its_wait() {
    if std::env::var_os(CHILD).is_none() {
        let config_home = tempfile::tempdir().unwrap();
        let test = "an_open_that_waits_to_look_again_takes_no_look_made_inside_its_wait";
        in_a_process(test, config_home.path(), "", 0);
        return;
    }
    for attempt in 1.. {
        let (daemon, mut gate) = Gate::close(is_held_project, None).await;
        let held = project(&daemon, "held");
        turn_memory_off(&held.join(".eidnara"));
        gate.let_pass(1);
        bound(open(&daemon, 21, &held).await.unwrap());
        gate.reached().await;
        assert_memory_is(false, &daemon, 21).await;
        std::fs::remove_file(held.join(".eidnara/eidnara.jsonc")).unwrap();
        let bind = |channel| {
            let identity = route_identity(&held, "pi", &format!("session-{channel}"));
            daemon.handler().bind(route(channel), identity)
        };
        let asked = Instant::now();
        let (first, wakes) = counted(bind(22));
        let opens = async {
            tokio::join!(biased; first, async {
                gate.reached().await;
                let woken = wakes.count.load(Ordering::SeqCst);
                gate.let_pass(1);
                tokio::join!(biased; bind(23), async {
                    gate.reached().await;
                    let inside = asked.elapsed() < daemon::REMOVAL_WAIT;
                    // One wake-up is the first load's answer, and the next the end of the wait.
                    while wakes.count.load(Ordering::SeqCst) < woken + 2 {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                    }
                    tokio::task::yield_now().await;
                    gate.release();
                    inside
                })
            })
        };
        let (first, (second, inside)) = tokio::time::timeout(PROMPT, opens).await.unwrap();
        assert!(matches!(first, BindOutcome::Accept));
        assert!(matches!(second, BindOutcome::Accept));
        assert_memory_is(true, &daemon, 22).await;
        daemon.handler().shutdown().await.unwrap();
        if inside {
            break;
        }
        assert!(attempt < 5, "the second load began behind the wait");
    }
}

/// The blocking threads of [`on_a_small_pool`].
const POOL: usize = 8;

fn on_a_small_pool(test: impl Future<Output = ()>) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(POOL)
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(test);
}

/// Parks each thread of the pool until its sender is dropped.
async fn park_the_pool() -> Vec<std::sync::mpsc::Sender<()>> {
    let mut parked = Vec::new();
    for _ in 0..POOL {
        let (free, held) = std::sync::mpsc::channel::<()>();
        let (runs, running) = tokio::sync::oneshot::channel();
        tokio::task::spawn_blocking(move || {
            let _ = runs.send(());
            let _ = held.recv_timeout(HOLD);
        });
        let running = tokio::time::timeout(PROMPT, running).await;
        running.expect("the pool has a free thread").unwrap();
        parked.push(free);
    }
    parked
}

/// Both opens came ahead of the load's first read, which waited for a thread, so that load is fresh for both.
#[test]
fn a_load_that_waited_for_a_thread_is_fresh_for_an_open_that_came_meanwhile() {
    on_a_small_pool(async {
        let (daemon, mut gate) = Gate::close(is_held_project, None).await;
        let root = project(&daemon, "held");
        gate.release();
        let mut parked = park_the_pool().await;
        let bind = |channel| {
            let identity = route_identity(&root, "pi", &format!("session-{channel}"));
            daemon.handler().bind(route(channel), identity)
        };
        let (first, second, ()) = tokio::join!(biased; bind(21), bind(22), async {
            parked.pop();
        });
        assert!(matches!(first, BindOutcome::Accept));
        assert!(matches!(second, BindOutcome::Accept));
        gate.reached().await;
        assert!(gate.read.try_recv().is_err(), "one load read for both");
        drop(parked);
        daemon.handler().shutdown().await.unwrap();
    });
}

/// A load that got no thread before its open was refused reads nothing once it gets one, and leaves the root free for the next open.
#[test]
fn a_load_that_no_open_waits_for_any_more_reads_nothing() {
    on_a_small_pool(async {
        let (daemon, mut gate) = Gate::close(is_held_project, Some(BOUND)).await;
        let root = project(&daemon, "held");
        gate.release();
        let mut parked = park_the_pool().await;
        refused(open(&daemon, 21, &root).await.unwrap());
        // One thread is free, so the work behind the load ends behind it.
        parked.pop();
        tokio::task::spawn_blocking(|| ()).await.unwrap();
        assert!(gate.read.try_recv().is_err(), "the abandoned load read");
        bound(open(&daemon, 22, &root).await.unwrap());
        drop(parked);
        daemon.handler().shutdown().await.unwrap();
    });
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

/// A daemon whose first load of the held project tells that it runs, waits for a word, and panics. An open waits `open_bound` for its load.
async fn with_a_failing_load(
    open_bound: Duration,
) -> (
    Arc<KernelDaemon>,
    tokio::sync::oneshot::Receiver<()>,
    std::sync::mpsc::Sender<()>,
) {
    let (fail, failing) = std::sync::mpsc::channel::<()>();
    let (runs, running) = tokio::sync::oneshot::channel();
    let once = Mutex::new(Some((runs, failing)));
    let daemon = KernelDaemon::start_with(StartOptions {
        before_tier_read: Some(Box::new(move |root| {
            let held = is_held_project(root).then(|| once.lock().unwrap().take());
            if let Some((runs, failing)) = held.flatten() {
                let _ = runs.send(());
                let _ = failing.recv_timeout(HOLD);
                panic!("the load fails");
            }
        })),
        open_load_bound: Some(open_bound),
        ..StartOptions::default()
    })
    .await;
    (Arc::new(daemon), running, fail)
}

/// A load that panics behind its open's bound ends nothing: the open is refused, also where the runtime polls it behind the panic, and the root's next open binds.
#[tokio::test]
async fn a_late_load_that_panics_refuses_its_open_and_no_later_one() {
    let (daemon, running, fail) = with_a_failing_load(BOUND).await;
    let held = project(&daemon, "held");
    let reached = async { running.await.unwrap() };
    let outcome = stalled(&daemon, &held, reached, || {
        std::thread::sleep(BOUND);
        fail.send(()).unwrap();
        std::thread::sleep(BOUND / 8);
    })
    .await;
    refused((outcome, BOUND));
    let began = Instant::now();
    while let (BindOutcome::Reject { .. }, _) = open(&daemon, 22, &held).await.unwrap() {
        assert!(began.elapsed() < PROMPT, "no open binds behind the panic");
    }
    daemon.handler().shutdown().await.unwrap();
}

/// A panic that an open waits for fails the bind callback, which ends the host, and is no refusal. The open waits `PROMPT` for its load, so a panic whose report takes seconds still ends inside the open's bound.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_load_that_panics_while_its_open_waits_fails_the_open() {
    let (daemon, running, fail) = with_a_failing_load(PROMPT).await;
    let opened = open(&daemon, 21, &project(&daemon, "held"));
    running.await.unwrap();
    fail.send(()).unwrap();
    assert!(opened.await.unwrap_err().is_panic());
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
    let hook: PublishHook = Arc::new(move |kind, channel, _, _| {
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

/// A project has sixteen connections by what its root resolves to, whatever spelling, person and session each one names, and
/// has them from the open on, ahead of the load of its files: sixteen whose load does not answer leave the other sixteen
/// to the others, and the next is told at once. Fails for a count by the root as it is spelled, by the person or by the
/// session, and for one that begins behind the load.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_projects_connections_are_counted_by_its_root_and_ahead_of_its_load() {
    let (daemon, mut gate) = Gate::close(is_held_project, None).await;
    let host = Host::start(Arc::clone(&daemon), None).await;
    let module_id = CompositeComponent::manifest(daemon.handler()).module_id;
    let open = |root: &Path, number: usize| {
        let target = RouteTarget {
            module_id: module_id.clone(),
            kind: TargetKind::ToolProvider,
        };
        let mut identity = route_identity(root, "pi", &format!("session-{number}"));
        identity.principal = (number % 3 > 0).then(|| format!("person-{number}"));
        let file = host.connection_file.clone();
        tokio::spawn(async move {
            let client = Client::connect(file).await.expect("a place among all");
            let opened = client.open_route(target, identity).await;
            (
                client,
                opened.map(drop).map_err(|error| error.code().to_owned()),
            )
        })
    };
    let full = Err("host.connections_full".to_owned());

    let (root, other) = (project(&daemon, "plain"), project(&daemon, "other"));
    let link = daemon.data_home().join("link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let mut standing = Vec::new();
    for number in 0..16 {
        let named = if number % 2 == 0 { &root } else { &link };
        let (client, opened) = watchdog(open(named, number)).await.unwrap();
        assert_eq!(opened, Ok(()), "{number}");
        standing.push(client);
    }
    for named in [&root, &link] {
        assert_eq!(watchdog(open(named, 16)).await.unwrap().1, full);
    }
    let (client, opened) = watchdog(open(&other, 17)).await.unwrap();
    assert_eq!(opened, Ok(()));
    standing.push(client);
    for client in standing {
        client.close().await.unwrap();
    }

    let held = project(&daemon, "held");
    let waiting: Vec<_> = (0..16).map(|number| open(&held, number)).collect();
    gate.reached().await;
    let began = Instant::now();
    while watchdog(open(&held, 16)).await.unwrap().1 != full {
        assert!(began.elapsed() < PROMPT, "no seventeenth is told");
    }
    let (_client, opened) = watchdog(open(&other, 17)).await.unwrap();
    assert_eq!(opened, Ok(()));
    gate.release();
    for waiting in waiting {
        let (client, _) = watchdog(waiting).await.unwrap();
        client.close().await.unwrap();
    }
    host.stop().await;
}

/// The shipped host with a status call of one project's config held, as a file system that does not answer holds it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
mod shipped {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    use rustix::process::{Pid, Signal, kill_process};
    use serde_json::{Value, json};

    use super::PROMPT;
    use super::support::gateway_process::{
        GatewayProcess, WAIT, bind, find, handle_of, signals_child,
    };

    const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

    /// The bound of a route's open that the daemon ships, by its ticket.
    const SHIPPED: Duration = Duration::from_secs(4);

    /// How long `strace` holds each status call of the project's config: past everything the test waits for.
    const HELD: Duration = Duration::from_secs(120);

    /// How long the daemon's main thread may run behind the answer to a `stop`: the 10 s that `stop` gives a teardown
    /// outside tests (`STOP_TEARDOWN`), and ten times what the serving mode gives its runtime's threads.
    const TEARDOWN: Duration = Duration::from_secs(10);

    /// A daemon on a data root of its own, started under a `strace` that holds each `statx` of the config file of
    /// the project `harborzq` for [`HELD`]. The trace follows the daemon that `start` spawns, so it needs no leave to
    /// attach.
    struct Host {
        _scratch: tempfile::TempDir,
        data: PathBuf,
        project: PathBuf,
        strace: Child,
        /// The daemon's process. Its lifecycle record names it until the daemon removes the record at its shutdown.
        pid: u32,
    }

    /// Gives `command` an environment that holds the data root and nothing of the test's own.
    fn environment<'a>(command: &'a mut Command, data: &Path) -> &'a mut Command {
        command
            .env_clear()
            .env("XDG_DATA_HOME", data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null())
    }

    /// Runs one command of the host under `data` and returns its record, or `null` where it gave none.
    fn run(data: &Path, args: &[&str]) -> Value {
        let output = environment(Command::new(BIN).args(args), data).output();
        output.map_or(Value::Null, |output| {
            serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
        })
    }

    /// Whether the main thread of the process `pid` has ended. While a tracer holds another thread of it, the
    /// process stays as a zombie, and its stores' leases with it.
    fn main_thread_ended(pid: u32) -> bool {
        // The state stands behind the command's name, which is in brackets.
        std::fs::read_to_string(format!("/proc/{pid}/stat")).map_or(true, |stat| {
            stat.rsplit_once(") ")
                .is_some_and(|(_, state)| state.starts_with('Z'))
        })
    }

    impl Host {
        fn started() -> Self {
            let scratch = tempfile::tempdir().expect("a scratch directory");
            let payload = scratch.path().join("payload");
            std::fs::create_dir_all(payload.join("bin")).expect("the payload's directory");
            std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes")
                .expect("the payload's tool");
            let mode = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
            std::fs::write(payload.join("notices.txt"), b"dev notices")
                .expect("the payload's notices");
            let real = |name: &str| {
                std::fs::create_dir_all(scratch.path().join(name))
                    .expect("a directory of the scene");
                std::fs::canonicalize(scratch.path().join(name)).expect("it resolves")
            };
            let (data, project) = (real("data"), real("harborzq"));
            // The gateway maps a directory to its nearest ancestor that holds `.git`.
            std::fs::create_dir(project.join(".git")).expect("the project's marker");
            // The traced command runs with no `PATH`, so `strace` is searched on the test's own.
            let path = std::env::var_os("PATH").expect("a PATH");
            let strace = std::env::split_paths(&path)
                .map(|directory| directory.join("strace"))
                .find(|candidate| candidate.is_file())
                .expect("strace is installed");
            let mut traced = Command::new(strace);
            // With `-I 2` a fatal signal ends `strace` between two calls, which detaches the daemon and lets a held call go.
            traced.args([
                "-I",
                "2",
                "-f",
                "-qq",
                "-o",
                "/dev/null",
                "-e",
                "trace=statx",
                "-e",
            ]);
            traced.arg(format!("inject=statx:delay_enter={}", HELD.as_micros()));
            traced.arg("-P").arg(project.join(".eidnara/eidnara.jsonc"));
            traced
                .arg(BIN)
                .args(["start", "--payload-dir"])
                .arg(&payload);
            let strace = environment(&mut traced, &data)
                .stdout(Stdio::null())
                .spawn()
                .expect("strace starts");
            let mut host = Self {
                _scratch: scratch,
                data,
                project,
                strace,
                pid: 0,
            };
            // The kernel store opens behind the start, and a Find ahead of it reads `unavailable`.
            let ready = |data: &Path| {
                run(data, &["status"])["state"] == "running"
                    && run(data, &["search", "status"])["kind"] == "status"
            };
            let deadline = Instant::now() + WAIT;
            while !ready(&host.data) {
                let ended = host.strace.try_wait();
                assert!(matches!(ended, Ok(None)), "strace ended: {ended:?}");
                assert!(Instant::now() < deadline, "the traced start gave no daemon");
                std::thread::sleep(Duration::from_millis(250));
            }
            host.pid = host.recorded().expect("the daemon's process id");
            host
        }

        /// The daemon's process, by its lifecycle record.
        fn recorded(&self) -> Option<u32> {
            let record = std::fs::read(self.data.join("eidnara/run/host-lifecycle.json")).ok()?;
            let record: Value = serde_json::from_slice(&record).ok()?;
            u32::try_from(record["pid"].as_u64()?).ok()
        }

        fn gateway(&self) -> GatewayProcess {
            GatewayProcess::start(&self.data, &[])
        }
    }

    impl Drop for Host {
        /// Ends `strace`, which lets the held call go, and leaves no daemon behind, also behind a failed assertion.
        fn drop(&mut self) {
            // A start that failed has read no process id, and the record may hold one.
            let pid = self.recorded().unwrap_or(self.pid);
            // A `strace` that has ended gets no signal: its process id may name another process by now.
            if signals_child(&self.strace.try_wait()) {
                let _ = kill_process(Pid::from_child(&self.strace), Signal::INT);
                let deadline = Instant::now() + TEARDOWN;
                while Instant::now() < deadline && matches!(self.strace.try_wait(), Ok(None)) {
                    std::thread::sleep(Duration::from_millis(50));
                }
                let _ = self.strace.kill();
                let _ = self.strace.wait();
            }
            let _ = run(&self.data, &["stop"]);
            let ours = std::fs::canonicalize(BIN).ok();
            let runs = std::fs::read_link(format!("/proc/{pid}/exe")).ok();
            let pid = Pid::from_raw(pid.cast_signed());
            if let Some(pid) = pid.filter(|_| ours.is_some() && runs == ours) {
                let _ = kill_process(pid, Signal::KILL);
            }
        }
    }

    /// A gateway's Bind of the held project is refused `daemon_unreachable` at the daemon's bound. With the call
    /// still held, another workspace binds, a gateway bound before is served and the daemon reads `running`. A
    /// `stop` then ends the daemon's main thread inside its teardown.
    ///
    /// A serving mode that drops its runtime at its end, which waits for every thread of the blocking pool, answers
    /// `stopped` as well and then stays for as long as the file system holds the load.
    #[test]
    fn a_held_project_refuses_its_own_bind_and_a_stop_ends_the_shipped_daemon_meanwhile() {
        let mut host = Host::started();
        let pid = host.pid;
        let mut standing = host.gateway();
        let handle = handle_of(
            &standing.exchange(&bind("standing", "ws-standing")),
            "standing",
        );
        let mut held = bind("held", "ws-held");
        held["bind"]["directory"] = json!(host.project);
        held["bind"]["existing_project"] = json!(true);
        let mut mapped = host.gateway();
        let sent = Instant::now();
        let refusal = mapped.exchange(&held);
        let took = sent.elapsed();
        assert_eq!(refusal["refusal"], "daemon_unreachable", "{refusal}");
        // A handler built with a bound of 10 s, in place of the daemon's own, refuses behind twice the bound.
        assert!(
            (SHIPPED..2 * SHIPPED).contains(&took),
            "refused after {took:?}"
        );

        // The load's thread is still in the held call.
        let mut other = host.gateway();
        handle_of(&other.exchange(&bind("other", "ws-other")), "other");
        let found = standing.exchange(&find("find", &handle, "harborzq"));
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        let status = run(&host.data, &["status"]);
        assert_eq!(status["state"], "running", "{status}");
        // A thread of its own writes the log.
        let log = || std::fs::read_to_string(host.data.join(".eidnara-coordination/eidnara.log"));
        while !log().is_ok_and(|log| log.contains("daemon: refused a route's open: ")) {
            assert!(
                sent.elapsed() < PROMPT,
                "no line of the refusal: {:?}",
                log()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!log().unwrap().contains("harborzq"), "{:?}", log());

        // The call is held and the main thread runs: the reader tells that from one that has ended.
        let traced = host.strace.try_wait();
        assert!(matches!(traced, Ok(None)), "strace ended: {traced:?}");
        assert!(
            !main_thread_ended(pid),
            "the daemon ended ahead of its stop"
        );
        let stopped = run(&host.data, &["stop"]);
        assert_eq!(stopped["state"], "stopped", "{stopped}");
        let answered = Instant::now();
        while !main_thread_ended(pid) {
            let waited = answered.elapsed();
            assert!(
                waited < TEARDOWN,
                "the daemon runs {waited:?} behind its stop"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(sent.elapsed() < HELD, "the hold ended ahead of the daemon");
    }
}
