//! The shipped host, `eidnara-host`, while its log refuses every write, as on a full data volume, and under a file-size
//! limit.
//!
//! The daemon's standard output and standard error are one file on the data volume itself,
//! `<data root>/.eidnara-coordination/eidnara.log`. A report drops a line that the log refuses, and the task that
//! reports goes on to its next step. Each test of the full volume but the ignored one and the one of a new log starts the
//! host once with the log taking its writes and once with the log refusing them, and holds the second arm to what the
//! first answers. The test of a new log refuses a start the one call that would make it. The last three tests run under
//! a file-size limit, which `prlimit` sets: a daemon whose log stands past the limit, a `start`
//! whose staged payload the limit refuses, and a running daemon whose limit refuses an artifact's payload.
//!
//! The fault of the full volume is made by `strace`, which must be installed and allowed to trace: it refuses the calls
//! that write to the named files with `ENOSPC`. The host's `start` runs under `strace -f`, which follows the daemon
//! that `start` spawns. Ending `strace` lifts the fault, which is the volume with space freed. The ignored test
//! attaches to a running daemon instead, names the stores' files with or without the log, and in one of its three arms
//! gives `EIO`.
//!
//! Limits. The fault refuses every write to a named file (in one arm of the ignored test, each from a thread's fortieth
//! of one name on), also one in place, which a full volume of a block file system still takes. It names files by path,
//! so a file made under a path it does not name is not refused. The dev host has no runtime manifest, so its search
//! lifecycle stands at `admission closed` in every arm.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_full_volume_log -- --test-threads 1
//! ```

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use support::direct_host::request_json;
use support::gateway_process::{GatewayProcess, bind, find as find_line, gateway_command, put};
use support::log_time::text_of;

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
        self.try_seed(name, text).expect("a seeded memory");
    }

    /// One statement through the seeding mode: the key it was given, or what the mode's standard error said.
    fn try_seed(&self, name: &str, text: &str) -> Result<String, String> {
        let marker = self.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let output = gateway_command(&self.data, &["--seed", &put(WORKSPACE, name, text)])
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        let head: Value = serde_json::from_slice(&output.stdout).expect("a head");
        Ok(head["object_id"].as_str().expect("a key").to_owned())
    }

    /// A gateway process's Bind of the workspace and its Find of `query`: the report's outcome word, or Bind's
    /// refusal, and the count of results.
    fn found(&self, query: &str) -> String {
        let (outcome, keys) = self.find(query);
        format!("{outcome}, {} results", keys.len())
    }

    /// [`Host::found`] with the results' keys in place of their count.
    fn find(&self, query: &str) -> (String, Vec<String>) {
        let mut gateway = GatewayProcess::start(&self.data, &[]);
        let bound = gateway.exchange(&bind("b", WORKSPACE));
        let Some(handle) = bound["handle"].as_str() else {
            return (format!("Bind refused: {}", bound["refusal"]), Vec::new());
        };
        let answer = gateway.exchange(&find_line("f", handle, query));
        let outcome = answer["sources"][0]["outcome"].as_str();
        let results = answer["results"].as_array();
        let results =
            results.unwrap_or_else(|| panic!("a Find's answer holds its results: {answer}"));
        let keys = results
            .iter()
            .map(|result| result["key"].as_str().expect("a key").to_owned());
        (outcome.unwrap_or("no outcome").to_owned(), keys.collect())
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
                let kind = answer["state"]["kind"].as_str().unwrap_or("no state");
                let rows = answer["rows"].as_array();
                assert!(rows.is_some() || kind != "available", "no rows: {answer}");
                let rows = rows.into_iter().flatten();
                let memories = rows.filter(|row| row["decision"].is_object()).count();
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

/// A `strace` that refuses calls, or only records them. It writes one file for each thread, so no line is split.
struct Trace {
    child: Option<Child>,
    directory: PathBuf,
}

impl Trace {
    /// A `strace` of [`WRITES`] on `paths` that refuses each call as `fault` says, in the words of its `inject`
    /// expression behind the calls' names, and the directory it writes to.
    fn command(host: &Host, paths: &[PathBuf], fault: Option<&str>) -> (Command, PathBuf) {
        let directory = host.scratch.path().join("trace");
        std::fs::create_dir(&directory).expect("the trace's directory");
        let mut command = Command::new(strace());
        // With `-I 2` a fatal signal ends `strace` between two calls, so ending it detaches every process it follows.
        command.args(["-I", "2", "-f", "-ff", "-qq", "-s", "400", "-o"]);
        command.arg(directory.join("thread"));
        command.args(["-e", &format!("trace={WRITES}")]);
        if let Some(fault) = fault {
            command.args(["-e", &format!("inject={WRITES}:{fault}")]);
        }
        for path in paths {
            command.arg("-P").arg(path);
        }
        command.stdin(Stdio::null()).stdout(Stdio::null());
        (command, directory)
    }

    /// Runs the host's `start` under a trace of `paths`, and refuses each call with `ENOSPC` where `refuse` says so.
    /// The trace follows the daemon that `start` spawns; this waits until `status` reads a running daemon.
    fn start(host: &mut Host, paths: &[PathBuf], refuse: bool) -> Self {
        let (mut command, directory) = Self::command(host, paths, refuse.then_some("error=ENOSPC"));
        command.arg(BIN).args(host.start_args());
        host.environment(&mut command);
        let mut trace = Self {
            child: Some(command.spawn().expect("strace starts")),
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

    /// Attaches to the host's running daemon with `fault`, and waits until each of its threads is traced.
    fn attach(host: &Host, paths: &[PathBuf], fault: &str) -> Self {
        let (mut command, directory) = Self::command(host, paths, Some(fault));
        let daemon = host.pid();
        let child = command
            .args(["-p", &daemon.to_string()])
            .spawn()
            .expect("strace starts");
        let tracer = format!("TracerPid:\t{}\n", child.id());
        let mut trace = Self {
            child: Some(child),
            directory,
        };
        let deadline = Instant::now() + Duration::from_secs(30);
        let traced = || {
            let mut threads = std::fs::read_dir(format!("/proc/{daemon}/task")).expect("threads");
            // A thread that ended between the listing and the read is none of the daemon's any more.
            threads.all(|thread| {
                std::fs::read_to_string(thread.expect("a thread").path().join("status"))
                    .map_or(true, |status| status.contains(&tracer))
            })
        };
        while !traced() {
            let ended = trace.child.as_mut().map(Child::try_wait);
            assert!(matches!(ended, Some(Ok(None))), "strace ended: {ended:?}");
            assert!(Instant::now() < deadline, "strace did not attach");
            std::thread::sleep(Duration::from_millis(50));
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
    let text = line.strip_prefix("write(2, \"").and_then(text_of);
    text.is_some_and(|text| text.starts_with(report)) && line.contains(") = ")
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
/// three seconds after the fault is lifted, or later where the state takes longer to read `then`.
fn store_and_find(mut host: Host, mut trace: Trace, word: &str, wait: Duration, then: &str) -> Arm {
    let mut answered = vec![host.search_status_within(word, wait), host.found("alpha")];
    trace.lift();
    std::thread::sleep(Duration::from_secs(3));
    let settled = host.search_status_within(then, Duration::from_secs(20));
    answered.extend([settled, host.found("alpha")]);
    host.stop();
    let lines = trace.lines();
    Arm { answered, lines }
}

/// The line of a daemon that waits on a lease of the kernel store.
const HELD: [&str; 1] = ["daemon: kernel store lease held; "];

/// A start while the test holds the kernel store's lease, as a daemon that has not yet ended does. The lease is
/// released once the log has met the daemon's line of it. The daemon then tells once of the store that opened behind
/// its wait, which the trace of the log's writes holds.
fn start_behind_a_held_lease(refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let lease = std::fs::File::open(host.kernel_lease()).expect("the lease file");
    lease.lock().expect("the lease is free");
    let log = host.log();
    let trace = Trace::start(&mut host, &[log], refuse_log);
    trace.meets(&HELD);
    assert_eq!(host.search_status(), "unavailable/store_starting");
    drop(lease);
    trace.meets(&["daemon: kernel store opened after "]);
    let arm = store_and_find(host, trace, "open", Duration::from_secs(20), "open");
    let opened = |line: &&String| writes(line, "daemon: kernel store opened after ");
    assert_eq!(
        arm.lines.iter().filter(opened).count(),
        1,
        "one line of the store that opened behind its wait on a lease"
    );
    arm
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

/// The line of a daemon that tries its kernel store's open again.
const ATTEMPTED: [&str; 1] = ["daemon: kernel store open attempt failed: "];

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
        trace.meets(&ATTEMPTED);
    } else {
        // The daemon hands the line to a thread that writes it, so the log is read until the line stands in it.
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let log = std::fs::read_to_string(host.log()).expect("the log");
            if (log.lines().filter_map(text_of)).any(|text| text.starts_with(ATTEMPTED[0])) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "no line of an open that is tried again: {log}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    // The first attempt has ended behind its line, so a further refused write of the store's files is a later one's.
    let refused = || {
        let of_the_store =
            |line: &&String| line.ends_with("(INJECTED)") && !line.starts_with("write(2, ");
        trace.lines().iter().filter(of_the_store).count()
    };
    let first = refused();
    let deadline = Instant::now() + Duration::from_secs(30);
    while refused() == first {
        assert!(
            Instant::now() < deadline,
            "no later attempt met the refused writes"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let tried = "unavailable/store_starting";
    let arm = store_and_find(host, trace, tried, Duration::from_secs(15), "open");
    if refuse_log {
        let told = arm.lines.iter().filter(|line| writes(line, ATTEMPTED[0]));
        assert_eq!(
            told.count(),
            1,
            "the line stands for the first attempt alone"
        );
    }
    arm
}

/// A daemon whose store refuses writes when it starts tries the open again, reads `store_starting` meanwhile, and
/// serves the Find once the volume has space. Its log tells of the first attempt alone.
#[test]
fn a_store_that_refuses_writes_for_a_while_opens_once_they_land_whether_or_not_the_log_takes_the_line()
 {
    hold(
        start_on_a_kernel_store_that_refuses_writes,
        &[
            "unavailable/store_starting",
            "unavailable, 0 results",
            "open",
            "complete, 1 results",
        ],
        &ATTEMPTED,
    );
}

/// The line of a daemon whose kernel store did not open.
const FAILED: [&str; 1] = ["daemon: kernel store open failed after "];

/// A start whose kernel store's file is no database, which ends the open at its first attempt. The store's own bytes
/// stand in the file again behind that, so an open that went on trying would open it.
fn start_on_a_kernel_store_that_is_no_database(refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let store = host.kernel().join("kernel.sqlite");
    let bytes = std::fs::read(&store).expect("the store's bytes");
    std::fs::write(&store, [0x5a; 8192]).expect("the store's file");
    let log = host.log();
    let trace = Trace::start(&mut host, &[log], refuse_log);
    trace.meets(&FAILED);
    if !refuse_log {
        let log = std::fs::read_to_string(host.log()).expect("the log");
        let named = format!(": {store:?}");
        assert!(
            (log.lines().filter_map(text_of))
                .any(|text| text.starts_with(FAILED[0]) && text.contains(&named)),
            "no line of a failed open names {store:?}: {log}"
        );
    }
    std::fs::write(&store, bytes).expect("the store's bytes");
    let settled = "unavailable/store_unsupported";
    store_and_find(host, trace, settled, Duration::from_secs(15), settled)
}

/// A daemon whose store did not open when it started reads `unavailable` until it is started again, and never
/// `store_starting`, the word of a store that is still opening.
#[test]
fn a_store_that_did_not_open_reads_unavailable_whether_or_not_the_log_takes_the_line() {
    hold(
        start_on_a_kernel_store_that_is_no_database,
        &[
            "unavailable/store_unsupported",
            "unavailable, 0 results",
            "unavailable/store_unsupported",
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

impl Host {
    /// The host's own probe of its data root.
    fn probe(&self) -> host_runtime::LifecycleProbe {
        let freshness = host_runtime::ProbeFreshness::default();
        host_runtime::probe_lifecycle(Some(&self.data), &freshness).expect("a probe")
    }

    /// The daemon's process id, from the lifecycle record that the probe accepts.
    fn pid(&self) -> i32 {
        let record = self.probe().record.expect("the lifecycle record");
        i32::try_from(record.pid).expect("a process id")
    }

    /// Ends the daemon by `SIGKILL`, so that it does no work at its end, and waits until nobody holds its data root:
    /// a killed process that nobody has reaped holds none.
    fn kill(&self) {
        let process = rustix::process::Pid::from_raw(self.pid()).expect("a process id");
        rustix::process::kill_process(process, rustix::process::Signal::KILL).expect("the kill");
        let deadline = Instant::now() + Duration::from_secs(10);
        while self.probe().state != host_runtime::LifecycleState::Stopped {
            assert!(Instant::now() < deadline, "the daemon outlived its kill");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Waits until the kernel block of `host.status` carries `refused` as `commit_refused_for_storage`, for at most one
    /// health poll of the host and a margin for the traced daemon, and holds the block's cause to `cause`.
    fn reads_refused(&self, refused: bool, cause: &Value) {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        let deadline = Instant::now() + HEALTH_POLL + Duration::from_secs(15);
        loop {
            let status = runtime.block_on(async {
                let client = host_runtime::Client::connect(self.connection_file())
                    .await
                    .expect("a client connects");
                let status = client.host_status().await.expect("host.status answers");
                client.close().await.expect("the client closes");
                status
            });
            let kernel = &status.metrics["components"]["context"]["metrics"]["kernel"];
            if kernel["commit_refused_for_storage"] == refused {
                assert_eq!(&kernel["commit_refusal_cause"], cause, "{kernel}");
                return;
            }
            assert!(
                Instant::now() < deadline,
                "commit_refused_for_storage never read {refused}: {kernel}"
            );
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Holds `status` to a running, healthy result with exit 0 whose query was answered, and its check
    /// `readiness.kernel` to `kernel`.
    fn status_reads(&self, kernel: &Value) {
        let (code, record) = self.run(&["status"]);
        let words = [&record["state"], &record["ok"], &record["reason"]];
        assert_eq!(words, [&json!("running"), &json!(true), &json!("healthy")]);
        let checks = record["checks"].as_array().expect("the checks");
        let of = |id: &str| checks.iter().find(|check| check["id"] == id);
        let check = of("readiness.kernel");
        assert_eq!(of("readiness.transport"), None, "the query had no answer");
        assert_eq!((code, check.unwrap_or(&Value::Null)), (0, kernel));
    }

    /// The log's lines of the kernel store's refused commits, once the log holds two of them or five seconds
    /// have passed.
    fn refusal_lines(&self) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let log = std::fs::read(self.log()).expect("the log");
            let log = String::from_utf8_lossy(&log);
            let ours = |line: &&str| {
                [REFUSED, LANDED]
                    .iter()
                    .any(|start| line.starts_with(start))
            };
            let lines: Vec<String> = (log.lines().filter_map(text_of))
                .filter(ours)
                .map(str::to_owned)
                .collect();
            if lines.len() >= 2 || Instant::now() >= deadline {
                return lines;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// How often the host asks the daemon for its health, which `host.status` answers from.
const HEALTH_POLL: Duration = Duration::from_secs(30);

/// What the lines of the first refused commit and of the first commit behind it start with.
const REFUSED: &str = "daemon: kernel store refused a commit for storage (";
const LANDED: &str = "daemon: kernel store takes commits again, ";

/// A commit that meets a full volume on a running daemon. Its caller is told that its outcome is unknown, and nothing
/// acknowledged is lost: behind a `SIGKILL` and a start the store serves each acknowledged memory and no other. The
/// refused statement was sent again and acknowledged by then, so this does not show it absent behind a restart, which
/// `crates/kernel/tests/kernel_refused_commit.rs` holds. The daemon commits again once the fault is lifted, with no
/// restart.
///
/// Three arms refuse writes of the kernel store's and the memory store's files; the artifact store's files are made under
/// new names, which `strace` cannot name ahead, and stand outside the fault. The first gives `ENOSPC` from each
/// thread's first call of a name, the second from its fortieth, wherever in the commit that falls, and the third `EIO`
/// from the first. In the first and the third `host.status` says within one health poll that the store refused a commit,
/// and why, and `status` warns beside a healthy verdict; behind the first resend both read healthy. The first arm
/// refuses the log's first line too, which ends no task; the third leaves the log out of the fault, and the log keeps
/// both lines.
#[test]
#[ignore = "attaches strace to a running daemon, which needs a ptrace scope of 0, and no run has shown the hosted \
            image's; by hand: cargo test --locked -p daemon --test portable_gateway_full_volume_log -- --ignored \
            --test-threads 1"]
fn a_commit_met_by_a_full_volume_is_reported_and_nothing_acknowledged_is_lost() {
    for (fault, cause, log_refused) in [
        ("error=ENOSPC:when=1+", Some("no_space"), true),
        ("error=ENOSPC:when=40+", None, true),
        ("error=EIO:when=1+", Some("io_error"), false),
    ] {
        println!("{fault}");
        let mut host = Host::new();
        host.start();
        let opened = host.search_status_within("open", Duration::from_secs(20));
        assert_eq!(opened, "open");
        let mut acknowledged = vec![host.try_seed("first", "alpha first memory").expect("a key")];
        let kernel = host.kernel();
        let mut paths = vec![
            kernel.join("kernel.sqlite-wal"),
            kernel.join("kernel.sqlite"),
            host.data.join("eidnara/context/store.db"),
            host.data.join("eidnara/context/store.db-wal"),
        ];
        if log_refused {
            paths.push(host.log());
        }
        // The fault holds for each thread from its own attach, ahead of the last one's.
        let attached = SystemTime::now();
        let mut trace = Trace::attach(&host, &paths, fault);
        let during = host.try_seed("second", "alpha second memory");
        let said = during.expect_err("the commit met the fault");
        assert!(said.contains("outcome unknown"), "{said}");
        assert_eq!(host.found("alpha"), "complete, 1 results");
        if let Some(cause) = cause {
            host.reads_refused(true, &json!(cause));
            host.status_reads(&json!({
                "id": "readiness.kernel",
                "status": "warn",
                "reason": "kernel_commit_refused_for_storage",
                "remediation": "inspect_storage",
            }));
        }
        if log_refused && cause.is_some() {
            trace.meets(&[REFUSED]);
        }
        trace.lift();
        let lifted = SystemTime::now();
        let refused = trace.lines();
        let injected = |line: &&String| line.ends_with("(INJECTED)");
        assert!(refused.iter().any(|line| injected(&line)));
        assert_eq!(refused.iter().find(|line| line.contains("panicked")), None);
        if log_refused && cause.is_some() {
            let mut dropped = refused.iter().filter(injected);
            assert!(
                dropped.any(|line| writes(line, REFUSED)),
                "the log took the line"
            );
        }

        let mut resend = |name, text| acknowledged.push(host.try_seed(name, text).expect("a key"));
        resend("second", "alpha second memory");
        if cause.is_some() {
            host.reads_refused(false, &Value::Null);
            host.status_reads(&Value::Null);
        }
        let lines = if log_refused {
            Vec::new()
        } else {
            host.refusal_lines()
        };
        resend("third", "alpha third memory");
        assert_eq!(host.found("alpha"), "complete, 3 results");
        if !log_refused {
            println!("{lines:#?}");
            assert_eq!(host.refusal_lines(), lines, "one line at each end");
            let cause = cause.expect("a cause");
            let first = format!("{REFUSED}{cause}); inspect the data volume");
            assert_eq!(lines.len(), 2, "{lines:?}");
            assert_eq!(lines[0], first);
            // The daemon's own commits can be refused beside the test's, so the count is at least one.
            let second = lines[1].strip_prefix(LANDED).expect("the second line");
            let (count, rest) = second
                .split_once(" refused for storage since ")
                .expect("a count");
            assert!(count.parse::<u64>().expect("a count") >= 1, "{lines:?}");
            let first_at = rest
                .strip_suffix("; no restart is needed")
                .expect("the tail");
            let first_at = chrono::DateTime::parse_from_rfc3339(first_at).expect("a time");
            let first_at = SystemTime::from(first_at) + Duration::from_millis(1);
            assert!((attached..lifted).contains(&first_at), "{lines:?}");
        }

        host.kill();
        host.start();
        let opened = host.search_status_within("open", Duration::from_secs(20));
        assert_eq!(opened, "open");
        let (outcome, mut served) = host.find("alpha");
        host.stop();
        assert_eq!(outcome, "complete");
        served.sort();
        acknowledged.sort();
        assert_eq!(
            served, acknowledged,
            "what is served is what was acknowledged"
        );
    }
}

/// A start that finds its log full and can make no new one, as on a volume that the log has filled, goes on in the full
/// log at its old place.
///
/// `strace` follows the start alone. The start's first open of the log's path finds the log full, and the second, which
/// would make the new one, is refused with `ENOSPC`. This rejects a start that ends with that refusal, and one that goes
/// on and leaves no log at the path.
#[test]
fn a_start_that_finds_its_log_full_and_can_make_no_new_one_goes_on_in_it() {
    let mut host = seeded_and_stopped();
    let log = host.log();
    let file = std::fs::OpenOptions::new().write(true).open(&log);
    let resized = file.and_then(|file| file.set_len(LOG_PAST_THE_LIMIT));
    resized.expect("the log grows");
    let inode = || std::fs::metadata(&log).expect("the log").ino();
    let full = inode();
    let trace = host.scratch.path().join("start.trace");
    let mut start = Command::new(strace());
    start.args(["-qq", "-e", "trace=openat"]);
    start.args(["-e", "inject=openat:error=ENOSPC:when=2"]);
    start.arg("-P").arg(&log).arg("-o").arg(&trace);
    start.arg(BIN).args(host.start_args()).stdin(Stdio::null());
    host.environment(&mut start);
    host.running = true;
    let output = start.output().expect("strace runs the start");
    let record: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    let opens = std::fs::read_to_string(&trace).expect("the trace");
    assert_eq!(
        (output.status.code(), &record["state"]),
        (Some(0), &Value::from("running")),
        "start answered {record} behind {opens}"
    );
    assert_eq!(opens.matches("(INJECTED)").count(), 1, "{opens}");
    assert_eq!(inode(), full, "another log is at the path");
    assert!(!log.with_extension("log.1").exists());
    host.stop();
}

/// A file-size limit in bytes that every store and every ring's memory file of the host stands under.
const FILE_SIZE_LIMIT: u64 = 157_286_400;
const LOG_PAST_THE_LIMIT: u64 = 209_715_200;

/// A daemon that inherits a file-size limit its log stands past drops each log line and serves a Find and a plugin's
/// gated reads behind two later commits, and its search lifecycle reads its word.
///
/// A directory at the place of the older log keeps the start from setting the full one aside.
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
    std::fs::create_dir(log.with_extension("log.1")).expect("the older log's place is taken");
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
