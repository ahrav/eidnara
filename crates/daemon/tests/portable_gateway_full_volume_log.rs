//! An outside seat's probe (h48, attack, hardening), on 5a480bcd0 of the default branch: the shipped host,
//! `eidnara-host`, a debug build started in dev mode on a data root of its own as `lifecycle_cli.rs` starts it,
//! while its data volume takes no write.
//!
//! The daemon's standard output and standard error are one file on the data volume itself,
//! `<data root>/.eidnara-coordination/eidnara.log`. The memory store's open reports through
//! `host_runtime::stderr_line`, which drops a line it cannot write. The kernel store's open, the memory reviewer's
//! worker and the search lifecycle's loop report through `eprintln!`, which panics when its write fails, so on a
//! full volume the report ends the task that makes it, ahead of the step the task takes next.
//!
//! The fault is made by `strace`, as the outside seats h08 and h27 made theirs: it refuses the named system calls
//! on the named files with `ENOSPC`. A start under the fault runs the host's `start` under `strace -f`, which
//! follows the daemon that `start` spawns; a fault on a running daemon attaches to it. Ending `strace` lifts the
//! fault, which is the volume with space freed. `strace` must be installed and allowed to trace.
//!
//! Each test runs one arm with the log taking its writes and one with the log refusing them, and holds the second
//! to what the first shows. A test prints what each arm answered and each line the daemon tried to write to its
//! log, the panic's own message among them.
//!
//! Limits. The fault refuses every write to a named file, also one in place, which a full volume of a block file
//! system still takes; a line that fits the log's last block is written there until that block is full. The fault
//! names files that exist when it is set, so a file made under a new name later is not refused. The dev host has
//! no runtime manifest, so its search lifecycle stands at `admission closed` in every arm.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_full_volume_log -- --nocapture --test-threads 1
//! ```

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h48";

/// The calls that write to a file or change its length.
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

    /// One command of the host under the data root, in an environment that holds nothing else.
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", &self.data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }

    /// Runs one command and answers its exit status and its record.
    fn run(&self, args: &[&str]) -> (i32, Value) {
        let output = (self.command(args).stdin(Stdio::null()).output()).expect("eidnara-host runs");
        let record = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        (output.status.code().unwrap_or(-1), record)
    }

    fn start_args(&self) -> Vec<String> {
        let payload = self.scratch.path().join("payload");
        vec![
            "start".to_owned(),
            "--payload-dir".to_owned(),
            payload.to_str().expect("a UTF-8 path").to_owned(),
        ]
    }

    /// Runs `start` and holds it to a running daemon.
    fn start(&mut self) {
        let args = self.start_args();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let (status, record) = self.run(&args);
        assert_eq!(
            (status, &record["state"]),
            (0, &Value::from("running")),
            "start answered {record}"
        );
        self.running = true;
    }

    fn stop(&mut self) {
        let (status, record) = self.run(&["stop"]);
        assert_eq!(status, 0, "stop answered {record}");
        self.running = false;
    }

    /// The state and the reason of the host's `status`.
    fn status(&self) -> String {
        let (_, record) = self.run(&["status"]);
        let word = |name: &str| record[name].as_str().unwrap_or("none").to_owned();
        format!("{}/{}", word("state"), word("reason"))
    }

    /// What `search status` says of the kernel store: `open` once the store is open, and else the kernel's state
    /// and reason.
    fn search_status(&self) -> String {
        let (_, record) = self.run(&["search", "status"]);
        if record["kind"] == "status" {
            return "open".to_owned();
        }
        let word = |name: &str| record["state"][name].as_str().unwrap_or("none").to_owned();
        format!("{}/{}", word("kind"), word("reason"))
    }

    /// Waits until `search status` starts with `word`, for at most `wait`, and answers what it says then.
    fn search_status_within(&self, word: &str, wait: Duration) -> String {
        let deadline = Instant::now() + wait;
        loop {
            let said = self.search_status();
            if said.starts_with(word) || Instant::now() >= deadline {
                return said;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// The daemon's process id, from the host's lifecycle record.
    fn pid(&self) -> u32 {
        let path = self.data.join("eidnara/run/host-lifecycle.json");
        let record: Value =
            serde_json::from_slice(&std::fs::read(path).expect("the record")).expect("a record");
        u32::try_from(record["pid"].as_u64().expect("a process id")).expect("a process id")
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

    /// One statement through the seeding mode: the head it printed, or what its standard error said.
    fn seed(&self, name: &str, text: &str) -> Result<Value, String> {
        let marker = self.data.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let memory = json!({"category": "FACT", "summary": text, "rationale": "",
            "source_kind": "assistant", "lineage": "eidnara_memory"});
        let statement =
            json!({"workspace": WORKSPACE, "write": {"put": {"name": name, "memory": memory}}});
        let output = self
            .command(&["gateway", "--seed", &statement.to_string()])
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        if output.status.success() {
            serde_json::from_slice(&output.stdout).map_err(|cause| cause.to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        }
    }

    /// A gateway process's Bind of the workspace and its Find of `query`: the report's outcome word, or what took
    /// its place, and the results' keys. Each answer is waited for at most thirty seconds.
    fn find(&self, query: &str) -> (String, Vec<String>) {
        let mut child = self
            .command(&["gateway"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("eidnara-host gateway starts");
        let mut input = child.stdin.take().expect("standard input");
        let output = child.stdout.take().expect("standard output");
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut exchange = |request: Value| -> Option<Value> {
            let mut line = request.to_string().into_bytes();
            line.push(b'\n');
            input.write_all(&line).and_then(|()| input.flush()).ok()?;
            let answer = answers.recv_timeout(Duration::from_secs(30)).ok()?;
            serde_json::from_str(&answer).ok()
        };
        let bound = exchange(json!({"bind": {"request_id": "b", "versions": [1],
            "workspace": WORKSPACE, "principal": "p-1", "host_session": "s-1",
            "sources": ["memory"], "operations": ["find", "read"]}}));
        let none = Vec::new();
        let said = match bound
            .as_ref()
            .map(|bound| (&bound["handle"], &bound["refusal"]))
        {
            None => ("no answer to Bind".to_owned(), none),
            Some((Value::String(handle), _)) => {
                let answer = exchange(json!({"find": {"request_id": "f", "handle": handle,
                    "query": query, "sources": ["memory"], "limit": 32, "deadline_ms": 5000}}));
                match answer {
                    None => ("no answer to Find".to_owned(), none),
                    Some(answer) => {
                        let outcome = answer["sources"][0]["outcome"].as_str();
                        let keys = answer["results"].as_array().into_iter().flatten();
                        (
                            outcome.unwrap_or("no outcome").to_owned(),
                            keys.filter_map(|result| result["key"].as_str())
                                .map(str::to_owned)
                                .collect(),
                        )
                    }
                }
            }
            Some((_, refusal)) => (format!("Bind refused: {refusal}"), none),
        };
        drop(input);
        let _ = child.kill();
        let _ = child.wait();
        said
    }

    /// [`Host::find`] as one line: the outcome word and the count of results.
    fn found(&self, query: &str) -> String {
        let (outcome, keys) = self.find(query);
        format!("{outcome}, {} results", keys.len())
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

/// A `strace` that refuses calls with `ENOSPC`, or only records them. It writes one file for each thread, so no
/// line is split.
struct Trace {
    child: Option<Child>,
    prefix: PathBuf,
}

impl Trace {
    /// The options every trace takes: `calls` on `paths`, recorded under `name`, and refused for the calls `when`
    /// counts where it is given, such as `1+` for every call and `40+` for a thread's fortieth call and each later.
    /// A fatal signal ends `strace` between two calls, so that ending it detaches every process it follows.
    fn options(
        host: &Host,
        name: &str,
        calls: &str,
        paths: &[PathBuf],
        when: Option<&str>,
    ) -> Command {
        let mut command = Command::new(strace());
        command.args(["-I", "2", "-f", "-ff", "-qq", "-s", "400", "-o"]);
        command.arg(host.scratch.path().join(name));
        command.arg("-e").arg(format!("trace={calls}"));
        if let Some(when) = when {
            command
                .arg("-e")
                .arg(format!("inject={calls}:error=ENOSPC:when={when}"));
        }
        for path in paths {
            command.arg("-P").arg(path);
        }
        command.stdin(Stdio::null()).stderr(Stdio::null());
        command
    }

    /// Runs the host's `start` under the trace, which follows the daemon that `start` spawns, and waits until
    /// `status` reads a running daemon.
    fn start(
        host: &mut Host,
        name: &str,
        calls: &str,
        paths: &[PathBuf],
        when: Option<&str>,
    ) -> Self {
        let mut command = Self::options(host, name, calls, paths, when);
        command
            .arg(BIN)
            .args(host.start_args())
            .env_clear()
            .env("XDG_DATA_HOME", &host.data)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdout(Stdio::null());
        let child = command.spawn().expect("strace starts");
        host.running = true;
        let deadline = Instant::now() + Duration::from_secs(60);
        while !host.status().starts_with("running/") {
            assert!(Instant::now() < deadline, "the traced start gave no daemon");
            std::thread::sleep(Duration::from_millis(250));
        }
        Self {
            child: Some(child),
            prefix: host.scratch.path().join(name),
        }
    }

    /// Attaches to the host's running daemon and waits for the attach to reach each of its threads.
    fn attach(host: &Host, name: &str, calls: &str, paths: &[PathBuf], when: Option<&str>) -> Self {
        let mut command = Self::options(host, name, calls, paths, when);
        command.arg("-p").arg(host.pid().to_string());
        let mut child = command
            .stdout(Stdio::null())
            .spawn()
            .expect("strace starts");
        std::thread::sleep(Duration::from_millis(1500));
        let ended = child.try_wait().expect("strace is waited for");
        assert!(ended.is_none(), "strace did not attach: {ended:?}");
        Self {
            child: Some(child),
            prefix: host.scratch.path().join(name),
        }
    }

    /// Ends `strace`, which detaches and so lifts the fault, and answers every line the trace wrote.
    fn lift(&mut self) -> Vec<String> {
        let Some(mut child) = self.child.take() else {
            return Vec::new();
        };
        let _ = Command::new("kill")
            .args(["-INT", &child.id().to_string()])
            .status();
        let deadline = Instant::now() + Duration::from_secs(10);
        while child.try_wait().ok().flatten().is_none() {
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let name = self.prefix.file_name().expect("a name").to_string_lossy();
        let mut lines = Vec::new();
        let directory = self.prefix.parent().expect("a directory");
        for entry in std::fs::read_dir(directory).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().starts_with(&*name) {
                let text = std::fs::read(entry.path()).unwrap_or_default();
                lines.extend(String::from_utf8_lossy(&text).lines().map(str::to_owned));
            }
        }
        lines
    }
}

impl Drop for Trace {
    fn drop(&mut self) {
        self.lift();
    }
}

/// The lines of a trace that are a write to standard output or standard error, which are the daemon's log.
fn log_writes(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter(|line| line.starts_with("write(1, ") || line.starts_with("write(2, "))
        .map(|line| line.chars().take(330).collect())
        .collect()
}

/// How many of a trace's lines hold a panic's message.
fn panics(lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|line| line.contains("panicked at"))
        .count()
}

/// How many of a trace's lines are a call that the trace refused.
fn refused(lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|line| line.contains("(INJECTED)"))
        .count()
}

/// A host whose store holds one memory of the workspace, written by a daemon that has stopped.
fn seeded_and_stopped() -> Host {
    let mut host = Host::new();
    host.start();
    host.seed("first", "alpha first memory")
        .expect("a seeded memory");
    assert_eq!(host.found("alpha"), "complete, 1 results");
    host.stop();
    host
}

/// What one arm of a start showed.
struct Arm {
    /// What `search status` said of the kernel store once the arm had waited for it.
    store: String,
    /// A gateway's Find of the seeded memory then.
    find: String,
    /// The host's `status` then.
    status: String,
    /// `search status` and the Find again, three seconds after the fault was lifted.
    after: (String, String),
    /// Every line of the trace.
    lines: Vec<String>,
}

impl Arm {
    fn said(&self, name: &str) {
        println!("{name}:");
        println!("  search status: {}", self.store);
        println!("  Find through a gateway: {}", self.find);
        println!("  status: {}", self.status);
        println!(
            "  behind the lifted fault: search status: {}; Find: {}",
            self.after.0, self.after.1
        );
        println!(
            "  calls refused: {}; panics: {}; the writes to the log:",
            refused(&self.lines),
            panics(&self.lines)
        );
        for line in log_writes(&self.lines) {
            println!("    {line}");
        }
    }

    /// What a host and a caller see of the arm: the store's state and the Find, during and behind the fault.
    fn seen(&self) -> [&str; 4] {
        [&self.store, &self.find, &self.after.0, &self.after.1]
    }
}

/// A start while another process holds the kernel store's lease for six seconds, as a daemon that has not yet
/// ended does. The arm waits up to twenty seconds behind the release for the store to open.
fn start_behind_a_held_lease(name: &str, refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let mut holder = Command::new("flock")
        .arg("-x")
        .arg(host.kernel_lease())
        .args(["-c", "sleep 6"])
        .spawn()
        .expect("flock runs");
    std::thread::sleep(Duration::from_millis(500));
    let log = host.log();
    let mut trace = Trace::start(&mut host, name, "write", &[log], refuse_log.then_some("1+"));
    println!(
        "{name}: while the lease is held, search status: {}",
        host.search_status()
    );
    holder.wait().expect("the holder ends");
    let store = host.search_status_within("open", Duration::from_secs(20));
    let find = host.found("alpha");
    let status = host.status();
    let lines = trace.lift();
    std::thread::sleep(Duration::from_secs(3));
    let after = (host.search_status(), host.found("alpha"));
    host.stop();
    Arm {
        store,
        find,
        status,
        after,
        lines,
    }
}

/// The contract's deployment section: a daemon that waits on a lease of the store that another process holds "may
/// still open the store". With the log taking its writes the daemon writes `daemon: kernel store lease held;
/// waiting up to 60s for predecessor exit`, opens the store within seconds of the release, and serves the Find.
/// With the log refusing its writes, as on a full volume, that line's `eprintln!` in
/// `KernelOpenCoordinator::open` panics the task that opens the store: the store's state stays `store_starting`
/// for the life of the process, also once the fault is lifted, every Find answers `unavailable`, and `status`
/// reads `running/healthy`.
#[test]
fn a_start_behind_a_held_kernel_lease_opens_the_store_whether_or_not_the_log_takes_the_line() {
    let control = start_behind_a_held_lease("lease-control", false);
    control.said("the log takes its writes");
    assert!(control.store.starts_with("open"), "{}", control.store);
    assert_eq!(control.find, "complete, 1 results");
    assert_eq!(panics(&control.lines), 0);

    let fault = start_behind_a_held_lease("lease-fault", true);
    fault.said("the log refuses its writes");
    assert_eq!(
        fault.seen(),
        control.seen(),
        "the daemon whose log refused the line never opened its store; panics in its trace: {}",
        panics(&fault.lines)
    );
}

/// A start whose kernel store refuses every write, as on a full volume, with the log taking its writes or
/// refusing them too. The arm waits up to fifteen seconds for the store's state to settle.
fn start_on_a_kernel_store_that_refuses_writes(name: &str, refuse_log: bool) -> Arm {
    let mut host = seeded_and_stopped();
    let mut paths = vec![
        host.kernel().join("kernel.sqlite-wal"),
        host.kernel().join("kernel.sqlite"),
    ];
    if refuse_log {
        paths.push(host.log());
    }
    let mut trace = Trace::start(&mut host, name, WRITES, &paths, Some("1+"));
    let settled = "unavailable/store_unavailable";
    let store = host.search_status_within(settled, Duration::from_secs(15));
    let find = host.found("alpha");
    let status = host.status();
    let lines = trace.lift();
    std::thread::sleep(Duration::from_secs(3));
    let after = (host.search_status(), host.found("alpha"));
    host.stop();
    Arm {
        store,
        find,
        status,
        after,
        lines,
    }
}

/// The contract's deployment section: a daemon whose store did not open when it started answers `unavailable`
/// until it is started again, and an operator sees it "as a line of the daemon's log that says the store's open
/// failed". With the log taking its writes the kernel's state settles at `store_unavailable` and the log holds
/// `daemon: kernel store open failed after …: kernel store I/O failed`. With the log refusing its writes too, that
/// line's `eprintln!` panics the task ahead of its `mark_unavailable`: the state stays `store_starting`, the word
/// of a store that is still opening, for the life of the process, and the log holds no line.
#[test]
fn a_store_that_did_not_open_reads_unavailable_whether_or_not_the_log_takes_the_line() {
    let control = start_on_a_kernel_store_that_refuses_writes("refused-control", false);
    control.said("the kernel store refuses its writes, the log takes them");
    assert_eq!(control.store, "unavailable/store_unavailable");
    assert_eq!(control.find, "unavailable, 0 results");

    let fault = start_on_a_kernel_store_that_refuses_writes("refused-fault", true);
    fault.said("the kernel store and the log refuse their writes");
    assert_eq!(
        fault.seen(),
        control.seen(),
        "the store that did not open reads as one that is still opening; panics in its trace: {}",
        panics(&fault.lines)
    );
}

impl Host {
    /// What `search status` names as blocking the search lifecycle, which the lifecycle's loop records behind each
    /// slice; `null` while no slice has recorded one.
    fn lifecycle_blocked(&self) -> String {
        let (_, record) = self.run(&["search", "status"]);
        record["progress"]["blocked"].to_string()
    }

    /// The state kinds of a gated `kernel.read` of `explicit_search` and of `auto_inject` at the workspace, through
    /// a route of the harness `opencode`, as a plugin's search tool and its memory block read; the outside seat
    /// h27's `gated_reads`, with the rows' count.
    fn gated_reads(&self) -> Vec<String> {
        use daemon::kernel_route_fixtures::{read_request, route_identity};
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            let root = portable_gateway::unmapped_root(WORKSPACE);
            let connection_file = host_runtime::runtime_dir_path(Some(&self.data))
                .expect("runtime directory")
                .join(host_runtime::CONNECTION_FILE_NAME);
            let client = host_runtime::Client::connect(connection_file)
                .await
                .expect("a client connects");
            let target = host_runtime::RouteTarget {
                module_id: "context".to_owned(),
                kind: host_runtime::TargetKind::ToolProvider,
            };
            let route = client
                .open_route(target, route_identity(&root, "opencode", "reader"))
                .await
                .expect("route opens");
            let mut kinds = Vec::new();
            for surface in ["explicit_search", "auto_inject"] {
                let mut request = read_request(&root, "reader", surface, None);
                request["gated"] = Value::Bool(true);
                let options = host_runtime::RequestOptions {
                    timeout: Duration::from_secs(20),
                    ..host_runtime::RequestOptions::default()
                };
                let body = serde_json::to_vec(&request).expect("request serializes");
                let answer = client
                    .request(route, body, options)
                    .await
                    .expect("a gated read answers");
                let answer: Value = serde_json::from_slice(&answer.body).expect("response JSON");
                let rows = answer["rows"].as_array().map_or(0, Vec::len);
                kinds.push(format!(
                    "{surface}: {} with {rows} rows",
                    answer["state"]["kind"].as_str().unwrap_or("no state")
                ));
            }
            let status = client.host_status().await.expect("host.status answers");
            let kernel = &status.metrics["components"]["context"]["metrics"]["kernel"];
            println!(
                "  host.status: {:?}; kernel lag_threshold_tripped {}, oldest_unconsumed_age_ms {}",
                status.health, kernel["lag_threshold_tripped"], kernel["oldest_unconsumed_age_ms"]
            );
            client.close().await.expect("the client closes");
            kinds
        })
    }
}

/// What a start with a free lease showed of the daemon's own work.
struct Work {
    /// What blocks the search lifecycle, five seconds behind the open and at the arm's end.
    blocked: (String, String),
    /// The gated reads a plugin makes, behind two commits and the wait.
    gated: Vec<String>,
    /// A gateway's Find behind the two commits.
    find: String,
    /// The host's `status` beside the gated reads.
    status: String,
    /// The gated reads behind a `stop` and a `start` with no fault.
    restarted: Vec<String>,
    lines: Vec<String>,
}

impl Work {
    fn said(&self, name: &str) {
        println!("{name}:");
        println!(
            "  search lifecycle blocked: {} then {}",
            self.blocked.0, self.blocked.1
        );
        println!("  a plugin's gated reads: {:?}", self.gated);
        println!("  Find through a gateway: {}", self.find);
        println!("  status: {}", self.status);
        println!(
            "  gated reads behind a stop and a start: {:?}",
            self.restarted
        );
        println!(
            "  calls refused: {}; panics: {}; the writes to the log:",
            refused(&self.lines),
            panics(&self.lines)
        );
        for line in log_writes(&self.lines) {
            println!("    {line}");
        }
    }
}

/// A start with the kernel's lease free. Five seconds behind the open the fault is lifted, so the volume has space
/// again; then two memories are seeded, and `wait` later a plugin's gated reads are sent. At its end the arm stops
/// the daemon, starts it with no fault, and sends the gated reads until the search answers or thirty seconds pass.
fn start_and_work(name: &str, refuse_log: bool, wait: Duration) -> Work {
    let mut host = seeded_and_stopped();
    let log = host.log();
    let mut trace = Trace::start(&mut host, name, "write", &[log], refuse_log.then_some("1+"));
    assert_eq!(
        host.search_status_within("open", Duration::from_secs(20)),
        "open"
    );
    std::thread::sleep(Duration::from_secs(5));
    let blocked = host.lifecycle_blocked();
    let lines = trace.lift();
    host.seed("second", "alpha second memory")
        .expect("a commit behind the lifted fault");
    host.seed("third", "alpha third memory")
        .expect("a commit behind the lifted fault");
    let find = host.found("alpha");
    std::thread::sleep(wait);
    println!("{name}, behind the wait:");
    let gated = host.gated_reads();
    let status = host.status();
    let blocked = (blocked, host.lifecycle_blocked());
    host.stop();
    host.start();
    let deadline = Instant::now() + Duration::from_secs(30);
    println!("{name}, behind a stop and a start:");
    let restarted = loop {
        let restarted = host.gated_reads();
        if restarted[0].starts_with("explicit_search: available") || Instant::now() >= deadline {
            break restarted;
        }
        std::thread::sleep(Duration::from_secs(2));
    };
    host.stop();
    Work {
        blocked,
        gated,
        find,
        status,
        restarted,
        lines,
    }
}

/// A daemon that started while its log refused writes, on a volume that has space again seconds later. With the
/// log taking its writes, the search lifecycle's loop writes `daemon: search lifecycle admission closed: …` and the
/// memory reviewer's worker `daemon: memory_reviewer activation gate closed: …`, both keep running, and a plugin's
/// gated reads answer `available` 75 seconds behind two commits. With the log refusing its writes, the `eprintln!`
/// of each line panics its task: the lifecycle's loop ends ahead of its first `observe_outcome`, so nothing
/// consumes the claims of later commits, and from about a minute behind the next commit the plugin's
/// `explicit_search` answers `stale` with no rows and its `auto_inject` answers `abstained`, until the daemon is
/// stopped and started. `status` reads `running/healthy` meanwhile, and a gateway's Find, which is ungated, holds.
/// `H48_LAG_WAIT` sets the wait in seconds.
#[test]
fn a_daemon_started_while_its_log_refused_writes_serves_a_plugins_reads_once_space_is_freed() {
    let wait = std::env::var("H48_LAG_WAIT")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(75);
    let control = start_and_work("work-control", false, Duration::from_secs(wait));
    control.said("the log takes its writes");
    assert!(
        control.gated[0].starts_with("explicit_search: available"),
        "{:?}",
        control.gated
    );
    assert_eq!(control.find, "complete, 3 results");

    let fault = start_and_work("work-fault", true, Duration::from_secs(wait));
    fault.said("the log refuses its writes for the start's first seconds");
    assert_eq!(fault.find, control.find);
    assert_eq!(
        (&fault.gated, &fault.blocked.1),
        (&control.gated, &control.blocked.1),
        "the daemon that started on the full volume serves no gated read; panics in its trace: {}",
        panics(&fault.lines)
    );
}

impl Host {
    /// Ends the daemon by SIGKILL, so that it does no work at its end, and waits until its process is gone.
    fn kill(&self) {
        let pid = self.pid();
        let _ = Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .status();
        let deadline = Instant::now() + Duration::from_secs(10);
        while std::path::Path::new(&format!("/proc/{pid}")).exists() {
            assert!(Instant::now() < deadline, "the daemon outlived its kill");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// The lead's four questions of a commit that meets a full volume on a running daemon, with the answers this
/// build gives: the commit is reported to its caller as an unknown outcome (`unavailable: store_unavailable`) and
/// the daemon writes no line of it to its log; nothing is acknowledged that is not on disk, since behind a SIGKILL
/// and a start the store serves each acknowledged memory and no other; the daemon commits and serves again once
/// the fault is lifted, with no restart; and `status` reads `running/healthy` throughout, while `search status`
/// reads the kernel store as open.
///
/// The fault refuses every write to the kernel store's files, the memory store's files and the log, and every
/// write through the artifact store's directories, from a thread's first such call on (`1+`), and in a second arm
/// from its fortieth on (`40+`), which is half way through the frames of the one commit.
#[test]
fn a_commit_met_by_a_full_volume_is_reported_and_nothing_acknowledged_is_lost() {
    for when in ["1+", "40+"] {
        let mut host = Host::new();
        host.start();
        let mut acknowledged = Vec::new();
        let mut keep = |written: &Result<Value, String>| {
            if let Ok(written) = written {
                let key = written["object_id"].as_str().expect("a key").to_owned();
                if !acknowledged.contains(&key) {
                    acknowledged.push(key);
                }
            }
        };
        keep(&host.seed("first", "alpha first memory"));
        let kernel = host.kernel();
        let paths = [
            kernel.join("kernel.sqlite-wal"),
            kernel.join("kernel.sqlite"),
            kernel.join("artifacts/tmp"),
            kernel.join("artifacts/objects"),
            host.data.join("eidnara/context/store.db"),
            host.data.join("eidnara/context/store.db-wal"),
            host.log(),
        ];
        let name = format!("commit-{}", when.trim_end_matches('+'));
        let mut trace = Trace::attach(&host, &name, WRITES, &paths, Some(when));
        let during = host.seed("second", "alpha second memory");
        keep(&during);
        let find_during = host.found("alpha");
        let status_during = format!("{}; search status: {}", host.status(), host.search_status());
        let lines = trace.lift();
        let resent = host.seed("second", "alpha second memory");
        keep(&resent);
        keep(&host.seed("third", "alpha third memory"));
        let find_after = host.found("alpha");
        host.kill();
        host.start();
        let (outcome, mut served) = host.find("alpha");
        host.stop();

        println!("refused from call {when}:");
        println!("  the commit during the fault: {during:?}");
        println!("  Find during the fault: {find_during}");
        println!("  status during the fault: {status_during}");
        println!("  the same statement behind the lifted fault: {resent:?}");
        println!("  Find behind the lifted fault: {find_after}");
        println!(
            "  behind a SIGKILL and a start: {outcome}, {} results",
            served.len()
        );
        println!(
            "  calls refused: {}; panics: {}; writes to the log: {}",
            refused(&lines),
            panics(&lines),
            log_writes(&lines).len()
        );
        assert!(refused(&lines) > 0, "the fault refused no call");
        let said = during.expect_err("the commit met the fault");
        assert!(said.contains("outcome unknown"), "{said}");
        assert_eq!(find_during, "complete, 1 results");
        assert!(resent.is_ok(), "{resent:?}");
        assert_eq!(find_after, "complete, 3 results");
        assert_eq!(outcome, "complete");
        served.sort();
        acknowledged.sort();
        assert_eq!(
            served, acknowledged,
            "what is served differs from what was acknowledged"
        );
    }
}
