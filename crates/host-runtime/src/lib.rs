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
#[doc(hidden)]
pub mod ring_transport;

mod connection;
mod control;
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
mod routing;
mod runtime;
#[doc(hidden)]
pub mod setup_socket;
mod store_fs;
// Ring setup and tests name raw envelope types, while the managed client API
// exposes only responses, stream items, and call errors.
#[doc(hidden)]
pub mod wire;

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
pub use connection::hold_host_status_for_test;
pub use connection_file::{
    ConnectionFileError, ConnectionInfo, DAEMON_ID_LEN, KEY_LEN, MAX_CONNECTION_FILE_LEN,
    MIN_KEY_LEN, read_for_client as read_connection_file,
};
#[cfg(feature = "test-support")]
pub use control::host_status_response_json;
pub use frame_channel::DirectWrite;
pub use handler::{
    BindOutcome, BlockingWorkFailed, CancelSignal, HealthReport, HealthStatus, HostHandler,
    InitError, ManifestSnapshot, OutputBuffer, RequestCtx, RequestOutcome, ResourceDeclaration,
    RouteClass, RouteHandle, RouteIdentity, RouteTarget, StreamClosed, TargetKind,
};
pub use instance::{
    CONNECTION_FILE_NAME, InstanceError, MANAGED_DIR_NAME, RUNTIME_DIR_NAME, data_dir_path,
    managed_dir_path, runtime_dir_path,
};
pub use lifecycle::{
    COORDINATION_DIR_NAME, LIFECYCLE_RECORD_NAME, LIFETIME_LOCK_NAME, LifecyclePhase,
    LifecycleProbe, LifecycleRecord, LifecycleState, LifecycleTransactionLock, NamespaceAnchor,
    PAYLOAD_MANIFEST_DIGEST_LEN, ProbeFreshness, PublicationSummary, TRANSACTION_LOCK_NAME,
    coordination_dir_path, is_canonical_payload_digest, lifecycle_dir_path, probe_lifecycle,
};
pub use runtime::{HostError, run, run_with_publish_hook};

/// Writes one diagnostic line to the host's standard error through its bounded queue. A handler
/// task that must end whether or not standard error makes progress reports through it: the call
/// returns at once, and [`reportln`] names where a line is dropped or cut.
pub use dispatch::stderr_line;

/// Runs `callback` with panic diagnostics redacted on the current thread, as every handler
/// callback runs. A worker thread a handler spawns enters it, so the worker's panics stay
/// redacted too.
pub fn redact_panics<T>(callback: impl FnOnce() -> T) -> T {
    panic_boundary::redact_sync(callback)
}

/// What `cell` holds, or what `start` started now. A refused start leaves the cell as it is, so the next call starts
/// again: a thread that the system does not give in one moment is asked for again behind it. Two first calls can each
/// start; the cell keeps one value, and the other is dropped, so a thread that serves a queue ends with its sender.
/// Where one of the two is refused, it takes what the other has kept by then.
pub fn keep_started<T>(
    cell: &std::sync::OnceLock<T>,
    start: impl FnOnce() -> std::io::Result<T>,
) -> std::io::Result<&T> {
    if let Some(started) = cell.get() {
        return Ok(started);
    }
    match start() {
        Ok(started) => Ok(cell.get_or_init(|| started)),
        Err(refused) => cell.get().ok_or(refused),
    }
}

/// The version-2 body cap. Published so a consumer preparing an output can
/// gate on the same value frame admission enforces, rather than restating it.
pub use wire::MAX_FRAME_BODY_LEN;
/// `EIDNARA_LAUNCH_NONCE_ENV` and `EIDNARA_MODULE_ID_ENV` let module-side code use the names injected at spawn.
pub use wire::{EIDNARA_LAUNCH_NONCE_ENV, EIDNARA_MODULE_ID_ENV};

pub use tokio_util::sync::CancellationToken;

/// The most bytes of one report ahead of its mark. The writer's queue bounds the count of its lines alone, and a report
/// can quote a request, whose text would else stay in memory behind a log that stalls.
const MAX_REPORT_BYTES: usize = 64 * 1024;

/// `line`, or its head and a mark where it is longer than [`MAX_REPORT_BYTES`], with no room held behind the mark.
pub(crate) fn cut_report(mut line: String) -> String {
    if line.len() > MAX_REPORT_BYTES {
        line.truncate(line.floor_char_boundary(MAX_REPORT_BYTES));
        line.push_str(" [cut at 64 KiB]");
        line.shrink_to_fit();
    }
    line
}

/// Reports one line on standard error through [`stderr_line`], from a format string and its arguments, as
/// `eprintln!` takes them. `eprintln!` panics where the write fails, which ends the task that reports; here a line
/// is dropped.
///
/// A thread of its own writes the lines in their order, so the call returns ahead of the write. A line is dropped
/// where its write fails, where 64 lines wait, where the process ends with it queued, and where that thread does not
/// run and cannot be started; the next line starts it again. A line longer than 64 KiB is cut there and says so. A line that
/// another writer puts on standard error can stand ahead of a queued one.
#[macro_export]
macro_rules! reportln {
    ($($arg:tt)*) => {
        $crate::stderr_line(::std::format!($($arg)*))
    };
}

#[cfg(test)]
mod report_tests {
    /// Between a caller's look at the empty cell and its refused start another caller fills the cell. The refused
    /// caller has that value, where one that returns its refusal drops work that a running thread would take.
    #[test]
    fn a_refused_start_takes_what_another_caller_started_meanwhile() {
        let cell = std::sync::OnceLock::new();
        let refused = || Err(std::io::ErrorKind::WouldBlock.into());
        assert!(super::keep_started(&cell, refused).is_err());
        let overtaken = super::keep_started(&cell, || {
            cell.set(7).unwrap();
            refused()
        });
        assert_eq!(overtaken.unwrap(), &7);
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
