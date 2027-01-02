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
    "6384982d1f8aec04f47bba0cf18d995d3b3ff7c27929504d23785eaf4a10bc26";
const PRODUCTION_INPUTS_LOCK_SHA256: &str =
    "c7a32a774abbcc56671cfb8fa8007fe800f9ad47ab23e02768b19d33a46dd210";
/// The name of the key that an envelope of these tests carries. A scanner for secrets takes such a name beside a value
/// for a secret, so each line holds one of the two.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const KEY_NAME: &str = "OPENAI_API_KEY";

/// The line of a command whose output a full device refused.
#[cfg(target_os = "linux")]
const NOT_PRINTED: &str = "eidnara-host: the result was not printed: no storage space\n";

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

fn host_command(root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(BIN);
    command
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
    command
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
    let mut command = host_command(root, args);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (name, value) in env {
        command.env(name, value);
    }
    let mut child = command.spawn().expect("eidnara-host spawns");
    if let Some(envelope) = envelope {
        let bytes = serde_json::to_vec(envelope).expect("launcher envelope serializes");
        child
            .stdin
            .take()
            .expect("launcher stdin")
            .write_all(&bytes)
            .expect("launcher envelope writes");
    }
    let output = child.wait_with_output().expect("eidnara-host exits");
    CliOutput {
        code: output
            .status
            .code()
            .expect("eidnara-host exits with a code"),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    }
}

/// Runs the test seeder with `statement` under the data root `root`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn seed_with(root: &Path, statement: &str) -> CliOutput {
    use support::gateway_process::{ended, seeding_command};
    let (code, stdout, stderr) = ended(seeding_command(root, statement));
    CliOutput {
        code,
        stdout,
        stderr,
    }
}

/// Holds one result line of `command`; that of `probe` names `status`.
#[cfg(target_os = "linux")]
fn assert_result(value: &Value, command: &str, ok: bool, state: &str, reason: &str) {
    let named = if command == "probe" {
        "status"
    } else {
        command
    };
    assert_eq!(value["schema"], "eidnara.daemon/v1");
    assert_eq!(value["command"], named);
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

/// Standard error holds one line that says why a result has its `reason`: that word behind the prefix, a cause, and
/// `path` last. The cause is the answer.
#[cfg(target_os = "linux")]
fn assert_cause_line<'a>(out: &'a CliOutput, reason: &str, path: &Path) -> &'a str {
    let cause = out
        .stderr
        .strip_prefix(&format!("eidnara-host: {reason}: "))
        .and_then(|rest| rest.strip_suffix(&format!(": {}\n", path.display())))
        .filter(|cause| !cause.trim().is_empty() && !cause.contains('\n'));
    cause.unwrap_or_else(|| {
        panic!(
            "no one line of {reason} that ends in {}: {:?}",
            path.display(),
            out.stderr
        )
    })
}

/// What no line may hold of a running daemon's two files under `running`: each string of them of eight bytes or more,
/// and each array of bytes, which are the key and the daemon's id of the connection file, in hexadecimal digits.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn values_of_the_daemons_files(running: &Path) -> Vec<String> {
    let mut held = Vec::new();
    for name in [
        host_runtime::CONNECTION_FILE_NAME,
        host_runtime::LIFECYCLE_RECORD_NAME,
    ] {
        let file = std::fs::read(running.join(name)).expect("a file of the daemon");
        let file: Value = serde_json::from_slice(&file).expect("JSON");
        for value in file.as_object().expect("an object").values() {
            match value {
                // A shorter one, such as the phase, can stand in a path by chance.
                Value::String(text) if text.len() >= 8 => held.push(text.clone()),
                Value::Array(bytes) => held.push(
                    bytes
                        .iter()
                        .map(|byte| format!("{:02x}", byte.as_u64().expect("a byte")))
                        .collect(),
                ),
                _ => {}
            }
        }
    }
    held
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

/// The first line of the log of the daemon under `root` that holds `words`, waited for up to [`BUDGET`].
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn wait_for_log_line(root: &Path, words: &str) -> String {
    let log = coordination_dir(root).join("eidnara.log");
    let deadline = Instant::now() + BUDGET;
    loop {
        let text = std::fs::read_to_string(&log).expect("the daemon's log");
        // A last line with no line feed is one the daemon still writes.
        let mut lines = text
            .split_inclusive('\n')
            .filter(|line| line.ends_with('\n'));
        if let Some(line) = lines.find(|line| line.contains(words)) {
            return line.to_owned();
        }
        assert!(
            Instant::now() < deadline,
            "no line of the log holds {words:?}: {text}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Holds that the portable contract's "Deployment" has each of `sentences`, with the section's white space joined.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn assert_deployment_says(sentences: &[String]) {
    let document = include_str!("../../../docs/portable-contract.md");
    let section = document
        .split("\n## ")
        .find_map(|section| section.strip_prefix("Deployment\n"));
    let section = section.expect("the contract's Deployment section");
    let section = section.split_whitespace().collect::<Vec<_>>().join(" ");
    for sentence in sentences {
        assert!(section.contains(sentence), "Deployment lacks: {sentence}");
    }
}

/// Asks `status` of the daemon under `root`, whose open of one store was refused, for up to [`BUDGET`] until it exits
/// other than 0, and holds the answer: exit 1 with `reason`, and the failing check `id` alone behind the lifecycle's two.
/// The daemon answers `host.status` from its last health sample, which can be of the moment ahead of the refusal.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn assert_status_fails(root: &Path, id: &str, reason: &str) {
    let deadline = Instant::now() + BUDGET;
    let out = loop {
        let out = run(root, &["status"]);
        if out.code != 0 || Instant::now() >= deadline {
            break out;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let status = out.json();
    assert_eq!(out.code, 1, "{status}");
    assert_result(&status, "status", false, "running", reason);
    assert_eq!(status["remediation"], "inspect_storage", "{status}");
    assert_eq!(
        status["checks"],
        serde_json::json!([
            {"id": "lifecycle.fences", "status": "pass", "reason": "healthy", "remediation": null},
            {"id": "lifecycle.publication", "status": "pass", "reason": "healthy", "remediation": null},
            {"id": id, "status": "fail", "reason": reason, "remediation": "inspect_storage"},
        ]),
        "{status}"
    );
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
            let _ = run(&self.root, &["stop"]);
        }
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
    // `--help` and `-h` are no value of any flag and no path: an operator who asks what to type commits nothing.
    let asked = ["--help", "-h"].map(|help| {
        [
            vec!["search", "recover", "--authorization", help],
            vec!["search", "abandon", "--operator", help, "--reason", "r"],
            vec!["search", "abandon", "--operator", "op", "--reason", help],
            vec!["install-search-admission", help, "c.json"],
            vec!["install-search-admission", "m.json", help],
            vec!["start", "--payload-dir", help],
            vec!["restart", "--payload-dir", help],
            vec!["start", "--payload-manifest-digest", help],
        ]
    });
    let asked = asked.iter().flatten().map(Vec::as_slice);
    for args in cases.iter().copied().chain(asked) {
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
    let release = format!(
        "eidnara-host {} ({})\n",
        daemon::release_contract::RELEASE_VERSION,
        daemon::release_contract::DAEMON_VERSION
    );
    let sum = |program: &Path| format!("{release}sha256: {}\n", file_sha256(program));
    assert_eq!(version.stdout, sum(Path::new(BIN)));

    // A copy with one more byte at its end is the same build and another program file.
    #[cfg(target_os = "linux")]
    {
        let copy = root.path().join("copy");
        std::fs::copy(BIN, &copy).expect("a copy");
        let longer = std::fs::OpenOptions::new().append(true).open(&copy);
        longer
            .and_then(|mut copy| copy.write_all(b"\n"))
            .expect("a longer copy");
        let sum_of_copy = sum(&copy);
        let version_of_copy = |mode| {
            std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(mode)).expect("mode");
            let asked = Command::new(&copy).arg("--version").output();
            asked.expect("the copy runs")
        };
        let full = std::fs::OpenOptions::new().write(true).open("/dev/full");
        let full = full.expect("/dev/full opens for writing");
        let printed = version_of_copy(0o700);
        assert_eq!(String::from_utf8_lossy(&printed.stdout), sum_of_copy);
        // The superuser reads a file of any mode.
        if !rustix::process::geteuid().is_root() {
            let unread = version_of_copy(0o100);
            assert_eq!(unread.status.code(), Some(1), "{unread:?}");
            assert_eq!(String::from_utf8_lossy(&unread.stdout), release);
            assert_eq!(String::from_utf8_lossy(&unread.stderr).lines().count(), 1);
            // An output that is refused as well keeps the status and that line, and gets its own.
            let mut refused = Command::new(&copy);
            let refused = refused.arg("--version").stdout(full).output();
            let refused = refused.expect("the copy runs");
            assert_eq!(refused.status.code(), Some(1), "{refused:?}");
            let said = [&unread.stderr[..], NOT_PRINTED.as_bytes()].concat();
            assert_eq!(refused.stderr, said);
        }

        // The image that runs is hashed, also where no file stands at its path any more.
        std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o700)).expect("mode");
        let held = std::fs::File::open(&copy).expect("the copy opens");
        std::fs::remove_file(&copy).expect("the copy goes");
        let held = format!(
            "/proc/{}/fd/{}",
            std::process::id(),
            std::os::fd::AsRawFd::as_raw_fd(&held)
        );
        let gone = Command::new(held).arg("--version").output().expect("runs");
        assert_eq!(String::from_utf8_lossy(&gone.stdout), sum_of_copy);
    }
    // Under the dynamic loader the image that runs is the loader, whose sum is no build's.
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    {
        let mut loader = Command::new("/lib64/ld-linux-x86-64.so.2");
        let loaded = loader.args([BIN, "--version"]).output().expect("runs");
        assert_eq!(loaded.status.code(), Some(1), "{loaded:?}");
        assert_eq!(String::from_utf8_lossy(&loaded.stdout), release);
        assert_eq!(String::from_utf8_lossy(&loaded.stderr).lines().count(), 1);
    }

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

    for help in [&["--help"][..], &["gateway", "--help"]] {
        assert_eq!(run(&data, help).code, 0, "{help:?}");
    }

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
    assert_eq!(out.stderr, "", "a root that holds no payload gets no line");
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
    cause_of(&out, Path::new("/nonexistent-eidnara-host-payload"));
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

/// A start leaves no trace of a daemon while it copies the files. A copy that was cut off lies there as well, and beside it another command can hold the transaction lock.
#[cfg(target_os = "linux")]
#[test]
fn a_look_reads_starting_while_a_start_copies_the_files() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let holder = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data))
        .expect("hold the transaction lock");
    host_runtime::generation::GenerationStore::open(Some(&data)).expect("store");
    let generations = host_runtime::lifecycle_dir_path(Some(&data))
        .expect("lifecycle directory")
        .join("generations");
    let copy = generations.join("tmp-0123456789abcdef");
    let look = |state: &str, reason: &str| {
        for command in ["probe", "status"] {
            let out = run(&data, &[command]);
            assert_eq!(out.code, 1);
            assert_result(&out.json(), "status", false, state, reason);
        }
    };
    look("stopped", "not_running");
    std::fs::create_dir(&copy).expect("a copy without its name");
    std::fs::set_permissions(&copy, std::fs::Permissions::from_mode(0o700)).expect("mode");
    look("stopped", "not_running");
    let writer = std::fs::File::open(&generations).expect("open the directory of the copies");
    writer.lock().expect("the lock of its writer");
    look("starting", "starting");
    drop(holder);
    look("starting", "starting");
    drop(writer);
    // A process that another test starts at this moment holds the writer's descriptor until its `exec`.
    let patience = Instant::now() + Duration::from_secs(5);
    while run(&data, &["probe"]).json()["reason"] == "starting" && Instant::now() < patience {}
    look("stopped", "not_running");
}

/// Nobody else ends it once its harness has ended, and it holds the lock that every other start waits for.
#[cfg(target_os = "linux")]
#[test]
fn a_start_that_hangs_ends_itself() {
    use std::os::unix::process::ExitStatusExt;
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let holder = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data))
        .expect("hold the transaction lock");
    let ended = host_command(&data, &["start"])
        .env("EIDNARA_HOST_TEST_LATE_START_SECONDS", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("eidnara-host runs");
    // One that does not end itself gives up on the lock and answers.
    assert_eq!(ended.signal(), Some(libc::SIGALRM));
    drop(holder);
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
    assert_cause_line(&wedged_out, "wedged", &data.join("eidnara/run"));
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
    cause_of(&out, &data.join("eidnara/lifecycle"));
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
                principal: None,
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: std::collections::BTreeMap::new(),
                provider_addresses: Default::default(),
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
    use support::gateway_process::{huge_page_flag, require_own_huge_page_flag};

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
    assert_eq!(value["versions"]["wire"], host_runtime::wire_digest());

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
    let launcher_keeps_huge_pages = || {
        let published = host_runtime::read_connection_file(&publication).expect("connection file");
        assert_eq!(
            huge_page_flag(&published.pid.to_string()),
            huge_page_flag("self"),
            "the launcher hands the daemon the huge-page setting it was started with"
        );
    };
    launcher_keeps_huge_pages();
    require_own_huge_page_flag();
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
    let sqlite_temporary = data.join("eidnara").join("sqlite-tmp");
    assert_eq!(
        std::fs::symlink_metadata(&sqlite_temporary)
            .expect("the serve entry point makes SQLite's temporary directory")
            .permissions()
            .mode()
            & 0o7777,
        0o700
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
    let named = run(
        &data,
        &["probe", "--payload-manifest-digest", &"a".repeat(64)],
    );
    let value = named.json();
    assert_result(&value, "status", false, "running", "native_payload_invalid");
    assert_eq!(value["checks"], mismatched.json()["checks"], "{value}");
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
    assert_eq!(value["versions"]["wire"], host_runtime::wire_digest());
    launcher_keeps_huge_pages();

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
    launcher_keeps_huge_pages();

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

/// The child process of [`stop_succeeds_beside_a_stopped_peer_with_unread_answers`]; see
/// [`support::stopped_peer::ask_and_stop`].
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "the child process of stop_succeeds_beside_a_stopped_peer_with_unread_answers"]
async fn a_peer_of_the_shipped_host_asks_for_pages_and_stops() {
    support::stopped_peer::ask_and_stop().await;
}

/// The most the shipped host's `stop` may take beside a stopped peer: the 2 s stall bound, the rest of the teardown and
/// a loaded machine's scheduling, short of the 10 s shutdown deadline.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const STOP_BESIDE_A_PEER: Duration = Duration::from_secs(8);

/// What the daemon's log says of a client that the stall rule retired.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const STALL_LINE: &str = "eidnara-host: closed a connection that left answers unread past the stall bound while another \
                          answer or the host's stop waited";

/// The shipped host end to end: beside a client that is stopped with page answers it never reads, which hold the
/// daemon's shared egress budget, `stop` exits 0 inside [`STOP_BESIDE_A_PEER`] and the daemon is stopped, with nobody
/// but the drain waiting behind that client. A daemon whose drain is no wait of the stall rule keeps the client to its
/// 10 s shutdown deadline. Nothing here asks for bytes of that budget ahead of the stop, since such a wait would retire
/// the client first. `host_shutdown_is_answered_while_the_egress_budget_is_spent` in the host runtime's dispatch tests
/// holds the stop's answer to the terminal reserve.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_succeeds_beside_a_stopped_peer_with_unread_answers() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let out = run(
        &data,
        &[
            "start",
            "--payload-dir",
            payload.to_str().expect("payload path"),
        ],
    );
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);

    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(&publication)
        .await
        .expect("published daemon authenticates");
    let readiness =
        support::stopped_peer::plugin_route(&client, support::stopped_peer::SMALL, "readiness")
            .await;
    support::direct_host::wait_for_store(&client, readiness, "readiness").await;
    support::stopped_peer::fill_workspaces(&client).await;

    let mut peer = support::stopped_peer::StoppedPeer::start(
        "a_peer_of_the_shipped_host_asks_for_pages_and_stops",
        &publication,
    )
    .await;
    // The daemon builds the pages that the peer asked for before it stopped, more than its ring takes. A stop that comes
    // ahead of them cancels them and meets no stall. The wait is no proof that they are built, which the line below is;
    // it is short of the frame deadline, and past the stall bound, so the drain retires the peer at once.
    tokio::time::sleep(Duration::from_secs(5)).await;
    let log = coordination_dir(&janitor.root).join("eidnara.log");
    let retired = || {
        let log = std::fs::read_to_string(&log).expect("the daemon's log");
        let texts = log.lines().filter_map(support::log_time::text_of);
        texts.filter(|text| *text == STALL_LINE).count()
    };
    assert_eq!(retired(), 0, "the peer stands until the stop");

    let asked = std::time::Instant::now();
    let stopped = tokio::task::spawn_blocking(move || run(&data, &["stop"]));
    let out = stopped.await.expect("stop runs");
    let took = asked.elapsed();
    eprintln!("the stop beside the stopped peer took {took:?}");
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;
    assert!(
        peer.stands(),
        "the peer's process stands stopped to the end"
    );
    assert!(
        took < STOP_BESIDE_A_PEER,
        "the stop beside the stopped peer took {took:?}"
    );
    // Nobody but the drain waited, so this line shows that the peer held the budget and that the drain retired it. The
    // daemon writes it on a thread that the stop does not wait for, and that its exit can cut short.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while retired() == 0 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(retired(), 1, "the drain retires the stopped peer");
    drop(peer);
    assert!(!publication.exists(), "publication removed at teardown");
    let probe = host_runtime::probe_lifecycle(
        Some(&janitor.root),
        &host_runtime::ProbeFreshness::default(),
    )
    .expect("probe");
    assert_eq!(probe.state, host_runtime::LifecycleState::Stopped);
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

/// The selection of the start of the daemon that runs, with the harnesses that joins have brought it since.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn selected_and_joined(data: &Path) -> Value {
    let selection = std::fs::read(selection_path(data)).expect("active selection");
    let mut held: Value = serde_json::from_slice(&selection).expect("selection json");
    let record = observed(data).record.expect("lifecycle record");
    let joined = format!("joined-harnesses-{}.json", record.daemon_id);
    if let Ok(joined) = std::fs::read(selection_path(data).with_file_name(joined)) {
        let joined: Value = serde_json::from_slice(&joined).expect("joined harnesses json");
        for (harness, digest) in joined.as_object().expect("an object") {
            assert!(held.get(harness).is_none(), "{harness} is in both: {held}");
            held[harness] = digest.clone();
        }
    }
    held
}

/// The names in the closure store of what joins have brought daemons.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn joined_files(data: &Path) -> Vec<String> {
    let store = selection_path(data);
    let store = std::fs::read_dir(store.parent().expect("closure root")).expect("closure root");
    store
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .into_string()
                .expect("a name")
        })
        .filter(|name| name.starts_with("joined-harnesses-"))
        .collect()
}

/// The lock's closure digest for `harness`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn locked_closure_digest(harness: &str) -> String {
    let lock: Value = serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
        .expect("production inputs lock");
    lock["harnesses"][harness]["closure"]["sha256"]
        .as_str()
        .expect("locked closure digest")
        .to_owned()
}

/// The lock's entries for the Pi releases it qualifies: that of the release installed at `install`, and another one.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn locked_pi_and_another(install: &Path) -> (Value, Value) {
    let package = install.join("node_modules/@earendil-works/pi-coding-agent/package.json");
    let package: Value = serde_json::from_slice(&std::fs::read(package).expect("installed Pi"))
        .expect("the installed package.json");
    let lock: Value = serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
        .expect("production inputs lock");
    let first = &lock["harnesses"]["pi"];
    let (installed, others): (Vec<&Value>, Vec<&Value>) = std::iter::once(first)
        .chain(first["also_qualified"].as_array().into_iter().flatten())
        .partition(|entry| entry["version"] == package["version"]);
    let installed = installed
        .first()
        .unwrap_or_else(|| panic!("the lock qualifies no Pi {}", package["version"]));
    let other = others.first().expect("the lock qualifies a second Pi");
    ((*installed).clone(), (*other).clone())
}

/// How a model call for `harness` ends on a running daemon that holds no credential: with the code of the refusal for a
/// harness the daemon lacks, or with the message of the run it starts for one it holds. That run opens the harness's
/// closure and ends at the missing credential, ahead of any process of the harness.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn model_call_end(data: &Path, harness: &str, session: &str) -> String {
    let publication = host_runtime::runtime_dir_path(Some(data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("client runtime");
    runtime.block_on(async {
        let client = host_runtime::Client::connect(&publication)
            .await
            .expect("published daemon authenticates");
        let route = client
            .open_route(
                host_runtime::RouteTarget {
                    module_id: "model_execution".to_owned(),
                    kind: host_runtime::TargetKind::ManagementSurface,
                },
                support::direct_host::identity(data, harness, session),
            )
            .await
            .expect("model_execution route opens");
        let mut body = support::direct_host::send_body("a call without a credential");
        body["params"]["model"]["provider"] = Value::from("openai");
        let end = match support::direct_host::try_request_json(&client, route, body).await {
            Err(refused) => refused.code().to_owned(),
            Ok(_) => {
                let subscribe = serde_json::json!({
                    "method": "session.subscribe",
                    "params": {"from": "start"}
                });
                let mut units = client
                    .request_stream(
                        route,
                        serde_json::to_vec(&subscribe).expect("subscribe serializes"),
                        host_runtime::RequestOptions {
                            timeout: BUDGET,
                            ..host_runtime::RequestOptions::default()
                        },
                    )
                    .await
                    .expect("subscription starts");
                let mut failure = None;
                while let Some(item) = units.next().await.expect("subscription settles") {
                    let item: Value = serde_json::from_slice(&item.body).expect("stream item JSON");
                    if let Some(message) = item["unit"]["error"]["message"].as_str() {
                        failure = Some(message.to_owned());
                    }
                }
                failure.expect("the run fails without a credential")
            }
        };
        client.close().await.expect("client closes");
        end
    })
}

/// A running daemon whose selection lacks a harness answers a start that supplies a candidate for it with
/// `already_running`, and keeps its daemon and its selection where the candidate cannot be copied. Each candidate
/// names the qualified digest over sources that hold none of the pinned bytes, as a fitting Pi package run by another
/// Node binary presents it. A start also joins where the selection names a harness whose closure is gone from disk, with
/// and without a candidate for that harness.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_join_stands_without_a_harness_it_cannot_copy() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let pi_install = root.path().join("pi-install");
    let other_node = root.path().join("other-node");
    std::fs::create_dir_all(pi_install.join("node_modules")).expect("pi install");
    std::fs::create_dir_all(&other_node).expect("other node dir");
    std::fs::write(other_node.join("node"), b"#!/bin/sh\nexit 0\n").expect("other node");
    std::fs::set_permissions(
        other_node.join("node"),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("other node mode");
    let credentials = serde_json::json!({"OPENAI_API_KEY": "owner-secret"});
    let bare = serde_json::json!({"schema": 2, "credentials": credentials});
    let with_pi = serde_json::json!({
        "schema": 2,
        "pi": {
            "manifest_sha256": locked_closure_digest("pi"),
            "source_roots": {"pi-install": pi_install, "runtime": other_node}
        },
        "credentials": credentials
    });
    let with_opencode = serde_json::json!({
        "schema": 2,
        "opencode": {
            "manifest_sha256": locked_closure_digest("opencode"),
            "source_roots": {"runtime": other_node}
        },
        "credentials": credentials
    });
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let started = run_with_envelope(&data, &["start", "--payload-dir", payload_arg], Some(&bare));
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "start failed: {} {}",
        started.stdout, started.stderr
    );
    let first_id = daemon_id(&data);
    let without_harness = std::fs::read(selection_path(&data)).expect("active selection");
    let mut selection: Value = serde_json::from_slice(&without_harness).expect("selection json");
    selection["opencode"] = locked_closure_digest("opencode").into();
    let closure_gone = serde_json::to_vec(&selection).expect("selection bytes");
    for (before, envelope) in [
        (&without_harness, &with_pi),
        (&without_harness, &with_opencode),
        (&closure_gone, &bare),
        (&closure_gone, &with_opencode),
    ] {
        std::fs::write(selection_path(&data), before).expect("running selection");
        let joined = run_with_envelope(&data, &["start"], Some(envelope));
        assert_eq!(
            joined.code, 0,
            "join failed: {} {}",
            joined.stdout, joined.stderr
        );
        assert_result(&joined.json(), "start", true, "running", "already_running");
        assert_eq!(
            daemon_id(&data),
            first_id,
            "a join never replaces the daemon"
        );
        assert_eq!(
            &std::fs::read(selection_path(&data)).expect("active selection after the join"),
            before,
            "a join keeps the running selection"
        );
    }
    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    janitor.active = false;
}

/// A start hands the daemon the address of the user's Bedrock gateway, and a join changes nothing of it. The status
/// shows its host, and nothing that the commands print or the daemon logs holds the password in it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_takes_the_users_bedrock_address_and_a_join_keeps_it() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let key = "owner-secret";
    let envelope = |address: &str| {
        serde_json::json!({
            "schema": 2,
            "credentials": {"OPENAI_API_KEY": key},
            "bedrock": {"endpoint": address, "force_http1": true},
        })
    };
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let refused = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&envelope("https://user:hunter-two@gw\u{0}.corp")),
    );
    assert_eq!(refused.code, 1);
    assert_eq!(refused.json()["reason"], "internal_error");
    let started = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&envelope("https://user:hunter-two@gw.corp:8443/v1")),
    );
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "start failed: {} {}",
        started.stdout, started.stderr
    );
    let joined = run_with_envelope(
        &data,
        &["start"],
        Some(&envelope("https://user:hunter-three@other.corp")),
    );
    assert_result(&joined.json(), "start", true, "running", "already_running");

    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(&publication)
        .await
        .expect("published daemon authenticates");
    let deadline = tokio::time::Instant::now() + BUDGET;
    let metrics = loop {
        let status = client.host_status().await.expect("host status");
        let model = &status.metrics["components"]["model_execution"]["metrics"];
        if !model.is_null() {
            assert_eq!(model["bedrock_endpoint"], "https://gw.corp:8443");
            break status.metrics.to_string();
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the host never reported its model execution"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    drop(client);
    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    janitor.active = false;
    let log = std::fs::read_to_string(coordination_dir(&data).join("eidnara.log")).expect("log");
    let told = [&refused, &started, &joined, &stopped]
        .map(|out| format!("{}{}", out.stdout, out.stderr))
        .concat();
    for text in [metrics, log, told] {
        assert!(!text.contains("hunter"), "{text}");
    }
}

/// A start hands the daemon the user's proxy and a copy of their certificates, and neither a join nor a second daemon that
/// finds the place taken changes them. No output, no log and no status answer holds the password of the proxy's address.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_takes_the_users_network_settings_and_a_join_changes_none() {
    use host_runtime::generation::{CurrentProfile, GenerationStore};

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let corp = root.path().join("corp.pem");
    let made = rcgen::generate_simple_self_signed(vec!["corp".to_owned()]).expect("certificate");
    std::fs::write(&corp, made.cert.pem()).expect("certificate file");
    let key = "owner-secret";
    let envelope = |proxy: &str, file: &Path| {
        serde_json::json!({
            "schema": 2,
            "credentials": {"OPENAI_API_KEY": key},
            "network": {
                "variables": {"HTTPS_PROXY": proxy, "no_proxy": "intern.corp"},
                "extra_ca_file": file,
                "left_out": {"HTTP_PROXY": "value_too_long"},
            }
        })
    };
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let first = envelope("http://user:hunter-two@proxy.corp", &corp);
    let started = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&first),
    );
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "start failed: {} {}",
        started.stdout, started.stderr
    );
    let copies = || -> Vec<(PathBuf, Vec<u8>)> {
        std::fs::read_dir(data.join("eidnara/harness-closures"))
            .expect("closure root")
            .map(|entry| entry.expect("entry").path())
            .filter(|path| path.to_string_lossy().contains("/extra-ca"))
            .map(|path| (path.clone(), std::fs::read(path).expect("a copy")))
            .collect()
    };
    let copied = copies();
    assert_eq!(copied.len(), 1, "one copy of the certificates");

    // A broken address and a file that is gone, by a harness that joins.
    let second = envelope("user:hunter-three@", &root.path().join("gone.pem"));
    let joined = run_with_envelope(&data, &["start"], Some(&second));
    assert_result(&joined.json(), "start", true, "running", "already_running");
    assert_eq!(copies(), copied, "the same copy");

    // A second daemon has read certificates of its own before it finds the place taken.
    let store = GenerationStore::open_probe(Some(&data)).expect("store");
    let Ok(CurrentProfile::Current(digest)) = store.expect("a staged generation").read_current()
    else {
        panic!("the start selected no generation");
    };
    let made = rcgen::generate_simple_self_signed(vec!["late".to_owned()]).expect("certificate");
    let late = root.path().join("late.pem");
    std::fs::write(&late, made.cert.pem()).expect("certificate file");
    let late = serde_json::json!({
        "schema": 3,
        "data_dir": data,
        "payload_manifest_digest": digest,
        "network": {"extra_ca_file": late},
    });
    let refused = run_with_envelope(&data, &["serve"], Some(&late));
    let taken = "another eidnara-host instance holds the lock";
    assert!(refused.stderr.contains(taken), "{}", refused.stderr);
    assert_eq!(copies(), copied, "the copy of the daemon that runs");

    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(&publication)
        .await
        .expect("published daemon authenticates");
    let deadline = tokio::time::Instant::now() + BUDGET;
    let metrics = loop {
        let status = client.host_status().await.expect("host status");
        let network = &status.metrics["components"]["model_execution"]["metrics"]["network"];
        if !network.is_null() {
            assert_eq!(
                *network,
                serde_json::json!({
                    "taken": ["HTTPS_PROXY", "no_proxy", "NODE_EXTRA_CA_CERTS"],
                    "left_out": {"HTTP_PROXY": "value_too_long"},
                })
            );
            break status.metrics.to_string();
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the host never named its network settings"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    drop(client);
    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    // The next daemon has no such setting, so no child reads the copy any more.
    let bare = serde_json::json!({"schema": 2, "credentials": {"OPENAI_API_KEY": key}});
    let next = run_with_envelope(&data, &["start", "--payload-dir", payload_arg], Some(&bare));
    assert_result(&next.json(), "start", true, "running", "started");
    assert!(copies().is_empty());
    assert_eq!(run(&data, &["stop"]).code, 0);
    janitor.active = false;
    let log = std::fs::read_to_string(coordination_dir(&data).join("eidnara.log")).expect("log");
    let told = [&started, &joined, &stopped]
        .map(|out| format!("{}{}", out.stdout, out.stderr))
        .concat();
    for text in [metrics, log, told] {
        for value in ["hunter", "proxy.corp", "intern.corp"] {
            assert!(!text.contains(value), "{value} in {text}");
        }
    }
}

/// A closure root that the release qualification names in the environment.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn named_closure_root(name: &str) -> PathBuf {
    PathBuf::from(std::env::var(name).unwrap_or_else(|_| panic!("{name} names a closure root")))
}

/// A join leaves out a harness that it cannot copy and answers as any join, so a root that lacks a file is named here.
/// The daemon takes a package that is not under Pi from beside it, where Pi's own installer lays it, and so does this.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn require_sources(digest: &str, root_name: &str, root: &Path) {
    let (harness, _, bytes) = daemon::production_inputs::QUALIFIED_HARNESS_CLOSURES
        .iter()
        .find(|(_, qualified, _)| *qualified == digest)
        .expect("qualified closure");
    let manifest: Value = serde_json::from_str(bytes).expect("closure manifest");
    for node in manifest["nodes"].as_array().expect("closure nodes") {
        if node["source_root"] == root_name {
            let path = node["source_path"].as_str().expect("source path");
            let named = root.join(path);
            let is_absent = named
                .symlink_metadata()
                .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound);
            let beside = path
                .rsplit_once("/node_modules/")
                .and_then(|(above, file)| {
                    let (outer, _) = above.rsplit_once("node_modules/")?;
                    Some(root.join(format!("{outer}node_modules/{file}")))
                });
            let source = beside.filter(|_| is_absent).unwrap_or(named);
            assert!(
                source.is_file() && file_sha256(&source) == node["sha256"],
                "{harness}'s root {root_name} does not hold the pinned {}",
                source.display()
            );
        }
    }
}

/// The envelope of an OpenCode session without credentials, over the pinned bytes.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn opencode_envelope() -> Value {
    let runtime = named_closure_root("EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT");
    require_sources(&locked_closure_digest("opencode"), "runtime", &runtime);
    serde_json::json!({
        "schema": 2,
        "opencode": {
            "manifest_sha256": locked_closure_digest("opencode"),
            "source_roots": {"runtime": runtime}
        }
    })
}

/// The digest of the generation that a start under `data` selected.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn current_digest(data: &Path) -> String {
    use host_runtime::generation::{CurrentProfile, GenerationStore};
    let store = GenerationStore::open_probe(Some(data)).expect("store");
    let Ok(CurrentProfile::Current(digest)) = store.expect("a staged generation").read_current()
    else {
        panic!("the start selected no generation");
    };
    digest
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn observed(data: &Path) -> host_runtime::LifecycleProbe {
    host_runtime::probe_lifecycle(Some(data), &host_runtime::ProbeFreshness::default())
        .expect("probe")
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn await_state(data: &Path, state: host_runtime::LifecycleState) {
    let deadline = Instant::now() + BUDGET;
    while observed(data).state != state {
        assert!(Instant::now() < deadline, "the daemon is not {state:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A daemon that no launcher of this root started: `serve` with the generation `digest`, no harness and `credentials`.
/// Returns once it runs, with its own selection written.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn serve_unlaunched(data: &Path, digest: &str, credentials: Value) -> std::process::Child {
    let mut child = Command::new(BIN)
        .arg("serve")
        .env_clear()
        .env("XDG_DATA_HOME", data)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("serve spawns");
    let envelope = serde_json::json!({
        "schema": 3,
        "data_dir": data,
        "payload_manifest_digest": digest,
        "credentials": credentials
    });
    let mut stdin = child.stdin.take().expect("serve stdin");
    stdin
        .write_all(&serde_json::to_vec(&envelope).expect("startup envelope serializes"))
        .expect("startup envelope writes");
    drop(stdin);
    // Behind a daemon that was killed, its record and its publication still match and read as running.
    let deadline = Instant::now() + BUDGET;
    while observed(data).record.map(|record| record.pid) != Some(child.id()) {
        assert!(Instant::now() < deadline, "the daemon writes no record");
        std::thread::sleep(Duration::from_millis(20));
    }
    await_state(data, host_runtime::LifecycleState::Running);
    child
}

/// A start brings a harness to a daemon of its own inputs lock alone. A daemon of another build's generation, at the
/// same version, answers `already_running`, keeps its selection byte for byte and gets no copy. So does one of this
/// build that was started with a key that the session does not show, also where it shows another one, and one whose store
/// cannot take the copy. Each answer has a warning that says why. The same envelope brings the harness to a daemon without
/// a key.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_join_brings_no_harness_to_a_daemon_of_another_inputs_lock() {
    use host_runtime::generation::{GenerationStore, SourceSpec, StageMeta};
    use std::collections::BTreeSet;
    require_debug_build();
    let envelope = opencode_envelope();
    let digest = locked_closure_digest("opencode");
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let start_by_hand = || {
        let started = run(&data, &["start", "--payload-dir", payload_arg]);
        assert_result(&started.json(), "start", true, "running", "started");
    };
    let stop = || {
        let stopped = run(&data, &["stop"]);
        assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
    };
    let assert_left_out = |answer: &Value, left_out: Option<&str>| {
        let checks = answer["checks"].as_array().expect("checks");
        let warning = checks
            .iter()
            .find(|check| check["id"] == "artifact.harness_copy");
        assert_eq!(
            warning.map(|check| (check["status"].as_str(), check["reason"].as_str())),
            left_out.map(|reason| (Some("warn"), Some(reason)))
        );
    };
    let join = |left_out: Option<&str>| {
        let joined = run_with_envelope(&data, &["start"], Some(&envelope)).json();
        assert_result(&joined, "start", true, "running", "already_running");
        assert_left_out(&joined, left_out);
        assert_eq!(joined_files(&data).is_empty(), left_out.is_some());
        std::fs::read(selection_path(&data)).expect("active selection")
    };
    start_by_hand();
    stop();
    let another_build = {
        let _transaction = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data))
            .expect("lifecycle transaction");
        GenerationStore::open(Some(&data))
            .expect("generation store")
            .stage_and_promote(
                &[SourceSpec {
                    rel_path: "payload/bin/eidnara-host".to_owned(),
                    source: PathBuf::from(BIN),
                    executable: true,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &StageMeta {
                    target: "linux-x64-gnu".to_owned(),
                    release_contract_sha256: daemon::release_contract::release_contract_sha256()
                        .to_owned(),
                    inputs_lock_sha256: "b".repeat(64),
                    source_payload_manifest_sha256: "c".repeat(64),
                },
                &BTreeSet::from([current_digest(&data)]),
            )
            .expect("stage another build's generation")
    };
    let mut other = serve_unlaunched(&data, &another_build, serde_json::json!({}));
    let before = std::fs::read(selection_path(&data)).expect("active selection");
    assert_eq!(
        join(Some("harness_inputs_differ")),
        before,
        "the selection stays as the daemon wrote it"
    );
    let copy = selection_path(&data).with_file_name(&digest);
    assert!(!copy.exists(), "nothing is copied for it");
    stop();
    assert!(other.wait().expect("serve ends").success());

    let key = "owner-secret";
    let with_a_key_alone = serde_json::json!({
        "schema": 2,
        "credentials": {KEY_NAME: key}
    });
    let started = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&with_a_key_alone),
    );
    assert_result(&started.json(), "start", true, "running", "started");
    let before = std::fs::read(selection_path(&data)).expect("active selection");
    assert_eq!(join(Some("harness_credentials_differ")), before);
    let key = "another-owner-secret";
    let mut with_another_key = envelope.clone();
    with_another_key["credentials"] = serde_json::json!({KEY_NAME: key});
    let joined = run_with_envelope(&data, &["start"], Some(&with_another_key)).json();
    assert_result(&joined, "start", true, "running", "already_running");
    assert_left_out(&joined, Some("harness_credentials_differ"));
    assert!(
        !copy.exists(),
        "nothing is copied for a session without the key"
    );
    stop();

    start_by_hand();
    let before = std::fs::read(selection_path(&data)).expect("active selection");
    std::fs::write(&copy, b"in the way of the copy").expect("a file at the name of the copy");
    assert_eq!(join(Some("harness_copy_unwritable")), before);
    std::fs::remove_file(&copy).expect("the name is free");
    assert_eq!(join(None), before, "a join writes beside the selection");
    let selected = selected_and_joined(&data);
    assert_eq!(selected["opencode"], Value::from(digest.as_str()));
    assert!(copy.is_dir());
    stop();
    assert_eq!(
        joined_files(&data),
        Vec::<String>::new(),
        "a stop removes it"
    );

    // A fresh start goes on without a copy that it cannot write, and says so too.
    std::fs::remove_dir_all(&copy).expect("the copy goes");
    std::fs::write(&copy, b"in the way of the copy").expect("a file at the name of the copy");
    let started = run_with_envelope(
        &data,
        &["start", "--payload-dir", payload_arg],
        Some(&envelope),
    )
    .json();
    assert_result(&started, "start", true, "running", "started");
    assert_left_out(&started, Some("harness_copy_unwritable"));
    stop();
    janitor.active = false;
}

/// A start that is held between its copy and its commit, while its daemon is killed and another one takes the root,
/// writes nothing over the selection of that one, and what it writes is of the daemon that is gone.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_join_leaves_the_selection_of_a_successor() {
    use support::command_gate::{gate_in, hold_at};
    require_debug_build();
    let envelope = opencode_envelope();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let started = run(
        &data,
        &[
            "start",
            "--payload-dir",
            payload.to_str().expect("payload path"),
        ],
    );
    assert_result(&started.json(), "start", true, "running", "started");
    let generation = current_digest(&data);

    let gate = gate_in(root.path());
    let mut join = Command::new(BIN)
        .arg("start")
        .env_clear()
        .env("XDG_DATA_HOME", &data)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
        .env("EIDNARA_NAMESPACE_CHECK_GATE", &gate)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the join spawns");
    let mut stdin = join.stdin.take().expect("launcher stdin");
    stdin
        .write_all(&serde_json::to_vec(&envelope).expect("launcher envelope serializes"))
        .expect("launcher envelope writes");
    drop(stdin);
    let held = hold_at(&gate, &mut join);
    let copy = selection_path(&data).with_file_name(locked_closure_digest("opencode"));
    assert!(copy.is_dir(), "the join has a harness to bring");

    let incumbent = observed(&data).record.expect("lifecycle record").pid;
    let pid = i32::try_from(incumbent)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .expect("the daemon's process id");
    rustix::process::kill_process(pid, rustix::process::Signal::KILL).expect("the daemon dies");
    await_state(&data, host_runtime::LifecycleState::Stopped);
    let key = "successor-secret";
    let mut successor = serve_unlaunched(&data, &generation, serde_json::json!({KEY_NAME: key}));
    let written = std::fs::read(selection_path(&data)).expect("the successor's selection");

    drop(held);
    let joined = join.wait_with_output().expect("the join ends");
    let answer: Value = serde_json::from_slice(&joined.stdout).expect("one JSON line");
    assert_result(&answer, "start", true, "running", "already_running");
    assert_eq!(
        std::fs::read(selection_path(&data)).expect("active selection"),
        written
    );
    assert_eq!(joined_files(&data).len(), 1);
    assert!(selected_and_joined(&data).get("opencode").is_none());
    let stopped = run(&data, &["stop"]);
    assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
    assert_eq!(joined_files(&data), Vec::<String>::new());
    janitor.active = false;
    assert!(successor.wait().expect("serve ends").success());
}

/// Pi and OpenCode share one daemon in either start order. The first harness's start selects its closure. The other
/// harness's start joins with `already_running`, copies its closure and names it beside the selection, and the daemon that
/// runs takes that harness in at the next call for it. A later join changes nothing, also one of a session of the other
/// qualified Pi release, which the daemon goes on without. Its log names the release that it runs. A restart keeps both.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_PI_CLOSURE_INSTALL_ROOT, EIDNARA_PI_CLOSURE_RUNTIME_ROOT and \
            EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn pi_and_opencode_share_a_daemon_in_either_start_order() {
    require_debug_build();
    let pi_install = named_closure_root("EIDNARA_PI_CLOSURE_INSTALL_ROOT");
    let pi_runtime = named_closure_root("EIDNARA_PI_CLOSURE_RUNTIME_ROOT");
    let (pi, other_pi) = locked_pi_and_another(&pi_install);
    let digest_of = |entry: &Value| {
        let digest = entry["closure"]["sha256"].as_str();
        digest.expect("locked closure digest").to_owned()
    };
    let pi_digest = digest_of(&pi);
    let other_pi_digest = digest_of(&other_pi);
    // The layout of `npm install --global --prefix P`, whose root is `P/lib`: Pi's packages lie below Pi's own directory.
    require_sources(&pi_digest, "pi-install", &pi_install);
    require_sources(&pi_digest, "runtime", &pi_runtime);
    let opencode_digest = locked_closure_digest("opencode");
    let with_pi = serde_json::json!({
        "schema": 2,
        "pi": {
            "manifest_sha256": pi_digest,
            "source_roots": {"pi-install": pi_install, "runtime": pi_runtime}
        }
    });
    // Its sources hold the installed release, so a copy of it fails.
    let with_other_pi = {
        let mut envelope = with_pi.clone();
        envelope["pi"]["manifest_sha256"] = serde_json::json!(other_pi_digest);
        envelope
    };
    let with_opencode = opencode_envelope();
    let selected = selected_and_joined;
    let absent = "host.harness_unavailable";
    let held = |harness: &str| format!("{harness} harness_unavailable: credential_missing");
    let opencode_start = ("opencode", &with_opencode, &opencode_digest);
    let pi_start = ("pi", &with_pi, &pi_digest);
    for (first, second) in [(opencode_start, pi_start), (pi_start, opencode_start)] {
        let (first_name, first_envelope, first_digest) = first;
        let (second_name, second_envelope, second_digest) = second;
        let root = tempfile::tempdir().expect("root");
        let data = root.path().join("data");
        let payload = root.path().join("payload");
        write_payload(&payload);
        let payload_arg = payload.to_str().expect("payload path");
        let mut janitor = DaemonJanitor {
            root: data.clone(),
            active: false,
        };
        let started = run_with_envelope(
            &data,
            &["start", "--payload-dir", payload_arg],
            Some(first_envelope),
        );
        janitor.active = true;
        assert_eq!(
            started.code, 0,
            "start failed: {} {}",
            started.stdout, started.stderr
        );
        let first_id = daemon_id(&data);
        let mut expected = selected(&data);
        assert_eq!(expected[first_name], Value::from(first_digest.as_str()));
        assert!(expected.get(second_name).is_none(), "{expected}");
        assert_eq!(
            model_call_end(&data, first_name, "started"),
            held(first_name)
        );
        assert_eq!(model_call_end(&data, second_name, "started"), absent);

        expected[second_name] = Value::from(second_digest.as_str());
        for (session, envelope) in [
            ("joined", second_envelope),
            ("joined again", second_envelope),
            ("first again", first_envelope),
            ("joined by another Pi", &with_other_pi),
        ] {
            let joined = run_with_envelope(&data, &["start"], Some(envelope));
            assert_eq!(
                joined.code, 0,
                "join failed: {} {}",
                joined.stdout, joined.stderr
            );
            assert_result(&joined.json(), "start", true, "running", "already_running");
            assert_eq!(
                daemon_id(&data),
                first_id,
                "a join never replaces the daemon"
            );
            assert_eq!(selected(&data), expected, "the selection holds both");
            assert_eq!(
                model_call_end(&data, second_name, session),
                held(second_name)
            );
        }
        let other_copy = selection_path(&data).with_file_name(&other_pi_digest);
        assert!(
            !other_copy.exists(),
            "the join copies nothing of the other Pi release"
        );
        let log = std::fs::read_to_string(coordination_dir(&data).join("eidnara.log"))
            .expect("daemon log");
        let version = pi["version"].as_str().expect("Pi release");
        let runs = format!(
            "eidnara-host serve: pi model calls run on @earendil-works/pi-coding-agent {version}, closure {pi_digest}"
        );
        let texts = log.lines().filter_map(support::log_time::text_of);
        assert_eq!(texts.filter(|text| *text == runs).count(), 1, "{log}");

        let restarted = run_with_envelope(
            &data,
            &["restart", "--payload-dir", payload_arg],
            Some(first_envelope),
        );
        assert_eq!(
            restarted.code, 0,
            "restart failed: {} {}",
            restarted.stdout, restarted.stderr
        );
        assert_ne!(daemon_id(&data), first_id, "a restart replaces the daemon");
        assert_eq!(selected(&data)[second_name], expected[second_name]);
        for harness in [first_name, second_name] {
            assert_eq!(model_call_end(&data, harness, "restarted"), held(harness));
        }
        let stopped = run(&data, &["stop"]);
        assert_eq!(stopped.code, 0);
        janitor.active = false;
    }
}

/// A local port that keeps the first line of each request that comes in and refuses it, so nothing leaves the machine.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
struct Door {
    address: String,
    lines: std::sync::mpsc::Receiver<String>,
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const REFUSED: &[u8] = b"HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const DOOR_DRAIN: &str = "drain test door";

/// The first line of a request, once its head is read.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn first_line(request: &mut impl std::io::BufRead) -> Option<String> {
    let mut first = None;
    loop {
        let mut line = String::new();
        match request.read_line(&mut line) {
            Ok(read) if read > 0 && !line.trim_end().is_empty() => {
                first.get_or_insert_with(|| line.trim_end().to_owned());
            }
            _ => return first,
        }
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn door() -> Door {
    use std::io::BufReader;
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("a local port");
    let address = listener.local_addr().expect("its address").to_string();
    let (told, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A client can open a connection and send nothing yet, and the next one waits behind it.
            let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
            let mut request = BufReader::new(stream);
            let Some(first) = first_line(&mut request) else {
                continue;
            };
            // Told ahead of the answer: a caller that has it can end.
            let drained = first == DOOR_DRAIN;
            if told.send(first).is_err() || drained {
                return;
            }
            let _ = request.get_mut().write_all(REFUSED);
        }
    });
    Door { address, lines }
}

/// With the child reaped, a last connection to a sequential `door()` comes behind its queued requests.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn drain_door(door: Door) -> Vec<String> {
    let address = door.address.parse().expect("door address");
    let mut signal =
        std::net::TcpStream::connect_timeout(&address, BUDGET).expect("door drain connects");
    write!(signal, "{DOOR_DRAIN}\r\n\r\n").expect("door drain writes");
    let deadline = Instant::now() + BUDGET;
    let mut lines = Vec::new();
    loop {
        let line = door
            .lines
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .expect("door drain reaches the end of its requests");
        if line == DOOR_DRAIN {
            return lines;
        }
        lines.push(line);
    }
}

/// A company's proxy: it ends the encrypted connection to Anthropic itself, under an authority of its own, whose
/// certificate stands beside it as PEM. It keeps the first line of each request, those inside such a connection among
/// them, and refuses them all.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn opening_door() -> (Door, String) {
    use std::io::BufReader;
    use std::sync::Arc;
    const HOST: &str = "api.anthropic.com";
    let named = |name: &str, alternatives: Vec<String>| {
        let mut params = rcgen::CertificateParams::new(alternatives).expect("parameters");
        // Two certificates of one name would read as one that signed itself.
        params.distinguished_name = rcgen::DistinguishedName::new();
        params
            .distinguished_name
            .push(rcgen::DnType::CommonName, name);
        params
    };
    let mut params = named("Corp authority", Vec::new());
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    params.key_usages = vec![rcgen::KeyUsagePurpose::KeyCertSign];
    let key = rcgen::KeyPair::generate().expect("the authority's key");
    let authority = rcgen::CertifiedIssuer::self_signed(params, key).expect("the authority");
    let leaf_key = rcgen::KeyPair::generate().expect("the leaf's key");
    let leaf = named(HOST, vec![HOST.to_owned()])
        .signed_by(&leaf_key, &authority)
        .expect("the leaf");
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("protocol versions")
        .with_no_client_auth()
        .with_single_cert(
            vec![leaf.der().clone()],
            rustls::pki_types::PrivateKeyDer::try_from(leaf_key.serialize_der()).expect("a key"),
        )
        .expect("the proxy's certificate");
    let config = Arc::new(config);
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).expect("a local port");
    let address = listener.local_addr().expect("its address").to_string();
    let (told, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let (told, config) = (told.clone(), Arc::clone(&config));
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let Some(line) = first_line(&mut BufReader::new(&stream)) else {
                    return;
                };
                let opens = line.starts_with(&format!("CONNECT {HOST}:443 "));
                let _ = told.send(line);
                if !opens {
                    let _ = stream.write_all(REFUSED);
                    return;
                }
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n\r\n");
                let mut inside = rustls::ServerConnection::new(config).expect("a connection");
                let mut request = BufReader::new(rustls::Stream::new(&mut inside, &mut stream));
                // A client that does not trust the authority ends the handshake.
                if let Some(line) = first_line(&mut request) {
                    let _ = told.send(line);
                    let _ = request.get_mut().write_all(REFUSED);
                }
            });
        }
    });
    let pem = AsRef::<rcgen::Certificate>::as_ref(&authority).pem();
    (Door { address, lines }, pem)
}

/// The envelope of a Pi session without credentials, over the pinned bytes.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn pi_envelope() -> Value {
    let install = named_closure_root("EIDNARA_PI_CLOSURE_INSTALL_ROOT");
    let runtime = named_closure_root("EIDNARA_PI_CLOSURE_RUNTIME_ROOT");
    let (pi, _) = locked_pi_and_another(&install);
    let digest = pi["closure"]["sha256"].as_str().expect("closure digest");
    require_sources(digest, "pi-install", &install);
    require_sources(digest, "runtime", &runtime);
    serde_json::json!({
        "schema": 2,
        "pi": {
            "manifest_sha256": digest,
            "source_roots": {"pi-install": install, "runtime": runtime}
        }
    })
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
enum AfterWitness {
    LeaveRunning,
    CancelAndWait,
}

/// Has the daemon under `data` call `model`, a provider and a name, for a session of `harness` that holds the daemon's
/// own `credentials`. Waits for a request that begins with `wanted` at `door`, then settles the run if requested. Gives
/// the requests that came in ahead of it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn await_model_call(
    data: &Path,
    harness: &str,
    model: (&str, &str),
    credentials: &Value,
    door: &Door,
    wanted: &str,
    after_witness: AfterWitness,
) -> Vec<String> {
    use host_runtime::model_execution::subprocess::EnvSnapshot;
    use std::ffi::OsString;
    let publication = host_runtime::runtime_dir_path(Some(data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let connection = host_runtime::read_connection_file(&publication).expect("connection file");
    let key: [u8; 32] = connection.key.as_slice().try_into().expect("a whole key");
    let rows = credentials.as_object().expect("credential rows");
    let rows = rows.iter().map(|(name, value)| {
        let value = value.as_str().expect("a text");
        (OsString::from(name), OsString::from(value))
    });
    let (provider, name) = model;
    let claim = EnvSnapshot::capture_from(rows)
        .expect("credential snapshot")
        .source_claim(&key, harness, provider, None)
        .expect("the claim of the session");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("client runtime");
    runtime.block_on(async {
        let client = host_runtime::Client::connect(&publication)
            .await
            .expect("published daemon authenticates");
        let mut identity = support::direct_host::identity(data, harness, "called");
        identity
            .credential_fingerprints
            .insert(provider.to_owned(), claim);
        identity
            .provider_addresses
            .insert(provider.to_owned(), "not_moved".to_owned());
        let target = host_runtime::RouteTarget {
            module_id: "model_execution".to_owned(),
            kind: host_runtime::TargetKind::ManagementSurface,
        };
        let route = client
            .open_route(target, identity)
            .await
            .expect("model_execution route opens");
        let mut body = support::direct_host::send_body("a call that comes in at a local port");
        body["params"]["model"] = serde_json::json!({"provider": provider, "model": name});
        let sent = support::direct_host::request_json(&client, route, body).await;
        let run_id = sent["run_id"].as_str().expect("the model call's run id");
        let deadline = tokio::time::Instant::now() + 2 * BUDGET;
        let mut others = Vec::new();
        loop {
            match door.lines.try_recv() {
                Ok(line) if line.starts_with(wanted) => break,
                Ok(line) => others.push(line),
                Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "no request of {harness} begins with {wanted:?}: {others:?}"
            );
        }
        if matches!(after_witness, AfterWitness::CancelAndWait) {
            let run = |method| serde_json::json!({"method": method, "params": {"run_id": run_id}});
            let cancelled =
                support::direct_host::request_json(&client, route, run("run.cancel")).await;
            assert_eq!(cancelled["ok"], true);
            let status =
                support::direct_host::request_json(&client, route, run("run.status")).await;
            assert_eq!(status["run_id"], run_id);
            assert!(
                matches!(
                    status["state"].as_str(),
                    Some("cancelled" | "failed" | "completed")
                ),
                "{status}"
            );
        }
        client.close().await.expect("client closes");
        others
    })
}

/// A daemon that `first` starts and `second` joins, each envelope with the same credentials.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn started_and_joined(root: &Path, first: &Value, second: &Value) -> (PathBuf, DaemonJanitor) {
    let data = root.join("data");
    let payload = root.join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let started = run_with_envelope(&data, &["start", "--payload-dir", payload_arg], Some(first));
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "start failed: {} {}",
        started.stdout, started.stderr
    );
    let joined = run_with_envelope(&data, &["start"], Some(second));
    assert_result(&joined.json(), "start", true, "running", "already_running");
    (data, janitor)
}

/// A Bedrock call of Pi comes in at the address that the daemon was started with: where Pi started it, and where Pi
/// joined a daemon that OpenCode had started and brought itself along. The address of the session that joins gets none.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_PI_CLOSURE_INSTALL_ROOT, EIDNARA_PI_CLOSURE_RUNTIME_ROOT and \
            EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_bedrock_call_of_pi_comes_in_at_the_address_of_the_daemons_start() {
    require_debug_build();
    let (id, key) = ("made-id", "made-key");
    let credentials = serde_json::json!({
        "AWS_ACCESS_KEY_ID": id,
        "AWS_SECRET_ACCESS_KEY": key,
        "AWS_REGION": "us-east-1"
    });
    let model = (
        "amazon-bedrock",
        "us.anthropic.claude-haiku-4-5-20251001-v1:0",
    );
    let with_pi = pi_envelope();
    for first in [&with_pi, &opencode_envelope()] {
        let (started, joined) = (door(), door());
        let to = |harness: &Value, door: &Door| {
            let mut envelope = harness.clone();
            envelope["credentials"] = credentials.clone();
            envelope["bedrock"] = serde_json::json!({
                "endpoint": format!("http://{}", door.address),
                "force_http1": true
            });
            envelope
        };
        let root = tempfile::tempdir().expect("root");
        let (data, mut janitor) =
            started_and_joined(root.path(), &to(first, &started), &to(&with_pi, &joined));
        await_model_call(
            &data,
            "pi",
            model,
            &credentials,
            &started,
            "POST /model/",
            AfterWitness::LeaveRunning,
        );
        assert_eq!(
            joined.lines.try_recv().ok(),
            None,
            "the address of the join"
        );
        let stopped = run(&data, &["stop"]);
        assert_eq!(stopped.code, 0);
        janitor.active = false;
    }
}

/// Each harness's provider CONNECT reaches the proxy of the daemon's starter in both start orders.
/// After the run settles, neither retry nor a queued observation can hide a request to the join proxy.
/// Up to its cancel behind the first provider CONNECT, OpenCode sends the starter's proxy no other request.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_PI_CLOSURE_INSTALL_ROOT, EIDNARA_PI_CLOSURE_RUNTIME_ROOT and \
            EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_model_call_goes_through_the_proxy_of_the_daemons_start() {
    require_debug_build();
    let key = "made-key";
    let credentials = serde_json::json!({"ANTHROPIC_API_KEY": key});
    let model = ("anthropic", "claude-haiku-4-5");
    let (with_pi, with_opencode) = (pi_envelope(), opencode_envelope());
    let through = |harness: &Value, door: &Door| {
        let mut envelope = harness.clone();
        envelope["credentials"] = credentials.clone();
        let proxy = format!("http://{}", door.address);
        envelope["network"] = serde_json::json!({"variables": {"HTTPS_PROXY": proxy}});
        envelope
    };
    for (starter, first, second) in [
        ("pi", &with_pi, &with_opencode),
        ("opencode", &with_opencode, &with_pi),
    ] {
        for harness in ["pi", "opencode"] {
            // One child per daemon and listener pair: a Pi retry cannot witness OpenCode's call.
            let (started, joined) = (door(), door());
            let root = tempfile::tempdir().expect("root");
            let (data, mut janitor) = started_and_joined(
                root.path(),
                &through(first, &started),
                &through(second, &joined),
            );
            let wanted = "CONNECT api.anthropic.com:443 ";
            let mut asked = await_model_call(
                &data,
                harness,
                model,
                &credentials,
                &started,
                wanted,
                AfterWitness::CancelAndWait,
            );
            let stopped = run(&data, &["stop"]);
            assert_eq!(stopped.code, 0, "{starter} start, {harness} call");
            assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
            janitor.active = false;
            asked.extend(drain_door(started));
            // No fetch of the list of models and no question to the npm registry comes ahead of the cancel. What a
            // run asks behind an answer, or past the proxy, is not seen here. The host's `/etc/opencode` is read, and an
            // address among its `instructions` fails this.
            if harness == "opencode" {
                asked.retain(|line| !line.starts_with(wanted));
                assert!(
                    asked.is_empty(),
                    "{starter} start, {harness} call asked a host beside the provider: {asked:?}"
                );
            }
            let other = drain_door(joined);
            assert!(
                other.is_empty(),
                "{starter} start, {harness} call touched the join proxy: {other:?}"
            );
        }
    }
}

/// Behind a company's proxy that opens the encrypted connection, a model call of either harness comes through where the
/// daemon was started with that authority's certificate, and ends at the handshake where it was started without.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_PI_CLOSURE_INSTALL_ROOT, EIDNARA_PI_CLOSURE_RUNTIME_ROOT and \
            EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_model_call_trusts_the_certificates_of_the_daemons_start() {
    require_debug_build();
    let key = "made-key";
    let credentials = serde_json::json!({"ANTHROPIC_API_KEY": key});
    let model = ("anthropic", "claude-haiku-4-5");
    for (harness, mut envelope) in [("pi", pi_envelope()), ("opencode", opencode_envelope())] {
        for trusts in [true, false] {
            // A door and a daemon for each: a call that is tried again would else be taken for the next one's.
            let (door, authority) = opening_door();
            let root = tempfile::tempdir().expect("root");
            let corp = root.path().join("corp.pem");
            std::fs::write(&corp, authority).expect("certificate file");
            let proxy = format!("http://{}", door.address);
            envelope["credentials"] = credentials.clone();
            envelope["network"] = serde_json::json!({"variables": {"HTTPS_PROXY": proxy}});
            if trusts {
                envelope["network"]["extra_ca_file"] = serde_json::json!(corp);
            }
            let (data, mut janitor) = started_and_joined(root.path(), &envelope, &envelope);
            if trusts {
                let wanted = "POST /v1/messages";
                await_model_call(
                    &data,
                    harness,
                    model,
                    &credentials,
                    &door,
                    wanted,
                    AfterWitness::LeaveRunning,
                );
            } else {
                let wanted = "CONNECT api.anthropic.com:443 ";
                await_model_call(
                    &data,
                    harness,
                    model,
                    &credentials,
                    &door,
                    wanted,
                    AfterWitness::LeaveRunning,
                );
                let end = Instant::now() + Duration::from_secs(10);
                while let Ok(line) = door
                    .lines
                    .recv_timeout(end.saturating_duration_since(Instant::now()))
                {
                    assert!(line.starts_with("CONNECT "), "{harness}: {line:?}");
                }
            }
            assert_eq!(run(&data, &["stop"]).code, 0);
            janitor.active = false;
        }
    }
}

/// OpenCode was upgraded since the daemon copied the pinned release. The plugin offers the program of the new release,
/// or names the digest alone, and a fresh start selects the copy that the store has, also behind a start by Pi. A
/// daemon that runs without the harness stays without it at a restart that names the digest alone. A join that does so
/// brings it the copy, and stands without the harness where a byte of the copy has changed or the copy is gone.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_fresh_start_behind_an_upgrade_of_opencode_selects_the_copy_it_has() {
    use std::os::unix::fs::FileExt as _;
    require_debug_build();
    let pinned = std::env::var("EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT").expect("closure root");
    let digest = locked_closure_digest("opencode");
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let upgraded = root.path().join("opencode");
    std::fs::write(&upgraded, b"another release").expect("another release");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let opencode =
        |roots: Value| serde_json::json!({"manifest_sha256": digest, "source_roots": roots});
    for opencode in [
        Some(opencode(serde_json::json!({"runtime": pinned}))),
        Some(opencode(serde_json::json!({"runtime": upgraded}))),
        None,
        Some(opencode(serde_json::json!({}))),
    ] {
        let mut envelope = serde_json::json!({
            "schema": 2,
            "credentials": {"OPENAI_API_KEY": "owner-secret"}
        });
        if let Some(opencode) = &opencode {
            envelope["opencode"] = opencode.clone();
        }
        let started = run_with_envelope(
            &data,
            &[
                "start",
                "--payload-dir",
                payload.to_str().expect("payload path"),
            ],
            Some(&envelope),
        );
        janitor.active = true;
        assert_eq!(
            started.code, 0,
            "start failed: {} {}",
            started.stdout, started.stderr
        );
        let selection = std::fs::read(selection_path(&data)).expect("active selection");
        let selection: Value = serde_json::from_slice(&selection).expect("selection json");
        let selected = selection["opencode"].as_str();
        let expected = opencode.is_some().then_some(digest.as_str());
        assert_eq!(selected, expected, "{envelope}");
        if opencode.is_none() {
            envelope["opencode"] =
                serde_json::json!({"manifest_sha256": digest, "source_roots": {}});
            let goes_on = |command: &str, selected: Value, case: &str| {
                let args = [command, "--payload-dir", payload.to_str().expect("path")];
                let went_on = run_with_envelope(&data, &args, Some(&envelope));
                assert_eq!(went_on.code, 0, "{case}: {}", went_on.stdout);
                assert_eq!(selected_and_joined(&data)["opencode"], selected, "{case}");
            };
            goes_on("restart", Value::Null, "a restart");
            let copy = selection_path(&data).with_file_name(&digest);
            let change_a_byte = || {
                let program = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(copy.join("files/bin/opencode"))
                    .expect("the copied program");
                let mut byte = [0];
                program.read_exact_at(&mut byte, 4096).expect("one byte");
                program
                    .write_all_at(&[byte[0] ^ 1], 4096)
                    .expect("another byte");
            };
            change_a_byte();
            goes_on(
                "start",
                Value::Null,
                "a join, with a byte of the copy changed",
            );
            change_a_byte();
            let away = root.path().join("away");
            std::fs::rename(&copy, &away).expect("the copy goes");
            goes_on("start", Value::Null, "a join without the copy");
            std::fs::rename(&away, &copy).expect("the copy comes back");
            goes_on(
                "start",
                Value::from(digest.as_str()),
                "a join with the copy",
            );
        }
        assert_eq!(run(&data, &["stop"]).code, 0);
        janitor.active = false;
    }
}

/// The power goes behind the selection of a fresh start and ahead of the disk: the selection is there, and the copy that
/// it names has lost bytes. The next start finds that by the hash and makes the copy anew. It answers as any start does,
/// with no word of it for the user.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
#[ignore = "requires EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT; release qualification"]
fn a_start_makes_a_copy_anew_that_a_power_failure_tore() {
    use host_runtime::harness_closure::HarnessClosureStore;
    require_debug_build();
    let envelope = opencode_envelope();
    let digest = locked_closure_digest("opencode");
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let copy = selection_path(&data).with_file_name(&digest);
    let program = copy.join("files/bin/opencode");
    let without_bytes = |path: &Path| {
        let file = std::fs::OpenOptions::new().write(true).open(path);
        let file = file.expect("a file of the copy");
        file.set_len(0).expect("its bytes go");
        file
    };
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    for torn in ["nothing", "the program", "zeros", "the manifest"] {
        match torn {
            "nothing" => {}
            "the program" => drop(without_bytes(&program)),
            "zeros" => {
                let length = std::fs::metadata(&program).expect("the program").len();
                let program = without_bytes(&program);
                program.set_len(length).expect("zeros in their place");
            }
            _ => drop(without_bytes(&copy.join("manifest.json"))),
        }
        let started = run_with_envelope(
            &data,
            &[
                "start",
                "--payload-dir",
                payload.to_str().expect("payload path"),
            ],
            Some(&envelope),
        )
        .json();
        janitor.active = true;
        assert_result(&started, "start", true, "running", "started");
        let checks = started["checks"].as_array().expect("checks");
        assert!(
            checks
                .iter()
                .all(|check| check["id"] != "artifact.harness_copy"),
            "{torn}: {started}"
        );
        assert_eq!(
            selected_and_joined(&data)["opencode"],
            Value::from(digest.as_str()),
            "{torn}"
        );
        HarnessClosureStore::open(copy.parent().expect("closure root"))
            .and_then(|store| store.validate(&digest))
            .unwrap_or_else(|error| panic!("{torn}: {error}"));
        let daemon = observed(&data).record.expect("lifecycle record").pid;
        kill_and_wait(i32::try_from(daemon).expect("a process id"));
        await_state(&data, host_runtime::LifecycleState::Stopped);
        janitor.active = false;
    }
}

/// The words between the reason and `path` in the one line that a refused command writes beside its JSON line.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn cause_of(refused: &CliOutput, path: &Path) -> String {
    let answer = refused.json();
    let reason = answer["reason"].as_str().expect("a reason");
    let line = refused.stderr.strip_suffix('\n').expect("a whole line");
    assert_eq!(line.lines().count(), 1, "{line}");
    line.strip_prefix(&format!("eidnara-host: {reason}: "))
        .and_then(|line| line.strip_suffix(&format!(": {}", path.display())))
        .filter(|cause| !cause.is_empty())
        .unwrap_or_else(|| panic!("no line of {reason} over {}: {line}", path.display()))
        .to_owned()
}

/// A launcher starts or restarts into a retained generation only when the generation records the launcher's own
/// production inputs lock. Another build's generation, with this binary as its launcher and another lock, is
/// refused before the incumbent stops, and a start finds it refused with no daemon. The answer is the one for a missing
/// payload, with the cause on standard error, and changes to the one for an invalid payload once a staged file changes.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_retained_generation_of_another_inputs_lock_is_refused() {
    use host_runtime::generation::{CurrentProfile, GenerationStore, SourceSpec, StageMeta};
    use std::collections::BTreeSet;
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
    let started = run(&data, &["start", "--payload-dir", payload_arg]);
    janitor.active = true;
    assert_eq!(
        started.code, 0,
        "start failed: {} {}",
        started.stdout, started.stderr
    );
    let first_id = daemon_id(&data);
    // A whole generation whose launcher is `source` and whose recorded identity is the caller's, made the root's
    // current one.
    let stage = |source: &Path, target: &str, release_contract: &str, inputs_lock: &str| {
        let _transaction = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&data))
            .expect("lifecycle transaction");
        let store = GenerationStore::open(Some(&data)).expect("generation store");
        let mut protected = BTreeSet::new();
        if let Ok(CurrentProfile::Current(current)) = store.read_current() {
            protected.insert(current);
        }
        store
            .stage_and_promote(
                &[SourceSpec {
                    rel_path: "payload/bin/eidnara-host".to_owned(),
                    source: source.to_owned(),
                    executable: true,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &StageMeta {
                    target: target.to_owned(),
                    release_contract_sha256: release_contract.to_owned(),
                    inputs_lock_sha256: inputs_lock.to_owned(),
                    source_payload_manifest_sha256: "c".repeat(64),
                },
                &protected,
            )
            .expect("stage another build's generation");
    };
    let own_contract = daemon::release_contract::release_contract_sha256();
    stage(
        Path::new(BIN),
        "linux-x64-gnu",
        own_contract,
        &"b".repeat(64),
    );
    let restarted = run(&data, &["restart"]);
    assert_eq!(
        restarted.code, 1,
        "restart over another lock's generation: {} {}",
        restarted.stdout, restarted.stderr
    );
    let value = restarted.json();
    assert_result(
        &value,
        "restart",
        false,
        "running",
        "native_payload_missing",
    );
    assert_eq!(value["remediation"], "install_native_payload");
    let store = data.join("eidnara/lifecycle");
    let another_build = cause_of(&restarted, &store);
    assert_eq!(effects(&value), (false, false));
    assert_eq!(daemon_id(&data), first_id, "the incumbent keeps serving");
    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    // A closure the store retains and the bare start offers no candidate for: a start that prepared its envelope
    // first would prune it before the generation check refused the start.
    let retained = {
        use host_runtime::harness_closure::{
            ClosureCandidate, ClosureManifest, ClosureNode, HarnessClosureStore, NodeKind,
        };
        use std::collections::BTreeMap;
        let source = root.path().join("retained-source");
        std::fs::create_dir_all(source.join("bin")).expect("retained source");
        std::fs::write(source.join("bin/tool"), b"#retained").expect("retained tool");
        std::fs::set_permissions(
            source.join("bin/tool"),
            std::fs::Permissions::from_mode(0o700),
        )
        .expect("retained tool mode");
        let store =
            HarnessClosureStore::open(selection_path(&data).parent().expect("closure root"))
                .expect("closure store");
        let digest = store
            .materialize(
                &ClosureCandidate {
                    manifest: ClosureManifest {
                        schema: "eidnara.host-harness-closure/v1".to_owned(),
                        harness: "opencode".to_owned(),
                        package: "fixture".to_owned(),
                        version: "1.0.0".to_owned(),
                        argument_variant: "run_prompt".to_owned(),
                        source_roots: vec!["install".to_owned()],
                        executable: Some("bin/tool".to_owned()),
                        interpreter: None,
                        entrypoint: None,
                        extensions: Vec::new(),
                        nodes: vec![ClosureNode {
                            path: "bin/tool".to_owned(),
                            source_root: "install".to_owned(),
                            source_path: "bin/tool".to_owned(),
                            kind: NodeKind::Executable,
                            mode: 0o700,
                            size_bytes: 9,
                            sha256: sha256_hex(b"#retained"),
                            dependencies: Vec::new(),
                        }],
                    },
                    source_roots: BTreeMap::from([("install".to_owned(), source)]),
                },
                &BTreeSet::new(),
            )
            .expect("retain a closure")
            .digest()
            .to_owned();
        (store, digest)
    };
    let start = run(&data, &["start"]);
    assert_eq!(start.code, 1, "{} {}", start.stdout, start.stderr);
    let refused = start.json();
    assert_result(
        &refused,
        "start",
        false,
        "stopped",
        "native_payload_missing",
    );
    assert_eq!(refused["remediation"], "install_native_payload");
    assert_eq!(cause_of(&start, &store), another_build);
    assert!(
        refused["checks"]
            .as_array()
            .expect("checks")
            .iter()
            .any(|check| check["id"] == "artifact.current_generation"
                && check["status"] == "fail"
                && check["reason"] == "native_payload_missing"),
        "the refused start reports the failing generation check: {refused}"
    );
    // A restart that finds no daemon shares the arm and the answer.
    let restart = run(&data, &["restart"]);
    let answer = restart.json();
    assert_result(
        &answer,
        "restart",
        false,
        "stopped",
        "native_payload_missing",
    );
    assert_eq!(answer["remediation"], "install_native_payload");
    assert_eq!(effects(&answer), (false, false));
    assert_eq!(cause_of(&restart, &store), another_build);

    // A start that names a digest names a payload, so it keeps the answer for one that does not fit.
    let named = run(
        &data,
        &["start", "--payload-manifest-digest", &"c".repeat(64)],
    );
    let invalid = |out: &CliOutput, command: &str| {
        let value = out.json();
        assert_result(&value, command, false, "stopped", "native_payload_invalid");
        assert_eq!(value["remediation"], "reinstall_eidnara");
        cause_of(out, &store)
    };
    assert_eq!(invalid(&named, "start"), another_build);
    // With one staged file changed the generation is no whole one of another build.
    let staged = store.join("generations").join(current_digest(&data));
    let launcher = staged.join("payload/bin/eidnara-host");
    let staged = std::fs::OpenOptions::new().write(true).open(&launcher);
    let staged = staged.expect("the staged launcher");
    let last = staged.metadata().expect("its size").len() - 1;
    // The binary ends in its section table, whose last byte is no 'X'.
    std::os::unix::fs::FileExt::write_all_at(&staged, b"X", last).expect("a changed last byte");
    for command in ["start", "restart"] {
        let cause = invalid(&run(&data, &[command]), command);
        assert!(cause.contains("hash diverges"), "{command}: {cause}");
    }
    // Each of the three comparisons with this build has a cause of its own: a line that named one of them for
    // every generation of another build would print one cause here. The refusal stands ahead of the launcher's
    // open, so a small file is the launcher of these two.
    let own_lock = daemon::production_inputs::production_inputs_lock_sha256();
    let small = payload.join("bin/tool");
    let mut causes = BTreeSet::from([another_build]);
    for (target, release_contract) in [
        ("linux-arm64-gnu", own_contract),
        ("linux-x64-gnu", &*"d".repeat(64)),
    ] {
        stage(&small, target, release_contract, own_lock);
        let start = run(&data, &["start"]);
        assert_result(
            &start.json(),
            "start",
            false,
            "stopped",
            "native_payload_missing",
        );
        causes.insert(cause_of(&start, &store));
    }
    assert_eq!(causes.len(), 3, "{causes:?}");
    janitor.active = false;
    assert!(
        retained.0.validate(&retained.1).is_ok(),
        "a start refused for its generation keeps every retained closure"
    );
}

/// Serve refuses a Ready snapshot whose digest this build does not qualify before it publishes, for either harness,
/// and its log names the harness and the reason ahead of the stable startup error.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn serve_logs_why_it_refuses_an_unqualified_ready_snapshot() {
    use host_runtime::generation::{CurrentProfile, GenerationStore};
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let started = run(
        &data,
        &[
            "start",
            "--payload-dir",
            payload.to_str().expect("payload path"),
        ],
    );
    assert_result(&started.json(), "start", true, "running", "started");
    let stopped = run(&data, &["stop"]);
    assert_eq!(stopped.code, 0);
    janitor.active = false;
    let store = GenerationStore::open_probe(Some(&data)).expect("store");
    let Ok(CurrentProfile::Current(digest)) = store.expect("a staged generation").read_current()
    else {
        panic!("the start selected no generation");
    };
    for harness in ["opencode", "pi"] {
        let mut envelope =
            serde_json::json!({"schema": 3, "data_dir": data, "payload_manifest_digest": digest});
        envelope[harness] =
            serde_json::json!({"state": "ready", "manifest_sha256": "a".repeat(64)});
        let served = run_with_envelope(&data, &["serve"], Some(&envelope));
        assert_eq!(served.code, 1, "{}", served.stderr);
        assert_eq!(
            support::log_time::texts_of(&served.stderr),
            format!(
                "eidnara-host serve: ready {harness} harness closure refused: descriptor_invalid\n\
                 eidnara-host serve: ready harness closure failed revalidation\n"
            )
        );
    }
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

    let committed = std::fs::read(&selection).expect("the selection of the first start");
    // A session with another key joins, and the daemon keeps the credentials that it was started with.
    let conflicting_start = run_with_envelope(&data, &["start"], Some(&changed_envelope));
    assert_eq!(conflicting_start.code, 0);
    assert_result(
        &conflicting_start.json(),
        "start",
        true,
        "running",
        "already_running",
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
    assert_eq!(additive_start.code, 0);
    assert_result(
        &additive_start.json(),
        "start",
        true,
        "running",
        "already_running",
    );
    assert_eq!(
        daemon_id(&data),
        first_id,
        "start must not restart to merge an additional credential row"
    );

    assert_eq!(
        std::fs::read(&selection).expect("the selection behind the joins"),
        committed,
        "a session that joins changes no credential of the daemon"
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
    let _janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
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
    let refused = run_with_refused_standard_error(&data, &["start", "--payload-dir", payload_arg]);
    assert_eq!(
        (refused.code, refused.stdout),
        (failed.code, failed.stdout),
        "the whole answer is the same where standard error refuses the cause"
    );
    assert_eq!(
        run(&data, &["probe"]).json()["state"],
        "stopped",
        "a spawn failure before fork leaves no daemon"
    );
}

/// A file without the right to execute stands for a file system that lets no program run: the system refuses both with
/// the same errno. Rejects `internal_error` for that, and the file system's reason for a file that is no program.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_daemon_binary_that_may_not_be_run_is_the_file_systems_fault_and_another_failure_is_not() {
    require_debug_build();
    for (mode, reason, remediation, cause) in [
        (
            0o644,
            "unsupported_filesystem",
            "set_data_directory",
            "Permission denied (os error 13)",
        ),
        (
            0o700,
            "internal_error",
            "report_bug",
            "Exec format error (os error 8)",
        ),
    ] {
        let root = tempfile::tempdir().expect("root");
        let data = root.path().join("data");
        let payload = root.path().join("payload");
        write_payload(&payload);
        let binary = payload.join("payload/bin/eidnara-host");
        std::fs::create_dir_all(binary.parent().expect("directory")).expect("directory");
        std::fs::write(&binary, b"no program").expect("daemon binary");
        std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(mode))
            .expect("daemon binary mode");
        let _janitor = DaemonJanitor {
            root: data.clone(),
            active: true,
        };

        let payload_arg = payload.to_str().expect("payload path");
        for command in ["start", "restart"] {
            let failed = run(&data, &[command, "--payload-dir", payload_arg]);
            assert_eq!(failed.code, 1);
            let answer = failed.json();
            assert_result(&answer, command, false, "stopped", reason);
            assert_eq!(answer["remediation"], remediation);
            let line = format!("eidnara-host: daemon child failed before exec ({cause})");
            assert!(
                failed.stderr.lines().any(|said| said == line),
                "{:?}",
                failed.stderr
            );
            if command == "restart" {
                assert_eq!(effects(&answer), (false, false));
            }
        }
        assert_eq!(run(&data, &["probe"]).json()["reason"], "not_running");
    }
}

/// A daemon that runs under the default data root of a new home directory below `root`: the installed product's
/// stand-in, which a launch whose `XDG_DATA_HOME` is no absolute path must leave alone. The janitor holds that root.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn daemon_under_home(root: &Path) -> (PathBuf, DaemonJanitor) {
    require_debug_build();
    let home = root.join("home");
    let payload = root.join("payload");
    write_payload(&payload);
    let janitor = DaemonJanitor {
        root: home.join(".local").join("share"),
        active: true,
    };
    let payload_arg = payload.to_str().expect("payload path");
    let started = run(&janitor.root, &["start", "--payload-dir", payload_arg]);
    assert_result(&started.json(), "start", true, "running", "started");
    (home, janitor)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_gateway_given_a_relative_data_root_binds_no_daemon_under_the_home_directory() {
    use support::gateway_process::{GatewayProcess, bind, gateway_command};

    let root = tempfile::tempdir().expect("root");
    let (home, _janitor) = daemon_under_home(root.path());
    let launch = |args: &[&str]| {
        let mut command = gateway_command(Path::new("pinned-data"), args);
        command.env("HOME", &home).current_dir(root.path());
        command
    };

    let mut gateway = GatewayProcess::spawn(launch(&[]));
    assert_eq!(
        gateway.exchange(&bind("b-1", "ws-relative")),
        serde_json::json!({"request_id": "b-1", "refusal": "daemon_unreachable"}),
        "a gateway given the data root `pinned-data` answered through the daemon under the home directory"
    );
    let (status, left, log) = gateway.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()), "{log}");
    assert_eq!(
        log.lines().next(),
        Some(
            r#"eidnara-host gateway: no data directory (XDG_DATA_HOME="pinned-data" is not an absolute path; a harness given this value goes by $HOME/.local/share), so Bind answers daemon_unreachable"#
        )
    );

    let statement = support::gateway_process::put("ws-relative", "name", "summary");
    let seeded = launch(&["--seed", &statement]).output().expect("seeding");
    assert_eq!(seeded.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&seeded.stderr),
        "eidnara-host gateway: no data directory\n"
    );
}

/// What `launch` gives, from the first of at most five runs whose standard error `told` finds a line in, or else from
/// the fifth. The host writes the cause of a refusal there from a thread of its own and waits at most 100 ms for it, so a
/// loaded machine can leave one run without the line; a build that never writes it gives none here either, and the
/// caller's comparison fails. `launch` holds what each run prints on standard output.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn until_told<O>(launch: impl Fn() -> O, told: impl Fn(&O) -> bool) -> O {
    let mut out = launch();
    for _ in 1..5 {
        if told(&out) {
            break;
        }
        out = launch();
    }
    out
}

/// Holds what seven commands answer where the choice of the data root fails with `refused`: the five lifecycle commands
/// with `reason` and `remediation`, and two further ones with the same words behind their prefix. The files that the last
/// one names do not exist, so a build that reads them ahead of the root fails here. A lifecycle command that printed no
/// cause runs again, by [`until_told`]; the two further ones write their line themselves.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn assert_root_refused(
    launch: impl Fn(&[&str]) -> std::process::Output,
    reason: &str,
    remediation: &str,
    refused: &str,
) {
    for command in ["status", "probe", "start", "restart", "stop"] {
        let judged = || {
            let out = launch(&[command]);
            assert_eq!(out.status.code(), Some(1), "{command} {refused}: {out:?}");
            let answer: Value = serde_json::from_slice(&out.stdout).expect("one result line");
            assert_result(&answer, command, false, "unavailable", reason);
            assert_eq!(answer["remediation"], remediation);
            if command == "restart" {
                assert_eq!(effects(&answer), (false, false));
            }
            out
        };
        let out = until_told(judged, |out| !out.stderr.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!("eidnara-host: {refused}\n"),
            "{command}"
        );
    }
    for (args, prefix) in [
        (&["search", "status"][..], "search search.lifecycle.status"),
        (
            &["install-search-admission", "manifest", "campaign"],
            "search admission not installed",
        ),
    ] {
        let out = launch(args);
        assert_eq!(out.status.code(), Some(1), "{args:?} {refused}: {out:?}");
        assert!(out.stdout.is_empty(), "{args:?} {refused}: {out:?}");
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            format!("eidnara-host: {prefix}: {refused}\n")
        );
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_lifecycle_command_given_no_absolute_data_root_refuses_and_leaves_the_home_daemon_running() {
    use std::os::unix::ffi::OsStrExt as _;

    let root = tempfile::tempdir().expect("root");
    let (home, mut janitor) = daemon_under_home(root.path());
    let incumbent = daemon_id(&janitor.root);
    let cwd = root.path().join("cwd");
    std::fs::create_dir(&cwd).expect("working directory");

    for (value, quoted) in [
        (&b"pinned-data"[..], r#""pinned-data""#),
        (b"", r#""""#),
        // Not UTF-8, so a read as UTF-8 would take it for absent; its line break stays escaped.
        (b"pinned\n\xff", r#""pinned\n\xFF""#),
    ] {
        let launch = |args: &[&str]| {
            Command::new(BIN)
                .args(args)
                .env_clear()
                .env("XDG_DATA_HOME", std::ffi::OsStr::from_bytes(value))
                .env("HOME", &home)
                .current_dir(&cwd)
                .output()
                .expect("eidnara-host runs")
        };
        let refused = format!(
            "XDG_DATA_HOME={quoted} is not an absolute path; a harness given this value goes by $HOME/.local/share"
        );
        assert_root_refused(launch, "no_data_dir", "set_data_directory", &refused);
    }

    // The control: with the variable absent, the home directory alone leads to that daemon. The caller exports a root of
    // its own and unsets it for the call, as the README has it.
    let unset = |command: &str| -> Value {
        let out = Command::new("/usr/bin/env")
            .args(["-u", "XDG_DATA_HOME", BIN, command])
            .env_clear()
            .env("XDG_DATA_HOME", &cwd)
            .env("HOME", &home)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
            .output()
            .expect("eidnara-host runs");
        serde_json::from_slice(&out.stdout).expect("one result line")
    };
    assert_result(&unset("status"), "status", true, "running", "healthy");
    assert_eq!(
        daemon_id(&janitor.root),
        incumbent,
        "the daemon was replaced"
    );
    let made = std::fs::read_dir(&cwd).expect("working directory").count();
    assert_eq!(made, 0, "a refused launch wrote in its working directory");
    // A harness with one of the values above has its daemon there, and `stop` ends it once the variable is absent. With
    // the refusals above, this rejects a host that takes the home directory for a set value that is not absolute.
    assert_result(&unset("stop"), "stop", true, "stopped", "stopped");
    let status = unset("status");
    assert_result(&status, "status", false, "stopped", "not_running");
    janitor.active = false;
}

/// The two launches whose data root is `.local/share` below `home`, spelled with `..`: by `XDG_DATA_HOME`, and by `HOME`
/// where `XDG_DATA_HOME` is absent. Each comes with its variable, its value and the words of its refusal.
#[cfg(target_os = "linux")]
fn climbing_roots(home: &Path) -> [(&'static str, PathBuf, String); 2] {
    let climbing = home.join("..").join(home.file_name().expect("a name"));
    let root = climbing.join(".local/share");
    [("XDG_DATA_HOME", root), ("HOME", climbing)].map(|(variable, value)| {
        let line = format!(
            r#"{variable}={value:?} holds a ".." component: name the directory without it"#
        );
        (variable, value, line)
    })
}

/// Two homes below `root` with an empty data root each: spelled with `..`, one root is within the 84 bytes that a data
/// root may take, and the other is past them. The first home's name is one letter, which leaves the temporary directory
/// the most of those bytes.
#[cfg(target_os = "linux")]
fn homes_within_and_past_the_bound(root: &Path) -> [PathBuf; 2] {
    let homes = ["i".to_owned(), "x".repeat(90)].map(|name| root.join(name));
    let [within, past] = homes.each_ref().map(|home| {
        std::fs::create_dir_all(home.join(".local/share")).expect("an empty data root");
        climbing_roots(home)[0].1.as_os_str().len()
    });
    assert!(
        within <= 84 && past > 84,
        "{within} and {past} bytes; set TMPDIR to a shorter directory"
    );
    homes
}

#[cfg(target_os = "linux")]
fn assert_still_empty(homes: &[PathBuf]) {
    for home in homes {
        let made = std::fs::read_dir(home.join(".local/share")).expect("data root");
        assert_eq!(made.count(), 0, "a refused launch wrote under {home:?}");
    }
}

/// Each command refuses a data root spelled with `..` in the words that the plugins give that spelling, with a line that
/// names the variable: over an empty root, which stays empty, also where it is past the bound on the length, and beside a
/// daemon that runs healthy under the plain spelling, which runs on and which a gateway binds by that spelling alone. A
/// build that answers `wedged` with the four causes of insecure evidence fails here, and so does one that checks the
/// length first, one that waits for the launcher's envelope and one that folds the `..` out and serves. Beside the
/// daemon, a build whose command says the refusal and goes to the daemon under the root without the `..` all the same
/// fails at the count of the daemon's connections, and one that keeps a refused value in a file under that root fails at
/// the look through its files.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_data_root_spelled_with_a_parent_component_is_refused_by_its_variable_and_left_as_it_is()
{
    use std::os::unix::ffi::OsStrExt as _;
    use support::gateway_process::{
        GatewayProcess, bind, ended, erase_command, gateway_command, handle_of, put,
    };

    let root = tempfile::tempdir().expect("root");
    let (home, janitor) = daemon_under_home(root.path());
    let incumbent = daemon_id(&janitor.root);
    let managed = janitor.root.join("eidnara");
    // Behind this marker the daemon takes a seeding, so one that is refused in words alone would reach it.
    std::fs::write(managed.join("portable-seeding.marker"), b"").expect("marker");
    // The observer's connect follows no link, so it takes the file by the root with its links followed.
    let publication = host_runtime::runtime_dir_path(Some(&janitor.root))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let observer = host_runtime::Client::connect(&publication)
        .await
        .expect("the observer connects");
    let activated = activated_connections(&observer).await;
    let files = || {
        ["lifecycle/current-profile.json", "run/connection.json"]
            .map(|name| file_snapshot(&managed.join(name)))
    };
    let before = files();
    let unused = homes_within_and_past_the_bound(root.path());

    for (variable, value, line) in unused
        .iter()
        .chain([&home])
        .flat_map(|at| climbing_roots(at))
    {
        let launch = |args: &[&str]| {
            let mut child = Command::new(BIN)
                .args(args)
                .env_clear()
                .env(variable, &value)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("eidnara-host spawns");
            // The caller's end stays open until the command has ended, so an envelope that is waited for never comes.
            let held = child.stdin.take();
            let out = child.wait_with_output().expect("eidnara-host exits");
            drop(held);
            out
        };
        assert_root_refused(launch, "data_dir_insecure", "secure_data_directory", &line);
    }
    let bound = |variable: &str, value: &Path| {
        let mut command = gateway_command(value, &[]);
        command.env_remove("XDG_DATA_HOME").env(variable, value);
        let mut gateway = GatewayProcess::spawn(command);
        let answer = gateway.exchange(&bind("b-1", "ws-climbing"));
        gateway.finish();
        answer
    };
    let seed = put("ws-climbing", "name", "summary");
    let erase = [
        "--workspace",
        "ws-climbing",
        "--key",
        "k-1",
        "--operator",
        "op-1",
    ];
    for (variable, value, line) in climbing_roots(&home) {
        let refused = serde_json::json!({"request_id": "b-1", "refusal": "daemon_unreachable"});
        assert_eq!(bound(variable, &value), refused, "{line}");
        for (mut command, said) in [
            (
                gateway_command(&value, &["--seed", &seed]),
                "eidnara-host gateway: no data directory\n",
            ),
            (
                erase_command(&value, &erase),
                "eidnara-host workspace: no data directory; nothing was written\n",
            ),
        ] {
            command.env_remove("XDG_DATA_HOME").env(variable, &value);
            assert_eq!(
                ended(command),
                (1, String::new(), said.to_owned()),
                "{line}"
            );
        }
    }
    // No command above reached the daemon: it has activated no connection since the count was read. The control: a Bind
    // by the plain spelling reaches it and is counted.
    let reached = activated_connections(&observer).await;
    assert_eq!(reached, activated, "a refused command reached the daemon");
    handle_of(&bound("XDG_DATA_HOME", &janitor.root), "b-1");
    assert_eq!(activated_connections(&observer).await, activated + 1);
    observer.close().await.expect("the observer closes");

    assert_still_empty(&unused);
    // Each refusal quoted its value. No file under the daemon's root holds one, and the look reads the files: it finds
    // the root with its links followed, which the connection file holds. That file holds the daemon's key too, so a
    // failure names a file and prints none.
    let holding = |spelling: &Path| files_holding(&janitor.root, spelling.as_os_str().as_bytes());
    let resolved = host_runtime::data_dir_path(Some(&janitor.root)).expect("data root");
    assert_ne!(holding(&resolved), Vec::<PathBuf>::new());
    for (_, value, line) in climbing_roots(&home) {
        assert_eq!(holding(&value), Vec::<PathBuf>::new(), "{line}");
    }
    assert!(files() == before, "a refused command changed a file");
    let observed = run(&janitor.root, &["status"]).json();
    assert_result(&observed, "status", true, "running", "healthy");
    assert_eq!(
        daemon_id(&janitor.root),
        incumbent,
        "the daemon was replaced"
    );
}

/// The refusal of a `..` takes that component alone, behind the refusal of a value that is not absolute. A check by the
/// text `..` fails here at a name that begins or ends with it, and a refusal ahead of the one for a value that is not
/// absolute fails at `../share`. The line quotes a value as the line of a value that is not absolute quotes it: a build
/// that prints a byte that is no UTF-8 as a replacement character fails at the last row.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_refusal_of_a_parent_component_takes_that_component_alone() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt as _;

    let root = tempfile::tempdir().expect("root");
    let (_home, janitor) = daemon_under_home(root.path());
    let above = janitor.root.parent().expect("a parent");
    let above = std::fs::canonicalize(above).expect("its real path");
    let above = above.to_str().expect("the fixture's path is UTF-8");
    let serves = (true, "running", "healthy");
    let fresh = (false, "stopped", "not_running");
    let insecure = (false, "unavailable", "data_dir_insecure");
    let climbs = "holds a \"..\" component: name the directory without it";
    let relative = "is not an absolute path; a harness given this value goes by $HOME/.local/share";
    let not_utf8 = OsString::from_vec([above.as_bytes(), b"/up\xff/../share"].concat());
    // Each refused value comes with its text between the quotes of the line.
    for (value, (ok, state, reason), told) in [
        (format!("{above}/share/").into(), serves, None),
        (format!("{above}/./share").into(), serves, None),
        (format!("{above}//share").into(), serves, None),
        (format!("{above}/..share").into(), fresh, None),
        (format!("{above}/share..").into(), fresh, None),
        (
            OsString::from("../share"),
            (false, "unavailable", "no_data_dir"),
            Some(("../share".to_owned(), relative)),
        ),
        // A line break in the value stays escaped, so the refusal is one line.
        (
            format!("{above}/up\n/../share").into(),
            insecure,
            Some((format!(r"{above}/up\n/../share"), climbs)),
        ),
        (
            not_utf8,
            insecure,
            Some((format!(r"{above}/up\xFF/../share"), climbs)),
        ),
    ] {
        let judged = || {
            let out = host_command(Path::new(&value), &["status"])
                .current_dir(&janitor.root)
                .output()
                .expect("eidnara-host runs");
            let answer: Value = serde_json::from_slice(&out.stdout).expect("one result line");
            assert_result(&answer, "status", ok, state, reason);
            let root = told.is_none().then(|| value.to_str().expect("UTF-8"));
            assert_eq!(answer.get("data_root"), root.map(Value::from).as_ref());
            out
        };
        // A value that is served or taken gets no line, in one run; a refused one gets its line, by `until_told`.
        let out = until_told(judged, |out| told.is_none() || !out.stderr.is_empty());
        let told = told
            .map(|(quoted, words)| format!("eidnara-host: XDG_DATA_HOME=\"{quoted}\" {words}\n"));
        assert_eq!(
            String::from_utf8_lossy(&out.stderr),
            told.unwrap_or_default(),
            "{value:?}"
        );
    }
}

/// Under a data root spelled with `..` the first line of a gateway's log says why its Bind answers `daemon_unreachable`,
/// and a seeding and a `workspace` command end with 1 and a line of their own. A build whose log says of such a Bind
/// only that discovery failed fails here, and so does one that names the bound where the root is longer too.
#[cfg(target_os = "linux")]
#[test]
fn a_gateway_under_a_data_root_spelled_with_a_parent_component_says_why_it_is_unreachable() {
    use support::gateway_process::{
        GatewayProcess, bind, ended, erase_command, gateway_command, put,
    };

    let root = tempfile::tempdir().expect("root");
    let homes = homes_within_and_past_the_bound(root.path());
    for (variable, value, line) in homes.iter().flat_map(|home| climbing_roots(home)) {
        let under = |mut command: Command| {
            command.env_remove("XDG_DATA_HOME").env(variable, &value);
            command
        };
        let mut gateway = GatewayProcess::spawn(under(gateway_command(&value, &[])));
        assert_eq!(
            gateway.exchange(&bind("b-1", "ws-climbing")),
            serde_json::json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
        );
        let (status, left, log) = gateway.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()), "{log}");
        let notice = format!(
            "eidnara-host gateway: refused data directory ({line}), so Bind answers daemon_unreachable"
        );
        assert_eq!(log.lines().next(), Some(notice.as_str()));

        let seed = put("ws-climbing", "name", "summary");
        let erase = [
            "--workspace",
            "ws-climbing",
            "--key",
            "k-1",
            "--operator",
            "op-1",
        ];
        for (command, said) in [
            (
                gateway_command(&value, &["--seed", &seed]),
                "eidnara-host gateway: no data directory\n",
            ),
            (
                erase_command(&value, &erase),
                "eidnara-host workspace: no data directory; nothing was written\n",
            ),
        ] {
            assert_eq!(ended(under(command)), (1, String::new(), said.to_owned()));
        }
    }
    assert_still_empty(&homes);
}

/// A home directory behind a link has one daemon by either spelling, with its files in the directory that the link
/// leads to.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_home_directory_behind_a_link_starts_and_reaches_the_daemon_of_the_directory_behind_it() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload = payload.to_str().expect("payload path");
    let disk = root.path().join("disk");
    let home = root.path().join("home");
    std::fs::create_dir(&disk).expect("a directory");
    std::os::unix::fs::symlink("disk", &home).expect("a link to it");
    let mut janitor = DaemonJanitor {
        root: disk.join(".local/share"),
        active: true,
    };
    let launch = |home: &Path, args: &[&str]| -> Value {
        let out = Command::new(BIN)
            .args(args)
            .env_clear()
            .env("HOME", home)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null())
            .output()
            .expect("eidnara-host runs");
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("no result line: {out:?}"))
    };

    let start = ["start", "--payload-dir", payload];
    assert_result(&launch(&home, &start), "start", true, "running", "started");
    let incumbent = daemon_id(&janitor.root);
    let resolved = std::fs::canonicalize(&janitor.root).expect("the root's real path");
    for spelled in [&home, &disk] {
        let status = launch(spelled, &["status"]);
        assert_result(&status, "status", true, "running", "healthy");
        assert_eq!(status["data_root"], resolved.to_str().expect("UTF-8"));
        let again = launch(spelled, &start);
        assert_result(&again, "start", true, "running", "already_running");
    }
    assert_eq!(daemon_id(&janitor.root), incumbent, "a second daemon");
    let stopped = launch(&home, &["stop"]);
    assert_result(&stopped, "stop", true, "stopped", "stopped");
    janitor.active = false;
    assert!(home.is_symlink(), "the link was replaced");
}

/// The launcher hands the daemon a configuration home whose name is no UTF-8 as its bytes. A gateway bound there finds
/// nothing while the user's file turns memory off, and the memory once the file says `true`, which is the control. A
/// launcher that takes the name through `std::env::var` leaves the variable out, and the daemon finds no user file.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_started_daemon_reads_the_configuration_home_whose_name_is_no_utf8() {
    use std::os::unix::ffi::OsStrExt;
    use support::gateway_process::{GatewayProcess, bind, find, handle_of, put};

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let config_home = root
        .path()
        .join(std::ffi::OsStr::from_bytes(b"config-\xff"));
    let file = config_home.join("eidnara/eidnara.jsonc");
    std::fs::create_dir_all(file.parent().unwrap()).expect("the user's directory");
    std::fs::write(&file, r#"{ "memory": { "enabled": false } }"#).expect("the user's file");
    let _janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let start = [
        "start",
        "--payload-dir",
        payload.to_str().expect("payload path"),
    ];
    let started = host_command(&data, &start)
        .env("XDG_CONFIG_HOME", &config_home)
        .stdin(Stdio::null())
        .output()
        .expect("eidnara-host runs");
    assert!(started.status.success(), "{started:?}");
    wait_for_storage(&data, root.path()).await;
    std::fs::write(data.join("eidnara/portable-seeding.marker"), b"").expect("marker");
    let seed = put(
        "ws-home",
        "ledger",
        "the ledger sits under the north window",
    );
    let seeded = seed_with(&data, &seed);
    assert_eq!(seeded.code, 0, "seeding failed: {}", seeded.stderr);

    let found = || {
        let mut session = GatewayProcess::start(&data, &[]);
        let handle = handle_of(&session.exchange(&bind("b-1", "ws-home")), "b-1");
        let found = session.exchange(&find("f-1", &handle, "ledger window"));
        let (status, _, log) = session.finish();
        assert_eq!(status, 0, "{log}");
        assert_eq!(found["sources"][0]["outcome"], "complete", "{found}");
        found["results"].as_array().expect("results").len()
    };
    assert_eq!(found(), 0, "a memory behind the user's `false`");
    std::fs::write(&file, r#"{ "memory": { "enabled": true } }"#).expect("the user's file");
    assert_eq!(found(), 1, "the control: the memory is there");
}

/// The closed words cannot say which directory a root was refused for, so standard error must.
#[cfg(target_os = "linux")]
#[test]
fn a_refused_data_root_is_named_on_stderr_beside_its_closed_words() {
    let root = tempfile::tempdir().expect("root");
    let link = root.path().join("link");
    std::os::unix::fs::symlink(&link, &link).expect("a link that leads nowhere");

    let out = run(&link, &["status"]);
    assert_eq!(out.code, 1);
    assert_result(
        &out.json(),
        "status",
        false,
        "unavailable",
        "data_dir_insecure",
    );
    assert!(
        out.stderr.starts_with("eidnara-host: ")
            && out.stderr.contains(link.to_str().expect("link path")),
        "standard error names no directory: {:?}",
        out.stderr
    );

    let rootless = Command::new(BIN)
        .arg("status")
        .env_clear()
        .env("HOME", "relative-home")
        .output()
        .expect("eidnara-host runs");
    let answer: Value = serde_json::from_slice(&rootless.stdout).expect("one result line");
    assert_result(&answer, "status", false, "unavailable", "no_data_dir");
    assert_eq!(answer.get("data_root"), None);
    assert_eq!(
        String::from_utf8_lossy(&rootless.stderr),
        "eidnara-host: no data directory: set XDG_DATA_HOME or HOME to an absolute path\n"
    );

    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let unread = Command::new(BIN)
        .arg("status")
        .env_clear()
        .env("XDG_DATA_HOME", &link)
        .stderr(writer)
        .output()
        .expect("eidnara-host runs");
    assert_eq!(
        String::from_utf8_lossy(&unread.stdout),
        out.stdout,
        "a closed standard error cost the command its result"
    );

    // A root that cannot be made and a lock that another command holds keep their closed words and gain their line.
    // The superuser makes a directory below one of mode 0500, so there is no unmade data root to provoke.
    if !rustix::process::geteuid().is_root() {
        let sealed = root.path().join("sealed");
        std::fs::create_dir(&sealed).expect("a directory");
        std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o500))
            .expect("mode 0500");
        let unmade = sealed.join("data");
        let out = run(&unmade, &["stop"]);
        assert_eq!(out.code, 1);
        assert_result(&out.json(), "stop", false, "wedged", "internal_error");
        assert!(
            out.stderr.starts_with("eidnara-host: ")
                && out.stderr.contains(unmade.to_str().expect("root path")),
            "standard error names no root: {:?}",
            out.stderr
        );
    }

    let held = root.path().join("held");
    std::fs::create_dir(&held).expect("data root");
    let _lock = host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&held))
        .expect("the lifecycle lock");
    let out = run(&held, &["stop"]);
    assert_eq!(out.code, 1);
    assert_result(&out.json(), "stop", false, "stopped", "lifecycle_busy");
    assert_eq!(
        out.stderr,
        "eidnara-host: another eidnara-host instance holds the lock\n"
    );
}

/// A file system that stalls under a look that only explains a refusal costs the line its words and not the command its
/// answer: the refused directory is named without what stands there, and a statement with no daemon gets no second line.
/// The gate that each look waits at opens for nobody.
#[cfg(target_os = "linux")]
#[test]
fn a_look_that_stalls_withholds_no_refusal() {
    let root = tempfile::tempdir().expect("root");
    let gate = support::command_gate::gate_in(root.path());
    let stalled = [("EIDNARA_LOOK_GATE", gate.to_str().expect("gate"))];
    let ends = |data: &Path, args: &[&str]| {
        let read = run(data, args);
        let began = Instant::now();
        let held = run_with_envelope_and_env(data, args, None, &stalled);
        // Two looks at most of two seconds each, and a loaded host.
        let took = began.elapsed();
        assert!(took < Duration::from_secs(20), "{args:?} took {took:?}");
        assert_eq!((held.code, &held.stdout), (read.code, &read.stdout));
        assert_eq!(held.code, 1);
        (read.stderr, held.stderr)
    };
    let shared = root.path().join("shared");
    std::fs::create_dir(&shared).expect("directory");
    std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).expect("its mode");
    for command in ["status", "stop", "start"] {
        let (read, held) = ends(&shared, &[command]);
        assert_ne!(held, read, "{command}: the look did not wait at the gate");
        let named = format!(": {}\n", shared.display());
        assert!(held.starts_with("eidnara-host: data_dir_insecure: ") && held.ends_with(&named));
    }
    let marked = root.path().join("marked");
    std::fs::create_dir_all(marked.join("eidnara")).expect("managed directory");
    std::fs::write(marked.join("eidnara/portable-seeding.marker"), b"").expect("marker");
    let statement = support::gateway_process::put("ws-stalled", "name", "summary");
    let before = tree_snapshot(&marked);
    let (read, held) = ends(&marked, &["gateway", "--seed", &statement]);
    assert_eq!((read.lines().count(), held.lines().count()), (2, 1));
    assert_eq!(read.lines().next(), held.lines().next());
    // The look behind the second line makes nothing and changes no mode under the root.
    assert_eq!(tree_snapshot(&marked), before);
}

/// A pipe that holds as much as it takes, whose writer waits for room again.
#[cfg(target_os = "linux")]
fn full_pipe() -> (std::io::PipeReader, std::io::PipeWriter) {
    use rustix::fs::{OFlags, fcntl_setfl};

    let (reader, mut writer) = std::io::pipe().expect("a pipe");
    fcntl_setfl(&writer, OFlags::NONBLOCK).expect("a writer that does not wait");
    let refused = loop {
        if let Err(error) = writer.write(&[b'.'; 4096]) {
            break error;
        }
    };
    assert_eq!(refused.kind(), std::io::ErrorKind::WouldBlock, "{refused}");
    fcntl_setfl(&writer, OFlags::empty()).expect("a writer that waits");
    (reader, writer)
}

/// A standard error that is full and that nobody reads costs a command that answers an instance error, or a probe's
/// `wedged`, neither its result nor its exit. `stop` writes both lines with the lifecycle lock held, so a command that
/// waited for the reader
/// would keep every other one out, and one that gave the line the 2 s of a gateway's exit would hold the lock as long.
/// A `start` writes the cause of a refused payload under the same lock, and is held to the same on the target that
/// it stages a payload for. So are a `start` and a `restart` whose envelope cannot be read, which write its cause ahead
/// of any lock and answer the state that a look at the daemon finds, as `wedged` beside the held fence.
#[cfg(target_os = "linux")]
#[test]
fn a_full_standard_error_that_nobody_reads_withholds_no_result() {
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    std::fs::create_dir(&data).expect("data root");
    std::os::unix::fs::symlink(root.path(), data.join("eidnara")).expect("a linked managed tree");
    let read = run(&data, &["stop"]);
    assert_result(&read.json(), "stop", false, "wedged", "wedged");
    assert!(read.stderr.starts_with("eidnara-host: "), "{}", read.stderr);
    assert!(coordination_dir(&data).join("transaction.lock").exists());

    // A held lifetime fence without a runtime directory is the probe's `wedged`.
    let fenced = root.path().join("fenced");
    assert_eq!(run(&fenced, &["stop"]).code, 0);
    let fence = std::fs::File::open(coordination_dir(&fenced).join("lifetime.lock"))
        .expect("the lifetime lock");
    rustix::fs::flock(&fence, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .expect("the lifetime fence");
    let wedged = run(&fenced, &["stop"]);
    assert_result(&wedged.json(), "stop", false, "wedged", "wedged");

    let (_unread, writer) = full_pipe();
    let malformed = root.path().join("malformed");
    std::fs::write(&malformed, "{").expect("an envelope that is cut");
    let input_of = |args: &[&str]| {
        let is_envelope = matches!(args, ["start" | "restart"]);
        let path = if is_envelope {
            malformed.as_path()
        } else {
            Path::new("/dev/null")
        };
        std::fs::File::open(path).expect("standard input")
    };
    let ends = |data: &Path, args: &[&str], read: &CliOutput| {
        let began = Instant::now();
        let mut child = host_command(data, args)
            .stdin(input_of(args))
            .stdout(Stdio::piped())
            .stderr(writer.try_clone().expect("the full pipe"))
            .spawn()
            .expect("eidnara-host spawns");
        while child.try_wait().expect("the command's status").is_none() {
            if began.elapsed() >= Duration::from_secs(10) {
                child.kill().expect("the command ends");
                child.wait().expect("the command is reaped");
                panic!("the command waited for a reader of its standard error");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let took = began.elapsed();
        let out = child.wait_with_output().expect("standard output");
        assert_eq!(out.status.code(), Some(1));
        assert_eq!(String::from_utf8_lossy(&out.stdout), read.stdout);
        took
    };
    // A loaded host can slow a run, and a command that gives the line a second or more is never under one.
    let within_a_second = |data: &Path, args: &[&str], read: &CliOutput| {
        let took: Vec<Duration> = (0..3).map(|_| ends(data, args, read)).collect();
        assert!(
            took.iter().any(|took| *took < Duration::from_secs(1)),
            "each of three commands took a second or more behind a full standard error: {args:?} {took:?}"
        );
    };
    within_a_second(&data, &["stop"], &read);
    let [looked, probed] = ["status", "probe"].map(|command| run(&fenced, &[command]));
    for (command, read) in [("stop", &wedged), ("status", &looked), ("probe", &probed)] {
        within_a_second(&fenced, &[command], read);
    }
    let empty = root.path().join("empty");
    for (data, state) in [(&empty, "stopped"), (&fenced, "wedged")] {
        for command in ["start", "restart"] {
            let output = host_command(data, &[command])
                .stdin(input_of(&[command]))
                .output()
                .expect("eidnara-host runs");
            let read = CliOutput {
                code: output.status.code().expect("an exit code"),
                stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
                stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
            };
            assert_result(&read.json(), command, false, state, "internal_error");
            assert_cause_or_nothing(&read.stderr, "launcher envelope is malformed");
            within_a_second(data, &[command], &read);
        }
    }
    // On another target a `start` is refused for the platform, ahead of its payload and with no line.
    if cfg!(all(target_arch = "x86_64", target_env = "gnu")) {
        let fresh = root.path().join("fresh");
        let named = [
            "start",
            "--payload-dir",
            "/nonexistent-eidnara-host-payload",
        ];
        let invalid = run(&fresh, &named);
        let answer = invalid.json();
        assert_result(&answer, "start", false, "stopped", "native_payload_invalid");
        let cause = "eidnara-host: native_payload_invalid: ";
        assert!(invalid.stderr.starts_with(cause), "{}", invalid.stderr);
        assert!(coordination_dir(&fresh).join("transaction.lock").exists());
        within_a_second(&fresh, &named, &invalid);
    }
}

#[cfg(target_os = "linux")]
const ENVELOPE_TIMED_OUT: &str = "launcher envelope read timed out";

/// Holds that standard error has the line of `cause` and no other byte, or nothing. The command gives the line 100 ms to
/// be written, so a loaded host can lose it beside a right answer.
#[cfg(target_os = "linux")]
fn assert_cause_or_nothing(stderr: &str, cause: &str) {
    assert!(
        stderr.is_empty() || stderr == format!("eidnara-host: {cause}\n"),
        "standard error holds more than the line of {cause:?}: {stderr:?}"
    );
}

/// Runs `command` for a caller that keeps its end of standard input open and writes nothing, and says how long it took.
/// One that has not ended behind 30 seconds is killed and fails the test.
#[cfg(target_os = "linux")]
fn run_with_held_input(command: &str, data: &Path) -> (CliOutput, Duration) {
    let asked = Instant::now();
    let mut child = Command::new(BIN)
        .arg(command)
        .env_clear()
        .env("XDG_DATA_HOME", data)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("eidnara-host spawns");
    let held = child.stdin.take();
    while child.try_wait().expect("the command's status").is_none() {
        if asked.elapsed() >= Duration::from_secs(30) {
            child.kill().expect("the command ends");
            child.wait().expect("the command is reaped");
            panic!("{command} waited for its caller's input without end");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let took = asked.elapsed();
    let output = child.wait_with_output().expect("the command's output");
    drop(held);
    let ended = CliOutput {
        code: output.status.code().expect("an exit code"),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: String::from_utf8(output.stderr).expect("stderr is UTF-8"),
    };
    (ended, took)
}

/// A path of `bytes` bytes below `root`, which is not created.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn data_root_of(root: &Path, bytes: usize) -> PathBuf {
    let base = root.join("d");
    let base = base.to_str().expect("a UTF-8 temporary path");
    assert!(
        base.len() <= bytes,
        "the temporary directory leaves no room for a data root of {bytes} bytes: {base}"
    );
    PathBuf::from(format!("{base}{}", "x".repeat(bytes - base.len())))
}

/// `serve` under `root` with the startup envelope of a launcher that selected the generation `digest`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn serve(root: &Path, digest: &str) -> CliOutput {
    let envelope =
        serde_json::json!({"schema": 3, "data_dir": root, "payload_manifest_digest": digest});
    run_with_envelope(root, &["serve"], Some(&envelope))
}

/// `serve` writes its own lines itself, on the thread that ends the process: while nobody reads a full standard error
/// it waits there, and both lines arrive once the pipe is read. A line that is handed to the log's writer thread is
/// lost here, since the process ends while that thread waits for room.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn serve_writes_its_lines_itself_and_waits_for_a_reader_of_a_full_standard_error() {
    use std::io::Read as _;

    let root = tempfile::tempdir().expect("root");
    let too_long = data_root_of(root.path(), 85);
    let (mut reader, writer) = full_pipe();
    let envelope = serde_json::json!({
        "schema": 3,
        "data_dir": too_long,
        "payload_manifest_digest": "a".repeat(64),
    });
    let mut child = host_command(&too_long, &["serve"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(writer)
        .spawn()
        .expect("eidnara-host spawns");
    let envelope = serde_json::to_vec(&envelope).expect("launcher envelope serializes");
    let mut input = child.stdin.take().expect("launcher stdin");
    input
        .write_all(&envelope)
        .expect("launcher envelope writes");
    drop(input);
    // A `serve` that hands its lines over ends within this time; one that writes them itself waits past any time.
    std::thread::sleep(Duration::from_secs(2));
    let mut written = String::new();
    reader
        .read_to_string(&mut written)
        .expect("standard error reads to its end");
    let written = written.trim_start_matches('.');
    let status = child.wait().expect("serve ends");
    assert_eq!(status.code(), Some(1), "{written}");
    let cause = format!(
        "data directory {too_long:?} is 85 bytes long; the daemon's setup socket allows at most 84 bytes\n"
    );
    assert_eq!(
        support::log_time::texts_of(written),
        format!("eidnara-host serve: {cause}eidnara-host serve: generation store probe failed\n")
    );
}

/// The daemon binds its setup socket at `<data root>/eidnara/run/setup.sock`, 23 bytes past the data root, and a Unix
/// socket address holds a path of at most 107 bytes: 84 bytes are the most a data root may take. Under one of 85 every
/// command that resolves the root says so at once and leaves nothing behind. The daemon of the next test runs at 84.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_data_root_too_long_for_the_setup_socket_is_refused_before_anything_is_written() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let too_long = data_root_of(root.path(), 85);
    let cause = format!(
        "data directory {too_long:?} is 85 bytes long; the daemon's setup socket allows at most 84 bytes\n"
    );

    for args in [
        &["start", "--payload-dir", payload_arg][..],
        &["restart", "--payload-dir", payload_arg],
        &["status"],
        &["stop"],
    ] {
        let asked = Instant::now();
        let refused = run(&too_long, args);
        let took = asked.elapsed();
        assert!(took < Duration::from_secs(1), "{args:?} took {took:?}");
        assert_eq!(refused.code, 1, "{args:?}");
        let answer = refused.json();
        assert_result(&answer, args[0], false, "unavailable", "data_dir_too_long");
        assert_eq!(answer["remediation"], "set_data_directory");
        if args[0] == "restart" {
            assert_eq!(effects(&answer), (false, false));
        }
        assert_eq!(refused.stderr, format!("eidnara-host: {cause}"), "{args:?}");
    }

    // A caller that keeps its end of standard input open gets the same answer: no launcher envelope is waited for.
    for command in ["start", "restart"] {
        let (refused, took) = run_with_held_input(command, &too_long);
        assert!(took < Duration::from_secs(1), "{command} took {took:?}");
        assert_eq!(refused.code, 1, "{command}");
        let answer = refused.json();
        assert_result(&answer, command, false, "unavailable", "data_dir_too_long");
        assert_eq!(answer["remediation"], "set_data_directory");
    }

    let served = serve(&too_long, &"a".repeat(64));
    assert_eq!(served.code, 1);
    assert_eq!(
        support::log_time::texts_of(&served.stderr),
        format!("eidnara-host serve: {cause}eidnara-host serve: generation store probe failed\n")
    );
    let statement = support::gateway_process::put("ws-long", "name", "summary");
    for (args, told) in [
        (
            &["gateway", "--seed", &statement][..],
            "eidnara-host gateway",
        ),
        (
            &["search", "status"],
            "eidnara-host: search search.lifecycle.status",
        ),
        (
            &["install-search-admission", "m", "c"],
            "eidnara-host: search admission not installed",
        ),
    ] {
        let refused = run(&too_long, args);
        assert_eq!(refused.code, 1, "{args:?}");
        assert_eq!(refused.stderr, format!("{told}: {cause}"));
    }

    // The default root is 13 bytes past the home directory, so a home directory of 71 bytes is the longest that serves.
    let home = data_root_of(root.path(), 72);
    let refused = Command::new(BIN)
        .arg("status")
        .env_clear()
        .env("HOME", &home)
        .output()
        .expect("eidnara-host runs");
    let answer: Value = serde_json::from_slice(&refused.stdout).expect("one result line");
    assert_result(&answer, "status", false, "unavailable", "data_dir_too_long");
    assert_eq!(answer.get("data_root"), None);
    assert_eq!(refused.status.code(), Some(1));
    let default_root = home.join(".local/share");
    assert_eq!(
        String::from_utf8_lossy(&refused.stderr),
        format!(
            "eidnara-host: data directory {default_root:?} is 85 bytes long; the daemon's setup socket allows at most 84 bytes\n"
        )
    );
    assert!(
        !too_long.exists() && !home.exists(),
        "a refused data root was created"
    );
}

/// The answer a data root gets that the rule of owner, mode and link refuses at `directory`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn assert_insecure_root(refused: &CliOutput, command: &str, directory: &Path) {
    assert_eq!(refused.code, 1, "{command}: {}", refused.stdout);
    let answer = refused.json();
    assert_result(&answer, command, false, "unavailable", "data_dir_insecure");
    assert_eq!(answer["remediation"], "secure_data_directory");
    if command == "restart" {
        assert_eq!(effects(&answer), (false, false));
    }
    // Each caller refuses a directory of its own user that everybody may write.
    let cause = cause_of(refused, directory);
    let owner = rustix::process::geteuid().as_raw().to_string();
    assert!(
        cause.contains(&owner) && cause.contains("0777"),
        "{command}: {cause}"
    );
}

/// A directory that everybody may write, until the value is dropped: ahead of a janitor declared before it, whose `stop`
/// would be refused under that directory.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
struct OthersWrite<'a>(&'a Path);

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
impl<'a> OthersWrite<'a> {
    fn start(directory: &'a Path) -> Self {
        let mode = std::fs::Permissions::from_mode(0o777);
        std::fs::set_permissions(directory, mode).expect("the directory's mode");
        Self(directory)
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
impl Drop for OthersWrite<'_> {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(self.0, std::fs::Permissions::from_mode(0o700));
    }
}

/// A daemon under the longest data root there is. A second `serve` loses the instance lock to it and leaves the
/// runtime's own error in the log. While everybody may write the root's parent, every command answers the refused
/// root, not the daemon; with the mode put back, the daemon is reached again, also by a gateway that started meanwhile.
/// Behind its stop a `serve` that finds the socket's name taken ends the runtime by another error, and leaves that one too.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_daemon_under_the_longest_root_outlives_a_second_serve_and_a_refusal_of_its_root() {
    use host_runtime::generation::{CurrentProfile, GenerationStore};
    use support::gateway_process::{GatewayProcess, bind, handle_of};

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let data = data_root_of(root.path(), 84);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let started = run(&data, &["start", "--payload-dir", payload_arg]);
    assert_result(&started.json(), "start", true, "running", "started");
    let incumbent = daemon_id(&data);
    let separated = run(&data.join(""), &["status"]);
    assert_result(&separated.json(), "status", true, "running", "healthy");

    let store = GenerationStore::open_probe(Some(&data)).expect("store");
    let Ok(CurrentProfile::Current(digest)) = store.expect("a staged generation").read_current()
    else {
        panic!("the start selected no generation");
    };
    let second = serve(&data, &digest);
    assert_eq!(second.code, 1);
    assert_eq!(
        support::log_time::texts_of(&second.stderr),
        "eidnara-host serve: instance startup failed: another eidnara-host instance holds the lock\n\
         eidnara-host serve: host runtime exited with an error\n"
    );

    let resolved = std::fs::canonicalize(&data).expect("the root's real path");
    let resolved = resolved.to_str().expect("UTF-8");
    let others_write = OthersWrite::start(root.path());
    let mut lines = std::collections::BTreeSet::new();
    for (command, answered) in [
        ("status", "status"),
        ("probe", "status"),
        ("stop", "stop"),
        ("start", "start"),
        ("restart", "restart"),
    ] {
        let refused = run(&data, &[command]);
        assert_insecure_root(&refused, answered, root.path());
        let named = (command == "status").then(|| Value::from(resolved));
        assert_eq!(refused.json().get("data_root"), named.as_ref(), "{command}");
        lines.insert(refused.stderr);
    }
    assert_eq!(lines.len(), 1, "one line in every command: {lines:?}");
    let mut gateway = GatewayProcess::start(&data, &[]);
    assert_eq!(
        gateway.exchange(&bind("b-1", "ws-refused")),
        serde_json::json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
    );
    drop(others_write);
    handle_of(&gateway.exchange(&bind("b-2", "ws-refused")), "b-2");
    let (status, _, log) = gateway.finish();
    assert_eq!(status, 0, "{log}");
    // The gateway started while the root's parent was refused, so the first line of its log names that directory.
    let notice = format!(
        "eidnara-host gateway: refused data directory (refusing insecure managed directory ancestor at {}: \
         wrong type, owner, mode, or link count), so Bind answers daemon_unreachable",
        root.path().display()
    );
    assert_eq!(log.lines().next(), Some(&*notice), "{log}");
    // The root was refused at the start all the same, and the Bind behind that is served by it.
    let bound = log
        .lines()
        .find(|line| line.contains(r#""outcome":"bound""#));
    let bound: Value = serde_json::from_str(bound.expect("the second Bind's line")).expect("JSON");
    assert_eq!(bound["data_root"], resolved, "{log}");
    assert_eq!(daemon_id(&data), incumbent, "the daemon was replaced");
    let stopped = run(&data, &["stop"]);
    assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;

    // An end of the runtime that is no instance error: a directory holds the socket's name, so the bind is refused.
    // A log that kept the instance's errors alone would hold the static reason and nothing ahead of it.
    std::fs::create_dir(data.join("eidnara/run/setup.sock"))
        .expect("an occupant of the socket's name");
    let third = serve(&data, &digest);
    assert_eq!(third.code, 1);
    // The daemon initialized ahead of the refused bind, so its own line on the user's file can stand among these.
    let told: String = support::log_time::texts_of(&third.stderr)
        .split_inclusive('\n')
        .filter(|text| !text.starts_with("daemon: the user's configuration file "))
        .collect();
    assert_eq!(
        told,
        "eidnara-host serve: host I/O failure: refusing insecure setup socket occupant\n\
         eidnara-host serve: host runtime exited with an error\n"
    );
}

/// A data root that everybody may write is refused with words of its own, and nothing is written there. A root spelled
/// with `..`, insecure evidence beneath the root and a root that is not UTF-8 have theirs; standard error names what each
/// was refused for.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_data_root_the_rule_refuses_is_told_from_what_lies_beneath_it() {
    use std::os::unix::ffi::OsStrExt as _;

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let start = ["start", "--payload-dir", payload.to_str().expect("payload")];
    let make = |path: &Path, mode| {
        std::fs::create_dir(path).expect("directory");
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("its mode");
    };

    let shared = root.path().join("shared");
    make(&shared, 0o777);
    assert_insecure_root(&run(&shared, &start), "start", &shared);
    assert_insecure_root(&run(&shared, &["status"]), "status", &shared);
    // Each command names a root without the separators that its spelling has too many.
    for command in ["start", "status"] {
        assert_insecure_root(&run(&shared.join(""), &[command]), command, &shared);
    }
    let left = std::fs::read_dir(&shared).expect("data root").count();
    assert_eq!(left, 0, "a refused data root was written to");

    // The look reads a link itself, whose mode is always 0777.
    let link = root.path().join("link");
    std::os::unix::fs::symlink(&link, &link).expect("a link that leads nowhere");
    assert_insecure_root(&run(&link, &["status"]), "status", &link);
    // The mode that the look reads holds the bits above the nine of the permissions.
    let set_id = root.path().join("set-id");
    make(&set_id, 0o4777);
    let refused = run(&set_id, &["status"]);
    assert_eq!(refused.json()["reason"], "data_dir_insecure");
    let cause = cause_of(&refused, &set_id);
    assert!(cause.ends_with(" 4777"), "{cause}");

    let beneath = root.path().join("beneath");
    let lifecycle = beneath.join("eidnara").join("lifecycle");
    make(&beneath, 0o700);
    make(&beneath.join("eidnara"), 0o700);
    make(&lifecycle, 0o755);
    let dotted = beneath.join("..").join("dotted");
    let bytes = [root.path().as_os_str().as_bytes(), b"/d\xff"].concat();
    let not_utf8 = PathBuf::from(std::ffi::OsStr::from_bytes(&bytes));
    for (data, state, reason, cause) in [
        (
            &beneath,
            "wedged",
            "wedged",
            format!(" at {}: ", lifecycle.display()),
        ),
        (
            &dotted,
            "unavailable",
            "data_dir_insecure",
            format!(
                "eidnara-host: XDG_DATA_HOME={dotted:?} holds a \"..\" component: name the directory without it\n"
            ),
        ),
        (
            &not_utf8,
            "stopped",
            "internal_error",
            format!("{not_utf8:?}: path contains invalid UTF-8 characters"),
        ),
    ] {
        let judged = || {
            let failed = run(data, &start);
            assert_eq!(failed.code, 1);
            assert_result(&failed.json(), "start", false, state, reason);
            failed
        };
        // The row of the root spelled with `..` runs again where a run printed no cause, by `until_told`; the other
        // two run once.
        let failed = match data == &dotted {
            true => until_told(judged, |failed| !failed.stderr.is_empty()),
            false => judged(),
        };
        assert!(failed.stderr.contains(&cause), "{:?}", failed.stderr);
    }
}

/// A data root, or a directory above it, that the user closed stays closed under each command, nothing is written below it,
/// and the answer names it. The superuser opens such a directory all the same.
#[cfg(target_os = "linux")]
#[test]
fn a_closed_directory_on_the_way_to_the_data_root_is_named_and_stays_closed() {
    if rustix::process::geteuid().is_root() {
        return;
    }
    let root = tempfile::tempdir().expect("root");
    let set = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("its mode");
    };
    // A repair by name alone opens the one that is named as the product's own directory is. A parent of mode 0600 opens
    // and lets nobody in, so the root below it is the one that does not open.
    for (closed, data, shut, named) in [
        ("parent", "parent/data", 0o000, "parent"),
        ("eidnara", "eidnara/data", 0o000, "eidnara"),
        ("data", "data", 0o000, "data"),
        ("parent", "parent/data", 0o600, "parent/data"),
    ] {
        let [closed, data, named] = [closed, data, named].map(|path| root.path().join(path));
        std::fs::create_dir_all(&data).expect("data root");
        for command in ["status", "probe", "start", "stop", "restart"] {
            set(&closed, shut);
            let out = run(&data, &[command]);
            let mode = std::fs::metadata(&closed).expect("metadata").permissions();
            set(&closed, 0o700);
            assert_eq!(mode.mode() & 0o7777, shut, "{command} opened {closed:?}");
            let written = std::fs::read_dir(&data).expect("data root").count();
            assert_eq!(written, 0, "{command} wrote below {closed:?}");
            assert_eq!(out.code, 1, "{command}: {}", out.stdout);
            let answer = out.json();
            assert_result(&answer, command, false, "unavailable", "data_dir_insecure");
            assert_eq!(answer["remediation"], "secure_data_directory");
            assert_cause_line(&out, "data_dir_insecure", &named);
        }
    }
}

/// The product's own directory below the root, which a crash can leave closed, is no refusal of the root: a look names
/// it and leaves it, and a command under the lock restores it and goes on.
#[cfg(target_os = "linux")]
#[test]
fn a_closed_coordination_directory_below_the_root_is_restored() {
    let root = tempfile::tempdir().expect("root");
    let coordination = coordination_dir(root.path());
    std::fs::create_dir(&coordination).expect("coordination directory");
    std::fs::set_permissions(&coordination, std::fs::Permissions::from_mode(0o000))
        .expect("its mode");
    let mode = || {
        let metadata = std::fs::metadata(&coordination).expect("metadata");
        metadata.permissions().mode() & 0o7777
    };
    // The superuser opens it all the same.
    if !rustix::process::geteuid().is_root() {
        let looked = run(root.path(), &["status"]);
        assert_result(&looked.json(), "status", false, "wedged", "internal_error");
        assert!(
            looked.stderr.contains(coordination.to_str().expect("path"))
                && !looked.stderr.contains("data_dir_insecure"),
            "{:?}",
            looked.stderr
        );
        assert_eq!(mode(), 0, "a look changes no mode");
    }
    let out = run(root.path(), &["stop"]);
    assert_result(&out.json(), "stop", true, "stopped", "already_stopped");
    assert_eq!(mode(), 0o700);
}

/// A file of a running daemon that others can read, or the directory that holds it, makes each command answer `wedged`, and
/// the command names it. With that one closed the same daemon reads healthy: no command touched it. The two files have
/// two causes, so a line with one word for every wedge fails here, and no line holds one of
/// [`values_of_the_daemons_files`], so a cause that quotes the daemon's id or its key does.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_wedge_of_a_daemon_whose_file_is_open_to_others_names_the_file() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload = payload.to_str().expect("payload");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let started = run(&data, &["start", "--payload-dir", payload]);
    assert_result(&started.json(), "start", true, "running", "started");
    let incumbent = daemon_id(&data);

    let running = data.join("eidnara/run");
    let held = values_of_the_daemons_files(&running);
    // The search below would find the daemon's id, in the digits that the lifecycle record holds it in.
    let id: String = incumbent.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(held.iter().filter(|value| **value == id).count(), 2);
    // The cause that each command gave for the connection file, and then for the lifecycle record.
    let mut causes = Vec::new();
    for (open, wide, closed) in [
        (
            running.join(host_runtime::CONNECTION_FILE_NAME),
            0o644,
            0o600,
        ),
        (
            running.join(host_runtime::LIFECYCLE_RECORD_NAME),
            0o644,
            0o600,
        ),
        (running, 0o755, 0o700),
    ] {
        let set = |mode| {
            std::fs::set_permissions(&open, std::fs::Permissions::from_mode(mode)).expect("mode");
        };
        // The mode goes back ahead of the checks, so the janitor's `stop` reaches the daemon.
        set(wide);
        let outs = ["status", "probe", "stop", "start", "restart"]
            .map(|command| (command, run(&data, &[command])));
        set(closed);
        for (command, out) in outs {
            assert_eq!(out.code, 1, "{command}: {}", out.stdout);
            let answer = out.json();
            assert_result(&answer, command, false, "wedged", "wedged");
            assert_eq!(answer["remediation"], "inspect_daemon_process");
            if command == "restart" {
                assert_eq!(effects(&answer), (false, false));
            }
            if open.is_file() {
                causes.push(assert_cause_line(&out, "wedged", &open).to_owned());
            } else {
                // The look at a directory fails ahead of the probe's verdict, with the error's own words.
                let named = format!(" at {}: ", open.display());
                assert!(out.stderr.contains(&named), "{command}: {}", out.stderr);
            }
            let quoted = held
                .iter()
                .find(|value| out.stderr.contains(value.as_str()));
            assert_eq!(quoted, None, "{command}: {}", out.stderr);
        }
        let healthy = run(&data, &["status"]).json();
        assert_result(&healthy, "status", true, "running", "healthy");
        assert_eq!(daemon_id(&data), incumbent, "another daemon");
    }
    let (connection, record) = causes.split_at(5);
    assert_eq!(record.len(), 5);
    for (connection, record) in connection.iter().zip(record) {
        assert_ne!(connection, record, "one cause for two files");
    }
    let stopped = run(&data, &["stop"]);
    assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;
}

/// Where no daemon runs, the look answers what a start answers on the same tree, and changes no mode. A coordination
/// directory that others can read is tightened by the start; one that they can write, and `eidnara/lifecycle` that they
/// can read, are refused by both.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_look_without_a_daemon_judges_the_directories_as_a_start_does() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let start = ["start", "--payload-dir", payload.to_str().expect("payload")];
    let mode_of = |path: &Path| {
        let metadata = std::fs::metadata(path).expect("metadata");
        metadata.permissions().mode() & 0o7777
    };
    for (name, below, mode, refused) in [
        ("read", ".eidnara-coordination", 0o755, false),
        ("written", ".eidnara-coordination", 0o775, true),
        ("lifecycle", "eidnara/lifecycle", 0o755, true),
    ] {
        let data = root.path().join(name);
        let directory = data.join(below);
        std::fs::create_dir_all(&directory).expect("directories");
        for (path, mode) in [
            (data.as_path(), 0o700),
            (directory.parent().expect("parent"), 0o700),
            (directory.as_path(), mode),
        ] {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("mode");
        }
        let mut janitor = DaemonJanitor {
            root: data.clone(),
            active: false,
        };

        let looked = run(&data, &["probe"]).json();
        assert_eq!(mode_of(&directory), mode, "{name}: a look changes no mode");
        let started = run(&data, &start);
        janitor.active = !refused;
        if refused {
            assert_result(&looked, "status", false, "wedged", "wedged");
            assert_result(&started.json(), "start", false, "wedged", "wedged");
            assert_eq!(mode_of(&directory), mode, "{name}: a refused mode stays");
        } else {
            assert_result(&looked, "status", false, "stopped", "not_running");
            assert_result(&started.json(), "start", true, "running", "started");
            assert_eq!(mode_of(&directory), 0o700, "{name}: a start tightens it");
            // A daemon that runs is reported as it is, whatever a start would say of the directories.
            let lifecycle = data.join("eidnara/lifecycle");
            let set = |mode| {
                std::fs::set_permissions(&lifecycle, std::fs::Permissions::from_mode(mode))
                    .expect("lifecycle mode");
            };
            set(0o755);
            let live = run(&data, &["probe"]);
            set(0o700);
            assert_result(&live.json(), "status", true, "running", "healthy");
            let stopped = run(&data, &["stop"]);
            assert_result(&stopped.json(), "stop", true, "stopped", "stopped");
            janitor.active = false;
        }
    }
}

/// A caller that keeps its end of standard input open is refused an insecure data root as a caller that hands the
/// command no input is: `start` and `restart` wait for no launcher envelope and answer the root's reason and
/// remediation, with the directory in the one line of standard error. A command that looks at the root only behind
/// the envelope answers the end of its wait of five seconds in place of the root's reason. A directory above the root
/// that does not open is refused by the same look, so a look that takes the rule's refusals alone waits there for an
/// envelope.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_caller_that_holds_standard_input_open_is_refused_an_insecure_data_root_at_once() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let shared = root.path().join("shared");
    std::fs::create_dir(&shared).expect("directory");
    std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).expect("its mode");

    // An envelope is waited for five seconds, so half a second less tells the two answers apart under any load.
    let at_once = |command: &str, took: Duration| {
        assert!(
            took < Duration::from_millis(4500),
            "{command} took {took:?}"
        );
    };
    for command in ["start", "restart"] {
        let (refused, took) = run_with_held_input(command, &shared);
        assert_insecure_root(&refused, command, &shared);
        assert_eq!(refused.stderr.lines().count(), 1, "{:?}", refused.stderr);
        at_once(command, took);
    }
    let left = std::fs::read_dir(&shared).expect("data root").count();
    assert_eq!(left, 0, "a refused data root was written to");

    // The superuser opens a directory of mode 0000 all the same.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let closed = root.path().join("closed");
    let below = closed.join("data");
    std::fs::create_dir_all(&below).expect("directories");
    for command in ["start", "restart"] {
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).expect("close");
        let (refused, took) = run_with_held_input(command, &below);
        std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).expect("open");
        assert_eq!(refused.code, 1, "{command}: {}", refused.stdout);
        let answer = refused.json();
        assert_result(&answer, command, false, "unavailable", "data_dir_insecure");
        assert_cause_line(&refused, "data_dir_insecure", &closed);
        at_once(command, took);
    }
}

/// The seeding mode refuses a data root that the rule of owner, mode and link refuses, and names the directory: a
/// root that everybody may write, with and without the seeding marker in its managed directory, and a link to a
/// marked root in such a directory. A seeding mode that takes no look at the root says of the first that the marker is
/// absent and of the other two that the publication is foreign. Nothing is written under any of them. It names a
/// directory above the root that does not open as well, where one that takes the rule's refusals alone says in two
/// lines that the marker is absent.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_seeding_mode_refuses_an_insecure_data_root_and_names_it() {
    let root = tempfile::tempdir().expect("root");
    let mark = |data: &Path| {
        std::fs::create_dir_all(data.join("eidnara")).expect("managed directory");
        std::fs::write(data.join("eidnara/portable-seeding.marker"), b"").expect("marker");
    };
    let widen = |data: &Path| {
        std::fs::set_permissions(data, std::fs::Permissions::from_mode(0o777)).expect("its mode");
    };
    let unmarked = root.path().join("unmarked");
    std::fs::create_dir(&unmarked).expect("directory");
    widen(&unmarked);
    let marked = root.path().join("marked");
    mark(&marked);
    widen(&marked);
    let target = root.path().join("target");
    mark(&target);
    let shared = root.path().join("shared");
    std::fs::create_dir(&shared).expect("directory");
    let link = shared.join("link");
    std::os::unix::fs::symlink(&target, &link).expect("link");
    widen(&shared);

    let statement = support::gateway_process::put("ws-insecure", "name", "summary");
    for (data, insecure) in [(&unmarked, &unmarked), (&marked, &marked), (&link, &shared)] {
        let refused = run(data, &["gateway", "--seed", &statement]);
        assert_eq!(refused.code, 1, "{}", data.display());
        assert_eq!(refused.stdout, "", "{}", data.display());
        let named = format!(" at {}: ", insecure.display());
        assert!(
            refused
                .stderr
                .starts_with("eidnara-host gateway: refusing insecure ")
                && refused.stderr.contains(&named)
                && refused.stderr.lines().count() == 1,
            "{}: {:?}",
            data.display(),
            refused.stderr
        );
    }
    let entries = |path: &Path| std::fs::read_dir(path).expect("a directory").count();
    assert_eq!(
        [
            &unmarked,
            &marked,
            &marked.join("eidnara"),
            &target.join("eidnara")
        ]
        .map(|path| entries(path)),
        [0, 1, 1, 1]
    );

    // The superuser opens a directory of mode 0000 all the same.
    if rustix::process::geteuid().is_root() {
        return;
    }
    let closed = root.path().join("closed");
    let below = closed.join("data");
    std::fs::create_dir_all(&below).expect("directories");
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o000)).expect("close");
    let refused = run(&below, &["gateway", "--seed", &statement]);
    std::fs::set_permissions(&closed, std::fs::Permissions::from_mode(0o700)).expect("open");
    assert_eq!((refused.code, &*refused.stdout), (1, ""));
    // The error's words end in the directory, where the marker's path goes on behind it.
    let named = format!(" {}: ", closed.display());
    assert!(
        refused.stderr.starts_with("eidnara-host gateway: ")
            && refused.stderr.contains(&named)
            && refused.stderr.lines().count() == 1,
        "{:?}",
        refused.stderr
    );
    assert_eq!(entries(&below), 0);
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
    assert_cause_or_nothing(&out.stderr, "credential value exceeds its size cap");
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

/// The wait of a start that got no envelope ends by itself behind its five seconds, no sooner and not ten seconds
/// later, as a start that ran out of its time, which a harness asks for again.
#[cfg(target_os = "linux")]
#[test]
fn an_open_envelope_pipe_with_no_writer_cannot_hold_start_indefinitely() {
    let root = tempfile::tempdir().expect("root");
    let (cut, took) = run_with_held_input("start", &root.path().join("data"));
    assert!(
        (Duration::from_secs(5)..Duration::from_secs(15)).contains(&took),
        "the wait ended after {took:?}"
    );
    assert_eq!(cut.code, 1);
    let answer = cut.json();
    assert_result(&answer, "start", false, "stopped", "startup_timeout");
    assert_eq!(answer["remediation"], "inspect_daemon_process");
    assert_eq!(answer["effects"], Value::Null);
    assert_cause_or_nothing(&cut.stderr, ENVELOPE_TIMED_OUT);
}

#[cfg(target_os = "linux")]
#[test]
fn a_restart_whose_envelope_never_came_is_an_internal_error() {
    let root = tempfile::tempdir().expect("root");
    let (cut, _) = run_with_held_input("restart", &root.path().join("data"));
    assert_eq!(cut.code, 1);
    let answer = cut.json();
    assert_result(&answer, "restart", false, "stopped", "internal_error");
    assert_eq!(answer["remediation"], "report_bug");
    assert_eq!(effects(&answer), (false, false));
    assert_cause_or_nothing(&cut.stderr, ENVELOPE_TIMED_OUT);
}

/// A start whose standard input no read can read got no time to run out of: it is no start that was cut.
#[cfg(target_os = "linux")]
#[test]
fn a_start_whose_envelope_read_fails_is_an_internal_error() {
    let root = tempfile::tempdir().expect("root");
    let directory = std::fs::File::open(root.path()).expect("a directory");
    let output = host_command(&root.path().join("data"), &["start"])
        .stdin(directory)
        .output()
        .expect("eidnara-host runs");
    assert_eq!(output.status.code(), Some(1));
    let value: Value = serde_json::from_slice(&output.stdout).expect("one JSON result");
    assert_result(&value, "start", false, "stopped", "internal_error");
}

/// An envelope that is over the bound of 64 KiB, and one of a schema that the command does not know, came in time:
/// neither is a start that was cut. The first one is a whole envelope but for its length, so its length alone refuses
/// it.
#[cfg(target_os = "linux")]
#[test]
fn a_start_whose_envelope_is_too_long_or_of_an_unknown_schema_is_an_internal_error() {
    let root = tempfile::tempdir().expect("root");
    let envelope = root.path().join("envelope");
    for (bytes, cause) in [
        (
            format!("{}{}", r#"{"schema":2}"#, " ".repeat(64 * 1024)),
            "launcher envelope exceeds size bound",
        ),
        (
            r#"{"schema":0}"#.to_owned(),
            "unsupported launcher envelope schema",
        ),
    ] {
        std::fs::write(&envelope, bytes).expect("an envelope");
        let output = host_command(&root.path().join("data"), &["start"])
            .stdin(std::fs::File::open(&envelope).expect("standard input"))
            .output()
            .expect("eidnara-host runs");
        assert_eq!(output.status.code(), Some(1), "{cause}");
        let value: Value = serde_json::from_slice(&output.stdout).expect("one JSON result");
        assert_eq!(value["remediation"], "report_bug", "{cause}");
        assert_result(&value, "start", false, "stopped", "internal_error");
        let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
        assert_cause_or_nothing(&stderr, cause);
    }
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

/// The sha256 of a file's bytes, streamed through `std::io::copy`.
fn file_sha256(path: &Path) -> String {
    use sha2::Digest as _;
    let mut file = std::fs::File::open(path).expect("payload file opens");
    let mut hasher = sha2::Sha256::new();
    std::io::copy(&mut file, &mut hasher).expect("payload file reads");
    format!("{:x}", hasher.finalize())
}

/// [`write_payload_bound_to`] this build's `eidnara-host`.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn write_bound_payload(dir: &Path) -> String {
    write_payload_bound_to(dir, Path::new(BIN))
}

/// Writes a development payload bound by `payload-manifest.json`: `program` as the launcher and one notices file.
/// Returns the digest of the manifest's bytes.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn write_payload_bound_to(dir: &Path, program: &Path) -> String {
    let launcher = dir.join("payload/bin/eidnara-host");
    let notices = dir.join("payload/notices.txt");
    std::fs::create_dir_all(launcher.parent().expect("launcher parent")).expect("payload dirs");
    std::fs::copy(program, &launcher).expect("copy the launcher into the payload");
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755))
        .expect("launcher mode");
    std::fs::write(&notices, b"bound notices").expect("payload notices");
    std::fs::set_permissions(&notices, std::fs::Permissions::from_mode(0o644))
        .expect("notices mode");
    let entry = |path: &Path, rel: &str, mode: &str| {
        serde_json::json!({
            "path": rel,
            "type": "file",
            "size": std::fs::metadata(path).expect("payload file metadata").len(),
            "mode": mode,
            "sha256": file_sha256(path),
        })
    };
    let version = daemon::release_contract::RELEASE_VERSION;
    let manifest = serde_json::json!({
        "schema": "eidnara.payload-manifest/v1",
        "release": {"id": "eidnara-host-release", "version": version},
        "release_contract_sha256": daemon::release_contract::release_contract_sha256(),
        "production_inputs_lock_sha256": daemon::production_inputs::production_inputs_lock_sha256(),
        "mode": "development",
        "package": {"name": "@eidnara/host-linux-x64-gnu", "version": version, "target": "linux-x64-gnu"},
        "platform_floor": {},
        "local_embeddings": "absent",
        "launcher": "payload/bin/eidnara-host",
        "files": [
            entry(&launcher, "payload/bin/eidnara-host", "755"),
            entry(&notices, "payload/notices.txt", "644"),
        ],
    });
    let bytes = serde_json::to_vec(&manifest).expect("payload manifest serializes");
    std::fs::write(dir.join("payload-manifest.json"), &bytes).expect("payload manifest");
    sha256_hex(&bytes)
}

/// A start that names the running generation's source payload manifest reads only that generation's manifest: it
/// answers `already_running` with current proof for the same daemon before and after a staged file changes. Once
/// the daemon stops, a retained launch of that generation refuses the changed file and publishes no daemon.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_named_demand_reads_the_running_manifest_and_the_next_launch_refuses_a_changed_file() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let data = root_path.join("data");
    let payload = root_path.join("payload-source");
    let source_digest = write_bound_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");
    let named = ["start", "--payload-manifest-digest", source_digest.as_str()];
    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };

    let staged = run(
        &data,
        &[
            "start",
            "--payload-dir",
            payload_arg,
            "--payload-manifest-digest",
            &source_digest,
        ],
    );
    janitor.active = true;
    assert_eq!(
        staged.code, 0,
        "manifest-bound start failed: {} {}",
        staged.stdout, staged.stderr
    );
    assert_result(&staged.json(), "start", true, "running", "started");
    let stop = run(&data, &["stop"]);
    assert_eq!(stop.code, 0, "stop failed: {} {}", stop.stdout, stop.stderr);
    janitor.active = false;

    let zeros = "0".repeat(64);
    let another = ["start", "--payload-manifest-digest", &zeros];
    janitor.active = true;
    let stopped = run(&data, &another);
    assert_result(
        &stopped.json(),
        "start",
        false,
        "stopped",
        "native_payload_invalid",
    );
    janitor.active = false;

    // The retained launch of the intact generation starts without `--payload-dir`.
    let retained = run(&data, &named);
    janitor.active = true;
    assert_eq!(
        retained.code, 0,
        "retained start failed: {} {}",
        retained.stdout, retained.stderr
    );
    assert_result(&retained.json(), "start", true, "running", "started");
    let daemon = daemon_id(&data);
    let own = run(
        &data,
        &["probe", "--payload-manifest-digest", &source_digest],
    );
    assert_result(&own.json(), "status", true, "running", "healthy");
    let generation =
        host_runtime::probe_lifecycle(Some(&data), &host_runtime::ProbeFreshness::default())
            .expect("probe")
            .record
            .expect("lifecycle record")
            .payload_manifest_digest;
    assert_ne!(
        generation, source_digest,
        "the record names the generation, which differs from its source payload manifest digest"
    );
    let store = host_runtime::generation::GenerationStore::open_probe(Some(&data))
        .expect("generation store")
        .expect("the store exists");
    let notices = store
        .root()
        .join(host_runtime::generation::GENERATIONS_DIR_NAME)
        .join(&generation)
        .join("payload/notices.txt");

    let warm = |when: &str| {
        let out = run(&data, &named);
        assert_eq!(
            out.code, 0,
            "named start {when} failed: {} {}",
            out.stdout, out.stderr
        );
        let value = out.json();
        assert_result(&value, "start", true, "running", "already_running");
        assert_eq!(value["versions"]["proof"], "current", "{when}");
        assert_eq!(daemon_id(&data), daemon, "the same daemon answers {when}");
    };
    warm("with intact staged files");
    let running = run(&data, &another);
    assert_result(
        &running.json(),
        "start",
        false,
        "running",
        "native_payload_invalid",
    );
    let told_of_running = cause_of(&running, store.root());
    assert_ne!(
        told_of_running,
        cause_of(&stopped, store.root()),
        "the current payload is one cause and the running daemon's another"
    );
    // A running daemon from under which the staged payloads went has a cause apart from that one.
    let generations = store.root().join("generations");
    let aside = root_path.join("aside");
    std::fs::rename(&generations, &aside).expect("the staged payloads go");
    let unstaged = run(&data, &another);
    let asked = run(
        &data,
        &["probe", "--payload-manifest-digest", &source_digest],
    );
    std::fs::rename(&aside, &generations).expect("the staged payloads are back");
    assert_result(
        &unstaged.json(),
        "start",
        false,
        "running",
        "native_payload_invalid",
    );
    assert_ne!(cause_of(&unstaged, store.root()), told_of_running);
    assert_result(
        &asked.json(),
        "status",
        false,
        "running",
        "native_payload_invalid",
    );
    // Same size and mode, so the change is in content alone.
    std::fs::write(&notices, b"BOUND NOTICES").expect("change the staged notices in place");
    warm("after a staged file changed");

    let stop = run(&data, &["stop"]);
    assert_eq!(stop.code, 0, "stop failed: {} {}", stop.stdout, stop.stderr);
    assert_result(&stop.json(), "stop", true, "stopped", "stopped");
    let current = store.read_current().expect("current selector");
    let cold = run(&data, &named);
    assert_eq!(
        cold.code, 1,
        "the retained launch must refuse the changed file: {} {}",
        cold.stdout, cold.stderr
    );
    assert_result(
        &cold.json(),
        "start",
        false,
        "stopped",
        "native_payload_invalid",
    );
    assert!(
        !publication.exists(),
        "the refused launch publishes no daemon"
    );
    assert_eq!(
        store.read_current().expect("current selector"),
        current,
        "the refused launch keeps the current selector"
    );
}

/// Gives each file below `from` a second name at the same place below `to`, as `cp -al` does.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn copy_by_links(from: &Path, to: &Path) {
    std::fs::create_dir(to).expect("a directory of the copy");
    for entry in std::fs::read_dir(from).expect("a directory of the root") {
        let entry = entry.expect("an entry");
        let (path, copy) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type().expect("its type").is_dir() {
            copy_by_links(&path, &copy);
        } else {
            std::fs::hard_link(&path, &copy).expect("a second name");
        }
    }
}

/// A stopped data root that was copied by hard links starts no daemon, whatever installation the start brings, and the
/// answer names the file, how many names it has and what helps. Once the copy is gone the same start goes on. Rejects the
/// answer that sends a user to install again, a start beside a second name, and a refusal that outlives it.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_beside_a_copy_by_hard_links_names_the_file_until_the_copy_is_gone() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let data = root_path.join("data");
    let installed = ["first", "anew"].map(|name| root_path.join(name));
    let [digest, same] = installed.each_ref().map(|dir| write_bound_payload(dir));
    assert_eq!(digest, same, "one release, installed twice");
    let from = |dir: &Path| {
        let dir = dir.to_str().expect("payload path");
        run(
            &data,
            &[
                "start",
                "--payload-dir",
                dir,
                "--payload-manifest-digest",
                &digest,
            ],
        )
    };
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    assert_result(
        &from(&installed[0]).json(),
        "start",
        true,
        "running",
        "started",
    );
    assert_eq!(run(&data, &["stop"]).code, 0);
    janitor.active = false;

    let (own, copy) = (data.join("eidnara"), root_path.join("copy"));
    copy_by_links(&own, &copy);
    let profile = own.join("lifecycle/current-profile.json");
    for dir in &installed {
        let refused = from(dir);
        let answer = refused.json();
        assert_eq!(refused.code, 1);
        assert_result(
            &answer,
            "start",
            false,
            "stopped",
            "file_has_multiple_names",
        );
        assert_eq!(answer["remediation"], "remove_other_names");
        let check = &answer["checks"][0];
        assert_eq!(check["id"], "artifact.current_generation");
        assert_eq!(check["reason"], "file_has_multiple_names");
        assert_eq!(
            cause_of(&refused, &profile),
            "2 names; remove the others, a reinstall does not help"
        );
        // A backup waits for these words ahead of its copy.
        assert_result(
            &run(&data, &["status"]).json(),
            "status",
            false,
            "stopped",
            "not_running",
        );
    }
    std::fs::remove_dir_all(&copy).expect("the copy goes");
    janitor.active = true;
    assert_result(
        &from(&installed[0]).json(),
        "start",
        true,
        "running",
        "started",
    );
    wait_for_log_line(&data, "search lifecycle admission closed");
    assert_result(
        &run(&data, &["status"]).json(),
        "status",
        true,
        "running",
        "healthy",
    );
}

/// Each file that a start refuses for a second name is named in its answer: the daemon's log, the record of each selected
/// payload, and a file of the payload itself where the start brings none. One that brings the payload makes that file
/// anew, and the other name keeps the old one. Under a running daemon a restart copies nothing and leaves it as it is.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn each_file_that_a_start_refuses_for_a_second_name_is_named_in_its_answer() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let data = root_path.join("data");
    let payload = root_path.join("payload");
    let digest = write_bound_payload(&payload);
    let named = ["--payload-manifest-digest", digest.as_str()];
    let whole = [
        "--payload-dir",
        payload.to_str().expect("payload path"),
        named[0],
        named[1],
    ];
    let _janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let ask = |command: &str, with: &[&str]| run(&data, &[&[command], with].concat());
    let starts = |with: &[&str]| {
        assert_result(
            &ask("start", with).json(),
            "start",
            true,
            "running",
            "started",
        );
    };
    starts(&whole);
    assert_eq!(run(&data, &["stop"]).code, 0);

    let lifecycle = data.join("eidnara/lifecycle");
    let generation = lifecycle.join("generations").join(current_digest(&data));
    let notices = generation.join("payload/notices.txt");
    let manifest = generation.join("manifest.json");
    let log = coordination_dir(&data).join("eidnara.log");
    let other = root_path.join("other");
    let refused = |file: &Path, state: &str, command: &str, with: &[&str]| {
        std::fs::hard_link(file, &other).expect("a second name");
        let refused = ask(command, with);
        let answers = if command == "probe" {
            "status"
        } else {
            command
        };
        let answer = refused.json();
        assert_result(&answer, answers, false, state, "file_has_multiple_names");
        assert_eq!(answer["remediation"], "remove_other_names");
        cause_of(&refused, file);
        std::fs::remove_file(&other).expect("the other name goes");
        answer
    };
    for (file, with) in [
        (&log, &whole[..]),
        (&lifecycle.join("current-profile.json"), &whole[..]),
        (&notices, &named[..]),
        (&manifest, &named[..]),
    ] {
        refused(file, "stopped", "start", with);
        let restarted = refused(file, "stopped", "restart", with);
        assert_eq!(effects(&restarted), (false, false));
    }
    // A selector of another owner is read at each start that brings a payload.
    let search = lifecycle.join("search-profile.json");
    std::fs::copy(lifecycle.join("current-profile.json"), &search).expect("a second selector");
    refused(&search, "stopped", "start", &whole);
    std::fs::remove_file(&search).expect("the selector goes");

    std::fs::hard_link(&notices, &other).expect("a second name");
    starts(&whole);
    std::fs::write(&other, b"another day..").expect("a write at the other name");
    assert_eq!(std::fs::read(&notices).expect("notices"), b"bound notices");
    std::fs::remove_file(&other).expect("the other name goes");

    let daemon = daemon_id(&data);
    let restarted = refused(&notices, "running", "restart", &whole);
    assert_eq!(effects(&restarted), (false, false));
    for command in ["start", "probe"] {
        refused(&manifest, "running", command, &named);
    }
    assert_eq!(daemon_id(&data), daemon, "no command ended the daemon");
    assert_result(
        &ask("probe", &named).json(),
        "status",
        true,
        "running",
        "healthy",
    );
}

/// A daemon opens no store beside a second name of one of its files, and its log names that file and how many names it has
/// for each of them. For the record of the Kernel store the line does not offer to remove the record, which gives commits
/// up. The store opens once the name is gone, for an open that is tried again without another start.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_store_beside_a_second_name_stays_closed_and_the_log_names_the_file() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let data = root_path.join("data");
    let payload = root_path.join("payload");
    write_payload(&payload);
    let _janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let start = || {
        let payload = payload.to_str().expect("payload path");
        let started = run(&data, &["start", "--payload-dir", payload]);
        assert_result(&started.json(), "start", true, "running", "started");
    };
    start();
    let context = data.join("eidnara/context");
    wait_for_log_line(&data, "search lifecycle admission closed");
    let lease_in = |dir: &Path| {
        let files = std::fs::read_dir(dir).expect("a directory of a lease");
        let mut files = files.map(|entry| entry.expect("an entry").path());
        files
            .find(|path| path.extension().is_some_and(|end| end == "lease"))
            .expect("a lease")
    };
    let kernel = context.join("kernel");
    let other = root_path.join("other");
    for (file, words, is_tried_again) in [
        (context.join("store.db"), "store open failed: ", false),
        (lease_in(&context), "store open failed: ", false),
        (
            kernel.join("acknowledged-commits"),
            "kernel store open failed after ",
            false,
        ),
        (
            kernel.join("purge-intent.jsonl"),
            "kernel store open attempt failed: ",
            true,
        ),
        (
            lease_in(&kernel.join("leases")),
            "kernel store open attempt failed: ",
            true,
        ),
    ] {
        assert_eq!(run(&data, &["stop"]).code, 0);
        std::fs::hard_link(&file, &other).expect("a second name");
        let log = coordination_dir(&data).join("eidnara.log");
        std::fs::write(&log, b"").expect("an empty log");
        start();
        let line = wait_for_log_line(&data, words);
        let quoted = format!("{file:?} has 2 names and must have one: remove the others\n");
        let plain = format!("{} has 2 names; ", file.display());
        assert!(line.ends_with(&quoted) || line.contains(&plain), "{line}");
        assert!(!line.contains("gives up the commits"), "{line}");
        std::fs::remove_file(&other).expect("the other name goes");
        if is_tried_again {
            wait_for_log_line(&data, "kernel store opened after ");
        }
    }
    assert_eq!(run(&data, &["stop"]).code, 0);
    start();
    assert_result(
        &run(&data, &["status"]).json(),
        "status",
        true,
        "running",
        "healthy",
    );
}

/// Each way in which a payload is refused has a cause of its own beside the one JSON line, with the path of what was
/// refused, and no cause repeats a byte of the manifest. The digest is of the manifest without its last newline, so
/// the sum of the whole file is refused as any other wrong digest, and the right one passes that check.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_refused_payload_names_its_cause_and_repeats_nothing_of_the_manifest() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("source");
    // Nothing here is to start, so the launcher is a file that starts no daemon.
    let program = root.path().join("program");
    std::fs::write(&program, b"no program").expect("a launcher that does not run");
    let digest = write_payload_bound_to(&payload, &program);
    let manifest_path = payload.join("payload-manifest.json");
    let manifest = std::fs::read(&manifest_path).expect("manifest");
    let cause = |dir: &Path, digest: &str, path: &Path| {
        let dir = dir.to_str().expect("payload path");
        let named = [
            "start",
            "--payload-dir",
            dir,
            "--payload-manifest-digest",
            digest,
        ];
        let refused = run(&data, &named);
        let answer = refused.json();
        assert_result(&answer, "start", false, "stopped", "native_payload_invalid");
        assert_eq!(answer["remediation"], "reinstall_eidnara");
        cause_of(&refused, path)
    };

    let with_newline = [&manifest[..], b"\n"].concat();
    std::fs::write(&manifest_path, &with_newline).expect("a manifest with its last newline");
    let whole_file = cause(&payload, &sha256_hex(&with_newline), &manifest_path);
    let zeros = cause(&payload, &"0".repeat(64), &manifest_path);
    assert_eq!(whole_file, zeros);
    let inner = payload.join("payload");
    let no_manifest = cause(&inner, &digest, &inner.join("payload-manifest.json"));
    let notices = payload.join("payload/notices.txt");
    std::fs::write(&notices, b"BOUND NOTICES").expect("a changed file of the same size");
    let changed = cause(&payload, &digest, &payload);
    assert!(changed.contains("hash differs"), "{changed}");

    // Of a path, a character that a terminal acts on reads as a question mark, and a quote as it is.
    let odd = root.path().join("no\n\u{1b}'ne");
    let told = root.path().join("no??'ne/payload-manifest.json");
    assert_eq!(cause(&odd, &digest, &told), no_manifest);
    std::fs::write(&manifest_path, b"").expect("an empty manifest");
    let empty = cause(&payload, &sha256_hex(b""), &manifest_path);

    let mut causes = vec![zeros, no_manifest, changed, empty];
    let bound: Value = serde_json::from_slice(&manifest).expect("manifest");
    let canary = "zebrine";
    let mut files = bound["files"].clone();
    files[0]["path"] = Value::from(canary);
    let cause_with = |member: &str, value: Value| {
        let mut manifest = bound.clone();
        match member.split_once('.') {
            Some((of, member)) => manifest[of][member] = value,
            None => manifest[member] = value,
        }
        let bytes = serde_json::to_vec(&manifest).expect("manifest");
        std::fs::write(&manifest_path, &bytes).expect("another manifest");
        cause(&payload, &sha256_hex(&bytes), &manifest_path)
    };
    for (member, value) in [
        (canary, Value::from(1)),
        ("production_inputs_lock_sha256", Value::from(canary)),
        ("mode", Value::from(canary)),
        ("files", files),
    ] {
        causes.push(cause_with(member, value));
    }
    // Each other member that the launcher compares is refused, with the cause of its group.
    let [.., unread, another_build, _, _] = &causes[..] else {
        panic!("{causes:?}");
    };
    for (members, group) in [
        (
            &["release.version", "release_contract_sha256"][..],
            another_build,
        ),
        (
            &[
                "schema",
                "release.id",
                "package.name",
                "package.version",
                "package.target",
                "launcher",
            ],
            unread,
        ),
    ] {
        for member in members {
            assert_eq!(&cause_with(member, canary.into()), group, "{member}");
        }
    }
    // The build is compared ahead of the product and the package, so a manifest of another build that is of another
    // product as well is told as another build's.
    let of_both = serde_json::json!({"id": canary, "version": canary});
    assert_eq!(&cause_with("release", of_both), another_build);
    let told = causes.join("\n");
    assert!(
        !told.contains(canary) && !told.contains("notices"),
        "{told}"
    );
    let distinct = causes.iter().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(distinct.len(), causes.len(), "{told}");
}

/// A `serve` that got no startup envelope says under its line which command starts a daemon.
#[test]
fn a_serve_with_nothing_on_its_standard_input_names_the_command_to_run() {
    let root = tempfile::tempdir().expect("root");
    let typed = run(root.path(), &["serve"]);
    assert_eq!((typed.code, typed.stdout.as_str()), (1, ""));
    let texts = support::log_time::texts_of(&typed.stderr);
    let lines: Vec<&str> = texts.lines().collect();
    let [failed, hint] = lines[..] else {
        panic!("{}", typed.stderr);
    };
    assert_eq!(failed, "eidnara-host serve: startup envelope is malformed");
    assert!(hint.ends_with(": eidnara-host start"), "{hint}");
}

/// A data home in which a start staged the payload of [`write_bound_payload`] and a stop ended its daemon: the
/// payload's directory, the arguments of that start, and the staged notices file.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn stage_a_bound_payload(
    root: &Path,
    janitor: &mut DaemonJanitor,
) -> (PathBuf, [String; 5], PathBuf) {
    let payload = root.join("payload-source");
    let digest = write_bound_payload(&payload);
    let start = [
        "start",
        "--payload-dir",
        payload.to_str().expect("payload path"),
        "--payload-manifest-digest",
        digest.as_str(),
    ]
    .map(str::to_owned);
    start_and_stop(janitor, &start);
    let store = host_runtime::generation::GenerationStore::open_probe(Some(&janitor.root))
        .expect("generation store")
        .expect("the store exists");
    let host_runtime::generation::CurrentProfile::Current(current) =
        store.read_current().expect("current selector")
    else {
        panic!("the start selected no generation");
    };
    let notices = store
        .root()
        .join(host_runtime::generation::GENERATIONS_DIR_NAME)
        .join(current)
        .join("payload/notices.txt");
    (payload, start, notices)
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn start_and_stop(janitor: &mut DaemonJanitor, start: &[String]) {
    let args: Vec<&str> = start.iter().map(String::as_str).collect();
    let out = run(&janitor.root, &args);
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "start", true, "running", "started");
    let out = run(&janitor.root, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    janitor.active = false;
}

/// A start of the payload that is staged already reads none of the payload's files, so it copies nothing and asks for
/// no free room: staging takes the size of each file ahead of either.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_of_the_staged_payload_copies_nothing() {
    use std::os::unix::fs::MetadataExt as _;
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let mut janitor = DaemonJanitor {
        root: root_path.join("data"),
        active: false,
    };
    let (payload, start, notices) = stage_a_bound_payload(&root_path, &mut janitor);
    let staged = || std::fs::metadata(&notices).expect("staged notices").ino();
    let before = staged();
    std::fs::remove_dir_all(payload.join("payload")).expect("the payload's files go");
    start_and_stop(&mut janitor, &start);
    assert_eq!(staged(), before);
}

/// A staged file that was damaged is put right by a start of its payload, and by no command while a daemon runs from
/// that generation or the projection's record, which can name it, cannot be read.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_stages_a_damaged_payload_anew() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let data = root_path.join("data");
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let (_, start, notices) = stage_a_bound_payload(&root_path, &mut janitor);
    let intact = std::fs::read(&notices).expect("staged notices");
    let damaged = intact.to_ascii_uppercase();
    let args: Vec<&str> = start.iter().map(String::as_str).collect();
    let refused = |command: &str, state: &str| {
        let out = run(&data, &[&[command][..], &args[1..]].concat());
        assert_eq!(out.code, 1, "{} {}", out.stdout, out.stderr);
        let value = out.json();
        assert_result(&value, command, false, state, "native_payload_invalid");
        // The answer of a start has no effects to tell.
        if command == "restart" {
            assert_eq!(effects(&value), (false, false));
        } else {
            assert_eq!(value["effects"], Value::Null);
        }
        assert_eq!(std::fs::read(&notices).expect("staged notices"), damaged);
    };

    let out = run(&data, &args);
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    let daemon = daemon_id(&data);
    std::fs::write(&notices, &damaged).expect("a damaged file of the same size");
    refused("restart", "running");
    assert_eq!(daemon_id(&data), daemon);
    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    janitor.active = false;

    daemon::projection_lifecycle::ProjectionLifecycle::open(&data).expect("control directory");
    let control = data.join(daemon::projection_lifecycle::CONTROL_DIR);
    let control = std::fs::File::open(control).expect("control directory");
    rustix::fs::flock(
        &control,
        rustix::fs::FlockOperation::NonBlockingLockExclusive,
    )
    .expect("the record's lock");
    refused("start", "stopped");
    // Closing the file alone leaves the lock with any copy in a child that another test forked, so it is ended by name.
    rustix::fs::flock(&control, rustix::fs::FlockOperation::Unlock).expect("the lock ends");

    start_and_stop(&mut janitor, &start);
    assert_eq!(std::fs::read(&notices).expect("staged notices"), intact);
}

/// A start takes the generation that its payload gives, and not a whole one that records the same source payload and
/// holds other bytes.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_uses_no_other_generation_of_the_same_source_label() {
    use host_runtime::generation::{CurrentProfile, GenerationStore, SourceSpec, StageMeta};
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let root_path = root.path().canonicalize().expect("canonical root");
    let mut janitor = DaemonJanitor {
        root: root_path.join("data"),
        active: false,
    };
    let (payload, start, _) = stage_a_bound_payload(&root_path, &mut janitor);
    let store = GenerationStore::open(Some(&janitor.root)).expect("generation store");
    let staged = store.read_current().expect("current selector");
    let CurrentProfile::Current(digest) = &staged else {
        panic!("the start selected no generation");
    };
    let manifest = store.validate(digest).expect("the generation").manifest;
    let changed = root_path.join("changed");
    std::fs::write(&changed, b"other notices").expect("other bytes");
    let source = |rel_path: &str, source: PathBuf, executable: bool| SourceSpec {
        rel_path: rel_path.to_owned(),
        source,
        executable,
        expected_size: None,
        expected_sha256: None,
    };
    let launcher = "payload/bin/eidnara-host";
    let other = store
        .stage_and_promote(
            &[
                source(launcher, payload.join(launcher), true),
                source("payload/notices.txt", changed, false),
            ],
            &StageMeta {
                target: manifest.target,
                release_contract_sha256: manifest.release_contract_sha256,
                inputs_lock_sha256: manifest.inputs_lock_sha256,
                source_payload_manifest_sha256: manifest
                    .source_payload_manifest_sha256
                    .expect("the source payload"),
            },
            &std::collections::BTreeSet::new(),
        )
        .expect("the other generation");
    assert_ne!(&other, digest);
    start_and_stop(&mut janitor, &start);
    assert_eq!(store.read_current().expect("current selector"), staged);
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

/// Waits until the daemon published under `data` reports its stores open, the Kernel's among them, so a gateway's
/// seed and Find reach open stores; the context store can report ready while the Kernel store still opens. `root`
/// holds `project`, the directory the readiness route binds; the route's harness label leaves the selection as the
/// start wrote it, since the daemon writes that file at start and at stop alone.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
async fn wait_for_storage(data: &Path, root: &Path) {
    let publication = host_runtime::runtime_dir_path(Some(data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = host_runtime::Client::connect(&publication)
        .await
        .expect("published daemon authenticates");
    std::fs::create_dir_all(root.join("project")).expect("the readiness route's project");
    let route = client
        .open_route(
            host_runtime::RouteTarget {
                module_id: "context".to_owned(),
                kind: host_runtime::TargetKind::ToolProvider,
            },
            support::direct_host::identity(root, "opencode", "readiness"),
        )
        .await
        .expect("context route opens");
    let deadline = tokio::time::Instant::now() + BUDGET;
    let mut status = Value::Null;
    loop {
        let body = serde_json::json!({"kind": "status", "session_id": "readiness"});
        let answer = client
            .request(
                route,
                body.to_string().into_bytes(),
                host_runtime::RequestOptions {
                    timeout: deadline.saturating_duration_since(tokio::time::Instant::now()),
                    ..host_runtime::RequestOptions::default()
                },
            )
            .await;
        status = match answer {
            Ok(response) => serde_json::from_slice(&response.body).expect("status JSON"),
            Err(error) if error.code() == "host.store_unavailable" => status,
            Err(error) => panic!("store readiness request failed: {error}; last status: {status}"),
        };
        if status["store_open"] == true && status["kernel"]["kernel_state"] == "ready" {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the stores did not open; last status: {status}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    client.close_route(route).await.expect("route closes");
    client.close().await.expect("client closes");
}

/// A file's bytes and the identity of the inode that holds them, so a rewrite with equal bytes still differs.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn file_snapshot(path: &Path) -> (Vec<u8>, u64, i64, i64) {
    use std::os::unix::fs::MetadataExt as _;
    let metadata = std::fs::symlink_metadata(path).expect("the file's metadata");
    let bytes = std::fs::read(path).expect("the file's bytes");
    (
        bytes,
        metadata.ino(),
        metadata.mtime(),
        metadata.mtime_nsec(),
    )
}

/// The regular files under `root` whose bytes hold `text`. An entry that is gone by the time it is read holds nothing:
/// a running daemon may remove one of its own.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn files_holding(root: &Path, text: &[u8]) -> Vec<PathBuf> {
    let mut holding = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(path) = pending.pop() {
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            let entries = std::fs::read_dir(&path).into_iter().flatten().flatten();
            pending.extend(entries.map(|entry| entry.path()));
        } else if metadata.is_file()
            && std::fs::read(&path)
                .is_ok_and(|bytes| bytes.windows(text.len()).any(|part| part == text))
        {
            holding.push(path);
        }
    }
    holding
}

/// Every entry under `root` with its size, modification time and mode, and a regular file's SHA-256, in path order.
/// A directory's time moves when an entry is added to it or removed from it, so a file that was written and removed
/// again shows too.
#[cfg(target_os = "linux")]
fn tree_snapshot(root: &Path) -> Vec<(PathBuf, u64, i64, i64, u32, Option<String>)> {
    use std::os::unix::fs::MetadataExt as _;
    let mut entries = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(path) = pending.pop() {
        let metadata = std::fs::symlink_metadata(&path).expect("an entry's metadata");
        if metadata.is_dir() {
            for entry in std::fs::read_dir(&path).expect("a directory's entries") {
                pending.push(entry.expect("a directory's entry").path());
            }
        }
        let digest = metadata
            .is_file()
            .then(|| sha256_hex(&std::fs::read(&path).expect("a file's bytes")));
        entries.push((
            path,
            metadata.len(),
            metadata.mtime(),
            metadata.mtime_nsec(),
            metadata.mode(),
            digest,
        ));
    }
    entries.sort();
    entries
}

/// The connections the daemon has activated since it started, as `host.status` counts them. Every connection the
/// daemon admits and sets up adds one, as a gateway's Bind and the probe of a `start` command do; a client it
/// authenticates and gives no connection adds none, and `status` of a running daemon opens one for its query.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
async fn activated_connections(observer: &host_runtime::Client) -> u64 {
    let status = observer.host_status().await.expect("host.status");
    status.shared_memory["activation"]["completed"]
        .as_u64()
        .expect("host.status counts activated connections")
}

/// ID5 and C8: on a daemon the binary started with no harness, a gateway's connect, Bind, Find and Read leave the
/// active selection file, its bytes and its inode, and the daemon id as they were read before the session, and the
/// daemon still answers `healthy`. The test captures `selection_before` and `id_before` before the test seeder writes
/// one memory, so the comparison covers the seeder and the gateway. ID5's "sends no start request": an observer's connection
/// counts the connections the daemon activated across the session, which is the gateway's own and no other, and a
/// `start` at the running daemon, which answers `already_running` and changes nothing else, raises that count. Once
/// the daemon is stopped, a gateway under the same data root, where the staged payload a start
/// would launch still stands and the self-exec gate is open, answers Bind `daemon_unreachable`, starts nothing and
/// leaves every entry under the data root as it was (I3).
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_gateway_leaves_a_running_daemon_as_it_was_and_starts_none_once_it_stops() {
    use support::gateway_process::{
        GatewayProcess, bind, find, gateway_command, handle_of, put, read,
    };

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
    wait_for_storage(&data, root.path()).await;

    let selection = selection_path(&data);
    let selection_before = file_snapshot(&selection);
    let id_before = daemon_id(&data);

    let (workspace, summary) = ("ws-preserved", "the ledger sits under the north window");
    std::fs::write(data.join("eidnara").join("portable-seeding.marker"), b"")
        .expect("the seeding marker is written");
    let seeded = seed_with(&data, &put(workspace, "ledger", summary));
    assert_eq!(seeded.code, 0, "seeding failed: {}", seeded.stderr);
    let written = seeded.json();
    let key = written["object_id"]
        .as_str()
        .expect("an object id")
        .to_owned();
    let revision = written["revision"].as_u64().expect("a revision");

    let publication = host_runtime::runtime_dir_path(Some(&data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let observer = host_runtime::Client::connect(&publication)
        .await
        .expect("the observer connects");
    let activated_before = activated_connections(&observer).await;

    let mut session = GatewayProcess::start(&data, &[]);
    let handle = handle_of(&session.exchange(&bind("b-1", workspace)), "b-1");
    assert_eq!(
        session.exchange(&find("f-1", &handle, "ledger window")),
        serde_json::json!({"request_id": "f-1", "results": [{"source": "memory", "key": key,
            "revision": revision, "label": "inferred"}], "sources": [{"source": "memory",
            "outcome": "complete", "freshness": "current"}]})
    );
    let content = session.exchange(&read("r-1", &handle, &key, revision));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], summary);
    let (status, left, stderr) = session.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()), "{stderr}");
    assert_eq!(
        activated_connections(&observer).await,
        activated_before + 1,
        "the daemon activated more than the gateway's one connection: a start request's probe connects too"
    );

    assert_eq!(
        file_snapshot(&selection),
        selection_before,
        "a gateway session changed the active selection"
    );
    assert_eq!(
        daemon_id(&data),
        id_before,
        "a gateway session replaced the daemon"
    );
    assert_result(
        &run(&data, &["status"]).json(),
        "status",
        true,
        "running",
        "healthy",
    );

    // The control of the count above: a start request at the running daemon changes nothing and is counted.
    let activated_before = activated_connections(&observer).await;
    let out = run(&data, &["start"]);
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "start", true, "running", "already_running");
    // The daemon answers the start's probe before it records the activation, so the count is read until it rises.
    let deadline = Instant::now() + BUDGET;
    let mut activated = activated_connections(&observer).await;
    while activated <= activated_before {
        assert!(
            Instant::now() < deadline,
            "a start request at a running daemon activated no connection: the count stayed {activated}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
        activated = activated_connections(&observer).await;
    }
    assert_eq!(file_snapshot(&selection), selection_before);
    observer.close().await.expect("the observer closes");

    // `stop` can answer while the daemon's process still appends to its log, so the snapshot waits for its end.
    end_and_wait(&data, |_| {
        let out = run(&data, &["stop"]);
        assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
        assert_result(&out.json(), "stop", true, "stopped", "stopped");
    });

    // The janitor stays on: a gateway that started the staged payload would leave a daemon running.
    let tree_before = tree_snapshot(&data);
    let mut command = gateway_command(&data, &[]);
    command
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
    let mut idle = GatewayProcess::spawn(command);
    assert_eq!(
        idle.exchange(&bind("b-2", workspace)),
        serde_json::json!({"request_id": "b-2", "refusal": "daemon_unreachable"})
    );
    let (status, left, stderr) = idle.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()), "{stderr}");
    assert_eq!(
        tree_snapshot(&data),
        tree_before,
        "a gateway with no daemon to reach changed an entry under the data root"
    );
    let out = run(&data, &["status"]);
    assert_eq!(out.code, 1);
    assert_result(&out.json(), "status", false, "stopped", "not_running");

    // A plain start from here launches the staged generation, so the gateway had a start within its reach; a daemon
    // the gateway had started would make this answer `already_running`.
    let out = run(&data, &["start"]);
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "start", true, "running", "started");
    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    janitor.active = false;
}

/// The entries of the context store's directory under `data` that are no member of the store's database family, no
/// lease sidecar and not the kernel store's directory, with the bytes each holds.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn beside_the_context_store(data: &Path) -> Vec<(String, u64)> {
    let directory = data.join("eidnara").join("context");
    let mut found = Vec::new();
    let entries = std::fs::read_dir(&directory).expect("the context store's directory");
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("store.db") || name.ends_with(".lease") || name == "kernel" {
            continue;
        }
        let bytes = std::fs::read_dir(entry.path()).map_or_else(
            |_| entry.metadata().map_or(0, |metadata| metadata.len()),
            |inner| {
                inner
                    .flatten()
                    .filter_map(|file| file.metadata().ok())
                    .map(|metadata| metadata.len())
                    .sum()
            },
        );
        found.push((name, bytes));
    }
    found.sort();
    found
}

/// The process id the lifecycle record under `data` names, where the record stands and reads.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn recorded_daemon(data: &Path) -> Option<i32> {
    let record = data
        .join("eidnara/run")
        .join(host_runtime::LIFECYCLE_RECORD_NAME);
    let record: Value = serde_json::from_slice(&std::fs::read(record).ok()?).ok()?;
    i32::try_from(record["pid"].as_u64()?)
        .ok()
        .filter(|pid| *pid > 1)
}

/// Ends the process `pid` by SIGKILL and waits until it is gone, or a zombie with no thread but its first. The first
/// thread reads as a zombie while others still exit, and those hold the lifecycle locks that `status` reads.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn kill_and_wait(pid: i32) {
    // SAFETY: `kill` has no memory effects; `pid` names the daemon the test started under its own data root.
    unsafe { libc::kill(pid, libc::SIGKILL) };
    let process = format!("/proc/{pid}/stat");
    let threads =
        || std::fs::read_dir(format!("/proc/{pid}/task")).map_or(usize::MAX, Iterator::count);
    let deadline = Instant::now() + BUDGET;
    while let Ok(stat) = std::fs::read_to_string(&process)
        && (!stat.rsplit(") ").next().unwrap_or("").starts_with('Z') || threads() > 1)
    {
        assert!(Instant::now() < deadline, "{process} still runs: {stat}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The answer to the first Find of a daemon that has just started, which builds the scanner's rules for the first text
/// that it serves. A host at its load can hold the daemon for the five seconds that a Find waits at the most. The
/// answer names the gap `deadline` then, or is `unavailable` with no page read, and the Find is asked again under an id
/// of its own. Each other answer is returned with the id of its try, for the caller to judge.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn first_find(
    session: &mut support::gateway_process::GatewayProcess,
    request_id: &str,
    handle: &str,
    query: &str,
) -> (String, Value) {
    let mut late = Vec::new();
    while late.len() < 3 {
        let request_id = format!("{request_id}-{}", late.len() + 1);
        let asked = Instant::now();
        let answer = session.exchange(&support::gateway_process::find(&request_id, handle, query));
        let took = asked.elapsed();
        let source = &answer["sources"][0];
        let is_late = source["gap"] == "deadline"
            || (source["outcome"] == "unavailable" && took >= Duration::from_secs(5));
        if !is_late {
            eprintln!("a Find was answered after {took:?}: {answer}");
            return (request_id, answer);
        }
        late.push((took, answer));
    }
    panic!("each Find took as long as its deadline: {late:?}");
}

/// An outside seat's probe (h94, attack, hardening): the daemon's process ended by SIGKILL twice in a row with a
/// gateway bound, the second time while the new daemon inspects its context store.
///
/// A daemon that is killed leaves its context store's write-ahead log, and the next daemon inspects the store on a
/// private copy beside it before it opens it. Every answer of the lifecycle holds behind both kills: `status` reads
/// `stopped`, the waiting gateway answers `unavailable` and exits, a new `start` is `started`, a new gateway finds
/// and reads the memory, and `stop` is `stopped`. The store's directory holds no more than it did ahead of the kills:
/// the start behind them removes the copy that the second daemon made. Where no start did, each such end added one
/// whole copy of the store.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_daemon_killed_inside_its_stores_inspection_leaves_no_copy_of_the_store_behind_a_later_start()
 {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use support::gateway_process::{GatewayProcess, bind, find, handle_of, put, read};

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let out = run(
        &data,
        &[
            "start",
            "--payload-dir",
            payload.to_str().expect("payload path"),
        ],
    );
    janitor.active = true;
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    wait_for_storage(&data, root.path()).await;

    let (workspace, summary) = ("ws-killed", "the lantern rests under the stair");
    std::fs::write(data.join("eidnara").join("portable-seeding.marker"), b"")
        .expect("the seeding marker is written");
    let seeded = seed_with(&data, &put(workspace, "lantern", summary));
    assert_eq!(seeded.code, 0, "seeding failed: {}", seeded.stderr);
    let written = seeded.json();
    let key = written["object_id"]
        .as_str()
        .expect("an object id")
        .to_owned();
    let revision = written["revision"].as_u64().expect("a revision");
    let found = |request_id: &str| {
        serde_json::json!({"request_id": request_id, "results": [{"source": "memory", "key": key,
            "revision": revision, "label": "inferred"}], "sources": [{"source": "memory",
            "outcome": "complete", "freshness": "current"}]})
    };

    let mut waiting = GatewayProcess::start(&data, &[]);
    let handle = handle_of(&waiting.exchange(&bind("b-1", workspace)), "b-1");
    assert_eq!(
        waiting.exchange(&find("f-1", &handle, "lantern stair")),
        found("f-1")
    );
    assert_eq!(
        beside_the_context_store(&data),
        [],
        "beside the store of a first start"
    );

    // The first kill: the daemon ends with its stores open, and the bound gateway waits.
    kill_and_wait(recorded_daemon(&data).expect("the running daemon's record"));
    let out = run(&data, &["status"]);
    assert_result(&out.json(), "status", false, "stopped", "not_running");
    assert_eq!(
        waiting.exchange(&find("f-2", &handle, "lantern stair")),
        serde_json::json!({"request_id": "f-2", "results": [],
            "sources": [{"source": "memory", "outcome": "unavailable"}]})
    );
    waiting.wait_for_exit("the gateway of a killed daemon never exited");

    // The second kill: a watcher ends the next daemon once its copy of the store stands beside the store. A daemon
    // whose inspection ended before the watcher saw it is killed with its stores open, which leaves the log for
    // the next attempt's inspection.
    let mut caught = None;
    for attempt in 0..40 {
        let seen = Arc::new(AtomicBool::new(false));
        let watcher = {
            let (data, seen) = (data.clone(), Arc::clone(&seen));
            let deadline = Instant::now() + Duration::from_secs(20);
            std::thread::spawn(move || {
                while Instant::now() < deadline && !seen.load(Ordering::Relaxed) {
                    if !beside_the_context_store(&data).is_empty()
                        && let Some(pid) = recorded_daemon(&data)
                    {
                        kill_and_wait(pid);
                        return Some(pid);
                    }
                    std::thread::sleep(Duration::from_micros(100));
                }
                None
            })
        };
        run(&data, &["start"]);
        // The inspection starts behind the publication; a daemon that outlives two seconds has finished it.
        let deadline = Instant::now() + Duration::from_secs(2);
        while !watcher.is_finished() && Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        seen.store(true, Ordering::Relaxed);
        let killed = watcher.join().expect("the watcher ends");
        let killed = killed.or_else(|| recorded_daemon(&data).inspect(|pid| kill_and_wait(*pid)));
        if killed.is_some() && !beside_the_context_store(&data).is_empty() {
            caught = Some(attempt);
            break;
        }
    }
    let attempt = caught.expect("no daemon was ended inside its store's inspection in 40 starts");
    let copy = beside_the_context_store(&data);
    assert_eq!(
        copy.len(),
        1,
        "the killed daemon's copy, at attempt {attempt}: {copy:?}"
    );

    // Every answer of the lifecycle holds behind the two kills.
    let out = run(&data, &["status"]);
    assert_result(&out.json(), "status", false, "stopped", "not_running");
    let out = run(&data, &["start"]);
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "start", true, "running", "started");
    wait_for_storage(&data, root.path()).await;
    let mut session = GatewayProcess::start(&data, &[]);
    let handle = handle_of(&session.exchange(&bind("b-2", workspace)), "b-2");
    let (request_id, answer) = first_find(&mut session, "f-3", &handle, "lantern stair");
    assert_eq!(answer, found(&request_id));
    let content = session.exchange(&read("r-1", &handle, &key, revision));
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], summary);
    let (status, left, stderr) = session.finish();
    assert_eq!((status, left), (0, Vec::<String>::new()), "{stderr}");
    let out = run(&data, &["stop"]);
    assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
    assert_result(&out.json(), "stop", true, "stopped", "stopped");
    janitor.active = false;

    assert_eq!(
        beside_the_context_store(&data),
        [],
        "behind a clean start and stop the context store's directory still holds the killed daemon's copy of the \
         store, as (name, bytes)"
    );
}

/// Ends the daemon under `data` by `end`, which is given its process id, and waits until that process is gone or is a
/// zombie, the state behind the last `) ` of its stat line, so that no write of it follows the return.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn end_and_wait(data: &Path, end: impl FnOnce(&str)) {
    let publication = host_runtime::runtime_dir_path(Some(data))
        .expect("runtime dir")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let published = host_runtime::read_connection_file(&publication).expect("connection file");
    let process = format!("/proc/{}/stat", published.pid);
    end(&published.pid.to_string());
    let deadline = Instant::now() + BUDGET;
    while let Ok(stat) = std::fs::read_to_string(&process)
        && !stat.rsplit(") ").next().unwrap_or("").starts_with('Z')
    {
        assert!(Instant::now() < deadline, "{process} still runs: {stat}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A daemon answers over the commits its kernel store acknowledged, or `unavailable`. Behind `stop` every one stands
/// in `kernel.sqlite` and no log is left to lose, so the next start answers each record as before. Behind a kill they
/// stand in the log, and with the log removed a Find and a Read answer `unavailable`, where SQLite reads the older
/// store with no error; the daemon's log names the store's file and the record that refused it, and no text of a
/// memory or a workspace, and `status` fails with the Kernel store's reason. With that record removed the next start
/// serves the store as it stands, which is the way back
/// that the line names. The fault was found by the outside seat `outside-attack-hardening` (h81) of the portable memory
/// interface campaign.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_daemon_started_behind_a_lost_kernel_log_answers_unavailable_and_behind_stop_as_before() {
    use support::gateway_process::{GatewayProcess, bind, find, handle_of, put, read, text};

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let start = |args: &[&str]| {
        let out = run(&data, &[&["start"], args].concat());
        assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
        assert_result(&out.json(), "start", true, "running", "started");
    };
    let stop = |_: &str| {
        let out = run(&data, &["stop"]);
        assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
        assert_result(&out.json(), "stop", true, "stopped", "stopped");
    };
    start(&["--payload-dir", payload.to_str().expect("path")]);
    wait_for_storage(&data, root.path()).await;

    let kernel = data.join("eidnara/context/kernel");
    let (store, log) = (
        kernel.join("kernel.sqlite"),
        kernel.join("kernel.sqlite-wal"),
    );
    let record = kernel.join("acknowledged-commits");
    let workspace = "ws-lost-log";
    std::fs::write(data.join("eidnara").join("portable-seeding.marker"), b"")
        .expect("the seeding marker is written");
    let seed = |write: &str| {
        let seeded = seed_with(&data, write);
        assert_eq!(seeded.code, 0, "seeding failed: {}", seeded.stderr);
        seeded.json()
    };
    let correct = |predecessor: &Value, summary: &str| {
        let write =
            serde_json::json!({"correct": {"predecessor": predecessor, "memory": text(summary)}});
        seed(&serde_json::json!({"workspace": workspace, "write": write}).to_string())
    };
    let first = seed(&put(
        workspace,
        "ledger",
        "the ledger sits under the north window",
    ));
    let key = first["object_id"].as_str().expect("an id").to_owned();
    let second = correct(&first, "the ledger sits under the south window");
    // One session's answers to a Find and to a Read of the second revision.
    let answers = || {
        let mut session = GatewayProcess::start(&data, &[]);
        let handle = handle_of(&session.exchange(&bind("b-1", workspace)), "b-1");
        let found = session.exchange(&find("f-1", &handle, "ledger window"));
        let content = session.exchange(&read("r-1", &handle, &key, 2));
        let (status, left, stderr) = session.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()), "{stderr}");
        (found, content)
    };
    let before = answers();
    assert_eq!(before.0["results"][0]["revision"], 2, "{before:?}");
    assert_eq!(before.1["outcome"], "content", "{before:?}");

    end_and_wait(&data, stop);
    assert!(!log.exists(), "stop left a log beside the store");
    start(&[]);
    wait_for_storage(&data, root.path()).await;
    assert_eq!(answers(), before, "behind stop");

    correct(&second, "the ledger sits under the west window");
    end_and_wait(&data, |pid| {
        let killed = Command::new("kill").args(["-KILL", pid]).status();
        assert!(killed.expect("kill runs").success());
    });
    std::fs::remove_file(&log).expect("the killed daemon's log is removed");
    start(&[]);
    // The check, its reason and the log's words are held as the contract gives them to an operator.
    let (check, reason, words) = (
        "readiness.kernel",
        "kernel_unavailable",
        "kernel store open failed",
    );
    assert_deployment_says(&[
        format!("`status` shows the failing check `{check}`, whose reason is `{reason}`"),
        format!("the daemon's log has a line that holds the words `{words}`"),
    ]);
    let line = wait_for_log_line(&data, &format!("{words} after "));
    for path in [&store, &record] {
        assert!(line.contains(path.to_str().expect("path")), "{line}");
    }
    for text in [workspace, key.as_str(), "window"] {
        assert!(!line.contains(text), "{line}");
    }
    let (found, content) = answers();
    let unavailable = serde_json::json!([{"source": "memory", "outcome": "unavailable"}]);
    assert_eq!(
        (&found["results"], &found["sources"]),
        (&serde_json::json!([]), &unavailable)
    );
    assert_eq!(
        content,
        serde_json::json!({"request_id": "r-1", "outcome": "unavailable"})
    );
    assert_status_fails(&data, check, reason);

    end_and_wait(&data, stop);
    std::fs::remove_file(&record).expect("the record is removed");
    start(&[]);
    wait_for_storage(&data, root.path()).await;
    assert_eq!(answers(), before, "the store as the stop left it");
    end_and_wait(&data, stop);
    janitor.active = false;
}

/// `serve` ends at a temporary directory of SQLite's that it cannot secure. Its envelope names a harness that `serve`
/// refuses further on, so a `serve` that passed over the directory would end with that refusal's words. The data root's
/// name holds a line feed and an escape character, which stand escaped in the line that names the directory, so the
/// line stays one.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn serve_ends_at_a_temporary_directory_of_sqlites_that_it_cannot_secure() {
    use host_runtime::generation::{CurrentProfile, GenerationStore};
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("da\n\u{1b}ta");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: false,
    };
    let start = [
        "start",
        "--payload-dir",
        payload.to_str().expect("payload path"),
    ]
    .map(str::to_owned);
    start_and_stop(&mut janitor, &start);
    let store = GenerationStore::open_probe(Some(&data)).expect("store");
    let Ok(CurrentProfile::Current(digest)) = store.expect("a staged generation").read_current()
    else {
        panic!("the start selected no generation");
    };
    let directory = data.join("eidnara").join("sqlite-tmp");
    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o777))
        .expect("a directory others can write");
    let envelope = serde_json::json!({
        "schema": 3,
        "data_dir": data,
        "payload_manifest_digest": digest,
        "pi": {"state": "ready", "manifest_sha256": "a".repeat(64)},
    });
    let served = run_with_envelope(&data, &["serve"], Some(&envelope));
    assert_eq!(served.code, 1, "{}", served.stderr);
    assert_eq!(
        support::log_time::texts_of(&served.stderr),
        format!(
            "eidnara-host serve: SQLite temporary directory could not be secured: refusing insecure \
             runtime directory was writable by other principals at {}: wrong type, owner, mode, or link count\n\
             eidnara-host serve: SQLite temporary directory is unavailable\n",
            (directory.display().to_string())
                .replace('\n', "\\n")
                .replace('\u{1b}', "\\u{1b}")
        )
    );
    let mode = std::fs::symlink_metadata(&directory)
        .expect("the directory stands")
        .permissions()
        .mode();
    assert_eq!(mode & 0o7777, 0o777);
}

/// A daemon started from a shell with a low soft limit on open files raises it to what sixteen connections need. Where
/// the hard limit is lower than that it takes all of it, says the present and the needed number once in its log, and
/// says them in `host.status`, where doctor reads them.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_start_raises_a_low_limit_on_open_files_and_says_where_it_may_not() {
    require_debug_build();
    let needed = host_runtime::OpenFiles::read(&host_runtime::HostLimits::default()).needed;
    for (hard, stands) in [(needed + 100, needed), (needed - 100, needed - 100)] {
        let root = tempfile::tempdir().expect("root");
        let data = root.path().join("data");
        let payload = root.path().join("payload");
        write_payload(&payload);
        let mut janitor = DaemonJanitor {
            root: data.clone(),
            active: false,
        };
        let shell = format!("ulimit -n {hard} && ulimit -Sn 256 && exec \"$0\" \"$@\"");
        let out = Command::new("/bin/sh")
            .args(["-c", &shell, BIN, "start", "--payload-dir"])
            .arg(&payload)
            .env_clear()
            .env("XDG_DATA_HOME", &data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", PHASE_CAP_MS)
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null())
            .output()
            .expect("the shell starts the daemon");
        janitor.active = true;
        assert!(out.status.success(), "{out:?}");

        let publication = host_runtime::runtime_dir_path(Some(&data))
            .expect("runtime dir")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let pid = host_runtime::read_connection_file(&publication)
            .expect("the publication")
            .pid;
        let limits = std::fs::read_to_string(format!("/proc/{pid}/limits")).expect("its limits");
        let files = limits
            .lines()
            .find_map(|line| line.strip_prefix("Max open files"))
            .expect("the limit on open files");
        let numbers: Vec<u64> = files
            .split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect();
        assert_eq!(numbers, [stands, hard], "the soft and the hard limit");

        let client = host_runtime::Client::connect(&publication)
            .await
            .expect("the daemon authenticates");
        let status = client.host_status().await.expect("host status");
        client.close().await.expect("client closes");
        let log = std::fs::read_to_string(coordination_dir(&data).join("eidnara.log"))
            .expect("daemon log");
        let line = format!("may open {stands} files at once and needs {needed} ");
        if stands < needed {
            assert_eq!(
                status.shared_memory["open_files"],
                serde_json::json!({"limit": stands, "needed": needed})
            );
            assert_eq!(log.matches(&line).count(), 1, "{log}");
        } else {
            assert_eq!(status.shared_memory["open_files"], Value::Null);
            assert!(!log.contains("files at once"), "{log}");
        }
        let out = run(&data, &["stop"]);
        assert_eq!(out.code, 0, "stop failed: {} {}", out.stdout, out.stderr);
        janitor.active = false;
    }
}

/// The memory store's baseline before #1242, byte for byte: the one `crates/memory-store/baseline.sql` of the
/// default branch held up to `aa24ff383` (24 November 2026), and so the baseline of a store that build wrote.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
const BASELINE_OF_AN_EARLIER_BUILD: &str =
    include_str!("../../memory-store/tests/fixtures/prior_baseline.sql");

/// A data root whose `eidnara/context/store.db` a build of another baseline wrote: the open refuses the store, the
/// daemon runs on with no store and answers a Find `unavailable`, and the store holds its bytes behind the daemon's
/// end. An operator sees it where the portable contract says: in the failing check `readiness.storage` of `status`,
/// whose reason is `storage_unavailable`, and in the log's line, which names the store's file.
///
/// Fails a `status` that asks the running daemon for the artifact store's latch alone, and one whose query got no
/// reply, which warns of that instead.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn status_does_not_answer_healthy_for_a_daemon_that_refused_a_store_another_build_wrote() {
    use support::gateway_process::{GatewayProcess, bind, find, handle_of};

    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let payload_arg = payload.to_str().expect("payload path");

    // The store as the earlier build left it at a clean stop: its main file alone.
    let descriptor = daemon::managed_store_descriptor(&data).expect("the store's descriptor");
    drop(
        storage::open_sqlite(&descriptor, BASELINE_OF_AN_EARLIER_BUILD)
            .expect("the earlier build's store is laid down"),
    );
    let store = data.join("eidnara/context/store.db");
    let family = || {
        ["", "-wal", "-shm", "-journal"].map(|suffix| {
            match std::fs::read(format!("{}{suffix}", store.display())) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => panic!("store.db{suffix}: {error}"),
            }
        })
    };
    let before = family();
    assert_eq!(
        before.each_ref().map(Option::is_some),
        [true, false, false, false]
    );

    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let out = run(&data, &["start", "--payload-dir", payload_arg]);
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);

    // The refusal stands in the log. The log's words, the check and its reason are held as the contract gives them to
    // an operator.
    let (check, reason, words) = (
        "readiness.storage",
        "storage_unavailable",
        "store open failed",
    );
    assert_deployment_says(&[
        format!(
            "the failing check `{check}` of the host's `status` command, whose reason is `{reason}`"
        ),
        format!("a line of the daemon's log that holds the words `{words}`"),
    ]);
    let refusal = wait_for_log_line(&data, words);
    assert!(
        refusal.contains("database does not match the baseline")
            && refusal.contains(store.to_str().expect("the store's path")),
        "the refusal is the baseline's and names the store: {refusal}"
    );

    // What a caller meets: a Bind is bound, and its Find answers that the memory could not be searched.
    let mut gateway = GatewayProcess::start(&data, &[]);
    let handle = handle_of(&gateway.exchange(&bind("b-1", "ws-h101")), "b-1");
    let found = gateway.exchange(&find("f-1", &handle, "anything"));
    assert_eq!(
        found["sources"],
        serde_json::json!([{"source": "memory", "outcome": "unavailable"}]),
        "{found}"
    );
    let (code, _, stderr) = gateway.finish();
    assert_eq!(code, 0, "{stderr}");

    assert_status_fails(&data, check, reason);
    let stopped = run(&data, &["stop"]);
    janitor.active = stopped.code != 0;
    assert_eq!(stopped.code, 0, "{} {}", stopped.stdout, stopped.stderr);
    assert!(family() == before, "the refused store's files changed");
}

/// A data root whose `eidnara/context/store.db` the engine reads as malformed: the open refuses the store at its first
/// attempt, as the log's first line of it says, and the `status` behind it fails on `readiness.storage` with
/// `storage_unavailable`. A daemon that tries such a store again writes the attempt's line, which has other first words.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn status_fails_for_a_daemon_that_refused_a_malformed_store() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let descriptor = daemon::managed_store_descriptor(&data).expect("the store's descriptor");
    drop(memory_store::MemoryStore::open(&descriptor).expect("a store"));
    let store = data.join("eidnara/context/store.db");
    let mut bytes = std::fs::read(&store).expect("the store's file");
    // The first page's tree, behind the file's header of 100 bytes.
    bytes[100..200].fill(0xff);
    std::fs::write(&store, bytes).expect("the damaged store");

    let mut janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let payload_arg = payload.to_str().expect("payload path");
    let out = run(&data, &["start", "--payload-dir", payload_arg]);
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    let line = wait_for_log_line(&data, "daemon: store open ");
    assert!(
        line.contains("daemon: store open failed: ")
            && line.contains("database disk image is malformed")
            && line.contains(store.to_str().expect("the store's path")),
        "{line}"
    );
    assert_status_fails(&data, "readiness.storage", "storage_unavailable");
    let stopped = run(&data, &["stop"]);
    janitor.active = stopped.code != 0;
    assert_eq!(stopped.code, 0, "{} {}", stopped.stdout, stopped.stderr);
}

/// Runs the host binary under `root` as [`run`] does, with its standard error on `/dev/full`, which refuses every
/// write with ENOSPC as a file on a full disk does. The exit code is `-1` where a signal ended the process.
#[cfg(target_os = "linux")]
fn run_with_refused_standard_error(root: &Path, args: &[&str]) -> CliOutput {
    let refusing = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .expect("/dev/full opens for writing");
    let output = host_command(root, args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(refusing)
        .output()
        .expect("eidnara-host runs");
    CliOutput {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        stderr: "standard error stood on /dev/full".to_owned(),
    }
}

/// An outside seat's probe (h94, attack, hardening): a usage error exits 2 where standard error refuses its text.
/// A command that writes the text with `eprintln!` panics on the refused write, and the panic's exit is 101.
#[cfg(target_os = "linux")]
#[test]
fn a_usage_error_exits_2_where_standard_error_refuses_its_text() {
    let root = tempfile::tempdir().expect("root");
    let out = run_with_refused_standard_error(root.path(), &["bogus"]);
    assert_eq!(
        (out.code, out.stdout.as_str()),
        (2, ""),
        "a usage error on a refused standard error"
    );
}

/// The same where standard error is a pipe whose reader has gone, the other refusal that takes a command's line: the
/// write fails there with `EPIPE`, where `/dev/full` fails it with `ENOSPC`. A command that drops a full device's
/// refusal alone and panics on any other exits 101 here.
#[cfg(target_os = "linux")]
#[test]
fn a_usage_error_exits_2_where_standard_error_has_lost_its_reader() {
    let root = tempfile::tempdir().expect("root");
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let out = host_command(root.path(), &["bogus"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(writer)
        .output()
        .expect("eidnara-host runs");
    assert_eq!(
        (out.status.code(), &*String::from_utf8_lossy(&out.stdout)),
        (Some(2), ""),
        "a usage error on a standard error with no reader"
    );
}

/// An outside seat's probe (h94, attack, hardening): a `start` whose spawn fails answers its result line and
/// exits 1 where standard error refuses the line that names the cause, as it does where standard error takes it
/// (`spawn_failures_name_their_cause_on_stderr`). A command that writes the cause with `eprintln!`, ahead of the
/// result, ends with exit 101 and no result on a full disk under the file that holds standard error.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_start_whose_spawn_fails_answers_its_result_where_standard_error_refuses_the_cause() {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let _janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let coordination = data.join(".eidnara-coordination");
    std::fs::create_dir_all(coordination.join("eidnara.log")).expect("log path as a directory");
    std::fs::set_permissions(&coordination, std::fs::Permissions::from_mode(0o700))
        .expect("coordination mode");

    let failed = run_with_refused_standard_error(
        &data,
        &[
            "start",
            "--payload-dir",
            payload.to_str().expect("payload path"),
        ],
    );
    assert_eq!(
        failed.code, 1,
        "the exit of a start whose spawn failed; its standard output: {:?}",
        failed.stdout
    );
    assert_result(&failed.json(), "start", false, "stopped", "internal_error");
    assert_eq!(run(&data, &["probe"]).json()["state"], "stopped");
}

/// An outside seat's probe (h94, attack, hardening): a `restart` that has stopped the running daemon and whose
/// successor does not spawn answers its result, with the stop it committed, where standard error refuses the line
/// that names the cause. One that ends with exit 101 and no result leaves its caller untold that the daemon it
/// asked to restart is stopped.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_restart_whose_successor_does_not_spawn_answers_its_committed_stop_where_standard_error_refuses_the_cause()
 {
    require_debug_build();
    let root = tempfile::tempdir().expect("root");
    let data = root.path().join("data");
    let payload = root.path().join("payload");
    write_payload(&payload);
    let _janitor = DaemonJanitor {
        root: data.clone(),
        active: true,
    };
    let out = run(
        &data,
        &[
            "start",
            "--payload-dir",
            payload.to_str().expect("payload path"),
        ],
    );
    assert_eq!(out.code, 0, "start failed: {} {}", out.stdout, out.stderr);
    let running = recorded_daemon(&data).expect("the running daemon's record");

    // The running daemon keeps its open log under another name, and no successor can open a directory as its log.
    let log = coordination_dir(&data).join("eidnara.log");
    std::fs::rename(&log, log.with_extension("kept")).expect("the log is renamed");
    std::fs::create_dir(&log).expect("a directory stands at the log's path");

    let failed = run_with_refused_standard_error(&data, &["restart"]);
    assert_eq!(
        failed.code, 1,
        "the exit of a restart whose successor did not spawn; its standard output: {:?}",
        failed.stdout
    );
    let result = failed.json();
    assert_result(&result, "restart", false, "stopped", "internal_error");
    assert_eq!(
        result["effects"],
        serde_json::json!({"stop_committed": true, "start_committed": false})
    );

    // The effects are what the processes show: the daemon that ran has ended, and none runs in its place.
    let process = format!("/proc/{running}/stat");
    let deadline = Instant::now() + BUDGET;
    while let Ok(stat) = std::fs::read_to_string(&process)
        && !stat.rsplit(") ").next().unwrap_or("").starts_with('Z')
    {
        assert!(Instant::now() < deadline, "{process} still runs: {stat}");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_result(
        &run(&data, &["status"]).json(),
        "status",
        false,
        "stopped",
        "not_running",
    );
}

/// An outside seat's probe (h121, attack, faults): a caller that gave a command up, a wrapper past its own wait or a
/// pipeline whose reader has ended, has closed the command's standard output. The answer is lost either way, and what
/// the caller still reads is the exit, which is the answer's own: 1 for `status` and `probe` under a data root with no
/// daemon and 0 for `stop`. An answer printed with `println!` ends each with 101 and a panic text on standard error.
/// On a full device each exits 1 and says so on standard error: a `stop` that exits 0 there passes an empty file off as
/// its answer, and one that says nothing leaves its caller to guess.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn a_command_whose_output_has_no_reader_exits_as_one_whose_output_is_read() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let root = scratch.path().join("data");
    std::fs::create_dir(&root).expect("the data root");
    for (name, code) in [("status", 1), ("probe", 1), ("stop", 0)] {
        let read = run(&root, &[name]);
        assert_eq!(read.code, code, "`{name}` with its output read");
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        let full = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .expect("/dev/full opens for writing");
        for (output, code, said, place) in [
            (Stdio::from(writer), code, "", "with no reader"),
            (Stdio::from(full), 1, NOT_PRINTED, "on a full device"),
        ] {
            let out = host_command(&root, &[name])
                .stdin(Stdio::null())
                .stdout(output)
                .output()
                .expect("eidnara-host runs");
            assert_eq!(
                (out.status.code(), &*String::from_utf8_lossy(&out.stderr)),
                (Some(code), said),
                "`{name}` {place}"
            );
        }
    }
    let (reader, writer) = std::io::pipe().expect("a pipe");
    drop(reader);
    let full = std::fs::OpenOptions::new().write(true).open("/dev/full");
    let full = full.expect("/dev/full opens for writing");
    for (output, code, line) in [
        (Stdio::from(writer), 0, ""),
        (Stdio::from(full), 1, NOT_PRINTED),
    ] {
        let mut version = host_command(&root, &["--version"]);
        let out = version.stdout(output).output().expect("eidnara-host runs");
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!((out.status.code(), &*said), (Some(code), line), "--version");
    }
}
