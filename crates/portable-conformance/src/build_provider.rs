//! The real-build provider: [`BuildProvider`] runs the suite against a build started as child processes, and links
//! neither the internal client nor the daemon.
//!
//! Every child of the launcher gets the caller's environment alone and the data root's real path, since the product
//! refuses a path with a symbolic link. Before startup, the provider takes a lock on the data root for its life and
//! rejects a data root that contains a managed directory or has a directory at or above it that a user other than
//! the running one and root owns or that its group or others can write with the sticky bit clear. One provider
//! serves one run with one daemon, which the first `open` starts with standard input closed. The daemon is ready
//! when `search status` leaves `store_starting` with its status record and status 0, or the terminal record
//! `unavailable` and status 1. Each case gets its own directory and fresh
//! workspace IDs. If a case stops the daemon, the next `open` restarts it. A daemon that `start` reports
//! `already_running` at the provider's first start stays running. [`BuildProvider::stop`] and the provider's `Drop`
//! implementation both run `stop`, the latter also while a panic unwinds; a process that ends without unwinding
//! leaves the daemon running, which `eidnara-host stop` under the data root ends.
//!
//! The provider makes its scratch directory private to the running user and addresses it, a launcher and a build
//! file by path. A process of the same user that replaces an entry between two of the provider's steps is outside
//! its model, as it is outside the suite's, which runs a build that user chose. The provider reads the running user
//! from `/proc/self`, so it needs the process file system, and a child's standard error past 1 MiB comes back empty.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    Answer, BindAnswer, BindBody, BindReply, BindRequest, CLIENT_GRACE_MS, Client, Coverage,
    DEADLINE_MS, FindAnswer, FindBody, FindRequest, Gap, MAX_LINE_BYTES, ReadAnswer, ReadBody,
    ReadOutcome, ReadRequest, Refusal, Reply, Request, SourceReport, decode_answer, decode_request,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::provider::{
    Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};
use crate::through_client::{Echoes, Route, Routes, restore};

const DATA_ROOT_VARIABLE: &str = "XDG_DATA_HOME";
const MANAGED_DIR: &str = "eidnara";
const SEEDING_MARKER: &str = "portable-seeding.marker";
const MAX_ARGUMENT_BYTES: usize = 131_071;
const MAX_MANIFEST_BYTES: u64 = 1 << 20;
const MAX_OUTPUT_BYTES: u64 = 1 << 20;
const SEED_REFUSED: &str = "seeding refused with ";
const SEED_UNKNOWN: &str = "seeding outcome unknown (";
/// The bound of a lifecycle command, a seed and a status read; `start` bounds its own work at 60 s.
const COMMAND_WAIT: Duration = Duration::from_secs(90);
const READY_WAIT: Duration = Duration::from_secs(60);
const RESEND_WINDOW: Duration = Duration::from_secs(10);
const RESEND_PAUSE: Duration = Duration::from_millis(20);
const CLOSE_WAIT: Duration = Duration::from_secs(10);
const MAX_UNKNOWN_RESENDS: usize = 8;

/// How a build is started: the launcher's path, the arguments `start` takes after its name, and the environment
/// every child runs with beside the data root variable.
#[derive(Debug, Clone, Default)]
pub struct Launch {
    /// The launcher, which every command runs by this path, so it must stay unchanged for the provider's life.
    pub launcher: PathBuf,
    pub start_args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
}

/// The provider over a build started as child processes; the module documentation states its rules.
pub struct BuildProvider {
    launch: Launch,
    data_root: PathBuf,
    /// The lock on the data root, held for the provider's life.
    _lease: std::fs::File,
    identity: String,
    /// Whether `identity` is the launcher's own digest, which each start checks again.
    direct: bool,
    scratch: Scratch,
    /// Whether a `stop` is owed: set ahead of each `start`, cleared by a `stop` that reads `stopped`.
    running: bool,
    /// Whether the daemon is up with its store ready, so that `open` starts no other.
    ready: bool,
    marked: bool,
    cases: u64,
    puts: u64,
    stated: HashSet<String>,
    store: Store,
    /// Prototype of an outside seat: whether each gateway's pipes are held by the contract crate's client, which
    /// then writes every request a client can send; the steps by route; and the lines the client wrote for the
    /// last such request.
    clients: bool,
    routes: Routes,
    wrote: u64,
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
    /// A provider that starts `launch` under `data_root`; a bare launcher name resolves against the working
    /// directory, and the build identity is the SHA-256 of the launcher's bytes hashed here, which each start checks
    /// again. Both constructors fail where the data root, the temporary directory or a directory above either breaks
    /// the product's ownership and mode rule, and where the data root holds a managed directory.
    pub fn new(mut launch: Launch, data_root: &Path) -> Result<Self, ProviderError> {
        let launcher = std::path::absolute(&launch.launcher);
        launch.launcher = launcher.map_err(|cause| failed("the launcher's path", cause))?;
        regular(&launch.launcher, "the launcher")?;
        let scratch = Scratch::new()?;
        let identity = sha256(&launch.launcher)?;
        let mut provider = Self::with(launch, data_root, identity, scratch)?;
        provider.direct = true;
        Ok(provider)
    }

    /// A provider over a release's build file, the base32 text of a `tar.xz`. It decodes the file with `base32 -d`,
    /// unpacks the archive into a temporary directory and starts the launcher at `launcher` there with the payload
    /// directory at `payload_dir` there and the payload manifest's digest, the SHA-256 of its
    /// `payload-manifest.json` without one trailing newline. Both paths are relative with normal components alone,
    /// and with their links resolved name a regular file, a directory and, in it, a manifest of at most 1 MiB inside
    /// the archive. The build identity is the SHA-256 of the build file, read from the copy the provider unpacks.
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
        let copy = scratch.path.join("build.base32");
        regular(build_file, "the build file")?;
        // The opened file is checked again, since the path may have changed since.
        let input =
            std::fs::File::open(build_file).and_then(|file| match file.metadata()?.is_file() {
                true => Ok(file),
                false => Err(std::io::Error::other("it is no longer a regular file")),
            });
        let staged = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&copy);
        (input.and_then(|mut input| {
            staged.and_then(|mut copy| std::io::copy(&mut input, &mut copy))
        }))
        .map_err(|cause| failed("the build file's copy", cause))?;
        let identity = sha256(&copy)?;
        let unpacked = scratch.path.join("build");
        std::fs::create_dir(&unpacked).map_err(|cause| failed("the build directory", cause))?;
        let unpack = "base32 -d -- \"$0\" > \"$1/../build.tar.xz\" && tar -xJf \"$1/../build.tar.xz\" -C \"$1\"";
        let unpack = [
            "-c".as_ref(),
            unpack.as_ref(),
            copy.as_os_str(),
            unpacked.as_os_str(),
        ];
        // The unpack sees `PATH` alone, so no ambient option of tar or xz changes what it extracts.
        let mut command = Command::new("sh");
        command.args(unpack).stdin(Stdio::null()).env_clear();
        command.envs(std::env::var_os("PATH").map(|path| ("PATH", path)));
        let ran = finish(&mut command)?;
        if !ran.status.success() {
            let said = String::from_utf8_lossy(&ran.stderr);
            let said = format!("{}: {said}", ran.status);
            return Err(failed("unpacking the build file", said.trim()));
        }
        let _ = std::fs::remove_file(&copy);
        let _ = std::fs::remove_file(scratch.path.join("build.tar.xz"));
        let inside = |path: &Path, kind: fn(&std::fs::Metadata) -> bool| {
            let named = path.display();
            let real = std::fs::canonicalize(unpacked.join(path));
            let real =
                real.map_err(|cause| failed(&format!("{named} in the build file"), cause))?;
            if !real.starts_with(&unpacked) {
                return Err(error("a path in the build file leaves the archive"));
            }
            let typed = std::fs::metadata(&real).is_ok_and(|meta| kind(&meta));
            typed
                .then_some(real)
                .ok_or_else(|| error(format!("{named} has the wrong file type")))
        };
        inside(launcher, std::fs::Metadata::is_file)?;
        inside(payload_dir, std::fs::Metadata::is_dir)?;
        let manifest = inside(
            &payload_dir.join("payload-manifest.json"),
            std::fs::Metadata::is_file,
        )?;
        let payload = unpacked.join(payload_dir);
        let mut bytes = Vec::new();
        let read = std::fs::File::open(manifest).map(|file| file.take(MAX_MANIFEST_BYTES + 1));
        (read.and_then(|mut file| file.read_to_end(&mut bytes)))
            .map_err(|cause| failed("the payload manifest", cause))?;
        if bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(error("the payload manifest is over 1 MiB"));
        }
        let canonical = scratch.path.join("payload-manifest");
        let canonical_bytes = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
        let written = std::fs::write(&canonical, canonical_bytes);
        written.map_err(|cause| failed("the payload manifest", cause))?;
        let digest = sha256(&canonical)?;
        let _ = std::fs::remove_file(&canonical);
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
        let data_root = usable_root(data_root, scratch.user, "the data root")?;
        // The lock keeps a second provider off the root, so a failed start stops no daemon of another's.
        let lease =
            std::fs::File::open(&data_root).map_err(|cause| failed("the data root", cause))?;
        match lease.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => {
                return Err(error("the data root is in use by another provider"));
            }
            Err(std::fs::TryLockError::Error(cause)) => {
                return Err(failed("the data root cannot be locked", cause));
            }
        }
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
            _lease: lease,
            identity,
            direct: false,
            scratch,
            running: false,
            ready: false,
            marked: false,
            cases: 0,
            puts: 0,
            stated: HashSet::new(),
            store: Store::default(),
            clients: false,
            routes: Routes::default(),
            wrote: 0,
        })
    }

    /// Prototype of an outside seat: the same provider with the contract crate's client on each gateway's own
    /// pipes. A Bind, a Find and a Read that a rule-keeping client can send is written by that client, straight
    /// into the gateway's input, and its answer is what the client delivered from the gateway's output; every
    /// other step is written as its raw line. `ThroughClient` states the three routes.
    #[must_use]
    pub fn with_clients(mut self) -> Self {
        self.clients = true;
        self
    }

    /// The steps so far by route, in a run [`BuildProvider::with_clients`] set up.
    pub fn routes(&self) -> &Routes {
        &self.routes
    }

    /// In a run with clients, records the step's route and returns it with the request where a client takes the
    /// step.
    fn routed(
        &mut self,
        operation: &'static str,
        line: &[u8],
        extra: &Map<String, Value>,
        request: Request,
        candidates: bool,
    ) -> Option<(Route, Request)> {
        if !self.clients {
            return None;
        }
        let id = request.request_id().to_owned();
        let route = (self.routes).routed(self.cases, operation, line, extra, &id, candidates);
        (route != Route::Raw).then_some((route, request))
    }

    /// Counts a step a client took by the lines it wrote for the step's last exchange; `own` says that the client
    /// answered it with its own `unavailable`.
    fn counted(&mut self, typed: Option<&(Route, Request)>, own: bool) {
        if let Some((route, _)) = typed {
            self.routes.count(*route, self.wrote, own);
        }
    }

    /// Ends every gateway and stops the daemon the provider started, and fails where a gateway did not close cleanly
    /// or the daemon did not stop, naming both where both failed; the provider's drop does the same, and says so on
    /// standard error.
    pub fn stop(&mut self) -> Result<(), ProviderError> {
        match (self.end_case(), self.stop_daemon()) {
            (Err(ProviderError(closed)), Err(ProviderError(stopped))) => {
                Err(error(format!("{closed}; and {stopped}")))
            }
            (closed, stopped) => closed.and(stopped),
        }
    }

    fn stop_daemon(&mut self) -> Result<(), ProviderError> {
        if !self.running {
            return Ok(());
        }
        self.ready = false;
        self.lifecycle(&["stop"], "stopped")?;
        self.running = false;
        Ok(())
    }
}

impl Drop for BuildProvider {
    fn drop(&mut self) {
        if let Err(ProviderError(mut said)) = self.stop() {
            // A daemon that may still run keeps the scratch directory, which can hold the only launcher that stops it.
            if self.running {
                let (root, kept) = (
                    self.data_root.display(),
                    std::mem::take(&mut self.scratch.path),
                );
                let kept = kept.display();
                said = format!("the daemon under {root} may still run, and {kept} stays: {said}");
            }
            let _ = writeln!(std::io::stderr(), "portable-conformance: {said}");
        }
    }
}

impl BuildProvider {
    fn command<S: AsRef<OsStr>>(&self, args: &[S]) -> Command {
        let mut command = Command::new(&self.launch.launcher);
        command.args(args).stdin(Stdio::null()).env_clear();
        command.envs(self.launch.env.iter().map(|(name, value)| (name, value)));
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
        if self.direct {
            regular(&self.launch.launcher, "the launcher")?;
            if sha256(&self.launch.launcher)? != self.identity {
                return Err(error("the launcher changed after it was hashed"));
            }
        }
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

    /// A ready store answers `search status` with the lifecycle record and status 0, or `unavailable` and status 1.
    fn wait_ready(&self) -> Result<(), ProviderError> {
        let deadline = Instant::now() + READY_WAIT;
        loop {
            let ran = finish(&mut self.command(&["search", "status"]))?;
            let value: Value = serde_json::from_slice(&ran.stdout).unwrap_or_default();
            if value.is_object() && value["state"]["reason"] != "store_starting" {
                let code = ran.status.code();
                let ready = (value["kind"] == "status" && code == Some(0))
                    || (value["kind"] == "terminal"
                        && value["terminal"] == "unavailable"
                        && code == Some(1));
                let unready = || error(format!("`search status` answered {value}"));
                return ready.then_some(()).ok_or_else(unready);
            }
            if Instant::now() >= deadline {
                return Err(error("the store did not leave store_starting"));
            }
            thread::sleep(RESEND_PAUSE);
        }
    }

    /// Closes each gateway a case left open, keeping the first failure, which the next `open` or `stop` returns. The
    /// interface has no call at a case's end, so the failure names the case that left the gateway open by its
    /// number among the provider's opens.
    fn end_case(&mut self) -> Result<(), ProviderError> {
        let mut closed = Ok(());
        let case = self.cases;
        for (name, gateway) in self.store.gateways.drain() {
            let failure = gateway.close().map_err(|ProviderError(cause)| {
                failed(
                    &format!("the gateway {name:?} that case {case} of the run left open"),
                    cause,
                )
            });
            closed = closed.and(failure);
        }
        closed
    }

    fn mark(&mut self) -> Result<(), ProviderError> {
        let path = self.data_root.join(MANAGED_DIR).join(SEEDING_MARKER);
        if !self.marked {
            std::fs::write(path, b"").map_err(|cause| failed("the seeding marker", cause))?;
            self.marked = true;
        }
        Ok(())
    }

    /// Writes `write` for `workspace` through the seeding mode and returns the head it printed. A retryable refusal
    /// is sent again while the daemon is up, within [`RESEND_WINDOW`]; an unknown outcome is sent again with the same
    /// arguments, and fails at the same word twice in a row or past [`MAX_UNKNOWN_RESENDS`] resends.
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
                    if unknown.as_deref() != Some(word) && unknown_sends < MAX_UNKNOWN_RESENDS =>
                {
                    unknown = Some(word.to_owned());
                    unknown_sends += 1;
                }
                _ => return Err(failed("the seeding mode failed", said)),
            }
        }
    }

    /// Sends `line` on the gateway `name`, started at its first call and with `restart_ended` again once it ended,
    /// and waits at most `wait`: `None` where the output ended behind an answer the gateway may end behind
    /// ([`Gateway::may_end`]) and the gateway exited with a lost daemon's status 1 within that wait.
    fn call(
        &mut self,
        name: &str,
        restart_ended: bool,
        line: &[u8],
        wait: Duration,
        typed: Option<&(Route, Request)>,
    ) -> Result<Option<Vec<u8>>, ProviderError> {
        let deadline = Instant::now() + wait;
        let restart = match self.store.gateways.get_mut(name) {
            None => true,
            Some(gateway) => restart_ended && matches!(gateway.child.try_wait(), Ok(Some(_))),
        };
        if restart {
            if let Some(ended) = self.store.gateways.remove(name) {
                // A gateway ends with its input open only behind an answer that found its daemon lost.
                if !ended.may_end {
                    return Err(error("the gateway ended before its input closed"));
                }
                ended.close()?;
            }
            let mut args = vec!["gateway".to_owned()];
            if let Some(rows) = self.store.scan_bound {
                args.extend(["--scan-bound".to_owned(), rows.to_string()]);
            }
            let gateway = Gateway::start(&mut self.command(&args), self.clients)?;
            self.store.gateways.insert(name.to_owned(), gateway);
        }
        let gateway = self.store.gateways.get_mut(name).expect("started");
        let (answer, wrote) = gateway.exchange(line, wait, typed)?;
        self.wrote = wrote;
        if answer.is_none() && !gateway.may_end {
            return Err(error("the gateway's output ended before it answered"));
        }
        if answer.is_none() {
            gateway.lost(deadline)?;
        }
        Ok(answer)
    }

    fn take(&mut self, key: &str, revision: u64) -> Result<Kept, ProviderError> {
        let held = self
            .store
            .memories
            .get(key)
            .is_some_and(|kept| kept.head.revision == revision);
        (held.then(|| self.store.memories.remove(key)).flatten())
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
        let left = self.end_case();
        self.cases += 1;
        left?;
        if !self.ready {
            self.start()?;
        }
        let root = self.scratch.path.join("cases").join(self.cases.to_string());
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
                let mut stated =
                    json!({"workspace": workspace, "existing_project": existing_project});
                if let Some(directory) = directory {
                    stated["directory"] = json!(directory);
                }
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
        // Only a Bind the contract decodes is resent: a refusal of any other line is the suite's to judge.
        let valid = matches!(
            portable_contract::decode_request(&line),
            Ok(Request::Bind(_))
        );
        let typed = Request::Bind(request.request.clone());
        let typed = self.routed("bind", &line, &request.extra, typed, false);
        let deadline = Instant::now() + RESEND_WINDOW;
        loop {
            // `None`: the gateway ended for a lost daemon before it read the line, so the next pass starts a new
            // one, and `call` fails a new gateway whose output ends before it answers.
            let Some(answered) = self.call(gateway, true, &line, READY_WAIT, typed.as_ref())?
            else {
                continue;
            };
            let answer: BindAnswer = decoded(&answered)?;
            let echoed = answer.request_id.as_deref() == Some(request.request.request_id.as_str());
            // The child that answered, which `call` may have started in place of one that ended.
            let answering = self.store.gateways.get_mut(gateway).expect("called");
            let held = answering.bound;
            answering.bound |= echoed && matches!(answer.body, BindBody::Bound { .. });
            answering.may_end = false;
            let refused = echoed
                && valid
                && matches!(&answer.body, BindBody::Refused { refusal, versions: None } if refusal.retryable());
            // A refusal on a gateway whose Bind was accepted is that gateway's answer: never resent or closed.
            if held || !(refused && self.ready && Instant::now() < deadline) {
                self.counted(typed.as_ref(), false);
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
        let line = request.line();
        let typed = Request::Find(request.request.clone());
        let candidates = request.request.candidates.is_some();
        let typed = self.routed("find", &line, &request.extra, typed, candidates);
        let answered = self.call(gateway, false, &line, wait, typed.as_ref())?;
        self.counted(typed.as_ref(), answered.is_none());
        if let Some(answered) = answered {
            let answer: FindAnswer = decoded(&answered)?;
            // A gateway finds its daemon lost only while the provider holds the daemon down.
            let lost = !self.ready
                && matches!(&answer.body, FindBody::Found { sources, .. }
                if sources.iter().any(|report| matches!(report.coverage, Coverage::Unavailable
                    | Coverage::Partial { gap: Gap::Deadline | Gap::ReadInterrupted, .. })));
            self.store
                .gateways
                .get_mut(gateway)
                .expect("called")
                .may_end = lost;
            return Ok(answer);
        }
        self.routes.unavailable += u64::from(typed.is_some());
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
        let line = request.line();
        let typed = Request::Read(request.request.clone());
        let typed = self.routed("read", &line, &request.extra, typed, false);
        let answered = self.call(gateway, false, &line, wait, typed.as_ref())?;
        self.counted(typed.as_ref(), answered.is_none());
        if let Some(answered) = answered {
            let answer: ReadAnswer = decoded(&answered)?;
            let lost =
                !self.ready && matches!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
            self.store
                .gateways
                .get_mut(gateway)
                .expect("called")
                .may_end = lost;
            return Ok(answer);
        }
        self.routes.unavailable += u64::from(typed.is_some());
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
    /// `may_end` that the last answer found the daemon lost, an unavailable source or Read or a Find cut short
    /// while the provider holds its daemon down, behind which the gateway may end with status 1; `bound` that its
    /// Bind was accepted.
    may_end: bool,
    bound: bool,
    /// In a run with clients, the contract crate's client on this gateway's own pipes.
    typed: Option<Typed>,
}

/// The contract crate's client on a gateway's pipes, beside the provider's raw lines.
struct Typed {
    client: Client,
    written: Arc<Passed>,
    /// Set ahead of a raw line: the reader then hands the next answer line to the provider, not to the client.
    raw: Arc<AtomicBool>,
}

/// What the client's writer has written into the gateway's input.
#[derive(Default)]
struct Passed {
    lines: AtomicU64,
    /// The request id of the last line written that decodes as a request.
    last_id: Mutex<Option<String>>,
}

/// The client's writer: the gateway's input, with a record of each line that passes.
struct Recording {
    to: std::fs::File,
    line: Vec<u8>,
    written: Arc<Passed>,
}

impl Write for Recording {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let passed = self.to.write(bytes)?;
        self.line.extend_from_slice(&bytes[..passed]);
        while let Some(end) = self.line.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.line.drain(..=end).collect();
            self.written.lines.fetch_add(1, Ordering::SeqCst);
            if let Ok(request) = decode_request(&line) {
                let mut last =
                    (self.written.last_id.lock()).unwrap_or_else(PoisonError::into_inner);
                *last = Some(request.request_id().to_owned());
            }
        }
        Ok(passed)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.to.flush()
    }
}

/// How a request through the client ended with no answer.
enum Unanswered {
    /// The gateway's output had ended, or ended while the request was pending.
    Ended,
    /// No answer came within the client's wait.
    Late,
    Unoffered,
}

/// The line of an answer the client delivered, under the case's request id where the client paired it.
fn relayed<A: Echoes + Serialize>(
    mut answer: A,
    route: Route,
    written_id: Option<&str>,
    id: &str,
) -> Result<Vec<u8>, Unanswered> {
    restore(&mut answer, route, written_id, id);
    let mut line = serde_json::to_vec(&answer).map_err(|_| Unanswered::Late)?;
    line.push(b'\n');
    Ok(line)
}

impl Gateway {
    fn start(command: &mut Command, clients: bool) -> Result<Self, ProviderError> {
        let child = (command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()))
        .spawn();
        let mut child = child.map_err(|cause| failed("a gateway", cause))?;
        let input = child.stdin.take().expect("standard input is piped");
        let mut input = std::fs::File::from(OwnedFd::from(input));
        let output = child.stdout.take().expect("standard output is piped");
        let (lines, queue) = mpsc::sync_channel::<Vec<u8>>(1);
        let (sender, answers) = mpsc::sync_channel(1);
        // The client writes into the gateway's own input and reads the gateway's own answer lines, which the
        // reader thread below passes on byte for byte.
        let piped = |cause: std::io::Error| failed("a client's pipes", cause);
        let (mut to_client, typed) = if clients {
            let (from_gateway, to_client) = std::io::pipe().map_err(piped)?;
            let (written, raw) = (
                Arc::new(Passed::default()),
                Arc::new(AtomicBool::new(false)),
            );
            let writer = Recording {
                to: input.try_clone().map_err(piped)?,
                line: Vec::new(),
                written: Arc::clone(&written),
            };
            let client = Client::new(BufReader::new(from_gateway), writer).map_err(piped)?;
            let typed = Typed {
                client,
                written,
                raw: Arc::clone(&raw),
            };
            (Some((to_client, raw)), Some(typed))
        } else {
            (None, None)
        };
        let gateway = Self {
            child,
            lines: Some(lines),
            answers,
            may_end: false,
            bound: false,
            typed,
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
                // An unterminated last line shorter than `bound` is an answer; one of `bound` bytes is not.
                let over =
                    matches!(read, Ok(read) if read as u64 == bound) && !line.ends_with(b"\n");
                let ended = matches!(read, Ok(0) | Err(_));
                if ended {
                    return;
                }
                // A line no raw request waits for is the client's, which keeps its own rules on it.
                if let Some((to_client, raw)) = &mut to_client
                    && !raw.swap(false, Ordering::SeqCst)
                {
                    if to_client.write_all(&line).is_err() {
                        return;
                    }
                    continue;
                }
                if sender.send((!over).then_some(line)).is_err() || over {
                    return;
                }
            }
        })?;
        Ok(gateway)
    }

    /// Sends `request` through the client and returns the line of the answer it delivered, or how it ended with
    /// none, and the lines the client wrote for it.
    fn through(
        typed: &mut Typed,
        route: Route,
        request: &Request,
        wait: Duration,
    ) -> (Result<Vec<u8>, Unanswered>, u64) {
        let before = typed.written.lines.load(Ordering::SeqCst);
        let id = request.request_id();
        let last = |typed: &Typed| {
            (typed.written.last_id.lock())
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        };
        let outcome = match request.clone() {
            Request::Bind(bind) => match typed.client.bind(bind, wait) {
                BindReply::Answer(answer) => relayed(answer, route, last(typed).as_deref(), id),
                BindReply::Unavailable => Err(Unanswered::Ended),
                BindReply::NoAnswer => Err(Unanswered::Late),
                BindReply::UnofferedVersion => Err(Unanswered::Unoffered),
            },
            Request::Find(find) => match typed.client.find(find) {
                Reply::Answer(answer) => relayed(answer, route, last(typed).as_deref(), id),
                Reply::Unavailable if typed.client.take_end() => Err(Unanswered::Ended),
                Reply::Unavailable => Err(Unanswered::Late),
            },
            Request::Read(read) => match typed.client.read(read) {
                Reply::Answer(answer) => relayed(answer, route, last(typed).as_deref(), id),
                Reply::Unavailable if typed.client.take_end() => Err(Unanswered::Ended),
                Reply::Unavailable => Err(Unanswered::Late),
            },
        };
        let wrote = typed.written.lines.load(Ordering::SeqCst) - before;
        (outcome, wrote)
    }

    /// Hands `line` to the writer and waits at most `wait` for the answer line: `None` where the output ended first.
    /// A line queued before the send, a full writer queue, an oversized answer or a timeout ends the gateway. With
    /// `typed`, the gateway's client sends the request in the line's place, and the second value counts the lines
    /// it wrote.
    fn exchange(
        &mut self,
        line: &[u8],
        wait: Duration,
        typed: Option<&(Route, Request)>,
    ) -> Result<(Option<Vec<u8>>, u64), ProviderError> {
        // A request a client can send goes to the client also behind the gateway's end, where the client answers it.
        if let (Some(held), Some((route, request))) = (self.typed.as_mut(), typed) {
            let (outcome, wrote) = Self::through(held, *route, request, wait);
            let failure = match outcome {
                Ok(answer) => return Ok((Some(answer), wrote)),
                Err(Unanswered::Ended) => None,
                // A Bind with no answer ends the client's gateway; one whose process has exited ended first.
                Err(Unanswered::Late) if matches!(self.child.try_wait(), Ok(Some(_))) => None,
                Err(Unanswered::Late) => Some("no answer within the client's wait"),
                Err(Unanswered::Unoffered) => {
                    Some("the client's own outcome: an unoffered version")
                }
            };
            self.lines = None;
            let Some(failure) = failure else {
                return Ok((None, wrote));
            };
            let _ = self.child.kill();
            return Err(error(failure));
        }
        let Some(lines) = &self.lines else {
            return Ok((None, 0));
        };
        if let Some(held) = &self.typed {
            held.raw.store(true, Ordering::SeqCst);
        }
        // Only a gateway that answered each line before gets another, so a full slot is a writer still blocked.
        let failure = if self.answers.try_recv().is_ok() {
            "the gateway wrote a line no request asked for".to_owned()
        } else if let Err(mpsc::TrySendError::Full(_)) = lines.try_send(line.to_vec()) {
            "the gateway does not read its input".to_owned()
        } else {
            match self.answers.recv_timeout(wait) {
                Ok(Some(answer)) => return Ok((Some(answer), 0)),
                Ok(None) => "the gateway's answer line passes MAX_LINE_BYTES".to_owned(),
                Err(RecvTimeoutError::Disconnected) => {
                    self.lines = None;
                    return Ok((None, 0));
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

    /// Reaps a gateway whose output ended by `deadline`, which must have exited with status 1, a lost daemon's.
    fn lost(&mut self, deadline: Instant) -> Result<(), ProviderError> {
        let status = wait_for(
            &mut self.child,
            deadline.saturating_duration_since(Instant::now()),
        )?;
        match status.code() {
            Some(1) => Ok(()),
            _ => Err(error(format!("the gateway ended with {status}"))),
        }
    }

    /// Closes the input and reaps the gateway within [`CLOSE_WAIT`]: status 0, or 1 where `may_end` is set, and
    /// then the end of its output within [`CLOSE_WAIT`] with no line behind the last answer.
    fn close(mut self) -> Result<(), ProviderError> {
        // The client's writer holds the gateway's input open beside the raw writer's.
        self.typed = None;
        self.lines = None;
        let surplus = || error("the gateway wrote a line no request asked for");
        // A line queued already was written with no request pending; the gateway's drop ends it.
        if self.answers.try_recv().is_ok() {
            return Err(surplus());
        }
        let status = wait_for(&mut self.child, CLOSE_WAIT)?;
        if !(status.code() == Some(0) || status.code() == Some(1) && self.may_end) {
            return Err(error(format!("the gateway ended with {status}")));
        }
        match self.answers.recv_timeout(CLOSE_WAIT) {
            Err(RecvTimeoutError::Disconnected) => Ok(()),
            Ok(_) => Err(surplus()),
            Err(RecvTimeoutError::Timeout) => {
                Err(error("the gateway's output stayed open behind its exit"))
            }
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

/// `finish` waits up to [`COMMAND_WAIT`] for the child, then up to [`CLOSE_WAIT`] for both streams on detached
/// threads, which keep [`MAX_OUTPUT_BYTES`] of each and drain the rest. A standard output past that bound or still
/// open at that wait, held by a grandchild, fails; a standard error then comes back empty.
fn finish(command: &mut Command) -> Result<Output, ProviderError> {
    fn collect(
        pipe: Option<impl Read + Send + 'static>,
    ) -> Result<Receiver<Option<Vec<u8>>>, ProviderError> {
        let (sender, collected) = mpsc::channel();
        spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe
                    .by_ref()
                    .take(MAX_OUTPUT_BYTES + 1)
                    .read_to_end(&mut bytes);
                let _ = std::io::copy(&mut pipe, &mut std::io::sink());
            }
            let _ = sender.send((bytes.len() as u64 <= MAX_OUTPUT_BYTES).then_some(bytes));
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
    let read = |collected: Receiver<Option<Vec<u8>>>| {
        let left = deadline.saturating_duration_since(Instant::now());
        match collected.recv_timeout(left) {
            Ok(Some(bytes)) => Ok(bytes),
            Ok(None) => Err(error(format!(
                "a child's output passes {MAX_OUTPUT_BYTES} bytes"
            ))),
            Err(_) => Err(error("a child's output stayed open behind its exit")),
        }
    };
    Ok(Output {
        status,
        stdout: read(stdout?)?,
        stderr: read(stderr?).unwrap_or_default(),
    })
}

/// Refuses a path that is no regular file before anything opens it, so a FIFO cannot hold the caller.
fn regular(path: &Path, what: &str) -> Result<(), ProviderError> {
    let meta = std::fs::metadata(path).map_err(|cause| failed(what, cause))?;
    (meta.is_file().then_some(())).ok_or_else(|| error(format!("{what} is not a regular file")))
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

/// The provider's own directory, made under the temporary directory once that passes `usable_root` for the running
/// user, who must then own it.
struct Scratch {
    path: PathBuf,
    user: u32,
}

impl Scratch {
    fn new() -> Result<Self, ProviderError> {
        static MADE: AtomicU64 = AtomicU64::new(0);
        let nanos =
            (SystemTime::now().duration_since(UNIX_EPOCH)).map_or(0, |since| since.subsec_nanos());
        let count = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!(
            "portable-conformance-{}-{nanos}-{count}",
            std::process::id()
        );
        // `/proc/self` is owned by the process's effective user.
        let user =
            std::fs::metadata("/proc/self").map_err(|cause| failed("the running user", cause));
        let user = user?.uid();
        let path = usable_root(&std::env::temp_dir(), user, "the temporary directory")?.join(name);
        let mut directory = std::fs::DirBuilder::new();
        (directory.mode(0o700).create(&path))
            .map_err(|cause| failed("the scratch directory", cause))?;
        let made = std::fs::symlink_metadata(&path)
            .map_err(|cause| failed("the scratch directory", cause))?;
        if !(made.is_dir() && made.uid() == user) {
            let _ = std::fs::remove_dir(&path);
            return Err(error("the scratch directory is not the running user's own"));
        }
        Ok(Self { path, user })
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
