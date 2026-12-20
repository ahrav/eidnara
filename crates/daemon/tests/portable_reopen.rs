//! Prototype of the outside seat h20: a bound gateway that returns its daemon connection between requests
//! (`gateway --release-idle-ms 0`) and opens its route again for the next Find or Read. The tests start this
//! crate's own `eidnara-host` with a development payload as child processes, as `portable_build.rs` does, and
//! show what the lead asked of the idea: a route opened again reaches its own workspace alone; a gateway whose
//! daemon was restarted, or behind whose connection file another daemon stands, answers `unavailable` and ends,
//! and never answers from the other daemon's store; and a request that finds every connection of the daemon
//! taken answers `unavailable` within the gateway's wait and leaves the gateway serving.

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
        let memory = json!({"category": "FACT", "summary": summary, "rationale": rationale,
            "source_kind": "assistant", "lineage": "eidnara_memory"});
        let statement = json!({"workspace": workspace, "write": {"put": {"name": "n", "memory": memory}}});
        let deadline = Instant::now() + WAIT;
        loop {
            let output = (self.command(&["gateway", "--seed", &statement.to_string()]).output())
                .expect("the seeding mode runs");
            if output.status.success() {
                return;
            }
            let said = String::from_utf8_lossy(&output.stderr).into_owned();
            assert!(said.contains("daemon_unreachable"), "{said}");
            assert!(Instant::now() < deadline, "the seeding mode never wrote: {said}");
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
        let bind = json!({"bind": {"request_id": "b-1", "versions": [1], "workspace": workspace,
            "principal": "p-1", "host_session": "s-1", "sources": ["memory"],
            "operations": ["find", "read"]}});
        let answer = gateway.exchange(&bind).expect("Bind is answered");
        let handle = answer["handle"].as_str();
        gateway.handle = handle.unwrap_or_else(|| panic!("{answer}")).to_owned();
        gateway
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
