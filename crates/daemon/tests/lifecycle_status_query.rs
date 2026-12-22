//! `eidnara-host status` asks a running daemon's `host.status` once, and `probe` asks nothing.
//!
//! The daemon here is a test host: this binary, re-executed as a child, runs a `host-runtime` host at a private data
//! root whose health carries one recorded kernel block of `tests/fixtures/kernel-health-blocks.json`. A host stopped
//! by `SIGSTOP` holds its fences and its publication and answers nothing, which is a daemon that does not answer; a
//! host told to hold `host.status` authenticates a client and then leaves that one request unanswered.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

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

/// The recorded block keyed `key`; `healthy-before-the-member` is the healthy block with the latch's member removed, as
/// a daemon of an earlier version reports it, the host that holds its status reports the healthy block, and the host
/// of an unsupported version the latched one.
fn fixture_block(key: &str) -> Value {
    // A key that is a JSON object is the block itself, as a test's own daemon reported it.
    if let Ok(block @ Value::Object(_)) = serde_json::from_str(key) {
        return block;
    }
    if key == HOLDS_STATUS {
        return fixture_block("healthy");
    }
    if key == UNSUPPORTED_AND_LATCHED {
        return fixture_block("kernel_ingestion_fail_closed");
    }
    if key == "healthy-before-the-member" {
        let mut block = fixture_block("healthy");
        block
            .as_object_mut()
            .expect("an object")
            .remove("artifact_ingestion_fail_closed")
            .expect("the healthy block carries the member");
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

/// A host whose only work is to report one kernel block as the `context` component's health.
struct BlockHost {
    block: Value,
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
        Ok(())
    }

    async fn bind(
        &self,
        _route: RouteHandle,
        _target: RouteTarget,
        _identity: RouteIdentity,
    ) -> BindOutcome {
        BindOutcome::Accept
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
    };
    let daemon_ver = if key == UNSUPPORTED_AND_LATCHED {
        "eidnara-host/0.0.9"
    } else {
        daemon::release_contract::DAEMON_VERSION
    };
    let config = HostConfig {
        data_dir: Some(root),
        daemon_ver: daemon_ver.to_owned(),
        ..HostConfig::default()
    };
    tokio::runtime::Runtime::new()
        .expect("runtime")
        .block_on(host_runtime::run(handler, config, CancellationToken::new()))
        .expect("the test host runs until it is killed");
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
            .args([
                "--exact",
                "status_query_test_host_reexecuted_by_the_parent",
                "--nocapture",
                "--test-threads=1",
            ])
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
        let pid = rustix::process::Pid::from_raw(i32::try_from(self.child.id()).expect("pid"))
            .expect("nonzero pid");
        rustix::process::kill_process(pid, signal).expect("signal reaches the test host");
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

fn run_at(root: &Path, command: &str) -> (i32, Value, Duration) {
    let started = Instant::now();
    let output = Command::new(BIN)
        .arg(command)
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stdin(Stdio::null())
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
