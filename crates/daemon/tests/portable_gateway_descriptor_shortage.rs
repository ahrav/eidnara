//! An outside seat's probe (h50, attack, faults): the shipped daemon, and a bound gateway as the control, under an
//! operating system that gives the process no new descriptor for a few seconds. Every party is a child process of
//! this crate's own `eidnara-host` under a data root of the test's own.
//!
//! The fault is the process's soft `RLIMIT_NOFILE`, lowered from outside with `prlimit` to the lowest descriptor
//! number the process does not hold and raised back eight seconds later: every call that needs a new descriptor
//! fails with `EMFILE` meanwhile, and every descriptor the process already holds keeps working. It leaves out a
//! hard limit, which no process can raise back, and a system-wide table that is full (`ENFILE`).
//!
//! What holds, and the test asserts it: a gateway bound before the shortage answers Find and Read as before,
//! inside the shortage and behind it, whether the shortage is the gateway's own or the daemon's; a Bind and a
//! seeding statement inside the daemon's shortage are refused with a word that says to try again, and nothing is
//! written; `status` reads `running`; the daemon does not exit; behind the shortage a Bind binds, a seeding
//! statement is written, and every acknowledged memory reads `content`, before and after a restart.
//!
//! What the test holds last: a memory committed just ahead of the shortage has its source publication (the claim
//! sources' artifact ingest) inside it, where that ingest is refused at the create of its temporary file, having
//! written nothing; within 30 s of the shortage's end that memory and one committed behind the shortage are
//! published. At the commit that added this file they were not: the artifact store latched at the refused ingest,
//! no memory committed from then on was published, the log said `claim sources blocked` with
//! `IngestionFailClosed` once, `status` went on reading `running` and `healthy`, and a restart published them all.
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.
//! Found by the outside seat `outside-attack-faults` (h50) of the portable memory interface campaign.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Resource, Rlimit, prlimit};
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h50";

/// How long the operating system gives the process no new descriptor: past the five seconds the daemon's slice
/// loop idles between two claim slices, so one slice runs inside it.
const SHORTAGE: Duration = Duration::from_secs(8);

/// The bound on each thing that is held to serve again behind the shortage.
const AGAIN: Duration = Duration::from_secs(30);

/// A data root, a development payload and the commands of this crate's binary over them.
struct Build {
    scratch: tempfile::TempDir,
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
        Self { scratch }
    }

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.data_root())
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }

    /// Runs a lifecycle command and returns its record.
    fn lifecycle(&self, args: &[&str]) -> Value {
        let output = (self.command(args).stdin(Stdio::null()).output()).expect("the command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    fn start(&self, command: &str) -> Value {
        let payload = self.scratch.path().join("payload");
        self.lifecycle(&[command, "--payload-dir", payload.to_str().expect("UTF-8")])
    }

    /// Waits until the started daemon's store has left `store_starting`, as `search status` reports it: until then
    /// a seeding statement's outcome is unknown and a Find answers `unavailable`.
    fn ready(&self) {
        let left = within(Duration::from_secs(60), || {
            let asked = self
                .command(&["search", "status"])
                .stdin(Stdio::null())
                .output();
            let status: Value = serde_json::from_slice(&asked.expect("the command runs").stdout)
                .unwrap_or(Value::Null);
            status["kind"] == "status" && status["state"]["reason"] != "store_starting"
        });
        assert!(
            left,
            "the store did not leave store_starting within 60 s of the start"
        );
    }

    fn daemon_pid(&self) -> u32 {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        let record: Value =
            serde_json::from_slice(&std::fs::read(path).expect("the lifecycle record"))
                .expect("JSON");
        u32::try_from(record["pid"].as_u64().expect("the daemon's process id"))
            .expect("a process id")
    }

    /// Whether the daemon's process still runs this crate's binary.
    fn daemon_runs(&self, pid: u32) -> bool {
        let ours = std::fs::canonicalize(BIN).ok();
        ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours
    }

    /// Puts one memory through the seeding mode: the head it printed, or what its standard error said.
    fn seed(&self, name: &str) -> Result<Value, String> {
        let statement = json!({"workspace": WORKSPACE, "existing_project": false, "write": {"put": {
            "name": name,
            "memory": {"category": "DECISION", "summary": summary(name), "rationale": rationale(name),
                "source_kind": "user", "lineage": name}}}});
        let output = (self.command(&["gateway", "--seed", &statement.to_string()]))
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        if output.status.success() {
            serde_json::from_slice(&output.stdout).map_err(|cause| cause.to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        }
    }

    /// Whether the artifact store holds an object whose bytes are `text`: the claim sources of a memory are its
    /// summary and its rationale, each stored as one object.
    fn published(&self, text: &str) -> bool {
        let objects = self
            .data_root()
            .join("eidnara/context/kernel/artifacts/objects");
        let shards = std::fs::read_dir(objects).into_iter().flatten().flatten();
        shards
            .flat_map(|shard| {
                std::fs::read_dir(shard.path())
                    .into_iter()
                    .flatten()
                    .flatten()
            })
            .any(|object| std::fs::read(object.path()).is_ok_and(|bytes| bytes == text.as_bytes()))
    }

    fn log(&self) -> String {
        let path = self.data_root().join(".eidnara-coordination/eidnara.log");
        String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned()
    }
}

impl Drop for Build {
    /// Stops the daemon where a failed assertion left it running, ahead of the removal of its data root.
    fn drop(&mut self) {
        let _ = self.command(&["stop"]).stdin(Stdio::null()).output();
    }
}

/// A memory's summary: one word that no other memory's text holds, so a Find of the word names the memory alone.
fn summary(name: &str) -> String {
    format!("{name}zq stands as the seat wrote it")
}

fn rationale(name: &str) -> String {
    format!("the seat's reason for {name}zq")
}

/// Whether `condition` holds within `bound`, asked every 100 ms.
fn within(bound: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let began = Instant::now();
    loop {
        if condition() {
            return true;
        }
        if began.elapsed() >= bound {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

/// A process that the operating system gives no new descriptor: its soft `RLIMIT_NOFILE` stands at the lowest
/// descriptor number it does not hold, so every call of its that needs a new descriptor fails with `EMFILE`. Dropping
/// the value raises the limit back, also while a failed assertion unwinds, so that the daemon can be stopped.
struct Shortage {
    pid: Pid,
    whole: Rlimit,
}

impl Shortage {
    fn of(pid: u32) -> Self {
        let pid = Pid::from_raw(i32::try_from(pid).expect("a process id")).expect("a process id");
        let held = |number: &u64| {
            std::path::Path::new(&format!("/proc/{}/fd/{number}", pid.as_raw_nonzero())).exists()
        };
        let floor = (0..).find(|number| !held(number));
        let short = Rlimit {
            current: Some(floor.expect("a process holds finitely many descriptors")),
            maximum: hard_limit(pid.as_raw_nonzero().get()),
        };
        let whole = prlimit(Some(pid), Resource::Nofile, short).expect("the soft limit lowers");
        Self { pid, whole }
    }
}

impl Drop for Shortage {
    fn drop(&mut self) {
        // A process that has ended meanwhile has no limit to raise.
        let whole = Rlimit {
            current: self.whole.current,
            maximum: self.whole.maximum,
        };
        let _ = prlimit(Some(self.pid), Resource::Nofile, whole);
    }
}

/// The hard `RLIMIT_NOFILE` of `pid`, which the shortage leaves as it stands; `None` where it is unlimited.
fn hard_limit(pid: i32) -> Option<u64> {
    let limits =
        std::fs::read_to_string(format!("/proc/{pid}/limits")).expect("the process's limits");
    let line = (limits.lines())
        .find(|line| line.starts_with("Max open files"))
        .expect("the line of open files");
    line.split_whitespace()
        .nth(4)
        .and_then(|hard| hard.parse().ok())
}

/// A gateway process, its answers read by a thread so that every wait has a bound.
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    answers: Receiver<String>,
    handle: String,
    sent: u64,
}

impl Gateway {
    fn start(build: &Build) -> Self {
        let mut child = (build.command(&["gateway"]))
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
        Self {
            child,
            input,
            answers,
            handle: String::new(),
            sent: 0,
        }
    }

    /// Sends one line and waits 60 s for one answer line; `Null` where the gateway gave none.
    fn call(&mut self, line: &Value) -> Value {
        let Some(input) = self.input.as_mut() else {
            return Value::Null;
        };
        if writeln!(input, "{line}")
            .and_then(|()| input.flush())
            .is_err()
        {
            return Value::Null;
        }
        let answer = self.answers.recv_timeout(Duration::from_secs(60));
        answer
            .ok()
            .and_then(|line| serde_json::from_str(&line).ok())
            .unwrap_or(Value::Null)
    }

    /// Sends a Bind and keeps the handle of a bound answer; returns `bound` or the refusal word.
    fn bind(&mut self, session: &str) -> String {
        self.sent += 1;
        let bind = json!({"bind": {"request_id": format!("b-{}", self.sent), "versions": [1],
            "workspace": WORKSPACE, "principal": "p-1", "host_session": session,
            "sources": ["memory"], "operations": ["find", "read"]}});
        let answer = self.call(&bind);
        match answer["handle"].as_str() {
            Some(handle) => {
                self.handle = handle.to_owned();
                "bound".to_owned()
            }
            None => answer["refusal"].as_str().unwrap_or("no answer").to_owned(),
        }
    }

    /// A Find of `word`: the report's outcome and the keys of its results.
    fn find(&mut self, word: &str) -> (String, Vec<String>) {
        self.sent += 1;
        let line = json!({"find": {"request_id": format!("f-{}", self.sent), "handle": self.handle,
            "query": word, "sources": ["memory"], "limit": 8, "deadline_ms": 5000}});
        let answer = self.call(&line);
        let outcome = answer["sources"][0]["outcome"]
            .as_str()
            .unwrap_or("no answer")
            .to_owned();
        let results = answer["results"].as_array().into_iter().flatten();
        let keys = results.filter_map(|result| result["key"].as_str().map(str::to_owned));
        (outcome, keys.collect())
    }

    /// A Read of `head`: the outcome word, and the summary where it is `content`.
    fn read(&mut self, head: &Value) -> (String, String) {
        self.sent += 1;
        let line = json!({"read": {"request_id": format!("r-{}", self.sent), "handle": self.handle,
            "source": "memory", "key": head["object_id"], "revision": head["revision"], "deadline_ms": 5000}});
        let answer = self.call(&line);
        let outcome = answer["outcome"].as_str().unwrap_or("no answer").to_owned();
        let text = answer["content"]["summary"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        (outcome, text)
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Holds a bound gateway's Find and Read of `name`, whose head is `head`, to the answers of a store at rest.
fn served(gateway: &mut Gateway, name: &str, head: &Value, when: &str) {
    let key = head["object_id"]
        .as_str()
        .expect("the memory's key")
        .to_owned();
    let found = gateway.find(&format!("{name}zq"));
    assert_eq!(
        found,
        ("complete".to_owned(), vec![key]),
        "the Find of {name} {when}"
    );
    let read = gateway.read(head);
    assert_eq!(
        read,
        ("content".to_owned(), summary(name)),
        "the Read of {name} {when}"
    );
}

#[test]
fn the_daemon_serves_as_before_once_descriptors_are_back() {
    let build = Build::new();
    let started = build.start("start");
    assert_eq!(started["state"], "running", "start answered {started}");
    build.ready();
    let daemon = build.daemon_pid();
    let marker = build.data_root().join("eidnara/portable-seeding.marker");
    std::fs::write(marker, b"").expect("the seeding marker");

    // At rest a memory is written, served and published.
    let first = build.seed("first").expect("a memory at rest is written");
    assert!(
        within(AGAIN, || build.published(&summary("first"))),
        "at rest the build publishes a memory's claim sources"
    );
    let mut reader = Gateway::start(&build);
    assert_eq!(reader.bind("reader"), "bound", "a Bind at rest");
    served(&mut reader, "first", &first, "at rest");

    // The control: the bound gateway gets no new descriptor.
    let short = Shortage::of(reader.child.id());
    served(
        &mut reader,
        "first",
        &first,
        "inside the gateway's own shortage",
    );
    drop(short);
    served(
        &mut reader,
        "first",
        &first,
        "behind the gateway's own shortage",
    );

    // The daemon's shortage begins right behind a memory's commit, so the memory's publication falls inside it.
    let second = build
        .seed("second")
        .expect("a memory right ahead of the shortage is written");
    let short = Shortage::of(daemon);
    let began = Instant::now();
    assert!(
        !build.published(&summary("second")),
        "the claim slice ran between the commit and the shortage, so this run shows nothing: run it again"
    );
    served(
        &mut reader,
        "second",
        &second,
        "inside the daemon's shortage",
    );
    let mut late = Gateway::start(&build);
    let bind_inside = late.bind("late");
    let seed_inside = build.seed("inside");
    let status_inside = build.lifecycle(&["status"]);
    let stop_inside = build.lifecycle(&["stop"]);
    thread::sleep(SHORTAGE.saturating_sub(began.elapsed()));
    let runs_inside = build.daemon_runs(daemon);
    drop(short);

    assert!(
        ["daemon_busy", "daemon_unreachable"].contains(&bind_inside.as_str()),
        "a Bind inside the shortage answered {bind_inside}, which is no word that says to bind again"
    );
    let refused = seed_inside.expect_err("a seeding statement inside the shortage is refused");
    assert!(
        refused.contains("nothing was written"),
        "the seeding mode said: {refused}"
    );
    assert_eq!(
        status_inside["state"], "running",
        "status inside the shortage: {status_inside}"
    );
    assert_ne!(
        stop_inside["state"], "stopped",
        "stop inside the shortage: {stop_inside}"
    );
    assert!(runs_inside, "the daemon exited inside the shortage");

    // Behind the shortage: what serves again.
    assert!(
        within(AGAIN, || late.bind("late") == "bound"),
        "no Bind bound within {AGAIN:?} of the shortage's end"
    );
    served(
        &mut reader,
        "second",
        &second,
        "behind the daemon's shortage",
    );
    served(
        &mut late,
        "second",
        &second,
        "behind the daemon's shortage, on a gateway bound behind it",
    );
    let third = build
        .seed("third")
        .expect("a memory behind the shortage is written");
    served(&mut reader, "third", &third, "behind the daemon's shortage");
    assert!(
        !build.published(&summary("inside")),
        "the seeding statement refused inside the shortage was written all the same"
    );

    // Behind the shortage: what stays.
    let both =
        |build: &Build| build.published(&summary("second")) && build.published(&summary("third"));
    let caught_up = within(AGAIN, || both(&build));
    let unpublished: Vec<&str> = (["second", "third"].into_iter())
        .filter(|name| !build.published(&summary(name)))
        .collect();
    let status_behind = build.lifecycle(&["status"]);
    let log = build.log();
    let said: Vec<&str> = (log.lines())
        .filter(|line| line.contains("claim sources"))
        .collect();

    // A restart, which opens the artifact store anew: every acknowledged memory is on disk, and is published.
    drop(late);
    drop(reader);
    let restarted = build.start("restart");
    assert_eq!(
        restarted["state"], "running",
        "restart answered {restarted}"
    );
    build.ready();
    let republished = within(AGAIN, || both(&build));
    let mut reader = Gateway::start(&build);
    assert!(
        within(AGAIN, || reader.bind("reader") == "bound"),
        "a Bind behind the restart"
    );
    for (name, head) in [("first", &first), ("second", &second), ("third", &third)] {
        served(&mut reader, name, head, "behind the restart");
    }
    drop(reader);
    let stopped = build.lifecycle(&["stop"]);
    assert_eq!(
        stopped["state"], "stopped",
        "stop at rest answered {stopped}"
    );

    assert!(
        caught_up,
        "{AGAIN:?} behind {SHORTAGE:?} with no free descriptor in the daemon, the claim sources of {unpublished:?} \
         are still unpublished, and the memory committed behind the shortage is among them; status reads \
         {}/{} with checks {}; stop inside the shortage answered {}/{}; the log said {said:?}; a restart \
         published them: {republished}",
        status_behind["state"],
        status_behind["reason"],
        status_behind["checks"],
        stop_inside["state"],
        stop_inside["reason"],
    );
}
