//! An outside seat's probe (h83, attack, faults): the shipped daemon's stores behind a power cut, and what a
//! gateway bound to the daemon that starts on them then answers. Every party is a child process of this crate's
//! own `eidnara-host` under a data root of the test's own.
//!
//! The earlier fault probes ended and held processes, which leaves the page cache whole: every byte a process
//! wrote stands, synced or not. A power cut also takes the bytes that were written and not yet synced, while a
//! name made durable by a later sync of anything on the same volume stands. This host gives no way to cut power,
//! so the test builds the state on the disk from the daemon's own record: `strace` follows the daemon from its
//! first start on a fresh data root and writes each of its calls that writes, syncs or renames a file; a memory is
//! written through the seeding mode; the daemon is ended with SIGKILL; and each file under the data root that
//! the record shows written and never synced, under any name it had, is left a name with no bytes. Every other
//! file keeps all the bytes the daemon wrote, which is the best a cut leaves them. The data root is new and the
//! record covers the daemon's whole life, so a file the daemon never synced held nothing durable before it
//! either.
//!
//! What the test holds: the daemon that starts on that state serves the memory whose write was acknowledged
//! before the cut, as `content` to a Read and as a result of a `complete` Find, within 30 s of its start. Its
//! control, the same steps with no byte taken, passes. At the commit that added this file the test failed: the
//! files never synced are the log, the two SQLite shared-memory files, which SQLite makes again, and the lease
//! file of each store, whose epoch the `lease` crate writes with no sync; the memory store's open reads that
//! epoch under a shared lease, and the kernel store's open reads it at its first acquisition, each before it has
//! the floor from its database that `FileLeaseStore::acquire_above` recovers an empty file with, so each store's
//! open fails at this start and at every later one, `status` reads `running` and `healthy`, and every Find and
//! Read answers `unavailable`.
//!
//! The test needs `strace` on the `PATH`; where it is missing the test fails and says so. Like the lifecycle
//! tests that start the binary, this file compiles for Linux on x86-64 with glibc alone. Found by the outside
//! seat `outside-attack-faults` (h83) of the portable memory interface campaign; its commands and figures stand
//! in its finding `OUTSIDE-attack-empty-lease-file-behind-a-power-cut`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h83";

/// The longest the test waits for the started daemon's stores, as the daemon opens them behind its start.
const STORES: Duration = Duration::from_secs(30);

/// A data root, a development payload and the commands of this crate's binary over them.
struct Build {
    scratch: tempfile::TempDir,
    /// The `strace` that follows the daemon of the first start, until that daemon ends.
    tracer: Mutex<Option<Child>>,
}

impl Build {
    fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        Self {
            scratch,
            tracer: Mutex::new(None),
        }
    }

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    fn record(&self) -> PathBuf {
        self.scratch.path().join("calls.strace")
    }

    /// `program` with `args` under the data root and nothing else of the test's environment.
    fn command(&self, program: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(program);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.data_root())
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }

    fn host(&self, args: &[&str]) -> Command {
        self.command(Path::new(BIN), args)
    }

    /// The daemon's first start, with `strace` on the command and on every process it starts. The record takes
    /// each call that writes a descriptor, syncs one or renames a file, with the descriptor's path beside it.
    fn start_recorded(&self) {
        let strace = std::env::var_os("PATH")
            .and_then(|path| {
                std::env::split_paths(&path)
                    .map(|directory| directory.join("strace"))
                    .find(|candidate| candidate.is_file())
            })
            .expect("the test needs `strace` on the PATH");
        let payload = self.scratch.path().join("payload");
        let record = self.record();
        let answer = self.scratch.path().join("start.json");
        let calls = "trace=write,pwrite64,writev,pwritev,pwritev2,fsync,fdatasync,rename,renameat,renameat2";
        let mut args = vec!["-f", "-y", "-qq", "-e", calls, "-e", "signal=none", "-o"];
        args.extend([
            record.to_str().expect("UTF-8"),
            BIN,
            "start",
            "--payload-dir",
        ]);
        args.push(payload.to_str().expect("UTF-8"));
        let tracer = (self.command(&strace, &args))
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(&answer).expect("the start's answer file"))
            .stderr(Stdio::null())
            .spawn()
            .expect("strace starts");
        *self.tracer.lock().expect("tracer") = Some(tracer);
        let began = Instant::now();
        loop {
            let said = std::fs::read(&answer).unwrap_or_default();
            if let Ok(record) = serde_json::from_slice::<Value>(&said) {
                assert_eq!(record["state"], "running", "the first start: {record}");
                return;
            }
            assert!(
                began.elapsed() < Duration::from_secs(60),
                "`strace` gave no answer of the start; it needs leave to trace a child of its own"
            );
            thread::sleep(Duration::from_millis(50));
        }
    }

    /// A start with no tracer, as an operator starts the daemon behind the cut.
    fn start(&self) -> Value {
        let payload = self.scratch.path().join("payload");
        let args = ["start", "--payload-dir", payload.to_str().expect("UTF-8")];
        let output = (self.host(&args).stdin(Stdio::null()).output()).expect("the start runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn daemon_pid(&self) -> Option<u32> {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        let record: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        u32::try_from(record["pid"].as_u64()?).ok()
    }

    /// One put through the seeding mode: the head it printed.
    fn seed(&self, name: &str, summary: &str) -> Value {
        let marker = self.data_root().join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        let memory = json!({"category": "DECISION", "summary": summary, "rationale": "because",
            "source_kind": "user", "lineage": name});
        let statement =
            json!({"workspace": WORKSPACE, "write": {"put": {"name": name, "memory": memory}}});
        // The start answers ahead of the stores' open, and a put is answered `store_starting` until then. The
        // same statement sent again replays the first.
        let began = Instant::now();
        let output = loop {
            let output = (self.host(&["gateway", "--seed", &statement.to_string()]))
                .stdin(Stdio::null())
                .output()
                .expect("the seeding mode runs");
            let said = String::from_utf8_lossy(&output.stderr);
            if !said.contains("store_starting") || began.elapsed() >= STORES {
                break output;
            }
            thread::sleep(Duration::from_millis(250));
        };
        assert!(output.status.success(), "the seeding mode: {output:?}");
        serde_json::from_slice(&output.stdout).expect("the head the seeding mode printed")
    }

    /// Ends the daemon as a cut ends it, with no step of its own, and waits until it and its tracer are gone.
    /// The signal goes to the recorded process only while it runs this crate's binary.
    fn end_daemon(&self) {
        let ours = std::fs::canonicalize(BIN).ok();
        if let Some(pid) = self.daemon_pid() {
            let runs_ours =
                || ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours;
            if runs_ours() {
                let _ = Command::new("kill")
                    .args(["-KILL", &pid.to_string()])
                    .status();
            }
            let began = Instant::now();
            while runs_ours() && began.elapsed() < Duration::from_secs(10) {
                thread::sleep(Duration::from_millis(20));
            }
        }
        if let Some(mut tracer) = self.tracer.lock().expect("tracer").take() {
            let _ = tracer.wait();
        }
    }

    /// The files under the data root that the record shows written and never synced, and that stand now. A file
    /// keeps its writes and its syncs across a rename, so a file synced under an earlier name is none of them.
    fn never_synced(&self) -> Vec<PathBuf> {
        let record =
            std::fs::read_to_string(self.record()).expect("the record of the daemon's calls");
        let (mut written, mut synced) = (BTreeSet::new(), BTreeSet::new());
        for line in record.lines() {
            if let Some((from, to)) = rename_of(line) {
                if written.remove(&from) {
                    written.insert(to.clone());
                }
                if synced.remove(&from) {
                    synced.insert(to);
                }
            } else if let Some((name, path)) = call_of(line) {
                match name {
                    "fsync" | "fdatasync" => synced.insert(path.to_owned()),
                    _ => written.insert(path.to_owned()),
                };
            }
        }
        assert!(
            synced
                .iter()
                .any(|path| path.ends_with("/kernel.sqlite-wal")),
            "the record holds no sync of the kernel store's log, so it does not cover the daemon"
        );
        let root = self.data_root();
        (written.difference(&synced).map(PathBuf::from))
            .filter(|path| path.starts_with(&root) && path.is_file())
            .collect()
    }

    fn log(&self) -> String {
        let log = self.data_root().join(".eidnara-coordination/eidnara.log");
        String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).into_owned()
    }
}

impl Drop for Build {
    /// Leaves no daemon behind a failed assertion.
    fn drop(&mut self) {
        self.end_daemon();
    }
}

/// The call's name and its descriptor's path, of a record line such as `41 fsync(7</root/store.db-wal>) = 0`.
fn call_of(line: &str) -> Option<(&str, &str)> {
    let (name, rest) = line.split_once(' ')?.1.trim_start().split_once('(')?;
    let rest = rest.trim_start_matches(|digit: char| digit.is_ascii_digit());
    Some((name, rest.strip_prefix('<')?.split_once('>')?.0))
}

/// The two paths of a record line of a rename that succeeded, such as
/// `41 renameat(9</root/run>, ".connection.json.tmp", 9</root/run>, "connection.json") = 0`. A name that is not
/// absolute stands under its directory descriptor's path; a plain `rename` of such a name gives none.
fn rename_of(line: &str) -> Option<(String, String)> {
    let (name, rest) = line
        .strip_suffix(" = 0")?
        .split_once(' ')?
        .1
        .trim_start()
        .split_once('(')?;
    if !["rename", "renameat", "renameat2"].contains(&name) {
        return None;
    }
    let mut parts = rest.split('"');
    let (before, from, between, to) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
    let under = |directory: &str, entry: &str| {
        if entry.starts_with('/') {
            return Some(entry.to_owned());
        }
        let directory = directory.split_once('<')?.1.split_once('>')?.0;
        Some(format!("{}/{entry}", directory.trim_end_matches('/')))
    };
    Some((under(before, from)?, under(between, to)?))
}

/// A gateway process bound to the test's workspace, its answers read by a thread so that every wait has a bound.
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    answers: Receiver<String>,
    handle: String,
    sent: u64,
}

impl Gateway {
    fn bound(build: &Build) -> Self {
        let mut child = (build.host(&["gateway"]))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("a gateway starts");
        let output = BufReader::new(child.stdout.take().expect("the gateway's output"));
        let (lines, answers) = mpsc::channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if lines.send(line).is_err() {
                    break;
                }
            }
        });
        let input = child.stdin.take();
        let mut gateway = Self {
            child,
            input,
            answers,
            handle: String::new(),
            sent: 0,
        };
        let bind = json!({"bind": {"request_id": "b-1", "versions": [1], "workspace": WORKSPACE,
            "principal": "p-1", "host_session": "s-1", "sources": ["memory"], "operations": ["find", "read"]}});
        let bound = gateway.call(&bind);
        gateway.handle = bound["handle"]
            .as_str()
            .unwrap_or_else(|| panic!("the Bind: {bound}"))
            .to_owned();
        gateway
    }

    /// Sends one line and waits for its answer line; `Null` where the gateway gave none in 60 s.
    fn call(&mut self, line: &Value) -> Value {
        let input = self.input.as_mut().expect("the gateway's input");
        writeln!(input, "{line}")
            .and_then(|()| input.flush())
            .expect("the line is written");
        let answer = self
            .answers
            .recv_timeout(Duration::from_secs(60))
            .unwrap_or_default();
        serde_json::from_str(&answer).unwrap_or(Value::Null)
    }

    fn find(&mut self, query: &str) -> Value {
        self.sent += 1;
        self.call(
            &json!({"find": {"request_id": format!("f-{}", self.sent), "handle": self.handle,
            "query": query, "sources": ["memory"], "limit": 8, "deadline_ms": 5000}}),
        )
    }

    fn read(&mut self, key: &str, revision: u64) -> Value {
        self.sent += 1;
        self.call(
            &json!({"read": {"request_id": format!("r-{}", self.sent), "handle": self.handle,
            "source": "memory", "key": key, "revision": revision, "deadline_ms": 5000}}),
        )
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A first start, one acknowledged memory and the daemon's end; then, where `cut`, each file the daemon wrote and
/// never synced is left with no bytes; then a start, a Bind, and the memory's Read and Find.
fn the_memory_is_served_behind_the_daemons_end(cut: bool) {
    let summary = "the lantern rests under the third stair";
    let build = Build::new();
    build.start_recorded();
    let head = build.seed("lantern", summary);
    let key = head["object_id"]
        .as_str()
        .expect("the memory's key")
        .to_owned();
    let revision = head["revision"].as_u64().expect("the memory's revision");
    build.end_daemon();

    let unsynced = build.never_synced();
    let root = build.data_root();
    let names: Vec<_> = (unsynced.iter())
        .map(|path| {
            path.strip_prefix(&root)
                .unwrap_or(path)
                .display()
                .to_string()
        })
        .collect();
    if cut {
        for path in &unsynced {
            std::fs::write(path, b"").expect("a file left with no bytes");
        }
        eprintln!("the cut left with no bytes: {names:?}");
    }

    let started = build.start();
    assert_eq!(
        started["state"], "running",
        "the start behind the daemon's end: {started}"
    );
    let mut gateway = Gateway::bound(&build);
    let began = Instant::now();
    let read = loop {
        let read = gateway.read(&key, revision);
        if read["outcome"] != "unavailable" || began.elapsed() >= STORES {
            break read;
        }
        thread::sleep(Duration::from_millis(250));
    };
    let found = gateway.find("lantern stair");
    let status = (build.host(&["status"]).stdin(Stdio::null()).output())
        .map(|output| serde_json::from_slice::<Value>(&output.stdout).unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    let said = format!(
        "written and never synced: {names:?}; `status` reads {}/{}; the daemon's log:\n{}",
        status["state"],
        status["reason"],
        build.log()
    );
    assert_eq!(read["outcome"], "content", "the Read {read}; {said}");
    assert_eq!(
        read["content"]["summary"], summary,
        "the Read {read}; {said}"
    );
    let complete = json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    assert_eq!(found["sources"], complete, "the Find {found}; {said}");
    let results = found["results"].as_array().cloned().unwrap_or_default();
    assert!(
        results.iter().any(|result| result["key"] == key.as_str()),
        "the Find {found}; {said}"
    );
}

/// The control: the daemon ends with no step of its own and every byte it wrote stands, as behind a kill.
#[test]
fn an_acknowledged_memory_is_served_behind_a_daemon_that_was_killed() {
    the_memory_is_served_behind_the_daemons_end(false);
}

/// The cut: the bytes the daemon wrote and never synced are gone, and the names of their files stand.
#[test]
fn an_acknowledged_memory_is_served_behind_a_cut_that_took_the_bytes_never_synced() {
    the_memory_is_served_behind_the_daemons_end(true);
}
