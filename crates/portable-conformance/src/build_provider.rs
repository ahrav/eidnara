//! The real-build provider: [`BuildProvider`] runs the suite against a build started as child processes, and links
//! neither the internal client nor the daemon.
//!
//! Every child gets the caller's environment alone and the data root's real path, since the product refuses a path
//! with a symbolic link. Before startup, the provider rejects a data root that contains a managed directory or has a
//! directory at or above it that another user owns or that others can write to with the sticky bit clear.
//! One provider serves one run with one daemon, which the first `open` starts with standard input closed. The
//! daemon is ready when `search status` leaves `store_starting`. Each case gets its own directory and fresh
//! workspace IDs. If a case stops the daemon, the next `open` restarts it. A daemon that `start` reports
//! `already_running` at the provider's first start stays running. [`BuildProvider::stop`] and the provider's `Drop`
//! implementation both run `stop`, the latter also while a panic unwinds; a process that ends without unwinding
//! leaves the daemon running.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Answer, BindAnswer, BindBody, BindRequest, CLIENT_GRACE_MS, Coverage, DEADLINE_MS, FindAnswer,
    FindBody, FindRequest, MAX_LINE_BYTES, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    SourceReport, decode_answer,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::provider::{
    Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};

const DATA_ROOT_VARIABLE: &str = "XDG_DATA_HOME";
const MANAGED_DIR: &str = "eidnara";
const SEEDING_MARKER: &str = "portable-seeding.marker";
const MAX_ARGUMENT_BYTES: usize = 131_071;
const SEED_REFUSED: &str = "seeding refused with ";
const SEED_UNKNOWN: &str = "seeding outcome unknown (";
/// The bound of a lifecycle command, a seed and a status read; `start` bounds its own work at 60 s.
const COMMAND_WAIT: Duration = Duration::from_secs(90);
const READY_WAIT: Duration = Duration::from_secs(60);
const RESEND_WINDOW: Duration = Duration::from_secs(10);
const RESEND_PAUSE: Duration = Duration::from_millis(20);
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// Eight resends after unknown outcomes allow at most nine sends per seed, including the first send.
const MAX_UNKNOWN_SENDS: usize = 8;

/// How a build is started: the launcher's path, the arguments `start` takes after its name, and the environment
/// every child runs with beside the data root variable.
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
    /// Whether a daemon of the provider may run, so that a `stop` is owed: set ahead of each `start`, cleared by a
    /// `stop` that reads `stopped`.
    running: bool,
    /// Whether the daemon is up with its store ready, so that `open` starts no other.
    ready: bool,
    marked: bool,
    cases: u64,
    puts: u64,
    stated: HashSet<String>,
    store: Store,
}

#[derive(Default)]
struct Store {
    scan_bound: Option<u32>,
    gateways: HashMap<String, Gateway>,
    workspaces: HashMap<String, Value>,
    memories: HashMap<String, Kept>,
}

struct Kept {
    workspace: String,
    head: Written,
    memory: Memory,
}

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
    /// A provider that starts `launch` under `data_root`. The provider resolves a bare launcher filename against the
    /// working directory and uses the launcher's SHA-256 digest as the build identity, which remains valid while the
    /// launcher's contents match the bytes hashed at construction.
    pub fn new(mut launch: Launch, data_root: &Path) -> Result<Self, ProviderError> {
        let launcher = std::path::absolute(&launch.launcher);
        launch.launcher = launcher.map_err(|cause| failed("the launcher's path", cause))?;
        let scratch = Scratch::new()?;
        let identity = sha256(&launch.launcher)?;
        Self::with(launch, data_root, identity, scratch)
    }

    /// A provider over a release's build file, the base32 text of a `tar.xz`. It decodes the file with `base32 -d`,
    /// unpacks the archive into a temporary directory and starts the launcher at `launcher` there with the payload
    /// directory at `payload_dir` there and the payload manifest's digest, the SHA-256 of its
    /// `payload-manifest.json` without one trailing newline. Both paths, with their links resolved, stay inside the
    /// archive. The build identity is the SHA-256 of the build file, read from the copy the provider unpacks.
    pub fn from_build_file(
        build_file: &Path,
        launcher: &Path,
        payload_dir: &Path,
        env: Vec<(OsString, OsString)>,
        data_root: &Path,
    ) -> Result<Self, ProviderError> {
        let normal =
            |path: &Path| (path.components()).all(|part| matches!(part, Component::Normal(_)));
        if !normal(launcher) || !normal(payload_dir) {
            return Err(error("a path in the build file leaves the archive"));
        }
        let scratch = Scratch::new()?;
        let copy = scratch.0.join("build.base32");
        std::fs::copy(build_file, &copy).map_err(|cause| failed("the build file", cause))?;
        let identity = sha256(&copy)?;
        let unpacked = scratch.0.join("build");
        std::fs::create_dir(&unpacked).map_err(|cause| failed("the build directory", cause))?;
        let unpack = "base32 -d -- \"$0\" > \"$1/../build.tar.xz\" && tar -xJf \"$1/../build.tar.xz\" -C \"$1\"";
        let unpack = [
            "-c".as_ref(),
            unpack.as_ref(),
            copy.as_os_str(),
            unpacked.as_os_str(),
        ];
        let ran = finish(Command::new("sh").args(unpack).stdin(Stdio::null()))?;
        if !ran.status.success() {
            let said = String::from_utf8_lossy(&ran.stderr);
            return Err(failed("unpacking the build file", said.trim()));
        }
        let inside = |path: &Path| {
            std::fs::canonicalize(unpacked.join(path)).is_ok_and(|real| real.starts_with(&unpacked))
        };
        let manifest = payload_dir.join("payload-manifest.json");
        if !inside(launcher) || !inside(payload_dir) || !inside(&manifest) {
            return Err(error("a path in the build file leaves the archive"));
        }
        let payload = unpacked.join(payload_dir);
        let manifest = std::fs::read(unpacked.join(manifest));
        let manifest = manifest.map_err(|cause| failed("the payload manifest", cause))?;
        let canonical = scratch.0.join("payload-manifest");
        let canonical_bytes = manifest.strip_suffix(b"\n").unwrap_or(&manifest);
        let written = std::fs::write(&canonical, canonical_bytes);
        written.map_err(|cause| failed("the payload manifest", cause))?;
        let start_args = vec![
            "--payload-dir".into(),
            payload.into_os_string(),
            "--payload-manifest-digest".into(),
            sha256(&canonical)?.into(),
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
        let user = std::fs::symlink_metadata(&scratch.0)
            .map_err(|cause| failed("the scratch directory", cause))?;
        let data_root = usable_root(data_root, user.uid(), "the data root")?;
        let managed = std::fs::symlink_metadata(data_root.join(MANAGED_DIR));
        if managed.map(drop).map_err(|cause| cause.kind()) != Err(std::io::ErrorKind::NotFound) {
            let root = data_root.display();
            return Err(error(format!(
                "the data root {root} holds a managed directory"
            )));
        }
        Ok(Self {
            launch,
            data_root,
            identity,
            scratch,
            running: false,
            ready: false,
            marked: false,
            cases: 0,
            puts: 0,
            stated: HashSet::new(),
            store: Store::default(),
        })
    }

    /// Ends every gateway and stops the daemon the provider started; the provider's drop does the same, and says
    /// on standard error where it could not stop the daemon.
    pub fn stop(&mut self) -> Result<(), ProviderError> {
        self.end_case();
        if self.running {
            self.stop_daemon()?;
        }
        Ok(())
    }

    fn stop_daemon(&mut self) -> Result<(), ProviderError> {
        self.ready = false;
        self.lifecycle(&["stop"], "stopped")?;
        self.running = false;
        Ok(())
    }
}

impl Drop for BuildProvider {
    fn drop(&mut self) {
        if let Err(ProviderError(cause)) = self.stop() {
            // The scratch directory stays, since it can hold the only launcher that stops the daemon.
            let root = self.data_root.display();
            let kept = std::mem::take(&mut self.scratch.0);
            let kept = kept.display();
            let said = format!("the daemon under {root} may still run, and {kept} stays: {cause}");
            let _ = writeln!(std::io::stderr(), "portable-conformance: {said}");
        }
    }
}

impl BuildProvider {
    fn command<S: AsRef<OsStr>>(&self, args: &[S]) -> Command {
        let mut command = Command::new(&self.launch.launcher);
        command.args(args).stdin(Stdio::null()).env_clear();
        command.envs(self.launch.env.iter().cloned());
        command.env(DATA_ROOT_VARIABLE, &self.data_root);
        command
    }

    fn lifecycle<S: AsRef<OsStr>>(&self, args: &[S], state: &str) -> Result<Value, ProviderError> {
        let ran = finish(&mut self.command(args))?;
        let value: Value = serde_json::from_slice(&ran.stdout).unwrap_or_default();
        if ran.status.success() && value["ok"] == true && value["state"] == state {
            return Ok(value);
        }
        let name = args[0].as_ref().to_string_lossy();
        let (state, reason) = (&value["state"], &value["reason"]);
        let status = ran.status;
        Err(error(format!(
            "`{name}` ended with {status}, {state}, {reason}"
        )))
    }

    /// Starts the daemon and waits for its store. A daemon that was running already is not the provider's: the start
    /// fails and leaves it alone. Any other failed start is followed by a `stop`, since it can leave a daemon behind.
    fn start(&mut self) -> Result<(), ProviderError> {
        // A daemon the provider may still run from a stop that failed is its own; any other running one is not.
        let owned = std::mem::replace(&mut self.running, true);
        let mut args = vec![OsString::from("start")];
        args.extend(self.launch.start_args.iter().cloned());
        match self.lifecycle(&args, "running") {
            Ok(value) if value["reason"] == "already_running" && !owned => {
                self.running = false;
                return Err(error("a daemon the provider did not start runs there"));
            }
            Ok(_) => {}
            Err(cause) => {
                let _ = self.stop_daemon();
                return Err(cause);
            }
        }
        if let Err(cause) = self.wait_ready() {
            let _ = self.stop_daemon();
            return Err(cause);
        }
        self.ready = true;
        Ok(())
    }

    /// A ready store answers `search status` with the lifecycle record and status 0, or with `unavailable` and
    /// status 1. Once a JSON object reports a `state.reason` other than `store_starting`, any other answer and exit
    /// status fails the start.
    fn wait_ready(&self) -> Result<(), ProviderError> {
        let deadline = Instant::now() + READY_WAIT;
        loop {
            let ran = finish(&mut self.command(&["search", "status"]))?;
            let value: Value = serde_json::from_slice(&ran.stdout).unwrap_or_default();
            if value.is_object() && value["state"]["reason"] != "store_starting" {
                let code = ran.status.code();
                let ready = (value["kind"] == "status" && code == Some(0))
                    || (value["terminal"] == "unavailable" && code == Some(1));
                let unready = || error(format!("`search status` answered {value}"));
                return ready.then_some(()).ok_or_else(unready);
            }
            if Instant::now() >= deadline {
                return Err(error("the store did not leave store_starting"));
            }
            thread::sleep(RESEND_PAUSE);
        }
    }

    fn end_case(&mut self) {
        for (_, gateway) in self.store.gateways.drain() {
            let _ = gateway.close();
        }
    }

    fn mark(&mut self) -> Result<(), ProviderError> {
        let path = self.data_root.join(MANAGED_DIR).join(SEEDING_MARKER);
        if !self.marked {
            std::fs::write(path, b"").map_err(|cause| failed("the seeding marker", cause))?;
            self.marked = true;
        }
        Ok(())
    }

    /// Writes `write` for `workspace` through the seeding mode, with the resends the module documentation states,
    /// and returns the head it printed.
    fn seeded(&mut self, workspace: &str, write: Value) -> Result<Written, ProviderError> {
        let stated = (self.store.workspaces.get(workspace))
            .ok_or_else(|| error(format!("no statement names the workspace {workspace:?}")))?;
        let mut statement = stated.clone();
        statement["write"] = write;
        self.mark()?;
        let text = statement.to_string();
        let mut args = vec!["gateway"];
        for part in arguments(&text) {
            args.extend(["--seed", part]);
        }
        let deadline = Instant::now() + RESEND_WINDOW;
        let (mut unknown, mut unknown_sends) = (None::<String>, 0);
        loop {
            let ran = finish(&mut self.command(&args))?;
            if ran.status.success() {
                let head = serde_json::from_slice(&ran.stdout);
                return head.map_err(|cause| failed("the seeding mode's head", cause));
            }
            let said = String::from_utf8_lossy(&ran.stderr).trim().to_owned();
            let refused =
                (said.split_once(SEED_REFUSED)).and_then(|(_, rest)| rest.split_once(';'));
            if refused.is_some_and(|(word, _)| retryable(word))
                && self.ready
                && Instant::now() < deadline
            {
                unknown = None;
                thread::sleep(RESEND_PAUSE);
                continue;
            }
            let word = (said.split_once(SEED_UNKNOWN)).and_then(|(_, rest)| rest.split_once(')'));
            match word {
                Some((word, _))
                    if unknown.as_deref() != Some(word) && unknown_sends < MAX_UNKNOWN_SENDS =>
                {
                    unknown = Some(word.to_owned());
                    unknown_sends += 1;
                }
                _ => return Err(failed("the seeding mode failed", said)),
            }
        }
    }

    /// Sends `line` on the gateway `name` and waits at most `wait` for its answer. If output ends before the answer,
    /// `call` returns `None` only if `reported_loss` is set and `gateway.lost()` succeeds, and an error otherwise.
    /// The gateway starts at its first call, and with `restart_ended` again once it has ended.
    fn call(
        &mut self,
        name: &str,
        restart_ended: bool,
        line: &[u8],
        wait: Duration,
    ) -> Result<Option<Vec<u8>>, ProviderError> {
        let restart = match self.store.gateways.get_mut(name) {
            None => true,
            Some(gateway) => restart_ended && matches!(gateway.child.try_wait(), Ok(Some(_))),
        };
        if restart {
            if let Some(ended) = self.store.gateways.remove(name) {
                ended.close()?;
            }
            let mut args = vec!["gateway".to_owned()];
            if let Some(rows) = self.store.scan_bound {
                args.extend(["--scan-bound".to_owned(), rows.to_string()]);
            }
            let gateway = Gateway::start(&mut self.command(&args))?;
            self.store.gateways.insert(name.to_owned(), gateway);
        }
        let gateway = self.store.gateways.get_mut(name).expect("started");
        let answer = gateway.exchange(line, wait)?;
        if answer.is_none() && !gateway.reported_loss {
            return Err(error("the gateway's output ended before it answered"));
        }
        if answer.is_none() {
            gateway.lost()?;
        }
        Ok(answer)
    }

    fn take(&mut self, key: &str, revision: u64) -> Result<Kept, ProviderError> {
        (self.store.memories.remove(key))
            .filter(|kept| kept.head.revision == revision)
            .ok_or_else(|| error("no memory is stored under that pair"))
    }
}

fn retryable(word: &str) -> bool {
    serde_json::from_value::<Refusal>(json!(word)).is_ok_and(Refusal::retryable)
}

fn arguments(mut text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    while text.len() > MAX_ARGUMENT_BYTES {
        let (part, rest) = text.split_at(text.floor_char_boundary(MAX_ARGUMENT_BYTES));
        parts.push(part);
        text = rest;
    }
    parts.push(text);
    parts
}

fn text(memory: &Memory) -> Value {
    let content = &memory.content;
    json!({"category": content.category, "summary": content.summary, "rationale": content.rationale,
        "source_kind": memory.writer, "lineage": memory.lineage})
}

fn with_grace(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms.min(DEADLINE_MS.1)) + u64::from(CLIENT_GRACE_MS))
}

impl Provider for BuildProvider {
    fn build_identity(&self) -> String {
        self.identity.clone()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.end_case();
        if !self.ready {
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
                if !self.stated.insert(workspace.clone()) {
                    return Err(error("a workspace id stated twice: one provider, one run"));
                }
                if let Some(directory) = directory.as_deref().filter(|_| *resolves) {
                    std::fs::create_dir_all(Path::new(directory).join(".git"))
                        .map_err(|cause| failed("a project directory", cause))?;
                }
                let stated = json!({"workspace": workspace, "directory": directory,
                    "existing_project": existing_project});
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
            StoreState::Unavailable if self.running => self.stop_daemon(),
            StoreState::Unavailable => Ok(()),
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
        let mut replaced = false;
        loop {
            let Some(answered) = self.call(gateway, true, &line, READY_WAIT)? else {
                // The gateway ended for a lost daemon before it read the line; a new one takes the Bind once.
                if replaced {
                    return Err(error("a new gateway ended before it answered Bind"));
                }
                replaced = true;
                continue;
            };
            let answer: BindAnswer = decoded(&answered)?;
            // Each Bind retry uses a fresh gateway.
            let echoed = answer.request_id.as_deref() == Some(request.request.request_id.as_str());
            let refused = echoed
                && matches!(&answer.body, BindBody::Refused { refusal, versions: None } if refusal.retryable());
            if !(refused && self.ready && Instant::now() < deadline) {
                return Ok(answer);
            }
            self.close(gateway)?;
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
            let answer: FindAnswer = decoded(&answered)?;
            let lost = matches!(&answer.body, FindBody::Found { sources, .. }
                if sources.iter().any(|report| report.coverage == Coverage::Unavailable));
            self.store
                .gateways
                .get_mut(gateway)
                .expect("called")
                .reported_loss = lost;
            return Ok(answer);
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
            let answer: ReadAnswer = decoded(&answered)?;
            let lost = matches!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
            self.store
                .gateways
                .get_mut(gateway)
                .expect("called")
                .reported_loss = lost;
            return Ok(answer);
        }
        Ok(ReadAnswer {
            request_id: Some(request.request.request_id.clone()),
            body: ReadBody::Answered(ReadOutcome::Unavailable),
        })
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        match self.store.gateways.remove(gateway) {
            Some(gateway) => gateway.close(),
            None => Ok(()),
        }
    }
}

fn decoded<T: Answer + Serialize>(line: &[u8]) -> Result<T, ProviderError> {
    let answer: T =
        decode_answer(line).ok_or_else(|| error("the gateway's answer does not decode"))?;
    let kept = (serde_json::to_value(&answer))
        .is_ok_and(|value| serde_json::from_slice::<Value>(line).is_ok_and(|read| read == value));
    kept.then_some(answer)
        .ok_or_else(|| error("the gateway's answer holds what its decoding does not keep"))
}

struct Gateway {
    child: Child,
    /// The writer's queue; dropping it closes the gateway's input.
    lines: Option<SyncSender<Vec<u8>>>,
    /// Each answer line, or `None` for a line past [`MAX_LINE_BYTES`].
    answers: Receiver<Option<Vec<u8>>>,
    /// `reported_loss` permits gateway exit status 1 as well as 0.
    reported_loss: bool,
}

impl Gateway {
    fn start(command: &mut Command) -> Result<Self, ProviderError> {
        let child = (command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()))
        .spawn();
        let mut child = child.map_err(|cause| failed("a gateway", cause))?;
        let mut input = child.stdin.take().expect("standard input is piped");
        let output = child.stdout.take().expect("standard output is piped");
        let (lines, queue) = mpsc::sync_channel::<Vec<u8>>(1);
        let (sender, answers) = mpsc::sync_channel(1);
        let gateway = Self {
            child,
            lines: Some(lines),
            answers,
            reported_loss: false,
        };
        spawn(move || {
            for line in queue {
                if input.write_all(&line).and_then(|()| input.flush()).is_err() {
                    return;
                }
            }
        })?;
        spawn(move || {
            let mut output = BufReader::new(output);
            let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
            loop {
                let mut line = Vec::new();
                let read = output.by_ref().take(bound).read_until(b'\n', &mut line);
                // The reader accepts an unterminated final line shorter than `bound` bytes; at `bound` bytes, the line
                // must end in a line feed.
                let over =
                    matches!(read, Ok(read) if read as u64 == bound) && !line.ends_with(b"\n");
                let ended = matches!(read, Ok(0) | Err(_));
                if ended || sender.send((!over).then_some(line)).is_err() || over {
                    return;
                }
            }
        })?;
        Ok(gateway)
    }

    /// Hands `line` to the writer and waits at most `wait` for the answer line: `None` where the output ended
    /// first. An answer queued before the send, a full writer queue, an oversized answer, or a timeout makes
    /// `exchange` close the input queue, request gateway termination, and return an error.
    fn exchange(&mut self, line: &[u8], wait: Duration) -> Result<Option<Vec<u8>>, ProviderError> {
        let Some(lines) = &self.lines else {
            return Ok(None);
        };
        // Only a gateway that answered each line before gets another, so a full slot is a writer still blocked.
        let failure = if self.answers.try_recv().is_ok() {
            "the gateway wrote a line no request asked for".to_owned()
        } else if let Err(mpsc::TrySendError::Full(_)) = lines.try_send(line.to_vec()) {
            "the gateway does not read its input".to_owned()
        } else {
            match self.answers.recv_timeout(wait) {
                Ok(Some(answer)) => return Ok(Some(answer)),
                Ok(None) => "the gateway's answer line passes MAX_LINE_BYTES".to_owned(),
                Err(RecvTimeoutError::Disconnected) => {
                    self.lines = None;
                    return Ok(None);
                }
                Err(RecvTimeoutError::Timeout) => {
                    format!("no answer within {} ms", wait.as_millis())
                }
            }
        };
        self.lines = None;
        let _ = self.child.kill();
        Err(error(failure))
    }

    /// Reaps a gateway whose output ended, which must have exited with status 1, a lost daemon's.
    fn lost(&mut self) -> Result<(), ProviderError> {
        let status = wait_for(&mut self.child, CLOSE_WAIT)?;
        match status.code() {
            Some(1) => Ok(()),
            _ => Err(error(format!("the gateway ended with {status}"))),
        }
    }

    /// Closes the input and reaps the gateway, which must end with status 0 at the end of its input, or with 1 where
    /// `reported_loss` is set, within [`CLOSE_WAIT`]. A trailing answer line makes `close` fail whatever the exit
    /// status.
    fn close(mut self) -> Result<(), ProviderError> {
        self.lines = None;
        let status = wait_for(&mut self.child, CLOSE_WAIT)?;
        let trailing = self.answers.recv_timeout(CLOSE_WAIT).is_ok();
        match status.code() {
            _ if trailing => Err(error("the gateway wrote a line no request asked for")),
            Some(0) => Ok(()),
            Some(1) if self.reported_loss => Ok(()),
            _ => Err(error(format!("the gateway ended with {status}"))),
        }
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

fn spawn(work: impl FnOnce() + Send + 'static) -> Result<(), ProviderError> {
    let spawned = thread::Builder::new()
        .name("portable-conformance".to_owned())
        .spawn(work);
    spawned.map(drop).map_err(|cause| failed("a thread", cause))
}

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

/// `finish` waits up to [`COMMAND_WAIT`] for the child to exit, then up to [`CLOSE_WAIT`] in all for both streams,
/// which detached threads read. If a grandchild keeps a stream open past the shared deadline, `finish` returns an
/// empty buffer for that stream.
fn finish(command: &mut Command) -> Result<Output, ProviderError> {
    fn collect(
        pipe: Option<impl Read + Send + 'static>,
    ) -> Result<Receiver<Vec<u8>>, ProviderError> {
        let (sender, collected) = mpsc::channel();
        spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            let _ = sender.send(bytes);
        })?;
        Ok(collected)
    }
    let child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = child.map_err(|cause| failed("a child", cause))?;
    let (stdout, stderr) = (collect(child.stdout.take()), collect(child.stderr.take()));
    let status = wait_for(&mut child, COMMAND_WAIT)?;
    let deadline = Instant::now() + CLOSE_WAIT;
    let read = |collected: Receiver<Vec<u8>>| {
        let left = deadline.saturating_duration_since(Instant::now());
        collected.recv_timeout(left).unwrap_or_default()
    };
    Ok(Output {
        status,
        stdout: read(stdout?),
        stderr: read(stderr?),
    })
}

fn sha256(path: &Path) -> Result<String, ProviderError> {
    let file =
        std::fs::File::open(path).map_err(|cause| failed(&path.display().to_string(), cause))?;
    let mut command = Command::new("sha256sum");
    let ran = finish(command.stdin(file))?;
    let digest = (ran.stdout.get(..64))
        .filter(|digest| ran.status.success() && digest.iter().all(u8::is_ascii_hexdigit));
    let digest = digest.ok_or_else(|| error("sha256sum printed no digest"))?;
    Ok(String::from_utf8_lossy(digest).to_ascii_lowercase())
}

fn usable_root(root: &Path, user: u32, what: &str) -> Result<PathBuf, ProviderError> {
    let shown = root.display();
    let unusable = |why: String| error(format!("{what} {shown} is unusable: {why}"));
    let resolved = std::fs::canonicalize(root).map_err(|cause| unusable(cause.to_string()))?;
    if !resolved.is_dir() {
        return Err(unusable("it is not a directory".to_owned()));
    }
    for directory in resolved.ancestors() {
        let metadata = std::fs::metadata(directory).map_err(|cause| unusable(cause.to_string()))?;
        let (owner, mode, shown) = (metadata.uid(), metadata.mode(), directory.display());
        if owner != user && owner != 0 {
            return Err(unusable(format!("{shown} is owned by uid {owner}")));
        }
        if mode & 0o022 != 0 && mode & 0o1000 == 0 {
            let mode = mode & 0o7777;
            return Err(unusable(format!("others may write {shown}, mode {mode:o}")));
        }
    }
    Ok(resolved)
}

/// `Scratch::new` accepts the temporary directory only if it satisfies `usable_root` for the scratch directory's UID.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, ProviderError> {
        static MADE: AtomicU64 = AtomicU64::new(0);
        let nanos =
            (SystemTime::now().duration_since(UNIX_EPOCH)).map_or(0, |since| since.subsec_nanos());
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("portable-conformance-{}-{nanos}-{made}", std::process::id());
        let parent = std::fs::canonicalize(std::env::temp_dir());
        let parent = parent.map_err(|cause| failed("the temporary directory", cause))?;
        let path = parent.join(name);
        let mut directory = std::fs::DirBuilder::new();
        (directory.mode(0o700).create(&path))
            .map_err(|cause| failed("the scratch directory", cause))?;
        let made = std::fs::symlink_metadata(&path);
        let made = made.map_err(|cause| failed("the scratch directory", cause));
        match made.and_then(|made| usable_root(&parent, made.uid(), "the temporary directory")) {
            Ok(_) => Ok(Self(path)),
            Err(cause) => {
                let _ = std::fs::remove_dir(&path);
                Err(cause)
            }
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
