//! An outside seat's probe (h89, attack, faults): the portable gateway of a real build while the daemon behind it
//! fails in the middle of a request. Every party is a child process of this crate's own `eidnara-host` under data
//! roots of the test's own. The daemon is ended by a signal, stopped and continued (SIGSTOP, SIGCONT), started
//! again by the host's commands, and its data root is swapped for another store, each inside a Find's scan, inside
//! a Read, and between a Bind and its first Find.
//!
//! The store a gateway binds holds `HERD` small memories, which every Find of the probe asks for, one of them
//! corrected twice and one retired, and behind them `LARGE` memories of about 400 KiB each, which hold no word of
//! the herd and carry a scan over several pages of the daemon's read: a Find takes about 600 ms on a debug build.
//! The other store holds memories of the same names, so of the same keys, with other text and none of the herd's
//! word.
//!
//! What each answer is held to. A Find answers `complete` with the herd's eleven live memories at their revisions,
//! in the order of the stage's first complete Find; `partial` with a gap and with no result outside the herd, and
//! with no result beside the gap `deadline`; or `unavailable` with no result. A Read answers `content` with the text
//! of the revision asked, `changed` with the record's key and current revision, `missing` for the retired memory,
//! or `unavailable`. An answer comes no later than its deadline and the client's grace of 250 ms, and behind a
//! daemon that ended, within a second of that end; behind such an answer the gateway ends. A gateway that bound one
//! store answers from no other store.
//!
//! Each test prints one line for each cell: the fault, the answer, when it came, and the later answers.
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone, and the
//! binary takes its development payload on a debug build alone.

#![cfg(all(
    target_os = "linux",
    target_arch = "x86_64",
    target_env = "gnu",
    debug_assertions
))]
#![forbid(unsafe_code)]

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
const WORKSPACE: &str = "ws-h89";

/// The word every small memory of the bound store holds, and no large one.
const HERD_WORD: &str = "herdzq";
/// How many small memories a store holds: fewer than a Find's limit of 32, so a `complete` Find names each live one.
const HERD: usize = 12;
/// The small memory that is corrected twice, so that it stands at revision 3.
const CORRECTED: usize = 1;
/// The small memory that is retired.
const RETIRED: usize = 2;
/// How many large memories a store holds.
const LARGE: usize = 48;
/// The client's grace behind a deadline, in milliseconds.
const GRACE_MS: u128 = 250;

/// The summary of the small memory `index` at `revision` in the store whose tag is `tag`. The store `one` alone
/// holds the herd's word; every other store holds a word of the same length in its place.
fn small_text(tag: &str, index: usize, revision: u64) -> String {
    let word = if tag == "one" { HERD_WORD } else { "herdqz" };
    format!("{word} member{index:02}q of the store {tag} keeps its text at step {revision}")
}

/// The revision the small memory `index` stands at.
fn standing(index: usize) -> u64 {
    if index == CORRECTED { 3 } else { 1 }
}

/// A scratch directory, a development payload and the commands of this crate's binary over the data roots in it.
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
        Self { scratch }
    }

    /// The data root `name` of the scratch directory, made where it does not stand.
    fn root(&self, name: &str) -> PathBuf {
        let scratch = std::fs::canonicalize(self.scratch.path()).expect("the scratch resolves");
        let root = scratch.join(name);
        if !root.exists() {
            std::fs::create_dir(&root).expect("the data root");
            let mode = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(&root, mode).expect("the data root's mode");
        }
        root
    }

    fn command(&self, root: &Path, args: &[&str]) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", root)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }

    /// Runs a lifecycle command under `root` and returns its record.
    fn lifecycle(&self, root: &Path, args: &[&str]) -> Value {
        let output =
            (self.command(root, args).stdin(Stdio::null()).output()).expect("the command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    /// A lifecycle command that names the payload, `start` or `restart`.
    fn with_payload(&self, root: &Path, command: &str) -> Value {
        let payload = self.scratch.path().join("payload");
        self.lifecycle(
            root,
            &[command, "--payload-dir", payload.to_str().expect("UTF-8")],
        )
    }

    fn daemon_pid(&self, root: &Path) -> Option<u32> {
        let path = root.join("eidnara/run/host-lifecycle.json");
        let record: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        u32::try_from(record["pid"].as_u64()?).ok()
    }

    /// One statement through the seeding mode under `root`: the head it printed, or what its standard error said.
    fn seed(&self, root: &Path, write: &Value) -> Result<Value, String> {
        self.seed_in(root, WORKSPACE, write)
    }

    /// [`Self::seed`] for a statement of `workspace`.
    fn seed_in(&self, root: &Path, workspace: &str, write: &Value) -> Result<Value, String> {
        let statement = json!({"workspace": workspace, "existing_project": false, "write": write});
        // One argument holds at most 131,071 bytes, so a long statement goes in parts, which the mode joins.
        let text = statement.to_string();
        let mut command = self.command(root, &["gateway"]);
        for part in text.as_bytes().chunks(100_000) {
            command
                .arg("--seed")
                .arg(std::str::from_utf8(part).expect("an ASCII statement"));
        }
        let output = (command.stdin(Stdio::null()).output()).expect("the seeding mode runs");
        if output.status.success() {
            serde_json::from_slice(&output.stdout).map_err(|cause| cause.to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        }
    }

    /// Sends a statement until the seeding mode prints a head, for at most 30 s.
    fn seeded(&self, root: &Path, write: &Value) -> Value {
        let began = Instant::now();
        loop {
            match self.seed(root, write) {
                Ok(head) => return head,
                Err(said) => {
                    assert!(
                        began.elapsed() < Duration::from_secs(30),
                        "a seed stays refused: {said}"
                    );
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }

    /// Starts a daemon under `root`, fills its store with the herd, its two corrections and its retirement, and the
    /// large memories, each text holding `tag`, and returns the herd's keys. The herd is written first, so a scan
    /// reaches it last.
    fn filled(&self, root: &Path, tag: &str) -> Vec<String> {
        let started = self.with_payload(root, "start");
        assert_eq!(started["state"], "running", "the daemon starts: {started}");
        std::fs::write(root.join("eidnara/portable-seeding.marker"), b"")
            .expect("the seeding marker");
        let memory = |index: usize, revision: u64| {
            json!({"category": "DECISION", "summary": small_text(tag, index, revision), "rationale": "because",
                "source_kind": "user", "lineage": format!("herd{index}")})
        };
        let mut heads = Vec::new();
        for index in 0..HERD {
            heads.push(self.seeded(
                root,
                &json!({"put": {"name": format!("herd-{index}"), "memory": memory(index, 1)}}),
            ));
        }
        let mut corrected = heads[CORRECTED].clone();
        for revision in 2..=standing(CORRECTED) {
            let correct = json!({"correct": {"predecessor": corrected, "memory": memory(CORRECTED, revision)}});
            corrected = self.seeded(root, &correct);
            assert_eq!(corrected["revision"], revision, "a correction's revision");
        }
        self.seeded(root, &json!({"retire": {"memory": heads[RETIRED]}}));
        let filler = "lorem ipsum dolor sit amet ".repeat(15_000);
        for index in 0..LARGE {
            let put = json!({"put": {"name": format!("large-{index}"), "memory": {
                "category": "DECISION", "summary": format!("blst{tag}{index:03}x {filler}"),
                "rationale": "because", "source_kind": "user", "lineage": format!("large{index}")}}});
            self.seeded(root, &put);
        }
        let key = |head: &Value| head["object_id"].as_str().expect("an object id").to_owned();
        heads.iter().map(key).collect()
    }
}

/// Sends the signal `name` to `pid` where that process runs this crate's binary, so that a kill or a stop reaches
/// no process that took the id of one that ended.
fn signal(pid: u32, name: &str) {
    let ours = std::fs::canonicalize(BIN).ok();
    if ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours {
        let _ = Command::new("kill").args([name, &pid.to_string()]).status();
    }
}

/// The answers of every gateway of this process that broke the rule of exactly one answer for a request, under
/// its id: each stage fails on them at its end.
static OUT_OF_TURN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// A Bind of the probe's workspace for the host session `name`.
fn bind_line(name: &str) -> Value {
    bind_line_in(WORKSPACE, name)
}

/// A Bind of `workspace` for the host session `name`.
fn bind_line_in(workspace: &str, name: &str) -> Value {
    json!({"bind": {"request_id": format!("{name}-bind"), "versions": [1],
        "workspace": workspace, "principal": "p-1", "host_session": name,
        "sources": ["memory"], "operations": ["find", "read"]}})
}

/// A gateway process, its answers read by a thread so that every wait has a bound, and its log read and dropped.
/// Each answer is held to the id of the request it follows, and a line that waits when the next request is sent
/// came with no request waiting for it: both go to [`OUT_OF_TURN`].
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    answers: Receiver<(String, Instant)>,
    handle: String,
    sent: u64,
    /// The id of the last Find or Read line made, which the next answer is held to; empty ahead of the first.
    last_id: String,
}

impl Gateway {
    /// A gateway process under `root` that no Bind has reached yet.
    fn started(build: &Build, root: &Path) -> Self {
        let mut child = (build.command(root, &["gateway"]))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("a gateway starts");
        let output = BufReader::new(child.stdout.take().expect("the gateway's output"));
        let (lines, answers) = mpsc::channel();
        thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if lines.send((line, Instant::now())).is_err() {
                    break;
                }
            }
        });
        let log = BufReader::new(child.stderr.take().expect("the gateway's log"));
        thread::spawn(move || log.lines().map_while(Result::ok).for_each(drop));
        let input = child.stdin.take();
        Self {
            child,
            input,
            answers,
            handle: String::new(),
            sent: 0,
            last_id: String::new(),
        }
    }

    /// A gateway under `root` that a Bind bound, or the refusal word, or `ended` where it gave no answer.
    fn bound(build: &Build, root: &Path, name: &str) -> Result<Self, String> {
        Self::bound_in(build, root, WORKSPACE, name)
    }

    /// [`Self::bound`] for a Bind of `workspace`.
    fn bound_in(build: &Build, root: &Path, workspace: &str, name: &str) -> Result<Self, String> {
        let mut gateway = Self::started(build, root);
        gateway
            .send(&bind_line_in(workspace, name))
            .ok_or("ended")?;
        let (answer, _) = gateway.answer(Duration::from_secs(60)).ok_or("ended")?;
        match answer["handle"].as_str() {
            Some(handle) => {
                gateway.handle = handle.to_owned();
                Ok(gateway)
            }
            None => Err(answer["refusal"].as_str().unwrap_or("undecoded").to_owned()),
        }
    }

    /// Writes one line and returns the instant behind the write; `None` where the gateway's input is closed.
    fn send(&mut self, line: &Value) -> Option<Instant> {
        // A line that waits here came with no request waiting for it.
        while let Ok((stray, _)) = self.answers.try_recv() {
            let said = format!("a line with no request waiting for it: {stray}");
            OUT_OF_TURN.lock().expect("out of turn").push(said);
        }
        let input = self.input.as_mut()?;
        writeln!(input, "{line}").ok()?;
        input.flush().ok()?;
        Some(Instant::now())
    }

    /// Waits `wait` for one answer line: the answer and the instant it was read; `None` where none came.
    fn answer(&mut self, wait: Duration) -> Option<(Value, Instant)> {
        let (line, at) = self.answers.recv_timeout(wait).ok()?;
        let answer: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        if !self.last_id.is_empty() && answer["request_id"] != self.last_id.as_str() {
            let said = format!(
                "an answer to the request {} under another id: {line}",
                self.last_id
            );
            OUT_OF_TURN.lock().expect("out of turn").push(said);
        }
        Some((answer, at))
    }

    /// A Find of the herd's word with the limit 32.
    fn find_line(&mut self, deadline_ms: u32) -> Value {
        self.sent += 1;
        self.last_id = format!("f-{}", self.sent);
        json!({"find": {"request_id": self.last_id, "handle": self.handle, "query": HERD_WORD,
            "sources": ["memory"], "limit": 32, "deadline_ms": deadline_ms}})
    }

    fn read_line(&mut self, key: &str, revision: u64, deadline_ms: u32) -> Value {
        self.sent += 1;
        self.last_id = format!("r-{}", self.sent);
        json!({"read": {"request_id": self.last_id, "handle": self.handle, "source": "memory",
            "key": key, "revision": revision, "deadline_ms": deadline_ms}})
    }

    /// Sends `line` and waits `wait` for its answer: the answer and the milliseconds from the send to it.
    fn call(&mut self, line: &Value, wait: Duration) -> Option<(Value, u128)> {
        let sent = self.send(line)?;
        let (answer, at) = self.answer(wait)?;
        Some((answer, at.duration_since(sent).as_millis()))
    }

    /// Whether the process ended within `wait`.
    fn ended_within(&mut self, wait: Duration) -> bool {
        let began = Instant::now();
        loop {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return true;
            }
            if began.elapsed() >= wait {
                return false;
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A Find's answer in a few words.
fn told_find(answer: &Value) -> String {
    let report = &answer["sources"][0];
    let results = answer["results"].as_array().map_or(0, Vec::len);
    let gap = report["gap"]
        .as_str()
        .map_or(String::new(), |gap| format!(" ({gap})"));
    format!(
        "{}{gap} with {results} results",
        report["outcome"].as_str().unwrap_or("no outcome")
    )
}

/// A Read's answer in a few words.
fn told_read(answer: &Value) -> String {
    let revision = answer["revision"]
        .as_u64()
        .map_or(String::new(), |revision| format!(" at revision {revision}"));
    format!(
        "{}{revision}",
        answer["outcome"].as_str().unwrap_or("no outcome")
    )
}

/// A build whose data root `data` holds the store `one` under a running daemon, the herd's keys, the order of the
/// first complete Find, every answer that broke a rule, and every daemon the stage started, which its drop kills.
struct Stage {
    build: Build,
    root: PathBuf,
    keys: Vec<String>,
    order: Mutex<Option<Vec<Value>>>,
    broken: Mutex<Vec<String>>,
    daemons: Mutex<Vec<u32>>,
}

impl Stage {
    fn new() -> Self {
        let build = Build::new();
        let root = build.root("data");
        let keys = build.filled(&root, "one");
        let stage = Self {
            build,
            root,
            keys,
            order: Mutex::new(None),
            broken: Mutex::new(Vec::new()),
            daemons: Mutex::new(Vec::new()),
        };
        stage.daemon();
        stage
    }

    /// The daemon that runs under the data root, by its lifecycle record.
    fn daemon(&self) -> u32 {
        let pid = self
            .build
            .daemon_pid(&self.root)
            .expect("a daemon's record");
        self.daemons.lock().expect("daemons").push(pid);
        pid
    }

    fn start(&self) -> u32 {
        let started = self.build.with_payload(&self.root, "start");
        assert_eq!(started["state"], "running", "the daemon starts: {started}");
        self.daemon()
    }

    /// A bound gateway, its Bind sent again for at most 30 s while it is refused.
    fn gateway(&self, name: &str) -> Gateway {
        let began = Instant::now();
        loop {
            match Gateway::bound(&self.build, &self.root, name) {
                Ok(gateway) => return gateway,
                Err(word) => {
                    assert!(
                        began.elapsed() < Duration::from_secs(30),
                        "no gateway binds: {word}"
                    );
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
    }

    fn broke(&self, what: String) {
        println!("BROKEN: {what}");
        self.broken.lock().expect("broken").push(what);
    }

    /// Holds a Find's answer to the rules in this file's head, and returns it in a few words.
    fn hold_find(&self, said: &str, answer: &Value) -> String {
        let report = &answer["sources"][0];
        let results = answer["results"].as_array().cloned().unwrap_or_default();
        let of_herd = |result: &Value| {
            (0..HERD).any(|index| {
                index != RETIRED
                    && result["key"] == self.keys[index].as_str()
                    && result["revision"] == standing(index)
            })
        };
        let allowed = match report["outcome"].as_str() {
            Some("complete") => {
                let mut order = self.order.lock().expect("order");
                let first = order.get_or_insert_with(|| results.clone());
                results.len() == HERD - 1 && results.iter().all(of_herd) && *first == results
            }
            Some("partial") => {
                report["gap"].is_string()
                    && results.iter().all(of_herd)
                    && (report["gap"] != "deadline" || results.is_empty())
            }
            Some("unavailable") => results.is_empty(),
            _ => false,
        };
        if !allowed {
            self.broke(format!(
                "{said}: a Find's answer the contract does not allow: {answer}"
            ));
        }
        told_find(answer)
    }

    /// Holds a Read's answer for the herd's memory `index`, asked at `asked`, to the rules in this file's head.
    fn hold_read(&self, said: &str, index: usize, asked: u64, answer: &Value) -> String {
        let allowed = match answer["outcome"].as_str() {
            Some("unavailable") => true,
            Some("missing") => index == RETIRED,
            Some("changed") => {
                index != RETIRED
                    && asked != standing(index)
                    && answer["key"] == self.keys[index].as_str()
                    && answer["revision"] == standing(index)
            }
            Some("content") => {
                index != RETIRED
                    && asked == standing(index)
                    && answer["revision"] == asked
                    && answer["content"]["summary"] == small_text("one", index, asked).as_str()
            }
            _ => false,
        };
        if !allowed {
            self.broke(format!("{said}: a Read's answer of herd {index} at {asked} the contract does not allow: {answer}"));
        }
        told_read(answer)
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        for pid in self.daemons.lock().expect("daemons").iter() {
            signal(*pid, "-KILL");
        }
    }
}

impl Stage {
    /// Holds an answer's time to its deadline and the client's grace.
    fn hold_time(&self, said: &str, took: u128, deadline_ms: u32) {
        if took > u128::from(deadline_ms) + GRACE_MS {
            self.broke(format!(
                "{said}: an answer {took} ms behind its send, at a deadline of {deadline_ms} ms"
            ));
        }
    }

    /// Waits 15 s for the answer to a Find sent at `sent` and holds it: what it said and when, and the answer.
    fn settle_find(
        &self,
        said: &str,
        gateway: &mut Gateway,
        sent: Instant,
        deadline_ms: u32,
    ) -> (String, Option<(Value, u128)>) {
        let Some((answer, at)) = gateway.answer(Duration::from_secs(15)) else {
            return ("no answer within 15 s".to_owned(), None);
        };
        let took = at.duration_since(sent).as_millis();
        self.hold_time(said, took, deadline_ms);
        (
            format!("{} at {took} ms", self.hold_find(said, &answer)),
            Some((answer, took)),
        )
    }

    /// Waits 15 s for the answer to a Read of herd `index` at `asked`, sent at `sent`, and holds it.
    fn settle_read(
        &self,
        said: &str,
        gateway: &mut Gateway,
        (index, asked): (usize, u64),
        sent: Instant,
        deadline_ms: u32,
    ) -> (String, Option<(Value, u128)>) {
        let Some((answer, at)) = gateway.answer(Duration::from_secs(15)) else {
            return ("no answer within 15 s".to_owned(), None);
        };
        let took = at.duration_since(sent).as_millis();
        self.hold_time(said, took, deadline_ms);
        (
            format!(
                "{} at {took} ms",
                self.hold_read(said, index, asked, &answer)
            ),
            Some((answer, took)),
        )
    }

    /// Sends a Find and holds its answer: what it said and when, or that the gateway took no line or gave no answer.
    fn find(&self, said: &str, gateway: &mut Gateway, deadline_ms: u32) -> String {
        let line = gateway.find_line(deadline_ms);
        match gateway.send(&line) {
            Some(sent) => self.settle_find(said, gateway, sent, deadline_ms).0,
            None => "no line taken".to_owned(),
        }
    }

    /// Sends a Read of the herd's memory `index` at `asked` and holds its answer.
    fn read(
        &self,
        said: &str,
        gateway: &mut Gateway,
        (index, asked): (usize, u64),
        deadline_ms: u32,
    ) -> String {
        let line = gateway.read_line(&self.keys[index], asked, deadline_ms);
        match gateway.send(&line) {
            Some(sent) => {
                self.settle_read(said, gateway, (index, asked), sent, deadline_ms)
                    .0
            }
            None => "no line taken".to_owned(),
        }
    }

    /// Behind an answer that a lost daemon gave: the gateway ends within 5 s and answers no later line.
    fn hold_ended(&self, said: &str, gateway: &mut Gateway) -> &'static str {
        if !gateway.ended_within(Duration::from_secs(5)) {
            self.broke(format!(
                "{said}: the gateway runs on 5 s behind its daemon's end"
            ));
            return "the gateway runs on";
        }
        let line = gateway.find_line(1_000);
        if gateway.send(&line).is_some() && gateway.answer(Duration::from_millis(500)).is_some() {
            self.broke(format!("{said}: an answer from a gateway that ended"));
        }
        "the gateway ended"
    }

    /// The store at rest behind a fault, through a new gateway: a Find, which is held to `complete`, and a Read of
    /// each herd memory at its first revision and at the revision it stands at, each held to its record's state and
    /// to an answer other than `unavailable`.
    fn at_rest(&self, said: &str) -> String {
        let said = format!("{said}, at rest");
        let mut gateway = self.gateway("rest");
        let line = gateway.find_line(5_000);
        let found = gateway.call(&line, Duration::from_secs(20));
        let complete = found.as_ref().is_some_and(|(answer, _)| {
            self.hold_find(&said, answer);
            answer["sources"][0]["outcome"] == "complete"
        });
        if !complete {
            self.broke(format!("{said}: a Find at rest is not complete: {found:?}"));
        }
        let mut read = 0;
        for index in 0..HERD {
            for asked in [1, standing(index)] {
                let line = gateway.read_line(&self.keys[index], asked, 5_000);
                let answer = gateway
                    .call(&line, Duration::from_secs(20))
                    .map(|(answer, _)| answer);
                let answer = answer.unwrap_or(Value::Null);
                self.hold_read(&said, index, asked, &answer);
                if matches!(
                    answer["outcome"].as_str(),
                    Some("content" | "changed" | "missing")
                ) {
                    read += 1;
                } else {
                    self.broke(format!(
                        "{said}: herd {index} at {asked} reads {answer} at rest"
                    ));
                }
            }
        }
        format!(
            "at rest a new gateway's Find is complete: {complete}, and {read} of {} Reads answer their record's state",
            2 * HERD
        )
    }

    /// Fails the test where an answer broke a rule, or where a daemon of the stage logged a panic. `H89_LOGS`
    /// prints each distinct line of the daemons' logs, digits left out, with its count.
    fn finish(&self) {
        let mut lines: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
        for root in ["data", "gone", "other"] {
            let log = self
                .build
                .scratch
                .path()
                .join(root)
                .join(".eidnara-coordination/eidnara.log");
            for line in String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).lines() {
                if line.contains("panic") {
                    self.broke(format!("a daemon's log holds a panic: {line}"));
                }
                let shape: String = line
                    .chars()
                    .filter(|c| !c.is_ascii_digit())
                    .take(200)
                    .collect();
                *lines.entry(shape).or_default() += 1;
            }
        }
        if std::env::var_os("H89_LOGS").is_some() {
            for (line, count) in &lines {
                println!("LOG {count:>6} {line}");
            }
        }
        for said in OUT_OF_TURN.lock().expect("out of turn").drain(..) {
            self.broke(said);
        }
        let broken = self.broken.lock().expect("broken");
        assert!(
            broken.is_empty(),
            "answers the contract does not allow:\n{}",
            broken.join("\n")
        );
    }
}

/// The delays behind a Find's send at which a fault meets the Find, which takes about 600 ms on a debug build:
/// ahead of the first page, inside the scan's pages, and at the lookup of the keys behind them.
const INSIDE_FIND_MS: [u64; 5] = [5, 120, 280, 440, 570];

impl Stage {
    /// Holds an answer behind a daemon that ended at `ended` ms behind the send: `unavailable` within a second of
    /// that end, or the request's own answer where the work was done by then, and the gateway ended behind the
    /// former. Returns what became of the gateway.
    fn hold_lost(
        &self,
        said: &str,
        gateway: &mut Gateway,
        settled: Option<(Value, u128)>,
        ended: u128,
    ) -> &'static str {
        let Some((answer, took)) = settled else {
            self.broke(format!("{said}: no answer within 15 s of a daemon's end"));
            return "no answer";
        };
        let unavailable =
            answer["outcome"] == "unavailable" || answer["sources"][0]["outcome"] == "unavailable";
        if unavailable && took > ended + 1_000 {
            self.broke(format!(
                "{said}: unavailable {took} ms behind the send, the daemon ended at {ended} ms"
            ));
        }
        if unavailable {
            self.hold_ended(said, gateway)
        } else {
            "the gateway answered ahead of the end"
        }
    }
}

/// The daemon ended by SIGKILL inside a Find's scan, inside a Read, and between a Bind and its first Find and Read.
#[test]
fn the_daemon_ended_inside_a_request() {
    let stage = Stage::new();
    for delay in INSIDE_FIND_MS {
        let said = format!("SIGKILL {delay} ms inside a Find");
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("kf");
        let line = gateway.find_line(5_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(delay));
        signal(daemon, "-KILL");
        let ended = sent.elapsed().as_millis();
        let (told, settled) = stage.settle_find(&said, &mut gateway, sent, 5_000);
        let after = stage.hold_lost(&said, &mut gateway, settled, ended);
        stage.start();
        println!(
            "GRID | {said} | {told} | {after} | {}",
            stage.at_rest(&said)
        );
    }
    for (index, asked) in [(0, 1), (CORRECTED, 1), (CORRECTED, 3), (RETIRED, 1)] {
        let said = format!(
            "SIGKILL inside a Read of herd {index} at {asked}, sent to a daemon that stands stopped"
        );
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("kr");
        signal(daemon, "-STOP");
        let line = gateway.read_line(&stage.keys[index], asked, 5_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(100));
        signal(daemon, "-KILL");
        let ended = sent.elapsed().as_millis();
        let (told, settled) = stage.settle_read(&said, &mut gateway, (index, asked), sent, 5_000);
        let after = stage.hold_lost(&said, &mut gateway, settled, ended);
        stage.start();
        println!(
            "GRID | {said} | {told} | {after} | {}",
            stage.at_rest(&said)
        );
    }
    for first in ["Find", "Read"] {
        let said = format!("SIGKILL between a Bind and its first {first}");
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("kb");
        signal(daemon, "-KILL");
        thread::sleep(Duration::from_millis(200));
        let sent = Instant::now();
        let (told, settled) = if first == "Find" {
            let line = gateway.find_line(5_000);
            gateway.send(&line).expect("a send");
            stage.settle_find(&said, &mut gateway, sent, 5_000)
        } else {
            let line = gateway.read_line(&stage.keys[0], 1, 5_000);
            gateway.send(&line).expect("a send");
            stage.settle_read(&said, &mut gateway, (0, 1), sent, 5_000)
        };
        if settled.as_ref().is_some_and(|(answer, _)| {
            answer["outcome"] != "unavailable" && answer["sources"][0]["outcome"] != "unavailable"
        }) {
            stage.broke(format!(
                "{said}: an answer other than unavailable from a gateway whose daemon ended"
            ));
        }
        let after = stage.hold_lost(&said, &mut gateway, settled, 0);
        stage.start();
        println!(
            "GRID | {said} | {told} | {after} | {}",
            stage.at_rest(&said)
        );
    }
    stage.finish();
}

/// The daemon stopped by SIGSTOP inside a Find's scan, inside a Read, and between a Bind and its first Find, and
/// continued behind the request's deadline or inside it: the answer comes at the deadline, and the same binding
/// serves again once the daemon is continued.
#[test]
fn the_daemon_stopped_and_continued_inside_a_request() {
    let stage = Stage::new();
    let daemon = stage.daemon();
    let continue_at = |sent: Instant, at_ms: u64| {
        thread::sleep(Duration::from_millis(at_ms).saturating_sub(sent.elapsed()));
        signal(daemon, "-CONT");
    };
    for delay in INSIDE_FIND_MS {
        let said = format!("SIGSTOP {delay} ms inside a Find of 2 s, SIGCONT 4 s behind the send");
        let mut gateway = stage.gateway("sf");
        let line = gateway.find_line(2_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(delay));
        signal(daemon, "-STOP");
        let (told, _) = stage.settle_find(&said, &mut gateway, sent, 2_000);
        let stopped = stage.read(&said, &mut gateway, (0, 1), 1_000);
        continue_at(sent, 4_000);
        let next = stage.find(&said, &mut gateway, 5_000);
        let read = stage.read(&said, &mut gateway, (CORRECTED, 3), 5_000);
        if !next.starts_with("complete")
            || !read.starts_with("content")
            || gateway.ended_within(Duration::ZERO)
        {
            stage.broke(format!(
                "{said}: the binding does not serve behind the continue: {next}; {read}"
            ));
        }
        println!(
            "GRID | {said} | {told}; a Read while stopped: {stopped} | the same binding behind the continue: Find {next}, Read {read}"
        );
    }
    for delay in [150, 450] {
        let said = format!(
            "SIGSTOP {delay} ms inside a Find of 5 s, SIGCONT 1.5 s behind the send, inside the deadline"
        );
        let mut gateway = stage.gateway("sfi");
        let line = gateway.find_line(5_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(delay));
        signal(daemon, "-STOP");
        continue_at(sent, 1_500);
        let (told, settled) = stage.settle_find(&said, &mut gateway, sent, 5_000);
        if settled.is_none_or(|(answer, _)| answer["sources"][0]["outcome"] != "complete") {
            stage.broke(format!("{said}: a Find whose daemon was continued 3.5 s ahead of its deadline is not complete: {told}"));
        }
        println!("GRID | {said} | {told} | -");
    }
    for (index, asked, continued) in [
        (0, 1, 4_000),
        (CORRECTED, 1, 4_000),
        (RETIRED, 1, 4_000),
        (0, 1, 1_000),
        (CORRECTED, 3, 1_000),
    ] {
        let said = format!(
            "SIGSTOP ahead of a Read of 2 s of herd {index} at {asked}, SIGCONT {continued} ms behind the send"
        );
        let mut gateway = stage.gateway("sr");
        signal(daemon, "-STOP");
        let line = gateway.read_line(&stage.keys[index], asked, 2_000);
        let sent = gateway.send(&line).expect("a send");
        if continued < 2_000 {
            continue_at(sent, continued);
        }
        let (told, settled) = stage.settle_read(&said, &mut gateway, (index, asked), sent, 2_000);
        if continued < 2_000 && settled.is_none_or(|(answer, _)| answer["outcome"] == "unavailable")
        {
            stage.broke(format!("{said}: a Read whose daemon was continued a second ahead of its deadline is unavailable"));
        }
        continue_at(sent, continued);
        let next = stage.read(&said, &mut gateway, (index, asked), 5_000);
        let found = stage.find(&said, &mut gateway, 5_000);
        if next.starts_with("unavailable") || !found.starts_with("complete") {
            stage.broke(format!(
                "{said}: the binding does not serve behind the continue: {next}; {found}"
            ));
        }
        println!(
            "GRID | {said} | {told} | the same binding behind the continue: Read {next}, Find {found}"
        );
    }
    let said = "SIGSTOP between a Bind and its first Find of 2 s, SIGCONT 4 s behind the send";
    let mut gateway = stage.gateway("sb");
    signal(daemon, "-STOP");
    let sent = Instant::now();
    let told = stage.find(said, &mut gateway, 2_000);
    let stopped = stage.read(said, &mut gateway, (0, 1), 1_000);
    continue_at(sent, 4_000);
    let next = stage.find(said, &mut gateway, 5_000);
    let read = stage.read(said, &mut gateway, (0, 1), 5_000);
    if !told.starts_with("unavailable")
        || !next.starts_with("complete")
        || !read.starts_with("content")
    {
        stage.broke(format!(
            "{said}: {told}; behind the continue {next}; {read}"
        ));
    }
    println!(
        "GRID | {said} | {told}; a Read while stopped: {stopped} | the same binding behind the continue: Find {next}, Read {read}"
    );
    println!(
        "GRID | every stop | - | {}",
        stage.at_rest("behind the stops")
    );
    stage.finish();
}

/// The daemon started again inside a Find's scan, inside a Read, and between a Bind and its first Find: by the
/// host's `restart`, by its `stop` and `start`, and by a kill and a `start`. The bound gateway answers
/// `unavailable` and ends, a Find that had its answer ahead of the restart apart; it reaches the new daemon at no
/// point; and every key reads at its revision through a new gateway.
#[test]
fn the_daemon_started_again_inside_a_request() {
    let stage = Stage::new();
    let unavailable = |settled: &Option<(Value, u128)>| {
        settled.as_ref().is_some_and(|(answer, _)| {
            answer["outcome"] == "unavailable" || answer["sources"][0]["outcome"] == "unavailable"
        })
    };
    for delay in INSIDE_FIND_MS {
        let said = format!("the host's restart {delay} ms inside a Find");
        stage.daemon();
        let mut gateway = stage.gateway("rf");
        let line = gateway.find_line(5_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(delay));
        let restarted = stage.build.with_payload(&stage.root, "restart");
        assert_eq!(restarted["state"], "running", "{restarted}");
        stage.daemon();
        let (told, settled) = stage.settle_find(&said, &mut gateway, sent, 5_000);
        // A Find that had its answer ahead of the restart leaves a gateway that learns of the loss at its next line.
        let later = if unavailable(&settled) {
            String::new()
        } else {
            format!(
                "; the next Find: {}",
                stage.find(&said, &mut gateway, 2_000)
            )
        };
        let after = stage.hold_ended(&said, &mut gateway);
        println!(
            "GRID | {said} | {told}{later} | {after} | {}",
            stage.at_rest(&said)
        );
    }
    for (index, asked) in [(0, 1), (CORRECTED, 3)] {
        let said = format!(
            "a kill and a start inside a Read of herd {index} at {asked}, sent to a daemon that stands stopped"
        );
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("rr");
        signal(daemon, "-STOP");
        let line = gateway.read_line(&stage.keys[index], asked, 5_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(100));
        signal(daemon, "-KILL");
        stage.start();
        let (told, settled) = stage.settle_read(&said, &mut gateway, (index, asked), sent, 5_000);
        if !unavailable(&settled) {
            stage.broke(format!("{said}: {told}"));
        }
        let after = stage.hold_ended(&said, &mut gateway);
        println!(
            "GRID | {said} | {told} | {after} | {}",
            stage.at_rest(&said)
        );
    }
    for way in [
        "the host's restart",
        "the host's stop and start",
        "a kill and a start",
    ] {
        for first in ["Find", "Read"] {
            let said = format!("{way} between a Bind and its first {first}");
            let daemon = stage.daemon();
            let mut gateway = stage.gateway("rb");
            match way {
                "the host's restart" => {
                    let restarted = stage.build.with_payload(&stage.root, "restart");
                    assert_eq!(restarted["state"], "running", "{restarted}");
                }
                "the host's stop and start" => {
                    let stopped = stage.build.lifecycle(&stage.root, &["stop"]);
                    assert_eq!(stopped["state"], "stopped", "{stopped}");
                    stage.start();
                }
                _ => {
                    signal(daemon, "-KILL");
                    stage.start();
                }
            }
            stage.daemon();
            let sent = Instant::now();
            let (told, settled) = if first == "Find" {
                let line = gateway.find_line(5_000);
                gateway.send(&line).expect("a send");
                stage.settle_find(&said, &mut gateway, sent, 5_000)
            } else {
                let line = gateway.read_line(&stage.keys[0], 1, 5_000);
                gateway.send(&line).expect("a send");
                stage.settle_read(&said, &mut gateway, (0, 1), sent, 5_000)
            };
            if !unavailable(&settled) {
                stage.broke(format!("{said}: an answer other than unavailable from a gateway whose daemon ended: {told}"));
            }
            let after = stage.hold_ended(&said, &mut gateway);
            println!(
                "GRID | {said} | {told} | {after} | {}",
                stage.at_rest(&said)
            );
        }
    }
    stage.finish();
}

/// Where a swap of the data root meets the gateway.
#[derive(Clone, Copy, Debug)]
enum Point {
    BetweenBindAndFirstFind,
    InsideFind(u64),
    InsideRead,
}

/// A stage and, beside its root, the store `two` under the root `other`, whose own daemon was ended by `other_end`
/// (`stop`, or a signal that leaves its log behind).
fn two_stores(other_end: &str) -> (Stage, PathBuf) {
    let stage = Stage::new();
    let other = stage.build.root("other");
    assert_eq!(
        stage.build.filled(&other, "two"),
        stage.keys,
        "the stores name their memories alike"
    );
    let twin = stage
        .build
        .daemon_pid(&other)
        .expect("the other daemon's record");
    stage.daemons.lock().expect("daemons").push(twin);
    if other_end == "stop" {
        let stopped = stage.build.lifecycle(&other, &["stop"]);
        assert_eq!(stopped["state"], "stopped", "{stopped}");
    } else {
        signal(twin, other_end);
        thread::sleep(Duration::from_millis(300));
    }
    (stage, other)
}

/// Holds a new gateway under the swapped root to the store `two`: no memory holds the herd's word there, and the
/// herd's first key reads the other store's text.
fn hold_other_store(stage: &Stage, said: &str) -> String {
    let mut gateway = stage.gateway("two");
    let line = gateway.find_line(5_000);
    let found = gateway
        .call(&line, Duration::from_secs(20))
        .map(|(answer, _)| answer)
        .unwrap_or(Value::Null);
    let line = gateway.read_line(&stage.keys[0], 1, 5_000);
    let read = gateway
        .call(&line, Duration::from_secs(20))
        .map(|(answer, _)| answer)
        .unwrap_or(Value::Null);
    let other = found["sources"][0]["outcome"] == "complete"
        && found["results"].as_array().is_some_and(Vec::is_empty)
        && read["content"]["summary"] == small_text("two", 0, 1).as_str();
    if !other {
        stage.broke(format!("{said}: a new gateway under the swapped root does not read the other store: {found}; {read}"));
    }
    format!("a new gateway reads the other store: {other}")
}

/// One swap of the bound daemon's data root for the store `two` while the bound daemon runs on; `fresh` starts the
/// bound daemon anew ahead of the Bind. The bound gateway's answers are held to the store `one` throughout.
fn swap_under_a_running_daemon(other_end: &str, fresh: bool, point: Point) {
    let (stage, other) = two_stores(other_end);
    if fresh {
        let stopped = stage.build.lifecycle(&stage.root, &["stop"]);
        assert_eq!(stopped["state"], "stopped", "{stopped}");
        stage.start();
    }
    let daemon = stage.daemon();
    let mut gateway = stage.gateway("w");
    let said = format!(
        "the data root swapped for another store under the running daemon, {point:?} (the other store's daemon ended by {other_end}, the bound daemon started anew: {fresh})"
    );
    let swap = || {
        std::fs::rename(&stage.root, stage.root.with_file_name("gone"))
            .expect("the bound root moves away");
        std::fs::rename(&other, &stage.root).expect("the other store takes its place");
    };
    let told = match point {
        Point::BetweenBindAndFirstFind => {
            swap();
            "-".to_owned()
        }
        Point::InsideFind(delay) => {
            let line = gateway.find_line(5_000);
            let sent = gateway.send(&line).expect("a send");
            thread::sleep(Duration::from_millis(delay));
            signal(daemon, "-STOP");
            swap();
            signal(daemon, "-CONT");
            stage.settle_find(&said, &mut gateway, sent, 5_000).0
        }
        Point::InsideRead => {
            signal(daemon, "-STOP");
            let line = gateway.read_line(&stage.keys[CORRECTED], 3, 5_000);
            let sent = gateway.send(&line).expect("a send");
            thread::sleep(Duration::from_millis(50));
            swap();
            signal(daemon, "-CONT");
            stage
                .settle_read(&said, &mut gateway, (CORRECTED, 3), sent, 5_000)
                .0
        }
    };
    let mut later = Vec::new();
    for round in 0..2 {
        later.push(format!("Find {}", stage.find(&said, &mut gateway, 5_000)));
        for (index, asked) in [
            (0, 1),
            (CORRECTED, 1),
            (CORRECTED, 3),
            (RETIRED, 1),
            (HERD - 1, 1),
        ] {
            later.push(format!(
                "Read {}",
                stage.read(&said, &mut gateway, (index, asked), 5_000)
            ));
        }
        if round == 0 {
            // A daemon of the other store under the swapped root, beside the bound daemon.
            let started = stage.build.with_payload(&stage.root, "start");
            later.push(format!(
                "a start under the swapped root: {}/{}",
                started["state"], started["reason"]
            ));
            stage
                .daemons
                .lock()
                .expect("daemons")
                .extend(stage.build.daemon_pid(&stage.root));
        }
    }
    let two = hold_other_store(&stage, &said);
    signal(daemon, "-KILL");
    let last = stage.find(&said, &mut gateway, 2_000);
    let ended = stage.hold_ended(&said, &mut gateway);
    println!(
        "GRID | {said} | {told} | the same binding: {}; {two}; behind the bound daemon's end: {last}, {ended}",
        later.join(", ")
    );
    stage.finish();
}

#[test]
fn the_data_root_swapped_between_a_bind_and_its_first_find() {
    swap_under_a_running_daemon("-KILL", true, Point::BetweenBindAndFirstFind);
    swap_under_a_running_daemon("stop", false, Point::BetweenBindAndFirstFind);
}

#[test]
fn the_data_root_swapped_inside_a_find() {
    for delay in [5, 280, 570] {
        swap_under_a_running_daemon("-KILL", true, Point::InsideFind(delay));
    }
}

#[test]
fn the_data_root_swapped_inside_a_read() {
    swap_under_a_running_daemon("-KILL", true, Point::InsideRead);
    swap_under_a_running_daemon("stop", false, Point::InsideRead);
}

/// The bound daemon ended and a daemon of another store started under the same root, inside a Find and between a
/// Bind and its first Find: the bound gateway answers `unavailable` and ends, and reaches the other store at no
/// point.
#[test]
fn the_data_root_swapped_with_the_bound_daemon_ended() {
    for inside in [true, false] {
        let (stage, other) = two_stores("stop");
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("we");
        let said = format!(
            "the bound daemon ended and another store's daemon started under its root, {}",
            if inside {
                "280 ms inside a Find"
            } else {
                "between a Bind and its first Find"
            }
        );
        let line = gateway.find_line(5_000);
        let sent = inside.then(|| gateway.send(&line).expect("a send"));
        thread::sleep(Duration::from_millis(280));
        signal(daemon, "-KILL");
        std::fs::rename(&stage.root, stage.root.with_file_name("gone"))
            .expect("the bound root moves away");
        std::fs::rename(&other, &stage.root).expect("the other store takes its place");
        stage.start();
        let told = match sent {
            Some(sent) => stage.settle_find(&said, &mut gateway, sent, 5_000).0,
            None => stage.find(&said, &mut gateway, 5_000),
        };
        if !told.starts_with("unavailable") {
            stage.broke(format!("{said}: {told}"));
        }
        let ended = stage.hold_ended(&said, &mut gateway);
        println!(
            "GRID | {said} | {told} | {ended}; {}",
            hold_other_store(&stage, &said)
        );
        stage.finish();
    }
}

/// Binds, Finds and Reads while the daemon starts behind a kill that left a long log, and while the host's `stop`
/// stops it: every answer is one the contract allows for a store whose herd stands unchanged.
#[test]
fn answers_while_the_daemon_starts_and_stops() {
    let stage = Stage::new();
    let mut counts: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    let filler = "lorem ipsum dolor sit amet ".repeat(15_000);
    for round in 0..8_usize {
        // Writes that leave the store's log long, then a kill.
        for index in 0..3 {
            let put = json!({"put": {"name": format!("late-{round}-{index}"), "memory": {
                "category": "DECISION", "summary": format!("blstlate{round}{index}x {filler}"),
                "rationale": "because", "source_kind": "user", "lineage": format!("late{round}{index}")}}});
            stage.build.seeded(&stage.root, &put);
        }
        signal(stage.daemon(), "-KILL");
        thread::scope(|scope| {
            let starter = scope.spawn(|| stage.build.with_payload(&stage.root, "start"));
            let began = Instant::now();
            let mut answered = 0;
            while answered < 6 && began.elapsed() < Duration::from_secs(30) {
                let mut gateway = match Gateway::bound(&stage.build, &stage.root, "st") {
                    Ok(gateway) => gateway,
                    Err(word) => {
                        *counts
                            .entry(format!("while starting: Bind {word}"))
                            .or_default() += 1;
                        continue;
                    }
                };
                let said = format!("bound {} ms behind a start", began.elapsed().as_millis());
                let read = stage.read(&said, &mut gateway, (round, 1), 2_000);
                let found = stage.find(&said, &mut gateway, 2_000);
                for told in [format!("Read {read}"), format!("Find {found}")] {
                    let word = told.split(" at ").next().unwrap_or("").to_owned();
                    *counts.entry(format!("while starting: {word}")).or_default() += 1;
                }
                answered += 1;
            }
            let started = starter.join().expect("the start returns");
            assert_eq!(started["state"], "running", "{started}");
        });
        stage.daemon();
        // Reads and Finds in a row while the host's stop stops the daemon.
        let mut reader = stage.gateway("spr");
        let mut finder = stage.gateway("spf");
        thread::scope(|scope| {
            let stopper = scope.spawn(|| {
                thread::sleep(Duration::from_millis(40 + 60 * round as u64));
                stage.build.lifecycle(&stage.root, &["stop"])
            });
            let finds = scope.spawn(|| {
                let mut said = Vec::new();
                loop {
                    let told = stage.find("while the host's stop runs", &mut finder, 2_000);
                    if told.starts_with("no ") {
                        break said;
                    }
                    said.push(told);
                }
            });
            let mut reads = Vec::new();
            for index in (0..HERD).cycle() {
                let told = stage.read("while the host's stop runs", &mut reader, (index, 1), 2_000);
                if told.starts_with("no ") {
                    break;
                }
                reads.push(told);
            }
            for told in reads.iter().map(|told| format!("Read {told}")).chain(
                finds
                    .join()
                    .expect("the finder ends")
                    .iter()
                    .map(|told| format!("Find {told}")),
            ) {
                let word = told.split(" at ").next().unwrap_or("").to_owned();
                *counts.entry(format!("while stopping: {word}")).or_default() += 1;
            }
            let stopped = stopper.join().expect("the stop returns");
            assert_eq!(stopped["state"], "stopped", "{stopped}");
        });
        stage.start();
    }
    println!(
        "GRID | a kill, a start and the host's stop, eight times, under Binds, Reads and Finds | {counts:?} | {}",
        stage.at_rest("behind the starts and stops")
    );
    stage.finish();
}

impl Stage {
    /// How many gateways the daemon binds at one time, each held while the next binds: five where every connection
    /// of the daemon is free. Each Bind is sent again for at most `wait` while it is refused.
    fn bound_at_once(&self, wait: Duration) -> usize {
        let mut held = Vec::new();
        for _ in 0..5 {
            let began = Instant::now();
            loop {
                match Gateway::bound(&self.build, &self.root, "five") {
                    Ok(gateway) => break held.push(gateway),
                    Err(_) if began.elapsed() < wait => thread::sleep(Duration::from_millis(20)),
                    Err(_) => break,
                }
            }
        }
        held.len()
    }
}

/// A small generator of its own, so that a run names its seed.
struct Rng(u64);

impl Rng {
    /// The generator of the seed `H89_SEED`, or of the clock where that is unset; the run prints it.
    fn of_the_run(said: &str) -> Self {
        let seed = std::env::var("H89_SEED")
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or_else(|| {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
                now.map_or(1, |now| now.as_nanos() as u64 | 1)
            });
        println!("{said}: H89_SEED={seed}");
        Self(seed | 1)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

/// Gateways that are ended in the middle of a Bind, while the daemon runs and while it stands stopped: behind them
/// the daemon gives all five of its connections again.
#[test]
fn gateways_ended_inside_a_bind() {
    let stage = Stage::new();
    let daemon = stage.daemon();
    let mut rng = Rng::of_the_run("gateways_ended_inside_a_bind");
    assert_eq!(
        stage.bound_at_once(Duration::from_secs(5)),
        5,
        "five connections at first"
    );
    let mut held = Vec::new();

    signal(daemon, "-STOP");
    let mut waiting: Vec<Gateway> = (0..4)
        .map(|_| Gateway::started(&stage.build, &stage.root))
        .collect();
    for gateway in &mut waiting {
        gateway.send(&bind_line("mid")).expect("a send");
    }
    thread::sleep(Duration::from_millis(300));
    drop(waiting);
    signal(daemon, "-CONT");
    held.push((
        "four gateways ended inside a Bind that waits on a stopped daemon",
        stage.bound_at_once(Duration::from_secs(5)),
    ));

    for _ in 0..60 {
        let mut gateway = Gateway::started(&stage.build, &stage.root);
        gateway.send(&bind_line("rnd")).expect("a send");
        thread::sleep(Duration::from_micros(rng.below(8_000)));
    }
    held.push((
        "60 gateways ended at a random instant of the first 8 ms of a Bind",
        stage.bound_at_once(Duration::from_secs(5)),
    ));

    for _ in 0..40 {
        let mut gateway = Gateway::started(&stage.build, &stage.root);
        gateway.send(&bind_line("stp")).expect("a send");
        thread::sleep(Duration::from_micros(rng.below(6_000)));
        signal(daemon, "-STOP");
        thread::sleep(Duration::from_millis(20));
        drop(gateway);
        signal(daemon, "-CONT");
    }
    held.push((
        "40 gateways ended inside a Bind on a daemon stopped at a random instant of it",
        stage.bound_at_once(Duration::from_secs(5)),
    ));

    for (said, bound) in held {
        println!("GRID | {said} | - | {bound} of 5 gateways bound at one time within 5 s");
        if bound != 5 {
            stage.broke(format!("{said}: {bound} of 5 gateways bind at one time"));
        }
    }
    println!(
        "GRID | every ended Bind | - | {}",
        stage.at_rest("behind the ended Binds")
    );
    stage.finish();
}

/// Requests given up on a stopped daemon, past the internal client's bound of 1,024 pending calls, and a stop of
/// forty seconds, past its time limits of 30 s: the same binding serves at once behind the continue.
#[test]
fn a_long_stop_under_requests() {
    let stage = Stage::new();
    let daemon = stage.daemon();
    let mut busy = stage.gateway("busy");
    let mut idle = stage.gateway("idle");

    signal(daemon, "-STOP");
    let mut slowest = 0;
    for round in 0..3_000 {
        let line = busy.read_line(&stage.keys[round % HERD], 1, 1);
        let answered = busy.call(&line, Duration::from_secs(15));
        let took = answered.as_ref().map_or(u128::MAX, |(_, took)| *took);
        slowest = slowest.max(took);
        if answered.is_none_or(|(answer, _)| answer["outcome"] != "unavailable") {
            stage.broke(format!(
                "Read {round} of 1 ms on a stopped daemon is not answered unavailable"
            ));
            break;
        }
    }
    signal(daemon, "-CONT");
    let first = stage.read("behind 3,000 Reads given up", &mut busy, (0, 1), 1_000);
    let found = stage.find("behind 3,000 Reads given up", &mut busy, 5_000);
    if !first.starts_with("content") || !found.starts_with("complete") || slowest > 1 + GRACE_MS {
        stage.broke(format!("behind 3,000 Reads given up on a stopped daemon: {first}; {found}; the slowest answer {slowest} ms"));
    }
    println!(
        "GRID | 3,000 Reads of 1 ms on a daemon that stands stopped | each unavailable, the slowest at {slowest} ms | the same binding behind the continue: Read {first}, Find {found}"
    );

    signal(daemon, "-STOP");
    let began = Instant::now();
    let mut said = std::collections::BTreeSet::new();
    while began.elapsed() < Duration::from_secs(40) {
        said.insert(
            stage
                .read("inside a stop of 40 s", &mut busy, (0, 1), 500)
                .split(" at ")
                .next()
                .unwrap_or("")
                .to_owned(),
        );
        thread::sleep(Duration::from_millis(500));
    }
    signal(daemon, "-CONT");
    let later = [
        stage.read("behind a stop of 40 s", &mut busy, (0, 1), 5_000),
        stage.find("behind a stop of 40 s", &mut busy, 5_000),
        stage.read(
            "behind a stop of 40 s, a binding that sent nothing inside it",
            &mut idle,
            (0, 1),
            5_000,
        ),
        stage.find(
            "behind a stop of 40 s, a binding that sent nothing inside it",
            &mut idle,
            5_000,
        ),
    ];
    if later
        .iter()
        .any(|told| told.starts_with("unavailable") || told.starts_with("no "))
    {
        stage.broke(format!(
            "behind a stop of 40 s the bindings do not serve: {later:?}"
        ));
    }
    println!(
        "GRID | a stop of 40 s under a Read of 500 ms each second | {said:?} | the same binding behind the continue: {}, {}; a binding that sent nothing inside the stop: {}, {}",
        later[0], later[1], later[2], later[3]
    );
    println!(
        "GRID | the long stops | - | {}",
        stage.at_rest("behind the long stops")
    );
    stage.finish();
}

/// The signals an operator, a terminal or a supervisor sends a daemon, each 280 ms inside a Find: the gateway
/// answers `unavailable` and ends where the signal ends the daemon, and the store reads as it stood behind a start.
#[test]
fn the_daemon_signalled_inside_a_find() {
    let stage = Stage::new();
    for name in [
        "-TERM", "-INT", "-HUP", "-QUIT", "-USR1", "-USR2", "-ABRT", "-ALRM", "-PIPE",
    ] {
        let said = format!("SIG{} 280 ms inside a Find", &name[1..]);
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("sig");
        let line = gateway.find_line(5_000);
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_millis(280));
        signal(daemon, name);
        let ended = sent.elapsed().as_millis();
        let (told, settled) = stage.settle_find(&said, &mut gateway, sent, 5_000);
        // A signal that ends the daemon ends it within 10 s; one that it survives leaves it standing.
        let signalled = Instant::now();
        let stands = loop {
            let stands = std::fs::read_link(format!("/proc/{daemon}/exe")).is_ok();
            if !stands
                || signalled.elapsed() >= Duration::from_secs(if name == "-PIPE" { 1 } else { 10 })
            {
                break stands;
            }
            thread::sleep(Duration::from_millis(20));
        };
        let took = signalled.elapsed().as_millis();
        let after = if stands {
            let next = stage.read(&said, &mut gateway, (0, 1), 5_000);
            if !told.starts_with("complete") || !next.starts_with("content") {
                stage.broke(format!(
                    "{said}: the daemon stands, and the binding answers {told}; {next}"
                ));
            }
            format!("the daemon stands, and the same binding's Read answers {next}")
        } else {
            let after = stage.hold_lost(&said, &mut gateway, settled, ended);
            stage.start();
            format!("the daemon ended {took} ms behind the answer, {after}")
        };
        println!("GRID | {said} | {told} | {after}; {}", stage.at_rest(&said));
    }
    stage.finish();
}

/// Stops and continues, and kills, at random instants inside Finds and Reads of random deadlines. `H89_ROUNDS`
/// names the stops (120 where unset), and a quarter as many kills follow; `H89_SEED` names the generator's seed.
#[test]
fn faults_at_random_instants() {
    let stage = Stage::new();
    let mut rng = Rng::of_the_run("faults_at_random_instants");
    let rounds: u64 = std::env::var("H89_ROUNDS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(120);
    let mut counts: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    let mut count = |fault: &str, told: &str| {
        let word = told.split(" at ").next().unwrap_or("").to_owned();
        *counts.entry(format!("{fault}: {word}")).or_default() += 1;
    };
    // A request of the run: a Find one time in three, else a Read of a herd memory at its first revision or at the
    // one it stands at; its window is the time its work takes with no fault.
    let request = |rng: &mut Rng, gateway: &mut Gateway, deadline_ms: u32| {
        if rng.below(3) == 0 {
            (gateway.find_line(deadline_ms), None, 650_000)
        } else {
            let index = rng.below(HERD as u64) as usize;
            let asked = if rng.below(2) == 0 {
                1
            } else {
                standing(index)
            };
            (
                gateway.read_line(&stage.keys[index], asked, deadline_ms),
                Some((index, asked)),
                3_000,
            )
        }
    };
    let daemon = stage.daemon();
    let mut gateway = stage.gateway("rs");
    for round in 0..rounds {
        let deadline_ms = [20, 100, 400, 2_000][rng.below(4) as usize];
        let (line, read, window_us) = request(&mut rng, &mut gateway, deadline_ms);
        let said =
            format!("round {round}: a stop at a random instant of a request of {deadline_ms} ms");
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_micros(rng.below(window_us)));
        signal(daemon, "-STOP");
        thread::sleep(Duration::from_millis(
            [1, 10, 60, 300, 2_300][rng.below(5) as usize],
        ));
        signal(daemon, "-CONT");
        let told = match read {
            None => format!(
                "Find {}",
                stage.settle_find(&said, &mut gateway, sent, deadline_ms).0
            ),
            Some(read) => format!(
                "Read {}",
                stage
                    .settle_read(&said, &mut gateway, read, sent, deadline_ms)
                    .0
            ),
        };
        count("a stop", &told);
        if told.contains("no answer") || gateway.ended_within(Duration::ZERO) {
            stage.broke(format!(
                "{said}: {told}; the gateway runs: {}",
                !gateway.ended_within(Duration::ZERO)
            ));
            gateway = stage.gateway("rs");
        }
    }
    let rest = stage.at_rest("behind the random stops");
    println!(
        "GRID | {rounds} stops and continues at random instants inside Finds and Reads of 20 ms to 2 s | - | {rest}"
    );
    for round in 0..rounds / 4 {
        let daemon = stage.daemon();
        let mut gateway = stage.gateway("rk");
        let (line, read, window_us) = request(&mut rng, &mut gateway, 5_000);
        let said = format!("round {round}: a kill at a random instant of a request");
        let sent = gateway.send(&line).expect("a send");
        thread::sleep(Duration::from_micros(rng.below(window_us)));
        signal(daemon, "-KILL");
        let ended = sent.elapsed().as_millis();
        let (told, settled) = match read {
            None => stage.settle_find(&said, &mut gateway, sent, 5_000),
            Some(read) => stage.settle_read(&said, &mut gateway, read, sent, 5_000),
        };
        count(
            if read.is_some() {
                "a kill inside a Read"
            } else {
                "a kill inside a Find"
            },
            &told,
        );
        stage.hold_lost(&said, &mut gateway, settled, ended);
        stage.start();
    }
    let rest = stage.at_rest("behind the random kills");
    println!(
        "GRID | {} kills at random instants inside Finds and Reads | - | {rest}",
        rounds / 4
    );
    println!("GRID | the answers at random instants | {counts:?} | -");
    stage.finish();
}

/// Finds given up at a deadline that ends inside the daemon's read of their first or second page, in a row, on a
/// daemon that runs and on one that is stopped and continued under them: the daemon goes on to answer calls the
/// gateway has left, each with a page of several mebibytes, and the same binding serves at once behind them.
#[test]
fn finds_given_up_inside_a_page_in_a_row() {
    let stage = Stage::new();
    let daemon = stage.daemon();
    let mut gateway = stage.gateway("gu");
    let mut rng = Rng::of_the_run("finds_given_up_inside_a_page_in_a_row");
    let mut counts: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for round in 0..400_u64 {
        let deadline_ms = [15, 40, 90, 180, 320][rng.below(5) as usize];
        let stop = round >= 200 && rng.below(3) == 0;
        let line = gateway.find_line(deadline_ms);
        let sent = gateway.send(&line).expect("a send");
        if stop {
            thread::sleep(Duration::from_millis(rng.below(u64::from(deadline_ms))));
            signal(daemon, "-STOP");
            thread::sleep(Duration::from_millis(rng.below(120)));
            signal(daemon, "-CONT");
        }
        let said = format!("round {round}: a Find of {deadline_ms} ms");
        let told = stage.settle_find(&said, &mut gateway, sent, deadline_ms).0;
        *counts
            .entry(told.split(" at ").next().unwrap_or("").to_owned())
            .or_default() += 1;
    }
    let found = stage.find("behind 400 Finds given up", &mut gateway, 5_000);
    let read = stage.read("behind 400 Finds given up", &mut gateway, (0, 1), 5_000);
    if !found.starts_with("complete") || !read.starts_with("content") {
        stage.broke(format!(
            "behind 400 Finds given up inside a page the binding answers {found}; {read}"
        ));
    }
    println!(
        "GRID | 400 Finds of 15 to 320 ms in a row, the later 200 beside stops of the daemon | {counts:?} | the same binding: Find {found}, Read {read}; {}",
        stage.at_rest("behind the Finds given up")
    );
    stage.finish();
}

/// A second workspace of the bound store, whose memories hold the herd's word too.
const OTHER_WORKSPACE: &str = "ws-h89-bee";

/// Gateways of one workspace ended with requests in flight, on a running and on a stopped daemon, and gateways of
/// another workspace bound into the connections they leave: no answer holds a record of the other workspace.
#[test]
fn answers_stay_in_their_workspace_when_connections_change_hands() {
    let stage = Stage::new();
    let daemon = stage.daemon();
    let mut rng = Rng::of_the_run("answers_stay_in_their_workspace_when_connections_change_hands");
    let bee_text = |index: usize| {
        format!("{HERD_WORD} member{index:02}q of the workspace bee keeps its own text")
    };
    let mut bee_keys = Vec::new();
    for index in 0..HERD {
        let put = json!({"put": {"name": format!("herd-{index}"), "memory": {
            "category": "DECISION", "summary": bee_text(index), "rationale": "because",
            "source_kind": "user", "lineage": format!("bee{index}")}}});
        let began = Instant::now();
        let head = loop {
            match stage.build.seed_in(&stage.root, OTHER_WORKSPACE, &put) {
                Ok(head) => break head,
                Err(said) => assert!(
                    began.elapsed() < Duration::from_secs(30),
                    "a seed stays refused: {said}"
                ),
            }
            thread::sleep(Duration::from_millis(50));
        };
        bee_keys.push(head["object_id"].as_str().expect("an object id").to_owned());
    }
    assert!(
        bee_keys.iter().all(|key| !stage.keys.contains(key)),
        "the workspaces' keys differ"
    );
    let counts: std::cell::RefCell<std::collections::BTreeMap<String, u64>> =
        std::cell::RefCell::default();
    // Holds a gateway of the other workspace to that workspace's records, and one of the first to the stage's rules;
    // a Read of the other workspace's key answers `missing` or `unavailable`.
    let hold = |workspace: &str, gateway: &mut Gateway, index: usize| {
        let said =
            format!("a gateway of {workspace} bound into a connection another workspace left");
        let wait = Duration::from_secs(20);
        let (own, foreign) = if workspace == WORKSPACE {
            (&stage.keys, &bee_keys)
        } else {
            (&bee_keys, &stage.keys)
        };
        let line = gateway.read_line(&foreign[index], 1, 5_000);
        let crossed = gateway
            .call(&line, wait)
            .map_or(Value::Null, |(answer, _)| answer);
        if !matches!(crossed["outcome"].as_str(), Some("missing" | "unavailable")) {
            stage.broke(format!(
                "{said}: a Read of the other workspace's key answers {crossed}"
            ));
        }
        *counts
            .borrow_mut()
            .entry(format!(
                "a Read of the other workspace's key: {}",
                told_read(&crossed)
            ))
            .or_default() += 1;
        if workspace == WORKSPACE {
            let found = stage.find(&said, gateway, 5_000);
            let read = stage.read(&said, gateway, (index, 1), 5_000);
            for told in [format!("Find {found}"), format!("Read {read}")] {
                *counts
                    .borrow_mut()
                    .entry(told.split(" at ").next().unwrap_or("").to_owned())
                    .or_default() += 1;
            }
            return;
        }
        let line = gateway.find_line(5_000);
        let found = gateway
            .call(&line, wait)
            .map_or(Value::Null, |(answer, _)| answer);
        let results = found["results"].as_array().cloned().unwrap_or_default();
        let of_bee = results
            .iter()
            .all(|result| own.iter().any(|key| result["key"] == key.as_str()));
        let outcome = found["sources"][0]["outcome"].as_str().unwrap_or("none");
        if !of_bee
            || (outcome == "complete" && results.len() != HERD)
            || !["complete", "partial", "unavailable"].contains(&outcome)
        {
            stage.broke(format!("{said}: a Find answers {found}"));
        }
        let line = gateway.read_line(&own[index], 1, 5_000);
        let read = gateway
            .call(&line, wait)
            .map_or(Value::Null, |(answer, _)| answer);
        let content =
            read["outcome"] == "content" && read["content"]["summary"] == bee_text(index).as_str();
        if !content && read["outcome"] != "unavailable" {
            stage.broke(format!("{said}: a Read of its own key answers {read}"));
        }
        for told in [
            format!("bee Find {}", told_find(&found)),
            format!("bee Read {}", told_read(&read)),
        ] {
            *counts.borrow_mut().entry(told).or_default() += 1;
        }
    };
    for round in 0..40 {
        let (leaving, arriving) = if round % 2 == 0 {
            (WORKSPACE, OTHER_WORKSPACE)
        } else {
            (OTHER_WORKSPACE, WORKSPACE)
        };
        let many = 1 + rng.below(4) as usize;
        let mut gone = Vec::new();
        while gone.len() < many {
            if let Ok(mut gateway) = Gateway::bound_in(&stage.build, &stage.root, leaving, "gone") {
                let key = if leaving == WORKSPACE {
                    &stage.keys[0]
                } else {
                    &bee_keys[0]
                };
                let line = if rng.below(4) == 0 {
                    gateway.read_line(key, 1, 5_000)
                } else {
                    gateway.find_line(5_000)
                };
                gateway.send(&line).expect("a send");
                gone.push(gateway);
            }
        }
        thread::sleep(Duration::from_millis(rng.below(600)));
        let stop = rng.below(2) == 0;
        if stop {
            signal(daemon, "-STOP");
        }
        drop(gone);
        let mut come: Vec<Gateway> = (0..many)
            .map(|_| Gateway::started(&stage.build, &stage.root))
            .collect();
        for gateway in &mut come {
            gateway
                .send(&bind_line_in(arriving, "come"))
                .expect("a send");
        }
        if stop {
            thread::sleep(Duration::from_millis(rng.below(60)));
            signal(daemon, "-CONT");
        }
        for mut gateway in come {
            let bound = gateway
                .answer(Duration::from_secs(60))
                .map_or(Value::Null, |(answer, _)| answer);
            let Some(handle) = bound["handle"].as_str() else {
                *counts
                    .borrow_mut()
                    .entry(format!("Bind {}", bound["refusal"]))
                    .or_default() += 1;
                continue;
            };
            gateway.handle = handle.to_owned();
            hold(arriving, &mut gateway, rng.below(HERD as u64) as usize);
        }
    }
    println!(
        "GRID | 40 rounds of 1 to 4 gateways of one workspace ended with a Find or a Read in flight, half of them on a stopped daemon, and as many gateways of another workspace bound behind them | {:?} | {}",
        counts.borrow(),
        stage.at_rest("behind the changed hands")
    );
    stage.finish();
}

/// The daemon stopped ahead of a Bind and at random instants inside one, and continued behind the Bind's answer:
/// the Bind is refused as retryable within the internal client's bounds (2 s for a connect, 30 s for a route's
/// open, 5 s for a close), the same gateway binds behind the continue, and the daemon gives all five connections.
#[test]
fn the_daemon_stopped_inside_a_bind() {
    let stage = Stage::new();
    let daemon = stage.daemon();
    let mut rng = Rng::of_the_run("the_daemon_stopped_inside_a_bind");
    for round in 0..3 {
        let mut gateways: Vec<Gateway> = (0..4)
            .map(|_| Gateway::started(&stage.build, &stage.root))
            .collect();
        let mut sent = Vec::new();
        if round == 0 {
            signal(daemon, "-STOP");
        }
        for gateway in &mut gateways {
            // The Bind that the stop meets names another workspace than the one the gateway binds behind the continue.
            sent.push(
                gateway
                    .send(&bind_line_in(OTHER_WORKSPACE, "sib"))
                    .expect("a send"),
            );
            if round > 0 {
                // The four Binds are a few milliseconds apart, and the stop falls among them.
                thread::sleep(Duration::from_micros(rng.below(2_500)));
            }
        }
        signal(daemon, "-STOP");
        let mut told = Vec::new();
        for (gateway, sent) in gateways.iter_mut().zip(&sent) {
            let answer = gateway.answer(Duration::from_secs(60));
            let (word, took) = answer.map_or(
                ("no answer within 60 s".to_owned(), u128::MAX),
                |(answer, at)| {
                    let word = answer["refusal"].as_str().map_or_else(
                        || {
                            gateway.handle = answer["handle"].as_str().unwrap_or("").to_owned();
                            "bound".to_owned()
                        },
                        str::to_owned,
                    );
                    (word, at.duration_since(*sent).as_millis())
                },
            );
            if !["bound", "daemon_unreachable", "daemon_busy"].contains(&word.as_str())
                || took > 38_000
            {
                stage.broke(format!(
                    "a Bind on a daemon stopped inside it answers {word} at {took} ms"
                ));
            }
            told.push(format!("{word} at {took} ms"));
        }
        signal(daemon, "-CONT");
        let mut again = Vec::new();
        for gateway in &mut gateways {
            // A Bind that was bound ahead of the stop holds the other workspace, which holds no memory.
            if !gateway.handle.is_empty() {
                let line = gateway.find_line(5_000);
                let found = gateway.call(&line, Duration::from_secs(20));
                let found = found.map_or(Value::Null, |(answer, _)| answer);
                let empty = found["results"].as_array().is_some_and(Vec::is_empty);
                if found["sources"][0]["outcome"] != "complete" || !empty {
                    stage.broke(format!("a gateway of the empty workspace answers {found}"));
                }
                again.push("held the other workspace".to_owned());
                continue;
            }
            {
                let began = Instant::now();
                loop {
                    gateway.send(&bind_line("sib2")).expect("a send");
                    let answer = gateway
                        .answer(Duration::from_secs(60))
                        .map_or(Value::Null, |(answer, _)| answer);
                    if let Some(handle) = answer["handle"].as_str() {
                        gateway.handle = handle.to_owned();
                        again.push(format!(
                            "bound {} ms behind the continue",
                            began.elapsed().as_millis()
                        ));
                        break;
                    }
                    if began.elapsed() > Duration::from_secs(10) {
                        stage.broke(format!(
                            "the same gateway does not bind within 10 s of the continue: {answer}"
                        ));
                        again.push(format!("{}", answer["refusal"]));
                        break;
                    }
                    thread::sleep(Duration::from_millis(20));
                }
            }
            let found = stage.find(
                "a gateway bound behind a Bind that a stopped daemon refused",
                gateway,
                5_000,
            );
            if !found.starts_with("complete") {
                stage.broke(format!(
                    "a gateway bound behind a stopped daemon's refusal answers {found}"
                ));
            }
        }
        // The four gateways hold four connections, so one more binds where no refused Bind left one held.
        let fifth = Gateway::bound(&stage.build, &stage.root, "fifth").is_ok();
        if !fifth {
            stage.broke(
                "a fifth gateway does not bind beside four: a refused Bind left a connection held"
                    .to_owned(),
            );
        }
        let said = if round == 0 {
            "ahead of four Binds"
        } else {
            "at a random instant inside four Binds"
        };
        println!(
            "GRID | SIGSTOP {said}, SIGCONT behind their answers | {told:?} | the same gateways: {again:?}, each Find complete; a fifth gateway binds beside them: {fifth}"
        );
    }
    println!(
        "GRID | the stopped Binds | - | {}",
        stage.at_rest("behind the stopped Binds")
    );
    stage.finish();
}
