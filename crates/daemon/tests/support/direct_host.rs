//! Direct-host process fixtures and protocol helpers for integration tests.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};

#[path = "cargo_build.rs"]
pub mod cargo_build;
use cargo_build::without_the_tests_package;

pub const BUDGET: Duration = Duration::from_secs(20);
pub const CONTROL_FILE: &str = "direct-host-control.sock";
pub const REDACTION_SENTINEL: &str = "u5-redaction-sentinel-DO-NOT-LOG";

static BUILD_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("daemon is under workspace/crates")
        .to_path_buf()
}

/// `EIDNARA_DIRECT_HOST_FIXTURE_BIN` names a prebuilt fixture, such as a release build for a
/// measurement campaign; otherwise the debug example is built, once a process.
pub fn fixture_binary() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    let build = || example_binary("direct_host_fixture", "direct-host-fixture");
    let named = std::env::var_os("EIDNARA_DIRECT_HOST_FIXTURE_BIN").map(PathBuf::from);
    named.unwrap_or_else(|| BUILT.get_or_init(build).clone())
}

/// Builds one of the daemon's examples under `features` and returns its
/// binary. Builds within one test process are serialized here; across
/// processes cargo's own directory lock serializes them.
pub fn example_binary(example: &str, features: &str) -> PathBuf {
    let _guard = BUILD_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let workspace = workspace_root();
    let output = without_the_tests_package(Command::new("cargo"))
        .args([
            "build",
            "-p",
            "daemon",
            "--example",
            example,
            "--features",
            features,
            "--locked",
        ])
        .current_dir(&workspace)
        .output()
        .expect("cargo builds the example");
    assert!(
        output.status.success(),
        "{example} build failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace.join("target"));
    let binary = target.join("debug/examples").join(example);
    assert!(binary.is_file(), "missing example at {}", binary.display());
    binary
}

/// How the fixture's model backend is served: its own controlled backend, that
/// backend recorded into a cassette written at shutdown, or a cassette replayed
/// strictly with the controlled backend never consulted.
#[derive(Debug, Clone)]
pub enum Backend {
    Record { file: PathBuf, namespace: String },
    Replay { file: PathBuf, namespace: String },
}

/// One fixture launch: the state root it serves, how its model backend is
/// served, and the environment the daemon inside reads its user config tier
/// from.
#[derive(Debug)]
pub struct Launch {
    root: PathBuf,
    backend: Option<Backend>,
    env: Vec<(String, String)>,
    stderr: Stdio,
    descriptors: Option<u64>,
}

impl Launch {
    pub fn at(root: PathBuf) -> Self {
        Self {
            root,
            backend: None,
            env: Vec::new(),
            stderr: Stdio::piped(),
            descriptors: None,
        }
    }

    pub fn backend(mut self, backend: Backend) -> Self {
        self.backend = Some(backend);
        self
    }

    /// The daemon reads the user tier under `XDG_CONFIG_HOME`; this points that at `config_home`. Without it the
    /// fixture has no user tier, whatever the invoking user's configuration sets.
    pub fn config_home(mut self, config_home: &Path) -> Self {
        self.env.push((
            "XDG_CONFIG_HOME".to_string(),
            config_home.display().to_string(),
        ));
        self
    }

    /// One more variable in the fixture's environment.
    pub fn env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_string(), value.to_string()));
        self
    }

    /// Gives the fixture `stderr` as its standard error in place of the captured pipe.
    pub fn stderr(mut self, stderr: Stdio) -> Self {
        self.stderr = stderr;
        self
    }

    /// Starts the fixture under the soft limit `descriptors` on open files in place of the test's own.
    pub fn descriptor_limit(mut self, descriptors: u64) -> Self {
        self.descriptors = Some(descriptors);
        self
    }

    pub fn start(self) -> FixtureProcess {
        let args: Vec<String> = match &self.backend {
            None => Vec::new(),
            Some(Backend::Record { file, namespace }) => vec![
                "--cassette-record".to_string(),
                file.display().to_string(),
                "--cassette-namespace".to_string(),
                namespace.clone(),
            ],
            Some(Backend::Replay { file, namespace }) => vec![
                "--cassette-replay".to_string(),
                file.display().to_string(),
                "--cassette-namespace".to_string(),
                namespace.clone(),
            ],
        };
        let env: Vec<(&str, &str)> = self
            .env
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
            .collect();
        FixtureProcess::start_at_inner_env(
            self.root,
            None,
            self.descriptors,
            &args,
            &env,
            self.stderr,
        )
    }
}

/// A command that runs `program` under the soft limit `descriptors` on open files, set by a shell ahead of it. The
/// shell becomes the program, so the command's process is the program's.
pub fn under_descriptor_limit(descriptors: u64, program: &Path) -> Command {
    under_descriptor_limits(descriptors, None, program)
}

/// [`under_descriptor_limit`] under the soft limit `soft`, with the hard limit lowered to `hard` where one is given:
/// the program raises its soft limit no further than that.
pub fn under_descriptor_limits(soft: u64, hard: Option<u64>, program: &Path) -> Command {
    // The soft limit first: a shell refuses a hard limit below the soft one that stands.
    let hard = hard.map_or_else(String::new, |hard| format!(" && ulimit -H -n {hard}"));
    let lowered = format!("ulimit -S -n {soft}{hard} && exec \"$0\" \"$@\"");
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", &lowered]).arg(program);
    shell
}

/// `FixtureProcess` owns one direct-host fixture process and its captured output streams.
pub struct FixtureProcess {
    child: Option<Child>,
    root: PathBuf,
    _root_owner: Option<tempfile::TempDir>,
    readiness: Value,
    stdout: Arc<Mutex<Vec<String>>>,
    stderr: Arc<Mutex<Vec<String>>>,
    stdout_thread: Option<JoinHandle<()>>,
    stderr_thread: Option<JoinHandle<()>>,
}

/// Writes a user tier that names a summarizer model under `root`, and returns the config home that holds it.
pub fn write_summarizer_user_tier(root: &Path) -> PathBuf {
    let config_home = root.join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).expect("user tier directory");
    std::fs::write(
        config_home.join("eidnara/eidnara.jsonc"),
        r#"{ "history_summarizer": { "model": "test/model" } }"#,
    )
    .expect("user tier");
    config_home
}

impl FixtureProcess {
    pub fn start() -> Self {
        // Owner-only from its first moment: discovery refuses a root that others can write, as an open umask makes one.
        let owner_only = std::os::unix::fs::PermissionsExt::from_mode(0o700);
        let root = tempfile::Builder::new().permissions(owner_only).tempdir();
        Self::start_in(root.expect("fixture state root"))
    }

    pub fn start_in(root: tempfile::TempDir) -> Self {
        let path = root.path().to_path_buf();
        Self::start_at_inner_env(path, Some(root), None, &[], &[], Stdio::piped())
    }

    pub fn start_at(root: PathBuf) -> Self {
        Launch::at(root).start()
    }

    pub fn start_folding_at(root: PathBuf) -> Self {
        let config_home = write_summarizer_user_tier(&root);
        Launch::at(root).config_home(&config_home).start()
    }

    fn start_at_inner_env(
        root: PathBuf,
        root_owner: Option<tempfile::TempDir>,
        descriptors: Option<u64>,
        extra: &[String],
        env: &[(&str, &str)],
        stderr: Stdio,
    ) -> Self {
        let mut program = descriptors.map_or_else(
            || Command::new(fixture_binary()),
            |descriptors| under_descriptor_limit(descriptors, &fixture_binary()),
        );
        let mut child = program
            .arg("--state-root")
            .arg(&root)
            .args(extra)
            .env("XDG_CONFIG_HOME", root.join("no-user-tier"))
            .envs(env.iter().copied())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(stderr)
            .spawn()
            .expect("start direct host fixture");
        let stdout_pipe = child.stdout.take().expect("fixture stdout");
        let stderr_pipe = child.stderr.take();
        let stdout = Arc::new(Mutex::new(Vec::new()));
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let stdout_lines = Arc::clone(&stdout);
        let stdout_thread = std::thread::spawn(move || {
            for line in BufReader::new(stdout_pipe).lines() {
                let Ok(line) = line else { break };
                stdout_lines
                    .lock()
                    .expect("fixture stdout mutex")
                    .push(line.clone());
                let _ = ready_tx.try_send(line);
            }
        });
        let stderr_lines = Arc::clone(&stderr);
        let stderr_thread = stderr_pipe.map(|pipe| {
            std::thread::spawn(move || {
                for line in BufReader::new(pipe).lines() {
                    let Ok(line) = line else { break };
                    stderr_lines
                        .lock()
                        .expect("fixture stderr mutex")
                        .push(line);
                }
            })
        });
        let line = ready_rx.recv_timeout(BUDGET).unwrap_or_else(|error| {
            let status = child.try_wait().expect("fixture status");
            // A fixture that is not ready is ended and reaped here: nothing else holds it once this panics.
            let _ = child.kill();
            let _ = child.wait();
            let diagnostics = stderr.lock().expect("fixture stderr mutex").join("\n");
            panic!("fixture readiness failed ({error}; status={status:?}): {diagnostics}")
        });
        assert!(line.len() <= 64 * 1024, "readiness must be bounded");
        let readiness: Value = serde_json::from_str(&line).expect("readiness JSON");
        assert_eq!(readiness["status"], "ready");
        assert_eq!(
            child.try_wait().expect("fixture status after readiness"),
            None,
            "fixture exited immediately after readiness"
        );
        Self {
            child: Some(child),
            root,
            _root_owner: root_owner,
            readiness,
            stdout,
            stderr,
            stdout_thread: Some(stdout_thread),
            stderr_thread,
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The fixture process id, for sampling its resource counters.
    pub fn pid(&self) -> u32 {
        self.child.as_ref().expect("fixture child").id()
    }

    pub fn control_path(&self) -> PathBuf {
        self.root().join(CONTROL_FILE)
    }

    pub fn connection_file(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(self.root()))
            .expect("fixture runtime path")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    pub fn readiness(&self) -> &Value {
        &self.readiness
    }

    pub fn control(&self, id: u64, name: &str) -> Value {
        self.control_raw(format!("{}\n", json!({"id": id, "command": {"name": name}})).as_bytes())
    }

    /// `control_raw` may panic in test bodies; a panic in `Drop` during unwinding aborts the runner and hides the original failure.
    fn try_graceful_shutdown(&self) -> std::io::Result<()> {
        let request = format!(
            "{}\n",
            json!({"id": 9_998, "command": {"name": "graceful-shutdown"}})
        );
        let mut stream = UnixStream::connect(self.control_path())?;
        stream.set_read_timeout(Some(BUDGET))?;
        stream.write_all(request.as_bytes())?;
        let mut response = Vec::new();
        BufReader::new(stream)
            .take(64 * 1024 + 1)
            .read_until(b'\n', &mut response)?;
        Ok(())
    }

    pub fn control_raw(&self, bytes: &[u8]) -> Value {
        let path = self.control_path();
        let mut stream = UnixStream::connect(&path).unwrap_or_else(|error| {
            let entries = fs::read_dir(self.root())
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            panic!(
                "connect control socket {} failed immediately after readiness: {error}; root_exists={}; entries={entries:?}; stderr={}",
                path.display(),
                self.root().exists(),
                self.stderr.lock().expect("fixture stderr mutex").join("\\n")
            );
        });
        stream
            .set_read_timeout(Some(BUDGET))
            .expect("control read timeout");
        stream.write_all(bytes).expect("write control request");
        let mut response = Vec::new();
        BufReader::new(stream)
            .take((64 * 1024 + 1) as u64)
            .read_until(b'\n', &mut response)
            .expect("read control response");
        assert!(response.len() <= 64 * 1024 + 1, "control response bounded");
        serde_json::from_slice(&response).expect("control response JSON")
    }

    pub fn counters(&self, id: u64) -> Value {
        let response = self.control(id, "counters");
        assert_eq!(response["id"], id);
        assert_eq!(response["ok"], true);
        response["result"].clone()
    }

    pub async fn client(&self) -> Client {
        Client::connect(self.connection_file())
            .await
            .expect("managed client connects")
    }

    pub async fn open_route(
        &self,
        client: &Client,
        module_id: &str,
        kind: TargetKind,
        session: &str,
    ) -> ClientRoute {
        client
            .open_route(
                RouteTarget {
                    module_id: module_id.to_owned(),
                    kind,
                },
                identity(self.root(), "opencode", session),
            )
            .await
            .expect("route opens")
    }

    pub fn signal_term(&mut self) {
        let pid = self.child.as_ref().expect("fixture child").id().to_string();
        let status = Command::new("kill")
            .args(["-TERM", &pid])
            .status()
            .expect("send SIGTERM");
        assert!(status.success(), "SIGTERM delivery failed");
    }

    /// SIGKILL terminates the fixture before its exit handlers run. Returns how it ended, which names another end than the
    /// signal where the fixture had ended by itself.
    pub fn kill(&mut self) -> ExitStatus {
        let mut child = self.child.take().expect("fixture child");
        child.kill().expect("send SIGKILL");
        child.wait().expect("reap the fixture")
    }

    pub fn shutdown(self) -> CapturedOutput {
        let (status, output) = self.shutdown_with_status();
        assert!(
            status.success(),
            "fixture exited with {status}:\n{}",
            output.stderr
        );
        output
    }

    /// Shuts the fixture down and returns how it exited with what it wrote,
    /// for a caller that expects the fixture to refuse something at exit.
    pub fn shutdown_with_status(mut self) -> (ExitStatus, CapturedOutput) {
        let response = self.control(9_999, "graceful-shutdown");
        assert_eq!(response["ok"], true);
        let status = self.wait_for_exit_status();
        let output = self.captured_output();
        (status, output)
    }

    pub fn wait_for_exit(&mut self) -> CapturedOutput {
        let status = self.wait_for_exit_status();
        let output = self.captured_output();
        assert!(
            status.success(),
            "fixture exited with {status}:\n{}",
            output.stderr
        );
        output
    }

    fn wait_for_exit_status(&mut self) -> ExitStatus {
        let deadline = Instant::now() + BUDGET;
        let status = loop {
            if let Some(status) = self
                .child
                .as_mut()
                .expect("fixture child")
                .try_wait()
                .expect("fixture wait")
            {
                break status;
            }
            assert!(Instant::now() < deadline, "fixture exceeded exit budget");
            std::thread::sleep(Duration::from_millis(10));
        };
        self.child.take();
        status
    }

    fn captured_output(&mut self) -> CapturedOutput {
        if let Some(thread) = self.stdout_thread.take() {
            thread.join().expect("stdout reader joins");
        }
        if let Some(thread) = self.stderr_thread.take() {
            thread.join().expect("stderr reader joins");
        }
        let output = CapturedOutput {
            stdout: self.stdout.lock().expect("fixture stdout mutex").join("\n"),
            stderr: self.stderr.lock().expect("fixture stderr mutex").join("\n"),
        };
        assert!(!self.control_path().exists(), "control socket cleaned up");
        assert!(
            !self.connection_file().exists(),
            "connection publication cleaned up"
        );
        let lifecycle = host_runtime::lifecycle_dir_path(Some(self.root()))
            .expect("lifecycle path")
            .join(host_runtime::LIFECYCLE_RECORD_NAME);
        assert!(!lifecycle.exists(), "lifecycle record cleaned up");
        output
    }
}

impl Drop for FixtureProcess {
    fn drop(&mut self) {
        if self.child.is_none() {
            return;
        }
        if self
            .child
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten())
            .is_some()
        {
            return;
        }
        let _ = self.try_graceful_shutdown();
        let deadline = Instant::now() + BUDGET;
        while Instant::now() < deadline {
            if self
                .child
                .as_mut()
                .and_then(|child| child.try_wait().ok().flatten())
                .is_some()
            {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// `CapturedOutput` contains output collected after a fixture process exits.
pub struct CapturedOutput {
    pub stdout: String,
    pub stderr: String,
}

pub fn identity(root: &Path, harness: &str, session: &str) -> RouteIdentity {
    RouteIdentity {
        project_root: root.join("project"),
        harness: harness.to_owned(),
        session: session.to_owned(),
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
        provider_addresses: Default::default(),
    }
}

pub async fn request_json(client: &Client, route: ClientRoute, body: Value) -> Value {
    try_request_json(client, route, body)
        .await
        .expect("request succeeds")
}

/// `request_json`, with an error the host answered returned rather than
/// panicked on, so a caller can account for it.
pub async fn try_request_json(
    client: &Client,
    route: ClientRoute,
    body: Value,
) -> Result<Value, host_runtime::CallError> {
    let response = client
        .request(
            route,
            serde_json::to_vec(&body).expect("request serializes"),
            RequestOptions {
                timeout: BUDGET,
                ..RequestOptions::default()
            },
        )
        .await?;
    Ok(serde_json::from_slice(&response.body).expect("response JSON"))
}

pub async fn wait_for_store(client: &Client, route: ClientRoute, session: &str) -> Value {
    let deadline = Instant::now() + BUDGET;
    loop {
        let body = serde_json::to_vec(&json!({"kind": "status", "session_id": session})).unwrap();
        match client
            .request(
                route,
                body,
                RequestOptions {
                    timeout: BUDGET,
                    ..RequestOptions::default()
                },
            )
            .await
        {
            Ok(response) => {
                let status: Value = serde_json::from_slice(&response.body).unwrap();
                if status["store_open"] == true && status["kernel"]["kernel_state"] == "ready" {
                    return status;
                }
            }
            Err(error) if error.code() == "host.store_unavailable" => {}
            Err(error) => panic!("store readiness request failed: {error}"),
        }
        assert!(
            Instant::now() < deadline,
            "fixture stores did not become ready"
        );
        tokio::task::yield_now().await;
    }
}

pub fn send_body(prompt: &str) -> Value {
    json!({
        "method": "session.send",
        "params": {
            "prompt": prompt,
            "model": {"provider": "fixture", "model": "deterministic"},
            "tools": [],
            "generation": {"max_output_tokens": 1_024}
        }
    })
}

pub fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path)
        .expect("path metadata")
        .permissions()
        .mode()
        & 0o777
}
