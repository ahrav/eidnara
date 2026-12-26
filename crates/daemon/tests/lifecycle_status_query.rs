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
const SLOW_START: Duration = Duration::from_secs(2);
/// The arguments under which this binary runs as a test host.
const HOST_ARGS: [&str; 4] = [
    "--exact",
    "status_query_test_host_reexecuted_by_the_parent",
    "--nocapture",
    "--test-threads=1",
];
/// The file in the home directory of a `start` that makes this binary, run as its payload's launcher, the launcher
/// of another child: it holds the data root, and the launcher writes that child's process id beside it.
const LAUNCHER_ROLE: &str = "launcher-of-another-child";
const OTHER_CHILD_PID: &str = "other-child-pid";

/// The recorded block keyed `key`; `healthy-before-the-member` is the healthy block with the members of the latch and
/// of a refused commit removed, as a daemon of an earlier version reports it, the host that holds its status reports the healthy block, and the host
/// of an unsupported version the latched one.
fn fixture_block(key: &str) -> Value {
    // A key that is a JSON object is the block itself: one a test's own daemon reported, or a recorded one a test changed.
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

/// A host whose only work is to report one kernel block as the `context` component's health, `start_delay` behind
/// taking its root.
struct BlockHost {
    block: Value,
    start_delay: Duration,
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
        HealthReport {
            status: HealthStatus::Ok,
            detail: None,
            metrics: Some(serde_json::json!({"components": {"context": {
                "status": "ok",
                "metrics": {"storage_state": "ready", "kernel": self.block},
            }}})),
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
        block: fixture_block(&key),
        start_delay: if key == STARTS_SLOWLY {
            SLOW_START
        } else {
            Duration::ZERO
        },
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
    let root = PathBuf::from(String::from_utf8(root).expect("a UTF-8 data root"));
    std::io::copy(&mut std::io::stdin(), &mut std::io::sink()).expect("the startup envelope");
    let other = Command::new(std::env::current_exe().expect("test binary"))
        .args(HOST_ARGS)
        .env(CHILD_BLOCK, STARTS_SLOWLY)
        .env(CHILD_ROOT, &root)
        .stdin(Stdio::null())
        .spawn()
        .expect("the other child spawns");
    let pid = role.expect("the role file").with_file_name(OTHER_CHILD_PID);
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
                        status.metrics["components"]["context"]["metrics"]["kernel"]
                            == fixture_block(key)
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

/// I1: an answer with no latch adds no check, so `status` prints what `probe` prints, byte for byte, for a healthy
/// daemon, for each recorded block whose readiness reason is a warning of another kind, for a block that lacks the
/// member, as a daemon of an earlier version sends it, and for an unavailable kernel, whose block carries no facts. A
/// query that reads a missing member as latched, or as no usable reply, fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_of_a_daemon_with_no_latch_prints_what_probe_prints() {
    for key in [
        "healthy",
        "kernel_lagging",
        "kernel_capacity_warn_artifact",
        "no_required_consumer",
        "healthy-before-the-member",
        "kernel_unavailable",
    ] {
        let host = TestHost::start(key).await;
        let (status_code, status, _) = host.run("status");
        let (probe_code, probed, _) = host.run("probe");
        assert_eq!((status_code, probe_code), (0, 0), "{key}: {status}");
        assert_eq!(status, probed, "{key}");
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
/// and a failed call read as a reply with no latch prints no check: each fails here.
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

/// Where the probe finds no compatible running daemon `status` makes no query and prints what `probe` prints. At a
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
    assert_eq!((status_code, &status), (probe_code, &probed));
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
    assert_eq!((status_code, &status), (probe_code, &probed));
}

/// A restart that brings its payload is the way from another build's daemon to this build's.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_with_a_payload_puts_this_build_in_the_place_of_another_wires_daemon() {
    let host = TestHost::start(&format!("{WIRE}{}", "0".repeat(64))).await;
    let payload = DevPayload::new();
    let env = [DevPayload::ENV, ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")];
    let publication = publication_at(host.root.path());
    let _started = Killed(|| Some(host_runtime::read_connection_file(&publication).ok()?.pid));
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
}

/// L1 behind the first sample: a daemon's own store, latched by one failed file sync and sampled once, keeps the latch
/// in its kernel block where that block goes stale and where the next sample fails on a shard the usage walk cannot
/// open, and `status` of a host that serves either block fails. A block that drops the member with its facts fails.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_fails_on_a_latched_store_whose_sample_failed_or_went_stale() {
    let data = tempfile::tempdir().expect("data");
    let descriptor = daemon::dev_descriptor_at(data.path().to_str().expect("a UTF-8 path"));
    let handler = daemon::Handler::new();
    handler.disable_kernel_sampler_for_test();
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
    let publication = publication_at(host.root.path());
    let bytes = std::fs::read(&publication).expect("the publication");
    let mut info: Value = serde_json::from_slice(&bytes).expect("a JSON publication");
    let first = info["key"][0].as_u64().expect("a key byte");
    info["key"][0] = Value::from((first + 1) % 256);
    std::fs::write(&publication, info.to_string()).expect("the publication is rewritten");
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

/// A host with the module that a run of the daemon calls. It counts the routes that stand and runs no model: each request
/// fails, with the sign-in of its route as the code of the error. The client keeps that code and drops the message.
struct RunHost {
    routes: Arc<AtomicUsize>,
    sign_ins: Mutex<HashMap<RouteHandle, String>>,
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

/// The daemon's own runs find a connection while sixteen clients have theirs, and they share one, so a second run needs no
/// second place. Each is served under its own sign-in there, whichever other ones are on the connection or have been. A run
/// that ends or is dropped takes its own routes along and leaves the others theirs, and the last one gives the place back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daemons_runs_share_one_connection_beside_those_of_sixteen_clients() {
    use daemon::history_summarizer_producer::{
        HistorySummarizerProducer, HistorySummarizerProducerConfig, OwnConnection,
    };
    let root = tempfile::tempdir().expect("root");
    let root = root.path();
    let routes = Arc::new(AtomicUsize::new(0));
    let handler = RunHost {
        routes: Arc::clone(&routes),
        sign_ins: Mutex::default(),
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
    let run = |own: &OwnConnection, index: usize| {
        let config = HistorySummarizerProducerConfig {
            credential_fingerprints: [("anthropic".to_owned(), sign_in(index))].into(),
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

/// A `stop` at a daemon whose connections are all taken says so and stops nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_says_that_each_connection_of_the_daemon_is_taken() {
    let mut host = TestHost::start("healthy").await;
    let clients = take_each_connection(host.root.path()).await;
    assert_full(host.run("stop"));
    assert_standing(&mut host);
    drop(clients);
}

/// So do `start`, which a terminal runs ahead of its first message, and `restart`, with both effects false. Gated as
/// the other tests of the two.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_and_restart_say_that_each_connection_of_the_daemon_is_taken() {
    let mut host = TestHost::start("healthy").await;
    let clients = take_each_connection(host.root.path()).await;
    assert_full(host.run("start"));
    assert_no_effects(&assert_full(restart_with_dev_payload(&host)));
    assert_standing(&mut host);
    drop(clients);
}

/// A `start` whose own daemon has no connection left by the time that it asks leaves that daemon to those who took
/// them and answers `started`: the daemon said so behind a proof that holds. A gate holds the command between the spawn
/// and its first connect, while a client takes each connection. Where its selection cannot be stored either, it ends
/// what it started, which it can ask for nothing. A wait that reads a full daemon as one that has not published ends it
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
        let _started = Killed(daemon);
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
        drop(clients);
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

/// Kills, when dropped, the process whose id the closure reads: a daemon that is no child of this test, wherever
/// the test ends.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
struct Killed<F: Fn() -> Option<u32>>(F);

#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
impl<F: Fn() -> Option<u32>> Drop for Killed<F> {
    fn drop(&mut self) {
        let pid = (self.0)().and_then(|pid| i32::try_from(pid).ok());
        if let Some(pid) = pid.and_then(rustix::process::Pid::from_raw) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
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
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let home = root.path().join("home");
    std::fs::create_dir(&home).expect("home");
    std::fs::write(home.join(LAUNCHER_ROLE), data.to_str().expect("data root")).expect("role");
    let launcher = std::env::current_exe().expect("test binary");
    let payload = payload_with_launcher(&root.path().join("launcher"), &launcher);
    let pid = home.join(OTHER_CHILD_PID);
    let _other = Killed(|| std::fs::read_to_string(&pid).ok()?.parse().ok());
    let env = [
        ("HOME", home.to_str().expect("home")),
        ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000"),
    ];
    let (code, result, _) = run_with(&data, &["start", "--payload-dir", &payload], &env);
    assert_eq!(
        (code, &result["state"], &result["reason"]),
        (1, &Value::from("running"), &Value::from("lifecycle_busy")),
        "{result}"
    );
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
    let env = [
        ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000"),
        ("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC", "1"),
        (
            "EIDNARA_SHUTDOWN_CONNECT_GATE",
            gate.to_str().expect("gate path"),
        ),
    ];
    let daemon = || {
        Some(
            host_runtime::read_connection_file(publication_at(&data))
                .ok()?
                .pid,
        )
    };
    let _started = Killed(daemon);
    let mut start = host_command(&data, &["start", "--payload-dir", &real], &env)
        .stdout(Stdio::piped())
        .spawn()
        .expect("start starts");
    let held = hold_at(&gate, &mut start);
    let pid = daemon().expect("the daemon the command started has published");
    suspend_process(pid);
    drop(held);
    let (code, result) = answer_of(start);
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
        assert!(
            told.contains(&format!(" at {}: ", directory.display())) && told.lines().count() == 1,
            "{args:?}: {told:?}"
        );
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
        let (code, result, _) = host.run("status");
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
}    let successor = || host_runtime::read_connection_file(&publication).ok();
    let _started = Killed(|| successor().map(|file| file.pid));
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

/// I1: an answer with no latch adds no check, so `status` prints what `probe` prints, byte for byte, for a healthy
/// daemon, for each recorded block whose readiness reason is a warning of another kind, for a block that lacks the
/// member, as a daemon of an earlier version sends it, and for an unavailable kernel, whose block carries no facts. A
/// query that reads a missing member as latched, or as no usable reply, fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_of_a_daemon_with_no_latch_prints_what_probe_prints() {
    for key in [
        "healthy",
        "kernel_lagging",
        "kernel_capacity_warn_artifact",
        "no_required_consumer",
        "healthy-before-the-member",
        "kernel_unavailable",
    ] {
        let host = TestHost::start(key).await;
        let (status_code, status, _) = host.run("status");
        let (probe_code, probed, _) = host.run("probe");
        assert_eq!((status_code, probe_code), (0, 0), "{key}: {status}");
        assert_eq!(status, probed, "{key}");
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
/// and a failed call read as a reply with no latch prints no check: each fails here.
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

/// Where the probe finds no compatible running daemon `status` makes no query and prints what `probe` prints. At a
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
    assert_eq!((status_code, &status), (probe_code, &probed));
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
    assert_eq!((status_code, &status), (probe_code, &probed));
}

/// A restart that brings its payload is the way from another build's daemon to this build's.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_restart_with_a_payload_puts_this_build_in_the_place_of_another_wires_daemon() {
    let host = TestHost::start(&format!("{WIRE}{}", "0".repeat(64))).await;
    let payload = DevPayload::new();
    let env = [DevPayload::ENV, ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")];
    let publication = publication_at(host.root.path());
    let _started = Killed(|| Some(host_runtime::read_connection_file(&publication).ok()?.pid));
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
}

/// L1 behind the first sample: a daemon's own store, latched by one failed file sync and sampled once, keeps the latch
/// in its kernel block where that block goes stale and where the next sample fails on a shard the usage walk cannot
/// open, and `status` of a host that serves either block fails. A block that drops the member with its facts fails.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn status_fails_on_a_latched_store_whose_sample_failed_or_went_stale() {
    let data = tempfile::tempdir().expect("data");
    let descriptor = daemon::dev_descriptor_at(data.path().to_str().expect("a UTF-8 path"));
    let handler = daemon::Handler::new();
    handler.disable_kernel_sampler_for_test();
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
    let publication = publication_at(host.root.path());
    let bytes = std::fs::read(&publication).expect("the publication");
    let mut info: Value = serde_json::from_slice(&bytes).expect("a JSON publication");
    let first = info["key"][0].as_u64().expect("a key byte");
    info["key"][0] = Value::from((first + 1) % 256);
    std::fs::write(&publication, info.to_string()).expect("the publication is rewritten");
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

/// A host with the module that a run of the daemon calls. It counts the routes that stand and runs no model: each request
/// fails, with the sign-in of its route as the code of the error. The client keeps that code and drops the message.
struct RunHost {
    routes: Arc<AtomicUsize>,
    sign_ins: Mutex<HashMap<RouteHandle, String>>,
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

/// The daemon's own runs find a connection while sixteen clients have theirs, and they share one, so a second run needs no
/// second place. Each is served under its own sign-in there, whichever other ones are on the connection or have been. A run
/// that ends or is dropped takes its own routes along and leaves the others theirs, and the last one gives the place back.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_daemons_runs_share_one_connection_beside_those_of_sixteen_clients() {
    use daemon::history_summarizer_producer::{
        HistorySummarizerProducer, HistorySummarizerProducerConfig, OwnConnection,
    };
    let root = tempfile::tempdir().expect("root");
    let root = root.path();
    let routes = Arc::new(AtomicUsize::new(0));
    let handler = RunHost {
        routes: Arc::clone(&routes),
        sign_ins: Mutex::default(),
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
    let run = |own: &OwnConnection, index: usize| {
        let config = HistorySummarizerProducerConfig {
            credential_fingerprints: [("anthropic".to_owned(), sign_in(index))].into(),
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

/// A `stop` at a daemon whose connections are all taken says so and stops nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_says_that_each_connection_of_the_daemon_is_taken() {
    let mut host = TestHost::start("healthy").await;
    let clients = take_each_connection(host.root.path()).await;
    assert_full(host.run("stop"));
    assert_standing(&mut host);
    drop(clients);
}

/// So do `start`, which a terminal runs ahead of its first message, and `restart`, with both effects false. Gated as
/// the other tests of the two.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_and_restart_say_that_each_connection_of_the_daemon_is_taken() {
    let mut host = TestHost::start("healthy").await;
    let clients = take_each_connection(host.root.path()).await;
    assert_full(host.run("start"));
    assert_no_effects(&assert_full(restart_with_dev_payload(&host)));
    assert_standing(&mut host);
    drop(clients);
}

/// A `start` whose own daemon has no connection left by the time that it asks leaves that daemon to those who took
/// them and answers `started`: the daemon said so behind a proof that holds. A gate holds the command between the spawn
/// and its first connect, while a client takes each connection. Where its selection cannot be stored either, it ends
/// what it started, which it can ask for nothing. A wait that reads a full daemon as one that has not published ends it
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
        let _started = Killed(daemon);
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
        drop(clients);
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

/// Kills, when dropped, the process whose id the closure reads: a daemon that is no child of this test, wherever
/// the test ends.
#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
struct Killed<F: Fn() -> Option<u32>>(F);

#[cfg(all(target_arch = "x86_64", target_env = "gnu"))]
impl<F: Fn() -> Option<u32>> Drop for Killed<F> {
    fn drop(&mut self) {
        let pid = (self.0)().and_then(|pid| i32::try_from(pid).ok());
        if let Some(pid) = pid.and_then(rustix::process::Pid::from_raw) {
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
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
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let home = root.path().join("home");
    std::fs::create_dir(&home).expect("home");
    std::fs::write(home.join(LAUNCHER_ROLE), data.to_str().expect("data root")).expect("role");
    let launcher = std::env::current_exe().expect("test binary");
    let payload = payload_with_launcher(&root.path().join("launcher"), &launcher);
    let pid = home.join(OTHER_CHILD_PID);
    let _other = Killed(|| std::fs::read_to_string(&pid).ok()?.parse().ok());
    let env = [
        ("HOME", home.to_str().expect("home")),
        ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000"),
    ];
    let (code, result, _) = run_with(&data, &["start", "--payload-dir", &payload], &env);
    assert_eq!(
        (code, &result["state"], &result["reason"]),
        (1, &Value::from("running"), &Value::from("lifecycle_busy")),
        "{result}"
    );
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
    let env = [
        ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000"),
        ("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC", "1"),
        (
            "EIDNARA_SHUTDOWN_CONNECT_GATE",
            gate.to_str().expect("gate path"),
        ),
    ];
    let daemon = || {
        Some(
            host_runtime::read_connection_file(publication_at(&data))
                .ok()?
                .pid,
        )
    };
    let _started = Killed(daemon);
    let mut start = host_command(&data, &["start", "--payload-dir", &real], &env)
        .stdout(Stdio::piped())
        .spawn()
        .expect("start starts");
    let held = hold_at(&gate, &mut start);
    let pid = daemon().expect("the daemon the command started has published");
    suspend_process(pid);
    drop(held);
    let (code, result) = answer_of(start);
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
        assert!(
            told.contains(&format!(" at {}: ", directory.display())) && told.lines().count() == 1,
            "{args:?}: {told:?}"
        );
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
        let (code, result, _) = host.run("status");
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
