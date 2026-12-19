//! Dev-mode lifecycle tests require exact KTD12 result shapes.

#![cfg(unix)]

mod support;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
//
// Published daemons require ModelExecution.
// ModelExecution verifies process identity through `/proc` before initializing.
// ModelExecution cannot initialize outside environments that provide `/proc`, so spawned daemons cannot publish there.
//
// Lifecycle path walks open every component with `O_NOFOLLOW`.
// Each isolated data root lives under the per-user temporary directory.
// On macOS, the per-user temporary directory resolves through `/var`.
// Because `/var` is a symlink to `private/var`, `O_NOFOLLOW` rejects the root itself.
// The read-only probe reports the root-symlink refusal as `wedged`/`wedged`.
// Coordination-lock openers report the root-symlink refusal as `wedged`/`internal_error`.
// The root-symlink refusal overrides the state described by the root contents.
//
// Linux-gated tests require a published daemon or an observed lifecycle state; argument-parsing and version-metadata tests resolve no data root and remain portable.
// Tests that start or restart a daemon are gated to the release contract's supported target (`linux-x64-gnu`, mirroring `build_target`); on any other Linux host `start` reports `unsupported_platform` before touching the root, which `start_on_an_unsupported_target_reports_unsupported_platform_without_effects` checks.
#[cfg(target_os = "linux")]
use std::os::unix::fs::PermissionsExt;
#[cfg(target_os = "linux")]
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

use daemon::release_contract::RELEASE_CONTRACT_JSON;
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
/// Debug-build daemons on loaded CI hosts can exceed the 3s spawn/publication/auth phase cap.
/// `EIDNARA_HOST_TEST_PHASE_CAP_MS` widens only phase caps.
/// The 60s aggregate cap still applies.
const PHASE_CAP_MS: &str = "30000";
/// Wall-clock budget for in-test waits on daemon-side transitions, aligned with the widened phase cap.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const BUDGET: Duration = Duration::from_secs(30);

/// Pinned digests of the committed release files, restated from `release_contract_tests` so the
/// binary's metadata output is checked against an independent literal instead of the same embedded string.
const RELEASE_CONTRACT_SHA256: &str =
    "1ef297aa11f70e4d715d93ca0d82047082272d92f15e13b4f1862fbfb131d6af";
const PRODUCTION_INPUTS_LOCK_SHA256: &str =
    "95692175a030e0e30fb5389c0b2f5a637b8aed1dfb9314dec5545aa2178ba39b";

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn release_contract() -> Value {
    serde_json::from_str(RELEASE_CONTRACT_JSON).expect("release contract JSON")
}

struct CliOutput {
    code: i32,
    stdout: String,
    stderr: String,
}

#[cfg(target_os = "linux")]
impl CliOutput {
    fn json(&self) -> Value {
        let mut lines = self.stdout.lines();
        let line = lines.next().unwrap_or_else(|| {
            panic!(
                "expected one JSON line, got empty stdout; stderr: {}",
                self.stderr
            )
        });
        assert_eq!(lines.next(), None, "exactly one stdout line expected");
        serde_json::from_str(line).expect("stdout line parses as JSON")
    }
}

fn run(root: &Path, args: &[&str]) -> CliOutput {
    run_with_envelope(root, args, None)
}

fn run_with_envelope(root: &Path, args: &[&str], envelope: Option<&Value>) -> CliOutput {
    run_with_envelope_and_env(root, args, envelope, &[])
}

fn run_with_envelope_and_env(
    root: &Path,
    args: &[&str],
    envelope: Option<&Value>,
    env: &[(&str, &str)],
) -> CliOutput {
    let mut child = cli_command(root, args, env)
        .spawn()
        .expect("eidnara-host spawns");
    if let Some(envelope) = envelope {
        let bytes = serde_json::to_vec(envelope).expect("launcher envelope serializes");
        child
            .stdin
            .take()
            .expect("launcher stdin")
            .write_all(&bytes)
            .expect("launcher envelope writes");
    }
    cli_output(child.wait_with_output().expect("eidnara-host exits"))
}

fn cli_command(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut command = Command::new(BIN);
    command
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in env {
        command.env(name, value);
    }
    command
}

fn cli_output(output: std::process::Output) -> CliOutput {
    CliOutput {
        code: output
            .status
            .code()
            .expect("eidnara-host exits with a code"),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    }
}

#[cfg(target_os = "linux")]
fn assert_result(value: &Value, command: &str, ok: bool, state: &str, reason: &str) {
    assert_eq!(value["schema"], "eidnara.daemon/v1");
    assert_eq!(value["command"], command);
    assert_eq!(value["ok"], ok);
    assert_eq!(value["state"], state);
    assert_eq!(value["reason"], reason);
    let checks = value["checks"].as_array().expect("checks array");
    let ids: Vec<&str> = checks
        .iter()
        .map(|check| check["id"].as_str().expect("check id"))
        .collect();
    // `finish` always appends `lifecycle.fences` and `lifecycle.publication`, so no emitted result has fewer than two checks.
    assert!(
        ids.len() >= 2,
        "every lifecycle result carries the two lifecycle checks: {ids:?}"
    );
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "check IDs must be lexicographically sorted");
    assert_eq!(
        value["versions"]["release"],
        daemon::release_contract::RELEASE_VERSION
    );
}

#[cfg(target_os = "linux")]
fn effects(value: &Value) -> (bool, bool) {
    (
        value["effects"]["stop_committed"]
            .as_bool()
            .expect("stop_committed"),
        value["effects"]["start_committed"]
            .as_bool()
            .expect("start_committed"),
    )
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn write_payload(dir: &Path) {
    std::fs::create_dir_all(dir.join("bin")).expect("payload bin dir");
    std::fs::write(dir.join("bin/tool"), b"#dev-binary-bytes").expect("payload tool");
    std::fs::set_permissions(dir.join("bin/tool"), std::fs::Permissions::from_mode(0o700))
        .expect("payload tool mode");
    std::fs::write(dir.join("notices.txt"), b"dev notices").expect("payload notices");
}

/// Dev payloads launch through `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC`, a gate compiled only into debug builds.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn require_debug_build() {
    if !cfg!(debug_assertions) {
        panic!(
            "dev-payload lifecycle tests need a debug build: the self-exec gate is compiled out in release"
        );
    }
}

#[cfg(target_os = "linux")]
fn coordination_dir(root: &Path) -> PathBuf {
    root.join(host_runtime::COORDINATION_DIR_NAME)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn daemon_id(root: &Path) -> [u8; 16] {
    let publication = host_runtime::runtime_dir_path(Some(root))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    host_runtime::read_connection_file(publication)
        .expect("connection file")
        .daemon_id
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn try_flock_exclusive(path: &Path) -> bool {
    support::flock::try_exclusive(path)
}

/// Stops an active daemon on drop so failed assertions do not leak it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
struct DaemonJanitor {
    root: PathBuf,
    active: bool,
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
impl Drop for DaemonJanitor {
    fn drop(&mut self) {
        if self.active {
            let _ = stop_until_stopped(&self.root);
        }
    }
}

/// `BUDGET` limits retry decisions; a `stop` invocation can finish after the deadline. The loop retries `stop` after
/// `connection_limit` or `authentication_failed`; both reasons indicate refusal before the shutdown request.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn stop_until_stopped(root: &Path) -> CliOutput {
    let deadline = Instant::now() + BUDGET;
    loop {
        let out = run(root, &["stop"]);
        let reason = out
            .stdout
            .lines()
            .next()
            .and_then(|line| serde_json::from_str::<Value>(line).ok())
            .and_then(|value| value["reason"].as_str().map(str::to_owned));
        let refused_before_request = matches!(
            reason.as_deref(),
            Some("connection_limit" | "authentication_failed")
        );
        if !refused_before_request || Instant::now() >= deadline {
            return out;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn usage_errors_exit_2_with_no_lifecycle_call() {
    let root = tempfile::tempdir().expect("root");
    let cases: &[&[&str]] = &[
        &[],
        &["bogus"],
        &["start", "extra"],
        &["stop", "--payload-dir", "x"],
        &["start", "--payload-dir"],
        &["start", "--payload-dir", "a", "--payload-dir", "b"],
        &["probe", "--version"],
        &["search"],
        &["search", "bogus"],
        &["search", "recover"],
        &["search", "abandon", "--operator", "op"],
    ];
    for args in cases {
        let out = run(root.path(), args);
        assert_eq!(out.code, 2, "args {args:?} must be a usage error");
        assert!(
            out.stdout.is_empty(),
            "usage errors emit no lifecycle object: {args:?}"
        );
        assert!(!out.stderr.is_empty(), "usage errors explain on stderr");
    }
    assert!(
        std::fs::read_dir(root.path()).unwrap().next().is_none(),
        "usage errors must not touch the filesystem"
    );
}

#[test]
fn version_and_release_info_are_side_effect_free() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");

    let version = run(&data, &["--version"]);
    assert_eq!(version.code, 0);
    assert_eq!(
        version.stdout,
        format!(
            "eidnara-host {} ({})\n",
            daemon::release_contract::RELEASE_VERSION,
            daemon::release_contract::DAEMON_VERSION
        )
    );

    let info = run(&data, &["release-info"]);
    assert_eq!(info.code, 0);
    assert_eq!(
        sha256_hex(info.stdout.trim_end().as_bytes()),
        RELEASE_CONTRACT_SHA256,
        "release-info must print the committed contract byte for byte"
    );

    let inputs = run(&data, &["input-lock-digest"]);
    assert_eq!(inputs.code, 0);
    assert_eq!(inputs.stdout.trim(), PRODUCTION_INPUTS_LOCK_SHA256);

    let profile = run(&data, &["build-profile"]);
    assert_eq!(profile.code, 0);
    assert_eq!(
        profile.stdout,
        if cfg!(debug_assertions) {
            "debug\n"
        } else {
            "release\n"
        }
    );

    assert!(!data.exists(), "metadata commands must not create the root");
}

#[cfg(target_os = "linux")]
#[test]
fn probe_on_empty_root_reports_stopped_without_mutation() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");

    let out = run(&data, &["probe"]);
    assert_eq!(out.code, 1);
    let value = out.json();
    assert_result(&value, "status", false, "stopped", "not_running");
    assert_eq!(value["remediation"], "run_daemon_start");
    assert_eq!(value["effects"], Value::Null);
    assert!(
        !data.exists(),
        "read-only probe must not create the data root or coordination dir"
    );
}

#[cfg(all(
    target_os = "linux",
    not(all(target_arch = "x86_64", target_env = "gnu"))
))]
#[test]
fn start_on_an_unsupported_target_reports_unsupported_platform_without_effects() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");

    let out = run(&data, &["start"]);
    assert_eq!(out.code, 1);
    let value = out.json();
    assert_result(&value, "start", false, "stopped", "unsupported_platform");
    assert_eq!(value["remediation"], "use_supported_platform");
    assert!(
        !data.join("eidnara").join("run").exists(),
        "the platform gate runs before any staging"
    );
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn start_without_staged_payload_fails_closed_in_production_mode() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");

    let out = run(&data, &["start"]);
    assert_eq!(out.code, 1);
    let value = out.json();
    assert_result(&value, "start", false, "stopped", "native_payload_missing");
    assert_eq!(value["remediation"], "install_native_payload");
    // The failed start acquired the transaction lock but staged nothing.
    assert!(!data.join("eidnara").join("run").exists());
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn restart_start_failure_from_stopped_reports_false_false() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");

    let out = run(
        &data,
        &[
            "restart",
            "--payload-dir",
            "/nonexistent-eidnara-host-payload",
        ],
    );
    assert_eq!(out.code, 1);
    let value = out.json();
    assert_result(
        &value,
        "restart",
        false,
        "stopped",
        "native_payload_invalid",
    );
    assert_eq!(effects(&value), (false, false));
}

/// A permanently held transaction lock is reported as `lifecycle_busy` once the lock wait expires.
/// The `EIDNARA_HOST_TEST_LOCK_WAIT_MS` override keeps this expiry test short.
#[cfg(target_os = "linux")]
#[test]
fn start_reports_lifecycle_busy_while_transaction_lock_is_held() {
    use std::os::fd::AsRawFd;
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let coordination = coordination_dir(&data);
    std::fs::create_dir_all(&coordination).expect("coordination dir");
    std::fs::set_permissions(&coordination, std::fs::Permissions::from_mode(0o700))
        .expect("coordination mode");
    std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o700)).expect("data mode");
    let lock_path = coordination.join("transaction.lock");
    std::fs::write(&lock_path, b"").expect("transaction lock file");
    std::fs::set_permissions(&lock_path, std::fs::Permissions::from_mode(0o600))
        .expect("lock mode");
    let holder = std::fs::File::open(&lock_path).expect("lock opens");
    assert_eq!(
        unsafe { libc::flock(holder.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0,
        "test holds the transaction lock"
    );

    let started = Instant::now();
    let out = run_with_envelope_and_env(
        &data,
        &["start"],
        None,
        &[("EIDNARA_HOST_TEST_LOCK_WAIT_MS", "200")],
    );
    let elapsed = started.elapsed();
    assert_eq!(out.code, 1);
    let value = out.json();
    // A held transaction lock names no observed incarnation, so the state stays `stopped`.
    assert_result(&value, "start", false, "stopped", "lifecycle_busy");
    assert_eq!(value["remediation"], "wait_and_retry");
    if cfg!(debug_assertions) {
        assert!(
            elapsed < Duration::from_secs(10),
            "a shortened lock wait must report expiry promptly, took {elapsed:?}"
        );
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn start_waits_for_a_concurrent_lifecycle_transaction_to_finish() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let holder = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data))
        .expect("hold the transaction lock");
    let waiting_root = data.clone();
    let waiter = std::thread::spawn(move || {
        run(
            &waiting_root,
            &["start", "--payload-dir", payload.to_str().expect("payload")],
        )
    });
    std::thread::sleep(Duration::from_millis(500));
    drop(holder);
    let out = waiter.join().expect("startup waiter joins");
    let stopped = run(&data, &["stop"]);
    assert_eq!(
        stopped.code, 0,
        "cleanup: {} {}",
        stopped.stdout, stopped.stderr
    );
    assert_eq!(out.code, 0, "startup: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "start", true, "running", "started");
}

/// Pins concrete check ids per state and holds every emitted id to the contract's `cli.check_ids`.
/// A held lifetime fence with no runtime dir is the `wedged` state, which `stop` reports while leaving the lock file in place.
#[cfg(target_os = "linux")]
#[test]
fn emitted_check_ids_are_pinned_per_state_and_a_held_lifetime_fence_reports_wedged() {
    use std::os::fd::AsRawFd;
    let contract = release_contract();
    let declared: Vec<&str> = contract["cli"]["check_ids"]
        .as_array()
        .expect("check_ids")
        .iter()
        .map(|id| id.as_str().expect("check id"))
        .collect();
    let checks = |value: &Value| -> Vec<(String, String)> {
        value["checks"]
            .as_array()
            .expect("checks array")
            .iter()
            .map(|check| {
                (
                    check["id"].as_str().expect("check id").to_owned(),
                    check["status"].as_str().expect("check status").to_owned(),
                )
            })
            .collect()
    };

    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let stopped = run(&data, &["probe"]).json();
    assert_eq!(stopped["state"], "stopped");
    let stopped_checks = checks(&stopped);
    assert!(stopped_checks.contains(&("lifecycle.fences".to_owned(), "pass".to_owned())));
    assert!(stopped_checks.contains(&("lifecycle.publication".to_owned(), "skip".to_owned())));

    let coordination = coordination_dir(&data);
    std::fs::create_dir_all(&coordination).expect("coordination dir");
    std::fs::set_permissions(&coordination, std::fs::Permissions::from_mode(0o700))
        .expect("coordination mode");
    std::fs::set_permissions(&data, std::fs::Permissions::from_mode(0o700)).expect("data mode");
    let lock_path = coordination.join("lifetime.lock");
    std::fs::write(&lock_path, b"").expect("lifetime lock file");
    std::fs::set_permissions(&lock_path, std::fs::Permissions::from_mode(0o600))
        .expect("lock mode");
    let holder = std::fs::File::open(&lock_path).expect("lock opens");
    assert_eq!(
        unsafe { libc::flock(holder.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0,
        "test holds the lifetime fence"
    );
    let wedged_out = run(&data, &["stop"]);
    assert_eq!(wedged_out.code, 1);
    let wedged = wedged_out.json();
    assert_result(&wedged, "stop", false, "wedged", "wedged");
    assert_eq!(wedged["remediation"], "inspect_daemon_process");
    // Cleanup must not unlink or signal; the quarantined lock file must survive.
    assert!(lock_path.exists());
    let wedged_checks = checks(&wedged);
    assert!(wedged_checks.contains(&("lifecycle.fences".to_owned(), "fail".to_owned())));
    assert!(wedged_checks.contains(&("lifecycle.publication".to_owned(), "fail".to_owned())));

    for (id, _) in stopped_checks.iter().chain(&wedged_checks) {
        assert!(
            declared.contains(&id.as_str()),
            "emitted check id {id} is not declared by the release contract"
        );
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn dev_payload_without_explicit_test_self_exec_fails_closed() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");

    let out = run_with_envelope_and_env(
        &data,
        &["start", "--payload-dir", payload_arg],
        None,
        &[("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "0")],
    );
    assert_eq!(out.code, 1);
    assert_result(
        &out.json(),
        "start",
        false,
        "stopped",
        "native_payload_invalid",
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_record_outside_the_shape_is_stale_evidence_for_every_command() {
    let root = tempfile::tempdir().expect("root");
    let plant = |name: &str, record: Option<&[u8]>| {
        let data = root.path().join(name);
        let run_dir = data.join("eidnara").join("run");
        std::fs::create_dir_all(&run_dir).expect("runtime dir");
        for dir in [&data, &data.join("eidnara"), &run_dir] {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
                .expect("dir mode");
        }
        if let Some(bytes) = record {
            let path = run_dir.join(host_runtime::LIFECYCLE_RECORD_NAME);
            std::fs::write(&path, bytes).expect("record");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
                .expect("record mode");
        }
        data
    };
    let foreign = plant(
        "foreign",
        Some(br#"{"schema":2,"unknown_future_field":true}"#),
    );
    let empty = plant("empty", None);

    for (args, command) in [
        (vec!["probe"], "status"),
        (vec!["start"], "start"),
        (vec!["stop"], "stop"),
        (vec!["restart"], "restart"),
    ] {
        let (with_record, without_record) = (run(&foreign, &args), run(&empty, &args));
        let (with_value, without_value) = (with_record.json(), without_record.json());
        assert_ne!(
            with_value["reason"], "unsupported_state_schema",
            "{command} must not quarantine the record"
        );
        assert_eq!(with_record.code, without_record.code, "{command} exit code");
        for field in ["command", "ok", "state", "reason", "remediation"] {
            assert_eq!(
                with_value[field], without_value[field],
                "{command} {field} must match the answer over an absent record"
            );
        }
    }
}

/// `restart` resolves the successor before stopping; otherwise it can commit `stop` without committing `start` and leave no takeover.
/// `restart` leaves the running daemon serving when successor resolution fails.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_preflights_the_successor_before_committing_the_stop() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let out = run(&data, &["start", "--payload-dir", payload_arg]);
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "start", true, "running", "started");

    // The invalid successor is detected before `restart` commits `stop` or `start`.
    let out = run(
        &data,
        &[
            "restart",
            "--payload-dir",
            "/nonexistent-eidnara-host-payload",
        ],
    );
    assert_eq!(out.code, 1);
    let value = out.json();
    assert_result(
        &value,
        "restart",
        false,
        "running",
        "native_payload_invalid",
    );
    assert_eq!(
        effects(&value),
        (false, false),
        "an unresolvable successor must not commit a stop"
    );

    // A real payload whose manifest digest does not match is refused the same way: no manifest exists for the digest to bind.
    let wrong_digest = "e".repeat(64);
    let out = run(
        &data,
        &[
            "restart",
            "--payload-dir",
            payload_arg,
            "--payload-manifest-digest",
            &wrong_digest,
        ],
    );
    assert_eq!(out.code, 1);
    let value = out.json();
    assert_result(
        &value,
        "restart",
        false,
        "running",
        "native_payload_invalid",
    );
    assert_eq!(
        effects(&value),
        (false, false),
        "a digest mismatch must not commit a stop"
    );

    // The daemon is still serving: the publication still authenticates.
    let out = run(&data, &["probe"]);
    assert_eq!(out.code, 0);
    assert_result(&out.json(), "status", true, "running", "healthy");
    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(&publication)
        .await
        .expect("daemon still authenticates after the refused restart");
    client.close().await.expect("client closes");

    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
async fn module_status(client: &host_runtime::Client, root: &Path) -> Value {
    let project = root.join("project");
    std::fs::create_dir_all(&project).expect("project root");
    let route = client
        .open_route(
            host_runtime::RouteTarget {
                module_id: "context".to_owned(),
                kind: host_runtime::TargetKind::ToolProvider,
            },
            host_runtime::RouteIdentity {
                project_root: project,
                harness: "opencode".to_owned(),
                session: "module-status".to_owned(),
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: std::collections::BTreeMap::new(),
            },
        )
        .await
        .expect("context route opens");
    let response = client
        .request(
            route,
            br#"{"kind":"status"}"#.to_vec(),
            host_runtime::RequestOptions {
                timeout: BUDGET,
                ..host_runtime::RequestOptions::default()
            },
        )
        .await
        .expect("module status");
    client.close_route(route).await.expect("route closes");
    serde_json::from_slice(&response.body).expect("status JSON")
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn full_dev_mode_lifecycle_roundtrip() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    // `start` stages the development payload, spawns the detached daemon, and completes after authenticated transport is ready.
    let out = run(&data, &["start", "--payload-dir", payload_arg]);
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    let value = out.json();
    assert_result(&value, "start", true, "running", "started");
    assert_eq!(value["remediation"], Value::Null);
    assert_eq!(value["effects"], Value::Null);
    assert_eq!(value["versions"]["proof"], "current");
    assert_eq!(
        value["versions"]["daemon"],
        daemon::release_contract::DAEMON_VERSION
    );

    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(&publication)
        .await
        .expect("published daemon authenticates");
    let readiness_deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        let status = client.host_status().await.expect("host status");
        let storage = status.metrics["components"]["context"]["metrics"]["storage_state"].as_str();
        if storage == Some("ready") {
            // The advertised epochs are held to the committed contract, not to the crate constants the daemon reads them from.
            let epochs = &status.metrics["components"]["context"]["metrics"]["epochs"];
            let contract = release_contract();
            for (advertised, contract_key) in [
                ("memory_render_epoch", "memory_render"),
                ("history_segment_render_epoch", "history_segment_render"),
                ("profile_epoch", "profile_claude_code_anthropic"),
                ("tagger_epoch", "tagger"),
                ("state_sync_epoch", "state_sync"),
            ] {
                assert_eq!(
                    epochs[advertised], contract["epochs"][contract_key],
                    "{advertised} must match the contract's {contract_key}"
                );
            }
            break;
        }
        assert!(
            tokio::time::Instant::now() < readiness_deadline,
            "storage did not become ready; last status: {status:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        module_status(&client, root.path()).await["process_memory"]["c_heap_arena_limit"],
        daemon::process_memory::C_HEAP_ARENAS,
        "the serve entry point sets the arena limit before it starts threads"
    );
    client.close().await.expect("client closes");
    // The daemon's store sits under the contract layout, at the file the direct-host development descriptor opens.
    let contract = release_contract();
    let store_file = data
        .join(
            contract["layout"]["managed_subtree"]
                .as_str()
                .expect("managed subtree"),
        )
        .join(
            contract["layout"]["storage_subdirectory"]
                .as_str()
                .expect("storage subdirectory"),
        )
        .join("store.db");
    assert!(
        store_file.is_file(),
        "the daemon must open its store at {}",
        store_file.display()
    );

    // Compatibility uses the version authenticated in the proof transcript.
    let out = run(&data, &["start"]);
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    let value = out.json();
    assert_result(&value, "start", true, "running", "already_running");
    assert_eq!(
        value["versions"]["daemon"],
        daemon::release_contract::DAEMON_VERSION
    );

    // A named payload manifest is checked against the running generation, which was staged from an unqualified dev payload, so `already_running` cannot vouch for it.
    let mismatched = run(
        &data,
        &["start", "--payload-manifest-digest", &"a".repeat(64)],
    );
    assert_eq!(mismatched.code, 1);
    let value = mismatched.json();
    assert_result(&value, "start", false, "running", "native_payload_invalid");
    assert_eq!(value["versions"]["proof"], Value::Null);
    assert!(
        value["checks"]
            .as_array()
            .expect("checks")
            .iter()
            .any(|check| {
                check["id"] == "artifact.current_generation" && check["status"] == "fail"
            }),
        "the generation check names the mismatch: {value}"
    );
    assert_result(
        &run(&data, &["status"]).json(),
        "status",
        true,
        "running",
        "healthy",
    );

    let out = run(&data, &["status"]);
    assert_eq!(out.code, 0);
    assert_result(&out.json(), "status", true, "running", "healthy");

    // A second `start` reuses the compatible running incarnation without respawning it.
    let out = run(&data, &["start", "--payload-dir", payload_arg]);
    assert_eq!(out.code, 0);
    let value = out.json();
    assert_result(&value, "start", true, "running", "already_running");

    // `restart` atomically commits stopping the running daemon and starting its successor.
    let out = run(&data, &["restart", "--payload-dir", payload_arg]);
    assert_eq!(out.code, 0, "restart failed: {} {}", out.stdout, out.stderr);
    let value = out.json();
    assert_result(&value, "restart", true, "running", "started");
    assert_eq!(effects(&value), (true, true));

    // `search status` reaches the running daemon over a `cli` route and prints one JSON answer: the lifecycle record, or `unavailable` while the daemon has no search lifecycle owner.
    // The successor can answer `search status` with reason `store_starting` while its Kernel store opens.
    let store_deadline = std::time::Instant::now() + BUDGET;
    let (out, answer) = loop {
        let out = run(&data, &["search", "status"]);
        let answer = out.json();
        if answer["state"]["reason"] != "store_starting" {
            break (out, answer);
        }
        assert!(
            std::time::Instant::now() < store_deadline,
            "the successor's Kernel store did not open; last answer: {answer}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    match answer["kind"].as_str() {
        Some("status") => assert_eq!(out.code, 0, "{answer}"),
        Some("terminal") => {
            assert_eq!(answer["terminal"], "unavailable", "{answer}");
            assert_eq!(out.code, 1);
        }
        _ => panic!("search status answered {answer}: {}", out.stderr),
    }

    // `stop` commits at full-frame acknowledgement and waits for teardown.
    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    let value = out.json();
    assert_result(&value, "stop", true, "stopped", "stopped");
    janitor.active = false;

    assert!(!publication.exists(), "publication removed at teardown");
    let coordination = coordination_dir(&data);
    assert!(try_flock_exclusive(&coordination.join("transaction.lock")));
    assert!(try_flock_exclusive(&coordination.join("lifetime.lock")));
    let probe =
        host_runtime::probe_lifecycle(Some(&data), &host_runtime::ProbeFreshness::default())
            .expect("probe");
    assert_eq!(probe.state, host_runtime::LifecycleState::Stopped);
    assert!(probe.instance_lock_free);
    assert!(probe.lifetime_lock_free);

    // A second `stop` finds no lock-held incarnation and neither unlinks nor signals anything.
    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0);
    assert_result(&out.json(), "stop", true, "stopped", "already_stopped");

    // A restart from stopped revalidates the promoted current generation without `--payload-dir`; its stop effect remains false.
    let out = run(&data, &["restart"]);
    janitor.active = true;
    assert_eq!(out.code, 0, "restart failed: {} {}", out.stdout, out.stderr);
    let value = out.json();
    assert_result(&value, "restart", true, "running", "started");
    assert_eq!(effects(&value), (false, true));

    // Final teardown.
    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0);
    assert_result(&out.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;

    // `stop` completes daemon teardown before returning.
    let log = coordination_dir(&data).join("eidnara.log");
    assert!(log.exists(), "detached daemon logged to the owner-only log");
    let mode = std::fs::metadata(&log)
        .expect("log metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o600, "daemon log must be owner-only");
}

/// The host may reclaim a slot after `close()` returns, so `hold_every_slot` retries `connection_limit` and
/// `setup_failed` when it observes the error before `BUDGET` passes.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
async fn hold_every_slot(publication: &Path) -> Vec<host_runtime::Client> {
    let deadline = Instant::now() + BUDGET;
    let mut held = Vec::new();
    while held.len() < host_runtime::HostLimits::default().max_connections {
        match host_runtime::Client::connect(publication).await {
            Ok(client) => held.push(client),
            Err(error)
                if matches!(error.code(), "connection_limit" | "setup_failed")
                    && Instant::now() < deadline =>
            {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(error) => panic!("fixture connection {} failed: {error}", held.len()),
        }
    }
    held
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn publication_of(data: &Path) -> PathBuf {
    host_runtime::runtime_dir_path(Some(data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME)
}

/// With every connection slot held, `Client::connect`, `search status`, and each lifecycle command that connects
/// report `connection_limit`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lifecycle_commands_name_a_full_connection_table() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let out = run(&data, &["start", "--payload-dir", payload_arg]);
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);

    let publication = publication_of(&data);
    let mut held = hold_every_slot(&publication).await;
    let refused = host_runtime::Client::connect(&publication)
        .await
        .expect_err("a connection past the limit is refused");
    assert_eq!(refused.code(), "connection_limit");
    assert_eq!(
        refused.refused_by().map(|daemon| daemon.daemon_id),
        Some(held[0].daemon_id()),
        "the refusal names the daemon that authenticated the peer"
    );

    let commands: [&[&str]; 3] = [
        &["start"],
        &["restart", "--payload-dir", payload_arg],
        &["stop"],
    ];
    for args in commands {
        let out = run(&data, args);
        assert_eq!(out.code, 1, "{args:?}: {} {}", out.stdout, out.stderr);
        let value = out.json();
        assert_result(&value, args[0], false, "running", "connection_limit");
        assert_eq!(value["remediation"], "close_another_harness_process");
        assert_eq!(value["versions"]["proof"], Value::Null);
        if args[0] == "restart" {
            assert_eq!(effects(&value), (false, false));
        }
        if args[0] == "start" {
            let generation = value["checks"]
                .as_array()
                .expect("checks")
                .iter()
                .find(|check| check["id"] == "artifact.current_generation")
                .expect("an incumbent refusal carries the generation check");
            assert_eq!(
                generation["status"], "skip",
                "the refusal precedes any spawn"
            );
        }
    }
    let search = run(&data, &["search", "status"]);
    assert_eq!(search.code, 1);
    assert!(
        search.stderr.contains("(connection_limit)") && !search.stderr.contains("not running"),
        "search names the full connection table: {}",
        search.stderr
    );

    // The daemon may reclaim the slot after `close()` returns, so the test retries `start`.
    held.pop()
        .expect("a held connection")
        .close()
        .await
        .expect("client closes");
    let deadline = Instant::now() + BUDGET;
    loop {
        let value = run(&data, &["start"]).json();
        if value["reason"] == "already_running" {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the released slot never served `start`: {value}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    for client in held {
        client.close().await.expect("client closes");
    }
    let out = stop_until_stopped(&data);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;
}

/// The gate stays closed until every slot of the successor is held, so the launcher's first attempt meets a full
/// connection table. If the launcher attempts to fsync its selection, `EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC`
/// forces that fsync to fail.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
async fn run_against_a_full_successor(
    data: &Path,
    gate: &Path,
    args: &[&str],
    previous: Option<[u8; 16]>,
) -> (CliOutput, Vec<host_runtime::Client>) {
    let _ = std::fs::remove_file(gate);
    let gate_arg = gate.to_str().expect("gate path");
    let deadline = Instant::now() + BUDGET;
    loop {
        let mut child = cli_command(
            data,
            args,
            &[
                ("EIDNARA_HOST_TEST_AUTH_GATE", gate_arg),
                ("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC", "1"),
            ],
        )
        .spawn()
        .expect("eidnara-host spawns");
        drop(child.stdin.take());
        let successor = loop {
            if let Ok(info) = host_runtime::read_connection_file(publication_of(data))
                && Some(info.daemon_id) != previous
            {
                break Some(info.daemon_id);
            }
            if child.try_wait().expect("child status").is_some() {
                break None;
            }
            assert!(
                Instant::now() < deadline,
                "no successor published for {args:?}"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        };
        let Some(successor) = successor else {
            // When the incumbent refuses `restart` before its stop, `restart` exits with both effects false.
            let out = cli_output(child.wait_with_output().expect("eidnara-host exits"));
            let value = out.json();
            assert!(
                matches!(
                    value["reason"].as_str(),
                    Some("connection_limit" | "authentication_failed")
                ) && effects(&value) == (false, false),
                "{} {}",
                out.stdout,
                out.stderr
            );
            assert!(
                Instant::now() < deadline,
                "{args:?} never reached a successor"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
            continue;
        };
        let held = hold_every_slot(&publication_of(data)).await;
        assert_eq!(
            held[0].daemon_id(),
            successor,
            "the holders reached the successor"
        );
        std::fs::write(gate, b"open").expect("gate opens");
        let output = cli_output(child.wait_with_output().expect("eidnara-host exits"));
        return (output, held);
    }
}

/// A successor whose every slot is held when the launcher first authenticates keeps serving: `start` and `restart`
/// report `connection_limit` with `versions.proof` set to `null`, and an admitted client still reaches the same daemon.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_full_successor_keeps_serving_and_names_the_connection_limit() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    let gate = root.path().join("auth-gate");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let refused = |out: &CliOutput, command: &str| -> Value {
        assert_eq!(out.code, 1, "{command}: {} {}", out.stdout, out.stderr);
        let value = out.json();
        assert_result(&value, command, false, "running", "connection_limit");
        assert_eq!(value["remediation"], "close_another_harness_process");
        assert_eq!(value["versions"]["proof"], Value::Null);
        assert_eq!(
            value["versions"]["daemon"],
            daemon::release_contract::DAEMON_VERSION
        );
        let generation = value["checks"]
            .as_array()
            .expect("checks")
            .iter()
            .find(|check| check["id"] == "artifact.current_generation")
            .expect("a spawned successor carries the generation check");
        assert_eq!(generation["status"], "pass");
        assert!(
            selection_path(&data).exists(),
            "the selection the child committed stands"
        );
        value
    };

    let (out, held) =
        run_against_a_full_successor(&data, &gate, &["start", "--payload-dir", payload_arg], None)
            .await;
    refused(&out, "start");
    let started = daemon_id(&data);
    assert_eq!(held[0].daemon_id(), started);
    held[0]
        .host_status()
        .await
        .expect("an admitted client still reaches the successor");
    assert_eq!(run(&data, &["probe"]).json()["state"], "running");
    for client in held {
        client.close().await.expect("client closes");
    }

    let (out, held) = run_against_a_full_successor(
        &data,
        &gate,
        &["restart", "--payload-dir", payload_arg],
        Some(started),
    )
    .await;
    let value = refused(&out, "restart");
    assert_eq!(effects(&value), (true, true));
    let successor = daemon_id(&data);
    assert_ne!(successor, started);
    assert_eq!(held[0].daemon_id(), successor);
    held[0]
        .host_status()
        .await
        .expect("an admitted client still reaches the restarted successor");
    for client in held {
        client.close().await.expect("client closes");
    }

    // `start` authenticates the successor that `restart` left serving after `connection_limit`.
    let deadline = Instant::now() + BUDGET;
    loop {
        let value = run(&data, &["start"]).json();
        if value["reason"] == "already_running" {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "`start` never reached the successor: {value}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(daemon_id(&data), successor);
    let out = stop_until_stopped(&data);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    janitor.active = false;
}

/// With every connection slot occupied and a 60-second phase cap, the test schedules `SIGSTOP` for 59 seconds after
/// launch. `start` reports the refusal an earlier attempt recorded, and an admitted client reaches the successor.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_last_attempt_cut_by_the_deadline_keeps_the_recorded_refusal() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    let gate = root.path().join("auth-gate");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let gate_arg = gate.to_str().expect("gate path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let launched = Instant::now();
    let mut child = cli_command(
        &data,
        &["start", "--payload-dir", payload_arg],
        &[
            ("EIDNARA_HOST_TEST_AUTH_GATE", gate_arg),
            ("EIDNARA_HOST_TEST_PHASE_CAP_MS", "60000"),
        ],
    )
    .spawn()
    .expect("eidnara-host spawns");
    drop(child.stdin.take());
    let publication = publication_of(&data);
    while host_runtime::read_connection_file(&publication).is_err() {
        assert!(launched.elapsed() < BUDGET, "no successor published");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let held = hold_every_slot(&publication).await;
    let pid = host_runtime::probe_lifecycle(Some(&data), &host_runtime::ProbeFreshness::default())
        .expect("probe")
        .record
        .expect("lifecycle record")
        .pid as libc::pid_t;
    std::fs::write(&gate, b"open").expect("gate opens");
    tokio::time::sleep_until((launched + Duration::from_secs(59)).into()).await;
    // SAFETY: `kill` has no memory effects; `pid` names the successor this test started.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGSTOP) }, 0);
    let out = cli_output(child.wait_with_output().expect("eidnara-host exits"));
    // SAFETY: `kill` has no memory effects; `pid` names the successor that `SIGSTOP` suspended.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGCONT) }, 0);
    assert_eq!(out.code, 1, "{} {}", out.stdout, out.stderr);
    let value = out.json();
    assert_result(&value, "start", false, "running", "connection_limit");
    assert_eq!(value["versions"]["proof"], Value::Null);
    held[0]
        .host_status()
        .await
        .expect("an admitted client still reaches the successor");
    for client in held {
        client.close().await.expect("client closes");
    }
    let out = stop_until_stopped(&data);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    janitor.active = false;
}

/// The envelope both credentialed lifecycle tests use for a start that carries two credential rows.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn merged_envelope() -> Value {
    serde_json::json!({
        "schema": 2,
        "credentials": {
            "ANTHROPIC_API_KEY": "second-owner-secret",
            "OPENAI_API_KEY": "first-owner-secret"
        }
    })
}

/// Path of the active harness selection under one data root.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn selection_path(data: &Path) -> PathBuf {
    data.join("eidnara")
        .join("harness-closures")
        .join("active-selection.json")
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn credentialed_start_and_restart_refuse_changed_or_merged_credentials() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let first_envelope = serde_json::json!({
        "schema": 2,
        "credentials": {"OPENAI_API_KEY": "first-owner-secret"}
    });
    let changed_envelope = serde_json::json!({
        "schema": 2,
        "credentials": {"OPENAI_API_KEY": "second-owner-secret"}
    });
    let merged_envelope = merged_envelope();
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let started = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&first_envelope),
    );
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "credentialed start failed: {} {}",
        started.stdout, started.stderr
    );
    let first_id = daemon_id(&data);
    let selection = selection_path(&data);

    let plain_start = run(&data, &["start"]);
    assert_eq!(plain_start.code, 0);
    assert_result(
        &plain_start.json(),
        "start",
        true,
        "running",
        "already_running",
    );
    assert_eq!(daemon_id(&data), first_id);

    let conflicting_start = run_with_envelope(&data, &["start"], Some(&changed_envelope));
    assert_eq!(conflicting_start.code, 1);
    assert_result(
        &conflicting_start.json(),
        "start",
        false,
        "running",
        "harness_unavailable",
    );
    assert_eq!(
        daemon_id(&data),
        first_id,
        "start must never replace a healthy daemon"
    );

    let rejected_restart = run_with_envelope(&data, &["restart"], Some(&changed_envelope));
    assert_eq!(rejected_restart.code, 1);
    assert_result(
        &rejected_restart.json(),
        "restart",
        false,
        "running",
        "harness_unavailable",
    );
    assert_eq!(effects(&rejected_restart.json()), (false, false));
    assert_eq!(
        daemon_id(&data),
        first_id,
        "credential mismatch must fail before restart commits"
    );

    let invalid_descriptor = serde_json::json!({
        "schema": 2,
        "opencode": {
            "manifest_sha256": "f".repeat(64),
            "source_roots": {"runtime": "/missing/qualified-runtime"}
        },
        "credentials": {"OPENAI_API_KEY": "first-owner-secret"}
    });
    let rejected_descriptor_restart =
        run_with_envelope(&data, &["restart"], Some(&invalid_descriptor));
    assert_eq!(rejected_descriptor_restart.code, 1);
    assert_result(
        &rejected_descriptor_restart.json(),
        "restart",
        false,
        "running",
        "harness_unavailable",
    );
    assert_eq!(effects(&rejected_descriptor_restart.json()), (false, false));
    assert_eq!(
        daemon_id(&data),
        first_id,
        "invalid descriptor must fail before restart commits"
    );

    let additive_start = run_with_envelope(&data, &["start"], Some(&merged_envelope));
    assert_eq!(additive_start.code, 1);
    assert_result(
        &additive_start.json(),
        "start",
        false,
        "running",
        "harness_unavailable",
    );
    assert_eq!(
        daemon_id(&data),
        first_id,
        "start must not restart to merge an additional credential row"
    );

    let selection_before_changed_restart =
        std::fs::read(&selection).expect("active selection before rejected restart");
    let changed_restart = run_with_envelope(&data, &["restart"], Some(&merged_envelope));
    assert_eq!(changed_restart.code, 1);
    assert_result(
        &changed_restart.json(),
        "restart",
        false,
        "running",
        "harness_unavailable",
    );
    assert_eq!(effects(&changed_restart.json()), (false, false));
    assert_eq!(
        daemon_id(&data),
        first_id,
        "restart must not adopt changed credential or descriptor snapshots"
    );
    assert_eq!(
        std::fs::read(&selection).expect("active selection after rejected restart"),
        selection_before_changed_restart,
        "rejected restart must preserve active selection bytes"
    );

    let refresh_stop = run(&data, &["stop"]);
    assert_eq!(refresh_stop.code, 0);
    assert_result(&refresh_stop.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;

    let demand_started = run_with_envelope(&data, &["start"], Some(&merged_envelope));
    janitor.active = true;
    assert_eq!(
        demand_started.code, 0,
        "demand start failed: {} {}",
        demand_started.stdout, demand_started.stderr
    );
    assert_result(&demand_started.json(), "start", true, "running", "started");
    assert_ne!(
        daemon_id(&data),
        first_id,
        "stop plus later demand-start must rotate daemon identity"
    );

    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn stale_selector_is_cleared_by_stop_and_survives_cleanup_faults() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let merged_envelope = merged_envelope();
    let selection = selection_path(&data);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let demand_started = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&merged_envelope),
    );
    janitor.active = true;
    assert_eq!(
        demand_started.code, 0,
        "demand start failed: {} {}",
        demand_started.stdout, demand_started.stderr
    );
    assert_result(&demand_started.json(), "start", true, "running", "started");

    let failed_commit = run_with_envelope_and_env(
        &data,
        &["restart"],
        Some(&merged_envelope),
        &[("EIDNARA_HOST_TEST_FAIL_SELECTION_FSYNC", "1")],
    );
    assert_eq!(failed_commit.code, 1);
    assert_result(
        &failed_commit.json(),
        "restart",
        false,
        "stopped",
        "internal_error",
    );
    assert_eq!(effects(&failed_commit.json()), (true, true));
    assert!(
        !selection.exists(),
        "failed post-rename selector commit must remove the stale selector"
    );

    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    janitor.active = false;

    for foreign in [
        &b"{\"schema\":3,\"future\":\"carried\"}"[..],
        b"{\"schema\":1}",
        b"{\"schema\":2}",
    ] {
        std::fs::write(&selection, foreign).expect("foreign selection fixture");
        std::fs::set_permissions(&selection, std::fs::Permissions::from_mode(0o600))
            .expect("foreign selection mode");
        let foreign_stop = run(&data, &["stop"]);
        assert_eq!(foreign_stop.code, 0);
        assert_result(
            &foreign_stop.json(),
            "stop",
            true,
            "stopped",
            "already_stopped",
        );
        assert!(
            !selection.exists(),
            "stop must clear the invalid selection {foreign:?}"
        );
    }

    std::fs::write(&selection, b"{}").expect("stale selection fixture");
    std::fs::set_permissions(&selection, std::fs::Permissions::from_mode(0o600))
        .expect("stale selection mode");
    let stopped_again = run(&data, &["stop"]);
    assert_eq!(stopped_again.code, 0);
    assert_result(
        &stopped_again.json(),
        "stop",
        true,
        "stopped",
        "already_stopped",
    );
    assert!(
        !selection.exists(),
        "already-stopped cleanup must remove stale active selection"
    );

    std::fs::write(
        &selection,
        format!("{{\"opencode\":\"{}\"}}", "f".repeat(64)).as_bytes(),
    )
    .expect("unqualified selection fixture");
    std::fs::set_permissions(&selection, std::fs::Permissions::from_mode(0o600))
        .expect("unqualified selection mode");
    let stale_digest_stop = run(&data, &["stop"]);
    assert_eq!(stale_digest_stop.code, 0);
    assert_result(
        &stale_digest_stop.json(),
        "stop",
        true,
        "stopped",
        "already_stopped",
    );
    assert!(
        !selection.exists(),
        "stop must clear a stale selection citing an unqualified closure"
    );

    // After the stop transaction commits, selector-cleanup failures do not fail `stop`.
    // Selector-cleanup residue is stale bookkeeping.
    // A later `start` rewrites stale selector state; failing `stop` would force recovery for a host that is already stopped.
    std::fs::write(&selection, b"{}").expect("cleanup-fault fixture");
    std::fs::set_permissions(&selection, std::fs::Permissions::from_mode(0o600))
        .expect("cleanup-fault mode");
    let already_stopped_cleanup_fault = run_with_envelope_and_env(
        &data,
        &["stop"],
        None,
        &[("EIDNARA_HOST_TEST_FAIL_SELECTION_REMOVAL", "1")],
    );
    assert_eq!(already_stopped_cleanup_fault.code, 0);
    assert_result(
        &already_stopped_cleanup_fault.json(),
        "stop",
        true,
        "stopped",
        "already_stopped",
    );
    assert!(
        selection.exists(),
        "the injected fault must leave the selector unremoved"
    );
    std::fs::remove_file(&selection).expect("cleanup-fault fixture removal");

    // After the stop transaction commits, selector-cleanup failures do not fail `stop`.
    // `stop` signals, acknowledges, and observes the incarnation stopped before selector cleanup runs.
    let cleanup_fault_start = run_with_envelope(&data, &["start"], Some(&merged_envelope));
    assert_eq!(
        cleanup_fault_start.code, 0,
        "start before the committed-stop cleanup fault failed: {} {}",
        cleanup_fault_start.stdout, cleanup_fault_start.stderr
    );
    janitor.active = true;
    assert!(
        selection.exists(),
        "a credentialed start publishes the selector the cleanup fault targets"
    );
    let committed_stop_cleanup_fault = run_with_envelope_and_env(
        &data,
        &["stop"],
        None,
        &[("EIDNARA_HOST_TEST_FAIL_SELECTION_REMOVAL", "1")],
    );
    janitor.active = false;
    assert_eq!(committed_stop_cleanup_fault.code, 0);
    assert_result(
        &committed_stop_cleanup_fault.json(),
        "stop",
        true,
        "stopped",
        "stopped",
    );
    assert_eq!(
        run(&data, &["probe"]).json()["state"],
        "stopped",
        "a cleanup fault must not hide a committed stop from the next probe"
    );
    assert!(
        selection.exists(),
        "the injected fault must leave the selector unremoved"
    );
    std::fs::remove_file(&selection).expect("committed-stop cleanup fixture removal");
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn malformed_selector_is_cleared_by_stop_and_replaced_by_a_fresh_start() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let selection = selection_path(&data);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let staged = run(&data, &["start", "--payload-dir", payload_arg]);
    janitor.active = true;
    assert_eq!(staged.code, 0, "{} {}", staged.stdout, staged.stderr);
    let stopped = run(&data, &["stop"]);
    janitor.active = false;
    assert_eq!(stopped.code, 0);

    let plant = |bytes: &[u8]| {
        std::fs::write(&selection, bytes).expect("selection fixture");
        std::fs::set_permissions(&selection, std::fs::Permissions::from_mode(0o644))
            .expect("selection mode");
    };

    plant(b"{\"schema\":1}");
    let cleared = run(&data, &["stop"]);
    assert_eq!(cleared.code, 0);
    assert_result(&cleared.json(), "stop", true, "stopped", "already_stopped");
    assert!(
        !selection.exists(),
        "stop must clear a schema-1 selection whose file shape fails validation"
    );

    plant(b"{\"schema\":1}");
    let started = run(&data, &["start"]);
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "a fresh start must replace, not refuse, a malformed selection: {} {}",
        started.stdout, started.stderr
    );
    assert_result(&started.json(), "start", true, "running", "started");
    let mode = std::fs::metadata(&selection)
        .expect("fresh start commits a selection")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600, "the committed selection is owner-only");

    let stopped = run(&data, &["stop"]);
    janitor.active = false;
    assert_eq!(stopped.code, 0);

    plant(b"not json");
    let cleared = run(&data, &["stop"]);
    assert_eq!(cleared.code, 0);
    assert!(
        !selection.exists(),
        "stop must clear an unparseable selection"
    );
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn spawn_failures_name_their_cause_on_stderr() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let coordination = data.join(".eidnara-coordination");
    std::fs::create_dir_all(coordination.join("eidnara.log")).expect("log path as a directory");
    std::fs::set_permissions(&coordination, std::fs::Permissions::from_mode(0o700))
        .expect("coordination mode");

    let failed = run(&data, &["start", "--payload-dir", payload_arg]);
    assert_eq!(failed.code, 1);
    assert_result(&failed.json(), "start", false, "stopped", "internal_error");
    assert!(
        failed.stderr.contains("daemon log open failed"),
        "the closed reason vocabulary cannot carry the spawn failure, so stderr must: {:?}",
        failed.stderr
    );
    assert_eq!(
        run(&data, &["probe"]).json()["state"],
        "stopped",
        "a spawn failure before fork leaves no daemon"
    );
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn host_reclaimer_preserves_projection_pins_and_skips_unknown_references() {
    use daemon::projection_lifecycle::{
        Cause, ConsumerBinding, LifecycleRequest, ProjectionLifecycle, Transition,
    };
    use host_runtime::generation::{GenerationStore, SourceSpec, StageMeta};
    use std::collections::BTreeSet;
    require_debug_build();
    for scenario in ["pinned", "malformed", "contended"] {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let payload = root.path().join("payload");
        write_payload(&payload);
        let transaction =
            host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data)).unwrap();
        let store = GenerationStore::open(Some(&data)).unwrap();
        let source = root.path().join("seed");
        std::fs::write(&source, b"retained seed fixture").unwrap();
        let meta = StageMeta {
            target: "search-projection-seed".to_owned(),
            release_contract_sha256: "a".repeat(64),
            inputs_lock_sha256: "b".repeat(64),
            source_payload_manifest_sha256: "c".repeat(64),
        };
        let stage = |name: &str| {
            store
                .stage(
                    &[SourceSpec {
                        rel_path: name.to_owned(),
                        source: source.clone(),
                        executable: false,
                        expected_size: None,
                        expected_sha256: None,
                    }],
                    &meta,
                    &BTreeSet::new(),
                )
                .unwrap()
        };
        let pinned = stage("pinned");
        let unreferenced = stage("unreferenced");
        let lifecycle = ProjectionLifecycle::open(&data).unwrap();
        let gate = support::projection_gate::open_gate();
        lifecycle
            .record(
                &gate,
                &LifecycleRequest {
                    transition: Transition::Rebuilding,
                    selected_generation: "vector-generation-not-a-host-digest".to_owned(),
                    kernel_incarnation_id: "test-kernel".to_owned(),
                    consumer: ConsumerBinding {
                        consumer_id: "replacement".to_owned(),
                        generation_id: "vector-generation".to_owned(),
                    },
                    cause: Cause::DeletedAfterPruning,
                    attempt_id: "reclaimer-test".to_owned(),
                    recovery_target: None,
                    allowance: 1,
                    deadline: 1_000,
                    authorization_ref: None,
                },
                1,
            )
            .unwrap();
        lifecycle.pin_seed(&gate, &transaction, &pinned).unwrap();
        if scenario == "malformed" {
            std::fs::write(data.join("search-lifecycle/intent.json"), b"not json").unwrap();
        }
        drop(transaction);
        let control_lock = std::fs::File::open(data.join("search-lifecycle")).unwrap();
        if scenario == "contended" {
            rustix::fs::flock(
                &control_lock,
                rustix::fs::FlockOperation::NonBlockingLockExclusive,
            )
            .unwrap();
        }
        let mut janitor = DaemonJanitor {
            root: data.clone(),
            active: true,
        };
        let out = run(
            &data,
            &["start", "--payload-dir", payload.to_str().unwrap()],
        );
        assert_eq!(out.code, 0, "{scenario}: {} {}", out.stdout, out.stderr);
        assert_result(&out.json(), "start", true, "running", "started");
        store.validate(&pinned).unwrap();
        assert_eq!(
            store.validate(&unreferenced).is_ok(),
            scenario != "pinned",
            "valid intent reaches pruning; unknown intent blocks it"
        );
        drop(control_lock);
        let stopped = run(&data, &["stop"]);
        assert_eq!(stopped.code, 0, "{} {}", stopped.stdout, stopped.stderr);
        janitor.active = false;
    }
}

#[cfg(target_os = "linux")]
#[test]
fn an_invalid_launcher_envelope_reports_harness_unavailable_not_internal_error() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    // Exceeds `CREDENTIAL_VALUE_CAP_BYTES` by one byte.
    let over_cap = "x".repeat(16 * 1024 + 1);
    let oversized = serde_json::json!({
        "schema": 2,
        "credentials": {"OPENAI_API_KEY": over_cap}
    });
    let out = run_with_envelope(&data, &["start"], Some(&oversized));
    assert_eq!(out.code, 1);
    assert_result(
        &out.json(),
        "start",
        false,
        "stopped",
        "harness_unavailable",
    );
    assert_eq!(
        out.json()["remediation"],
        "restart_with_supported_harness",
        "the remediation comes from the `credential_value_too_large` subreason"
    );
    assert!(
        out.stderr.contains("credential value exceeds its size cap"),
        "stderr names the validation failure: {:?}",
        out.stderr
    );
    let restart = run_with_envelope(&data, &["restart"], Some(&oversized));
    assert_eq!(restart.code, 1);
    assert_result(
        &restart.json(),
        "restart",
        false,
        "stopped",
        "harness_unavailable",
    );
    assert_eq!(effects(&restart.json()), (false, false));
    assert_eq!(
        run(&data, &["probe"]).json()["state"],
        "stopped",
        "an invalid envelope makes no lifecycle call"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn an_open_envelope_pipe_with_no_writer_cannot_hold_start_indefinitely() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let mut child = Command::new(BIN)
        .arg("start")
        .env_clear()
        .env("XDG_DATA_HOME", &data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("eidnara-host spawns");
    // The parent keeps its end of stdin open and writes nothing, like a supervisor that supplies no envelope.
    let held_stdin = child.stdin.take().expect("launcher stdin");
    let started = Instant::now();
    let output = child.wait_with_output().expect("start exits");
    drop(held_stdin);
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "start must give up on the envelope read, took {:?}",
        started.elapsed()
    );
    assert_eq!(output.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&output.stdout).expect("one JSON result");
    assert_result(&value, "start", false, "stopped", "internal_error");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("launcher envelope read timed out"),
        "stderr must name the cause: {stderr:?}"
    );
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sigint_runs_ordered_daemon_teardown() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload-source");
    let launcher = payload.join("payload/bin/eidnara-host");
    std::fs::create_dir_all(launcher.parent().expect("launcher parent"))
        .expect("payload launcher dir");
    std::fs::copy(BIN, &launcher).expect("copy real launcher into payload");
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o700))
        .expect("launcher mode");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let start = run(
        &data,
        &["start", "--payload-dir", payload.to_str().expect("payload")],
    );
    janitor.active = true;
    assert_eq!(
        start.code, 0,
        "start failed: {} {}",
        start.stdout, start.stderr
    );

    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let published: Value =
        serde_json::from_slice(&std::fs::read(&publication).expect("publication"))
            .expect("publication json");
    let pid = published["pid"].as_u64().expect("pid").to_string();
    let signal = Command::new("kill")
        .args(["-INT", &pid])
        .status()
        .expect("send SIGINT");
    assert!(signal.success());

    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let probe = run(&data, &["probe"]).json();
        if probe["state"] == "stopped" {
            break;
        }
        assert!(Instant::now() < deadline, "SIGINT teardown did not finish");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    janitor.active = false;
    assert!(!publication.exists());
    let probe =
        host_runtime::probe_lifecycle(Some(&data), &host_runtime::ProbeFreshness::default())
            .expect("probe");
    assert!(probe.instance_lock_free);
    assert!(probe.lifetime_lock_free);
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retained_generation_restarts_after_source_payload_deletion() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload-source");
    let launcher = payload.join("payload/bin/eidnara-host");
    std::fs::create_dir_all(launcher.parent().expect("launcher parent"))
        .expect("payload launcher dir");
    std::fs::copy(BIN, &launcher).expect("copy real launcher into payload");
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o700))
        .expect("launcher mode");
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let start = run(&data, &["start", "--payload-dir", payload_arg]);
    janitor.active = true;
    assert_eq!(
        start.code, 0,
        "staged launcher start failed: {} {}",
        start.stdout, start.stderr
    );
    assert_result(&start.json(), "start", true, "running", "started");

    let stop = run(&data, &["stop"]);
    assert_eq!(stop.code, 0, "stop failed: {} {}", stop.stdout, stop.stderr);
    janitor.active = false;
    std::fs::remove_dir_all(&payload).expect("remove package source bytes");

    let restart = run(&data, &["restart"]);
    janitor.active = true;
    assert_eq!(
        restart.code, 0,
        "retained restart failed: {} {}",
        restart.stdout, restart.stderr
    );
    assert_result(&restart.json(), "restart", true, "running", "started");
    assert_eq!(effects(&restart.json()), (false, true));

    let stop = run(&data, &["stop"]);
    assert_eq!(stop.code, 0, "final stop failed");
    janitor.active = false;
}

/// Two simultaneous `start` commands against one data root race for `transaction.lock`.
/// Exactly one starts the daemon; the other observes the winner (or its in-flight transaction) and never spawns a second incarnation.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn concurrent_starts_admit_exactly_one_daemon() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let spawn = || {
        Command::new(BIN)
            .args(["start", "--payload-dir", payload_arg])
            .env_clear()
            .env("XDG_DATA_HOME", &data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("eidnara-host spawns")
    };
    let first = spawn();
    let second = spawn();
    janitor.active = true;
    let results: Vec<Value> = [first, second]
        .into_iter()
        .map(|child| {
            let output = child.wait_with_output().expect("eidnara-host exits");
            let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
            serde_json::from_str(stdout.trim_end()).unwrap_or_else(|error| {
                panic!(
                    "start emitted no JSON result ({error}): {stdout} {}",
                    String::from_utf8_lossy(&output.stderr)
                )
            })
        })
        .collect();

    let reasons: Vec<&str> = results
        .iter()
        .map(|value| value["reason"].as_str().expect("reason"))
        .collect();
    assert_eq!(
        reasons
            .iter()
            .filter(|reason| **reason == "started")
            .count(),
        1,
        "exactly one start must spawn the daemon: {results:?}"
    );
    let loser = reasons
        .iter()
        .find(|reason| **reason != "started")
        .expect("one start loses the race");
    assert!(
        ["already_running", "lifecycle_busy"].contains(loser),
        "the losing start must observe the winner: {results:?}"
    );
    for value in &results {
        assert_eq!(value["command"], "start");
        assert_eq!(value["schema"], "eidnara.daemon/v1");
    }

    let out = run(&data, &["status"]);
    assert_eq!(out.code, 0);
    assert_result(&out.json(), "status", true, "running", "healthy");

    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;
}
