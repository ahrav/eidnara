//! The shipped daemon behind the states a power cut may leave of its data root.
//!
//! The crate `power-cut` records one run of a child role under `strace`, rebuilds the states a cut may leave behind
//! each file operation of the role and of the processes it starts (`kill`, `bytes`, `names`, `dir`, `unsynced`), and
//! runs a second child role on each.
//!
//! The run here is `eidnara-host start` on a fresh data root, one memory put through the test seeder, and
//! `eidnara-host stop`; then the same again on the data root it left. Behind each state the check role starts the
//! daemon and answers what it fails to do: start, bind a gateway, serve to a Read each memory whose put the run
//! had been answered before the cut, and take a put.
//!
//! The data root is the directory that holds the harness's root, which stands before the run as a user's data
//! home does, so no state loses the data root itself.
//!
//! The record is long, so the states here are those behind every [`EVERY`]-th operation. For all of them:
//!
//! ```text
//! EIDNARA_TEST_POWER_CUT_EVERY=1 cargo test --locked -p daemon --test host_power_cut_states
//! ```

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use serde_json::{Value, json};
use support::gateway_process::{
    GatewayProcess, TEST_SEEDER_BIN, bind, read, seeding_command, test_seeder,
};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-power-cut";
const RUN_ROLE: &str = "a_daemon_takes_memories_and_ends";
const CHECK_ROLE: &str = "a_daemon_starts_behind_a_cut";
const MEMORIES: [(&str, &str); 2] = [
    ("lantern", "the lantern rests under the third stair"),
    ("anchor", "the anchor hangs behind the green door"),
];

/// The states are those behind every `EVERY`-th operation. A working value: with it the test ends inside its bound in
/// `.config/nextest.toml` on 4 CPUs, by runs from before the test seeder's build stood inside that bound.
const EVERY: usize = 47;

/// How long a role repeats a request that a daemon answers while it opens its stores.
const STORES: Duration = Duration::from_secs(15);

fn data_root() -> PathBuf {
    let root = power_cut::root();
    root.parent()
        .expect("the harness's directory")
        .to_path_buf()
}

/// A development payload outside the data root, removed when the value drops.
struct Payload(tempfile::TempDir);

impl Payload {
    fn new() -> Self {
        let payload = tempfile::tempdir().expect("the payload's directory");
        let directory = payload.path();
        std::fs::create_dir(directory.join("bin")).expect("the payload's bin directory");
        let tool = directory.join("bin/tool");
        std::fs::write(&tool, b"#dev-binary-bytes").expect("the payload's tool");
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o700))
            .expect("the tool's mode");
        std::fs::write(directory.join("notices.txt"), b"dev notices")
            .expect("the payload's notices");
        Self(payload)
    }
}

/// `eidnara-host` with `args` under the data root and nothing else of the test's environment.
fn host(args: &[&str]) -> Command {
    let mut command = Command::new(BIN);
    command
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data_root())
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        // The outside seat h453: the history of operations follows the process.
        .envs(std::env::var_os(op_history::VARIABLE).map(|file| (op_history::VARIABLE, file)))
        .stdin(Stdio::null());
    command
}

fn said(args: &[&str]) -> Value {
    (host(args).output().ok())
        .and_then(|output| serde_json::from_slice(&output.stdout).ok())
        .unwrap_or(Value::Null)
}

/// The daemon of the data root from its start to the drop of this value, which stops it and, where the stop
/// leaves the process the lifecycle record names, kills that process.
struct Daemon;

impl Daemon {
    fn start(payload: &Payload) -> (Self, Value) {
        let directory = payload.0.path().to_str().expect("a path of text");
        (Self, said(&["start", "--payload-dir", directory]))
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = host(&["stop"]).output();
        let record = std::fs::read(data_root().join("eidnara/run/host-lifecycle.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        let pid = record
            .and_then(|record| i32::try_from(record["pid"].as_u64()?).ok())
            .and_then(Pid::from_raw);
        let Some((pid, daemon)) =
            pid.and_then(|pid| Some((pid, pidfd_open(pid, PidfdFlags::empty()).ok()?)))
        else {
            return;
        };
        let (began, root) = (Instant::now(), data_root());
        let root = root.to_str().expect("a path of text");
        while serves_below(pid, root) && began.elapsed() < Duration::from_secs(10) {
            if began.elapsed() > Duration::from_secs(3) {
                let _ = pidfd_send_signal(&daemon, Signal::KILL);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// Whether the process `pid` runs this crate's binary and holds a file open whose path starts with `path`. The daemon
/// holds the locks of its data root open from its first step to its last.
fn serves_below(pid: Pid, path: &str) -> bool {
    let process = PathBuf::from(format!("/proc/{}", pid.as_raw_nonzero()));
    let below = |open: &Path| open.to_str().is_some_and(|open| open.starts_with(path));
    std::fs::read_link(process.join("exe")).ok() == std::fs::canonicalize(BIN).ok()
        && std::fs::read_dir(process.join("fd")).is_ok_and(|files| {
            files
                .flatten()
                .filter_map(|file| std::fs::read_link(file.path()).ok())
                .any(|open| below(&open))
        })
}

/// One put through the test seeder: the head it printed, or what it said in its place.
fn seed(name: &str, summary: &str) -> Result<Value, String> {
    std::fs::write(data_root().join("eidnara/portable-seeding.marker"), b"")
        .map_err(|error| format!("the seeding marker: {error}"))?;
    let memory = json!({"category": "DECISION", "summary": summary, "rationale": "because",
        "source_kind": "user", "lineage": name});
    let statement =
        json!({"workspace": WORKSPACE, "write": {"put": {"name": name, "memory": memory}}})
            .to_string();
    // The start answers ahead of the stores' open, and a put is answered `store_starting` until then. The same
    // statement sent again replays the first.
    let mut seeding = seeding_command(&data_root(), &statement);
    let began = Instant::now();
    loop {
        let output = seeding.output().map_err(|error| error.to_string())?;
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("store_starting") && began.elapsed() < STORES {
            std::thread::sleep(Duration::from_millis(250));
        } else if output.status.success() {
            let head: Value =
                serde_json::from_slice(&output.stdout).map_err(|error| error.to_string())?;
            let named = head["object_id"].is_string() && head["revision"].is_u64();
            return named
                .then_some(head)
                .ok_or("a put answered no memory".into());
        } else {
            return Err(format!("{:.160}", stderr.lines().last().unwrap_or("")));
        }
    }
}

/// The child role under the trace: two rounds of a start, one put through the test seeder, and a stop.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_takes_memories_and_ends() {
    let payload = Payload::new();
    for (name, summary) in MEMORIES {
        let (daemon, started) = Daemon::start(&payload);
        assert_eq!(started["reason"], "started", "the start: {started}");
        power_cut::acknowledge("started");
        let head = seed(name, summary).expect("a put");
        let key = head["object_id"].as_str().expect("the memory's key");
        power_cut::acknowledge(&format!("memory {name} {key} {}", head["revision"]));
        let stopped = said(&["stop"]);
        assert_eq!(stopped["reason"], "stopped", "the stop: {stopped}");
        drop(daemon);
        power_cut::acknowledge("stopped");
    }
}

/// What the daemon fails to do on the data root behind a cut, given the lines the run was answered before it.
fn faults_behind_the_cut(acknowledged: &str) -> Vec<String> {
    let payload = Payload::new();
    let (daemon, started) = Daemon::start(&payload);
    if started["state"] != "running" {
        drop(daemon);
        return vec![format!(
            "REFUSED start: state {}, reason {}",
            started["state"], started["reason"]
        )];
    }
    let mut faults = Vec::new();
    let mut gateway = GatewayProcess::spawn(host(&["gateway"]));
    let bound = gateway.exchange(&bind("b-1", WORKSPACE));
    match bound["handle"].as_str() {
        Some(handle) if bound.get("refusal").is_none() => {
            for (name, rest) in power_cut::answered(acknowledged, "memory") {
                let (key, revision) = rest.split_once(' ').expect("a key and a revision");
                let revision = revision.parse().expect("a revision");
                let (began, mut reads) = (Instant::now(), 0);
                let served = loop {
                    reads += 1;
                    let request = read(&format!("r-{name}-{reads}"), handle, key, revision);
                    let served = gateway.exchange(&request);
                    if served["outcome"] != "unavailable" || began.elapsed() >= STORES {
                        break served;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                };
                let summary = MEMORIES.iter().find(|(held, _)| *held == name);
                let summary = summary.map_or("", |(_, summary)| *summary);
                if served["outcome"] != "content" || served["content"]["summary"] != summary {
                    faults.push(format!(
                        "LOST memory {name}: its Read answers {}",
                        served["outcome"]
                    ));
                }
            }
        }
        _ => faults.push(format!("REFUSED bind: {:.160}", bound.to_string())),
    }
    drop(gateway);
    if let Err(said) = seed("behind-the-cut", "a memory put behind the cut") {
        faults.push(format!("REFUSED put: {said}"));
    }
    drop(daemon);
    faults
}

/// The child role behind each state: its answer is `OK` or one line for each fault.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_starts_behind_a_cut() {
    power_cut::answer(faults_behind_the_cut(&power_cut::acknowledged()));
}

/// Ends, at its drop, each daemon that a check of this test's states left running: a process that holds a file open in
/// a directory of this test's harness. Its launcher gives a daemon no data root in its environment.
struct Sweep;

impl Drop for Sweep {
    fn drop(&mut self) {
        let directories = harness_directories();
        for entry in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
            let pid = (entry.file_name().to_str())
                .and_then(|name| name.parse().ok())
                .and_then(Pid::from_raw);
            if let Some(pid) = pid
                && let Ok(process) = pidfd_open(pid, PidfdFlags::empty())
                && serves_below(pid, &directories)
            {
                let _ = pidfd_send_signal(&process, Signal::KILL);
            }
        }
    }
}

/// How the path of each directory of this test's harness starts, by the naming of `power_cut`'s scratch directories.
fn harness_directories() -> String {
    let above = std::fs::canonicalize(std::env::temp_dir()).expect("the temporary directory");
    format!("{}/power-cut-{}-", above.display(), std::process::id())
}

/// The child roles take the test seeder from [`TEST_SEEDER_BIN`]: a build inside the role under the trace would stand in
/// the trace, and one behind each state would wait for the others. Where the variable is unset, this test builds the
/// seeder and runs again in a process of its own that has it.
#[test]
fn the_states_a_power_cut_may_leave_start_and_serve_what_the_run_was_answered() {
    if std::env::var_os(TEST_SEEDER_BIN).is_none() {
        let again = Command::new(std::env::current_exe().expect("this test's program"))
            .args(["--exact", "--nocapture"])
            .arg("the_states_a_power_cut_may_leave_start_and_serve_what_the_run_was_answered")
            .env(TEST_SEEDER_BIN, test_seeder())
            .output()
            .expect("the test runs again");
        let said = String::from_utf8_lossy(&again.stdout);
        // The table of the states stands on standard error, which the job's log keeps.
        eprint!("{}", String::from_utf8_lossy(&again.stderr));
        assert!(said.contains("1 passed; 0 failed"), "{said}");
        return;
    }
    let longest = format!("{}harness0/99999-unsynced", harness_directories());
    assert!(longest.len() <= 84, "too long for a data root: {longest}");
    let _sweep = Sweep;
    power_cut::check_the_states(RUN_ROLE, CHECK_ROLE, EVERY);
}
