//! The shipped host, `eidnara-host`, while its log refuses every write, as on a full data volume, and under a file-size
//! limit.
//!
//! The daemon's standard output and standard error are one file on the data volume itself,
//! `<data root>/.eidnara-coordination/eidnara.log`. A report drops a line that the log refuses, and the task that
//! reports goes on to its next step. Each test of the full volume starts the host once with the log taking its writes
//! and once with the log refusing them, and holds the second arm to what the first answers. The last three tests run
//! under a file-size limit, which `prlimit` sets: a daemon whose log stands past the limit, a `start` whose staged
//! payload the limit refuses, and a running daemon whose limit refuses an artifact's payload.
//!
//! The fault of the full volume is made by `strace`, which must be installed and allowed to trace: it refuses the calls
//! that write to the named files with `ENOSPC`. The host's `start` runs under `strace -f`, which follows the daemon
//! that `start` spawns. Ending `strace` lifts the fault, which is the volume with space freed.
//!
//! Limits. The fault refuses every write to a named file, also one in place, which a full volume of a block file
//! system still takes. It names files that exist when it is set, so a file made under a new name later is not
//! refused. The dev host has no runtime manifest, so its search lifecycle stands at `admission closed` in every arm.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_full_volume_log -- --test-threads 1
//! ```

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use support::direct_host::request_json;
use support::gateway_process::{GatewayProcess, bind, find as find_line, gateway_command, put};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-full-volume";

/// The calls that write to a file or change its length, which every trace records.
const WRITES: &str = "write,pwrite64,writev,pwritev,pwritev2,ftruncate,fallocate";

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

    /// Runs one command of the host and answers its exit status and its record.
    fn run(&self, args: &[&str]) -> (i32, Value) {
        let mut command = Command::new(BIN);
        self.environment(command.args(args).stdin(Stdio::null()));
        let output = command.output().expect("eidnara-host runs");
        let record = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        (output.status.code().unwrap_or(-1), record)
    }

    fn start_args(&self) -> [String; 3] {
        let payload = self.scratch.path().join("payload");
        let payload = payload.to_str().expect("a UTF-8 path");
        ["start", "--payload-dir", payload].map(str::to_owned)
    }

    /// Runs `start` and holds it to a running daemon.
    fn start(&mut self) {
        let args = self.start_args();
        let (status, record) = self.run(&args.each_ref().map(String::as_str));
        self.running = true;
        assert_eq!(
            (status, &record["state"]),
            (0, &Value::from("running")),
            "start answered {record}"
        );
    }

    fn stop(&mut self) {
        let (status, record) = self.run(&["stop"]);
        assert_eq!(status, 0, "stop answered {record}");
        self.running = false;
    }

    /// Runs `start` under a file-size limit of `bytes`, which the daemon it spawns inherits, and answers how the
    /// command ended and its record.
    fn start_under_a_file_size_limit(&mut self, bytes: u64) -> (ExitStatus, Value) {
        let mut start = Command::new("/usr/bin/prlimit");
        start.arg(format!("--fsize={bytes}")).arg(BIN);
        self.environment(start.args(self.start_args()).stdin(Stdio::null()));
        self.running = true;
        let output = start.output().expect("prlimit runs the start");
        let record = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        (output.status, record)
    }

    /// Sets the soft file-size limit of the running daemon to `bytes`, and lifts it for `None`.
    fn limit_file_size(&self, bytes: Option<u64>) {
        let published = host_runtime::read_connection_file(self.connection_file());
        let daemon = published.expect("the connection file").pid;
        let limit = bytes.map_or("unlimited".to_owned(), |bytes| bytes.to_string());
        let mut prlimit = Command::new("/usr/bin/prlimit");
        prlimit.args([format!("--pid={daemon}"), format!("--fsize={limit}:")]);
        let status = prlimit.status().expect("prlimit runs");
        assert!(status.success(), "prlimit ended as {status}");
    }

    /// The file a client of the running daemon connects by.
    fn connection_file(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(&self.data))
            .expect("runtime directory")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    /// A client of the running daemon and a route of a plugin on it at the workspace, under `session`.
    async fn plugin_route(
        &self,
        session: &str,
    ) -> (host_runtime::Client, host_runtime::ClientRoute) {
        use daemon::kernel_route_fixtures::route_identity;
        let client = host_runtime::Client::connect(self.connection_file())
            .await
            .expect("a client connects");
        let target = host_runtime::RouteTarget {
            module_id: "context".to_owned(),
            kind: host_runtime::TargetKind::ToolProvider,
        };
        let root = portable_gateway::unmapped_root(WORKSPACE);
        let route = client
            .open_route(target, route_identity(&root, "opencode", session))
            .await
            .expect("route opens");
        (client, route)
    }

    /// What `search status` says of the kernel store: `open` once the store is open, and else the kernel's state
    /// and reason.
    fn search_status(&self) -> String {
        let (_, record) = self.run(&["search", "status"]);
        if record["kind"] == "status" {
            return "open".to_owned();
        }
        state(&record)
    }

    /// Waits until `search status` says `word`, for at most `wait`, and answers what it says then.
    fn search_status_within(&self, word: &str, wait: Duration) -> String {
        let deadline = Instant::now() + wait;
        loop {
            let said = self.search_status();
            if said == word || Instant::now() >= deadline {
                return said;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// What `search status` names as blocking the search lifecycle, which the lifecycle's loop records behind each
    /// slice; `null` while no slice has recorded one.
    fn lifecycle_blocked(&self) -> String {
        let (_, record) = self.run(&["search", "status"]);
        record["progress"]["blocked"].to_string()
    }

    /// The file the daemon's standard output and standard error are.
    fn log(&self) -> PathBuf {
        self.data.join(".eidnara-coordination/eidnara.log")
    }

    fn kernel(&self) -> PathBuf {
        self.data.join("eidnara/context/kernel")
    }

    /// The kernel store's lease file, which the daemon that opened the store made.
    fn kernel_lease(&self) -> PathBuf {
        let mut leases = std::fs::read_dir(self.kernel().join("leases")).expect("the leases");
        leases.next().expect("a lease").expect("a lease").path()
    }

    /// Commits one memory through the seeding mode.
    fn seed(&self, name: &str, text: &str) {
        let marker = self.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let output = gateway_command(&self.data, &["--seed", &put(WORKSPACE, name, text)])
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        assert!(output.status.success(), "{output:?}");
    }

    /// A gateway process's Bind of the workspace and its Find of `query`: the report's outcome word, or Bind's
    /// refusal, and the count of results.
    fn found(&self, query: &str) -> String {
        let mut gateway = GatewayProcess::start(&self.data, &[]);
        let bound = gateway.exchange(&bind("b", WORKSPACE));
        let Some(handle) = bound["handle"].as_str() else {
            return format!("Bind refused: {}", bound["refusal"]);
        };
        let answer = gateway.exchange(&find_line("f", handle, query));
        let outcome = answer["sources"][0]["outcome"].as_str();
        let results = answer["results"].as_array().map_or(0, Vec::len);
        format!("{}, {results} results", outcome.unwrap_or("no outcome"))
    }

    /// The state kinds of a gated `kernel.read` of `explicit_search` and of `auto_inject` at the workspace and the
    /// count of memories in each, through a route of a plugin, as its search tool and its memory block read. The
    /// read's clock is `now_ms`.
    fn gated_reads(&self, now_ms: u64) -> Vec<String> {
        use daemon::kernel_route_fixtures::read_request;
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        runtime.block_on(async {
            let root = portable_gateway::unmapped_root(WORKSPACE);
            let (client, route) = self.plugin_route("reader").await;
            let mut kinds = Vec::new();
            for surface in ["explicit_search", "auto_inject"] {
                let mut request = read_request(&root, "reader", surface, None);
                request["gated"] = Value::Bool(true);
                request["now_ms"] = now_ms.into();
                let answer = request_json(&client, route, request).await;
                let rows = answer["rows"].as_array().into_iter().flatten();
                let memories = rows.filter(|row| row["decision"].is_object()).count();
                let kind = answer["state"]["kind"].as_str().unwrap_or("no state");
                kinds.push(format!("{surface}: {kind}, {memories} memories"));
            }
            client.close().await.expect("the client closes");
            kinds
        })
    }
}

/// The state an answer names: its kind and its reason, `none` for the word it lacks.
fn state(answer: &Value) -> String {
    let word = |name: &str| answer["state"][name].as_str().unwrap_or("none").to_owned();
    format!("{}/{}", word("kind"), word("reason"))
}

/// The path of `strace`, searched on the test's own `PATH`, since the traced command runs with none.
fn strace() -> PathBuf {
    let path = std::env::var_os("PATH").expect("a PATH");
    std::env::split_paths(&path)
        .map(|directory| directory.join("strace"))
        .find(|candidate| candidate.is_file())
        .expect("strace is installed")
}

/// A `strace` that refuses calls with `ENOSPC`, or only records them. It writes one file for each thread, so no
/// line is split.
struct Trace {
    child: Option<Child>,
    directory: PathBuf,
}

impl Trace {
    /// Runs the host's `start` under a trace of [`WRITES`] on `paths`, and refuses each of them where `refuse` says so.
    /// The trace follows the daemon that `start` spawns; this waits until `status` reads a running daemon.
    fn start(host: &mut Host, paths: &[PathBuf], refuse: bool) -> Self {
        let directory = host.scratch.path().join("trace");
        std::fs::create_dir(&directory).expect("the trace's directory");
        let mut command = Command::new(strace());
        // With `-I 2` a fatal signal ends `strace` between two calls, so ending it detaches every process it follows.
        command.args(["-I", "2", "-f", "-ff", "-qq", "-s", "400", "-o"]);
        command.arg(directory.join("thread"));
        command.args(["-e", &format!("trace={WRITES}")]);
        if refuse {
            command.args(["-e", &format!("inject={WRITES}:error=ENOSPC")]);
        }
        for path in paths {
            command.arg("-P").arg(path);
        }
        command.arg(BIN).args(host.start_args());
        host.environment(&mut command);
        let child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .expect("strace starts");
        let mut trace = Self {
            child: Some(child),
            directory,
        };
        host.running = true;
        let deadline = Instant::now() + Duration::from_secs(60);
        while host.run(&["status"]).1["state"] != "running" {
            let ended = trace.child.as_mut().map(Child::try_wait);
            assert!(matches!(ended, Some(Ok(None))), "strace ended: {ended:?}");
            assert!(Instant::now() < deadline, "the traced start gave no daemon");
            std::thread::sleep(Duration::from_millis(250));
        }
        trace
    }

    /// Every line the trace has written.
    fn lines(&self) -> Vec<String> {
        let files = std::fs::read_dir(&self.directory).expect("the trace's directory");
        let texts =
            files.map(|file| std::fs::read(file.expect("a trace").path()).expect("a trace"));
        texts
            .flat_map(|text| {
                let text = String::from_utf8_lossy(&text);
                text.lines().map(str::to_owned).collect::<Vec<_>>()
            })
            .collect()
    }

    /// Waits until the log has met a line that starts with each of `reports`.
    fn meets(&self, reports: &[&str]) {
        let deadline = Instant::now() + Duration::from_secs(30);
        let met = |report: &&str| self.lines().iter().any(|line| writes(line, report));
        while !reports.iter().all(met) {
            assert!(
                Instant::now() < deadline,
                "the log met not all of {reports:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// Ends `strace`, which detaches and so lifts the fault.
    fn lift(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        if matches!(child.try_wait(), Ok(None)) {
            let pid = rustix::process::Pid::from_child(&child);
            let _ = rustix::process::kill_process(pid, rustix::process::Signal::INT);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while child.try_wait().ok().flatten().is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Trace {
    fn drop(&mut self) {
        self.lift();
    }
}

/// What the host and its callers answered in one arm, and every line of the arm's trace.
struct Arm {
    answered: Vec<String>,
    lines: Vec<String>,
}

/// Whether `line` of a trace is a finished call that writes the log line that starts with `report`.
fn writes(line: &str, report: &str) -> bool {
    line.starts_with(&format!("write(2, \"{report}")) && line.contains(") = ")
}

/// Runs `arm` with the log taking its writes and with the log refusing them, and holds both to `expected`. The second
/// arm's log must have refused a line that starts with each of `reports`, and neither trace may hold a panic.
fn hold(arm: fn(bool) -> Arm, expected: &[&str], reports: &[&str]) {
    let [taken, refused] = [false, true].map(arm);
    for (name, arm) in [("takes", &taken), ("refuses", &refused)] {
        println!("the log {name} its writes: {:?}", arm.answered);
        for line in arm.lines.iter().filter(|line| writes(line, "")) {
            println!("    {line}");
        }
    }
    for arm in [&taken, &refused] {
        assert_eq!(arm.answered, expected);
        let panicked = arm.lines.iter().find(|line| line.contains("panicked"));
        assert_eq!(panicked, None);
    }
    for report in reports {
        let mut lines = refused.lines.iter();
        assert!(
            lines.any(|line| writes(line, report) && line.ends_with("(INJECTED)")),
            "the fault did not meet the line {report}"
        );
    }
}

/// A host whose store holds one memory of the workspace, written by a daemon that has stopped.
fn seeded_and_stopped() -> Host {
    let mut host = Host::new();
    host.start();
    // `start` answers once the daemon runs, which can be ahead of its store's open.
    let opened = host.search_status_within("open", Duration::from_secs(20));
    assert_eq!(opened, "open");
    host.seed("first", "alpha first memory");
    assert_eq!(host.found("alpha"), "complete, 1 results");
    host.stop();
    host
}

/// What `search status` and a Find say once the store's state reads `word` or `wait` has passed, and what they say
/// three seconds after the fault is lifted.
fn store_and_find(mut host: Host, mut trace: Trace, word: &str, wait: Duration) -> Arm {
    let mut answered = vec![host.search_status_within(word, wait), host.found("alpha")];
    trace.lift();
    std::thread::sleep(Duration::from_secs(3));
    answered.extend([host.search_status(), host.found("alpha")]);
    host.stop();
    let lines = trace.lines();
    Arm { answered, lines }
}

/// The line of a daemon that waits on a lease of the kernel store.
const HELD: [&str; 1] = ["daemon: kernel store lease held; "];

/// A start while the test holds the kernel store's lease, as a daemon that has not yet ended does. The lease is
/// released once the log has met the daemon's line of it.
fn start_behind_a_held_lease(refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let lease = std::fs::File::open(host.kernel_lease()).expect("the lease file");
    lease.lock().expect("the lease is free");
    let log = host.log();
    let trace = Trace::start(&mut host, &[log], refuse_log);
    trace.meets(&HELD);
    assert_eq!(host.search_status(), "unavailable/store_starting");
    drop(lease);
    store_and_find(host, trace, "open", Duration::from_secs(20))
}

/// A daemon that waits on a lease of the store that another process holds opens the store once the lease is free, and
/// serves the Find.
#[test]
fn a_start_behind_a_held_kernel_lease_opens_the_store_whether_or_not_the_log_takes_the_line() {
    hold(
        start_behind_a_held_lease,
        &["open", "complete, 1 results", "open", "complete, 1 results"],
        &HELD,
    );
}

/// The line of a daemon whose kernel store did not open.
const FAILED: [&str; 1] = ["daemon: kernel store open failed after "];

/// A start whose kernel store refuses every write, as on a full volume, with the log taking its writes or refusing
/// them too. A log that takes them is outside the trace, whose fault holds for each of its files.
fn start_on_a_kernel_store_that_refuses_writes(refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let mut paths = ["kernel.sqlite-wal", "kernel.sqlite"]
        .map(|file| host.kernel().join(file))
        .to_vec();
    if refuse_log {
        paths.push(host.log());
    }
    let trace = Trace::start(&mut host, &paths, true);
    if refuse_log {
        trace.meets(&FAILED);
    }
    let settled = "unavailable/store_unavailable";
    store_and_find(host, trace, settled, Duration::from_secs(15))
}

/// A daemon whose store did not open when it started reads `store_unavailable` until it is started again, and never
/// `store_starting`, the word of a store that is still opening.
#[test]
fn a_store_that_did_not_open_reads_unavailable_whether_or_not_the_log_takes_the_line() {
    hold(
        start_on_a_kernel_store_that_refuses_writes,
        &[
            "unavailable/store_unavailable",
            "unavailable, 0 results",
            "unavailable/store_unavailable",
            "unavailable, 0 results",
        ],
        &FAILED,
    );
}

/// The age of the two later commits at the clock of a plugin's gated reads. A daemon whose search lifecycle has ended
/// answers the reads `stale` where a commit it has not consumed is a minute old.
const LAG: Duration = Duration::from_secs(75);

/// The lines of the memory reviewer's worker and of the search lifecycle's loop at a start of the dev host.
const STARTING: [&str; 2] = [
    "daemon: memory_reviewer activation gate closed: ",
    "daemon: search lifecycle ",
];

/// A start with the kernel's lease free. Once the log has met both lines of [`STARTING`] the fault is lifted, so the
/// volume has space again; then two memories are committed, and a plugin's gated reads are sent at a clock [`LAG`]
/// ahead, until both are available or a daemon that lives has had its time.
fn start_and_work(refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let log = host.log();
    let mut trace = Trace::start(&mut host, &[log], refuse_log);
    assert_eq!(
        host.search_status_within("open", Duration::from_secs(20)),
        "open"
    );
    trace.meets(&STARTING);
    trace.lift();
    host.seed("second", "alpha second memory");
    host.seed("third", "alpha third memory");
    let clock = (SystemTime::now() + LAG).duration_since(UNIX_EPOCH);
    let clock = u64::try_from(clock.expect("a clock").as_millis()).expect("a clock");
    let mut answered = vec![host.found("alpha")];
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut gated = host.gated_reads(clock);
    while !gated.iter().all(|read| read.contains(": available")) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(500));
        gated = host.gated_reads(clock);
    }
    answered.extend(gated);
    answered.push(host.lifecycle_blocked());
    host.stop();
    let lines = trace.lines();
    Arm { answered, lines }
}

/// A daemon that started while its log refused writes, on a volume that has space again seconds later, serves a
/// plugin's gated reads behind two later commits: its search lifecycle lives through the line the log refused.
#[test]
fn a_daemon_started_while_its_log_refused_writes_serves_a_plugins_reads_once_space_is_freed() {
    hold(
        start_and_work,
        &[
            "complete, 3 results",
            "explicit_search: available, 3 memories",
            "auto_inject: available, 0 memories",
            "\"admission closed: runtime-manifest.json is absent\"",
        ],
        &STARTING,
    );
}

/// A file-size limit in bytes that every store and every ring's memory file of the host stands under.
const FILE_SIZE_LIMIT: u64 = 157_286_400;
const LOG_PAST_THE_LIMIT: u64 = 209_715_200;

/// A daemon that inherits a file-size limit its log stands past drops each log line and serves a Find and a plugin's
/// gated reads behind two later commits, and its search lifecycle reads its word.
///
/// The kernel sends `SIGXFSZ` with each refused line, and the signal's default action ends the process. This rejects a
/// host that leaves the default, or that ignores the signal in the gateway alone or in the launcher ahead of the
/// daemon's exec, and a daemon that lives while its search lifecycle ends at the refused line.
#[test]
fn a_daemon_started_with_its_log_past_a_file_size_limit_serves_a_find_and_a_plugins_reads() {
    let mut host = seeded_and_stopped();
    let log = host.log();
    let length = || std::fs::metadata(&log).expect("the log's length").len();
    assert!(length() > 0, "a start under no limit wrote no log line");
    // `stop` can answer ahead of the first daemon's last log line, so a copy takes the log's place and that line goes
    // to the old file.
    let grown = host.scratch.path().join("grown.log");
    std::fs::copy(&log, &grown).expect("the log is copied");
    let file = std::fs::OpenOptions::new().write(true).open(&grown);
    let resized = file.and_then(|file| file.set_len(LOG_PAST_THE_LIMIT));
    resized.expect("the log grows");
    std::fs::rename(&grown, &log).expect("the grown log takes the log's place");
    let (status, record) = host.start_under_a_file_size_limit(FILE_SIZE_LIMIT);
    assert_eq!(
        (status.code(), &record["state"]),
        (Some(0), &Value::from("running")),
        "start ended as {status} and answered {record}"
    );
    let opened = host.search_status_within("open", Duration::from_secs(20));
    assert_eq!(opened, "open");
    host.seed("second", "alpha second memory");
    host.seed("third", "alpha third memory");
    assert_eq!(host.found("alpha"), "complete, 3 results");
    let clock = (SystemTime::now() + LAG).duration_since(UNIX_EPOCH);
    let clock = u64::try_from(clock.expect("a clock").as_millis()).expect("a clock");
    let answers = || {
        let mut answered = host.gated_reads(clock);
        answered.push(host.lifecycle_blocked());
        answered
    };
    let expected = [
        "explicit_search: available, 3 memories",
        "auto_inject: available, 0 memories",
        "\"admission closed: runtime-manifest.json is absent\"",
    ];
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut answered = answers();
    while answered != expected && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(500));
        answered = answers();
    }
    assert_eq!(answered, expected);
    host.stop();
    assert_eq!(length(), LOG_PAST_THE_LIMIT, "the log took a line");
}

/// A `start` under a file-size limit of no byte meets the limit at the first file it writes, a file of the payload it
/// stages, and goes on to its record: the payload is refused, and no daemon starts.
///
/// `start` stands here for the subcommands outside `gateway` and the daemon's own start. This rejects a host that
/// ignores `SIGXFSZ` in those two alone: the signal ends its `start` at the refused write, with no record.
#[test]
fn a_start_whose_staged_payload_a_file_size_limit_refuses_answers_its_record() {
    let mut host = Host::new();
    let (status, record) = host.start_under_a_file_size_limit(0);
    assert_eq!(
        (status.code(), &record["state"], &record["reason"]),
        (
            Some(1),
            &Value::from("stopped"),
            &Value::from("native_payload_invalid")
        ),
        "start ended as {status} and answered {record}"
    );
}

/// A running daemon whose file-size limit refuses an artifact's payload write answers the Finish `unavailable` with
/// `store_unavailable`, as on a full device, and keeps the upload: the Finish sent again once the limit is lifted is
/// served, with no page sent again.
///
/// `prlimit` sets the limit on the daemon between the upload's one page and its Finish: 6 MiB, under the payload's
/// 8 MiB and above every file the daemon's stores write meanwhile. This rejects a daemon that discards the staged
/// upload at the refusal, whose second Finish finds no upload, and one whose store latches.
#[test]
fn a_finish_that_a_file_size_limit_refuses_keeps_the_upload_for_a_finish_behind_the_limit() {
    use daemon::kernel_route_fixtures as fixtures;
    const SESSION: &str = "writer";
    const UPLOAD: &str = "past-the-limit";
    const MIB: usize = 1024 * 1024;
    let mut host = seeded_and_stopped();
    host.start();
    let opened = host.search_status_within("open", Duration::from_secs(20));
    assert_eq!(opened, "open");
    let root = portable_gateway::unmapped_root(WORKSPACE);
    let payload = vec![b'x'; 8 * MIB];
    // The artifact names the memory domain, which the seeded memory made.
    let mut begin = fixtures::ingest_begin_request(&root, SESSION, UPLOAD, &payload, 1);
    begin["request"]["domain_id"] = fixtures::MEMORY_DOMAIN.into();
    let page = fixtures::ingest_page_request(&root, SESSION, UPLOAD, 0, &payload);
    let finish = fixtures::ingest_finish_request(&root, SESSION, UPLOAD);
    let runtime = tokio::runtime::Runtime::new().expect("a runtime");
    let (answered, served) = runtime.block_on(async {
        let (client, route) = host.plugin_route(SESSION).await;
        let mut answered = Vec::new();
        for request in [begin, page] {
            answered.push(state(&request_json(&client, route, request).await));
        }
        host.limit_file_size(Some(6 * MIB as u64));
        answered.push(state(&request_json(&client, route, finish.clone()).await));
        host.limit_file_size(None);
        let served = request_json(&client, route, finish).await;
        answered.push(state(&served));
        client.close().await.expect("the client closes");
        (answered, served)
    });
    assert_eq!(
        answered,
        [
            "available/none",
            "available/none",
            "unavailable/store_unavailable",
            "available/none"
        ]
    );
    assert_eq!(served["handle"]["digest"], fixtures::sha256_hex(&payload));
    host.stop();
}
