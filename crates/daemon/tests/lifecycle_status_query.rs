//! `eidnara-host status` asks a running daemon's `host.status` once, and `probe` asks nothing; `start`, `stop` and
//! `restart` tell a daemon that gives the handshake no answer from a connect that fails for another reason and from
//! a call that got no outcome, and a `start` whose own child has ended answers at once where nobody holds the root.
//!
//! The daemon here is a test host: this binary, re-executed as a child, runs a `host-runtime` host at a private data
//! root whose health carries one kernel block, as a rule one of `tests/fixtures/kernel-health-blocks.json`. A host stopped
//! by `SIGSTOP` holds its fences and its publication and answers nothing, which is a daemon that does not answer; a
//! host told to hold `host.status` authenticates a client and then leaves that one request unanswered.
#![cfg(target_os = "linux")]

#[path = "support/command_gate.rs"]
mod command_gate;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use command_gate::{gate_in, hold_at};
use daemon::kernel_route_fixtures::ingest_request;
use host_runtime::{
    BindOutcome, CancellationToken, HealthReport, HealthStatus, HostConfig, HostHandler, InitError,
    ManifestSnapshot, RequestCtx, RequestOutcome, RouteHandle, RouteIdentity, RouteTarget,
};
use host_runtime::{CompositeComponent, PrimaryComponent};
use rustix::fs::OFlags;
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
use rustix::process::{PidfdFlags, pidfd_open, pidfd_send_signal};
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const CHILD_BLOCK: &str = "EIDNARA_STATUS_QUERY_HOST_BLOCK";
const CHILD_ROOT: &str = "EIDNARA_STATUS_QUERY_HOST_ROOT";
/// The bound `status` gives its query; a wait past it and one second more is a failure of the bound.
const QUERY_BOUND: Duration = Duration::from_secs(2);
/// How long the parent waits for the test host to publish and report its first health sample.
const HOST_READY: Duration = Duration::from_secs(30);
/// The key of a test host that reports the healthy block and holds every `host.status` request unanswered.
const HOLDS_STATUS: &str = "holds-host-status";
/// The key of a test host that reports the latched block under a daemon version outside the supported range.
const UNSUPPORTED_AND_LATCHED: &str = "unsupported-version-and-latched";
/// The key of a test host that reports the healthy block and holds its root for [`SLOW_START`] before it publishes.
const STARTS_SLOWLY: &str = "starts-slowly";
const WIRE: &str = "wire:";
/// [`STARTS_SLOWLY`] at a daemon that publishes no well-formed wire word.
const FOREIGN_AND_SLOW: &str = "wire:slow";
/// The key of a test host whose health names no component, which is what a host answers ahead of its first health
/// sample.
const NAMES_NO_COMPONENT: &str = "names-no-component";
const SLOW_START: Duration = Duration::from_secs(2);
/// The arguments under which this binary runs as a test host.
const HOST_ARGS: [&str; 4] = [
    "--exact",
    "status_query_test_host_reexecuted_by_the_parent",
    "--nocapture",
    "--test-threads=1",
];
/// The file in the home directory of a `start` that makes this binary, run as its payload's launcher, the launcher
/// of another child: it holds the data root, and the launcher writes that child's process id beside it. One that names no
/// root makes it a daemon that never publishes, and it writes its own process id there.
const LAUNCHER_ROLE: &str = "launcher-of-another-child";
const OTHER_CHILD_PID: &str = "other-child-pid";

/// The recorded block keyed `key`; `healthy-before-the-member` is the healthy block with the members of the latch and
/// of a refused commit removed, as a daemon of an earlier version reports it, the host that holds its status reports the healthy block, and the host
/// of an unsupported version the latched one. A key that is a JSON object is answered as it stands: a kernel block that
/// a test's own daemon reported, a recorded one that a test changed, or the metrics [`context_metrics`] takes whole.
fn fixture_block(key: &str) -> Value {
    if let Ok(block @ Value::Object(_)) = serde_json::from_str(key) {
        return block;
    }
    if key == HOLDS_STATUS || key == STARTS_SLOWLY || key.starts_with(WIRE) {
        return fixture_block("healthy");
    }
    if key == UNSUPPORTED_AND_LATCHED {
        return fixture_block("kernel_ingestion_fail_closed");
    }
    if key == "healthy-before-the-member" {
        let mut block = fixture_block("healthy");
        for member in [
            "artifact_ingestion_fail_closed",
            "commit_refused_for_storage",
        ] {
            let removed = block.as_object_mut().expect("an object").remove(member);
            assert!(removed.is_some(), "the healthy block carries {member}");
        }
        return block;
    }
    let fixture: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/kernel-health-blocks.json"
    )))
    .expect("fixture parses");
    let block = fixture[key].clone();
    assert!(block.is_object(), "the fixture holds a block keyed {key}");
    block
}

/// The context component's metrics that the test host keyed `key` reports: an open store beside the block of
/// [`fixture_block`], a JSON object that is no kernel block, having no `kernel_state`, as it stands, and none where the
/// host names no component.
fn context_metrics(key: &str) -> Value {
    if key == NAMES_NO_COMPONENT {
        return Value::Null;
    }
    let value = fixture_block(key);
    if value.get("kernel_state").is_some() {
        serde_json::json!({"storage_state": "ready", "kernel": value})
    } else {
        value
    }
}

/// A host whose only work is to report `metrics` as the `context` component's health, or no component where `metrics`
/// is null, `start_delay` behind taking its root. It refuses each route it is asked for and counts them in `binds`.
struct BlockHost {
    metrics: Value,
    start_delay: Duration,
    binds: Arc<AtomicUsize>,
}

impl HostHandler for BlockHost {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: "context".to_owned(),
            module_version: "0.1.0-test".to_owned(),
            provides: vec![serde_json::json!({
                "role": "tool_provider",
                "tools": [{"name": "eidnara_reduce", "execution_mode": "pure", "schema": {"type": "object"}}],
                "identity_scope": ["session", "project"],
                "concurrency": "module_managed",
                "emits_push": false,
                "sub_supervises": false,
            })],
            control_ops: Vec::new(),
        }]
    }

    async fn initialize(&self, _init: host_runtime::HostInit) -> Result<(), InitError> {
        tokio::time::sleep(self.start_delay).await;
        Ok(())
    }

    async fn bind(
        &self,
        _route: RouteHandle,
        _target: RouteTarget,
        _identity: RouteIdentity,
    ) -> BindOutcome {
        self.binds.fetch_add(1, Ordering::SeqCst);
        BindOutcome::Reject {
            code: "unsupported".to_owned(),
            message: "the test host serves no route".to_owned(),
        }
    }

    async fn handle(&self, _ctx: RequestCtx) -> RequestOutcome {
        RequestOutcome::error("unsupported", "the test host serves no route")
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        let components = match &self.metrics {
            Value::Null => serde_json::json!({}),
            metrics => serde_json::json!({"context": {"status": "ok", "metrics": metrics}}),
        };
        HealthReport {
            status: HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({"components": components})),
        }
    }

    async fn shutdown(&self) {}
}

/// Re-executed by [`TestHost::start`] with `--exact`; a direct run returns at once.
#[test]
fn status_query_test_host_reexecuted_by_the_parent() {
    let Ok(key) = std::env::var(CHILD_BLOCK) else {
        return;
    };
    let root = PathBuf::from(std::env::var_os(CHILD_ROOT).expect("child root"));
    if key == HOLDS_STATUS {
        host_runtime::hold_host_status_for_test();
    }
    let handler = BlockHost {
        metrics: context_metrics(&key),
        start_delay: if key == STARTS_SLOWLY || key == FOREIGN_AND_SLOW {
            SLOW_START
        } else {
            Duration::ZERO
        },
        binds: Arc::default(),
    };
    let daemon_ver = if key == UNSUPPORTED_AND_LATCHED {
        "eidnara-host/0.0.9"
    } else {
        daemon::release_contract::DAEMON_VERSION
    };
    let mut config = HostConfig {
        data_dir: Some(root),
        daemon_ver: daemon_ver.to_owned(),
        ..HostConfig::default()
    };
    if let Some(word) = key.strip_prefix(WIRE) {
        config.wire_digest = (!word.is_empty()).then(|| word.to_owned());
    }
    tokio::runtime::Runtime::new()
        .expect("runtime")
        .block_on(host_runtime::run(handler, config, CancellationToken::new()))
        .expect("the test host runs until it is killed");
}

/// Re-executed by `start` as the launcher of a payload, under the one argument `serve`, which selects this test by
/// its name; a direct run, whose home directory holds no role file, returns at once. As another launcher would, it
/// reads the startup envelope to its end, starts a test host that starts slowly at the data root the role file names,
/// and ends once that host holds the root.
// The launcher ends ahead of the child it starts, as the launcher this stands for does; the test that runs it ends that child.
#[expect(clippy::zombie_processes)]
#[test]
fn launcher_that_start_runs_under_the_argument_serve() {
    let role = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(LAUNCHER_ROLE));
    let Some(root) = role.as_ref().and_then(|role| std::fs::read(role).ok()) else {
        return;
    };
    let role_text = String::from_utf8(root).expect("a UTF-8 role");
    let (key, root) = role_text.split_once('\n').expect("a key and a data root");
    let root = PathBuf::from(root);
    std::io::copy(&mut std::io::stdin(), &mut std::io::sink()).expect("the startup envelope");
    let pid = role.expect("the role file").with_file_name(OTHER_CHILD_PID);
    if root.as_os_str().is_empty() {
        std::fs::write(pid, std::process::id().to_string()).expect("the silent child's process id");
        loop {
            std::thread::sleep(HOST_READY);
        }
    }
    let other = Command::new(std::env::current_exe().expect("test binary"))
        .args(HOST_ARGS)
        .env(CHILD_BLOCK, key)
        .env(CHILD_ROOT, &root)
        .stdin(Stdio::null())
        .spawn()
        .expect("the other child spawns");
    std::fs::write(pid, other.id().to_string()).expect("the other child's process id");
    let started = Instant::now();
    let freshness = host_runtime::ProbeFreshness::default();
    while host_runtime::probe_lifecycle(Some(&root), &freshness)
        .expect("probe")
        .state
        == host_runtime::LifecycleState::Stopped
    {
        assert!(
            started.elapsed() < HOST_READY,
            "the other child never took the root"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A test host in a child process at its own data root; dropped, it is killed, stopped or not, and reaped.
struct TestHost {
    child: Child,
    root: tempfile::TempDir,
}

impl TestHost {
    /// Starts the host and waits until its `host.status` carries the block, so the commands below read a sampled host;
    /// a host that holds its status is ready once it has authenticated this client.
    async fn start(key: &str) -> Self {
        Self::start_at(key, tempfile::tempdir().expect("root")).await
    }

    /// Kills this host and starts another at its data root: a successor, under a daemon id of its own.
    async fn replaced_by(mut self, key: &str) -> Self {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let root = std::mem::replace(&mut self.root, tempfile::tempdir().expect("root"));
        Self::start_at(key, root).await
    }

    async fn start_at(key: &str, root: tempfile::TempDir) -> Self {
        let child = Command::new(std::env::current_exe().expect("test binary"))
            .args(HOST_ARGS)
            .env(CHILD_BLOCK, key)
            .env(CHILD_ROOT, root.path())
            .stdout(Stdio::null())
            .spawn()
            .expect("test host spawns");
        let mut host = TestHost { child, root };
        let publication = host_runtime::runtime_dir_path(Some(host.root.path()))
            .expect("runtime dir")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let started = Instant::now();
        loop {
            if let Ok(client) = host_runtime::Client::connect(&publication).await {
                let ready = key == HOLDS_STATUS
                    || client.host_status().await.is_ok_and(|status| {
                        status.metrics["components"]["context"]["metrics"] == context_metrics(key)
                    });
                let _ = client.close().await;
                if ready {
                    return host;
                }
            }
            assert!(
                host.child.try_wait().expect("child state").is_none(),
                "the test host exited before it reported its block"
            );
            assert!(
                started.elapsed() < HOST_READY,
                "the test host never reported its block"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    fn signal(&self, signal: rustix::process::Signal) {
        signal_process(self.child.id(), signal);
    }

    /// Stops this host by `SIGSTOP` and returns once the kernel reports it stopped.
    fn suspend(&self) {
        suspend_process(self.child.id());
    }

    /// Runs one command of the shipped binary against this host's data root: its exit code, its one JSON line, and
    /// how long it took.
    fn run(&self, command: &str) -> (i32, Value, Duration) {
        run_at(self.root.path(), command)
    }
}

impl Drop for TestHost {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn signal_process(pid: u32, signal: rustix::process::Signal) {
    let pid =
        rustix::process::Pid::from_raw(i32::try_from(pid).expect("pid")).expect("nonzero pid");
    rustix::process::kill_process(pid, signal).expect("signal reaches the host");
}

/// Stops the process `pid` by `SIGSTOP` and returns once the kernel reports it stopped.
fn suspend_process(pid: u32) {
    signal_process(pid, rustix::process::Signal::STOP);
    let stat = format!("/proc/{pid}/stat");
    let started = Instant::now();
    // The state is the first field behind the command's closing parenthesis.
    while !std::fs::read_to_string(&stat)
        .expect("the host's stat")
        .rsplit_once(") ")
        .is_some_and(|(_, rest)| rest.starts_with('T'))
    {
        assert!(started.elapsed() < HOST_READY, "the host never stopped");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn run_at(root: &Path, command: &str) -> (i32, Value, Duration) {
    run_with(root, &[command], &[])
}

/// The shipped binary's command at the data root `root`, with arguments and environment variables of its own.
fn host_command(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut command = Command::new(BIN);
    command
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .envs(env.iter().copied())
        .stdin(Stdio::null());
    command
}

/// [`run_at`] with arguments and environment variables of the command's own.
fn run_with(root: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, Value, Duration) {
    let started = Instant::now();
    let output = host_command(root, args, env)
        .output()
        .expect("eidnara-host runs");
    let elapsed = started.elapsed();
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let mut lines = stdout.lines();
    let value = serde_json::from_str(lines.next().expect("one JSON line")).expect("JSON result");
    assert_eq!(lines.next(), None, "exactly one stdout line");
    (output.status.code().expect("exit code"), value, elapsed)
}

/// `root` as a result names it: by the real path of the temporary directory that holds it. The root need not stand.
fn named(root: &Path) -> Value {
    let above = root
        .parent()
        .and_then(|above| std::fs::canonicalize(above).ok());
    let root = above
        .expect("a directory")
        .join(root.file_name().expect("a name"));
    root.to_str().expect("a UTF-8 root").into()
}

/// `probed`, the result of `probe` under `root`, as `status` gives it: beside its nine members `data_root`, which the
/// readers of a probe's result refuse.
fn with_root(root: &Path, mut probed: Value) -> Value {
    let members = probed.as_object_mut().expect("an object");
    let held: Vec<&str> = members.keys().map(String::as_str).collect();
    #[rustfmt::skip]
    assert_eq!(held, ["checks", "command", "effects", "ok", "reason", "remediation", "schema", "state", "versions"]);
    members.insert("data_root".to_owned(), named(root));
    probed
}

fn check<'a>(result: &'a Value, id: &str) -> Option<&'a Value> {
    result["checks"]
        .as_array()
        .expect("checks")
        .iter()
        .find(|check| check["id"] == id)
}

/// The two lifecycle checks every result carries; any further check is one this change added.
fn check_ids(result: &Value) -> Vec<&str> {
    result["checks"]
        .as_array()
        .expect("checks")
        .iter()
        .map(|check| check["id"].as_str().expect("check id"))
        .collect()
}

/// What `status` prints where its one query got no usable reply inside the bound: the probe's healthy verdict, and
/// the warning check `readiness.transport` beside the two lifecycle checks.
fn assert_unobserved(code: i32, result: &Value) {
    assert_eq!(code, 0, "{result}");
    assert_eq!(result["ok"], true);
    assert_eq!(result["state"], "running");
    assert_eq!(result["reason"], "healthy");
    assert_eq!(result["remediation"], Value::Null);
    assert_eq!(
        check(result, "readiness.transport"),
        Some(&serde_json::json!({
            "id": "readiness.transport",
            "status": "warn",
            "reason": "host_status_unobserved",
            "remediation": "inspect_daemon_process",
        }))
    );
    assert_eq!(
        check_ids(result),
        [
            "lifecycle.fences",
            "lifecycle.publication",
            "readiness.transport"
        ]
    );
}

/// L1: a daemon whose `host.status` carries the latch fails `status` with the latch's reason and the remedy of a
/// restart, in the result and in the check `readiness.kernel`, while the daemon stays `running`. `probe` against the
/// same daemon reads healthy, since it asks nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_fails_on_a_latched_artifact_store_with_the_remedy_of_a_restart() {
    let host = TestHost::start("kernel_ingestion_fail_closed").await;
    let (code, result, _) = host.run("status");
    assert_eq!(code, 1, "{result}");
    assert_eq!(result["command"], "status");
    assert_eq!(result["ok"], false);
    assert_eq!(result["state"], "running");
    assert_eq!(result["reason"], "kernel_ingestion_fail_closed");
    assert_eq!(result["remediation"], "run_daemon_restart");
    assert_eq!(
        check(&result, "readiness.kernel"),
        Some(&serde_json::json!({
            "id": "readiness.kernel",
            "status": "fail",
            "reason": "kernel_ingestion_fail_closed",
            "remediation": "run_daemon_restart",
        }))
    );
    assert_eq!(
        check_ids(&result),
        [
            "lifecycle.fences",
            "lifecycle.publication",
            "readiness.kernel"
        ]
    );

    let (code, probed, _) = host.run("probe");
    assert_eq!((code, &probed["reason"]), (0, &Value::from("healthy")));
    assert_eq!(
        check_ids(&probed),
        ["lifecycle.fences", "lifecycle.publication"]
    );
}

/// I1: where the reply gives no readiness finding `status` answers the result that `probe` answers beside its own
/// `data_root`, compared as parsed JSON: for the healthy block, for each recorded block whose readiness reason is a
/// warning of another kind, for a block
/// that lacks the member, as a daemon of an earlier version sends it, for a Kernel store unavailable with the reason
/// `store_unavailable`, whose block carries no facts, and for a reply that names no component. A query that reads a
/// missing member as latched, or a reply with nothing of the context component as no usable reply, fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_with_no_readiness_finding_answers_what_probe_answers() {
    for key in [
        "healthy",
        "kernel_lagging",
        "kernel_capacity_warn_artifact",
        "kernel_capacity_warn_core_file",
        "no_required_consumer",
        "healthy-before-the-member",
        "kernel_unavailable",
        NAMES_NO_COMPONENT,
    ] {
        let host = TestHost::start(key).await;
        let (status_code, status, _) = host.run("status");
        let (probe_code, probed, _) = host.run("probe");
        assert_eq!((status_code, probe_code), (0, 0), "{key}: {status}");
        assert_eq!(status, with_root(host.root.path(), probed), "{key}");
        assert_eq!(status["reason"], "healthy", "{key}");
        assert_eq!(
            check_ids(&status),
            ["lifecycle.fences", "lifecycle.publication"],
            "{key}"
        );
    }
}

/// L3: a daemon stopped by a signal holds its publication and answers nothing; `status` reports the query
/// unobserved inside its bound and one second, with a warning that leaves the verdict healthy, and `probe`, which
/// opens no connection, answers at once with no such check.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_reports_a_daemon_that_does_not_answer_and_probe_does_not_ask() {
    let host = TestHost::start("kernel_ingestion_fail_closed").await;
    host.signal(rustix::process::Signal::STOP);

    let (code, result, elapsed) = host.run("status");
    assert!(
        elapsed < QUERY_BOUND + Duration::from_secs(1),
        "{elapsed:?}"
    );
    assert_unobserved(code, &result);

    let (code, probed, elapsed) = host.run("probe");
    assert!(
        elapsed < QUERY_BOUND,
        "probe waited on the stopped daemon: {elapsed:?}"
    );
    assert_eq!((code, &probed["reason"]), (0, &Value::from("healthy")));
    assert_eq!(
        check_ids(&probed),
        ["lifecycle.fences", "lifecycle.publication"]
    );
}

/// L3: a daemon that authenticates the client and then leaves its `host.status` unanswered is reported unobserved
/// inside the bound and one second, with a warning that leaves the verdict healthy. The stopped daemon above never
/// completes the connect, whose own handshake timeout equals the bound, so it does not judge the bound over the
/// call; here the test's own client connected to the same host first, so the wait is the query's over its call. A
/// deadline that covers the connect alone waits out the client's 30 s request timeout, a longer bound waits longer,
/// and a failed call read as a reply with no readiness finding prints no check: each fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_reports_a_daemon_that_authenticates_and_then_holds_the_status_request() {
    let host = TestHost::start(HOLDS_STATUS).await;

    let (code, result, elapsed) = host.run("status");
    assert!(
        elapsed >= QUERY_BOUND,
        "the query ended before its bound, so it did not wait on the held call: {elapsed:?}"
    );
    assert!(
        elapsed < QUERY_BOUND + Duration::from_secs(1),
        "{elapsed:?}"
    );
    assert_unobserved(code, &result);
}

/// `eidnara-host search` whose question for the daemon's word gets no usable answer asks for no route. The host here
/// runs in this process: it answers a `route.open` with its own refusal, and then refuses `host.status`.
#[test]
fn search_whose_question_for_the_wire_word_is_refused_asks_for_no_route() {
    let root = tempfile::tempdir().expect("root");
    let config = HostConfig {
        data_dir: Some(root.path().to_owned()),
        ..HostConfig::default()
    };
    let binds = Arc::new(AtomicUsize::new(0));
    let handler = BlockHost {
        metrics: context_metrics("healthy"),
        start_delay: Duration::ZERO,
        binds: Arc::clone(&binds),
    };
    let stop = CancellationToken::new();
    let stopped = stop.clone();
    let host = std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("host runtime");
        let _ = runtime.block_on(host_runtime::run(handler, config, stopped));
    });
    let search = || {
        let output = host_command(root.path(), &["search", "status"], &[])
            .output()
            .expect("the search command runs");
        assert_eq!(output.status.code(), Some(1));
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    let publication = publication_at(root.path());
    let started = Instant::now();
    // The control: the host answers the question, and the search asks for the route, which this host refuses.
    let mut said = search();
    while !said.contains("host.unsupported") {
        assert!(started.elapsed() < HOST_READY, "no route was asked: {said}");
        std::thread::sleep(Duration::from_millis(20));
        said = search();
    }
    let asked = binds.load(Ordering::SeqCst);
    assert!(asked >= 1, "the host saw no route asked for");
    let daemon = host_runtime::read_connection_file(&publication).expect("the publication");
    host_runtime::refuse_host_status_for_test(daemon.daemon_id);
    let said = search();
    assert_eq!(binds.load(Ordering::SeqCst), asked, "a route was asked for");
    assert!(said.contains("host.server_busy"), "{said}");
    assert!(
        !said.contains("host.unsupported"),
        "a route was asked for: {said}"
    );
    stop.cancel();
    host.join().expect("the host ends");
}

/// Where the probe finds no compatible running daemon `status` makes no query and prints what `probe` prints and
/// its own `data_root`. At a
/// data root no daemon ran on it adds no `readiness.transport` check and creates nothing; of a running daemon of an
/// unsupported version whose status carries the latch it keeps the probe's refusal. A `status` that queries whatever
/// the probe found reports the first unobserved, and one that queries every running daemon puts the latch's reason
/// over the refusal: each fails here. The tests above show both checks where they are due.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_asks_nothing_where_the_probe_finds_no_compatible_running_daemon() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let (status_code, status, _) = run_at(&data, "status");
    let (probe_code, probed, _) = run_at(&data, "probe");
    assert_eq!(
        (probe_code, &probed["state"], &probed["reason"]),
        (1, &Value::from("stopped"), &Value::from("not_running"))
    );
    assert_eq!(
        (status_code, &status),
        (probe_code, &with_root(&data, probed))
    );
    assert_eq!(
        check_ids(&status),
        ["lifecycle.fences", "lifecycle.publication"]
    );
    assert!(!data.exists(), "status created the data root");

    let host = TestHost::start(UNSUPPORTED_AND_LATCHED).await;
    let (status_code, status, _) = host.run("status");
    let (probe_code, probed, _) = host.run("probe");
    assert_eq!(
        (probe_code, &probed["state"], &probed["reason"]),
        (
            1,
            &Value::from("running"),
            &Value::from("incompatible_daemon")
        )
    );
    let probed = with_root(host.root.path(), probed);
    assert_eq!((status_code, status), (probe_code, probed));
}

/// A restart that brings its payload is the way from another build's daemon to this build's.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_with_a_payload_puts_this_build_in_the_place_of_another_wires_daemon() {
    let host = TestHost::start(&format!("{WIRE}{}", "0".repeat(64))).await;
    let payload = DevPayload::new();
    let env = [DevPayload::ENV, ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")];
    let publication = publication_at(host.root.path());
    let _started = Killed(host.root.path(), || {
        Some(host_runtime::read_connection_file(&publication).ok()?.pid)
    });
    let (code, answer, _) = run_with(host.root.path(), &payload.restart(), &env);
    assert_eq!(
        (code, &answer["reason"]),
        (0, &Value::from("started")),
        "{answer}"
    );
    assert_eq!(answer["versions"]["wire"], host_runtime::wire_digest());
    assert_eq!(
        answer["effects"],
        serde_json::json!({"stop_committed": true, "start_committed": true})
    );
    assert_eq!(host.run("stop").1["reason"], "stopped");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_daemon_with_another_wire_word_or_none_is_incompatible_and_only_stop_touches_it() {
    let another = "0".repeat(64);
    let upper = host_runtime::wire_digest().to_uppercase();
    for (word, named) in [
        (another.as_str(), Value::from(another.as_str())),
        ("", Value::Null),
        (upper.as_str(), Value::Null),
        ("no digest", Value::Null),
    ] {
        let host = TestHost::start(&format!("{WIRE}{word}")).await;
        for command in ["status", "probe", "start"] {
            let (code, answer, _) = host.run(command);
            assert_eq!(code, 1, "{command} at {word:?}: {answer}");
            assert_eq!(
                answer["state"], "running",
                "{command} at {word:?}: {answer}"
            );
            assert_eq!(
                answer["reason"], "incompatible_daemon",
                "{command} at {word:?}: {answer}"
            );
            assert_eq!(answer["versions"].get("wire"), Some(&named), "{answer}");
        }
        let search = host_command(host.root.path(), &["search", "status"], &[])
            .output()
            .expect("the search command runs");
        let said = String::from_utf8_lossy(&search.stderr);
        assert_eq!(search.status.code(), Some(1), "{word:?}: {said}");
        assert!(said.contains("is of another build"), "{word:?}: {said}");
        assert_eq!(host.run("stop").1["reason"], "stopped", "{word:?}");
    }
    // A daemon that no longer takes the published key is named by its word all the same.
    let host = TestHost::start(&format!("{WIRE}{another}")).await;
    replace_connection_key(&host);
    let (code, answer, _) = host.run("start");
    assert_eq!(
        (code, &answer["reason"]),
        (1, &Value::from("incompatible_daemon"))
    );
    let host = TestHost::start(&format!("{WIRE}{}", host_runtime::wire_digest())).await;
    let (code, answer, _) = host.run("status");
    assert_eq!((code, &answer["reason"]), (0, &Value::from("healthy")));
    assert_eq!(answer["versions"]["wire"], host_runtime::wire_digest());
    for word in ["1e999".to_owned(), "[".repeat(200) + &"]".repeat(200)] {
        let own = format!("\"{}\"", host_runtime::wire_digest());
        let host = TestHost::start("healthy").await;
        publish(&host, &published(&host).to_string().replace(&own, &word));
        for command in ["probe", "status"] {
            let (_, answer, _) = host.run(command);
            assert_eq!(answer["reason"], "incompatible_daemon", "{answer}");
            assert_eq!(answer["versions"].get("wire"), Some(&Value::Null));
        }
        assert_eq!(host.run("stop").1["reason"], "stopped");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_names_the_word_of_the_answer_where_the_file_names_this_builds() {
    let another = "0".repeat(64);
    for (word, named) in [
        (another.as_str(), Value::from(another.as_str())),
        ("", Value::Null),
    ] {
        let host = TestHost::start(&format!("{WIRE}{word}")).await;
        let mut info = published(&host);
        info["wire_digest"] = host_runtime::wire_digest().into();
        publish(&host, &info.to_string());
        assert_eq!(host.run("probe").1["reason"], "healthy");
        let (code, answer, _) = host.run("status");
        assert_eq!(
            (code, &answer["reason"]),
            (1, &Value::from("incompatible_daemon"))
        );
        assert_eq!(answer["versions"].get("wire"), Some(&named), "{answer}");
        assert_eq!(answer["versions"]["daemon"], info["daemon_ver"], "{answer}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stopped_root_names_no_wire_word_of_the_publication_it_still_holds() {
    let mut host = TestHost::start("healthy").await;
    host.child.kill().expect("the host is killed");
    host.child.wait().expect("the host is reaped");
    assert_eq!(published(&host)["wire_digest"], host_runtime::wire_digest());
    let (_, answer, _) = host.run("status");
    assert_eq!(answer["reason"], "not_running", "{answer}");
    assert_eq!(
        answer["versions"].get("wire"),
        Some(&Value::Null),
        "{answer}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_judges_the_daemon_that_took_the_root_behind_its_probe() {
    let another = "0".repeat(64);
    let foreign = format!("{WIRE}{another}");
    let own = host_runtime::wire_digest();
    for (successor, takes_key, expected) in [
        (
            foreign.as_str(),
            true,
            (1, "incompatible_daemon", another.as_str()),
        ),
        (
            foreign.as_str(),
            false,
            (1, "incompatible_daemon", another.as_str()),
        ),
        ("healthy", true, (0, "already_running", own)),
    ] {
        let gates = tempfile::tempdir().expect("gates");
        let gate = gate_in(gates.path());
        let host = TestHost::start("healthy").await;
        let env = [("EIDNARA_START_JOIN_GATE", gate.to_str().expect("gate path"))];
        let mut start = host_command(host.root.path(), &["start"], &env)
            .stdout(Stdio::piped())
            .spawn()
            .expect("start starts");
        let held = hold_at(&gate, &mut start);
        let mut host = host.replaced_by(successor).await;
        if !takes_key {
            replace_connection_key(&host);
        }
        drop(held);
        let (code, answer) = answer_of(start);
        let (exit, reason, word) = expected;
        assert_eq!(
            (code, &answer["reason"]),
            (exit, &Value::from(reason)),
            "{answer}"
        );
        assert_eq!(answer["versions"]["wire"], word, "{answer}");
        assert_standing(&mut host);
    }
}

/// L1 behind the first sample: a daemon's own store, latched by one failed file sync and sampled once, keeps the latch
/// in its kernel block where that block goes stale and where the next sample fails on a shard the usage walk cannot
/// open, and `status` of a host that serves either block fails. A block that drops the member with its facts fails.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_fails_on_a_latched_store_whose_sample_failed_or_went_stale() {
    let data = tempfile::tempdir().expect("data");
    let descriptor = daemon::dev_descriptor_at(data.path().to_str().expect("a UTF-8 path"));
    let handler = daemon::Handler::new();
    handler.disable_background_samplers_for_test();
    let init = host_runtime::HostInit {
        storage: Some(serde_json::json!(descriptor)),
        ..Default::default()
    };
    PrimaryComponent::initialize(&handler, init).await.unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();
    let opened = Instant::now();
    while handler.kernel_store_for_test().is_none() {
        assert!(opened.elapsed() < HOST_READY, "no kernel store");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let store = handler.kernel_store_for_test().expect("an open store");
    let member = "artifact_ingestion_fail_closed";
    let kernel_block = async || handler.health().await.metrics.unwrap()["kernel"].clone();
    let shard = Path::join(data.path(), "eidnara/context/kernel/artifacts/objects/zz");
    std::fs::create_dir(&shard).expect("shard");
    let close_shard = |closed: bool| {
        let mode = if closed { 0 } else { 0o700 };
        rustix::fs::chmod(&shard, rustix::fs::Mode::from_bits_truncate(mode)).expect("mode");
        store.forget_artifact_usage_for_test();
    };
    // Ahead of the latch neither the stale block nor the failed sample's holds the member: unknown, not `true`.
    handler.sample_kernel_health_for_test(1).await;
    handler.expire_kernel_health_for_test();
    let stale = kernel_block().await;
    close_shard(true);
    handler.sample_kernel_health_for_test(2).await;
    for block in [stale, kernel_block().await] {
        assert_eq!(block["kernel_state"], "unavailable", "{block}");
        assert!(block.get(member).is_none(), "no latch: {block}");
    }
    close_shard(false);
    let request = ingest_request("latch", b"latch", kernel::Sensitivity::Normal);
    let fault = kernel::ArtifactIngestFault::FileSync;
    let _ = store.ingest_artifact_with_fault_for_test(request, fault);
    handler.sample_kernel_health_for_test(3).await;
    handler.expire_kernel_health_for_test();
    let stale = kernel_block().await;
    close_shard(true);
    handler.sample_kernel_health_for_test(4).await;
    let failed = kernel_block().await;
    assert_eq!(failed["sampled_at_ms"], 4, "{failed}");
    for block in [stale, failed] {
        assert_eq!(block["kernel_state"], "unavailable", "{block}");
        assert_eq!(block[member], true, "{block}");
        let host = TestHost::start(&block.to_string()).await;
        let (code, result, _) = host.run("status");
        let reason = Value::from("kernel_ingestion_fail_closed");
        assert_eq!((code, &result["reason"]), (1, &reason), "{block}: {result}");
    }
    handler.shutdown().await.unwrap();
    assert!(kernel_block().await.get(member).is_none(), "a closed store");
}

/// `status` holds its query to the daemon its probe judged. A gate, a FIFO the command reads between the probe and the
/// query under the test feature, holds it while that daemon is killed and a successor that reports the latch starts at
/// the same root: the result is the probe's with the warning. A query that dials whichever daemon the publication
/// names fails the first daemon's result with the successor's latch.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_takes_no_reply_from_a_successor_of_the_daemon_its_probe_judged() {
    let host = TestHost::start("healthy").await;
    let gate = host.root.path().join("gate");
    let mode = rustix::fs::Mode::from_raw_mode(0o600);
    rustix::fs::mknodat(rustix::fs::CWD, &gate, rustix::fs::FileType::Fifo, mode, 0).expect("gate");
    let status = Command::new(BIN)
        .arg("status")
        .env_clear()
        .env("XDG_DATA_HOME", host.root.path())
        .env("EIDNARA_STATUS_QUERY_GATE", &gate)
        .stdout(Stdio::piped())
        .spawn()
        .expect("status starts");
    // The gate opens for writing once `status` has probed and reads it, and stays open until the successor reports.
    let flags = OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let asked = Instant::now();
    let held = loop {
        match rustix::fs::open(&gate, flags, mode) {
            Ok(held) => break held,
            Err(error) => assert!(asked.elapsed() < HOST_READY, "the gate: {error}"),
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    };
    let successor = host.replaced_by("kernel_ingestion_fail_closed").await;
    drop(held);
    let output = status.wait_with_output().expect("status ends");
    let result = serde_json::from_slice(&output.stdout).expect("one JSON line");
    assert_unobserved(output.status.code().expect("exit code"), &result);
    drop(successor);
}

/// How long a lifecycle command may take against a daemon that gives no answer: its 2 s handshake and the rest of its
/// work. A command that retries the connect up to its 10 s cap waits longer.
const ANSWER_BOUND: Duration = Duration::from_secs(5);

/// A lifecycle command that met a running daemon, committed nothing and answered `reason` inside [`ANSWER_BOUND`]:
/// exit 1, the state `running`, the remedy of an inspection and the check `lifecycle.publication` failed with that
/// reason and remedy. A timeout reason comes no sooner than the client's handshake deadline.
fn assert_running_and_failed(
    (code, result, elapsed): (i32, Value, Duration),
    reason: &str,
) -> Value {
    assert!(elapsed < ANSWER_BOUND, "{elapsed:?}: {result}");
    if reason.ends_with("_timeout") {
        let waited = host_runtime::CLIENT_HANDSHAKE_TIMEOUT - Duration::from_millis(100);
        assert!(
            elapsed >= waited,
            "the command waited on no handshake: {elapsed:?}: {result}"
        );
    }
    assert_eq!(code, 1, "{result}");
    assert_eq!(result["ok"], false, "{result}");
    assert_eq!(result["state"], "running", "{result}");
    assert_eq!(result["reason"], reason, "{result}");
    assert_eq!(result["remediation"], "inspect_daemon_process", "{result}");
    let publication = check(&result, "lifecycle.publication").expect("the publication check");
    assert_eq!(
        (
            &publication["status"],
            &publication["reason"],
            &publication["remediation"]
        ),
        (
            &Value::from("fail"),
            &Value::from(reason),
            &Value::from("inspect_daemon_process")
        ),
        "{result}"
    );
    result
}

/// Resumes a stopped host and reads that it still stands and serves: `status`, which asks its `host.status`, reads
/// it healthy with no further check, and the process is still running.
fn assert_resumed_and_running(host: &mut TestHost) {
    host.signal(rustix::process::Signal::CONT);
    let (code, status, _) = host.run("status");
    assert_eq!(
        (code, &status["reason"]),
        (0, &Value::from("healthy")),
        "{status}"
    );
    assert_eq!(
        check_ids(&status),
        ["lifecycle.fences", "lifecycle.publication"]
    );
    assert_standing(host);
}

fn assert_standing(host: &mut TestHost) {
    assert!(
        host.child.try_wait().expect("child state").is_none(),
        "the command ended the daemon"
    );
}

/// Removes the setup socket the host's publication names, so a connect fails for another reason than time.
fn remove_setup_socket(host: &TestHost) {
    let info = host_runtime::read_connection_file(publication_at(host.root.path()))
        .expect("the publication");
    std::fs::remove_file(&info.setup_socket).expect("the setup socket is removed");
}

/// Changes the key in the host's publication, so the daemon answers a connect and its proof fails under that key.
fn replace_connection_key(host: &TestHost) {
    let mut info = published(host);
    let first = info["key"][0].as_u64().expect("a key byte");
    info["key"][0] = Value::from((first + 1) % 256);
    publish(host, &info.to_string());
}

fn published(host: &TestHost) -> Value {
    let bytes = std::fs::read(publication_at(host.root.path())).expect("the publication");
    serde_json::from_slice(&bytes).expect("a JSON publication")
}

fn publish(host: &TestHost, text: &str) {
    std::fs::write(publication_at(host.root.path()), text).expect("the publication is rewritten");
}

fn publication_at(root: &Path) -> PathBuf {
    host_runtime::runtime_dir_path(Some(root))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME)
}

/// The exit code and the one JSON line of a command that was spawned with its output piped.
fn answer_of(command: Child) -> (i32, Value) {
    let output = command.wait_with_output().expect("the command ends");
    let result = serde_json::from_slice(&output.stdout).expect("one JSON line");
    (output.status.code().expect("exit code"), result)
}

/// A development payload, which `restart` stages as its successor ahead of its handshake.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
struct DevPayload(tempfile::TempDir);

#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
impl DevPayload {
    /// The environment that admits the payload's launcher.
    const ENV: (&str, &str) = ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");

    fn new() -> Self {
        if !cfg!(debug_assertions) {
            panic!("the development payload needs a debug build");
        }
        let payload = tempfile::tempdir().expect("payload");
        std::fs::create_dir_all(payload.path().join("bin")).expect("payload bin dir");
        std::fs::write(payload.path().join("bin/tool"), b"#dev-binary-bytes")
            .expect("payload tool");
        Self(payload)
    }

    fn restart(&self) -> [&str; 3] {
        let payload = self.0.path().to_str().expect("payload path");
        ["restart", "--payload-dir", payload]
    }
}

/// `restart` with a development payload.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
fn restart_with_dev_payload(host: &TestHost) -> (i32, Value, Duration) {
    let payload = DevPayload::new();
    run_with(host.root.path(), &payload.restart(), &[DevPayload::ENV])
}

#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
fn assert_no_effects(result: &Value) {
    assert_eq!(
        result["effects"],
        serde_json::json!({"stop_committed": false, "start_committed": false}),
        "{result}"
    );
}

/// Z1: `stop` against a daemon stopped by a signal gets no answer to its handshake, asks no stop and answers
/// `shutdown_timeout` with the state `running`, the stop uncommitted, and the publication check failed; the daemon
/// still stands. A `stop` that folds the connect that got no answer into `authentication_failed` fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_answers_a_daemon_that_gives_the_handshake_no_answer_as_a_timeout() {
    let mut host = TestHost::start("healthy").await;
    host.suspend();
    assert_running_and_failed(host.run("stop"), "shutdown_timeout");
    assert_resumed_and_running(&mut host);
}

/// Runs a lifecycle command against a host stopped by a signal and removes the host's lifecycle record while the
/// command waits on its handshake, so that the probe behind the handshake reads wedged. The command's exit code and
/// result, once its wait covered the handshake.
fn answer_with_the_record_removed_behind_the_handshake(
    host: &TestHost,
    args: &[&str],
    env: &[(&str, &str)],
) -> (i32, Value) {
    let record = host_runtime::runtime_dir_path(Some(host.root.path()))
        .expect("runtime dir")
        .join(host_runtime::LIFECYCLE_RECORD_NAME);
    assert!(record.exists(), "the host holds its lifecycle record");
    let asked = Instant::now();
    let command = host_command(host.root.path(), args, env)
        .stdout(Stdio::piped())
        .spawn()
        .expect("the command starts");
    // The settle probe runs at once; the handshake then waits its 2 s bound.
    std::thread::sleep(Duration::from_millis(800));
    std::fs::remove_file(&record).expect("the lifecycle record is removed");
    let (code, result) = answer_of(command);
    let elapsed = asked.elapsed();
    // The wait covers the handshake, so the answer comes from the probe behind it, not from the settle probe.
    let waited = host_runtime::CLIENT_HANDSHAKE_TIMEOUT - Duration::from_millis(100);
    assert!(elapsed >= waited, "{elapsed:?}: {result}");
    (code, result)
}

/// Z1's bound: the timeout is the answer only where the probe behind the handshake still reads running. Here the
/// stopped host's lifecycle record is removed while `stop` waits on the handshake, so that probe reads wedged, and the
/// answer is no timeout. A no-answer arm that answers the timeout for every probe but a stopped one fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_answers_no_timeout_where_the_probe_behind_the_handshake_reads_another_state() {
    let host = TestHost::start("healthy").await;
    host.suspend();
    let (code, result) = answer_with_the_record_removed_behind_the_handshake(&host, &["stop"], &[]);
    assert_eq!(code, 1, "{result}");
    // The answer such a probe had before this change, which the ticket keeps for every probe but a running one.
    assert_eq!(result["reason"], "authentication_failed", "{result}");
}

/// Z1's bound for `start` and `restart`, gated as their Z1 rows: each keeps the answer it had where the probe behind
/// its handshake reads wedged, `restart` with both effects false. A command whose own no-answer arm answers the
/// timeout for every probe but a stopped one fails here.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_and_restart_answer_no_timeout_where_the_probe_behind_the_handshake_reads_another_state()
 {
    let payload = DevPayload::new();
    let restart = payload.restart();
    for (args, env) in [
        (&["start"][..], &[][..]),
        (&restart[..], &[DevPayload::ENV][..]),
    ] {
        let host = TestHost::start("healthy").await;
        host.suspend();
        let (code, result) = answer_with_the_record_removed_behind_the_handshake(&host, args, env);
        assert_eq!(code, 1, "{result}");
        assert_eq!(result["reason"], "authentication_failed", "{result}");
        if args[0] == "restart" {
            assert_no_effects(&result);
        }
    }
}

/// Z2, the control: a connect that fails for another reason than time keeps `authentication_failed`, at a daemon
/// whose setup socket is gone and at one that answers and whose proof fails under the key its publication carries.
/// A `stop`
/// that renames every failed connect a timeout, or every one but a failed dial, fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_keeps_authentication_failed_for_a_connect_that_fails_for_another_reason() {
    for fail_the_connect in [remove_setup_socket, replace_connection_key] {
        let mut host = TestHost::start("healthy").await;
        fail_the_connect(&host);
        assert_running_and_failed(host.run("stop"), "authentication_failed");
        assert_standing(&mut host);
    }
}

/// Z2 for `start` and `restart`, gated as their Z1 rows: each keeps `authentication_failed` at a daemon whose setup
/// socket is gone and at one whose proof fails under the publication's key, `restart` with both effects false. A
/// command that renames
/// its own failed connect a timeout fails here.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_and_restart_keep_authentication_failed_for_a_connect_that_fails_for_another_reason()
{
    for fail_the_connect in [remove_setup_socket, replace_connection_key] {
        let host = TestHost::start("healthy").await;
        fail_the_connect(&host);
        assert_running_and_failed(host.run("start"), "authentication_failed");
        let result =
            assert_running_and_failed(restart_with_dev_payload(&host), "authentication_failed");
        assert_no_effects(&result);
    }
}

/// A client on each connection that the daemon at the data root `root` has.
async fn take_each_connection(root: &Path) -> Vec<host_runtime::Client> {
    let mut clients = Vec::new();
    for index in 0..host_runtime::HostLimits::default().max_connections {
        let client = host_runtime::Client::connect(publication_at(root)).await;
        clients.push(client.unwrap_or_else(|error| panic!("connection {index}: {error}")));
    }
    clients
}

/// The sign-in of a route that was opened, with what it states of the provider's address.
type Opened = (String, Option<String>);

/// A host with the module that a run of the daemon calls. It counts the routes that stand and runs no model: each request
/// fails, with the sign-in of its route as the code of the error. The client keeps that code and drops the message.
struct RunHost {
    routes: Arc<AtomicUsize>,
    sign_ins: Mutex<HashMap<RouteHandle, String>>,
    stated: Arc<Mutex<Vec<Opened>>>,
}

impl HostHandler for RunHost {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: "model_execution".to_owned(),
            module_version: "0.1.0-test".to_owned(),
            // No host starts without a tool provider.
            provides: vec![
                serde_json::json!({"role": "management_surface"}),
                serde_json::json!({"role": "tool_provider", "tools": []}),
            ],
            control_ops: Vec::new(),
        }]
    }

    async fn initialize(&self, _init: host_runtime::HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn bind(
        &self,
        route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        let sign_in = identity.credential_fingerprints.get("anthropic");
        let sign_in = sign_in.cloned().unwrap_or_default();
        let stated = identity.provider_addresses.get("anthropic").cloned();
        self.stated.lock().unwrap().push((sign_in.clone(), stated));
        self.sign_ins.lock().unwrap().insert(route, sign_in);
        self.routes.fetch_add(1, Ordering::SeqCst);
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        let sign_in = self.sign_ins.lock().unwrap().get(&ctx.route).cloned();
        RequestOutcome::error(sign_in.unwrap_or_default(), "the host runs no model")
    }

    async fn route_gone(&self, _route: RouteHandle) {
        self.routes.fetch_sub(1, Ordering::SeqCst);
    }

    async fn health(&self) -> HealthReport {
        HealthReport {
            status: HealthStatus::Ok,
            detail: None,
            metrics: None,
        }
    }

    async fn shutdown(&self) {}
}

/// The daemon's own runs find a connection while the clients have all of theirs, and they share one, so a second run needs no
/// second place. Each is served under its own sign-in there, whichever other ones are on the connection or have been. A run
/// that ends or is dropped takes its own routes along and leaves the others theirs, and the last one gives the place back.
/// Each route states the addresses of its own run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daemons_runs_share_one_connection_beside_all_those_of_its_clients() {
    use daemon::history_summarizer_producer::{
        HistorySummarizerProducer, HistorySummarizerProducerConfig, OwnConnection, StatedAddresses,
    };
    let root = tempfile::tempdir().expect("root");
    let root = root.path();
    let routes = Arc::new(AtomicUsize::new(0));
    let stated = Arc::new(Mutex::new(Vec::new()));
    let handler = RunHost {
        routes: Arc::clone(&routes),
        sign_ins: Mutex::default(),
        stated: Arc::clone(&stated),
    };
    let config = HostConfig {
        data_dir: Some(root.to_path_buf()),
        ..HostConfig::default()
    };
    let stop = CancellationToken::new();
    let host = tokio::spawn(host_runtime::run(handler, config, stop.clone()));
    let started = Instant::now();
    while host_runtime::Client::connect(publication_at(root))
        .await
        .is_err()
    {
        if host.is_finished() {
            let ended = host.await;
            panic!("the host ended: {ended:?}");
        }
        assert!(started.elapsed() < HOST_READY, "the host never answered");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let clients = take_each_connection(root).await;
    let sign_in = |run: usize| format!("{run}").repeat(64);
    let address = |run: usize| format!("https://gw.corp/{run}");
    let run = |own: &OwnConnection, index: usize| {
        let config = HistorySummarizerProducerConfig {
            credential_fingerprints: [("anthropic".to_owned(), sign_in(index))].into(),
            provider_addresses: StatedAddresses([("anthropic".to_owned(), address(index))].into()),
            ..HistorySummarizerProducerConfig::new(root, "opencode")
        };
        HistorySummarizerProducer::connect_over(config, own.clone())
    };
    let served = async |run: &mut HistorySummarizerProducer, index: usize| {
        let answer = run.status("run").await;
        let answer = answer.expect_err("the host runs no model");
        assert!(answer.is_host_terminal(), "run {index}: {answer}");
        let answer = answer.to_string();
        assert!(answer.contains(&sign_in(index)), "run {index}: {answer}");
    };
    let standing = async |count: usize| {
        let started = Instant::now();
        while routes.load(Ordering::SeqCst) != count {
            let stand = routes.load(Ordering::SeqCst);
            assert!(
                started.elapsed() < HOST_READY,
                "{stand} routes, not {count}"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    let own = OwnConnection::new(publication_at(root));
    let mut runs = Vec::new();
    for index in 0..3 {
        let connected = run(&own, index).await;
        let mut connected = connected.unwrap_or_else(|error| panic!("run {index}: {error}"));
        // The runs are of one session. Only the sign-in tells them apart.
        connected.bind_session("a session");
        served(&mut connected, index).await;
        runs.push(connected);
    }
    standing(3).await;
    for (index, connected) in runs.iter_mut().enumerate() {
        served(connected, index).await;
    }
    let apart = OwnConnection::new(publication_at(root));
    let refused = run(&apart, 3).await;
    assert!(refused.is_err(), "the place is one connection's");

    let mut last = runs.pop().expect("three runs");
    let mut ended = runs.pop().expect("three runs");
    drop(runs);
    standing(2).await;
    ended.close().await.expect("the run ends");
    standing(1).await;
    served(&mut last, 2).await;
    last.close().await.expect("the run ends");
    standing(0).await;
    for (told, stated) in stated.lock().unwrap().iter() {
        let index = (0..3).find(|index| sign_in(*index) == *told);
        assert_eq!(*stated, Some(address(index.expect("the sign-in of a run"))));
    }
    let next = run(&apart, 3).await;
    let mut next = next.expect("the last run gave the place back");
    next.close().await.expect("the run ends");
    drop(clients);
    stop.cancel();
    host.await.expect("the host joins").expect("the host stops");
}

/// Checks the answer of a command that found each connection of a running daemon taken: its reason, what the user can
/// do, and a publication check that passes, since the daemon proved its credential.
fn assert_full((code, result, elapsed): (i32, Value, Duration)) -> Value {
    assert!(elapsed < ANSWER_BOUND, "{elapsed:?}: {result}");
    assert_eq!(code, 1, "{result}");
    assert_eq!(result["state"], "running", "{result}");
    assert_eq!(result["reason"], "connections_full", "{result}");
    assert_eq!(result["remediation"], "close_a_terminal", "{result}");
    let publication = check(&result, "lifecycle.publication").expect("the publication check");
    assert_eq!(publication["status"], "pass", "{result}");
    result
}

/// Takes each place that the daemon at `root` keeps for an operator's commands.
async fn take_each_place_of_a_command(root: &Path) -> Vec<host_runtime::Client> {
    let mut commands = Vec::new();
    for _ in 0..host_runtime::HostLimits::default().command_connections {
        let path = publication_at(root);
        let command = host_runtime::Client::connect_command(path, |_| true).await;
        commands.push(command.expect("a place of a command"));
    }
    commands
}

/// A `stop` at a daemon whose clients hold all of their connections stops it. Where the places of an operator's commands
/// are taken, it takes a client's. Where those are taken too it says so and stops nothing. Fails for a `stop` that has the
/// one kind of place alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_gets_through_until_each_connection_of_the_daemon_is_taken() {
    let mut host = TestHost::start("healthy").await;
    let root = host.root.path().to_owned();
    let commands = take_each_place_of_a_command(&root).await;
    let clients = take_each_connection(&root).await;
    assert_full(host.run("stop"));
    assert_standing(&mut host);
    drop(commands);
    let (code, result, _) = host.run("stop");
    assert_eq!(
        (code, &result["reason"]),
        (0, &"stopped".into()),
        "{result}"
    );
    drop(clients);

    let host = TestHost::start("healthy").await;
    let commands = take_each_place_of_a_command(host.root.path()).await;
    let (code, result, _) = host.run("stop");
    assert_eq!(
        (code, &result["reason"]),
        (0, &"stopped".into()),
        "{result}"
    );
    drop(commands);
}

/// `start`, which a terminal runs ahead of its first message, says that the clients hold each of their connections, though
/// there is a place for a command. `restart` says so where a command has none either, with both effects false, and gets
/// through where one has. Gated as the other tests of the two.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_says_that_each_connection_is_taken_and_restart_gets_through_until_then() {
    let mut host = TestHost::start("healthy").await;
    let root = host.root.path().to_owned();
    let clients = take_each_connection(&root).await;
    assert_full(host.run("start"));
    let commands = take_each_place_of_a_command(&root).await;
    assert_no_effects(&assert_full(restart_with_dev_payload(&host)));
    assert_standing(&mut host);
    drop(commands);

    let publication = publication_at(&root);
    let _started = Killed(&root, || {
        Some(host_runtime::read_connection_file(&publication).ok()?.pid)
    });
    let payload = DevPayload::new();
    let env = [DevPayload::ENV, ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")];
    let (code, result, _) = run_with(&root, &payload.restart(), &env);
    assert_eq!(
        (code, &result["reason"]),
        (0, &"started".into()),
        "{result}"
    );
    drop(clients);
    assert_eq!(host.run("stop").1["reason"], "stopped");
}

/// A `start` whose own daemon has no connection left by the time that it asks leaves that daemon to those who took
/// them and answers `started`: the daemon said so behind a proof that holds. A gate holds the command between the spawn
/// and its first connect, while a client takes each connection. Where its selection cannot be stored either, and a
/// command finds no place either, it ends what it started, which it can ask for nothing. A wait that reads a full daemon as one that has not published ends it
/// at its deadline, under every session that it serves.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_leaves_its_daemon_to_the_clients_that_took_each_connection_ahead_of_it() {
    if !cfg!(debug_assertions) {
        panic!("a payload unbound by a manifest stages in a debug build alone");
    }
    for (selection_fails, expected) in [
        (false, (0, "running", "started")),
        (true, (1, "stopped", "internal_error")),
    ] {
        let root = tempfile::tempdir().expect("root");
        let data = root.path().join("data");
        let real = payload_with_launcher(&root.path().join("real"), Path::new(BIN));
        let gate = gate_in(root.path());
        let mut env = vec![
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000"),
            (
                "EIDNARA_START_CONNECT_GATE",
                gate.to_str().expect("gate path"),
            ),
        ];
        if selection_fails {
            env.push(("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC", "1"));
        }
        let daemon = || {
            Some(
                host_runtime::read_connection_file(publication_at(&data))
                    .ok()?
                    .pid,
            )
        };
        let _started = Killed(&data, daemon);
        let mut start = host_command(&data, &["start", "--payload-dir", &real], &env)
            .stdout(Stdio::piped())
            .spawn()
            .expect("start starts");
        let held = hold_at(&gate, &mut start);
        let spawned = Instant::now();
        while daemon().is_none() {
            assert!(spawned.elapsed() < HOST_READY, "the daemon did not publish");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let clients = take_each_connection(&data).await;
        let commands = match selection_fails {
            true => take_each_place_of_a_command(&data).await,
            false => Vec::new(),
        };
        drop(held);
        let (code, result) = answer_of(start);
        let (exit, state, reason) = expected;
        assert_eq!(
            (code, &result["state"], &result["reason"]),
            (exit, &Value::from(state), &Value::from(reason)),
            "{result}"
        );
        if !selection_fails {
            for (index, client) in clients.iter().enumerate() {
                client.host_status().await.unwrap_or_else(|error| {
                    panic!("connection {index} ended with the start: {error}")
                });
            }
        }
        drop((clients, commands));
    }
}

/// Z1 for `start`, at the release's target as the other start tests: against a daemon stopped by a signal `start`
/// answers `startup_timeout` with the state `running` and the publication check failed, and the daemon still stands.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_answers_a_daemon_that_gives_the_handshake_no_answer_as_a_timeout() {
    let mut host = TestHost::start("healthy").await;
    host.suspend();
    assert_running_and_failed(host.run("start"), "startup_timeout");
    assert_resumed_and_running(&mut host);
}

/// Z1 for `restart`, gated as `start`: against a daemon stopped by a signal `restart` answers `shutdown_timeout` with
/// both effects false, the state `running` and the publication check failed, and the daemon still stands. `restart`
/// stages its successor from a development payload ahead of its handshake.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_answers_a_daemon_that_gives_the_handshake_no_answer_as_a_timeout() {
    let mut host = TestHost::start("healthy").await;
    host.suspend();
    let result = assert_running_and_failed(restart_with_dev_payload(&host), "shutdown_timeout");
    assert_no_effects(&result);
    assert_resumed_and_running(&mut host);
}

/// A `start` behind whose spawn a directory of the namespace opened to others ends what it started, answers `wedged` and
/// says on standard error which directory it was. A gate holds the command between its spawn and its first connect.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_whose_namespace_turned_insecure_behind_its_spawn_names_the_directory() {
    a_start_names_the_directory_that_opened_at("EIDNARA_START_CONNECT_GATE", true);
}

/// The same for a directory that opened ahead of the spawn, where a start that says nothing answers the same word and
/// leaves no daemon either. A gate holds the command behind the resolution of its generation.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_whose_namespace_turned_insecure_ahead_of_its_spawn_names_the_directory() {
    a_start_names_the_directory_that_opened_at("EIDNARA_START_RESOLVED_GATE", false);
}

/// Holds a `start` at `gate`, opens `eidnara/lifecycle` to others there, and reads the answer `wedged`, the one line of
/// standard error with that directory, and no publication. The answer names a daemon's version where the start
/// `spawned` one, so a start without its look ahead of the spawn, which the look behind it would answer for, fails.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
fn a_start_names_the_directory_that_opened_at(gate_name: &str, spawned: bool) {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    if !cfg!(debug_assertions) {
        panic!("a payload unbound by a manifest stages in a debug build alone");
    }
    let payload = payload_with_launcher(&root.path().join("real"), Path::new(BIN));
    let start = ["start", "--payload-dir", &payload];
    let gate = gate_in(root.path());
    let gated = (gate_name, gate.to_str().expect("gate"));
    let cap = ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000");
    let _started = Killed(&data, || {
        let file = host_runtime::read_connection_file(publication_at(&data));
        Some(file.ok()?.pid)
    });
    // The first start makes `eidnara/lifecycle`, which the next one then sees ahead of its spawn.
    assert_eq!(run_with(&data, &start, &[cap]).0, 0);
    assert_eq!(run_with(&data, &["stop"], &[]).0, 0);
    let lifecycle = data.join("eidnara/lifecycle");

    let mut command = host_command(&data, &start, &[cap, gated])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start starts");
    let held = hold_at(&gate, &mut command);
    std::fs::set_permissions(&lifecycle, std::fs::Permissions::from_mode(0o755)).expect("mode");
    drop(held);
    let output = command.wait_with_output().expect("start ends");
    let result: Value = serde_json::from_slice(&output.stdout).expect("one JSON line");
    assert_eq!(
        (&result["state"], &result["reason"]),
        (&Value::from("wedged"), &Value::from("wedged"))
    );
    assert_eq!(
        result["versions"]["daemon"].is_string(),
        spawned,
        "{result}"
    );
    let cause = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(
        cause.starts_with("eidnara-host: wedged: ")
            && cause.contains(lifecycle.to_str().expect("path"))
            && cause.lines().count() == 1,
        "{cause:?}"
    );
    assert!(!publication_at(&data).exists(), "the daemon was left");
}

/// Stages `launcher` as the launcher of a payload under `dir`: the tree the command stages, unbound by a manifest.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
fn payload_with_launcher(dir: &Path, launcher: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    let staged = dir.join("payload/bin/eidnara-host");
    std::fs::create_dir_all(staged.parent().expect("launcher parent")).expect("payload dirs");
    std::fs::copy(launcher, &staged).expect("the launcher copies into the payload");
    std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o700)).expect("mode");
    dir.to_str().expect("payload path").to_owned()
}

/// Z3, at the release's target as the other start tests: a `start` whose own child reads the startup envelope to its
/// end and exits answers `startup_timeout` with the state `stopped` inside a third of its 10 s cap, and the next
/// `start`, from the real payload, answers `started` at the root its predecessor left free. The child is awk, which
/// takes its argument `serve` as a program that matches no line and so reads its input to the end. A wait that never
/// reads the child's end waits out the cap and fails here.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_whose_own_child_has_ended_answers_at_once() {
    if !cfg!(debug_assertions) {
        panic!("a payload unbound by a manifest stages in a debug build alone");
    }
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let awk = ["/usr/bin/awk", "/bin/awk"]
        .map(Path::new)
        .into_iter()
        .find(|path| path.exists())
        .expect("an awk to stand as the launcher");
    let ended = payload_with_launcher(&root.path().join("ended"), awk);
    let (code, result, elapsed) = run_with(&data, &["start", "--payload-dir", &ended], &[]);
    assert_eq!(
        (code, &result["state"], &result["reason"]),
        (1, &Value::from("stopped"), &Value::from("startup_timeout")),
        "{result}"
    );
    assert!(
        elapsed < Duration::from_secs(10) / 3,
        "the start waited on a child that had ended: {elapsed:?}"
    );

    let real = payload_with_launcher(&root.path().join("real"), Path::new(BIN));
    let cap = [("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")];
    // Stops a daemon the real payload started where an assertion fails before the explicit stop.
    struct Janitor<'a>(&'a Path, bool);
    impl Drop for Janitor<'_> {
        fn drop(&mut self) {
            if self.1 {
                let _ = Command::new(BIN)
                    .arg("stop")
                    .env_clear()
                    .env("XDG_DATA_HOME", self.0)
                    .output();
            }
        }
    }
    let mut janitor = Janitor(&data, true);
    let (code, result, _) = run_with(&data, &["start", "--payload-dir", &real], &cap);
    let (stop_code, stopped, _) = run_at(&data, "stop");
    janitor.1 = false;
    assert_eq!(
        (code, &result["reason"]),
        (0, &Value::from("started")),
        "{result}"
    );
    assert_eq!(
        (stop_code, &stopped["reason"]),
        (0, &Value::from("stopped"))
    );
}

/// The plugin tells a start by `SIGUSR1` that it answers for it, at the start's minute. Once the start has ended, no
/// daemon stands, no harness is written down for one, and the files are there for the next start: where the start has not
/// come to its spawn, it spawns none; one whose daemon is not published ends it, and so does one whose daemon serves
/// already, as while a slow disk holds the write of the selection. The same start that hears nothing keeps its daemon.
/// That a later start uses the files and copies none is `a_start_of_the_staged_payload_copies_nothing`.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_that_was_answered_for_leaves_the_files_and_no_daemon() {
    use host_runtime::generation::GenerationStore;
    if !cfg!(debug_assertions) {
        panic!("a payload unbound by a manifest stages in a debug build alone");
    }
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let home = root.path().join("home");
    std::fs::create_dir(&home).expect("home");
    std::fs::write(home.join(LAUNCHER_ROLE), "\n").expect("role");
    let gate = gate_in(root.path());
    let state = || run_at(&data, "probe").1["state"].clone();
    let selection = data.join("eidnara/harness-closures/active-selection.json");
    let launcher = std::env::current_exe().expect("test binary");
    let silent = payload_with_launcher(&root.path().join("silent"), &launcher);
    let real = payload_with_launcher(&root.path().join("real"), Path::new(BIN));
    let silent_pid = home.join(OTHER_CHILD_PID);
    let silent_child = || {
        std::fs::read_to_string(&silent_pid)
            .ok()?
            .parse::<u32>()
            .ok()
    };
    // Whatever fails below, no daemon stays behind.
    let _silent = Killed(&data, silent_child);
    // The files that are current behind the start, and how long the start took from its spawn to its answer.
    let held_start = |payload: &str, held_at: &str, daemon: &str, is_told: bool| {
        let arm = format!("{held_at}, told: {is_told}");
        let began = Instant::now();
        let env = [
            // A start waits for its daemon until its own minute ends.
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "60000"),
            ("HOME", home.to_str().expect("home")),
            (held_at, gate.to_str().expect("gate path")),
        ];
        let mut start = host_command(&data, &["start", "--payload-dir", payload], &env)
            .stdout(Stdio::piped())
            .spawn()
            .expect("start runs");
        let held = hold_at(&gate, &mut start);
        let patience = Instant::now() + HOST_READY;
        while state() != daemon {
            assert!(Instant::now() < patience, "{arm}: no {daemon} daemon");
            std::thread::sleep(Duration::from_millis(20));
        }
        // It publishes nothing that would tell it from one that has ended, so its process is held by a descriptor.
        let child = (payload == silent).then(|| {
            let pid = loop {
                assert!(Instant::now() < patience, "{arm}: no silent child");
                if let Some(pid) = silent_child() {
                    break pid;
                }
                std::thread::sleep(Duration::from_millis(20));
            };
            let pid = rustix::process::Pid::from_raw(i32::try_from(pid).expect("pid"));
            pidfd_open(pid.expect("nonzero pid"), PidfdFlags::empty()).expect("the child runs")
        });
        if is_told {
            signal_process(start.id(), rustix::process::Signal::USR1);
        }
        drop(held);
        let (code, result) = answer_of(start);
        let took = began.elapsed();
        if let Some(child) = &child {
            let probed = pidfd_send_signal(child, rustix::process::Signal::CONT);
            assert_eq!(probed, Err(rustix::io::Errno::SRCH), "{arm}: it still runs");
        }
        let expected = if is_told {
            (1, "stopped", "startup_timeout")
        } else {
            (0, "running", "started")
        };
        assert_eq!(
            (code, &result["state"], &result["reason"]),
            (
                expected.0,
                &Value::from(expected.1),
                &Value::from(expected.2)
            ),
            "{arm}, {took:?}: {result}"
        );
        assert_eq!(state(), expected.1, "{arm}");
        assert_eq!(selection.exists(), !is_told, "{arm}: the daemon's harness");
        let store = GenerationStore::open_probe(Some(&data)).expect("probe");
        let current = store.expect("store").read_current();
        (current.expect("the current files"), took)
    };
    let _stopped = Killed(&data, || {
        Some(
            host_runtime::read_connection_file(publication_at(&data))
                .ok()?
                .pid,
        )
    });

    let (first, _) = held_start(&real, "EIDNARA_START_GATE", "stopped", true);
    let log = host_runtime::coordination_dir_path(Some(&data))
        .expect("coordination directory")
        .join("eidnara.log");
    assert!(!log.exists(), "a daemon was spawned");
    let (second, took) = held_start(&silent, "EIDNARA_START_CONNECT_GATE", "stopped", true);
    assert_ne!(first, second);
    // This daemon never comes, so a start that does not ask for the word gives the same answer when its minute is over,
    // and the minute begins behind the spawn. In every other case the answer or the log tells such a start apart, and the
    // first one copies the files behind its gate, which takes a busy disk any time.
    assert!(
        took < Duration::from_secs(60),
        "it waited out its own time: {took:?}"
    );
    for held_at in ["EIDNARA_START_CONNECT_GATE", "EIDNARA_START_SELECTED_GATE"] {
        assert_eq!(first, held_start(&real, held_at, "running", true).0);
    }

    held_start(&real, "EIDNARA_START_SELECTED_GATE", "running", false);
}

/// Kills, when dropped, the process whose id the closure reads: a daemon that is no child of this test, wherever
/// the test ends.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
struct Killed<'a, F: Fn() -> Option<u32>>(&'a Path, F);

#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
impl<F: Fn() -> Option<u32>> Drop for Killed<'_, F> {
    fn drop(&mut self) {
        let Some(pid) = (self.1)().and_then(|pid| i32::try_from(pid).ok()) else {
            return;
        };
        let process = rustix::process::Pid::from_raw(pid)
            .and_then(|pid| pidfd_open(pid, PidfdFlags::empty()).ok());
        let root = std::fs::canonicalize(self.0);
        let files = std::fs::read_dir(format!("/proc/{pid}/fd"));
        if let (Some(process), Ok(root), Ok(files)) = (process, root, files)
            && (files.flatten())
                .any(|file| std::fs::read_link(file.path()).is_ok_and(|to| to.starts_with(&root)))
        {
            let _ = pidfd_send_signal(&process, rustix::process::Signal::KILL);
        }
    }
}

/// Z3's guard, gated as its row: the wait leaves early only where the root reads stopped. Here the command's own
/// child is this binary as a launcher that starts another child, a test host that starts slowly, and ends once that
/// host holds the root, as the child of a launcher that died would hold it. `start` waits on and answers
/// `lifecycle_busy` with the state `running` once the other host has published. A wait that leaves wherever its own
/// child has ended answers `startup_timeout` while the other host is still starting, and fails here.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_whose_own_child_has_ended_waits_on_where_another_child_holds_the_root() {
    if !cfg!(debug_assertions) {
        panic!("a payload unbound by a manifest stages in a debug build alone");
    }
    for (key, reason) in [
        (STARTS_SLOWLY, "lifecycle_busy"),
        (FOREIGN_AND_SLOW, "incompatible_daemon"),
    ] {
        let root = tempfile::tempdir().expect("root");
        let data = root.path().join("data");
        let home = root.path().join("home");
        std::fs::create_dir(&home).expect("home");
        let role = format!("{key}\n{}", data.to_str().expect("data root"));
        std::fs::write(home.join(LAUNCHER_ROLE), role).expect("role");
        let launcher = std::env::current_exe().expect("test binary");
        let payload = payload_with_launcher(&root.path().join("launcher"), &launcher);
        let pid = home.join(OTHER_CHILD_PID);
        let _other = Killed(&data, || std::fs::read_to_string(&pid).ok()?.parse().ok());
        let env = [
            ("HOME", home.to_str().expect("home")),
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000"),
        ];
        let (code, result, _) = run_with(&data, &["start", "--payload-dir", &payload], &env);
        assert_eq!(
            (code, &result["state"], &result["reason"]),
            (1, &Value::from("running"), &Value::from(reason)),
            "{result}"
        );
    }
}

/// Z2 behind an answered handshake: a `stop` that authenticated and whose call stays without an outcome answers as
/// before this change, `shutdown_timeout` with the state `running` and the stop committed, so the publication check
/// passes. A gate holds the command between its handshake and its call while the host is stopped by a signal. A
/// `stop` that reads the call's missing outcome as a handshake with no answer fails the check, and fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_keeps_its_answer_for_a_call_with_no_outcome_behind_an_answered_handshake() {
    let host = TestHost::start("healthy").await;
    let gate = gate_in(host.root.path());
    let gated = [(
        "EIDNARA_SHUTDOWN_CALL_GATE",
        gate.to_str().expect("gate path"),
    )];
    let mut stop = host_command(host.root.path(), &["stop"], &gated)
        .stdout(Stdio::piped())
        .spawn()
        .expect("stop starts");
    let held = hold_at(&gate, &mut stop);
    host.suspend();
    drop(held);
    let (code, result) = answer_of(stop);
    assert_eq!(code, 1, "{result}");
    assert_eq!(
        (&result["state"], &result["reason"]),
        (&Value::from("running"), &Value::from("shutdown_timeout")),
        "{result}"
    );
    let publication = check(&result, "lifecycle.publication").expect("the publication check");
    assert_eq!(
        (&publication["status"], &publication["reason"]),
        (&Value::from("pass"), &Value::from("healthy")),
        "{result}"
    );
}

/// Z1 inside `restart`'s stop phase, gated as its Z1 row: a daemon that answered the command's first handshake and
/// gives the second, its stop's, no answer. A gate holds the command ahead of that connect while the host is stopped
/// by a signal: `shutdown_timeout` with both effects false, the state `running` and the publication check failed,
/// and the daemon still stands. A stop phase that leaves the check passing, or reports the stop committed, fails here.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_answers_a_daemon_that_gives_its_stops_handshake_no_answer_as_a_timeout() {
    let mut host = TestHost::start("healthy").await;
    let gate = gate_in(host.root.path());
    let gated = [
        DevPayload::ENV,
        (
            "EIDNARA_SHUTDOWN_CONNECT_GATE",
            gate.to_str().expect("gate path"),
        ),
    ];
    let payload = DevPayload::new();
    let mut restart = host_command(host.root.path(), &payload.restart(), &gated)
        .stdout(Stdio::piped())
        .spawn()
        .expect("restart starts");
    let held = hold_at(&gate, &mut restart);
    host.suspend();
    let released = Instant::now();
    drop(held);
    let (code, result) = answer_of(restart);
    let result = assert_running_and_failed((code, result, released.elapsed()), "shutdown_timeout");
    assert_no_effects(&result);
    assert_resumed_and_running(&mut host);
}

/// The stated limit of the cleanup stop, pinned, gated as the other start tests: behind this command's own
/// authenticated child and a failed selection commit, a cleanup stop whose handshake gets no answer answers
/// `shutdown_timeout` with the state `running`, and the publication check passes, since the start is committed and
/// the command authenticated that daemon moments before. A gate holds the command ahead of the cleanup stop's connect
/// while the daemon it started is stopped by a signal; resumed, the daemon stops on the next `stop`.
/// A start that was answered for meanwhile, as `SIGUSR1` tells it, ends that daemon as its own child and leaves none.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_whose_cleanup_stop_gets_no_answer_reports_the_daemon_it_started_as_running() {
    if !cfg!(debug_assertions) {
        panic!("a payload unbound by a manifest stages in a debug build alone");
    }
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let real = payload_with_launcher(&root.path().join("real"), Path::new(BIN));
    let gate = gate_in(root.path());
    let daemon = || {
        Some(
            host_runtime::read_connection_file(publication_at(&data))
                .ok()?
                .pid,
        )
    };
    let _started = Killed(&data, daemon);
    for is_told in [false, true] {
        // A daemon that is held hears no `SIGTERM` either, so its end waits out the grace, ten seconds by default.
        let cap = if is_told { "1" } else { "30000" };
        let env = [
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS", cap),
            ("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC", "1"),
            (
                "EIDNARA_SHUTDOWN_CONNECT_GATE",
                gate.to_str().expect("gate path"),
            ),
        ];
        let mut start = host_command(&data, &["start", "--payload-dir", &real], &env)
            .stdout(Stdio::piped())
            .spawn()
            .expect("start starts");
        let held = hold_at(&gate, &mut start);
        let pid = daemon().expect("the daemon the command started has published");
        suspend_process(pid);
        if is_told {
            signal_process(start.id(), rustix::process::Signal::USR1);
        }
        drop(held);
        let (code, result) = answer_of(start);
        if is_told {
            // Looked at ahead of any other command, which could stop the daemon in its place.
            let (_, looked, _) = run_at(&data, "probe");
            assert_eq!(
                (code, &result["reason"], &looked["state"]),
                (1, &Value::from("startup_timeout"), &Value::from("stopped")),
                "{result} {looked}"
            );
            continue;
        }
        signal_process(pid, rustix::process::Signal::CONT);
        let (stop_code, stopped, _) = run_at(&data, "stop");
        assert_eq!(
            (code, &result["state"], &result["reason"]),
            (1, &Value::from("running"), &Value::from("shutdown_timeout")),
            "{result}"
        );
        let publication = check(&result, "lifecycle.publication").expect("the publication check");
        assert_eq!(
            (&publication["status"], &publication["reason"]),
            (&Value::from("pass"), &Value::from("healthy")),
            "{result}"
        );
        assert_eq!(
            (stop_code, &stopped["reason"]),
            (0, &Value::from("stopped")),
            "{stopped}"
        );
    }
}

/// A data root that turns insecure behind a command's first look at it is refused by the command's later check of its
/// namespace in the root's own words. A gate holds `start` and `restart` ahead of that check, under a running daemon,
/// while everybody gets to write the root: each answers `unavailable` with `data_dir_insecure` and
/// `secure_data_directory`, names the root in one line of standard error and commits nothing, and the daemon still
/// stands. A check that drops its error answers `wedged` with nothing on standard error. With that write bit
/// on the managed directory beneath the root instead, each keeps `wedged` and names that directory: a check that lets
/// the root's refusal alone through answers `already_running` there, or goes on to its stop.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_root_that_turns_insecure_ahead_of_the_namespace_check_is_refused_in_its_own_words() {
    use std::os::unix::fs::PermissionsExt;

    let mut host = TestHost::start("healthy").await;
    let root = host.root.path().to_path_buf();
    let gate = gate_in(&root);
    let gated = [
        ("EIDNARA_NAMESPACE_CHECK_GATE", gate.to_str().expect("gate")),
        DevPayload::ENV,
    ];
    let payload = DevPayload::new();
    let set_mode = |directory: &Path, mode| {
        let mode = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(directory, mode).expect("its mode");
    };
    let managed = root.join("eidnara");
    let refused = ["unavailable", "data_dir_insecure", "secure_data_directory"];
    let wedged = ["wedged", "wedged", "inspect_daemon_process"];
    for (directory, words, args) in [
        (&root, refused, &["start"][..]),
        (&root, refused, &payload.restart()),
        (&managed, wedged, &["start"][..]),
        (&managed, wedged, &payload.restart()),
    ] {
        let mut command = host_command(&root, args, &gated)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the command starts");
        let held = hold_at(&gate, &mut command);
        set_mode(directory, 0o777);
        drop(held);
        let output = command.wait_with_output().expect("the command ends");
        set_mode(directory, 0o700);
        let result: Value = serde_json::from_slice(&output.stdout).expect("one JSON line");
        let answered = ["state", "reason", "remediation"].map(|word| result[word].as_str());
        assert_eq!(
            (output.status.code(), answered),
            (Some(1), words.map(Some)),
            "{args:?}: {result}"
        );
        if args[0] == "restart" {
            assert_no_effects(&result);
        }
        let told = String::from_utf8(output.stderr).expect("standard error is UTF-8");
        let named = if directory == &root {
            told.starts_with("eidnara-host: data_dir_insecure: ")
                && told.ends_with(&format!(": {}\n", root.display()))
        } else {
            told.contains(&format!(" at {}: ", directory.display()))
        };
        assert!(named && told.lines().count() == 1, "{args:?}: {told:?}");
    }
    assert_resumed_and_running(&mut host);
}

/// CS2: a daemon whose `host.status` carries a refused commit reads healthy with the check `readiness.kernel` as a
/// warning, also in the block of a failed or a stale sample, ahead of the first sample, and with a cause that the host dropped; beside the latch the result is the latch's, with one entry
/// of that check. A `status` that fails on the member, or that reports both, fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_warns_of_a_refused_commit_and_leaves_the_latchs_result() {
    let status_of = async |block: &Value| {
        let host = TestHost::start(&block.to_string()).await;
        let (code, mut result, _) = host.run("status");
        // Each host has a root of its own.
        let root = result
            .as_object_mut()
            .expect("an object")
            .remove("data_root");
        assert_eq!(root, Some(named(host.root.path())));
        (code, result)
    };
    let refused = fixture_block("kernel_commit_refused_for_storage");
    let mut without_cause = refused.clone();
    let members = without_cause.as_object_mut().expect("an object");
    members.remove("commit_refusal_cause").expect("a cause");
    let mut starting = serde_json::json!({"kernel_state": "starting", "sampled_at_ms": null});
    let mut unavailable = fixture_block("kernel_unavailable");
    let mut latched = fixture_block("kernel_ingestion_fail_closed");
    let latch_alone = status_of(&latched).await;
    for block in [&mut starting, &mut unavailable, &mut latched] {
        for member in ["commit_refused_for_storage", "commit_refusal_cause"] {
            block[member] = refused[member].clone();
        }
    }
    for block in [&refused, &without_cause, &starting, &unavailable] {
        let (code, result) = status_of(block).await;
        assert_eq!(code, 0, "{result}");
        let words = ["ok", "state", "reason", "remediation"].map(|word| result[word].clone());
        let healthy = serde_json::json!([true, "running", "healthy", null]);
        assert_eq!(Value::from(words.to_vec()), healthy, "{result}");
        let checks = [
            "lifecycle.fences",
            "lifecycle.publication",
            "readiness.kernel",
        ];
        assert_eq!(check_ids(&result), checks);
        assert_eq!(
            check(&result, "readiness.kernel"),
            Some(&serde_json::json!({
                "id": "readiness.kernel",
                "status": "warn",
                "reason": "kernel_commit_refused_for_storage",
                "remediation": "inspect_storage",
            }))
        );
    }
    assert_eq!(status_of(&latched).await, latch_alone);
}

/// `status` reads the first store's state and the Kernel store's reason from the daemon's reply. A first store
/// that did not open fails the result, ahead of a latched artifact store, whose check stands beside it; one that is
/// opening warns; a Kernel store this build cannot use fails it. An open store, a reply with no `storage_state`, as an
/// earlier version's daemon may send, and a Kernel store unavailable with the reason `store_unavailable` leave the
/// answer of a daemon that serves. The table names each row that differs, so a `status` that adds a check to every
/// reply, reads a missing state as `unavailable`, or fails on every unavailable kernel block shows as those rows alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_reads_the_stores_state_beside_the_kernel_block() {
    let healthy = fixture_block("healthy");
    let latched = fixture_block("kernel_ingestion_fail_closed");
    let mut store_unavailable = fixture_block("kernel_unavailable");
    assert_eq!(store_unavailable["unavailable_reason"], "store_unavailable");
    // An open that failed publishes its block ahead of any sample, so the two blocks differ in the reason alone.
    store_unavailable["sampled_at_ms"] = Value::Null;
    let mut store_unsupported = store_unavailable.clone();
    store_unsupported["unavailable_reason"] = "store_unsupported".into();

    let expected_check = |id: &str, status: &str, reason: &str, remediation: Option<&str>| serde_json::json!({"id": id, "status": status, "reason": reason, "remediation": remediation});
    let inspect = Some("inspect_storage");
    let did_not_open = expected_check("readiness.storage", "fail", "storage_unavailable", inspect);
    let opening = expected_check(
        "readiness.storage",
        "warn",
        "storage_starting",
        Some("wait_and_retry"),
    );
    let latch = expected_check(
        "readiness.kernel",
        "fail",
        "kernel_ingestion_fail_closed",
        Some("run_daemon_restart"),
    );
    let unusable = expected_check("readiness.kernel", "fail", "kernel_unavailable", inspect);
    let serves = (0, "healthy", None);
    let no_store = (1, "storage_unavailable", inspect);
    let no_kernel = (1, "kernel_unavailable", inspect);
    // The reply's `storage_state` and kernel block; the exit code, reason and remedy; the checks behind the lifecycle's.
    let rows = [
        (
            Some("unavailable"),
            &healthy,
            no_store,
            vec![did_not_open.clone()],
        ),
        (Some("starting"), &healthy, serves, vec![opening.clone()]),
        (Some("ready"), &healthy, serves, vec![]),
        (None, &healthy, serves, vec![]),
        (
            Some("unavailable"),
            &latched,
            no_store,
            vec![latch.clone(), did_not_open],
        ),
        (Some("ready"), &store_unsupported, no_kernel, vec![unusable]),
        (Some("ready"), &store_unavailable, serves, vec![]),
        // The opening store's warning is found first and leaves the result to the latch's failure.
        (
            Some("starting"),
            &latched,
            (
                1,
                "kernel_ingestion_fail_closed",
                Some("run_daemon_restart"),
            ),
            vec![latch, opening],
        ),
    ];
    let mut differing = Vec::new();
    for (row, (storage_state, kernel, (exit, reason, remediation), added)) in (1..).zip(rows) {
        let mut metrics = serde_json::json!({"kernel": kernel});
        if let Some(state) = storage_state {
            metrics["storage_state"] = state.into();
        }
        let host = TestHost::start(&metrics.to_string()).await;
        let (code, result, _) = host.run("status");
        let mut checks = vec![
            expected_check("lifecycle.fences", "pass", "healthy", None),
            expected_check("lifecycle.publication", "pass", "healthy", None),
        ];
        checks.extend(added);
        let expected = serde_json::json!([exit, exit == 0, "running", reason, remediation, checks]);
        let answered = serde_json::json!([
            code,
            result["ok"],
            result["state"],
            result["reason"],
            result["remediation"],
            result["checks"],
        ]);
        if answered != expected {
            differing.push(format!(
                "row {row}: answered {answered}, expected {expected}"
            ));
        }
    }
    assert!(differing.is_empty(), "{}", differing.join("\n"));
}

/// Every entry under `root` with its size and modification time, in path order. A directory's time moves when an
/// entry is added to it or removed from it.
fn entries_under(root: &Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    let mut entries = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(path) = pending.pop() {
        let metadata = std::fs::symlink_metadata(&path).expect("an entry's metadata");
        if metadata.is_dir() {
            for entry in std::fs::read_dir(&path).expect("a directory's entries") {
                pending.push(entry.expect("a directory's entry").path());
            }
        }
        let modified = metadata.modified().expect("an entry's modification time");
        entries.push((path, metadata.len(), modified));
    }
    entries.sort();
    entries
}

/// The connections the host has activated since it started, as its `host.status` counts them for `client`, whose own
/// connection is one of them.
async fn activated_connections(client: &host_runtime::Client) -> u64 {
    let status = client.host_status().await.expect("host.status");
    status.shared_memory["activation"]["completed"]
        .as_u64()
        .expect("host.status counts activated connections")
}

/// I3 and I4: `status` stores nothing and asks over one connection. Around one `status` that read the reply of a host
/// whose first store is open, is opening or did not open, each entry under the data root keeps its size and its time,
/// and the host has activated one connection more, the query's. The controls: a second client of the test's raises
/// the count by one more, and a file written beside the publication shows in the entries. A `status` that records its
/// answer under the data root, or that asks again over a second connection while the store is opening, fails here. A
/// second request on the query's own connection does not show, since the host counts its connections and not their
/// requests.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_stores_nothing_and_opens_one_connection() {
    let healthy = fixture_block("healthy");
    for state in ["ready", "starting", "unavailable"] {
        let metrics = serde_json::json!({"storage_state": state, "kernel": healthy});
        let host = TestHost::start(&metrics.to_string()).await;
        let publication = publication_at(host.root.path());
        let connect = || async {
            let client = host_runtime::Client::connect(&publication).await;
            client.expect("a client of the test connects")
        };
        let observer = connect().await;
        let entries = entries_under(host.root.path());
        let activated = activated_connections(&observer).await;
        let (_, result, _) = host.run("status");
        assert_eq!(
            check(&result, "readiness.transport"),
            None,
            "{state}: `status` read no reply and answered {result}"
        );
        assert_eq!(
            entries_under(host.root.path()),
            entries,
            "{state}: `status` changed an entry under the data root and answered {result}"
        );
        assert_eq!(
            activated_connections(&observer).await,
            activated + 1,
            "{state}: the connections that `status` opened, which answered {result}"
        );

        let second = connect().await;
        assert_eq!(
            activated_connections(&second).await,
            activated + 2,
            "{state}: a second client's connection is not counted"
        );
        std::fs::write(publication.with_file_name("left-behind"), b"")
            .expect("a file beside the publication");
        assert_ne!(
            entries_under(host.root.path()),
            entries,
            "{state}: a file written beside the publication does not show"
        );
        for client in [observer, second] {
            client.close().await.expect("a client of the test closes");
        }
    }
}
