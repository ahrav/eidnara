//! Host runtime for the wire contract in `docs/host-wire-protocol.md`.

// `deny(unsafe_code)` permits ModelExecution's scoped `allow` for its `pre_exec` hook.
// `PR_SET_PDEATHSIG` terminates harness children when the host dies. The print lints take no `allow` outside tests: a report goes through `reportln!`.
#![deny(unsafe_code, clippy::print_stderr, clippy::print_stdout)]

pub mod auth;
pub mod client;
pub mod composite;
pub mod config;
pub mod connection_file;
pub mod generation;
pub mod handler;
pub mod harness_closure;
pub mod lifecycle;
mod lifecycle_deadline;
pub mod local_embeddings;
pub mod model_execution;
mod open_files;
#[doc(hidden)]
pub mod ring_transport;

mod connection;
mod control;
mod data_root;
mod dispatch;
mod file_mode;
#[doc(hidden)]
pub mod frame_channel;
#[cfg_attr(feature = "test-support", path = "inbound_copy_gate.rs")]
#[cfg_attr(not(feature = "test-support"), path = "inbound_copy_gate_off.rs")]
#[doc(hidden)]
pub mod inbound_copy_gate;
mod instance;
mod panic_boundary;
mod places;
mod projects;
mod routing;
mod runtime;
#[doc(hidden)]
pub mod setup_socket;
mod store_fs;
// Ring setup and tests name raw envelope types, while the managed client API
// exposes only responses, stream items, and call errors.
#[doc(hidden)]
pub mod wire;
mod wire_digest;

pub use auth::{
    AuthError, AuthStage, Authenticated, CLIENT_AUTH_DOMAIN, ClientAuth, ClientAuthenticated,
    ClientHello, DEFAULT_CLIENT_ROLE, MAX_AUTH_MESSAGE_LEN, NONCE_LEN, PROOF_LEN,
    SERVER_PROOF_DOMAIN, ServerProof, authenticate_client, authenticate_server, compute_proof,
};
pub use client::{
    CLIENT_CANCEL_QUEUE_FRAMES, CLIENT_CLEANUP_QUEUE_FRAMES, CLIENT_CONTROL_QUEUE_FRAMES,
    CLIENT_DATA_QUEUE_FRAMES, CLIENT_DATA_QUEUED_BYTES, CLIENT_FRAME_TIMEOUT,
    CLIENT_HANDSHAKE_TIMEOUT, CLIENT_MAX_LIVE_STREAMS, CLIENT_MAX_PENDING_REQUESTS,
    CLIENT_QUEUED_BYTES, CLIENT_REQUEST_TIMEOUT, CLIENT_RETAINED_RESPONSE_BYTES,
    CLIENT_ROUTE_OPEN_TIMEOUT, CLIENT_SHUTDOWN_TIMEOUT, CLIENT_STREAM_QUEUE_ITEMS, CallError,
    Client, ClientError, ClientRoute, HostStatusSnapshot, RequestOptions, Response, ResponseStream,
    SendOutcome, StreamItem,
};
pub use composite::{
    CompositeComponent, PrimaryComponent, SecondaryComponent, ShutdownError, StaticComposite,
};
pub use config::{ConfigError, HostConfig, HostInit, HostLimits, HostTiming, LivenessPolicy};
#[cfg(feature = "test-support")]
pub use connection::{hold_host_status_for_test, refuse_host_status_for_test};
pub use connection_file::{
    ConnectionFileError, ConnectionInfo, DAEMON_ID_LEN, KEY_LEN, MAX_CONNECTION_FILE_LEN,
    MIN_KEY_LEN, read_for_client as read_connection_file,
};
#[cfg(feature = "test-support")]
pub use control::host_status_response_json;
pub use control::{CODE_CONNECTIONS_FULL, MAX_FAILED_MODELS, MAX_UNSUPPORTED_SESSIONS};
pub use frame_channel::DirectWrite;
pub use handler::{
    AddressDifference, AddressDifferences, BindOutcome, BlockingWorkFailed, CancelSignal,
    CredentialDifference, CredentialDifferences, HealthReport, HealthStatus, HostHandler,
    InitError, ManifestSnapshot, OutputBuffer, RequestCtx, RequestOutcome, ResourceDeclaration,
    RouteClass, RouteDifferences, RouteHandle, RouteIdentity, RouteTarget, RunnerQuestion,
    StreamClosed, TargetKind,
};
pub use instance::{
    CONNECTION_FILE_NAME, InstanceError, MANAGED_DIR_NAME, RUNTIME_DIR_NAME, data_dir_path,
    managed_dir_path, open_or_create_owner_only_dir, runtime_dir_path, secure_runtime_dir,
};
pub use lifecycle::{
    COORDINATION_DIR_NAME, LIFECYCLE_RECORD_NAME, LIFETIME_LOCK_NAME, LifecyclePhase,
    LifecycleProbe, LifecycleRecord, LifecycleState, LifecycleTransactionLock, NamespaceAnchor,
    PAYLOAD_MANIFEST_DIGEST_LEN, PUBLICATION_INSECURE, ProbeFreshness, PublicationSummary,
    RECORD_INSECURE, TRANSACTION_LOCK_NAME, check_data_root, coordination_dir_path,
    is_canonical_payload_digest, lifecycle_dir_path, probe_lifecycle,
};
pub use open_files::OpenFiles;
pub use places::ConnectionPlace;
pub use projects::{ProjectList, StoredProject};
pub use runtime::{HostError, run, run_with_publish_hook};

/// Writes one diagnostic line to the host's standard error through its bounded queue. A handler
/// task that must end whether or not standard error makes progress reports through it: the call
/// waits for no write, and at most for a start of the writer, its own or another caller's. [`reportln`] names
/// where a line is dropped or cut.
pub use dispatch::stderr_line;

pub use dispatch::start_stderr_writer;

/// Installs the hook that redacts a handler's panics, as [`run`] does, for a process that wants it ahead of its first
/// thread. The hook that stands is kept for all other panics. A second call does nothing.
pub fn redact_handler_panics() {
    panic_boundary::install();
}

/// Runs `callback` with panic diagnostics redacted on the current thread, as every handler
/// callback runs. A worker thread a handler spawns enters it, so the worker's panics stay
/// redacted too.
pub fn redact_panics<T>(callback: impl FnOnce() -> T) -> T {
    panic_boundary::redact_sync(callback)
}

/// A handle to what `cell` keeps, or to what `start` started now. A refused start leaves the cell empty, so the next
/// call starts again: a thread that the system does not give in one moment is asked for again behind it. The cell's
/// lock is held through `start` and the clone. So callers that come at once share a start that succeeds, each caller
/// behind a refused one makes its own, and neither may use this cell or wait for a thread that does.
pub fn keep_started<T: Clone>(
    cell: &std::sync::Mutex<Option<T>>,
    start: impl FnOnce() -> std::io::Result<T>,
) -> std::io::Result<T> {
    let mut cell = cell
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(started) = &*cell {
        return Ok(started.clone());
    }
    let started = start()?;
    Ok(cell.insert(started).clone())
}

/// The version-2 body cap. Published so a consumer preparing an output can
/// gate on the same value frame admission enforces, rather than restating it.
pub use wire::MAX_FRAME_BODY_LEN;
/// `EIDNARA_LAUNCH_NONCE_ENV` and `EIDNARA_MODULE_ID_ENV` let module-side code use the names injected at spawn.
pub use wire::{EIDNARA_LAUNCH_NONCE_ENV, EIDNARA_MODULE_ID_ENV};
pub use wire_digest::{is_own_wire, wire_digest};

pub use tokio_util::sync::CancellationToken;

/// The most bytes of one report's text ahead of its mark, taken ahead of the escapes of [`dated_line`], which can make
/// six bytes of one. The writer's queue bounds the count of its lines alone, and a report can quote a request, whose text
/// would else stay in memory behind a log that stalls.
const MAX_REPORT_BYTES: usize = 64 * 1024;

/// `line`, or its head and a mark where it is longer than [`MAX_REPORT_BYTES`].
pub(crate) fn cut_report(mut line: String) -> String {
    if line.len() > MAX_REPORT_BYTES {
        line.truncate(line.floor_char_boundary(MAX_REPORT_BYTES));
        line.push_str(" [cut at 64 KiB]");
    }
    line
}

/// `at` in UTC as `YYYY-MM-DDTHH:MM:SSZ`, the head of each [`dated_line`]. A clock set before 1970 gives its first
/// second. The date is Howard Hinnant's `civil_from_days`, by hand since this crate depends on no date library. Days are
/// counted from 1 March of the year 0, so a leap day ends its year; an era is 400 years.
pub fn utc_time(at: std::time::SystemTime) -> String {
    let seconds = at
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = seconds / 86_400 + 719_468;
    let (era, era_day) = (days / 146_097, days % 146_097);
    let era_year = (era_day - era_day / 1_460 + era_day / 36_524 - era_day / 146_096) / 365;
    let year_day = era_day - (365 * era_year + era_year / 4 - era_year / 100);
    let months_from_march = (5 * year_day + 2) / 153;
    let day = year_day - (153 * months_from_march + 2) / 5 + 1;
    let month = (months_from_march + 2) % 12 + 1;
    let year = 400 * era + era_year + u64::from(month < 3);
    let (hour, minute, second) = (seconds / 3_600 % 24, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// `text` as one line of the log, without its line feed: the time of this call, a space, and the text. A control
/// character stands in it escaped, as `\n` or `\u{1b}`: a report can quote a path, a key or an id that holds one, and a
/// line break or a terminal's own sequence would show what follows it as a line of the log's own.
pub fn dated_line(text: &str) -> String {
    let mut line = utc_time(std::time::SystemTime::now()) + " ";
    for character in text.chars() {
        if character.is_control() {
            line.extend(character.escape_default());
        } else {
            line.push(character);
        }
    }
    line
}

/// Reports one line on standard error through [`stderr_line`], from a format string and its arguments, as
/// `eprintln!` takes them. `eprintln!` panics where the write fails, which ends the task that reports; here a line
/// is dropped. The line is a [`dated_line`] of this call.
///
/// A thread of its own writes the lines in their order, so the call waits for no write. A line is dropped
/// where its write fails, where 64 lines wait, where the process ends with it queued, and where that thread does not
/// run and cannot be started; the next line starts it again. A text longer than 64 KiB is cut there and says so. A line that
/// another writer puts on standard error can stand ahead of a queued one.
#[macro_export]
macro_rules! reportln {
    ($($arg:tt)*) => {
        $crate::stderr_line(::std::format!($($arg)*))
    };
}

#[cfg(test)]
mod report_tests {
    /// A start that is refused, or that panics, is not kept, and the next call starts. No other caller can look at the
    /// cell while a start runs, so callers that come at once share it. A cell that is filled starts nothing.
    #[test]
    fn a_cell_keeps_the_first_start_that_succeeds_and_no_other() {
        let cell = std::sync::Mutex::new(None);
        let refused = super::keep_started(&cell, || Err(std::io::ErrorKind::WouldBlock.into()));
        assert!(refused.is_err());
        let panicked = std::panic::catch_unwind(|| {
            super::keep_started(&cell, || panic!("a start panics in this test"))
        });
        assert!(panicked.is_err() && cell.is_poisoned());
        let started = super::keep_started(&cell, || {
            assert!(matches!(
                cell.try_lock(),
                Err(std::sync::TryLockError::WouldBlock)
            ));
            Ok(7)
        });
        assert_eq!(started.unwrap(), 7);
        let kept = super::keep_started(&cell, || panic!("a filled cell starts nothing"));
        assert_eq!(kept.unwrap(), 7);
    }

    /// A report of 64 KiB is queued as it is, and one of a byte more is cut to 64 KiB and the mark.
    #[test]
    fn a_report_is_cut_past_64_kib_and_not_at_it() {
        let whole = "b".repeat(65_536);
        assert!(super::cut_report(whole.clone()) == whole);
        let cut = super::cut_report("b".repeat(65_537));
        let (cut, mark) = cut.split_at(65_536);
        assert!(cut == whole && mark == " [cut at 64 KiB]", "{mark}");
    }
}
