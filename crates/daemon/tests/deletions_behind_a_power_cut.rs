//! An outside seat's probe (h676, attack, faults): what the shipped daemon serves of a memory that was taken out
//! before a power cut.
//!
//! `host_power_cut_states.rs` holds the daemon to the puts that a run was answered before a cut. This file holds it
//! to the deletions: the run role starts the daemon on a fresh data root and, through `eidnara-host gateway` under
//! version 2 of the portable contract and the operator's `workspace` commands, puts a memory that stays, puts and
//! retires a second, hands in two references and retires one, puts and erases a third until the erase prints
//! `done`, puts a fourth in a second workspace and archives that workspace, and stops the daemon. Behind each state
//! that the crate `power-cut` builds from the record, the check role starts the daemon and answers what it fails to
//! keep of what the run had been answered before the cut:
//!
//! - `LOST`: a memory or a reference that stands is not served;
//! - `BACK`: a Read gives, or a Find names, a memory that was retired or erased, a reference that was retired, or a
//!   memory of the archived workspace;
//! - `KEPT`: a file under the data root holds the erased memory's words behind an erase that printed `done`;
//! - `TWICE` and `AGAIN`: the kept put sent again under its `write_id` stands twice or is not answered with its
//!   first pair, or the erased put sent again is not refused with `write_id_reused`.
//!
//! A deletion whose line the run had not yet been answered is held to nothing. The run has two rounds: the first ends
//! with a stop, and the second starts the daemon over what the first left, deletes a third workspace's memory with
//! `workspace delete-memory` until it prints `done`, and stops. With `H676_SEEN` set, each state also answers what
//! its Read and its Find gave for each memory, which fails the test and shows in the table that the checks read the
//! states: the control of a pass.
//!
//! A second parent test runs the same run with each of its first two rounds ended by SIGKILL of the daemon and a
//! third round that starts and stops: the states behind the operations of the second and the third start are those
//! of a cut inside the start that mends a kill. That start copies the session store beside it to inspect it, by
//! `copy_file_range`, which the record has to read. A third parent test hands three statements in through the
//! contract's `capture` with a scripted function in the host's place, ends the daemon by SIGKILL, starts it and hands
//! the same parts in again; behind each state the host comes back under its session, works what it is handed, and
//! answers `TWICE` where a Find names a statement more than once and `LOST` where none names one that a Find had
//! named before the cut.
//!
//! The harness needs `strace` on the `PATH`. Like `host_power_cut_states.rs`, this file compiles for Linux on
//! x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-cut";
const ARCHIVED: &str = "ws-cut-archived";
const DELETED: &str = "ws-cut-deleted";
const RUN_ROLE: &str = "a_daemon_takes_deletions_and_ends";
const KILLED_RUN_ROLE: &str = "a_daemon_takes_deletions_and_is_killed";
const CHECK_ROLE: &str = "a_daemon_starts_behind_a_cut_with_deletions";

/// Each memory of the run by its name: the word a Find asks for, and its text.
const MEMORIES: [(&str, &str, &str); 5] = [
    (
        "deleted",
        "hesperwyn",
        "the hesperwyn valve opens to the left",
    ),
    ("kept", "lantern", "the lantern rests under the third stair"),
    (
        "retired",
        "anchor",
        "the anchor hangs behind the green door",
    ),
    (
        "erased",
        "zephyrquill",
        "the zephyrquill ledger closes at noon",
    ),
    (
        "archived",
        "ombrelgate",
        "the ombrelgate crane is rated for nine tons",
    ),
];

/// Each reference of the run by its name: its key, the word a Find asks for, and its one field.
const REFERENCES: [(&str, &str, &str, &str); 2] = [
    (
        "chart",
        "docs/chart-2",
        "quenbarrow",
        "the quenbarrow chart",
    ),
    ("plan", "docs/plan-7", "tollivane", "the tollivane plan"),
];

/// The states are those behind every `EVERY`-th operation and behind each line the run was answered.
const EVERY: usize = 29;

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

impl Daemon {
    /// Ends the round: by `stop`, or, where `killed`, by SIGKILL of the process that the lifecycle record names, as a
    /// daemon that is ended with its work under way. Returns the line the run is answered.
    fn end(self, killed: bool) -> &'static str {
        if !killed {
            let stopped = said(&["stop"]);
            assert_eq!(stopped["reason"], "stopped", "the stop: {stopped}");
            drop(self);
            return "stopped";
        }
        let record = std::fs::read(data_root().join("eidnara/run/host-lifecycle.json"))
            .expect("the lifecycle record");
        let record: Value = serde_json::from_slice(&record).expect("the lifecycle record is JSON");
        let pid = i32::try_from(record["pid"].as_u64().expect("a pid")).expect("a pid");
        let pid = Pid::from_raw(pid).expect("a pid");
        let process = pidfd_open(pid, PidfdFlags::empty()).expect("the daemon's process");
        let root = data_root();
        let root = root.to_str().expect("a path of text");
        assert!(
            serves_below(pid, root),
            "the record names no daemon of this root"
        );
        pidfd_send_signal(&process, Signal::KILL).expect("the daemon takes the signal");
        let began = Instant::now();
        while serves_below(pid, root) {
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "the daemon outlived SIGKILL"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        std::mem::forget(self);
        "killed"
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

/// Whether the process `pid` runs this crate's binary and holds a file open whose path starts with `path`.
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

/// One `eidnara-host gateway` of the data root, asked a line at a time.
struct Line {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    asked: usize,
}

impl Line {
    fn open() -> Self {
        let mut child = host(&["gateway"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("eidnara-host gateway starts");
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().expect("standard output"));
        Self {
            child,
            input,
            output,
            asked: 0,
        }
    }

    /// The answer to the request `body` of the operation `word`, or `null` where the gateway gave none.
    fn ask(&mut self, word: &str, mut body: Value) -> Value {
        self.asked += 1;
        body["request_id"] = json!(format!("q-{}", self.asked));
        let line = format!("{}\n", json!({ word: body }));
        let Some(input) = self.input.as_mut() else {
            return Value::Null;
        };
        if input
            .write_all(line.as_bytes())
            .and_then(|()| input.flush())
            .is_err()
        {
            return Value::Null;
        }
        let mut answer = String::new();
        match self.output.read_line(&mut answer) {
            Ok(read) if read > 0 => serde_json::from_str(&answer).unwrap_or(Value::Null),
            _ => Value::Null,
        }
    }

    /// The handle of a binding of version 2 to `workspace` that finds, reads, writes and hands parts in for capture,
    /// or `None` where the Bind is refused for longer than the stores take to open.
    fn bound(&mut self, workspace: &str) -> Option<String> {
        let began = Instant::now();
        loop {
            let answer = self.ask(
                "bind",
                json!({"versions": [2], "workspace": workspace, "principal": "p-1", "host_session": "s-1",
                    "sources": ["memory", "host_references"],
                    "operations": ["find", "read", "write", "capture", "infer"]}),
            );
            if let Some(handle) = answer["handle"].as_str() {
                return Some(handle.to_owned());
            }
            let retryable = matches!(
                answer["refusal"].as_str(),
                Some("daemon_unreachable" | "daemon_busy")
            );
            if !retryable || began.elapsed() >= STORES {
                return None;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// The answer to a request, sent again while it is `unavailable` and the stores may still open.
    fn settled(&mut self, word: &str, body: &Value) -> Value {
        let began = Instant::now();
        loop {
            let answer = self.ask(word, body.clone());
            let waits = answer["outcome"] == "unavailable"
                || answer["sources"][0]["outcome"] == "unavailable";
            if !waits || began.elapsed() >= STORES {
                return answer;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    fn write(&mut self, handle: &str, source: &str, write_id: &str, form: (&str, Value)) -> Value {
        let mut body =
            json!({"handle": handle, "source": source, "write_id": write_id, "deadline_ms": 5000});
        body[form.0] = form.1;
        self.settled("write", &body)
    }

    /// The put of the memory `name` under the `write_id` that its name gives.
    fn put(&mut self, handle: &str, name: &str) -> Value {
        let content = json!({"category": "FACT", "summary": text_of(name), "rationale": ""});
        self.write(
            handle,
            "memory",
            &format!("w-{name}"),
            ("put", json!({"content": content})),
        )
    }

    fn read(&mut self, handle: &str, key: &str, revision: u64) -> Value {
        let body = json!({"handle": handle, "source": "memory", "key": key, "revision": revision,
            "deadline_ms": 5000});
        self.settled("read", &body)
    }

    /// How many results a Find of `source` names for `query`, or what it said in place of a whole answer.
    fn found(&mut self, handle: &str, source: &str, query: &str) -> Result<usize, String> {
        let body = json!({"handle": handle, "query": query, "sources": [source], "limit": 8,
            "deadline_ms": 5000});
        let answer = self.settled("find", &body);
        match (
            answer["sources"][0]["outcome"].as_str(),
            answer["results"].as_array(),
        ) {
            (Some("complete"), Some(results)) => Ok(results.len()),
            _ => Err(format!("{:.120}", answer.to_string())),
        }
    }

    fn close(mut self) {
        drop(self.input.take());
        let _ = self.child.wait();
    }
}

fn text_of(name: &str) -> &'static str {
    MEMORIES
        .iter()
        .find(|(held, _, _)| *held == name)
        .map_or("", |(_, _, text)| *text)
}

fn word_of(name: &str) -> &'static str {
    MEMORIES
        .iter()
        .find(|(held, _, _)| *held == name)
        .map_or("", |(_, word, _)| *word)
}

/// The pair that a `written` answer names.
fn pair_of(answer: &Value) -> (String, u64) {
    assert_eq!(answer["outcome"], "written", "{answer}");
    let key = answer["key"].as_str().expect("a key").to_owned();
    (key, answer["revision"].as_u64().expect("a revision"))
}

/// The files under `directory` whose bytes hold `word`, by their paths below it.
fn files_holding(directory: &Path, word: &str) -> Vec<String> {
    let mut held = Vec::new();
    let mut open = vec![directory.to_path_buf()];
    while let Some(next) = open.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten().flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                open.push(path);
            } else if kind.is_file()
                && std::fs::read(&path).is_ok_and(|bytes| {
                    bytes
                        .windows(word.len())
                        .any(|window| window == word.as_bytes())
                })
            {
                let below = path.strip_prefix(directory).unwrap_or(&path);
                held.push(below.display().to_string());
            }
        }
    }
    held.sort();
    held
}

/// The child role under the trace: a start, the writes and the deletions, and a stop.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_takes_deletions_and_ends() {
    the_run(false);
}

/// The same run with each of its first two rounds ended by SIGKILL of the daemon, and a third round that starts over
/// the second kill and stops: the states behind the operations of the second and the third start are those of a cut
/// inside the start that mends a kill.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_takes_deletions_and_is_killed() {
    the_run(true);
}

fn the_run(killed: bool) {
    let payload = Payload::new();
    let (daemon, started) = Daemon::start(&payload);
    assert_eq!(started["reason"], "started", "the start: {started}");
    power_cut::acknowledge("started");

    let mut line = Line::open();
    let handle = line.bound(WORKSPACE).expect("the workspace binds");
    let mut pairs = std::collections::BTreeMap::new();
    for name in ["kept", "retired"] {
        let (key, revision) = pair_of(&line.put(&handle, name));
        power_cut::acknowledge(&format!("memory {name} {key} {revision}"));
        pairs.insert(name, (key, revision));
    }
    for (name, key, _, field) in REFERENCES {
        let form = json!({"key": key, "revision": 4, "order": 1, "fields": [field]});
        let answer = line.write(
            &handle,
            "host_references",
            &format!("r-{name}"),
            ("refer", form),
        );
        assert_eq!(
            answer["outcome"], "written",
            "the refer of {name}: {answer}"
        );
        power_cut::acknowledge(&format!("referred {name} {key}"));
    }

    let (key, revision) = &pairs["retired"];
    let form = json!({"key": key, "revision": revision});
    let answer = line.write(&handle, "memory", "w-retire", ("retire", form));
    assert_eq!(answer["outcome"], "written", "the retire: {answer}");
    power_cut::acknowledge(&format!("retired retired {key} {revision}"));

    let (_, key, _, _) = REFERENCES[1];
    let form = json!({"key": key, "revision": 4, "order": 1});
    let answer = line.write(&handle, "host_references", "r-retire", ("retire", form));
    assert_eq!(
        answer["outcome"], "written",
        "the reference's retire: {answer}"
    );
    power_cut::acknowledge(&format!("unreferred plan {key}"));

    // The put stands right ahead of its erase, behind the truncation that the reference's retire ran: the store's log
    // holds the text when the erase begins.
    let (key, revision) = pair_of(&line.put(&handle, "erased"));
    power_cut::acknowledge(&format!("memory erased {key} {revision}"));
    pairs.insert("erased", (key, revision));
    let (key, revision) = &pairs["erased"];
    let erase = [
        "workspace",
        "erase-record",
        "--workspace",
        WORKSPACE,
        "--key",
        key,
        "--operator",
        "op",
    ];
    let began = Instant::now();
    loop {
        let output = host(&erase).output().expect("the erase runs");
        let state: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        if output.status.success() && state["state"] == "done" {
            break;
        }
        assert!(
            began.elapsed() < Duration::from_secs(120),
            "the erase never printed done: {state} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::thread::sleep(Duration::from_millis(500));
    }
    power_cut::acknowledge(&format!("erased erased {key} {revision}"));
    line.close();

    let mut line = Line::open();
    let handle = line.bound(ARCHIVED).expect("the second workspace binds");
    let (key, revision) = pair_of(&line.put(&handle, "archived"));
    power_cut::acknowledge(&format!("elsewhere archived {key} {revision}"));
    line.close();
    let archive = [
        "workspace",
        "archive",
        "--workspace",
        ARCHIVED,
        "--operator",
        "op",
    ];
    let output = host(&archive).output().expect("the archive runs");
    let state: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    assert_eq!(state["state"], "archived", "the archive: {state}");
    power_cut::acknowledge(&format!("archived archived {key} {revision}"));

    let mut line = Line::open();
    let handle = line.bound(DELETED).expect("the third workspace binds");
    let (deleted_key, deleted_revision) = pair_of(&line.put(&handle, "deleted"));
    power_cut::acknowledge(&format!(
        "elsewhere deleted {deleted_key} {deleted_revision}"
    ));
    let form = json!({"key": "docs/manual-3", "revision": 4, "order": 1, "fields": ["the sarnoquist manual"]});
    let answer = line.write(&handle, "host_references", "r-manual", ("refer", form));
    assert_eq!(
        answer["outcome"], "written",
        "the refer of the manual: {answer}"
    );
    line.close();

    power_cut::acknowledge(daemon.end(killed));

    // The second round: a start over what the first left, the delete of the third workspace's memory, and a stop.
    let (daemon, started) = Daemon::start(&payload);
    assert_eq!(started["reason"], "started", "the second start: {started}");
    power_cut::acknowledge("started");
    let delete = [
        "workspace",
        "delete-memory",
        "--workspace",
        DELETED,
        "--operator",
        "op",
    ];
    let began = Instant::now();
    loop {
        let output = host(&delete).output().expect("the delete runs");
        let state: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        if output.status.success() && state["state"] == "done" {
            break;
        }
        assert!(
            began.elapsed() < Duration::from_secs(120),
            "the delete never printed done: {state} {}",
            String::from_utf8_lossy(&output.stderr)
        );
        std::thread::sleep(Duration::from_millis(500));
    }
    power_cut::acknowledge(&format!("deleted deleted {deleted_key} {deleted_revision}"));
    power_cut::acknowledge(daemon.end(killed));
    if killed {
        let (daemon, started) = Daemon::start(&payload);
        assert_eq!(started["reason"], "started", "the third start: {started}");
        power_cut::acknowledge("started");
        power_cut::acknowledge(daemon.end(false));
    }
}

/// Whether the run had been answered the line `word` of `name` before the cut.
fn answered(acknowledged: &str, word: &str, name: &str) -> bool {
    power_cut::answered(acknowledged, word).any(|(held, _)| held == name)
}

/// What the daemon fails to keep on the data root behind a cut, given the lines the run was answered before it.
fn faults_behind_the_cut(acknowledged: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let erased = answered(acknowledged, "erased", "erased");
    if erased {
        for file in files_holding(&data_root(), word_of("erased")) {
            faults.push(format!(
                "KEPT the erased words ahead of the start, in {file}"
            ));
        }
    }
    let payload = Payload::new();
    let (daemon, started) = Daemon::start(&payload);
    if started["state"] != "running" {
        drop(daemon);
        faults.push(format!(
            "REFUSED start: state {}, reason {}",
            started["state"], started["reason"]
        ));
        return faults;
    }
    let mut line = Line::open();
    match line.bound(WORKSPACE) {
        None => faults.push("REFUSED bind".to_owned()),
        Some(handle) => {
            for (name, rest) in power_cut::answered(acknowledged, "memory") {
                let (key, revision) = rest.split_once(' ').expect("a key and a revision");
                let revision = revision.parse().expect("a revision");
                let served = line.read(&handle, key, revision);
                let taken = ["retired", "erased"]
                    .into_iter()
                    .find(|word| answered(acknowledged, word, name));
                let names = line.found(&handle, "memory", word_of(name));
                if std::env::var_os("H676_SEEN").is_some() {
                    faults.push(format!(
                        "SEEN {name}: Read {}, Find {names:?}",
                        served["outcome"]
                    ));
                }
                match (name, taken) {
                    ("kept", _) => {
                        if served["outcome"] != "content"
                            || served["content"]["summary"] != text_of(name)
                        {
                            faults.push(format!(
                                "LOST memory {name}: its Read answers {}",
                                served["outcome"]
                            ));
                            continue;
                        }
                        let again = line.put(&handle, name);
                        if again["outcome"] != "written" || again["key"] != key {
                            faults.push(format!(
                                "AGAIN the put of {name} answers {:.100}",
                                again.to_string()
                            ));
                        }
                        match line.found(&handle, "memory", word_of(name)) {
                            Ok(1) => {}
                            Ok(count) => {
                                faults.push(format!("TWICE memory {name}: a Find names {count}"))
                            }
                            Err(said) => {
                                faults.push(format!("LOST memory {name}: its Find answers {said}"))
                            }
                        }
                    }
                    (_, Some(word)) => {
                        if served["outcome"] == "content" {
                            faults.push(format!("BACK {word} memory: its Read answers content"));
                        }
                        match names {
                            Ok(0) => {}
                            Ok(count) => {
                                faults.push(format!("BACK {word} memory: a Find names {count}"))
                            }
                            Err(said) => faults
                                .push(format!("UNSAID {word} memory: its Find answers {said}")),
                        }
                        if word == "erased" {
                            let again = line.put(&handle, name);
                            if again["refusal"] != "write_id_reused" {
                                faults.push(format!(
                                    "AGAIN the erased put answers {:.100}",
                                    again.to_string()
                                ));
                            }
                        }
                    }
                    (_, None) => {}
                }
            }
            for (name, _, word, _) in REFERENCES {
                if !answered(acknowledged, "referred", name) {
                    continue;
                }
                let retired = answered(acknowledged, "unreferred", name);
                match (line.found(&handle, "host_references", word), name, retired) {
                    (Ok(0), "plan", _) | (Ok(1), "chart", _) | (Ok(1), "plan", false) => {}
                    (Ok(count), "plan", true) => {
                        faults.push(format!("BACK retired reference: a Find names {count}"))
                    }
                    (Ok(count), _, _) => {
                        faults.push(format!("LOST reference {name}: a Find names {count}"))
                    }
                    (Err(said), _, _) => {
                        faults.push(format!("LOST reference {name}: its Find answers {said}"))
                    }
                }
            }
        }
    }
    line.close();
    if let Some((_, rest)) = power_cut::answered(acknowledged, "archived").next() {
        let (key, revision) = rest.split_once(' ').expect("a key and a revision");
        let mut line = Line::open();
        match line.bound(ARCHIVED) {
            None => faults.push("REFUSED bind of the archived workspace".to_owned()),
            Some(handle) => {
                let served = line.read(&handle, key, revision.parse().expect("a revision"));
                if served["outcome"] == "content" {
                    faults.push("BACK archived memory: its Read answers content".to_owned());
                }
                match line.found(&handle, "memory", word_of("archived")) {
                    Ok(0) => {}
                    Ok(count) => faults.push(format!("BACK archived memory: a Find names {count}")),
                    Err(said) => {
                        faults.push(format!("UNSAID archived memory: its Find answers {said}"))
                    }
                }
            }
        }
        line.close();
    }
    if let Some((_, rest)) = power_cut::answered(acknowledged, "deleted").next() {
        let (key, revision) = rest.split_once(' ').expect("a key and a revision");
        let mut line = Line::open();
        match line.bound(DELETED) {
            None => faults.push("REFUSED bind of the deleted workspace".to_owned()),
            Some(handle) => {
                let served = line.read(&handle, key, revision.parse().expect("a revision"));
                if served["outcome"] == "content" {
                    faults.push("BACK deleted memory: its Read answers content".to_owned());
                }
                match line.found(&handle, "memory", word_of("deleted")) {
                    Ok(0) => {}
                    Ok(count) => faults.push(format!("BACK deleted memory: a Find names {count}")),
                    Err(said) => {
                        faults.push(format!("UNSAID deleted memory: its Find answers {said}"))
                    }
                }
                match line.found(&handle, "host_references", "sarnoquist") {
                    Ok(0) => {}
                    Ok(count) => {
                        faults.push(format!("BACK deleted reference: a Find names {count}"))
                    }
                    Err(said) => {
                        faults.push(format!("UNSAID deleted reference: its Find answers {said}"))
                    }
                }
                let again = line.put(&handle, "deleted");
                if again["refusal"] != "write_id_reused" {
                    faults.push(format!(
                        "AGAIN the deleted put answers {:.100}",
                        again.to_string()
                    ));
                }
            }
        }
        line.close();
        for word in [word_of("deleted"), "sarnoquist"] {
            for file in files_holding(&data_root(), word) {
                faults.push(format!(
                    "KEPT the deleted words behind the start, in {file}"
                ));
            }
        }
    }
    if erased {
        for file in files_holding(&data_root(), word_of("erased")) {
            faults.push(format!("KEPT the erased words behind the start, in {file}"));
        }
    }
    drop(daemon);
    faults
}

/// The child role behind each state: its answer is `OK` or one line for each fault.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_starts_behind_a_cut_with_deletions() {
    power_cut::answer(faults_behind_the_cut(&power_cut::acknowledged()));
}

/// Ends, at its drop, each daemon that a check of this test's states left running: a process that holds a file open in
/// a directory of this test's harness.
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

#[test]
fn the_states_a_power_cut_may_leave_keep_what_was_taken_out() {
    let longest = format!("{}harness0/99999-unsynced", harness_directories());
    assert!(longest.len() <= 84, "too long for a data root: {longest}");
    let _sweep = Sweep;
    power_cut::check_the_states(RUN_ROLE, CHECK_ROLE, EVERY);
}

#[test]
fn the_states_a_power_cut_may_leave_of_a_killed_daemon_keep_what_was_taken_out() {
    let longest = format!("{}harness0/99999-unsynced", harness_directories());
    assert!(longest.len() <= 84, "too long for a data root: {longest}");
    let _sweep = Sweep;
    power_cut::check_the_states(KILLED_RUN_ROLE, CHECK_ROLE, EVERY);
}

const STATED: &str = "ws-cut-stated";
const STATED_RUN_ROLE: &str = "a_daemon_takes_statements_and_is_killed";
const STATED_CHECK_ROLE: &str = "a_daemon_starts_behind_a_cut_with_statements";

/// Each statement of the capture run by its part's id: the word a Find asks for, and the sentence.
const STATEMENTS: [(&str, &str, &str); 3] = [
    (
        "s-1",
        "zq17",
        "Always name temporary files with the prefix zq17.",
    ),
    ("s-2", "hx42", "Begin every branch name with the word hx42."),
    (
        "s-3",
        "kp93",
        "Write every changelog entry under the heading kp93.",
    ),
];

/// The scripted model in the host's place: for each user message of a piece, one lasting rule that quotes it whole.
fn scripted_output(prompt: &str) -> String {
    let prompt: Value = serde_json::from_str(prompt).expect("a piece's prompt is JSON");
    let decisions: Vec<Value> = (prompt["messages"].as_array().into_iter().flatten())
        .map(|message| {
            let memory = json!({"category": "PROJECT_RULES", "content": message["text"], "quote": message["text"],
                "speaker": "user", "lifetime": "lasting"});
            let memories = if message["role"] == "user" { vec![memory] } else { Vec::new() };
            json!({"message_id": message["id"], "memories": memories})
        })
        .collect();
    json!({"version": 1, "decisions": decisions}).to_string()
}

impl Line {
    /// One `capture` of `form`, sent again while it is `unavailable`.
    fn capture(&mut self, handle: &str, form: (&str, Value)) -> Value {
        let mut body = json!({"handle": handle, "deadline_ms": 5000});
        body[form.0] = form.1;
        self.settled("capture", &body)
    }

    /// Asks for work and hands each piece's scripted output back, until three asks in a row gave no piece. Returns
    /// how many results were taken.
    fn works(&mut self, handle: &str) -> usize {
        let (mut taken, mut idle, began) = (0, 0, Instant::now());
        while idle < 3 && began.elapsed() < Duration::from_secs(40) {
            let work = self.capture(handle, ("work", json!({})));
            let Some(prompt) = work["prompt"].as_str() else {
                idle += 1;
                std::thread::sleep(Duration::from_millis(300));
                continue;
            };
            idle = 0;
            let result = json!({"work_id": work["work_id"], "output": scripted_output(prompt)});
            if self.capture(handle, ("result", result))["outcome"] == "taken" {
                taken += 1;
            }
        }
        taken
    }
}

/// The child role under the trace: three statements handed in and worked by the scripted model until a Find names
/// each, the daemon ended by SIGKILL, a start over it with the same parts handed in again, and a stop.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_takes_statements_and_is_killed() {
    let payload = Payload::new();
    let (daemon, started) = Daemon::start(&payload);
    assert_eq!(started["reason"], "started", "the start: {started}");
    power_cut::acknowledge("started");
    let parts = |line: &mut Line, handle: &str| {
        let parts: Vec<Value> = (STATEMENTS.iter())
            .map(|(id, _, text)| json!({"id": id, "by": "user", "text": text}))
            .collect();
        let answer = line.capture(handle, ("offer", json!({"parts": parts})));
        assert_eq!(answer["outcome"], "accepted", "the offer: {answer}");
    };
    let mut line = Line::open();
    let handle = line.bound(STATED).expect("the workspace binds");
    parts(&mut line, &handle);
    power_cut::acknowledge("offered all");
    let taken = line.works(&handle);
    power_cut::acknowledge(&format!("worked {taken} pieces"));
    for (id, word, _) in STATEMENTS {
        let began = Instant::now();
        while line.found(&handle, "memory", word) != Ok(1) {
            assert!(
                began.elapsed() < Duration::from_secs(30),
                "no Find names {id}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
        power_cut::acknowledge(&format!("stored {id} {word}"));
    }
    line.close();
    power_cut::acknowledge(daemon.end(true));

    let (daemon, started) = Daemon::start(&payload);
    assert_eq!(started["reason"], "started", "the second start: {started}");
    power_cut::acknowledge("started");
    let mut line = Line::open();
    let handle = line.bound(STATED).expect("the workspace binds again");
    parts(&mut line, &handle);
    power_cut::acknowledge("offered again");
    let taken = line.works(&handle);
    power_cut::acknowledge(&format!("worked {taken} pieces"));
    line.close();
    power_cut::acknowledge(daemon.end(false));
}

/// The child role behind each state: the host comes back under its session, works what the daemon hands it, and
/// answers `TWICE` where a Find names a statement more than once and `LOST` where none names one that a Find had
/// named before the cut.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_daemon_starts_behind_a_cut_with_statements() {
    let acknowledged = power_cut::acknowledged();
    let mut faults = Vec::new();
    let payload = Payload::new();
    let (daemon, started) = Daemon::start(&payload);
    if started["state"] != "running" {
        drop(daemon);
        faults.push(format!(
            "REFUSED start: state {}, reason {}",
            started["state"], started["reason"]
        ));
        power_cut::answer(faults);
        return;
    }
    let mut line = Line::open();
    match line.bound(STATED) {
        None => faults.push("REFUSED bind".to_owned()),
        Some(handle) => {
            line.works(&handle);
            for (id, word, _) in STATEMENTS {
                match line.found(&handle, "memory", word) {
                    Ok(0) if answered(&acknowledged, "stored", id) => {
                        faults.push(format!("LOST statement {id}: no Find names it"));
                    }
                    Ok(0 | 1) => {}
                    Ok(count) => faults.push(format!("TWICE statement {id}: a Find names {count}")),
                    Err(said) => {
                        faults.push(format!("UNSAID statement {id}: its Find answers {said}"))
                    }
                }
            }
        }
    }
    line.close();
    drop(daemon);
    power_cut::answer(faults);
}

#[test]
fn the_states_a_power_cut_may_leave_store_each_statement_once() {
    let longest = format!("{}harness0/99999-unsynced", harness_directories());
    assert!(longest.len() <= 84, "too long for a data root: {longest}");
    let _sweep = Sweep;
    power_cut::check_the_states(STATED_RUN_ROLE, STATED_CHECK_ROLE, EVERY);
}
