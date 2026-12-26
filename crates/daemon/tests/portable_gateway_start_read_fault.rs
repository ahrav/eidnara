//! An outside seat's probe (h107, attack, faults): the shipped host, `eidnara-host`, whose daemon meets one failed
//! read of a store's file while it starts.
//!
//! The daemon opens its two stores behind `start`'s answer: the cache store (`eidnara/context/store.db`) and, behind
//! it, the kernel store (`eidnara/context/kernel/kernel.sqlite`), which holds the memory a gateway finds and reads.
//! Each open tries again for up to 60 s for a held lease and for an error that can pass (`HandlerCore::run_store_open`
//! in `crates/daemon/src/lib.rs` and `KernelOpenCoordinator::open` in `crates/daemon/src/kernel_routes/mod.rs`). Each
//! faulted test here fails one read of one of the two files with `EIO` and lifts the fault. Two hold the daemon to a
//! Find that answers `complete` within [`RECOVERY`] and to the two lines its log then has of the open; one holds the
//! word `search status` has for the kernel store.
//!
//! The fault is made by `strace`, which must be installed and allowed to trace, as in
//! `portable_gateway_full_volume_log.rs`: `start` runs under `strace -f -P <file>`, which follows the daemon that
//! `start` spawns and fails the first `pread64` of that file in each thread. Ending `strace` lifts the fault.
//!
//! What a host meets where an open ends at its first failed read: `start` answers `running`, `status` answers
//! `running` and `healthy`, Bind binds, and every Find answers `unavailable` until a person runs `stop` and `start`.
//! Where the kernel store's failed read is answered as `store_unsupported`, the word of a store this build cannot use,
//! the README and `docs/memory-reviewer-operations.md` (section 5) have the reader move the store aside and begin with
//! an empty one.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_start_read_fault -- --test-threads 1
//! ```

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use support::gateway_process::{GatewayProcess, bind, find as find_line, gateway_command, put};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-start-read-fault";

/// How long behind the lifted fault a Find may still fail. The daemon's own wait for a held lease is 60 s, and a
/// clean start serves within a second here.
const RECOVERY: Duration = Duration::from_secs(15);

/// How long the failed read takes, as `strace` reads it. A daemon that counts from behind its first attempt tells of a
/// shorter time than this and the first pause.
const HELD_UP: &str = "1s";

/// A shipped host on a data root of its own.
struct Host {
    scratch: tempfile::TempDir,
    data: PathBuf,
    running: bool,
}

impl Drop for Host {
    fn drop(&mut self) {
        if self.running {
            let _ = self.run(&["stop"]);
        }
    }
}

impl Host {
    /// A data root and a development payload; no daemon runs yet.
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("payload directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("payload tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("payload notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let data = std::fs::canonicalize(scratch.path().join("data")).expect("the data root");
        Self {
            scratch,
            data,
            running: false,
        }
    }

    /// Gives `command` an environment that holds the data root and nothing of the test's own.
    fn environment(&self, command: &mut Command) {
        command
            .env_clear()
            .env("XDG_DATA_HOME", &self.data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
    }

    /// Runs one command of the host and answers its record.
    fn run(&self, args: &[&str]) -> Value {
        let mut command = Command::new(BIN);
        self.environment(command.args(args).stdin(Stdio::null()));
        let output = command.output().expect("eidnara-host runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn start_args(&self) -> [String; 3] {
        let payload = self.scratch.path().join("payload");
        let payload = payload.to_str().expect("a UTF-8 path");
        ["start", "--payload-dir", payload].map(str::to_owned)
    }

    /// `state` and `reason` of a lifecycle record, as `running/started`.
    fn words(record: &Value) -> String {
        let word = |name: &str| record[name].as_str().unwrap_or("none").to_owned();
        format!("{}/{}", word("state"), word("reason"))
    }

    /// What `search status` says of the kernel store: `open`, or the kernel's state and reason.
    fn search_status(&self) -> String {
        let record = self.run(&["search", "status"]);
        if record["kind"] == "status" {
            return "open".to_owned();
        }
        let word = |name: &str| record["state"][name].as_str().unwrap_or("none").to_owned();
        format!("{}/{}", word("kind"), word("reason"))
    }

    /// Commits one memory through the seeding mode, sent again while the store starts.
    fn seed(&self, name: &str, text: &str) {
        let marker = self.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let output = gateway_command(&self.data, &["--seed", &put(WORKSPACE, name, text)])
                .stdin(Stdio::null())
                .output()
                .expect("the seeding mode runs");
            if output.status.success() {
                return;
            }
            let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            assert!(Instant::now() < deadline, "a seed stays refused: {said}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// A new gateway's Bind of the workspace and its Find of `query`: the report's outcome word, or Bind's refusal,
    /// and the count of results.
    fn found(&self, query: &str) -> String {
        let mut gateway = GatewayProcess::start(&self.data, &[]);
        let bound = gateway.exchange(&bind("b", WORKSPACE));
        let Some(handle) = bound["handle"].as_str() else {
            return format!("Bind refused: {}", bound["refusal"]);
        };
        let answer = gateway.exchange(&find_line("f", handle, query));
        let outcome = answer["sources"][0]["outcome"].as_str().unwrap_or("none");
        let results = answer["results"].as_array().map_or(0, Vec::len);
        format!("{outcome}, {results} results")
    }

    /// The lines of the daemon's log that name a store or a lease on one. The host makes the log ahead of the daemon.
    fn log_of_stores(&self) -> Vec<String> {
        let log = std::fs::read(self.data.join(".eidnara-coordination/eidnara.log"));
        let log = String::from_utf8_lossy(&log.expect("the daemon's log")).into_owned();
        let named = |line: &&str| line.contains("store") || line.contains("lease held");
        log.lines().filter(named).map(str::to_owned).collect()
    }

    /// The lines of the daemon's log on a store's open, with those that tell of a held lease.
    fn log_of_opens(&self) -> Vec<String> {
        let mut lines = self.log_of_stores();
        lines.retain(|line| line.contains("store open") || line.contains("lease held"));
        lines
    }
}

/// The path of `strace`, searched on the test's own `PATH`, since the traced command runs with none.
fn strace() -> PathBuf {
    let path = std::env::var_os("PATH").expect("a PATH");
    std::env::split_paths(&path)
        .map(|directory| directory.join("strace"))
        .find(|candidate| candidate.is_file())
        .expect("strace is installed")
}

/// A running `strace`. Its end detaches it from the daemon and so lifts the fault, also where the test fails.
struct Tracer(Child);

impl Drop for Tracer {
    fn drop(&mut self) {
        let Self(tracer) = self;
        if matches!(tracer.try_wait(), Ok(None)) {
            let pid = rustix::process::Pid::from_child(tracer);
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::INT);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while tracer.try_wait().ok().flatten().is_none() {
            if Instant::now() >= deadline {
                let _ = tracer.kill();
                let _ = tracer.wait();
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// What one start of a seeded host gave.
struct Started {
    /// How many reads `strace` failed.
    failed: usize,
    /// `status` once the daemon ran, as `running/healthy`.
    status: String,
    /// The last Find within [`RECOVERY`] of the lifted fault, as `complete, 1 results`.
    found: String,
    /// `search status` at the end, as `open` or `unavailable/store_unavailable`.
    search: String,
    /// The lines of the daemon's log that name a store, at the end.
    log: String,
    /// Those of them on a store's open.
    opens: Vec<String>,
}

/// Seeds a host with one memory through a clean daemon, stops it, and starts it again under `strace`, which
/// watches the reads of `file` under the data root and, where `fail` says so, fails the first one in each thread
/// with `EIO`. `strace` ends once the daemon runs and a read has failed, or, where none is to fail, once the kernel
/// store has left `store_starting`; a Find is then tried until it answers `complete` or [`RECOVERY`] has passed.
fn started(file: &str, fail: bool) -> Started {
    let mut host = Host::new();
    let clean = host.run(&host.start_args().each_ref().map(String::as_str));
    host.running = true;
    assert_eq!(Host::words(&clean), "running/started", "{clean}");
    host.seed("harbor", "the harbor opens at six");
    let control = host.found("harbor");
    assert_eq!(control, "complete, 1 results", "the clean daemon");
    let stopped = host.run(&["stop"]);
    assert_eq!(stopped["state"], "stopped", "{stopped}");
    host.running = false;

    let trace = host.scratch.path().join("trace");
    let mut command = Command::new(strace());
    // With `-I 2` a fatal signal ends `strace` between two calls, so ending it detaches every process it follows.
    command.args(["-I", "2", "-f", "-qq", "-o"]).arg(&trace);
    command.args(["-e", "trace=pread64"]);
    if fail {
        command.args([
            "-e",
            &format!("inject=pread64:error=EIO:delay_enter={HELD_UP}:when=1"),
        ]);
    }
    command.arg("-P").arg(host.data.join(file));
    command.arg(BIN).args(host.start_args());
    host.environment(&mut command);
    command.stdin(Stdio::null()).stdout(Stdio::null());
    let mut tracer = Some(Tracer(command.spawn().expect("strace starts")));
    host.running = true;
    let failures = || {
        let lines = std::fs::read(&trace).unwrap_or_default();
        let lines = String::from_utf8_lossy(&lines).into_owned();
        lines.matches("(INJECTED)").count()
    };
    let deadline = Instant::now() + Duration::from_secs(60);
    // The end of `strace` also ends the `start` it runs, so the daemon runs first; the failed read is held up meanwhile.
    while fail && (host.run(&["status"])["state"] != "running" || failures() == 0) {
        assert!(
            Instant::now() < deadline,
            "no daemon runs, or no read of {file} failed"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    if fail {
        tracer = None;
    }
    let mut lifted = Instant::now();
    let mut status = host.run(&["status"]);
    while status["state"] != "running" || host.search_status() == "unavailable/store_starting" {
        if let Some(Tracer(tracer)) = &mut tracer {
            assert!(matches!(tracer.try_wait(), Ok(None)), "strace ended");
        }
        assert!(
            Instant::now() < deadline,
            "the traced start gave no daemon whose store left its start: {status}"
        );
        std::thread::sleep(Duration::from_millis(250));
        status = host.run(&["status"]);
    }
    if tracer.take().is_some() {
        lifted = Instant::now();
    }
    let failed = failures();

    let mut found = host.found("harbor");
    while found != control && lifted.elapsed() < RECOVERY {
        std::thread::sleep(Duration::from_millis(500));
        found = host.found("harbor");
    }
    // A thread of the daemon's own writes the log, so its last line can come behind the Find.
    let mut opens = host.log_of_opens();
    while fail && opens.len() < 2 && lifted.elapsed() < RECOVERY {
        std::thread::sleep(Duration::from_millis(50));
        opens = host.log_of_opens();
    }
    Started {
        failed,
        status: Host::words(&status),
        found,
        search: host.search_status(),
        log: host.log_of_stores().join(" | "),
        opens,
    }
}

/// The kernel store's file and the cache store's, under the data root.
const KERNEL_FILE: &str = "eidnara/context/kernel/kernel.sqlite";
const CACHE_FILE: &str = "eidnara/context/store.db";

/// Holds a start that met one failed read of `file` to a Find that answers once the fault is gone, and the log's lines
/// of the opens to two: `attempt`, and `opened` with the seconds since the first attempt began, which hold the failed
/// read's [`HELD_UP`] and the first pause of a quarter of a second. So no line has the words `store open failed`, and
/// none tells of a held lease.
fn serves_behind_a_failed_read(file: &str, attempt: &str, opened: &str) {
    let started = started(file, true);
    assert_eq!(
        started.found, "complete, 1 results",
        "{} read of {file} failed with EIO at start. {RECOVERY:?} behind the lifted fault the daemon, which \
         `status` answers as {}, gives a new gateway's Find this and not the memory; `search status`: {}; the \
         daemon's log: {}",
        started.failed, started.status, started.search, started.log
    );
    let [first, last] = started.opens.as_slice() else {
        panic!("two lines of the opens: {:?}", started.opens);
    };
    assert_eq!(first, attempt);
    let seconds = last
        .strip_prefix(opened)
        .and_then(|rest| rest.strip_prefix(" after ")?.strip_suffix('s'))
        .unwrap_or_else(|| panic!("the line of the store that opened: {last}"));
    let seconds: f64 = seconds.parse().expect("the seconds");
    assert!(seconds >= 1.25, "{last}");
}

/// The control: the same start with the reads watched and none failed serves the memory, and its log has no line of an
/// open.
#[test]
fn a_start_whose_reads_are_watched_and_not_failed_serves() {
    for file in [KERNEL_FILE, CACHE_FILE] {
        let started = started(file, false);
        let served = (started.failed, started.found.as_str());
        assert_eq!(
            served,
            (0, "complete, 1 results"),
            "{file}; {}",
            started.log
        );
        assert_eq!(started.opens, Vec::<String>::new(), "{file}");
    }
}

/// Fails where a daemon whose kernel store's first read failed answers `unavailable` for its whole life.
#[test]
fn the_kernel_store_opens_behind_one_failed_read_of_its_file_at_start() {
    serves_behind_a_failed_read(
        KERNEL_FILE,
        "daemon: kernel store open attempt failed: kernel store I/O failed; trying again for up to 60s",
        "daemon: kernel store opened",
    );
}

/// The kernel store is opened only behind the cache store, so the same holds for that file.
#[test]
fn the_cache_store_opens_behind_one_failed_read_of_its_file_at_start() {
    serves_behind_a_failed_read(
        CACHE_FILE,
        "daemon: store open attempt failed: store: storage backend: disk I/O error; trying again for up to 60s",
        "daemon: store opened",
    );
}

/// Fails where the one failed read is answered as `store_unsupported`, the word of a store of another baseline, a
/// foreign one or a corrupt one, whose stated cure is an empty store. The file is whole: the control above reads it.
#[test]
fn a_failed_read_of_the_kernel_store_is_not_answered_as_a_store_this_build_cannot_use() {
    let started = started(KERNEL_FILE, true);
    assert!(
        ["open", "unavailable/store_unavailable"].contains(&started.search.as_str()),
        "{} read of {KERNEL_FILE} failed with EIO at start, and `search status` answers {}; the daemon's log: {}",
        started.failed,
        started.search,
        started.log
    );
}
