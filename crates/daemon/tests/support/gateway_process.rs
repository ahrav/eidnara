//! An `eidnara-host gateway` process under a data root, driven by lines on its standard input, and the request
//! lines the gateway tests send it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest a test waits for one answer or for an exit.
pub const WAIT: Duration = Duration::from_secs(60);

/// One `eidnara-host gateway` process; its standard error is kept in a file for the test to read.
pub struct GatewayProcess {
    child: Child,
    input: Option<ChildStdin>,
    answers: mpsc::Receiver<String>,
    stderr: tempfile::NamedTempFile,
}

impl GatewayProcess {
    /// `eidnara-host gateway` with `args` under `data_root`, in an environment that holds nothing else.
    pub fn start(data_root: &Path, args: &[&str]) -> Self {
        Self::spawn(gateway_command(data_root, args))
    }

    /// Spawns `command`, a gateway command that the caller may have given more environment.
    pub fn spawn(mut command: Command) -> Self {
        let stderr = tempfile::NamedTempFile::new().expect("a file for standard error");
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(stderr.reopen().expect("standard error's file"))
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
        Self {
            child,
            input,
            answers,
            stderr,
        }
    }

    pub fn send(&mut self, line: &[u8]) {
        let input = self.input.as_mut().expect("the input is open");
        let written = input
            .write_all(line)
            .and_then(|()| input.write_all(b"\n"))
            .and_then(|()| input.flush());
        if let Err(error) = written {
            panic!(
                "a request line was not written ({error}); standard error: {}",
                self.stderr_text()
            );
        }
    }

    /// The next answer line; a missing one panics with what standard error holds.
    pub fn answer(&self) -> Value {
        let line = self.answers.recv_timeout(WAIT).unwrap_or_else(|_| {
            panic!(
                "no answer line arrived; standard error: {}",
                self.stderr_text()
            )
        });
        serde_json::from_str(&line).expect("an answer line is JSON")
    }

    pub fn exchange(&mut self, request: &Value) -> Value {
        self.send(request.to_string().as_bytes());
        self.answer()
    }

    /// Waits up to [`WAIT`] for the exit, the input still as it is; past the bound it panics with `why`.
    pub fn wait_for_exit(&mut self, why: &str) -> ExitStatus {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.child.try_wait().expect("the process's status") {
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "{why}; standard error: {}",
                self.stderr_text()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// Closes the input and waits for the exit: the status, the answer lines no call took, and standard error.
    pub fn finish(mut self) -> (i32, Vec<String>, String) {
        drop(self.input.take());
        let status = self.wait_for_exit("the process never exited");
        let left: Vec<String> = self.answers.iter().collect();
        let stderr = self.stderr_text();
        let code = status
            .code()
            .unwrap_or_else(|| panic!("the process ended by {status}; standard error: {stderr}"));
        (code, left, stderr)
    }

    fn stderr_text(&self) -> String {
        String::from_utf8_lossy(&std::fs::read(self.stderr.path()).unwrap_or_default()).into_owned()
    }
}

/// `eidnara-host gateway` with `args` under `data_root`, in an environment that holds nothing else.
pub fn gateway_command(data_root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(BIN);
    command
        .arg("gateway")
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data_root);
    command
}

/// A put of `summary` under `name` in `workspace`, as the memory tool writes one.
pub fn put(workspace: &str, name: &str, summary: &str) -> String {
    json!({"workspace": workspace, "write": {"put": {"name": name, "memory": text(summary)}}})
        .to_string()
}

pub fn text(summary: &str) -> Value {
    json!({"category": "FACT", "summary": summary, "rationale": "", "source_kind": "assistant",
        "lineage": "eidnara_memory"})
}

pub fn bind(request_id: &str, workspace: &str) -> Value {
    json!({"bind": {"request_id": request_id, "versions": [1], "workspace": workspace, "principal": "p-1",
        "host_session": "s-1", "sources": ["memory"], "operations": ["find", "read"]}})
}

pub fn find(request_id: &str, handle: &str, query: &str) -> Value {
    json!({"find": {"request_id": request_id, "handle": handle, "query": query, "sources": ["memory"],
        "limit": 8, "deadline_ms": 5000}})
}

pub fn read(request_id: &str, handle: &str, key: &str, revision: u64) -> Value {
    json!({"read": {"request_id": request_id, "handle": handle, "source": "memory", "key": key,
        "revision": revision, "deadline_ms": 5000}})
}

/// The handle of a bound answer to the request `request_id`.
pub fn handle_of(answer: &Value, request_id: &str) -> String {
    assert_eq!(answer["request_id"], request_id, "{answer}");
    answer["handle"]
        .as_str()
        .unwrap_or_else(|| panic!("Bind was refused: {answer}"))
        .to_owned()
}
