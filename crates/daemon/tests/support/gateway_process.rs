//! An `eidnara-host gateway` process under a data root, driven by lines on its standard input, and the request
//! lines the gateway tests send it.

use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process};
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest a test waits for one answer or for an exit.
pub const WAIT: Duration = Duration::from_secs(60);

/// `stderr_text` quotes at most the final 16 KiB of standard error.
const STDERR_TAIL: u64 = 16 * 1024;

/// The most standard error `finish` returns whole; the gateway writes one line for each request, so a log past this
/// bound is a fault of the process and fails the test with its tail alone.
const STDERR_CAP: u64 = 1024 * 1024;

/// One `eidnara-host gateway` process; its standard error is kept in a file for the test to read.
pub struct GatewayProcess {
    child: Child,
    input: Option<ChildStdin>,
    answers: mpsc::Receiver<std::io::Result<String>>,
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
                let failed = line.is_err();
                if sender.send(line).is_err() || failed {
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

    /// Sends the process `signal`. It panics unless the process is seen to run, since the id of one that ended may by
    /// now name another.
    pub fn signal(&mut self, signal: Signal) {
        assert!(
            matches!(self.child.try_wait(), Ok(None)),
            "the process ended ahead of the signal"
        );
        kill_process(Pid::from_child(&self.child), signal).expect("the process takes the signal");
    }

    /// The process id, for reading the process's rows under `/proc`.
    pub fn pid(&self) -> u32 {
        self.child.id()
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

    /// `answer` parses the next line as JSON. On timeout, channel closure, or a read error, `answer` panics with the
    /// standard-error tail.
    pub fn answer(&self) -> Value {
        let line = match self.answers.recv_timeout(WAIT) {
            Ok(Ok(line)) => line,
            Ok(Err(error)) => panic!(
                "standard output was not read ({error}); standard error: {}",
                self.stderr_text()
            ),
            Err(_) => panic!(
                "no answer line arrived; standard error: {}",
                self.stderr_text()
            ),
        };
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

    /// Closes the input, waits for the exit, and returns the exit code, the answer lines no call took, and the whole
    /// of standard error read strictly as UTF-8, which the callers' log checks need. It panics, quoting only the
    /// bounded tail of standard error, where the process ended by a signal, standard output failed to read, or
    /// standard error passed [`STDERR_CAP`] or is not UTF-8.
    pub fn finish(mut self) -> (i32, Vec<String>, String) {
        drop(self.input.take());
        let status = self.wait_for_exit("the process never exited");
        let Some(code) = status.code() else {
            panic!(
                "the process ended by {status}; standard error: {}",
                self.stderr_text()
            )
        };
        let left: Vec<String> = self
            .answers
            .iter()
            .map(|line| {
                line.unwrap_or_else(|error| {
                    panic!(
                        "standard output was not read ({error}); standard error: {}",
                        self.stderr_text()
                    )
                })
            })
            .collect();
        // One handle and a read limit of the bound plus one byte: the overflow is judged from the bytes read, so a
        // log that grows behind a check of its length is never read whole.
        let mut bytes = Vec::new();
        std::fs::File::open(self.stderr.path())
            .and_then(|log| log.take(STDERR_CAP + 1).read_to_end(&mut bytes))
            .expect("standard error reads");
        assert!(
            bytes.len() as u64 <= STDERR_CAP,
            "standard error passed {STDERR_CAP} bytes; its tail: {}",
            self.stderr_text()
        );
        let stderr = String::from_utf8(bytes).unwrap_or_else(|_| {
            panic!(
                "standard error is not UTF-8; its tail: {}",
                self.stderr_text()
            )
        });
        (code, left, stderr)
    }

    fn stderr_text(&self) -> String {
        let mut tail = Vec::new();
        if let Ok(mut file) = std::fs::File::open(self.stderr.path()) {
            let length = file.metadata().map_or(0, |metadata| metadata.len());
            if file
                .seek(SeekFrom::Start(length.saturating_sub(STDERR_TAIL)))
                .is_ok()
            {
                let _ = file.take(STDERR_TAIL).read_to_end(&mut tail);
            }
        }
        String::from_utf8_lossy(&tail).into_owned()
    }
}

/// Whether `Drop` signals the child, from its read of the child's status. A child that has exited, or that the
/// process no longer has (`ECHILD`: its status was taken elsewhere), gets no signal: its process id may by now name
/// another process. A child that still runs, or whose status could not be read for another reason, is killed.
pub fn signals_child(status: &std::io::Result<Option<ExitStatus>>) -> bool {
    match status {
        Ok(exited) => exited.is_none(),
        Err(error) => error.raw_os_error() != Some(libc::ECHILD),
    }
}

impl Drop for GatewayProcess {
    fn drop(&mut self) {
        drop(self.input.take());
        // The status is read first, so that a process id whose child was already reaped is sent no signal.
        if signals_child(&self.child.try_wait()) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// The row of a process's status with the kernel's flag for transparent huge pages, which a serving gateway sets for
/// itself and which passes from a process to each program it starts. A kernel ahead of 5.0 has no such row.
#[cfg(target_os = "linux")]
pub fn huge_page_flag(process: &str) -> Option<String> {
    let status = std::fs::read_to_string(format!("/proc/{process}/status"));
    let status = status.expect("the process's status");
    let row = status.lines().find(|row| row.starts_with("THP_enabled:"));
    row.map(str::to_owned)
}

/// Says where a comparison of a child's huge-page flag with the test's own shows nothing: where the test's own flag
/// is off or the kernel gives no row, each child reads as the test does whatever its program did. It fails there
/// where `CI` is set, so that no hosted run passes on an idle comparison.
#[cfg(target_os = "linux")]
pub fn require_own_huge_page_flag() {
    let own = huge_page_flag("self");
    if own.as_deref() != Some("THP_enabled:\t1") {
        let unexercised = format!(
            "this test's own huge-page flag reads {own:?}, so a comparison with it shows nothing"
        );
        assert!(std::env::var_os("CI").is_none(), "{unexercised}");
        eprintln!("{unexercised}");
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

/// The handle of a bound answer to the request `request_id`; an answer that carries a refusal is refused, whatever
/// else it holds.
pub fn handle_of(answer: &Value, request_id: &str) -> String {
    assert_eq!(answer["request_id"], request_id, "{answer}");
    assert!(
        answer.get("refusal").is_none(),
        "Bind was refused: {answer}"
    );
    answer["handle"]
        .as_str()
        .unwrap_or_else(|| panic!("Bind was refused: {answer}"))
        .to_owned()
}
