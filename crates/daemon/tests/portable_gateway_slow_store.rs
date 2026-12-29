//! The disk under the daemon's own directories answers slowly, and what the lifecycle commands then answer.
//!
//! The fault is a delay: `strace` holds the calling thread stopped at the entry of each traced call on one path, as
//! a volume that answers slowly holds a thread inside the call.
//!
//! The ignored tests require `strace` to have permission to attach to a running daemon owned by the same user
//! (`kernel.yama.ptrace_scope=0` or `CAP_SYS_PTRACE` for `strace`). CI excludes these tests.
//! To run another ignored test, replace the held sync test's name in the command below.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_slow_store -- --ignored --exact \
//!     a_daemon_started_behind_a_stop_reads_its_store_once_a_held_sync_has_returned --nocapture
//! ```
//!
//! The malformed envelope test requires `strace` on `PATH`; `strace` traces its own child process.
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use daemon::kernel_routes::health::SAMPLE_INTERVAL;
use kernel::KernelStore;
use serde_json::{Value, json};
use support::gateway_process::{GatewayProcess, bind, find, put, seeding_command};
use support::held_calls::{Held, Scene, records_a_call};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-slow-store";

/// The word every seeded memory holds.
const WORD: &str = "herdzq";

impl Scene {
    /// Puts one memory that holds [`WORD`] through the test seeder: whether the seeder acknowledged the write. One that it
    /// did not acknowledge may stand all the same.
    fn seed(&self, name: &str) -> bool {
        let marker = self.data_root().join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let statement = put(WORKSPACE, name, &format!("{WORD} {name} stands"));
        seeding_command(&self.data_root(), &statement)
            .output()
            .expect("the test seeder runs")
            .status
            .success()
    }

    /// Asks a Find of a new gateway until one is `complete` with a memory, for at most `wait`: `None` once one is, and
    /// else what the last gateway said and the tail of the daemon's log.
    fn unserved(&self, wait: Duration) -> Option<String> {
        let began = Instant::now();
        let mut last = Value::Null;
        while began.elapsed() < wait {
            let mut gateway = GatewayProcess::start(&self.data_root(), &[]);
            last = gateway.exchange(&bind("b", WORKSPACE));
            if let Some(handle) = last["handle"].as_str() {
                last = gateway.exchange(&find("f", handle, WORD));
                let found = last["results"]
                    .as_array()
                    .is_some_and(|found| !found.is_empty());
                if last["sources"][0]["outcome"] == "complete" && found && began.elapsed() < wait {
                    return None;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let log = self.data_root().join(".eidnara-coordination/eidnara.log");
        let log = std::fs::read_to_string(log).unwrap_or_default();
        let lines: Vec<&str> = log.lines().collect();
        Some(format!(
            "after {:?} a gateway answers {last}; status reads {}; the log's tail: {}",
            began.elapsed(),
            words(&self.lifecycle(&["status"])),
            lines[lines.len().saturating_sub(12)..].join(" | ")
        ))
    }
}

/// A command's state and reason, as its record writes them.
fn words(record: &Value) -> String {
    format!("{}/{}", record["state"], record["reason"])
}

/// How long the held pass keeps the sync held behind the `start`: past the 60 s that a starting daemon waits for a
/// kernel store's lease another process holds, and past the 60 s for which a `stopping` record is fresh.
const PAST_THE_LEASE_WAIT: Duration = Duration::from_secs(63);

/// A `stop` answers `stopped` only for a daemon whose process has ended, no daemon is started beside one that stands
/// inside its stop, and the daemon that a later `start` brings up reads the store.
///
/// The steps run twice, each on a data root of its own: first with the tracer attached to the daemon's syncs of
/// the kernel store's log and no delay, the control, then with each such sync held. A seeding run commits one
/// memory, so the daemon stands inside that sync when `stop` reaches it. The lifecycle files' own syncs are not
/// held. In the held pass `stop` owes `shutdown_timeout` and the `start` behind it `lifecycle_busy`, both with the
/// state `stopping`; once the sync returns the daemon ends, and one `start` brings up a daemon that serves a Find.
///
/// A daemon that gives up its lifetime lock while a blocking call of its store still runs reads `stopped` to `stop`
/// and to `status` while its process lives on and holds the kernel store's lease. The `start` that `status` then
/// asks for brings up a second daemon beside it, which waits 60 s for the lease, takes the open as failed and tries
/// it no more: behind the first daemon's end every Find is `unavailable` until that second daemon is restarted.
///
/// Found by the outside seat `outside-attack-faults` (h73) of the portable memory interface campaign, as its
/// finding `OUTSIDE-attack-stop-says-stopped-store-held`.
#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn a_daemon_started_behind_a_stop_reads_its_store_once_a_held_sync_has_returned() {
    for delay in [None, Some(Duration::from_secs(240))] {
        let run = match delay {
            Some(_) => "with each sync of the kernel store's log held",
            None => "the control, with the tracer attached and no sync held",
        };
        let scene = Scene::new();
        assert_eq!(scene.start()["state"], "running", "the daemon starts");
        assert!(scene.seed("first"), "the first memory is written");
        let first = scene.daemon().expect("the first daemon runs");
        let log = scene
            .data_root()
            .join("eidnara/context/kernel/kernel.sqlite-wal");
        let held = Held::attach(&first, "fsync,fdatasync", &log, delay);
        let mut broken = Vec::new();
        std::thread::scope(|scope| {
            // The commit that stands inside the sync. Its seeding run ends with its daemon, whatever it then says.
            scope.spawn(|| scene.seed("second"));
            held.reached(Duration::from_secs(30));
            let stopped = scene.lifecycle(&["stop"]);
            eprintln!("{run}: stop -> {}", words(&stopped));
            if stopped["state"] == "stopped" && !first.ends_within(Duration::from_secs(2)) {
                broken.push(format!(
                    "stop answered `stopped` ({}), and 2 s later its daemon, process {}, still runs; \
                     status reads {}",
                    stopped["reason"],
                    first.pid,
                    scene.lifecycle(&["status"])["reason"]
                ));
            }
            let started = scene.start();
            eprintln!("{run}: start behind the stop -> {}", words(&started));
            if delay.is_none() {
                if stopped["state"] != "stopped" {
                    broken.push(format!("stop answered {stopped}"));
                }
                if started["state"] != "running" {
                    broken.push(format!("the start behind the stop answered {started}"));
                }
            } else {
                if words(&stopped) != r#""stopping"/"shutdown_timeout""# {
                    broken.push(format!("stop answered {stopped}"));
                }
                let status = scene.lifecycle(&["status"]);
                if words(&started) != r#""stopping"/"lifecycle_busy""#
                    || started["remediation"] != "wait_and_retry"
                    || status["state"] != "stopping"
                {
                    broken.push(format!(
                        "the start behind the stop answered {started}, and status {status}"
                    ));
                }
                std::thread::sleep(PAST_THE_LEASE_WAIT);
                let status = words(&scene.lifecycle(&["status"]));
                let start = words(&scene.start());
                eprintln!(
                    "{run}: past the record's freshness, status -> {status}, start -> {start}"
                );
                // The wire document's state for two held locks and an expired record.
                if [&status, &start] != [r#""wedged"/"wedged""#; 2] {
                    broken.push(format!(
                        "past the record's freshness status answered {status}, and a start {start}"
                    ));
                }
            }
            // The store's disk answers again, and the first daemon ends.
            drop(held);
            if !first.ends_within(Duration::from_secs(30)) {
                broken.push(format!(
                    "the first daemon, process {}, still runs 30 s behind the last held sync",
                    first.pid
                ));
                let _ = first.kill();
            }
            if delay.is_some() {
                let status = scene.lifecycle(&["status"]);
                let started = scene.start();
                eprintln!(
                    "{run}: start behind the daemon's end -> {}",
                    words(&started)
                );
                if status["state"] != "stopped" || words(&started) != r#""running"/"started""# {
                    broken.push(format!(
                        "behind the first daemon's end status answered {status}, and the start {started}"
                    ));
                }
            }
            if let Some(said) = scene.unserved(Duration::from_secs(15)) {
                broken.push(format!(
                    "no Find is served in the 15 s behind the last start's answer: {said}"
                ));
            }
        });
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}

/// A `start` given an envelope that does not parse refuses it inside 6 s while each look at the managed `lifecycle`
/// directory is held 8 s: the command's refusal of an unusable data root, which comes ahead of the envelope, reads
/// nothing below the root. One that opens and checks the whole namespace there looks at that directory twice, so it
/// answers after 16 s.
///
/// The control is a `start` with no input, whose transaction checks the namespace: the same trace, holding nothing,
/// records its looks at that directory.
#[test]
fn a_start_given_a_malformed_envelope_answers_while_the_lifecycle_directory_does_not() {
    const LOOKS: &str = "fstat,statx,newfstatat";
    let scene = Scene::new();
    let directory = scene.data_root().join("eidnara/lifecycle");
    std::fs::create_dir_all(&directory).expect("the lifecycle directory");
    let mode = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(&directory, mode).expect("its mode");
    let trace = scene.scratch.path().join("trace");
    let run = |command: &str, input: &[u8], injected: &[&str]| {
        let began = Instant::now();
        let mut child = Command::new("strace")
            .args(["-f", "-qq", "-e", &format!("trace={LOOKS}"), "-P"])
            .arg(&directory)
            .args(injected)
            .arg("-o")
            .arg(&trace)
            .args([BIN, command])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").expect("a PATH"))
            .env("XDG_DATA_HOME", scene.data_root())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("strace is on the PATH");
        let written = child.stdin.take().expect("the input").write_all(input);
        written.expect("the envelope is written");
        let output = child.wait_with_output().expect("the command exits");
        let took = began.elapsed();
        let record: Value = serde_json::from_slice(&output.stdout).expect("the command's record");
        let looks = std::fs::read_to_string(&trace).expect("the trace");
        (record, took, looks)
    };

    let (unheld, _, looks) = run("start", b"", &[]);
    assert!(
        records_a_call(&looks, LOOKS),
        "a start that checks the namespace was not seen to look at it: {unheld}"
    );

    let hold = format!("inject={LOOKS}:delay_enter=8000000");
    for command in ["start", "restart"] {
        let (refused, took, looks) = run(command, b"{", &["-e", &hold]);
        assert_eq!(
            json!([refused["state"], refused["reason"]]),
            json!(["stopped", "internal_error"]),
            "{refused}"
        );
        assert!(
            took < Duration::from_secs(6),
            "{command} took {took:?} to refuse a malformed envelope"
        );
        assert!(
            !records_a_call(&looks, LOOKS),
            "{command} looked at the lifecycle directory: {looks}"
        );
    }
}

/// A `stop` does not answer `stopped` while a read of the kernel facts sampler is held: each lookup in the kernel
/// store's directory is held from the daemon's idle state on, and the sampler makes one every 30 s for the sizes of
/// the store's files. The daemon ends once the lookup returns.
///
/// The sampler's loop drops its wait for the read at the stop, so a daemon that waits for its tasks alone gives up its
/// lifetime lock, and `stop` answers `stopped` while its process lives on inside the read.
#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn a_stop_does_not_answer_stopped_while_a_read_of_the_facts_sampler_is_held() {
    let scene = Scene::new();
    assert_eq!(scene.start()["state"], "running", "the daemon starts");
    let daemon = scene.daemon().expect("the daemon runs");
    // The kernel store is open: a task joins its open, so a held open would keep `stopped` away by another road.
    assert!(scene.seed("first"), "a memory is written");
    let kernel = scene.data_root().join("eidnara/context/kernel");
    let delay = Some(Duration::from_secs(240));
    let held = Held::attach(&daemon, "newfstatat", &kernel, delay);
    held.reached(2 * SAMPLE_INTERVAL);
    let stopped = words(&scene.lifecycle(&["stop"]));
    let ended = daemon.ends_within(Duration::from_secs(2));
    eprintln!("stop -> {stopped}; its daemon has ended: {ended}");
    drop(held);
    assert_eq!(
        (stopped.as_str(), ended),
        (r#""stopping"/"shutdown_timeout""#, false),
        "stop's answer, and whether its daemon had ended 2 s later"
    );
    assert!(
        daemon.ends_within(Duration::from_secs(30)),
        "the daemon still runs 30 s behind the held read"
    );
    assert_eq!(scene.lifecycle(&["status"])["state"], "stopped");
}

#[test]
#[ignore = "needs strace and leave to attach to the daemon; the head comment gives the command"]
fn no_daemon_starts_beside_one_whose_store_open_outlasts_its_shutdown_deadline() {
    let scene = Scene::new();
    let kernel = scene.data_root().join("eidnara/context/kernel");
    let lease = KernelStore::open(&kernel).expect("the kernel store");
    assert_eq!(scene.start()["state"], "running", "the daemon starts");
    let daemon = scene.daemon().expect("the daemon runs");
    let delay = Some(Duration::from_secs(240));
    let held = Held::attach(&daemon, "open,openat", &kernel.join("kernel.sqlite"), delay);
    drop(lease);
    held.reached(Duration::from_secs(30));
    let stopped = words(&scene.lifecycle(&["stop"]));
    let log = scene.data_root().join(".eidnara-coordination/eidnara.log");
    let began = Instant::now();
    loop {
        let log = std::fs::read_to_string(&log).expect("the daemon's log");
        if log.contains("shutdown callback deadline expired") {
            break;
        }
        assert!(
            began.elapsed() < Duration::from_secs(40),
            "the open did not outlast the deadline: {log}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }
    std::thread::sleep(Duration::from_secs(2));
    let status = scene.lifecycle(&["status"]);
    let started = words(&scene.start());
    let runs = daemon.runs();
    eprintln!("stop -> {stopped}; start behind the deadline -> {started}; still runs: {runs}");
    drop(held);
    assert_eq!(
        (
            stopped.as_str(),
            status["state"].as_str(),
            started.as_str(),
            runs
        ),
        (
            r#""stopping"/"shutdown_timeout""#,
            Some("stopping"),
            r#""stopping"/"lifecycle_busy""#,
            true
        ),
        "stop, status, a start behind the deadline, and whether the daemon still ran"
    );
    assert!(
        daemon.ends_within(Duration::from_secs(30)),
        "the daemon still runs 30 s behind the held open"
    );
    assert_eq!(scene.lifecycle(&["status"])["state"], "stopped");
    assert_eq!(words(&scene.start()), r#""running"/"started""#);
    assert!(scene.seed("first"), "the next daemon writes a memory");
    assert_eq!(scene.unserved(Duration::from_secs(15)), None);
}
