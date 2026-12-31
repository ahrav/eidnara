//!
//! OpenCode and Pi use this runner to prevent their subprocess-security behavior from diverging.
//! The runner does not invoke a shell and uses a dedicated Unix process group.
//! The runner uses a dedicated Unix process group as the cancellation unit and snapshots the daemon-startup environment.
//! The runner removes host launch-identity variables from its environment snapshot and delivers prompts over stdin.
//! The runner creates temp directories and files with `0700` and `0600` permissions and drains stdout and stderr concurrently with bounded buffers.
//! On timeout, the runner terminates the process group gracefully, then escalates to `SIGKILL`.
//! The runner reaps the process-group leader before reporting completion, or reports that it could not prove the teardown, and emits only redacted structural diagnostics.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use rustix::io::Errno;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use super::backend::{
    BackendError, BackendEvent, BackendTerminal, ChildRelease, EXIT_STATUS_DETAIL, ErrorClass,
    EventSink, HARNESS_UNAVAILABLE_DETAIL, Harness, SinkStatus, TIMED_OUT_DETAIL,
};
use super::network::NetworkSettings;

/// Every child environment excludes the host launch-identity variables.
/// A harness child inheriting these variables could reconnect to the daemon as the supervised module.
pub const HOST_LAUNCH_IDENTITY_VARS: [&str; 2] = [
    crate::wire::EIDNARA_MODULE_ID_ENV,
    crate::wire::EIDNARA_LAUNCH_NONCE_ENV,
];

/// `EnvSnapshot` preserves an immutable copy of the daemon-startup environment.
/// `EnvSnapshot` treats provider credentials and user configuration as trusted inputs.
/// Capture removes host launch-identity variables so later environment composition cannot reintroduce them.
///
/// The `Arc` lets per-run `execute` clones and the Pi provider fallback share the environment allocation.
#[derive(Clone)]
pub struct EnvSnapshot {
    vars: Arc<[(OsString, OsString)]>,
    /// The user's network settings, which go to a child beside its credential row and decide
    /// nothing about it.
    network: Arc<NetworkSettings>,
}

/// This cap rejects credential values larger than 16 KiB.
pub const CREDENTIAL_VALUE_CAP_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialRowError {
    ProviderUnsupported,
    CredentialMissing,
    CredentialValueTooLarge,
}

impl CredentialRowError {
    pub fn subreason(self) -> &'static str {
        match self {
            Self::ProviderUnsupported => "provider_unsupported",
            Self::CredentialMissing => "credential_missing",
            Self::CredentialValueTooLarge => "credential_value_too_large",
        }
    }
}

/// All provider canonicalization resolves through this function so aliases accepted during row selection remain accepted with the same canonical name during fingerprint derivation and send-time verification.
pub fn canonical_provider(
    harness: &str,
    provider: &str,
) -> Result<&'static str, CredentialRowError> {
    match (harness, provider) {
        ("pi", "google-antigravity") => Ok("google"),
        ("pi", "openai-codex") => Ok("openai"),
        ("opencode" | "pi", "anthropic") => Ok("anthropic"),
        ("opencode" | "pi", "google") => Ok("google"),
        ("opencode" | "pi", "openai") => Ok("openai"),
        ("opencode" | "pi", "amazon-bedrock") => Ok("amazon-bedrock"),
        _ => Err(CredentialRowError::ProviderUnsupported),
    }
}

/// The variables one canonical provider's credential row is built from, in row order, mirrored
/// by `PROVIDER_ROWS` in `packages/opencode-plugin/src/shared/host-client/credential-fingerprint.ts`.
/// Every variable in `order` must be present and non-empty unless it is listed in `optional`,
/// which joins the row only when present and non-empty, so a static Bedrock key pair and an STS
/// session triple each form one row without the ambient credential chain or profile files.
struct ProviderRowSpec {
    order: &'static [&'static str],
    optional: &'static [&'static str],
    mechanism: CredentialMechanism,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialMechanism {
    DirectApiKey,
    /// `StaticCredentials` uses explicit AWS credentials and a region; an STS session token is optional.
    StaticCredentials,
}

pub const CREDENTIAL_VARIABLES: [&str; 7] = [
    "ANTHROPIC_API_KEY",
    "GEMINI_API_KEY",
    "OPENAI_API_KEY",
    "AWS_ACCESS_KEY_ID",
    "AWS_SECRET_ACCESS_KEY",
    "AWS_SESSION_TOKEN",
    "AWS_REGION",
];

pub fn credential_variable_mechanism(variable: &str) -> Option<CredentialMechanism> {
    EnvSnapshot::SUPPORTED_PROVIDERS
        .iter()
        .filter_map(|provider| provider_row_spec(provider))
        .find(|spec| spec.order.contains(&variable))
        .map(|spec| spec.mechanism)
}

fn provider_row_spec(canonical: &str) -> Option<ProviderRowSpec> {
    match canonical {
        "anthropic" => Some(ProviderRowSpec {
            order: &["ANTHROPIC_API_KEY"],
            optional: &[],
            mechanism: CredentialMechanism::DirectApiKey,
        }),
        "google" => Some(ProviderRowSpec {
            order: &["GEMINI_API_KEY"],
            optional: &[],
            mechanism: CredentialMechanism::DirectApiKey,
        }),
        "openai" => Some(ProviderRowSpec {
            order: &["OPENAI_API_KEY"],
            optional: &[],
            mechanism: CredentialMechanism::DirectApiKey,
        }),
        // Explicit static or session credentials plus the region the SDK needs; `AWS_PROFILE`
        // and the shared credential files stay forbidden, so no ambient chain is consulted.
        "amazon-bedrock" => Some(ProviderRowSpec {
            order: &[
                "AWS_ACCESS_KEY_ID",
                "AWS_SECRET_ACCESS_KEY",
                "AWS_SESSION_TOKEN",
                "AWS_REGION",
            ],
            optional: &["AWS_SESSION_TOKEN"],
            mechanism: CredentialMechanism::StaticCredentials,
        }),
        _ => None,
    }
}

impl EnvSnapshot {
    /// The constructor builds a bounded snapshot from explicit startup variables.
    /// Each variable is charged its string bytes plus `ENV_ENTRY_OVERHEAD_BYTES`, so many short variables cannot bypass the ceiling through per-entry container overhead.
    ///
    ///
    /// [`ENV_ENTRY_OVERHEAD_BYTES`]: super::config::ENV_ENTRY_OVERHEAD_BYTES
    /// [`MAX_ENV_SNAPSHOT_BYTES`]: super::config::MAX_ENV_SNAPSHOT_BYTES
    pub fn capture_from(vars: impl IntoIterator<Item = (OsString, OsString)>) -> io::Result<Self> {
        let snapshot = Self::from_vars(vars);
        let bytes: usize = snapshot
            .vars
            .iter()
            .map(|(name, value)| {
                name.as_os_str().len()
                    + value.as_os_str().len()
                    + 2
                    + super::config::ENV_ENTRY_OVERHEAD_BYTES
            })
            .sum();
        if bytes > super::config::MAX_ENV_SNAPSHOT_BYTES {
            return Err(io::Error::other(format!(
                "startup environment charges {bytes} bytes ({} variables), \
                 over the {} byte snapshot ceiling",
                snapshot.vars.len(),
                super::config::MAX_ENV_SNAPSHOT_BYTES
            )));
        }
        Ok(snapshot)
    }

    /// Snapshots exclude `EIDNARA_MODULE_ID` and `EIDNARA_LAUNCH_NONCE` regardless of construction path.
    /// Private because it skips the size bound; `capture_from` is the only constructor, so every snapshot the component retains is charged against `MAX_ENV_SNAPSHOT_BYTES`.
    fn from_vars(vars: impl IntoIterator<Item = (OsString, OsString)>) -> Self {
        let vars = vars
            .into_iter()
            .filter(|(name, _)| {
                !HOST_LAUNCH_IDENTITY_VARS
                    .iter()
                    .any(|identity| OsStr::new(identity) == name.as_os_str())
            })
            .collect::<Vec<_>>()
            .into();
        Self {
            vars,
            network: Arc::default(),
        }
    }

    /// The snapshot with the network settings that [`Self::network`] gives.
    #[must_use]
    pub fn with_network(mut self, network: Arc<NetworkSettings>) -> Self {
        self.network = network;
        self
    }

    /// The network settings every model child gets, whatever its provider.
    pub fn network(&self) -> &NetworkSettings {
        &self.network
    }

    pub fn vars(&self) -> &[(OsString, OsString)] {
        &self.vars
    }

    /// No ambient loader, proxy, cloud-chain, package manager, HOME/XDG, PATH, or unrelated provider variable survives. A proxy that the user set is in [`Self::network`].
    pub fn provider_row(
        &self,
        harness: &str,
        provider: &str,
    ) -> Result<Vec<(OsString, OsString)>, CredentialRowError> {
        let canonical = canonical_provider(harness, provider)?;
        let spec = provider_row_spec(canonical).ok_or(CredentialRowError::ProviderUnsupported)?;
        let lookup = |variable: &str| -> Result<Option<(OsString, OsString)>, CredentialRowError> {
            let Some((name, value)) = self
                .vars
                .iter()
                .find(|(name, _)| name.as_os_str() == OsStr::new(variable))
            else {
                return Ok(None);
            };
            if value.is_empty() {
                return Ok(None);
            }
            if value.len() > CREDENTIAL_VALUE_CAP_BYTES {
                return Err(CredentialRowError::CredentialValueTooLarge);
            }
            Ok(Some((name.clone(), value.clone())))
        };
        let mut row = Vec::with_capacity(spec.order.len());
        for variable in spec.order {
            match lookup(variable)? {
                Some(entry) => row.push(entry),
                None if spec.optional.contains(variable) => {}
                None => return Err(CredentialRowError::CredentialMissing),
            }
        }
        Ok(row)
    }

    /// Every provider `canonical_provider` admits for `harness`.
    pub const SUPPORTED_PROVIDERS: [&'static str; 4] =
        ["amazon-bedrock", "anthropic", "google", "openai"];

    /// A snapshot with no usable credential for any supported provider cannot run any send for `harness`, whatever the harness's own availability.
    pub fn any_credential_available(&self, harness: &str) -> bool {
        Self::SUPPORTED_PROVIDERS
            .iter()
            .any(|provider| self.provider_row(harness, provider).is_ok())
    }
}

impl std::fmt::Debug for EnvSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Environment values are credentials; report only the count.
        f.debug_struct("EnvSnapshot")
            .field("var_count", &self.vars.len())
            .finish()
    }
}

/// `ExecutionBounds` applies to one harness run.
#[derive(Clone, Debug)]
pub struct SubprocessLimits {
    /// `timeout` terminates an elapsed run and maps it to one failed terminal.
    pub run_timeout: Duration,
    /// `termination_grace` delays group SIGKILL after group SIGTERM. It is also how long a run's registrar may take to start: behind it the run gives its spawn handshake up and fails with the retryable registration error. It bounds neither a fork that is still queued behind another run nor a registrar that has started.
    pub termination_grace: Duration,
    /// `post_eof_grace` waits for the child to exit after clean stream EOF before forced termination.
    /// Clean stream EOF can precede process exit.
    pub drain_grace: Duration,
    /// `stdout_limit` stops a child that exceeds the retained stdout bound.
    pub max_stdout_bytes: usize,
    /// `run` stops a child whose total stdout, including lines `StdoutFilter::discard_line` compacted away, exceeds this bound.
    pub max_streamed_stdout_bytes: u64,
    /// The runner retains bounded stderr for diagnostics only.
    pub max_stderr_bytes: usize,
}

impl Default for SubprocessLimits {
    fn default() -> Self {
        Self {
            run_timeout: Duration::from_secs(660),
            termination_grace: Duration::from_secs(5),
            drain_grace: Duration::from_secs(2),
            max_stdout_bytes: super::config::MAX_BACKEND_STDOUT_BYTES,
            max_streamed_stdout_bytes: super::config::MAX_BACKEND_STREAMED_STDOUT_BYTES,
            max_stderr_bytes: super::config::MAX_BACKEND_STDERR_BYTES,
        }
    }
}

/// The prompt travels only through stdin.
/// `stdin` carries the prompt; argv carries flags and trusted paths, never caller text.
pub struct SubprocessSpec {
    pub executable: PathBuf,
    /// Path arguments use `OsString` so non-UTF-8 paths reach the child unchanged.
    pub args: Vec<OsString>,
    /// The child uses `env_clear`; adapter-owned control variables follow snapshot variables and win collisions.
    pub env: Vec<(OsString, OsString)>,
    pub working_dir: PathBuf,
    /// `stdin` can contain secrets, so `Zeroizing` wipes its buffer on drop.
    pub stdin: Zeroizing<Vec<u8>>,
    /// `inherit_fds` retains descriptors referenced by child path arguments.
    pub inherit_fds: Vec<RawFd>,
    /// The crash-ownership record for the child's process group is written here before the child execs.
    pub state_root: group_registry::StateRoot,
    /// Each resource limit takes effect for the leader before `exec`, stays within its
    /// inherited hard limit, and passes to descendants.
    pub rlimits: Vec<(rustix::process::Resource, u64)>,
}

/// child output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubprocessEnd {
    Exited(i32),
    /// DrainKilled means the transcript completed but the leader exceeded the drain grace or kept pipes open after a decisive probe; parsers treat it as a clean exit.
    /// DrainKilled applies when the leader outlives the drain grace after clean stream EOF.
    /// DrainKilled also applies when a terminal probe recognizes a decisive transcript while the child keeps its pipes open.
    DrainKilled,
    /// `Signaled` means `run` did not send the killing signal.
    Signaled,
    TimedOut,
    Cancelled,
    StdoutOverflow,
    StderrOverflow,
    /// CaptureFailed records a stdout read failure; parsers distrust the transcript even after a clean exit.
    CaptureFailed,
    /// The leader exited but its status could not be reaped, so a clean exit cannot be proven; parsers distrust the transcript.
    ExitUnknown,
    /// The run's teardown is not proven, so descendants may still execute billable requests: a group signal failed for another reason than "already gone", the members' scan or the leader's reap ran out of time, something other than the run reaped the leader, `waitid` gave no answer on it, or a run that gave up lost the spawn's reply or stopped waiting for it.
    TeardownUnconfirmed,
}

/// ProbeSignal tells run whether newly completed stdout permits shortening the deadline to the drain grace without treating a retryable failure as final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeSignal {
    /// `Quiet` provides no completion signal.
    Quiet,
    /// `Decisive` prevents later output from changing the terminal classification.
    Decisive,
    /// A retryable terminal failure arms the drain grace so a final failure retains its classification; ProbeSignal::Continues before the grace expires restores the full deadline.
    /// deadline.
    Provisional,
    /// ProbeSignal::Continues indicates that new work began, so provisional drain arming was premature.
    Continues,
}

pub struct SubprocessResult {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub end: SubprocessEnd,
    /// prompt_delivered is true only when the whole prompt reached the child's stdin before it closed; parsers reject transcripts otherwise, even after a clean end state.
    pub prompt_delivered: bool,
    /// `record_retained` is true when the group is proven gone and the removal of its crash-ownership record was not confirmed when the run returned. A successor's startup sweep will encounter a record that stays; a stalled registrar's can still be removed later, or never be published.
    pub record_retained: bool,
}

/// `StdoutFilter` holds the per-harness hooks `run` applies to each newly completed stdout-line region.
#[derive(Clone, Copy, Default)]
pub struct StdoutFilter {
    /// `terminal_probe` inspects the region after `discard_line` has compacted it.
    pub terminal_probe: Option<fn(&[u8]) -> ProbeSignal>,
    /// `discard_line` receives each line's bytes excluding its newline; `run` retains only the newline when `discard_line` returns `true`.
    pub discard_line: Option<fn(&[u8]) -> bool>,
}

/// Returns after the leader is reaped, or with no child forked, on every path that proves its teardown, including timeout, cancellation, and overflow. `SubprocessEnd::TeardownUnconfirmed`, and the error of a registration whose teardown is unproven, mean that the teardown is not proven: the leader can be unreaped, or its fork still queued.
///
/// A run timeout, a termination grace or a drain grace past [`crate::config::MAX_CONFIG_DURATION`] is an `InvalidInput` error, and nothing is forked.
///
/// Dropping the future asks the spawn handshake to end and gives no verdict. A child that is not released by then ends ahead of `exec`, for as long as the runtime runs. Behind the release the drop kills the leader alone: it waits for no descendant, and the crash record stays for a successor's sweep. A caller that needs a verdict cancels the token and polls the run to its end.
///
/// `terminal_probe` inspects each newly completed stdout-line region exactly once.
/// A terminal signal rearms the run deadline to the drain grace.
/// If the harness resumes before the grace expires, it is not killed during its retry.
pub async fn run(
    spec: SubprocessSpec,
    limits: &SubprocessLimits,
    cancel: &CancellationToken,
    filter: StdoutFilter,
) -> io::Result<SubprocessResult> {
    run_with_child_release(spec, limits, cancel, filter, None).await
}

/// Runs a model child and lets the supervisor observe its actual exec-barrier release.
pub(super) async fn run_with_child_release(
    spec: SubprocessSpec,
    limits: &SubprocessLimits,
    cancel: &CancellationToken,
    filter: StdoutFilter,
    child_release: Option<ChildRelease>,
) -> io::Result<SubprocessResult> {
    let SubprocessSpec {
        executable,
        args,
        env,
        working_dir,
        stdin: prompt,
        inherit_fds,
        state_root,
        rlimits,
    } = spec;
    // The three limits are added to a clock below, and an instant that the clock cannot hold is a panic.
    let graces = limits.termination_grace.max(limits.drain_grace);
    if limits.run_timeout.max(graces) > crate::config::MAX_CONFIG_DURATION {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    // The budget is anchored before spawn and registration: a slow crash-record publication
    // consumes this run's budget rather than granting the child a stale full remainder measured
    // by the caller before `run` was called.
    let run_deadline = tokio::time::Instant::now() + limits.run_timeout;
    let mut command = tokio::process::Command::new(&executable);
    command
        .args(&args)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        // A fresh process group makes the harness descendant tree the cancellation unit.
        // Group cleanup targets provider and extension grandchildren in the harness process group.
        .process_group(0)
        // Ordinary paths reap explicitly; `Drop` is only a backstop.
        .kill_on_drop(true);
    // On Linux, `pdeathsig` (`PR_SET_PDEATHSIG`) asks the kernel to SIGKILL the leader when the
    // *thread* that forked it exits, not merely the parent process. `queue_spawn`
    // forks from a thread that remains alive for the leader's lifetime; a retired
    // `spawn_blocking` thread would SIGKILL the leader, and forking on a runtime worker would
    // block that worker for the whole exec-barrier handshake.
    // Drop cleanup does not run after SIGKILL.
    // `pdeathsig` applies only to the leader.
    // The startup sweep in [`group_registry`] handles descendants that survive the leader.
    // Group cleanup handles descendants on ordinary termination paths.
    //
    // The parent check closes the window where the host dies between `fork` and `pdeathsig` setup.
    // The check compares the child's parent PID with `host_pid` captured before `fork`.
    // Comparing with `host_pid` permits a host running as PID 1.
    // The parent check aborts when the child no longer has `host_pid` as its parent.
    let host_pid = std::process::id();
    let child_inherit_fds = inherit_fds.clone();
    // Every descendant inherits this per-run nonce; the startup sweep uses it to prove that a member of a leaderless group descends from this run rather than from an unrelated group that recycled the numeric pgid.
    // Nonce and handshake-pipe setup precede the child, so their failures are retryable registration failures rather than permanent spawn errors.
    let group_nonce =
        group_registry::new_group_nonce().map_err(|_| io::Error::other(RegistrationFailed))?;
    let mut env = env;
    env.push((
        OsString::from(group_registry::GROUP_NONCE_ENV),
        OsString::from(group_nonce.clone()),
    ));
    // Register crash ownership before `exec` so successor sweeps can find helpers after a host crash: `pdeathsig` kills only the leader, and a helper forked before record publication would otherwise be unrecorded.
    // `spawn` waits for `exec`, so the blocking-pool registrar reads `pid_report`, publishes the record, then releases `exec_barrier`.
    let (pid_report_read, pid_report_write) =
        rustix::pipe::pipe_with(rustix::pipe::PipeFlags::CLOEXEC)
            .map_err(|_| io::Error::other(RegistrationFailed))?;
    let (exec_barrier_read, exec_barrier_write) =
        rustix::pipe::pipe_with(rustix::pipe::PipeFlags::CLOEXEC)
            .map_err(|_| io::Error::other(RegistrationFailed))?;
    let child_pid_report_write = pid_report_write.as_raw_fd();
    let child_exec_barrier_read = exec_barrier_read.as_raw_fd();
    let child_pid_report_read = pid_report_read.as_raw_fd();
    let child_exec_barrier_write = exec_barrier_write.as_raw_fd();
    let child_working_dir = std::ffi::CString::new(working_dir.into_os_string().into_vec())?;
    // Raising a hard limit requires privilege, so each requested limit is capped at the
    // inherited hard limit and the child keeps whichever bound is tighter.
    let rlimits: Vec<_> = rlimits
        .into_iter()
        .map(|(resource, limit)| {
            let hard = rustix::process::getrlimit(resource).maximum;
            (resource, hard.map_or(limit, |hard| limit.min(hard)))
        })
        .collect();
    // SAFETY: `pre_exec` runs after `fork` and before `exec`, so its closure must avoid allocation and locking.
    // Every error is built from a raw errno; `io::Error::other` would allocate.
    // The closure names the handshake's pipe ends by number: the spawn job holds the child's two through the fork, and the registrar or its waiter holds the other two until the child has reported or `spawn` has returned. A dropped runtime closes those two sooner. A number that the process has used again by then is closed in the child's own descriptor table alone, and that child ends ahead of `exec`, since its pid report has no reader and its barrier no writer.
    #[allow(unsafe_code)]
    unsafe {
        command.pre_exec(move || {
            #[cfg(target_os = "linux")]
            rustix::process::set_parent_process_death_signal(Some(rustix::process::Signal::KILL))?;
            let parent = rustix::process::getppid().map(|pid| pid.as_raw_nonzero().get() as u32);
            if parent != Some(host_pid) {
                // The host exited before spawn completed.
                return Err(io::Error::from_raw_os_error(libc::ESRCH));
            }
            for (resource, limit) in &rlimits {
                let limit = rustix::process::Rlimit {
                    current: Some(*limit),
                    maximum: Some(*limit),
                };
                rustix::process::setrlimit(*resource, limit)?;
                // An ignored SIGXFSZ turns a write past the file-size limit into
                // `EFBIG`, so the child reports the failure instead of dying.
                if *resource == rustix::process::Resource::Fsize {
                    libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
                }
            }
            // Until `exec` the child is a copy of the host, and it waits in the host's working directory, which no cleanup of the run reaches. It leaves no core file there.
            let mut core = rustix::process::getrlimit(rustix::process::Resource::Core);
            let inherited = core.current.replace(0);
            rustix::process::setrlimit(rustix::process::Resource::Core, core)?;
            for fd in &child_inherit_fds {
                if libc::fcntl(*fd, libc::F_SETFD, 0) < 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            // The child closes registrar-side pipe ends so dropping `exec_barrier_write` delivers EOF to `child_exec_barrier_read`.
            libc::close(child_pid_report_read);
            libc::close(child_exec_barrier_write);
            let pid = libc::getpid().to_ne_bytes();
            let mut sent = 0;
            while sent < pid.len() {
                let written = libc::write(
                    child_pid_report_write,
                    pid.as_ptr().add(sent).cast(),
                    pid.len() - sent,
                );
                if written < 0 {
                    // `last_os_error` reads `errno` portably (glibc-only `__errno_location` breaks non-Linux builds) and stores the raw code inline without allocating.
                    let err = io::Error::last_os_error();
                    if err.raw_os_error() == Some(libc::EINTR) {
                        continue;
                    }
                    return Err(err);
                }
                sent += written as usize;
            }
            libc::close(child_pid_report_write);
            let mut byte = 0u8;
            loop {
                let received = libc::read(child_exec_barrier_read, (&raw mut byte).cast(), 1);
                if received == 1 {
                    break;
                }
                if received == 0 {
                    // The end of the pipe means that nobody released this child: the registrar withheld the barrier, or its waiter or the run took it back. A record can stand all the same.
                    // Executing without a published record could orphan helper processes outside the registry.
                    return Err(io::Error::from_raw_os_error(libc::ECANCELED));
                }
                let err = io::Error::last_os_error();
                if err.raw_os_error() != Some(libc::EINTR) {
                    return Err(err);
                }
            }
            // `Command::current_dir` would enter the directory ahead of this closure, so a stalled filesystem would keep the pid report from the handshake. Behind the barrier the stall is a started run's.
            rustix::process::chdir(child_working_dir.as_c_str())?;
            core.current = inherited;
            rustix::process::setrlimit(rustix::process::Resource::Core, core)?;
            Ok(())
        });
    }
    for (name, value) in &env {
        command.env(name, value);
    }

    // The registrar starts as soon as the spawn job is queued, with no await between, because `spawn` blocks the spawner thread until the child execs. A job that is refused returns ahead of the registrar, whose two pipe ends drop with it.
    // `abort_registration` is cancelled with the caller's token, when the run gives up, when its spawn fails and when the run is dropped. It wakes the waiter of a registrar that has not started. A registrar that has started withholds the exec barrier where it sees the abort ahead of its write. A stalled record publication holds the run's handshake until its cancellation or its deadline at the latest, and the abort path for one grace.
    // The pid is reported the moment the child writes it, so an aborting caller can end a child that stands still without waiting for the registry filesystem.
    let abort_registration = cancel.child_token();
    // A run that is dropped asks its handshake to end too. That holds until the registrar's last look at the abort. Behind it the child can execute with no owner but `kill_on_drop`, and a record that is published by then stays for a successor's sweep.
    let _dropped = abort_registration.drop_guard_ref();
    let registrar_abort = abort_registration.clone();
    let (pid_reported_send, mut pid_reported) = tokio::sync::oneshot::channel();
    // The registrar's job takes these ends when it starts ahead of the abort and of the handshake's deadline. Until then its waiter can take them back, and a job that starts later leaves them to it, so a run does not depend on a free slot or a free pool thread to end its handshake.
    let registrar_ends = Arc::new(Mutex::new(Some((
        pid_report_read,
        exec_barrier_write,
        pid_reported_send,
    ))));
    let unstarted_ends = Arc::clone(&registrar_ends);
    // A job that has started puts the barrier's end into this cell once it has read the pid, and takes it out to write the byte. A run that gives up takes it out first where it can, so its child ends also while the job stalls in its publication. The job alone keeps the cell alive, so the barrier closes however the job ends.
    let registrar_barrier = Arc::new(Mutex::new(None));
    let barrier = Arc::downgrade(&registrar_barrier);
    let mut spawn_reply = queue_spawn(command, pid_report_write, exec_barrier_read)?;
    // The handshake's clock starts once the spawn is queued, so a spawner thread that starts late costs the registrar none of its time.
    let handshake_deadline =
        run_deadline.min(tokio::time::Instant::now() + limits.termination_grace);
    // The registrar takes a bounded blocking slot like every other filesystem job, so a run that gives up on a stalled publication cannot leave an unaccounted blocking task behind.
    let registrar = off_runtime(move || {
        if registrar_abort.is_cancelled() || tokio::time::Instant::now() >= handshake_deadline {
            return None;
        }
        let (pid_report_read, exec_barrier_write, pid_reported_send) = take_ends(&registrar_ends)?;
        let mut pid_bytes = [0u8; size_of::<libc::pid_t>()];
        let mut filled = 0;
        while filled < pid_bytes.len() {
            match rustix::io::read(&pid_report_read, &mut pid_bytes[filled..]) {
                // EOF: the child died before reporting its pid.
                Ok(0) => return None,
                Ok(read) => filled += read,
                Err(rustix::io::Errno::INTR) => {}
                Err(_) => return None,
            }
        }
        let leader = libc::pid_t::from_ne_bytes(pid_bytes);
        let group = rustix::process::Pid::from_raw(leader)?;
        // The child stands unreaped at its barrier here, so the start time and the descriptor are the child's and no later process's. Behind the cell the run can take the barrier back and end the child.
        let started = group_registry::proc_start_time(leader).ok().flatten()?;
        let _ = pid_reported_send.send((group, open_leader(group)));
        *registrar_barrier
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(exec_barrier_write);
        // A job that started in time is bound by the run's deadline alone: a late fork can report its pid behind the handshake's own.
        if registrar_abort.is_cancelled() || tokio::time::Instant::now() >= run_deadline {
            // Withholding the barrier aborts the child before exec, so no record is needed.
            return None;
        }
        #[cfg(all(test, target_os = "linux"))]
        tests::spawn_handshake::AHEAD_OF_THE_RECORD.pass();
        let record =
            group_registry::GroupRecord::write(&state_root, leader, started, &group_nonce)?;
        #[cfg(all(test, target_os = "linux"))]
        tests::spawn_handshake::BEHIND_THE_RECORD.pass();
        if registrar_abort.is_cancelled() || tokio::time::Instant::now() >= run_deadline {
            // The run gave up during publication; the barrier stays withheld so the child aborts. The published record is returned for the abort path to remove; a dropped run leaves it to a successor's sweep.
            return Some(record);
        }
        // The already-published record is returned even when the barrier stays closed; the caller owns its removal.
        if let Some(exec_barrier_write) = take_ends(&registrar_barrier) {
            // This is the only byte written to this empty pipe. Hold the run's terminal lock for
            // the write and its mark so cancellation cannot settle between them.
            let mut release = || {
                !registrar_abort.is_cancelled()
                    && tokio::time::Instant::now() < run_deadline
                    && matches!(rustix::io::write(&exec_barrier_write, &[1u8]), Ok(1))
            };
            let _ = match child_release {
                Some(child_release) => child_release(&mut release),
                None => release(),
            };
        }
        Some(record)
    });

    let handshake_abort = abort_registration.clone();
    let mut registrar = Box::pin(registrar);
    let mut registrar = tokio::spawn(async move {
        let ended = handshake_abort.run_until_cancelled(&mut registrar);
        let ended = tokio::time::timeout_at(handshake_deadline, ended).await;
        let Some((pid_report_read, _exec_barrier_write, _pid_reported_send)) =
            take_ends(&unstarted_ends)
        else {
            // A job that has started keeps its ends, and its record is awaited.
            return match ended {
                Ok(Some(ended)) => ended,
                _ => registrar.await,
            };
        };
        // A registrar that still waits for a slot leaves the queue, so the next free slot goes to a job that has work.
        drop(registrar);
        // Both pipe ends stay open until the child has closed its copies by number and reported its pid. Behind an earlier close the report has no reader and the numbers can name descriptors that `spawn` opened, so the child would end without its error reaching `spawn`. The read turns ready with the pid's first byte, or when `spawn` returns without one. It needs no slot, no pool thread and no poll or epoll watch, which the system can refuse for as long as the run lasts. An error of its own closes both ends.
        rustix::io::ioctl_fionbio(&pid_report_read, true)?;
        while let Err(Errno::AGAIN | Errno::INTR) = rustix::io::read(&pid_report_read, &mut [0]) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        Ok(None)
    });
    // Dropping `env` releases its environment-sized allocation before concurrent runs continue.
    drop(env);
    let (mut reply, mut group_record) = (None, None);
    let handshake = async {
        // A run whose spawn failed asks its handshake to end.
        let spawned = reply.insert((&mut spawn_reply).await);
        if !matches!(spawned, Ok(Ok(_))) {
            abort_registration.cancel();
        }
        if spawned.is_ok() {
            // A lost reply has its verdict already, whatever the registrar does.
            group_record = (&mut registrar).await.ok().and_then(Result::ok).flatten();
        }
    };
    // Cancellation and the run deadline end the wait for the spawn's reply and the wait for the registrar behind it, also while a record's publication stalls.
    let aborted_end = tokio::select! {
        biased;
        () = handshake => None,
        () = cancel.cancelled() => Some(SubprocessEnd::Cancelled),
        () = tokio::time::sleep_until(run_deadline) => Some(SubprocessEnd::TimedOut),
    };
    if let Some(end) = aborted_end {
        let grace = limits.termination_grace;
        // The registrar withholds the barrier where it sees the abort ahead of its write. An end that is found in the cell here was not written to, and nothing writes to it later.
        abort_registration.cancel();
        let unreleased = barrier.upgrade().and_then(|barrier| take_ends(&barrier));
        let taken_back = unreleased.is_some();
        drop(unreleased);
        if reply.is_none() {
            reply = tokio::time::timeout(grace, &mut spawn_reply).await.ok();
        }
        let leader = pid_reported.try_recv().ok();
        if reply.is_none() {
            // A child that stands still ahead of `exec` keeps `spawn` from its answer. It has forked nothing, so it alone is killed, through its descriptor: `spawn` can have reaped it by now, and its number can be another group's. Where no descriptor was opened, `waitid` is asked by the number first: a running child of this process keeps its number until it is reaped, so the signal reaches that one process. Only a reap by `spawn`, ahead of the question or between the two calls, and a whole cycle of numbers with it, could give the number away.
            if let Some((number, descriptor)) = &leader {
                let kill = rustix::process::Signal::KILL;
                match descriptor {
                    #[cfg(target_os = "linux")]
                    Some(leader) => {
                        let _ = rustix::process::pidfd_send_signal(leader, kill);
                    }
                    _ => {
                        if let Ok(None) = ask_leader(rustix::process::WaitId::Pid(*number)) {
                            let _ = rustix::process::kill_process(*number, kill);
                        }
                    }
                }
            }
            // A fork that was queued behind another run can come in this wait too.
            reply = tokio::time::timeout(grace, &mut spawn_reply).await.ok();
        }
        // The pid is reported ahead of the barrier's byte. A child that had no report by now is behind the abort, so its registrar withholds the byte.
        let released = leader.is_some() && !taken_back;
        let settle = move |child| settle_reply(child, leader, released, grace);
        let group_gone = match reply {
            Some(Ok(reply)) => settle(reply.ok()).await,
            // A lost reply proves nothing, and the harness can run behind it. The kernel ends a leader with the thread that forked it, and its descendants run on. So what the run can still name is ended by the rule of an error that left a leader behind.
            Some(Err(_)) => {
                settle(None).await;
                false
            }
            None => {
                // A reply that comes later still is settled apart from the run, which ends unconfirmed.
                tokio::spawn(async move {
                    if let Ok(reply) = spawn_reply.await {
                        settle(reply.ok()).await;
                    }
                });
                false
            }
        };
        // An unproven teardown intentionally retains the record for a successor sweep, matching the drain-loop paths, so the run waits for no registrar then. A registrar that settles within the grace yields an exact record verdict; one still stalled has an unknown record fate, so the run conservatively reports the record retained and detaches best-effort removal.
        let record_retained = group_gone
            && match tokio::time::timeout(grace, &mut registrar).await {
                Ok(joined) => match joined.ok().and_then(Result::ok).flatten() {
                    Some(record) => remove_record_bounded(record, grace).await,
                    None => false,
                },
                Err(_) => {
                    tokio::spawn(async move {
                        let record = registrar.await.ok().and_then(Result::ok).flatten();
                        if let Some(record) = record {
                            let _ = off_runtime(move || record.remove()).await;
                        }
                    });
                    true
                }
            };
        return Ok(SubprocessResult {
            stdout: Vec::new(),
            stderr: Vec::new(),
            end: if group_gone {
                end
            } else {
                SubprocessEnd::TeardownUnconfirmed
            },
            prompt_delivered: false,
            record_retained,
        });
    }
    let unproven = |what| io::Error::other(RegistrationTeardownUnproven(what));
    // Behind a lost reply the child can run or be reaped, and its handle is gone. The teardown stays unproven, and a published record stays for a successor's sweep.
    let spawned = reply
        .expect("the handshake ends behind the spawn's reply")
        .map_err(|_| unproven("spawn reply was lost"))?;
    // The handshake sees a cancellation and the run deadline without this task, and its end comes ahead of theirs in the select above, so a run that got no child to serve looks at both itself.
    let ended = || {
        if cancel.is_cancelled() {
            return Some(SubprocessEnd::Cancelled);
        }
        (tokio::time::Instant::now() >= run_deadline).then_some(SubprocessEnd::TimedOut)
    };
    let unstarted = |end, record_retained| SubprocessResult {
        stdout: Vec::new(),
        stderr: Vec::new(),
        end,
        prompt_delivered: false,
        record_retained,
    };
    let mut child = match spawned {
        Ok(child) => child,
        Err(err) => {
            let ended = ended();
            // Tokio can fail behind the `exec` and leave the child running. The rule of the abort path tells that child from one that the standard library reaped, and settles it ahead of its record's removal.
            let leader = pid_reported.try_recv().ok();
            if !settle_reply(None, leader, true, limits.termination_grace).await {
                return Err(unproven("spawn failed"));
            }
            // A record published before the working directory or `exec` failed covers an empty group by now, so only the record needs removing.
            let record_retained = match group_record {
                Some(record) => remove_record_bounded(record, limits.termination_grace).await,
                None => false,
            };
            if let Some(end) = ended {
                return Ok(unstarted(end, record_retained));
            }
            if record_retained {
                return Err(io::Error::other(SpawnRecordRetained { kind: err.kind() }));
            }
            // `ECANCELED` is taken for the withheld exec barrier, the one step of the child that is known to give it: registration failed, the child aborted before exec, and a later attempt can succeed.
            if err.raw_os_error() == Some(libc::ECANCELED) {
                return Err(io::Error::other(RegistrationFailed));
            }
            return Err(err);
        }
    };
    // The report holds the leader's descriptor, which no step behind the handshake uses.
    drop(pid_reported);
    let group = group_of(&child);
    // A successful `spawn` implies the registrar published a record before releasing the barrier; a missing record after a registrar join failure leaves the group unobservable, so it is torn down. The child is judged as one in a reply of the abort path is, and a run that was over by then ends with that.
    if group_record.is_none() {
        let ended = ended();
        // No prompt bytes have flowed because registration precedes stdin delivery.
        // The host cannot report the group as terminated until teardown is proven.
        if !settle_reply(Some(child), None, true, limits.termination_grace).await {
            return Err(unproven("crash-ownership registration failed"));
        }
        return ended.map_or(Err(io::Error::other(RegistrationFailed)), |end| {
            Ok(unstarted(end, false))
        });
    }
    // `group_record` remains `Some` until teardown is proven, retaining the registry record.
    // The successor sweeps the group's descendants after this host exits.

    // Cancellation can arrive during adapter setup or registration, before the drain loop below polls the token.
    // Delivering the prompt after cancellation can start a provider request for an already-cancelled run.
    if cancel.is_cancelled() {
        let group_gone = terminate_group(group, &mut child, limits.termination_grace)
            .await
            .is_ok();
        let mut record_retained = false;
        if group_gone && let Some(record) = group_record.take() {
            record_retained = remove_record_bounded(record, limits.termination_grace).await;
        }
        return Ok(SubprocessResult {
            stdout: Vec::new(),
            stderr: Vec::new(),
            end: if group_gone {
                SubprocessEnd::Cancelled
            } else {
                SubprocessEnd::TeardownUnconfirmed
            },
            prompt_delivered: false,
            record_retained,
        });
    }

    // Concurrent prompt delivery and output draining prevent a child that fills stdout before reading stdin from deadlocking the host.
    // Prompt delivery drops stdin after writing so print-mode reads receive EOF.
    // Cancellation wins races with prompt delivery, preventing writes after cancellation; a prompt delivered to an already-cancelled run could otherwise start a provider request.
    // The run deadline bounds delivery the same way so a budget exhausted during registration cannot admit provider work.
    // The abandoned write reports non-delivery.
    let writer_cancel = cancel.clone();
    let mut stdin_pipe = child.stdin.take();
    let mut stdin_task = tokio::spawn(async move {
        let Some(mut stdin) = stdin_pipe.take() else {
            return true;
        };
        tokio::select! {
            biased;
            () = writer_cancel.cancelled() => false,
            () = tokio::time::sleep_until(run_deadline) => false,
            delivered = async {
                let written = stdin.write_all(&prompt).await.is_ok();
                stdin.shutdown().await.is_ok() && written
            } => delivered,
        }
    });

    let mut stdout_pipe = child.stdout.take().expect("stdout is piped");
    let mut stderr_pipe = child.stderr.take().expect("stderr is piped");
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut stdout_open = true;
    let mut stderr_open = true;
    let mut stdout_chunk = [0u8; 8192];
    let mut stderr_chunk = [0u8; 8192];
    // `run_deadline` preserves the original timeout budget when provisional arming is revoked.
    let deadline = tokio::time::sleep_until(run_deadline);
    tokio::pin!(deadline);
    let mut terminal_seen = false;
    let mut arming_revocable = false;
    // Bytes before `probed_to` form the processed complete-line prefix.
    // line is inspected exactly once no matter how the reads chunk it.
    let mut probed_to = 0usize;
    let mut streamed: u64 = 0;

    let abnormal = loop {
        if !stdout_open && !stderr_open {
            break None;
        }
        tokio::select! {
            biased;
            () = cancel.cancelled() => break Some(SubprocessEnd::Cancelled),
            // After the probe fires, the rearmed deadline limits drain grace because the transcript is complete.
            // After the transcript completes, an open pipe marks a shutdown gap rather than a run timeout.
            () = &mut deadline => break Some(if terminal_seen {
                SubprocessEnd::DrainKilled
            } else {
                SubprocessEnd::TimedOut
            }),
            read = stdout_pipe.read(&mut stdout_chunk), if stdout_open => match read {
                Ok(0) => stdout_open = false,
                // A read error is not EOF because the remaining transcript is unknown.
                // A parseable prefix and clean child exit could publish a truncated answer as success.
                // A truncated transcript could omit a contradictory terminal.
                Err(_) => break Some(SubprocessEnd::CaptureFailed),
                Ok(n) => {
                    streamed = streamed.saturating_add(n as u64);
                    if streamed > limits.max_streamed_stdout_bytes
                        || stdout.len() + n > limits.max_stdout_bytes
                    {
                        break Some(SubprocessEnd::StdoutOverflow);
                    }
                    stdout.extend_from_slice(&stdout_chunk[..n]);
                    // Searching only new bytes prevents a long line from making newline search quadratic.
                    // Bytes preceding the newly appended chunk were already searched and contained no newline.
                    let appended_at = stdout.len() - n;
                    if let Some(last_newline) = stdout[appended_at..]
                        .iter()
                        .rposition(|byte| *byte == b'\n')
                    {
                        let mut end = appended_at + last_newline + 1;
                        if let Some(discard) = filter.discard_line {
                            end = discard_lines(&mut stdout, probed_to, end, discard);
                        }
                        // Probing continues after revocable arming because revocation arrives later.
                        if (!terminal_seen || arming_revocable)
                            && let Some(probe) = filter.terminal_probe
                        {
                            match probe(&stdout[probed_to..end]) {
                                ProbeSignal::Quiet => {}
                                signal @ (ProbeSignal::Decisive | ProbeSignal::Provisional) => {
                                    terminal_seen = true;
                                    arming_revocable = signal == ProbeSignal::Provisional;
                                    let drain_deadline =
                                        tokio::time::Instant::now() + limits.drain_grace;
                                    if drain_deadline < deadline.deadline() {
                                        deadline.as_mut().reset(drain_deadline);
                                    }
                                }
                                // The code undoes only revocable arming.
                                // A decisive terminal remains valid after subsequent output.
                                // The restored deadline may already be past, ending the run as a timeout rather than granting retry free budget.
                                ProbeSignal::Continues => {
                                    if arming_revocable {
                                        terminal_seen = false;
                                        arming_revocable = false;
                                        deadline.as_mut().reset(run_deadline);
                                    }
                                }
                            }
                        }
                        probed_to = end;
                    }
                }
            },
            read = stderr_pipe.read(&mut stderr_chunk), if stderr_open => match read {
                Ok(0) | Err(_) => stderr_open = false,
                Ok(n) => {
                    if stderr.len() + n > limits.max_stderr_bytes {
                        break Some(SubprocessEnd::StderrOverflow);
                    }
                    stderr.extend_from_slice(&stderr_chunk[..n]);
                }
            },
        }
    };

    let group_gone;
    let end = match abnormal {
        Some(end) => {
            group_gone = terminate_group(group, &mut child, limits.termination_grace)
                .await
                .is_ok();
            end
        }
        None => {
            // After both streams reach EOF, the code waits up to `limits.drain_grace` for the leader to exit without reaping it; its zombie pins the pgid until the descendant sweep completes.
            let exit = wait_exited_unreaped(group, limits.drain_grace).await;
            if exit != LeaderExit::Running {
                let signalled = kill_group_fenced(
                    group,
                    exit,
                    rustix::process::Signal::KILL,
                    limits.termination_grace,
                )
                .await
                .is_ok();
                // A fenced `KILL` only signals; the code retains the process-group fence until the sweep completes to prevent signaling a recycled pgid.
                // The teardown succeeds only after the process group is observed gone.
                // The teardown checks member disappearance while the unreaped leader pins the pgid.
                // the pgid.
                group_gone =
                    signalled && wait_other_members_gone(group, limits.termination_grace).await;
                // A failed reap (`ExitedUnfenced`: another in-process reaper consumed the leader) leaves the exit status unknown; treating it as a clean drain would let a nonzero exit publish a parseable transcript as success.
                child
                    .wait()
                    .await
                    .map_or(SubprocessEnd::ExitUnknown, |status| {
                        status
                            .code()
                            .map_or(SubprocessEnd::Signaled, SubprocessEnd::Exited)
                    })
            } else {
                group_gone = terminate_group(group, &mut child, limits.termination_grace)
                    .await
                    .is_ok();
                SubprocessEnd::DrainKilled
            }
        }
    };
    // The record is removed only once the group is proven gone; otherwise the host retains it for a later sweep.
    let mut record_retained = false;
    let end = if group_gone {
        if let Some(record) = group_record.take() {
            record_retained = remove_record_bounded(record, limits.termination_grace).await;
        }
        end
    } else {
        SubprocessEnd::TeardownUnconfirmed
    };

    // The timeout bounds the write when a surviving process retains stdin.
    // An incomplete write sets `prompt_delivered` to false.
    // A timeout caused by an inherited stdin fd surviving the sweep counts as non-delivery.
    let prompt_delivered = match tokio::time::timeout(Duration::from_secs(1), &mut stdin_task).await
    {
        Ok(joined) => joined.unwrap_or(false),
        Err(_) => {
            stdin_task.abort();
            false
        }
    };
    Ok(SubprocessResult {
        stdout,
        stderr,
        end,
        prompt_delivered,
        record_retained,
    })
}

/// Each complete line in `stdout[start..end]` that `discard` selects shrinks to its newline, so retained bytes track kept lines while later line numbers stay unchanged.
/// `discard_lines` returns the end of the compacted region; bytes in `stdout[end..]` shift down to follow it.
fn discard_lines(
    stdout: &mut Vec<u8>,
    start: usize,
    end: usize,
    discard: fn(&[u8]) -> bool,
) -> usize {
    let mut write = start;
    let mut read = start;
    while read < end {
        let line_end = stdout[read..end]
            .iter()
            .position(|byte| *byte == b'\n')
            .map_or(end, |offset| read + offset + 1);
        let line = &stdout[read..line_end];
        match line.strip_suffix(b"\n") {
            Some(body) if discard(body) => {
                stdout[write] = b'\n';
                write += 1;
            }
            _ => {
                stdout.copy_within(read..line_end, write);
                write += line_end - read;
            }
        }
        read = line_end;
    }
    stdout.drain(write..end);
    write
}

/// With process_group(0) the leader's pid IS the group id.
fn group_of(child: &tokio::process::Child) -> Option<rustix::process::Pid> {
    let pid = child.id().and_then(|pid| i32::try_from(pid).ok())?;
    rustix::process::Pid::from_raw(pid)
}

/// A descriptor of the leader, which stays that process's when its number is given to another. `None` where the system opens none, or where the process is no unreaped child of this one.
#[cfg(target_os = "linux")]
fn open_leader(leader: rustix::process::Pid) -> Option<OwnedFd> {
    use rustix::process::{PidfdFlags, pidfd_open};
    let opened = pidfd_open(leader, PidfdFlags::empty()).ok()?;
    let asked = ask_leader(rustix::process::WaitId::PidFd(opened.as_fd()));
    asked.is_ok().then_some(opened)
}

#[cfg(not(target_os = "linux"))]
fn open_leader(_leader: rustix::process::Pid) -> Option<OwnedFd> {
    None
}

/// What `waitid` answers for the leader: `Ok` for an unreaped child of this process, with a state where it has exited, and `CHILD` or `SRCH` for none. Another error says neither. The call reaps nothing.
fn ask_leader(
    leader: rustix::process::WaitId<'_>,
) -> rustix::io::Result<Option<rustix::process::WaitIdStatus>> {
    use rustix::process::WaitIdOptions;
    let options = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
    rustix::process::waitid(leader, options)
}

/// Whether the reply of a spawn, a `child` or an error, proves that its run has left no process.
///
/// An error is the proof by itself where `leader` is no child of this process: the standard library has reaped the child and its number is free, so no signal is sent to it. It is one too without a `leader`, since a child that reported no pid never passed its barrier. A child in the reply is unreaped as a rule, and so is a leader that an error left behind; either pins the number of its group. That group is signalled, its members are scanned for where the barrier was `released`, and the reap is the proof. Holding the child's handle proves nothing.
/// A leader that something else in this process, or an ignored `SIGCHLD`, has reaped by now comes back in a child's handle with a number that is free. It gets no signal and proves nothing. The handle is forgotten behind its pipes, since its `kill_on_drop` would signal the number. Where the question itself fails, nothing is signalled and nothing proven.
async fn settle_reply(
    child: Option<tokio::process::Child>,
    leader: Option<(rustix::process::Pid, Option<OwnedFd>)>,
    released: bool,
    grace: Duration,
) -> bool {
    use rustix::process::{WaitId, WaitIdOptions, waitid};
    let group = match &leader {
        Some((number, _)) => Some(*number),
        None => child.as_ref().and_then(group_of),
    };
    let asked = match (&leader, group) {
        #[cfg(target_os = "linux")]
        (Some((_, Some(leader))), _) => ask_leader(WaitId::PidFd(leader.as_fd())),
        (_, Some(number)) => ask_leader(WaitId::Pid(number)),
        (_, None) => Err(Errno::CHILD),
    };
    if let Err(answer) = asked {
        let Some(mut child) = child else {
            return matches!(answer, Errno::CHILD | Errno::SRCH);
        };
        drop((child.stdin.take(), child.stdout.take(), child.stderr.take()));
        std::mem::forget(child);
        return false;
    }
    let signalled = kill_group(group, rustix::process::Signal::KILL).is_ok();
    // The unreaped leader pins the pgid during the member scan, so the reap comes after.
    let members_gone = !released || wait_other_members_gone(group, grace).await;
    let reaped = match child {
        Some(mut child) => matches!(tokio::time::timeout(grace, child.wait()).await, Ok(Ok(_))),
        None => {
            wait_exited_unreaped(group, grace).await == LeaderExit::ExitedFenced
                && group.is_some_and(|leader| {
                    waitid(WaitId::Pid(leader), WaitIdOptions::EXITED).is_ok()
                })
        }
    };
    signalled && members_gone && reaped
}

/// `ESRCH` means the group is already gone; any other failure may leave descendants running.
fn kill_group(
    group: Option<rustix::process::Pid>,
    signal: rustix::process::Signal,
) -> io::Result<()> {
    let Some(group) = group else { return Ok(()) };
    #[cfg(all(test, target_os = "linux"))]
    if tests::spawn_handshake::withholds_the_signal(group, signal) {
        return Ok(());
    }
    match rustix::process::kill_process_group(group, signal) {
        Ok(()) | Err(rustix::io::Errno::SRCH) => Ok(()),
        Err(err) => Err(err.into()),
    }
}

/// against reuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeaderExit {
    Running,
    /// An exited, unreaped leader's zombie holds the pgid, so group signals cannot reach a recycled group.
    ExitedFenced,
    /// If `SIGCHLD=SIG_IGN`, `SA_NOCLDWAIT`, or another in-process reaper has reaped the leader, no zombie fences the pgid.
    /// Without a zombie fence, the pgid may already belong to an unrelated group.
    ExitedUnfenced,
}

/// The function waits up to `budget` for the leader to exit without reaping it.
/// An unreaped zombie pins the process-group ID, preventing PID/PGID recycling during descendant sweeps.
async fn wait_exited_unreaped(group: Option<rustix::process::Pid>, budget: Duration) -> LeaderExit {
    let Some(pid) = group else {
        return LeaderExit::Running;
    };
    // Tokio owns the child's `SIGCHLD` handling, so the function polls. A leader that closed its
    // pipes is usually already exiting, so the interval starts at 1 ms and doubles to a 10 ms cap.
    const POLL_MAX: Duration = Duration::from_millis(10);
    let mut poll = Duration::from_millis(1);
    let deadline = tokio::time::Instant::now() + budget;
    loop {
        let options = rustix::process::WaitIdOptions::EXITED
            | rustix::process::WaitIdOptions::NOWAIT
            | rustix::process::WaitIdOptions::NOHANG;
        match rustix::process::waitid(rustix::process::WaitId::Pid(pid), options) {
            Ok(Some(_)) => return LeaderExit::ExitedFenced,
            // `NotWaitable` proves that the leader exited.
            // deadline decides.
            Err(rustix::io::Errno::CHILD | rustix::io::Errno::SRCH) => {
                return LeaderExit::ExitedUnfenced;
            }
            Err(_) | Ok(None) => {}
        }
        if tokio::time::Instant::now() >= deadline {
            return LeaderExit::Running;
        }
        tokio::time::sleep(poll).await;
        poll = poll.saturating_mul(2).min(POLL_MAX);
    }
}

/// Membership checks reduce, but cannot eliminate, recycled-pgid signaling.
///
/// A zombie leader pins the pgid, preventing reuse.
/// When the leader has been reaped, the numeric pgid may belong to an unrelated group.
/// Scan errors do not suppress the signal, prioritizing descendant cleanup over a possible leaked group.
/// The check-to-signal window can still target a recycled pgid; never signaling can leak descendants.
async fn kill_group_fenced(
    group: Option<rustix::process::Pid>,
    exit: LeaderExit,
    signal: rustix::process::Signal,
    grace: Duration,
) -> io::Result<()> {
    if exit == LeaderExit::ExitedUnfenced {
        let Some(pid) = group else { return Ok(()) };
        let pgid = pid.as_raw_nonzero().get();
        // Expiry and scan errors treat the group as live to prioritize descendant cleanup over a possibly recycled pgid.
        let live = tokio::time::timeout(
            grace,
            off_runtime(move || {
                group_registry::group_has_members(pgid)
                    .or_else(|_| group_registry::group_has_members(pgid))
                    .unwrap_or(true)
            }),
        )
        .await
        .map_or(true, |scan| scan.unwrap_or(true));
        if !live {
            return Ok(());
        }
    }
    kill_group(group, signal)
}

/// Removes a crash-ownership record on the blocking pool and reports whether it was retained.
/// The registry shares a filesystem with record creation, which already runs off-runtime; a stalled removal must likewise stall a pool thread rather than a runtime worker.
async fn remove_record_off_runtime(record: group_registry::GroupRecord) -> bool {
    !matches!(off_runtime(move || record.remove()).await, Ok(Ok(())))
}

/// Bounds record removal so a stalled registry cannot wedge the caller past the grace; expiry counts as retained because the removal was not proven.
async fn remove_record_bounded(record: group_registry::GroupRecord, grace: Duration) -> bool {
    tokio::time::timeout(grace, remove_record_off_runtime(record))
        .await
        .unwrap_or(true)
}

/// Bounds private-directory cleanup so a stalled filesystem cannot wedge the caller past the grace; expiry reports unproven cleanup rather than claiming the files are gone.
pub(crate) async fn bounded_cleanup(
    dir: PrivateDir,
    grace: Duration,
) -> Result<(), CleanupFailure> {
    match tokio::time::timeout(grace, dir.cleanup_async()).await {
        Ok(cleanup) => cleanup,
        Err(_) => Err(cleanup_unproven()),
    }
}

/// Blocking filesystem and `/proc` jobs are admitted through this many slots. A job that has started holds its slot until it returns rather than until its caller stops waiting.
/// A caller that times out leaves a started job running; without the slot, repeated sends against a stalled filesystem would pile up detached jobs, their captured descriptors, and pool threads without bound.
pub(crate) const BLOCKING_SLOTS: usize = 4 * super::config::MAX_BACKEND_PROCESSES;

fn blocking_slots() -> &'static Arc<tokio::sync::Semaphore> {
    static SLOTS: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    SLOTS.get_or_init(|| Arc::new(tokio::sync::Semaphore::new(BLOCKING_SLOTS)))
}

/// Whether every blocking filesystem job of this process has returned.
///
/// A waiter that stops waiting for a job that has started leaves it running, and the job keeps its slot until it returns. A private-directory creation or a record publication that a run stopped waiting for is such a job, and its entry reaches the registry when it returns. Free slots therefore mean that every entry this process will write is already on disk.
///
/// A dropped [`PrivateDir`] hands its removal to the cleanup thread, which holds no slot, so the removals that thread still owes are counted beside the slots.
pub(crate) fn filesystem_jobs_idle() -> bool {
    blocking_slots().available_permits() == BLOCKING_SLOTS
        && DEFERRED_REMOVALS.load(std::sync::atomic::Ordering::Acquire) == 0
}

/// The removals the cleanup thread has accepted and has yet to finish.
static DEFERRED_REMOVALS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The removals of private directories that returned an error or were never attempted, counted under the directory that held each one, for the life of the process. A failure to empty the shared working directory behind a run is counted with those of that run.
///
/// The count says that a removal is unproven and not what stands on the disk. Behind an error the directory may stand whole or in part, under its own name or another, or be gone, and no later job of this process removes what is left. A directory that left its path before the removal ran is no longer under its own name, so the registry cannot answer for it. The removal's own result is the evidence, and it is counted where the removal returns, whether or not its run is still waiting. A removal that is never attempted is counted where that is known: its directory could not be queued, or `create` found no directory it could read the identity of behind its `mkdir`, ahead of any run file. The count is kept by path, so every handle to one state root reads the same count.
fn removal_errors() -> &'static Mutex<std::collections::HashMap<PathBuf, usize>> {
    static ERRORS: OnceLock<Mutex<std::collections::HashMap<PathBuf, usize>>> = OnceLock::new();
    ERRORS.get_or_init(Mutex::default)
}

/// A directory of [`PrivateDir::create`], with the device and inode that the first read behind its `mkdir` found under the path. An entry that took the path ahead of that read is not told apart.
struct MadeDir {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl MadeDir {
    /// `read` records the device and inode of the directory at `path`. A symlink or other non-directory entry yields an error.
    fn read(path: &Path) -> io::Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() {
            return Err(io::Error::other("private temp path is not a fresh dir"));
        }
        Ok(Self {
            path: path.to_owned(),
            device: meta.dev(),
            inode: meta.ino(),
        })
    }

    fn check(&self) -> io::Result<()> {
        let meta = fs::symlink_metadata(&self.path)?;
        if !meta.is_dir() || (meta.dev(), meta.ino()) != (self.device, self.inode) {
            return Err(io::Error::other("another entry took a private dir's path"));
        }
        Ok(())
    }

    /// Removes the directory while it still stands under its path, and counts an error under the directory that holds it. Another entry found under that path is not this run's to remove, and is left. A mount below the directory is left with everything below it, and the removal answers an error. An entry swapped in between `check` and the recursive removal, or a new directory that took the removed one's inode number, is not told apart. If the filesystem reports a different device or inode for the same directory, the removal is refused, and the directory stays for a startup sweep. A Pi or OpenCode run that completed then ends as a transient failure. For an AWS helper's directory the refusal is `TransactionFailure::CleanupUnproven`: its profile source starts no further refresh until the daemon restarts, and serves a request that a cached row still covers.
    fn remove(self) -> io::Result<()> {
        let removed = self.check().and_then(|()| {
            let holder = fs::File::open(self.path.parent().unwrap_or(&self.path))?;
            let name = self.path.file_name().unwrap_or_default();
            crate::store_fs::remove_dir_on_its_mount(&holder, name)
        });
        if removed.is_err() {
            count_removal_error(&self.path);
        }
        removed
    }
}

fn count_removal_error(path: &Path) {
    if let Some(holder) = path.parent() {
        *removal_errors()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(holder.to_owned())
            .or_default() += 1;
    }
}

/// Runs a synchronous `/proc` or filesystem step on the blocking pool so it never stalls a runtime worker.
/// A cancelled or panicked blocking task reads as an unknown answer, and so does a submission that tokio panics in, as it does when the system refuses the pool its first thread. The submission has a task of its own, which holds that panic.
/// The slot moves into the job when it starts, so a stalled job keeps its slot until it returns and callers behind it wait (and time out) instead of adding more.
/// Until then the slot and the work belong to this future. A job that is taken back behind its refusal, or whose caller drops the future first, never runs, and its slot is free again.
pub(crate) async fn off_runtime<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> io::Result<T> {
    let slot = Arc::clone(blocking_slots())
        .acquire_owned()
        .await
        .map_err(|_| io::Error::other("blocking slots are closed"))?;
    let (answer, answered) = tokio::sync::oneshot::channel();
    // The queued job reaches this cell only while the future stands: tokio keeps a refused job in its queue, and reports no `EAGAIN` while the pool has another thread. The slot is dropped last, since the drop of the work can owe a removal that `filesystem_jobs_idle` counts.
    let unstarted = Arc::new(Mutex::new(Some((work, answer, slot))));
    let queued = Arc::downgrade(&unstarted);
    let submission = tokio::spawn(async move {
        tokio::task::spawn_blocking(move || {
            let started = queued.upgrade().and_then(|unstarted| take_ends(&unstarted));
            if let Some((work, answer, _slot)) = started {
                let _ = answer.send(work());
            }
        })
        .await
    });
    let ended = submission.await.flatten();
    // A job that still stands in the cell was refused, and its answer ends here. One that another thread took first has started, so its answer is waited for.
    drop(take_ends(&unstarted));
    answered.await.map_err(|lost| {
        let err = ended.map_or_else(|err| err.to_string(), |()| lost.to_string());
        io::Error::other(format!("blocking task failed: {err}"))
    })
}

/// Takes what stands in the cell. Of a job and a waiter that gives up, the one that comes second finds it empty.
fn take_ends<T>(ends: &Mutex<Option<T>>) -> Option<T> {
    ends.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// Runs a filesystem step on a thread of its own and waits for its answer for `bound` at most.
///
/// A runtime waits for every job of its blocking pool when it is dropped. A job that runs its step through this function returns at the bound, and a step that a stalled filesystem holds stays on its own thread, which ends with the process.
pub(crate) fn within<T: Send + 'static>(
    bound: Duration,
    step: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    let outlasted = || {
        io::Error::new(
            io::ErrorKind::TimedOut,
            "a filesystem step outlasted its bound",
        )
    };
    // A step starts only while its bound has time left.
    if bound.is_zero() {
        return Err(outlasted());
    }
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("bounded-fs-step".to_owned())
        .spawn(move || {
            let _ = answer.send(step());
        })?;
    answered.recv_timeout(bound).map_err(|err| match err {
        std::sync::mpsc::RecvTimeoutError::Timeout => outlasted(),
        std::sync::mpsc::RecvTimeoutError::Disconnected => {
            io::Error::other("a filesystem step ended without an answer")
        }
    })?
}

/// Queues a fork on one immortal OS thread and returns the reply channel without waiting.
///
/// `pdeathsig` SIGKILLs a leader when its forking thread exits, so a retiring `spawn_blocking` thread may not fork.
/// The spawn blocks its thread for the whole exec-barrier handshake, so forking on runtime workers would let concurrent runs occupy every worker and stall request handling, cancellation, and shutdown.
/// The job owns the parent-side handshake pipe ends: the raw fd numbers captured by `pre_exec` must stay valid until the fork happens, even when the requesting task gives up first.
///
/// A spawner thread that the system does not start is this run's error, and the next run starts the thread. Whatever the system's reason, the error takes a kind that `spawn_failure` classifies transient, and holds the reason as its inner error (`get_ref`).
fn queue_spawn(
    command: tokio::process::Command,
    pid_report_write: std::os::fd::OwnedFd,
    exec_barrier_read: std::os::fd::OwnedFd,
) -> io::Result<tokio::sync::oneshot::Receiver<io::Result<tokio::process::Child>>> {
    struct SpawnJob {
        command: tokio::process::Command,
        // Held through the fork; dropped once `spawn` returns so the registrar or its waiter sees the pid pipe end when no child reported a pid.
        handshake_fds: (std::os::fd::OwnedFd, std::os::fd::OwnedFd),
        reply: tokio::sync::oneshot::Sender<io::Result<tokio::process::Child>>,
        handle: tokio::runtime::Handle,
    }
    static SPAWNER: Mutex<Option<std::sync::mpsc::SyncSender<SpawnJob>>> = Mutex::new(None);
    let sender = crate::keep_started(&SPAWNER, || {
        // The queue is bounded at the backend-process cap so a stalled spawn causes later runs to fail fast instead of retaining unbounded jobs, pipe descriptors, and blocked registrars.
        let (sender, jobs) =
            std::sync::mpsc::sync_channel::<SpawnJob>(super::config::MAX_BACKEND_PROCESSES);
        std::thread::Builder::new()
            .name("model_execution-spawner".to_owned())
            .spawn(move || {
                // The static sender keeps the channel open, so this loop never ends and the thread outlives every leader it forks.
                while let Ok(mut job) = jobs.recv() {
                    // `tokio::process::Command::spawn` registers `SIGCHLD` interest and needs the caller's runtime entered on this thread.
                    let _guard = job.handle.enter();
                    let spawned = job.command.spawn();
                    #[cfg(all(test, target_os = "linux"))]
                    let spawned = tests::spawn_handshake::behind_spawn(spawned);
                    drop(job.handshake_fds);
                    let _ = job.reply.send(spawned);
                }
            })?;
        Ok(sender)
    })
    .map_err(|refused| io::Error::new(io::ErrorKind::WouldBlock, refused))?;
    let (reply, spawned) = tokio::sync::oneshot::channel();
    sender
        .try_send(SpawnJob {
            command,
            handshake_fds: (pid_report_write, exec_barrier_read),
            reply,
            handle: tokio::runtime::Handle::current(),
        })
        .map_err(|err| match err {
            std::sync::mpsc::TrySendError::Full(_) => io::Error::other(SpawnerBacklogged),
            std::sync::mpsc::TrySendError::Disconnected(_) => {
                io::Error::other("the model_execution-spawner thread is gone")
            }
        })?;
    Ok(spawned)
}

/// Each poll walks all of `/proc`; the backoff bounds how many walks a lingering member costs.
const MEMBER_POLL_MIN: Duration = Duration::from_millis(10);
const MEMBER_POLL_MAX: Duration = Duration::from_millis(250);

fn next_member_poll(current: Duration) -> Duration {
    current.saturating_mul(5).min(MEMBER_POLL_MAX)
}

/// Callers must keep the leader unreaped so its zombie prevents pgid recycling during the poll.
/// Return `false` on deadline expiry; scan failures leave teardown unproven and continue polling.
/// Each scan is raced against the remaining budget: a stalled `/proc` walk or a saturated
/// blocking pool must not extend the advertised bound, so expiry mid-scan reads as unproven.
async fn wait_other_members_gone(group: Option<rustix::process::Pid>, budget: Duration) -> bool {
    let Some(pid) = group else { return true };
    let pgid = pid.as_raw_nonzero().get();
    let deadline = tokio::time::Instant::now() + budget;
    let mut poll = MEMBER_POLL_MIN;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            return false;
        }
        let empty = tokio::time::timeout(
            remaining,
            off_runtime(move || group_registry::group_has_other_members(pgid)),
        )
        .await;
        match empty {
            Ok(scan) => {
                if matches!(scan, Ok(Ok(false))) {
                    return true;
                }
            }
            Err(_) => return false,
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(poll).await;
        poll = next_member_poll(poll);
    }
}

/// Send the final `SIGKILL` before reaping so the zombie pins the pgid.
async fn terminate_group(
    group: Option<rustix::process::Pid>,
    child: &mut tokio::process::Child,
    grace: Duration,
) -> io::Result<()> {
    kill_group(group, rustix::process::Signal::TERM)?;
    if group.is_none() {
        let _ = child.start_kill();
    }
    let mut exit = wait_exited_unreaped(group, grace).await;
    if exit == LeaderExit::Running {
        kill_group(group, rustix::process::Signal::KILL)?;
        let _ = child.start_kill();
        // SIGKILL cannot be caught; the bound limits time spent waiting for exit.
        exit = wait_exited_unreaped(group, grace).await;
    }
    let signalled = kill_group_fenced(group, exit, rustix::process::Signal::KILL, grace).await;
    // Check that no other group members remain before reaping the leader so its zombie pins the pgid.
    // Wait for members to disappear rather than treating `SIGKILL` delivery as teardown proof.
    let members_gone = wait_other_members_gone(group, grace).await;
    // Bound `child.wait()` by `grace` to prevent an unreapable leader from blocking teardown indefinitely.
    // A wait error is as unproven as a timeout: `wait_other_members_gone` excludes the leader, so only a successful reap proves it gone.
    if !matches!(tokio::time::timeout(grace, child.wait()).await, Ok(Ok(_))) {
        return Err(io::Error::other(
            "harness leader was not reapable within the termination grace",
        ));
    }
    if !members_gone {
        return Err(io::Error::other(
            "harness group members could not be confirmed stopped within the termination grace",
        ));
    }
    signalled
}

/// Ends what `enter_work_dir` began behind a child that is proven gone: empties the shared working directory, where the run had it, and gives its lock back. It has a grace of its own, as `bounded_cleanup` has. A failure is one of the run's cleanup. It is counted beside those of `run_dir`, the run's private directory, so a shutdown reports it, also where the job never started; the next run that enters empties the directory, and the count stays.
pub(crate) async fn leave_work_dir(
    held: Option<std::os::fd::OwnedFd>,
    run_dir: PathBuf,
    limits: &SubprocessLimits,
) -> Result<(), CleanupFailure> {
    let Some(held) = held else { return Ok(()) };
    /// Counts an emptying under the run's directory when it is dropped with that directory in it.
    struct Unproven(Option<PathBuf>);
    impl Drop for Unproven {
        fn drop(&mut self) {
            if let Some(run_dir) = &self.0 {
                count_removal_error(run_dir);
            }
        }
    }
    let mut unproven = Unproven(Some(run_dir));
    let emptied = off_runtime(move || {
        let emptied = group_registry::empty_dir(&held);
        if emptied.is_ok() {
            unproven.0.take();
        }
        emptied
    });
    let left = tokio::time::timeout(limits.termination_grace, emptied).await;
    let left = left.map_err(|_| cleanup_unproven())?.flatten();
    left.map_err(|err| CleanupFailure { kind: err.kind() })
}

/// Report sensitive-file cleanup failures by error kind only; never include paths or file contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanupFailure {
    pub kind: io::ErrorKind,
}

/// The provider fallback uses `CleanupFailure`'s `Display` text as its retry discriminator.
/// The Pi fallback gate does not retry after cleanup leaves private prompt material on disk.
pub(crate) const CLEANUP_FAILURE_MARKER: &str = "cleanup failed";

/// Settlement uses this text to recognize a retained crash-ownership record in a terminal message.
pub(crate) const RECORD_RETAINED_MARKER: &str = "could not remove its crash-ownership record";

impl std::fmt::Display for CleanupFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "sensitive temp {CLEANUP_FAILURE_MARKER} ({})", self.kind)
    }
}

/// A cleanup whose blocking work was still in flight when the caller stopped waiting; residue may exist, so the run reports a cleanup failure rather than claiming the files are gone.
pub(crate) fn cleanup_unproven() -> CleanupFailure {
    CleanupFailure {
        kind: io::ErrorKind::TimedOut,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SetupAbort {
    Cancelled,
    DeadlineExpired,
}

/// Races one pre-spawn setup step against cancellation and the setup deadline so a stalled filesystem cannot wedge cancel, delete, or shutdown before a child exists.
/// The caller keeps the pinned step and decides whether to grace-wait it for accurate residue reporting.
pub(crate) async fn race_setup<F: std::future::Future + Unpin>(
    cancel: &CancellationToken,
    deadline: tokio::time::Instant,
    step: &mut F,
) -> Result<F::Output, SetupAbort> {
    tokio::select! {
        biased;
        () = cancel.cancelled() => Err(SetupAbort::Cancelled),
        () = tokio::time::sleep_until(deadline) => Err(SetupAbort::DeadlineExpired),
        value = step => Ok(value),
    }
}

/// Terminal for a run stopped during pre-spawn setup; no child existed, so there is no teardown question.
pub(crate) fn setup_aborted_terminal(harness: Harness, abort: SetupAbort) -> BackendTerminal {
    let name = harness.as_str();
    let message = match abort {
        SetupAbort::Cancelled => format!("{name} backend run was cancelled during setup"),
        SetupAbort::DeadlineExpired => {
            format!("{name} backend setup exhausted the run budget")
        }
    };
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Transient,
        message,
        retry_after_secs: None,
        provider_code: None,
    })
}

/// This run's sensitive files use a fresh directory forced to `0700` despite the inherited umask.
/// Cleanup failures remain observable because callers handle cleanup explicitly.
/// `Drop` backstops early-return paths with best-effort cleanup.
pub struct PrivateDir {
    made: Option<MadeDir>,
}

impl PrivateDir {
    /// Makes a fresh `0700` directory in the run root of `root`.
    ///
    /// `prefix` is a nonempty part of one file name, with no `/`. The startup sweep and `own_residue` pass over a directory made under any other prefix, so a crash would leave its files.
    pub fn create(root: &group_registry::StateRoot, prefix: &str) -> io::Result<Self> {
        use std::os::unix::fs::DirBuilderExt;
        // The crash sweeper removes directories in the run root whose names identify their creator.
        // The crash sweeper removes stale prompt and transcript directories.
        let base = root.run_root()?;
        let owner_boot = group_registry::owner_boot_tag()?;
        let owner_pid = std::process::id();
        let owner_start = group_registry::owner_start_time()?;
        // Requesting `0700` at `mkdir(2)` prevents a permissive umask from exposing the new directory before `set_permissions` runs.
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        for _ in 0..16 {
            let mut nonce = [0u8; 8];
            getrandom::getrandom(&mut nonce)
                .map_err(|_| io::Error::other("temp-dir nonce generation failed"))?;
            // For the sweep to recognize the directory, `candidate` must use the name format that `group_registry::run_dir_owner` accepts, including a nonempty prefix.
            let candidate = base.join(format!(
                "{prefix}-{owner_boot}-{owner_pid}-{owner_start}-{:016x}",
                u64::from_le_bytes(nonce)
            ));
            // `DirBuilder::create` rejects existing entries, including symlinks, so success uses a previously absent pathname.
            match builder.create(&candidate) {
                Ok(()) => {
                    // Without an identity, a removal by path could take another entry. A failed read is therefore counted, and what stands there is left for a startup sweep. A read that succeeds can have found a replacement directory, which the guard then tracks.
                    let made = MadeDir::read(&candidate)
                        .inspect_err(|_| count_removal_error(&candidate))?;
                    return Self::finish(made);
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(err),
            }
        }
        Err(io::Error::other("could not allocate a fresh private dir"))
    }

    /// The steps of `create` behind the identity read. A step that fails removes the directory here, so a refused removal is counted before the caller sees the error.
    fn finish(made: MadeDir) -> io::Result<Self> {
        // The umask can restrict the `mkdir(2)` mode, so `set_permissions` sets `0700`. It follows a link, so `check` comes after it. `check` finds an entry that still stands there and undoes no mode change made through a link.
        let ready = fs::set_permissions(&made.path, fs::Permissions::from_mode(0o700))
            .and_then(|()| made.check());
        if let Err(err) = ready {
            let _ = made.remove();
            return Err(err);
        }
        Ok(Self { made: Some(made) })
    }

    pub fn path(&self) -> &Path {
        &self.made.as_ref().expect("live until cleanup").path
    }

    /// `create` walks the registry tree and reads `/proc`, so async callers run it on the blocking pool.
    pub async fn create_async(
        root: group_registry::StateRoot,
        prefix: &'static str,
    ) -> io::Result<Self> {
        off_runtime(move || Self::create(&root, prefix)).await?
    }

    /// A fresh private directory together with the shared working directory of `root`, resolved in one hop on the blocking pool.
    /// The working directory is validated first, so a refused one creates no private directory.
    pub(crate) async fn create_with_work_dir_async(
        root: group_registry::StateRoot,
        prefix: &'static str,
    ) -> io::Result<(Self, PathBuf)> {
        off_runtime(move || {
            let work_dir = root.work_dir()?;
            let dir = Self::create(&root, prefix)?;
            Ok((dir, work_dir))
        })
        .await?
    }

    /// A fresh private directory and a working directory that no other OpenCode run is in: the shared one where `enter_work_dir` gives it to this run, else the private one. It is for a harness that takes configuration and code from its working directory. The caller keeps the descriptor until its child has ended, and gives it to [`leave_work_dir`] then. Where the child is not proven gone, the caller keeps the descriptor open for the life of the process, so that no later OpenCode run is in the shared directory beside what survived. Dropping it gives the lock back and empties nothing; the next run that enters does. A child that is forked meanwhile has a copy up to its `exec`, and a run that asks in that moment starts in its private directory.
    pub(crate) async fn create_with_own_work_dir_async(
        root: group_registry::StateRoot,
        prefix: &'static str,
    ) -> io::Result<(Self, PathBuf, Option<std::os::fd::OwnedFd>)> {
        let entered = root.clone();
        let held = off_runtime(move || entered.enter_work_dir()).await??;
        let (dir, shared) = Self::create_with_work_dir_async(root, prefix).await?;
        let work_dir = held.as_ref().map_or(dir.path().into(), |_| shared);
        Ok((dir, work_dir, held))
    }

    /// Creates `name` as a fresh regular file forced to `0600` regardless of the inherited umask.
    pub fn write_private(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        Self::write_private_at(self.path(), name, bytes)
    }

    /// The managed data directory can sit on a slow filesystem, so async callers run the open/write/chmod sequence on the blocking pool.
    pub async fn write_private_async(&self, name: String, bytes: Vec<u8>) -> io::Result<PathBuf> {
        let dir = self.path().to_path_buf();
        off_runtime(move || Self::write_private_at(&dir, &name, &bytes)).await?
    }

    pub(crate) fn write_private_at(dir: &Path, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        use std::io::Write;
        let path = dir.join(name);
        // `create_new` rejects existing entries and symlinks, so success uses a previously absent pathname.
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)?;
        file.write_all(bytes)?;
        // No `fsync`: the child reads this file before cleanup.
        drop(file);
        // The `open(2)` mode is umask-filtered, so `set_permissions` forces `0600`.
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
        let meta = fs::symlink_metadata(&path)?;
        if !meta.file_type().is_file() || meta.file_type().is_symlink() {
            return Err(io::Error::other("private temp file is not a fresh file"));
        }
        Ok(path)
    }

    /// `merge_cleanup` propagates cleanup failures to the run terminal.
    ///
    /// `cleanup` reads the entry under its path before it deletes anything. If that is no directory, or its device or inode is not the recorded one, `cleanup` deletes nothing and returns `ErrorKind::Other`; if nothing stands there, it returns `ErrorKind::NotFound`. An error of the removal itself can leave the directory in part, and where the kernel does not tell the mount of a directory that error is `ErrorKind::Other` too. [`Self::cleanup_async`] also returns `ErrorKind::Other` if its blocking task fails, so the kind alone does not prove a replacement.
    pub fn cleanup(mut self) -> Result<(), CleanupFailure> {
        let made = self.made.take().expect("cleanup runs once");
        made.remove()
            .map_err(|err| CleanupFailure { kind: err.kind() })
    }

    /// The child controls the size of the tree under `HOME`, so the recursive delete runs on the blocking pool.
    /// A failed blocking task still reports a cleanup failure so no path can claim the private files are gone without proof.
    pub async fn cleanup_async(self) -> Result<(), CleanupFailure> {
        match off_runtime(move || self.cleanup()).await {
            Ok(result) => result,
            Err(_) => Err(CleanupFailure {
                kind: io::ErrorKind::Other,
            }),
        }
    }
}

impl Drop for PrivateDir {
    /// A guard can be dropped on a runtime worker (a cleanup future abandoned while waiting for a blocking slot), so the recursive delete is handed to the cleanup thread rather than run inline.
    fn drop(&mut self) {
        if let Some(made) = self.made.take() {
            defer_remove_dir(made);
        }
    }
}

/// One immortal thread performs best-effort removals for dropped [`PrivateDir`] guards.
/// The queue is bounded like the spawn queue; a directory that cannot be queued stays for the startup run-dir sweep, which is the same fallback a failed removal already relies on.
/// A removal that returns an error, a directory that cannot be queued, and one whose cleanup thread does not start are each counted as a removal error.
fn defer_remove_dir(made: MadeDir) {
    use std::sync::atomic::Ordering;
    static CLEANUP: Mutex<Option<std::sync::mpsc::SyncSender<MadeDir>>> = Mutex::new(None);
    let sender = crate::keep_started(&CLEANUP, || {
        let (sender, dirs) = std::sync::mpsc::sync_channel::<MadeDir>(BLOCKING_SLOTS);
        std::thread::Builder::new()
            .name("model_execution-cleanup".to_owned())
            .spawn(move || {
                while let Ok(made) = dirs.recv() {
                    // The error is counted before the removal leaves the outstanding count, so a reader that sees no removal outstanding also sees the error.
                    let _ = made.remove();
                    DEFERRED_REMOVALS.fetch_sub(1, Ordering::Release);
                }
            })?;
        Ok(sender)
    });
    let Ok(sender) = sender else {
        count_removal_error(&made.path);
        return;
    };
    DEFERRED_REMOVALS.fetch_add(1, Ordering::Release);
    if let Err(
        std::sync::mpsc::TrySendError::Full(made)
        | std::sync::mpsc::TrySendError::Disconnected(made),
    ) = sender.try_send(made)
    {
        count_removal_error(&made.path);
        DEFERRED_REMOVALS.fetch_sub(1, Ordering::Release);
    }
}

/// A cleanup failure converts a completed run to a failure because sensitive files may remain.
pub fn merge_cleanup(
    terminal: BackendTerminal,
    cleanup: Result<(), CleanupFailure>,
) -> BackendTerminal {
    let Err(failure) = cleanup else {
        return terminal;
    };
    match terminal {
        BackendTerminal::Completed { finish_reason } => BackendTerminal::Failed(BackendError {
            class: ErrorClass::Transient,
            message: format!(
                "run completed ({}) but {failure}; success withheld",
                finish_reason.as_wire_str()
            ),
            retry_after_secs: None,
            provider_code: None,
        }),
        BackendTerminal::Failed(mut error) => {
            error.message = format!("{}; additionally {failure}", error.message);
            BackendTerminal::Failed(error)
        }
        BackendTerminal::SourceFailed(mut error) => {
            error.message = format!("{}; additionally {failure}", error.message);
            BackendTerminal::SourceFailed(error)
        }
        // `merge_cleanup` must not downgrade an unresolved teardown failure.
        // Cancel and delete must not claim work stopped while teardown remains unresolved.
        BackendTerminal::FailedUnresolved(mut error) => {
            error.message = format!("{}; additionally {failure}", error.message);
            BackendTerminal::FailedUnresolved(error)
        }
    }
}

/// `terminal_reports_cleanup_residue` is the settlement-side discriminator for private run files left on disk.
/// The supervisor latches it before a committed cancellation terminal replaces the backend terminal that carries the failure text.
/// `Completed` never carries residue because `merge_cleanup` converts a completed run with a cleanup failure to `Failed`.
pub(crate) fn terminal_reports_cleanup_residue(terminal: &BackendTerminal) -> bool {
    terminal_message(terminal).is_some_and(|message| message.contains(CLEANUP_FAILURE_MARKER))
}

/// `terminal_reports_record_residue` is the settlement-side discriminator for a retained crash-ownership record.
/// A retained record outlives the run, so settlement must observe it even when a cancellation terminal replaces the backend terminal.
pub(crate) fn terminal_reports_record_residue(terminal: &BackendTerminal) -> bool {
    terminal_message(terminal).is_some_and(|message| message.contains(RECORD_RETAINED_MARKER))
}

fn terminal_message(terminal: &BackendTerminal) -> Option<&str> {
    match terminal {
        BackendTerminal::Completed { .. } => None,
        BackendTerminal::Failed(error)
        | BackendTerminal::FailedUnresolved(error)
        | BackendTerminal::SourceFailed(error) => Some(&error.message),
    }
}

/// `RegistrationTeardownUnproven` marks a spawn error whose pre-prompt process group was not proven torn down.
/// Crash-ownership registration failure leaves no registry record for a successor to sweep.
/// The marker requires a spawn whose reply was lost, or a teardown that `settle_reply` did not prove: behind a missing registry record, or behind a spawn error that left the leader unreaped. A published record stays then.
/// Cancel, delete, and shutdown latch `work_unresolved` for `BackendTerminal::FailedUnresolved`.
/// `work_unresolved` prevents shutdown from claiming an unproven teardown.
/// The field says what happened, and `spawn_failure` quotes this text whole.
#[derive(Debug)]
struct RegistrationTeardownUnproven(&'static str);

impl std::fmt::Display for RegistrationTeardownUnproven {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self(what) = self;
        write!(
            f,
            "{what}; the process group \
             could not be confirmed stopped"
        )
    }
}

impl std::error::Error for RegistrationTeardownUnproven {}

/// Crash-ownership registration failed and the child aborted before exec, so no prompt bytes or provider work exist and a later attempt can succeed; `spawn_failure` classifies this transient.
#[derive(Debug)]
struct RegistrationFailed;

impl std::fmt::Display for RegistrationFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "crash-ownership registration failed before the child could start"
        )
    }
}

impl std::error::Error for RegistrationFailed {}

/// The spawner's bounded queue is full behind a stalled harness start; no child was forked for this run, so a later attempt can succeed and `spawn_failure` classifies this transient.
#[derive(Debug)]
struct SpawnerBacklogged;

impl std::fmt::Display for SpawnerBacklogged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the spawn queue is full behind a stalled harness start")
    }
}

impl std::error::Error for SpawnerBacklogged {}

/// Spawn failed after publishing a crash-ownership record whose removal also failed.
/// Its `Display` carries [`RECORD_RETAINED_MARKER`] so settlement latches the retained record.
#[derive(Debug)]
struct SpawnRecordRetained {
    kind: io::ErrorKind,
}

impl std::fmt::Display for SpawnRecordRetained {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "run could not start ({}); additionally the backend {RECORD_RETAINED_MARKER}",
            self.kind
        )
    }
}

impl std::error::Error for SpawnRecordRetained {}

/// A shared wall-clock budget can elapse during setup, before a child exists to time out.
/// A later attempt can still fit the budget, so the class is transient.
pub(crate) fn budget_exhausted_failure(harness: Harness) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Transient,
        message: format!(
            "{} backend exhausted its run budget before the child started",
            harness.as_str()
        ),
        retry_after_secs: None,
        provider_code: None,
    })
}

/// Whether a `run` error leaves the process group or its crash record unresolved.
pub(crate) fn spawn_error_residue(err: &io::Error) -> (bool, bool) {
    let inner = err.get_ref();
    (
        inner.is_some_and(|inner| inner.is::<RegistrationTeardownUnproven>()),
        inner.is_some_and(|inner| inner.is::<SpawnRecordRetained>()),
    )
}

pub(crate) fn spawn_failure(harness: Harness, err: &io::Error) -> BackendTerminal {
    if err
        .get_ref()
        .is_some_and(|inner| inner.is::<RegistrationTeardownUnproven>())
    {
        return BackendTerminal::FailedUnresolved(BackendError {
            class: ErrorClass::Transient,
            message: format!("{} backend {err}", harness.as_str()),
            retry_after_secs: None,
            provider_code: None,
        });
    }
    if err
        .get_ref()
        .is_some_and(|inner| inner.is::<RegistrationFailed>())
    {
        return BackendTerminal::Failed(BackendError {
            class: ErrorClass::Transient,
            message: format!(
                "{} backend crash-ownership registration failed before \
                 the child could start; the run may be retried",
                harness.as_str()
            ),
            retry_after_secs: None,
            provider_code: None,
        });
    }
    if err
        .get_ref()
        .is_some_and(|inner| inner.is::<SpawnerBacklogged>())
    {
        return BackendTerminal::Failed(BackendError {
            class: ErrorClass::Transient,
            message: format!(
                "{} backend spawn queue is full behind a stalled harness \
                 start; the run may be retried",
                harness.as_str()
            ),
            retry_after_secs: None,
            provider_code: None,
        });
    }
    if let Some(retained) = err
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<SpawnRecordRetained>())
    {
        return BackendTerminal::Failed(BackendError {
            class: spawn_error_class(retained.kind),
            message: format!(
                "{} backend run could not start ({}); additionally the {} backend {RECORD_RETAINED_MARKER}",
                harness.as_str(),
                retained.kind,
                harness.as_str(),
            ),
            retry_after_secs: None,
            provider_code: None,
        });
    }
    BackendTerminal::Failed(BackendError {
        class: spawn_error_class(err.kind()),
        message: format!(
            "{} backend run could not start ({})",
            harness.as_str(),
            err.kind()
        ),
        retry_after_secs: None,
        provider_code: None,
    })
}

fn spawn_error_class(kind: io::ErrorKind) -> ErrorClass {
    match kind {
        io::ErrorKind::WouldBlock | io::ErrorKind::OutOfMemory => ErrorClass::Transient,
        _ => ErrorClass::Permanent,
    }
}

pub(crate) fn credential_failure(harness: Harness, error: CredentialRowError) -> BackendTerminal {
    harness_unavailable_failure(harness, error.subreason())
}

pub(crate) fn harness_unavailable_failure(
    harness: Harness,
    reason: &'static str,
) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: format!("{} {HARNESS_UNAVAILABLE_DETAIL}{reason}", harness.as_str()),
        retry_after_secs: None,
        provider_code: None,
    })
}

/// The parser returns `None` for ends it should interpret from the transcript.
/// Classification may use bounded stderr for the error class but never quote child output.
pub(crate) fn abnormal_end_terminal(
    harness: Harness,
    end: SubprocessEnd,
    stderr: &[u8],
    limits: &SubprocessLimits,
) -> Option<BackendTerminal> {
    let name = harness.as_str();
    let error = match end {
        SubprocessEnd::Exited(0) | SubprocessEnd::DrainKilled => return None,
        SubprocessEnd::Exited(code) => {
            let stderr_text = String::from_utf8_lossy(stderr);
            BackendError {
                class: classify_failure_text(&stderr_text),
                message: format!("{name}{EXIT_STATUS_DETAIL}{code}"),
                retry_after_secs: retry_after_secs_in_text(&stderr_text),
                provider_code: None,
            }
        }
        SubprocessEnd::Signaled => BackendError {
            class: ErrorClass::Permanent,
            message: format!("{name} backend was terminated by a signal"),
            retry_after_secs: None,
            provider_code: None,
        },
        SubprocessEnd::TimedOut => BackendError {
            class: ErrorClass::Transient,
            message: format!("{name}{TIMED_OUT_DETAIL}{}s", limits.run_timeout.as_secs()),
            retry_after_secs: None,
            provider_code: None,
        },
        SubprocessEnd::Cancelled => BackendError {
            class: ErrorClass::Transient,
            message: format!("{name} backend run was cancelled"),
            retry_after_secs: None,
            provider_code: None,
        },
        SubprocessEnd::StdoutOverflow | SubprocessEnd::StderrOverflow => BackendError {
            class: ErrorClass::Permanent,
            message: format!("{name} backend exceeded its bounded output limit"),
            retry_after_secs: None,
            provider_code: None,
        },
        // A pipe I/O failure does not classify the request, so a retry can succeed.
        SubprocessEnd::CaptureFailed => BackendError {
            class: ErrorClass::Transient,
            message: format!("{name} backend output capture failed"),
            retry_after_secs: None,
            provider_code: None,
        },
        // An unreapable exit status does not classify the request either.
        SubprocessEnd::ExitUnknown => BackendError {
            class: ErrorClass::Transient,
            message: format!("{name} backend exit status could not be determined"),
            retry_after_secs: None,
            provider_code: None,
        },
        // An unproven teardown is transient because a later run may be permitted.
        // The terminal must report that the work did not settle.
        // The supervisor must not treat `BackendTerminal::FailedUnresolved` as proof that the work stopped.
        SubprocessEnd::TeardownUnconfirmed => {
            return Some(BackendTerminal::FailedUnresolved(BackendError {
                class: ErrorClass::Transient,
                message: format!("{name} backend process group teardown was not confirmed"),
                retry_after_secs: None,
                provider_code: None,
            }));
        }
    };
    Some(BackendTerminal::Failed(error))
}

/// A bounded parse failure records structural position, never line content.
pub(crate) fn parse_failure(harness: Harness, detail: &str) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: format!("{} backend output rejected: {detail}", harness.as_str()),
        retry_after_secs: None,
        provider_code: None,
    })
}

/// Authentication and context-overflow classes are checked first because their phrasing can also mention retries.
pub(crate) fn classify_failure_text(text: &str) -> ErrorClass {
    let lower = text.to_ascii_lowercase();
    // Bedrock reports unrecognized and expired credentials as HTTP 403 exceptions.
    // `AccessDeniedException` is also a 403 but denies one model or inference profile; an auth class would block every model of the provider, so it is checked before the 403 rule.
    // An expired or invalid Bedrock session token surfaces as `ExpiredToken` or names the security token.
    const AUTH: [&str; 8] = [
        "api key",
        "unauthorized",
        "authentication",
        "credential",
        "forbidden",
        "unrecognizedclientexception",
        "expiredtoken",
        "security token",
    ];
    const AUTH_CODES: [&str; 2] = ["401", "403"];
    const OVERFLOW: [&str; 20] = [
        "context length",
        "context window",
        "prompt is too long",
        "prompt too long",
        "maximum context",
        "context_length",
        "context length exceeded",
        "input is too long",
        "input token count",
        "maximum prompt length is",
        "reduce the length of the messages",
        "maximum model length is",
        "exceeds the limit of",
        "exceeds the available context size",
        "greater than the context length",
        "exceeded model token limit",
        "request entity too large",
        "too large for model with",
        "model_context_window_exceeded",
        "context size has been exceeded",
    ];
    // Bedrock names: ThrottlingException, ServiceUnavailableException, InternalServerException, ModelErrorException, ModelTimeoutException, ModelNotReadyException.
    const TRANSIENT: [&str; 28] = [
        "rate limit",
        "rate_limit",
        "overloaded",
        "timeout",
        "timed out",
        "temporarily",
        "try again",
        "trying again",
        "unavailable",
        "throttl",
        "too many requests",
        "internal server error",
        "internalserverexception",
        "bad gateway",
        "modelerrorexception",
        "modelnotreadyexception",
        "modelstreamerrorexception",
        // Pi's words for the exception above.
        "model stream error",
        // An answer that has begun ends with an error that has no status. These are the words that the providers have for one of their own.
        "server_error",
        "the server had an error",
        "api_error",
        "internal error",
        "resourceexhausted",
        "resource_exhausted",
        "high demand",
        "at capacity",
        "retry your request",
        "try your request again",
    ];
    const TRANSIENT_CODES: [&str; 3] = ["429", "503", "529"];
    const SERVER_ERROR_CODES: [&str; 3] = ["500", "502", "504"];
    // Explicit rate-limit evidence outranks the broad authentication phrases: "rate limit exceeded for this API key" is a retry-after condition, not a missing credential.
    if ["rate limit", "rate_limit"]
        .iter()
        .any(|needle| lower.contains(needle))
        || contains_status_code(&lower, "429")
    {
        return ErrorClass::Transient;
    }
    if lower.contains("accessdeniedexception") {
        return ErrorClass::Permanent;
    }
    if AUTH.iter().any(|needle| lower.contains(needle))
        || AUTH_CODES
            .iter()
            .any(|code| contains_status_code(&lower, code))
    {
        return ErrorClass::AuthRequired;
    }
    if OVERFLOW.iter().any(|needle| lower.contains(needle)) {
        return ErrorClass::ContextOverflow;
    }
    if TRANSIENT.iter().any(|needle| lower.contains(needle))
        || TRANSIENT_CODES
            .iter()
            .any(|code| contains_status_code(&lower, code))
        || SERVER_ERROR_CODES
            .iter()
            .any(|code| contains_server_error_code(&lower, code))
    {
        return ErrorClass::Transient;
    }
    ErrorClass::Permanent
}

/// Whether a harness's error text tells of a connection to the provider that failed or broke off, which is no refusal by the provider. A part of the answer can have come. It does not change the error's class.
pub(crate) fn names_lost_connection(text: &str) -> bool {
    const LOST: [&str; 27] = [
        "connection error",
        "connection reset",
        "unable to connect",
        "fetch failed",
        "socket hang up",
        "socket connection was closed",
        "other side closed",
        "websocket closed",
        "network error",
        "network_error",
        "econnrefused",
        "econnreset",
        "etimedout",
        "enotfound",
        "eai_again",
        "connection refused",
        "connection closed",
        "connection lost",
        "epipe",
        "econnaborted",
        "stream was interrupted",
        // Node.js on an HTTP/2 stream that the other side ended, or whose session was gone before the request, and what Bedrock's client makes of it.
        "stream closed with error code",
        "pending stream has been canceled",
        "http2 request did not get a response",
        // Pi's words, for each of its providers, where a stream ends without its last event.
        "stream ended without",
        "stream ended before",
        "stream closed before",
    ];
    let lower = text.trim().to_ascii_lowercase();
    // The whole text that Node's `fetch` has for a response that broke off.
    lower == "terminated" || LOST.iter().any(|needle| lower.contains(needle))
}

/// The message for an error whose `text` [`names_lost_connection`]. One where no connection came to stand is told apart: the provider got no request, so the call cost nothing.
pub(crate) fn connection_lost(harness: Harness, text: &str) -> String {
    const UNREACHED: [&str; 6] = [
        "connection refused",
        "unable to connect",
        "econnrefused",
        "connect etimedout",
        "enotfound",
        "eai_again",
    ];
    let lower = text.to_ascii_lowercase();
    let detail = if UNREACHED.iter().any(|needle| lower.contains(needle)) {
        super::backend::UNREACHED_DETAIL
    } else {
        " connection to the provider failed or broke off"
    };
    format!("{}{detail}", harness.as_str())
}

/// A substring match misreads `401` in `req-40123` or `req-x401abc`.
/// Boundaries are non-alphanumeric on both sides, so `status 401`, `(401)`, and `401:` match while `x401abc` does not.
fn contains_status_code(haystack: &str, code: &str) -> bool {
    status_code_matches(haystack, code).next().is_some()
}

/// Stack traces, size limits, and log timestamps print `500`, `502`, and `504` as plain numbers, so a bounded match alone would retry deterministic failures.
/// A server-error code counts only in parentheses or directly after the word `status`, `statuscode`, `http`, or `code`; spaces, `:`, `=`, quotes, and an HTTP version such as `/1.1` may separate the word from the code.
/// `error` is not a status word: `validation error: 500 characters maximum` is a size limit.
fn contains_server_error_code(haystack: &str, code: &str) -> bool {
    status_code_matches(haystack, code).any(|index| {
        let before = &haystack[..index];
        if before.ends_with('(') && haystack[index + code.len()..].starts_with(')') {
            return true;
        }
        let word = before
            .trim_end_matches([' ', ':', '=', '"', '\''])
            .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.')
            .trim_end_matches('/')
            .rsplit(|c: char| !c.is_ascii_alphanumeric())
            .next()
            .unwrap_or_default();
        matches!(word, "status" | "statuscode" | "http" | "code")
    })
}

/// Yields the byte index of each occurrence of `code` bounded by non-alphanumeric characters or the ends of `haystack`.
fn status_code_matches<'a>(haystack: &'a str, code: &'a str) -> impl Iterator<Item = usize> + 'a {
    haystack.match_indices(code).filter_map(move |(index, _)| {
        let before = haystack[..index].chars().next_back();
        let after = haystack[index + code.len()..].chars().next();
        (before.is_none_or(|c| !c.is_ascii_alphanumeric())
            && after.is_none_or(|c| !c.is_ascii_alphanumeric()))
        .then_some(index)
    })
}

/// The parser caps retry delays from untrusted provider text.
pub(crate) const MAX_RETRY_AFTER_SECS: u64 = 3600;

/// The parser extracts only explicit retry delays from provider failure text and clamps them to [`MAX_RETRY_AFTER_SECS`].
///
pub(crate) fn retry_after_secs_in_text(text: &str) -> Option<u64> {
    let lower = text.to_ascii_lowercase();
    let mut saw_verb = false;
    let mut saw_delay_keyword = false;
    let mut pending: Option<u64> = None;
    let tokens = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty());
    for token in tokens {
        // After an explicit delay, an unrecognized following token leaves the delay in seconds.
        if let Some(value) = pending {
            return Some(apply_delay_unit(value, token));
        }
        if saw_delay_keyword {
            saw_delay_keyword = false;
            if let Some((value, unit)) = split_delay_number(token) {
                if unit.is_empty() {
                    pending = Some(value);
                    continue;
                }
                return Some(apply_delay_unit(value, unit));
            }
        }
        if saw_verb {
            saw_verb = false;
            if matches!(token, "after" | "in") {
                saw_delay_keyword = true;
                continue;
            }
        }
        match token {
            // Exact matching prevents `retrieval after 300 items` from being parsed as a retry delay.
            "retry" | "retries" | "retried" | "retrying" => saw_verb = true,
            // `retryAfter` lowercases to `retryafter`, so it is treated as an explicit retry-delay marker.
            "retryafter" => saw_delay_keyword = true,
            _ => {}
        }
    }
    pending.map(|value| value.min(MAX_RETRY_AFTER_SECS))
}

/// A digit run that overflows `u64` clamps to `MAX_RETRY_AFTER_SECS` rather than discarding the retry signal.
fn split_delay_number(token: &str) -> Option<(u64, &str)> {
    let digits_end = token
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(token.len());
    if digits_end == 0 {
        return None;
    }
    let value = token[..digits_end].parse().unwrap_or(MAX_RETRY_AFTER_SECS);
    Some((value, &token[digits_end..]))
}

fn apply_delay_unit(value: u64, unit: &str) -> u64 {
    let secs = match unit {
        // A bare number after an explicit delay keyword means seconds.
        "" | "s" | "sec" | "secs" | "second" | "seconds" => value,
        "ms" | "millisecond" | "milliseconds" => value.div_ceil(1000).max(1),
        "m" | "min" | "mins" | "minute" | "minutes" => value.saturating_mul(60),
        "h" | "hr" | "hrs" | "hour" | "hours" => value.saturating_mul(3600),
        // An unrecognized unit after an explicit delay form leaves the number in seconds.
        _ => value,
    };
    secs.min(MAX_RETRY_AFTER_SECS)
}

/// `MAX_LINE_JSON_NODES` caps structural JSON nodes in one harness output line.
///
/// Parsing untyped `serde_json::Value` allocates a node for each array element and object entry, so tiny values can exceed the capture budget's allocation model.
/// Bounding the node count prevents tiny JSON values from amplifying DOM allocation beyond the transcript-sized capture budget.
/// The bound limits node count without limiting line length.
///
pub(crate) const MAX_LINE_JSON_NODES: usize = 32_768;

pub(crate) fn json_nodes_within_bound(text: &str) -> bool {
    let mut nodes = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for byte in text.as_bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if *byte == b'\\' {
                escaped = true;
            } else if *byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            // Each opener or separator admits at most one more node.
            b'{' | b'[' | b',' => {
                nodes += 1;
                if nodes > MAX_LINE_JSON_NODES {
                    return false;
                }
            }
            _ => {}
        }
    }
    true
}

/// The wire admits provider codes only if they match `[A-Za-z0-9_.-]{1,64}`.
/// forwarded.
pub(crate) fn sanitized_provider_code(code: &str) -> Option<String> {
    (!code.is_empty()
        && code.len() <= 64
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')))
    .then(|| code.to_owned())
}

/// A success terminal and an error terminal cannot both be reported.
pub(crate) fn commit_terminal(
    slot: &mut Option<BackendTerminal>,
    terminal: BackendTerminal,
    line_no: usize,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("contradictory terminal at line {line_no}"));
    }
    *slot = Some(terminal);
    Ok(())
}

pub(crate) fn parse_clean_transcript(
    result: &SubprocessResult,
    events: &EventSink,
    parse: impl FnOnce(&[u8]) -> Result<(Vec<BackendEvent>, BackendTerminal), String>,
) -> Result<BackendTerminal, String> {
    if !matches!(
        result.end,
        SubprocessEnd::Exited(0) | SubprocessEnd::DrainKilled
    ) {
        return Err("transcript unavailable".to_owned());
    }
    // Reject transcripts when stdin closes before the whole prompt is delivered; they may answer a truncated prompt.
    if !result.prompt_delivered {
        return Err("prompt delivery failed before the child closed stdin".to_owned());
    }
    let (parsed_events, terminal) = parse(&result.stdout)?;
    for event in parsed_events {
        if events.emit(event) == SinkStatus::Closed {
            break;
        }
    }
    Ok(terminal)
}

/// Abnormal ends take precedence over parsed terminals and parse failures.
pub(crate) fn finalize(
    harness: Harness,
    result: &SubprocessResult,
    parsed: Result<BackendTerminal, String>,
    limits: &SubprocessLimits,
    cleanup: Result<(), CleanupFailure>,
) -> BackendTerminal {
    let terminal = match abnormal_end_terminal(harness, result.end, &result.stderr, limits) {
        Some(terminal) => terminal,
        None => match parsed {
            Ok(terminal) => terminal,
            Err(detail) => parse_failure(harness, &detail),
        },
    };
    settle(harness, result, terminal, cleanup)
}

/// `terminal` with what the run left behind. Cleanup is merged last so its failures are observable on every path.
pub(crate) fn settle(
    harness: Harness,
    result: &SubprocessResult,
    terminal: BackendTerminal,
    cleanup: Result<(), CleanupFailure>,
) -> BackendTerminal {
    let terminal = merge_record_retained(harness, terminal, result.record_retained);
    merge_cleanup(terminal, cleanup)
}

/// A retained crash-ownership record withholds success because the run cannot report the coordination state as removed.
/// Removal can succeed later, so the class is transient.
fn merge_record_retained(
    harness: Harness,
    terminal: BackendTerminal,
    retained: bool,
) -> BackendTerminal {
    if !retained {
        return terminal;
    }
    let detail = format!("{} backend {RECORD_RETAINED_MARKER}", harness.as_str());
    match terminal {
        BackendTerminal::Completed { finish_reason } => BackendTerminal::Failed(BackendError {
            class: ErrorClass::Transient,
            message: format!(
                "run completed ({}) but {detail}; success withheld",
                finish_reason.as_wire_str()
            ),
            retry_after_secs: None,
            provider_code: None,
        }),
        BackendTerminal::Failed(mut error) => {
            error.message = format!("{}; additionally {detail}", error.message);
            BackendTerminal::Failed(error)
        }
        BackendTerminal::SourceFailed(mut error) => {
            error.message = format!("{}; additionally {detail}", error.message);
            BackendTerminal::SourceFailed(error)
        }
        // A retained record does not downgrade an unresolved teardown failure.
        BackendTerminal::FailedUnresolved(mut error) => {
            error.message = format!("{}; additionally {detail}", error.message);
            BackendTerminal::FailedUnresolved(error)
        }
    }
}

/// The crash-orphan registry stores one file per live harness process group.
/// replacement host can kill groups a crashed predecessor left behind.
///
/// `pdeathsig` terminates only the group leader; provider and extension descendants can survive it.
/// Descendants can survive the host and continue executing after the leader exits.
/// The host sweeps orphaned groups at startup before answering status.
///
/// The orphan sweep kills an entry's group only when its recording host is dead and the group matches the recorded run.
/// A group matches its recorded run only if its leader's PID, start time, and boot ID match, or the leader is gone while processes remain in its group.
/// The group can empty between the membership check and `kill(-pgid)`.
pub mod group_registry {
    use rustix::fs::{AtFlags, FileType, Mode, OFlags, Stat, openat, statat, unlinkat};

    use super::*;
    use crate::instance::{flock_nonblocking, owner_uid};
    use crate::store_fs::{is_stale_mtime, read_dir_entries, remove_dir_on_its_mount};

    /// The Linux `/proc/<pid>/stat` field 22 records a process start time in clock ticks since boot.
    /// For `/proc/<pid>/stat`, `Ok(None)` means the PID provably does not exist; `Err` means the answer is unknown.
    /// Callers must not guess on `Err`, because treating the owner or leader as gone can kill a live group or remove its registry entry.
    pub(super) fn proc_start_time(pid: i32) -> io::Result<Option<u64>> {
        proc_stat_fields(pid).map(|fields| fields.map(|(_, start)| start))
    }

    /// A zombie counts as dead because an unreaped crashed host can retain its PID and start time.
    /// holding runs.
    fn proc_live_start_time(pid: i32) -> io::Result<Option<u64>> {
        Ok(proc_stat_fields(pid)?.and_then(|(state, start)| (state != 'Z').then_some(start)))
    }

    /// `ENOENT` means the PID was gone at `open(2)`; `ESRCH` means the task exited between `open(2)` and `read(2)` of its stat file.
    pub(super) fn pid_vanished(err: &io::Error) -> bool {
        err.kind() == io::ErrorKind::NotFound || err.raw_os_error() == Some(libc::ESRCH)
    }

    /// Parse after the last `)` because `comm` may contain spaces and parentheses.
    fn proc_stat_fields(pid: i32) -> io::Result<Option<(char, u64)>> {
        let stat = match fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => stat,
            Err(err) if pid_vanished(&err) || err.kind() == io::ErrorKind::PermissionDenied => {
                // A recycled PID owned by another user is not this host's process; treat it as gone, as `scan_group_members` does.
                return Ok(None);
            }
            Err(err) => return Err(err),
        };
        let unreadable = || io::Error::other("unreadable /proc stat format");
        let rest = stat.rsplit_once(')').ok_or_else(unreadable)?.1;
        let mut fields = rest.split_ascii_whitespace();
        let state = fields
            .next()
            .and_then(|field| field.chars().next())
            .ok_or_else(unreadable)?;
        let start = fields
            .nth(18)
            .ok_or_else(unreadable)?
            .parse()
            .map_err(|_| unreadable())?;
        Ok(Some((state, start)))
    }

    /// `group_has_members` checks whether any non-zombie process belongs to PGID `pgid`.
    /// `group_has_members` runs only after the recorded leader is gone.
    /// The kernel reserves a PGID while the group has members.
    /// Any non-zombie process found then belongs to the recorded group.
    /// Zombies do not count because they cannot execute work.
    /// A zombie is reaped by its parent or init independently of the sweep.
    /// A scan that cannot complete returns an error rather than “no members” so the sweep neither skips the kill nor deletes the orphan record.
    pub(crate) fn group_has_members(pgid: i32) -> io::Result<bool> {
        scan_group_members(pgid, None)
    }

    /// Exclude the leader because its unreaped zombie retains the PGID but cannot execute work.
    /// The deliberately unreaped zombie's `/proc` entry still names the PGID.
    /// The zombie prevents PGID reuse but cannot execute work.
    /// surviving member.
    pub(crate) fn group_has_other_members(pgid: i32) -> io::Result<bool> {
        scan_group_members(pgid, Some(pgid))
    }

    /// Membership plus identity: a member must share `owner_sid`, must have started at or after the recorded leader, and must carry the recorded [`GROUP_NONCE_ENV`] in its environment.
    /// The nonce is the non-reusable fence: a group that recycled the numeric pgid — even inside the owner's still-live session — never inherited it, whereas every descendant of the recorded leader did unless the harness scrubbed its environment.
    /// A stat-matching member without the nonce is therefore indeterminate: the sweep fails closed, retaining the record, rather than signaling a possible stranger or releasing a possible descendant.
    /// An unreadable environment on a stat-matching candidate fails the sweep closed, retaining the record; the stat checks run first so foreign processes are never probed.
    fn group_has_verified_descendants(
        pgid: i32,
        owner_sid: i32,
        leader_start: u64,
        group_nonce: &str,
    ) -> io::Result<bool> {
        let marker = format!("{GROUP_NONCE_ENV}={group_nonce}");
        for proc_entry in fs::read_dir("/proc")? {
            let Some(pid) = proc_entry?
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<i32>().ok())
            else {
                continue;
            };
            match proc_stat_row(pid) {
                Ok(Some(row))
                    if row.pgrp == pgid
                        && row.state != 'Z'
                        && row.state != 'X'
                        && row.sid == owner_sid
                        && row.start >= leader_start =>
                {
                    // A candidate that passes every stat check is almost certainly this run's; an unreadable environment leaves its identity indeterminate, so the sweep fails closed and retains the record rather than releasing a group that may still be running provider work.
                    match environ_has_entry(pid, marker.as_bytes()) {
                        Ok(true) => return Ok(true),
                        // A descendant launched with a scrubbed environment omits the nonce yet still belongs to the run; a stranger that recycled the pgid is indistinguishable from it here, so the sweep neither signals nor retires and fails closed instead.
                        Ok(false) => {
                            return Err(io::Error::other(
                                "a leaderless group's member could not be attributed to its record",
                            ));
                        }
                        Err(err) if pid_vanished(&err) => {}
                        Err(err) => {
                            return Err(io::Error::other(format!(
                                "a candidate descendant's environment could not be read ({})",
                                err.kind()
                            )));
                        }
                    }
                }
                Ok(_) => {}
                Err(err) if pid_vanished(&err) => {}
                Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {}
                Err(err) => return Err(err),
            }
        }
        Ok(false)
    }

    /// `/proc/<pid>/environ` is NUL-separated `NAME=value` entries; the caller decides what an unreadable environment means.
    fn environ_has_entry(pid: i32, entry: &[u8]) -> io::Result<bool> {
        let environ = fs::read(format!("/proc/{pid}/environ"))?;
        Ok(environ.split(|byte| *byte == 0).any(|item| item == entry))
    }

    /// At most this many threads split one `/proc` scan.
    const MAX_SCAN_THREADS: usize = 4;

    /// Scans every `/proc` entry except `exclude_pid` for a live member of `pgid`.
    ///
    /// Up to [`MAX_SCAN_THREADS`] threads split the entries. A live member makes the scan report
    /// `true`; otherwise an unreadable entry fails it; otherwise it reports `false`. Callers treat a
    /// failed scan like a live member, so the group stays unproven either way.
    fn scan_group_members(pgid: i32, exclude_pid: Option<i32>) -> io::Result<bool> {
        // One `/proc` descriptor serves every stat read in the scan, so each candidate costs one open, one read, and one close.
        let proc_dir = rustix::fs::openat(
            rustix::fs::CWD,
            "/proc",
            rustix::fs::OFlags::RDONLY
                | rustix::fs::OFlags::DIRECTORY
                | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        )?;
        let mut pids = Vec::new();
        for proc_entry in fs::read_dir("/proc")? {
            if let Some(pid) = proc_entry?
                .file_name()
                .to_str()
                .and_then(|name| name.parse::<i32>().ok())
                .filter(|pid| Some(*pid) != exclude_pid)
            {
                pids.push(pid);
            }
        }
        let member = std::sync::atomic::AtomicBool::new(false);
        let failure: Mutex<Option<io::Error>> = Mutex::new(None);
        let scan = |chunk: &[i32]| {
            for &pid in chunk {
                if member.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                // A process that exits mid-scan is not a member.
                // Harness descendants run as this user, so a process whose stat is unreadable under `hidepid` is not a member.
                match proc_stat_pgrp_state_at(&proc_dir, pid) {
                    Ok(Some((pgrp, state))) if pgrp == pgid && state != 'Z' && state != 'X' => {
                        member.store(true, std::sync::atomic::Ordering::Relaxed);
                        return;
                    }
                    Ok(_) => {}
                    Err(err) if pid_vanished(&err) => {}
                    Err(err) if err.kind() == io::ErrorKind::PermissionDenied => {}
                    Err(err) => {
                        failure
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .get_or_insert(err);
                        continue;
                    }
                }
            }
        };
        let threads = std::thread::available_parallelism()
            .map_or(1, std::num::NonZeroUsize::get)
            .min(MAX_SCAN_THREADS);
        let chunk_len = pids.len().div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            let mut chunks = pids.chunks(chunk_len);
            let own = chunks.next().unwrap_or_default();
            for chunk in chunks {
                // A chunk whose thread cannot start is scanned here instead.
                if std::thread::Builder::new()
                    .name("group-scan".to_owned())
                    .spawn_scoped(scope, || scan(chunk))
                    .is_err()
                {
                    scan(chunk);
                }
            }
            scan(own);
        });
        if member.into_inner() {
            return Ok(true);
        }
        match failure.into_inner().unwrap_or_else(PoisonError::into_inner) {
            Some(err) => Err(err),
            None => Ok(false),
        }
    }

    /// [`proc_stat_pgrp_state`] through an open `/proc` descriptor: a stat line that fits one fixed read parses in place, and a longer one takes the full read.
    fn proc_stat_pgrp_state_at(
        proc_dir: &rustix::fd::OwnedFd,
        pid: i32,
    ) -> io::Result<Option<(i32, char)>> {
        const STAT_READ_BYTES: usize = 1024;
        let stat = rustix::fs::openat(
            proc_dir,
            format!("{pid}/stat"),
            rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        )?;
        let mut buffer = [0u8; STAT_READ_BYTES];
        let count = loop {
            match rustix::io::read(&stat, &mut buffer) {
                Err(rustix::io::Errno::INTR) => {}
                result => break result?,
            }
        };
        if count == STAT_READ_BYTES {
            return proc_stat_pgrp_state(pid);
        }
        let unreadable = || io::Error::other("unreadable /proc stat format");
        let line = std::str::from_utf8(&buffer[..count]).map_err(|_| unreadable())?;
        let rest = line.rsplit_once(')').ok_or_else(unreadable)?.1;
        let mut fields = rest.split_ascii_whitespace();
        let state = fields
            .next()
            .and_then(|field| field.chars().next())
            .ok_or_else(unreadable)?;
        let pgrp = fields
            .nth(1)
            .ok_or_else(unreadable)?
            .parse()
            .map_err(|_| unreadable())?;
        Ok(Some((pgrp, state)))
    }

    /// `/proc/<pid>/stat` stores state and process group as the first and third fields after `comm`.
    fn proc_stat_pgrp_state(pid: i32) -> io::Result<Option<(i32, char)>> {
        Ok(proc_stat_row(pid)?.map(|row| (row.pgrp, row.state)))
    }

    struct ProcStatRow {
        state: char,
        pgrp: i32,
        sid: i32,
        start: u64,
    }

    /// After `comm`, `/proc/<pid>/stat` lists state, ppid, pgrp, session, ... and start time as the 20th field.
    fn proc_stat_row(pid: i32) -> io::Result<Option<ProcStatRow>> {
        let stat = fs::read_to_string(format!("/proc/{pid}/stat"))?;
        let unreadable = || io::Error::other("unreadable /proc stat format");
        let rest = stat.rsplit_once(')').ok_or_else(unreadable)?.1;
        let mut fields = rest.split_ascii_whitespace();
        let state = fields
            .next()
            .and_then(|field| field.chars().next())
            .ok_or_else(unreadable)?;
        let pgrp = fields
            .nth(1)
            .ok_or_else(unreadable)?
            .parse()
            .map_err(|_| unreadable())?;
        let sid = fields
            .next()
            .ok_or_else(unreadable)?
            .parse()
            .map_err(|_| unreadable())?;
        // `start` is stat field 22: after state (3), ppid (4), pgrp (5), session (6) are consumed, it is 15 fields further on.
        let start = fields
            .nth(15)
            .ok_or_else(unreadable)?
            .parse()
            .map_err(|_| unreadable())?;
        Ok(Some(ProcStatRow {
            state,
            pgrp,
            sid,
            start,
        }))
    }

    /// `boot_id` must not use a placeholder, because one would make existing records appear to come from a different boot.
    /// `sweep` would delete all records without checking or killing their groups if `boot_id` used a placeholder.
    fn boot_id() -> io::Result<String> {
        Ok(fs::read_to_string("/proc/sys/kernel/random/boot_id")?
            .trim()
            .to_owned())
    }

    pub const STATE_DIR_NAME: &str = "model_execution";
    const RUN_ROOT_NAME: &str = "runs";

    /// Set in every harness child's environment; the startup sweep matches it against the recorded value when the group's leader is gone.
    pub const GROUP_NONCE_ENV: &str = "EIDNARA_MODEL_EXECUTION_GROUP_NONCE";
    const GROUP_NONCE_HEX_LEN: usize = 32;

    fn sha256_hex(bytes: &[u8]) -> String {
        use sha2::Digest;
        sha2::Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// A fresh 128-bit hex nonce for one run's process group.
    pub fn new_group_nonce() -> io::Result<String> {
        let mut bytes = [0u8; 16];
        getrandom::getrandom(&mut bytes)
            .map_err(|_| io::Error::other("group nonce generation failed"))?;
        Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
    }

    /// `<managed eidnara dir>/model_execution`: the crash-ownership registry, the `runs/` root for per-run private directories, and `cwd/`, the working directory Pi and OpenCode runs share.
    ///
    /// The directory is shared by every host incarnation configured with the same data root, so a successor finds its predecessor's records.
    /// The sweep kills groups named by registry files, so no other principal may write the directory or any ancestor; `resolve` enforces that through the hardened traversal.
    /// The daemon passes its configured data directory; deriving the root from `HOME` alone would diverge from a host started with a data-directory override.
    #[derive(Clone, Debug)]
    pub struct StateRoot {
        dir: PathBuf,
    }

    impl StateRoot {
        pub fn resolve(data_dir_override: Option<&Path>) -> io::Result<Self> {
            let dir = crate::instance::managed_dir_path(data_dir_override)
                .map_err(|err| io::Error::other(format!("model_execution state root: {err}")))?
                .join(STATE_DIR_NAME);
            secure_dir(&dir)?;
            Ok(Self { dir })
        }

        pub fn path(&self) -> &Path {
            &self.dir
        }

        /// Every use validates the tree again and refuses a directory that another principal could write. A sweep then works under the descriptor alone; a run's own record goes by pathname.
        fn registry_dir(&self) -> io::Result<std::os::fd::OwnedFd> {
            secure_dir(&self.dir)
        }

        /// The validated `runs/`, which the sweep lists and removes under.
        fn run_root_dir(&self) -> io::Result<std::os::fd::OwnedFd> {
            self.registry_dir()?;
            secure_dir(&self.dir.join(RUN_ROOT_NAME))
        }

        pub fn run_root(&self) -> io::Result<PathBuf> {
            self.run_root_dir().map(|_| self.dir.join(RUN_ROOT_NAME))
        }

        /// The removals of private directories under this root's run root that returned an error or were never attempted in this process, and the failures to empty `cwd/` behind a run.
        pub(crate) fn removal_errors(&self) -> usize {
            super::removal_errors()
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(&self.dir.join(RUN_ROOT_NAME))
                .copied()
                .unwrap_or(0)
        }

        /// Read-only lookup of the registry directory and its run root.
        ///
        /// If either directory is missing, the lookup returns an error and leaves the filesystem unchanged.
        fn established_dirs(&self) -> io::Result<(std::os::fd::OwnedFd, std::os::fd::OwnedFd)> {
            Ok((
                established_dir(&self.dir)?,
                established_dir(&self.dir.join(RUN_ROOT_NAME))?,
            ))
        }

        /// The working directory every Pi run and one OpenCode run at a time start in: `cwd/`, a directory created empty beside `runs/` that persists across runs and restarts.
        ///
        /// Each harness ends the system prompt it sends with its working directory, OpenCode with the date behind it.
        /// One path for all runs keeps a caller's system prompt byte-identical from run to run, through OpenCode within a day, so a provider prompt cache can serve it on the next run.
        /// A run's hook, system prompt file, database, and `HOME` stay in its private run directory, and the run's zero core-file limit keeps a crash from writing a core file here. A Pi run takes the directory as it stands; an OpenCode run goes through [`Self::enter_work_dir`].
        pub(crate) fn work_dir(&self) -> io::Result<PathBuf> {
            let dir = self.registry_dir().map(|_| self.dir.join("cwd"))?;
            secure_dir(&dir)?;
            Ok(dir)
        }

        /// Takes `cwd/` for one run and empties it. The lock on the returned descriptor keeps every other run out that enters here, and the kernel gives it back where a daemon dies. `None` where another run has the directory: this one then starts in its private directory, and its system prompt is not the one a cache holds.
        ///
        /// The directory is Eidnara's own, `0700` under the data root, and nothing that a person keeps stands in it. OpenCode imports the plugins that it finds there, and a plugin of the machine's can write a prompt there, so no run may find what another one left. An entry that cannot be removed refuses the run.
        pub(crate) fn enter_work_dir(&self) -> io::Result<Option<std::os::fd::OwnedFd>> {
            let held = secure_dir(&self.work_dir()?)?;
            let alone = rustix::fs::FlockOperation::NonBlockingLockExclusive;
            let alone = flock_nonblocking(&held, &self.dir, "flock", alone);
            if !alone.map_err(io::Error::other)? {
                return Ok(None);
            }
            empty_dir(&held)?;
            Ok(Some(held))
        }
    }

    /// Removes every entry of the directory: a link as a link, and nothing on another mount. What cannot go does not stop the rest, and the first such error is the answer.
    pub(super) fn empty_dir(dir: &std::os::fd::OwnedFd) -> io::Result<()> {
        let mut left = Ok(());
        for name in read_dir_entries(dir)? {
            if unlinkat(dir, &name, AtFlags::empty()).is_err() {
                left = left.and(remove_dir_on_its_mount(dir, &name));
            }
        }
        left
    }

    /// The sweeps work under the descriptor this returns. A run's own writes go by pathname after the hardened traversal; every ancestor is owned by this user or root and is not writable by others, so another principal cannot redirect the pathname.
    fn secure_dir(dir: &Path) -> io::Result<std::os::fd::OwnedFd> {
        crate::instance::secure_runtime_dir(dir)
            .map_err(|err| io::Error::other(format!("group registry dir is not private: {err}")))
    }

    /// This check requires current-user ownership and mode `0700`, the state [`secure_dir`] leaves a directory in. A missing path component returns `NotFound`.
    fn established_dir(dir: &Path) -> io::Result<std::os::fd::OwnedFd> {
        let pinned = crate::instance::open_secure_dir_existing(dir)
            .map_err(|err| io::Error::other(format!("group registry dir is not private: {err}")))?
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "a group registry dir is missing")
            })?;
        if !crate::instance::is_owner_only_dir(&rustix::fs::fstat(&pinned)?) {
            return Err(io::Error::other("group registry dir is not private"));
        }
        Ok(pinned)
    }

    struct Entry {
        leader_pid: i32,
        leader_start: u64,
        owner_pid: i32,
        owner_start: u64,
        /// The leader joins a fresh process group but keeps the owner's session, so every descendant shares this session id.
        owner_sid: i32,
        /// The per-run value of [`GROUP_NONCE_ENV`] in the leader's environment; descendants inherit it, and a process that recycled the numeric pgid cannot have it.
        group_nonce: String,
    }

    impl Entry {
        /// The final line is the SHA-256 of everything before it; a record whose checksum does not verify is uninterpretable, so a mismatched boot line cannot be mistaken for a foreign-boot record.
        fn verified_body(text: &str) -> Option<&str> {
            let (body, checksum) = text.trim_end_matches('\n').rsplit_once('\n')?;
            let body_with_newline = &text[..body.len() + 1];
            let expected = sha256_hex(body_with_newline.as_bytes());
            (checksum == expected).then_some(body_with_newline)
        }

        fn parse(text: &str) -> Option<Self> {
            let text = Self::verified_body(text)?;
            let mut lines = text.lines();
            if lines.next()? != "v4" {
                return None;
            }
            // The boot line is consumed here; the sweep compares it before parsing so foreign-boot records of any version are retired.
            lines.next()?;
            let pid_line = |lines: &mut std::str::Lines| -> Option<(i32, u64)> {
                let (pid, start) = lines.next()?.split_once(' ')?;
                Some((pid.parse().ok()?, start.parse().ok()?))
            };
            let (leader_pid, leader_start) = pid_line(&mut lines)?;
            let (owner_pid, owner_start) = pid_line(&mut lines)?;
            // A signal to group 1 or below reaches processes outside the run: `kill(-1)` is every process this user may signal. An owner below 1 names no process, so it would read as dead and release the group to the kill.
            if leader_pid < 2 || owner_pid < 1 {
                return None;
            }
            let owner_sid = lines.next()?.parse().ok()?;
            let group_nonce = lines.next()?.to_owned();
            if group_nonce.len() != GROUP_NONCE_HEX_LEN
                || !group_nonce.bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return None;
            }
            Some(Self {
                leader_pid,
                leader_start,
                owner_pid,
                owner_start,
                owner_sid,
                group_nonce,
            })
        }
    }

    /// The holder calls [`GroupRecord::remove`] once the group is proven gone; a record that is
    /// merely dropped stays on disk so a later host sweep can still find surviving descendants.
    pub struct GroupRecord {
        path: PathBuf,
    }

    impl GroupRecord {
        /// `record` returns `None` if it cannot write the record or establish either process identity.
        pub fn record(root: &StateRoot, leader_pid: i32, group_nonce: &str) -> Option<Self> {
            let leader_start = proc_start_time(leader_pid).ok().flatten()?;
            Self::write(root, leader_pid, leader_start, group_nonce)
        }

        /// Writes the record with a start time that the caller read while the leader could not be reaped, and returns `None` as `record` does.
        /// The registrar then withholds the exec barrier, so the child aborts before executing harness code.
        pub(super) fn write(
            root: &StateRoot,
            leader_pid: i32,
            leader_start: u64,
            group_nonce: &str,
        ) -> Option<Self> {
            let owner_pid = std::process::id() as i32;
            let owner_start = proc_start_time(owner_pid).ok().flatten()?;
            let owner_sid = rustix::process::getsid(None).ok()?.as_raw_nonzero().get();
            root.registry_dir().ok()?;
            let dir = root.path();
            let mut nonce = [0u8; 8];
            getrandom::getrandom(&mut nonce).ok()?;
            let name = format!("{leader_pid}-{:016x}", u64::from_le_bytes(nonce));
            let path = dir.join(&name);
            let mut body = format!(
                "v4\n{}\n{leader_pid} {leader_start}\n{owner_pid} {owner_start}\n{owner_sid}\n{group_nonce}\n",
                boot_id().ok()?
            );
            let checksum = sha256_hex(body.as_bytes());
            body.push_str(&checksum);
            body.push('\n');
            // A record is visible only once it is complete: a host crash between create and write must not leave a truncated record that the sweep discards without signaling its group. The sync before the rename keeps a power cut from leaving the published name with no bytes.
            let temp = dir.join(format!(".{name}.tmp"));
            let written = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temp)
                .and_then(|mut file| {
                    use std::io::Write;
                    // The `open(2)` mode is umask-filtered; `fchmod` through the descriptor forces `0600` so a successor daemon can read the record after a crash.
                    file.set_permissions(fs::Permissions::from_mode(0o600))?;
                    file.write_all(body.as_bytes())?;
                    file.sync_all()
                })
                .and_then(|()| fs::rename(&temp, &path));
            if written.is_err() {
                let _ = fs::remove_file(&temp);
                return None;
            }
            Some(Self { path })
        }
    }

    impl GroupRecord {
        /// Remove the record after the group is proven to have exited.
        /// A retained record fails a successor's mandatory startup sweep, so the caller reports the failure rather than claiming the coordination state is gone.
        /// `NotFound` counts as removed.
        pub fn remove(self) -> io::Result<()> {
            match fs::remove_file(&self.path) {
                Ok(()) => Ok(()),
                Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(err) => Err(err),
            }
        }
    }

    /// `sweep` kills groups recorded by dead host incarnations and removes their entries.
    /// `sweep` leaves entries owned by live hosts untouched. The caller holds the instance locks of the state root: two sweeps at once could act on one record.
    ///
    /// `sweep` propagates unreadable-registry, unreadable-record, uninterpretable-record, and indeterminate `/proc` lookup errors without removing the record. An entry that is neither a directory nor a regular file of this user, a link among them, is such an error under any name. A record of no bytes is removed.
    /// Treating an unknown `/proc` result as "no orphan" can refire a run while its descendant executes.
    pub fn sweep_orphaned_groups(root: &StateRoot) -> io::Result<usize> {
        let registry = root.registry_dir()?;
        let current_boot = boot_id()?;
        let mut killed = 0;
        // A record that must be retained (uninterpretable, or unattributable members) blocks
        // startup, but only after every other record has been swept: stopping at the first one
        // would leave later dead-owner groups running across repeated startups.
        let mut retained: Option<io::Error> = None;
        for name in read_dir_entries(&registry)? {
            match sweep_record(&registry, &name, &current_boot) {
                Ok(count) => killed += count,
                Err(err) => {
                    retained.get_or_insert(err);
                }
            }
        }
        match retained {
            Some(err) => Err(err),
            None => Ok(killed),
        }
    }

    /// The longest registry record a read accepts. A record this host writes is a few hundred bytes.
    const RECORD_READ_CAP: u64 = 64 * 1024;

    fn no_record() -> io::Error {
        io::Error::other("a registry record is not a regular file owned by this user")
    }

    /// The one classifier of a registry name, for the startup sweep and for [`own_residue`]. It follows no link. `Ok(Some)` is a regular file of this user, a record or the temp of one, and `Ok(None)` is a directory, or a name another process removed after the listing. Any other kind and any other answer fails closed, because what stands there says nothing of a group it could fence.
    fn look_at_record(registry: &std::os::fd::OwnedFd, name: &OsStr) -> io::Result<Option<Stat>> {
        match statat(registry, name, AtFlags::SYMLINK_NOFOLLOW)
            .map(|stat| (FileType::from_raw_mode(stat.st_mode), stat))
        {
            Ok((FileType::RegularFile, stat)) if stat.st_uid == owner_uid() => Ok(Some(stat)),
            Ok((FileType::Directory, _)) | Err(Errno::NOENT) => Ok(None),
            _ => Err(no_record()),
        }
    }

    /// Reads the record `name` of `registry` through one descriptor: a regular file owned by this user, opened without following a symlink. A file longer than [`RECORD_READ_CAP`] fails the read, so a record is interpreted whole. `Ok(None)` means another process removed the record after the directory was listed.
    ///
    /// The open returns at once for a FIFO that took the record's place after the directory was listed, and the regular-file check then refuses it. `O_NONBLOCK` leaves a regular file's read as it is.
    pub(super) fn read_pinned_record(
        registry: &std::os::fd::OwnedFd,
        name: &OsStr,
    ) -> io::Result<Option<String>> {
        let flags =
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK | OFlags::NOCTTY;
        let file = match openat(registry, name, flags, Mode::empty()) {
            Ok(file) => fs::File::from(file),
            Err(Errno::NOENT) => return Ok(None),
            Err(err) => return Err(err.into()),
        };
        let meta = file.metadata()?;
        if !meta.is_file() || meta.uid() != rustix::process::geteuid().as_raw() {
            return Err(no_record());
        }
        let mut text = String::new();
        text.try_reserve_exact(meta.len().min(RECORD_READ_CAP + 1) as usize)?;
        std::io::Read::read_to_string(
            &mut std::io::Read::take(file, RECORD_READ_CAP + 1),
            &mut text,
        )?;
        if text.len() as u64 > RECORD_READ_CAP {
            return Err(io::Error::other(
                "a registry record is longer than the read cap",
            ));
        }
        Ok(Some(text))
    }

    /// A record still being written sits under a dot-prefixed name until its rename publishes it. Every other name is a published record's, including a name that is not UTF-8.
    fn is_unpublished_temp(name: &OsStr) -> bool {
        name.to_str().is_some_and(|name| name.starts_with('.'))
    }

    /// Sweeps one registry entry; `Ok(n)` counts groups killed, `Err` means the record was retained.
    ///
    /// The record is read and retired by name under `registry`, the descriptor that listed it. An entry that this user swaps in between the read and the removal is not told apart.
    fn sweep_record(
        registry: &std::os::fd::OwnedFd,
        name: &OsStr,
        current_boot: &str,
    ) -> io::Result<usize> {
        let mut killed = 0;
        // `sweep_orphaned_run_dirs` sweeps `runs/`.
        let Some(stat) = look_at_record(registry, name)? else {
            return Ok(0);
        };
        // The caller's instance locks keep another host out. The grace spares a write in flight all the same.
        // Deleting a dot-prefixed temp ahead of `STALE_TEMP_AFTER` could unlink an in-flight write, causing its publishing rename to fail with `ENOENT`. The next startup sweep looks at a skipped young temp again.
        if is_unpublished_temp(name) {
            // The temp's time is rounded up to the second, so none goes ahead of its grace, and one dated before 1970 is old.
            if is_stale_mtime(stat.st_mtime.max(0).saturating_add(1)) {
                remove_swept_record(registry, name)?;
            }
            return Ok(0);
        }
        // A record names a kill target, so the sweep parses only a pinned regular file owned by this user.
        // A planted foreign-owned file or symlink fails the sweep closed instead of driving `kill_process_group`.
        let Some(text) = read_pinned_record(registry, name)? else {
            return Ok(0);
        };
        // A record from a different boot is removed without signaling because its PIDs may be reused. The boot line is trusted only when the record's checksum verifies, so a corrupted boot line cannot masquerade as a stale record.
        // A record of no bytes names no boot, group or owner, and it is retired without signaling. A host publishes a record only once it is whole, so the expected source is an earlier build whose unsynced record a power cut emptied.
        if text.is_empty()
            || Entry::verified_body(&text)
                .and_then(|body| body.lines().nth(1))
                .is_some_and(|boot| boot != current_boot)
        {
            remove_swept_record(registry, name)?;
            return Ok(0);
        }
        // A same-boot record this host cannot interpret (a newer schema from a mixed-version deployment, or damaged contents) may still fence a live group; deleting it would let recovery refire beside surviving provider work, so it blocks startup instead.
        let Some(entry) = Entry::parse(&text) else {
            return Err(io::Error::other(
                "a same-boot registry record could not be interpreted; it is retained",
            ));
        };
        if proc_live_start_time(entry.owner_pid)? == Some(entry.owner_start) {
            return Ok(0);
        }
        let group_live = match proc_start_time(entry.leader_pid)? {
            // Matching `leader_pid` and `leader_start` identifies the recorded leader.
            Some(start) if start == entry.leader_start => true,
            // A reused leader PID proves the recorded group is gone: a PID used as a PGID cannot be reallocated while group members remain.
            // provably gone.
            Some(_) => false,
            // The leader was reaped (pdeathsig kills only the leader), so the numeric pgid alone
            // is no proof: it can be recycled into an unrelated same-UID group whose own leader
            // has also exited. A surviving member counts as this run's descendant only when it
            // shares the recording owner's session and started no earlier than the recorded
            // leader.
            None => group_has_verified_descendants(
                entry.leader_pid,
                entry.owner_sid,
                entry.leader_start,
                &entry.group_nonce,
            )?,
        };
        if group_live {
            if let Some(group) = rustix::process::Pid::from_raw(entry.leader_pid) {
                match rustix::process::kill_process_group(group, rustix::process::Signal::KILL) {
                    Ok(()) => killed += 1,
                    // `SRCH` means the group exited after membership verification; treat it as resolved rather than failing startup.
                    Err(rustix::io::Errno::SRCH) => {}
                    Err(err) => return Err(err.into()),
                }
            }
            // The caller keeps the record after `SIGKILL` until membership drains, because surviving members could otherwise cause recovery to refire the run beside them.
            if !wait_group_empty_blocking(entry.leader_pid, SWEEP_MEMBER_GRACE)? {
                return Err(io::Error::other(
                    "a swept group's members could not be confirmed stopped",
                ));
            }
        }
        remove_swept_record(registry, name)?;
        Ok(killed)
    }

    /// SIGKILL cannot be caught; members in uninterruptible kernel state can delay group removal.
    /// `SWEEP_MEMBER_GRACE` bounds the wait for uninterruptible members before startup fails closed.
    const SWEEP_MEMBER_GRACE: Duration = Duration::from_secs(5);

    /// The startup sweep runs before request work, so `wait_group_empty_blocking` may block until `budget` elapses.
    /// The startup sweep runs before request work, so blocking cannot starve requests.
    /// `group_has_members` errors propagate so an unverifiable scan never reads as empty.
    fn wait_group_empty_blocking(pgid: i32, budget: Duration) -> io::Result<bool> {
        let deadline = std::time::Instant::now() + budget;
        loop {
            if !group_has_members(pgid)? {
                return Ok(true);
            }
            if std::time::Instant::now() >= deadline {
                return Ok(false);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// `remove_swept_record` treats `NotFound` as success because the record is already absent.
    /// Any other removal error prevents the sweep from proving that the record was removed.
    fn remove_swept_record(registry: &std::os::fd::OwnedFd, name: &OsStr) -> io::Result<()> {
        match unlinkat(registry, name, AtFlags::empty()) {
            Ok(()) | Err(Errno::NOENT) => Ok(()),
            Err(err) => Err(err.into()),
        }
    }

    /// `owner_boot_tag` retains the first 16 alphanumeric characters of the boot ID for filename-safe run-directory names. `run_dir_owner` accepts a tag of exactly that length.
    pub(crate) fn owner_boot_tag() -> io::Result<String> {
        Ok(boot_id()?
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .take(16)
            .collect())
    }

    pub(crate) fn owner_start_time() -> io::Result<u64> {
        let owner_pid = std::process::id() as i32;
        proc_start_time(owner_pid)?.ok_or_else(|| io::Error::other("this process has no stat"))
    }

    /// `sweep_orphaned_run_dirs` removes a directory only after proving that its recorded owner is gone (R17/R19).
    ///
    /// The sweep considers entries for removal only when their names match the format `PrivateDir::create` writes.
    /// The sweep uses the recorded PID and start time to avoid deleting a live owner's directory.
    /// The sweep leaves unverifiable directories in place because deleting a live run's private files would break that run.
    /// The caller holds the instance locks of the state root, as for [`sweep_orphaned_groups`].
    /// The sweep crosses no mount: a mount below a run directory is left with everything below it, and the sweep answers an error.
    pub fn sweep_orphaned_run_dirs(state: &StateRoot) -> io::Result<usize> {
        let root = state.run_root_dir()?;
        let current_boot = owner_boot_tag()?;
        let mut removed = 0;
        for name in read_dir_entries(&root)? {
            let Some((boot, pid, start)) = run_dir_owner(Path::new(&name)) else {
                continue;
            };
            if boot != current_boot {
                remove_run_dir(&root, &name, &mut removed)?;
                continue;
            }
            // Treat zombie owners as dead because they cannot use these files.
            if proc_live_start_time(pid)? == Some(start) {
                continue;
            }
            remove_run_dir(&root, &name, &mut removed)?;
        }
        Ok(removed)
    }

    /// The private run directories and crash-ownership records in a registry that name this process as their owner.
    #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
    pub struct OwnResidue {
        pub run_dirs: usize,
        pub records: usize,
    }

    /// Counts what this process still holds in `root`.
    ///
    /// A run reports a cleanup or record failure when the bounded wait on its removal ends first. A removal that has started keeps running on the blocking pool or the cleanup thread and usually completes, so the run's verdict can outlive the files it describes. The registry is the record of what such a removal left: once it has returned without an error, the host holds that run's prompt material or coordination state exactly when an entry here still names it. A removal that returned an error or was never attempted is counted apart (`StateRoot::removal_errors`), because its directory may have left its name.
    ///
    /// The read removes nothing and signals no process. A published record this host cannot interpret fails the read, as does an entry of the registry that is neither a directory nor a regular file of this user, under any name, so the caller keeps the answer it had. Below `runs/` an entry counts by its name alone, whatever it is.
    ///
    /// The read also fails when the registry directory or its run root is missing.
    pub fn own_residue(root: &StateRoot) -> io::Result<OwnResidue> {
        let owner_pid = std::process::id() as i32;
        let owner_start = owner_start_time()?;
        let owner_boot = owner_boot_tag()?;
        let record_boot = boot_id()?;
        let (registry, run_root) = root.established_dirs()?;
        let mut residue = OwnResidue::default();
        for name in read_dir_entries(&run_root)? {
            if run_dir_owner(Path::new(&name))
                .is_none_or(|owner| owner != (owner_boot.as_str(), owner_pid, owner_start))
            {
                continue;
            }
            // A removal that finishes after the listing answers `ENOENT`, and that directory has left the disk.
            match statat(&run_root, &name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(_) => residue.run_dirs += 1,
                Err(Errno::NOENT) => {}
                Err(err) => return Err(err.into()),
            }
        }
        for name in read_dir_entries(&registry)? {
            // The registry holds directories beside its records. A name that is no record fails the read, as it fails the startup sweep.
            if look_at_record(&registry, &name)?.is_none() || is_unpublished_temp(&name) {
                continue;
            }
            // The record is read as the startup sweep reads it: through one descriptor, as a regular file owned by this user. A removal that finishes between the look and the read leaves no record.
            let Some(text) = read_pinned_record(&registry, &name)? else {
                continue;
            };
            // A record of another boot names another owner, whatever its schema version. The startup sweep removes it.
            if Entry::verified_body(&text)
                .and_then(|body| body.lines().nth(1))
                .is_some_and(|boot| boot != record_boot)
            {
                continue;
            }
            // A published record this host cannot interpret may be its own, so the read answers unknown. The startup sweep refuses it too, unless it holds no bytes.
            let Some(record) = Entry::parse(&text) else {
                return Err(io::Error::other(
                    "a published registry record cannot be interpreted",
                ));
            };
            if record.owner_pid == owner_pid && record.owner_start == owner_start {
                residue.records += 1;
            }
        }
        Ok(residue)
    }

    /// The boot tag, PID, and start time a private run directory's name records for its creator.
    ///
    /// Only a name of the whole shape [`super::PrivateDir::create`] writes has an owner. Any other entry of the run root is not this product's to remove.
    fn run_dir_owner(path: &Path) -> Option<(&str, i32, u64)> {
        let mut fields = path.file_name()?.to_str()?.rsplitn(5, '-');
        let (nonce, start, pid, boot, prefix) = (
            fields.next()?,
            fields.next()?,
            fields.next()?,
            fields.next()?,
            fields.next()?,
        );
        // `parse` accepts a leading `+` and leading zeros; the sweep requires the writer's canonical decimal spelling for `pid` and `start`.
        let decimal = |field: &str| {
            field.bytes().all(|byte| byte.is_ascii_digit())
                && (field == "0" || !field.starts_with('0'))
        };
        let whole = !prefix.is_empty()
            && boot.len() == 16
            && boot.bytes().all(|byte| byte.is_ascii_alphanumeric())
            && decimal(pid)
            && decimal(start)
            && nonce.len() == 16
            && nonce
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
        if !whole {
            return None;
        }
        let pid = pid.parse().ok().filter(|pid| *pid >= 1)?;
        Some((boot, pid, start.parse().ok()?))
    }

    /// Removes the run directory `name` under `root`, the descriptor that listed it, and crosses no mount.
    fn remove_run_dir(
        root: &std::os::fd::OwnedFd,
        name: &OsStr,
        removed: &mut usize,
    ) -> io::Result<()> {
        // A crash between `mkdir` and the mode change can leave an empty directory that a restrictive umask made unreadable. The first call deletes an empty directory without reading it. Only an answer that the entry holds something leads on to the recursive removal, and only an answer that it is no directory leads on to the look for a link, which is unlinked. `ENOENT`, the refusal of a mount point, and every other error stand.
        let gone = match unlinkat(root, name, AtFlags::REMOVEDIR) {
            Err(Errno::NOTEMPTY | Errno::EXIST) => remove_dir_on_its_mount(root, name),
            Err(Errno::NOTDIR) => match statat(root, name, AtFlags::SYMLINK_NOFOLLOW) {
                Ok(stat) if FileType::from_raw_mode(stat.st_mode).is_symlink() => {
                    unlinkat(root, name, AtFlags::empty()).map_err(io::Error::from)
                }
                look => Err(look.err().unwrap_or(Errno::NOTDIR).into()),
            },
            answer => answer.map_err(io::Error::from),
        };
        match gone {
            Ok(()) => {
                *removed += 1;
                Ok(())
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }
    }

    #[cfg(test)]
    mod tests {
        use super::{
            Entry, OwnResidue, StateRoot, boot_id, own_residue, remove_run_dir, run_dir_owner,
            sha256_hex, sweep_orphaned_groups, sweep_record,
        };
        use crate::store_fs::read_dir_entries;

        /// A whole v4 record of the boot `boot`, with its checksum.
        fn record(boot: &str, leader: i32, owner: i32, sid: i32) -> String {
            let body = format!("v4\n{boot}\n{leader} 7\n{owner} 5\n{sid}\n{:032x}\n", 1);
            format!("{body}{}\n", sha256_hex(body.as_bytes()))
        }

        /// A holder that refuses the removal stands in for every first refusal, a mount at the name among them: nothing under the name is deleted. File modes do not bind root, so root skips that part.
        #[test]
        fn a_refused_run_directory_keeps_its_contents() {
            use std::fs;
            use std::io::ErrorKind;
            use std::os::unix::fs::PermissionsExt;

            let data = tempfile::tempdir().expect("a data root");
            let holder = data.path().join("runs");
            let dir = holder.join("dir");
            fs::create_dir_all(&dir).expect("a directory");
            let prompt = dir.join("prompt");
            fs::write(&prompt, b"kept").expect("its file");
            let link = holder.join("link");
            std::os::unix::fs::symlink(&dir, &link).expect("a link");
            let mut removed = 0;
            let root = fs::File::open(&holder).expect("the holder").into();

            if !rustix::process::geteuid().is_root() {
                fs::set_permissions(&holder, fs::Permissions::from_mode(0o500)).expect("read-only");
                let refused =
                    remove_run_dir(&root, "dir".as_ref(), &mut removed).map_err(|err| err.kind());
                fs::set_permissions(&holder, fs::Permissions::from_mode(0o700)).expect("writable");
                assert_eq!(refused, Err(ErrorKind::PermissionDenied));
                assert_eq!(fs::read(&prompt).ok().as_deref(), Some(&b"kept"[..]));
            }

            let refused = remove_run_dir(&root, "dir/prompt".as_ref(), &mut removed)
                .map_err(|err| err.kind());
            assert_eq!(refused, Err(ErrorKind::NotADirectory));
            assert!(prompt.exists(), "a file is not the sweep's to remove");
            remove_run_dir(&root, "absent".as_ref(), &mut removed).expect("nothing to remove");
            assert_eq!(removed, 0, "no one of these is a removal");

            remove_run_dir(&root, "link".as_ref(), &mut removed).expect("a link is unlinked");
            assert!(!link.is_symlink() && prompt.exists(), "the link alone goes");
            remove_run_dir(&root, "dir".as_ref(), &mut removed)
                .expect("a directory goes with its file");
            assert!(!dir.exists());
            assert_eq!(removed, 2);
        }

        /// `runs/` is moved aside behind the listing, and another directory takes its path with an entry of the same name. The sweep's removal goes to the entry it listed.
        #[test]
        fn the_run_directory_sweep_removes_under_the_directory_it_listed() {
            use std::fs;

            let data = tempfile::tempdir().expect("a data root");
            let state = StateRoot::resolve(Some(data.path())).expect("a root");
            let runs = state.run_root().expect("a run root");
            let aside = runs.with_file_name("aside");
            let name = "model_execution-pi-ffffffffffffffff-2-1-000000000000dead";
            let put_a_run = || {
                fs::create_dir_all(runs.join(name)).expect("a run directory");
                fs::write(runs.join(name).join("prompt"), b"a prompt").expect("its file");
            };
            put_a_run();

            let root = state.run_root_dir().expect("the validated run root");
            let listed = read_dir_entries(&root).expect("its listing");
            assert_eq!(listed, [name]);
            fs::rename(&runs, &aside).expect("moved aside");
            put_a_run();
            let mut removed = 0;
            remove_run_dir(&root, &listed[0], &mut removed).expect("the listed entry goes");

            assert_eq!(removed, 1);
            assert!(!aside.join(name).exists(), "the listed entry stands");
            assert!(
                runs.join(name).join("prompt").exists(),
                "the replacement's entry is gone"
            );
        }

        /// The registry is moved aside behind the listing, and another directory takes its path with an entry of the same name. The sweep reads the record it listed, of another boot, and retires that one. The replacement's entry could not be interpreted, so a read of it is an error.
        #[test]
        fn a_record_is_retired_under_the_directory_it_was_read_in() {
            use std::fs;

            let data = tempfile::tempdir().expect("a data root");
            let state = StateRoot::resolve(Some(data.path())).expect("a root");
            let aside = state.path().with_file_name("aside");
            let path = state.path().join("record");
            fs::write(&path, record("another boot", 9, 9, 3)).expect("a record");

            let registry = state.registry_dir().expect("the validated registry");
            let listed = read_dir_entries(&registry).expect("its listing");
            assert_eq!(listed, ["record"]);
            fs::rename(state.path(), &aside).expect("moved aside");
            fs::create_dir(state.path()).expect("another directory");
            fs::write(&path, b"another's").expect("its entry");
            let boot = boot_id().expect("a boot id");
            let killed = sweep_record(&registry, &listed[0], &boot);

            assert_eq!(killed.expect("the listed record is read"), 0);
            assert!(!aside.join("record").exists(), "the record read stands");
            assert!(path.exists(), "the replacement's entry is gone");
            let again = sweep_record(&registry, &listed[0], &boot);
            assert_eq!(again.expect("a record that left the registry"), 0);
        }

        /// A record that its registry does not let go is not retired: the sweep answers the refusal, and the record stands. File modes do not bind root, so the case shows nothing there.
        #[test]
        fn a_record_that_cannot_be_unlinked_fails_the_sweep() {
            use std::fs;
            use std::os::unix::fs::PermissionsExt;

            if rustix::process::geteuid().is_root() {
                return;
            }
            let data = tempfile::tempdir().expect("a data root");
            let state = StateRoot::resolve(Some(data.path())).expect("a root");
            let path = state.path().join("record");
            fs::write(&path, record("another boot", 9, 9, 3)).expect("a record");
            let registry = state.registry_dir().expect("the validated registry");
            let set_mode = |mode| {
                fs::set_permissions(state.path(), fs::Permissions::from_mode(mode))
                    .expect("a mode");
            };

            set_mode(0o500);
            let refused = sweep_record(&registry, "record".as_ref(), "a boot");
            set_mode(0o700);
            let refused = refused.map_err(|err| err.kind());
            assert_eq!(refused, Err(std::io::ErrorKind::PermissionDenied));
            assert!(path.exists(), "the record is gone");
        }

        /// A registry holds records and its own directories. A FIFO, a socket, a device or a link at a record's name says nothing of the group it could fence, so the sweep and the residue read both answer an error and leave it. The dot-prefixed name of a record still being written is looked at alike.
        #[test]
        fn a_registry_name_that_is_no_record_fails_the_sweep_closed() {
            use std::fs;
            use std::os::unix::fs::symlink;

            let data = tempfile::tempdir().expect("a data root");
            let root = StateRoot::resolve(Some(data.path())).expect("a root");
            root.run_root().expect("a run root");
            root.work_dir().expect("a work dir");
            let swept = || sweep_orphaned_groups(&root).map_err(|err| err.to_string());
            let residue = || own_residue(&root).map_err(|err| err.to_string());

            // The controls: the registry's own directories are passed over, and a whole record of another boot is retired.
            let retired = root.path().join("9-0000000000000001");
            fs::write(&retired, record("another boot", 9, 9, 3)).expect("a record");
            assert_eq!(residue(), Ok(OwnResidue::default()));
            assert!(retired.exists(), "the residue read removed a record");
            assert_eq!(swept(), Ok(0));
            assert!(!retired.exists(), "a record of another boot stands");

            let no_record = "a registry record is not a regular file owned by this user";
            type Put<'a> = &'a dyn Fn(&std::path::Path) -> std::io::Result<()>;
            let mode = rustix::fs::Mode::from_raw_mode(0o600);
            let fifo =
                |path: &std::path::Path| Ok(rustix::fs::mkfifoat(rustix::fs::CWD, path, mode)?);
            let node = |kind| {
                move |path: &std::path::Path| {
                    Ok(rustix::fs::mknodat(rustix::fs::CWD, path, kind, mode, 0)?)
                }
            };
            // The device is the one that a plain user can make, with both numbers 0.
            let socket = node(rustix::fs::FileType::Socket);
            let device = node(rustix::fs::FileType::CharacterDevice);
            let kinds: [(&str, Put<'_>); 6] = [
                ("a FIFO", &fifo),
                ("a socket", &socket),
                ("a device", &device),
                ("a dangling link", &|path| symlink("absent", path)),
                ("a link to a directory", &|path| symlink(data.path(), path)),
                ("a link that loops", &|path| symlink(path, path)),
            ];
            let passed_over = |name: &str| {
                let path = root.path().join(name);
                kinds
                    .map(|(kind, put)| {
                        let made = put(&path);
                        // Where a plain user may make no device, as on a kernel before 5.8, the row shows nothing.
                        let refused = std::io::ErrorKind::PermissionDenied;
                        if kind == "a device"
                            && made.as_ref().is_err_and(|err| err.kind() == refused)
                        {
                            return None;
                        }
                        made.expect(kind);
                        let answers = (swept(), residue());
                        let stands = path.symlink_metadata().is_ok();
                        let _ = fs::remove_file(&path);
                        let whole = (swept(), residue()) == (Ok(0), Ok(OwnResidue::default()));
                        assert!(whole, "{kind}: the registry reads once it is gone");
                        let closed = answers.0.as_ref().is_err_and(|err| err == no_record)
                            && answers.1.as_ref().is_err_and(|err| err == no_record);
                        (!(closed && stands)).then_some((kind, answers, stands))
                    })
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
            };
            // A name longer than the file system takes stands for each look that fails.
            let registry = root.registry_dir().expect("the validated registry");
            let unseen = sweep_record(&registry, "9".repeat(300).as_ref(), "a boot");
            assert_eq!(
                unseen.expect_err("no look, no answer").to_string(),
                no_record
            );
            // An old temp is unlinked, and an old link at a temp's name is not.
            let link = root.path().join(".9-0000000000000001.tmp");
            let temp = data.path().join("temp");
            fs::write(&temp, b"").expect("a file");
            symlink(&temp, &link).expect("a link");
            let old = rustix::fs::Timespec {
                tv_sec: 0,
                tv_nsec: 0,
            };
            let times = rustix::fs::Timestamps {
                last_access: old,
                last_modification: old,
            };
            let itself = rustix::fs::AtFlags::SYMLINK_NOFOLLOW;
            rustix::fs::utimensat(rustix::fs::CWD, &link, &times, itself).expect("an old link");
            assert_eq!(swept(), Err(no_record.to_owned()));
            assert_eq!(residue(), Err(no_record.to_owned()));
            fs::remove_file(&link).expect("the link stands");
            // A temp dated before 1970 is old.
            let temp = root.path().join(".9-0000000000000002.tmp");
            let before_1970 = std::time::UNIX_EPOCH - std::time::Duration::from_secs(60);
            let file = fs::File::create(&temp).expect("a temp");
            file.set_modified(before_1970).expect("an old temp");
            assert_eq!(swept(), Ok(0));
            assert!(!temp.exists(), "a temp dated before 1970 stands");

            for name in ["9-0000000000000002", ".9-0000000000000003.tmp"] {
                let passed = passed_over(name);
                assert!(
                    passed.is_empty(),
                    "{} of {} names that are no record were passed over: {passed:?}",
                    passed.len(),
                    kinds.len()
                );
            }
        }

        /// A group signal to a leader of 1 or below reaches processes no run started. The floors are read at the parse alone: this test calls no sweep and sends no signal.
        #[test]
        fn a_record_whose_process_ids_name_no_group_parses_to_no_entry() {
            let record = |leader, owner, sid| record("boot", leader, owner, sid);
            let refused = [
                (1, 9),
                (0, 9),
                (-1, 9),
                (i32::MIN, 9),
                (9, 0),
                (9, -1),
                (9, i32::MIN),
            ];
            let parsed: Vec<_> = refused
                .into_iter()
                .filter(|(leader, owner)| Entry::parse(&record(*leader, *owner, 3)).is_some())
                .collect();
            assert!(
                parsed.is_empty(),
                "Entry::parse returned an entry for {} of {} records: {parsed:?}",
                parsed.len(),
                refused.len()
            );
            // The session id is compared and never signalled, so it has no floor.
            for sid in [3, 0, -1] {
                let entry = Entry::parse(&record(2, 1, sid)).expect("both ids are at their floors");
                assert_eq!((entry.leader_pid, entry.owner_pid), (2, 1));
            }
        }

        /// What the parse's two callers do with a record whose owner is 0, below its floor. The startup sweep keeps a record of this boot, byte for byte, and answers its error for a record it cannot interpret, the residue count answers its own, and the sweep retires a record of another boot ahead of the parse. The sibling differs in its owner alone, a process id above the kernel's limit, and is retired.
        ///
        /// The leader of every record here is a process id above the kernel's limit too, so no head of this code finds a group to signal. A record with a leader of 1 or below is put under no sweep. No part of the test watches for a signal: a record that parses to no entry names no target.
        #[test]
        fn a_record_below_the_owners_floor_is_kept_at_its_boot_and_retired_at_another() {
            use std::fs;

            const NO_PROCESS: i32 = 999_999_999;
            let data = tempfile::tempdir().expect("a data root");
            let root = StateRoot::resolve(Some(data.path())).expect("a root");
            root.run_root().expect("a run root");
            let path = root.path().join(format!("{NO_PROCESS}-0000000000000001"));
            let boot = boot_id().expect("a boot id");
            let swept = || sweep_orphaned_groups(&root).map_err(|err| err.to_string());
            let residue = || own_residue(&root).map_err(|err| err.to_string());

            let kept = record(&boot, NO_PROCESS, 0, 3);
            fs::write(&path, &kept).expect("a record");
            let retained = "a same-boot registry record could not be interpreted; it is retained";
            assert_eq!(swept(), Err(retained.to_owned()));
            assert_eq!(fs::read_to_string(&path).ok(), Some(kept));
            let unknown = "a published registry record cannot be interpreted";
            assert_eq!(residue(), Err(unknown.to_owned()));

            fs::write(&path, record("another boot", NO_PROCESS, 0, 3)).expect("a record");
            assert_eq!(swept(), Ok(0), "a record of another boot");
            assert!(!path.exists(), "a record of another boot stands");

            fs::write(&path, record(&boot, NO_PROCESS, NO_PROCESS - 1, 3)).expect("a record");
            assert_eq!(residue(), Ok(OwnResidue::default()));
            assert_eq!(swept(), Ok(0));
            assert!(!path.exists(), "a record of gone processes stands");
        }

        /// Each refused name breaks one field of a whole name. A boot tag with a letter outside ASCII is refused at 16 characters and at 16 bytes.
        #[test]
        fn a_run_directory_has_an_owner_only_under_its_whole_name() {
            let owner = |name: &str| {
                run_dir_owner(std::path::Path::new(name))
                    .map(|(boot, pid, start)| (boot.to_owned(), pid, start))
            };
            assert_eq!(
                owner("runs/model_execution-pi-0123456789abcdef-42-7-00000000deadbeef"),
                Some(("0123456789abcdef".to_owned(), 42, 7))
            );
            assert_eq!(
                owner("pi-0123456789abcdef-1-0-00000000deadbeef"),
                Some(("0123456789abcdef".to_owned(), 1, 0))
            );
            for name in [
                "0123456789abcdef-42-7-00000000deadbeef",
                "-0123456789abcdef-42-7-00000000deadbeef",
                "pi-0123456789abcde-42-7-00000000deadbeef",
                "pi-0123456789abcdef0-42-7-00000000deadbeef",
                "pi-0123456789abcde_-42-7-00000000deadbeef",
                "pi-0123456789abcde\u{e9}-42-7-00000000deadbeef",
                "pi-0123456789abcd\u{e9}-42-7-00000000deadbeef",
                "pi-0123456789abcdef-0-7-00000000deadbeef",
                "pi-0123456789abcdef-+42-7-00000000deadbeef",
                "pi-0123456789abcdef-042-7-00000000deadbeef",
                "pi-0123456789abcdef--7-00000000deadbeef",
                "pi-0123456789abcdef-42-+7-00000000deadbeef",
                "pi-0123456789abcdef-42-07-00000000deadbeef",
                "pi-0123456789abcdef-42--00000000deadbeef",
                "pi-0123456789abcdef-42-7-0000000deadbeef",
                "pi-0123456789abcdef-42-7-000000000deadbeef",
                "pi-0123456789abcdef-42-7-00000000DEADBEEF",
                "pi-0123456789abcdef-42-7-00000000deadbeeg",
            ] {
                assert_eq!(owner(name), None, "{name}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::{OsStr, OsString};
    use std::os::unix::ffi::{OsStrExt, OsStringExt};

    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    use super::super::source_claim::{SOURCE_CLAIM_CANONICALIZATION, SOURCE_CLAIM_DOMAIN};
    use super::{
        CREDENTIAL_VALUE_CAP_BYTES, CREDENTIAL_VARIABLES, CredentialMechanism, CredentialRowError,
        EnvSnapshot, credential_variable_mechanism, provider_row_spec,
    };

    /// A removal the cleanup thread still owes is a filesystem job that has yet to return, whatever the slots hold.
    #[test]
    fn a_removal_the_cleanup_thread_owes_keeps_the_filesystem_jobs_busy() {
        use std::sync::atomic::Ordering;

        super::DEFERRED_REMOVALS.fetch_add(1, Ordering::Release);
        let idle = super::filesystem_jobs_idle();
        super::DEFERRED_REMOVALS.fetch_sub(1, Ordering::Release);
        assert!(!idle);
    }

    /// What stands under a guard's name when the guard ends. The guard's own directory is moved aside for the other two.
    enum Under {
        ItsDirectory,
        AnotherDirectory,
        /// A link to the guard's own directory, so an identity read through the link is the recorded one.
        ALink,
    }

    fn a_guard_removes_only_what_it_made(under: Under, dropped: bool) {
        use std::sync::atomic::Ordering;
        use std::time::{Duration, Instant};

        let data = tempfile::tempdir().expect("a data root");
        let root = super::group_registry::StateRoot::resolve(Some(data.path())).expect("a root");
        let guard = super::PrivateDir::create(&root, "guard").expect("a private dir");
        guard.write_private("file", b"made").expect("a file");
        let path = guard.path().to_owned();
        let aside = data.path().join("aside");
        let put_there = match under {
            Under::ItsDirectory => None,
            Under::AnotherDirectory => {
                std::fs::rename(&path, &aside).expect("moved aside");
                std::fs::create_dir(&path).expect("another directory");
                std::fs::write(path.join("file"), "put there").expect("its file");
                Some(("directory", "put there"))
            }
            Under::ALink => {
                std::fs::rename(&path, &aside).expect("moved aside");
                std::os::unix::fs::symlink(&aside, &path).expect("a link");
                Some(("link", "made"))
            }
        };

        let removed = if dropped {
            drop(guard);
            let deadline = Instant::now() + Duration::from_secs(30);
            while super::DEFERRED_REMOVALS.load(Ordering::Acquire) != 0 {
                assert!(Instant::now() < deadline, "the cleanup thread has not run");
                std::thread::sleep(Duration::from_millis(1));
            }
            root.removal_errors() == 0
        } else {
            guard.cleanup().is_ok()
        };

        let Some((what, bytes)) = put_there else {
            assert!(removed, "the removal of the guard's own directory failed");
            assert!(!path.exists(), "the guard's own directory stands");
            assert_eq!(root.removal_errors(), 0);
            return;
        };
        assert_eq!(
            std::fs::read_to_string(path.join("file")).ok().as_deref(),
            Some(bytes),
            "the cleanup removed a {what} it did not make"
        );
        assert!(!removed, "a cleanup that removed nothing answers an error");
        assert_eq!(root.removal_errors(), 1, "and is counted once");
    }

    /// `shutdown` reports the count. Rejects a failure that the run alone tells.
    #[tokio::test]
    async fn a_shared_directory_that_does_not_empty_is_counted_for_the_shutdown() {
        let mode = <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode;
        for (stays, counted) in [(false, 0), (true, 1)] {
            let data = tempfile::tempdir().expect("a data root");
            let root = super::group_registry::StateRoot::resolve(Some(data.path()));
            let root = root.expect("a root");
            let run_dir = root.run_root().expect("a run root").join("a-run");
            let held = root.enter_work_dir().expect("the way in");
            assert!(held.is_some());
            let left = root.path().join("cwd/left");
            std::fs::create_dir(&left).expect("a directory");
            std::fs::write(left.join("file"), "made up").expect("a file");
            if stays {
                std::fs::set_permissions(&left, mode(0o500)).expect("closed");
            }
            let limits = super::SubprocessLimits::default();
            let ended = super::leave_work_dir(held, run_dir, &limits).await;
            if stays {
                std::fs::set_permissions(&left, mode(0o700)).expect("opened");
            }
            assert_eq!(ended.is_err(), stays);
            assert_eq!(root.removal_errors(), counted);
        }
    }

    #[test]
    fn cleanup_removes_the_directory_it_made() {
        a_guard_removes_only_what_it_made(Under::ItsDirectory, false);
    }

    /// The guard's removal is the sweep's walk, which crosses no mount. No mount can be made here, so two empty directories tell the walk from the removals that cross one: the standard library's refuses the directory it cannot open, and `remove_tree` the one it cannot open a second time. File modes do not bind root, so the case shows nothing there.
    #[test]
    fn cleanup_removes_by_the_walk_of_the_sweep() {
        use std::os::unix::fs::PermissionsExt;

        let data = tempfile::tempdir().expect("a data root");
        let root = super::group_registry::StateRoot::resolve(Some(data.path())).expect("a root");
        let guard = super::PrivateDir::create(&root, "guard").expect("a private dir");
        let path = guard.path().to_owned();
        for (name, mode) in [("unopened", 0o000), ("unlisted", 0o600)] {
            let dir = path.join(name);
            std::fs::create_dir(&dir).expect("a directory");
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(mode)).expect("a mode");
        }
        assert_eq!(guard.cleanup().map_err(|err| err.kind), Ok(()));
        assert!(!path.exists());
    }

    #[test]
    fn cleanup_leaves_a_directory_put_under_its_name() {
        a_guard_removes_only_what_it_made(Under::AnotherDirectory, false);
    }

    #[test]
    fn cleanup_leaves_a_link_put_under_its_name() {
        a_guard_removes_only_what_it_made(Under::ALink, false);
    }

    #[test]
    fn a_drop_removes_the_directory_it_made() {
        a_guard_removes_only_what_it_made(Under::ItsDirectory, true);
    }

    #[test]
    fn a_drop_leaves_a_directory_put_under_its_name() {
        a_guard_removes_only_what_it_made(Under::AnotherDirectory, true);
    }

    #[test]
    fn a_drop_leaves_a_link_put_under_its_name() {
        a_guard_removes_only_what_it_made(Under::ALink, true);
    }

    /// `create` settles a directory it cannot hand out before it answers: no job is left to a thread, and a refusal is counted. The swap stands ahead of the mode change here, so the test shows that the check is made and not that it comes last.
    #[test]
    fn a_creation_that_fails_is_settled_when_it_returns() {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

        for link in [false, true] {
            let data = tempfile::tempdir().expect("a data root");
            let root =
                super::group_registry::StateRoot::resolve(Some(data.path())).expect("a root");
            let path = root.run_root().expect("a run root").join("made");
            let aside = data.path().join("aside");
            std::fs::create_dir(&path).expect("a directory");
            std::fs::write(path.join("file"), "made").expect("its file");
            let made = super::MadeDir::read(&path).expect("its identity");
            std::fs::rename(&path, &aside).expect("moved aside");
            if link {
                std::os::unix::fs::symlink(&aside, &path).expect("a link");
            } else {
                std::fs::create_dir(&path).expect("another directory");
                std::fs::write(path.join("file"), "put there").expect("its file");
            }

            let refused = super::PrivateDir::finish(made).map(drop);
            assert_eq!(root.removal_errors(), 1, "counted once, on return");
            let refused = refused.expect_err("another entry is not handed out");
            assert_eq!(refused.kind(), std::io::ErrorKind::Other);
            let stands = std::fs::read_to_string(path.join("file")).expect("what was put there");
            assert_eq!(stands, if link { "made" } else { "put there" });
            assert!(aside.join("file").exists(), "the directory moved aside");
        }

        let data = tempfile::tempdir().expect("a data root");
        let path = data.path().join("made");
        let mut builder = std::fs::DirBuilder::new();
        builder.mode(0o000).create(&path).expect("a directory");
        let made = super::MadeDir::read(&path).expect("its identity");
        let dir = super::PrivateDir::finish(made).expect("its own directory");
        let mode = std::fs::metadata(dir.path())
            .expect("it stands")
            .permissions();
        assert_eq!(mode.mode() & 0o777, 0o700);
    }

    /// `MadeDir::remove` requires the path itself to identify a directory with the recorded device and inode.
    #[test]
    fn a_made_dir_is_a_directory_on_its_own_device() {
        use std::os::unix::fs::MetadataExt;

        let data = tempfile::tempdir().expect("a data root");
        let path = data.path().join("dir");
        std::fs::create_dir(&path).expect("a directory");
        let file = path.join("file");
        std::fs::write(&file, b"made").expect("a file");
        let link = data.path().join("link");
        std::os::unix::fs::symlink(&path, &link).expect("a link");

        assert!(super::MadeDir::read(&link).is_err(), "read through a link");
        assert!(super::MadeDir::read(&file).is_err(), "read a file");

        let meta = std::fs::symlink_metadata(&link).expect("the link's own metadata");
        let with_its_inode = super::MadeDir {
            path: link.clone(),
            device: meta.dev(),
            inode: meta.ino(),
        };
        assert!(with_its_inode.remove().is_err(), "a link is no directory");
        assert!(link.is_symlink(), "the link was removed");

        let mut on_another_device = super::MadeDir::read(&path).expect("a made directory");
        on_another_device.device ^= 1;
        assert!(on_another_device.remove().is_err(), "another device");
        assert_eq!(std::fs::read(&file).expect("the file stands"), b"made");
        let counted = super::removal_errors().lock().expect("the counts");
        assert_eq!(counted.get(data.path()), Some(&2), "each refusal once");
    }

    /// A run whose spawner does not start, since the system gives the process no new thread, leaves none of its
    /// handshake pipes open while every blocking slot is taken. The process's limit and its one spawner are the
    /// subject, so the test runs itself again as a child. Where the registrar starts ahead of the refusal, it waits
    /// for a slot with two pipe ends. A private directory dropped in the same moment stays, and no thread owes its
    /// removal.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_run_refused_at_the_spawner_leaves_no_pipe_open() {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        const CHILD: &str = "EIDNARA_REFUSED_SPAWNER_TEST_CHILD";
        const UNBOUND: &str = "the lowered limit refused no thread, so this run shows nothing";
        if std::env::var_os(CHILD).is_none() {
            // libtest names tests without the crate segment that `module_path!` includes.
            let (_, module) = module_path!().split_once("::").expect("a module path");
            let test = stringify!(a_run_refused_at_the_spawner_leaves_no_pipe_open);
            let child = std::process::Command::new(std::env::current_exe().expect("this binary"))
                .args(["--exact", &format!("{module}::{test}"), "--nocapture"])
                .env(CHILD, "1")
                .output()
                .expect("the child runs");
            let said = String::from_utf8_lossy(&child.stdout);
            let reported = String::from_utf8_lossy(&child.stderr);
            assert!(child.status.success(), "{said}\n{reported}");
            assert!(said.contains("1 passed"), "{said}");
            if said.contains(UNBOUND) {
                assert!(std::env::var_os("CI").is_none(), "{UNBOUND}");
                eprintln!("{UNBOUND}");
            }
            return;
        }
        // The child's own bound: its parent waits for its end, and the test holds every blocking slot.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(30));
            eprintln!("the child outlasted its bound");
            std::process::exit(1);
        });
        let data = tempfile::tempdir().expect("a data root");
        let root = super::group_registry::StateRoot::resolve(Some(data.path())).expect("a root");
        let dropped = super::PrivateDir::create(&root, "refused-cleanup").expect("a private dir");
        let left = dropped.path().to_owned();
        let spec = super::SubprocessSpec {
            executable: "/bin/true".into(),
            args: Vec::new(),
            env: Vec::new(),
            working_dir: data.path().to_owned(),
            stdin: zeroize::Zeroizing::new(Vec::new()),
            inherit_fds: Vec::new(),
            state_root: root,
            rlimits: Vec::new(),
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let _slots = super::blocking_slots()
            .try_acquire_many(super::BLOCKING_SLOTS as u32)
            .expect("every slot is free");
        let open = || std::fs::read_dir("/proc/self/fd").expect("fds").count();
        let before = open();
        let whole = getrlimit(Resource::Nproc);
        let short = Rlimit {
            current: Some(1),
            maximum: whole.maximum,
        };
        setrlimit(Resource::Nproc, short).expect("the soft limit lowers");
        if std::thread::Builder::new().spawn(|| {}).is_ok() {
            println!("{UNBOUND}");
            return;
        }
        let (limits, cancel) = (super::SubprocessLimits::default(), Default::default());
        let run = super::run(spec, &limits, &cancel, super::StdoutFilter::default());
        let refused = runtime.block_on(run).err().expect("the spawner is refused");
        assert_eq!(refused.kind(), std::io::ErrorKind::WouldBlock, "{refused}");
        // The system's reason stands inside the error of a refused thread, and a refused fork has none inside.
        let inner = refused.get_ref().and_then(|inner| inner.downcast_ref());
        let reason = inner.and_then(std::io::Error::raw_os_error);
        assert_eq!(reason, Some(libc::EAGAIN), "{refused:?}");
        assert_eq!(open(), before);

        // The cleanup thread does not start either. Where its refused removal is counted as one it still owes, the
        // filesystem jobs of this process never read idle again.
        drop(dropped);
        assert!(left.is_dir(), "no thread removed the dropped directory");
        let owed = super::DEFERRED_REMOVALS.load(std::sync::atomic::Ordering::Acquire);
        assert_eq!(owed, 0, "no thread owes the refused removal");
    }

    /// Rejects a descriptor that is opened for a process which is no child of this one, and an answer that keeps a leader once its child is reaped.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_leaders_descriptor_names_an_unreaped_child_alone() {
        use rustix::process::WaitId;
        use std::os::fd::AsFd;
        let own = rustix::process::getpid();
        assert!(super::open_leader(own).is_none());
        let mut child = std::process::Command::new("/bin/true")
            .spawn()
            .expect("a child");
        let number = rustix::process::Pid::from_child(&child);
        let leader = super::open_leader(number).expect("an unreaped child");
        let asked = || super::ask_leader(WaitId::PidFd(leader.as_fd()));
        assert!(asked().is_ok());
        child.wait().expect("the reap");
        assert_eq!(asked().err(), Some(rustix::io::Errno::CHILD));
    }

    /// The spawn handshake of a run whose registrar cannot start, or whose fork is refused or late.
    #[cfg(target_os = "linux")]
    pub(super) mod spawn_handshake {
        use super::super::*;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::mpsc::{Receiver, Sender, channel};
        use std::task::Poll;

        use rustix::process::{
            Pid, Resource, Rlimit, Signal, WaitId, WaitIdOptions, getrlimit, setrlimit,
        };
        use tokio::io::{Interest, unix::AsyncFd};
        use tokio::runtime::Runtime;
        use tokio::time::{sleep, timeout};

        /// The handshake's deadline in a case that waits for it.
        const SHORT: Duration = Duration::from_millis(200);
        /// Longer than `BOUND`, so a run that waits for this deadline fails its case.
        const LONG: Duration = Duration::from_secs(5);
        const BOUND: Duration = Duration::from_secs(3);
        /// The grace of a run that holds the spawner. It is longer than the fixed waits of any case, about 6 s at the most, and its handshake ends within `run_marking`'s 10 s.
        const HELD: Duration = Duration::from_secs(9);
        /// How long a case waits for a state that each correct run reaches. No case asserts on it, so it is long.
        const PATIENCE: Duration = Duration::from_secs(10);

        /// Hold a registrar ahead of its record's write, or behind it and ahead of its last look at the abort and at the run deadline. The job says that it came, and goes on when the case drops its end.
        pub(in super::super) static AHEAD_OF_THE_RECORD: Gate = Gate(Mutex::new(None));
        pub(in super::super) static BEHIND_THE_RECORD: Gate = Gate(Mutex::new(None));

        pub(in super::super) struct Gate(Mutex<Option<(Sender<()>, Receiver<()>)>>);

        impl Gate {
            pub(in super::super) fn pass(&self) {
                if let Some((reached, opened)) = take_ends(&self.0) {
                    let _ = reached.send(());
                    let _ = opened.recv();
                }
            }

            fn close(&self) -> Closed {
                let ((reaches, reached), (open, opened)) = (channel(), channel());
                *self.0.lock().expect("the gate") = Some((reaches, opened));
                Closed {
                    reached,
                    _open: open,
                }
            }
        }

        struct Closed {
            reached: Receiver<()>,
            _open: Sender<()>,
        }

        impl Closed {
            async fn until_reached(&self) {
                let reached = || self.reached.try_recv().is_ok();
                until(reached, "no registrar comes to its record").await;
            }
        }

        type Spawned = io::Result<tokio::process::Child>;
        type Hook = Box<dyn FnMut(Spawned) -> Spawned + Send>;

        /// Runs on the spawner's thread with each result of `spawn`, and gives the reply that the run reads.
        static BEHIND_SPAWN: Mutex<Option<Hook>> = Mutex::new(None);

        pub(in super::super) fn behind_spawn(spawned: Spawned) -> Spawned {
            match &mut *BEHIND_SPAWN.lock().expect("the hook") {
                Some(hook) => hook(spawned),
                None => spawned,
            }
        }

        fn hook_behind_spawn(hook: impl FnMut(Spawned) -> Spawned + Send + 'static) {
            *BEHIND_SPAWN.lock().expect("the hook") = Some(Box::new(hook));
        }

        /// What `kill_group` was asked while a case records it: the group's number, the signal, and whether the leader is an unreaped child of this process.
        static ASKED: Mutex<Option<Vec<(i32, Signal, bool)>>> = Mutex::new(None);

        /// Records each request of `kill_group` until `recorded_signals` takes the record.
        fn record_the_signals() {
            *ASKED.lock().expect("the record") = Some(Vec::new());
        }

        fn recorded_signals() -> Vec<(i32, Signal, bool)> {
            take_ends(&ASKED).expect("a record")
        }

        /// Whether `kill_group` returns ahead of its call: while a case records the requests, no signal leaves the test for a number whose child is reaped.
        pub(in super::super) fn withholds_the_signal(group: Pid, signal: Signal) -> bool {
            let mut asked = ASKED.lock().expect("the record");
            let Some(asked) = asked.as_mut() else {
                return false;
            };
            let held = is_a_child(group, WaitIdOptions::EXITED).is_some();
            asked.push((group.as_raw_nonzero().get(), signal, held));
            !held
        }

        /// `None` where `child` is no unreaped child of this process, and else whether it stands in one of `states`. The call reaps nothing.
        fn is_a_child(child: Pid, states: WaitIdOptions) -> Option<bool> {
            let options = states | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
            match rustix::process::waitid(WaitId::Pid(child), options) {
                Err(Errno::CHILD | Errno::SRCH) => None,
                state => Some(state.expect("an answer on the child").is_some()),
            }
        }

        const CHILD: &str = "EIDNARA_SPAWN_HANDSHAKE_TEST_CHILD";

        /// Runs `case` in a child process of `test`: the blocking slots, the spawner thread and the process limits belong to the process.
        fn in_a_child_of(test: &str, case: impl FnOnce(&Runtime, &Path)) {
            if std::env::var_os(CHILD).is_some() {
                // The child's own bound, on a thread that no runtime drives. It ends this process alone.
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_secs(30));
                    eprintln!("the child outlasted its bound");
                    std::process::exit(1);
                });
                let data = tempfile::tempdir().expect("a data root");
                return case(&one_thread_runtime(), data.path());
            }
            let binary = std::env::current_exe().expect("this binary");
            run_the_child_of(test, &mut std::process::Command::new(binary));
        }

        /// Runs the child process of `test` through `command`, which executes this binary.
        fn run_the_child_of(test: &str, command: &mut std::process::Command) {
            // libtest names tests without the crate segment that `module_path!` includes.
            let (_, module) = module_path!().split_once("::").expect("a module path");
            let child = command
                .args(["--exact", &format!("{module}::{test}"), "--nocapture"])
                .env(CHILD, "1")
                .output()
                .expect("the child runs");
            let said = String::from_utf8_lossy(&child.stdout);
            let reported = String::from_utf8_lossy(&child.stderr);
            assert!(child.status.success(), "{said}\n{reported}");
            assert!(said.contains("1 passed"), "{said}");
            eprint!("{reported}");
        }

        /// A runtime with one thread in its blocking pool.
        fn one_thread_runtime() -> Runtime {
            let mut builder = tokio::runtime::Builder::new_current_thread();
            builder.enable_all().max_blocking_threads(1);
            builder.build().expect("runtime")
        }

        /// Takes the pool's one thread until the returned sender is dropped.
        fn take_the_pool(runtime: &Runtime) -> std::sync::mpsc::Sender<()> {
            let (release, released) = std::sync::mpsc::channel();
            runtime.spawn_blocking(move || released.recv());
            release
        }

        fn take_every_slot() -> tokio::sync::SemaphorePermit<'static> {
            let every = blocking_slots().try_acquire_many(BLOCKING_SLOTS as u32);
            every.expect("every slot is free")
        }

        /// Waits until `reached` holds, for `BOUND` at most.
        async fn until(reached: impl FnMut() -> bool, missed: &str) {
            until_within(BOUND, reached, missed).await;
        }

        async fn until_within(bound: Duration, mut reached: impl FnMut() -> bool, missed: &str) {
            let started = std::time::Instant::now();
            while !reached() {
                assert!(started.elapsed() < bound, "{missed}");
                sleep(Duration::from_millis(5)).await;
            }
        }

        /// Polls `run` once, and says whether it has ended.
        async fn ends_in_a_poll<T>(mut run: std::pin::Pin<&mut impl Future<Output = T>>) -> bool {
            std::future::poll_fn(|context| Poll::Ready(run.as_mut().poll(context).is_ready())).await
        }

        /// Takes a cancelled run past the first of its two waits, on a clock that the case moves: no time that the host takes falls into either wait. `meanwhile` comes inside the first and holds the runtime's thread. The run has signalled its leader then and waits for the reply again. It reads a reply that has come by its next poll, however late that poll is.
        async fn past_its_first_grace(
            mut run: std::pin::Pin<&mut impl Future<Output = io::Result<SubprocessResult>>>,
            meanwhile: impl FnOnce(),
        ) {
            tokio::time::pause();
            let early = ends_in_a_poll(run.as_mut()).await;
            meanwhile();
            tokio::time::advance(LATE).await;
            let ended = early || ends_in_a_poll(run).await;
            tokio::time::resume();
            assert!(!ended, "the run ended ahead of its reply");
        }

        /// Drives `run` to its end and measures how long it waits, on a clock that stands still while a task or a blocking job runs and goes on to the next timer where all wait. A slow host adds nothing to that time, so a bound on it can lie close. Whatever else the run waits for has to have happened ahead of the call.
        async fn on_a_still_clock<T>(run: impl Future<Output = T>) -> (T, Duration) {
            tokio::time::pause();
            let started = tokio::time::Instant::now();
            let ended = run.await;
            let took = started.elapsed();
            tokio::time::resume();
            (ended, took)
        }

        /// Waits until the spawner has sent the reply of each run that was queued ahead of this call. It takes its jobs in turn, so its answer to a command that it cannot start comes behind them.
        async fn until_replied() {
            let end = || fs::File::open("/dev/null").expect("a descriptor").into();
            let absent = tokio::process::Command::new("/absent/harness");
            let answer = queue_spawn(absent, end(), end()).expect("the spawner's queue");
            let answer = timeout(PATIENCE, answer).await;
            let answer = answer.expect("the spawner still holds the reply of a run");
            assert!(answer.expect("an answer").is_err(), "no such harness");
        }

        /// Waits as `until` does, and holds the calling runtime's thread for that time, so no task of it runs.
        fn hold_until(reached: impl FnMut() -> bool, missed: &str) {
            hold_until_within(BOUND, reached, missed);
        }

        fn hold_until_within(bound: Duration, mut reached: impl FnMut() -> bool, missed: &str) {
            let started = std::time::Instant::now();
            while !reached() {
                assert!(started.elapsed() < bound, "{missed}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        /// Waits until `count` runs of this process hold a slot, or more do.
        async fn until_slots_are_taken(count: usize) {
            let taken = || blocking_slots().available_permits() <= BLOCKING_SLOTS - count;
            until(taken, "no registrar takes its slot").await;
        }

        async fn until_slots_are_free() {
            let free = || blocking_slots().available_permits() == BLOCKING_SLOTS;
            until(free, "a job keeps its slot").await;
        }

        /// Holds the calling runtime's thread until `count` slots are free.
        fn hold_until_free(count: usize) {
            let free = || blocking_slots().available_permits() >= count;
            hold_until(free, "the registrar keeps its slot");
        }

        /// Lets the runtime's other tasks run. One turn of its driver can end the caller's timer beside theirs, and the caller then runs ahead of them.
        async fn a_turn() {
            sleep(Duration::from_millis(20)).await;
        }

        /// Runs a harness that adds its working directory as a line to a file of `data` when it executes. It names the file by its whole path, so it leaves the line wherever it runs. The run ends within 10 s, so a case with no bound of its own fails in seconds.
        async fn run_marking(
            data: &Path,
            termination_grace: Duration,
            cancel: &CancellationToken,
        ) -> io::Result<SubprocessResult> {
            let limits = SubprocessLimits {
                termination_grace,
                ..Default::default()
            };
            run_marking_in(data, data, limits, cancel).await
        }

        async fn run_marking_in(
            working_dir: &Path,
            data: &Path,
            limits: SubprocessLimits,
            cancel: &CancellationToken,
        ) -> io::Result<SubprocessResult> {
            run_within(marking(working_dir, data), limits, cancel).await
        }

        /// The harness of `run_marking`, in `working_dir`.
        fn marking(working_dir: &Path, data: &Path) -> SubprocessSpec {
            SubprocessSpec {
                executable: "/bin/sh".into(),
                args: vec![
                    "-c".into(),
                    r#"pwd >> "$0"; exec /bin/cat /proc/self/limits"#.into(),
                    data.join("executed").into(),
                ],
                env: Vec::new(),
                working_dir: working_dir.to_owned(),
                stdin: Zeroizing::new(Vec::new()),
                inherit_fds: Vec::new(),
                state_root: group_registry::StateRoot::resolve(Some(data)).expect("a root"),
                rlimits: Vec::new(),
            }
        }

        async fn run_within(
            spec: SubprocessSpec,
            limits: SubprocessLimits,
            cancel: &CancellationToken,
        ) -> io::Result<SubprocessResult> {
            let run = run(spec, &limits, cancel, StdoutFilter::default());
            timeout(Duration::from_secs(10), run)
                .await
                .expect("the run is still pending 10 s after its start")
        }

        /// How many runs under `data` executed their harness. The shell makes the file ahead of its line, so a file without a line is a harness that executed too.
        fn executions(data: &Path) -> usize {
            match fs::read_to_string(data.join("executed")) {
                Err(absent) if absent.kind() == io::ErrorKind::NotFound => 0,
                marks => marks.expect("the marks").lines().count().max(1),
            }
        }

        /// How many crash records the registry under `data` holds.
        fn records(data: &Path) -> usize {
            let root = group_registry::StateRoot::resolve(Some(data)).expect("a root");
            fs::read_dir(root.path()).expect("the registry").count()
        }

        /// What each of `numbers` names in this process: a closed descriptor reads empty.
        fn descriptors(numbers: &[RawFd]) -> Vec<String> {
            let named = |number| {
                let end = fs::read_link(format!("/proc/self/fd/{number}"));
                end.unwrap_or_default().to_string_lossy().into_owned()
            };
            numbers.iter().map(named).collect()
        }

        /// Holds four descriptors below each one that is opened later. Dropped right ahead of a run, they give it their numbers, the lowest free ones, for its four pipe ends.
        fn four_descriptors() -> Vec<fs::File> {
            let spares = (0..4).map(|_| fs::File::open("/dev/null").expect("a descriptor"));
            spares.collect()
        }

        /// The numbers that `spares` give up here.
        fn give_up(spares: Vec<fs::File>) -> Vec<RawFd> {
            spares.iter().map(AsRawFd::as_raw_fd).collect()
        }

        /// The four pipe ends that `numbers` name, each as `pipe:[inode]`.
        fn pipe_ends(numbers: &[RawFd]) -> Vec<String> {
            let ends = descriptors(numbers);
            assert!(ends.iter().all(|end| end.starts_with("pipe:")), "{ends:?}");
            ends
        }

        fn assert_exits(run: io::Result<SubprocessResult>) {
            let result = run.expect("the run starts");
            assert_eq!(result.end, SubprocessEnd::Exited(0));
            assert!(!result.record_retained);
        }

        /// The run failed with its registration, in the class a caller can retry, and its process group is settled. A refused thread or fork has that class too, and ends no handshake at its deadline.
        fn assert_transient(run: io::Result<SubprocessResult>) {
            let refused = run.err().expect("no registrar started, so no child ran");
            let cause = refused.get_ref();
            assert!(
                cause.is_some_and(|cause| cause.is::<RegistrationFailed>()),
                "{refused:?}"
            );
            let BackendTerminal::Failed(error) = spawn_failure(Harness::Pi, &refused) else {
                panic!("an unsettled group: {refused:?}");
            };
            assert_eq!(error.class, ErrorClass::Transient, "{refused:?}");
        }

        /// The run latches its teardown as unproven, and its two texts say `what` happened: a registration is named only where one failed.
        fn assert_unproven(refused: &io::Error, what: &str) {
            assert_eq!(spawn_error_residue(refused), (true, false), "{refused:?}");
            let said = format!("{what}; the process group could not be confirmed stopped");
            assert_eq!(refused.to_string(), said);
            let BackendTerminal::FailedUnresolved(error) = spawn_failure(Harness::Pi, refused)
            else {
                panic!("a settled group: {refused:?}");
            };
            assert_eq!(error.message, format!("pi backend {said}"));
        }

        /// Whether this process has a child, running or unreaped. The call reaps nothing.
        fn has_a_child() -> bool {
            let options = WaitIdOptions::EXITED | WaitIdOptions::NOWAIT | WaitIdOptions::NOHANG;
            let found = rustix::process::waitid(WaitId::All, options);
            !matches!(found, Err(rustix::io::Errno::CHILD))
        }

        /// The directory of this process's child under `/proc`.
        fn child() -> Option<PathBuf> {
            let parent = format!("\nPPid:\t{}\n", std::process::id());
            let mut processes = fs::read_dir("/proc").expect("/proc").flatten();
            let child = processes.find(|process| {
                let status = fs::read_to_string(process.path().join("status"));
                status.is_ok_and(|status| status.contains(&parent))
            })?;
            Some(child.path())
        }

        /// The limits of this process's child.
        fn child_limits() -> Option<String> {
            fs::read_to_string(child()?.join("limits")).ok()
        }

        async fn until_a_child_is_forked() {
            until(has_a_child, "no child is forked").await;
        }

        /// Polls `run` until `reached` ends, which comes first.
        async fn until_ahead_of(
            run: impl Future<Output = io::Result<SubprocessResult>>,
            reached: impl Future<Output = ()>,
        ) {
            tokio::select! {
                _ = run => panic!("the run ended ahead of its registrar"),
                () = reached => {}
            }
        }

        /// Polls `run` until its child is forked.
        async fn until_forked(run: impl Future<Output = io::Result<SubprocessResult>>) {
            until_ahead_of(run, until_a_child_is_forked()).await;
        }

        /// The run was cancelled ahead of its harness, and reports that it left no record.
        fn assert_cancelled(run: io::Result<SubprocessResult>) {
            let result = run.expect("a cancelled run is a result");
            assert_eq!(result.end, SubprocessEnd::Cancelled);
            assert!(!result.record_retained);
        }

        fn assert_the_deadline_refuses(runtime: &Runtime, data: &Path) {
            let cancel = CancellationToken::new();
            let ended = runtime
                .block_on(async { timeout(BOUND, run_marking(data, SHORT, &cancel)).await })
                .expect("the handshake is still pending 3 s after its start, where its deadline is 200 ms");
            assert_transient(ended);
            assert!(!has_a_child(), "the run's child is still at the spawner");
            assert_eq!(executions(data), 0, "the refused run executed");
        }

        fn assert_the_deadline_ends_the_handshake(
            runtime: &Runtime,
            data: &Path,
            free: impl FnOnce(),
        ) {
            let cancel = CancellationToken::new();
            assert_the_deadline_refuses(runtime, data);
            let run = runtime.block_on(async {
                let mut run = std::pin::pin!(run_marking(data, LONG, &cancel));
                let pending = timeout(BOUND, &mut run).await;
                assert!(
                    pending.is_err(),
                    "the handshake ended ahead of its 5 s deadline"
                );
                free();
                run.await
            });
            assert_exits(run);
            let marks = fs::read_to_string(data.join("executed")).expect("the run executed");
            let entered = fs::canonicalize(data).expect("the working directory");
            assert_eq!(marks, format!("{}\n", entered.display()));
        }

        /// Rejects a handshake with no deadline of its own, which waits for a slot until the run deadline with its child ahead of `exec`.
        #[test]
        fn every_slot_taken() {
            in_a_child_of("every_slot_taken", |runtime, data| {
                let slots = take_every_slot();
                assert_the_deadline_ends_the_handshake(runtime, data, || drop(slots));
            });
        }

        /// Rejects a deadline on the slot's wait alone: this registrar has its slot and waits for a thread.
        #[test]
        fn every_pool_thread_taken() {
            in_a_child_of("every_pool_thread_taken", |runtime, data| {
                let release = take_the_pool(runtime);
                assert_the_deadline_ends_the_handshake(runtime, data, || drop(release));
            });
        }

        /// Rejects a waiter that takes a lasting error of its watch for a pipe that is not ready: it then holds the barrier for good. A poll fails where the process's descriptor limit is lowered behind the pipe. A spawn fails there too, ahead of its fork: the second half rejects a waiter that takes the pipe's end for not ready, since the refused run waits for it.
        #[test]
        fn a_waiter_whose_poll_would_fail() {
            in_a_child_of("a_waiter_whose_poll_would_fail", |runtime, data| {
                let deadline = SHORT * 5;
                let slots = take_every_slot();
                let cancel = CancellationToken::new();
                let started = std::time::Instant::now();
                let ended = runtime.block_on(async {
                    let mut run = std::pin::pin!(run_marking(data, deadline, &cancel));
                    until_forked(&mut run).await;
                    let _lowered = NoDescriptor::left();
                    assert!(started.elapsed() < deadline, "the waiter has its watch");
                    timeout(BOUND, run).await
                });
                assert_transient(ended.expect("the waiter holds the barrier behind its deadline"));
                assert!(!has_a_child(), "the run's child is still at the spawner");
                drop(slots);

                behind_a_held_spawner(runtime, data, |held| {
                    let _rest = take_the_rest();
                    let refused = runtime.block_on(async {
                        let mut late = std::pin::pin!(run_marking(data, SHORT, &cancel));
                        let pending = timeout(SHORT * 2, &mut late).await;
                        assert!(pending.is_err(), "the fork was not late");
                        let _lowered = NoDescriptor::left();
                        held.cancel();
                        timeout(BOUND, late).await
                    });
                    let refused = refused.expect("the refused spawn waits for the waiter");
                    let refused = refused.err().expect("no descriptor for a spawn");
                    assert_eq!(refused.raw_os_error(), Some(libc::EMFILE), "{refused:?}");
                });
            });
        }

        /// Holds this process's soft descriptor limit at 0.
        struct NoDescriptor(Rlimit);

        impl NoDescriptor {
            fn left() -> Self {
                let files = getrlimit(Resource::Nofile);
                let none = Rlimit {
                    current: Some(0),
                    ..files
                };
                setrlimit(Resource::Nofile, none).expect("the soft limit lowers");
                Self(files)
            }
        }

        impl Drop for NoDescriptor {
            fn drop(&mut self) {
                setrlimit(Resource::Nofile, self.0).expect("the soft limit rises");
            }
        }

        /// Rejects a waiter that ends with its registrar's panic: tokio panics where the system refuses the pool its first thread, and the child still stands at its barrier.
        #[test]
        fn a_pool_without_a_thread() {
            in_a_child_of("a_pool_without_a_thread", |_, data| {
                let mut builder = tokio::runtime::Builder::new_current_thread();
                // No address space holds this stack, so the system refuses the thread and still forks.
                builder.enable_all().thread_stack_size(1 << 50);
                let runtime = builder.build().expect("runtime");
                assert_the_deadline_refuses(&runtime, data);
            });
        }

        /// Rejects a child that enters its working directory ahead of its pid report: a directory that stalls would then hold the handshake past its deadline. A directory that is absent shows the order, and with a slot free the run ends with its error.
        #[test]
        fn a_working_directory_behind_the_barrier() {
            in_a_child_of("a_working_directory_behind_the_barrier", |runtime, data| {
                let (absent, cancel) = (data.join("absent"), CancellationToken::new());
                let ended = |termination_grace| {
                    let limits = SubprocessLimits {
                        termination_grace,
                        ..Default::default()
                    };
                    runtime.block_on(run_marking_in(&absent, data, limits, &cancel))
                };
                let slots = take_every_slot();
                assert_transient(ended(SHORT));
                drop(slots);
                let refused = ended(LONG).err().expect("no such directory");
                assert_eq!(refused.raw_os_error(), Some(libc::ENOENT), "{refused:?}");
                assert_eq!(records(data), 0, "the directory's error leaves a record");
                assert!(!has_a_child(), "the run's child is still at the spawner");
            });
        }

        /// The harness executes only behind the release that its run lets pass, and the run sees that one release. A
        /// release that the run refuses ends the child ahead of `exec`, as a registration that failed.
        #[test]
        fn a_child_runs_only_behind_the_release_that_its_run_lets_pass() {
            let test = "a_child_runs_only_behind_the_release_that_its_run_lets_pass";
            in_a_child_of(test, |runtime, data| {
                let (cancel, limits) = (CancellationToken::new(), SubprocessLimits::default());
                let seen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let ended = |passes: bool| {
                    let seen = Arc::clone(&seen);
                    let release: ChildRelease =
                        Arc::new(move |release: &mut dyn FnMut() -> bool| {
                            let released = passes && release();
                            seen.fetch_add(usize::from(released), Ordering::SeqCst);
                            released
                        });
                    let filter = StdoutFilter::default();
                    let spec = marking(data, data);
                    let run = run_with_child_release(spec, &limits, &cancel, filter, Some(release));
                    let run = async { timeout(PATIENCE, run).await.expect("the run ends") };
                    runtime.block_on(run)
                };
                assert_transient(ended(false));
                let refused = (executions(data), records(data), seen.load(Ordering::SeqCst));
                assert_eq!(refused, (0, 0, 0), "a refused release let the harness run");
                assert_exits(ended(true));
                let passed = (executions(data), seen.load(Ordering::SeqCst));
                assert_eq!(
                    passed,
                    (1, 1),
                    "the run did not see its child's one release"
                );
            });
        }

        /// The soft core limit in a text of `/proc/<pid>/limits`.
        fn core_limit(limits: &str) -> Option<&str> {
            let core = limits.lines().find(|limit| limit.starts_with("Max core"))?;
            core.split_whitespace().nth(4)
        }

        /// Rejects a child that waits at its barrier with the host's core limit: its core file is a copy of the host and lands in the host's working directory. Rejects a harness that starts without the limit it inherits, too.
        #[test]
        fn a_child_at_its_barrier_leaves_no_core_file() {
            in_a_child_of(
                "a_child_at_its_barrier_leaves_no_core_file",
                |runtime, data| {
                    let mut core = getrlimit(Resource::Core);
                    core.current = core.maximum;
                    setrlimit(Resource::Core, core).expect("the soft limit rises");
                    let own = fs::read_to_string("/proc/self/limits").expect("the limits");
                    let own = core_limit(&own).expect("a core limit");
                    if own == "0" {
                        let unbound = "the hard core limit is 0, so this run shows nothing";
                        assert!(std::env::var_os("CI").is_none(), "{unbound}");
                        return eprintln!("{unbound}");
                    }
                    let (slots, cancel) = (take_every_slot(), CancellationToken::new());
                    let result = runtime.block_on(async {
                        let mut run = std::pin::pin!(run_marking(data, LONG, &cancel));
                        until_forked(&mut run).await;
                        let lowered =
                            || child_limits().as_deref().and_then(core_limit) == Some("0");
                        until(lowered, "the waiting child keeps the host's core limit").await;
                        drop(slots);
                        run.await.expect("the run starts")
                    });
                    let harness = String::from_utf8_lossy(&result.stdout);
                    assert_eq!(core_limit(&harness), Some(own), "{harness}");
                },
            );
        }

        /// Rejects a limit that panics when it is added to a clock, and a cap past the crate's own: the run is refused with an error, and nothing executes.
        #[test]
        fn a_limit_that_no_clock_holds() {
            let data = tempfile::tempdir().expect("a data root");
            let (runtime, cancel) = (one_thread_runtime(), CancellationToken::new());
            let past = crate::config::MAX_CONFIG_DURATION + Duration::from_nanos(1);
            for (limit, past) in [(0, past), (1, past), (2, past), (0, Duration::MAX)] {
                let mut durations = [LONG; 3];
                durations[limit] = past;
                let [run_timeout, termination_grace, drain_grace] = durations;
                let limits = SubprocessLimits {
                    run_timeout,
                    termination_grace,
                    drain_grace,
                    ..Default::default()
                };
                let run = run_marking_in(data.path(), data.path(), limits, &cancel);
                let refused = runtime.block_on(run).err().expect("no such clock");
                assert_eq!(refused.kind(), io::ErrorKind::InvalidInput);
            }
            assert_eq!(executions(data.path()), 0, "the refused run executed");
        }

        /// Rejects a refusal that waits for the registrar, until a slot is free or until the handshake's deadline.
        #[test]
        fn a_refused_fork_beside_taken_slots() {
            in_a_child_of("a_refused_fork_beside_taken_slots", |runtime, data| {
                let cancel = CancellationToken::new();
                // This run starts the spawner thread ahead of the lowered limit.
                assert_exits(runtime.block_on(run_marking(data, LONG, &cancel)));
                let _slots = take_every_slot();
                let short = Rlimit {
                    current: Some(1),
                    maximum: getrlimit(Resource::Nproc).maximum,
                };
                setrlimit(Resource::Nproc, short).expect("the soft limit lowers");
                if std::thread::Builder::new().spawn(|| {}).is_ok() {
                    let unbound = "the lowered limit refused no thread, so this run shows nothing";
                    assert!(std::env::var_os("CI").is_none(), "{unbound}");
                    return eprintln!("{unbound}");
                }
                let refused = runtime
                    .block_on(async { timeout(BOUND, run_marking(data, LONG, &cancel)).await })
                    .expect("the refused fork is still unanswered 3 s after it")
                    .err()
                    .expect("the fork is refused");
                // A spawner thread that is refused has no errno of its own, and a fork has.
                assert_eq!(refused.raw_os_error(), Some(libc::EAGAIN), "{refused:?}");
            });
        }

        /// Holds this process's soft limit of threads at 1, where the system refuses each new one with `EAGAIN`.
        struct NoThread(Rlimit);

        impl NoThread {
            /// `None` where the lowered limit refuses no thread, as for a privileged user: the case then shows nothing, and fails under `CI`.
            fn left() -> Option<Self> {
                let threads = getrlimit(Resource::Nproc);
                let one = Rlimit {
                    current: Some(1),
                    ..threads
                };
                setrlimit(Resource::Nproc, one).expect("the soft limit lowers");
                let lowered = Self(threads);
                if std::thread::Builder::new().spawn(|| {}).is_err() {
                    return Some(lowered);
                }
                let unbound = "the lowered limit refused no thread, so this run shows nothing";
                assert!(std::env::var_os("CI").is_none(), "{unbound}");
                eprintln!("{unbound}");
                None
            }
        }

        impl Drop for NoThread {
            fn drop(&mut self) {
                setrlimit(Resource::Nproc, self.0).expect("the soft limit rises");
            }
        }

        /// A runtime of the daemon's kind. Its workers are threads of the pool, so tokio queues a job whose thread is refused and reports nothing. The runtime of `in_a_child_of` has no thread in its pool until its first job, and tokio panics in the submitter where the system refuses that one.
        fn two_worker_runtime() -> Runtime {
            let mut builder = tokio::runtime::Builder::new_multi_thread();
            let builder = builder.enable_all().worker_threads(2);
            builder.build().expect("runtime")
        }

        /// How long a caller waits for a job that no thread takes.
        const ABANDONED: Duration = Duration::from_millis(100);

        /// Whether the helper's answer is the error of a failed blocking task.
        fn is_failed_task<T>(answer: &io::Result<T>) -> bool {
            matches!(answer, Err(refused) if refused.kind() == io::ErrorKind::Other
                && refused.to_string().starts_with("blocking task failed: "))
        }

        /// Rejects a teardown that unwinds its run where the pool gets no thread, and one that reads the refused member scan as an empty group.
        #[test]
        fn a_pool_thread_refused_during_teardown() {
            in_a_child_of("a_pool_thread_refused_during_teardown", |_, data| {
                const POOL: &str = "retiring-pool";
                let mut builder = tokio::runtime::Builder::new_current_thread();
                builder.enable_all().max_blocking_threads(1);
                builder.thread_name(POOL).thread_keep_alive(SHORT);
                let runtime = builder.build().expect("runtime");
                let pool_threads = || {
                    let threads = fs::read_dir("/proc/self/task").expect("the threads");
                    let named = |thread: &fs::DirEntry| {
                        let name = fs::read_to_string(thread.path().join("comm"));
                        name.is_ok_and(|name| name.trim_end() == POOL)
                    };
                    threads.flatten().filter(named).count()
                };
                // The harness ends when the case drops its end of this pipe.
                let (awaited, held) = rustix::pipe::pipe_with(rustix::pipe::PipeFlags::CLOEXEC)
                    .expect("a pipe for the harness");
                let spec = SubprocessSpec {
                    executable: "/bin/cat".into(),
                    args: vec![format!("/dev/fd/{}", awaited.as_raw_fd()).into()],
                    inherit_fds: vec![awaited.as_raw_fd()],
                    ..marking(data, data)
                };
                let limits = SubprocessLimits {
                    termination_grace: SHORT * 5,
                    ..Default::default()
                };
                let cancel = CancellationToken::new();
                let mut run = std::pin::pin!(run_within(spec, limits, &cancel));
                let retired = || records(data) == 1 && pool_threads() == 0;
                let retired = until_within(PATIENCE, retired, "the pool keeps its thread");
                runtime.block_on(until_ahead_of(run.as_mut(), retired));
                let Some(_lowered) = NoThread::left() else {
                    return;
                };
                drop(held);
                let ended = std::panic::AssertUnwindSafe(|| runtime.block_on(run));
                let ended = std::panic::catch_unwind(ended);
                let ended = ended.expect("the refused thread unwound the run");
                let result = ended.expect("a started run is a result");
                assert_eq!(result.end, SubprocessEnd::TeardownUnconfirmed);
                assert_eq!(records(data), 1, "the unproven run's record is gone");
            });
        }

        /// Rejects a helper whose refused jobs keep their slots: as many refusals as there are slots stop it for its own callers. On the runtime of two workers nothing tells the helper of a refusal, and a caller that gives up frees the slot.
        #[test]
        fn refused_submissions_give_their_slots_back() {
            in_a_child_of("refused_submissions_give_their_slots_back", |runtime, _| {
                for (runtime, told) in [(runtime, BLOCKING_SLOTS), (&two_worker_runtime(), 0)] {
                    let Some(lowered) = NoThread::left() else {
                        return;
                    };
                    runtime.block_on(async {
                        let submit = |_| tokio::spawn(timeout(ABANDONED, off_runtime(|| ())));
                        let callers: Vec<_> = (0..BLOCKING_SLOTS).map(submit).collect();
                        let (mut refused, mut abandoned) = (0, 0);
                        for caller in callers {
                            match caller.await {
                                Ok(Ok(answer)) => refused += usize::from(is_failed_task(&answer)),
                                Ok(Err(_)) => abandoned += 1,
                                Err(_) => {}
                            }
                        }
                        let idle = filesystem_jobs_idle();
                        drop(lowered);
                        let answer = timeout(BOUND, off_runtime(|| ())).await;
                        let answer = answer
                            .expect("the helper is still unanswered 3 s after the limit rose");
                        answer.expect("the pool has its thread");
                        assert!(idle, "a job that never ran keeps its slot");
                        assert_eq!((refused, abandoned), (told, BLOCKING_SLOTS - told));
                    });
                }
            });
        }

        /// Submits a job that no thread takes and waits for it for `ABANDONED`. Behind the answer a thread comes. Gives the answer, whether every slot was free ahead of that thread, and whether the job ran.
        fn refused_ahead_of_a_thread(
            runtime: &Runtime,
        ) -> Option<(Option<io::Result<()>>, bool, bool)> {
            let lowered = NoThread::left()?;
            let ran = Arc::new(AtomicBool::new(false));
            let mark = Arc::clone(&ran);
            let job = off_runtime(move || mark.store(true, Ordering::SeqCst));
            let (answer, idle) = runtime.block_on(async {
                let answer = tokio::spawn(timeout(ABANDONED, job)).await;
                let idle = filesystem_jobs_idle();
                drop(lowered);
                // The pool takes its jobs in the order of their submission, so the job has had its turn when this one has.
                let turn = tokio::task::spawn_blocking(|| ());
                turn.await.expect("the pool has its thread");
                (answer.ok().and_then(Result::ok), idle)
            });
            Some((answer, idle, ran.load(Ordering::SeqCst)))
        }

        /// Rejects a refused job that stays queued as it is: it would run behind the answer that it did not.
        #[test]
        fn a_refused_job_never_runs() {
            in_a_child_of("a_refused_job_never_runs", |runtime, _| {
                let Some((answer, idle, ran)) = refused_ahead_of_a_thread(runtime) else {
                    return;
                };
                assert!(
                    !ran,
                    "a job whose submission was refused ran on a thread that came later"
                );
                assert!(answer.is_some_and(|answer| is_failed_task(&answer)));
                assert!(idle, "a job that never ran keeps its slot");
            });
        }

        /// Rejects an unstarted job that outlives its caller: a record's removal would happen behind a run that reported the record as retained.
        #[test]
        fn an_unstarted_job_whose_caller_stopped_waiting_never_runs() {
            let test = "an_unstarted_job_whose_caller_stopped_waiting_never_runs";
            in_a_child_of(test, |_, _| {
                let refused = refused_ahead_of_a_thread(&two_worker_runtime());
                let Some((answer, idle, ran)) = refused else {
                    return;
                };
                assert!(
                    !ran,
                    "a job ran behind the caller that stopped waiting for it"
                );
                assert!(answer.is_none(), "the unstarted job was answered for");
                assert!(idle, "a job that never ran keeps its slot");
            });
        }

        /// Rejects an error for a refused job that a later thread took ahead of its caller's next poll: the job runs, so its caller waits for its answer.
        #[test]
        fn a_job_that_started_behind_its_refusal_is_answered_for() {
            let test = "a_job_that_started_behind_its_refusal_is_answered_for";
            in_a_child_of(test, |runtime, _| {
                let Some(lowered) = NoThread::left() else {
                    return;
                };
                runtime.block_on(async {
                    let ((starts, started), (release, released)) = (channel(), channel::<()>());
                    let mut job = std::pin::pin!(off_runtime(move || {
                        let _ = starts.send(());
                        let _ = released.recv();
                        7
                    }));
                    let early = ends_in_a_poll(job.as_mut()).await;
                    assert!(!early, "the job was answered for ahead of its refusal");
                    // The submission is refused in this turn, and the caller is not polled.
                    a_turn().await;
                    drop(lowered);
                    tokio::task::spawn_blocking(|| ());
                    let started = || started.try_recv().is_ok();
                    hold_until(started, "no thread takes the refused job");
                    let early = ends_in_a_poll(job.as_mut()).await;
                    assert!(!early, "the job was answered for while it runs");
                    drop(release);
                    assert_eq!(job.await.expect("the job ran"), 7);
                });
            });
        }

        /// Rejects a helper that keeps the slot in its caller's future while the job runs: jobs that a stalled filesystem holds would then pile up behind callers that gave up. Rejects one that unwinds its caller with a step's own panic, too.
        #[test]
        fn a_started_job_keeps_its_slot_behind_its_caller() {
            let test = "a_started_job_keeps_its_slot_behind_its_caller";
            in_a_child_of(test, |runtime, _| {
                runtime.block_on(async {
                    let (release, released) = channel::<()>();
                    let (starts, started) = tokio::sync::oneshot::channel();
                    let job = off_runtime(move || {
                        let _ = starts.send(());
                        let _ = released.recv();
                    });
                    tokio::select! {
                        _ = job => panic!("the job is held"),
                        started = started => started.expect("the job starts"),
                    }
                    let taken = BLOCKING_SLOTS - blocking_slots().available_permits();
                    assert_eq!(taken, 1, "the running job gave its slot back");
                    drop(release);
                    until_slots_are_free().await;

                    let panicked = off_runtime(|| -> () { panic!("the step's own") }).await;
                    assert!(is_failed_task(&panicked));
                    assert!(filesystem_jobs_idle(), "the panicked job keeps its slot");
                });
            });
        }

        /// Rejects an emptying of the shared working directory that keeps the lock in a job that never starts: no later OpenCode run of the daemon would get the directory. The next run that enters empties it. Rejects one that nothing counts, too: the shutdown would report clean over the run's files.
        #[test]
        fn an_emptying_that_never_started_lets_its_lock_go() {
            let test = "an_emptying_that_never_started_lets_its_lock_go";
            in_a_child_of(test, |runtime, data| {
                let root = group_registry::StateRoot::resolve(Some(data)).expect("a root");
                let run_dir = root.run_root().expect("a run root").join("a-run");
                let left = root.path().join("cwd/left");
                let limits = SubprocessLimits {
                    termination_grace: ABANDONED,
                    ..Default::default()
                };
                for (counted, runtime, kind) in [
                    (1, runtime, io::ErrorKind::Other),
                    (2, &two_worker_runtime(), io::ErrorKind::TimedOut),
                ] {
                    let held = root.enter_work_dir().expect("the way in");
                    assert!(held.is_some());
                    fs::write(&left, "made up").expect("a file");
                    let Some(_lowered) = NoThread::left() else {
                        return;
                    };
                    let emptied = leave_work_dir(held, run_dir.clone(), &limits);
                    let ended = runtime.block_on(emptied);
                    assert_eq!(ended, Err(CleanupFailure { kind }));
                    assert!(left.exists(), "the emptying started");
                    let backend = Arc::new(crate::model_execution::tests::NoRuns);
                    let component =
                        crate::model_execution::ModelExecutionComponent::new(backend, root.clone());
                    let reported =
                        runtime.block_on(crate::CompositeComponent::shutdown(&component));
                    let reported = reported.expect_err("the shutdown reads clean").to_string();
                    let residue = format!("{counted} run(s) could not remove their private run");
                    assert!(reported.contains(&residue), "{reported}");
                    let next = root.enter_work_dir().expect("the way in");
                    assert!(next.is_some(), "the unstarted emptying keeps the lock");
                    assert!(!left.exists(), "the next run finds the last one's file");
                }
            });
        }

        /// Rejects a cancellation that frees the child and still answers `TeardownUnconfirmed`, and one that gives up the registrar alone: the pipe ends stand in a cell of their own.
        #[test]
        fn a_run_cancelled_ahead_of_its_registrar() {
            in_a_child_of("a_run_cancelled_ahead_of_its_registrar", |runtime, data| {
                let slots = take_every_slot();
                assert_a_cancelled_run_leaves_no_child(runtime, data);
                drop(slots);
                let _release = take_the_pool(runtime);
                assert_a_cancelled_run_leaves_no_child(runtime, data);
            });
        }

        /// Rejects a run deadline that leaves the handshake to its own deadline, which is the later one here.
        #[test]
        fn a_run_timed_out_ahead_of_its_registrar() {
            in_a_child_of("a_run_timed_out_ahead_of_its_registrar", |runtime, data| {
                let _slots = take_every_slot();
                let limits = SubprocessLimits {
                    run_timeout: SHORT,
                    termination_grace: LONG,
                    ..Default::default()
                };
                let cancel = CancellationToken::new();
                let ended = runtime.block_on(async {
                    let run = run_marking_in(data, data, limits, &cancel);
                    timeout(BOUND, run).await
                });
                let ended = ended.expect("the run is still pending 3 s behind its 200 ms deadline");
                let result = ended.expect("a timed-out run is a result");
                assert_eq!(result.end, SubprocessEnd::TimedOut);
                assert!(!result.record_retained);
                assert!(!has_a_child(), "the run's child is still at the spawner");
                assert_eq!(executions(data), 0, "the timed-out run executed");
            });
        }

        /// Starts a run whose registrar has its slot and waits for the pool's thread, and calls `end` with neither the run nor its waiter polled behind it. The registrar's job then starts, and the child is reaped ahead of the run's next poll.
        fn ended_unpolled(
            runtime: &Runtime,
            data: &Path,
            limits: SubprocessLimits,
            cancel: &CancellationToken,
            end: impl FnOnce(),
        ) -> io::Result<SubprocessResult> {
            let release = take_the_pool(runtime);
            runtime.block_on(async {
                let mut run = std::pin::pin!(run_marking_in(data, data, limits, cancel));
                until_forked(&mut run).await;
                until_slots_are_taken(1).await;
                // The runtime's one thread is held from here until the registrar's job has ended.
                end();
                drop(release);
                hold_until_free(BLOCKING_SLOTS);
                until(|| !has_a_child(), "the child has passed its barrier").await;
                // The spawner sends its reply just behind the reap.
                a_turn().await;
                run.await
            })
        }

        /// Rejects a registrar that learns of a cancellation or of the run deadline from the run's next poll alone: a job that starts ahead of that poll then lets the harness execute. Rejects a run that reads its refused barrier as a failed registration then, too.
        #[test]
        fn a_run_that_ends_while_it_is_not_polled() {
            in_a_child_of("a_run_that_ends_while_it_is_not_polled", |runtime, data| {
                let cancel = CancellationToken::new();
                let limits = SubprocessLimits {
                    termination_grace: LONG,
                    ..Default::default()
                };
                assert_cancelled(ended_unpolled(runtime, data, limits, &cancel, || {
                    cancel.cancel();
                }));
                assert_eq!(executions(data), 0, "the cancelled run executed");

                let (run_timeout, cancel) = (SHORT * 5, CancellationToken::new());
                let limits = SubprocessLimits {
                    run_timeout,
                    termination_grace: LONG,
                    ..Default::default()
                };
                let ended = ended_unpolled(runtime, data, limits, &cancel, || {
                    std::thread::sleep(run_timeout);
                });
                let result = ended.expect("a timed-out run is a result");
                assert_eq!(result.end, SubprocessEnd::TimedOut);
                assert!(!result.record_retained);
                assert_eq!(executions(data), 0, "the timed-out run executed");
                assert_eq!(records(data), 0, "the timed-out run leaves a record");
            });
        }

        fn assert_a_cancelled_run_leaves_no_child(runtime: &Runtime, data: &Path) {
            let cancel = CancellationToken::new();
            let (ended, took) = runtime.block_on(async {
                let mut run = std::pin::pin!(run_marking(data, Duration::from_secs(2), &cancel));
                until_forked(&mut run).await;
                cancel.cancel();
                let cancelled = std::time::Instant::now();
                (run.await, cancelled.elapsed())
            });
            assert_cancelled(ended);
            assert!(!has_a_child(), "the run's child is still at the spawner");
            assert_eq!(executions(data), 0, "the cancelled run executed");
            assert!(took < Duration::from_secs(1), "{took:?}");
        }

        /// Starts `case` behind a run that holds the spawner and one slot: its registrar waits for a thread of another runtime. The run ends when `case` cancels the token it is given or fails, and at the latest behind `HELD`, which fails the case.
        fn behind_a_held_spawner(
            runtime: &Runtime,
            data: &Path,
            case: impl FnOnce(&CancellationToken),
        ) {
            let held = CancellationToken::new();
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    let other = one_thread_runtime();
                    let _taken = take_the_pool(&other);
                    assert_cancelled(other.block_on(run_marking(data, HELD, &held)));
                });
                let _failed = held.drop_guard_ref();
                runtime.block_on(async {
                    until_a_child_is_forked().await;
                    until_slots_are_taken(1).await;
                });
                case(&held);
            });
        }

        /// Takes the slots that a run which holds the spawner leaves free.
        fn take_the_rest() -> tokio::sync::SemaphorePermit<'static> {
            let rest = blocking_slots().try_acquire_many(BLOCKING_SLOTS as u32 - 1);
            rest.expect("the held run has one slot")
        }

        /// Rejects a cancelled run that settles its verdict at the first of its two waits: its fork comes in the second, and `spawn`'s answer then proves that nothing executed. A run whose fork comes in neither wait proves nothing, and rejects a verdict from the bound alone and a third wait.
        #[test]
        fn a_cancelled_run_whose_fork_comes_late() {
            in_a_child_of("a_cancelled_run_whose_fork_comes_late", |runtime, data| {
                behind_a_held_spawner(runtime, data, |held| {
                    let _rest = take_the_rest();
                    runtime.block_on(async {
                        let cancelled = CancellationToken::new();
                        cancelled.cancel();
                        let lost = run_marking(data, GRACE, &cancelled);
                        let lost = timeout(GRACE * 5 / 2, lost)
                            .await
                            .expect("the verdict took a third grace");
                        let lost = lost.expect("a cancelled run is a result");
                        assert_eq!(lost.end, SubprocessEnd::TeardownUnconfirmed);
                    });
                    assert_the_late_fork_executes_nothing(runtime, data, held, 0, LATE);
                });
            });
        }

        /// Rejects a registrar that started and releases the barrier although its run is cancelled: its pid comes with the late fork, behind the cancellation.
        #[test]
        fn a_cancelled_run_whose_registrar_started() {
            in_a_child_of(
                "a_cancelled_run_whose_registrar_started",
                |runtime, data| {
                    behind_a_held_spawner(runtime, data, |held| {
                        let free = BLOCKING_SLOTS - 2;
                        assert_the_late_fork_executes_nothing(runtime, data, held, free, LATE);
                    });
                },
            );
        }

        /// Rejects a cancelled run whose pid comes within its first wait and which reads the spawn's error as no proof. The rule asks no scan of the group's members here.
        #[test]
        fn a_cancelled_run_whose_pid_comes_in_time() {
            in_a_child_of(
                "a_cancelled_run_whose_pid_comes_in_time",
                |runtime, data| {
                    behind_a_held_spawner(runtime, data, |held| {
                        let free = BLOCKING_SLOTS - 2;
                        assert_the_late_fork_executes_nothing(runtime, data, held, free, SHORT);
                    });
                },
            );
        }

        /// Rejects a cancelled run that looks for its leader's report ahead of its first wait, and a registrar that reports the leader only where its run goes on: this fork comes inside that wait, and its child stands still at a barrier whose pipe the case holds open. The report that came in the wait is the one way to end that child, which holds the spawner's thread until then: a run that leaves it alone gets no reply.
        #[test]
        fn a_child_that_stalls_behind_a_late_pid_is_ended() {
            in_a_child_of(
                "a_child_that_stalls_behind_a_late_pid_is_ended",
                |runtime, data| {
                    let spares = four_descriptors();
                    behind_a_held_spawner(runtime, data, |held| {
                        let (numbers, cancel) = (give_up(spares), CancellationToken::new());
                        let ended = runtime.block_on(async {
                            let mut late = std::pin::pin!(run_marking(data, GRACE, &cancel));
                            let pending = timeout(SHORT * 3, &mut late).await;
                            assert!(pending.is_err(), "the fork was not late");
                            until_slots_are_taken(2).await;
                            pipe_ends(&numbers);
                            // The fourth end is the barrier's write end. The child takes a copy of this second writer along, so its read meets no end of the pipe.
                            let barrier = format!("/proc/self/fd/{}", numbers[3]);
                            let open = fs::OpenOptions::new().write(true).open(barrier);
                            let open = open.expect("the barrier's pipe");
                            cancel.cancel();
                            let mut child = None;
                            let forks = || {
                                held.cancel();
                                // The registrar has given its slot back behind the report.
                                let free =
                                    || blocking_slots().available_permits() == BLOCKING_SLOTS;
                                hold_until_within(PATIENCE, free, "the registrar keeps its slot");
                                std::thread::sleep(SHORT);
                                assert!(has_a_child(), "the child left its barrier");
                                child = Some(the_child());
                            };
                            past_its_first_grace(late.as_mut(), forks).await;
                            until_replied_for(child.expect("the late child")).await;
                            let (ended, _) = on_a_still_clock(late).await;
                            drop(open);
                            ended
                        });
                        assert_cancelled(ended);
                        assert_eq!(records(data), 0, "a record stays that no run reports");
                        assert_eq!(executions(data), 0, "the cancelled run executed");
                    });
                    assert!(!has_a_child(), "the run ended ahead of its child");
                },
            );
        }

        fn the_child() -> Pid {
            let child = child().and_then(|child| child.file_name()?.to_str()?.parse().ok());
            let child = child.and_then(Pid::from_raw);
            child.expect("a child")
        }

        fn signal(child: Pid, signal: Signal) {
            rustix::process::kill_process(child, signal).expect("the case's own child");
        }

        /// The state letter of `/proc/<pid>/stat`.
        fn state_of(child: Pid) -> Option<char> {
            stat_of(child).chars().next()
        }

        /// What `/proc/<pid>/stat` says behind the process's name.
        fn stat_of(child: Pid) -> String {
            let stat = fs::read_to_string(format!("/proc/{}/stat", child.as_raw_nonzero()));
            let stat = stat.unwrap_or_default();
            stat.rsplit_once(") ")
                .map_or_else(String::new, |(_, stat)| stat.to_owned())
        }

        /// Stops `child`, and returns once it stands still.
        fn stop(child: Pid) {
            signal(child, Signal::STOP);
            let stopped = || is_a_child(child, WaitIdOptions::STOPPED) == Some(true);
            hold_until(stopped, "the child runs on");
        }

        /// Rejects a cancelled run whose verdict waits for a slot although its barrier stayed closed: an error reply proves that the child is reaped. Here each slot goes to a job that keeps it as soon as it is free.
        #[test]
        fn a_withheld_barrier_settles_a_cancelled_run_with_no_scan() {
            in_a_child_of(
                "a_withheld_barrier_settles_a_cancelled_run_with_no_scan",
                |runtime, data| {
                    behind_a_held_spawner(runtime, data, |held| {
                        let cancel = CancellationToken::new();
                        let ended = runtime.block_on(async {
                            let mut late = std::pin::pin!(run_marking(data, GRACE, &cancel));
                            let pending = timeout(SHORT * 3, &mut late).await;
                            assert!(pending.is_err(), "the fork was not late");
                            until_slots_are_taken(2).await;
                            let every = blocking_slots().acquire_many(BLOCKING_SLOTS as u32);
                            let mut every = std::pin::pin!(every);
                            let queued = timeout(Duration::ZERO, &mut every).await;
                            assert!(queued.is_err(), "the registrar has no slot");
                            assert_eq!(blocking_slots().available_permits(), 0);
                            cancel.cancel();
                            let pending = timeout(SHORT, &mut late).await;
                            assert!(pending.is_err(), "the run ended ahead of its fork");
                            held.cancel();
                            late.await
                        });
                        assert_cancelled(ended);
                        assert_eq!(records(data), 0, "a record stays that no run reports");
                        assert_eq!(executions(data), 0, "the cancelled run executed");
                    });
                    assert!(!has_a_child(), "the run ended ahead of its child");
                },
            );
        }

        /// Cancels a run whose child `spawn` has reaped with an error, and lets the reply go `behind` the cancellation. No group signal is asked for the child's number, which another group can have by then.
        fn assert_a_reaped_leader_is_not_signalled(
            runtime: &Runtime,
            data: &Path,
            behind: Duration,
            change: impl FnOnce(&mut SubprocessSpec),
        ) {
            let (answered, answer) = std::sync::mpsc::channel();
            let (release, released) = std::sync::mpsc::channel::<()>();
            hook_behind_spawn(move |spawned| {
                let _ = answered.send(spawned.is_err());
                let _ = released.recv();
                spawned
            });
            record_the_signals();
            let (mut spec, cancel) = (marking(data, data), CancellationToken::new());
            change(&mut spec);
            let limits = SubprocessLimits {
                termination_grace: GRACE,
                ..Default::default()
            };
            let (early, ended) = runtime.block_on(async {
                let mut run = std::pin::pin!(run_within(spec, limits, &cancel));
                until_ahead_of(
                    &mut run,
                    until(|| answer.try_recv() == Ok(true), "no spawn fails"),
                )
                .await;
                assert!(!has_a_child(), "`spawn` left its child unreaped");
                cancel.cancel();
                let early = timeout(behind, &mut run).await;
                drop(release);
                match early {
                    Ok(ended) => (true, ended),
                    Err(_) => (false, run.await),
                }
            });
            let asked = recorded_signals();
            assert!(
                asked.is_empty(),
                "a group signal left the run for a leader that `spawn` had reaped: {asked:?}"
            );
            assert_cancelled(ended);
            assert!(!early, "the run ended ahead of its reply");
            assert_eq!(records(data), 0, "a record stays that no run reports");
            assert!(!has_a_child(), "the cancelled run leaves a child");
            assert_eq!(executions(data), 0, "the cancelled run executed");
        }

        /// Rejects a cancelled run that signals the reported number as a group ahead of the spawn's reply: the standard library has reaped the child whose directory is absent, and the number is free.
        #[test]
        fn a_cancellation_that_races_a_missing_directory() {
            in_a_child_of(
                "a_cancellation_that_races_a_missing_directory",
                |runtime, data| {
                    assert_a_reaped_leader_is_not_signalled(runtime, data, SHORT, |spec| {
                        spec.working_dir.push("absent");
                    });
                },
            );
        }

        /// The same for a failed `exec`, whose reply comes behind the run's first grace. Rejects a run that signals the group once its first wait has ended, too.
        #[test]
        fn a_cancellation_that_races_a_failed_exec() {
            in_a_child_of(
                "a_cancellation_that_races_a_failed_exec",
                |runtime, data| {
                    assert_a_reaped_leader_is_not_signalled(runtime, data, LATE, |spec| {
                        spec.executable = data.join("absent");
                    });
                },
            );
        }

        /// Rejects a kill of the leader by its number, which the record of `kill_group` does not see: the case of the failed `exec` runs under `strace`, and its leader is reaped when the run's first grace ends.
        #[test]
        fn a_stalled_leader_is_signalled_through_its_descriptor() {
            let calls = calls_of(
                "a_cancellation_that_races_a_failed_exec",
                &["-e", "trace=kill,pidfd_send_signal"],
            );
            assert_eq!(calls.matches("pidfd_send_signal(").count(), 1, "{calls}");
            assert!(!calls.contains(" kill("), "{calls}");
        }

        /// Rejects a run that leaves a stalled child alone where the system opens no process descriptor: the child would hold the spawner's one thread, and each later run behind it. The control below runs with `pidfd_open` refused. Rejects a kill by a number that nobody asked for, too: the case of the failed `exec` runs so as well, and its leader is reaped.
        #[test]
        fn a_stalled_child_is_ended_where_no_descriptor_opens() {
            let options = [
                "-e",
                "trace=kill,pidfd_open,pidfd_send_signal",
                "-e",
                "inject=pidfd_open:error=ENOSYS",
            ];
            let calls = calls_of("a_child_that_stalls_behind_the_barrier_is_ended", &options);
            assert!(calls.contains("(INJECTED)"), "{calls}");
            assert!(!calls.contains("pidfd_send_signal("), "{calls}");
            let calls = calls_of("a_cancellation_that_races_a_failed_exec", &options);
            assert!(calls.contains("(INJECTED)"), "{calls}");
            assert!(!calls.contains(" kill("), "{calls}");
        }

        /// The calls that the child process of `test` makes, as `strace` with `options` writes them.
        fn calls_of(test: &str, options: &[&str]) -> String {
            let scratch = tempfile::tempdir().expect("a scratch directory");
            let calls = scratch.path().join("calls");
            let mut strace = std::process::Command::new("strace");
            strace
                .args(["-f", "-qq", "-e", "signal=none"])
                .args(options);
            strace.arg("-o").arg(&calls);
            strace.arg(std::env::current_exe().expect("this binary"));
            run_the_child_of(test, &mut strace);
            fs::read_to_string(calls).expect("the calls")
        }

        /// Rejects a reply that is judged without the check by number, where no descriptor was opened, an error of the question that is taken for a reap, and a child's handle that is taken for the proof that its number is held. The last leader is reaped, and the handle's number is another child's, which runs on: neither the run nor a dropped handle signals it.
        #[test]
        fn a_reaped_leader_is_not_signalled_whatever_names_it() {
            in_a_child_of(
                "a_reaped_leader_is_not_signalled_whatever_names_it",
                |runtime, _| {
                    let start = |command: &[&str]| {
                        let mut child = tokio::process::Command::new(command[0]);
                        child.args(&command[1..]).stdout(Stdio::null());
                        child.kill_on_drop(command.len() > 1);
                        let child = child.stderr(Stdio::null()).spawn().expect("a child");
                        let number = group_of(&child).expect("an unreaped child");
                        (child, number, open_leader(number))
                    };
                    let reaped = || {
                        let started = start(&["/bin/true"]);
                        let exits =
                            rustix::process::waitid(WaitId::Pid(started.1), WaitIdOptions::EXITED);
                        exits.expect("the reap");
                        started
                    };
                    record_the_signals();
                    let running = runtime.block_on(async {
                        let (_, number, descriptor) = reaped();
                        assert!(settle_reply(None, Some((number, None)), true, SHORT).await);
                        assert!(settle_reply(None, Some((number, descriptor)), true, SHORT).await);
                        // `waitid` has an error of its own for a descriptor of no process.
                        let (child, number, _) = start(&["/bin/true"]);
                        let other = fs::File::open("/dev/null").expect("a descriptor");
                        let unknown = Some((number, Some(other.into())));
                        assert!(!settle_reply(None, unknown, true, SHORT).await);
                        drop(child);
                        let (child, number, _) = reaped();
                        assert!(
                            !settle_reply(Some(child), Some((number, None)), true, SHORT).await
                        );
                        let (_, number, descriptor) = reaped();
                        let (other, running, _) = start(&["/bin/sleep", "30"]);
                        let leader = Some((number, descriptor));
                        assert!(!settle_reply(Some(other), leader, true, SHORT).await);
                        sleep(SHORT).await;
                        let runs = is_a_child(running, WaitIdOptions::EXITED) == Some(false);
                        assert!(runs, "the dropped handle signals the leader's number");
                        running
                    });
                    assert_eq!(recorded_signals(), []);
                    signal(running, Signal::KILL);
                },
            );
        }

        /// Rejects a registrar that reads its leader's start time in its record's write, where a cancellation can have freed the number: a record would then name another process, and a successor's sweep kills its group.
        #[test]
        fn a_record_holds_the_start_time_of_its_own_leader() {
            in_a_child_of(
                "a_record_holds_the_start_time_of_its_own_leader",
                |runtime, data| {
                    let (gate, cancel) = (AHEAD_OF_THE_RECORD.close(), CancellationToken::new());
                    let ended = runtime.block_on(async {
                        let mut run = std::pin::pin!(run_marking(data, GRACE, &cancel));
                        until_ahead_of(&mut run, gate.until_reached()).await;
                        let leader = the_child();
                        let started = stat_of(leader)
                            .split_whitespace()
                            .nth(19)
                            .map(str::to_owned);
                        let leader =
                            format!("{} {}", leader.as_raw_nonzero(), started.expect("a start"));
                        cancel.cancel();
                        until_ahead_of(&mut run, until(|| !has_a_child(), "the child waits on"))
                            .await;
                        drop(gate);
                        hold_until_free(BLOCKING_SLOTS);
                        let root = group_registry::StateRoot::resolve(Some(data)).expect("a root");
                        let mut published = fs::read_dir(root.path()).expect("the registry");
                        let record = published.next().expect("no record names the reaped leader");
                        let record = fs::read_to_string(record.expect("a record").path());
                        assert_eq!(record.expect("the record").lines().nth(2), Some(&*leader));
                        run.await
                    });
                    assert_cancelled(ended);
                    assert_eq!(records(data), 0, "a record stays that no run reports");
                },
            );
        }

        /// Rejects a run that signals the group of a child that came back without a record once the child is reaped, and one that answers with the failed registration although it was cancelled or passed its deadline. Rejects a run that ends such a child with no scan of its group, and one that answers its cancellation where the teardown is unproven, too: the fourth run is cancelled and has no slot for the scan. No registrar has a slot here, and the spawner's reply is a child of the case's own.
        #[test]
        fn a_child_without_a_record_is_judged_as_a_reply() {
            in_a_child_of(
                "a_child_without_a_record_is_judged_as_a_reply",
                |runtime, data| {
                    for name in ["cancelled", "timed out", "goes on", "unscanned", "reaped"] {
                        let (slots, cancel) = (take_every_slot(), CancellationToken::new());
                        let mut own = tokio::process::Command::new("/bin/sleep");
                        own.arg("30").process_group(0).stdin(Stdio::piped());
                        own.stdout(Stdio::piped()).stderr(Stdio::piped());
                        let own = runtime
                            .block_on(async { own.spawn() })
                            .expect("the case's own child");
                        let number = group_of(&own).expect("an unreaped child");
                        let mut own = Some(own);
                        hook_behind_spawn(move |spawned| match own.take() {
                            Some(own) => {
                                assert!(spawned.is_err(), "the run's child passed its barrier");
                                Ok(own)
                            }
                            None => spawned,
                        });
                        record_the_signals();
                        let ended = runtime.block_on(async {
                            let mut limits = SubprocessLimits {
                                termination_grace: GRACE,
                                ..Default::default()
                            };
                            if name == "timed out" {
                                limits.run_timeout = SHORT * 2;
                            }
                            let run = run_marking_in(data, data, limits, &cancel);
                            let mut run = std::pin::pin!(run);
                            // This poll queues the fork, and the next one comes behind the reply. The case moves the clock past the handshake's deadline. The registrar's waiter holds the child's barrier until it ends, so behind the reply the handshake has ended without a record.
                            assert!(!ends_in_a_poll(run.as_mut()).await, "{name}: no handshake");
                            tokio::time::pause();
                            tokio::time::advance(GRACE).await;
                            tokio::time::resume();
                            until_replied().await;
                            match name {
                                "cancelled" | "unscanned" => cancel.cancel(),
                                "reaped" => {
                                    signal(number, Signal::KILL);
                                    let exits = WaitIdOptions::EXITED;
                                    rustix::process::waitid(WaitId::Pid(number), exits)
                                        .expect("the reap");
                                }
                                _ => {}
                            }
                            if name != "unscanned" {
                                drop(slots);
                            }
                            run.await
                        });
                        let asked = recorded_signals();
                        assert!(asked.iter().all(|asked| asked.2), "{name}: {asked:?}");
                        assert_eq!(asked.is_empty(), name == "reaped", "{name}");
                        match name {
                            "cancelled" => assert_cancelled(ended),
                            "timed out" => assert_timed_out(ended),
                            "goes on" => assert_transient(ended),
                            _ => {
                                let unproven = ended.err().expect("no run started");
                                assert_unproven(&unproven, "crash-ownership registration failed");
                            }
                        }
                        assert!(!has_a_child(), "{name}: the child is left");
                    }
                    assert_eq!(executions(data), 0, "a run executed without its record");
                },
            );
        }

        /// Rejects a run that answers with its spawn's error although it was cancelled, or passed its deadline, while it was not polled: both are ready with the error then.
        #[test]
        fn a_spawn_error_behind_the_runs_end_ends_with_it() {
            in_a_child_of(
                "a_spawn_error_behind_the_runs_end_ends_with_it",
                |runtime, data| {
                    for end in [SubprocessEnd::Cancelled, SubprocessEnd::TimedOut] {
                        let (gate, cancel) = (BEHIND_THE_RECORD.close(), CancellationToken::new());
                        let (mut spec, limits) = (marking(data, data), a_short_run());
                        spec.working_dir.push("absent");
                        let ended = runtime.block_on(async {
                            let mut run = std::pin::pin!(run_within(spec, limits, &cancel));
                            until_ahead_of(&mut run, gate.until_reached()).await;
                            drop(gate);
                            hold_until_free(BLOCKING_SLOTS);
                            hold_until(|| !has_a_child(), "the child has a directory");
                            match end {
                                SubprocessEnd::Cancelled => cancel.cancel(),
                                _ => std::thread::sleep(a_short_run().run_timeout),
                            }
                            a_turn().await;
                            run.await
                        });
                        let result = ended.expect("a run that is over is a result");
                        assert_eq!(result.end, end);
                        assert_eq!(records(data), 0, "a record stays that no run reports");
                    }
                },
            );
        }

        /// The control of `a_cancellation_that_races_a_missing_directory` and of the failed `exec`'s case: a child that stands still behind its released barrier has yet to answer `spawn`, and is ended all the same. Rejects a cancelled run that signals nothing until its reply comes, and one that reaps the leader ahead of the group's signal. The second run has no slot for the scan that a released child needs, and proves nothing when the scan's one grace ends; its leader is unreaped for as long as the scan runs. That run is read on the clock of `on_a_still_clock`, where a correct one ends one grace behind its reply however slow the host is: the bound of one and a half rejects a scan of two graces.
        #[test]
        fn a_child_that_stalls_behind_the_barrier_is_ended() {
            in_a_child_of(
                "a_child_that_stalls_behind_the_barrier_is_ended",
                |runtime, data| {
                    for end in [SubprocessEnd::Cancelled, SubprocessEnd::TeardownUnconfirmed] {
                        let (gate, cancel) = (BEHIND_THE_RECORD.close(), CancellationToken::new());
                        let ended = runtime.block_on(async {
                            let mut run = std::pin::pin!(run_marking(data, GRACE, &cancel));
                            until_ahead_of(&mut run, gate.until_reached()).await;
                            let child = the_child();
                            stop(child);
                            drop(gate);
                            hold_until_free(BLOCKING_SLOTS);
                            let unscanned = end == SubprocessEnd::TeardownUnconfirmed;
                            let _slots = unscanned.then(take_every_slot);
                            record_the_signals();
                            cancel.cancel();
                            past_its_first_grace(run.as_mut(), || {}).await;
                            until_replied_for(child).await;
                            let settled = async {
                                match timeout(GRACE / 2, &mut run).await {
                                    Err(_) => {
                                        let held = is_a_child(child, WaitIdOptions::EXITED);
                                        assert_eq!(
                                            held,
                                            Some(true),
                                            "{end:?}: the scan has no pin"
                                        );
                                        timeout(GRACE, run).await
                                    }
                                    ended => ended,
                                }
                            };
                            let (ended, _) = on_a_still_clock(settled).await;
                            let held = [(child.as_raw_nonzero().get(), Signal::KILL, true)];
                            assert_eq!(recorded_signals(), held);
                            ended
                        });
                        let ended = ended.expect("the run outlasts its graces");
                        let result = ended.expect("a cancelled run is a result");
                        assert_eq!(result.end, end);
                        assert!(!result.record_retained);
                        assert!(!has_a_child(), "the cancelled run leaves its child");
                        let kept = usize::from(end == SubprocessEnd::TeardownUnconfirmed);
                        assert_eq!(records(data), kept, "the record's fate is another");
                    }
                    assert_eq!(executions(data), 0, "a cancelled run executed");
                },
            );
        }

        /// Rejects a registrar that writes its byte through the cell and leaves the barrier's end in it: the run then takes back a barrier that is written to, and asks no scan for a child that can execute. The case fills the barrier's pipe behind a child that it has stopped, so the registrar stands in its write when the run is cancelled. No slot is free for the scan, so the run proves nothing, and ends one grace behind its reply on the clock of `on_a_still_clock`: the bound of one and a half rejects a scan of two graces. A registrar that holds the cell's lock through its write stops the run's thread there, and the case ends at its process's bound.
        #[test]
        fn a_barrier_that_its_registrar_writes_to_is_not_taken_back() {
            use std::io::Write as _;
            in_a_child_of(
                "a_barrier_that_its_registrar_writes_to_is_not_taken_back",
                |runtime, data| {
                    let spares = four_descriptors();
                    let (gate, cancel) = (BEHIND_THE_RECORD.close(), CancellationToken::new());
                    let numbers = give_up(spares);
                    let ended = runtime.block_on(async {
                        let mut run = std::pin::pin!(run_marking(data, GRACE, &cancel));
                        until_ahead_of(&mut run, gate.until_reached()).await;
                        let child = the_child();
                        stop(child);
                        // The fourth end is the barrier's write end, which the registrar holds open.
                        let pipe = pipe_ends(&numbers).remove(3);
                        let barrier = format!("/proc/self/fd/{}", numbers[3]);
                        let mut full = fs::OpenOptions::new();
                        full.write(true).custom_flags(libc::O_NONBLOCK);
                        let mut full = full.open(barrier).expect("the barrier's pipe");
                        while full.write(&[0; 4096]).is_ok() {}
                        while full.write(&[0]).is_ok() {}
                        drop(gate);
                        let shown = fs::read_to_string("/proc/thread-self/syscall");
                        shown.expect("this system shows a thread's system call");
                        let write = libc::SYS_write.to_string();
                        // A thread's line holds its call's number and then its arguments, the first a descriptor here.
                        let in_its_write = || {
                            let threads = fs::read_dir("/proc/self/task").expect("the threads");
                            threads.flatten().any(|thread| {
                                let call = fs::read_to_string(thread.path().join("syscall"));
                                let call = call.unwrap_or_default();
                                let mut call = call.split_whitespace();
                                let to = call.next().filter(|call| *call == write);
                                let to = to.and(call.next()).map(|to| to.trim_start_matches("0x"));
                                let to = to.and_then(|to| RawFd::from_str_radix(to, 16).ok());
                                to.is_some_and(|to| descriptors(&[to]) == [pipe.as_str()])
                            })
                        };
                        until(in_its_write, "the registrar does not come to its write").await;
                        // Each slot goes to a job that keeps it, the registrar's too once it is free.
                        let every = blocking_slots().acquire_many(BLOCKING_SLOTS as u32);
                        let mut every = std::pin::pin!(every);
                        let queued = timeout(Duration::ZERO, &mut every).await;
                        assert!(queued.is_err(), "the registrar has no slot");
                        cancel.cancel();
                        past_its_first_grace(run.as_mut(), || {}).await;
                        until_replied_for(child).await;
                        let (ended, took) = on_a_still_clock(run).await;
                        assert!(
                            took < GRACE * 3 / 2,
                            "the scan outlasts its grace: {took:?}"
                        );
                        ended
                    });
                    let result = ended.expect("a cancelled run is a result");
                    assert_eq!(result.end, SubprocessEnd::TeardownUnconfirmed);
                    assert!(!has_a_child(), "the cancelled run leaves its child");
                    assert_eq!(records(data), 1, "the record of an unproven teardown");
                    assert_eq!(executions(data), 0, "the cancelled run executed");
                },
            );
        }

        /// Waits until the spawner has replied to a run whose `child` that run has killed, and until `child` has exited. Rejects a run that has not killed it: a child that stands still holds the spawner.
        async fn until_replied_for(child: Pid) {
            until_replied().await;
            let exited = || is_a_child(child, WaitIdOptions::EXITED) == Some(true);
            until_within(PATIENCE, exited, "the run's child is not unreaped").await;
        }

        /// Kills a child of the case's own when the case leaves its scope, by a panic too.
        struct Killed(Pid);

        impl Drop for Killed {
            fn drop(&mut self) {
                if is_a_child(self.0, WaitIdOptions::EXITED) == Some(false) {
                    let _ = rustix::process::kill_process(self.0, Signal::KILL);
                }
            }
        }

        /// Cancels a run whose fork comes behind its first grace, and has the spawner answer it with `own`. No slot is free for a scan. The run ends with `expected`: `Cancelled` where `own` exits by itself. Returns how long the run waited behind that answer; `own` is killed by then.
        fn answered_late_with(
            runtime: &Runtime,
            data: &Path,
            own: &mut tokio::process::Command,
            expected: SubprocessEnd,
        ) -> Duration {
            let mut answered = None;
            behind_a_held_spawner(runtime, data, |held| {
                let _rest = take_the_rest();
                let number = answer_the_late_run_with(runtime, own);
                let _killed = Killed(number);
                let cancel = CancellationToken::new();
                let (ended, took) = runtime.block_on(async {
                    let mut next = std::pin::pin!(blocking_slots().acquire());
                    let queued = timeout(Duration::ZERO, &mut next).await;
                    assert!(queued.is_err(), "the held run has no slot");
                    let mut late = std::pin::pin!(run_marking(data, GRACE, &cancel));
                    let pending = timeout(SHORT, &mut late).await;
                    assert!(pending.is_err(), "the fork was not late");
                    cancel.cancel();
                    past_its_first_grace(late.as_mut(), || {}).await;
                    held.cancel();
                    until_replied().await;
                    if expected == SubprocessEnd::Cancelled {
                        let exited = || is_a_child(number, WaitIdOptions::EXITED) == Some(true);
                        until_within(PATIENCE, exited, "the case's own child runs on").await;
                    }
                    on_a_still_clock(late).await
                });
                let result = ended.expect("a cancelled run is a result");
                assert_eq!(result.end, expected);
                answered = Some(took);
            });
            assert_eq!(executions(data), 0, "the cancelled run executed");
            answered.expect("the case ran")
        }

        /// Starts `own`, a child of the case's own, and has the spawner answer the second run with it. The held run's reply comes first.
        fn answer_the_late_run_with(runtime: &Runtime, own: &mut tokio::process::Command) -> Pid {
            own.stdout(Stdio::null()).stderr(Stdio::null());
            let own = runtime.block_on(async { own.spawn() });
            let own = own.expect("the case's own child");
            let number = own.id().expect("an unreaped child") as i32;
            let number = Pid::from_raw(number).expect("a number");
            let mut replies = [None, Some(own)].into_iter();
            hook_behind_spawn(move |spawned| match replies.next().flatten() {
                None => spawned,
                Some(own) => {
                    assert!(spawned.is_err(), "the late run's child passed its barrier");
                    Ok(own)
                }
            });
            number
        }

        /// Rejects a run that ends unconfirmed on a child in its late reply without waiting for it, and one that takes the handle alone for the proof. The second child runs on: it is in the test's own process group, so no signal to a group of its number reaches it, and the run waits for it for one grace. The lower bound rejects a run that looks at the child once, and the upper one a run that waits two graces: it reads the clock of `on_a_still_clock`, where a correct run takes one grace however slow the host is.
        #[test]
        fn a_child_in_a_late_reply_is_waited_for() {
            in_a_child_of("a_child_in_a_late_reply_is_waited_for", |runtime, data| {
                let mut ended = tokio::process::Command::new("/bin/true");
                answered_late_with(runtime, data, &mut ended, SubprocessEnd::Cancelled);

                let mut running = tokio::process::Command::new("/bin/sleep");
                let unproven = SubprocessEnd::TeardownUnconfirmed;
                let took = answered_late_with(runtime, data, running.arg("30"), unproven);
                assert!(GRACE <= took && took < GRACE * 3 / 2, "{took:?}");
            });
        }

        /// Rejects a run that forgets a reply which comes behind both of its waits: the child in it leads a group and runs on.
        #[test]
        fn a_reply_behind_both_graces_is_settled_apart_from_its_run() {
            in_a_child_of(
                "a_reply_behind_both_graces_is_settled_apart_from_its_run",
                |runtime, data| {
                    behind_a_held_spawner(runtime, data, |held| {
                        let _rest = take_the_rest();
                        let mut own = tokio::process::Command::new("/bin/sleep");
                        own.arg("30").process_group(0);
                        let own = answer_the_late_run_with(runtime, &mut own);
                        let cancel = CancellationToken::new();
                        cancel.cancel();
                        runtime.block_on(async {
                            let ended = run_marking(data, SHORT, &cancel).await;
                            let result = ended.expect("a cancelled run is a result");
                            assert_eq!(result.end, SubprocessEnd::TeardownUnconfirmed);
                            held.cancel();
                            let reaped = || is_a_child(own, WaitIdOptions::EXITED).is_none();
                            until(reaped, "the late child runs on").await;
                        });
                    });
                },
            );
        }

        /// Rejects a run that takes each error of a spawn for the proof that its child is reaped: tokio can fail behind the `exec`, and then drops the child unreaped. The leader here has a descendant in its group, and nothing is sent to it inside the first grace. The first run is cancelled, and the next two are not. The third has no slot for the scan, so it keeps the record and says that its teardown is unproven. The fourth has none either and is cancelled while it is not polled, so its handshake reads the error: it answers no cancellation where its teardown is unproven. The last one is cancelled, and its error comes behind both graces.
        #[test]
        fn a_leader_that_a_spawn_error_leaves_behind_is_ended() {
            in_a_child_of(
                "a_leader_that_a_spawn_error_leaves_behind_is_ended",
                |runtime, data| {
                    let mut kept = 0;
                    let rounds = ["cancelled", "goes on", "unscanned", "unpolled", "late"];
                    for (round, name) in rounds.into_iter().enumerate() {
                        let (unpolled, late) = (name == "unpolled", name == "late");
                        let unscanned = name == "unscanned" || unpolled;
                        let (release, released) = channel::<()>();
                        hook_behind_spawn(move |spawned| {
                            std::mem::forget(spawned?);
                            let _ = released.recv();
                            Err(io::ErrorKind::OutOfMemory.into())
                        });
                        let (mut spec, cancel) = (marking(data, data), CancellationToken::new());
                        spec.args[1] = r#"/bin/sleep 30 & echo >> "$0"; wait"#.into();
                        let limits = SubprocessLimits {
                            termination_grace: if late { SHORT } else { GRACE },
                            ..Default::default()
                        };
                        let (leader, ended) = runtime.block_on(async {
                            let mut run = std::pin::pin!(run_within(spec, limits, &cancel));
                            let executes = || executions(data) == round + 1;
                            until_ahead_of(&mut run, until(executes, "no harness executes")).await;
                            let leader = the_child();
                            until_slots_are_free().await;
                            let _slots = unscanned.then(take_every_slot);
                            let asked = std::time::Instant::now();
                            if late || unpolled || name == "cancelled" {
                                cancel.cancel();
                            }
                            if late {
                                let ended = run.await;
                                drop(release);
                                until(|| !has_a_child(), "the late leader is unreaped").await;
                                until_slots_are_free().await;
                                return (leader, ended);
                            }
                            if unpolled {
                                // The run is not polled from its cancellation until its reply is sent and the tasks of its registrar have ended, so its handshake is over when it looks.
                                drop(release);
                                until_replied().await;
                                let metrics = tokio::runtime::Handle::current().metrics();
                                let ended = || metrics.num_alive_tasks() == 0;
                                until_within(PATIENCE, ended, "the registrar goes on").await;
                                return (leader, run.await);
                            }
                            let pending = timeout(GRACE - SHORT, &mut run).await;
                            assert!(pending.is_err(), "{name}: the run ended ahead of its reply");
                            let runs = is_a_child(leader, WaitIdOptions::EXITED) == Some(false);
                            let in_time = asked.elapsed() < GRACE;
                            assert!(
                                runs || !in_time,
                                "{name}: the leader is ended in the first grace"
                            );
                            drop(release);
                            (leader, run.await)
                        });
                        match (name, ended) {
                            ("cancelled", ended) => assert_cancelled(ended),
                            ("late", ended) => {
                                let result = ended.expect("a cancelled run is a result");
                                assert_eq!(result.end, SubprocessEnd::TeardownUnconfirmed);
                            }
                            (_, ended) => {
                                let refused = ended.err().expect("the spawn's error");
                                if unscanned {
                                    assert_unproven(&refused, "spawn failed");
                                } else {
                                    assert_eq!(
                                        refused.kind(),
                                        io::ErrorKind::OutOfMemory,
                                        "{name}"
                                    );
                                    assert_eq!(spawn_error_residue(&refused), (false, false));
                                }
                            }
                        }
                        assert!(!has_a_child(), "{name}: the leader is unreaped");
                        let group = leader.as_raw_nonzero().get();
                        let members = group_registry::group_has_members(group);
                        assert!(!members.expect("a scan"), "{name}: the group has a member");
                        kept += usize::from(unscanned || late);
                        assert_eq!(records(data), kept, "{name}: the record's fate");
                    }
                },
            );
        }

        /// Rejects a run that drops the reply's receiver with the wait of its first grace: its child stood still at the closed barrier, and answers behind that grace.
        #[test]
        fn a_reply_behind_its_first_grace_is_read() {
            in_a_child_of("a_reply_behind_its_first_grace_is_read", |runtime, data| {
                let (_slots, cancel) = (take_every_slot(), CancellationToken::new());
                let ended = runtime.block_on(async {
                    let mut run = std::pin::pin!(run_marking(data, GRACE, &cancel));
                    until_forked(&mut run).await;
                    let child = the_child();
                    // Behind its pid report the child sleeps in the read of its barrier.
                    let waits = || state_of(child) == Some('S');
                    until(waits, "the child does not come to its barrier").await;
                    stop(child);
                    cancel.cancel();
                    let early = timeout(LATE, &mut run).await;
                    signal(child, Signal::CONT);
                    match early {
                        Ok(ended) => ended,
                        Err(_) => run.await,
                    }
                });
                assert_cancelled(ended);
                assert!(!has_a_child(), "the cancelled run leaves its child");
                assert_eq!(executions(data), 0, "the cancelled run executed");
            });
        }

        /// Rejects a run that awaits its registrar behind the reply with no bound: the registrar stalls in its publication, and the reply holds a child that was killed at its barrier. The stalled job has the pool's one thread, so a run that asks a scan although it took the barrier back ends unconfirmed here. The third registrar goes on inside the grace, and the run waits for it. The fourth child is left alone, and ends as soon as the run takes its barrier back.
        #[test]
        fn a_registrar_that_stalls_behind_a_reply_ends_with_its_run() {
            in_a_child_of(
                "a_registrar_that_stalls_behind_a_reply_ends_with_its_run",
                |runtime, data| {
                    let (cancelled, timed_out) =
                        (SubprocessEnd::Cancelled, SubprocessEnd::TimedOut);
                    for (name, end, killed, stalls) in [
                        ("stalled", cancelled, true, true),
                        ("timed out", timed_out, true, true),
                        ("goes on", cancelled, true, false),
                        ("child waits", cancelled, false, true),
                    ] {
                        let gate = BEHIND_THE_RECORD.close();
                        let cancel = CancellationToken::new();
                        let mut limits = SubprocessLimits {
                            termination_grace: GRACE,
                            ..Default::default()
                        };
                        let mut bound = BOUND;
                        if end == timed_out {
                            limits.run_timeout = GRACE * 2;
                            bound += limits.run_timeout;
                        }
                        runtime.block_on(async {
                            let run = run_marking_in(data, data, limits, &cancel);
                            let mut run = std::pin::pin!(run);
                            until_ahead_of(&mut run, gate.until_reached()).await;
                            if killed {
                                signal(the_child(), Signal::KILL);
                            }
                            let pending = timeout(SHORT, &mut run).await;
                            assert!(pending.is_err(), "{name}: the run left its registrar");
                            if end == cancelled {
                                cancel.cancel();
                            }
                            let ends = std::time::Instant::now();
                            if !killed {
                                let ended = until(|| !has_a_child(), "the child waits on");
                                let ended = timeout(SHORT * 3, until_ahead_of(&mut run, ended));
                                ended.await.expect("the child waits at its barrier for a grace");
                            }
                            let gate = if stalls {
                                Some(gate)
                            } else {
                                let pending = timeout(SHORT, &mut run).await;
                                assert!(pending.is_err(), "{name}: the run left its registrar");
                                drop(gate);
                                None
                            };
                            let ended = timeout(bound, run).await.expect(
                                "the run is still pending 3 s behind its cancellation, with its reply read and its registrar in its record's publication",
                            );
                            let took = ends.elapsed();
                            let result = ended.expect("a run that gave up is a result");
                            assert_eq!(result.end, end, "{name}");
                            assert_eq!(result.record_retained, stalls, "{name}: the record's fate");
                            assert!(end == timed_out || took < GRACE * 3 / 2, "{name}: {took:?}");
                            assert!(!has_a_child(), "{name}: the run leaves its child");
                            assert_eq!(records(data), usize::from(stalls), "{name}");
                            drop(gate);
                            until(|| records(data) == 0, "the late record stays").await;
                            until_slots_are_free().await;
                        });
                    }
                    assert_eq!(executions(data), 0, "a run executed behind its end");
                },
            );
        }

        /// Rejects a run that leaves a child whose barrier it took back to end by itself, and one that ends a child that stands still behind a cancellation alone. The registrar stalls in its publication, the case stops the child at its barrier, and the run's deadline passes: the child is ended through its descriptor when the first grace ends, and the run waits one grace more for its registrar. A run that leaves the child alone gets no reply. The case moves the clock to the deadline and past the first grace, and has no bound of its own behind that.
        #[test]
        fn a_child_that_stands_still_at_a_barrier_taken_back_is_ended() {
            in_a_child_of(
                "a_child_that_stands_still_at_a_barrier_taken_back_is_ended",
                |runtime, data| {
                    let (gate, cancel) = (BEHIND_THE_RECORD.close(), CancellationToken::new());
                    let limits = SubprocessLimits {
                        termination_grace: GRACE,
                        ..Default::default()
                    };
                    let ended = runtime.block_on(async {
                        let filter = StdoutFilter::default();
                        let run = run(marking(data, data), &limits, &cancel, filter);
                        let mut run = std::pin::pin!(run);
                        until_ahead_of(&mut run, gate.until_reached()).await;
                        let child = the_child();
                        stop(child);
                        tokio::time::pause();
                        tokio::time::advance(limits.run_timeout).await;
                        tokio::time::resume();
                        past_its_first_grace(run.as_mut(), || {}).await;
                        until_replied_for(child).await;
                        run.await
                    });
                    let result = ended.expect("a run that gave up is a result");
                    assert_eq!(result.end, SubprocessEnd::TimedOut);
                    assert!(result.record_retained, "the record's fate");
                    assert!(!has_a_child(), "the run leaves its child");
                    assert_eq!(executions(data), 0, "the run executed behind its end");
                    drop(gate);
                },
            );
        }

        /// The limits of a run whose deadline comes ahead of the handshake's own.
        fn a_short_run() -> SubprocessLimits {
            SubprocessLimits {
                run_timeout: SHORT * 5,
                termination_grace: LONG,
                ..Default::default()
            }
        }

        fn assert_timed_out(ended: io::Result<SubprocessResult>) {
            let result = ended.expect("a timed-out run is a result");
            assert_eq!(result.end, SubprocessEnd::TimedOut);
            assert!(!result.record_retained);
        }

        /// Rejects a handshake that outlasts its run's deadline, where the run is not polled behind it: a waiter that leaves the child at its barrier until the grace, a registrar that starts there and publishes a record, and one that started ahead of the deadline and reads the pid of a late fork behind it.
        #[test]
        fn a_handshake_ends_at_its_runs_deadline() {
            in_a_child_of("a_handshake_ends_at_its_runs_deadline", |runtime, data| {
                let cancel = CancellationToken::new();
                let slots = take_every_slot();
                let waits = runtime.block_on(async {
                    let run = run_marking_in(data, data, a_short_run(), &cancel);
                    let mut run = std::pin::pin!(run);
                    until_forked(&mut run).await;
                    sleep(a_short_run().run_timeout).await;
                    // The waiter takes the ends back in its next turn, and the child ends on its own.
                    let ended = async {
                        while has_a_child() {
                            a_turn().await;
                        }
                    };
                    let waits = timeout(SHORT * 5, ended).await.is_err();
                    assert_timed_out(run.await);
                    waits
                });
                drop(slots);

                let release = take_the_pool(runtime);
                let published = runtime.block_on(async {
                    let run = run_marking_in(data, data, a_short_run(), &cancel);
                    let mut run = std::pin::pin!(run);
                    until_forked(&mut run).await;
                    until_slots_are_taken(1).await;
                    // The runtime's one thread is held from here until the registrar's job has ended.
                    std::thread::sleep(a_short_run().run_timeout);
                    drop(release);
                    hold_until_free(BLOCKING_SLOTS);
                    let published = records(data);
                    assert_timed_out(run.await);
                    published
                });
                assert_eq!(
                    (waits, published),
                    (false, 0),
                    "behind the run deadline: (a child waits at its barrier, records published)"
                );

                behind_a_held_spawner(runtime, data, |held| {
                    runtime.block_on(async {
                        let late = run_marking_in(data, data, a_short_run(), &cancel);
                        let mut late = std::pin::pin!(late);
                        let pending = timeout(SHORT * 3, &mut late).await;
                        assert!(pending.is_err(), "the fork was not late");
                        until_slots_are_taken(2).await;
                        std::thread::sleep(a_short_run().run_timeout);
                        held.cancel();
                        hold_until_free(BLOCKING_SLOTS);
                        let published = records(data);
                        assert_eq!(published, 0, "a record is published behind the deadline");
                        assert_timed_out(late.await);
                    });
                });
                assert!(!has_a_child(), "a timed-out run leaves its child");
                assert_eq!(executions(data), 0, "a timed-out run executed");
            });
        }

        /// Rejects a run that answers with the error of its retained record where its own end refused the barrier: the registrar goes on behind the run's deadline, and then behind its cancellation, and its record cannot be removed. The third run was polled behind its cancellation and waits for its registrar. The last run has another error, and reports the record with it.
        #[test]
        fn a_refused_barrier_with_a_retained_record_ends_with_its_run() {
            in_a_child_of(
                "a_refused_barrier_with_a_retained_record_ends_with_its_run",
                |runtime, data| {
                    let (timed_out, cancelled) =
                        (SubprocessEnd::TimedOut, SubprocessEnd::Cancelled);
                    for (end, polled) in [
                        (Some(timed_out), false),
                        (Some(cancelled), false),
                        (Some(cancelled), true),
                        (None, false),
                    ] {
                        let (gate, cancel) = (BEHIND_THE_RECORD.close(), CancellationToken::new());
                        let (mut spec, mut limits) = (marking(data, data), a_short_run());
                        if end != Some(timed_out) {
                            limits.run_timeout = LONG;
                        }
                        if end.is_none() {
                            spec.working_dir.push("absent");
                        }
                        let ended = runtime.block_on(async {
                            let mut run = std::pin::pin!(run_within(spec, limits, &cancel));
                            until_ahead_of(&mut run, gate.until_reached()).await;
                            let root = group_registry::StateRoot::resolve(Some(data));
                            let registry = root.expect("a root").path().to_owned();
                            let mut published = fs::read_dir(registry).expect("the registry");
                            let record = published.next().expect("a record").expect("a record");
                            // No unlink removes a directory, whoever asks.
                            fs::remove_file(record.path()).expect("the record leaves");
                            fs::create_dir(record.path()).expect("a directory in its place");
                            // The runtime's one thread is held from here until the registrar's job has ended.
                            if end == Some(timed_out) {
                                std::thread::sleep(a_short_run().run_timeout);
                            } else if end.is_some() {
                                cancel.cancel();
                            }
                            if polled {
                                let pending = timeout(SHORT, &mut run).await;
                                assert!(pending.is_err(), "the run left its registrar");
                            }
                            drop(gate);
                            hold_until_free(BLOCKING_SLOTS);
                            until(|| !has_a_child(), "the child has passed its barrier").await;
                            // The spawner sends its reply just behind the reap.
                            a_turn().await;
                            let ended = run.await;
                            fs::remove_dir(record.path()).expect("the directory stays");
                            ended
                        });
                        let Some(end) = end else {
                            let refused = ended.err().expect("no such directory");
                            assert!(spawn_error_residue(&refused).1, "{refused:?}");
                            continue;
                        };
                        let result = ended.expect(match end {
                            SubprocessEnd::Cancelled => {
                                "a run that was cancelled at its barrier is a result"
                            }
                            _ => "a run that timed out at its barrier is a result",
                        });
                        assert_eq!(result.end, end);
                        assert!(result.record_retained, "the record is not reported");
                    }
                    assert_eq!(executions(data), 0, "a refused run executed");
                },
            );
        }

        /// Whether the spawner's thread has unwound, and dropped the reply's sender with that.
        static UNWOUND: AtomicBool = AtomicBool::new(false);

        /// Stands in a thread's locals and keeps the thread, which has unwound by then, from its end.
        struct NoEnd;

        impl Drop for NoEnd {
            fn drop(&mut self) {
                UNWOUND.store(true, Ordering::Release);
                loop {
                    std::thread::park();
                }
            }
        }

        thread_local! {
            static NO_END: NoEnd = const { NoEnd };
        }

        /// Has the spawner's thread unwind ahead of its reply once `released` ends. The child runs or is unreaped then, and its handle is gone. The thread stands still behind that: the kernel kills a leader when the thread that forked it ends, and would hide a run that leaves the leader alone.
        fn lose_the_reply_behind(released: Receiver<()>) {
            hook_behind_spawn(move |spawned| {
                NO_END.with(|_| {});
                std::mem::forget(spawned.expect("the run starts"));
                let _ = released.recv();
                panic!("the spawner's thread unwinds in this case");
            });
        }

        /// Rejects a run that answers a lost reply with an error that says nothing of its child: nobody holds the handle, and the child here is unreaped. The registrar stalls, and the run does not wait for it.
        #[test]
        fn a_lost_spawn_reply_leaves_the_teardown_unproven() {
            in_a_child_of(
                "a_lost_spawn_reply_leaves_the_teardown_unproven",
                |runtime, data| assert_a_lost_reply_is_unproven(runtime, data, false),
            );
        }

        /// The same for a run that is cancelled while it is not polled, so that its handshake reads the lost reply: rejects a run that answers its cancellation there, where nothing proves the teardown.
        #[test]
        fn a_reply_lost_behind_an_unpolled_cancellation_leaves_the_teardown_unproven() {
            in_a_child_of(
                "a_reply_lost_behind_an_unpolled_cancellation_leaves_the_teardown_unproven",
                |runtime, data| assert_a_lost_reply_is_unproven(runtime, data, true),
            );
        }

        /// Loses the reply of a run whose registrar stalls and whose child the case has killed at its barrier. A run that is `cancelled` is not polled from its cancellation until the reply is lost, which the spawner's thread says behind its unwinding.
        fn assert_a_lost_reply_is_unproven(runtime: &Runtime, data: &Path, cancelled: bool) {
            let (gate, cancel) = (BEHIND_THE_RECORD.close(), CancellationToken::new());
            lose_the_reply_behind(channel().1);
            let lost = runtime.block_on(async {
                let mut run = std::pin::pin!(run_marking(data, LONG, &cancel));
                until_ahead_of(&mut run, gate.until_reached()).await;
                signal(the_child(), Signal::KILL);
                if cancelled {
                    cancel.cancel();
                    let lost = || UNWOUND.load(Ordering::Acquire);
                    until_within(PATIENCE, lost, "the spawner's thread goes on").await;
                }
                timeout(BOUND, run).await
            });
            let lost = lost.expect("the run waits for its registrar behind a lost reply");
            let lost = lost.err().expect("nobody answers the run");
            assert!(has_a_child(), "the case left no child");
            assert_unproven(&lost, "spawn reply was lost");
            assert_eq!(records(data), 1, "no sweep finds the child");
            drop(gate);
        }

        /// The same for a cancelled run: a reply that is lost proves nothing. The harness here runs behind its lost reply, with a descendant in its group. Rejects a run that signals nobody then, and one that kills the leader alone: the descendant runs on.
        #[test]
        fn a_reply_lost_behind_a_cancellation_leaves_the_teardown_unproven() {
            in_a_child_of(
                "a_reply_lost_behind_a_cancellation_leaves_the_teardown_unproven",
                |runtime, data| {
                    let (release, released) = std::sync::mpsc::channel();
                    lose_the_reply_behind(released);
                    let (mut spec, cancel) = (marking(data, data), CancellationToken::new());
                    spec.args[1] = r#"/bin/sleep 30 & echo >> "$0"; wait"#.into();
                    let limits = SubprocessLimits::default();
                    let (group, ended) = runtime.block_on(async {
                        let mut run = std::pin::pin!(run_within(spec, limits, &cancel));
                        until_ahead_of(
                            &mut run,
                            until(|| executions(data) == 1, "no harness executes"),
                        )
                        .await;
                        let group = the_child().as_raw_nonzero().get();
                        cancel.cancel();
                        let pending = timeout(SHORT, &mut run).await;
                        assert!(pending.is_err(), "the run ended ahead of its reply");
                        drop(release);
                        (group, run.await)
                    });
                    let result = ended.expect("a cancelled run is a result");
                    assert_eq!(result.end, SubprocessEnd::TeardownUnconfirmed);
                    let members = group_registry::group_has_other_members(group);
                    assert!(!members.expect("a scan"), "a descendant runs on");
                    assert!(!has_a_child(), "the leader runs on or is unreaped");
                    assert_eq!(records(data), 1, "no sweep finds the group");
                },
            );
        }

        /// The grace of a run that is cancelled ahead of its fork.
        const GRACE: Duration = Duration::from_millis(1600);
        /// Behind the first of that run's two waits.
        const LATE: Duration = GRACE.saturating_add(SHORT);

        /// Cancels a run whose fork waits for the held spawner, and frees the spawner `behind` the cancellation. `free` slots are free from ahead of the cancellation until then: a registrar that started keeps its slot while it waits for the pid, and one that lost its ends gives it back.
        fn assert_the_late_fork_executes_nothing(
            runtime: &Runtime,
            data: &Path,
            held: &CancellationToken,
            free: usize,
            behind: Duration,
        ) {
            let cancel = CancellationToken::new();
            let ended = runtime.block_on(async {
                let mut late = std::pin::pin!(run_marking(data, GRACE, &cancel));
                let pending = timeout(SHORT * 3, &mut late).await;
                assert!(pending.is_err(), "the fork was not late");
                until_slots_are_taken(BLOCKING_SLOTS - free).await;
                cancel.cancel();
                let pending = timeout(behind, &mut late).await;
                assert!(pending.is_err(), "the run ended ahead of its fork");
                let left = blocking_slots().available_permits();
                assert_eq!(left, free, "the registrar had not started");
                held.cancel();
                if free > 0 {
                    // The run is held until the child has ended with its own error, so `spawn` answers with that error.
                    hold_until_free(BLOCKING_SLOTS);
                    hold_until(|| !has_a_child(), "the child has passed its barrier");
                }
                late.await
            });
            assert!(!has_a_child(), "the run ended ahead of its child");
            assert_cancelled(ended);
            let left = records(data);
            assert_eq!(left, 0, "a record stays that the run does not report");
            assert_eq!(executions(data), 0, "the cancelled run executed");
        }

        /// Rejects a waiter that leaves its registrar in the queue for a slot behind the deadline: the next free slot then goes to it.
        #[test]
        fn a_slot_freed_behind_the_deadline() {
            in_a_child_of("a_slot_freed_behind_the_deadline", |runtime, data| {
                behind_a_held_spawner(runtime, data, |held| {
                    let mut rest = take_the_rest();
                    let cancel = CancellationToken::new();
                    runtime.block_on(async {
                        // The deadline is 1 s. A waiter that gives up at twice that is still in the queue here.
                        let mut late = std::pin::pin!(run_marking(data, SHORT * 5, &cancel));
                        let pending = timeout(SHORT * 8, &mut late).await;
                        assert!(pending.is_err(), "the fork was not late");
                        a_turn().await;
                        drop(rest.split(1));
                        let free = blocking_slots().available_permits();
                        assert_eq!(
                            free, 1,
                            "the freed slot goes to a run that has no use for it"
                        );
                        held.cancel();
                        assert_transient(late.await);
                    });
                });
            });
        }

        /// Rejects a run that takes its handshake's abort along when it is dropped: its child then waits for the registrar until the handshake's deadline, and a registrar that starts by then lets it execute.
        #[test]
        fn a_run_dropped_ahead_of_its_registrar() {
            in_a_child_of("a_run_dropped_ahead_of_its_registrar", |runtime, data| {
                let _release = take_the_pool(runtime);
                let cancel = CancellationToken::new();
                runtime.block_on(async {
                    {
                        let mut run = std::pin::pin!(run_marking(data, LONG, &cancel));
                        until_forked(&mut run).await;
                    }
                    until(|| !has_a_child(), "the dropped run's child waits on").await;
                });
                assert_eq!(executions(data), 0, "the dropped run executed");
            });
        }

        /// Rejects a pipe end, either of the two, that closes at the deadline ahead of the run's fork, also where epoll refuses to watch the pid pipe: the child's error then never reaches `spawn`, and the run ends with an unproven teardown.
        #[test]
        fn a_late_fork_behind_the_deadline() {
            in_a_child_of("a_late_fork_behind_the_deadline", |runtime, data| {
                let spares = four_descriptors();
                behind_a_held_spawner(runtime, data, |held| {
                    let _rest = take_the_rest();
                    let (numbers, cancel) = (give_up(spares), CancellationToken::new());
                    runtime.block_on(async {
                        let mut late = std::pin::pin!(run_marking(data, SHORT, &cancel));
                        let behind_the_deadline = async {
                            // The runtime's epoll refuses a second watch of one descriptor.
                            let watched = AsyncFd::with_interest(numbers[0], Interest::READABLE);
                            let _watch = watched.expect("the late run's pid pipe is open");
                            let queued = pipe_ends(&numbers);
                            sleep(SHORT * 2).await;
                            a_turn().await;
                            // The ends are read here, since what an early close does to the run hangs on the numbers that `spawn` opens.
                            let left = descriptors(&numbers);
                            assert_eq!(left, queued, "an end closed ahead of the fork");
                        };
                        tokio::select! {
                            biased;
                            _ = &mut late => panic!("the late run ended ahead of its fork"),
                            () = behind_the_deadline => {}
                        }
                        held.cancel();
                        assert_transient(late.await);
                    });
                });
            });
        }

        /// Rejects a registrar that takes the handshake up behind its deadline, where its waiter has yet to see the deadline pass: the run then executes.
        #[test]
        fn a_registrar_that_starts_behind_the_deadline() {
            in_a_child_of(
                "a_registrar_that_starts_behind_the_deadline",
                |runtime, data| {
                    let release = take_the_pool(runtime);
                    let (deadline, cancel) = (SHORT * 5, CancellationToken::new());
                    let started = std::time::Instant::now();
                    runtime.block_on(async {
                        let mut run = std::pin::pin!(run_marking(data, deadline, &cancel));
                        until_forked(&mut run).await;
                        // The runtime's one thread is held from here, so the waiter runs behind the registrar's job, which has its slot and gives it back when it ends.
                        until_slots_are_taken(1).await;
                        assert!(started.elapsed() < deadline, "the waiter has the ends");
                        std::thread::sleep(deadline);
                        drop(release);
                        hold_until_free(BLOCKING_SLOTS);
                        assert_transient(run.await);
                    });
                    assert!(!has_a_child(), "the run's child is still at the spawner");
                    assert_eq!(executions(data), 0, "the refused run executed");
                },
            );
        }

        /// Rejects a registrar that starts behind the deadline, ahead of its waiter and of its run's fork, and takes the ends only to give them up: they then close ahead of the fork, and the child's error never reaches `spawn`.
        #[test]
        fn a_registrar_that_starts_behind_the_deadline_ahead_of_its_fork() {
            in_a_child_of(
                "a_registrar_that_starts_behind_the_deadline_ahead_of_its_fork",
                |runtime, data| {
                    let spares = four_descriptors();
                    behind_a_held_spawner(runtime, data, |held| {
                        let release = take_the_pool(runtime);
                        let numbers = give_up(spares);
                        let (deadline, cancel) = (SHORT * 5, CancellationToken::new());
                        let started = std::time::Instant::now();
                        runtime.block_on(async {
                            let mut late = std::pin::pin!(run_marking(data, deadline, &cancel));
                            let pending = timeout(SHORT, &mut late).await;
                            assert!(pending.is_err(), "the fork was not late");
                            // The held run has one slot and this run's registrar the next. The runtime's one thread is held from there, so the registrar's job starts and ends ahead of its waiter.
                            until_slots_are_taken(2).await;
                            let queued = pipe_ends(&numbers);
                            assert!(started.elapsed() < deadline, "the waiter has the ends");
                            std::thread::sleep(deadline);
                            drop(release);
                            hold_until_free(BLOCKING_SLOTS - 1);
                            let left = descriptors(&numbers);
                            assert_eq!(left, queued, "an end closed ahead of the fork");
                            // The waiter reads the job's end in this turn, and holds both ends for the fork.
                            a_turn().await;
                            let left = descriptors(&numbers);
                            assert_eq!(left, queued, "the waiter closed an end ahead of the fork");
                            held.cancel();
                            assert_transient(late.await);
                        });
                        assert_eq!(executions(data), 0, "the refused run executed");
                    });
                },
            );
        }

        /// Rejects a registrar that takes the handshake up behind its run's end, where its waiter has yet to see the abort: it then holds a slot and a thread until the spawner reaches the fork. Rejects one that takes the ends only to give them up, too.
        #[test]
        fn a_registrar_that_starts_behind_the_abort_ahead_of_its_fork() {
            in_a_child_of(
                "a_registrar_that_starts_behind_the_abort_ahead_of_its_fork",
                |runtime, data| {
                    let spares = four_descriptors();
                    behind_a_held_spawner(runtime, data, |held| {
                        let release = take_the_pool(runtime);
                        let numbers = give_up(spares);
                        let cancel = CancellationToken::new();
                        runtime.block_on(async {
                            let queued = {
                                let mut late = std::pin::pin!(run_marking(data, LONG, &cancel));
                                let pending = timeout(SHORT, &mut late).await;
                                assert!(pending.is_err(), "the fork was not late");
                                until_slots_are_taken(2).await;
                                pipe_ends(&numbers)
                            };
                            // The runtime's one thread is held from the drop on, so the registrar's job starts ahead of its waiter.
                            drop(release);
                            hold_until_free(BLOCKING_SLOTS - 1);
                            let left = descriptors(&numbers);
                            assert_eq!(left, queued, "an end closed ahead of the fork");
                        });
                        held.cancel();
                    });
                },
            );
        }

        /// Rejects a deadline on the whole registrar: this one started, and publishes its record once the late fork reports its pid.
        #[test]
        fn a_started_registrar_outlasts_the_deadline() {
            in_a_child_of(
                "a_started_registrar_outlasts_the_deadline",
                |runtime, data| {
                    behind_a_held_spawner(runtime, data, |held| {
                        let (deadline, cancel) = (SHORT * 5, CancellationToken::new());
                        assert_exits(runtime.block_on(async {
                            let mut late = std::pin::pin!(run_marking(data, deadline, &cancel));
                            let pending = timeout(deadline * 2, &mut late).await;
                            assert!(pending.is_err(), "the run ended ahead of its fork");
                            held.cancel();
                            late.await
                        }));
                    });
                },
            );
        }

        /// Every blocking slot is taken, so the emptying cannot begin within its grace. Rejects an emptying that is taken as done where its grace ran out. The case stands here for its child process: a wait for every slot beside a case of the shared process that takes them one at a time ends for neither.
        #[test]
        fn an_emptying_that_outlasts_its_grace_is_unproven() {
            in_a_child_of(
                "an_emptying_that_outlasts_its_grace_is_unproven",
                |runtime, data| {
                    let root = group_registry::StateRoot::resolve(Some(data)).expect("a root");
                    let run_dir = root.run_root().expect("a run root").join("a-run");
                    let held = root.enter_work_dir().expect("the way in");
                    assert!(held.is_some());
                    let every = take_every_slot();
                    let limits = SubprocessLimits {
                        termination_grace: Duration::ZERO,
                        ..Default::default()
                    };
                    let ended = runtime.block_on(leave_work_dir(held, run_dir, &limits));
                    drop(every);
                    assert_eq!(ended, Err(cleanup_unproven()));
                },
            );
        }
    }

    /// A FIFO that takes a record's place after the directory was listed has no writer, and a blocking open of it never returns. The pinned read opens without blocking and refuses the FIFO as no regular file.
    #[test]
    fn a_fifo_in_a_records_place_fails_the_pinned_read_without_blocking() {
        let dir = tempfile::tempdir().expect("registry dir");
        let registry = std::fs::File::open(dir.path())
            .expect("its descriptor")
            .into();
        rustix::fs::mkfifoat(&registry, "record", rustix::fs::Mode::from_raw_mode(0o600))
            .expect("fifo");
        let read = super::within(std::time::Duration::from_secs(2), move || {
            super::group_registry::read_pinned_record(&registry, "record".as_ref())
        });
        assert_eq!(
            read.expect_err("a FIFO is no record").to_string(),
            "a registry record is not a regular file owned by this user"
        );
    }

    /// A link that takes a record's place behind the look at its kind is not followed, though it leads to a file of this user.
    #[test]
    fn a_link_in_a_records_place_fails_the_pinned_read() {
        let dir = tempfile::tempdir().expect("registry dir");
        std::fs::write(dir.path().join("target"), b"").expect("a file");
        std::os::unix::fs::symlink("target", dir.path().join("record")).expect("a link");
        let registry = std::fs::File::open(dir.path())
            .expect("its descriptor")
            .into();
        let read = super::group_registry::read_pinned_record(&registry, "record".as_ref());
        let refused = read.expect_err("a link is no record");
        assert_eq!(refused.raw_os_error(), Some(libc::ELOOP));
    }

    /// A blocking-pool job whose step is still running at the bound returns a timeout, so the runtime that waits for the job when it is dropped can stop.
    #[test]
    fn a_step_still_running_at_its_bound_ends_the_blocking_job_that_waits_for_it() {
        use std::time::Duration;

        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime");
        let (release, parked) = std::sync::mpsc::channel::<()>();
        let job = runtime.spawn_blocking(move || {
            super::within(Duration::from_millis(50), move || {
                // The step ends when the test releases it, and after ten seconds at the latest.
                let _ = parked.recv_timeout(Duration::from_secs(10));
                Ok(())
            })
        });
        let answer = runtime.block_on(job).expect("the job returns");
        assert_eq!(
            answer.expect_err("the step is still running").kind(),
            std::io::ErrorKind::TimedOut
        );
        drop(runtime);
        release.send(()).expect("the step is released");

        let answered = super::within(Duration::from_secs(10), || Ok(7)).expect("the step answers");
        assert_eq!(answered, 7);

        // A step starts only while its bound has time left.
        let (ran, step_ran) = std::sync::mpsc::channel::<()>();
        let spent = super::within(Duration::ZERO, move || {
            let _ = ran.send(());
            Ok(())
        });
        assert_eq!(
            spent.expect_err("the bound is spent").kind(),
            std::io::ErrorKind::TimedOut
        );
        assert!(
            step_ran.recv().is_err(),
            "the step is dropped without running"
        );

        // A step that ends without an answer is reported as that, apart from a step still running.
        let ended = super::within(Duration::from_secs(10), || -> std::io::Result<()> {
            panic!("the step ends without an answer")
        });
        assert_eq!(
            ended.expect_err("no answer").kind(),
            std::io::ErrorKind::Other
        );
    }

    #[test]
    fn discarded_lines_keep_their_newlines_and_the_partial_tail() {
        fn drop_x(line: &[u8]) -> bool {
            line.starts_with(b"x")
        }
        let mut stdout = b"keep\nx1\nkept\nx22\nx3\npart".to_vec();
        let end = stdout.len() - b"part".len();
        let compacted = super::discard_lines(&mut stdout, 5, end, drop_x);
        assert_eq!(stdout, b"keep\n\nkept\n\n\npart");
        assert_eq!(compacted, stdout.len() - b"part".len());
        assert_eq!(
            super::discard_lines(&mut stdout, compacted, compacted, drop_x),
            compacted
        );
    }

    #[test]
    fn bedrock_failure_text_classifies_retryable_and_credential_errors() {
        use super::super::backend::ErrorClass::{
            AuthRequired, ContextOverflow, Permanent, Transient,
        };
        use super::classify_failure_text;
        let cases = [
            (
                "An error occurred (ThrottlingException) when calling the Converse operation: Too many requests, please wait before trying again.",
                Transient,
            ),
            (
                "ThrottlingException: Too many tokens, please wait before trying again.",
                Transient,
            ),
            (
                "AI_APICallError: Too many requests, please wait before trying again.",
                Transient,
            ),
            (
                "An error occurred (ServiceUnavailableException) when calling the ConverseStream operation: Bedrock is unable to process your request.",
                Transient,
            ),
            (
                "An error occurred (InternalServerException) when calling the Converse operation: The server encountered an error processing your request.",
                Transient,
            ),
            ("InternalServerException: Internal Server Error", Transient),
            (
                "An error occurred (ModelErrorException) when calling the InvokeModel operation: The system encountered an unexpected error during processing. Try your request again.",
                Transient,
            ),
            (
                "ModelTimeoutException: The request took too long to process. Processing time exceeded the model timeout length.",
                Transient,
            ),
            (
                "An error occurred (ModelNotReadyException) when calling the Converse operation: Model is not ready for inference.",
                Transient,
            ),
            ("AI_APICallError: Bad Gateway", Transient),
            // Within an answer that has begun, as Pi hands them on: OpenAI's, Anthropic's, Bedrock's and Google's.
            (
                "server_error: The server had an error while processing your request.",
                Transient,
            ),
            (
                r#"{"type":"error","error":{"type":"api_error","message":"Unable to complete this request right now."}}"#,
                Transient,
            ),
            (
                "Model stream error: The model could not go on. Try your request again.",
                Transient,
            ),
            ("Internal error encountered.", Transient),
            // OpenCode's words for a fault of its own, of which nobody knows whether it passes.
            ("Unexpected server error", Permanent),
            // An account that is empty stays so, whatever is asked.
            (
                "insufficient_quota: You exceeded your current quota, please check your plan and billing details.",
                Permanent,
            ),
            ("provider returned status 500", Transient),
            ("upstream error (502)", Transient),
            ("HTTP 504: gateway request failed", Transient),
            ("request failed with status code 502", Transient),
            (
                r#"{"statusCode":500,"message":"upstream failed"}"#,
                Transient,
            ),
            // HTTP/2 status lines carry no reason phrase, so the version and code are the only evidence.
            ("HTTP/1.1 500", Transient),
            ("HTTP/2 502", Transient),
            // A 5xx number outside a status context is a count, a line number, or a timestamp field.
            ("description must be at most 500 characters", Permanent),
            (
                "ValidationException: validation error: 500 characters maximum",
                Permanent,
            ),
            (
                "TypeError: model.stream is not a function\n    at run (/app/dist/cli.js:502:17)",
                Permanent,
            ),
            (
                "2026-09-25 06:50:23,504 fatal: unsupported model",
                Permanent,
            ),
            // Access denial is scoped to one model or inference profile, so another model under the same credentials can still succeed.
            (
                "An error occurred (AccessDeniedException) when calling the Converse operation: You don't have access to the model with the specified model ID.",
                Permanent,
            ),
            (
                "AccessDeniedException: User: arn:aws:iam::123456789012:user/ci is not authorized to perform: bedrock:InvokeModel on resource: arn:aws:bedrock:us-east-1::foundation-model/anthropic.claude-v2",
                Permanent,
            ),
            // Pi prints `<exception>: <status>: <body>` when the SDK message omits the body, so the 403 rides along with the exception name.
            (
                r#"AccessDeniedException: 403: {"message":"You don't have access to the model with the specified model ID."}"#,
                Permanent,
            ),
            (
                "An error occurred (UnrecognizedClientException) when calling the Converse operation: The security token included in the request is invalid.",
                AuthRequired,
            ),
            (
                "ExpiredTokenException: The security token included in the request is expired",
                AuthRequired,
            ),
            // Pi's Bedrock client prints the exception code alone, or only the message.
            (
                "ExpiredToken: 400: request signature has expired",
                AuthRequired,
            ),
            (
                "The security token included in the request is invalid.",
                AuthRequired,
            ),
            (
                "An error occurred (ValidationException) when calling the Converse operation: The provided model identifier is invalid.",
                Permanent,
            ),
            (
                "An error occurred (ValidationException) when calling the Converse operation: Input is too long for requested model.",
                ContextOverflow,
            ),
            (
                "ResourceNotFoundException: Could not resolve the foundation model from the provided model identifier.",
                Permanent,
            ),
            ("request req-5001 failed validation", Permanent),
            ("model id x500abc is not supported", Permanent),
            ("unsupported parameter at offset 15002", Permanent),
        ];
        let mismatches: Vec<_> = cases
            .iter()
            .filter_map(|&(text, expected)| {
                let actual = classify_failure_text(text);
                (actual != expected)
                    .then(|| format!("{text:?}: expected {expected:?}, got {actual:?}"))
            })
            .collect();
        assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    }

    #[test]
    fn credential_variables_are_the_union_of_every_supported_row() {
        let mut from_rows: Vec<&str> = EnvSnapshot::SUPPORTED_PROVIDERS
            .iter()
            .flat_map(|provider| provider_row_spec(provider).expect("supported row").order)
            .copied()
            .collect();
        let mut declared = CREDENTIAL_VARIABLES.to_vec();
        from_rows.sort_unstable();
        declared.sort_unstable();
        assert_eq!(declared, from_rows);
        for variable in CREDENTIAL_VARIABLES {
            assert!(credential_variable_mechanism(variable).is_some());
        }
        assert_eq!(credential_variable_mechanism("AWS_PROFILE"), None);
        assert_eq!(
            credential_variable_mechanism("ANTHROPIC_API_KEY"),
            Some(CredentialMechanism::DirectApiKey)
        );
        assert_eq!(
            credential_variable_mechanism("AWS_SESSION_TOKEN"),
            Some(CredentialMechanism::StaticCredentials)
        );
        assert_eq!(
            credential_variable_mechanism("AWS_REGION"),
            Some(CredentialMechanism::StaticCredentials)
        );
    }

    /// A task that exits between `open` and `read` of its `/proc` stat fails with `ESRCH`, not `ENOENT`; both prove the PID is gone.
    #[test]
    fn vanished_pid_errors_are_not_scan_failures() {
        use super::group_registry::pid_vanished;
        assert!(pid_vanished(&std::io::Error::from_raw_os_error(
            libc::ENOENT
        )));
        assert!(pid_vanished(&std::io::Error::from_raw_os_error(
            libc::ESRCH
        )));
        assert!(!pid_vanished(&std::io::Error::from_raw_os_error(
            libc::EACCES
        )));
        assert!(!pid_vanished(&std::io::Error::from_raw_os_error(libc::EIO)));
    }

    /// The vector was produced outside this crate from the documented derivation, so a change to
    /// the domain separator, the canonicalization id, or the row layout fails here.
    #[test]
    fn credential_fingerprint_matches_the_committed_vector() {
        let key = std::array::from_fn(|index| index as u8);
        let snapshot = EnvSnapshot::capture_from(vec![(
            OsString::from("ANTHROPIC_API_KEY"),
            OsString::from("secret"),
        )])
        .expect("vector snapshot");
        assert_eq!(
            snapshot
                .source_claim(&key, "opencode", "anthropic", None)
                .expect("fingerprint"),
            "c399334cab603c9a8c69ad845a33cd824cb71c42e0ca7a8238e94d2226d6f651"
        );
        // A different connection key over the same row must not collide.
        assert_ne!(
            snapshot
                .source_claim(&[0u8; 32], "opencode", "anthropic", None)
                .expect("fingerprint"),
            "c399334cab603c9a8c69ad845a33cd824cb71c42e0ca7a8238e94d2226d6f651"
        );
    }

    /// The documented derivation, written from the contract rather than from
    /// `credential_fingerprint`: `HMAC(derive(key, domain), canonical_row)` where every field
    /// is `len:field` and the value is preceded by its length as its own field.
    fn documented_fingerprint(
        key: &[u8; 32],
        harness: &str,
        canonical: &str,
        name: &str,
        value: &[u8],
    ) -> String {
        let field = |text: &[u8]| [format!("{}:", text.len()).as_bytes(), text].concat();
        let message = [
            field(SOURCE_CLAIM_CANONICALIZATION.as_bytes()),
            field(harness.as_bytes()),
            field(canonical.as_bytes()),
            field(b"env"),
            field(name.as_bytes()),
            field(value.len().to_string().as_bytes()),
            field(value),
        ]
        .concat();
        let mut derive = Hmac::<Sha256>::new_from_slice(key).expect("key");
        derive.update(SOURCE_CLAIM_DOMAIN.as_bytes());
        let derived = derive.finalize().into_bytes();
        let mut mac = Hmac::<Sha256>::new_from_slice(&derived).expect("derived key");
        mac.update(&message);
        mac.finalize()
            .into_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    /// Rows that hold the same bytes but split them differently across adjacent fields
    /// must encode differently under the documented encoder. This guards the oracle itself:
    /// the pure encoder is used because `credential_fingerprint` refuses empty and
    /// unsupported fields before canonicalization, so production never sees these rows.
    #[test]
    fn the_documented_encoder_separates_adjacent_fields() {
        let key = [0x42u8; 32];
        type Row<'a> = (&'a str, &'a str, &'a str, &'a [u8]);
        let pairs: [[Row<'_>; 2]; 5] = [
            // One byte moves from the end of harness to the start of the canonical name.
            [
                ("opencodea", "nthropic", "ANTHROPIC_API_KEY", b"secret"),
                ("opencode", "anthropic", "ANTHROPIC_API_KEY", b"secret"),
            ],
            // From the end of the canonical name to the start of the variable name.
            [
                ("opencode", "anthropicA", "NTHROPIC_API_KEY", b"secret"),
                ("opencode", "anthropic", "ANTHROPIC_API_KEY", b"secret"),
            ],
            // From the end of the variable name to the start of the value.
            [
                ("opencode", "anthropic", "ANTHROPIC_API_KE", b"Ysecret"),
                ("opencode", "anthropic", "ANTHROPIC_API_KEY", b"secret"),
            ],
            // An empty name with the bytes pushed into the value.
            [
                ("opencode", "anthropic", "", b"ANTHROPIC_API_KEYsecret"),
                ("opencode", "anthropic", "ANTHROPIC_API_KEY", b"secret"),
            ],
            // An empty harness with the bytes pushed into the canonical name.
            [
                ("", "opencodeanthropic", "ANTHROPIC_API_KEY", b"secret"),
                ("opencode", "anthropic", "ANTHROPIC_API_KEY", b"secret"),
            ],
        ];
        for [left, right] in pairs {
            let encode = |(harness, canonical, name, value): Row<'_>| {
                documented_fingerprint(&key, harness, canonical, name, value)
            };
            assert_ne!(
                encode(left),
                encode(right),
                "{left:?} and {right:?} carry the same bytes and must still encode apart"
            );
        }
    }

    /// Every generated row agrees with the documented derivation, and rows that differ in
    /// any input yield distinct fingerprints.
    #[test]
    fn credential_fingerprint_matches_the_documented_derivation_across_rows() {
        let keys: [[u8; 32]; 3] = [
            [0u8; 32],
            std::array::from_fn(|index| index as u8),
            [0xff; 32],
        ];
        // Each (harness, provider) names the variable the row reads and the canonical name
        // that enters the transcript; the two Pi aliases canonicalize onto shared names.
        let providers: [(&str, &str, &str, &str); 8] = [
            ("opencode", "anthropic", "ANTHROPIC_API_KEY", "anthropic"),
            ("opencode", "google", "GEMINI_API_KEY", "google"),
            ("opencode", "openai", "OPENAI_API_KEY", "openai"),
            ("pi", "anthropic", "ANTHROPIC_API_KEY", "anthropic"),
            ("pi", "google", "GEMINI_API_KEY", "google"),
            ("pi", "google-antigravity", "GEMINI_API_KEY", "google"),
            ("pi", "openai", "OPENAI_API_KEY", "openai"),
            ("pi", "openai-codex", "OPENAI_API_KEY", "openai"),
        ];
        // Values that would collide under naive concatenation: a colon that mimics the
        // field separator, a digit run that mimics a length prefix, one byte, and the
        // longest admitted value. The multibyte value has a byte length (8) that differs
        // from its character count (6), so a length prefix counted in characters diverges
        // from the oracle.
        let longest = "v".repeat(CREDENTIAL_VALUE_CAP_BYTES);
        let multibyte = "s\u{e9}cr\u{e9}t";
        assert_eq!(multibyte.len(), 8);
        assert_eq!(multibyte.chars().count(), 6);
        // Two values that are not UTF-8 and differ in one byte; a lossy conversion maps
        // both to the same replacement character.
        let raw_80 = OsString::from_vec(vec![0x80]);
        let raw_81 = OsString::from_vec(vec![0x81]);
        assert!(raw_80.to_str().is_none());
        assert_eq!(raw_80.to_string_lossy(), raw_81.to_string_lossy());
        let values: [&OsStr; 9] = [
            OsStr::new("secret"),
            OsStr::new("s"),
            OsStr::new("1:a"),
            OsStr::new("3:abc"),
            OsStr::new("sec:ret"),
            OsStr::new(multibyte),
            OsStr::new(&longest),
            &raw_80,
            &raw_81,
        ];

        // Fingerprint to the row that produced it. A second row landing on an existing
        // fingerprint must be the same row under an alias, never a different row.
        let mut seen = std::collections::BTreeMap::new();
        for key in &keys {
            for (harness, provider, variable, canonical) in providers {
                for value in values {
                    let snapshot = EnvSnapshot::capture_from(vec![(
                        OsString::from(variable),
                        value.to_os_string(),
                    )])
                    .expect("snapshot");
                    let actual = snapshot
                        .source_claim(key, harness, provider, None)
                        .expect("fingerprint");
                    assert_eq!(
                        actual,
                        documented_fingerprint(key, harness, canonical, variable, value.as_bytes()),
                        "{harness}/{provider} value {value:?} disagrees with the documented derivation"
                    );
                    // The alias and its canonical provider name enter the same transcript,
                    // so they share a fingerprint by contract; every other input distinguishes.
                    let identity = (key, harness, canonical, variable, value);
                    let owner = seen.entry(actual).or_insert(identity);
                    assert_eq!(
                        *owner, identity,
                        "{harness}/{provider} value {value:?} collides with a different row"
                    );
                }
            }
        }
        // Aliases collapse onto their canonical (harness, canonical, variable) row, so the
        // campaign yields exactly keys x canonical rows x values distinct fingerprints; the
        // two raw byte values count separately, which a lossy conversion would not allow.
        let canonical_rows: std::collections::BTreeSet<_> = providers
            .iter()
            .map(|(harness, _, variable, canonical)| (harness, canonical, variable))
            .collect();
        assert!(canonical_rows.len() < providers.len());
        assert_eq!(seen.len(), keys.len() * canonical_rows.len() * values.len());
    }

    /// The Bedrock row is the explicit key pair plus region in fixed order; the session token
    /// joins only when present, and the profile-based chain never enters a row.
    #[test]
    fn amazon_bedrock_row_orders_static_and_session_credentials() {
        let names = |row: Vec<(OsString, OsString)>| -> Vec<String> {
            row.into_iter()
                .map(|(name, _)| name.into_string().expect("utf-8 name"))
                .collect()
        };
        let static_row = EnvSnapshot::capture_from(vec![
            (OsString::from("AWS_REGION"), OsString::from("us-west-2")),
            (OsString::from("AWS_SECRET_ACCESS_KEY"), OsString::from("s")),
            (OsString::from("AWS_ACCESS_KEY_ID"), OsString::from("k")),
            (OsString::from("AWS_PROFILE"), OsString::from("ignored")),
        ])
        .expect("snapshot");
        for harness in ["opencode", "pi"] {
            assert_eq!(
                names(
                    static_row
                        .provider_row(harness, "amazon-bedrock")
                        .expect("row")
                ),
                ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_REGION"]
            );
        }
        let session_row = EnvSnapshot::capture_from(vec![
            (OsString::from("AWS_ACCESS_KEY_ID"), OsString::from("k")),
            (OsString::from("AWS_SECRET_ACCESS_KEY"), OsString::from("s")),
            (OsString::from("AWS_SESSION_TOKEN"), OsString::from("t")),
            (OsString::from("AWS_REGION"), OsString::from("us-west-2")),
        ])
        .expect("snapshot");
        assert_eq!(
            names(
                session_row
                    .provider_row("opencode", "amazon-bedrock")
                    .expect("row")
            ),
            [
                "AWS_ACCESS_KEY_ID",
                "AWS_SECRET_ACCESS_KEY",
                "AWS_SESSION_TOKEN",
                "AWS_REGION"
            ]
        );
        // Vectors pinned byte-for-byte in `credential-fingerprint.test.ts`, so either side
        // changing its row layout fails here or there.
        let key = std::array::from_fn(|index| index as u8);
        assert_eq!(
            static_row
                .source_claim(&key, "opencode", "amazon-bedrock", None)
                .expect("static fingerprint"),
            "c8cf2fd5ca2dc64a6d27d744e39988a57a0b9f013bb166e238bb58578883c1af"
        );
        assert_eq!(
            session_row
                .source_claim(&key, "opencode", "amazon-bedrock", None)
                .expect("session fingerprint"),
            "70891b239b24f6e72c03bcde697dcae8be28ca83920db0309425931e949c2717"
        );
        let no_region = EnvSnapshot::capture_from(vec![
            (OsString::from("AWS_ACCESS_KEY_ID"), OsString::from("k")),
            (OsString::from("AWS_SECRET_ACCESS_KEY"), OsString::from("s")),
        ])
        .expect("snapshot");
        assert_eq!(
            no_region.provider_row("opencode", "amazon-bedrock"),
            Err(CredentialRowError::CredentialMissing)
        );
        let empty_token = EnvSnapshot::capture_from(vec![
            (OsString::from("AWS_ACCESS_KEY_ID"), OsString::from("k")),
            (OsString::from("AWS_SECRET_ACCESS_KEY"), OsString::from("s")),
            (OsString::from("AWS_SESSION_TOKEN"), OsString::new()),
            (OsString::from("AWS_REGION"), OsString::from("us-west-2")),
        ])
        .expect("snapshot");
        assert_eq!(
            names(
                empty_token
                    .provider_row("pi", "amazon-bedrock")
                    .expect("row")
            ),
            ["AWS_ACCESS_KEY_ID", "AWS_SECRET_ACCESS_KEY", "AWS_REGION"],
            "an empty optional variable is absent, not missing"
        );
        assert!(static_row.any_credential_available("opencode"));
    }

    /// Empty and oversize values are refused before any fingerprint is derived.
    #[test]
    fn credential_fingerprint_refuses_empty_and_oversize_values_before_hashing() {
        let key = [0x42u8; 32];
        let empty = EnvSnapshot::capture_from(vec![(
            OsString::from("ANTHROPIC_API_KEY"),
            OsString::from(""),
        )])
        .expect("snapshot");
        assert!(matches!(
            empty.source_claim(&key, "opencode", "anthropic", None),
            Err(CredentialRowError::CredentialMissing)
        ));
        let oversize = EnvSnapshot::capture_from(vec![(
            OsString::from("ANTHROPIC_API_KEY"),
            OsString::from("v".repeat(CREDENTIAL_VALUE_CAP_BYTES + 1)),
        )])
        .expect("snapshot");
        assert!(matches!(
            oversize.source_claim(&key, "opencode", "anthropic", None),
            Err(CredentialRowError::CredentialValueTooLarge)
        ));
    }

    #[test]
    fn setup_and_supervision_failures_are_not_provider_reported() {
        use std::io;

        use crate::model_execution::backend::{
            BackendTerminal, Harness, dispatch_closed, harness_mismatch, is_provider_answer,
            is_provider_reported_failure,
        };

        let limits = super::SubprocessLimits::default();
        let terminals = [
            super::credential_failure(Harness::OpenCode, CredentialRowError::CredentialMissing),
            super::harness_unavailable_failure(Harness::Pi, "closure_incomplete"),
            super::spawn_failure(Harness::OpenCode, &io::Error::from(io::ErrorKind::NotFound)),
            super::spawn_failure(
                Harness::Pi,
                &io::Error::from(io::ErrorKind::PermissionDenied),
            ),
            super::abnormal_end_terminal(
                Harness::OpenCode,
                super::SubprocessEnd::Signaled,
                b"",
                &limits,
            )
            .expect("a signal is a failure"),
            super::abnormal_end_terminal(
                Harness::Pi,
                super::SubprocessEnd::Exited(1),
                b"output blocked by the content filter",
                &limits,
            )
            .expect("a nonzero exit is a failure"),
            super::parse_failure(Harness::OpenCode, "line 3"),
            dispatch_closed(Harness::Pi),
            harness_mismatch(Harness::OpenCode, Harness::Pi),
        ];
        for terminal in terminals {
            let (BackendTerminal::Failed(error) | BackendTerminal::FailedUnresolved(error)) =
                terminal
            else {
                panic!("expected a failed terminal");
            };
            assert!(
                !is_provider_reported_failure(&error.message),
                "{}",
                error.message
            );
            assert!(!is_provider_answer(&error.message), "{}", error.message);
        }
    }

    /// Both groups are transient, so a second run is worth a try; only the first tells of a provider without an answer.
    #[test]
    fn a_run_that_the_host_lost_does_not_speak_of_the_provider() {
        use std::io;

        use super::SubprocessEnd::*;
        use crate::model_execution::backend::{
            BackendTerminal, ErrorClass, FinishReason, Harness, is_provider_unavailable,
        };

        let limits = super::SubprocessLimits::default();
        let end = |end, stderr: &[u8]| {
            super::abnormal_end_terminal(Harness::Pi, end, stderr, &limits).expect("a failure")
        };
        let answered = || BackendTerminal::Completed {
            finish_reason: FinishReason::Completed,
        };
        for (terminal, provider) in [
            (end(TimedOut, b""), true),
            (end(Exited(1), b"503 overloaded"), true),
            (end(Cancelled, b""), false),
            (end(CaptureFailed, b""), false),
            (end(ExitUnknown, b""), false),
            (end(TeardownUnconfirmed, b""), false),
            (super::budget_exhausted_failure(Harness::OpenCode), false),
            (
                super::spawn_failure(Harness::Pi, &io::Error::from(io::ErrorKind::WouldBlock)),
                false,
            ),
            (
                super::merge_cleanup(
                    answered(),
                    Err(super::CleanupFailure {
                        kind: io::ErrorKind::PermissionDenied,
                    }),
                ),
                false,
            ),
            (
                super::merge_record_retained(Harness::Pi, answered(), true),
                false,
            ),
            (
                super::merge_record_retained(Harness::Pi, end(TimedOut, b""), true),
                true,
            ),
        ] {
            let (BackendTerminal::Failed(error) | BackendTerminal::FailedUnresolved(error)) =
                terminal
            else {
                panic!("expected a failed terminal");
            };
            assert_eq!(error.class, ErrorClass::Transient, "{}", error.message);
            assert_eq!(
                is_provider_unavailable(&error.message),
                provider,
                "{}",
                error.message
            );
        }
    }

    /// A cleanup failure or a retained crash record decorates the provider's message; the decoration says nothing about what the provider reported.
    #[test]
    fn a_decorated_provider_failure_stays_provider_reported() {
        use std::io;

        use crate::model_execution::backend::{
            BEFORE_EXIT_1, BackendError, BackendTerminal, ErrorClass, Harness,
            OPENCODE_PROVIDER_ERROR_MESSAGE, is_provider_answer, is_provider_reported_failure,
        };

        let provider = |message: &str| {
            BackendTerminal::Failed(BackendError {
                class: ErrorClass::Permanent,
                message: message.to_owned(),
                retry_after_secs: None,
                provider_code: None,
            })
        };
        let cleanup = Err(super::CleanupFailure {
            kind: io::ErrorKind::PermissionDenied,
        });
        let refusal = format!("{OPENCODE_PROVIDER_ERROR_MESSAGE} (status 400)");
        let decorated = [
            super::merge_cleanup(provider(&refusal), cleanup),
            super::merge_record_retained(Harness::OpenCode, provider(&refusal), true),
        ];
        for terminal in decorated {
            let BackendTerminal::Failed(error) = terminal else {
                panic!("expected a failed terminal");
            };
            assert_ne!(error.message, refusal);
            assert!(
                is_provider_reported_failure(&error.message),
                "{}",
                error.message
            );
            assert!(is_provider_answer(&error.message), "{}", error.message);
        }
        let mut before_exit = provider(&format!("{refusal}{BEFORE_EXIT_1}"));
        for _ in 0..2 {
            let BackendTerminal::Failed(error) = &before_exit else {
                panic!("expected a failed terminal");
            };
            assert!(is_provider_answer(&error.message), "{}", error.message);
            before_exit = super::merge_record_retained(Harness::OpenCode, before_exit, true);
        }
        assert!(!is_provider_answer(&format!("{refusal} at the host")));
        assert!(!is_provider_reported_failure(&format!(
            "{refusal} while the host was preparing the harness"
        )));
    }

    /// A provider status that names the request's content counts against the chunk; one that names the configuration, such as an unknown model, recurs for any chunk until the configuration changes, and a terminal without a status cannot tell the two apart.
    #[test]
    fn only_content_rejection_statuses_are_provider_reported() {
        use crate::model_execution::backend::{
            OPENCODE_PROVIDER_ERROR_MESSAGE, PI_PROVIDER_ERROR_MESSAGE,
            is_provider_reported_failure,
        };

        for status in [400, 413, 422] {
            let message = format!("{OPENCODE_PROVIDER_ERROR_MESSAGE} (status {status})");
            assert!(is_provider_reported_failure(&message), "{message}");
            assert!(
                is_provider_reported_failure(&format!("{message}; additionally cleanup failed")),
                "{message}"
            );
        }
        for status in [402, 404, 405, 410, 415] {
            let message = format!("{OPENCODE_PROVIDER_ERROR_MESSAGE} (status {status})");
            assert!(!is_provider_reported_failure(&message), "{message}");
        }
        assert!(!is_provider_reported_failure(
            OPENCODE_PROVIDER_ERROR_MESSAGE
        ));
        assert!(!is_provider_reported_failure(PI_PROVIDER_ERROR_MESSAGE));
    }
}
