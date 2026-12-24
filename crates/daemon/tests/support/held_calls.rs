//! A daemon under a data root of the test's own, and its system calls on one path held, as a disk or a mount that
//! stopped answering holds them.

use std::io::{BufRead as _, BufReader};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest a data root may be for the setup socket under it to have an address.
const DATA_ROOT_BYTES: usize = 84;

/// A data root, a development payload and the commands of this crate's binary over them; no daemon runs at first.
pub struct Scene {
    pub scratch: tempfile::TempDir,
}

impl Scene {
    pub fn new() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let scene = Self { scratch };
        let root = scene.data_root();
        assert!(
            root.as_os_str().len() <= DATA_ROOT_BYTES,
            "the data root {} is longer than {DATA_ROOT_BYTES} bytes; set TMPDIR to a shorter directory",
            root.display()
        );
        scene
    }

    pub fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(BIN);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", self.data_root())
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1");
        command
    }

    /// Runs a lifecycle command and returns its record, or `null` where it printed none.
    pub fn lifecycle(&self, args: &[&str]) -> Value {
        let output = (self.command(args).stdin(Stdio::null()).output()).expect("the command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    pub fn start(&self) -> Value {
        let payload = self.scratch.path().join("payload");
        self.lifecycle(&["start", "--payload-dir", payload.to_str().expect("UTF-8")])
    }

    pub fn daemon_pid(&self) -> Option<u32> {
        let path = self.data_root().join("eidnara/run/host-lifecycle.json");
        let record: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        u32::try_from(record["pid"].as_u64()?).ok()
    }
}

impl Drop for Scene {
    /// Leaves no daemon behind, also behind a failed assertion: `stop` where the daemon answers, and a kill of the
    /// process the lifecycle record named where it still runs this crate's binary.
    fn drop(&mut self) {
        let pid = self.daemon_pid();
        let _ = self.lifecycle(&["stop"]);
        if let Some(pid) = pid {
            kill(pid);
        }
    }
}

/// Kills `pid` where that process runs this crate's binary.
pub fn kill(pid: u32) {
    if runs_the_binary(pid) {
        let _ = Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .status();
    }
}

/// Whether `pid` is a process of this crate's binary, so that a signal reaches no process that took the id of one
/// that ended.
pub fn runs_the_binary(pid: u32) -> bool {
    let ours = std::fs::canonicalize(BIN).ok();
    ours.is_some() && std::fs::read_link(format!("/proc/{pid}/exe")).ok() == ours
}

/// `strace` attached to every thread of the daemon. Where it has a delay, it holds each call of `calls` that names
/// one path, or a descriptor of it, stopped at the call's entry for that long; with none, it traces the same calls
/// and holds none. Dropping it detaches it, which lets a held call go on.
pub struct Held {
    strace: Child,
}

impl Held {
    pub fn attach(pid: u32, calls: &str, path: &Path, delay: Option<Duration>) -> Self {
        let mut command = Command::new("strace");
        command
            .args(["-f", "-o", "/dev/null", "-p", &pid.to_string(), "-e"])
            .arg(format!("trace={calls}"))
            .arg("-P")
            .arg(path);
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
        std::thread::spawn(move || {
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
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.strace.kill();
        let _ = self.strace.wait();
    }
}
