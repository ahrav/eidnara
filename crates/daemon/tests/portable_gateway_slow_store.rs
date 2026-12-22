//! An outside seat's probe (h73, attack, faults): the volume under the daemon's own stores answers slowly, and what
//! the gateways' Finds and Reads then hold to while writers go on. Every party is a child process of this crate's own
//! `eidnara-host` under a data root of the test's own: two writers that put, correct and retire memories through
//! the seeding mode, two readers that Find and Read through a gateway each and bind a new one behind each that
//! ended, and a fault thread.
//!
//! The fault is a delay of the store's own disk, where the earlier fault probes delayed a client, the daemon as a
//! whole and a project's files: `strace` attaches to the daemon for a second or two at a time and holds each of its
//! `pread64`, its `pwrite64`, or its `fsync` and `fdatasync` stopped at the call's entry, as a volume that answers
//! slowly holds a thread inside the call. Every such call of the daemon is on a file of its stores under the data
//! root. A held read lets many commits pass between two calls of one Find or one Read, which a stop of the whole
//! daemon does not: a stopped daemon commits nothing either.
//!
//! What each answer is held to is what the probe h37 held it to, whose harness this file takes over. A `complete`
//! Find that holds fewer results than its limit names every memory whose write was acknowledged before the Find was
//! sent and whose retirement had not begun when its answer came. Every result's revision lies between the last one
//! acknowledged at the send and the last one begun at the answer, and no result is a memory whose retirement was
//! acknowledged before the send. A report has the members its outcome carries, and the gap `deadline` stands beside
//! no result. A Read answers `content` with the text of the revision asked and only for a revision in that range,
//! `changed` with the memory's key and a revision in that range, and `missing` only behind a retirement that had
//! begun. An answer comes no later than a second and a half past its deadline, since no fault holds the gateway. A
//! seeding failure that says nothing was written is held to a read, where no earlier send of the statement had an
//! unknown outcome. At rest, with no call held, every memory reads as its last acknowledged write left it, the
//! herd's Find is `complete`, the daemon gives all five of its connections, and `stop` stops it.
//!
//! A run takes `H73_SECONDS` seconds (20 where unset) and its generator the seed `H73_SEED` (the clock where
//! unset); a run prints its seed, its counts and each lifecycle command that took three seconds or more. The
//! schedule is the operating system's, so a seed repeats a run's choices and not its interleaving.
//!
//! Two tests at the file's end fail, each with a control beside it that passes, and each states what it found:
//! `a_daemon_started_behind_a_stop_reads_its_store_once_a_held_sync_has_returned`, on the kernel store's log, and
//! `another_workspace_is_served_while_one_sync_of_the_memory_store_is_held`, on the memory store's log, where a
//! plugin's client of the daemon makes the writes.
//!
//! The tests need `strace` on the `PATH` and leave to attach to a process of the same user that is no child of
//! the tracer (`kernel.yama.ptrace_scope` 0, or the capability); where either is missing they fail and say so.
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h73";

/// A data root, a development payload and the commands of this crate's binary over them.
struct Build {
    scratch: tempfile::TempDir,
    /// The lifecycle commands that took three seconds or more.
    slow: Mutex<Vec<String>>,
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
            slow: Mutex::new(Vec::new()),
        }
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

    /// Runs a lifecycle command and returns its record. A command that takes three seconds or more is kept, with
    /// its time and its record, for the run's report.
    fn lifecycle(&self, args: &[&str]) -> Value {
        let began = Instant::now();
        let output = (self.command(args).stdin(Stdio::null()).output()).expect("the command runs");
        let record = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        let took = began.elapsed();
        if took >= Duration::from_secs(3) {
            let said = format!(
                "{} took {} ms and answered {}/{}; checks {}; effects {}",
                args[0],
                took.as_millis(),
                record["state"],
                record["reason"],
                record["checks"],
                record["effects"]
            );
            self.slow.lock().expect("slow").push(said);
        }
        record
    }

    fn start(&self) -> Value {
        let payload = self.scratch.path().join("payload");
        self.lifecycle(&["start", "--payload-dir", payload.to_str().expect("UTF-8")])
    }

    fn daemon_pid(&self) -> Option<u32> {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        let record: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        u32::try_from(record["pid"].as_u64()?).ok()
    }

    fn mark(&self) {
        let marker = self.data_root().join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
    }

    /// One statement through the seeding mode: the head it printed, or what its standard error said.
    fn seed(&self, write: &Value) -> Result<Value, String> {
        let statement = json!({"workspace": WORKSPACE, "existing_project": false, "write": write});
        // One argument holds at most 131,071 bytes, so a long statement goes in parts, which the mode joins.
        let text = statement.to_string();
        let mut command = self.command(&["gateway"]);
        for part in text.as_bytes().chunks(100_000) {
            command
                .arg("--seed")
                .arg(std::str::from_utf8(part).expect("an ASCII statement"));
        }
        let output = command
            .stdin(Stdio::null())
            .output()
            .expect("the seeding mode runs");
        if output.status.success() {
            serde_json::from_slice(&output.stdout).map_err(|cause| cause.to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        }
    }
}

/// Whether `pid` is a process of this crate's binary, so that a signal reaches no process that took the id of one
/// that ended.
fn runs_the_binary(pid: u32) -> bool {
    let ours = std::fs::canonicalize(BIN).ok();
    ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours
}

/// Sends the signal `name` to `pid` where that process runs this crate's binary.
fn signal(pid: u32, name: &str) {
    if runs_the_binary(pid) {
        let _ = Command::new("kill").args([name, &pid.to_string()]).status();
    }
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
    /// A gateway that a Bind bound, or the refusal word, or `ended` where the process gave no answer.
    fn bound(build: &Build, name: &str) -> Result<Self, String> {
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
        let mut gateway = Self {
            child,
            input,
            answers,
            handle: String::new(),
            sent: 0,
        };
        // The host session is the name up to its counter, so a gateway bound behind one that ended binds the
        // session its predecessor held, as a host does.
        let session = name.split('-').next().unwrap_or(name);
        let bind = json!({"bind": {"request_id": format!("{name}-bind"), "versions": [1],
            "workspace": WORKSPACE, "principal": "p-1", "host_session": session,
            "sources": ["memory"], "operations": ["find", "read"]}});
        let answer = gateway
            .call(&bind, Duration::from_secs(60))
            .ok_or("ended")?;
        match answer["handle"].as_str() {
            Some(handle) => {
                gateway.handle = handle.to_owned();
                Ok(gateway)
            }
            None => Err(answer["refusal"].as_str().unwrap_or("undecoded").to_owned()),
        }
    }

    /// Sends one line and waits `wait` for one answer line; `None` where the gateway gave none.
    fn call(&mut self, line: &Value, wait: Duration) -> Option<Value> {
        let input = self.input.as_mut()?;
        writeln!(input, "{line}").ok()?;
        input.flush().ok()?;
        let answer = self.answers.recv_timeout(wait).ok()?;
        serde_json::from_str(&answer).ok()
    }

    fn find(&mut self, query: &str, limit: u64, deadline_ms: u32) -> (String, Option<Value>) {
        self.sent += 1;
        let id = format!("f-{}", self.sent);
        let line = json!({"find": {"request_id": id, "handle": self.handle, "query": query,
            "sources": ["memory"], "limit": limit, "deadline_ms": deadline_ms}});
        let wait = Duration::from_millis(u64::from(deadline_ms) + 10_000);
        (id, self.call(&line, wait))
    }

    fn read(&mut self, key: &str, revision: u64, deadline_ms: u32) -> (String, Option<Value>) {
        self.sent += 1;
        let id = format!("r-{}", self.sent);
        let line = json!({"read": {"request_id": id, "handle": self.handle, "source": "memory",
            "key": key, "revision": revision, "deadline_ms": deadline_ms}});
        let wait = Duration::from_millis(u64::from(deadline_ms) + 10_000);
        (id, self.call(&line, wait))
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// One memory of the workload: its key, its words, and how far its writer has come.
struct Kept {
    key: String,
    /// A word only this memory's text holds.
    word: String,
    /// The last revision whose write was acknowledged.
    acked: AtomicU64,
    /// The last revision whose write has begun.
    begun: AtomicU64,
    retire_begun: AtomicBool,
    retire_acked: AtomicBool,
}

/// The word every memory of the workload holds.
const HERD: &str = "herdzq";

fn summary(word: &str, revision: u64) -> String {
    format!("{HERD} {word} stands at step rv{revision}qz of its text")
}

fn memory(word: &str, revision: u64) -> Value {
    json!({"category": "DECISION", "summary": summary(word, revision), "rationale": "because",
        "source_kind": "user", "lineage": word})
}

/// What the threads of one run share.
struct World {
    build: Build,
    kept: Mutex<Vec<Arc<Kept>>>,
    stop: AtomicBool,
    /// Odd while the fault thread holds a fault on the daemon; it steps at each fault's begin and end.
    fault_step: AtomicU64,
    /// The answers that break a rule of the contract.
    broken: Mutex<Vec<String>>,
    counts: Mutex<std::collections::BTreeMap<String, u64>>,
    /// Keys a Find named that no memory of the registry held at that moment.
    unknown: Mutex<Vec<String>>,
    /// The longest time an answer came past its request's deadline, in milliseconds.
    latest: AtomicU64,
    /// Whether the writers keep large memories, so that a scan reads several pages.
    large: bool,
}

impl World {
    fn count(&self, what: &str) {
        *(self.counts.lock().expect("counts"))
            .entry(what.to_owned())
            .or_default() += 1;
    }

    fn broke(&self, what: String) {
        self.count("BROKEN");
        self.broken.lock().expect("broken").push(what);
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    fn registry(&self) -> Vec<Arc<Kept>> {
        self.kept.lock().expect("kept").clone()
    }
}

/// A small generator of its own, so that a run names its seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

/// What a statement would have written, for the check behind a failure that says nothing was written.
enum Wrote<'a> {
    Put(&'a str),
    Correct(&'a str, u64),
    Retire(&'a str, u64),
}

/// Behind a seeding failure that says nothing was written, and with no earlier send of the statement whose outcome
/// was unknown, asks a gateway whether the write is there all the same.
fn hold_nothing_written(world: &World, wrote: &Wrote<'_>, said: &str) {
    let began = Instant::now();
    let mut probes = 0_u64;
    while began.elapsed() < Duration::from_secs(20) && !world.stopped() {
        probes += 1;
        let Ok(mut gateway) = Gateway::bound(&world.build, &format!("held-{probes}")) else {
            thread::sleep(Duration::from_millis(30));
            continue;
        };
        let there = match wrote {
            Wrote::Put(word) => {
                let (_, answer) = gateway.find(word, 32, 2_000);
                let Some(answer) = answer else { continue };
                if answer["sources"][0]["outcome"] != "complete" {
                    continue;
                }
                answer["results"]
                    .as_array()
                    .is_some_and(|results| !results.is_empty())
                    .then_some(answer)
            }
            Wrote::Correct(key, revision) | Wrote::Retire(key, revision) => {
                let (_, answer) = gateway.read(key, *revision, 2_000);
                let Some(answer) = answer else { continue };
                match answer["outcome"].as_str() {
                    Some("content") => None,
                    Some("changed" | "missing") => Some(answer),
                    _ => continue,
                }
            }
        };
        world.count("seed: nothing written, held to a read");
        if let Some(answer) = there {
            world.broke(format!(
                "the seeding mode said {said:?}, and the write is there: {answer}"
            ));
        }
        return;
    }
}

/// Sends `write` until the seeding mode prints a head, since a write of unknown outcome is settled by sending it
/// again; `None` once the run has stopped, or where the same statement stays refused.
fn settled(world: &World, write: &Value, wrote: &Wrote<'_>) -> Option<Value> {
    let began = Instant::now();
    let mut late = false;
    let mut unknown = false;
    loop {
        match world.build.seed(write) {
            Ok(head) => return Some(head),
            Err(said) => {
                let class = if said.contains("outcome unknown") {
                    "seed:unknown"
                } else if said.contains("refused with") {
                    "seed:refused"
                } else {
                    "seed:rejected"
                };
                world.count(class);
                // The seeding mode's own words, by kind, so that a run shows which refusals it met.
                world.count(&format!(
                    "seed said: {}",
                    said.replace("eidnara-host gateway: ", "")
                ));
                if said.contains("nothing was written") {
                    if !unknown {
                        hold_nothing_written(world, wrote, &said);
                    }
                } else {
                    unknown = true;
                }
                // A rejection that names the statement itself, `invalid` or `conflict`, says the statement is wrong,
                // which no statement of this workload is; the latch's word and a host that is busy pass by themselves.
                if said.contains("rejected (invalid") || said.contains("rejected (conflict") {
                    world.broke(format!(
                        "a statement the workload holds valid is rejected: {said}; {write}"
                    ));
                    return None;
                }
                if !late && began.elapsed() > Duration::from_secs(20) {
                    late = true;
                    world.count("seed: a statement unsettled for 20 s");
                }
                if world.stopped() {
                    return None;
                }
                thread::sleep(Duration::from_millis(15));
            }
        }
    }
}

/// Puts, corrects and retires memories of its own until the run stops.
fn writer(world: &World, name: &str, mut rng: Rng) {
    let mut live: Vec<(Arc<Kept>, Value)> = Vec::new();
    let mut serial = 0_u64;
    // The large memories this writer keeps, oldest first: each holds no word of the herd, so no Find names one,
    // and together they carry a scan past one page of the daemon's read.
    let mut large: std::collections::VecDeque<Value> = std::collections::VecDeque::new();
    while !world.stopped() {
        if world.large && rng.below(6) == 0 {
            serial += 1;
            let word = format!("blst{name}{serial:05}x");
            let filler = "lorem ipsum dolor sit amet ".repeat(15_000);
            let text = json!({"category": "DECISION", "summary": format!("{word} {filler}"),
                "rationale": "because", "source_kind": "user", "lineage": word});
            let put = json!({"put": {"name": format!("{name}-large-{serial}"), "memory": text}});
            if let Some(head) = settled(world, &put, &Wrote::Put(&word)) {
                large.push_back(head);
                world.count("write:large put");
            }
            if large.len() > 14 {
                let head = large.pop_front().expect("a large memory");
                let key = head["object_id"].as_str().expect("an object id").to_owned();
                if settled(
                    world,
                    &json!({"retire": {"memory": head}}),
                    &Wrote::Retire(&key, 1),
                )
                .is_some()
                {
                    world.count("write:large retire");
                }
            }
            continue;
        }
        let choice = rng.below(10);
        if live.len() < 3 || (choice < 2 && live.len() < 7) {
            serial += 1;
            let word = format!("kw{name}{serial:05}x");
            let put =
                json!({"put": {"name": format!("{name}-{serial}"), "memory": memory(&word, 1)}});
            let Some(head) = settled(world, &put, &Wrote::Put(&word)) else {
                continue;
            };
            let kept = Arc::new(Kept {
                key: head["object_id"].as_str().expect("an object id").to_owned(),
                word,
                acked: AtomicU64::new(1),
                begun: AtomicU64::new(1),
                retire_begun: AtomicBool::new(false),
                retire_acked: AtomicBool::new(false),
            });
            world.kept.lock().expect("kept").push(Arc::clone(&kept));
            world.count("write:put");
            live.push((kept, head));
        } else if choice < 8 {
            let at = usize::try_from(rng.below(live.len() as u64)).expect("an index");
            let (kept, head) = &mut live[at];
            let next = kept.acked.load(Ordering::SeqCst) + 1;
            let correct =
                json!({"correct": {"predecessor": head, "memory": memory(&kept.word, next)}});
            kept.begun.store(next, Ordering::SeqCst);
            let Some(written) = settled(world, &correct, &Wrote::Correct(&kept.key, next - 1))
            else {
                continue;
            };
            if written["revision"].as_u64() != Some(next) {
                world.broke(format!("a correction to revision {next} printed {written}"));
            }
            *head = written;
            kept.acked.store(next, Ordering::SeqCst);
            world.count("write:correct");
        } else {
            let (kept, head) = live.remove(0);
            kept.retire_begun.store(true, Ordering::SeqCst);
            let at = kept.acked.load(Ordering::SeqCst);
            if settled(
                world,
                &json!({"retire": {"memory": head}}),
                &Wrote::Retire(&kept.key, at),
            )
            .is_some()
            {
                kept.retire_acked.store(true, Ordering::SeqCst);
                world.count("write:retire");
            }
        }
    }
}

/// What a reader holds of one memory before it sends a request.
struct Before {
    kept: Arc<Kept>,
    acked: u64,
    retire_acked: bool,
}

fn before(kept: &Arc<Kept>) -> Before {
    Before {
        kept: Arc::clone(kept),
        acked: kept.acked.load(Ordering::SeqCst),
        retire_acked: kept.retire_acked.load(Ordering::SeqCst),
    }
}

/// Holds a Find's answer to the rule of one state. `expected` are the memories whose text holds the query.
fn check_find(
    world: &World,
    said: &str,
    expected: &[Before],
    limit: u64,
    answer: &Value,
    quiet: bool,
) {
    let outcome = answer["sources"][0]["outcome"].as_str().unwrap_or("none");
    world.count(&format!("find:{outcome}"));
    if outcome == "unavailable" && quiet {
        world.count("find:unavailable at a 2 s deadline with no fault held");
    }
    let Some(results) = answer["results"].as_array() else {
        world.broke(format!("{said}: no results member: {answer}"));
        return;
    };
    let report = &answer["sources"][0];
    let shaped = match outcome {
        "complete" => report["freshness"] == "current" && report.get("gap").is_none(),
        "partial" => report["freshness"] == "current" && report["gap"].is_string(),
        "unavailable" => {
            report.get("freshness").is_none() && report.get("gap").is_none() && results.is_empty()
        }
        _ => false,
    };
    if !shaped || results.len() as u64 > limit {
        world.broke(format!(
            "{said}: a report or a count of results the contract does not define: {answer}"
        ));
    }
    if outcome == "partial" {
        world.count(&format!(
            "find:partial:{}",
            report["gap"].as_str().unwrap_or("none")
        ));
        // A build of release 1 names no key before the lookup behind the last page.
        if report["gap"] == "deadline" && !results.is_empty() {
            world.broke(format!("{said}: results beside the gap deadline: {answer}"));
        }
    }
    for result in results {
        let (key, revision) = (
            result["key"].as_str().unwrap_or(""),
            result["revision"].as_u64(),
        );
        let Some(held) = expected.iter().find(|held| held.kept.key == key) else {
            world.unknown.lock().expect("unknown").push(key.to_owned());
            continue;
        };
        let begun = held.kept.begun.load(Ordering::SeqCst);
        // A count and no fault: a correction acknowledged when the answer came may have been committed behind the
        // gateway's last look at the record, so the count says how often a complete answer names a revision that a
        // correction had replaced by then.
        let acked_now = held.kept.acked.load(Ordering::SeqCst);
        if outcome == "complete" && revision.is_some_and(|revision| revision < acked_now) {
            world.count(
                "find: complete names a revision behind the one acknowledged when the answer came",
            );
        }
        if outcome == "complete" && held.kept.retire_acked.load(Ordering::SeqCst) {
            world.count("find: complete names a memory whose retirement was acknowledged when the answer came");
        }
        if held.retire_acked {
            world.broke(format!(
                "{said}: names {key}, retired before the send: {answer}"
            ));
        }
        if !revision.is_some_and(|revision| held.acked <= revision && revision <= begun) {
            world.broke(format!(
                "{said}: names {key} at {revision:?}, outside {}..={begun}: {answer}",
                held.acked
            ));
        }
    }
    if outcome == "complete" && (results.len() as u64) < limit {
        for held in expected {
            let retiring = held.kept.retire_begun.load(Ordering::SeqCst);
            let named = results
                .iter()
                .any(|result| result["key"] == held.kept.key.as_str());
            if !retiring && !named {
                world.broke(format!(
                    "{said}: complete without {} ({}), acknowledged at revision {} before the send: {answer}",
                    held.kept.key, held.kept.word, held.acked
                ));
            }
        }
    }
}

/// Holds a Read's answer for `held` at the revision `asked` to the rules of Read.
fn check_read(world: &World, said: &str, held: &Before, asked: u64, answer: &Value, quiet: bool) {
    let outcome = answer["outcome"].as_str().unwrap_or("none");
    world.count(&format!("read:{outcome}"));
    let begun = held.kept.begun.load(Ordering::SeqCst);
    let retiring = held.kept.retire_begun.load(Ordering::SeqCst);
    let revision = answer["revision"].as_u64();
    let in_range = revision.is_some_and(|revision| held.acked <= revision && revision <= begun);
    let fault = match outcome {
        "content" => {
            let text = summary(&held.kept.word, asked);
            if held.retire_acked {
                Some("content behind an acknowledged retirement")
            } else if revision != Some(asked) || answer["content"]["summary"] != text.as_str() {
                Some("content of another revision than the one asked")
            } else if !in_range {
                Some("content at a revision that was not the head between the send and the answer")
            } else {
                None
            }
        }
        "changed" => {
            if held.retire_acked {
                Some("changed behind an acknowledged retirement")
            } else if answer["key"] != held.kept.key.as_str() || !in_range {
                Some(
                    "changed to a key or a revision that was not the head between the send and the answer",
                )
            } else if revision == Some(asked) {
                Some("changed to the pair that was asked")
            } else {
                None
            }
        }
        "missing" if !retiring => Some("missing with no retirement begun"),
        "missing" => None,
        "unavailable" => {
            if quiet {
                world.count("read:unavailable at a 2 s deadline with no fault held");
            }
            None
        }
        _ => Some("an outcome a bound Read of a served source never gives"),
    };
    if let Some(fault) = fault {
        world.broke(format!(
            "{said}: {fault}; asked {} at {asked}, acknowledged {} before the send, begun {begun} at the answer, \
             retirement begun {retiring}: {answer}",
            held.kept.key, held.acked
        ));
    }
}

/// Finds and Reads through a gateway of its own until the run stops, binding a new one behind each that ended.
fn reader(world: &World, name: &str, mut rng: Rng) {
    let mut gateway: Option<Gateway> = None;
    let mut bound = 0_u64;
    while !world.stopped() {
        let Some(open) = gateway.as_mut() else {
            bound += 1;
            match Gateway::bound(&world.build, &format!("{name}-{bound}")) {
                Ok(opened) => {
                    gateway = Some(opened);
                }
                Err(word) => {
                    world.count(&format!("bind:{word}"));
                    thread::sleep(Duration::from_millis(20));
                }
            }
            continue;
        };
        let registry = world.registry();
        if registry.is_empty() {
            thread::sleep(Duration::from_millis(10));
            continue;
        }
        // The later memories are the live ones, so most requests go to them.
        let recent = registry.len().saturating_sub(12);
        let pick = recent
            + usize::try_from(rng.below((registry.len() - recent) as u64)).expect("an index");
        let one = before(&registry[pick]);
        let step = world.fault_step.load(Ordering::SeqCst);
        // One request in four asks with a deadline that can end inside the work, and one Find in four with a limit
        // under the count of memories that hold the herd's word.
        let deadline = if rng.below(4) == 0 {
            1 + u32::try_from(rng.below(25)).expect("a small number")
        } else {
            2_000
        };
        let limit = if rng.below(4) == 0 {
            1 + rng.below(3)
        } else {
            32
        };
        let began = Instant::now();
        let (said, answer, kind) = match rng.below(4) {
            0 => {
                let expected: Vec<Before> = registry.iter().map(before).collect();
                let (id, answer) = open.find(HERD, limit, deadline);
                let quiet = deadline == 2_000
                    && step.is_multiple_of(2)
                    && world.fault_step.load(Ordering::SeqCst) == step;
                if let Some(answer) = &answer {
                    check_find(
                        world,
                        &format!("{name} {id} herd"),
                        &expected,
                        limit,
                        answer,
                        quiet,
                    );
                }
                (id, answer, "find")
            }
            1 => {
                let (id, answer) = open.find(&one.kept.word, limit, deadline);
                let quiet = deadline == 2_000
                    && step.is_multiple_of(2)
                    && world.fault_step.load(Ordering::SeqCst) == step;
                if let Some(answer) = &answer {
                    let said = format!("{name} {id} word {}", one.kept.word);
                    check_find(
                        world,
                        &said,
                        std::slice::from_ref(&one),
                        limit,
                        answer,
                        quiet,
                    );
                    let others = (answer["results"].as_array().into_iter().flatten())
                        .any(|result| result["key"] != one.kept.key.as_str());
                    if others {
                        world.broke(format!("{said}: names a memory without the word: {answer}"));
                    }
                }
                (id, answer, "find")
            }
            _ => {
                let asked = match rng.below(5) {
                    0 => one.acked.saturating_sub(1).max(1),
                    1 => one.acked + 1,
                    _ => one.acked,
                };
                let (id, answer) = open.read(&one.kept.key, asked, deadline);
                let quiet = deadline == 2_000
                    && step.is_multiple_of(2)
                    && world.fault_step.load(Ordering::SeqCst) == step;
                if let Some(answer) = &answer {
                    check_read(world, &format!("{name} {id}"), &one, asked, answer, quiet);
                }
                (id, answer, "read")
            }
        };
        match answer {
            Some(answer) if answer["request_id"] != said.as_str() => {
                world.broke(format!(
                    "{name}: the answer to {said} carries another id: {answer}"
                ));
                gateway = None;
            }
            Some(answer) => {
                // The gateway is never stopped, so its one answer is owed at the deadline whatever its daemon does.
                let past = began
                    .elapsed()
                    .saturating_sub(Duration::from_millis(u64::from(deadline)));
                let past_ms = u64::try_from(past.as_millis()).unwrap_or(u64::MAX);
                world.latest.fetch_max(past_ms, Ordering::SeqCst);
                if past > Duration::from_millis(250) {
                    world.count(&format!(
                        "{kind}: answered more than 250 ms past its deadline"
                    ));
                }
                if past > Duration::from_millis(1_500) {
                    world.broke(format!("{name} {said}: answered {past_ms} ms past its deadline of {deadline} ms: {answer}"));
                }
            }
            None => {
                // No line within the deadline and ten seconds: the gateway ended, or it holds a line unanswered.
                if matches!(open.child.try_wait(), Ok(None)) {
                    thread::sleep(Duration::from_millis(500));
                    if matches!(open.child.try_wait(), Ok(None)) {
                        world.broke(format!(
                            "{name}: no answer to {said} and the gateway still runs"
                        ));
                    }
                }
                world.count("gateway ended");
                gateway = None;
            }
        }
    }
}

/// The last lines of the daemon's log.
fn log_tail(build: &Build, lines: usize) -> String {
    let path = build.data_root().join(".eidnara-coordination/eidnara.log");
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join(" | ")
}

/// Asks a Find of a new gateway until one reads the store, for at most `wait`: `None` once a Find answers
/// another word than `unavailable`, and else what the last gateway said and the tail of the daemon's log.
fn unserved(build: &Build, wait: Duration) -> Option<String> {
    let began = Instant::now();
    let mut last = String::from("no gateway bound");
    let mut probes = 0_u64;
    while began.elapsed() < wait {
        probes += 1;
        match Gateway::bound(build, &format!("probe-{probes}")) {
            Ok(mut gateway) => {
                let (_, answer) = gateway.find(HERD, 32, 2_000);
                let outcome = answer
                    .as_ref()
                    .and_then(|answer| answer["sources"][0]["outcome"].as_str());
                if outcome.is_some_and(|outcome| outcome != "unavailable") {
                    return None;
                }
                last = format!("a bound gateway's Find answers {answer:?}");
            }
            Err(word) => last = format!("Bind answers {word}"),
        }
        thread::sleep(Duration::from_millis(50));
    }
    let status = build.lifecycle(&["status"]);
    Some(format!(
        "{last}; status {}/{}; the log's tail: {}",
        status["state"],
        status["reason"],
        log_tail(build, 12)
    ))
}

/// `strace` attached to every thread of the daemon. It traces each call of `calls`, on the file at `path` alone
/// where one is given, and with a `delay` it holds each such call stopped at its entry for that long; with none it
/// holds nothing. Dropping it detaches it, which lets a held call go on.
struct Held {
    strace: Child,
}

impl Held {
    fn attach(pid: u32, calls: &str, path: Option<&Path>, delay: Option<Duration>) -> Self {
        let mut command = Command::new("strace");
        command
            .args(["-f", "-o", "/dev/null", "-p", &pid.to_string(), "-e"])
            .arg(format!("trace={calls}"));
        if let Some(path) = path {
            command.arg("-P").arg(path);
        }
        if let Some(delay) = delay {
            let held = format!("inject={calls}:delay_enter={}", delay.as_micros());
            command.arg("-e").arg(held);
        }
        let mut strace = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| panic!("this probe needs strace on the PATH: {error}"));
        let said = BufReader::new(strace.stderr.take().expect("strace's standard error"));
        let (lines, heard) = mpsc::channel();
        // The thread reads to the stream's end, so strace never waits on a reader of its notes.
        thread::spawn(move || {
            for line in said.lines().map_while(Result::ok) {
                let _ = lines.send(line);
            }
        });
        let held = Self { strace };
        let mut notes = Vec::new();
        loop {
            match heard.recv_timeout(Duration::from_secs(10)) {
                // strace says so once it holds every thread of the process.
                Ok(line) if line.contains("attached") => return held,
                Ok(line) => notes.push(line),
                Err(_) => panic!(
                    "strace did not attach to the daemon {pid}; this probe needs leave to trace a process of \
                     the same user that is no child of the tracer (kernel.yama.ptrace_scope 0): {notes:?}"
                ),
            }
        }
    }
}

impl Drop for Held {
    /// Ends strace by its process id with the signal it detaches on, and kills it where it has not ended in 5 s.
    fn drop(&mut self) {
        let _ = Command::new("kill")
            .arg(self.strace.id().to_string())
            .status();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && matches!(self.strace.try_wait(), Ok(None)) {
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.strace.kill();
        let _ = self.strace.wait();
    }
}

/// Which calls of the daemon on its stores' files a run holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Faults {
    None,
    /// `pread64`: a pooled reader, the writer where it reads, and the work behind a commit.
    Reads,
    /// `pwrite64`: the writer inside a commit.
    Writes,
    /// `fsync` and `fdatasync`: the commit's sync of the log, and the artifact store's.
    Syncs,
    /// One of the three at a time, by the generator.
    Each,
}

/// Holds the daemon's calls on its stores for a second or two at a time, with a pause between, until the run stops.
/// With `kills`, one hold in three ends with the daemon killed inside its held calls and started again.
fn fault_thread(world: &World, mut rng: Rng, faults: Faults, kills: bool) {
    while !world.stopped() {
        thread::sleep(Duration::from_millis(100 + rng.below(500)));
        let Some(pid) = world.build.daemon_pid() else {
            continue;
        };
        let kind = match faults {
            Faults::Each => [Faults::Reads, Faults::Writes, Faults::Syncs]
                [usize::try_from(rng.below(3)).expect("an index")],
            one => one,
        };
        // A read is held for up to 300 ms, a write for up to 40 ms, since a commit makes a hundred of them, and a
        // sync for up to 2.5 s, past a deadline of two seconds.
        let (calls, name, delay) = match kind {
            Faults::Reads => ("pread64", "reads", 10 + rng.below(290)),
            Faults::Writes => ("pwrite64", "writes", 2 + rng.below(38)),
            _ => ("fsync,fdatasync", "syncs", 100 + rng.below(2_400)),
        };
        world.fault_step.fetch_add(1, Ordering::SeqCst);
        let held = Held::attach(pid, calls, None, Some(Duration::from_millis(delay)));
        thread::sleep(Duration::from_millis(800 + rng.below(1_700)));
        if kills && rng.below(3) == 0 {
            // The daemon is killed where it stands, inside the held calls, and started again.
            signal(pid, "-KILL");
            drop(held);
            let started = world.build.start();
            if started["state"] != "running" {
                world.broke(format!(
                    "a start behind the kill of a daemon with its {name} held answered {started}"
                ));
            }
            world.count(&format!("fault:kill with {name} held, and start"));
            if let Some(said) = unserved(&world.build, Duration::from_secs(15)) {
                world.broke(format!(
                    "a daemon started behind a kill with its {name} held serves no Find for 15 s: {said}"
                ));
                world.stop.store(true, Ordering::SeqCst);
            }
        } else {
            drop(held);
            world.count(&format!("fault:{name} held"));
        }
        world.fault_step.fetch_add(1, Ordering::SeqCst);
    }
}

/// One run: two writers, two readers and the fault thread for `H73_SECONDS` seconds (20 where unset), then every
/// memory read once more on a daemon at rest. The seed is `H73_SEED` where set, and the run prints it.
fn run(faults: Faults, large: bool, kills: bool) {
    let seconds = std::env::var("H73_SECONDS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(20);
    let seed = (std::env::var("H73_SEED")
        .ok()
        .and_then(|text| text.parse().ok()))
    .unwrap_or_else(|| {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        now.map_or(1, |now| now.as_nanos() as u64 | 1)
    });
    let world = World {
        build: Build::new(),
        kept: Mutex::new(Vec::new()),
        stop: AtomicBool::new(false),
        fault_step: AtomicU64::new(0),
        broken: Mutex::new(Vec::new()),
        counts: Mutex::new(std::collections::BTreeMap::new()),
        unknown: Mutex::new(Vec::new()),
        latest: AtomicU64::new(0),
        large,
    };
    assert_eq!(world.build.start()["state"], "running", "the daemon starts");
    world.build.mark();
    thread::scope(|scope| {
        let world = &world;
        for (index, name) in ["a", "b"].into_iter().enumerate() {
            scope.spawn(move || writer(world, name, Rng(seed.wrapping_mul(31 + index as u64) | 1)));
        }
        for (index, name) in ["p", "q"].into_iter().enumerate() {
            scope.spawn(move || reader(world, name, Rng(seed.wrapping_mul(77 + index as u64) | 1)));
        }
        if faults != Faults::None {
            scope
                .spawn(move || fault_thread(world, Rng(seed.wrapping_mul(131) | 1), faults, kills));
        }
        thread::sleep(Duration::from_secs(seconds));
        world.stop.store(true, Ordering::SeqCst);
    });
    // At rest: the daemon runs, no writer writes, and each memory answers as its last acknowledged write left it.
    if !world.broken.lock().expect("broken").is_empty() {
        let kept =
            std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("h73-kept-{seed}"));
        let _ = (Command::new("cp")
            .arg("-a")
            .arg(world.build.data_root())
            .arg(&kept))
        .status();
        println!(
            "the data root as the run left it, copied while its daemon ran: {}",
            kept.display()
        );
    }
    if world.build.lifecycle(&["status"])["state"] != "running" {
        assert_eq!(
            world.build.start()["state"],
            "running",
            "the daemon starts for the last reads"
        );
    }
    if let Some(said) = unserved(&world.build, Duration::from_secs(15)) {
        world.broke(format!("at rest: {said}"));
        let stopped = world.build.lifecycle(&["stop"]);
        let started = world.build.start();
        let healed = unserved(&world.build, Duration::from_secs(15));
        world.broke(format!(
            "a stop ({}) and a start ({}) behind it: {}",
            stopped["reason"],
            started["reason"],
            healed.map_or_else(
                || "a Find reads the store again".to_owned(),
                |said| format!("still unserved: {said}")
            )
        ));
    }
    let registry = world.registry();
    let mut gateway = None;
    for _ in 0..200 {
        match Gateway::bound(&world.build, "rest") {
            Ok(bound) => {
                gateway = Some(bound);
                break;
            }
            Err(_) => thread::sleep(Duration::from_millis(50)),
        }
    }
    let mut gateway = gateway.expect("a gateway binds on the daemon at rest");
    for kept in &registry {
        let held = before(kept);
        let settled = kept.begun.load(Ordering::SeqCst) == held.acked
            && kept.retire_begun.load(Ordering::SeqCst) == held.retire_acked;
        let (id, answer) = gateway.read(&kept.key, held.acked, 5_000);
        let answer = answer.expect("an answer at rest");
        check_read(
            &world,
            &format!("rest {id}"),
            &held,
            held.acked,
            &answer,
            true,
        );
        let expected = if held.retire_acked {
            "missing"
        } else {
            "content"
        };
        if settled && answer["outcome"] != expected {
            world.broke(format!(
                "rest {id}: {} at rest answers {answer}, not {expected}",
                kept.key
            ));
        }
    }
    let known: std::collections::HashSet<&str> =
        registry.iter().map(|kept| kept.key.as_str()).collect();
    for key in world.unknown.lock().expect("unknown").iter() {
        if !known.contains(key.as_str()) {
            world.count("find: a key no acknowledged put printed");
        }
    }
    // The at-rest Find over the herd, and then every connection the daemon gives: the one this gateway holds and
    // four more, each bound within five seconds where no killed gateway or seeding run still holds one.
    let expected: Vec<Before> = registry.iter().map(before).collect();
    let (id, answer) = gateway.find(HERD, 32, 5_000);
    let answer = answer.expect("a Find's answer at rest");
    check_find(
        &world,
        &format!("rest {id} herd"),
        &expected,
        32,
        &answer,
        true,
    );
    if answer["sources"][0]["outcome"] != "complete" {
        world.broke(format!(
            "rest {id}: the herd's Find at rest answers {answer}"
        ));
    }
    let mut held = vec![gateway];
    let began = Instant::now();
    while held.len() < 5 && began.elapsed() < Duration::from_secs(5) {
        match Gateway::bound(&world.build, &format!("five-{}", held.len())) {
            Ok(bound) => held.push(bound),
            Err(_) => thread::sleep(Duration::from_millis(50)),
        }
    }
    if held.len() < 5 {
        world.broke(format!(
            "at rest the daemon gave {} of its five connections in five seconds",
            held.len()
        ));
    }
    drop(held);
    let stopped = world.build.lifecycle(&["stop"]);
    let counts = world.counts.lock().expect("counts");
    let latest = world.latest.load(Ordering::SeqCst);
    let slow = world.build.slow.lock().expect("slow");
    println!("lifecycle commands of three seconds or more: {slow:#?}");
    println!(
        "seed {seed}, {seconds} s, {} memories, the latest answer {latest} ms past its deadline; counts: {counts:#?}",
        registry.len()
    );
    let broken = world.broken.lock().expect("broken");
    assert!(
        broken.is_empty(),
        "seed {seed}: {} answers broke a rule; the first: {:#?}",
        broken.len(),
        broken.iter().take(5).collect::<Vec<_>>()
    );
    assert_eq!(stopped["state"], "stopped", "the daemon stops at the end");
}

#[test]
fn answers_hold_to_one_state_beside_writers_with_no_call_held() {
    run(Faults::None, false, false);
}

#[test]
fn answers_hold_to_one_state_while_the_stores_reads_are_held() {
    run(Faults::Reads, false, false);
}

#[test]
fn answers_hold_to_one_state_while_the_stores_writes_are_held() {
    run(Faults::Writes, false, false);
}

#[test]
fn answers_hold_to_one_state_while_the_stores_syncs_are_held() {
    run(Faults::Syncs, false, false);
}

#[test]
fn answers_hold_to_one_state_over_scans_of_several_pages_while_the_stores_calls_are_held() {
    run(Faults::Each, true, false);
}

#[test]
fn answers_hold_to_one_state_while_the_daemon_is_killed_inside_held_calls_and_started_again() {
    run(Faults::Each, false, true);
}

/// How long the fault run keeps the sync held behind the `start`: past the 60 s that a starting daemon waits for a
/// kernel store's lease another process holds.
const PAST_THE_LEASE_WAIT: Duration = Duration::from_secs(63);

/// A `stop` that answers `stopped` has ended its daemon, and the daemon that a `start` behind it brings up reads
/// the store once the store's disk answers again.
///
/// The steps run twice, each on a data root of its own: first with the tracer attached to the daemon's syncs of
/// the kernel store's log and no delay, the control, then with each such sync held. A seeding run commits one
/// memory, so the daemon stands inside that sync when `stop` reaches it. The lifecycle files' own syncs are not
/// held.
///
/// A daemon that gives up its lifetime lock and its publication while a blocking call of its store still runs
/// reads `stopped` to `stop` and to `status` while its process lives on and holds the kernel store's lease. The
/// `start` that `status` then asks for brings up a second daemon beside it, which waits 60 s for the lease, takes
/// the open as failed and tries it no more: behind the first daemon's end, with the disk answering again, every
/// Find is `unavailable` until that second daemon is restarted. The test fails on the process that still runs 2 s
/// behind `stopped`, and on the Find that is not served within 15 s of the first daemon's end.
///
/// Found by the outside seat `outside-attack-faults` (h73) of the portable memory interface campaign; its commands
/// and figures stand in its finding `OUTSIDE-attack-stop-says-stopped-store-held`. The fault run takes about 90 s.
#[test]
fn a_daemon_started_behind_a_stop_reads_its_store_once_a_held_sync_has_returned() {
    for delay in [None, Some(Duration::from_secs(240))] {
        let run = match delay {
            Some(_) => "with each sync of the kernel store's log held",
            None => "the control, with the tracer attached and no sync held",
        };
        let build = Build::new();
        assert_eq!(build.start()["state"], "running", "the daemon starts");
        build.mark();
        let first_memory = json!({"put": {"name": "first", "memory": memory("kwfirst", 1)}});
        build.seed(&first_memory).expect("the first memory");
        let first = build.daemon_pid().expect("the first daemon's process id");
        let log = build
            .data_root()
            .join("eidnara/context/kernel/kernel.sqlite-wal");
        let held = Held::attach(first, "fsync,fdatasync", Some(&log), delay);
        let mut broken = Vec::new();
        thread::scope(|scope| {
            // The commit that stands inside the sync. Its seeding run ends with its daemon, whatever it then says.
            let second_memory = json!({"put": {"name": "second", "memory": memory("kwsecond", 1)}});
            let build = &build;
            scope.spawn(move || {
                let _ = build.seed(&second_memory);
            });
            thread::sleep(Duration::from_secs(2));
            let stopped = build.lifecycle(&["stop"]);
            if delay.is_none() && stopped["state"] != "stopped" {
                broken.push(format!("stop answered {stopped}"));
            }
            if stopped["state"] == "stopped" {
                let began = Instant::now();
                while runs_the_binary(first) && began.elapsed() < Duration::from_secs(2) {
                    thread::sleep(Duration::from_millis(20));
                }
                if runs_the_binary(first) {
                    broken.push(format!(
                        "stop answered `stopped` ({}), and 2 s later its daemon, process {first}, still runs; \
                         status reads {}",
                        stopped["reason"],
                        build.lifecycle(&["status"])["reason"]
                    ));
                }
            }
            let started = build.start();
            if started["state"] != "running" {
                broken.push(format!("the start behind the stop answered {started}"));
            }
            if delay.is_some() {
                thread::sleep(PAST_THE_LEASE_WAIT);
            }
            // The store's disk answers again, and the first daemon ends.
            drop(held);
            let began = Instant::now();
            while runs_the_binary(first) && began.elapsed() < Duration::from_secs(30) {
                thread::sleep(Duration::from_millis(50));
            }
            if runs_the_binary(first) {
                broken.push(format!(
                    "the first daemon, process {first}, still runs 30 s behind the last held sync"
                ));
                signal(first, "-KILL");
            }
            if let Some(said) = unserved(build, Duration::from_secs(15)) {
                broken.push(format!(
                    "no Find is served in the 15 s behind the first daemon's end: {said}"
                ));
            }
        });
        // No daemon is left behind, also behind a failed step.
        let last = build.daemon_pid();
        let _ = build.lifecycle(&["stop"]);
        for pid in [Some(first), last].into_iter().flatten() {
            signal(pid, "-KILL");
        }
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}

/// A route that a plugin opens for `session` on the project at `root`, with harness `opencode`.
async fn plugin_route(client: &Client, root: &Path, session: &str) -> ClientRoute {
    let identity = RouteIdentity {
        project_root: root.to_owned(),
        harness: "opencode".to_owned(),
        session: session.to_owned(),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
    };
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    client
        .open_route(target, identity)
        .await
        .expect("a plugin's route opens")
}

/// One `todo_state.set` of `session`, a write of the memory store: the answer as text, or the error's code.
async fn set_todos(
    client: &Client,
    route: ClientRoute,
    root: &Path,
    session: &str,
    step: &str,
    wait: Duration,
) -> String {
    let todos = json!([{"content": format!("{session} {step}"), "status": "pending"}]);
    let body = json!({"method": "todo_state.set", "session_id": session, "project_root": root,
        "state_json": todos.to_string(), "owner_message_id": step});
    let options = RequestOptions {
        timeout: wait,
        ..RequestOptions::default()
    };
    match client
        .request(route, serde_json::to_vec(&body).expect("a body"), options)
        .await
    {
        Ok(answer) => String::from_utf8_lossy(&answer.body).into_owned(),
        Err(error) => format!("error {}", error.code()),
    }
}

/// The daemon's process id, a project directory beside the data root, and a plugin's client with one route for each
/// of `sessions`, each of which has written its first todo state, so that its row stands in the memory store.
fn plugin_sessions(
    build: &Build,
    runtime: &tokio::runtime::Runtime,
    sessions: &[&'static str],
) -> (PathBuf, Arc<Client>, Vec<ClientRoute>) {
    let project = build.scratch.path().join("project");
    std::fs::create_dir_all(project.join(".git")).expect("the project");
    let project = std::fs::canonicalize(project).expect("the project resolves");
    let connection = build.data_root().join("eidnara/run/connection.json");
    let client = Arc::new(
        runtime
            .block_on(Client::connect(&connection))
            .expect("a plugin's client connects"),
    );
    let mut routes = Vec::new();
    for session in sessions {
        let route = runtime.block_on(plugin_route(&client, &project, session));
        let wait = Duration::from_secs(30);
        let said = runtime.block_on(set_todos(&client, route, &project, session, "m-0", wait));
        assert_eq!(said, r#"{"ok":true}"#, "the first write of {session}");
        routes.push(route);
    }
    (project, client, routes)
}

/// A Find of an unmapped workspace is `complete` inside its deadline of 2 s, and another gateway binds, while four
/// sessions of a project each have one write of the memory store in flight and the store's disk holds the first
/// write's sync.
///
/// The steps run twice, each on a data root of its own: first with the tracer attached to the daemon's syncs of
/// the memory store's log (`eidnara/context/store.db-wal`) and no delay, the control, then with each such sync held
/// for 60 s. The write is `todo_state.set`, which a plugin sends when its agent's todo list changes. The gateway's
/// workspace shares nothing with the project or its sessions, and a Find reads the kernel store, whose files are
/// not held.
///
/// A daemon that makes the memory store's call on the request's own task parks one of its four runtime threads
/// inside the held sync and one more behind the store's lock for each further request: with four in flight no
/// thread is left, the other workspace's Find answers `unavailable` at its deadline, and the Bind of another
/// gateway is refused with `daemon_unreachable`, for as long as the sync is held.
///
/// Found by the outside seat `outside-attack-faults` (h73) of the portable memory interface campaign; its commands
/// and figures stand in its finding `OUTSIDE-attack-memory-store-sync-parks-daemon`.
#[test]
fn another_workspace_is_served_while_one_sync_of_the_memory_store_is_held() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("the test's runtime");
    let sessions = ["s-1", "s-2", "s-3", "s-4"];
    for delay in [None, Some(Duration::from_secs(60))] {
        let run = match delay {
            Some(_) => "with each sync of the memory store's log held for 60 s",
            None => "the control, with the tracer attached and no sync held",
        };
        let build = Build::new();
        assert_eq!(build.start()["state"], "running", "the daemon starts");
        build.mark();
        let first_memory = json!({"put": {"name": "first", "memory": memory("kwfirst", 1)}});
        build.seed(&first_memory).expect("the first memory");
        let pid = build.daemon_pid().expect("the daemon's process id");
        let (project, client, routes) = plugin_sessions(&build, &runtime, &sessions);
        let mut gateway = Gateway::bound(&build, "other").expect("a gateway binds");
        let log = build.data_root().join("eidnara/context/store.db-wal");
        let held = Held::attach(pid, "fsync,fdatasync", Some(&log), delay);
        let mut writes = Vec::new();
        for (route, session) in routes.iter().zip(sessions) {
            let (client, route, project) = (Arc::clone(&client), *route, project.clone());
            let wait = Duration::from_secs(120);
            writes.push(runtime.spawn(async move {
                set_todos(&client, route, &project, session, "m-1", wait).await
            }));
            thread::sleep(Duration::from_millis(300));
        }
        let mut broken = Vec::new();
        let began = Instant::now();
        let (_, answer) = gateway.find(HERD, 32, 2_000);
        let took = began.elapsed();
        let outcome = answer
            .as_ref()
            .and_then(|answer| answer["sources"][0]["outcome"].as_str());
        let results = answer
            .as_ref()
            .and_then(|answer| answer["results"].as_array())
            .map_or(0, Vec::len);
        if (outcome, results) != (Some("complete"), 1) || took > Duration::from_secs(2) {
            broken.push(format!(
                "the Find of the other, unmapped workspace answered {outcome:?} with {results} results after \
                 {took:?}; its one memory and a deadline of 2 s give `complete` with 1 result"
            ));
        }
        let began = Instant::now();
        if let Err(word) = Gateway::bound(&build, "third") {
            broken.push(format!(
                "the Bind of another gateway was refused with {word} after {:?}",
                began.elapsed()
            ));
        }
        // The store's disk answers again, and every write is answered.
        drop(held);
        for (write, session) in writes.into_iter().zip(sessions) {
            let said = runtime.block_on(write).expect("the write's task");
            if said != r#"{"ok":true}"# {
                broken.push(format!("the write of {session} answered {said}"));
            }
        }
        let _ = build.lifecycle(&["stop"]);
        signal(pid, "-KILL");
        assert!(broken.is_empty(), "{run}: {broken:#?}");
    }
}
