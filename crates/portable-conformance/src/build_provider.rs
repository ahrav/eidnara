//! The real-build provider: [`BuildProvider`] runs the suite against a build started as child processes, and links
//! neither the internal client nor the daemon.
//!
//! Every child gets the caller's environment alone and the data root's real path, since the product refuses a path
//! with a symbolic link; a root the product would refuse (a directory at or above it owned by another user, or
//! writable by others without the sticky bit) or one that holds a managed directory already is refused up front.
//! One provider serves one run: one daemon, started by the first `open` with standard input closed and ready once
//! `search status` leaves `store_starting`, a directory and fresh workspace ids for each case, and the daemon started
//! again behind a case that took it down. A daemon it did not start is left alone. [`BuildProvider::stop`] and the
//! drop, a panic's unwinding among the ways, run `stop`; a process that ends without unwinding leaves the daemon,
//! which `eidnara-host stop` under the data root ends.
//!
//! Each gateway is one `gateway` child. The provider writes the suite's line itself, since the client transport
//! rewrites request ids and never writes a refused line. A gateway that answered for a lost daemon exits with
//! status 1; a later Find or Read on it answers `unavailable`, as the client does once a gateway's output ends, and a
//! later Bind starts a new one. Seeding writes the marker file once and runs the seeding mode with the statement cut
//! into parts of at most 131,071 bytes, the Linux bound of one argument, each behind its own `--seed`; the parts
//! together stay under the system's bound of all arguments, 2 MiB with the default stack. A memory's key is the
//! object id of its first write. A Bind or a seed refused with a retryable word is sent again for ten seconds, the
//! window of the daemon crate's seed helper, since the daemon counts a closed connection for some milliseconds; a
//! seed whose outcome is unknown is sent again under the same key, and fails at the same unknown word twice in a row.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Answer, BindAnswer, BindBody, BindRequest, CLIENT_GRACE_MS, Coverage, FindAnswer, FindBody,
    FindRequest, MAX_LINE_BYTES, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal,
    SourceReport, decode_answer,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::provider::{
    Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};

const DATA_ROOT_VARIABLE: &str = "XDG_DATA_HOME";
/// The product's managed directory under the data root, and the seeding mode's marker file in it.
const MANAGED_DIR: &str = "eidnara";
const SEEDING_MARKER: &str = "portable-seeding.marker";
const MAX_ARGUMENT_BYTES: usize = 131_071;
/// The words of the portable gateway's `SeedError` display, behind the seeding mode's prefix, that name a refusal
/// by its word and an unknown outcome by its code.
const SEED_REFUSED: &str = "seeding refused with ";
const SEED_UNKNOWN: &str = "seeding outcome unknown (";
/// The bound of a lifecycle command, a seed and a status read; `start` bounds its own work at 60 s.
const COMMAND_WAIT: Duration = Duration::from_secs(90);
/// The bound of the store's readiness and of a Bind's answer.
const READY_WAIT: Duration = Duration::from_secs(60);
const RESEND_WINDOW: Duration = Duration::from_secs(10);
const RESEND_PAUSE: Duration = Duration::from_millis(20);
/// The bound of a gateway's exit behind the close of its input.
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// The most sends of one seed whose unknown word keeps changing.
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
    /// Every workspace id stated over the provider's life.
    stated: HashSet<String>,
    store: Store,
}

/// One case's scan bound, gateways, workspaces by id and memories by key.
#[derive(Default)]
struct Store {
    scan_bound: Option<u32>,
    gateways: HashMap<String, Gateway>,
    workspaces: HashMap<String, Stated>,
    memories: HashMap<String, Kept>,
}

/// A workspace as its statement names it, which every seed of its memory repeats.
#[derive(Serialize)]
struct Stated {
    workspace: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    directory: Option<String>,
    existing_project: bool,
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
        let unpacked = scratch.0.join("build");
        std::fs::create_dir(&unpacked).map_err(|cause| failed("the build directory", cause))?;
        let unpack = "base32 -d -- \"$0\" > \"$1/../build.tar.xz\" && tar -xJf \"$1/../build.tar.xz\" -C \"$1\"";
        let unpack = [
            "-c".as_ref(),
            unpack.as_ref(),
            build_file.as_os_str(),
            unpacked.as_os_str(),
        ];
        succeeded(Command::new("sh").args(unpack))?;
        let payload = unpacked.join(payload_dir);
        let manifest = std::fs::read(payload.join("payload-manifest.json"));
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
        let user = std::fs::metadata(&scratch.0)
            .map_err(|cause| failed("the scratch directory", cause))?;
        let data_root = usable_root(data_root, user.uid())?;
        if data_root.join(MANAGED_DIR).exists() {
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
    /// The launcher with `args`, standard input closed, the caller's environment alone and the data root.
    fn command<S: AsRef<OsStr>>(&self, args: &[S]) -> Command {
        let mut command = Command::new(&self.launch.launcher);
        let env = self.launch.env.iter().map(|(name, value)| (name, value));
        command
            .args(args)
            .stdin(Stdio::null())
            .env_clear()
            .envs(env);
        command.env(DATA_ROOT_VARIABLE, &self.data_root);
        command
    }

    /// Runs a lifecycle command to its end and returns its JSON line, which must say `ok` and the state `state`.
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

    /// Polls `search status` until it no longer reads `store_starting`.
    fn wait_ready(&self) -> Result<(), ProviderError> {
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
    }

    /// Ends the open case's gateways; a close that fails here fails no case, since the case has ended.
    fn end_case(&mut self) {
        for (_, gateway) in self.store.gateways.drain() {
            let _ = gateway.close();
        }
    }

    /// Writes the seeding mode's marker file once, into the managed directory the daemon made.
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
        let mut statement = json!(stated);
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

    /// Sends `line` on the gateway `name` and waits at most `wait` for its answer: `None` where the gateway ended
    /// for a lost daemon first. The gateway starts at its first call, and with `restart_ended` again once it has
    /// ended for a lost daemon.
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
        if answer.is_none() {
            gateway.lost()?;
        }
        Ok(answer)
    }

    /// Takes out the memory kept under `key` whose latest revision is `revision`.
    fn take(&mut self, key: &str, revision: u64) -> Result<Kept, ProviderError> {
        (self.store.memories.remove(key))
            .filter(|kept| kept.head.revision == revision)
            .ok_or_else(|| error("no memory is stored under that pair"))
    }
}

/// Whether the refusal `word` is one the contract marks retryable.
fn retryable(word: &str) -> bool {
    serde_json::from_value::<Refusal>(json!(word)).is_ok_and(Refusal::retryable)
}

/// `text` cut into parts of at most [`MAX_ARGUMENT_BYTES`], each at a character boundary; the seeding mode joins
/// them.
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
                let stated = Stated {
                    workspace: workspace.clone(),
                    directory: directory.clone(),
                    existing_project: *existing_project,
                };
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
            let refused =
                matches!(&answer.body, BindBody::Refused { refusal, .. } if refusal.retryable());
            if !(refused && self.ready && Instant::now() < deadline) {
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
        match self.store.gateways.remove(gateway) {
            Some(gateway) => gateway.close(),
            None => Ok(()),
        }
    }
}

/// An answer line decoded with the contract's open decoding, which must encode back to the line's JSON value, so
/// that a member or a word the decoding drops still fails the case.
fn decoded<T: Answer + Serialize>(line: &[u8]) -> Result<T, ProviderError> {
    let answer: T =
        decode_answer(line).ok_or_else(|| error("the gateway's answer does not decode"))?;
    let kept = serde_json::to_value(&answer).ok() == serde_json::from_slice(line).ok();
    kept.then_some(answer)
        .ok_or_else(|| error("the gateway's answer holds what its decoding does not keep"))
}

/// One `gateway` child: a writer thread that owns its input, a reader thread that queues each answer line until
/// the output ends. Neither thread blocks the provider, so every wait is bounded.
struct Gateway {
    child: Child,
    /// The writer's queue; dropping it closes the gateway's input.
    lines: Option<SyncSender<Vec<u8>>>,
    answers: Receiver<Vec<u8>>,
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
        let (sender, answers) = mpsc::channel();
        let gateway = Self {
            child,
            lines: Some(lines),
            answers,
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
                match output.by_ref().take(bound).read_until(b'\n', &mut line) {
                    Ok(_) if line.ends_with(b"\n") && sender.send(line).is_ok() => {}
                    // An empty line, which no answer is, marks one over the bound.
                    Ok(read) if read as u64 == bound => {
                        let _ = sender.send(Vec::new());
                        return;
                    }
                    _ => return,
                }
            }
        })?;
        Ok(gateway)
    }

    /// Hands `line` to the writer and waits at most `wait` for the answer line: `None` where the output ended
    /// first. At the bound the gateway ends, as the provider interface asks.
    fn exchange(&mut self, line: &[u8], wait: Duration) -> Result<Option<Vec<u8>>, ProviderError> {
        // Only a gateway that answered each line before gets another, so a full slot is a writer still blocked.
        if let Some(Err(mpsc::TrySendError::Full(_))) =
            (self.lines.as_ref()).map(|lines| lines.try_send(line.to_vec()))
        {
            let _ = self.child.kill();
            return Err(error("the gateway does not read its input"));
        }
        let answer = self.answers.recv_timeout(wait);
        if !matches!(answer, Ok(ref line) if !line.is_empty()) {
            self.lines = None;
        }
        match answer {
            Ok(answer) if answer.is_empty() => {
                let _ = self.child.kill();
                Err(error("the gateway's answer line passes MAX_LINE_BYTES"))
            }
            Ok(answer) => Ok(Some(answer)),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                let waited = wait.as_millis();
                Err(error(format!("no answer within {waited} ms")))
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

    /// Closes the input and reaps the gateway, which must end with status 0 at the end of its input, or with 1 for a
    /// lost daemon, within [`CLOSE_WAIT`]; one that does not is killed.
    fn close(mut self) -> Result<(), ProviderError> {
        self.lines = None;
        let status = wait_for(&mut self.child, CLOSE_WAIT)?;
        match status.code() {
            Some(0 | 1) => Ok(()),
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

/// Runs `work` on a thread of its own; a thread the system refuses is an error, not a panic, since a provider's drop
/// runs this path while a panic unwinds.
fn spawn(work: impl FnOnce() + Send + 'static) -> Result<(), ProviderError> {
    let spawned = thread::Builder::new()
        .name("portable-conformance".to_owned())
        .spawn(work);
    spawned.map(drop).map_err(|cause| failed("a thread", cause))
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

/// Runs `command` to its end within [`COMMAND_WAIT`]. The output is read on threads the wait does not join, so that
/// a grandchild holding a pipe open, as a detached daemon could, does not hold the run.
fn finish(command: &mut Command) -> Result<Ran, ProviderError> {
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
    let read =
        |collected: Receiver<Vec<u8>>| collected.recv_timeout(CLOSE_WAIT).unwrap_or_default();
    Ok(Ran {
        status,
        stdout: read(stdout?),
        stderr: read(stderr?),
    })
}

/// The standard output of `command`, run with standard input closed, which must succeed.
fn succeeded(command: &mut Command) -> Result<Vec<u8>, ProviderError> {
    let ran = finish(command.stdin(Stdio::null()))?;
    if ran.status.success() {
        return Ok(ran.stdout);
    }
    let name = command.get_program().to_string_lossy();
    let said = String::from_utf8_lossy(&ran.stderr);
    let (status, said) = (ran.status, said.trim());
    Err(error(format!("{name} ended with {status}: {said}")))
}

/// The SHA-256 of the file at `path` in lowercase hex, from `sha256sum` reading the file on its standard input, so
/// that no file name reaches its output.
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

/// The real path of `root`, where it and every directory above it is owned by `user` or root and is not writable by
/// group or others unless sticky, as the product requires of its data root.
fn usable_root(root: &Path, user: u32) -> Result<PathBuf, ProviderError> {
    let shown = root.display();
    let unusable = |why: String| error(format!("the data root {shown} is unusable: {why}"));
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
