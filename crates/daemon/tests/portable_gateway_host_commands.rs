//! The shipped host's own commands while portable gateways hold its connections.
//!
//! The host holds five live connections for all of its clients, a gateway holds one for its binding's life, and
//! `stop`, `restart` and the `start` by which an integration joins a running host each need one more. Both tests
//! fail: with five gateways bound each command answers `authentication_failed` with the remediation
//! `inspect_daemon_process`, and the host keeps running. With four gateways bound the same commands pass.
//!
//! The host is `eidnara-host`, a debug build started in dev mode on a data root of its own, as
//! `lifecycle_cli.rs` starts it.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use portable_contract::{BindAnswer, BindBody, BindRequest};
use portable_gateway::{Gateway, GatewayConfig};
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// What a lifecycle command answered: whether it succeeded, the host's state and the reason.
type Answered = (bool, String, String);

/// Runs one lifecycle command on the data root `data` and answers what it answered.
fn run(data: &Path, args: &[&str]) -> Answered {
    let output = Command::new(BIN)
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("eidnara-host runs");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "`{}` answered no JSON line ({error}): {}",
            args[0],
            String::from_utf8_lossy(&output.stderr)
        )
    });
    let word = |field: &str| answer[field].as_str().unwrap_or("none").to_owned();
    (
        answer["ok"].as_bool().unwrap_or(false),
        word("state"),
        word("reason"),
    )
}

/// A host started on a data root of its own. It is stopped when the test ends, by its own stop, and by a signal
/// where that stop is refused.
struct Host {
    scratch: tempfile::TempDir,
    data: PathBuf,
    payload: PathBuf,
}

impl Host {
    fn start() -> Self {
        if !cfg!(debug_assertions) {
            panic!("the dev payload starts only in a debug build");
        }
        let scratch = tempfile::tempdir().expect("scratch directory");
        let data = scratch.path().join("data");
        let payload = scratch.path().join("payload");
        std::fs::create_dir_all(payload.join("bin")).expect("payload directory");
        std::fs::write(payload.join("bin/tool"), b"#dev-binary-bytes").expect("payload tool");
        std::fs::set_permissions(
            payload.join("bin/tool"),
            std::fs::Permissions::from_mode(0o700),
        )
        .expect("payload tool mode");
        std::fs::write(payload.join("notices.txt"), b"dev notices").expect("payload notices");
        std::fs::create_dir(scratch.path().join("home")).expect("home directory");
        let host = Self {
            scratch,
            data,
            payload,
        };
        assert_eq!(
            host.command(&["start", "--payload-dir"]),
            (true, "running".to_owned(), "started".to_owned())
        );
        host
    }

    /// Runs a lifecycle command; a last argument `--payload-dir` is followed by the payload's path.
    fn command(&self, args: &[&str]) -> Answered {
        let mut args = args.to_vec();
        if args.last() == Some(&"--payload-dir") {
            args.push(self.payload.to_str().expect("payload path"));
        }
        run(&self.data, &args)
    }

    fn connection_file(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(&self.data))
            .expect("runtime directory")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    fn pid(&self) -> Option<u64> {
        let record = self.connection_file().with_file_name("host-lifecycle.json");
        let record: Value = serde_json::from_str(&std::fs::read_to_string(record).ok()?).ok()?;
        record["pid"].as_u64()
    }

    /// Five gateways bound on this host, each to a workspace of its own.
    async fn five_gateways(&self) -> Vec<Gateway> {
        // The host releases the connection of its own `start` a moment after that command ends.
        tokio::time::sleep(Duration::from_millis(500)).await;
        let config = GatewayConfig::new(self.connection_file())
            .with_home(Some(self.scratch.path().join("home")))
            .with_reserved_probe(self.scratch.path().join("no-reserved-path"));
        let mut gateways = Vec::new();
        for index in 0..5 {
            let mut gateway = Gateway::new(config.clone());
            let answer = gateway.bind(&bind_request(&format!("ws-{index}"))).await;
            assert!(bound(&answer), "gateway {index} is bound: {answer:?}");
            gateways.push(gateway);
        }
        gateways
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let pid = self.pid();
        for _ in 0..5 {
            let (_, state, _) = run(&self.data, &["stop"]);
            if state == "stopped" {
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        if let Some(pid) = pid {
            let _ = Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .status();
        }
    }
}

fn bind_request(workspace: &str) -> BindRequest {
    BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![1],
        workspace: workspace.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

fn bound(answer: &BindAnswer) -> bool {
    matches!(answer.body, BindBody::Bound { .. })
}

/// Closes the gateways and waits until the host has released their connections.
async fn closed(gateways: Vec<Gateway>) {
    for gateway in gateways {
        gateway.close().await;
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
}

/// An operator stops the host by its own command, whatever its clients hold: `stop` ends a host whose five
/// connections are all held by bound gateways.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_ends_the_host_while_five_gateways_are_bound() {
    let host = Host::start();
    let gateways = host.five_gateways().await;
    let stopped = host.command(&["stop"]);
    closed(gateways).await;
    assert_eq!(
        stopped,
        (true, "stopped".to_owned(), "stopped".to_owned()),
        "`stop` with five gateways bound"
    );
}

/// An integration joins a running host by `start`, which answers `already_running`: the five gateways of a host
/// do not keep an integration's session from the daemon they share.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_joins_the_host_while_five_gateways_are_bound() {
    let host = Host::start();
    let gateways = host.five_gateways().await;
    let joined = host.command(&["start", "--payload-dir"]);
    closed(gateways).await;
    assert_eq!(
        joined,
        (true, "running".to_owned(), "already_running".to_owned()),
        "`start` with five gateways bound"
    );
}
