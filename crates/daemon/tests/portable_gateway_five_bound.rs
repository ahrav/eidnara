//! An outside seat's probe (h121, attack, faults): the host command at a daemon whose five connections hold bound
//! gateways. Every party is a child process of this crate's own `eidnara-host` under a data root of the test's own.
//!
//! A gateway holds one of the daemon's five connections from its Bind to its end, and it ends when its host closes
//! its input. A host that is stuck, stopped by a signal or blocked on a pipe of its own, closes nothing, so its
//! gateways stand for as long as it is stuck. Five bound gateways, of one host or of several, leave the daemon no
//! connection to give. The contract tells a host that stops its daemon by command to keep one connection free; this
//! file holds what `start`, `stop` and `restart` answer where none is free.
//!
//! What the tests hold. With four gateways bound, `start` answers a running daemon and `stop` stops it: the control.
//! With five bound, a sixth gateway's Bind answers `daemon_busy`, which names the cause, and `start`, `stop` and
//! `restart` name no failed authentication. At the commit that added this file the second test failed: each of the
//! three commands answered the state `running`, the reason `authentication_failed` and the remediation
//! `inspect_daemon_process` with a failed `lifecycle.publication` check, at a daemon whose publication is whole and
//! whose key no client got wrong; `connect_by` in `src/bin/eidnara-host.rs` reads every failed connect but a
//! handshake with no answer as a failed authentication, the internal client's `setup_failed` of a daemon with no
//! connection to give among them, which the gateway's Bind reads as `daemon_busy`.
//!
//! ```text
//! cargo test --locked -p daemon --test portable_gateway_five_bound
//! ```
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone. Found
//! by the outside seat `outside-attack-faults` (h121) of the portable memory interface campaign; its commands and
//! figures stand in its finding `OUTSIDE-attack-stop-names-a-failed-authentication-at-five-bound-gateways`.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

mod support;

use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, PidfdFlags, Signal, pidfd_open, pidfd_send_signal};
use serde_json::Value;
use support::gateway_process::{GatewayProcess, bind, handle_of};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const WORKSPACE: &str = "ws-h121";

/// A data root with a started daemon, a development payload, and the gateways bound to that daemon.
struct Build {
    scratch: tempfile::TempDir,
    /// The data root, resolved once, so that the end of a failed test resolves nothing.
    root: PathBuf,
    gateways: Vec<GatewayProcess>,
}

impl Build {
    fn started() -> Self {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("the payload's bin directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("the payload's tool");
        let mode = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(payload.join("bin/tool"), mode).expect("the tool's mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("the payload's notices");
        std::fs::create_dir(scratch.path().join("data")).expect("the data root");
        let root =
            std::fs::canonicalize(scratch.path().join("data")).expect("the data root resolves");
        let build = Self {
            scratch,
            root,
            gateways: Vec::new(),
        };
        let started = build.host("start");
        assert_eq!(started["state"], "running", "the first start: {started}");
        build
    }

    /// The answer of the host command `name` under the data root. `start` and `restart` name the payload.
    fn host(&self, name: &str) -> Value {
        let payload = self.scratch.path().join("payload");
        let mut command = Command::new(BIN);
        command.arg(name);
        if name != "stop" {
            command.arg("--payload-dir").arg(payload);
        }
        let output = command
            .env_clear()
            .env("XDG_DATA_HOME", &self.root)
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .stdin(Stdio::null())
            .output()
            .expect("the host command runs");
        serde_json::from_slice(&output.stdout).unwrap_or(Value::Null)
    }

    /// Binds `count` more gateways, each of which then holds one connection.
    fn bind_gateways(&mut self, count: usize) {
        for _ in 0..count {
            let mut gateway = GatewayProcess::start(&self.root, &[]);
            let request_id = format!("b-{}", self.gateways.len());
            handle_of(
                &gateway.exchange(&bind(&request_id, WORKSPACE)),
                &request_id,
            );
            self.gateways.push(gateway);
        }
    }
}

impl Build {
    /// Kills the daemon that the lifecycle record names, where it runs this crate's binary and holds a file of this
    /// data root open. The process is held by a descriptor ahead of that check, so the signal reaches the process
    /// checked, and no daemon of another test.
    fn kill_recorded_daemon(&self) {
        let pid = std::fs::read(self.root.join("eidnara/run/host-lifecycle.json"))
            .ok()
            .and_then(|record| serde_json::from_slice::<Value>(&record).ok())
            .and_then(|record| i32::try_from(record["pid"].as_u64()?).ok())
            .and_then(Pid::from_raw);
        let Some(pid) = pid else { return };
        let Ok(daemon) = pidfd_open(pid, PidfdFlags::empty()) else {
            return;
        };
        let process = PathBuf::from(format!("/proc/{}", pid.as_raw_nonzero()));
        let ours = std::fs::canonicalize(BIN).ok();
        let runs_ours = std::fs::read_link(process.join("exe")).ok() == ours && ours.is_some();
        let under_root = std::fs::read_dir(process.join("fd")).is_ok_and(|files| {
            (files.flatten())
                .filter_map(|file| std::fs::read_link(file.path()).ok())
                .any(|path| path.starts_with(&self.root))
        });
        if runs_ours && under_root {
            let _ = pidfd_send_signal(&daemon, Signal::KILL);
        }
    }
}

impl Drop for Build {
    /// Leaves no daemon behind a failed assertion. The gateways end first, which frees their connections; the
    /// daemon is then stopped by command, for as long as ten seconds, and one that no command stopped is killed.
    fn drop(&mut self) {
        self.gateways.clear();
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(10) {
            if self.host("stop")["state"] == "stopped" {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        self.kill_recorded_daemon();
    }
}

/// The words of a command's answer, with the status of its publication check.
fn said(answer: &Value) -> String {
    let publication = (answer["checks"].as_array())
        .and_then(|checks| (checks.iter()).find(|check| check["id"] == "lifecycle.publication"))
        .map_or(Value::Null, |check| check["status"].clone());
    format!(
        "state {}, reason {}, remediation {}, publication check {publication}",
        answer["state"], answer["reason"], answer["remediation"]
    )
}

/// The control: one connection is free, so each command reaches the daemon.
#[test]
fn with_four_gateways_bound_start_answers_the_running_daemon_and_stop_stops_it() {
    let mut build = Build::started();
    build.bind_gateways(4);
    let started = build.host("start");
    assert_eq!(started["state"], "running", "`start`: {}", said(&started));
    assert_eq!(started["ok"], true, "`start`: {}", said(&started));
    let stopped = build.host("stop");
    assert_eq!(stopped["state"], "stopped", "`stop`: {}", said(&stopped));
}

/// No connection is free. The gateway's Bind names that; the host command names a failed authentication.
#[test]
fn with_five_gateways_bound_start_stop_and_restart_name_no_failed_authentication() {
    let mut build = Build::started();
    build.bind_gateways(5);
    let mut sixth = GatewayProcess::start(&build.root, &[]);
    let refused = sixth.exchange(&bind("b-sixth", WORKSPACE));
    assert_eq!(
        refused["refusal"], "daemon_busy",
        "the sixth Bind: {refused}"
    );
    drop(sixth);
    let answers = ["start", "stop", "restart"].map(|name| (name, build.host(name)));
    let told = (answers.iter())
        .map(|(name, answer)| format!("`{name}`: {}", said(answer)))
        .collect::<Vec<_>>()
        .join("; ");
    for (name, answer) in &answers {
        assert_ne!(
            answer["reason"], "authentication_failed",
            "`{name}` names a failed authentication at a daemon with no connection to give; {told}"
        );
    }
}
