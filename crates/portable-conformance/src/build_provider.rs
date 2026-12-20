//! The real-build provider: [`BuildProvider`] runs the suite against a build of the product started as child
//! processes, and links neither the internal client nor the daemon.
//!
//! The caller names the launcher, the arguments and environment of its `start`, and a data root of the provider's
//! own, or a release's build file ([`BuildProvider::from_build_file`]). Every child runs with the caller's
//! environment alone and the data root variable set to the root's real path, since the product refuses a path with
//! a symbolic link in it; the provider refuses before any start a root that the product refuses, one with a
//! directory at or above it owned by neither the running user nor root, or writable by group or others without the
//! sticky bit.
//!
//! One daemon serves the run, and each case gets fresh workspace ids and a directory of its own. The first `open`
//! runs `start` with standard input closed, since `start` reads a launcher envelope there, and returns once
//! `search status` no longer reads `store_starting`. A case that takes the store down stops the daemon, and the
//! next `open` starts it again. The daemon is detached from the provider, so [`BuildProvider::stop`] and the
//! provider's drop, a panic's unwinding among the ways, run `stop`.
//!
//! Each gateway is one `gateway` child, with the case's scan bound as its launch argument. The provider writes the
//! suite's request line itself and reads one answer line: the contract's client transport replaces the request id
//! with its own and never writes a line the contract refuses, and the suite sends both on purpose. A gateway that
//! answered for a lost daemon exits with status 1; a later Find or Read on it answers what the client answers once
//! a gateway's output has ended, `unavailable`, and a later Bind starts a new gateway.
//!
//! Seeding writes the marker file into the managed directory under the data root once, and runs the seeding mode
//! with the statement in its arguments, each part of at most 131,071 bytes, the Linux bound of one argument, behind
//! a `--seed` flag of its own. A memory's
//! key is the object id of its first write, and the provider keeps its latest head for corrections. A seed refused
//! as unreachable wrote nothing and is sent again; one whose outcome is unknown is sent again under the same key,
//! which replays it or commits it once, and the same unknown word on two sends in a row fails the case.
//!
//! A Bind refused `daemon_unreachable` while the daemon is up is sent again: the daemon serves five connections,
//! each bound gateway and each seed holds one, and it counts a closed connection for some milliseconds behind the
//! close. Both resends stop after ten seconds, the window of the daemon crate's test helper that resends a seed.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Answer, BindAnswer, BindBody, BindRequest, CLIENT_GRACE_MS, Coverage, FindAnswer, FindBody,
    FindRequest, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, SourceReport,
    decode_answer,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::provider::{
    Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};

const DATA_ROOT_VARIABLE: &str = "XDG_DATA_HOME";
/// The marker file of the seeding mode, in the managed directory under the data root.
const SEEDING_MARKER: &str = "eidnara/portable-seeding.marker";
const MAX_ARGUMENT_BYTES: usize = 131_071;
/// The bound of a lifecycle command, a seed and a status read; `start` bounds its own work at 60 s.
const COMMAND_WAIT: Duration = Duration::from_secs(90);
/// The bound of the store's readiness and of a Bind's answer.
const READY_WAIT: Duration = Duration::from_secs(60);
const RESEND_WINDOW: Duration = Duration::from_secs(10);
const RESEND_PAUSE: Duration = Duration::from_millis(20);
/// The bound of a gateway's exit behind the close of its input.
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// The most sends of one seed whose unknown word keeps changing.
const MAX_SEED_SENDS: usize = 8;

/// How a build is started: the launcher, the arguments `start` takes after its name, and the environment every
/// child runs with beside the data root variable.
#[derive(Debug, Clone, Default)]
pub struct Launch {
    pub launcher: PathBuf,
    pub start_args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
}

/// The provider over a build started as child processes; the module documentation states its rules.
pub struct BuildProvider {
    launch: Launch,
    data_root: PathBuf,
    identity: String,
    scratch: Scratch,
    /// Whether a daemon of the provider is up; false before the first `open` and after a case took it down.
    up: bool,
    marked: bool,
    cases: u64,
    puts: u64,
    store: Store,
}

/// One case's scan bound, gateways, workspaces by id with their directory and statement, and memories by key.
#[derive(Default)]
struct Store {
    scan_bound: Option<u32>,
    gateways: HashMap<String, Gateway>,
    workspaces: HashMap<String, (Option<String>, bool)>,
    memories: HashMap<String, Kept>,
}

/// A memory under the key of its first write: its workspace, its latest head and its latest text and names.
struct Kept {
    workspace: String,
    head: Written,
    memory: Memory,
}

/// The object id and revision the seeding mode prints.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    object_id: String,
    revision: u64,
}

fn error(text: impl Into<String>) -> ProviderError {
    ProviderError(text.into())
}

fn failed(what: &str, cause: impl std::fmt::Display) -> ProviderError {
    error(format!("{what}: {cause}"))
}

impl BuildProvider {
    /// A provider that starts `launch` under `data_root`, which it resolves and checks here; the build identity is
    /// the SHA-256 of the launcher.
    pub fn new(launch: Launch, data_root: &Path) -> Result<Self, ProviderError> {
        let scratch = Scratch::new()?;
        let identity = sha256(&launch.launcher)?;
        Self::with(launch, data_root, identity, scratch)
    }

    /// A provider over a release's build file, the base32 text of a `tar.xz`. It decodes the file with `base32 -d`,
    /// unpacks the archive into a temporary directory and starts the launcher at `launcher` there with the payload
    /// directory at `payload_dir` there and the payload manifest's digest, the SHA-256 of its
    /// `payload-manifest.json` without one trailing newline. Both paths are relative and inside the archive. The
    /// build identity is the SHA-256 of the build file.
    pub fn from_build_file(
        build_file: &Path,
        launcher: &Path,
        payload_dir: &Path,
        env: Vec<(OsString, OsString)>,
        data_root: &Path,
    ) -> Result<Self, ProviderError> {
        let inside =
            |path: &Path| (path.components()).all(|part| matches!(part, Component::Normal(_)));
        if !inside(launcher) || !inside(payload_dir) {
            return Err(error("a path in the build file leaves the archive"));
        }
        let scratch = Scratch::new()?;
        let identity = sha256(build_file)?;
        let (archive, unpacked) = (scratch.0.join("build.tar.xz"), scratch.0.join("build"));
        let decoded = succeeded(Command::new("base32").arg("-d").arg("--").arg(build_file))?;
        let written =
            std::fs::write(&archive, decoded).and_then(|()| std::fs::create_dir(&unpacked));
        written.map_err(|cause| failed("the archive", cause))?;
        succeeded(Command::new("tar").args([
            "-xJf".as_ref(),
            archive.as_os_str(),
            "-C".as_ref(),
            unpacked.as_os_str(),
        ]))?;
        let payload = unpacked.join(payload_dir);
        let manifest = std::fs::read(payload.join("payload-manifest.json"));
        let manifest = manifest.map_err(|cause| failed("the payload manifest", cause))?;
        let (canonical, bytes) = (
            scratch.0.join("payload-manifest"),
            manifest.strip_suffix(b"\n"),
        );
        let written = std::fs::write(&canonical, bytes.unwrap_or(&manifest));
        written.map_err(|cause| failed("the payload manifest", cause))?;
        let digest = sha256(&canonical)?;
        let start_args = vec![
            "--payload-dir".into(),
            payload.into_os_string(),
            "--payload-manifest-digest".into(),
            digest.into(),
        ];
        let launch = Launch {
            launcher: unpacked.join(launcher),
            start_args,
            env,
        };
        Self::with(launch, data_root, identity, scratch)
    }

    fn with(
        launch: Launch,
        data_root: &Path,
        identity: String,
        scratch: Scratch,
    ) -> Result<Self, ProviderError> {
        // The scratch directory is the provider's own, so its owner is the running user.
        let user = std::fs::metadata(&scratch.0)
            .map_err(|cause| failed("the scratch directory", cause))?;
        Ok(Self {
            data_root: usable_root(data_root, user.uid())?,
            launch,
            identity,
            scratch,
            up: false,
            marked: false,
            cases: 0,
            puts: 0,
            store: Store::default(),
        })
    }

    /// Ends every gateway and stops the daemon the provider started; the provider's drop does the same and ignores
    /// a failure.
    pub fn stop(&mut self) -> Result<(), ProviderError> {
        self.end_case();
        if self.up {
            self.stop_daemon()?;
        }
        Ok(())
    }

    fn stop_daemon(&mut self) -> Result<(), ProviderError> {
        self.lifecycle(&["stop"], "stopped")?;
        self.up = false;
        Ok(())
    }
}

impl Drop for BuildProvider {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

impl BuildProvider {
    /// The launcher with `args`, the caller's environment alone and the data root.
    fn command<S: AsRef<OsStr>>(&self, args: &[S]) -> Command {
        let mut command = Command::new(&self.launch.launcher);
        let env = self.launch.env.iter().map(|(name, value)| (name, value));
        command.args(args).env_clear().envs(env);
        command.env(DATA_ROOT_VARIABLE, &self.data_root);
        command
    }

    /// Runs a lifecycle command to its end; its JSON line must say `ok` and the state `state`.
    fn lifecycle<S: AsRef<OsStr>>(&self, args: &[S], state: &str) -> Result<(), ProviderError> {
        let ran = finish(&mut self.command(args))?;
        let value: Value = serde_json::from_slice(&ran.stdout).unwrap_or_default();
        if ran.status.success() && value["ok"] == true && value["state"] == state {
            return Ok(());
        }
        let name = args[0].as_ref().to_string_lossy();
        let (state, reason) = (&value["state"], &value["reason"]);
        Err(error(format!(
            "`{name}` ended with {}, state {state}, reason {reason}",
            ran.status
        )))
    }

    /// Starts the daemon and waits until `search status` no longer reads `store_starting`. A failed start is followed
    /// by a `stop`, since it can leave a daemon behind.
    fn start(&mut self) -> Result<(), ProviderError> {
        self.up = true;
        let mut args = vec![OsString::from("start")];
        args.extend(self.launch.start_args.iter().cloned());
        let started = self.lifecycle(&args, "running").and_then(|()| {
            let deadline = Instant::now() + READY_WAIT;
            loop {
                let ran = finish(&mut self.command(&["search", "status"]))?;
                let value: Value = serde_json::from_slice(&ran.stdout).unwrap_or_default();
                if value.is_object() && value["state"]["reason"] != "store_starting" {
                    return Ok(());
                }
                if Instant::now() >= deadline {
                    return Err(error("the store did not leave store_starting"));
                }
                thread::sleep(RESEND_PAUSE);
            }
        });
        if started.is_err() {
            let _ = self.stop();
        }
        started
    }

    /// Ends the open case's gateways.
    fn end_case(&mut self) {
        self.store
            .gateways
            .drain()
            .for_each(|(_, gateway)| gateway.close());
    }

    /// Writes `write` for `workspace` through the seeding mode, with the resends the module documentation states,
    /// and returns the head it printed.
    fn seeded(&mut self, workspace: &str, write: Value) -> Result<Written, ProviderError> {
        let (directory, existing_project) = (self.store.workspaces.get(workspace))
            .ok_or_else(|| error(format!("no statement names the workspace {workspace:?}")))?;
        let mut statement =
            json!({"workspace": workspace, "existing_project": existing_project, "write": write});
        if let Some(directory) = directory {
            statement["directory"] = json!(directory);
        }
        if !self.marked {
            let mut marker = std::fs::OpenOptions::new();
            marker.write(true).create(true).truncate(true).mode(0o600);
            marker
                .open(self.data_root.join(SEEDING_MARKER))
                .map_err(|cause| failed("the seeding marker", cause))?;
            self.marked = true;
        }
        let text = statement.to_string();
        let mut args = vec!["gateway"];
        for part in arguments(&text) {
            args.extend(["--seed", part]);
        }
        let deadline = Instant::now() + RESEND_WINDOW;
        let mut unknown: Option<String> = None;
        for _ in 0..MAX_SEED_SENDS {
            let ran = finish(&mut self.command(&args))?;
            if ran.status.success() {
                return serde_json::from_slice(&ran.stdout)
                    .map_err(|cause| failed("the seeding mode's head", cause));
            }
            let said = String::from_utf8_lossy(&ran.stderr).trim().to_owned();
            let word =
                (said.split_once("outcome unknown (")).and_then(|(_, rest)| rest.split_once(')'));
            if said.contains("refused with daemon_unreachable;")
                && self.up
                && Instant::now() < deadline
            {
                unknown = None;
                thread::sleep(RESEND_PAUSE);
            } else if let Some((word, _)) =
                word.filter(|(word, _)| unknown.as_deref() != Some(*word))
            {
                unknown = Some(word.to_owned());
            } else {
                return Err(error(format!("the seeding mode failed: {said}")));
            }
        }
        Err(error(format!(
            "the seed's outcome stayed unknown over {MAX_SEED_SENDS} sends"
        )))
    }

    /// Takes out the memory kept under `key` whose latest revision is `revision`.
    fn take(&mut self, key: &str, revision: u64) -> Result<Kept, ProviderError> {
        (self.store.memories.remove(key))
            .filter(|kept| kept.head.revision == revision)
            .ok_or_else(|| error("no memory is stored under that pair"))
    }

    /// Sends `line` on the gateway `name`, started at its first call or, with `anew`, again where it has ended, and
    /// waits at most `wait` for its answer: `None` where the gateway ended for a lost daemon first.
    fn call(
        &mut self,
        name: &str,
        anew: bool,
        line: &[u8],
        wait: Duration,
    ) -> Result<Option<Vec<u8>>, ProviderError> {
        let ended = |gateway: &mut Gateway| matches!(gateway.child.try_wait(), Ok(Some(_)));
        if anew && self.store.gateways.get_mut(name).is_some_and(ended)
            || !self.store.gateways.contains_key(name)
        {
            let mut args = vec!["gateway".to_owned()];
            if let Some(rows) = self.store.scan_bound {
                args.extend(["--scan-bound".to_owned(), rows.to_string()]);
            }
            let gateway = Gateway::start(&mut self.command(&args))?;
            if let Some(old) = self.store.gateways.insert(name.to_owned(), gateway) {
                old.close();
            }
        }
        let gateway = self.store.gateways.get_mut(name).expect("started");
        let answer = gateway.exchange(line, wait)?;
        if answer.is_none() {
            gateway.lost()?;
        }
        Ok(answer)
    }
}

/// `text` cut into parts of at most [`MAX_ARGUMENT_BYTES`], each at a character boundary; the seeding mode
/// joins them.
fn arguments(mut text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    while text.len() > MAX_ARGUMENT_BYTES {
        let cut = (0..=MAX_ARGUMENT_BYTES)
            .rev()
            .find(|&cut| text.is_char_boundary(cut));
        let (part, rest) = text.split_at(cut.expect("0 is a boundary"));
        parts.push(part);
        text = rest;
    }
    parts.push(text);
    parts
}

/// A memory's text and names as the seeding mode takes them.
fn text(memory: &Memory) -> Value {
    let content = &memory.content;
    json!({"category": content.category, "summary": content.summary, "rationale": content.rationale,
        "source_kind": memory.writer, "lineage": memory.lineage})
}

fn with_grace(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms) + u64::from(CLIENT_GRACE_MS))
}

impl Provider for BuildProvider {
    fn build_identity(&self) -> String {
        self.identity.clone()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.end_case();
        if !self.up {
            self.start()?;
        }
        self.cases += 1;
        let root = self.scratch.0.join("cases").join(self.cases.to_string());
        std::fs::create_dir_all(&root).map_err(|cause| failed("the case's root", cause))?;
        self.store = Store {
            scan_bound,
            ..Store::default()
        };
        let root = root.into_os_string().into_string();
        let root = root.map_err(|_| error("the case's root is not UTF-8"))?;
        Ok(Opened { root })
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let (key, kept) = match statement {
            Statement::Workspace {
                workspace,
                directory,
                existing_project,
                resolves,
            } => {
                if let Some(directory) = directory.as_deref().filter(|_| *resolves) {
                    std::fs::create_dir_all(Path::new(directory).join(".git"))
                        .map_err(|cause| failed("a project directory", cause))?;
                }
                let stated = (directory.clone(), *existing_project);
                self.store.workspaces.insert(workspace.clone(), stated);
                return Ok(None);
            }
            Statement::Put { workspace, memory } => {
                self.puts += 1;
                let put =
                    json!({"put": {"name": format!("put-{}", self.puts), "memory": text(memory)}});
                let kept = Kept {
                    head: self.seeded(workspace, put)?,
                    workspace: workspace.clone(),
                    memory: memory.clone(),
                };
                (kept.head.object_id.clone(), kept)
            }
            Statement::Correct {
                key,
                revision,
                summary,
                rationale,
            } => {
                let mut kept = self.take(key, *revision)?;
                kept.memory.content.summary.clone_from(summary);
                kept.memory.content.rationale.clone_from(rationale);
                let correct =
                    json!({"correct": {"predecessor": kept.head, "memory": text(&kept.memory)}});
                kept.head = self.seeded(&kept.workspace, correct)?;
                (key.clone(), kept)
            }
            Statement::Retire { key, revision } => {
                let kept = self.take(key, *revision)?;
                let retire = json!({"retire": {"memory": kept.head}});
                self.seeded(&kept.workspace, retire)?;
                self.store.memories.insert(key.clone(), kept);
                return Ok(None);
            }
        };
        let stored = Stored {
            key: key.clone(),
            revision: kept.head.revision,
        };
        self.store.memories.insert(key, kept);
        Ok(Some(stored))
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Unavailable => self.stop_daemon(),
            StoreState::Behind { .. } => Err(error("the build serves no derived state")),
        }
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let line = request.line();
        let deadline = Instant::now() + RESEND_WINDOW;
        let mut anew = false;
        loop {
            let up = self.up;
            let Some(answered) = self.call(gateway, true, &line, READY_WAIT)? else {
                // The gateway ended for a lost daemon before it read the line; a new one takes the Bind once.
                if std::mem::replace(&mut anew, true) {
                    return Err(error("a new gateway ended before it answered Bind"));
                }
                continue;
            };
            let answer: BindAnswer = decoded(&answered)?;
            let refusal = match answer.body {
                BindBody::Refused { refusal, .. } => Some(refusal),
                BindBody::Bound { .. } => None,
            };
            if !(refusal == Some(Refusal::DaemonUnreachable) && up && Instant::now() < deadline) {
                return Ok(answer);
            }
            thread::sleep(RESEND_PAUSE);
        }
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let wait = with_grace(request.request.deadline_ms);
        if let Some(answered) = self.call(gateway, false, &request.line(), wait)? {
            return decoded(&answered);
        }
        let unavailable = |source: &String| SourceReport {
            source: source.clone(),
            coverage: Coverage::Unavailable,
        };
        let sources = request.request.sources.iter().map(unavailable).collect();
        Ok(FindAnswer {
            request_id: Some(request.request.request_id.clone()),
            body: FindBody::Found {
                results: Vec::new(),
                sources,
            },
        })
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let wait = with_grace(request.request.deadline_ms);
        if let Some(answered) = self.call(gateway, false, &request.line(), wait)? {
            return decoded(&answered);
        }
        Ok(ReadAnswer {
            request_id: Some(request.request.request_id.clone()),
            body: ReadBody::Answered(ReadOutcome::Unavailable),
        })
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if let Some(gateway) = self.store.gateways.remove(gateway) {
            gateway.close();
        }
        Ok(())
    }
}

/// An answer line decoded with the contract's open decoding, which must encode back to the line's JSON value, so
/// that a member or a word the decoding drops still fails the case.
fn decoded<T: Answer + Serialize>(line: &[u8]) -> Result<T, ProviderError> {
    let answer: Option<T> = decode_answer(line);
    let value: Option<Value> = serde_json::from_slice(line).ok();
    match answer {
        Some(answer) if value.is_some() && serde_json::to_value(&answer).ok() == value => {
            Ok(answer)
        }
        Some(_) => Err(error(
            "the gateway's answer holds a member or a word its decoding does not keep",
        )),
        None => Err(error("the gateway's answer line does not decode")),
    }
}

/// One `gateway` child: its input, and a thread that queues each answer line until the output ends.
struct Gateway {
    child: Child,
    input: Option<ChildStdin>,
    answers: Receiver<Vec<u8>>,
}

impl Gateway {
    fn start(command: &mut Command) -> Result<Self, ProviderError> {
        let mut child = (command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()))
        .spawn()
        .map_err(|cause| failed("a gateway", cause))?;
        let mut output = BufReader::new(child.stdout.take().expect("standard output is piped"));
        let (sender, answers) = mpsc::channel();
        thread::spawn(move || {
            loop {
                let mut line = Vec::new();
                match output.read_until(b'\n', &mut line) {
                    Ok(_) if line.ends_with(b"\n") && sender.send(line).is_ok() => {}
                    _ => return,
                }
            }
        });
        let input = child.stdin.take();
        Ok(Self {
            child,
            input,
            answers,
        })
    }

    /// Writes `line` and waits at most `wait` for the answer line: `None` where the output ended first. At the
    /// bound the gateway ends, as the provider interface asks.
    fn exchange(&mut self, line: &[u8], wait: Duration) -> Result<Option<Vec<u8>>, ProviderError> {
        // A failed write means that the gateway has ended, and the end of its output follows.
        if let Some(input) = self.input.as_mut()
            && input.write_all(line).and_then(|()| input.flush()).is_err()
        {
            self.input = None;
        }
        match self.answers.recv_timeout(wait) {
            Ok(answer) => Ok(Some(answer)),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                Err(error(format!(
                    "the gateway gave no answer within {} ms",
                    wait.as_millis()
                )))
            }
        }
    }

    /// Reaps a gateway whose output ended, which must have exited with status 1, a lost daemon's.
    fn lost(&mut self) -> Result<(), ProviderError> {
        let status = wait_for(&mut self.child, CLOSE_WAIT)?;
        match status.code() {
            Some(1) => Ok(()),
            _ => Err(error(format!("the gateway ended with {status}"))),
        }
    }

    /// Closes the input and reaps the gateway, which ends at the end of its input; one that does not is killed.
    fn close(mut self) {
        self.input = None;
        let _ = wait_for(&mut self.child, CLOSE_WAIT);
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// Waits at most `wait` for `child` to exit; one that does not is killed and reaped, and the wait fails.
fn wait_for(child: &mut Child, wait: Duration) -> Result<ExitStatus, ProviderError> {
    let deadline = Instant::now() + wait;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error(format!("a child ran past {} s", wait.as_secs())));
            }
            Err(cause) => return Err(failed("a child's status", cause)),
        }
    }
}

/// What a child that ran to its end printed.
struct Ran {
    status: ExitStatus,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

/// Runs `command` to its end, with standard input closed, within [`COMMAND_WAIT`]. The output is read on threads the
/// wait does not join, so that a grandchild holding a pipe open, as a detached daemon could, does not hold the run.
fn finish(command: &mut Command) -> Result<Ran, ProviderError> {
    fn collect(pipe: Option<impl Read + Send + 'static>) -> Receiver<Vec<u8>> {
        let (sender, collected) = mpsc::channel();
        thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            let _ = sender.send(bytes);
        });
        collected
    }
    let mut child = (command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped()))
    .spawn()
    .map_err(|cause| failed("a child", cause))?;
    let (stdout, stderr) = (collect(child.stdout.take()), collect(child.stderr.take()));
    let status = wait_for(&mut child, COMMAND_WAIT)?;
    let read =
        |collected: Receiver<Vec<u8>>| collected.recv_timeout(CLOSE_WAIT).unwrap_or_default();
    Ok(Ran {
        status,
        stdout: read(stdout),
        stderr: read(stderr),
    })
}

/// The standard output of `command`, which must succeed.
fn succeeded(command: &mut Command) -> Result<Vec<u8>, ProviderError> {
    let ran = finish(command)?;
    if ran.status.success() {
        return Ok(ran.stdout);
    }
    let (name, said) = (
        command.get_program().to_string_lossy(),
        String::from_utf8_lossy(&ran.stderr),
    );
    Err(error(format!(
        "{name} ended with {}: {}",
        ran.status,
        said.trim()
    )))
}

/// The SHA-256 of the file at `path` in lowercase hex, from `sha256sum`.
fn sha256(path: &Path) -> Result<String, ProviderError> {
    let printed = succeeded(Command::new("sha256sum").arg("--").arg(path))?;
    let digest = (printed.get(..64)).filter(|digest| digest.iter().all(u8::is_ascii_hexdigit));
    let digest = digest.ok_or_else(|| error("sha256sum printed no digest"))?;
    Ok(String::from_utf8_lossy(digest).to_ascii_lowercase())
}

/// The real path of `root`, where it and every directory above it is owned by `user` or root and is not writable by
/// group or others unless sticky, as the product requires of its data root.
fn usable_root(root: &Path, user: u32) -> Result<PathBuf, ProviderError> {
    let unusable = |why: String| {
        error(format!(
            "the data root {} is unusable: {why}",
            root.display()
        ))
    };
    let resolved = std::fs::canonicalize(root).map_err(|cause| unusable(cause.to_string()))?;
    if !resolved.is_dir() {
        return Err(unusable("it is not a directory".to_owned()));
    }
    for directory in resolved.ancestors() {
        let metadata = std::fs::metadata(directory).map_err(|cause| unusable(cause.to_string()))?;
        let (owner, mode) = (metadata.uid(), metadata.mode());
        if owner != user && owner != 0 {
            return Err(unusable(format!(
                "{} is owned by uid {owner}",
                directory.display()
            )));
        }
        if mode & 0o022 != 0 && mode & 0o1000 == 0 {
            let mode = mode & 0o7777;
            return Err(unusable(format!(
                "others may write {}, mode {mode:o}",
                directory.display()
            )));
        }
    }
    Ok(resolved)
}

/// A directory of the provider's own under the temporary directory, removed with everything in it at drop.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, ProviderError> {
        static MADE: AtomicU64 = AtomicU64::new(0);
        let nanos =
            (SystemTime::now().duration_since(UNIX_EPOCH)).map_or(0, |since| since.subsec_nanos());
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("portable-conformance-{}-{nanos}-{made}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut directory = std::fs::DirBuilder::new();
        (directory.mode(0o700).create(&path))
            .map_err(|cause| failed("the scratch directory", cause))?;
        std::fs::canonicalize(&path).map(Self).map_err(|cause| {
            let _ = std::fs::remove_dir(&path);
            failed("the scratch directory", cause)
        })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
