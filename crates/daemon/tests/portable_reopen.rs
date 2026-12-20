//! Prototype of the outside seat h20: a bound gateway that returns its daemon connection between requests
//! (`gateway --release-idle-ms 0`) and opens its route again for the next Find or Read. The tests start this
//! crate's own `eidnara-host` with a development payload as child processes, as `portable_build.rs` does, and
//! show what the lead asked of the idea: a route opened again reaches its own workspace alone; a gateway whose
//! daemon was stopped or restarted, or behind whose connection file another daemon stands, answers `unavailable`
//! and ends, and never answers from the other daemon's store, where a gateway that holds its connection cannot
//! see the swap; a workspace mapped to a directory that was moved or replaced is answered by Bind's identity or
//! `unavailable`, never as another project; and a request that finds every connection of the daemon taken
//! answers `unavailable` within the gateway's wait and leaves the gateway serving.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest a test waits for one answer, one exit or a store's start.
const WAIT: Duration = Duration::from_secs(60);

/// The flags of a gateway that keeps no connection between two requests.
const RELEASED: [&str; 2] = ["--release-idle-ms", "0"];

/// A scratch directory with a development payload and a data root at `<scratch>/data`.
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

    /// The data root's real path, which every child gets.
    fn root(&self) -> PathBuf {
        let scratch = std::fs::canonicalize(self.scratch.path()).expect("the scratch resolves");
        scratch.join("data")
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.root())
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null());
        command
    }

    /// Runs a lifecycle command to its end and returns the JSON line it printed.
    fn lifecycle(&self, args: &[&str]) -> Value {
        let output = self.command(args).output().expect("the command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    /// Starts a daemon under the data root and waits until its store has left `store_starting`.
    fn start(&self) {
        let payload = self.scratch.path().join("payload");
        let payload = payload.to_str().expect("a UTF-8 path");
        let started = self.lifecycle(&["start", "--payload-dir", payload]);
        assert_eq!(started["state"], "running", "{started}");
        let deadline = Instant::now() + WAIT;
        loop {
            let status = self.lifecycle(&["search", "status"]);
            if status.is_object() && status["state"]["reason"] != "store_starting" {
                break;
            }
            assert!(Instant::now() < deadline, "the store never started");
            std::thread::sleep(Duration::from_millis(20));
        }
        let marker = self.root().join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
    }

    fn stop(&self) -> Value {
        self.lifecycle(&["stop"])
    }

    /// Puts one memory through the seeding mode, sent again while every connection is still counted taken.
    fn put(&self, workspace: &str, summary: &str, rationale: &str) {
        self.put_in(workspace, None, summary, rationale);
    }

    /// Puts one memory of `workspace`, which is the existing project at `directory` where one is given.
    fn put_in(&self, workspace: &str, directory: Option<&Path>, summary: &str, rationale: &str) {
        let memory = json!({"category": "FACT", "summary": summary, "rationale": rationale,
            "source_kind": "assistant", "lineage": "eidnara_memory"});
        let mut statement =
            json!({"workspace": workspace, "write": {"put": {"name": "n", "memory": memory}}});
        if let Some(directory) = directory {
            statement["directory"] = json!(directory);
            statement["existing_project"] = json!(true);
        }
        let deadline = Instant::now() + WAIT;
        loop {
            let output = (self
                .command(&["gateway", "--seed", &statement.to_string()])
                .output())
            .expect("the seeding mode runs");
            if output.status.success() {
                return;
            }
            let said = String::from_utf8_lossy(&output.stderr).into_owned();
            assert!(said.contains("daemon_unreachable"), "{said}");
            assert!(
                Instant::now() < deadline,
                "the seeding mode never wrote: {said}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// One `eidnara-host gateway` process under a build's data root.
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    answers: mpsc::Receiver<String>,
    handle: String,
    sent: u32,
}

impl Gateway {
    /// Starts a gateway with `args` and binds `workspace` on it.
    fn bound(build: &Build, args: &[&str], workspace: &str) -> Self {
        Self::bound_in(build, args, workspace, None)
    }

    /// Starts a gateway with `args` and binds `workspace` on it, as the existing project at `directory` where
    /// one is given.
    fn bound_in(build: &Build, args: &[&str], workspace: &str, directory: Option<&Path>) -> Self {
        let mut command = build.command(&["gateway"]);
        command.args(args);
        let mut child = (command.stdin(Stdio::piped()).stdout(Stdio::piped()))
            .stderr(Stdio::null())
            .spawn()
            .expect("eidnara-host gateway starts");
        let output = child.stdout.take().expect("standard output");
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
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
        // The daemon counts a closed connection for some milliseconds behind its close, and a refused Bind leaves
        // the gateway open to another, so a Bind refused for a daemon with no connection to give is sent again.
        let deadline = Instant::now() + WAIT;
        loop {
            gateway.sent += 1;
            let mut bind = json!({"bind": {"request_id": format!("b-{}", gateway.sent), "versions": [1],
                "workspace": workspace, "principal": "p-1", "host_session": "s-1",
                "sources": ["memory"], "operations": ["find", "read"]}});
            if let Some(directory) = directory {
                bind["bind"]["directory"] = json!(directory);
                bind["bind"]["existing_project"] = json!(true);
            }
            let answer = gateway.exchange(&bind).expect("Bind is answered");
            if let Some(handle) = answer["handle"].as_str() {
                gateway.handle = handle.to_owned();
                return gateway;
            }
            assert_eq!(answer["refusal"], "daemon_unreachable", "{answer}");
            assert!(Instant::now() < deadline, "Bind was never accepted");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// One request and its answer line, or `None` where the output ended first.
    fn exchange(&mut self, request: &Value) -> Option<Value> {
        let input = self.input.as_mut().expect("the input is open");
        let mut line = request.to_string().into_bytes();
        line.push(b'\n');
        if input.write_all(&line).and_then(|()| input.flush()).is_err() {
            return None;
        }
        let line = self.answers.recv_timeout(WAIT).ok()?;
        Some(serde_json::from_str(&line).expect("an answer line is JSON"))
    }

    /// A Find's answer for `query` within `deadline_ms`.
    fn find(&mut self, query: &str, deadline_ms: u32) -> Option<Value> {
        self.sent += 1;
        let request = json!({"find": {"request_id": format!("f-{}", self.sent), "handle": self.handle,
            "query": query, "sources": ["memory"], "limit": 8, "deadline_ms": deadline_ms}});
        self.exchange(&request)
    }

    /// A Read's answer for the pair.
    fn read(&mut self, key: &str, revision: u64) -> Option<Value> {
        self.sent += 1;
        let request = json!({"read": {"request_id": format!("r-{}", self.sent), "handle": self.handle,
            "source": "memory", "key": key, "revision": revision, "deadline_ms": 5000}});
        self.exchange(&request)
    }

    /// The one result of a Find for `query`, as a key and a revision.
    fn found(&mut self, query: &str) -> (String, u64) {
        let answer = self.find(query, 5000).expect("Find is answered");
        assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
        let results = answer["results"].as_array().expect("results");
        assert_eq!(results.len(), 1, "{answer}");
        let key = results[0]["key"].as_str().expect("a key").to_owned();
        (key, results[0]["revision"].as_u64().expect("a revision"))
    }

    /// Closes the input and waits for the exit status.
    fn finish(mut self) -> i32 {
        drop(self.input.take());
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.try_wait().expect("the process's status") {
                return status.code().expect("an exit code");
            }
            assert!(Instant::now() < deadline, "the gateway never exited");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The rationale a Read of the pair answers, or its outcome word where it holds no content.
fn rationale(gateway: &mut Gateway, key: &str, revision: u64) -> String {
    let answer = gateway.read(key, revision).expect("Read is answered");
    match answer["content"]["rationale"].as_str() {
        Some(text) => text.to_owned(),
        None => format!("outcome {}", answer["outcome"]),
    }
}

/// Stops the build's daemon when a test ends, also while a panic unwinds.
struct Stop<'a>(&'a Build);

impl Drop for Stop<'_> {
    fn drop(&mut self) {
        let _ = self.0.stop();
    }
}

/// Stops the daemon at the build's data root when a test ends; where a first data root stands aside, puts it back
/// and stops its daemon too.
struct Restore<'a>(&'a Build);

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        let root = self.0.root();
        let aside = root.with_extension("aside");
        let _ = self.0.stop();
        if aside.exists() {
            let _ = std::fs::rename(&root, root.with_extension("second"));
            let _ = std::fs::rename(&aside, &root);
            let _ = self.0.stop();
        }
    }
}

/// A route opened again is Bind's own: two gateways that keep no connection, bound to two workspaces whose
/// memories hold the same words under the same name, each find and read their own memory through sixty openings
/// in turn, and each reads the other's key as an unwritten one. A reopen that took its root or its session from
/// anything but its own Bind's request would answer the other workspace's text or key.
#[test]
fn a_route_opened_again_reaches_its_own_workspace_alone() {
    let build = Build::new();
    build.start();
    let _stop = Stop(&build);
    build.put("ws-a", "the shared words quorum", "of a");
    build.put("ws-b", "the shared words quorum", "of b");
    let mut a = Gateway::bound(&build, &RELEASED, "ws-a");
    let mut b = Gateway::bound(&build, &RELEASED, "ws-b");
    let (key_a, revision_a) = a.found("quorum");
    let (key_b, revision_b) = b.found("quorum");
    assert_ne!(key_a, key_b);
    for _ in 0..10 {
        assert_eq!(a.found("quorum"), (key_a.clone(), revision_a));
        assert_eq!(rationale(&mut a, &key_a, revision_a), "of a");
        assert_eq!(rationale(&mut a, &key_b, revision_b), "outcome \"missing\"");
        assert_eq!(b.found("quorum"), (key_b.clone(), revision_b));
        assert_eq!(rationale(&mut b, &key_b, revision_b), "of b");
        assert_eq!(rationale(&mut b, &key_a, revision_a), "outcome \"missing\"");
    }
    assert_eq!((a.finish(), b.finish()), (0, 0));
}

/// The daemon behind a gateway's connection file changes between two of its requests, twice. After a restart on
/// the same data root the gateway, which held no connection, answers `unavailable` and ends with status 1, as a
/// gateway that holds its connection does, and a new gateway's Bind reads the stored pair as before. Then the
/// first store's directory is moved aside with its daemon running, a fresh data root takes its path and a second
/// daemon starts there with a memory of the same workspace and name: the gateway answers `unavailable` and ends,
/// where a reopen that did not hold the route to Bind's daemon would answer from the second store, whose own
/// gateway reads its text. A gateway that holds its connection cannot see the swap: it goes on reading the first
/// store, whose daemon still runs aside.
#[test]
fn a_gateway_whose_daemon_changed_between_two_requests_answers_unavailable_and_ends() {
    let build = Build::new();
    build.start();
    let restore = Restore(&build);
    build.put("ws-a", "the words quorum", "of the first store");
    let mut restarted = Gateway::bound(&build, &RELEASED, "ws-a");
    let (key, revision) = restarted.found("quorum");
    let before = rationale(&mut restarted, &key, revision);
    let stopped = build.stop();
    build.start();
    let after_restart = rationale(&mut restarted, &key, revision);
    let restarted_exit = restarted.finish();
    let mut moved = Gateway::bound(&build, &RELEASED, "ws-a");
    let rebound = rationale(&mut moved, &key, revision);
    let mut holding = Gateway::bound(&build, &[], "ws-a");

    let root = build.root();
    std::fs::rename(&root, root.with_extension("aside")).expect("the first data root moves aside");
    std::fs::create_dir(&root).expect("a fresh data root");
    build.start();
    build.put("ws-a", "the words quorum", "of the second store");
    let after_swap = rationale(&mut moved, &key, revision);
    let moved_exit = moved.finish();
    let held_after_swap = rationale(&mut holding, &key, revision);
    let holding_exit = holding.finish();
    let mut second = Gateway::bound(&build, &RELEASED, "ws-a");
    let (second_key, second_revision) = second.found("quorum");
    let second_text = rationale(&mut second, &second_key, second_revision);
    let second_exit = second.finish();
    drop(restore);

    assert_eq!(before, "of the first store");
    assert_eq!(stopped["state"], "stopped", "{stopped}");
    assert_eq!(after_restart, "outcome \"unavailable\"");
    assert_eq!(restarted_exit, 1);
    assert_eq!(rebound, "of the first store");
    assert_eq!(after_swap, "outcome \"unavailable\"");
    assert_eq!(moved_exit, 1);
    assert_eq!(
        (held_after_swap.as_str(), holding_exit),
        ("of the first store", 0)
    );
    assert_eq!(
        (second_text.as_str(), second_exit),
        ("of the second store", 0)
    );
    let left = build.lifecycle(&["status"]);
    assert_eq!(left["state"], "stopped", "{left}");
}

/// A request of a gateway that keeps no connection finds every connection of the daemon taken by five gateways
/// that keep theirs: its Find answers `unavailable` with no result at the end of the gateway's wait of 60 ms,
/// far inside the Find's own deadline of 5 s, and its Read answers `unavailable`; the gateway is still there, and
/// once one holder has ended it reads its memory and finds it. The gateway tries the connect again every 5 ms and
/// gives up once no more than one pause is left, so the answer comes no sooner than 55 ms; the test takes 50. A
/// gateway that took a lost connection's rule for a busy daemon would have ended with status 1 at the first
/// `unavailable`, and one that did not wait would have answered at once.
#[test]
fn a_request_that_finds_every_connection_taken_is_unavailable_within_the_wait_and_the_gateway_serves_on()
 {
    let build = Build::new();
    build.start();
    let _stop = Stop(&build);
    build.put("ws-a", "the words quorum", "of a");
    let mut released = Gateway::bound(&build, &RELEASED, "ws-a");
    let (key, revision) = released.found("quorum");
    let mut holders: Vec<Gateway> = (0..5)
        .map(|_| Gateway::bound(&build, &[], "ws-a"))
        .collect();

    let began = Instant::now();
    let answer = released.find("quorum", 5000).expect("Find is answered");
    let waited = began.elapsed();
    assert_eq!(answer["sources"][0]["outcome"], "unavailable", "{answer}");
    assert_eq!(answer["results"], json!([]), "{answer}");
    assert!(
        waited >= Duration::from_millis(50) && waited < Duration::from_secs(2),
        "the Find was answered after {waited:?}"
    );
    assert_eq!(
        rationale(&mut released, &key, revision),
        "outcome \"unavailable\""
    );

    assert_eq!(holders.pop().expect("a holder").finish(), 0);
    let deadline = Instant::now() + WAIT;
    while rationale(&mut released, &key, revision) != "of a" {
        assert!(
            Instant::now() < deadline,
            "the freed connection never served"
        );
    }
    assert_eq!(released.found("quorum"), (key, revision));
    assert_eq!(released.finish(), 0);
    for holder in holders {
        assert_eq!(holder.finish(), 0);
    }
}

/// The daemon is stopped between two requests of two gateways that hold no connection. The one that is asked
/// finds no daemon when it opens its route: it answers `unavailable` and ends with status 1, as a gateway that
/// loses its daemon during a request does. The one that is asked nothing ends with status 0 at the end of its
/// input, and never learns of the loss.
#[test]
fn a_gateway_that_finds_no_daemon_at_its_reopen_answers_unavailable_and_ends() {
    let build = Build::new();
    build.start();
    let _stop = Stop(&build);
    build.put("ws-a", "the words quorum", "of a");
    let mut asked = Gateway::bound(&build, &RELEASED, "ws-a");
    let silent = Gateway::bound(&build, &RELEASED, "ws-a");
    let (key, revision) = asked.found("quorum");
    let stopped = build.stop();
    assert_eq!(stopped["state"], "stopped", "{stopped}");
    assert_eq!(
        rationale(&mut asked, &key, revision),
        "outcome \"unavailable\""
    );
    assert_eq!(asked.find("quorum", 5000), None, "the output has ended");
    assert_eq!((asked.finish(), silent.finish()), (1, 0));
}

/// A workspace mapped to a directory, bound by a gateway that holds its connection and by one that returns it,
/// and three changes of the directory between two requests. Moved away: the held route goes on answering, and
/// the reopen, whose stored real path no longer resolves to itself, answers `unavailable` until the directory is
/// back. Replaced by a fresh directory at the same path: both answer the bound project's memory, since a project
/// is its root's bytes for the daemon and the integrations alike. Replaced by a link to another project, which
/// holds a memory under the same name: both answer `unavailable`, the held route by the daemon's check of each
/// request's root and the reopen by its own check before and behind the open; neither answers from the other
/// project. A reopen that sent the stored path unchecked bound the other project when it was run so: its Find
/// answered `complete` over that project's memory and its Read of the bound key `missing`.
#[test]
fn a_mapped_workspace_whose_directory_changed_between_two_requests_is_never_another_project() {
    let build = Build::new();
    build.start();
    let _stop = Stop(&build);
    let projects = std::fs::canonicalize(build.scratch.path())
        .expect("the scratch resolves")
        .join("projects");
    let (bound, other, aside) = (
        projects.join("bound"),
        projects.join("other"),
        projects.join("aside"),
    );
    for project in [&bound, &other] {
        std::fs::create_dir_all(project.join(".git")).expect("a project directory");
    }
    build.put_in(
        "ws-m",
        Some(&bound),
        "the words quorum",
        "of the bound project",
    );
    build.put_in(
        "ws-o",
        Some(&other),
        "the words quorum",
        "of the other project",
    );
    let mut held = Gateway::bound_in(&build, &[], "ws-m", Some(&bound));
    let mut returned = Gateway::bound_in(&build, &RELEASED, "ws-m", Some(&bound));
    let (key, revision) = returned.found("quorum");
    let mut both = |held_reads: &str, returned_reads: &str| {
        assert_eq!(rationale(&mut held, &key, revision), held_reads);
        assert_eq!(rationale(&mut returned, &key, revision), returned_reads);
    };
    let unavailable = "outcome \"unavailable\"";
    both("of the bound project", "of the bound project");

    std::fs::rename(&bound, &aside).expect("the directory moves away");
    both("of the bound project", unavailable);

    std::fs::create_dir_all(bound.join(".git")).expect("a fresh directory at the path");
    both("of the bound project", "of the bound project");
    std::fs::remove_dir_all(&bound).expect("the fresh directory goes");

    std::os::unix::fs::symlink(&other, &bound).expect("a link to the other project");
    both(unavailable, unavailable);
    std::fs::remove_file(&bound).expect("the link goes");

    std::fs::rename(&aside, &bound).expect("the directory moves back");
    both("of the bound project", "of the bound project");
    assert_eq!((held.finish(), returned.finish()), (0, 0));
}
