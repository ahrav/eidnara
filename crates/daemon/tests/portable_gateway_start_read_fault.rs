//! An outside seat's probe (h107, attack, faults): the shipped host, `eidnara-host`, whose daemon meets one failed
//! read of a store's file while it starts.
//!
//! The daemon opens its two stores behind `start`'s answer: the cache store (`eidnara/context/store.db`) and, behind
//! it, the kernel store (`eidnara/context/kernel/kernel.sqlite`), which holds the memory a gateway finds and reads.
//! Each open tries again for up to 60 s for a held lease and for an error that can pass (`HandlerCore::run_store_open`
//! in `crates/daemon/src/lib.rs` and `KernelOpenCoordinator::open` in `crates/daemon/src/kernel_routes/mod.rs`). Each
//! faulted test here fails one read of one of the two files with `EIO` and lifts the fault. Three hold the daemon to a
//! Find that answers `complete` within [`RECOVERY`] and to the two lines its log then has of the open; one holds the
//! word `search status` has for the kernel store. Four more take the first reads of a file in turn, a start for each,
//! behind a daemon that was stopped or killed.
//!
//! The last five tests need no `strace`. Four take the cache store's directory its permission bits for a while, so
//! every call of a try fails there with `EACCES`, and hold the log's lines of an open that met more than one cause.
//!
//! The fault is made by `strace`, which must be installed and allowed to trace, as in
//! `portable_gateway_full_volume_log.rs`: `start` runs under `strace -f -P <file>`, which follows the daemon that
//! `start` spawns and fails the first `pread64` of that file in each thread (for the kernel store's file the second,
//! which is the engine's first), or the first `read`, by which the daemon looks at the cache store's header ahead of
//! the engine. Ending `strace` lifts the fault.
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
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use support::gateway_process::{GatewayProcess, bind, find as find_line, put, seeding_command};
use support::log_time::text_of;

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

    /// Commits one memory through the test seeder, sent again while the store starts.
    fn seed(&self, name: &str, text: &str) {
        let marker = self.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        // Made ahead of the clock, since the first use of the seeder in a process builds it.
        let mut seeding = seeding_command(&self.data, &put(WORKSPACE, name, text));
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let output = seeding.output().expect("the test seeder runs");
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

    /// The lines of the daemon's log that name a store or a lease on one, each without its time. The host makes the log
    /// ahead of the daemon.
    fn log_of_stores(&self) -> Vec<String> {
        let log = std::fs::read(self.data.join(".eidnara-coordination/eidnara.log"));
        let log = String::from_utf8_lossy(&log.expect("the daemon's log")).into_owned();
        let named = |line: &&str| line.contains("store") || line.contains("lease held");
        (log.lines().filter(named))
            .map(|line| text_of(line).unwrap_or(line).to_owned())
            .collect()
    }

    /// The lines of the daemon's log on a store's open, with those that tell of a held lease.
    fn log_of_opens(&self) -> Vec<String> {
        let mut lines = self.log_of_stores();
        lines.retain(|line| line.contains("store open") || line.contains("lease held"));
        lines
    }

    /// A host whose daemon made its two stores and has stopped.
    fn with_stores() -> Self {
        let mut host = Self::new();
        host.start();
        let deadline = Instant::now() + Duration::from_secs(30);
        while host.search_status() != "open" {
            assert!(Instant::now() < deadline, "the clean daemon's stores");
            std::thread::sleep(Duration::from_millis(100));
        }
        host.stop();
        host
    }

    fn start(&mut self) {
        let started = self.run(&self.start_args().each_ref().map(String::as_str));
        self.running = true;
        assert_eq!(Self::words(&started), "running/started", "{started}");
    }

    fn stop(&mut self) {
        let stopped = self.run(&["stop"]);
        assert_eq!(stopped["state"], "stopped", "{stopped}");
        self.running = false;
    }

    /// Ends the daemon that the lifecycle record names with SIGKILL, so that it leaves the logs of its stores, and waits
    /// until its process is gone.
    fn kill(&mut self) {
        let record = std::fs::read(self.data.join("eidnara/run/host-lifecycle.json"));
        let record: Value =
            serde_json::from_slice(&record.expect("the lifecycle record")).expect("JSON");
        let pid = record["pid"].as_i64().expect("the daemon's pid");
        let log = std::fs::read_link(format!("/proc/{pid}/fd/2")).expect("its standard error");
        let own = self.data.join(".eidnara-coordination/eidnara.log");
        assert_eq!(log, own, "the record names another process");
        let daemon = rustix::process::Pid::from_raw(pid.try_into().expect("a pid"));
        let signal = rustix::process::Signal::KILL;
        rustix::process::kill_process(daemon.expect("a pid"), signal).expect("the signal");
        let deadline = Instant::now() + Duration::from_secs(10);
        while Path::new(&format!("/proc/{pid}")).exists() {
            assert!(Instant::now() < deadline, "the daemon outlived SIGKILL");
            std::thread::sleep(Duration::from_millis(10));
        }
        self.running = false;
    }

    /// A start under `strace`, which watches the calls `call` on `file` under the data root, writes them to `trace`, and
    /// does to them what `inject` says.
    fn traced_start(&self, file: &str, call: &str, inject: Option<&str>, trace: &Path) -> Command {
        let mut command = Command::new(strace());
        // With `-I 2` a fatal signal ends `strace` between two calls, so ending it detaches every process it follows.
        command.args(["-I", "2", "-f", "-qq", "-o"]).arg(trace);
        command.arg("-e").arg(format!("trace={call}"));
        if let Some(inject) = inject {
            command.arg("-e").arg(format!("inject={call}:{inject}"));
        }
        command.arg("-P").arg(self.data.join(file));
        command.arg(BIN).args(self.start_args());
        self.environment(&mut command);
        command.stdin(Stdio::null()).stdout(Stdio::null());
        command
    }

    /// Takes the cache store's lease, as a daemon that has not yet ended holds it.
    fn hold_cache_lease(&self) -> std::fs::File {
        let entries = std::fs::read_dir(self.data.join(CONTEXT)).expect("the store's directory");
        let lease = entries
            .map(|entry| entry.expect("an entry").path())
            .find(|path| path.extension().is_some_and(|kind| kind == "lease"));
        let lease = std::fs::File::open(lease.expect("a lease file")).expect("the lease file");
        lease.lock().expect("the lease is free");
        lease
    }

    /// The whole lines of the daemon's log on a store's open or on a lease, each without its time, once it has `count`
    /// of them or ten seconds have passed.
    fn told(&self, count: usize) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let log = std::fs::read(self.data.join(".eidnara-coordination/eidnara.log"));
            let log = String::from_utf8_lossy(&log.expect("the daemon's log")).into_owned();
            let whole = log.rsplit_once('\n').map_or("", |(whole, _)| whole);
            let told = |line: &&str| line.contains("store open") || line.contains("lease");
            let lines: Vec<String> = (whole.lines().filter(told))
                .map(|line| text_of(line).unwrap_or(line).to_owned())
                .collect();
            if lines.len() >= count || Instant::now() >= deadline {
                return lines;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// The directory of the cache store and of its lease file, under the data root.
const CONTEXT: &str = "eidnara/context";

/// A directory without its permission bits until this is dropped. Every call on a file in it fails meanwhile with
/// `EACCES`, which carries the system's number and so is a cause that can pass.
struct Closed(PathBuf);

impl Closed {
    /// Whether a directory's mode stops the user, which it does not for a privileged one.
    fn stops_the_user() -> bool {
        !rustix::process::geteuid().is_root()
    }

    fn new(directory: &Path) -> Self {
        let mode = std::fs::Permissions::from_mode(0o000);
        std::fs::set_permissions(directory, mode).expect("the directory's mode");
        Self(directory.to_path_buf())
    }
}

impl Drop for Closed {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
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

/// How many calls `strace` failed by what it wrote to `trace`.
fn failed_in(trace: &Path) -> usize {
    let lines = std::fs::read(trace).unwrap_or_default();
    String::from_utf8_lossy(&lines)
        .matches("(INJECTED)")
        .count()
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
/// watches the calls `call` on `file` under the data root and, where `fail` says so, fails the first one in each
/// thread, or for [`KERNEL_FILE`] the second, with `EIO`. `strace` ends once the daemon runs and a call has failed, or,
/// where none is to fail, once the kernel store has left `store_starting`; a Find is then tried until it answers
/// `complete` or [`RECOVERY`] has passed.
fn started(file: &str, call: &str, fail: bool) -> Started {
    let mut host = Host::new();
    host.start();
    host.seed("harbor", "the harbor opens at six");
    let control = host.found("harbor");
    assert_eq!(control, "complete, 1 results", "the clean daemon");
    host.stop();

    let trace = host.scratch.path().join("trace");
    // The open reads the kernel file's header by one `pread64` of its own ahead of the engine's and passes a failure there
    // over, so the engine's first is the thread's second.
    let which = if file == KERNEL_FILE { 2 } else { 1 };
    let inject = format!("error=EIO:delay_enter={HELD_UP}:when={which}");
    let mut command = host.traced_start(file, call, fail.then_some(&inject), &trace);
    let mut tracer = Some(Tracer(command.spawn().expect("strace starts")));
    host.running = true;
    let failures = || failed_in(&trace);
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

/// Holds a start that met one failed `call` on `file` to a Find that answers once the fault is gone, and the log's
/// lines of the opens to two: `attempt`, and `opened` with the seconds since the first attempt began, which hold the
/// failed call's [`HELD_UP`] and the first pause of a quarter of a second. So no line has the words `store open
/// failed`, and none tells of a held lease.
fn serves_behind_a_failed_read(file: &str, call: &str, attempt: &str, opened: &str) {
    let started = started(file, call, true);
    assert_eq!(
        started.found, "complete, 1 results",
        "{} {call} of {file} failed with EIO at start. {RECOVERY:?} behind the lifted fault the daemon, which \
         `status` answers as {}, gives a new gateway's Find this and not the memory; `search status`: {}; the \
         daemon's log: {}",
        started.failed, started.status, started.search, started.log
    );
    let [first, last] = started.opens.as_slice() else {
        panic!("two lines of the opens: {:?}", started.opens);
    };
    assert_eq!(first, attempt);
    let seconds = seconds_of(last, &format!("{opened} after"), "s");
    assert!(seconds >= 1.25, "{last}");
}

/// The control: the same start with the reads watched and none failed serves the memory, and its log has no line of an
/// open.
#[test]
fn a_start_whose_reads_are_watched_and_not_failed_serves() {
    for file in [KERNEL_FILE, CACHE_FILE] {
        let started = started(file, "pread64", false);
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
        "pread64",
        "daemon: kernel store open attempt failed: kernel store I/O failed; trying again for up to 60s",
        "daemon: kernel store opened",
    );
}

/// The kernel store is opened only behind the cache store, so the same holds for that file.
#[test]
fn the_cache_store_opens_behind_one_failed_read_of_its_file_at_start() {
    serves_behind_a_failed_read(
        CACHE_FILE,
        "pread64",
        "daemon: store open attempt failed: store: storage backend: disk I/O error; trying again for up to 60s",
        "daemon: store opened",
    );
}

/// The daemon looks at the cache store's header itself, ahead of the engine. A look that fails says nothing of what the
/// file holds, so the open is tried again and not ended as one on a file of another kind.
#[test]
fn the_cache_store_opens_behind_one_failed_read_of_its_header_at_start() {
    serves_behind_a_failed_read(
        CACHE_FILE,
        "read",
        "daemon: store open attempt failed: store: storage io: Input/output error (os error 5); trying again for up \
         to 60s",
        "daemon: store opened",
    );
}

/// Fails where the one failed read is answered as `store_unsupported`, the word of a store of another baseline, a
/// foreign one or a corrupt one, whose stated cure is an empty store. The file is whole: the control above reads it.
#[test]
fn a_failed_read_of_the_kernel_store_is_not_answered_as_a_store_this_build_cannot_use() {
    let started = started(KERNEL_FILE, "pread64", true);
    assert!(
        ["open", "unavailable/store_unavailable"].contains(&started.search.as_str()),
        "{} read of {KERNEL_FILE} failed with EIO at start, and `search status` answers {}; the daemon's log: {}",
        started.failed,
        started.search,
        started.log
    );
}

/// How many places of a failed read each of the four tests below takes.
const PLACES: usize = 16;

/// Holds a host to one answer for each of the first [`PLACES`] reads of `file` in a thread: a start in which that read
/// fails once with `EIO` serves the memory, in the same life of the daemon, and no answer of `search status` on the way
/// is that of a store this build cannot use. SQLite hands a failed read that ends a running statement out as a
/// damaged store, and which reads those are depends on whether the daemon before was stopped, which leaves the
/// stores without a log, or `killed`.
fn serves_behind_each_failed_read(file: &str, killed: bool) {
    let mut host = Host::new();
    host.start();
    host.seed("harbor", "the harbor opens at six");
    for place in 1..=PLACES {
        if killed {
            host.kill();
        } else {
            host.stop();
        }
        let told = host.log_of_stores().len();
        let trace = host.scratch.path().join(format!("trace-{place}"));
        let inject = format!("error=EIO:when={place}");
        let mut command = host.traced_start(file, "pread64", Some(&inject), &trace);
        let tracer = Tracer(command.spawn().expect("strace starts"));
        host.running = true;
        let deadline = Instant::now() + Duration::from_secs(60);
        let (mut search, mut found) = (host.search_status(), String::new());
        while found != "complete, 1 results" {
            let log = || host.log_of_stores().split_off(told).join(" | ");
            assert!(
                search != "unavailable/store_unsupported" && Instant::now() < deadline,
                "read {place} of {file} failed: {search}; a Find: {found}; the daemon's log: {}",
                log()
            );
            std::thread::sleep(Duration::from_millis(50));
            search = host.search_status();
            if search == "open" {
                found = host.found("harbor");
            }
        }
        assert!(failed_in(&trace) > 0, "no read {place} of {file} failed");
        drop(tracer);
    }
}

#[test]
fn a_start_behind_a_stop_serves_whichever_read_of_the_kernel_store_fails_once() {
    serves_behind_each_failed_read(KERNEL_FILE, false);
}

#[test]
fn a_start_behind_a_killed_daemon_serves_whichever_read_of_the_kernel_store_fails_once() {
    serves_behind_each_failed_read(KERNEL_FILE, true);
}

#[test]
fn a_start_behind_a_stop_serves_whichever_read_of_the_cache_store_fails_once() {
    serves_behind_each_failed_read(CACHE_FILE, false);
}

#[test]
fn a_start_behind_a_killed_daemon_serves_whichever_read_of_the_cache_store_fails_once() {
    serves_behind_each_failed_read(CACHE_FILE, true);
}

/// The first try's line of an open that met the closed directory, ahead of the path that the line names and behind it,
/// and the line of one that met a held lease.
const CLOSED: [&str; 2] = [
    "daemon: store open attempt failed: store: storage io: open of ",
    ", whose sync keeps the store's directory: Permission denied (os error 13); trying again for up to 60s",
];
const LEASE_HELD: &str = "daemon: storage lease held; waiting up to 60s for predecessor exit";

/// Holds `told` to the first try's line of an open that met the closed directory and the lines of `rest` behind it. The
/// path is not compared: the error names the directory by its canonical path, or as the open reached it where the
/// closed directory refuses that too.
fn assert_told_closed(told: &[String], rest: &[&str]) {
    let Some((first, behind)) = told.split_first() else {
        panic!("no line of the open");
    };
    let [ahead, end] = CLOSED;
    assert!(first.starts_with(ahead) && first.ends_with(end), "{first}");
    assert_eq!(behind, rest);
}

/// Longer than two of the open's pauses, which are a second at most: by then a try has met what the test changed.
const TWO_PAUSES: Duration = Duration::from_secs(3);

/// The seconds of `line`, which begins with `told`, a blank and the seconds, and ends with `rest`.
fn seconds_of(line: &str, told: &str, rest: &str) -> f64 {
    let seconds = line
        .strip_prefix(told)
        .and_then(|line| line.strip_prefix(' ')?.strip_suffix(rest))
        .unwrap_or_else(|| panic!("a line that begins {told:?} and ends {rest:?}: {line}"));
    seconds.parse().expect("the seconds")
}

/// What the line of an open that ended at a file of another kind says behind its seconds.
fn ended_at_a_file_of_another_kind(store: &Path) -> String {
    let store = store.display();
    format!(
        "s; store open failed: store: database does not match the baseline: {store}: file is not a database"
    )
}

/// A later try that meets a cause no try can pass ends the open there, and its line has the label of an open that
/// tried again for another cause than a lease. The first try's line stands once, though later tries met the closed
/// directory too, and the file of another kind keeps its bytes.
#[test]
fn a_file_of_another_kind_met_by_a_later_try_ends_the_cache_stores_open_with_its_line() {
    if !Closed::stops_the_user() {
        return;
    }
    let mut host = Host::with_stores();
    let context = host.data.join(CONTEXT);
    let store = context.join("store.db");
    let foreign = "no database".repeat(64);
    std::fs::write(&store, &foreign).expect("a file of another kind");
    let closed = Closed::new(&context);
    host.start();
    assert_told_closed(&host.told(1), &[]);
    // The second and the third try begin a quarter of a second and 0.79 s behind the first; neither has a line.
    std::thread::sleep(Duration::from_secs(1));
    assert_told_closed(&host.told(1), &[]);
    drop(closed);
    let told = host.told(2);
    let [_, ended] = told.as_slice() else {
        panic!("two lines of the open: {told:?}");
    };
    let failure = ended_at_a_file_of_another_kind(&store);
    let seconds = seconds_of(ended, "daemon: store open ended after", &failure);
    assert!(seconds >= 1.0, "{ended}");
    assert_eq!(std::fs::read(&store).expect("the file"), foreign.as_bytes());
}

/// Starts `host` while the test holds the cache store's lease, and closes the store's directory once the log tells of
/// the lease, for [`TWO_PAUSES`]. The first try met the lease, so the log has no line of a try that failed.
fn start_behind_a_lease_and_then_a_closed_directory(host: &mut Host) -> (std::fs::File, Closed) {
    let lease = host.hold_cache_lease();
    host.start();
    assert_eq!(host.told(1), [LEASE_HELD]);
    let closed = Closed::new(&host.data.join(CONTEXT));
    std::thread::sleep(TWO_PAUSES);
    assert_eq!(host.told(1), [LEASE_HELD]);
    (lease, closed)
}

/// The label of an open's last line follows the last failed try's cause. Here that is the closed directory, so once
/// the lease is free and the directory open again, the line tells of a store that opened and of no lease released.
#[test]
fn an_open_that_met_a_lease_and_then_a_closed_directory_tells_of_no_released_lease_once_it_opens() {
    if !Closed::stops_the_user() {
        return;
    }
    let mut host = Host::with_stores();
    let (lease, closed) = start_behind_a_lease_and_then_a_closed_directory(&mut host);
    // The lease first: a try that still met it would make it the last cause again.
    drop(lease);
    drop(closed);
    let told = host.told(2);
    let [_, opened] = told.as_slice() else {
        panic!("two lines of the open: {told:?}");
    };
    let seconds = seconds_of(opened, "daemon: store opened after", "s");
    assert!(seconds >= TWO_PAUSES.as_secs_f64(), "{opened}");
}

/// A later try that ends such an open at a file of another kind tells of it under the same label, and not as the end
/// of a wait on a lease.
#[test]
fn a_file_of_another_kind_ends_an_open_that_met_a_lease_and_then_a_closed_directory_as_no_lease_wait()
 {
    if !Closed::stops_the_user() {
        return;
    }
    let mut host = Host::with_stores();
    let store = host.data.join(CONTEXT).join("store.db");
    std::fs::write(&store, "no database".repeat(64)).expect("a file of another kind");
    let (lease, closed) = start_behind_a_lease_and_then_a_closed_directory(&mut host);
    drop(lease);
    drop(closed);
    let told = host.told(2);
    let [_, ended] = told.as_slice() else {
        panic!("two lines of the open: {told:?}");
    };
    let failure = ended_at_a_file_of_another_kind(&store);
    let seconds = seconds_of(ended, "daemon: store open ended after", &failure);
    assert!(seconds >= TWO_PAUSES.as_secs_f64(), "{ended}");
}

/// The other way round, each step behind a line of the log: an open whose first try met the closed directory tells of
/// that try; once the directory is open it meets the lease that the test holds and tells of it; and once the lease is
/// free it tells of the lease released, since the last failed try met the lease.
#[test]
fn an_open_that_met_a_closed_directory_and_then_a_lease_tells_of_the_lease_released_once_it_opens()
{
    if !Closed::stops_the_user() {
        return;
    }
    let mut host = Host::with_stores();
    let lease = host.hold_cache_lease();
    let closed = Closed::new(&host.data.join(CONTEXT));
    host.start();
    assert_told_closed(&host.told(1), &[]);
    drop(closed);
    assert_told_closed(&host.told(2), &[LEASE_HELD]);
    drop(lease);
    let told = host.told(3);
    let [_, _, opened] = told.as_slice() else {
        panic!("three lines of the open: {told:?}");
    };
    seconds_of(
        opened,
        "daemon: storage lease released; store opened after",
        "s",
    );
}

/// A store that reads as damaged is tried for the open's whole window, so the log says so at the first try that meets it,
/// here behind a wait for the lease. The engine quotes a name that the store's file holds, and a name can hold a line
/// break or an escape: the line prints each such character as `?`, so it is one line of the log.
#[test]
fn the_line_of_a_malformed_store_met_behind_a_lease_is_one_line_whatever_the_engine_quotes() {
    let mut host = Host::with_stores();
    let file = host.data.join(CONTEXT).join("store.db");
    let store = rusqlite::Connection::open(&file);
    let unreadable_schema = "PRAGMA writable_schema = ON;
        INSERT INTO sqlite_master (type, name, tbl_name, rootpage, sql)
        VALUES ('table', 'a' || char(10) || 'b' || char(27) || '[2J', 'x', 0, 'CREATE TABLE x(');";
    let store = store.expect("the store's file");
    store.execute_batch(unreadable_schema).expect("a row");
    drop(store);
    let lease = host.hold_cache_lease();
    host.start();
    assert_eq!(host.told(1), [LEASE_HELD]);
    drop(lease);
    let attempt = "daemon: store open attempt failed: store: storage backend: malformed database schema (a?b?[2J); \
                   trying again for up to 60s";
    assert_eq!(host.told(2), [LEASE_HELD, attempt]);
    std::thread::sleep(TWO_PAUSES);
    assert_eq!(host.told(2), [LEASE_HELD, attempt], "told once");
}
