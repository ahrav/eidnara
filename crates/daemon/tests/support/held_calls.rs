//! A daemon under a data root of the test's own, and its system calls on one path held, as a disk or a mount that
//! stopped answering holds them.

use std::io::{BufRead as _, BufReader};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, poll};
use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// A data root, a development payload and the commands of this crate's binary over them; no daemon runs at first.
pub struct Scene {
    pub scratch: tempfile::TempDir,
    /// Seat h324: the directory of the user's configuration that each command of the scene is given, where it has one.
    config_home: Option<PathBuf>,
}

impl Scene {
    pub fn new() -> Self {
        let scratch = super::gateway_process::private_dir();
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        // The pinned build refuses a data root that its group may write, as some umasks leave one.
        let mut data = std::fs::DirBuilder::new();
        let made = data.mode(0o700).create(scratch.path().join("data"));
        made.expect("the data root");
        let scene = Self {
            scratch,
            config_home: None,
        };
        host_runtime::data_dir_path(Some(&scene.data_root()))
            .unwrap_or_else(|error| panic!("{error}; set TMPDIR to a shorter directory"));
        scene
    }

    /// Seat h324: the same scene, whose commands, the daemon's start among them, get `home` as `XDG_CONFIG_HOME`.
    pub fn with_config_home(mut self, home: &Path) -> Self {
        self.config_home = Some(home.to_path_buf());
        self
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
        if let Some(home) = &self.config_home {
            command.env("XDG_CONFIG_HOME", home);
        }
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

    /// Opening the pidfd before reading `/proc/{pid}/fd/2` and checking liveness afterward ensures the stderr path
    /// belongs to the process identified by the returned pidfd.
    pub fn daemon(&self) -> Option<Daemon> {
        let root = self.data_root();
        let record = std::fs::read(root.join("eidnara/run/host-lifecycle.json")).ok()?;
        let record: Value = serde_json::from_slice(&record).ok()?;
        let pid = i32::try_from(record["pid"].as_u64()?).ok()?;
        let process = pidfd_open(Pid::from_raw(pid)?, PidfdFlags::empty()).ok()?;
        let output = std::fs::read_link(format!("/proc/{pid}/fd/2")).ok()?;
        let daemon = Daemon { pid, process };
        let ours = output == root.join(".eidnara-coordination/eidnara.log") && daemon.runs();
        ours.then_some(daemon)
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        let daemon = self.daemon();
        // A stop that does not even start withholds no kill.
        let _ = self.command(&["stop"]).stdin(Stdio::null()).output();
        if let Some(daemon) = daemon {
            let _ = daemon.kill();
        }
    }
}

pub struct Daemon {
    pub pid: i32,
    process: OwnedFd,
}

impl Daemon {
    pub fn ends_within(&self, wait: Duration) -> bool {
        let wait = wait.try_into().expect("a wait that poll takes");
        let mut end = [PollFd::new(&self.process, PollFlags::IN)];
        rustix::io::retry_on_intr(|| poll(&mut end, Some(&wait))).expect("poll") > 0
    }

    pub fn runs(&self) -> bool {
        !self.ends_within(Duration::ZERO)
    }

    pub fn kill(&self) -> rustix::io::Result<()> {
        pidfd_send_signal(&self.process, Signal::KILL)
    }
}

pub fn records_a_call(trace: &str, calls: &str) -> bool {
    let mut calls = calls.split(',');
    calls.any(|call| trace.contains(&format!("{call}(")))
}

/// `strace` attached to every thread of the daemon. Where it has a delay, it holds each call of `calls` that names
/// one path, or a descriptor of it, stopped at the call's entry for that long; with none, it traces the same calls
/// and holds none. Dropping it detaches it, which lets a held call go on.
pub struct Held {
    strace: Child,
    calls: String,
    trace: tempfile::NamedTempFile,
}

impl Held {
    pub fn attach(daemon: &Daemon, calls: &str, path: &Path, delay: Option<Duration>) -> Self {
        let pid = daemon.pid;
        let trace = tempfile::NamedTempFile::new().expect("a file for the trace");
        let mut command = Command::new("strace");
        command
            .args(["-f", "-p", &pid.to_string(), "-o"])
            .arg(trace.path())
            .arg("-e")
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
        let held = Self {
            strace,
            calls: calls.to_owned(),
            trace,
        };
        let mut notes = Vec::new();
        loop {
            match heard.recv_timeout(Duration::from_secs(10)) {
                // strace says so once it holds every thread of the process.
                Ok(line) if line.contains("attached") => {
                    assert!(daemon.runs(), "the daemon {pid} ended ahead of the trace");
                    return held;
                }
                Ok(line) => notes.push(line),
                Err(_) => panic!(
                    "strace did not attach to the daemon {pid}; this probe needs leave to trace a process of \
                     the same user that is no child of the tracer (kernel.yama.ptrace_scope 0): {notes:?}"
                ),
            }
        }
    }

    /// `reached` confirms that a matching syscall entered the trace; the entry remains visible after the syscall returns.
    pub fn reached(&self, within: Duration) {
        let began = Instant::now();
        loop {
            let trace = std::fs::read_to_string(self.trace.path()).expect("the trace");
            if records_a_call(&trace, &self.calls) {
                return;
            }
            assert!(
                began.elapsed() < within,
                "the daemon made no {} on the traced path within {within:?}, so this probe holds nothing: {trace}",
                self.calls
            );
            std::thread::sleep(Duration::from_millis(20));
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
