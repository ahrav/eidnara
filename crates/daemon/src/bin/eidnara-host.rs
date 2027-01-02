//! `eidnara-host` is the lifecycle and serve executable.
//!
//! `eidnara-host` depends on `daemon` and `host-runtime`; neither dependency depends on `eidnara-host`.
//! `--version`, `--help`, `release-info`, `input-lock-digest`, and `build-profile` have no side effects.
//! `build-profile` prints `debug` when debug assertions are compiled in and `release` otherwise; payload builders match it against the manifest mode.
//! Each lifecycle command emits exactly one `eidnara.daemon/v1` JSON object on stdout.
//! Exit 0 means `ok:true`; exit 1 indicates an operational failure. A lifecycle command whose stdout has lost its
//! reader keeps that status with its object unread. Where writing the object reports any other error, as on a full
//! device, the command exits 1 whatever it did, and the output can be empty or cut short.
//! Exit 2 indicates a usage error and makes no lifecycle call.
//! `gateway` serves the portable contract on standard input and output, or its Find, Read and `write` as tools there, or
//! writes one seeding statement. Its exit status is 1 after a lost daemon or a failed seeding statement, and 3 if
//! `gateway_serve` cannot start its runtime, its log's writer thread or the thread that reads its input, read input, or
//! write output, or if the launch of its tool mode does not bind.
//! `workspace erase-record` prints one JSON line where the erase is applied and exits 0 only where it says `done`;
//! `workspace delete-memory` does so where the delete has begun. `workspace archive` and `workspace restore` print one
//! where the workspace has the state they name, and exit 0 then. `workspace show` prints one with the numbers that the
//! daemon counted, zeros among them, and exits 0 only where that line was printed. `workspace export` prints one and exits 0
//! where its file stands whole. `workspace import` prints one where every line of the file that it carries is stored, and
//! exits 0 only where that line was printed.

#![deny(unsafe_code, clippy::print_stderr)]

/// A transform pass allocates and frees its window's strings across the unit thread and the
/// per-block map's workers; mimalloc keeps those frees on per-thread pages.
#[global_allocator]
static GLOBAL_ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Writes one line to standard error and drops it where the write is refused, so the command keeps its result line
/// and its exit. `eprintln!` panics there. The write still waits on a full pipe that nobody reads, also in the calls
/// under the lifecycle lock; `bounded_line` bounds its line with a [`QueuedLog`].
macro_rules! errln {
    ($($line:tt)*) => {{
        let _ = writeln!(std::io::stderr(), $($line)*);
    }};
}

#[path = "eidnara_host/network.rs"]
mod network;
#[path = "eidnara_host/serve.rs"]
mod serve;
#[path = "eidnara_host/spawn.rs"]
mod spawn;

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_routes::commit::MAX_OPERATOR_ID_BYTES;
use daemon::release_contract;
use host_runtime::generation::{
    GenerationError, GenerationManifest, GenerationStore, SourceSpec, StageMeta,
};
use host_runtime::model_execution::aws_helper;
use host_runtime::{
    Client, ConnectionInfo, InstanceError, LifecycleProbe, LifecycleState,
    LifecycleTransactionLock, NamespaceAnchor, ProbeFreshness, SendOutcome,
};
use portable_gateway::{MemoryAct, ProjectAtPath};

// Lifecycle deadlines.

/// The outer aggregate caps fresh Linux request-to-authenticated-transport handling at 60 seconds.
const OUTER_AGGREGATE: Duration = Duration::from_secs(60);
/// The 10-second spawn/publication/auth budget covers staged-generation revalidation and retained harness closure hashing before publication.
/// Before publication, `serve` revalidates the staged generation and hashes every retained harness closure node.
/// Both qualified harnesses can require hashing hundreds of megabytes of closure nodes.
/// The budget covers cold-page-cache reads of the retained harness closure nodes.
const SPAWN_PUBLICATION_AUTH: Duration = Duration::from_secs(10);
/// The teardown budget covers committed shutdown through publication removal and acquisition of both fences.
const STOP_TEARDOWN: Duration = Duration::from_secs(10);
/// The command waits at most 5 seconds for an observed `starting` or `stopping` transition before reporting `lifecycle_busy`.
const TRANSITION_SETTLE: Duration = Duration::from_secs(5);
const REPROBE_INTERVAL: Duration = Duration::from_millis(100);
/// The 500 ms close grace prevents a stalled peer from hanging the phase after a proven handshake.
/// Expiry after a proven handshake does not change the authentication verdict.
/// The handshake settles the authentication verdict before close grace begins.
const CLOSE_GRACE: Duration = Duration::from_millis(500);
/// The bound on the one `host.status` query `status` makes of a running daemon: its connect, authentication and call.
/// The close after the call takes up to [`CLOSE_GRACE`] more.
const STATUS_QUERY_BOUND: Duration = Duration::from_secs(2);
/// A `start` that is still at work after this time ends, and its lock with it. The plugin answers for it at [`OUTER_AGGREGATE`] and lets it go on, since a first copy of the daemon's files that is cut off begins from nothing at the next start.
/// `LATE_START_MS` in `native-launcher.ts` is the same time, for as long as the harness runs.
const LATE_START_SECONDS: u32 = 600;
/// `start` stops waiting for the transaction lock while this much of the aggregate remains.
/// The reserve keeps the settle and spawn/publication/auth budgets available after a late acquisition.
/// The plugin anchors its own aggregate before it spawns this process and answers for it at that deadline.
/// A lock wait that ran to `outer` would therefore be reported as `startup_timeout` instead of `lifecycle_busy`.
const TRANSACTION_LOCK_RESERVE: Duration = TRANSITION_SETTLE.saturating_add(SPAWN_PUBLICATION_AUTH);

/// The override can lengthen only the spawn/publication/auth and teardown caps.
/// The aggregate deadline prevents any phase-cap value from causing an unbounded wait.
/// Release builds ignore the variable, like the other `EIDNARA_HOST_TEST_*` overrides.
#[cfg(debug_assertions)]
const PHASE_CAP_ENV: &str = "EIDNARA_HOST_TEST_PHASE_CAP_MS";
/// The override can only shorten the transaction lock wait, so a test observes expiry without the production wait.
/// Release builds ignore the variable, like the other `EIDNARA_HOST_TEST_*` overrides.
#[cfg(debug_assertions)]
const LOCK_WAIT_ENV: &str = "EIDNARA_HOST_TEST_LOCK_WAIT_MS";

/// Seconds in the place of [`LATE_START_SECONDS`], for a test. Release builds ignore the variable.
#[cfg(debug_assertions)]
const LATE_START_ENV: &str = "EIDNARA_HOST_TEST_LATE_START_SECONDS";

#[cfg(debug_assertions)]
fn late_start_seconds() -> u32 {
    let raw = std::env::var(LATE_START_ENV).ok();
    raw.and_then(|value| value.parse::<u32>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(LATE_START_SECONDS)
}

#[cfg(not(debug_assertions))]
fn late_start_seconds() -> u32 {
    LATE_START_SECONDS
}

#[cfg(debug_assertions)]
fn phase_cap(default: Duration) -> Duration {
    let raw = std::env::var_os(PHASE_CAP_ENV);
    phase_cap_override(default, raw.as_deref().and_then(|value| value.to_str()))
}

#[cfg(not(debug_assertions))]
fn phase_cap(default: Duration) -> Duration {
    default
}

#[cfg(debug_assertions)]
fn phase_cap_override(default: Duration, raw: Option<&str>) -> Duration {
    match raw.and_then(|value| value.parse::<u64>().ok()) {
        Some(ms) if ms > 0 => default.max(Duration::from_millis(ms)).min(OUTER_AGGREGATE),
        _ => default,
    }
}

fn phase_deadline(outer: Instant, cap: Duration) -> Instant {
    let now = Instant::now();
    let remaining = outer.saturating_duration_since(now);
    now + cap.min(remaining)
}

/// The deadline for acquiring the transaction lock leaves `TRANSACTION_LOCK_RESERVE` of the aggregate unspent.
/// The reserve is anchored to `outer`, so work done before the wait shortens the wait rather than the reserve.
fn transaction_lock_deadline(outer: Instant) -> Instant {
    let latest = outer
        .checked_sub(TRANSACTION_LOCK_RESERVE)
        .unwrap_or_else(Instant::now);
    phase_deadline(
        latest,
        lock_wait(OUTER_AGGREGATE.saturating_sub(TRANSACTION_LOCK_RESERVE)),
    )
}

#[cfg(debug_assertions)]
fn lock_wait(default: Duration) -> Duration {
    let raw = std::env::var_os(LOCK_WAIT_ENV);
    lock_wait_override(default, raw.as_deref().and_then(|value| value.to_str()))
}

#[cfg(not(debug_assertions))]
fn lock_wait(default: Duration) -> Duration {
    default
}

/// A zero wait would report `lifecycle_busy` before one acquisition attempt, so `0` is ignored like other unusable values.
#[cfg(debug_assertions)]
fn lock_wait_override(default: Duration, raw: Option<&str>) -> Duration {
    match raw.and_then(|value| value.parse::<u64>().ok()) {
        Some(ms) if ms > 0 => default.min(Duration::from_millis(ms)),
        _ => default,
    }
}

/// Deadline for the successor's publication and authentication evidence.
///
/// After a committed stop the successor spawn is the only path that restores service, so
/// the wait keeps the full cap even when `outer` has already passed; clamping it would
/// report `startup_timeout` for a daemon that then publishes. Without a committed stop the
/// aggregate deadline still bounds the wait.
fn publication_deadline(outer: Instant, cap: Duration, stop_committed: bool) -> Instant {
    if stop_committed {
        Instant::now() + cap
    } else {
        phase_deadline(outer, cap)
    }
}

// Result reasons use the closed v1 vocabulary.

const SCHEMA: &str = "eidnara.daemon/v1";
/// Reason for a running incarnation whose credential did not authenticate; `finish` also fails the publication check on it.
const AUTHENTICATION_FAILED: &str = "authentication_failed";
/// Reason of a command that a running daemon gave no connection, since each one is taken. The daemon proved the published credential ahead of that answer, so the publication check passes.
const CONNECTIONS_FULL: &str = "connections_full";
/// Reason of a command whose stop did not complete; with no stop committed it names a daemon that gave the handshake no answer, so no shutdown request was sent.
const SHUTDOWN_TIMEOUT: &str = "shutdown_timeout";

fn remediation_for(reason: &'static str) -> Option<&'static str> {
    match reason {
        "internal_error" => Some("report_bug"),
        "no_data_dir" | "unsupported_filesystem" => Some("set_data_directory"),
        "data_dir_too_long" => Some("set_data_directory"),
        "data_dir_insecure" => Some("secure_data_directory"),
        "unsupported_platform" => Some("use_supported_platform"),
        "unsupported_install_layout" => Some("use_supported_install_layout"),
        "unsupported_state_schema" => Some("align_versions"),
        "native_payload_invalid" => Some("reinstall_eidnara"),
        "native_payload_missing" => Some("install_native_payload"),
        "insufficient_storage" => Some("free_storage"),
        "native_probe_unavailable" | "kernel_ingestion_fail_closed" => Some("run_daemon_restart"),
        "wedged"
        | "publication_invalid"
        | "publication_stale"
        | "publication_missing"
        | "authentication_failed"
        | "shutdown_timeout"
        | "startup_timeout" => Some("inspect_daemon_process"),
        CONNECTIONS_FULL => Some("close_a_terminal"),
        "unsupported_proof_version"
        | "incompatible_control"
        | "incompatible_daemon"
        | "incompatible_module"
        | "incompatible_epochs" => Some("align_versions"),
        "lifecycle_busy"
        | "storage_starting"
        | "kernel_starting"
        | "local_embeddings_starting"
        | "stopping"
        | "starting" => Some("wait_and_retry"),
        "storage_unavailable" | "kernel_unavailable" => Some("inspect_storage"),
        "local_embeddings_degraded" => Some("inspect_local_embeddings"),
        "not_running" => Some("run_daemon_start"),
        // Mirrors `warn_remediations` in `RELEASE_CONTRACT_JSON`.
        "kernel_capacity_warn" | KERNEL_COMMIT_REFUSED | "harness_copy_unwritable" => {
            Some("inspect_storage")
        }
        "harness_inputs_differ" => Some("run_daemon_restart"),
        "kernel_lagging" => Some("inspect_kernel_projector"),
        "host_status_unobserved" => Some("inspect_daemon_process"),
        _ => None,
    }
}

#[derive(serde::Serialize, Clone, Copy, Default)]
struct Effects {
    stop_committed: bool,
    start_committed: bool,
}

#[derive(serde::Serialize)]
struct Check {
    id: &'static str,
    status: &'static str,
    reason: &'static str,
    remediation: Option<&'static str>,
}

#[derive(serde::Serialize, Default)]
struct Versions {
    release: Option<&'static str>,
    proof: Option<&'static str>,
    daemon: Option<String>,
    /// The running daemon's wire word, `wire_digest` in its publication; `None` where it names none.
    wire: Option<String>,
    context: Option<String>,
    local_embeddings: Option<String>,
    model_execution: Option<String>,
}

impl Versions {
    /// Versions this executable knows without observing a daemon: the release and the module versions the embedded contract carries.
    fn local() -> Self {
        Versions {
            release: Some(release_contract::RELEASE_VERSION),
            context: Some(release_contract::CONTEXT_MODULE_VERSION.to_owned()),
            local_embeddings: Some(release_contract::LOCAL_EMBEDDINGS_MODULE_VERSION.to_owned()),
            model_execution: Some(release_contract::MODEL_EXECUTION_MODULE_VERSION.to_owned()),
            ..Versions::default()
        }
    }

    fn set_daemon(&mut self, daemon: Option<DaemonBuild>) {
        if let Some(DaemonBuild { version, wire }) = daemon {
            (self.daemon, self.wire) = (Some(version), wire);
        }
    }
}

#[derive(serde::Serialize)]
struct DaemonResult {
    schema: &'static str,
    command: &'static str,
    ok: bool,
    state: &'static str,
    reason: &'static str,
    remediation: Option<&'static str>,
    effects: Option<Effects>,
    checks: Vec<Check>,
    versions: Versions,
    /// In the answer of `status` alone: the plugins and the CLI read `probe`, and refuse a member that they do not list.
    #[serde(skip_serializing_if = "Option::is_none")]
    data_root: Option<String>,
    /// A running daemon gave the handshake no answer inside its bound; `finish` fails the publication check on it.
    #[serde(skip)]
    unanswered: bool,
}

impl DaemonResult {
    fn new(command: &'static str, ok: bool, state: &'static str, reason: &'static str) -> Self {
        // What is refused late in a command outdates the state that the command saw before.
        let state = match reason {
            "data_dir_insecure" => "unavailable",
            "wedged" => "wedged",
            _ => state,
        };
        DaemonResult {
            schema: SCHEMA,
            command,
            ok,
            state,
            reason,
            remediation: remediation_for(reason),
            effects: None,
            checks: Vec::new(),
            versions: Versions::local(),
            data_root: None,
            unanswered: false,
        }
    }

    /// A running daemon that gave the handshake no answer, answered with `reason`, the command's timeout.
    fn unanswered(command: &'static str, reason: &'static str) -> Self {
        let mut result = Self::new(command, false, "running", reason);
        result.unanswered = true;
        result
    }

    /// A failed stop phase; `shutdown_timeout` with no stop committed is the stop that got no answer.
    fn stop_failed(
        command: &'static str,
        stop_committed: bool,
        state: &'static str,
        reason: &'static str,
    ) -> Self {
        let mut result = Self::new(command, false, state, reason);
        result.unanswered = !stop_committed && reason == SHUTDOWN_TIMEOUT;
        result
    }

    fn with_effects(mut self, effects: Effects) -> Self {
        self.effects = Some(effects);
        self
    }

    /// Names the data root that the command used, where one resolves.
    fn with_data_root(mut self) -> Self {
        let root = host_runtime::data_dir_path(None).ok();
        self.data_root = root.map(|root| root.to_string_lossy().into_owned());
        self
    }

    fn finish(mut self) -> Self {
        // Applicable checks derive from the final verdict.
        // The lifecycle check reports lock coherence.
        // The publication check reports whether a running incarnation's credential was observed, so a running incarnation whose credential failed authentication fails it, and so does one that gave the handshake no answer.
        // lexicographically sorted.
        let fences = match self.state {
            "wedged" => ("fail", "wedged"),
            "unavailable" => ("skip", "healthy"),
            _ => ("pass", "healthy"),
        };
        let publication = match (self.state, self.reason) {
            ("running", AUTHENTICATION_FAILED) => ("fail", AUTHENTICATION_FAILED),
            ("running", reason) if self.unanswered => ("fail", reason),
            ("running", _) => ("pass", "healthy"),
            ("wedged", _) => ("fail", "wedged"),
            _ => ("skip", "healthy"),
        };
        let mut checks = std::mem::take(&mut self.checks);
        checks.push(Check {
            id: "lifecycle.fences",
            status: fences.0,
            reason: fences.1,
            remediation: remediation_for(fences.1),
        });
        checks.push(Check {
            id: "lifecycle.publication",
            status: publication.0,
            reason: publication.1,
            remediation: remediation_for(publication.1),
        });
        checks.sort_by(|a, b| a.id.cmp(b.id));
        self.checks = checks;
        self
    }
}

// Command-line parsing.

enum Command {
    Version,
    Help,
    ReleaseInfo,
    InputLockDigest,
    BuildProfile,
    Status,
    /// The lifecycle observation alone, with no connection; the plugins' policy launches it and asks `host.status` itself.
    Probe {
        payload_manifest_digest: Option<String>,
    },
    Start {
        payload_dir: Option<PathBuf>,
        payload_manifest_digest: Option<String>,
    },
    Stop,
    Restart {
        payload_dir: Option<PathBuf>,
        payload_manifest_digest: Option<String>,
    },
    Serve,
    /// Installs an owner's search admission records after the daemon's own validation.
    InstallSearchAdmission {
        manifest: PathBuf,
        campaign: PathBuf,
    },
    /// Sends one search lifecycle operation to the running daemon.
    Search(SearchOperation),
    /// Serves the portable contract on standard input and output, or writes one seeding statement.
    Gateway(GatewayMode),
    /// Erases one memory of a workspace or an existing project through the running daemon.
    EraseRecord(portable_gateway::RecordErase),
    /// Deletes the memory of a workspace or an existing project through the running daemon, archives it, or ends its
    /// archive.
    Memory(portable_gateway::MemoryOrder),
    /// Counts the memories of a workspace or an existing project through the running daemon.
    ShowWorkspace(portable_gateway::WorkspaceShow),
    /// Writes the memories of an archived workspace or existing project to a file.
    ExportWorkspace(portable_gateway::WorkspaceExport),
    /// Stores the memories of an exported file in a workspace or an existing project through the running daemon.
    ImportWorkspace(portable_gateway::WorkspaceImport),
}

/// The two modes of `gateway`; `tools` of the serving one is what the documents call its tool mode.
enum GatewayMode {
    /// Serves requests until the input ends, with a Find's scan bound in rows; with `tools`, the calls of a client that
    /// can only call tools, under the one binding it states. On Linux `gateway_pages`, which reads the command line
    /// ahead of `main`, asks the kernel for its flag for this mode's process unless the host set `MIMALLOC_ALLOW_THP`:
    /// each spelling of this mode is named in `gateway_pages::names_serving_gateway`, and the mode starts no program,
    /// which would inherit the flag.
    Serve {
        scan_bound: usize,
        tools: Option<portable_gateway::ToolLaunch>,
    },
    /// Writes the one statement of the process arguments; never reads standard input.
    Seed(portable_gateway::SeedLine),
}

/// The operator's search lifecycle operations and the fields each carries.
#[derive(Debug, Clone, PartialEq, Eq)]
enum SearchOperation {
    Status,
    Rebuild,
    Disable,
    Recover { authorization_ref: String },
    Abandon { operator_id: String, reason: String },
}

impl SearchOperation {
    fn method(&self) -> &'static str {
        match self {
            Self::Status => "search.lifecycle.status",
            Self::Rebuild => "search.lifecycle.rebuild",
            Self::Disable => "search.lifecycle.disable",
            Self::Recover { .. } => "search.lifecycle.recover",
            Self::Abandon { .. } => "search.lifecycle.abandon",
        }
    }

    /// The request body: the routed envelope for `project_root` plus the operation's own fields.
    fn body(&self, project_root: &Path) -> serde_json::Value {
        let mut body = serde_json::json!({
            "method": self.method(),
            "session_id": SEARCH_OPERATOR_SESSION,
            "project_root": project_root,
        });
        match self {
            Self::Recover { authorization_ref } => {
                body["authorization_ref"] = serde_json::json!(authorization_ref);
            }
            Self::Abandon {
                operator_id,
                reason,
            } => {
                body["operator_id"] = serde_json::json!(operator_id);
                body["reason"] = serde_json::json!(reason);
            }
            Self::Status | Self::Rebuild | Self::Disable => {}
        }
        body
    }
}

/// The session a `search` route binds; the route's harness is `cli`, which the daemon keeps out of background participation.
const SEARCH_OPERATOR_SESSION: &str = "search-operator";
/// The time one `search` operation may take, connection included.
const SEARCH_DEADLINE: Duration = Duration::from_secs(30);

/// Whether `value` asks for help. No flag and no path takes it, so an operator who asks what to type runs nothing.
fn asks_help(value: impl AsRef<std::ffi::OsStr>) -> bool {
    matches!(value.as_ref().to_str(), Some("--help" | "-h"))
}

fn parse_search(args: &[&str]) -> Result<SearchOperation, String> {
    let flag = |name: &str, rest: &[&str]| -> Result<String, String> {
        let mut value = None;
        let mut iter = rest.iter();
        while let Some(arg) = iter.next() {
            if *arg != name {
                return Err(refusal("unknown search argument", arg));
            }
            let Some(next) = iter
                .next()
                .filter(|next| !next.is_empty() && !asks_help(next))
            else {
                return Err(format!("{name} requires a value"));
            };
            if value.replace((*next).to_owned()).is_some() {
                return Err(format!("duplicate {name}"));
            }
        }
        value.ok_or_else(|| format!("search requires {name}"))
    };
    match args {
        ["status"] => Ok(SearchOperation::Status),
        ["rebuild"] => Ok(SearchOperation::Rebuild),
        ["disable"] => Ok(SearchOperation::Disable),
        ["recover", rest @ ..] => Ok(SearchOperation::Recover {
            authorization_ref: flag("--authorization", rest)?,
        }),
        ["abandon", rest @ ..] => {
            let (mut operator, mut reason) = (Vec::new(), Vec::new());
            let mut iter = rest.iter();
            while let Some(arg) = iter.next() {
                let into = match *arg {
                    "--operator" => &mut operator,
                    "--reason" => &mut reason,
                    other => return Err(refusal("unknown search argument", other)),
                };
                into.push(*arg);
                into.push(iter.next().copied().unwrap_or(""));
            }
            Ok(SearchOperation::Abandon {
                operator_id: flag("--operator", &operator)?,
                reason: flag("--reason", &reason)?,
            })
        }
        _ => Err("search takes status, rebuild, disable, recover --authorization <ref>, or abandon --operator <id> --reason <text>".to_owned()),
    }
}

/// The arguments of `workspace erase-record`, those of `workspace delete-memory` among them. In a value's place each is a
/// value left out, for each act: the two have no way back, and a count would be of a workspace that nobody meant.
const ERASE_NAMES: [&str; 6] = [
    "--workspace",
    "--directory",
    "--key",
    "--operator",
    "--principal",
    PROJECT,
];

/// Gives the name by which `eidnara projects` prints a project, for an act to hold the folder of `--directory` to. In a
/// value's place it is that value, since a host can keep a workspace under an id that is spelled so.
const PROJECT: &str = "--project";

/// Parses the arguments of `workspace`. A value is never repeated: the key and the ids are the operator's own words.
fn parse_workspace(args: &[&str]) -> Result<Command, String> {
    let rest = match args {
        ["erase-record", rest @ ..] => rest,
        ["delete-memory", rest @ ..] => {
            return parse_memory_order(MemoryAct::Delete, "delete-memory", rest);
        }
        ["show", rest @ ..] => return parse_show(rest).map(Command::ShowWorkspace),
        ["archive", rest @ ..] => return parse_memory_order(MemoryAct::Archive, "archive", rest),
        ["restore", rest @ ..] => return parse_memory_order(MemoryAct::Restore, "restore", rest),
        ["export", rest @ ..] => return parse_export(rest).map(Command::ExportWorkspace),
        ["import", rest @ ..] => return parse_import(rest).map(Command::ImportWorkspace),
        _ => return Err("workspace takes erase-record --workspace <id> [--directory <dir> [--project <name>]] --key <key> --operator <id> [--principal <name>], delete-memory --workspace <id> [--directory <dir> [--project <name>]] --operator <id>, show --workspace <id> [--directory <dir> [--project <name>]], archive --workspace <id> [--directory <dir> [--project <name>]] --operator <id>, restore --workspace <id> [--directory <dir> [--project <name>]] --operator <id>, export --workspace <id> [--directory <dir> [--project <name>]] --operator <id> --to <file>, or import --workspace <id> [--directory <dir> [--project <name>]] --operator <id> --from <file> [--principal <old>=<new>]... [--drop-unnamed-authors]".to_owned()),
    };
    let [workspace, directory, key, operator, principal, project] =
        workspace_values(rest, ERASE_NAMES)?;
    let required = |value: Option<String>, name| {
        value.ok_or_else(|| format!("workspace erase-record requires {name}"))
    };
    let erase = portable_gateway::RecordErase {
        workspace: required(id_of(workspace, &project), "--workspace")?,
        directory,
        project,
        key: required(key, "--key")?,
        operator: required(operator, "--operator")?,
        principal,
    };
    check_workspace(&erase.workspace, &erase.directory, &erase.project)?;
    check_operator(&erase.operator)?;
    if (erase.principal.as_deref())
        .is_some_and(|principal| principal.len() > portable_contract::NAME_BYTES.1)
    {
        return Err("--principal requires 1 to 256 bytes".to_owned());
    }
    Ok(Command::EraseRecord(erase))
}

/// The value of each of `names` in `args`, the arguments of an act of `workspace` behind its word. One of `names` or of
/// the erase's in a value's place is a value left out, but for [`PROJECT`].
fn workspace_values<const N: usize>(
    args: &[&str],
    names: [&str; N],
) -> Result<[Option<String>; N], String> {
    let mut values = [const { None }; N];
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let at = names.iter().position(|name| name == arg);
        let at = at.ok_or_else(|| refusal("unknown workspace argument", arg))?;
        let value = (rest.next())
            .filter(|value| {
                let is_name = ERASE_NAMES.contains(value) || names.contains(value);
                !(value.is_empty() || is_name && **value != PROJECT || asks_help(value))
            })
            .ok_or_else(|| format!("{} requires a value", names[at]))?;
        if values[at].replace((*value).to_owned()).is_some() {
            return Err(format!("duplicate {}", names[at]));
        }
    }
    Ok(values)
}

/// The id that an act takes: where the operator named the project, which needs a folder beside it, any one does.
fn id_of(workspace: Option<String>, project: &Option<String>) -> Option<String> {
    workspace.or_else(|| project.is_some().then(|| "any".to_owned()))
}

/// Holds a workspace and a directory to a Bind's bounds, and a project to the spelling of a name of the list, beside a
/// directory: the gateway holds the directory's project to it.
fn check_workspace(
    workspace: &str,
    directory: &Option<String>,
    project: &Option<String>,
) -> Result<(), String> {
    if workspace.len() > portable_contract::NAME_BYTES.1 {
        return Err("--workspace requires 1 to 256 bytes".to_owned());
    }
    if let Some(project) = project {
        if directory.is_none() {
            return Err("--project requires --directory".to_owned());
        }
        if !portable_gateway::is_listed_name(project) {
            return Err("--project requires a name that `eidnara projects` prints".to_owned());
        }
    }
    if directory.as_ref().is_some_and(|directory| {
        !directory.starts_with('/') || directory.len() > portable_contract::MAX_DIRECTORY_BYTES
    }) {
        return Err("--directory requires an absolute path of at most 4096 bytes".to_owned());
    }
    Ok(())
}

/// The arguments of `workspace show`.
fn parse_show(args: &[&str]) -> Result<portable_gateway::WorkspaceShow, String> {
    let [workspace, directory, project] =
        workspace_values(args, ["--workspace", "--directory", PROJECT])?;
    let workspace = id_of(workspace, &project).ok_or("workspace show requires --workspace")?;
    check_workspace(&workspace, &directory, &project)?;
    Ok(portable_gateway::WorkspaceShow {
        workspace,
        directory,
        project,
    })
}

/// Holds an operator's id to the bounds of the daemon's.
fn check_operator(operator: &str) -> Result<(), String> {
    if operator.trim().is_empty() || operator.len() > MAX_OPERATOR_ID_BYTES {
        return Err("--operator requires 1 to 512 bytes that are not all blank".to_owned());
    }
    Ok(())
}

/// The arguments of `workspace export`. The operator is asked for as by every act that takes one, and is sent nowhere.
fn parse_export(args: &[&str]) -> Result<portable_gateway::WorkspaceExport, String> {
    let names = ["--workspace", "--directory", "--operator", "--to", PROJECT];
    let [workspace, directory, operator, to, project] = workspace_values(args, names)?;
    let required = |value: Option<String>, argument| {
        value.ok_or_else(|| format!("workspace export requires {argument}"))
    };
    let workspace = required(id_of(workspace, &project), "--workspace")?;
    let operator = required(operator, "--operator")?;
    let export = portable_gateway::WorkspaceExport {
        workspace,
        directory,
        project,
        to: PathBuf::from(required(to, "--to")?),
    };
    check_workspace(&export.workspace, &export.directory, &export.project)?;
    check_operator(&operator)?;
    Ok(export)
}

/// The arguments of `workspace import`: those of [`workspace_values`], and any number of `--principal`, whose value gives a
/// person's name where the file was written, up to its first `=`, and the name that the person has here, and
/// `--drop-unnamed-authors`, which takes no value and stands where a name can. Behind a name it is that name's value left
/// out, as each name is. The operator is asked for as by [`parse_export`], and is sent nowhere.
fn parse_import(args: &[&str]) -> Result<portable_gateway::WorkspaceImport, String> {
    let names = [
        "--workspace",
        "--directory",
        "--operator",
        "--from",
        PROJECT,
    ];
    let drop = "--drop-unnamed-authors";
    let (mut drops_unnamed_authors, mut persons, mut rest) = (false, Vec::new(), Vec::new());
    let mut args = args.iter().copied();
    while let Some(name) = args.next() {
        if name == drop {
            drops_unnamed_authors = true;
            continue;
        }
        let value = args.next();
        let is_person = name == "--principal";
        if value == Some(drop) && (is_person || names.contains(&name)) {
            return Err(format!("{name} requires a value"));
        }
        if is_person {
            persons.push(value);
        } else {
            rest.extend([Some(name), value].into_iter().flatten());
        }
    }
    let mut principals: Vec<(String, String)> = Vec::new();
    let (least, most) = portable_contract::NAME_BYTES;
    let fits = |name: &str| (least..=most).contains(&name.len());
    for pair in persons {
        let named = pair.and_then(|names| names.split_once('='));
        let named = named.filter(|(old, new)| fits(old) && fits(new));
        let (old, new) = named.ok_or("--principal requires <old>=<new>, each of 1 to 256 bytes")?;
        if principals.iter().any(|(named, _)| named == old) {
            return Err("duplicate <old> of --principal".to_owned());
        }
        principals.push((old.to_owned(), new.to_owned()));
    }
    let [workspace, directory, operator, from, project] = workspace_values(&rest, names)?;
    let required = |value: Option<String>, argument| {
        value.ok_or_else(|| format!("workspace import requires {argument}"))
    };
    let workspace = required(id_of(workspace, &project), "--workspace")?;
    let operator = required(operator, "--operator")?;
    check_workspace(&workspace, &directory, &project)?;
    check_operator(&operator)?;
    Ok(portable_gateway::WorkspaceImport {
        workspace,
        directory,
        project,
        from: PathBuf::from(required(from, "--from")?),
        principals,
        drops_unnamed_authors,
    })
}

/// The arguments of `workspace <name>`, which does `act`, each held to what [`parse_workspace`] holds an erase's to.
fn parse_memory_order(act: MemoryAct, name: &str, args: &[&str]) -> Result<Command, String> {
    let [workspace, directory, operator, project] =
        workspace_values(args, ["--workspace", "--directory", "--operator", PROJECT])?;
    let required = |value: Option<String>, argument| {
        value.ok_or_else(|| format!("workspace {name} requires {argument}"))
    };
    let order = portable_gateway::MemoryOrder {
        act,
        workspace: required(id_of(workspace, &project), "--workspace")?,
        directory,
        project,
        operator: required(operator, "--operator")?,
    };
    check_workspace(&order.workspace, &order.directory, &order.project)?;
    check_operator(&order.operator)?;
    Ok(Command::Memory(order))
}

/// Sends `operation` over a context route bound with harness `cli` and prints the daemon's answer as one JSON line; exits 0 only for an answer that is not a terminal.
fn search_lifecycle(operation: &SearchOperation) -> i32 {
    let answer = (|| -> Result<serde_json::Value, String> {
        let runtime = Runtime::new()?;
        let publication = host_runtime::runtime_dir_path(None)
            .map_err(|error| error.to_string())?
            .join(host_runtime::CONNECTION_FILE_NAME);
        let project_root = std::env::current_dir().map_err(|error| error.to_string())?;
        let body = serde_json::to_vec(&operation.body(&project_root))
            .map_err(|error| error.to_string())?;
        runtime.inner.block_on(async move {
            tokio::time::timeout(SEARCH_DEADLINE, async move {
                let client = Client::connect(&publication).await.map_err(|error| {
                    if error.is_daemon_full() {
                        "the daemon serves as many terminals as it can: close one"
                    } else {
                        "the daemon is not running or refused authentication"
                    }
                    .to_owned()
                })?;
                let answer = async {
                    let status = client.host_status().await;
                    let word = status.map_err(|error| error.to_string())?.wire_digest;
                    if !host_runtime::is_own_wire(word.as_deref()) {
                        return Err(portable_gateway::ANOTHER_BUILD.to_owned());
                    }
                    let route = client
                        .open_route(
                            host_runtime::RouteTarget {
                                module_id: "context".to_owned(),
                                kind: host_runtime::TargetKind::ToolProvider,
                            },
                            host_runtime::RouteIdentity {
                                project_root,
                                harness: "cli".to_owned(),
                                session: SEARCH_OPERATOR_SESSION.to_owned(),
                                principal: None,
                                consumer_module_id: None,
                                consumer_launch_nonce: None,
                                consumer_capabilities: Vec::new(),
                                admission_facts: None,
                                credential_fingerprints: Default::default(),
                                provider_addresses: Default::default(),
                            },
                        )
                        .await
                        .map_err(|error| error.to_string())?;
                    let response = client
                        .request(route, body, host_runtime::RequestOptions::default())
                        .await
                        .map_err(|error| error.to_string())?;
                    serde_json::from_slice::<serde_json::Value>(&response.body)
                        .map_err(|error| error.to_string())
                }
                .await;
                let _ = client.close().await;
                answer
            })
            .await
            .map_err(|_| "the search operation timed out".to_owned())?
        })
    })();
    match answer {
        Ok(answer) => {
            println!("{answer}");
            i32::from(answer["kind"] == "terminal")
        }
        Err(reason) => {
            errln!("eidnara-host: search {}: {reason}", operation.method());
            1
        }
    }
}

/// The kernel's flag that keeps a serving gateway's process on small pages, set ahead of `main`.
///
/// mimalloc advises transparent huge pages for its arena, the standard library allocates ahead of `main`, and with the
/// advice a gateway's few small allocations fault whole huge pages. Under the flag the kernel gives the process none,
/// whatever the advice; mimalloc sets the same flag itself under `MIMALLOC_ALLOW_THP=0`.
///
/// Each function here runs ahead of `main` and of the standard library's runtime. It allocates nothing, since an
/// allocation would take the huge pages that the flag is to prevent; it opens, reads and sets the flag through
/// `rustix`, whose calls are the system's own where it issues the system call itself, as on x86-64 and aarch64 (on
/// 32-bit x86, which no release is built for, its first call reads the auxiliary vector and may allocate), and the
/// standard library closes the two descriptors; it uses no environment, argument or output of the standard library;
/// and its own code has no `unwrap`, `expect`, index or arithmetic that can fail, which the lints below hold. No lint
/// holds the rest: another panic and an allocation are kept out by review. The checks beneath it, of a descriptor
/// and of a system call's answer, cannot fail.
#[cfg(target_os = "linux")]
#[deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::arithmetic_side_effects
)]
mod gateway_pages {
    use std::ffi::CStr;

    use rustix::fs::{Mode, OFlags};

    /// Sets the flag where the process's arguments are a serving gateway's and the host set no `MIMALLOC_ALLOW_THP`: a
    /// host's setting stands, `1` as well as `0`. The environment is read as the kernel holds it, which is the one the
    /// process was started with. mimalloc reads the first 10,000 variables alone: a `0` behind them keeps the flag from
    /// being set here and is not read there, and that gateway keeps the advice.
    ///
    /// The kernel keeps the flag across an `exec` and gives it to each child, so no command that starts a daemon may
    /// run under it. A serving gateway starts no program.
    ///
    /// Where the kernel's line of the arguments or the environment cannot be read, or the kernel refuses the flag, the
    /// process goes on as its host started it, and a gateway serves on the pages its host gives, with mimalloc's
    /// advice. The environment cannot be read where the user may execute the binary and not read it: the kernel then
    /// gives `/proc/self/environ` to root.
    extern "C" fn turn_huge_pages_off() {
        let open = |path: &CStr| {
            rustix::fs::open(path, OFlags::RDONLY | OFlags::CLOEXEC, Mode::empty()).ok()
        };
        let Some(arguments) = open(c"/proc/self/cmdline") else {
            return;
        };
        if !names_serving_gateway(|chunk| rustix::io::read(&arguments, chunk).ok()) {
            return;
        }
        let Some(environment) = open(c"/proc/self/environ") else {
            return;
        };
        let variables = |chunk: &mut [u8]| rustix::io::read(&environment, chunk).ok();
        if each_entry(variables, sets_no_huge_page_option).is_some() {
            let _ = rustix::thread::disable_transparent_huge_pages(true);
        }
    }

    /// The section's number places the entry behind the standard library's own, 00099, and ahead of mimalloc's start,
    /// which a build by clang numbers 101 and a build by gcc leaves without a number, behind each numbered entry. So
    /// mimalloc maps nothing ahead of the flag, as when it set the flag itself. The order holds among the entries of
    /// this binary: a shared library's constructors run ahead of them all.
    // SAFETY: the C library's start code calls each entry of `.init_array` as a C function ahead of `main`. This entry
    // is an `extern "C" fn()` that reads no argument, whatever the C library passes, and returns on every path; a
    // panic in it would abort at the `extern "C"` boundary and not unwind into the caller. It allocates nothing and
    // uses no state of the standard library's runtime. The binary's unit-test build links the entry too.
    #[used]
    #[allow(unsafe_code)]
    #[unsafe(link_section = ".init_array.00100")]
    static AHEAD_OF_MAIN: extern "C" fn() = turn_huge_pages_off;

    /// Whether `read` gives the arguments of a serving gateway, as the kernel holds them: `gateway` behind the
    /// program's name, and behind it nothing, or `--scan-bound` or `--tools` and at most the five arguments that a tool
    /// mode's launch has behind that word, which are not read. `parse_args` refuses each such line that it does not
    /// serve, `--scan-bound` without its rows or with rows that are no count among them, and a later mode of `gateway`
    /// passes once it is named here. A host that started the binary through the dynamic loader has an argument of the
    /// loader's, as the binary's path, behind the program's name, where `gateway` would stand, and its gateway serves
    /// with the advice.
    pub(super) fn names_serving_gateway(read: impl FnMut(&mut [u8]) -> Option<usize>) -> bool {
        let fits = |place: usize, argument: &[u8]| match place {
            0 | 3..=7 => true,
            1 => argument == b"gateway",
            2 => argument == b"--scan-bound" || argument == b"--tools",
            _ => false,
        };
        each_entry(read, fits).is_some_and(|arguments| arguments > 1)
    }

    /// Whether `variable` of the environment is no setting of mimalloc's option for huge pages, whose name mimalloc
    /// reads in any case.
    fn sets_no_huge_page_option(_place: usize, variable: &[u8]) -> bool {
        const OPTION: &[u8] = b"MIMALLOC_ALLOW_THP=";
        let name = variable.get(..OPTION.len());
        !name.is_some_and(|name| name.eq_ignore_ascii_case(OPTION))
    }

    /// The bytes of one read of the arguments or of the environment.
    pub(super) const READ: usize = 512;

    /// The number of entries that `read` gives, each ended by a zero byte as the kernel ends an argument and a
    /// variable, where `passes` holds for each of them by its place and its first 32 bytes. `None` where an entry
    /// fails, a read does, or the input ends inside an entry. `read` fills a part of its buffer and returns that part's
    /// length, 0 at the end.
    fn each_entry(
        mut read: impl FnMut(&mut [u8]) -> Option<usize>,
        passes: fn(usize, &[u8]) -> bool,
    ) -> Option<usize> {
        let (mut chunk, mut start) = ([0_u8; READ], [0_u8; 32]);
        let (mut place, mut length) = (0_usize, 0_usize);
        loop {
            let filled = read(&mut chunk)?;
            if filled == 0 {
                return (length == 0).then_some(place);
            }
            for byte in chunk.iter().take(filled) {
                if *byte != 0 {
                    if let Some(held) = start.get_mut(length) {
                        *held = *byte;
                    }
                    length = length.saturating_add(1);
                } else if passes(place, start.get(..length).unwrap_or(&start)) {
                    (place, length) = (place.saturating_add(1), 0);
                } else {
                    return None;
                }
            }
        }
    }
}

/// Serves the portable contract on standard input and output through the gateway library: status 0 at the end of
/// the input, 1 once it answered a request during which the daemon was lost, and 3 where it cannot serve: its
/// runtime, its log's writer thread or the thread that reads its input does not start, or a read of its input or a
/// write or a flush of its output fails. A thread of its own reads the input's lines as they arrive, so the gateway
/// sheds a line whose client gave it up, as `portable_gateway::serve_arrivals` states. It reaches the daemon whose
/// connection file the default data root names, and never starts one; with no data root or a refused one, Bind answers
/// `daemon_unreachable`, and the log says so as its first line. With `tools` it serves the tool mode, as
/// `portable_gateway::serve_tools` states, and a launch that does not bind is status 3 too.
fn gateway_serve(scan_bound: usize, tools: Option<&portable_gateway::ToolLaunch>) -> i32 {
    let up = Runtime::for_gateway().and_then(|runtime| Ok((runtime.inner, QueuedLog::start()?)));
    let (runtime, mut log) = match up {
        Ok(up) => up,
        Err(reason) => {
            gateway_error(reason);
            return 3;
        }
    };
    // The reader starts ahead of the look at the directories, so a line that arrives during the look is stamped then.
    let input = std::io::BufReader::new(std::io::stdin());
    let Ok(arrivals) = portable_gateway::Ingress::start(input) else {
        runtime.shutdown_background();
        let _ =
            log.write_all(b"eidnara-host gateway: the thread that reads its input did not start\n");
        log.finish(GATEWAY_LOG_EXIT);
        return 3;
    };
    let (connection_file, error) = match publication_path() {
        // A refused root is told as a missing one is; its path stays, so a Bind serves once that path is made safe.
        Ok(path) => {
            let look = || NamespaceAnchor::capture(None).err();
            let refused = look_within(host_runtime::CLIENT_HANDSHAKE_TIMEOUT, look);
            (path, refused.filter(refuses_data_root))
        }
        Err(error) => (PathBuf::new(), Some(error)),
    };
    if let Some(error) = error {
        let why = match error {
            InstanceError::NoDataDir => "no data directory".to_owned(),
            InstanceError::DataHomeNotAbsolute(_) => format!("no data directory ({error})"),
            _ => format!("refused data directory ({error})"),
        };
        let notice = format!("eidnara-host gateway: {why}, so Bind answers daemon_unreachable\n");
        let _ = log.write_all(notice.as_bytes());
    }
    let mut config = portable_gateway::GatewayConfig::new(connection_file);
    if let Ok(root) = host_runtime::data_dir_path(None) {
        config = config.with_data_root(&root);
    }
    let mut gateway = portable_gateway::Gateway::new(config).with_scan_bound(scan_bound);
    let served = runtime.block_on(async {
        let output = std::io::stdout().lock();
        let served = match tools {
            Some(launch) => {
                portable_gateway::serve_tools(&mut gateway, launch, arrivals, output, &mut log)
                    .await
            }
            None => portable_gateway::serve_arrivals(&mut gateway, arrivals, output, &mut log)
                .await
                .map(Some),
        };
        gateway.close().await;
        served
    });
    runtime.shutdown_background();
    let status = match served {
        Ok(Some(portable_gateway::Served::Ended)) => 0,
        Ok(Some(portable_gateway::Served::Lost)) => 1,
        // The launch did not bind, and the log names the refusal.
        Ok(None) => 3,
        Err(error) => {
            let _ = log.write_all(format!("eidnara-host gateway: {}\n", error.kind()).as_bytes());
            3
        }
    };
    log.finish(GATEWAY_LOG_EXIT);
    status
}

/// How long a gateway's exit waits for its log's writer. The wait ends once the last line is written; a full stream that
/// nobody reads holds the exit this long.
const GATEWAY_LOG_EXIT: Duration = Duration::from_secs(2);

/// The serving mode's log: a queue of at most 1,024 lines that a thread of its own writes to standard error, so
/// `serve` never waits on a reader of that stream. A line that finds the queue full is dropped, and the count of
/// dropped lines is queued, where a slot is free, ahead of the next line; a line that then finds the queue full is
/// dropped and counted in turn.
struct QueuedLog {
    queue: std::sync::mpsc::SyncSender<Vec<u8>>,
    dropped: u64,
    written: std::sync::mpsc::Receiver<()>,
}

impl QueuedLog {
    fn start() -> Result<Self, &'static str> {
        use std::io::ErrorKind::{Interrupted, WouldBlock};

        let (queue, lines) = std::sync::mpsc::sync_channel::<Vec<u8>>(1024);
        let (done, written) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .spawn(move || {
                for line in lines {
                    let mut rest = line.as_slice();
                    // Standard error can be a pipe whose writer does not wait. A full one takes the rest once somebody
                    // reads, as one whose writer waits does; every other refusal drops it.
                    while !rest.is_empty() {
                        match std::io::stderr().write(rest) {
                            Ok(taken @ 1..) => rest = &rest[taken..],
                            Err(error) if matches!(error.kind(), WouldBlock | Interrupted) => {
                                std::thread::sleep(Duration::from_millis(5));
                            }
                            _ => break,
                        }
                    }
                }
                let _ = done.send(());
            })
            .map_err(|_| "the log's writer thread did not start")?;
        Ok(Self {
            queue,
            dropped: 0,
            written,
        })
    }

    /// Whether no count of dropped lines waits, once this call has queued the count where it fits.
    fn counted(&mut self) -> bool {
        let dropped = self.dropped;
        let count = format!("{{\"event\":\"log_lines_dropped\",\"count\":{dropped}}}\n");
        if self.dropped > 0 && self.queue.try_send(count.into_bytes()).is_ok() {
            self.dropped = 0;
        }
        self.dropped == 0
    }

    /// Gives the count and the queued lines at most `bound` to be written; what is left then ends with the process.
    fn finish(mut self, bound: Duration) {
        let deadline = Instant::now() + bound;
        while !self.counted() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(1));
        }
        drop(self.queue);
        let left = deadline.saturating_duration_since(Instant::now());
        let _ = self.written.recv_timeout(left);
    }
}

impl Write for QueuedLog {
    /// Queues `bytes` as one line, since `serve` writes each of its lines whole; nothing here waits.
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if !(self.counted() && self.queue.try_send(bytes.to_vec()).is_ok()) {
            self.dropped += 1;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The managed directory under the default data root and the connection file in it, or why a command that goes through
/// its daemon takes none: no data root is named or its spelling is refused, which both read `no data directory`, its path is
/// too long, or the rule of owner, mode and link refuses it. The reason is one line, whatever the path holds.
fn admitted_paths() -> Result<(PathBuf, PathBuf), String> {
    let unnamed = |error| match error {
        InstanceError::DataDirTooLong(_) => error.to_string(),
        _ => "no data directory".to_owned(),
    };
    let managed = host_runtime::managed_dir_path(None).map_err(unnamed)?;
    let connection_file = publication_path().map_err(unnamed)?;
    let look = || NamespaceAnchor::capture(None).err();
    let refused = look_within(host_runtime::CLIENT_HANDSHAKE_TIMEOUT, look);
    match refused.filter(refuses_data_root) {
        Some(error) => Err(error.to_string().replace(char::is_control, "?")),
        None => Ok((managed, connection_file)),
    }
}

/// Prints `line` whole on standard output, as one line of JSON with the members in the order that its type gives them.
fn print_line(line: &impl serde::Serialize) -> std::io::Result<()> {
    let line = serde_json::to_string(line)?;
    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{line}").and_then(|()| stdout.flush())
}

/// What an act says of its id where `workspace` is spelled as `eidnara projects` prints a project, since whoever copied it
/// from there can mean that project: alone it is a host's id as every other is, and beside a directory no id is read, so
/// there the words stand where `project`, the name of the project whose route the act has, is another. That name is
/// `None` until the act has a route. Of a path the words stand where `at_path` says that a project is there and nothing
/// under the id.
fn said_of_id(
    workspace: &str,
    directory: &Option<String>,
    project: Option<&str>,
    at_path: Option<ProjectAtPath>,
) -> Option<String> {
    if let Some(at) = at_path {
        let once = match at.folder_stands {
            true => "",
            false => ", once an empty folder stands there",
        };
        return Some(format!(
            "--workspace is taken as the id of a workspace that a host keeps, and no memory is stored under it; nothing of the project at that path is touched, which holds memories: {}; to reach it, run the same command with that path as --directory{once}",
            at.memories
        ));
    }
    if !portable_gateway::is_listed_name(workspace) {
        return None;
    }
    if directory.is_none() {
        return Some("--workspace is taken as the id of a workspace that a host keeps; it is spelled as `eidnara projects` prints a row with no path, and reaches no project: for a project give its folder as --directory and that name as --project, and for a host's workspace on the list the id that the host binds".to_owned());
    }
    let project = project.filter(|project| *project != workspace)?;
    Some(format!(
        "the folder's project, which alone is meant, is {project}; --workspace is spelled as `eidnara projects` prints another, and it is not read beside --directory"
    ))
}

/// [`said_of_id`], printed as a line of its own: an act that writes calls it before it has a route and once it has one, and
/// so ahead of what it does, for a person who meant another memory to stop a long one. The line comes beside those that
/// each act below is said to have on standard error, which stand behind it.
fn said_ahead(
    workspace: &str,
    directory: &Option<String>,
    project: Option<&str>,
    at_path: Option<ProjectAtPath>,
) -> Option<String> {
    let said = said_of_id(workspace, directory, project, at_path);
    if let Some(said) = &said {
        errln!("eidnara-host workspace: {said}");
    }
    said
}

/// Prints one line of a `workspace` command on standard error: what the act `said` of its id, `line`, and the data root
/// that the command used, where one resolves. The refusal of the root itself has named it already, ahead of the cause.
fn workspace_line(said: Option<&str>, line: &str) {
    let root = host_runtime::data_dir_path(None).ok().filter(|root| {
        // `InstanceError` writes the path that it refuses by its components, ahead of the line's first colon. A directory
        // that the caller gave can hold the same text behind one.
        let root: PathBuf = root.components().collect();
        let refused = format!(" {}: ", one_line(&root));
        (line.split_once(&refused)).is_none_or(|(ahead, _)| ahead.contains(':'))
    });
    let named = root.map(|root| format!("; data root: {}", one_line(&root)));
    let said = said.map(|said| format!("{said}; "));
    errln!(
        "eidnara-host workspace: {}{line}{}",
        said.unwrap_or_default(),
        named.unwrap_or_default()
    );
}

/// Erases one memory and prints the daemon's answer to it as one JSON line, where the erase is applied; the status is 0
/// for an answer that says `done` alone. One line on standard error says the next step of any other answer and what an
/// applied erase leaves, or why there is no line on standard output. The command puts no value of the arguments into that line.
fn erase_record(erase: &portable_gateway::RecordErase) -> i32 {
    let mut said = said_ahead(&erase.workspace, &erase.directory, None, None);
    let unwritten = |reason: String| format!("{reason}; nothing was written");
    let done = (|| {
        let (_, connection_file) = admitted_paths().map_err(unwritten)?;
        let runtime = Runtime::for_gateway().map_err(|reason| unwritten(reason.to_owned()))?;
        let config = portable_gateway::GatewayConfig::new(connection_file);
        let opened = |project: &str, at_path: Option<ProjectAtPath>| {
            said = (said.take()).or_else(|| {
                let project = Some(project);
                said_ahead(&erase.workspace, &erase.directory, project, at_path)
            });
        };
        let answer = runtime.inner.block_on(erase.send(&config, opened));
        runtime.inner.shutdown_background();
        let answer = answer?;
        print_line(&answer).map_err(|error| {
            let kind = error.kind();
            format!("the erase was applied, and its line was not printed: {kind}")
        })?;
        Ok(step_behind(&answer))
    })();
    let (status, line) = match done {
        Ok(None) => (0, ERASE_DONE.to_owned()),
        Ok(Some(step)) => (1, format!("{step}; {ERASE_PENDING}")),
        Err(line) => (1, line),
    };
    workspace_line(said.as_deref(), &line);
    status
}

const ERASE_DONE: &str = "the erase is applied; it does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed";
const ERASE_PENDING: &str = "the memory's text is replaced in the store, and a file named by the cause may still hold it; an erase does not reach the stored history and prompt text of a session that was shown the memory, a stored source message that it cites and that its session or another memory still holds, or a page that an earlier build freed";

/// The operator's next step by the `cause` of an answer that is not `done`; `None` where it is.
fn step_behind(answer: &serde_json::Value) -> Option<&'static str> {
    if answer["state"] == "done" {
        return None;
    }
    Some(match answer["cause"].as_str() {
        Some("claim_artifacts" | "write_ahead_log") => {
            "run the same command again in a few seconds"
        }
        Some("records") => "run the same command again to take what is left",
        Some("search_projection") => {
            "rebuild search as the README says, then run the same command again"
        }
        _ => "run the same command again",
    })
}

/// Sends `order`, with the lines and the status of [`erase_record`]: a line on standard output where a delete has begun,
/// or where the workspace has the state that an archive or a restore names, whose status is then 0. The refusal of a
/// directory below a checkout's root names the directory and the root.
fn order_memory(order: &portable_gateway::MemoryOrder) -> i32 {
    let mut said = said_ahead(&order.workspace, &order.directory, None, None);
    let unwritten = |reason: String| format!("{reason}; nothing was written");
    let done = (|| {
        let (_, connection_file) = admitted_paths().map_err(unwritten)?;
        let runtime = Runtime::for_gateway().map_err(|reason| unwritten(reason.to_owned()))?;
        let config = portable_gateway::GatewayConfig::new(connection_file);
        let opened = |project: &str, at_path: Option<ProjectAtPath>| {
            said = (said.take()).or_else(|| {
                let project = Some(project);
                said_ahead(&order.workspace, &order.directory, project, at_path)
            });
        };
        let settled = runtime.inner.block_on(order.send(&config, opened));
        runtime.inner.shutdown_background();
        let (line, done) = settled?;
        let met = match (line.held_any, &order.directory) {
            (true, _) => "",
            (_, None) if said.is_none() => NOTHING_UNDER_ID,
            (_, None) => "",
            (_, Some(_)) => NOTHING_IN_PROJECT,
        };
        let (begun, status, said) = match order.act {
            MemoryAct::Delete if done => ("the delete has begun", 0, DELETE_DONE),
            MemoryAct::Delete => ("the delete has begun", 1, DELETE_PENDING),
            MemoryAct::Archive => ("the workspace is archived", 0, ARCHIVED),
            MemoryAct::Restore if !line.was_archived => ("the workspace is open", 0, WAS_OPEN),
            MemoryAct::Restore => ("the workspace is open again", 0, RESTORED),
        };
        // A delete's line is the answer's member `erase`, whose cause names the next step.
        let step = match &line.settled {
            portable_gateway::Settled::Erase(erase) => step_behind(erase),
            _ => None,
        };
        print_line(&line).map_err(|error| {
            let kind = error.kind();
            format!("{begun}, and its line was not printed: {kind}")
        })?;
        Ok((status, step, format!("{met}{said}")))
    })();
    let (status, line) = match done {
        Ok((status, None, line)) => (status, line),
        Ok((status, Some(step), line)) => (status, format!("{step}; {line}")),
        Err(line) => (1, line),
    };
    workspace_line(said.as_deref(), &line);
    status
}

const ARCHIVED: &str = "the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; `workspace restore` ends it";
const RESTORED: &str =
    "the workspace is open again; the memory that it holds is served as before the archive";
const WAS_OPEN: &str = "the workspace was not archived as the command began, and it is open";
/// What the line of an archive, a restore or a delete says first where it met no memory.
const NOTHING_UNDER_ID: &str = "no memory stood under that id as the command began; it is the id of a workspace that a host keeps, and a project is reached by its folder alone, with --directory; ";
const NOTHING_IN_PROJECT: &str = "no memory stood in that folder's project as the command began; ";
const DELETE_DONE: &str = "the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, the kept copy of a listed project file, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file";
const DELETE_PENDING: &str = "the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach the stored history and prompt text of a session, the project's notes, a stored source message of a session that stands, the kept copy of a listed project file, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file";

/// Prints what a workspace holds as one JSON line, with one line on standard error; the status is 0 where it is
/// printed. A refusal, a daemon that was not reached and a line that could not be printed each have one line on standard
/// error alone and the status 1.
fn show_workspace(show: &portable_gateway::WorkspaceShow) -> i32 {
    let mut said = said_of_id(&show.workspace, &show.directory, None, None);
    let read = (|| {
        let (_, connection_file) = admitted_paths()?;
        let runtime = Runtime::for_gateway()?;
        let config = portable_gateway::GatewayConfig::new(connection_file);
        let opened = |project: &str, at_path: Option<ProjectAtPath>| {
            said = (said.take()).or_else(|| {
                let project = Some(project);
                said_of_id(&show.workspace, &show.directory, project, at_path)
            });
        };
        let shown = runtime.inner.block_on(show.send(&config, opened));
        runtime.inner.shutdown_background();
        let refused = |word: &str| format!("show refused with {word}");
        let shown = shown.map_err(|word| refused(&word))?;
        print_line(&shown).map_err(|_| refused("line_not_printed"))
    })();
    let (status, line) = match read {
        Ok(()) => (0, "read".to_owned()),
        Err(reason) => (1, reason),
    };
    workspace_line(said.as_deref(), &format!("{line}; nothing was written"));
    status
}

/// Writes an archived workspace's memories to the file that `export` names and prints their count as one JSON line, with
/// one line on standard error; the status is 0 where both are done. Every other end that it reaches takes its file back,
/// has one line on standard error and the status 1, and nothing that standard output holds counts then: a print that
/// failed can leave a part of the line there. Where the file cannot be taken back the line says so. A run that is killed
/// can leave its temporary file, the whole file at its place, or both.
fn export_workspace(export: &portable_gateway::WorkspaceExport) -> i32 {
    let mut said = said_ahead(&export.workspace, &export.directory, None, None);
    let unwritten = |reason: String| format!("{reason}; nothing was written");
    let done = (|| {
        let (_, connection_file) = admitted_paths().map_err(unwritten)?;
        let runtime = Runtime::for_gateway().map_err(|reason| unwritten(reason.to_owned()))?;
        let config = portable_gateway::GatewayConfig::new(connection_file);
        let opened = |project: &str, at_path: Option<ProjectAtPath>| {
            said = (said.take()).or_else(|| {
                let project = Some(project);
                said_ahead(&export.workspace, &export.directory, project, at_path)
            });
        };
        let sent = export.send(&config, opened, print_line);
        let written = runtime.inner.block_on(sent);
        runtime.inner.shutdown_background();
        written
    })();
    let (status, line) = match done {
        Ok(()) => (0, EXPORTED.to_owned()),
        Err(line) => (1, line),
    };
    workspace_line(said.as_deref(), &line);
    status
}

const EXPORTED: &str = "the file holds this workspace's memories and nothing of another; keep it as you keep the data root";

/// Stores the memories of the file that `import` names and prints how many stand and how many were left behind as one JSON
/// line, with one or two lines on standard error; the status is 0 where that line is printed. Every other end has one line
/// on standard error, which says what is stored, and the status 1.
fn import_workspace(import: &portable_gateway::WorkspaceImport) -> i32 {
    let mut said = said_ahead(&import.workspace, &import.directory, None, None);
    let unwritten = |reason: String| format!("{reason}; nothing was written");
    let done = (|| -> Result<_, String> {
        let (_, connection_file) = admitted_paths().map_err(unwritten)?;
        let runtime = Runtime::for_gateway().map_err(|reason| unwritten(reason.to_owned()))?;
        let config = portable_gateway::GatewayConfig::new(connection_file);
        let opened = |project: &str, at_path: Option<ProjectAtPath>| {
            said = (said.take()).or_else(|| {
                let project = Some(project);
                said_ahead(&import.workspace, &import.directory, project, at_path)
            });
        };
        let imported = runtime.inner.block_on(import.send(&config, opened));
        runtime.inner.shutdown_background();
        let imported = imported?;
        print_line(&imported).map_err(|error| {
            let kind = error.kind();
            format!("the import is done, and its line was not printed: {kind}")
        })?;
        Ok(imported.left_behind)
    })();
    match done {
        Ok(left_behind) => {
            let under_id = match import.directory {
                None => UNDER_ID,
                Some(_) => "",
            };
            let line = format!("{under_id}{IMPORTED}");
            workspace_line(said.as_deref(), &line);
            if left_behind > 0 {
                workspace_line(None, LEFT_BEHIND);
            }
            0
        }
        Err(line) => {
            workspace_line(said.as_deref(), &line);
            1
        }
    }
}

const IMPORTED: &str = "each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred, or as outdated where it is work that was ended or a statement that a later one replaced or made moot; a search finds it, and it stands in no session's <project-memory> block: state a rule again in a session to have it there";
/// What an import's line says first where no folder names a project.
const UNDER_ID: &str = "the file's memories stand under the id of a workspace that a host keeps, which no session of a folder reads; for a project give its folder with --directory; ";
const LEFT_BEHIND: &str = "left behind are records kept for a person whom no --principal named";

/// Writes the seeding statement and prints the written memory's object id and revision as one JSON line. Every
/// failure exits 1, and stderr says which; without the marker file in the data root's managed directory the mode
/// writes nothing, and stderr also names that file. Behind a refused publication, where the
/// root holds no connection file and reads as stopped, stderr also says that no daemon runs.
fn gateway_seed(statement: &portable_gateway::SeedLine) -> i32 {
    let (managed, connection_file) = match admitted_paths() {
        Ok(paths) => paths,
        Err(reason) => {
            gateway_error(&reason);
            return 1;
        }
    };
    let runtime = match Runtime::for_gateway() {
        Ok(Runtime { inner }) => inner,
        Err(reason) => {
            gateway_error(reason);
            return 1;
        }
    };
    let config = portable_gateway::GatewayConfig::new(connection_file);
    let written = runtime.block_on(statement.seed(&config, &managed));
    runtime.shutdown_background();
    let written = match written {
        Ok(written) => written,
        Err(error) => {
            gateway_error(&format!("seeding {error}"));
            // `managed` and the connection file come from one data root, so here the word speaks of the marker alone.
            if let portable_gateway::SeedError::Rejected(word) = &error
                && word == portable_gateway::NO_MARKER
            {
                let marker = managed.join(portable_gateway::SEEDING_MARKER);
                gateway_error(&format!(
                    "the marker file {} is absent or is not a regular file",
                    marker.display()
                ));
            }
            // The word also stands for a publication that the client refused, beside which a daemon can run, and a daemon
            // that runs can have lost its file or have none yet. A file system that stalls costs the second line alone.
            let publication = config.connection_file().to_path_buf();
            let none_runs = move || {
                #[cfg(feature = "test-support")]
                test_gate("EIDNARA_LOOK_GATE");
                let looked = std::fs::symlink_metadata(&publication).err()?;
                let none = looked.kind() == std::io::ErrorKind::NotFound
                    && probe().ok()?.state == LifecycleState::Stopped;
                none.then(|| one_line(&publication))
            };
            if let portable_gateway::SeedError::Rejected(word) = &error
                && word == portable_gateway::FOREIGN_PUBLICATION
                && let Some(absent) = look_within(host_runtime::CLIENT_HANDSHAKE_TIMEOUT, none_runs)
            {
                gateway_error(&format!("no daemon runs: this data root holds no {absent}"));
            }
            return 1;
        }
    };
    match print_line(&serde_json::json!(written)) {
        Ok(()) => 0,
        Err(error) => {
            let kind = error.kind();
            gateway_error(&format!(
                "the statement was written, and its line was not printed: {kind}"
            ));
            1
        }
    }
}

fn gateway_error(reason: &str) {
    errln!("eidnara-host gateway: {reason}");
}

const USAGE: &str = "\
usage: eidnara-host <command>

  serve
      (the daemon's own process: start runs it with its envelope on standard input; by hand, run start)
  start [--payload-dir <dir>] [--payload-manifest-digest <sha256>]
  stop
  restart [--payload-dir <dir>] [--payload-manifest-digest <sha256>]
      (start and restart: a release build takes --payload-dir only with the digest)
  status
      (the lifecycle observation; also asks a running daemon's host.status once)
  probe [--payload-manifest-digest <sha256>]
      (the lifecycle observation alone; with the digest, a daemon of another payload is named)
  release-info
  input-lock-digest
  build-profile
  install-search-admission <runtime-manifest.json> <campaign-evidence.json>
  search <status|rebuild|disable>
  search recover --authorization <ref>
  search abandon --operator <id> --reason <text>
  workspace erase-record --workspace <id> [--directory <dir> [--project <name>]] --key <key>
      --operator <id> [--principal <name>]
      (erases one memory's text; --directory names an existing project, which is then meant)
      (--principal also reaches the memories kept for that principal, by its name in Bind or the user file)
      (prints a line only where the erase is applied, and exits 0 only where that line says done)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  workspace delete-memory --workspace <id> [--directory <dir> [--project <name>]] --operator <id>
      (erases every memory of one workspace; --directory names an existing project, which is then meant)
      (prints a line only where the delete has begun, and exits 0 only where that line says done)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  workspace show --workspace <id> [--directory <dir> [--project <name>]]
      (prints how many memories one workspace holds and how many of them are kept for one person, who
       archived it and who deleted its memory last, and the file that turns its memory off)
      (writes nothing)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  workspace archive --workspace <id> [--directory <dir> [--project <name>]] --operator <id>
      (takes one workspace's memory out of use and keeps it; its people are served as with memory off,
       but a mark of theirs is refused as well)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  workspace restore --workspace <id> [--directory <dir> [--project <name>]] --operator <id>
      (ends the archive; the workspace is served the memory that it holds)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  workspace export --workspace <id> [--directory <dir> [--project <name>]] --operator <id> --to <file>
      (writes one archived workspace's memories to a file with their keys and revisions)
      (changes nothing in the store)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  workspace import --workspace <id> [--directory <dir> [--project <name>]] --operator <id> --from <file>
      [--principal <old>=<new>]... [--drop-unnamed-authors]
      (stores the memories of an exported file with their revisions, under their keys where the workspace is
       the file's and under keys of its own elsewhere; a memory kept for one person
       only where --principal names the new person)
      (is refused where a line of a memory of the workspace that the workspace does not show has an author
       whom no --principal names; --drop-unnamed-authors stores such a line with no author, and stops at one
       that an earlier import stored under a name; a correction of such a memory whose lineage is not
       eidnara_memory gets no author either way; authors_dropped counts each line that stands with no
       author though the file gives it one)
      (--project, a name that `eidnara projects` prints, refuses another folder; --workspace is then optional)
  gateway [--scan-bound <rows>]
  gateway --tools <bind> [--deadline-ms <ms>] [--scan-bound <rows>]
      (the options in this order)
  gateway --seed <statement-json> [--seed <rest of it>]...
      (the parts joined as given, with nothing between them)
  --version
  --help | -h (also behind gateway)";

/// The options `USAGE` names: the only arguments a refusal repeats, since any other can hold memory text.
const OPTIONS: [&str; 20] = [
    "--payload-dir",
    "--payload-manifest-digest",
    "--scan-bound",
    "--tools",
    "--deadline-ms",
    "--seed",
    "--authorization",
    "--operator",
    "--reason",
    "--workspace",
    "--directory",
    PROJECT,
    "--key",
    "--principal",
    "--drop-unnamed-authors",
    "--to",
    "--from",
    "--version",
    "--help",
    "-h",
];

/// `reason`, with `arg` behind it only where `arg` is one of `OPTIONS`. `reason` is printed as it is, and its
/// `'static` keeps an argument borrowed from the command line out of its place.
fn refusal(reason: &'static str, arg: &str) -> String {
    if OPTIONS.contains(&arg) {
        format!("{reason}: {arg}")
    } else {
        reason.to_owned()
    }
}

/// The deadline of a tool call in milliseconds where the launch states none: the contract's longest.
const TOOL_DEADLINE_MS: u32 = portable_contract::DEADLINE_MS.1;

const GATEWAY_TAKES: &str = "gateway takes --scan-bound <rows>, or --tools <bind> [--deadline-ms <ms>] [--scan-bound <rows>] in this order, or --seed <statement-json> [--seed <rest of it>]..., the parts joined as given, with nothing between them";

/// The scan bound of a serving gateway, from the arguments behind those of its mode. Any others are refused with all
/// that `gateway` takes, so a word that `gateway` does not know is refused here.
fn parse_scan_bound(args: &[&str]) -> Result<usize, String> {
    match args {
        [] => Ok(portable_gateway::DEFAULT_SCAN_BOUND),
        ["--scan-bound", rows] => match rows.parse::<usize>() {
            Ok(rows) if rows > 0 => Ok(rows),
            _ => Err("--scan-bound requires a positive number of rows".to_owned()),
        },
        _ => Err(GATEWAY_TAKES.to_owned()),
    }
}

/// Parses the arguments of `gateway`. A refusal names no argument, since a seeding statement holds memory text and a
/// tool mode's launch the workspace and the principal.
fn parse_gateway(args: &[&str]) -> Result<GatewayMode, String> {
    match args {
        ["--tools", bind, rest @ ..] if !asks_help(bind) => {
            let (deadline_ms, rest) = match rest {
                ["--deadline-ms", ms, rest @ ..] => (ms.parse().ok(), rest),
                _ => (Some(TOOL_DEADLINE_MS), rest),
            };
            let launch = deadline_ms.and_then(|ms| portable_gateway::ToolLaunch::new(*bind, ms));
            let (least, most) = portable_contract::DEADLINE_MS;
            let refused = format!("--deadline-ms requires a number from {least} to {most}");
            Ok(GatewayMode::Serve {
                tools: Some(launch.ok_or(refused)?),
                scan_bound: parse_scan_bound(rest)?,
            })
        }
        ["--seed", ..]
            if args.len().is_multiple_of(2) && args.chunks(2).all(|pair| pair[0] == "--seed") =>
        {
            let statement: String = args.chunks(2).map(|pair| pair[1]).collect();
            portable_gateway::SeedLine::parse(&statement)
                .map(GatewayMode::Seed)
                .map_err(|reason| format!("--seed: {reason}"))
        }
        _ => Ok(GatewayMode::Serve {
            scan_bound: parse_scan_bound(args)?,
            tools: None,
        }),
    }
}

fn parse_args(args: &[std::ffi::OsString]) -> Result<Command, String> {
    let mut iter = args.iter();
    let Some(first) = iter.next() else {
        return Err("missing command".to_owned());
    };
    let Some(first) = first.to_str() else {
        return Err("command is not valid UTF-8".to_owned());
    };
    if matches!(first, "search" | "gateway" | "workspace") {
        // A `<bind>` outside UTF-8 stands as a line feed, which Bind's decoder refuses unread, as it does those bytes.
        let is_bind = |place| first == "gateway" && place == 1 && args[1] == "--tools";
        let rest = iter
            .enumerate()
            .map(|(place, arg)| arg.to_str().or(is_bind(place).then_some("\n")))
            .map(|arg| arg.ok_or("argument is not valid UTF-8".to_owned()))
            .collect::<Result<Vec<_>, _>>()?;
        return match (first, rest.as_slice()) {
            ("search", rest) => parse_search(rest).map(Command::Search),
            ("workspace", rest) => parse_workspace(rest),
            (_, ["--help" | "-h"]) => Ok(Command::Help),
            (_, rest) => parse_gateway(rest).map(Command::Gateway),
        };
    }
    if first == "install-search-admission" {
        let paths: Vec<PathBuf> = iter.map(PathBuf::from).collect();
        let paths = <[PathBuf; 2]>::try_from(paths).ok();
        let [manifest, campaign] = paths
            .filter(|paths| !paths.iter().any(asks_help))
            .ok_or("install-search-admission takes a manifest and a campaign path")?;
        return Ok(Command::InstallSearchAdmission { manifest, campaign });
    }
    // Each command of the match below parses with nothing behind it, so this call fails only on a first word that is
    // no command, ahead of its arguments.
    if args.len() > 1 {
        parse_args(&args[..1])?;
    }
    let mut payload_dir: Option<PathBuf> = None;
    let mut payload_manifest_digest: Option<String> = None;
    let takes_payload = matches!(first, "start" | "restart");
    let takes_digest = takes_payload || first == "probe";
    while let Some(arg) = iter.next() {
        let Some(arg) = arg.to_str() else {
            return Err("argument is not valid UTF-8".to_owned());
        };
        if takes_payload && arg == "--payload-dir" {
            if payload_dir.is_some() {
                return Err("duplicate --payload-dir".to_owned());
            }
            let Some(value) = iter.next() else {
                return Err("--payload-dir requires a value".to_owned());
            };
            if value.is_empty() || value.as_encoded_bytes().starts_with(b"--") || asks_help(value) {
                return Err("--payload-dir requires a nonempty value".to_owned());
            }
            payload_dir = Some(PathBuf::from(value));
        } else if takes_digest && arg == "--payload-manifest-digest" {
            if payload_manifest_digest.is_some() {
                return Err("duplicate --payload-manifest-digest".to_owned());
            }
            let Some(value) = iter.next().and_then(|value| value.to_str()) else {
                return Err("--payload-manifest-digest requires a UTF-8 value".to_owned());
            };
            if value.starts_with("--") {
                return Err("--payload-manifest-digest requires a value".to_owned());
            }
            if value.len() != 64
                || !value
                    .bytes()
                    .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            {
                return Err("--payload-manifest-digest requires lowercase SHA-256".to_owned());
            }
            payload_manifest_digest = Some(value.to_owned());
        } else {
            return Err(refusal("unexpected argument", arg));
        }
    }
    match first {
        "--version" => Ok(Command::Version),
        "--help" | "-h" => Ok(Command::Help),
        "release-info" => Ok(Command::ReleaseInfo),
        "input-lock-digest" => Ok(Command::InputLockDigest),
        "build-profile" => Ok(Command::BuildProfile),
        "status" => Ok(Command::Status),
        "probe" => Ok(Command::Probe {
            payload_manifest_digest,
        }),
        "start" => Ok(Command::Start {
            payload_dir,
            payload_manifest_digest,
        }),
        "stop" => Ok(Command::Stop),
        "restart" => Ok(Command::Restart {
            payload_dir,
            payload_manifest_digest,
        }),
        "serve" => Ok(Command::Serve),
        other => Err(refusal("unknown command", other)),
    }
}

// -------------------------------------------------------------------------
// The process never serializes native error detail.
// This covers results, which carry only closed static reasons and, for `status`, the data root; `instance_failure` and
// `refused` write to standard error.
// -------------------------------------------------------------------------

/// Writes one line to standard error. A standard error that is closed or that nobody reads costs no result, and holds
/// the lifecycle lock of a caller that has it for 100 ms at most.
fn bounded_line(line: impl std::fmt::Display) {
    if let Ok(mut log) = QueuedLog::start() {
        let _ = log.write_all(format!("eidnara-host: {line}\n").as_bytes());
        log.finish(Duration::from_millis(100));
    }
}

/// `path` as text on one line that no terminal acts on: each control character reads `?`, as `ls` prints it.
fn one_line(path: &Path) -> String {
    path.to_string_lossy().replace(char::is_control, "?")
}

/// A result's state and reason.
type Refusal = (&'static str, &'static str);

const INVALID_PAYLOAD: Refusal = ("stopped", "native_payload_invalid");

/// The line that says on standard error why a result has its `reason`, with the path that the cause is about last. A
/// cause holds a mode, an owner's id or closed words, and no byte of a file.
fn cause_line(reason: &str, cause: impl std::fmt::Display, path: &Path) -> String {
    format!("{reason}: {cause}: {}", one_line(path))
}

/// Answers `refusal` with its [`cause_line`] on standard error.
fn refused(refusal: Refusal, cause: impl std::fmt::Display, path: &Path) -> Refusal {
    bounded_line(cause_line(refusal.1, cause, path));
    refusal
}

/// What one look reads at `path`, a link itself included: its type, its owner and its mode.
fn stands_at(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt as _;

    #[cfg(feature = "test-support")]
    test_gate("EIDNARA_LOOK_GATE");
    let entry = std::fs::symlink_metadata(path).ok()?;
    let kind = match entry.file_type() {
        kind if kind.is_dir() => "a directory",
        kind if kind.is_symlink() => "a symbolic link",
        kind if kind.is_file() => "a file",
        _ => "a device, a socket or a pipe",
    };
    let (owner, mode) = (entry.uid(), entry.mode() & 0o7777);
    Some(format!("{kind} of the user id {owner}, mode {mode:04o}"))
}

/// What `look` finds, or nothing where it gets no thread or takes longer than `bound`. Nothing joins its thread, so the
/// end of a runtime does not wait for a file system that stalled it.
fn look_within<T: Send + 'static>(
    bound: Duration,
    look: impl FnOnce() -> Option<T> + Send + 'static,
) -> Option<T> {
    let (found, looked) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new().spawn(move || found.send(look()));
    looked.recv_timeout(bound).ok().flatten()
}

/// Whether the data root itself or a directory on the way to it is refused, and not what lies beneath the root: the rule
/// of owner, mode and link refuses it, or the system denies its open.
fn refuses_data_root(error: &InstanceError) -> bool {
    let refused = match error {
        InstanceError::Insecure { path, .. } => Some(path.as_path()),
        _ => error.closed_directory(),
    };
    refused.is_some_and(|path| {
        host_runtime::data_dir_path(None).is_ok_and(|root| root.starts_with(path))
    })
}

/// The [`cause_line`] of a probe that found `wedged`: the probe's reason, and the file that failed the security check, or
/// the runtime directory where the cause is no such file.
fn wedged_line(observed: &LifecycleProbe) -> String {
    let mut path = host_runtime::runtime_dir_path(None).unwrap_or_default();
    match observed.reason {
        host_runtime::PUBLICATION_INSECURE => path.push(host_runtime::CONNECTION_FILE_NAME),
        host_runtime::RECORD_INSECURE => path.push(host_runtime::LIFECYCLE_RECORD_NAME),
        _ => {}
    }
    cause_line("wedged", observed.reason, &path)
}

/// The words for a namespace that is no longer the one `anchor` saw, with the cause on standard error: the root's
/// refusal where [`refuses_data_root`] now tells one, `wedged` for a drift or for what lies beneath the root, and
/// `internal_error` where a directory does not open for another cause. Its callers have committed nothing; the start
/// phase's two checks are [`left_as_seen`]'s.
fn unverified(anchor: &NamespaceAnchor) -> Option<(&'static str, &'static str)> {
    #[cfg(feature = "test-support")]
    test_gate("EIDNARA_NAMESPACE_CHECK_GATE");
    anchor.verify().err().map(|error| instance_failure(&error))
}

/// Whether the namespace is still the one that `anchor` saw, for the start phase, which answers `wedged` where it is not:
/// a stop or a spawn may be committed there, and the plugin takes the root's refusal as a daemon left as it was found.
/// The cause goes to standard error.
fn left_as_seen(anchor: &NamespaceAnchor) -> bool {
    let error = anchor.verify().err();
    if let Some(error) = &error {
        bounded_line(format_args!("wedged: {error}"));
    }
    error.is_none()
}

/// The command's refusal of a data root that [`refuses_data_root`] tells, from a look ahead of the wait for the launcher's
/// envelope. It is the command's whole answer: a root made safe behind this look starts no daemon without the envelope.
fn refused_root(command: &'static str) -> Option<DaemonResult> {
    let refused = host_runtime::check_data_root(None).err();
    let (state, reason) = instance_failure(&refused.filter(refuses_data_root)?);
    Some(DaemonResult::new(command, false, state, reason))
}

fn instance_failure(error: &InstanceError) -> (&'static str, &'static str) {
    if refuses_data_root(error) {
        let refusal = ("unavailable", "data_dir_insecure");
        if let Some(directory) = error.closed_directory() {
            let cause = "permission denied on this directory or on its parent";
            return refused(refusal, cause, directory);
        }
        // The error's own text gives each walk's name for the directory and four possible causes. One walk keeps the
        // root's spelling and another does not, so the line takes the path's components.
        if let InstanceError::Insecure { path, .. } = error {
            let path: PathBuf = path.components().collect();
            let at = path.clone();
            let read = look_within(host_runtime::CLIENT_HANDSHAKE_TIMEOUT, move || {
                stands_at(&at)
            })
            .unwrap_or("a second look could not read it".to_owned());
            return refused(refusal, read, &path);
        }
    }
    bounded_line(error);
    match error {
        InstanceError::NoDataDir => ("unavailable", "no_data_dir"),
        InstanceError::DataHomeNotAbsolute(_) => ("unavailable", "no_data_dir"),
        InstanceError::DataRootClimbs { .. } => ("unavailable", "data_dir_insecure"),
        InstanceError::DataDirTooLong(_) => ("unavailable", "data_dir_too_long"),
        InstanceError::UnsupportedPlatform => ("stopped", "unsupported_platform"),
        InstanceError::AlreadyRunning => ("stopped", "lifecycle_busy"),
        InstanceError::Insecure { .. } | InstanceError::NamespaceDrift { .. } => {
            ("wedged", "wedged")
        }
        InstanceError::Io { .. } | InstanceError::InvalidPayloadDigest | InstanceError::Random => {
            ("wedged", "internal_error")
        }
    }
}

/// The directory of the staged payloads, for a cause's line.
fn staged_payloads() -> PathBuf {
    host_runtime::lifecycle_dir_path(None).unwrap_or_default()
}

/// The words for a failed step of the generation store. An invalid payload's bounded detail, which names no file, goes
/// to standard error.
fn generation_failure(error: &GenerationError) -> (&'static str, &'static str) {
    match error {
        GenerationError::InsufficientStorage => ("stopped", "insufficient_storage"),
        GenerationError::NativePayloadInvalid { detail } => {
            refused(INVALID_PAYLOAD, detail, &staged_payloads())
        }
        GenerationError::UnsupportedStateSchema => ("stopped", "unsupported_state_schema"),
        GenerationError::Instance(inner) => instance_failure(inner),
    }
}

/// Observes on-disk lifecycle state after a pre-commit rejection.
fn unchanged_state() -> &'static str {
    match probe() {
        Ok(observed) => probe_state(observed.state),
        Err(error) => instance_failure(&error).0,
    }
}

fn probe_state(state: LifecycleState) -> &'static str {
    match state {
        LifecycleState::Stopped => "stopped",
        LifecycleState::Starting => "starting",
        LifecycleState::Running => "running",
        LifecycleState::Stopping => "stopping",
        LifecycleState::Wedged => "wedged",
    }
}

// Lifecycle observation helpers.

fn probe() -> Result<LifecycleProbe, InstanceError> {
    host_runtime::probe_lifecycle(None, &ProbeFreshness::default())
}

/// The id of the daemon whose record `observed` holds.
fn recorded_daemon(observed: &LifecycleProbe) -> Option<u128> {
    let record = observed.record.as_ref()?;
    u128::from_str_radix(&record.daemon_id, 16).ok()
}

/// Whether `observed` is of a running daemon, and of the one with the id `daemon`.
fn runs_as(observed: &LifecycleProbe, daemon: u128) -> bool {
    observed.state == LifecycleState::Running && recorded_daemon(observed) == Some(daemon)
}

/// Removes the selection of a root whose daemon is stopped. A daemon that was run directly takes no lock of a `stop`, so
/// it can have the root and have written its own selection by now; that one stays.
fn clear_stopped_selection() {
    if !probe().is_ok_and(|fresh| fresh.state != LifecycleState::Stopped) {
        let _ = serve::clear_active_selection();
    }
}

/// The probe once no transition is under way, or the one at `deadline`, for a command under the lifecycle lock. A
/// `wedged` writes its line here.
fn settle_probe(deadline: Instant) -> Result<LifecycleProbe, InstanceError> {
    loop {
        let observed = probe()?;
        match observed.state {
            LifecycleState::Starting | LifecycleState::Stopping if Instant::now() < deadline => {
                std::thread::sleep(REPROBE_INTERVAL);
            }
            LifecycleState::Wedged => {
                bounded_line(wedged_line(&observed));
                return Ok(observed);
            }
            _ => return Ok(observed),
        }
    }
}

fn publication_path() -> Result<PathBuf, InstanceError> {
    Ok(host_runtime::runtime_dir_path(None)?.join(host_runtime::CONNECTION_FILE_NAME))
}

fn daemon_log_path() -> Result<PathBuf, InstanceError> {
    Ok(host_runtime::coordination_dir_path(None)?.join("eidnara.log"))
}

/// `Runtime::shutdown` outcomes; `stop_phase` matches these to decide whether a commit probe is required.
const SHUTDOWN_AUTHENTICATION_FAILED: &str = "authentication_failed";
/// The connect got no answer inside its bound, so no request was sent.
const SHUTDOWN_UNANSWERED: &str = "shutdown_unanswered";
const SHUTDOWN_OUTCOME_UNKNOWN: &str = "shutdown_outcome_unknown";
const SHUTDOWN_FAILED: &str = "shutdown_failed";

/// Why a connect to a published daemon gave no client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unconnected {
    /// No answer came inside the bound, the client's single handshake deadline or the caller's own.
    Unanswered,
    /// The daemon authenticated the connect and has no connection left.
    Full,
    /// Every other failure, a wrong proof among them.
    Failed,
}

/// `connect_by` authenticates the daemon named by the publication at `path` before `deadline`. When `daemon` is `Some(id)`, the published daemon ID must match `id` before dialing.
async fn connect_by(
    path: &Path,
    deadline: Instant,
    daemon: Option<u128>,
) -> Result<Client, Unconnected> {
    let deadline = tokio::time::Instant::from_std(deadline);
    let named = |info: &ConnectionInfo| {
        daemon.is_none_or(|daemon| u128::from_be_bytes(info.daemon_id) == daemon)
    };
    match tokio::time::timeout_at(deadline, Client::connect_accepting(path, named)).await {
        Ok(Ok(client)) => Ok(client),
        Ok(Err(error)) if error.code() == "handshake_timeout" => Err(Unconnected::Unanswered),
        Ok(Err(error)) if error.is_daemon_full() => Err(Unconnected::Full),
        Ok(Err(_)) => Err(Unconnected::Failed),
        Err(_) => Err(Unconnected::Unanswered),
    }
}

/// A test's gate: where the environment variable `name` names a FIFO, the caller reads it to its end before it goes on.
#[cfg(feature = "test-support")]
fn test_gate(name: &str) {
    if let Some(gate) = std::env::var_os(name) {
        let _ = std::fs::read(gate);
    }
}

struct Runtime {
    inner: tokio::runtime::Runtime,
}

impl Runtime {
    fn new() -> Result<Self, &'static str> {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map(|inner| Runtime { inner })
            .map_err(|_| "tokio runtime construction failed")
    }

    /// The runtime of the `gateway` subcommand's two modes, of the acts of `workspace` and of `status`'s query:
    /// [`Runtime::new`]'s, with a panic of its builder read as a failed build. The other commands' [`Runtime::new`] panic ends the process.
    fn for_gateway() -> Result<Self, &'static str> {
        Self::built(|| {
            Self::new()
                .map(|runtime| runtime.inner)
                .map_err(std::io::Error::other)
        })
    }

    /// The runtime `build` makes. The runtime library panics inside its builder where the operating system gives it
    /// no thread or too few descriptors, so a panic of `build` reads as a build that failed. `build` owns what it
    /// captures, and nothing of a build that panicked is used.
    fn built(
        build: impl FnOnce() -> std::io::Result<tokio::runtime::Runtime> + std::panic::UnwindSafe,
    ) -> Result<Self, &'static str> {
        match std::panic::catch_unwind(build) {
            Ok(Ok(inner)) => Ok(Runtime { inner }),
            Ok(Err(_)) | Err(_) => Err("tokio runtime construction failed"),
        }
    }

    /// Authenticates against `publication` before `deadline` and answers the daemon's version and id, with [`connect_by`]'s
    /// error and [`Unconnected::Failed`] for a spent budget.
    fn authenticate(
        &self,
        publication: &Path,
        deadline: Instant,
        daemon: Option<u128>,
    ) -> Result<(String, u128), Unconnected> {
        if deadline <= Instant::now() {
            return Err(Unconnected::Failed);
        }
        let path = publication.to_path_buf();
        self.inner.block_on(async move {
            // `client.close()` uses `CLOSE_GRACE`, runs after the answer is saved and cannot change it.
            let client = connect_by(&path, deadline, daemon).await?;
            let answered = (
                client.daemon_ver().to_owned(),
                u128::from_be_bytes(client.daemon_id()),
            );
            let _ = tokio::time::timeout(CLOSE_GRACE, client.close()).await;
            Ok(answered)
        })
    }

    /// `host.shutdown` requires authentication; `Ok` means the full acknowledgement frame was received.
    ///
    /// `Err(SHUTDOWN_OUTCOME_UNKNOWN)` reports an unknown shutdown outcome, not a definite failure.
    fn shutdown(&self, publication: &Path, deadline: Instant) -> Result<(), &'static str> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(SHUTDOWN_FAILED);
        }
        let path = publication.to_path_buf();
        // A test's gates ahead of the connect and, below, between the connect and the call.
        #[cfg(feature = "test-support")]
        test_gate("EIDNARA_SHUTDOWN_CONNECT_GATE");
        self.inner.block_on(async move {
            // The connect and the call each run under the caller's deadline, in addition to the client's timeouts, so a stalled peer cannot let an attempt exceed the caller's reserved budget.
            // A connect that got no answer sent no request; a timeout of the call reports an unknown outcome because the request may already have been written.
            let client = connect_by(&path, deadline, None)
                .await
                .map_err(|why| match why {
                    Unconnected::Unanswered => SHUTDOWN_UNANSWERED,
                    Unconnected::Full => CONNECTIONS_FULL,
                    Unconnected::Failed => SHUTDOWN_AUTHENTICATION_FAILED,
                })?;
            #[cfg(feature = "test-support")]
            test_gate("EIDNARA_SHUTDOWN_CALL_GATE");
            let remaining = deadline.saturating_duration_since(Instant::now());
            match tokio::time::timeout(remaining, async {
                let result = client.host_shutdown().await;
                let _ = client.close().await;
                result.map_err(|error| match error.outcome() {
                    SendOutcome::OutcomeUnknown => SHUTDOWN_OUTCOME_UNKNOWN,
                    _ => SHUTDOWN_FAILED,
                })
            })
            .await
            {
                Ok(result) => result,
                Err(_) => Err(SHUTDOWN_OUTCOME_UNKNOWN),
            }
        })
    }

    /// Asks `host.status` once, authenticated as [`Self::shutdown`] is; `None` where no usable reply came before `deadline`,
    /// or discovery read another daemon's id than `daemon`, the probe's. After the call the client closes within
    /// [`CLOSE_GRACE`], outside `deadline`. The query writes nothing.
    fn host_status(
        &self,
        publication: &Path,
        daemon: u128,
        deadline: Instant,
    ) -> Option<host_runtime::HostStatusSnapshot> {
        let path = publication.to_path_buf();
        self.inner.block_on(async move {
            let deadline = tokio::time::Instant::from_std(deadline);
            let judged = |info: &ConnectionInfo| u128::from_be_bytes(info.daemon_id) == daemon;
            let client =
                tokio::time::timeout_at(deadline, Client::connect_accepting(&path, judged))
                    .await
                    .ok()?
                    .ok()?;
            let status = tokio::time::timeout_at(deadline, client.host_status()).await;
            let _ = tokio::time::timeout(CLOSE_GRACE, client.close()).await;
            status.ok()?.ok()
        })
    }
}

/// What a running daemon's publication names of its build. The daemon wrote both and no handshake proves them; `start` and
/// `restart` take the version of the handshake in the place of the published one.
struct DaemonBuild {
    version: String,
    wire: Option<String>,
}

impl DaemonBuild {
    fn published(observed: &LifecycleProbe) -> Option<Self> {
        let publication = observed.publication.as_ref()?;
        Some(Self {
            version: publication.daemon_ver.clone(),
            wire: publication.wire_digest.clone(),
        })
    }

    /// Whether the daemon speaks this build's wire and its version is in the contract's range.
    fn compatible(&self) -> bool {
        host_runtime::is_own_wire(self.wire.as_deref()) && daemon_version_compatible(&self.version)
    }

    fn foreign(observed: &LifecycleProbe) -> Option<Self> {
        if observed.state != LifecycleState::Running {
            return None;
        }
        Self::published(observed).filter(|build| !host_runtime::is_own_wire(build.wire.as_deref()))
    }

    fn refused(self, command: &'static str) -> DaemonResult {
        let mut result = DaemonResult::new(command, false, "running", "incompatible_daemon");
        result.versions.set_daemon(Some(self));
        result
    }
}

/// Applies the strict semantic-version shape and half-open range the harness lifecycle client mirrors in `evaluateDaemonCompatibility`.
fn daemon_version_compatible(daemon_ver: &str) -> bool {
    fn triple(version: &str) -> Option<[u64; 3]> {
        fn component(part: &str) -> Option<u64> {
            if part.is_empty()
                || !part.bytes().all(|byte| byte.is_ascii_digit())
                || (part.len() > 1 && part.starts_with('0'))
            {
                return None;
            }
            part.parse().ok()
        }
        let mut parts = version.split('.');
        let major = component(parts.next()?)?;
        let minor = component(parts.next()?)?;
        let patch = component(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        Some([major, minor, patch])
    }
    let Some(version) = daemon_ver.strip_prefix("eidnara-host/").and_then(triple) else {
        return false;
    };
    let contract: serde_json::Value = serde_json::from_str(release_contract::RELEASE_CONTRACT_JSON)
        .expect("embedded release contract parses");
    let range = &contract["versions"]["supported_daemon_range"];
    let bound = |key: &str| {
        range[key]
            .as_str()
            .and_then(triple)
            .expect("contract daemon range bounds parse")
    };
    version >= bound("min_inclusive") && version < bound("max_exclusive")
}

// -------------------------------------------------------------------------
// probe
// -------------------------------------------------------------------------

/// Observes the daemon without creating an instance or opening a connection.
///
/// `running` with a contract-conforming publication that names this build's wire word and a version inside `supported_daemon_range` is `healthy` with `ok:true`.
/// Any other running incarnation is `incompatible_daemon`.
/// With `payload_manifest_digest`, a daemon that is otherwise healthy has the reason for which a start of that payload would refuse it: `native_payload_invalid` where it runs another one, and where its own staged payload is gone or damaged.
/// Proof stays null and the result carries no readiness object. `versions.daemon` is unauthenticated publication diagnostics.
fn cmd_probe(payload_manifest_digest: Option<&str>) -> DaemonResult {
    probed(payload_manifest_digest).0
}

/// [`cmd_probe`]'s result, and the id of the daemon whose publication it judged. A start refuses a managed directory that
/// [`NamespaceAnchor::capture`] does not take, so where no daemon runs the look answers what a start would.
fn probed(payload_manifest_digest: Option<&str>) -> (DaemonResult, Option<String>) {
    let command = "status";
    let looked = probe().and_then(|observed| {
        if observed.state == LifecycleState::Stopped {
            NamespaceAnchor::capture(None)?;
        }
        Ok(observed)
    });
    let observed = match looked {
        Ok(observed) => observed,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return (DaemonResult::new(command, false, state, reason), None);
        }
    };
    if observed.state == LifecycleState::Wedged {
        bounded_line(wedged_line(&observed));
    }
    // A start leaves no trace of a daemon while it copies the files, and on a slow disk that takes minutes.
    if observed.state == LifecycleState::Stopped && a_start_copies() {
        return (
            DaemonResult::new(command, false, "starting", "starting"),
            None,
        );
    }
    let (ok, reason) = probe_verdict(&observed);
    let refusal = payload_manifest_digest
        .filter(|_| ok)
        .and_then(|expected| running_generation_matches(&observed, expected).err());
    let (ok, reason) = refusal.map_or((ok, reason), |refusal| (false, refusal));
    let mut result = DaemonResult::new(command, ok, probe_state(observed.state), reason);
    if refusal.is_some() {
        result.checks.push(failed_generation(reason));
    }
    result
        .versions
        .set_daemon(DaemonBuild::published(&observed));
    if observed.state != LifecycleState::Running {
        result.versions.wire = None;
    }
    (result, observed.publication.map(|judged| judged.daemon_id))
}

/// Whether a start copies the daemon's files at this moment.
fn a_start_copies() -> bool {
    GenerationStore::open_probe(None)
        .is_ok_and(|store| store.is_some_and(|store| store.holds_live_staging()))
}

fn probe_verdict(observed: &LifecycleProbe) -> (bool, &'static str) {
    match observed.state {
        LifecycleState::Running => match DaemonBuild::published(observed) {
            Some(build) if !build.compatible() => (false, "incompatible_daemon"),
            _ => (true, "healthy"),
        },
        LifecycleState::Stopped => (false, "not_running"),
        LifecycleState::Starting => (false, "starting"),
        LifecycleState::Stopping => (false, "stopping"),
        LifecycleState::Wedged => (false, "wedged"),
    }
}

// -------------------------------------------------------------------------
// status
// -------------------------------------------------------------------------

/// The latched artifact store's reason, failing: the store refuses each new ingest until a restart.
const KERNEL_INGESTION_FAIL_CLOSED: &str = "kernel_ingestion_fail_closed";
/// The reason of a kernel store that refused a commit for storage since one landed; not failing: it recovers by itself.
const KERNEL_COMMIT_REFUSED: &str = "kernel_commit_refused_for_storage";
/// The reason of a `host.status` query that got no usable reply inside [`STATUS_QUERY_BOUND`]; not failing.
const HOST_STATUS_UNOBSERVED: &str = "host_status_unobserved";

/// `probe`'s verdict, and where it finds a compatible running daemon, one `host.status` query of it inside
/// [`STATUS_QUERY_BOUND`]. Each of the reply's [`readiness_findings`] adds its check, and the first that fails gives the
/// result its reason and remedy; a warning leaves the verdict. A query with no usable reply adds a warning of its own,
/// and one that could not be set up (no publication path, no runtime) reads as one with no usable
/// reply. The query's runtime is shut down without joining its blocking work, so a discovery read that a stalled
/// filesystem holds past the bound does not hold the result: the process exits behind its one line. The query dials only
/// the daemon whose publication the probe judged: where discovery reads a successor's, the query has no usable reply and
/// the verdict stays the probe's.
/// A reply with a mismatched or absent `wire_digest` fails the result with `incompatible_daemon`.
fn cmd_status() -> DaemonResult {
    let (mut result, id) = probed(None);
    if !result.ok || result.state != "running" {
        return result;
    }
    // A test's gate between the probe and the query.
    #[cfg(feature = "test-support")]
    test_gate("EIDNARA_STATUS_QUERY_GATE");
    let observed = publication_path().ok().and_then(|publication| {
        let id = u128::from_str_radix(&id?, 16).ok()?;
        let runtime = Runtime::for_gateway().ok()?;
        let status = runtime.host_status(&publication, id, Instant::now() + STATUS_QUERY_BOUND);
        runtime.inner.shutdown_background();
        status
    });
    if let Some(status) = &observed
        && !host_runtime::is_own_wire(status.wire_digest.as_deref())
    {
        let build = DaemonBuild {
            version: result.versions.daemon.unwrap_or_default(),
            wire: status.wire_digest.clone(),
        };
        return build.refused(result.command);
    }
    let observed = observed.map(|status| {
        let context = &status.metrics["components"]["context"];
        context["metrics"].clone()
    });
    let findings = match observed {
        Some(context) => readiness_findings(&context),
        None => vec![("readiness.transport", "warn", HOST_STATUS_UNOBSERVED)],
    };
    for (id, status, reason) in findings {
        if status == "fail" && result.ok {
            result.ok = false;
            result.reason = reason;
            result.remediation = remediation_for(reason);
        }
        result.checks.push(Check {
            id,
            status,
            reason,
            remediation: remediation_for(reason),
        });
    }
    result
}

/// What a `host.status` reply's context metrics say of the two stores, as each check's id, status and reason, in the
/// order of the release contract's failing reasons: at most one entry for the first store, then one for the Kernel
/// store. A `storage_state` that is absent or none of the wire's three adds no storage check and lets `store_unsupported`
/// pass; the latch and a refused commit are read whatever the state. `store_unavailable` fails nothing, since it also
/// names a sample that failed or went stale, which passes by itself; a Kernel open that failed for good on an I/O
/// error reads the same.
///
/// The plugins' policy (`managed-policy.ts` and `policy.ts` of `packages/opencode-plugin/src/shared/host-lifecycle`)
/// judges the same reply more strictly under the same check ids: among other cases, an opening store, a reply with no
/// `storage_state` and each unavailable Kernel store fail there. Issue #1674 rules the cases of this command, so the two
/// differ on purpose.
fn readiness_findings(
    context: &serde_json::Value,
) -> Vec<(&'static str, &'static str, &'static str)> {
    let (storage, kernel) = (&context["storage_state"], &context["kernel"]);
    let mut findings = Vec::new();
    if storage == "unavailable" {
        findings.push(("readiness.storage", "fail", "storage_unavailable"));
    } else if storage == "starting" {
        findings.push(("readiness.storage", "warn", "storage_starting"));
    }
    if storage == "ready" && kernel["unavailable_reason"] == "store_unsupported" {
        findings.push(("readiness.kernel", "fail", "kernel_unavailable"));
    } else if kernel["artifact_ingestion_fail_closed"] == true {
        findings.push(("readiness.kernel", "fail", KERNEL_INGESTION_FAIL_CLOSED));
    } else if kernel["commit_refused_for_storage"] == true {
        findings.push(("readiness.kernel", "warn", KERNEL_COMMIT_REFUSED));
    }
    findings
}

// -------------------------------------------------------------------------
// start
// -------------------------------------------------------------------------

/// Result of resolving, spawning, publishing, and authenticating a successor.
struct StartOutcome {
    ok: bool,
    start_committed: bool,
    state: &'static str,
    reason: &'static str,
    daemon: Option<DaemonBuild>,
    // A pass covers this launch's required checks, including shape rather than content for two assets on a stamp hit.
    generation_check: Option<(&'static str, &'static str)>,
}

/// Generation input that is either unresolved or validated before a committed stop.
enum SuccessorGeneration<'a> {
    Resolve {
        payload_dir: Option<&'a Path>,
        payload_manifest_digest: Option<&'a str>,
        transaction: &'a LifecycleTransactionLock,
    },
    Preflighted(ResolvedGeneration),
}

/// Ends the daemon that this command has spawned, where it is not to stand. A child still initializing could publish after the result is emitted, so it is ended first and the state is the one observed afterward.
fn no_daemon_in_time(child: spawn::SpawnedChild) -> StartOutcome {
    child.terminate(phase_cap(STOP_TEARDOWN));
    // A child that exits before publishing leaves a coherent `stopped` observation.
    // Reporting a pre-publication child exit as `wedged` would falsely claim fence incoherence.
    let state = match probe().map(|observed| observed.state) {
        Ok(LifecycleState::Starting) => "starting",
        Ok(LifecycleState::Stopped) => "stopped",
        _ => "wedged",
    };
    // The daemon and this command each write down the harness that it was started with, and a stop takes that away.
    if state == "stopped" {
        let _ = serve::clear_active_selection();
    }
    StartOutcome {
        ok: false,
        start_committed: false,
        state,
        reason: "startup_timeout",
        daemon: None,
        generation_check: Some(("pass", "healthy")),
    }
}

/// The reason of a start whose daemon did not come to run. An `exec` refused with `EACCES` or `EPERM` is read as one of a
/// data root on a file system that lets no program run. A call ahead of it has nothing to do with the data root.
fn spawn_failure(error: &spawn::SpawnError) -> &'static str {
    match &error.child_error {
        Some(child) if error.at_exec && child.kind() == std::io::ErrorKind::PermissionDenied => {
            "unsupported_filesystem"
        }
        _ => "internal_error",
    }
}

fn start_phase(
    runtime: &Runtime,
    generation: SuccessorGeneration<'_>,
    anchor: &NamespaceAnchor,
    outer: Instant,
    launcher_envelope: serve::PreparedLauncherEnvelope,
    stop_committed: bool,
) -> StartOutcome {
    // Resolution failure means no generation passed validation.
    let unresolved = |state: &'static str, reason: &'static str| StartOutcome {
        ok: false,
        start_committed: false,
        state,
        reason,
        daemon: None,
        generation_check: Some(("fail", reason)),
    };
    let resolved_but_failed = |state: &'static str, reason: &'static str| StartOutcome {
        ok: false,
        start_committed: false,
        state,
        reason,
        daemon: None,
        generation_check: Some(("pass", "healthy")),
    };

    let ResolvedGeneration {
        digest,
        launcher: generation_launcher,
        reused_check,
    } = match generation {
        SuccessorGeneration::Preflighted(resolved) => resolved,
        SuccessorGeneration::Resolve {
            payload_dir,
            payload_manifest_digest,
            transaction,
        } => match resolve_generation(
            payload_dir,
            payload_manifest_digest,
            None,
            transaction,
            true,
        ) {
            Ok(resolved) => resolved,
            Err((state, reason)) => return unresolved(state, reason),
        },
    };

    // A test's gate between the generation's resolution and the look at the namespace.
    #[cfg(feature = "test-support")]
    test_gate("EIDNARA_START_RESOLVED_GATE");
    if !left_as_seen(anchor) {
        return resolved_but_failed("wedged", "wedged");
    }

    // Generation resolution can outlast `outer` on slow storage.
    // Spawning after `outer` expires would return `startup_timeout` while allowing a daemon to start later.
    // Refusing the spawn prevents a daemon from starting after `startup_timeout` is returned.
    // The plugin's minute began ahead of `outer`, so its answer can be out already.
    //
    // After a committed stop, spawning is the only path that restores service.
    // After a committed stop, `outer` may expire without preventing the successor spawn.
    // After a committed stop, the aggregate may overrun `outer` to restore service.
    if !stop_committed && (Instant::now() >= outer || spawn::was_answered_for()) {
        return resolved_but_failed("stopped", "startup_timeout");
    }

    let mut envelope = launcher_envelope.to_startup(digest);
    envelope.fit_network();
    let envelope_bytes = match serde_json::to_vec(&envelope) {
        Ok(bytes) => bytes,
        // Unix data-root paths can contain non-UTF-8 bytes that JSON cannot represent.
        Err(error) => {
            let root = &envelope.data_dir;
            errln!("eidnara-host: {root:?}: {error}");
            return resolved_but_failed("stopped", "internal_error");
        }
    };
    let log_path = match daemon_log_path() {
        Ok(path) => path,
        Err(_) => return resolved_but_failed("stopped", "internal_error"),
    };
    let child = match spawn::spawn_detached(
        &log_path,
        &envelope_bytes,
        generation_launcher,
        reused_check,
    ) {
        Ok(child) => child,
        Err(error) => {
            // The result reason vocabulary is closed, so the cause goes to stderr.
            match &error.child_error {
                Some(child) => errln!("eidnara-host: {} ({child})", error.message),
                None => errln!("eidnara-host: {}", error.message),
            }
            return resolved_but_failed("stopped", spawn_failure(&error));
        }
    };

    #[cfg(feature = "test-support")]
    test_gate("EIDNARA_START_CONNECT_GATE");
    // The loop waits for publication and authentication evidence, not the child PID.
    let deadline = publication_deadline(outer, phase_cap(SPAWN_PUBLICATION_AUTH), stop_committed);
    let publication = match publication_path() {
        Ok(path) => path,
        Err(_) => return resolved_but_failed("stopped", "internal_error"),
    };
    loop {
        // `runtime.authenticate` can authenticate a stale publication for another endpoint, so authentication alone cannot identify this root's daemon.
        // `probe()` returning `LifecycleState::Running` proves that a lock-held incarnation exists at this root.
        // The daemon publishes only after taking its fences.
        // A daemon whose connections others took ahead of this command has proved itself as well: it says so behind a proof that holds, for the version that its publication names.
        let dialed = probe()
            .ok()
            .filter(|observed| observed.state == LifecycleState::Running)
            .and_then(|observed| recorded_daemon(&observed));
        let proven = dialed.and_then(|daemon| {
            match runtime.authenticate(&publication, deadline, Some(daemon)) {
                Ok((daemon_ver, _)) => Some((daemon, Some(daemon_ver))),
                Err(Unconnected::Full) => Some((daemon, None)),
                Err(_) => None,
            }
        });
        if let Some((dialed, named)) = proven
            && let Ok(observed) = probe()
            && runs_as(&observed, dialed)
            && let Some(published) = DaemonBuild::published(&observed)
        {
            let daemon = DaemonBuild {
                version: named.unwrap_or(published.version),
                wire: published.wire,
            };
            // A predecessor launcher's orphaned child can win the instance lock, with any generation or harness envelope; `started` is claimed only for the incarnation this command spawned, identified by its unreaped child's PID in the lifecycle record.
            let own_incarnation = observed
                .record
                .as_ref()
                .is_some_and(|record| record.pid == child.pid());
            if !own_incarnation {
                child.terminate(phase_cap(STOP_TEARDOWN));
                let is_own_wire = host_runtime::is_own_wire(daemon.wire.as_deref());
                return StartOutcome {
                    ok: false,
                    start_committed: false,
                    state: "running",
                    reason: if is_own_wire {
                        "lifecycle_busy"
                    } else {
                        "incompatible_daemon"
                    },
                    daemon: Some(daemon),
                    generation_check: Some(("pass", "healthy")),
                };
            }
            if !daemon.compatible() {
                // The incarnation is this command's child, so it is terminated directly; leaving it running would block a corrected start behind a daemon this command reported as a failure.
                child.terminate(phase_cap(STOP_TEARDOWN));
                return StartOutcome {
                    ok: false,
                    start_committed: true,
                    state: "stopped",
                    reason: "incompatible_daemon",
                    daemon: Some(daemon),
                    generation_check: Some(("pass", "healthy")),
                };
            }
            // The named publication path must still resolve to the namespace observed before the spawn; a replaced managed subtree would make `started` name a daemon clients cannot reach, so the daemon is stopped and the drift reported.
            if !left_as_seen(anchor) {
                // The publication path now resolves into a replacement tree, so a path-based shutdown could reach a different daemon; the owned child is terminated through its PID instead.
                child.terminate(phase_cap(STOP_TEARDOWN));
                return StartOutcome {
                    ok: false,
                    start_committed: true,
                    state: "wedged",
                    reason: "wedged",
                    daemon: Some(daemon),
                    generation_check: Some(("pass", "healthy")),
                };
            }
            let started = recorded_daemon(&observed);
            if launcher_envelope
                .commit_selection(&publication, started)
                .is_err()
            {
                // Publication may legitimately complete after `outer` once a stop is committed, so this teardown gets its own bounded window instead of an already-expired one.
                let cleanup_outer = outer.max(Instant::now() + phase_cap(STOP_TEARDOWN));
                let mut stopped = stop_phase(runtime, cleanup_outer).1;
                // Asked behind the stop, for a word that came while it waited. This daemon answers no stop, so it is ended as the command's own child.
                if stopped.is_err() && spawn::was_answered_for() {
                    return no_daemon_in_time(child);
                }
                if let Err((_, CONNECTIONS_FULL)) = stopped {
                    // No request reaches a daemon without a free connection, and this one is the command's own child.
                    child.terminate(phase_cap(STOP_TEARDOWN));
                    stopped = Ok(());
                }
                return match stopped {
                    Ok(()) => StartOutcome {
                        ok: false,
                        start_committed: true,
                        state: "stopped",
                        reason: "internal_error",
                        daemon: Some(daemon),
                        generation_check: Some(("pass", "healthy")),
                    },
                    Err((state, reason)) => StartOutcome {
                        ok: false,
                        start_committed: true,
                        state,
                        reason,
                        daemon: Some(daemon),
                        generation_check: Some(("pass", "healthy")),
                    },
                };
            }
            #[cfg(feature = "test-support")]
            test_gate("EIDNARA_START_SELECTED_GATE");
            // Asked last of all, so that it does not matter when the child was forked, what it has proved and how long the selection took to be written. A daemon that serves while the disk holds that write is ended behind it. What is left is to print the answer, and the caller still listens for that.
            if spawn::was_answered_for() {
                return no_daemon_in_time(child);
            }
            return StartOutcome {
                ok: true,
                start_committed: true,
                state: "running",
                reason: "started",
                daemon: Some(daemon),
                generation_check: Some(("pass", "healthy")),
            };
        }
        // A child that has ended at a root that reads stopped will publish nothing, so the wait leaves by the deadline's way out at once. Another launcher's child may still hold the root, so any other observation waits on.
        let ended = || {
            child.has_exited()
                && probe().is_ok_and(|observed| observed.state == LifecycleState::Stopped)
        };
        if Instant::now() >= deadline || spawn::was_answered_for() || ended() {
            return no_daemon_in_time(child);
        }
        std::thread::sleep(REPROBE_INTERVAL);
    }
}

/// `build_target` returns the target in the release contract's platform spelling.
///
/// Staging writes and selection compares `platforms.supported[].target`; sharing this definition prevents spelling drift.
const fn build_target() -> Option<&'static str> {
    if cfg!(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "gnu"
    )) {
        Some("linux-x64-gnu")
    } else {
        None
    }
}

/// `PlatformFloor` stores the runtime floor declared by one `platforms.supported` contract row.
struct PlatformFloor {
    kernel_min: String,
    glibc_min: String,
    procfs_self_fd_exec: bool,
}

fn platform_floor(target: &str) -> PlatformFloor {
    let contract: serde_json::Value = serde_json::from_str(release_contract::RELEASE_CONTRACT_JSON)
        .expect("embedded release contract parses");
    let row = contract["platforms"]["supported"]
        .as_array()
        .expect("contract lists supported platforms")
        .iter()
        .find(|row| row["target"] == target)
        .expect("contract declares the build target");
    let field = |key: &str| {
        row[key]
            .as_str()
            .expect("contract platform floor is a string")
            .to_owned()
    };
    PlatformFloor {
        kernel_min: field("kernel_min"),
        glibc_min: field("glibc_min"),
        procfs_self_fd_exec: row["capabilities"]["procfs_self_fd_exec"] == true,
    }
}

struct HostPlatform {
    kernel_release: Option<String>,
    glibc_version: Option<String>,
    procfs_self_fd: bool,
}

fn observe_host_platform() -> HostPlatform {
    HostPlatform {
        kernel_release: std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|release| release.trim().to_owned()),
        glibc_version: spawn::glibc_version(),
        // `spawn_detached` execs `/proc/self/fd/3`, which requires a mounted procfs whose `self` links resolve.
        procfs_self_fd: std::fs::read_link("/proc/self/exe").is_ok()
            && std::fs::metadata("/proc/self/fd").is_ok_and(|meta| meta.is_dir()),
    }
}

/// Compares the leading `major.minor` of `observed` against `floor`.
///
/// Each component uses its leading digits, so `6.12.103-127.amzn2023.x86_64` compares as `6.12`.
/// `None` means either side lacks a parseable `major.minor`.
fn version_at_least(observed: &str, floor: &str) -> Option<bool> {
    fn major_minor(version: &str) -> Option<(u64, u64)> {
        let mut parts = version.splitn(3, '.');
        let component = |part: &str| -> Option<u64> {
            let digits: &str = &part[..part
                .bytes()
                .position(|byte| !byte.is_ascii_digit())
                .unwrap_or(part.len())];
            if digits.is_empty() {
                return None;
            }
            digits.parse().ok()
        };
        let major = component(parts.next()?)?;
        let minor = component(parts.next()?)?;
        Some((major, minor))
    }
    Some(major_minor(observed)? >= major_minor(floor)?)
}

fn host_meets_platform_floor(floor: &PlatformFloor, host: &HostPlatform) -> bool {
    let at_least = |observed: &Option<String>, min: &str| {
        observed
            .as_deref()
            .and_then(|version| version_at_least(version, min))
            == Some(true)
    };
    at_least(&host.kernel_release, &floor.kernel_min)
        && at_least(&host.glibc_version, &floor.glibc_min)
        && (!floor.procfs_self_fd_exec || host.procfs_self_fd)
}

/// Returns the build target only when the host meets its runtime floor.
///
/// A host that fails the floor cannot exec the payload launcher, so the gate runs before any
/// stop or staging and reports `unsupported_platform` while the incumbent keeps serving.
fn supported_target() -> Result<&'static str, (&'static str, &'static str)> {
    let unsupported = ("stopped", "unsupported_platform");
    let target = build_target().ok_or(unsupported)?;
    if !host_meets_platform_floor(&platform_floor(target), &observe_host_platform()) {
        return Err(unsupported);
    }
    Ok(target)
}

/// The extra byte preserves oversized-record detection. `O_NONBLOCK` lets a FIFO input reach the regular-file check immediately.
fn read_admission_input(path: &Path) -> Result<Vec<u8>, String> {
    let describe = |error: std::io::Error| format!("{}: {error}", path.display());
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)
        .map_err(describe)?;
    if !file.metadata().map_err(describe)?.is_file() {
        return Err(format!("{}: not a regular file", path.display()));
    }
    let mut bytes = Vec::new();
    file.take(daemon::projection_lifecycle::MAX_RECORD_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(describe)?;
    Ok(bytes)
}

/// Installs both records under the data home after bounded reads; prints `installed` or the refusal.
fn install_search_admission(manifest: &Path, campaign: &Path) -> i32 {
    let outcome = host_runtime::data_dir_path(None)
        .map_err(|error| error.to_string())
        .and_then(|home| {
            let manifest = read_admission_input(manifest)?;
            let campaign = read_admission_input(campaign)?;
            daemon::projection_admission::install(&home, &manifest, &campaign)
                .map_err(|refusal| refusal.to_string())
        });
    match outcome {
        Ok(()) => {
            println!("installed");
            0
        }
        Err(reason) => {
            errln!("eidnara-host: search admission not installed: {reason}");
            1
        }
    }
}

/// The validation confirms that the generation was staged by this release for this target. The error names the
/// comparison that failed.
///
/// `validate` does not verify that the generation matches the running binary.
fn generation_identity_matches(
    manifest: &GenerationManifest,
    target: &str,
) -> Result<(), &'static str> {
    if manifest.target != target {
        return Err("target");
    }
    if manifest.release_contract_sha256 != release_contract::release_contract_sha256() {
        return Err("release contract");
    }
    // A generation records the production inputs lock its payload was built against, and that lock fixes the
    // harness closures and the Pi child's runtime switches the payload's executable applies. This launcher starts
    // only a generation of its own lock; a debug launcher also starts a payload staged without a manifest, which
    // records the unqualified marker. A launcher built before this check starts what its own rules admit.
    let unqualified_debug = cfg!(debug_assertions)
        && manifest.inputs_lock_sha256 == host_runtime::generation::UNQUALIFIED_INPUTS_LOCK_SHA256
        && manifest.source_payload_manifest_sha256.as_deref() == Some("unqualified-dev-manifest");
    if !unqualified_debug
        && manifest.inputs_lock_sha256 != daemon::production_inputs::production_inputs_lock_sha256()
    {
        return Err("production inputs lock");
    }
    Ok(())
}

/// The refusal of a whole current generation that another build staged, by the comparison `differs` names. A start that
/// names a digest names a payload, and keeps the answer for one that does not fit.
fn another_builds(differs: &'static str, named: Option<&str>) -> Refusal {
    let refusal = match named {
        Some(_) => INVALID_PAYLOAD,
        None => ("stopped", "native_payload_missing"),
    };
    let cause =
        format!("another build staged the current payload: its {differs} is not this build's");
    refused(refusal, cause, &staged_payloads())
}

/// Validated generation identity and optional open launcher descriptor.
///
/// When present, `launcher` is bound to the generation digest.
struct ResolvedGeneration {
    digest: String,
    launcher: Option<std::os::fd::OwnedFd>,
    reused_check: bool,
}

/// Opens the production launcher from a validated generation.
///
/// Unqualified development manifests may use current executable only when the test override permits it.
fn generation_launcher(
    validated: &host_runtime::generation::ValidatedGeneration,
) -> Result<Option<std::os::fd::OwnedFd>, (&'static str, &'static str)> {
    const PRODUCTION_LAUNCHER: &str = "payload/bin/eidnara-host";
    if !validated
        .manifest
        .files
        .iter()
        .any(|file| file.path == PRODUCTION_LAUNCHER)
    {
        return if validated.manifest.source_payload_manifest_sha256.as_deref()
            == Some("unqualified-dev-manifest")
            && spawn::test_self_exec_allowed()
        {
            Ok(None)
        } else {
            let cause = "the staged payload lists no launcher";
            Err(refused(INVALID_PAYLOAD, cause, &staged_payloads()))
        };
    }
    validated
        .open_verified_file(PRODUCTION_LAUNCHER)
        .map(Some)
        .map_err(|e| generation_failure(&e))
}

fn resolved_launcher(
    store: &GenerationStore,
    generation: host_runtime::generation::ValidatedGeneration,
    transaction: &LifecycleTransactionLock,
    checked_start: bool,
) -> Result<ResolvedGeneration, (&'static str, &'static str)> {
    let launcher = generation_launcher(&generation)?;
    if checked_start && let Err(error) = store.remember_start_check(&generation, transaction) {
        errln!("eidnara-host: could not record the generation check: {error}");
    }
    let reused_check = checked_start && !generation.has_full_start_check();
    Ok(ResolvedGeneration {
        digest: generation.digest,
        launcher,
        reused_check,
    })
}

/// Reuses the installed generation if it matches `expected` and passes this launch's checks. On a stamp hit only the
/// ONNX weights and runtime library defer their hashes; a failed full check retires the stamp before any repair.
///
/// Reuse still syncs the selector's directory before pruning, and the generation's directory before returning it.
/// `reclaim` holds what the prune must keep, or is `None` when that is unknown and nothing is removed.
/// A sync failure is an error. `Ok(None)` asks for staging when the generation is missing, rejected or another one.
fn settle_installed(
    store: &GenerationStore,
    reclaim: Option<&BTreeSet<String>>,
    expected: Option<&str>,
    transaction: &LifecycleTransactionLock,
    selector: &mut dyn FnMut(host_runtime::generation::ProfileEvent) -> Result<(), GenerationError>,
    staging: &mut host_runtime::generation::StageObserver<'_>,
    checked_start: bool,
) -> Result<Option<host_runtime::generation::ValidatedGeneration>, (&'static str, &'static str)> {
    let current = store
        .reconcile_current(transaction, selector)
        .map_err(|e| generation_failure(&e))?;
    if let Some(protected) = reclaim {
        store.prune(protected).map_err(|e| generation_failure(&e))?;
    }
    let host_runtime::generation::CurrentProfile::Current(digest) = current else {
        return Ok(None);
    };
    if expected != Some(digest.as_str()) {
        return Ok(None);
    }
    store
        .confirm_for_start(&digest, transaction, staging, checked_start)
        .map_err(|e| generation_failure(&e))
}

/// Resolves and validates a staged generation for the current build target.
///
/// `payload_manifest_digest` requires the resolved generation to have been staged from that digest; a mismatch returns `native_payload_invalid`.
///
/// With neither argument, a whole current generation that another build staged returns `native_payload_missing`: nothing
/// is to be installed again, and the current payload is none that this build starts. Each `native_payload_invalid`, and
/// this `native_payload_missing`, has one line on standard error.
///
/// `running_generation` is the digest the incumbent's lifecycle record names when one is
/// running; staging protects it from the prune because that generation is still executing.
///
/// A matching current generation needs no new copy. Ordinary start may defer the two checked embedding files;
/// every other file and every restart follow the full validation path. A damaged generation is staged anew unless
/// a daemon runs from it or the pins of the projection cannot be read.
fn resolve_generation(
    payload_dir: Option<&Path>,
    payload_manifest_digest: Option<&str>,
    running_generation: Option<&str>,
    transaction: &LifecycleTransactionLock,
    checked_start: bool,
) -> Result<ResolvedGeneration, (&'static str, &'static str)> {
    // `unsupported_platform` takes precedence over `native_payload_missing`, so `supported_target()` runs before payload inspection.
    let target = supported_target()?;
    match payload_dir {
        Some(dir) => {
            let payload = payload_sources(dir, payload_manifest_digest)?;
            let store = GenerationStore::open(None).map_err(|e| generation_failure(&e))?;
            // `prune` keeps the current generation by itself. Named here, a damaged one could not be replaced.
            let mut protected = BTreeSet::new();
            if let Some(digest) = running_generation {
                protected.insert(digest.to_owned());
            }
            let data_home = host_runtime::data_dir_path(None)
                .map_err(|_| refused(INVALID_PAYLOAD, "the data root no longer resolves", dir))?;
            // Unknown projection references forbid reclamation, not validation or launch of a host.
            let reclaims =
                match daemon::projection_lifecycle::ProjectionLifecycle::protected_generations(
                    &data_home,
                    transaction,
                ) {
                    Ok(pins) => {
                        protected.extend(pins);
                        true
                    }
                    Err(_) => {
                        // One of the unknown references can name the current generation, so a damaged one stays too.
                        if let Ok(host_runtime::generation::CurrentProfile::Current(digest)) =
                            store.read_current()
                        {
                            protected.insert(digest);
                        }
                        false
                    }
                };
            let meta = StageMeta {
                target: target.to_owned(),
                release_contract_sha256: release_contract::release_contract_sha256().to_owned(),
                // The `unqualified-dev-manifest` value identifies an unqualified dev/test payload; it is not a placeholder hash.
                inputs_lock_sha256: payload.inputs_lock_sha256,
                source_payload_manifest_sha256: payload_manifest_digest
                    .unwrap_or("unqualified-dev-manifest")
                    .to_owned(),
            };
            // An unqualified payload names no hashes and is staged at each start.
            let expected = GenerationManifest::expected(&meta, &payload.sources)
                .map(|manifest| manifest.digest());
            if let Some(installed) = settle_installed(
                &store,
                reclaims.then_some(&protected),
                expected.as_deref(),
                transaction,
                &mut |_| Ok(()),
                &mut |_| Ok(()),
                checked_start,
            )? {
                return resolved_launcher(&store, installed, transaction, checked_start);
            }
            // Staging checks the capacity and hashes each source as it copies it, so a payload that does not fit or does not
            // match its manifest fails here.
            let digest = store
                .stage_and_promote(&payload.sources, &meta, &protected)
                .map_err(|e| match e {
                    GenerationError::NativePayloadInvalid { detail } => refused(
                        INVALID_PAYLOAD,
                        format!("staging it into the data root: {detail}"),
                        dir,
                    ),
                    e => generation_failure(&e),
                })?;
            let validated = store
                .validate_full_start(&digest)
                .map_err(|e| generation_failure(&e))?;
            generation_identity_matches(&validated.manifest, target)
                .map_err(|_| refused(INVALID_PAYLOAD, "staged, it is not this build's", dir))?;
            resolved_launcher(&store, validated, transaction, checked_start)
        }
        None => {
            let store = GenerationStore::open_probe(None)
                .map_err(|e| generation_failure(&e))?
                .ok_or(("stopped", "native_payload_missing"))?;
            match store.read_current().map_err(|e| generation_failure(&e))? {
                host_runtime::generation::CurrentProfile::Current(digest) => {
                    let validated = checked_start
                        .then(|| store.validate_checked_start(&digest))
                        .flatten()
                        .map_or_else(|| store.validate_full_start(&digest), Ok)
                        .map_err(|e| generation_failure(&e))?;
                    generation_identity_matches(&validated.manifest, target)
                        .map_err(|differs| another_builds(differs, payload_manifest_digest))?;
                    // When `payload_manifest_digest` is supplied, `resolve_generation` rejects a generation whose `source_payload_manifest_sha256` differs or is absent.
                    if payload_manifest_digest.is_some_and(|expected| {
                        validated.manifest.source_payload_manifest_sha256.as_deref()
                            != Some(expected)
                    }) {
                        let cause = "the current payload does not record the named digest, and no --payload-dir is given";
                        return Err(refused(INVALID_PAYLOAD, cause, &staged_payloads()));
                    }
                    resolved_launcher(&store, validated, transaction, checked_start)
                }
                host_runtime::generation::CurrentProfile::Absent => {
                    Err(("stopped", "native_payload_missing"))
                }
                host_runtime::generation::CurrentProfile::Quarantined => {
                    Err(("stopped", "unsupported_state_schema"))
                }
            }
        }
    }
}

/// Schema identifier of the trusted payload manifest release tooling writes next to a staged payload.
const PAYLOAD_MANIFEST_SCHEMA: &str = "eidnara.payload-manifest/v1";
/// Its name in the directory that `--payload-dir` gives.
const PAYLOAD_MANIFEST_NAME: &str = "payload-manifest.json";

/// Checks whether the running generation was staged from payload manifest digest `expected`.
///
/// `already_running` with `proof:"current"` vouches for the running native code; a named payload returns `native_payload_invalid` when its manifest differs.
/// The running generation is the lifecycle record's digest, which `serve` writes from its startup envelope; a legacy record without a digest cannot prove the match and fails closed.
fn running_generation_matches(
    observed: &LifecycleProbe,
    expected: &str,
) -> Result<(), &'static str> {
    let invalid = |cause| refused(INVALID_PAYLOAD, cause, &staged_payloads()).1;
    let running = observed
        .record
        .as_ref()
        .map(|record| record.payload_manifest_digest.as_str())
        .filter(|digest| !digest.is_empty())
        .ok_or_else(|| invalid("the running daemon's record names no payload"))?;
    let store = GenerationStore::open_probe(None)
        .map_err(|error| generation_failure(&error).1)?
        .ok_or_else(|| invalid("a daemon runs, and no payload is staged"))?;
    generation_staged_from(&store, running, expected)
}

/// The check of a running generation that [`running_generation_matches`] refused.
fn failed_generation(reason: &'static str) -> Check {
    Check {
        id: "artifact.current_generation",
        status: "fail",
        reason,
        remediation: remediation_for(reason),
    }
}

/// Whether the running daemon that `observed` names runs a generation of this launcher's production inputs lock.
///
/// That lock fixes the harness closures a build qualifies. A daemon of another one can refuse the digest of a harness
/// that a join brings, and its own launcher then reads the whole selection as stale. An equal lock does not say that
/// the daemon takes a harness in while it runs.
fn running_generation_has_own_inputs(observed: &LifecycleProbe) -> bool {
    let (Some(record), Ok(target), Ok(Some(store))) = (
        observed.record.as_ref(),
        supported_target(),
        GenerationStore::open_probe(None),
    ) else {
        return false;
    };
    generation_has_own_inputs(&store, &record.payload_manifest_digest, target)
}

/// [`generation_identity_matches`] of the staged generation `digest`, read from its manifest alone.
fn generation_has_own_inputs(store: &GenerationStore, digest: &str, target: &str) -> bool {
    store
        .manifest(digest)
        .is_ok_and(|manifest| generation_identity_matches(&manifest, target).is_ok())
}

/// Checks that generation `digest` was staged from payload manifest digest `expected`.
///
/// Reads only `manifest.json`, checking its bytes against `digest`. A match establishes the recorded source identity,
/// not component readiness or a new full validation. A running daemon checked its generation at startup; only an
/// ordinary Linux start with a matching stamp defers the embedding weights and runtime library hashes to first use.
/// Those bytes must pass then before use. The AWS credential helper runs the running image (`serve::aws_refresh`).
fn generation_staged_from(
    store: &GenerationStore,
    digest: &str,
    expected: &str,
) -> Result<(), &'static str> {
    let manifest = store
        .manifest(digest)
        .map_err(|error| generation_failure(&error).1)?;
    if manifest.source_payload_manifest_sha256.as_deref() != Some(expected) {
        let cause = "the running daemon's payload does not record the named digest";
        return Err(refused(INVALID_PAYLOAD, cause, store.root()).1);
    }
    Ok(())
}

struct PayloadSources {
    sources: Vec<SourceSpec>,
    inputs_lock_sha256: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustedPayloadManifest {
    schema: String,
    release: TrustedReleaseIdentity,
    release_contract_sha256: String,
    production_inputs_lock_sha256: String,
    mode: String,
    package: TrustedPackageIdentity,
    platform_floor: serde_json::Value,
    local_embeddings: String,
    launcher: String,
    files: Vec<TrustedPayloadFile>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustedReleaseIdentity {
    id: String,
    version: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustedPackageIdentity {
    name: String,
    version: String,
    target: String,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TrustedPayloadFile {
    path: String,
    #[serde(rename = "type")]
    file_type: String,
    size: u64,
    mode: String,
    sha256: String,
}

fn payload_sources(
    dir: &Path,
    expected_manifest_digest: Option<&str>,
) -> Result<PayloadSources, (&'static str, &'static str)> {
    if let Some(expected) = expected_manifest_digest {
        return trusted_payload_sources(dir, expected)
            .map_err(|cause| refused(INVALID_PAYLOAD, cause, &dir.join(PAYLOAD_MANIFEST_NAME)));
    }
    // A release build stages only manifest-bound payloads: an unqualified tree can carry any `payload/bin/eidnara-host`, and the launcher-present branch of `generation_launcher` would exec it without a trusted identity.
    if !cfg!(debug_assertions) {
        let cause = "--payload-dir requires --payload-manifest-digest in a release build";
        return Err(refused(INVALID_PAYLOAD, cause, dir));
    }
    Ok(PayloadSources {
        sources: unqualified_payload_sources(dir).map_err(|_| {
            let cause = "it is no readable tree of plain files with UTF-8 names, or is empty";
            refused(INVALID_PAYLOAD, cause, dir)
        })?,
        inputs_lock_sha256: host_runtime::generation::UNQUALIFIED_INPUTS_LOCK_SHA256.to_owned(),
    })
}

/// The files that the payload manifest under `dir` binds, where the manifest is the one of the digest and of this
/// build. The error is the cause in words of this file, since a decoder's own text quotes the manifest.
fn trusted_payload_sources(
    dir: &Path,
    expected_manifest_digest: &str,
) -> Result<PayloadSources, &'static str> {
    use sha2::Digest;

    let invalid = "it is no readable file of 1 byte to 1 MiB";
    let manifest_path = dir.join(PAYLOAD_MANIFEST_NAME);
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&manifest_path)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => "no payload manifest stands there",
            _ => invalid,
        })?;
    const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;
    let meta = file.metadata().map_err(|_| invalid)?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_MANIFEST_BYTES {
        return Err(invalid);
    }
    // The size check read the metadata, not the bytes; a manifest appended in place after it is bounded here too.
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    (&mut file)
        .take(MAX_MANIFEST_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| invalid)?;
    if bytes.len() as u64 > MAX_MANIFEST_BYTES {
        return Err(invalid);
    }
    let canonical = bytes.strip_suffix(b"\n").unwrap_or(&bytes);
    // The digest binds the manifest's exact bytes, so serialization must match the producer byte-for-byte.
    if format!("{:x}", sha2::Sha256::digest(canonical)) != expected_manifest_digest {
        return Err("its SHA-256 without the last newline is not the named digest");
    }
    let invalid = "this build does not read it as a manifest of its product and platform";
    let manifest: TrustedPayloadManifest =
        serde_json::from_slice(canonical).map_err(|_| invalid)?;
    let Some(target) = build_target() else {
        return Err(invalid);
    };
    let expected_package = match target {
        "linux-x64-gnu" => "@eidnara/host-linux-x64-gnu",
        _ => return Err(invalid),
    };
    // The enforced floor is the contract row `supported_target` reads; the manifest's copies are release-tooling output already bound by `release_contract_sha256` and carry no separate authority.
    let _ = (&manifest.platform_floor, &manifest.local_embeddings);
    if manifest.release.version != release_contract::RELEASE_VERSION
        || manifest.release_contract_sha256 != release_contract::release_contract_sha256()
        // `production_inputs_lock_sha256` must equal the lock compiled into the executable; hex validation alone would permit unrelated production inputs.
        || manifest.production_inputs_lock_sha256
            != daemon::production_inputs::production_inputs_lock_sha256()
    {
        return Err("it is the manifest of another build's payload");
    }
    // A development manifest carries the debug launcher, so only a debug build stages one.
    if !(manifest.mode == "production"
        || (manifest.mode == "development" && cfg!(debug_assertions)))
    {
        return Err("this build starts no payload of its mode");
    }
    if manifest.schema != PAYLOAD_MANIFEST_SCHEMA
        || manifest.release.id != "eidnara-host-release"
        || manifest.package.name != expected_package
        || manifest.package.version != release_contract::RELEASE_VERSION
        || manifest.package.target != target
        || manifest.launcher != "payload/bin/eidnara-host"
    {
        return Err(invalid);
    }
    let invalid = "its list of files is out of form, or lacks an executable launcher";
    let mut sources = Vec::with_capacity(manifest.files.len());
    let mut previous: Option<&str> = None;
    let mut launcher_seen = false;
    for entry in &manifest.files {
        if entry.file_type != "file"
            || entry.size == 0
            || entry.sha256.len() != 64
            || !entry
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
            || !entry.path.starts_with("payload/")
            || entry
                .path
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..")
            || previous.is_some_and(|value| value >= entry.path.as_str())
        {
            return Err(invalid);
        }
        previous = Some(&entry.path);
        let executable = match entry.mode.as_str() {
            "755" => true,
            "644" => false,
            _ => return Err(invalid),
        };
        if entry.path == manifest.launcher {
            launcher_seen = true;
            if !executable {
                return Err(invalid);
            }
        }
        sources.push(SourceSpec {
            rel_path: entry.path.clone(),
            source: dir.join(&entry.path),
            executable,
            expected_size: Some(entry.size),
            expected_sha256: Some(entry.sha256.clone()),
        });
    }
    if !launcher_seen || sources.is_empty() {
        return Err(invalid);
    }
    Ok(PayloadSources {
        sources,
        inputs_lock_sha256: manifest.production_inputs_lock_sha256,
    })
}

fn unqualified_payload_sources(
    dir: &Path,
) -> Result<Vec<SourceSpec>, (&'static str, &'static str)> {
    use std::os::unix::fs::PermissionsExt;
    fn walk(
        base: &Path,
        rel: &str,
        out: &mut Vec<SourceSpec>,
    ) -> Result<(), (&'static str, &'static str)> {
        let invalid = ("stopped", "native_payload_invalid");
        let dir_path = if rel.is_empty() {
            base.to_path_buf()
        } else {
            base.join(rel)
        };
        let entries = std::fs::read_dir(&dir_path).map_err(|_| invalid)?;
        for entry in entries {
            let entry = entry.map_err(|_| invalid)?;
            let name = entry.file_name().into_string().map_err(|_| invalid)?;
            let child_rel = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let meta = entry.file_type().map_err(|_| invalid)?;
            if meta.is_symlink() {
                return Err(invalid);
            }
            if meta.is_dir() {
                walk(base, &child_rel, out)?;
            } else if meta.is_file() {
                let metadata = entry.metadata().map_err(|_| invalid)?;
                out.push(SourceSpec {
                    rel_path: child_rel,
                    source: base.join(rel).join(entry.file_name()),
                    executable: metadata.permissions().mode() & 0o111 != 0,
                    expected_size: None,
                    expected_sha256: None,
                });
            } else {
                return Err(invalid);
            }
        }
        Ok(())
    }
    let mut sources = Vec::new();
    walk(dir, "", &mut sources)?;
    if sources.is_empty() {
        return Err(("stopped", "native_payload_invalid"));
    }
    sources.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(sources)
}

fn prepare_launcher_envelope(
    envelope: serve::LauncherEnvelope,
    mode: serve::SelectionMode<'_>,
) -> Result<serve::PreparedLauncherEnvelope, &'static str> {
    let data_dir = host_runtime::data_dir_path(None)
        .ok()
        .ok_or("lifecycle data directory is unavailable")?;
    envelope.prepare(data_dir, mode)
}

fn cmd_start(
    payload_dir: Option<&Path>,
    payload_manifest_digest: Option<&str>,
    launcher_envelope: serve::LauncherEnvelope,
) -> DaemonResult {
    let command = "start";
    let outer = Instant::now() + OUTER_AGGREGATE;
    let runtime = match Runtime::new() {
        Ok(runtime) => runtime,
        Err(_) => return DaemonResult::new(command, false, "stopped", "internal_error"),
    };

    let _tx = match LifecycleTransactionLock::acquire_exclusive_until(
        None,
        transaction_lock_deadline(outer),
    ) {
        Ok(tx) => tx,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason);
        }
    };
    let anchor = match NamespaceAnchor::capture(None) {
        Ok(anchor) => anchor,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason);
        }
    };
    let observed = match settle_probe(phase_deadline(outer, TRANSITION_SETTLE)) {
        Ok(observed) => observed,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason);
        }
    };
    // A stopped observation starts the requested generation; a running one is authenticated and, when its credential is gone, re-probed so an incumbent that exited between the settle probe and authentication is replaced instead of reported.
    let start_from_stopped = |launcher_envelope: serve::LauncherEnvelope| {
        // A start without a payload directory resolves the retained generation, with its inputs-lock check, before
        // the envelope's preparation copies or prunes a harness closure. A payload directory is staged after it.
        let generation = match payload_dir {
            Some(_) => SuccessorGeneration::Resolve {
                payload_dir,
                payload_manifest_digest,
                transaction: &_tx,
            },
            None => match resolve_generation(None, payload_manifest_digest, None, &_tx, true) {
                Ok(resolved) => SuccessorGeneration::Preflighted(resolved),
                Err((state, reason)) => {
                    let refused = StartOutcome {
                        ok: false,
                        start_committed: false,
                        state,
                        reason,
                        daemon: None,
                        generation_check: Some(("fail", reason)),
                    };
                    return start_outcome_result(command, refused, None);
                }
            },
        };
        let prepared =
            match prepare_launcher_envelope(launcher_envelope, serve::SelectionMode::Fresh) {
                Ok(prepared) => prepared,
                Err(_) => {
                    return DaemonResult::new(command, false, "stopped", "harness_unavailable");
                }
            };
        let left_out = prepared.left_out;
        let outcome = start_phase(&runtime, generation, &anchor, outer, prepared, false);
        let mut result = start_outcome_result(command, outcome, None);
        if result.ok {
            warn_left_out(&mut result, left_out);
        }
        result
    };
    match observed.state {
        LifecycleState::Running => {
            // A daemon of another wire is named ahead of any connection to it: no credential or free connection changes that answer.
            if let Some(build) = DaemonBuild::foreign(&observed) {
                return build.refused(command);
            }
            let publication = match publication_path() {
                Ok(path) => path,
                Err(_) => return DaemonResult::new(command, false, "running", "internal_error"),
            };
            #[cfg(feature = "test-support")]
            test_gate("EIDNARA_START_JOIN_GATE");
            let auth_deadline = phase_deadline(outer, phase_cap(SPAWN_PUBLICATION_AUTH));
            let answer = runtime.authenticate(&publication, auth_deadline, None);
            let (daemon_ver, daemon_id) = match answer {
                Ok(answered) => answered,
                Err(why) => {
                    let fresh = probe().ok();
                    if let Some(build) = fresh.as_ref().and_then(DaemonBuild::foreign) {
                        return build.refused(command);
                    }
                    return match (fresh.map(|fresh| fresh.state), why) {
                        (Some(LifecycleState::Stopped), _) => start_from_stopped(launcher_envelope),
                        (Some(LifecycleState::Running), Unconnected::Unanswered) => {
                            DaemonResult::unanswered(command, "startup_timeout")
                        }
                        (Some(LifecycleState::Running), Unconnected::Full) => {
                            DaemonResult::new(command, false, "running", CONNECTIONS_FULL)
                        }
                        _ => DaemonResult::new(command, false, "running", "authentication_failed"),
                    };
                }
            };
            let is_settled = runs_as(&observed, daemon_id);
            let observed = if is_settled {
                observed
            } else {
                match probe() {
                    Ok(fresh) if runs_as(&fresh, daemon_id) => fresh,
                    fresh => {
                        let state = fresh.map_or("running", |fresh| probe_state(fresh.state));
                        return DaemonResult::new(command, false, state, "lifecycle_busy");
                    }
                }
            };
            let daemon = DaemonBuild {
                version: daemon_ver,
                wire: DaemonBuild::published(&observed).and_then(|build| build.wire),
            };
            if !daemon.compatible() {
                return daemon.refused(command);
            }
            if let Some(expected) = payload_manifest_digest
                && let Err(reason) = running_generation_matches(&observed, expected)
            {
                let mut result = DaemonResult::new(command, false, "running", reason);
                result.versions.set_daemon(Some(daemon));
                result.checks.push(failed_generation(reason));
                return result;
            }
            let (credential_identity_key, key_of) =
                match serve::credential_identity_key(&publication) {
                    Ok(read) => read,
                    Err(_) => {
                        return DaemonResult::new(
                            command,
                            false,
                            "running",
                            "authentication_failed",
                        );
                    }
                };
            // Three reads name the daemon: the probe ahead of the authentication, whose record holds the generation, the
            // authentication, and the file that the key came from. A harness is brought where all three mean one daemon.
            let takes_harnesses =
                key_of == daemon_id && is_settled && running_generation_has_own_inputs(&observed);
            let prepared = match prepare_launcher_envelope(
                launcher_envelope,
                serve::SelectionMode::Running {
                    daemon: daemon_id,
                    credential_identity_key: &credential_identity_key,
                    require_previous_credentials: false,
                    takes_harnesses,
                },
            ) {
                Ok(prepared) => prepared,
                Err(_) => {
                    return DaemonResult::new(command, false, "running", "harness_unavailable");
                }
            };
            if prepared.changed {
                return DaemonResult::new(command, false, "running", "harness_unavailable");
            }
            // The named publication path must still resolve to the namespace this command observed; a replaced managed subtree would make `already_running` name a daemon clients cannot reach.
            if let Some((state, reason)) = unverified(&anchor) {
                return DaemonResult::new(command, false, state, reason);
            }
            let left_out = prepared.commit_joined_harness(daemon_id);
            let mut result = DaemonResult::new(command, true, "running", "already_running");
            result.versions.set_daemon(Some(daemon));
            result.versions.proof = Some("current");
            warn_left_out(&mut result, left_out);
            result
        }
        LifecycleState::Starting | LifecycleState::Stopping => DaemonResult::new(
            command,
            false,
            probe_state(observed.state),
            "lifecycle_busy",
        ),
        LifecycleState::Wedged => DaemonResult::new(command, false, "wedged", "wedged"),
        LifecycleState::Stopped => start_from_stopped(launcher_envelope),
    }
}

/// Says in the result of a start why the daemon has not got the harness that the session offered.
fn warn_left_out(result: &mut DaemonResult, left_out: Option<&'static str>) {
    if let Some(reason) = left_out {
        result.checks.push(Check {
            id: "artifact.harness_copy",
            status: "warn",
            reason,
            remediation: remediation_for(reason),
        });
    }
}

fn start_outcome_result(
    command: &'static str,
    outcome: StartOutcome,
    effects: Option<Effects>,
) -> DaemonResult {
    let mut result = DaemonResult::new(command, outcome.ok, outcome.state, outcome.reason);
    result.versions.set_daemon(outcome.daemon);
    if outcome.ok {
        result.versions.proof = Some("current");
    }
    if let Some((status, reason)) = outcome.generation_check {
        result.checks.push(Check {
            id: "artifact.current_generation",
            status,
            reason,
            remediation: remediation_for(reason),
        });
    }
    if let Some(effects) = effects {
        result.effects = Some(effects);
    }
    result
}

// -------------------------------------------------------------------------
// stop
// -------------------------------------------------------------------------

/// `stop` and `restart` share this committed-stop phase after the caller acquires the transaction lock and observes `Running`.
/// The function returns `(stop_committed, terminal)`, where `terminal` is `Ok(())` after teardown or a `(state, reason)` failure.
///
/// After the call's timeout, the function probes because the host may have committed at full-frame write completion.
/// `shutdown_timeout` with no stop committed is returned only where the handshake got no answer; [`DaemonResult::stop_failed`] reads that pair.
fn stop_phase(
    runtime: &Runtime,
    outer: Instant,
) -> (bool, Result<(), (&'static str, &'static str)>) {
    let publication = match publication_path() {
        Ok(path) => path,
        Err(_) => return (false, Err(("running", "internal_error"))),
    };
    let mut commit_uncertain = false;
    match runtime.shutdown(&publication, outer) {
        Ok(()) => {}
        // The incumbent can exit between the caller's authentication and this connection; a stopped observation is a completed stop, not a credential failure.
        Err(SHUTDOWN_AUTHENTICATION_FAILED) => {
            return match probe() {
                Ok(observed) if observed.state == LifecycleState::Stopped => (true, Ok(())),
                _ => (false, Err(("running", "authentication_failed"))),
            };
        }
        // A daemon that gave the handshake no answer, or no connection, got no request: nothing is committed.
        Err(unsent @ (SHUTDOWN_UNANSWERED | CONNECTIONS_FULL)) => {
            let reason = if unsent == CONNECTIONS_FULL {
                CONNECTIONS_FULL
            } else {
                SHUTDOWN_TIMEOUT
            };
            return match probe() {
                Ok(observed) if observed.state == LifecycleState::Stopped => (true, Ok(())),
                Ok(observed) if observed.state == LifecycleState::Running => {
                    (false, Err(("running", reason)))
                }
                _ => (false, Err(("running", "authentication_failed"))),
            };
        }
        // After an in-flight frame times out, probe determines whether the host committed it.
        Err(SHUTDOWN_OUTCOME_UNKNOWN) => commit_uncertain = true,
        // `SHUTDOWN_FAILED`: the request was never sent, because the host rejected it, the budget expired, or the connection closed under it. A daemon that exited after the connect is a completed stop; otherwise it keeps serving.
        Err(_) => {
            return match probe() {
                Ok(observed) if observed.state == LifecycleState::Stopped => (true, Ok(())),
                _ => (false, Err(("running", "lifecycle_busy"))),
            };
        }
    }
    // After acknowledgement or an unresolved in-flight request, probe determines whether the host committed it.
    // The request is already sent, so the teardown window is the full cap regardless of how much of `outer` the caller's earlier phases used: cutting it short would report `shutdown_timeout` for a stop that then completes, and a `restart` would skip its staged successor.
    let deadline = Instant::now() + phase_cap(STOP_TEARDOWN);
    loop {
        match probe() {
            // If the request was never acknowledged, teardown observation determines whether it committed.
            Ok(observed) if observed.state == LifecycleState::Stopped => {
                return (true, Ok(()));
            }
            Ok(_) => {}
            Err(_) => {}
        }
        if Instant::now() >= deadline {
            // An unacknowledged request can still commit when the host writes its queued response, so one `Running` observation cannot clear it; the stop stays reported as committed and the observed state is carried so callers do not assume the daemon kept serving.
            let state = match probe().map(|observed| observed.state) {
                Ok(LifecycleState::Running) if commit_uncertain => "running",
                _ => "stopping",
            };
            return (true, Err((state, SHUTDOWN_TIMEOUT)));
        }
        std::thread::sleep(REPROBE_INTERVAL);
    }
}

fn cmd_stop() -> DaemonResult {
    let command = "stop";
    let outer = Instant::now() + OUTER_AGGREGATE;
    let runtime = match Runtime::new() {
        Ok(runtime) => runtime,
        Err(_) => return DaemonResult::new(command, false, "stopped", "internal_error"),
    };
    let _tx = match LifecycleTransactionLock::acquire_exclusive(None) {
        Ok(tx) => tx,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason);
        }
    };
    let observed = match settle_probe(phase_deadline(outer, TRANSITION_SETTLE)) {
        Ok(observed) => observed,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason);
        }
    };
    match observed.state {
        // The transaction lock confines selector cleanup to stale-state removal.
        LifecycleState::Stopped => {
            clear_stopped_selection();
            DaemonResult::new(command, true, "stopped", "already_stopped")
        }
        LifecycleState::Wedged => DaemonResult::new(command, false, "wedged", "wedged"),
        LifecycleState::Starting | LifecycleState::Stopping => DaemonResult::new(
            command,
            false,
            probe_state(observed.state),
            "lifecycle_busy",
        ),
        LifecycleState::Running => match stop_phase(&runtime, outer) {
            (_, Ok(())) => {
                clear_stopped_selection();
                DaemonResult::new(command, true, "stopped", "stopped")
            }
            (committed, Err((state, reason))) => {
                DaemonResult::stop_failed(command, committed, state, reason)
            }
        },
    }
}

// -------------------------------------------------------------------------
// restart
// -------------------------------------------------------------------------

fn cmd_restart(
    payload_dir: Option<&Path>,
    payload_manifest_digest: Option<&str>,
    launcher_envelope: serve::LauncherEnvelope,
) -> DaemonResult {
    let command = "restart";
    let effects = |stop: bool, start: bool| Effects {
        stop_committed: stop,
        start_committed: start,
    };
    let outer = Instant::now() + OUTER_AGGREGATE;
    let runtime = match Runtime::new() {
        Ok(runtime) => runtime,
        Err(_) => {
            return DaemonResult::new(command, false, "stopped", "internal_error")
                .with_effects(effects(false, false));
        }
    };
    // A single transaction lock spans stop, teardown, promotion, and successor start; every wait below is bounded.
    let _tx = match LifecycleTransactionLock::acquire_exclusive(None) {
        Ok(tx) => tx,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason)
                .with_effects(effects(false, false));
        }
    };
    let anchor = match NamespaceAnchor::capture(None) {
        Ok(anchor) => anchor,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason)
                .with_effects(effects(false, false));
        }
    };
    let mut observed = match settle_probe(phase_deadline(outer, TRANSITION_SETTLE)) {
        Ok(observed) => observed,
        Err(error) => {
            let (state, reason) = instance_failure(&error);
            return DaemonResult::new(command, false, state, reason)
                .with_effects(effects(false, false));
        }
    };
    match observed.state {
        LifecycleState::Wedged => {
            return DaemonResult::new(command, false, "wedged", "wedged")
                .with_effects(effects(false, false));
        }
        LifecycleState::Starting | LifecycleState::Stopping => {
            return DaemonResult::new(
                command,
                false,
                probe_state(observed.state),
                "lifecycle_busy",
            )
            .with_effects(effects(false, false));
        }
        LifecycleState::Stopped | LifecycleState::Running => {}
    }
    // The successor generation is staged, promoted, validated, and its launcher opened before the irreversible stop, so a payload that fails or is replaced under the command leaves the incumbent serving; the retained launcher descriptor is immutable from here on.
    let running_generation = observed
        .record
        .as_ref()
        .filter(|_| observed.state == LifecycleState::Running)
        .map(|record| record.payload_manifest_digest.as_str())
        .filter(|digest| !digest.is_empty());
    let resolved = match resolve_generation(
        payload_dir,
        payload_manifest_digest,
        running_generation,
        &_tx,
        false,
    ) {
        Ok(resolved) => resolved,
        Err((_, reason)) => {
            // On a resolution failure, the function reports the observed state because the incumbent did not change.
            return DaemonResult::new(command, false, probe_state(observed.state), reason)
                .with_effects(effects(false, false));
        }
    };
    let credential_identity_key = if observed.state == LifecycleState::Running {
        let publication = match publication_path() {
            Ok(path) => path,
            Err(_) => {
                return DaemonResult::new(command, false, "running", "internal_error")
                    .with_effects(effects(false, false));
            }
        };
        let auth_deadline = phase_deadline(outer, phase_cap(SPAWN_PUBLICATION_AUTH));
        match runtime.authenticate(&publication, auth_deadline, None) {
            Ok(_) => match serve::credential_identity_key(&publication) {
                Ok(read) => Some(read),
                Err(_) => {
                    return DaemonResult::new(command, false, "running", "authentication_failed")
                        .with_effects(effects(false, false));
                }
            },
            // The incumbent can exit between the settle probe and this attempt; a stopped observation continues on the stopped path so the command restores service instead of reporting a daemon that is gone.
            Err(why) => match probe() {
                Ok(fresh) if fresh.state == LifecycleState::Stopped => {
                    observed = fresh;
                    None
                }
                fresh => {
                    let is_running =
                        fresh.is_ok_and(|fresh| fresh.state == LifecycleState::Running);
                    let result = match why {
                        Unconnected::Unanswered if is_running => {
                            DaemonResult::unanswered(command, SHUTDOWN_TIMEOUT)
                        }
                        Unconnected::Full if is_running => {
                            DaemonResult::new(command, false, "running", CONNECTIONS_FULL)
                        }
                        _ => DaemonResult::new(command, false, "running", "authentication_failed"),
                    };
                    return result.with_effects(effects(false, false));
                }
            },
        }
    } else {
        None
    };
    let prepared = match prepare_launcher_envelope(
        launcher_envelope,
        match credential_identity_key.as_ref() {
            Some((key, daemon)) => serve::SelectionMode::Running {
                daemon: *daemon,
                credential_identity_key: key,
                require_previous_credentials: true,
                takes_harnesses: false,
            },
            None => serve::SelectionMode::Fresh,
        },
    ) {
        Ok(prepared) => prepared,
        Err(_) => {
            return DaemonResult::new(
                command,
                false,
                probe_state(observed.state),
                "harness_unavailable",
            )
            .with_effects(effects(false, false));
        }
    };
    let stop_committed = match observed.state {
        LifecycleState::Running => {
            // The function reserves `start_phase` time before stopping so teardown cannot exhaust the successor-start budget.
            //
            // If reservation fails, return `lifecycle_busy` without effects so callers can retry.
            let stop_deadline = match outer.checked_sub(phase_cap(SPAWN_PUBLICATION_AUTH)) {
                Some(deadline) if deadline > Instant::now() => deadline,
                _ => {
                    return DaemonResult::new(command, false, "running", "lifecycle_busy")
                        .with_effects(effects(false, false));
                }
            };
            // Staging and harness preparation ran since the anchor was captured; a replaced managed subtree would make the shutdown request reach whatever now sits at the publication path, not the incumbent observed above.
            if let Some((state, reason)) = unverified(&anchor) {
                return DaemonResult::new(command, false, state, reason)
                    .with_effects(effects(false, false));
            }
            match stop_phase(&runtime, stop_deadline) {
                (_, Ok(())) => true,
                // A pre-acknowledgement failure does not attempt a start and leaves both effects false.
                (false, Err((state, reason))) => {
                    return DaemonResult::stop_failed(command, false, state, reason)
                        .with_effects(effects(false, false));
                }
                // If acknowledged teardown misses its deadline, the stop remains committed and no start is attempted.
                (true, Err((state, reason))) => {
                    return DaemonResult::new(command, false, state, reason)
                        .with_effects(effects(true, false));
                }
            }
        }
        _ => false,
    };
    let outcome = start_phase(
        &runtime,
        SuccessorGeneration::Preflighted(resolved),
        &anchor,
        outer,
        prepared,
        stop_committed,
    );
    let start_committed = outcome.start_committed;
    start_outcome_result(
        command,
        outcome,
        Some(effects(stop_committed, start_committed)),
    )
}

// -------------------------------------------------------------------------
// main
// -------------------------------------------------------------------------

/// Remediation for a `harness_unavailable` subreason, mirroring `harness_unavailable.reasons_by_precedence` in `RELEASE_CONTRACT_JSON`.
fn harness_remediation(subreason: &str) -> Option<&'static str> {
    match subreason {
        "descriptor_absent"
        | "descriptor_invalid"
        | "closure_incomplete"
        | "argument_variant_invalid"
        | "credential_missing"
        | "credential_value_too_large" => Some("restart_with_supported_harness"),
        _ => None,
    }
}

/// A harness or credential the launcher described incorrectly is `harness_unavailable`, the contract's reason for a supplied harness that cannot serve, with the remediation its subreason carries. A `start` whose envelope did not come in time was cut, as where the machine stood still, so it is `startup_timeout`, which the next demand retries. Any other read the command could not complete is `internal_error`.
///
/// `state` is the one observed behind the read. The contract has no `startup_timeout` with `unavailable`, the state of a data root that is refused by then, so that one is `wedged`, as for a start that observes nothing. The next command names the root.
fn envelope_failure_result(
    command: &'static str,
    error: &serve::LauncherEnvelopeError,
    state: &'static str,
) -> DaemonResult {
    match error {
        serve::LauncherEnvelopeError::Invalid { subreason, .. } => {
            let mut result = DaemonResult::new(command, false, state, "harness_unavailable");
            result.remediation = harness_remediation(subreason);
            result
        }
        serve::LauncherEnvelopeError::TimedOut if command == "start" => {
            let state = if state == "unavailable" {
                "wedged"
            } else {
                state
            };
            DaemonResult::new(command, false, state, "startup_timeout")
        }
        serve::LauncherEnvelopeError::TimedOut | serve::LauncherEnvelopeError::Unreadable(_) => {
            DaemonResult::new(command, false, state, "internal_error")
        }
    }
}

fn emit(result: DaemonResult) -> i32 {
    let result = result.finish();
    match serde_json::to_string(&result) {
        Ok(json) => match writeln!(std::io::stdout(), "{json}") {
            // A reader that has gone leaves the answer's own exit. Any other refusal is no success: the caller may still
            // read the output and find it empty or cut short.
            Err(error) if error.kind() != std::io::ErrorKind::BrokenPipe => {
                errln!("eidnara-host: the result was not printed: {}", error.kind());
                1
            }
            _ => i32::from(!result.ok),
        },
        Err(_) => {
            errln!("eidnara-host: result serialization failed");
            1
        }
    }
}

/// Whether the kernel ran this program itself. Where the dynamic loader was run with it, the loader is the image that
/// `/proc/self/exe` names, and the kernel's line holds the loader's arguments beside the program's, or cannot be read.
fn started_directly() -> bool {
    std::fs::read("/proc/self/cmdline").is_ok_and(|line| {
        line.iter().filter(|byte| **byte == 0).count() == std::env::args_os().len()
    })
}

/// The program file that runs: on Linux the image itself, whatever file stands at its path by now.
fn program_file() -> std::io::Result<PathBuf> {
    if !cfg!(target_os = "linux") {
        std::env::current_exe()
    } else if started_directly() {
        Ok("/proc/self/exe".into())
    } else {
        Err(std::io::Error::other("the image that runs may be a loader"))
    }
}

/// The line of `--version` with the SHA-256 of the program file that runs, read at this call, and the command's status.
fn program_sum() -> (String, i32) {
    use sha2::Digest as _;

    let mut hasher = sha2::Sha256::new();
    let read = program_file()
        .and_then(std::fs::File::open)
        .and_then(|mut file| std::io::copy(&mut file, &mut hasher));
    match read {
        Ok(_) => (format!("sha256: {:x}\n", hasher.finalize()), 0),
        Err(error) => {
            errln!("eidnara-host: the program file could not be read: {error}");
            (String::new(), 1)
        }
    }
}

fn real_main() -> i32 {
    spawn::ignore_sigxfsz();
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // Helper mode runs before any host, runtime, or storage initialization.
    if args.len() == 1 && args[0] == aws_helper::HELPER_ARG {
        return aws_helper::run(std::io::stdin().lock(), std::io::stdout().lock());
    }
    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(message) => {
            errln!("eidnara-host: {message}");
            errln!("{USAGE}");
            return 2;
        }
    };
    match command {
        Command::Version => {
            let (sum, status) = program_sum();
            // One write, so a reader that takes the first line alone breaks no pipe under the second.
            let lines = format!(
                "eidnara-host {} ({})\n{sum}",
                release_contract::RELEASE_VERSION,
                release_contract::DAEMON_VERSION
            );
            // A reader that has gone leaves the status, as in `emit`.
            if let Err(error) = std::io::stdout().write_all(lines.as_bytes())
                && error.kind() != std::io::ErrorKind::BrokenPipe
            {
                errln!("eidnara-host: the result was not printed: {}", error.kind());
                return 1;
            }
            status
        }
        Command::Help => i32::from(writeln!(std::io::stdout(), "{USAGE}").is_err()),
        Command::ReleaseInfo => {
            println!("{}", release_contract::RELEASE_CONTRACT_JSON);
            0
        }
        Command::InputLockDigest => {
            println!(
                "{}",
                daemon::production_inputs::production_inputs_lock_sha256()
            );
            0
        }
        Command::InstallSearchAdmission { manifest, campaign } => {
            install_search_admission(&manifest, &campaign)
        }
        Command::Search(operation) => search_lifecycle(&operation),
        Command::Gateway(GatewayMode::Serve { scan_bound, tools }) => {
            gateway_serve(scan_bound, tools.as_ref())
        }
        Command::Gateway(GatewayMode::Seed(statement)) => gateway_seed(&statement),
        Command::EraseRecord(erase) => erase_record(&erase),
        Command::Memory(order) => order_memory(&order),
        Command::ShowWorkspace(show) => show_workspace(&show),
        Command::ExportWorkspace(export) => export_workspace(&export),
        Command::ImportWorkspace(import) => import_workspace(&import),
        Command::BuildProfile => {
            println!(
                "{}",
                if cfg!(debug_assertions) {
                    "debug"
                } else {
                    "release"
                }
            );
            0
        }
        Command::Status => emit(cmd_status().with_data_root()),
        Command::Probe {
            payload_manifest_digest,
        } => emit(cmd_probe(payload_manifest_digest.as_deref())),
        Command::Start {
            payload_dir,
            payload_manifest_digest,
        } => {
            spawn::hear_of_the_answer();
            // A test holds `start` here, behind each function that runs ahead of `main`.
            #[cfg(feature = "test-support")]
            test_gate("EIDNARA_START_GATE");
            spawn::ignore_sigpipe();
            spawn::end_after(late_start_seconds());
            if let Some(refused) = refused_root("start") {
                return emit(refused);
            }
            match serve::read_launcher_envelope() {
                Ok(envelope) => emit(cmd_start(
                    payload_dir.as_deref(),
                    payload_manifest_digest.as_deref(),
                    envelope,
                )),
                Err(error) => {
                    // The result reason vocabulary is closed, so the cause goes to stderr.
                    bounded_line(error.message());
                    emit(envelope_failure_result("start", &error, unchanged_state()))
                }
            }
        }
        Command::Stop => emit(cmd_stop()),
        Command::Restart {
            payload_dir,
            payload_manifest_digest,
        } => {
            spawn::ignore_sigpipe();
            if let Some(refused) = refused_root("restart") {
                return emit(refused.with_effects(Effects::default()));
            }
            match serve::read_launcher_envelope() {
                Ok(envelope) => emit(cmd_restart(
                    payload_dir.as_deref(),
                    payload_manifest_digest.as_deref(),
                    envelope,
                )),
                Err(error) => {
                    bounded_line(error.message());
                    let state = unchanged_state();
                    emit(
                        envelope_failure_result("restart", &error, state).with_effects(Effects {
                            stop_committed: false,
                            start_committed: false,
                        }),
                    )
                }
            }
        }
        Command::Serve => match serve::run() {
            Ok(()) => 0,
            Err(message) => {
                serve::log_line(&message);
                1
            }
        },
    }
}

fn main() {
    std::process::exit(real_main());
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::Digest;

    /// The words are the ruled ones: a step for each cause that the wire document names, one for a cause that this build does
    /// not know, and none for `done`.
    #[test]
    fn a_pending_answer_has_a_next_step_by_its_cause() {
        let soon = "run the same command again in a few seconds";
        for (cause, step) in [
            ("claim_artifacts", soon),
            ("write_ahead_log", soon),
            ("records", "run the same command again to take what is left"),
            (
                "search_projection",
                "rebuild search as the README says, then run the same command again",
            ),
            ("a_later_cause", "run the same command again"),
        ] {
            let answer = serde_json::json!({"state": "pending", "cause": cause, "joined": []});
            assert_eq!(step_behind(&answer), Some(step), "{cause}");
        }
        let done = serde_json::json!({"state": "done", "joined": []});
        assert_eq!(step_behind(&done), None);
    }

    /// The wait for a free slot and the wait for the writer share one bound: a log whose queue is full and whose
    /// writer never ends holds an exit once, not twice. The slot, the lost line and the open ends stand for a stream
    /// that nobody reads.
    #[test]
    fn a_full_log_that_nobody_reads_holds_an_exit_for_one_bound() {
        let (queue, _unread) = std::sync::mpsc::sync_channel(0);
        let (_unended, written) = std::sync::mpsc::channel();
        let log = QueuedLog {
            queue,
            dropped: 1,
            written,
        };
        let began = Instant::now();
        log.finish(Duration::from_secs(1));
        let took = began.elapsed();
        assert!(
            (Duration::from_secs(1)..Duration::from_secs(2)).contains(&took),
            "{took:?}"
        );
    }

    /// The look names the type and the owner of the entry, and not the user who looks.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_look_reads_the_type_and_the_owner_of_the_entry() {
        use std::os::unix::fs::MetadataExt as _;
        let owner = std::fs::metadata("/usr").expect("a system directory").uid();
        let read = stands_at(Path::new("/usr")).expect("a look at it");
        assert!(read.contains(&format!("user id {owner},")), "{read}");
        let mut types = BTreeSet::new();
        for entry in ["/usr", "/proc/self/exe", "/proc/self/status", "/dev/null"] {
            let read = stands_at(Path::new(entry)).expect("a look at it");
            types.insert(read.split(" of ").next().expect("a type").to_owned());
        }
        assert_eq!(types.len(), 4, "{types:?}");
        assert_eq!(stands_at(Path::new("/usr/none")), None);
    }

    /// A generation's recorded inputs lock must be the launcher's own; a debug launcher also admits the marker of a
    /// payload staged without a manifest, and only with that payload's source marker.
    #[test]
    fn a_generation_of_another_inputs_lock_is_not_this_launchers() {
        let manifest =
            |inputs_lock: &str, source: &str| host_runtime::generation::GenerationManifest {
                schema: 1,
                target: "linux-x64-gnu".to_owned(),
                release_contract_sha256: release_contract::release_contract_sha256().to_owned(),
                inputs_lock_sha256: inputs_lock.to_owned(),
                source_payload_manifest_sha256: Some(source.to_owned()),
                files: Vec::new(),
            };
        let refused = Err("production inputs lock");
        let lock = daemon::production_inputs::production_inputs_lock_sha256();
        let source = "c".repeat(64);
        assert_eq!(
            generation_identity_matches(&manifest(lock, &source), "linux-x64-gnu"),
            Ok(())
        );
        assert_eq!(
            generation_identity_matches(&manifest(&"b".repeat(64), &source), "linux-x64-gnu"),
            refused
        );
        let mut another = manifest(lock, &source);
        assert_eq!(
            generation_identity_matches(&another, "linux-arm64-gnu"),
            Err("target")
        );
        another.release_contract_sha256 = "a".repeat(64);
        assert_eq!(
            generation_identity_matches(&another, "linux-x64-gnu"),
            Err("release contract")
        );
        let unqualified = host_runtime::generation::UNQUALIFIED_INPUTS_LOCK_SHA256;
        assert_eq!(
            generation_identity_matches(&manifest(unqualified, &source), "linux-x64-gnu"),
            refused
        );
        assert_eq!(
            generation_identity_matches(
                &manifest(unqualified, "unqualified-dev-manifest"),
                "linux-x64-gnu"
            ),
            if cfg!(debug_assertions) {
                Ok(())
            } else {
                refused
            }
        );
    }

    /// A start that joins brings a harness only where the running generation records this launcher's own inputs lock. The
    /// answer is read from the manifest alone, and a generation that the store does not hold is none of this launcher's.
    #[test]
    fn a_join_brings_a_harness_to_a_generation_of_its_own_inputs_lock_alone() {
        let root = tempfile::tempdir().expect("store root");
        let root_path = root.path().canonicalize().expect("canonical store root");
        let sources = tempfile::tempdir().expect("sources");
        let tool = sources.path().join("tool");
        std::fs::write(&tool, b"tool").expect("tool");
        let store = GenerationStore::open(Some(&root_path)).expect("store");
        let mut staged = BTreeSet::new();
        let mut stage = |inputs_lock: &str| {
            let digest = store
                .stage_and_promote(
                    &[SourceSpec {
                        rel_path: "payload/bin/tool".to_owned(),
                        source: tool.clone(),
                        executable: true,
                        expected_size: None,
                        expected_sha256: None,
                    }],
                    &StageMeta {
                        target: "linux-x64-gnu".to_owned(),
                        release_contract_sha256: release_contract::release_contract_sha256()
                            .to_owned(),
                        inputs_lock_sha256: inputs_lock.to_owned(),
                        source_payload_manifest_sha256: "c".repeat(64),
                    },
                    &staged,
                )
                .expect("stage");
            staged.insert(digest.clone());
            digest
        };
        let own = stage(daemon::production_inputs::production_inputs_lock_sha256());
        let other = stage(&"b".repeat(64));
        let brings = |digest: &str| generation_has_own_inputs(&store, digest, "linux-x64-gnu");
        assert!(brings(&own));
        assert!(!brings(&other), "a generation of another build");
        assert!(!brings(&"e".repeat(64)), "no such generation");
        assert!(!brings(""), "a record without a generation");
    }

    /// The daemon that a start authenticated is told from one that came in its place, and from one that starts or ends.
    #[test]
    fn a_probe_names_the_authenticated_daemon_only_while_it_runs() {
        use host_runtime::{LifecyclePhase, LifecycleRecord};
        let probe = |state, daemon_id: Option<&str>| LifecycleProbe {
            state,
            reason: "test",
            record: daemon_id.map(|daemon_id| LifecycleRecord {
                phase: LifecyclePhase::Running,
                launch_id: "00".repeat(16),
                daemon_id: daemon_id.to_owned(),
                payload_manifest_digest: "a".repeat(64),
                pid: 1,
                written_at_ms: 0,
            }),
            publication: None,
            instance_lock_free: false,
            lifetime_lock_free: false,
        };
        // Sixteen different bytes, so that no other order of them names the same daemon.
        let id = "0102030405060708090a0b0c0d0e0f10";
        let daemon = u128::from_be_bytes([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        assert!(runs_as(&probe(LifecycleState::Running, Some(id)), daemon));
        for (what, other) in [
            (
                "a successor",
                probe(LifecycleState::Running, Some(&"0b".repeat(16))),
            ),
            ("no record", probe(LifecycleState::Running, None)),
            ("one that starts", probe(LifecycleState::Starting, Some(id))),
            ("one that ends", probe(LifecycleState::Stopping, Some(id))),
            ("one that is gone", probe(LifecycleState::Stopped, Some(id))),
        ] {
            assert!(!runs_as(&other, daemon), "{what}");
        }
    }

    /// A demand against a running generation reads only the generation's `manifest.json`. It refuses a manifest
    /// whose bytes do not hash to the generation's digest, one that records another source digest or none, and one
    /// with an unknown schema, and it passes a staged file changed or removed after the launch. The full validation
    /// a launch runs refuses the changed file.
    #[test]
    fn a_demand_reads_the_running_generation_manifest_alone() {
        use host_runtime::generation::{GENERATION_MANIFEST_NAME, GENERATIONS_DIR_NAME};
        use std::os::unix::fs::PermissionsExt;

        let store_root = tempfile::tempdir().expect("store root");
        let store_root_path = store_root
            .path()
            .canonicalize()
            .expect("canonical store root");
        let sources = tempfile::tempdir().expect("sources");
        let model = sources.path().join("model");
        std::fs::write(&model, b"model-v1").expect("model");
        let expected = "c".repeat(64);
        let store = GenerationStore::open(Some(&store_root_path)).expect("store");
        let digest = store
            .stage_and_promote(
                &[SourceSpec {
                    rel_path: "payload/model/model.onnx".to_owned(),
                    source: model,
                    executable: false,
                    expected_size: None,
                    expected_sha256: None,
                }],
                &StageMeta {
                    target: "linux-x64-gnu".to_owned(),
                    release_contract_sha256: "a".repeat(64),
                    inputs_lock_sha256: "b".repeat(64),
                    source_payload_manifest_sha256: expected.clone(),
                },
                &BTreeSet::new(),
            )
            .expect("stage");
        assert_eq!(generation_staged_from(&store, &digest, &expected), Ok(()));
        assert_eq!(
            generation_staged_from(&store, &digest, &"d".repeat(64)),
            Err("native_payload_invalid"),
            "a generation staged from another payload manifest is refused"
        );
        assert_eq!(
            generation_staged_from(&store, &"e".repeat(64), &expected),
            Err("native_payload_invalid"),
            "a record naming no staged generation is refused"
        );

        // Canonical bytes that record a forged source digest replace the manifest under the original name.
        let generations = store.root().join(GENERATIONS_DIR_NAME);
        let manifest_path = generations.join(&digest).join(GENERATION_MANIFEST_NAME);
        let original = std::fs::read(&manifest_path).expect("manifest bytes");
        let forged_source = "f".repeat(64);
        let mut forged = store.manifest(&digest).expect("manifest");
        forged.source_payload_manifest_sha256 = Some(forged_source.clone());
        assert_ne!(
            forged.digest(),
            digest,
            "the forged bytes hash to another digest"
        );
        std::fs::write(&manifest_path, forged.canonical_bytes()).expect("rewrite the manifest");
        for source in [&forged_source, &expected] {
            assert_eq!(
                generation_staged_from(&store, &digest, source),
                Err("native_payload_invalid"),
                "a manifest whose bytes do not hash to the generation digest is refused"
            );
        }
        std::fs::write(&manifest_path, &original).expect("restore the manifest");
        assert_eq!(generation_staged_from(&store, &digest, &expected), Ok(()));

        let staged = generations.join(&digest).join("payload/model/model.onnx");
        assert!(
            store.validate(&digest).is_ok(),
            "the launch validation passes the intact tree"
        );
        std::fs::write(&staged, b"model-v2").expect("change the staged file in place");
        assert_eq!(
            generation_staged_from(&store, &digest, &expected),
            Ok(()),
            "a demand passes a staged file changed after the launch"
        );
        let refused = store
            .validate(&digest)
            .err()
            .expect("the launch validation refuses the changed file");
        assert!(
            matches!(
                refused,
                GenerationError::NativePayloadInvalid {
                    detail: "file hash diverges from the manifest"
                }
            ),
            "{refused:?}"
        );
        assert_eq!(generation_failure(&refused).1, "native_payload_invalid");
        std::fs::remove_file(&staged).expect("remove the staged file");
        assert_eq!(
            generation_staged_from(&store, &digest, &expected),
            Ok(()),
            "a demand passes a generation whose listed file is missing, so it needs none of the listed files"
        );
        // The restored file takes the stager's owner-only mode, so the cases below start from a valid tree.
        std::fs::write(&staged, b"model-v1").expect("restore the staged file");
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o600))
            .expect("staged file mode");

        // Each rewritten manifest names its directory by the digest of its own bytes over a valid tree, so only the
        // recorded source digest or the schema decides the answer.
        let mut manifest = store.manifest(&digest).expect("original manifest");
        let mut dir = generations.join(&digest);
        for (schema, source, reason) in [
            (1, None, "native_payload_invalid"),
            (7, Some(expected.clone()), "unsupported_state_schema"),
        ] {
            manifest.schema = schema;
            manifest.source_payload_manifest_sha256 = source;
            let id = manifest.digest();
            std::fs::write(
                dir.join(GENERATION_MANIFEST_NAME),
                manifest.canonical_bytes(),
            )
            .expect("rewrite the manifest");
            let next = generations.join(&id);
            std::fs::rename(&dir, &next).expect("name the generation by its digest");
            dir = next;
            if schema == 1 {
                assert_eq!(
                    store
                        .validate(&id)
                        .expect("the store accepts the tree")
                        .manifest,
                    manifest,
                    "the store reads a manifest that records no source digest"
                );
            }
            assert_eq!(
                generation_staged_from(&store, &id, &expected),
                Err(reason),
                "schema {schema}"
            );
        }
    }

    /// The launcher's real resolution exit records a full check only for an ordinary start.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_ordinary_start_records_its_generation_check_but_restart_does_not() {
        use host_runtime::generation::{
            DEFERRED_MODEL, DEFERRED_ORT, EMBEDDING_BUNDLE, SourceSpec,
        };

        let root = tempfile::tempdir().unwrap();
        let tx = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
        let store = GenerationStore::open(Some(root.path())).unwrap();
        let source = root.path().join("fixture");
        std::fs::write(&source, b"resolved as a descriptor, never executed").unwrap();
        let launcher = "payload/bin/eidnara-host";
        let files =
            [launcher, DEFERRED_MODEL, DEFERRED_ORT, EMBEDDING_BUNDLE].map(|path| SourceSpec {
                rel_path: path.into(),
                source: source.clone(),
                executable: path == launcher,
                expected_size: None,
                expected_sha256: None,
            });
        let digest = store
            .stage_and_promote(
                &files,
                &StageMeta {
                    target: "linux-x64-gnu".into(),
                    release_contract_sha256: "a".repeat(64),
                    inputs_lock_sha256: "b".repeat(64),
                    source_payload_manifest_sha256: "c".repeat(64),
                },
                &BTreeSet::new(),
            )
            .unwrap();
        let restart =
            resolved_launcher(&store, store.validate(&digest).unwrap(), &tx, false).unwrap();
        assert!(!restart.reused_check);
        assert!(store.validate_checked_start(&digest).is_none());
        let first = resolved_launcher(&store, store.validate(&digest).unwrap(), &tx, true).unwrap();
        assert!(
            !first.reused_check,
            "a miss preserves the child's full validation too"
        );
        let stamped = store.validate_checked_start(&digest).unwrap();
        let second = resolved_launcher(&store, stamped, &tx, true).unwrap();
        assert!(second.reused_check);
    }

    /// A start that uses the installed payload settles the selector ahead of the prune that acts on it, and the generation
    /// ahead of its use, with or without a prune. Where one of these syncs fails the start ends with the reason, and
    /// nothing behind it is done. A generation of another digest is not used, and neither is a damaged one.
    #[test]
    fn a_start_settles_the_selector_and_the_generation_ahead_of_its_use() {
        use host_runtime::generation::GENERATIONS_DIR_NAME;
        use rustix::io::Errno;
        use std::cell::RefCell;
        let Some(target) = build_target() else {
            return;
        };
        let root = tempfile::tempdir().expect("root");
        let root_path = root.path().canonicalize().expect("canonical root");
        let store = GenerationStore::open(Some(&root_path)).expect("store");
        let stage = |bytes: &[u8]| {
            let source = root_path.join("notices.txt");
            std::fs::write(&source, bytes).expect("source");
            let digest = store
                .stage_and_promote(
                    &[SourceSpec {
                        rel_path: "payload/notices.txt".to_owned(),
                        source,
                        executable: false,
                        expected_size: None,
                        expected_sha256: None,
                    }],
                    &StageMeta {
                        target: target.to_owned(),
                        release_contract_sha256: release_contract::release_contract_sha256()
                            .to_owned(),
                        inputs_lock_sha256: "b".repeat(64),
                        source_payload_manifest_sha256: "c".repeat(64),
                    },
                    &BTreeSet::new(),
                )
                .expect("stage");
            (
                store.root().join(GENERATIONS_DIR_NAME).join(&digest),
                digest,
            )
        };
        let (former, former_digest) = stage(b"former");
        let (installed, digest) = stage(b"notices");
        let transaction =
            LifecycleTransactionLock::acquire_exclusive(Some(&root_path)).expect("transaction");
        let settle =
            |reclaim: Option<&BTreeSet<String>>, expected: &str, fails: Option<(&str, Errno)>| {
                // Each step with whether the generation that `current` no longer names is still there.
                let steps = RefCell::new(Vec::new());
                let step = |event: String| {
                    let failure = fails.filter(|(at, _)| *at == event);
                    steps.borrow_mut().push((event, former.exists()));
                    failure.map_or(Ok(()), |(_, errno)| Err(errno))
                };
                let found = settle_installed(
                    &store,
                    reclaim,
                    Some(expected),
                    &transaction,
                    &mut |event| {
                        step(format!("{event:?}")).map_err(|_| GenerationError::InsufficientStorage)
                    },
                    &mut |event| step(format!("{event:?}")),
                    false,
                );
                (
                    found.map(|generation| generation.map(|generation| generation.digest)),
                    steps.into_inner(),
                )
            };
        let selector = |former: bool| {
            ["BeforeDirectorySync", "AfterDirectorySync"].map(|step| (step.to_owned(), former))
        };
        let generation = |former: bool| {
            ["BeforeGenerationsSync", "AfterGenerationsSync"].map(|step| (step.to_owned(), former))
        };
        let nothing = BTreeSet::new();

        assert_eq!(
            settle(None, &digest, None),
            (
                Ok(Some(digest.clone())),
                [selector(true), generation(true)].concat()
            )
        );
        for (count, at) in ["BeforeDirectorySync", "AfterDirectorySync"]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                settle(Some(&nothing), &digest, Some((at, Errno::NOSPC))),
                (
                    Err(("stopped", "insufficient_storage")),
                    selector(true)[..=count].to_vec()
                ),
                "{at}"
            );
            assert!(former.exists(), "nothing is pruned behind {at}");
        }
        for (errno, reason) in [
            (Errno::IO, "native_payload_invalid"),
            (Errno::NOSPC, "insufficient_storage"),
        ] {
            assert_eq!(
                settle(None, &digest, Some(("BeforeGenerationsSync", errno))),
                (
                    Err(("stopped", reason)),
                    [&selector(true)[..], &generation(true)[..1]].concat()
                )
            );
        }
        assert_eq!(
            settle(Some(&nothing), &digest, None),
            (
                Ok(Some(digest.clone())),
                [selector(true), generation(false)].concat()
            )
        );
        assert_eq!(
            settle(None, &former_digest, None),
            (Ok(None), selector(false).to_vec())
        );
        std::fs::write(installed.join("payload/notices.txt"), b"NOTICES").expect("damage");
        assert_eq!(
            settle(None, &digest, None),
            (Ok(None), selector(false).to_vec())
        );
    }

    #[test]
    fn phase_cap_override_only_widens() {
        let default = Duration::from_secs(10);
        assert_eq!(phase_cap_override(default, None), default);
        assert_eq!(phase_cap_override(default, Some("1")), default);
        assert_eq!(phase_cap_override(default, Some("9999")), default);
        assert_eq!(
            phase_cap_override(default, Some("30000")),
            Duration::from_secs(30)
        );
        assert_eq!(
            phase_cap_override(default, Some("999999999")),
            OUTER_AGGREGATE
        );
        assert_eq!(phase_cap_override(default, Some("0")), default);
        assert_eq!(phase_cap_override(default, Some("-5")), default);
        assert_eq!(phase_cap_override(default, Some("fast")), default);
    }

    #[test]
    fn transaction_lock_deadline_reserves_the_post_acquisition_budget() {
        let outer = Instant::now() + OUTER_AGGREGATE;
        let deadline = transaction_lock_deadline(outer);
        let reserved = outer.saturating_duration_since(deadline);
        // `phase_deadline` reads its own clock, so the reserve is compared with a small tolerance.
        let tolerance = Duration::from_millis(50);
        assert!(
            reserved + tolerance >= TRANSACTION_LOCK_RESERVE,
            "the lock wait must leave the settle and spawn/publication/auth budgets: reserved {reserved:?}"
        );
        assert!(
            reserved <= TRANSACTION_LOCK_RESERVE + tolerance,
            "the lock wait must not give up earlier than the reserve requires: reserved {reserved:?}"
        );
    }

    #[test]
    fn transaction_lock_deadline_keeps_the_reserve_when_outer_is_partly_spent() {
        // Work before the lock wait (for example `Runtime::new`) consumes aggregate time; the reserve is measured from `outer`, not from the call.
        let outer = Instant::now() + Duration::from_secs(50);
        let deadline = transaction_lock_deadline(outer);
        let reserved = outer.saturating_duration_since(deadline);
        let tolerance = Duration::from_millis(50);
        assert!(
            reserved + tolerance >= TRANSACTION_LOCK_RESERVE,
            "a partly spent aggregate must still leave the reserve: reserved {reserved:?}"
        );
    }

    #[test]
    fn transaction_lock_deadline_never_waits_past_outer() {
        let nearly_spent = Instant::now() + Duration::from_secs(1);
        assert!(transaction_lock_deadline(nearly_spent) <= nearly_spent);
        let spent = Instant::now() - Duration::from_secs(1);
        assert!(transaction_lock_deadline(spent) <= Instant::now());
    }

    #[cfg(debug_assertions)]
    #[test]
    fn lock_wait_override_only_shortens() {
        let default = Duration::from_secs(45);
        assert_eq!(lock_wait_override(default, None), default);
        assert_eq!(
            lock_wait_override(default, Some("200")),
            Duration::from_millis(200)
        );
        assert_eq!(lock_wait_override(default, Some("999999999")), default);
        assert_eq!(lock_wait_override(default, Some("0")), default);
        assert_eq!(lock_wait_override(default, Some("-5")), default);
        assert_eq!(lock_wait_override(default, Some("fast")), default);
    }

    #[test]
    fn publication_deadline_keeps_the_full_cap_after_a_committed_stop() {
        let cap = Duration::from_secs(10);
        let expired_outer = Instant::now() - Duration::from_secs(1);

        let before = Instant::now();
        let after_stop = publication_deadline(expired_outer, cap, true);
        assert!(
            after_stop >= before + cap - Duration::from_millis(50),
            "a committed stop must keep the full publication window even when `outer` has passed"
        );

        let fresh = publication_deadline(expired_outer, cap, false);
        assert!(
            fresh <= Instant::now(),
            "without a committed stop the aggregate deadline still bounds the wait"
        );

        let live_outer = Instant::now() + Duration::from_secs(60);
        let bounded = publication_deadline(live_outer, cap, false);
        assert!(
            bounded <= live_outer && bounded >= Instant::now() + cap - Duration::from_millis(50)
        );
    }

    #[test]
    fn a_cut_start_is_a_timeout_also_where_its_data_root_is_refused_by_then() {
        use serve::LauncherEnvelopeError::{TimedOut, Unreadable};

        let timeout = ("startup_timeout", Some("inspect_daemon_process"));
        let fault = ("internal_error", Some("report_bug"));
        for (command, error, observed, state, (reason, remediation)) in [
            ("start", TimedOut, "stopped", "stopped", timeout),
            ("start", TimedOut, "running", "running", timeout),
            ("start", TimedOut, "unavailable", "wedged", timeout),
            ("restart", TimedOut, "unavailable", "unavailable", fault),
            ("start", Unreadable(""), "unavailable", "unavailable", fault),
        ] {
            let result = envelope_failure_result(command, &error, observed);
            assert_eq!(
                (result.state, result.reason, result.remediation),
                (state, reason, remediation),
                "{command} {error:?} {observed}"
            );
        }
    }

    /// The words of a cut start's cause. The command gives its line on standard error 100 ms to be written, so the tests
    /// that run the command hold that line whole or absent.
    #[test]
    fn a_cut_start_names_its_cause_as_a_read_that_timed_out() {
        assert_eq!(
            serve::LauncherEnvelopeError::TimedOut.message(),
            "launcher envelope read timed out"
        );
    }

    /// Rejects one of the two errnos read as a fault of Eidnara's own, any other failure read as the file system's, and a
    /// refused call ahead of the `exec` read as a refused `exec`.
    #[test]
    fn an_exec_refused_for_permission_is_the_file_systems_fault_and_no_other_spawn_failure_is() {
        let failed = |errno: Option<i32>, at_exec: bool| {
            let reason = spawn_failure(&spawn::SpawnError {
                message: "no daemon",
                child_error: errno.map(std::io::Error::from_raw_os_error),
                at_exec,
            });
            (reason, remediation_for(reason))
        };
        let file_system = ("unsupported_filesystem", Some("set_data_directory"));
        let other = ("internal_error", Some("report_bug"));
        for errno in [libc::EACCES, libc::EPERM] {
            assert_eq!(failed(Some(errno), true), file_system);
            assert_eq!(failed(Some(errno), false), other);
        }
        for errno in [libc::ENOENT, libc::ENOEXEC, libc::ENOMEM, libc::EROFS] {
            assert_eq!(failed(Some(errno), true), other);
        }
        // The launcher's own side of the spawn has no errno of a child.
        assert_eq!(failed(None, false), other);
    }

    #[test]
    fn remediation_mapping_matches_release_contract() {
        let contract: serde_json::Value =
            serde_json::from_str(release_contract::RELEASE_CONTRACT_JSON).expect("contract");
        let reasons = &contract["cli"]["reasons"];
        // Reasons whose remediation comes from a subreason carry `remediation: null` in the contract and are not mapped here.
        let failing = reasons["failing_by_precedence"]
            .as_array()
            .expect("failing reasons")
            .iter()
            .filter(|entry| entry["remediation_from_subreason"] != serde_json::Value::Bool(true))
            .map(|entry| {
                (
                    entry["id"].as_str().expect("reason id"),
                    entry["remediation"].as_str(),
                )
            });
        let warn_remediations = reasons["warn_remediations"]
            .as_object()
            .expect("warn remediations");
        let non_failing = reasons["non_failing"]
            .as_array()
            .expect("non-failing reasons")
            .iter()
            .map(|id| {
                let id = id.as_str().expect("reason");
                (
                    id,
                    warn_remediations
                        .get(id)
                        .and_then(serde_json::Value::as_str),
                )
            });
        let mut contract_remediated = BTreeSet::new();
        for (id, expected) in failing.chain(non_failing) {
            let reason: &'static str = Box::leak(id.to_owned().into_boxed_str());
            assert_eq!(
                remediation_for(reason),
                expected,
                "remediation mismatch for {id}"
            );
            if expected.is_some() {
                contract_remediated.insert(id.to_owned());
            }
        }
        // Every `remediation_for` arm names a contract reason; the arms are listed here because the match cannot be enumerated at runtime.
        let arms = [
            "internal_error",
            "no_data_dir",
            "data_dir_too_long",
            "data_dir_insecure",
            "unsupported_filesystem",
            "unsupported_platform",
            "unsupported_install_layout",
            "unsupported_state_schema",
            "native_payload_invalid",
            "native_payload_missing",
            "insufficient_storage",
            "native_probe_unavailable",
            "wedged",
            "publication_invalid",
            "publication_stale",
            "publication_missing",
            "authentication_failed",
            CONNECTIONS_FULL,
            "shutdown_timeout",
            "startup_timeout",
            "unsupported_proof_version",
            "incompatible_control",
            "incompatible_daemon",
            "incompatible_module",
            "incompatible_epochs",
            "lifecycle_busy",
            "storage_starting",
            "kernel_starting",
            "local_embeddings_starting",
            "stopping",
            "starting",
            "storage_unavailable",
            "kernel_unavailable",
            "kernel_ingestion_fail_closed",
            "local_embeddings_degraded",
            "not_running",
            "kernel_capacity_warn",
            KERNEL_COMMIT_REFUSED,
            "harness_copy_unwritable",
            "harness_inputs_differ",
            "kernel_lagging",
            "host_status_unobserved",
        ];
        let mapped: BTreeSet<String> = arms
            .iter()
            .filter(|id| remediation_for(id).is_some())
            .map(|id| (*id).to_owned())
            .collect();
        assert_eq!(
            mapped.len(),
            arms.len(),
            "every listed arm has a remediation"
        );
        assert_eq!(
            mapped, contract_remediated,
            "the set of remediated reasons must match the contract exactly"
        );
        assert_eq!(remediation_for("harness_unavailable"), None);
    }

    /// A look that a file system stalls ends at its bound with nothing found, and the runtime that it was started under
    /// ends while the look is still held: a look on that runtime's own threads would hold the drop.
    #[test]
    fn a_stalled_look_ends_at_its_bound_and_holds_no_runtime() {
        let found = || Some(InstanceError::NoDataDir);
        let long = Duration::from_secs(30);
        assert!(look_within(long, found).is_some(), "the control");

        let (release, held) = std::sync::mpsc::channel::<()>();
        let runtime = Runtime::for_gateway().expect("a runtime").inner;
        let entered = runtime.enter();
        let (start, started) = std::sync::mpsc::channel();
        let stalled = move || {
            let _ = start.send(());
            let _ = held.recv_timeout(2 * long);
            found()
        };
        assert!(look_within(Duration::from_millis(50), stalled).is_none());
        started.recv_timeout(long).expect("the look has started");
        drop(entered);
        let (ended, end) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            drop(runtime);
            let _ = ended.send(());
        });
        let dropped = end.recv_timeout(long);
        drop(release);
        assert!(dropped.is_ok(), "the runtime waited for the stalled look");
    }

    /// What turns insecure behind a command's first look is refused by a later one, which knows the reason alone; the
    /// plugin's parser takes each of these reasons with one state and no other.
    #[test]
    fn a_root_refused_late_hides_the_state_seen_before() {
        let late = DaemonResult::new("restart", false, "running", "data_dir_insecure");
        assert_eq!(late.state, "unavailable");
        assert_eq!(late.remediation, Some("secure_data_directory"));
        let evidence = DaemonResult::new("restart", false, "running", "wedged");
        assert_eq!(evidence.state, "wedged");
        let other = DaemonResult::new("restart", false, "running", "native_payload_invalid");
        assert_eq!(other.state, "running");
    }

    #[test]
    fn harness_remediation_matches_release_contract_subreasons() {
        let contract: serde_json::Value =
            serde_json::from_str(release_contract::RELEASE_CONTRACT_JSON).expect("contract");
        let entries = contract["harness_unavailable"]["reasons_by_precedence"]
            .as_array()
            .expect("harness_unavailable subreasons");
        assert!(!entries.is_empty());
        for entry in entries {
            let id = entry["id"].as_str().expect("subreason id");
            assert_eq!(
                harness_remediation(id),
                entry["remediation"].as_str(),
                "remediation mismatch for {id}"
            );
        }
        assert_eq!(harness_remediation("not_a_subreason"), None);
    }

    #[test]
    fn local_module_versions_match_release_contract() {
        let contract: serde_json::Value =
            serde_json::from_str(release_contract::RELEASE_CONTRACT_JSON).expect("contract");
        let modules = &contract["versions"]["modules"];
        let versions = Versions::local();
        assert_eq!(
            versions.context.as_deref(),
            modules["context"]["version"].as_str()
        );
        assert_eq!(
            modules["context"]["version"].as_str(),
            Some(release_contract::RELEASE_VERSION),
            "the context module version is this crate's release version"
        );
        assert_eq!(
            versions.local_embeddings.as_deref(),
            modules["local_embeddings"]["version"].as_str()
        );
        assert_eq!(
            versions.model_execution.as_deref(),
            modules["model_execution"]["version"].as_str()
        );
        assert_eq!(versions.release, Some(release_contract::RELEASE_VERSION));
    }

    /// A runtime whose builder panics, as the runtime library's does where no thread can start, is the same error as
    /// one whose builder fails. The process test of status 3 runs the real builder under a descriptor limit.
    #[test]
    fn a_runtime_builder_that_panics_reads_as_a_failed_build() {
        let failed = Err("tokio runtime construction failed");
        let panicked = Runtime::built(|| panic!("OS can't spawn worker thread"));
        assert_eq!(panicked.map(|_| ()), failed);
        let refused = Runtime::built(|| Err(std::io::ErrorKind::WouldBlock.into()));
        assert_eq!(refused.map(|_| ()), failed);
        assert!(Runtime::new().is_ok());
    }

    /// The flag's reading of the arguments is the one of `parse_args`: each line that `real_main` serves as a gateway
    /// passes `names_serving_gateway`, and no line of another command does, the seeding mode's and the credential
    /// helper's among them. Behind the listed lines stand those of `gateway` with up to three words of `OPTIONS` and
    /// of a few values, so an option that the usage gains is compared with no line added; a spelling of two valued
    /// options, or one that is no word of `OPTIONS`, needs a line of its own.
    /// A line that is no command may pass only where it begins with `gateway`; it ends as a usage error. The program's
    /// name is longer than one read's buffer, and the reads are of one to three bytes and of a whole buffer, so each
    /// argument is cut at each of its bytes by some read. A line that ends inside an argument, and one behind which a
    /// read fails, name no serving gateway.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_flag_reads_a_serving_gateway_as_the_commands_parse_does() {
        let statement = r#"{"workspace":"ws","write":{"put":{"name":"n","memory":{"category":"FACT","summary":"s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}"#;
        let lines: &[&[&str]] = &[
            &["gateway"],
            &["gateway", "--scan-bound", "7"],
            &["gateway", "--tools", "{}"],
            &["gateway", "--tools", "{}", "--deadline-ms", "7"],
            &["gateway", "--tools", "{}", "--scan-bound", "7"],
            &[
                "gateway",
                "--tools",
                "{}",
                "--deadline-ms",
                "7",
                "--scan-bound",
                "7",
            ],
            &["gateway", "--seed", statement],
            &["gateway", "--help"],
            &["gateway", "-h"],
            &["gateway", "--scan-bound"],
            &["gateway", "--scan-bound", "0"],
            &["gateway", "--scan-bound", "7", "extra"],
            &["gateway", "--seed"],
            &["gateway", "extra"],
            &["gateway-"],
            &["gatewa"],
            &[],
            &[aws_helper::HELPER_ARG],
            &["serve"],
            &["start"],
            &["start", "--payload-dir", "gateway"],
            &["restart"],
            &["stop"],
            &["status"],
            &["probe"],
            &["release-info"],
            &["input-lock-digest"],
            &["build-profile"],
            &["install-search-admission", "gateway", "--scan-bound"],
            &["search", "status"],
            &["search", "gateway"],
            &[
                "workspace",
                "erase-record",
                "--workspace",
                "w",
                "--key",
                "k",
                "--operator",
                "o",
            ],
            &["--version"],
            &["--help"],
        ];
        let words = OPTIONS.into_iter().chain(["7", "0", statement, "extra"]);
        let words: Vec<&str> = words.collect();
        let (mut generated, mut last) = (Vec::new(), vec![vec!["gateway"]]);
        for _ in 0..3 {
            let mut longer = Vec::new();
            for line in &last {
                for word in &words {
                    longer.push([line.as_slice(), &[*word]].concat());
                }
            }
            generated.extend(longer.iter().cloned());
            last = longer;
        }
        let listed = lines.iter().map(|line| line.to_vec());
        let (mut served, mut others) = (0, 0);
        for (number, line) in listed.chain(generated).enumerate() {
            let args: Vec<_> = line.iter().map(std::ffi::OsString::from).collect();
            let parsed = parse_args(&args);
            // A mode that `gateway` gains later does not compile here until it is given its reading.
            let serving = match &parsed {
                Ok(Command::Gateway(mode)) => match mode {
                    GatewayMode::Serve {
                        scan_bound: _,
                        tools: _,
                    } => true,
                    GatewayMode::Seed(_) => false,
                },
                _ => false,
            };
            let mut kernel_line = vec![b'x'; gateway_pages::READ + 1];
            kernel_line.push(0);
            for argument in line.iter() {
                kernel_line.extend_from_slice(argument.as_bytes());
                kernel_line.push(0);
            }
            for step in [1, 2, 3, usize::MAX] {
                let mut left = kernel_line.as_slice();
                let read = |chunk: &mut [u8]| {
                    let limit = step.min(chunk.len());
                    left.read(&mut chunk[..limit]).ok()
                };
                let flagged = gateway_pages::names_serving_gateway(read);
                if parsed.is_ok() {
                    assert_eq!(flagged, serving, "{line:?} in reads of {step}");
                } else {
                    assert!(!flagged || line[0] == "gateway", "{line:?}");
                }
            }
            if number < lines.len() {
                served += usize::from(serving);
                others += usize::from(parsed.is_ok() && !serving);
            }
        }
        // The seeding statement and each other command parsed, so the listed lines held both readings.
        assert_eq!((served, others), (6, 18));
        // Each read gives one part whole; behind the last part the read fails.
        let flagged_behind = |parts: &[&[u8]]| {
            let mut parts = parts.iter();
            gateway_pages::names_serving_gateway(|chunk| {
                let now = parts.next()?;
                chunk[..now.len()].copy_from_slice(now);
                Some(now.len())
            })
        };
        let whole: &[u8] = b"x\0gateway\0";
        assert!(flagged_behind(&[whole, b""]));
        assert!(!flagged_behind(&[whole, b"--scan", b""]), "cut short");
        assert!(!flagged_behind(&[whole]), "a read that failed");
    }

    #[test]
    fn a_tool_modes_launch_takes_its_deadline_and_scan_bound() {
        let default = portable_gateway::DEFAULT_SCAN_BOUND;
        for (options, deadline_ms, bound) in [
            (&[][..], 5000, default),
            (&["--deadline-ms", "1", "--scan-bound", "7"], 1, 7),
            (&["--deadline-ms", "5000"], 5000, default),
            (&["--scan-bound", "7"], 5000, 7),
        ] {
            let args = [&["--tools", "b"], options].concat();
            let Ok(GatewayMode::Serve { scan_bound, tools }) = parse_gateway(&args) else {
                panic!("no launch: {options:?}");
            };
            assert_eq!(scan_bound, bound, "{options:?}");
            let expected = portable_gateway::ToolLaunch::new("b", deadline_ms);
            assert!(expected.is_some() && tools == expected, "{options:?}");
        }
    }

    #[test]
    fn parse_rejects_unknown_and_duplicate_input() {
        let os = |values: &[&str]| -> Vec<std::ffi::OsString> {
            values.iter().map(std::ffi::OsString::from).collect()
        };
        assert!(parse_args(&os(&["bogus"])).is_err());
        assert!(parse_args(&os(&["start", "extra"])).is_err());
        assert!(parse_args(&os(&["stop", "--payload-dir", "x"])).is_err());
        assert!(parse_args(&os(&["start", "--payload-dir"])).is_err());
        assert!(
            parse_args(&os(&[
                "start",
                "--payload-dir",
                "--payload-manifest-digest",
                &"a".repeat(64),
            ]))
            .is_err()
        );
        assert!(
            parse_args(&os(&[
                "start",
                "--payload-manifest-digest",
                "--payload-dir",
                "a"
            ]))
            .is_err()
        );
        assert!(parse_args(&os(&["start", "--payload-dir", "a", "--payload-dir", "b"])).is_err());
        assert!(parse_args(&os(&[])).is_err());
        assert!(matches!(
            parse_args(&os(&["start", "--payload-dir", "a"])),
            Ok(Command::Start {
                payload_dir: Some(_),
                payload_manifest_digest: None,
            })
        ));
        assert!(matches!(
            parse_args(&os(&[
                "start",
                "--payload-dir",
                "a",
                "--payload-manifest-digest",
                &"a".repeat(64),
            ])),
            Ok(Command::Start {
                payload_manifest_digest: Some(_),
                ..
            })
        ));
        assert!(matches!(
            parse_args(&os(&[
                "start",
                "--payload-manifest-digest",
                &"a".repeat(64),
            ])),
            Ok(Command::Start {
                payload_dir: None,
                payload_manifest_digest: Some(_),
            })
        ));
        assert!(matches!(parse_args(&os(&["status"])), Ok(Command::Status)));
        assert!(matches!(
            parse_args(&os(&["probe"])),
            Ok(Command::Probe {
                payload_manifest_digest: None
            })
        ));
        assert!(matches!(
            parse_args(&os(&[
                "probe",
                "--payload-manifest-digest",
                &"a".repeat(64),
            ])),
            Ok(Command::Probe {
                payload_manifest_digest: Some(_)
            })
        ));
        assert!(parse_args(&os(&["probe", "--payload-dir", "a"])).is_err());
        assert!(matches!(
            parse_args(&os(&["--version"])),
            Ok(Command::Version)
        ));
    }

    /// `OPTIONS` is what a refusal may repeat, so it holds each word of the usage that begins with a dash and no other.
    #[test]
    fn options_are_the_ones_the_usage_names() {
        let named: BTreeSet<&str> = USAGE
            .split(|c: char| c.is_whitespace() || "[]<>".contains(c))
            .filter(|word| word.starts_with('-'))
            .collect();
        assert_eq!(named, BTreeSet::from(OPTIONS));
    }

    /// I3: a refusal repeats a caller's word only where the whole word is one of the binary's options. The first table
    /// runs each command of the usage and an unknown word, and looks for the marked word alone; the two behind it
    /// compare the whole reason.
    #[test]
    fn no_refusal_repeats_a_word_that_is_not_an_option() {
        use std::os::unix::ffi::OsStringExt as _;
        let refused = |line: &[&str]| {
            // `!` stands for a byte outside UTF-8.
            let byte = |byte| if byte == b'!' { 0xff } else { byte };
            let os = |word: &&str| std::ffi::OsString::from_vec(word.bytes().map(byte).collect());
            parse_args(&line.iter().map(os).collect::<Vec<_>>()).err()
        };
        // The first word of every line of the usage; its notes give words that are no command.
        let commands = USAGE
            .lines()
            .filter_map(|line| line.split_whitespace().next());
        for command in commands.chain(["-h", "zebrine"]) {
            for tail in [
                "zebrine",
                "--zebrine",
                "--seed zebrine",
                "--seed=zebrine",
                "--payload-dir zebrine zebrine",
                "--payload-manifest-digest zebrine",
                "--scan-bound zebrine",
                "recover --authorization zebrine --authorization=zebrine",
                "abandon --operator zebrine --reason zebrine --reason=zebrine",
            ] {
                let line: Vec<&str> = [command].into_iter().chain(tail.split(' ')).collect();
                let reason = refused(&line);
                // `install-search-admission` takes any two of these words as its paths.
                let taken = command == "install-search-admission" && line.len() == 3;
                assert_eq!(reason.is_none(), taken, "{line:?}");
                let reason = reason.unwrap_or_default();
                assert!(!reason.contains("zebrine"), "{line:?}: {reason}");
            }
        }
        let digest = "a".repeat(64);
        for row in [
            "zebrine!: command is not valid UTF-8",
            "zebrine zebrine! zebrine: unknown command",
            "status zebrine!: argument is not valid UTF-8",
            "gateway zebrine!: argument is not valid UTF-8",
            "start --payload-dir --zebrine: --payload-dir requires a nonempty value",
            "start --payload-dir zebrine --payload-dir: duplicate --payload-dir",
            "start --payload-manifest-digest zebrine!: --payload-manifest-digest requires a UTF-8 value",
            "start --payload-manifest-digest --zebrine: --payload-manifest-digest requires a value",
            "start --payload-manifest-digest DIGEST --payload-manifest-digest zebrine: duplicate --payload-manifest-digest",
            "search recover --authorization zebrine --authorization: --authorization requires a value",
            "search recover --authorization zebrine --authorization zebrine: duplicate --authorization",
            "search abandon --operator zebrine: search requires --reason",
            // The words no line above holds; then a word of the usage that is no option, as the first word and as
            // an argument at each of the three refusals of one.
            "start --payload-dir: --payload-dir requires a value",
            "start --payload-manifest-digest zebrine: --payload-manifest-digest requires lowercase SHA-256",
            "gateway --scan-bound zebrine: --scan-bound requires a positive number of rows",
            "install-search-admission zebrine: install-search-admission takes a manifest and a campaign path",
            "recover: unknown command",
            "status serve: unexpected argument",
            "search recover status: unknown search argument",
            "search abandon gateway: unknown search argument",
        ] {
            let (line, reason) = row.split_once(": ").expect("a line and its reason");
            let line = line.replace("DIGEST", &digest);
            let line: Vec<&str> = line.split(' ').collect();
            assert_eq!(refused(&line).as_deref(), Some(reason), "{row}");
        }
        assert_eq!(refused(&[]).as_deref(), Some("missing command"));
        for option in OPTIONS {
            let named = format!("unexpected argument: {option}");
            assert_eq!(refused(&["status", option]), Some(named));
            for other in [
                format!("{option}=zebrine"),
                format!("{option} zebrine"),
                format!("{option}zebrine"),
                format!("zebrine {option}"),
                format!("{option} "),
                format!(" {option}"),
                option.to_uppercase(),
                option[..option.len() - 1].to_owned(),
                // No option either, and it holds no marked word: a number.
                "1".to_owned(),
            ] {
                for (ahead, reason) in [
                    ("", "unknown command"),
                    ("status", "unexpected argument"),
                    ("search recover", "unknown search argument"),
                    ("search abandon", "unknown search argument"),
                ] {
                    let line: Vec<&str> = ahead.split_whitespace().chain([&*other]).collect();
                    assert_eq!(refused(&line).as_deref(), Some(reason), "{line:?}");
                }
            }
        }
    }

    #[test]
    fn launcher_envelope_accepts_only_bounded_descriptors_and_credentials() {
        let mut envelope = serve::LauncherEnvelope::empty();
        envelope.opencode = Some(serve::HarnessCandidate {
            manifest_sha256: "ab".repeat(32),
            source_roots: std::collections::BTreeMap::from([(
                "opencode-install".to_owned(),
                PathBuf::from("/opt/opencode"),
            )]),
        });
        envelope
            .credentials
            .insert("ANTHROPIC_API_KEY".to_owned(), "secret".to_owned());
        assert_eq!(envelope.validate(), Ok(()));

        // Explicit Bedrock credentials are a supported row; the profile-based chain is not.
        envelope
            .credentials
            .insert("AWS_ACCESS_KEY_ID".to_owned(), "static".to_owned());
        assert_eq!(envelope.validate(), Ok(()));
        envelope.credentials.remove("AWS_ACCESS_KEY_ID");
        envelope
            .credentials
            .insert("AWS_PROFILE".to_owned(), "ambient".to_owned());
        assert_eq!(
            envelope.validate(),
            Err("credential source contains an unsupported variable")
        );
        envelope.credentials.remove("AWS_PROFILE");
        envelope
            .credentials
            .insert("ANTHROPIC_API_KEY".to_owned(), "x".repeat(16 * 1024 + 1));
        assert_eq!(
            envelope.validate(),
            Err("credential value exceeds its size cap")
        );
    }

    #[test]
    fn trusted_payload_manifest_binds_every_staged_file() {
        let payload = tempfile::tempdir().expect("payload");
        let store_root = tempfile::tempdir().expect("store");
        let launcher_path = payload.path().join("payload/bin/eidnara-host");
        let model_path = payload.path().join("payload/model/model.onnx");
        std::fs::create_dir_all(launcher_path.parent().expect("launcher parent")).expect("mkdir");
        std::fs::create_dir_all(model_path.parent().expect("model parent")).expect("mkdir");
        std::fs::write(&launcher_path, b"launcher").expect("launcher");
        std::fs::write(&model_path, b"model-v1").expect("model");
        let hash = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
        let Some(target) = build_target() else {
            return;
        };
        let package_name = match target {
            "linux-x64-gnu" => "@eidnara/host-linux-x64-gnu",
            _ => return,
        };
        let manifest = serde_json::json!({
            "schema": PAYLOAD_MANIFEST_SCHEMA,
            "release": {"id": "eidnara-host-release", "version": release_contract::RELEASE_VERSION},
            "release_contract_sha256": release_contract::release_contract_sha256(),
            "production_inputs_lock_sha256":
                daemon::production_inputs::production_inputs_lock_sha256(),
            "mode": "production",
            "package": {
                "name": package_name,
                "version": release_contract::RELEASE_VERSION,
                "target": target
            },
            "platform_floor": {"kernel_min": "4.18", "glibc_min": "2.28"},
            "local_embeddings": "certified_cpu",
            "launcher": "payload/bin/eidnara-host",
            "files": [
                {
                    "path": "payload/bin/eidnara-host",
                    "type": "file",
                    "size": 8,
                    "mode": "755",
                    "sha256": hash(b"launcher")
                },
                {
                    "path": "payload/model/model.onnx",
                    "type": "file",
                    "size": 8,
                    "mode": "644",
                    "sha256": hash(b"model-v1")
                }
            ]
        });
        let manifest_bytes = format!(
            "{}\n",
            serde_json::to_string_pretty(&manifest).expect("manifest")
        )
        .into_bytes();
        let manifest_digest = hash(
            manifest_bytes
                .strip_suffix(b"\n")
                .expect("trailing newline"),
        );
        std::fs::write(
            payload.path().join("payload-manifest.json"),
            &manifest_bytes,
        )
        .expect("manifest write");
        let sources =
            trusted_payload_sources(payload.path(), &manifest_digest).expect("trusted sources");
        std::fs::write(&model_path, b"model-v2").expect("mutate model");
        let store = GenerationStore::open(Some(store_root.path())).expect("store");
        let result = store.stage_and_promote(
            &sources.sources,
            &StageMeta {
                target: "linux-x64-gnu".to_owned(),
                release_contract_sha256: release_contract::release_contract_sha256().to_owned(),
                inputs_lock_sha256: sources.inputs_lock_sha256,
                source_payload_manifest_sha256: manifest_digest,
            },
            &BTreeSet::new(),
        );
        assert!(matches!(
            result,
            Err(GenerationError::NativePayloadInvalid { .. })
        ));
    }

    #[test]
    fn an_admission_input_that_is_a_fifo_is_refused_without_a_writer() {
        let dir = tempfile::tempdir().expect("tempdir");
        let fifo = dir.path().join("input");
        rustix::fs::mkfifoat(
            rustix::fs::CWD,
            &fifo,
            rustix::fs::Mode::from_raw_mode(0o600),
        )
        .expect("mkfifo");
        let read = std::thread::spawn(move || read_admission_input(&fifo));
        let started = Instant::now();
        while !read.is_finished() && started.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            read.is_finished(),
            "the read blocked on a FIFO without a writer"
        );
        assert!(read.join().expect("join").is_err());
    }

    #[test]
    fn install_search_admission_takes_exactly_two_paths() {
        let args = |values: &[&str]| -> Vec<std::ffi::OsString> {
            values.iter().map(std::ffi::OsString::from).collect()
        };
        assert!(matches!(
            parse_args(&args(&["install-search-admission", "m.json", "c.json"])),
            Ok(Command::InstallSearchAdmission { .. })
        ));
        for arity in [
            &["install-search-admission"][..],
            &["install-search-admission", "m.json"],
            &["install-search-admission", "a", "b", "c"],
        ] {
            assert!(parse_args(&args(arity)).is_err(), "{arity:?}");
        }
    }

    #[test]
    fn search_takes_one_operation_and_exactly_its_fields() {
        let args = |values: &[&str]| -> Vec<std::ffi::OsString> {
            values.iter().map(std::ffi::OsString::from).collect()
        };
        for (line, operation) in [
            (&["search", "status"][..], SearchOperation::Status),
            (&["search", "rebuild"], SearchOperation::Rebuild),
            (&["search", "disable"], SearchOperation::Disable),
            (
                &["search", "recover", "--authorization", "operator:ticket-1"],
                SearchOperation::Recover {
                    authorization_ref: "operator:ticket-1".to_owned(),
                },
            ),
            (
                &["search", "abandon", "--reason", "-lost", "--operator", "op"],
                SearchOperation::Abandon {
                    operator_id: "op".to_owned(),
                    reason: "-lost".to_owned(),
                },
            ),
        ] {
            match parse_args(&args(line)) {
                Ok(Command::Search(parsed)) => assert_eq!(parsed, operation, "{line:?}"),
                _ => panic!("{line:?} did not parse as a search operation"),
            }
        }
        for refused in [
            &["search"][..],
            &["search", "status", "extra"],
            &["search", "recover"],
            &["search", "recover", "--authorization"],
            &[
                "search",
                "recover",
                "--authorization",
                "a",
                "--authorization",
                "b",
            ],
            &["search", "abandon", "--operator", "op"],
            &[
                "search",
                "abandon",
                "--operator",
                "op",
                "--reason",
                "r",
                "--other",
                "x",
            ],
        ] {
            assert!(parse_args(&args(refused)).is_err(), "{refused:?}");
        }
        let body = SearchOperation::Abandon {
            operator_id: "op".to_owned(),
            reason: "lost".to_owned(),
        }
        .body(Path::new("/workspace/project"));
        assert_eq!(
            body,
            serde_json::json!({
                "method": "search.lifecycle.abandon",
                "session_id": SEARCH_OPERATOR_SESSION,
                "project_root": "/workspace/project",
                "operator_id": "op",
                "reason": "lost",
            })
        );
    }

    #[test]
    fn a_development_manifest_is_trusted_only_by_a_debug_build() {
        let Some("linux-x64-gnu") = build_target() else {
            return;
        };
        let payload = tempfile::tempdir().expect("payload");
        let launcher_path = payload.path().join("payload/bin/eidnara-host");
        std::fs::create_dir_all(launcher_path.parent().expect("launcher parent")).expect("mkdir");
        std::fs::write(&launcher_path, b"launcher").expect("launcher");
        let hash = |bytes: &[u8]| format!("{:x}", sha2::Sha256::digest(bytes));
        for (mode, trusted) in [
            ("development", cfg!(debug_assertions)),
            ("production", true),
            ("other", false),
        ] {
            let manifest = serde_json::json!({
                "schema": PAYLOAD_MANIFEST_SCHEMA,
                "release": {"id": "eidnara-host-release", "version": release_contract::RELEASE_VERSION},
                "release_contract_sha256": release_contract::release_contract_sha256(),
                "production_inputs_lock_sha256":
                    daemon::production_inputs::production_inputs_lock_sha256(),
                "mode": mode,
                "package": {
                    "name": "@eidnara/host-linux-x64-gnu",
                    "version": release_contract::RELEASE_VERSION,
                    "target": "linux-x64-gnu"
                },
                "platform_floor": {"kernel_min": "4.18", "glibc_min": "2.28"},
                "local_embeddings": "certified_cpu",
                "launcher": "payload/bin/eidnara-host",
                "files": [{
                    "path": "payload/bin/eidnara-host",
                    "type": "file",
                    "size": 8,
                    "mode": "755",
                    "sha256": hash(b"launcher")
                }]
            });
            let bytes = serde_json::to_vec(&manifest).expect("manifest");
            std::fs::write(payload.path().join("payload-manifest.json"), &bytes).expect("write");
            assert_eq!(
                trusted_payload_sources(payload.path(), &hash(&bytes)).is_ok(),
                trusted,
                "mode {mode}"
            );
        }
    }

    #[test]
    fn launcher_materialization_removes_source_paths_from_serve_envelope() {
        let root = tempfile::tempdir().expect("data root");
        let secret_source = "/private/package-cache/opencode";
        let mut envelope = serve::LauncherEnvelope::empty();
        envelope.opencode = Some(serve::HarnessCandidate {
            manifest_sha256: "ab".repeat(32),
            source_roots: std::collections::BTreeMap::from([(
                "runtime".to_owned(),
                PathBuf::from(secret_source),
            )]),
        });
        let startup = envelope
            .prepare(root.path().to_path_buf(), serve::SelectionMode::Fresh)
            .expect("prepare isolated envelope")
            .to_startup("cd".repeat(32));
        assert!(matches!(
            startup.opencode,
            Some(serve::HarnessSnapshot::Unavailable {
                reason: serve::HarnessUnavailableReason::DescriptorInvalid
            })
        ));
        let serialized = serde_json::to_string(&startup).expect("serialize startup");
        assert!(!serialized.contains(secret_source));
        assert!(!serialized.contains("source_roots"));

        let ready = serve::StartupEnvelope {
            schema: serve::STARTUP_ENVELOPE_SCHEMA,
            data_dir: root.path().to_path_buf(),
            payload_manifest_digest: "cd".repeat(32),
            opencode: Some(serve::HarnessSnapshot::Ready {
                manifest_sha256: "ef".repeat(32),
            }),
            pi: None,
            credentials: std::collections::BTreeMap::new(),
            aws_source: None,
            bedrock: Default::default(),
            network: Default::default(),
        };
        let ready_json = serde_json::to_value(ready).expect("serialize ready startup");
        assert_eq!(
            ready_json["opencode"],
            serde_json::json!({
                "state": "ready",
                "manifest_sha256": "ef".repeat(32),
            })
        );
        assert!(ready_json.get("source_roots").is_none());
    }

    #[test]
    fn daemon_version_check_applies_contract_range_and_typescript_shape_rule() {
        for accepted in ["eidnara-host/0.1.0", "eidnara-host/0.1.9"] {
            assert!(daemon_version_compatible(accepted), "{accepted}");
        }
        for rejected in [
            "eidnara-host/0.2.0",
            "eidnara-host/0.0.9",
            "other/0.1.0",
            "eidnara-host/1",
            "eidnara-host/+0.1.0",
            "eidnara-host/0.+1.0",
            "eidnara-host/0.1.+0",
            "eidnara-host/0..0",
            "eidnara-host/0.1.",
            "eidnara-host/-0.1.0",
            "eidnara-host/ 0.1.0",
            "eidnara-host/0.1.0 ",
            "eidnara-host/0.1.0-rc1",
            "eidnara-host/0.1.0.0",
            "eidnara-host/0.01.0",
            "eidnara-host/00.1.0",
            "eidnara-host/0.1.00",
            "eidnara-host/01.2.3",
        ] {
            assert!(!daemon_version_compatible(rejected), "{rejected}");
        }
    }

    #[test]
    fn status_verdict_applies_the_daemon_range_to_a_running_publication() {
        let running = |daemon_ver: Option<&str>| LifecycleProbe {
            state: LifecycleState::Running,
            reason: "running",
            record: None,
            publication: daemon_ver.map(|daemon_ver| host_runtime::PublicationSummary {
                daemon_id: "00".repeat(16),
                daemon_ver: daemon_ver.to_owned(),
                wire_digest: Some(host_runtime::wire_digest().to_owned()),
                pid: 1,
                setup_socket: "setup.sock".to_owned(),
            }),
            instance_lock_free: false,
            lifetime_lock_free: false,
        };

        assert_eq!(
            probe_verdict(&running(Some("eidnara-host/0.1.0"))),
            (true, "healthy")
        );
        // Below `min_inclusive`, above `max_exclusive`, and a malformed version all withhold `ok`.
        assert_eq!(
            probe_verdict(&running(Some("eidnara-host/0.0.9"))),
            (false, "incompatible_daemon")
        );
        assert_eq!(
            probe_verdict(&running(Some("eidnara-host/0.2.0"))),
            (false, "incompatible_daemon")
        );
        assert_eq!(
            probe_verdict(&running(Some("other/0.1.0"))),
            (false, "incompatible_daemon")
        );
        // A running incarnation whose publication has not been read yet keeps the state verdict.
        assert_eq!(probe_verdict(&running(None)), (true, "healthy"));
        assert_eq!(
            remediation_for("incompatible_daemon"),
            Some("align_versions")
        );

        let mut stopped = running(None);
        stopped.state = LifecycleState::Stopped;
        assert_eq!(probe_verdict(&stopped), (false, "not_running"));
    }

    #[test]
    fn publication_check_follows_the_authentication_verdict() {
        let check = |state: &'static str, reason: &'static str| {
            let result = DaemonResult::new("start", false, state, reason).finish();
            let publication = result
                .checks
                .iter()
                .find(|check| check.id == "lifecycle.publication")
                .expect("publication check");
            (
                publication.status,
                publication.reason,
                publication.remediation,
            )
        };
        assert_eq!(
            check("running", AUTHENTICATION_FAILED),
            (
                "fail",
                AUTHENTICATION_FAILED,
                Some("inspect_daemon_process")
            )
        );
        assert_eq!(check("running", "healthy"), ("pass", "healthy", None));
        assert_eq!(
            check("running", "incompatible_daemon"),
            ("pass", "healthy", None)
        );
        assert_eq!(
            check("wedged", "wedged"),
            ("fail", "wedged", Some("inspect_daemon_process"))
        );
        assert_eq!(check("stopped", "not_running"), ("skip", "healthy", None));
        // A daemon that gave the handshake no answer fails the check with the command's timeout; an authenticated stop
        // whose commit is uncertain answers the same pair and passes it.
        let publication_verdict = |result: DaemonResult| {
            let result = result.finish();
            let publication = result
                .checks
                .iter()
                .find(|check| check.id == "lifecycle.publication")
                .expect("publication check");
            (result.state, publication.status, publication.reason)
        };
        for (command, reason) in [
            ("start", "startup_timeout"),
            ("restart", "shutdown_timeout"),
        ] {
            assert_eq!(
                publication_verdict(DaemonResult::unanswered(command, reason)),
                ("running", "fail", reason)
            );
        }
        assert_eq!(
            publication_verdict(DaemonResult::stop_failed(
                "stop",
                false,
                "running",
                "shutdown_timeout"
            )),
            ("running", "fail", "shutdown_timeout")
        );
        assert_eq!(
            publication_verdict(DaemonResult::stop_failed(
                "stop",
                true,
                "running",
                "shutdown_timeout"
            )),
            ("running", "pass", "healthy")
        );
        // Other stop failures with no stop committed keep the check passing.
        for reason in ["lifecycle_busy", "internal_error"] {
            assert_eq!(
                publication_verdict(DaemonResult::stop_failed("stop", false, "running", reason)),
                ("running", "pass", "healthy")
            );
        }
    }

    /// The two connect helpers at a publication whose setup socket takes the dial and answers nothing. A connect that
    /// the command's own deadline cuts short, ahead of the client's 2 s handshake bound, reads as no answer in both;
    /// a budget already spent and a dial that fails read as they did before this change. A helper that reads only the
    /// client's `handshake_timeout` as no answer, or a spent budget or a failed dial as one, fails here.
    #[test]
    fn a_connect_that_the_commands_own_deadline_cuts_short_reads_as_no_answer() {
        use std::os::unix::fs::DirBuilderExt;
        let root = tempfile::tempdir().expect("root");
        // Discovery reads a publication only from a directory that is its owner's alone.
        let dir = root.path().join("run");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .expect("dir");
        let socket = dir.join("setup.sock");
        let silent = std::os::unix::net::UnixListener::bind(&socket).expect("listener");
        let publication = dir.join("connection.json");
        let info = ConnectionInfo {
            setup_socket: socket.to_str().expect("socket path").to_owned(),
            key: vec![7; host_runtime::KEY_LEN],
            daemon_id: [7; host_runtime::DAEMON_ID_LEN],
            pid: std::process::id(),
            daemon_ver: release_contract::DAEMON_VERSION.to_owned(),
            wire_digest: Some(host_runtime::wire_digest().to_owned()),
        };
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&publication)
            .and_then(|mut file| file.write_all(&serde_json::to_vec(&info).expect("JSON")))
            .expect("the publication is written");
        let runtime = Runtime::new().expect("runtime");
        let own = Duration::from_millis(200);

        let asked = Instant::now();
        assert_eq!(
            runtime.authenticate(&publication, asked + own, None),
            Err(Unconnected::Unanswered)
        );
        assert_eq!(
            runtime.shutdown(&publication, Instant::now() + own),
            Err(SHUTDOWN_UNANSWERED)
        );
        let waited = asked.elapsed();
        assert!(
            waited >= 2 * own && waited < host_runtime::CLIENT_HANDSHAKE_TIMEOUT,
            "the command's deadline ended neither connect: {waited:?}"
        );

        assert_eq!(
            runtime.authenticate(&publication, Instant::now(), None),
            Err(Unconnected::Failed)
        );
        assert_eq!(
            runtime.shutdown(&publication, Instant::now()),
            Err(SHUTDOWN_FAILED)
        );
        drop(silent);
        std::fs::remove_file(&socket).expect("the setup socket is removed");
        let ample = || Instant::now() + SPAWN_PUBLICATION_AUTH;
        assert_eq!(
            runtime.authenticate(&publication, ample(), None),
            Err(Unconnected::Failed)
        );
        assert_eq!(
            runtime.shutdown(&publication, ample()),
            Err(SHUTDOWN_AUTHENTICATION_FAILED)
        );
    }

    #[test]
    fn version_floor_compares_the_leading_major_minor() {
        assert_eq!(
            version_at_least("6.12.103-127.188.amzn2023.x86_64", "4.18"),
            Some(true)
        );
        assert_eq!(
            version_at_least("4.18.0-553.el8_10.x86_64", "4.18"),
            Some(true)
        );
        assert_eq!(version_at_least("4.17.9", "4.18"), Some(false));
        assert_eq!(version_at_least("3.99.0", "4.18"), Some(false));
        assert_eq!(version_at_least("5.4", "4.18"), Some(true));
        assert_eq!(version_at_least("6.12-rc1", "4.18"), Some(true));
        assert_eq!(version_at_least("2.34", "2.28"), Some(true));
        assert_eq!(version_at_least("2.28", "2.28"), Some(true));
        assert_eq!(version_at_least("2.27", "2.28"), Some(false));
        assert_eq!(version_at_least("2.4", "2.28"), Some(false));
        assert_eq!(version_at_least("", "4.18"), None);
        assert_eq!(version_at_least("6", "4.18"), None);
        assert_eq!(version_at_least("kernel", "4.18"), None);
        assert_eq!(version_at_least("6.12", "x.y"), None);
    }

    #[test]
    fn platform_floor_gate_reads_the_contract_and_fails_closed() {
        let floor = platform_floor("linux-x64-gnu");
        assert_eq!(floor.kernel_min, "4.18");
        assert_eq!(floor.glibc_min, "2.28");
        assert!(floor.procfs_self_fd_exec);

        let host = |kernel: Option<&str>, glibc: Option<&str>, procfs: bool| HostPlatform {
            kernel_release: kernel.map(str::to_owned),
            glibc_version: glibc.map(str::to_owned),
            procfs_self_fd: procfs,
        };
        assert!(host_meets_platform_floor(
            &floor,
            &host(Some("6.12.103-127.amzn2023.x86_64"), Some("2.34"), true)
        ));
        assert!(host_meets_platform_floor(
            &floor,
            &host(Some("4.18.0-553.el8"), Some("2.28"), true)
        ));
        // Each floor component fails closed on its own, including a failed observation.
        assert!(!host_meets_platform_floor(
            &floor,
            &host(Some("4.15.0-1051-aws"), Some("2.34"), true)
        ));
        assert!(!host_meets_platform_floor(
            &floor,
            &host(Some("6.12.0"), Some("2.17"), true)
        ));
        assert!(!host_meets_platform_floor(
            &floor,
            &host(Some("6.12.0"), Some("2.34"), false)
        ));
        assert!(!host_meets_platform_floor(
            &floor,
            &host(None, Some("2.34"), true)
        ));
        assert!(!host_meets_platform_floor(
            &floor,
            &host(Some("6.12.0"), None, true)
        ));

        let mut relaxed = platform_floor("linux-x64-gnu");
        relaxed.procfs_self_fd_exec = false;
        assert!(host_meets_platform_floor(
            &relaxed,
            &host(Some("6.12.0"), Some("2.34"), false)
        ));
    }

    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    #[test]
    fn the_test_host_meets_the_declared_floor() {
        let observed = observe_host_platform();
        assert!(
            observed.kernel_release.is_some(),
            "kernel release is readable"
        );
        assert!(
            observed.glibc_version.is_some(),
            "glibc version is readable"
        );
        assert!(observed.procfs_self_fd, "procfs self links resolve");
        assert_eq!(supported_target(), Ok("linux-x64-gnu"));
    }

    /// Each storage state is read beside each kernel block and with no block, and each block with no `storage_state`: a
    /// member that is `None` here is missing from the reply. A `storage_state` that is none of the wire's three adds no
    /// check of its own, which no test host can send. A reader that needs both members, that ends at a storage warning,
    /// that fails on each state but `ready` and `starting`, that takes a refused commit beside an open store alone, that
    /// reads `store_unsupported` beside another state than `ready`, that fails an unavailable block with no reason, or
    /// that reads the latch ahead of `store_unsupported`, fails here. Not every pair is one that today's daemon sends.
    #[test]
    fn each_storage_state_and_each_kernel_block_is_read_beside_the_other_and_alone() {
        use serde_json::json;
        let unusable = ("readiness.kernel", "fail", "kernel_unavailable");
        let latch = ("readiness.kernel", "fail", "kernel_ingestion_fail_closed");
        let refused = (
            "readiness.kernel",
            "warn",
            "kernel_commit_refused_for_storage",
        );
        let did_not_open = ("readiness.storage", "fail", "storage_unavailable");
        let opening = ("readiness.storage", "warn", "storage_starting");
        let states = [
            (Some(json!("unavailable")), Some(did_not_open)),
            (Some(json!("starting")), Some(opening)),
            (Some(json!("ready")), None),
            (None, None),
            (Some(json!("recovering")), None),
            (Some(json!("")), None),
            (Some(json!(false)), None),
            (Some(json!(null)), None),
        ];
        // The block, its finding beside an open first store, and its finding beside any other state or none.
        let blocks = [
            (None, None, None),
            (Some(json!({"kernel_state": "starting"})), None, None),
            (Some(json!({"kernel_state": "ready"})), None, None),
            (Some(json!({"kernel_state": "unavailable"})), None, None),
            (
                Some(
                    json!({"kernel_state": "unavailable", "unavailable_reason": "store_unavailable"}),
                ),
                None,
                None,
            ),
            (
                Some(
                    json!({"kernel_state": "unavailable", "unavailable_reason": "store_unsupported"}),
                ),
                Some(unusable),
                None,
            ),
            // The release contract's failing reasons name `kernel_unavailable` ahead of the latch's.
            (
                Some(json!({
                    "kernel_state": "unavailable",
                    "unavailable_reason": "store_unsupported",
                    "artifact_ingestion_fail_closed": true,
                })),
                Some(unusable),
                Some(latch),
            ),
            (
                Some(json!({"kernel_state": "ready", "artifact_ingestion_fail_closed": true})),
                Some(latch),
                Some(latch),
            ),
            (
                Some(json!({"kernel_state": "ready", "commit_refused_for_storage": true})),
                Some(refused),
                Some(refused),
            ),
        ];
        for (state, storage) in &states {
            for (block, beside_ready, elsewhere) in &blocks {
                let mut context = json!({});
                if let Some(state) = state {
                    context["storage_state"] = state.clone();
                }
                if let Some(block) = block {
                    context["kernel"] = block.clone();
                }
                let kernel = if *state == Some(json!("ready")) {
                    beside_ready
                } else {
                    elsewhere
                };
                let expected: Vec<_> = storage.iter().chain(kernel).copied().collect();
                assert_eq!(readiness_findings(&context), expected, "{context}");
            }
        }
    }
}
