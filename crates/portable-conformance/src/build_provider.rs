//! The provider for a real build, [`BuildProvider`].

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use portable_contract::{
    Answer, Author, BindAnswer, BindBody, BindRequest, CLIENT_GRACE_MS, CONTRACT_VERSION,
    CONTRACT_VERSION_2, Capability, CaptureAnswer, CaptureBody, CaptureOutcome, Coverage,
    DEADLINE_MS, EndAnswer, EndBody, EndOutcome, EndRequest, FindAnswer, FindBody, FindRequest,
    HOST_RECORDS_SOURCE, LeasedWork, MAX_LINE_BYTES, Operation, Part, ReachAnswer, ReachBody,
    ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody, ReadOutcome, ReadRequest,
    Refusal, Request, SourceReport, WriteAnswer, WriteBody, WriteOutcome, WriteRequest,
    decode_answer, query_terms,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::ancestry::{is_held_strictly, others_cannot_rename};
use crate::case::{Grant, Quotation, ReachEntry, of_contract, takes_form};
use crate::decoded::{StandIn, Unkept, compared};
use crate::provider::{
    DELETES_NO_PROJECT, Memory, Opened, Provider, ProviderError, Sent, SentCapture, Statement,
    StoreState, Stored, make_directory,
};
use crate::suite::judged;

const DATA_ROOT_VARIABLE: &str = "XDG_DATA_HOME";
const MANAGED_DIR: &str = "eidnara";
/// The provider's own directory in the data root.
const SCRATCH_DIR: &str = "portable-conformance";
const SEEDING_MARKER: &str = "portable-seeding.marker";
/// The daemon's lifetime lock under the data root, which its process holds exclusively by `flock` while it lives.
const LIFETIME_LOCK: &str = ".eidnara-coordination/lifetime.lock";
/// Sends the signal `$1` to the process that holds the file `$2`, of inode `$3`, open and locked so, and prints its id;
/// it ends with 3 where five passes over `/proc/locks`, 50 ms apart, name no such process: one pass can miss a line.
const SIGNAL_THE_HOLDER: &str = r#"for pass in 1 2 3 4 5; do while read -r _ kind _ mode pid at _; do [ "$kind $mode ${at##*:}" = "FLOCK WRITE $3" ] &&
for fd in /proc/"$pid"/fd/*; do [ "$fd" -ef "$2" ] && kill -s "$1" "$pid" && echo "$pid" && exit 0; done; done </proc/locks; sleep 0.05; done; exit 3"#;
const MAX_ARGUMENT_BYTES: usize = 131_071;
const MAX_MANIFEST_BYTES: u64 = 1 << 20;
const MAX_OUTPUT_BYTES: u64 = 1 << 20;
const SEED_UNKNOWN: &str = "seeding outcome unknown (";
/// The seeding mode prints a withheld reason or code as `reason_withheld` or `unavailable: reason_withheld`, so one
/// withheld word can stand for different reasons or codes across sends.
const SEED_WITHHELD: &str = "reason_withheld";
/// The bound of a lifecycle command, a seed, a status read and one run of an operator's command; `start` bounds its own
/// work at 60 s.
const COMMAND_WAIT: Duration = Duration::from_secs(90);
const READY_WAIT: Duration = Duration::from_secs(60);
const RESEND_WINDOW: Duration = Duration::from_secs(10);
const RESEND_PAUSE: Duration = Duration::from_millis(20);
/// How long a case waits for a piece that the daemon leases again: it leaves a piece whose lease ended alone for one
/// second behind the first dispatch, and for twice as long behind each further one.
const WORK_WAIT: Duration = Duration::from_secs(10);
/// How long behind its first run an operator's command is run again while it answers `pending`, as the daemon's isolation
/// tests repeat an erase on a real build. [`COMMAND_WAIT`] bounds each run, the last among them.
const PENDING_WINDOW: Duration = Duration::from_secs(60);
const PENDING_PAUSE: Duration = Duration::from_millis(250);
/// Who orders each erase and each delete, which the build stores with what it takes.
const OPERATOR: &str = "portable-conformance";
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// How long a call waits for a gateway's exit behind an answer it may end behind, ahead of the next line: the one
/// long wait of the teardown `eidnara-host` runs behind a lost daemon with its input still open, which is the host
/// runtime client's `CLIENT_SHUTDOWN_TIMEOUT` of 5 s for the close of the gateway's client, and 1 s for the steps
/// between it and the exit. The exit also waits for the writer of the gateway's log, up to 2 s in a build of this
/// source and up to 100 ms in the pinned build of release 1. No reader can hold that writer here: the provider starts
/// its gateways with standard error on the null device, which takes each line at once.
const EXIT_PROBE: Duration = Duration::from_secs(6);
const MAX_UNKNOWN_RESENDS: usize = 8;
/// What the strict reading's failure at a place says of the other reading.
const CLIENTS_READING: &str = "; a client's reading (`BuildProvider::read_as_a_client`) passes over a member that a later build adds";

/// How a build is started: the launcher's path, the arguments `start` takes after its name, and the environment
/// every child runs with beside the data root variable.
///
/// The provider runs the launcher for each of these calls and for no other, so a launcher that puts a client's program
/// in the gateway's place starts it at a `gateway` call without `--seed` and hands every other call on to the build's
/// own launcher:
///
/// - `start` with `start_args` behind it. It prints a JSON object with `ok` true and `state` `running` and ends with 0.
/// - `search status`, again and again behind a `start` that did so, until the store is ready.
/// - `gateway`, or `gateway --scan-bound <rows>` in a case that sets a scan bound, at the first call of each gateway a
///   case names, at the first behind that gateway's close, and at a Bind that decodes and is resent or finds its gateway
///   ended. It serves the contract's lines on its standard input and output, and its standard error is the null device.
/// - `gateway --seed <part>`, with a further `--seed <part>` for each further part of a long statement: one write of
///   the build's seeding mode.
/// - `workspace erase-record --workspace <id> --key <key> --operator portable-conformance`, with `--directory <dir>`
///   ahead of `--operator` for an existing project: an operator's erase of one record. It prints a JSON object with
///   `state` `done` and ends with 0. Where it prints `pending` with a `cause` in words and ends with 1, the provider sends
///   the same command again, but at the `cause` `search_projection`; so it does for up to 10 s where the last such line on standard
///   error says that the act was `refused with daemon_busy` or `daemon_unreachable`, and up to eight times where
///   it says that the act's `outcome` is `unknown`.
/// - `workspace delete-memory --workspace <id> --operator portable-conformance`: an operator's delete of one workspace's
///   memory, with the answers of an erase.
/// - `stop`, at [`BuildProvider::stop`] or else the provider's drop, behind a `start` that failed or whose store did not
///   get ready, in a case whose store goes down or restarts, and at the `open` behind a case that left the daemon paused. It prints a JSON object with `ok` true and `state`
///   `stopped`, at a restart and at a loss ahead of one with `reason` `stopped` too, and ends with 0.
///
/// Every call but that of a gateway which serves has the null device as its standard input. A call's environment is
/// `env` and `XDG_DATA_HOME`, the data root's real path, and holds nothing else, so no `PATH` unless `env` names one.
#[derive(Debug, Clone, Default)]
pub struct Launch {
    /// The launcher, which every command runs by this path, so it must stay unchanged for the provider's life.
    pub launcher: PathBuf,
    pub start_args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
}

/// The provider over a build started as child processes, on Linux. It links neither the internal client nor the
/// daemon.
///
/// It writes a case's memories by the build's seeding mode, and a memory with an `author` in that name. This source's
/// build refuses a later `correct` or `retire` of such a memory, unless it is the author's `own` or its `lineage` is
/// `eidnara_memory`. That is this build's rule and none of the contract's. It erases a memory and deletes a workspace's by
/// the build's operator commands, which the pinned build of release 1 lacks.
///
/// The data root a constructor takes is an existing directory with neither an `eidnara` nor a `portable-conformance`
/// directory in it, so one made new for each run. The running user or root owns it and every directory above it, and
/// none of them is writable by its group or others unless sticky. The write bit of the running user's own private group
/// passes here by the rule of this source's product, and the pinned build of release 1 refuses it. No directory at or above
/// it holds a `.git` entry where a case states a directory without one: that entry's project would be the directory's. With its links
/// resolved the root's path is UTF-8 and holds at most 84 bytes: the build's setup socket stands below it. The provider
/// needs the process file system at `/proc`, from which it reads the running user, and, on `PATH`, `sha256sum`, and
/// for each pause `sh`, and for a build file `sh`, `base32` and `tar` with `xz`.
///
/// Each constructor takes a lock on the data root for the provider's life, so a second provider on it is refused. The
/// first `open` starts the one daemon of the run, which is ready when `search status` leaves `store_starting` with its
/// status record and status 0, or the terminal record `unavailable` and status 1. Each case gets a directory of its
/// own and fresh workspace ids. If a case stops the daemon, the next `open` starts it again. A case's restart of the
/// store closes no gateway: it stops the daemon, which fails where it had ended by itself, and starts it again, or
/// starts it alone where the case had stopped it, and fails where none was ever started. A gateway that ends by itself
/// there fails its next call or its close. A case's pause stops the process that holds the data root's lifetime lock,
/// the daemon of this run while it lives and which `/proc/locks` names, by `SIGSTOP` through `sh`, and returns once `/proc` reports it stopped; the
/// release sends `SIGCONT`. The daemon's lifecycle record is not read. A daemon that a case left paused is let go at the next `open`, `stop` or drop,
/// ahead of its gateways' close, and stopped behind them. A daemon that `start` reports `already_running` at the provider's first start
/// fails that start and stays running. [`Launch`] lists the calls that a launcher gets.
///
/// Behind a gateway that ended with its daemon the provider answers in its place, but for a Bind that decodes, which starts
/// a new gateway once the end of the old one is seen, and for a well-formed `end`, `write` or `capture`, whose call fails. A
/// line that the contract's decoder refuses is `malformed_request`, with no `request_id` where the decoder yields none.
///
/// One provider serves one run. [`BuildProvider::stop`] ends the daemon it started, and so does its drop, also while
/// a panic unwinds; the data root stays, for its caller to remove, best behind the drop. A provider whose data root is
/// removed and made anew ahead of its drop leaves what stands there then alone.
///
/// The provider for a real build makes no directory outside the data root that its caller names, but for a project
/// directory that a caller of its `seed` places elsewhere, and unpacks the build there under `portable-conformance/`,
/// which goes with the provider's drop unless the daemon may still run. A run that a signal ends can leave its daemon
/// running. For the release's build,
/// `XDG_DATA_HOME=<data root> <data root>/portable-conformance/build/build/payload/bin/eidnara-host stop`, with the
/// data root as the absolute path that `realpath` gives for it ahead of the run, ends it. Send that again where it
/// answers `lifecycle_busy`, which stops nothing; then run the same with `status` until it reads `stopped`, and only
/// then remove the data root.
/// A run that is killed at a paused store leaves its daemon stopped by the signal, where it answers no `stop`: send `kill -CONT` to the
/// process that `/proc/locks` lists with `FLOCK`, `WRITE` and the inode of `<data root>/.eidnara-coordination/lifetime.lock`, and then that `stop`.
///
/// The provider addresses its directory, a launcher, a named program and a build file by path. A process of the same user
/// that replaces an entry between two of the provider's steps is outside its model, as it is outside the suite's, which
/// runs a build that user chose. A child's standard error past 1 MiB comes back empty.
pub struct BuildProvider {
    launch: Launch,
    data_root: PathBuf,
    identity: String,
    /// The SHA-256 of the build's own program, where it is known.
    program: Option<String>,
    /// The path of the file whose digest is `program`, which each start checks again: the one that `name_program` was given, or
    /// the launcher of an unpacked build.
    named: Option<PathBuf>,
    /// Whether `identity` is the launcher's own digest, which each start checks again.
    direct: bool,
    /// The places that a client's reading passed over; `None` under the strict reading, the default.
    passed_over: Option<Vec<String>>,
    /// How many calls the provider answered in the place of a gateway that had ended with its daemon.
    answered_in_place: usize,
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
}

#[derive(Default)]
struct Store {
    scan_bound: Option<u32>,
    /// Whether a store state stopped the running daemon and none started it again.
    is_lost: bool,
    /// Whether a store state holds the daemon paused, or no signal that was to let it go was delivered: it is owed a `SIGCONT`.
    paused: bool,
    gateways: HashMap<String, Gateway>,
    workspaces: HashMap<String, Value>,
    memories: HashMap<String, Kept>,
    offered: Vec<Part>,
}

struct Kept {
    workspace: String,
    head: Written,
    memory: Memory,
}

#[derive(PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    object_id: String,
    revision: u64,
}

/// What a provider starts from in a release manifest: the build file's path in the repository, its SHA-256, and the
/// paths of the launcher and the payload directory in its archive.
#[derive(Deserialize)]
struct Release {
    build: PinnedBuild,
}

#[derive(Deserialize)]
struct PinnedBuild {
    path: PathBuf,
    sha256: String,
    launcher: PathBuf,
    payload_dir: PathBuf,
}

fn error(text: impl Into<String>) -> ProviderError {
    ProviderError(text.into())
}

fn failed(what: &str, cause: impl std::fmt::Display) -> ProviderError {
    error(format!("{what}: {cause}"))
}

/// Lays the seeding marker down at `path` as a new file, through no link: a regular file that stands there is the
/// marker, and a link or anything else is refused.
fn lay_marker(path: &Path) -> std::io::Result<()> {
    let created = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path);
    match created {
        Err(cause) if cause.kind() == std::io::ErrorKind::AlreadyExists => {
            let stands = std::fs::symlink_metadata(path)?;
            if stands.is_file() { Ok(()) } else { Err(cause) }
        }
        created => created.map(drop),
    }
}

impl BuildProvider {
    /// A provider that starts `launch` under `data_root`; a bare launcher name resolves against the working
    /// directory, and the build identity is the SHA-256 of the launcher's bytes hashed here, which each start checks
    /// again. Every constructor fails where the data root or a directory above it breaks the product's ownership and
    /// mode rule, and where the data root holds a managed directory or a `portable-conformance` that another run left.
    ///
    /// The report's `program` is the launcher's own digest where the launcher begins as an ELF file does, so a compiled
    /// launcher that is not the build is taken for it until [`BuildProvider::name_program`] names the build's. A script is known
    /// not to be the build, so behind one the report names no program until then.
    pub fn new(mut launch: Launch, data_root: &Path) -> Result<Self, ProviderError> {
        let launcher = std::path::absolute(&launch.launcher);
        launch.launcher = launcher.map_err(|cause| failed("the launcher's path", cause))?;
        regular(&launch.launcher, "the launcher")?;
        let (data_root, scratch) = Scratch::new(data_root)?;
        let identity = sha256(&launch.launcher)?;
        let mut start = Vec::new();
        let file = std::fs::File::open(&launch.launcher);
        let read = file.and_then(|file| file.take(4).read_to_end(&mut start));
        read.map_err(|cause| failed("the launcher", cause))?;
        let mut provider = Self::with(launch, data_root, identity, scratch);
        provider.direct = true;
        provider.program = (start == b"\x7fELF").then(|| provider.identity.clone());
        Ok(provider)
    }

    /// Names the build's own `eidnara-host` behind a launcher of the caller's, ahead of the run: the report's `program` is the
    /// SHA-256 of the file at `program`, hashed here, and a start fails where the file has changed since. The provider does
    /// not see which program the launcher starts. It fails for a provider made from a build file, which holds its program, and
    /// while the daemon that the provider started may run. A call that fails leaves the program named before.
    pub fn name_program(&mut self, program: &Path) -> Result<(), ProviderError> {
        if !self.direct || self.running {
            return Err(error(
                "a program is named for a caller's launcher, ahead of its daemon",
            ));
        }
        let path = std::path::absolute(program);
        let path = path.map_err(|cause| failed("the program's path", cause))?;
        regular(&path, "the program")?;
        self.program = Some(sha256(&path)?);
        self.named = Some(path);
        Ok(())
    }

    /// A provider over the pinned build of the release whose manifest, `release/contract-release.json`, stands in the
    /// checkout at `repository`. The build file holds the bytes the manifest pins, which is checked before anything of
    /// it is unpacked; the rest is [`BuildProvider::from_build_file`] with the launcher and the payload directory the
    /// manifest names. The build's children get the data root as their whole environment.
    ///
    /// A crate that takes this one from a git dependency finds the checkout cargo made three directories above
    /// [`fixtures_dir`](crate::fixtures_dir). A vendored copy of this crate stands in no checkout. If
    /// `BuildProvider::from_release` cannot find `release/contract-release.json`, its error tells you to pass the root
    /// of a checkout of the release's tag as `repository`.
    pub fn from_release(repository: &Path, data_root: &Path) -> Result<Self, ProviderError> {
        let manifest = repository.join("release/contract-release.json");
        let what = format!("the release manifest {}", manifest.display());
        let text = bounded(&manifest).map_err(|cause| match cause.kind() {
            std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory => error(format!(
                "{what}: {cause}: pass the root of a checkout of the release's tag as `repository`"
            )),
            _ => failed(&what, cause),
        })?;
        let Release { build } =
            serde_json::from_slice(&text).map_err(|cause| failed(&what, cause))?;
        let root =
            std::fs::canonicalize(repository).map_err(|cause| failed("the repository", cause))?;
        let what = format!("the build file {}", build.path.display());
        let build_file = std::fs::canonicalize(root.join(&build.path));
        let build_file = build_file.map_err(|cause| failed(&what, cause))?;
        if !build_file.starts_with(&root) {
            return Err(error(format!("{what} leaves the repository")));
        }
        Self::unpacked(
            &build_file,
            Some(&build.sha256),
            &build.launcher,
            &build.payload_dir,
            Vec::new(),
            data_root,
        )
    }

    /// A provider over a release's build file, the base32 text of a `tar.xz`. It decodes the file with `base32 -d`,
    /// unpacks the archive into its directory under the data root and starts the launcher at `launcher` there with the
    /// payload directory at `payload_dir` there and the payload manifest's digest, the SHA-256 of its
    /// `payload-manifest.json` without one trailing newline. Both paths are relative with normal components alone,
    /// and with their links resolved name a regular file, a directory and, in it, a manifest of at most 1 MiB inside
    /// the archive. The build identity is the SHA-256 of the build file, read from the copy the provider unpacks, and the
    /// report's `program` is that of the unpacked launcher, which each start checks again.
    pub fn from_build_file(
        build_file: &Path,
        launcher: &Path,
        payload_dir: &Path,
        env: Vec<(OsString, OsString)>,
        data_root: &Path,
    ) -> Result<Self, ProviderError> {
        Self::unpacked(build_file, None, launcher, payload_dir, env, data_root)
    }

    fn unpacked(
        build_file: &Path,
        pin: Option<&str>,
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
        let (data_root, scratch) = Scratch::new(data_root)?;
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
        if pin.is_some_and(|pin| pin != identity) {
            return Err(error(format!(
                "the build file has the SHA-256 {identity}, not its pin"
            )));
        }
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
        let program = sha256(&inside(launcher, std::fs::Metadata::is_file)?)?;
        inside(payload_dir, std::fs::Metadata::is_dir)?;
        let manifest = inside(
            &payload_dir.join("payload-manifest.json"),
            std::fs::Metadata::is_file,
        )?;
        let payload = unpacked.join(payload_dir);
        let bytes = bounded(&manifest).map_err(|cause| failed("the payload manifest", cause))?;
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
        let mut provider = Self::with(launch, data_root, identity, scratch);
        provider.program = Some(program);
        provider.named = Some(provider.launch.launcher.clone());
        Ok(provider)
    }

    /// The real path of `data_root` where the product takes it and no run has used it, and the lock that keeps a second
    /// provider off it, so that a failed start stops no daemon of another's.
    fn leased(data_root: &Path) -> Result<(PathBuf, Lease), ProviderError> {
        let data_root = usable_root(data_root, running_ids()?, "the data root")?;
        if data_root.to_str().is_none() {
            let root = data_root.display();
            return Err(error(format!("the data root {root} is not UTF-8")));
        }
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
        let lease = Lease(lease);
        let managed = std::fs::symlink_metadata(data_root.join(MANAGED_DIR));
        if managed.map(drop).map_err(|cause| cause.kind()) != Err(std::io::ErrorKind::NotFound) {
            let root = data_root.display();
            return Err(error(format!(
                "the data root {root} holds a managed directory"
            )));
        }
        Ok((data_root, lease))
    }

    fn with(launch: Launch, data_root: PathBuf, identity: String, scratch: Scratch) -> Self {
        Self {
            launch,
            data_root,
            identity,
            program: None,
            named: None,
            direct: false,
            passed_over: None,
            answered_in_place: 0,
            scratch,
            running: false,
            ready: false,
            marked: false,
            cases: 0,
            puts: 0,
            stated: HashSet::new(),
            store: Store::default(),
        }
    }

    /// Has the provider read each later answer line of the build's gateways as a client of the contract does, for a build
    /// later than this crate: an answer member that this crate's decoding does not keep is passed over, and an unknown word
    /// reads as its fallback. For each line that this crate's decoding does not keep whole, the first place of the line
    /// that the decoded answer does not encode stands in [`Report::passed_over`](crate::Report::passed_over). That place
    /// is an added member, the member of an unknown word, a member that this crate knows and the word's fallback does not
    /// carry, or a fault of the build in a line that holds no unknown word, such as a `handle` beside a `refusal`. Where a
    /// Find's report holds a `freshness` ahead of an unknown `outcome`, the list holds the `freshness` and nothing names
    /// the outcome. A place behind the first in the same line, an unknown word behind an added member among them, is read
    /// the same way and is listed nowhere.
    /// By default such a line fails its call, and one that does not decode fails it in both readings. A case over an
    /// unknown word may pass or fail. The suite refuses an unknown `gap`, `scope` or `unsupported` reason and an unknown
    /// `outcome` of a `reach` or an `end`, so that case fails. An unknown `outcome` of any other answer reads as
    /// `unavailable`, and an unknown `freshness`, `label` or `retention` as `stale`, `disputed` or `durable`, as the
    /// contract has a client read them. The suite judges the fallback as it judges any answer, so a case can fail on it:
    /// an unknown `retention` of `host_records` reads `durable`, which the suite refuses of that source, whatever the case
    /// expects. A case that passes says nothing of what was passed over: read the report's list before relying on a pass.
    pub fn read_as_a_client(&mut self) {
        self.passed_over.get_or_insert_default();
    }

    /// Ends every gateway and stops the daemon the provider started, and fails where a gateway did not close cleanly
    /// or the daemon did not stop, naming both where both failed; the provider's drop does the same, and says so on
    /// standard error.
    pub fn stop(&mut self) -> Result<(), ProviderError> {
        match (self.end_case(), self.stop_daemon()) {
            (Err(ProviderError(closed)), Err(ProviderError(stopped))) => {
                Err(error(format!("{closed}; and {stopped}")))
            }
            (closed, stopped) => closed.and(stopped.map(drop)),
        }
    }

    /// The object id that this provider keeps of a setup statement's record under this pair, for a caller that files an event of the product on it; it asks
    /// no daemon. Refused behind this provider's stop, on a data root no longer its own and for a pair it does not keep. A contract `write` moves nothing here, a
    /// setup statement that fails can leave a pair out or keep one that is retired, and a case's pairs stand until the next `open` succeeds.
    pub fn head_object_id(&self, key: &str, revision: u64) -> Result<&str, ProviderError> {
        self.runs_its_own_daemon()?;
        Ok(&self.kept(key, revision)?.head.object_id)
    }

    /// Stops the daemon where a stop is owed, and returns whether the host command's `stop` says that it ended a running
    /// one.
    fn stop_daemon(&mut self) -> Result<bool, ProviderError> {
        if !self.running {
            return Ok(false);
        }
        self.ready = false;
        self.own_root()?;
        let stopped = self.lifecycle(&["stop"], "stopped")?;
        self.running = false;
        Ok(stopped["reason"] == "stopped")
    }

    fn own_root(&self) -> Result<(), ProviderError> {
        let stands = self.scratch.root_stands();
        (stands.then_some(()))
            .ok_or_else(|| error("the data root is no longer the one of this run"))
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
    /// fails and leaves it alone. Any other failed start is followed by a `stop`, since it can leave a daemon behind. A data
    /// root that was removed or replaced ahead of it gets no start.
    fn start(&mut self) -> Result<(), ProviderError> {
        self.own_root()?;
        let launcher = ("the launcher", &self.launch.launcher, &self.identity);
        let named = self.named.as_ref().zip(self.program.as_ref());
        let named = named.map(|(path, digest)| ("the program", path, digest));
        for (what, path, digest) in self.direct.then_some(launcher).into_iter().chain(named) {
            regular(path, what)?;
            if sha256(path)? != *digest {
                return Err(error(format!("{what} changed after it was hashed")));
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
    /// number among the provider's opens. A daemon that the case left paused is let go ahead of the closes and stopped
    /// behind them, so the next case starts its own; the pause stays owed until the signal was delivered or the stop succeeded.
    fn end_case(&mut self) -> Result<(), ProviderError> {
        let paused = self.store.paused;
        let let_go = paused.then(|| self.signal("CONT")).transpose();
        let (delivered, mut closed) = (matches!(let_go, Ok(Some(Some(_)))), let_go.map(drop));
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
        if paused {
            let stopped = self.stop_daemon().map(drop);
            self.store.paused = !delivered && stopped.is_err();
            closed = closed.and(stopped);
        }
        closed
    }

    /// Sends the signal to the process that holds this data root's lifetime lock, the daemon of this run, and returns its
    /// id, or `None` where the finder saw no holder of the lock, and nothing is signalled. One `sh` finds the
    /// holder and signals it, which narrows the time in which its number could pass to another process and does not
    /// close it.
    fn signal(&self, name: &str) -> Result<Option<String>, ProviderError> {
        let lock = self.data_root.join(LIFETIME_LOCK);
        let held = std::fs::metadata(&lock).map_err(|cause| failed("the lifetime lock", cause))?;
        let mut kill = Command::new("sh");
        kill.args(["-c", SIGNAL_THE_HOLDER, "sh", name]).arg(&lock);
        let ran = finish(kill.arg(held.ino().to_string()).stdin(Stdio::null()))?;
        let pid = String::from_utf8_lossy(&ran.stdout).trim().to_owned();
        match ran.status.code() {
            Some(0) => Ok(Some(pid)),
            Some(3) => Ok(None),
            _ => Err(failed(&format!("SIG{name} to the daemon"), ran.status)),
        }
    }

    fn mark(&mut self) -> Result<(), ProviderError> {
        let path = self.data_root.join(MANAGED_DIR).join(SEEDING_MARKER);
        if !self.marked {
            lay_marker(&path).map_err(|cause| failed("the seeding marker", cause))?;
            self.marked = true;
        }
        Ok(())
    }

    /// Refuses a write behind this provider's stop, or on a data root that is no longer its own: the daemon there would be
    /// another run's.
    fn runs_its_own_daemon(&self) -> Result<(), ProviderError> {
        ((self.ready && self.scratch.root_stands()).then_some(()))
            .ok_or_else(|| error("no daemon of this run takes a write"))
    }

    /// Writes `write` for `workspace` through the seeding mode and returns the head it printed. A retryable refusal
    /// is sent again while the daemon is up, within [`RESEND_WINDOW`]; an unknown outcome is sent again with the same
    /// arguments, and fails past [`MAX_UNKNOWN_RESENDS`] resends or when two consecutive sends print the same kept
    /// word. [`SEED_WITHHELD`], alone or behind `unavailable: `, resets repeat detection.
    fn seeded(
        &mut self,
        workspace: &str,
        memory: &Memory,
        write: Value,
    ) -> Result<Written, ProviderError> {
        let stated = (self.store.workspaces.get(workspace))
            .ok_or_else(|| error(format!("no statement names the workspace {workspace:?}")))?;
        let mut statement = stated.clone();
        statement["write"] = write;
        // The pinned build of release 1 takes neither member, and its cases state none.
        if let Some(author) = &memory.author {
            statement["author"] = json!(author);
        }
        if memory.own {
            statement["own"] = json!(true);
        }
        let text = statement.to_string();
        let mut args = vec!["gateway"];
        for part in arguments(&text) {
            args.extend(["--seed", part]);
        }
        let deadline = Instant::now() + RESEND_WINDOW;
        let (mut unknown, mut unknown_sends) = (None::<String>, 0);
        loop {
            self.runs_its_own_daemon()?;
            self.mark()?;
            let ran = finish(&mut self.command(&args))?;
            if ran.status.success() {
                let head = serde_json::from_slice(&ran.stdout);
                return head.map_err(|cause| failed("the seeding mode's head", cause));
            }
            let said = String::from_utf8_lossy(&ran.stderr).trim().to_owned();
            // The outcome is the first line; a line behind it can name a path that holds any words.
            let line = said.lines().next().unwrap_or_default();
            if refused_unwritten(line) && Instant::now() < deadline {
                unknown = None;
                thread::sleep(RESEND_PAUSE);
                continue;
            }
            let word = (line.split_once(SEED_UNKNOWN)).and_then(|(_, rest)| rest.split_once(')'));
            match word {
                Some((word, _))
                    if unknown.as_deref() != Some(word) && unknown_sends < MAX_UNKNOWN_RESENDS =>
                {
                    let withheld =
                        word.strip_prefix("unavailable: ").unwrap_or(word) == SEED_WITHHELD;
                    unknown = (!withheld).then(|| word.to_owned());
                    unknown_sends += 1;
                }
                _ => return Err(failed("the seeding mode failed", said)),
            }
        }
    }

    /// Sends `line` on the gateway `name`, started at its first call and with `restart_ended` again once it ended,
    /// waits at most [`EXIT_PROBE`] and `wait`, as [`Gateway::answer`] says, and decodes the answer. A failure is the
    /// call's, an answer that does not decode among them, so the gateway leaves the case's set and its end is judged
    /// no second time. `None` is a gateway that ended with its daemon ahead of an answer to a line that the contract's
    /// decoder takes. A line that the decoder refuses gets its refusal here then, `malformed_request` under the id that
    /// the decoder yields, or with no `request_id` where it yields none.
    fn call<T: Answer + Serialize + StandIn>(
        &mut self,
        name: &str,
        restart_ended: bool,
        line: &[u8],
        wait: Duration,
    ) -> Result<Option<T>, ProviderError> {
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
            let gateway = Gateway::start(&mut self.command(&args))?;
            self.store.gateways.insert(name.to_owned(), gateway);
        }
        let gateway = self.store.gateways.get_mut(name).expect("started");
        let answer = (gateway.answer(line, wait)).and_then(|answer| {
            let read = |line| {
                compared(line, "the gateway's").or_else(|Unkept { said, place }| {
                    let Some(place) = place else {
                        return Err(error(said));
                    };
                    let Some(places) = &mut self.passed_over else {
                        return Err(error(format!("{said}{CLIENTS_READING}")));
                    };
                    // The compare may have put words of its own into the answer it decoded, so this decodes the line anew.
                    let answer = decode_answer(line).ok_or_else(|| error(said))?;
                    if !places.contains(&place) {
                        places.push(place);
                    }
                    Ok(answer)
                })
            };
            answer.as_deref().map(read).transpose()
        });
        if answer.is_err() {
            self.store.gateways.remove(name);
        }
        // The form of a line stands ahead of what its gateway holds, also behind the end of the gateway.
        if matches!(answer, Ok(None))
            && let (id, true) = judged(line)
        {
            let mut refused = json!({"refusal": Refusal::MalformedRequest});
            if let Some(id) = id {
                refused["request_id"] = id.into();
            }
            self.answered_in_place += 1;
            return Ok(decode_answer(refused.to_string().as_bytes()));
        }
        answer
    }

    /// Whether an answer of the gateway may have found its daemon lost: the provider holds the daemon down, or has
    /// restarted it since the gateway's Bind.
    fn may_find_a_loss(&self, gateway: &str) -> bool {
        let grant = self.store.gateways[gateway].grant.as_ref();
        !self.ready || grant.is_some_and(|(_, grant)| grant.lost)
    }

    /// Runs the operator's command `workspace` with `act` behind it until it answers `done`. It runs again while it answers
    /// `pending`, and at an unknown outcome up to [`MAX_UNKNOWN_RESENDS`] times, within [`PENDING_WINDOW`] of the start; and
    /// in that window at a refusal that [wrote nothing](refused_unwritten) within [`RESEND_WINDOW`] of the last `pending` or
    /// unknown outcome, or of the start where neither came. Any other end fails with the last answer, and so does the cause
    /// `search_projection` at once, which asks for a rebuild of the search ahead of a repeat. `clock` is read at the start and
    /// behind each run that did not answer `done`.
    fn operated(&self, act: &[&str], clock: impl Fn() -> Instant) -> Result<(), ProviderError> {
        let mut args = vec!["workspace"];
        args.extend(act);
        args.extend(["--operator", OPERATOR]);
        let (mut answered, mut unknown_runs) = (clock(), 0);
        let deadline = answered + PENDING_WINDOW;
        loop {
            self.runs_its_own_daemon()?;
            let ran = finish(&mut self.command(&args))?;
            let answer: Value = serde_json::from_slice(&ran.stdout).unwrap_or_default();
            let status = ran.status;
            if answer["state"] == "done" && status.success() {
                return Ok(());
            }
            let clears = |cause: &str| cause != "search_projection";
            let pending = answer["state"] == "pending"
                && answer["cause"].as_str().is_some_and(clears)
                && status.code() == Some(1);
            let [answer, said] = [&ran.stdout, &ran.stderr]
                .map(|said| String::from_utf8_lossy(said).trim().to_owned());
            let now = clock();
            // The act's own line can stand behind one on the id that was given and ahead of one of the launcher's. It can
            // end with the data root, whose path can hold the words looked for.
            let is_unknown = |line: &&str| line.contains(" outcome unknown (");
            let lines = said.lines().filter(|_| answer.is_empty());
            let line = (lines.filter_map(|line| line.split("; data root: ").next()))
                .rfind(|line| is_unknown(line) || refused_unwritten(line));
            let unknown = line.as_ref().is_some_and(is_unknown);
            unknown_runs += usize::from(unknown);
            if pending || unknown {
                answered = now;
            }
            let again = pending
                || unknown && unknown_runs <= MAX_UNKNOWN_RESENDS
                || line.is_some() && !unknown && now < answered + RESEND_WINDOW;
            if !again || now >= deadline {
                let name = act[0];
                return Err(error(format!(
                    "`workspace {name}` ended with {status}, {answer}: {said}"
                )));
            }
            thread::sleep(PENDING_PAUSE);
        }
    }

    fn kept(&self, key: &str, revision: u64) -> Result<&Kept, ProviderError> {
        (self.store.memories.get(key))
            .filter(|kept| kept.head.revision == revision)
            .ok_or_else(|| error("no memory is stored under that pair"))
    }

    fn take(&mut self, key: &str, revision: u64) -> Result<Kept, ProviderError> {
        self.kept(key, revision)?;
        Ok(self.store.memories.remove(key).expect("kept"))
    }
}

fn retryable(word: &str) -> bool {
    serde_json::from_value::<Refusal>(json!(word)).is_ok_and(Refusal::retryable)
}

/// Whether the line of a seed or of an operator's command that printed no answer says that a busy or an unreachable
/// daemon refused it, where nothing was written.
fn refused_unwritten(line: &str) -> bool {
    let refused = (line.split_once(" refused with ")).and_then(|(_, rest)| rest.split_once(';'));
    refused.is_some_and(|(word, _)| retryable(word))
}

/// A head the seeding mode printed for another write than the one sent leaves that write's outcome unknown.
fn receipt(head: Written, sent: impl FnOnce(&Written) -> bool) -> Result<Written, ProviderError> {
    let names = sent(&head);
    (names.then_some(head)).ok_or_else(|| {
        error("the seeding mode's head names another write, so the write's outcome is unknown")
    })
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

/// The output of a model that answers `answer` to an extraction which the daemon of this source leased, in the form that
/// the piece's `system` asks for: one decision for each source of the `prompt`, with each entry of `answer` under the
/// source that the part it names became, whether or not that one holds the quotation. Where the id names two parts of the
/// piece, it is the one that holds the quotation. `offered` holds the parts of
/// each `offer` of the case that was `accepted` or `unavailable`. An entry of a part of `tool`, of which the daemon makes no source, is left out. A statement or a change
/// reading, which the daemon leases first where the user's file turns one on, is an error, so a build of that
/// configuration does not run the cases of `capture`.
pub fn extraction(
    work: &LeasedWork,
    offered: &[Part],
    answer: &[Quotation],
) -> Result<String, ProviderError> {
    #[derive(Deserialize)]
    struct Prompt {
        messages: Vec<Source>,
    }
    #[derive(Deserialize)]
    struct Source {
        id: String,
        role: Author,
        text: String,
    }
    let prompt: Prompt = serde_json::from_str(&work.prompt)
        .map_err(|cause| failed("the leased work asks for no extraction", cause))?;
    let sources = prompt.messages;
    let mut memories = vec![Vec::new(); sources.len()];
    for Quotation { id, quote, speaker } in answer {
        let named: Vec<&Part> = offered.iter().filter(|part| part.id == *id).collect();
        let is_named = |source: &Source| {
            let is = |part: &&Part| part.by == source.role && part.text == source.text;
            named.iter().any(is)
        };
        let mut places: Vec<usize> = (0..sources.len())
            .filter(|at| is_named(&sources[*at]))
            .collect();
        if places.len() > 1 {
            places.retain(|at| sources[*at].text.contains(quote));
        }
        match places[..] {
            [place] => memories[place].push(json!({
                "category": "CONFIG_VALUES", "content": quote, "quote": quote, "speaker": speaker,
            })),
            [] if named.iter().any(|part| part.by == Author::Tool) => {}
            _ => return Err(error("a quotation names no one part of the piece")),
        }
    }
    let decisions = (sources.iter().zip(memories))
        .map(|(source, memories)| json!({"message_id": source.id, "memories": memories}));
    let decisions: Vec<Value> = decisions.collect();
    Ok(json!({"version": 1, "decisions": decisions}).to_string())
}

fn with_grace(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms.min(DEADLINE_MS.1)) + u64::from(CLIENT_GRACE_MS))
}

impl Provider for BuildProvider {
    fn build_identity(&self) -> String {
        self.identity.clone()
    }

    fn program(&self) -> Option<String> {
        self.program.clone()
    }

    fn answered_in_place(&self) -> usize {
        self.answered_in_place
    }

    fn passed_over(&self) -> Vec<String> {
        self.passed_over.clone().unwrap_or_default()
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
                has_repository,
            } => {
                if !self.stated.insert(workspace.clone()) {
                    return Err(error("a workspace id stated twice: one provider, one run"));
                }
                if let Some(directory) = directory.as_deref().filter(|_| *resolves) {
                    make_directory(directory, *has_repository)?;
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
                    head: receipt(self.seeded(workspace, memory, put)?, |head| {
                        head.revision == 1
                    })?,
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
                let head = self.seeded(&kept.workspace, &kept.memory, correct)?;
                kept.head = receipt(head, |head| {
                    head.revision == kept.head.revision + 1 && head.object_id != kept.head.object_id
                })?;
                (key.clone(), kept)
            }
            Statement::Retire { key, revision } => {
                let kept = self.take(key, *revision)?;
                let retire = json!({"retire": {"memory": kept.head}});
                receipt(
                    self.seeded(&kept.workspace, &kept.memory, retire)?,
                    |head| *head == kept.head,
                )?;
                return Ok(None);
            }
            Statement::Erase { key, revision } => {
                let kept = self.kept(key, *revision)?;
                let stated = &self.store.workspaces[&kept.workspace];
                let mut act = vec!["erase-record", "--workspace", &kept.workspace, "--key", key];
                if let Some(directory) = stated["directory"].as_str()
                    && stated["existing_project"] == true
                {
                    act.extend(["--directory", directory]);
                }
                self.operated(&act, Instant::now)?;
                self.store.memories.remove(key);
                return Ok(None);
            }
            Statement::Delete { workspace } => {
                let stated = self.store.workspaces.get(workspace);
                if stated.is_none_or(|stated| stated["existing_project"] == true) {
                    return Err(error(DELETES_NO_PROJECT));
                }
                let act = ["delete-memory", "--workspace", workspace];
                self.operated(&act, Instant::now)?;
                (self.store.memories).retain(|_, kept| kept.workspace != *workspace);
                return Ok(None);
            }
            Statement::Caution { .. } => return Err(error("the build serves no caution")),
            Statement::Hide { .. } => return Err(error("the build serves no hide")),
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
            StoreState::Unavailable => {
                self.store.is_lost |= self.stop_daemon()?;
                Ok(())
            }
            StoreState::Restarted => {
                let is_lost = std::mem::take(&mut self.store.is_lost);
                if !is_lost && !self.stop_daemon()? {
                    return Err(error(
                        "no `stop` ended a running daemon ahead of the restart",
                    ));
                }
                let gateways = self.store.gateways.values_mut();
                (gateways.flat_map(|gateway| &mut gateway.grant))
                    .for_each(|(_, grant)| grant.lost = true);
                self.start()
            }
            StoreState::Behind { .. } => Err(error("the build serves no derived state")),
            StoreState::Paused => {
                self.runs_its_own_daemon()?;
                // Owed from here on, since the signal can have landed where its helper fails.
                self.store.paused = true;
                let Some(pid) = self.signal("STOP")? else {
                    self.store.paused = false;
                    return Err(error("no process holds the data root's lifetime lock"));
                };
                // The state is the first field behind the command's closing parenthesis: `T` once the kernel has stopped it.
                let (stat, deadline) = (format!("/proc/{pid}/stat"), Instant::now() + CLOSE_WAIT);
                let stopped = |stat: String| matches!(stat.rsplit_once(") "), Some((_, state)) if state.starts_with('T'));
                while !std::fs::read_to_string(&stat).is_ok_and(stopped) {
                    if Instant::now() >= deadline {
                        return Err(error("the daemon did not stop at SIGSTOP"));
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Ok(())
            }
            StoreState::Resumed if !self.store.paused => Err(error("no step paused the daemon")),
            StoreState::Resumed => {
                // Owed on unless the signal was delivered: one that fails, or whose finder saw no holder, let nothing go.
                let let_go = self.signal("CONT")?;
                self.store.paused = let_go.is_none();
                let unseen = error("no holder of the lifetime lock was seen: nothing was let go");
                let_go.map(drop).ok_or(unseen)
            }
        }
    }

    /// A restart of the daemon, which ends every lease.
    fn lapse(&mut self, _work_id: &str) -> Result<(), ProviderError> {
        self.set_store(&StoreState::Restarted)
    }

    fn work_wait(&self) -> Duration {
        WORK_WAIT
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
        let deadline = Instant::now() + RESEND_WINDOW;
        loop {
            // `None`: the gateway ended for a lost daemon before it read the line, so the next pass starts a new
            // one, and `call` fails a new gateway whose output ends before it answers. A line that does not decode starts
            // none: `call` answers it in the ended gateway's place, whether or not its end was seen already.
            let Some(answer) = self.call::<BindAnswer>(gateway, valid, &line, READY_WAIT)? else {
                continue;
            };
            let echoed = answer.request_id.as_deref() == Some(request.request.request_id.as_str());
            // The child that answered, which `call` may have started in place of one that ended.
            let answering = self.store.gateways.get_mut(gateway).expect("called");
            let held = answering.grant.is_some();
            if let BindBody::Bound {
                handle,
                version,
                capabilities,
                ..
            } = &answer.body
                && echoed
                && !held
            {
                let grant = Grant::of(&request.request, *version);
                answering.grant = Some((handle.clone(), grant));
                let writes = |it: &&Capability| it.operations.contains(&Operation::Write);
                let written = capabilities.iter().filter(writes);
                answering.written = written.map(|it| it.source.clone()).collect();
                answering.is_version_1_alone = *version == CONTRACT_VERSION
                    && request.request.versions.contains(&CONTRACT_VERSION_2);
            }
            let refused = echoed
                && valid
                && matches!(&answer.body, BindBody::Refused { refusal, versions: None } if refusal.retryable());
            // A refusal on a gateway whose Bind was accepted is that gateway's answer: never resent or closed.
            if held || !(refused && self.ready && Instant::now() < deadline) {
                return Ok(answer);
            }
            self.close(gateway)?;
            thread::sleep(RESEND_PAUSE);
        }
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let answer = self.call::<ReachAnswer>(gateway, false, &request.line(), READY_WAIT)?;
        let may_find_a_loss = self.may_find_a_loss(gateway);
        let answering = self.store.gateways.get_mut(gateway).expect("called");
        let refusal = Refusal::DaemonUnreachable;
        let unreachable = ReachBody::Refused { refusal };
        let request_id = Some(request.request.request_id.clone());
        let entry = |entry: &ReachSource| ReachEntry {
            source: entry.source.clone(),
            workspace: entry.workspace.clone(),
        };
        let entries: Vec<ReachEntry> = request.request.sources.iter().map(entry).collect();
        if let Some(answer) = answer {
            let echoed = answer.request_id == request_id;
            answering.may_end |= may_find_a_loss && echoed && answer.body == unreachable;
            let outcome = ReachOutcome::Reached;
            if let Some((_, grant)) = &mut answering.grant
                && echoed
                && answer.body == (ReachBody::Answered { outcome })
            {
                grant.set_aliases(&entries);
            }
            return Ok(answer);
        }
        // The gateway ended with its daemon: one of version 1 alone refuses a `reach` as a line it does not know. Else a
        // `reach` that its binding does not allow is denied as it was, and any other is taken to find no daemon, also one
        // whose directory does not resolve.
        let grant = answering.grant(&request.request.handle);
        let outcome = ReachOutcome::Denied;
        let body = if answering.is_version_1_alone {
            let refusal = Refusal::MalformedRequest;
            ReachBody::Refused { refusal }
        } else if grant.is_some_and(|grant| grant.takes(&entries)) {
            unreachable
        } else {
            ReachBody::Answered { outcome }
        };
        self.answered_in_place += 1;
        Ok(ReachAnswer { request_id, body })
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let answer = self.call::<EndAnswer>(gateway, false, &request.line(), READY_WAIT)?;
        // The contract gives this `end` no answer, but where the build serves version 1 alone, and this provider makes none.
        let answer = answer.ok_or_else(|| error("the gateway ended ahead of the `end`"))?;
        let may_find_a_loss = self.may_find_a_loss(gateway);
        let answering = self.store.gateways.get_mut(gateway).expect("called");
        let request = &request.request;
        let outcome = EndOutcome::Ended;
        if answer.request_id.as_ref() == Some(&request.request_id)
            && answer.body == (EndBody::Answered { outcome })
            && let Some((_, grant)) = &mut answering.grant
        {
            // Behind the answer the gateway closes the routes it ended, where there is one, which can find the daemon lost.
            answering.may_end = may_find_a_loss && request.source.iter().all(|it| grant.maps(it));
            grant.end(request.source.as_ref());
        }
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let wait = with_grace(request.request.deadline_ms);
        let answer = self.call::<WriteAnswer>(gateway, false, &request.line(), wait)?;
        let answer = answer.ok_or_else(|| error("the gateway ended ahead of the `write`"))?;
        let may_find_a_loss = self.may_find_a_loss(gateway);
        let answering = self.store.gateways.get_mut(gateway).expect("called");
        let request = &request.request;
        let grant = answering.grant(&request.handle);
        // A `write` that the binding does not allow is `denied` with no call, so it finds no daemon lost; nor does one of
        // a source for which the build's Bind listed no `write`, or of a form that the source does not take.
        let lost = may_find_a_loss
            && grant.is_some_and(|grant| grant.allows(&request.source, Operation::Write))
            && answering.written.contains(&request.source)
            && takes_form(&request.source, &request.form)
            && answer.request_id.as_deref() == Some(request.request_id.as_str())
            && answer.body == WriteBody::Answered(WriteOutcome::Unavailable);
        answering.may_end |= lost;
        Ok(answer)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let wait = with_grace(request.deadline_ms);
        let answer = self.call::<CaptureAnswer>(gateway, false, &request.line(), wait)?;
        let answer = answer.ok_or_else(|| error("the gateway ended ahead of the `capture`"))?;
        let lost = self.may_find_a_loss(gateway)
            && answer.request_id.as_deref() == Some(request.request_id.as_str())
            && answer.body == CaptureBody::Answered(CaptureOutcome::Unavailable);
        let gateways = &mut self.store.gateways;
        gateways.get_mut(gateway).expect("called").may_end |= lost;
        // Nothing of a denied or a refused `offer` is queued. An `unavailable` leaves open which of its parts are.
        use CaptureOutcome::{Accepted, Unavailable};
        if let CaptureBody::Answered(Accepted | Unavailable) = answer.body {
            self.store.offered.extend(request.parts());
        }
        Ok(answer)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        extraction(work, &self.store.offered, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let wait = with_grace(request.request.deadline_ms);
        if let Some(answer) = self.call::<FindAnswer>(gateway, false, &request.line(), wait)? {
            // A gateway finds its daemon lost only where `may_find_a_loss` says so, in an answer to this line,
            // and only at a read of the daemon. An answer to a query with no term under the build's tokenizer holds
            // none; one to a query with a term may hold one, or none where its budget was spent before its first page. The
            // report of `memory` or of an alias alone tells of a read, since a source of the host's own records reads no
            // daemon, and a loss leaves no searched source another word.
            let lost = self.may_find_a_loss(gateway)
                && !query_terms(&request.request.query).is_empty()
                && answer.request_id.as_deref() == Some(request.request.request_id.as_str())
                && matches!(&answer.body, FindBody::Found { sources, .. }
                if sources.iter().all(|report| {
                    matches!(report.coverage, Coverage::Unavailable | Coverage::Denied)
                }) && sources.iter().any(|report| {
                    report.source != HOST_RECORDS_SOURCE && report.coverage == Coverage::Unavailable
                }));
            self.store
                .gateways
                .get_mut(gateway)
                .expect("called")
                .may_end |= lost;
            return Ok(answer);
        }
        // A source that the binding of the ended gateway did not reach is `denied` as it was.
        let grant = self.store.gateways[gateway].grant(&request.request.handle);
        let report = |source: &String| {
            let reached = grant.is_some_and(|grant| {
                grant.allows(source, Operation::Find) && (of_contract(source) || grant.maps(source))
            });
            let coverage = reached.then_some(Coverage::Unavailable);
            let (source, coverage) = (source.clone(), coverage.unwrap_or(Coverage::Denied));
            SourceReport { source, coverage }
        };
        let sources = request.request.sources.iter().map(report).collect();
        self.answered_in_place += 1;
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
        if let Some(answer) = self.call::<ReadAnswer>(gateway, false, &request.line(), wait)? {
            let lost = self.may_find_a_loss(gateway)
                && answer.request_id.as_deref() == Some(request.request.request_id.as_str())
                && matches!(answer.body, ReadBody::Answered(ReadOutcome::Unavailable));
            self.store
                .gateways
                .get_mut(gateway)
                .expect("called")
                .may_end |= lost;
            return Ok(answer);
        }
        let source = &request.request.source;
        let grant = self.store.gateways[gateway].grant(&request.request.handle);
        let reached = grant
            .is_some_and(|grant| grant.allows(source, Operation::Read) && grant.of_records(source));
        let outcome = reached.then_some(ReadOutcome::Unavailable);
        self.answered_in_place += 1;
        Ok(ReadAnswer {
            request_id: Some(request.request.request_id.clone()),
            body: ReadBody::Answered(outcome.unwrap_or(ReadOutcome::Denied)),
        })
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        match self.store.gateways.remove(gateway) {
            Some(gateway) => gateway.close(),
            None => Ok(()),
        }
    }
}

struct Gateway {
    child: Child,
    /// The writer's queue; dropping it closes the gateway's input.
    lines: Option<SyncSender<Vec<u8>>>,
    /// Each answer line, or `None` for a line past [`MAX_LINE_BYTES`].
    answers: Receiver<Option<Vec<u8>>>,
    /// The bytes of each queued line's first write, one report a line, and the count of reports not yet read.
    reports: Receiver<usize>,
    unreported: usize,
    /// `may_end` that the last answer, to the line sent while the provider holds its daemon down or behind a restart of
    /// the daemon that the gateway's binding stood through, may have found the daemon lost: `memory` or an alias unavailable in a Find whose query has a term, with each other source unavailable or
    /// denied, a Read, a `capture` or a `write` that the binding allows answered unavailable (a `write` only of a source for which the build's Bind listed `write`, in a form that the source takes), a `reach` refused with `daemon_unreachable`, or an `end` answered `ended` that ended a route, whose close can find it. Behind it the gateway may end with status 1. `unavailable` is needed for a detected loss and does not prove one: a Find
    /// with no term answers it with no read of the daemon, and so do a Find with a term whose budget is spent before
    /// its first page and a Read whose budget is spent before its lookup, neither of which can be told apart on the
    /// wire from one that found the daemon lost.
    may_end: bool,
    /// The handle of its accepted Bind, and what the binding allows behind each `reach` and `end` answered since.
    grant: Option<(String, Grant)>,
    /// The sources for which the answer to that Bind listed `write`.
    written: Vec<String>,
    /// The Bind it accepted offered version 2 and it bound version 1: its build serves version 1 alone, which defines no
    /// `reach`.
    is_version_1_alone: bool,
}

impl Gateway {
    /// What the binding under `handle` allows, where the gateway holds one.
    fn grant(&self, handle: &str) -> Option<&Grant> {
        (self.grant.as_ref()).and_then(|(held, grant)| (held == handle).then_some(grant))
    }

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
        let (report, reports) = mpsc::channel();
        let gateway = Self {
            child,
            lines: Some(lines),
            answers,
            reports,
            unreported: 0,
            may_end: false,
            grant: None,
            written: Vec::new(),
            is_version_1_alone: false,
        };
        spawn(move || {
            // A first write that takes no byte reports 0: the line never reached the gateway.
            for line in queue {
                let first = input.write(&line).unwrap_or(0);
                let whole = first > 0 && input.write_all(&line[first..]).is_ok();
                if report.send(first).is_err() || !whole {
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
                if ended || sender.send((!over).then_some(line)).is_err() || over {
                    return;
                }
            }
        })?;
        Ok(gateway)
    }

    /// Hands `line` to the writer and waits at most `wait` from that handoff for the answer line, or else for the
    /// end of the output and the writer's report, so at most `wait` in all: `Err` with the bytes of the writer's first
    /// write of the line, 0 for an output closed before the line was queued, and taken as written past `wait`. A line
    /// queued before the send, a full writer queue, an oversized answer or a timeout ends the gateway.
    fn exchange(
        &mut self,
        line: &[u8],
        wait: Duration,
    ) -> Result<Result<Vec<u8>, usize>, ProviderError> {
        let Some(lines) = &self.lines else {
            return Ok(Err(0));
        };
        // Only a gateway that answered each line before gets another, so a full slot is a writer still blocked.
        let failure = match self.answers.try_recv() {
            Ok(_) => "the gateway wrote a line no request asked for".to_owned(),
            Err(mpsc::TryRecvError::Disconnected) => return Ok(Err(0)),
            Err(mpsc::TryRecvError::Empty) => match lines.try_send(line.to_vec()) {
                Err(mpsc::TrySendError::Full(_)) => {
                    "the gateway does not read its input".to_owned()
                }
                queued => {
                    let (queued, handed) = (queued.is_ok(), Instant::now());
                    self.unreported += usize::from(queued);
                    match self.answers.recv_timeout(wait) {
                        Ok(Some(answer)) => return Ok(Ok(answer)),
                        Ok(None) => "the gateway's answer line passes MAX_LINE_BYTES".to_owned(),
                        Err(RecvTimeoutError::Disconnected) => {
                            self.lines = None;
                            let left = wait.saturating_sub(handed.elapsed());
                            let wrote = if queued { self.written(left) } else { 0 };
                            return Ok(Err(wrote));
                        }
                        Err(RecvTimeoutError::Timeout) => {
                            format!("no answer within {} ms", wait.as_millis())
                        }
                    }
                }
            },
        };
        self.lines = None;
        let _ = self.child.kill();
        Err(error(failure))
    }

    /// The bytes of its first write that the writer reports for the last queued line within `wait`, or 1 past it.
    fn written(&mut self, wait: Duration) -> usize {
        let (deadline, mut wrote) = (Instant::now() + wait, 1);
        for _ in 0..std::mem::take(&mut self.unreported) {
            let left = deadline.saturating_duration_since(Instant::now());
            wrote = self.reports.recv_timeout(left).unwrap_or(1);
        }
        wrote
    }

    /// Answers `line`, failing or answering `None` within [`EXIT_PROBE`] and `wait` behind it. Behind an answer the
    /// gateway may end behind ([`Gateway::may_end`]), a line queued already fails the call at once, and the gateway
    /// seen ended within [`EXIT_PROBE`] is judged by [`Gateway::ended`] within `wait`; so is one whose output closed
    /// before the line was queued or whose input took no byte of it, within the rest of `wait` from the handoff.
    /// Every other gateway gets the line and the whole of `wait` from its handoff to the writer to answer it. The probe
    /// returns at the gateway's exit, so a gateway that ends at once costs the call nothing, and one that stays serving
    /// behind such an answer costs its next call the whole of [`EXIT_PROBE`] before the line is sent.
    fn answer(&mut self, line: &[u8], wait: Duration) -> Result<Option<Vec<u8>>, ProviderError> {
        let may_end = std::mem::take(&mut self.may_end);
        if may_end {
            if self.answers.try_recv().is_ok() {
                return Err(error("the gateway wrote a line no request asked for"));
            }
            if exited(&mut self.child, EXIT_PROBE)?.is_some() {
                return self.ended(wait);
            }
        }
        let began = Instant::now();
        match self.exchange(line, wait)? {
            Ok(answer) => Ok(Some(answer)),
            Err(0) if may_end => self.ended(wait.saturating_sub(began.elapsed())),
            Err(_) => Err(error("the gateway's output ended before it answered")),
        }
    }

    /// `None` once the gateway exits with a lost daemon's status 1 within `wait` and its output ends behind its last
    /// answer within the rest, with no line behind it; any other end fails.
    fn ended(&mut self, wait: Duration) -> Result<Option<Vec<u8>>, ProviderError> {
        let began = Instant::now();
        let status = exited(&mut self.child, wait)?;
        self.may_end = status.is_some_and(|status| status.code() == Some(1));
        match status {
            _ if self.may_end => {}
            Some(status) => return Err(error(format!("the gateway ended with {status}"))),
            None => return Err(error("the gateway took no line and did not end")),
        }
        match (self.answers).recv_timeout(wait.saturating_sub(began.elapsed())) {
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Ok(_) => Err(error("the gateway wrote a line no request asked for")),
            Err(RecvTimeoutError::Timeout) => Err(error("the gateway's output stayed open")),
        }
    }

    /// Closes the input and reaps the gateway within [`CLOSE_WAIT`]: status 0, or 1 where `may_end` is set, and
    /// then the end of its output within [`CLOSE_WAIT`] with no line behind the last answer.
    fn close(mut self) -> Result<(), ProviderError> {
        // One that exited with its input open ended on its own, which only a lost daemon's status 1 may do.
        let early = self.child.try_wait().ok().flatten();
        if let Some(status) = early.filter(|status| !(status.code() == Some(1) && self.may_end)) {
            return Err(error(format!("the gateway ended on its own with {status}")));
        }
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

/// Polls `child` for its exit for at most `wait`, and leaves it running past that.
fn exited(child: &mut Child, wait: Duration) -> Result<Option<ExitStatus>, ProviderError> {
    let deadline = Instant::now() + wait;
    loop {
        match child.try_wait() {
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(5)),
            polled => return polled.map_err(|cause| failed("a child's status", cause)),
        }
    }
}

fn wait_for(child: &mut Child, wait: Duration) -> Result<ExitStatus, ProviderError> {
    exited(child, wait)?.ok_or_else(|| {
        let _ = child.kill();
        let _ = child.wait();
        error(format!("a child ran past {} s", wait.as_secs()))
    })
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

/// The bytes of a manifest, a regular file of at most 1 MiB, so that neither a FIFO nor an endless file holds the
/// caller.
fn bounded(path: &Path) -> std::io::Result<Vec<u8>> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(std::io::Error::other("it is not a regular file"));
    }
    let mut bytes = Vec::new();
    let file = std::fs::File::open(path)?;
    file.take(MAX_MANIFEST_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(std::io::Error::other("it is over 1 MiB"));
    }
    Ok(bytes)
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

/// The effective user and group of this process, which own `/proc/self`.
pub(crate) fn running_ids() -> Result<(u32, u32), ProviderError> {
    let own = std::fs::metadata("/proc/self").map_err(|cause| failed("the running user", cause))?;
    Ok((own.uid(), own.gid()))
}

/// The real path of `root` where no other account can rename it or a directory above it. `ids` are those of
/// [`running_ids`].
pub(crate) fn usable_root(
    root: &Path,
    ids: (u32, u32),
    what: &str,
) -> Result<PathBuf, ProviderError> {
    let shown = root.display();
    let unusable = |why: String| error(format!("{what} {shown} is unusable: {why}"));
    let resolved = std::fs::canonicalize(root).map_err(|cause| unusable(cause.to_string()))?;
    if !resolved.is_dir() {
        return Err(unusable("it is not a directory".to_owned()));
    }
    for directory in resolved.ancestors() {
        let metadata = std::fs::metadata(directory).map_err(|cause| unusable(cause.to_string()))?;
        let (owner, mode, shown) = (metadata.uid(), metadata.mode(), directory.display());
        if owner != ids.0 && owner != 0 {
            return Err(unusable(format!("{shown} is owned by uid {owner}")));
        }
        let strict = is_held_strictly(directory);
        if !others_cannot_rename(mode, (owner, metadata.gid()), ids, strict) {
            let mode = mode & 0o7777;
            return Err(unusable(format!(
                "its group or others may write {shown}, mode {mode:o}"
            )));
        }
    }
    Ok(resolved)
}

/// The open data root with the lock taken on it. The lock ends with this value, also where a child that another thread
/// forked still holds a copy of the open file.
struct Lease(std::fs::File);

impl Drop for Lease {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// The provider's own directory, made in its data root behind the lock; the running user must then own it.
struct Scratch {
    path: PathBuf,
    /// The lock on the data root, which goes behind the directory. While it stands, the root's inode is no other's.
    lease: Lease,
}

impl Scratch {
    fn new(data_root: &Path) -> Result<(PathBuf, Self), ProviderError> {
        let (data_root, lease) = BuildProvider::leased(data_root)?;
        let path = data_root.join(SCRATCH_DIR);
        let what = format!("the provider's directory {}", path.display());
        let mut directory = std::fs::DirBuilder::new();
        (directory.mode(0o700).create(&path)).map_err(|cause| failed(&what, cause))?;
        let scratch = Self { path, lease };
        let made = std::fs::symlink_metadata(&scratch.path);
        let made = made.map_err(|cause| failed(&what, cause))?;
        if !(made.is_dir() && made.uid() == running_ids()?.0) {
            return Err(error(format!("{what} is not the running user's own")));
        }
        Ok((data_root, scratch))
    }

    /// Whether the root's path still names the root that the lock holds. A caller can have removed the root behind a stop
    /// and made it anew: what stands there then, and the daemon that runs there, are the next run's.
    fn root_stands(&self) -> bool {
        let named = |meta: std::fs::Metadata| (meta.dev(), meta.ino());
        let locked = self.lease.0.metadata().map(named).ok();
        let root = self.path.parent().map(std::fs::metadata);
        locked.is_some() && root.and_then(Result::ok).map(named) == locked
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if self.root_stands() {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// The part that a quotation names decides its source, in either order of the parts and whatever the source holds. Of two
    /// that share the id it is the one that holds the words, and an error where that is not one. A part of `tool` has no
    /// source, also where another part holds its words.
    #[test]
    fn a_quotation_stands_under_the_part_that_it_names() {
        let offered = json!([
            {"id": "typed", "by": "user", "text": "delta"},
            {"id": "said", "by": "assistant", "text": "delta"},
            {"id": "counted", "by": "tool", "text": "delta"},
            {"id": "twice", "by": "user", "text": "alpha"},
            {"id": "twice", "by": "user", "text": "gamma"},
        ]);
        let offered: Vec<Part> = serde_json::from_value(offered).unwrap();
        let written = |of: &[usize], id: &str, quote: &str| {
            let parts = of.iter().map(|at| &offered[*at]);
            let source = |it: &Part| json!({"id": "s", "role": it.by, "text": it.text});
            let sources: Vec<Value> = parts.map(source).collect();
            let prompt = json!({"messages": sources}).to_string();
            let work = json!({"work_id": "w", "system": "", "prompt": prompt, "max_output_tokens": 1, "lease_ms": 1});
            let answer = json!([{"id": id, "quote": quote, "speaker": "user"}]);
            let work = serde_json::from_value(work).unwrap();
            let answer: Vec<Quotation> = serde_json::from_value(answer).unwrap();
            let output = extraction(&work, &offered, &answer).ok()?;
            let output: Value = serde_json::from_str(&output).unwrap();
            let decisions = output["decisions"].as_array().unwrap().iter();
            let counts = decisions.map(|of| of["memories"].as_array().unwrap().len());
            Some(counts.collect::<Vec<_>>())
        };
        assert_eq!(written(&[0, 1], "said", "delta"), Some(vec![0, 1]));
        assert_eq!(written(&[1, 0], "said", "delta"), Some(vec![1, 0]));
        assert_eq!(written(&[0, 1], "typed", "of another"), Some(vec![1, 0]));
        assert_eq!(written(&[0, 1], "counted", "delta"), Some(vec![0, 0]));
        assert_eq!(written(&[3, 4], "twice", "gamma"), Some(vec![0, 1]));
        assert_eq!(written(&[3, 4], "twice", "a"), None);
        assert_eq!(written(&[0], "said", "delta"), None);
    }

    /// The marker is laid as a new file and through no link: a link at its path is refused, to a file, whose bytes stay,
    /// and to nothing, and a marker that stands as a regular file is taken as it is.
    #[test]
    fn the_marker_is_laid_as_a_new_file_and_through_no_link() {
        let dir = std::env::temp_dir().join(format!("marker-link-{}", std::process::id()));
        std::fs::create_dir(&dir).expect("a directory");
        let (kept, marker) = (dir.join("kept"), dir.join(SEEDING_MARKER));
        std::fs::write(&kept, b"bytes").expect("a file");
        for target in [&kept, &dir.join("absent")] {
            std::os::unix::fs::symlink(target, &marker).expect("a link");
            let laid = lay_marker(&marker);
            let (bytes, absent) = (std::fs::read(&kept).ok(), !dir.join("absent").exists());
            std::fs::remove_file(&marker).expect("the link goes");
            assert!(laid.is_err() && absent, "{laid:?}");
            assert_eq!(bytes.as_deref(), Some(&b"bytes"[..]));
        }
        for _ in 0..2 {
            lay_marker(&marker).expect("the marker is laid");
            let stands = std::fs::symlink_metadata(&marker).expect("the marker stands");
            assert!(stands.is_file() && stands.len() == 0);
        }
        std::fs::remove_dir_all(&dir).expect("the directory goes");
    }

    /// The launcher gives the row's answers one a run and `done` behind them, so a provider that passes over the end of a
    /// window takes the `done`. Each row states the seconds that the clock reads at the start and behind each run, so no
    /// time that passes moves a row: at 60 the window of the act is over, and at 30 that of a refusal alone. An unknown
    /// outcome asks for the same command again there all the same, and a refusal behind it or behind a `pending` has a
    /// window of its own. Each line of the act stands behind one on
    /// the id that it was given and ahead of one of the launcher's own, and of two that the act says the last counts.
    #[test]
    fn a_window_that_is_over_ends_the_runs_of_a_command_but_behind_an_unknown_outcome() {
        let base = std::env::temp_dir().join(format!("window-{}", std::process::id()));
        std::fs::create_dir(&base).expect("a directory");
        let launcher = base.join("launcher");
        let text = r#"#!/bin/sh
echo run >> "$XDG_DATA_HOME/runs"
line=$(printf '%s\n' "$ANSWERS" | sed -n "$(wc -l < "$XDG_DATA_HOME/runs")p")
case "$line" in
  '') echo '{"state":"done"}'; exit 0 ;;
  '{'*) echo "$line" ;;
  *) echo "a line on the id" >&2; echo "$line" | tr '|' '\n' >&2; echo "the launcher ends" >&2 ;;
esac
exit 1
"#;
        std::fs::write(&launcher, text).expect("the launcher");
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o700);
        std::fs::set_permissions(&launcher, mode).expect("the mode");
        let pending = r#"{"state":"pending","cause":"claim_artifacts"}"#;
        let unknown = "delete outcome unknown (deadline_expired: reason_withheld); run it again";
        let busy = "delete refused with daemon_busy; nothing was written";
        // A refusal that is no reason to send again, under a root whose name reads as one.
        let refused =
            "delete rejected (conflict: reason_withheld); nothing was written; data root: /srv/a";
        let ended = [
            (vec![0, 60], pending.to_owned()),
            (vec![0, 60], unknown.to_owned()),
            (vec![0, 30], busy.to_owned()),
            (vec![0, 30], unknown.to_owned()),
            (vec![0, 30, 31], format!("{unknown}\n{busy}")),
            (vec![0, 30, 31], format!("{pending}\n{busy}")),
            (vec![0, 1], format!("{refused} outcome unknown (b)")),
            (vec![0, 1], format!("{refused} refused with daemon_busy; b")),
            (vec![0, 30], format!("{unknown}; data root: /srv/a")),
            (vec![0, 1], format!("{busy}; data root: /srv/a")),
            (vec![0, 30], format!("{busy}|{unknown}")),
        ]
        .map(|(seconds, answers)| {
            let data = base.join("data");
            std::fs::create_dir(&data).expect("the data root");
            let launch = Launch {
                launcher: launcher.clone(),
                env: vec![("ANSWERS".into(), answers.clone().into())],
                ..Launch::default()
            };
            let mut provider = BuildProvider::new(launch, &data).expect("the provider");
            provider.ready = true;
            let (start, readings) = (Instant::now(), RefCell::new(seconds.into_iter()));
            let read = || readings.borrow_mut().next().expect("a reading");
            let clock = || start + Duration::from_secs(read());
            let ended = provider.operated(&["delete-memory"], clock);
            drop(provider);
            std::fs::remove_dir_all(&data).expect("the data root goes");
            ended.map_err(|error| error.0.contains(&answers))
        });
        std::fs::remove_dir_all(&base).expect("the directory goes");
        assert_eq!(
            ended,
            [
                Err(true),
                Err(true),
                Err(true),
                Ok(()),
                Ok(()),
                Ok(()),
                Err(true),
                Err(true),
                Ok(()),
                Ok(()),
                Ok(())
            ]
        );
    }

    /// A child that another thread of the process forks holds a copy of the lease's open file until it replaces its
    /// image, so a copy can outlive the provider. Rejects a drop that closes the provider's own descriptor alone.
    #[test]
    fn a_dropped_provider_frees_its_data_root_while_a_copy_of_its_lease_stands() {
        let data = std::env::temp_dir().join(format!("lease-copy-{}", std::process::id()));
        std::fs::create_dir(&data).expect("the data root");
        let provider = || {
            let launcher = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml").into();
            let launch = Launch {
                launcher,
                ..Launch::default()
            };
            BuildProvider::new(launch, &data)
        };
        let first = provider().expect("the first provider");
        let copy = first
            .scratch
            .lease
            .0
            .try_clone()
            .expect("a copy of the lease");
        drop(first);
        let next = provider().err();
        drop(copy);
        std::fs::remove_dir_all(&data).expect("the data root goes");
        assert!(next.is_none(), "{next:?}");
    }
}
