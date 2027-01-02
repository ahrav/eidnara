//! This module manages one authenticated host-runtime generation.
//!
//! This module owns discovery, authentication, mandatory ring setup,
//! correlation allocation, framing, liveness, route epochs, bounded queues,
//! cancellation, and cleanup. Raw frame types never cross the public API.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    fmt,
    io::Write as _,
    os::fd::OwnedFd,
    os::unix::net::UnixStream as StdUnixStream,
    path::Path,
    pin::Pin,
    sync::{
        Arc, LazyLock, Mutex, MutexGuard, Weak,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
    task::{Context, Poll},
    time::{Duration, Instant as StdInstant},
};

use serde_json::Value;
use tokio::{
    net::UnixStream,
    sync::{mpsc, oneshot},
    task::JoinHandle,
    time::{Instant, timeout_at},
};
use tokio_util::sync::{CancellationToken, DropGuard};

use crate::{
    auth::{AuthError, OwnHello, authenticate_client_as},
    connection_file::{ConnectionInfo, DAEMON_ID_LEN, read_for_client},
    control::{OP_HOST_PROJECT_EXPORT_PAGE, OP_HOST_SHUTDOWN, OP_HOST_STATUS, OP_ROUTE_OPEN},
    handler::{HealthStatus, RouteHandle, RouteIdentity, RouteTarget, TargetKind},
    projects::ProjectPage,
    ring_transport::{SendFailure, TrySend},
    wire::{
        AdmissionClass, EnvelopeHeader, Flags, FrameId, FrameType, HEADER_LEN, MAX_BODY_LEN,
        MAX_CONTROL_BODY_LEN, Priority, frame_header, pure_header_flags,
    },
};

/// Total deadline for discovery, authentication, and mandatory ring setup.
pub const CLIENT_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(2);
/// The client starts `CLIENT_FRAME_TIMEOUT` at the first header byte and leaves idle header waits unbounded.
pub const CLIENT_FRAME_TIMEOUT: Duration = Duration::from_secs(30);
/// The client applies `CLIENT_ROUTE_OPEN_TIMEOUT` to a route-open operation and its retries.
pub const CLIENT_ROUTE_OPEN_TIMEOUT: Duration = Duration::from_secs(30);
/// The client uses `CLIENT_REQUEST_TIMEOUT` as the default deadline for a request.
pub const CLIENT_REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// The owner must shut down within `CLIENT_SHUTDOWN_TIMEOUT`.
pub const CLIENT_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(5);
pub const CLIENT_MAX_PENDING_REQUESTS: usize = 1_024;
pub const CLIENT_MAX_LIVE_STREAMS: usize = 64;
/// Each stream queues at most `CLIENT_STREAM_QUEUE_ITEMS` items; saturation cancels only that stream.
pub const CLIENT_STREAM_QUEUE_ITEMS: usize = 16;
/// `CLIENT_DATA_QUEUE_FRAMES` caps ordinary frames admitted but not yet published; reserved controls consume none.
///
/// The writer's in-flight window is carved out of this cap, so queued plus in-flight frames never exceed it.
pub const CLIENT_DATA_QUEUE_FRAMES: usize = 256;
/// `CLIENT_CONTROL_QUEUE_FRAMES` reserves slots for pure-header Pong, Cancel, and Goodbye frames.
pub const CLIENT_CONTROL_QUEUE_FRAMES: usize = 32;
/// `CLIENT_QUEUED_BYTES` is the one queued-byte ceiling shared by data and reserved-control frames (§11).
///
/// `CLIENT_CONTROL_QUEUED_BYTES` of it is partitioned for reserved control frames so ordinary traffic cannot starve them; data frames draw from the remainder, `CLIENT_DATA_QUEUED_BYTES`.
/// A failed control-byte charge retires the generation.
/// A failed data-byte charge returns a local error to that caller.
pub const CLIENT_QUEUED_BYTES: usize = MAX_BODY_LEN as usize + 1_048_576;
///
/// `CLIENT_CONTROL_QUEUED_BYTES` covers exactly `CLIENT_CONTROL_QUEUE_FRAMES` header-only control frames.
/// A control-byte charge can fail only when the control channel is full; that condition retires the generation.
pub const CLIENT_CONTROL_QUEUED_BYTES: usize = CLIENT_CONTROL_QUEUE_FRAMES * HEADER_LEN;
/// Best-effort `Cancel` frames may hold at most this many of the reserved control slots.
pub const CLIENT_CANCEL_QUEUE_FRAMES: usize = CLIENT_CONTROL_QUEUE_FRAMES / 2;
/// `Cancel` and `Goodbye` together may hold at most this many of the reserved control slots.
///
/// The remainder is reserved for `Pong`, so neither a burst of cancellations nor many
/// concurrent route closes can let a host `Ping` retire an otherwise healthy generation.
pub const CLIENT_CLEANUP_QUEUE_FRAMES: usize = CLIENT_CONTROL_QUEUE_FRAMES - 4;
const _: () = assert!(CLIENT_CANCEL_QUEUE_FRAMES < CLIENT_CLEANUP_QUEUE_FRAMES);
const _: () = assert!(CLIENT_CLEANUP_QUEUE_FRAMES < CLIENT_CONTROL_QUEUE_FRAMES);
/// The data partition of `CLIENT_QUEUED_BYTES`; it still admits one maximum-sized request frame.
pub const CLIENT_DATA_QUEUED_BYTES: usize = CLIENT_QUEUED_BYTES - CLIENT_CONTROL_QUEUED_BYTES;
const _: () = assert!(CLIENT_DATA_QUEUED_BYTES >= MAX_BODY_LEN as usize + HEADER_LEN);
/// `CLIENT_INBOUND_FRAME_BYTES` reserves space for the body the reader is decoding.
///
/// An admitted connection must accept every otherwise-valid frame, so this reservation covers the framing maximum separately from `CLIENT_RETAINED_RESPONSE_BYTES`.
/// `CLIENT_INBOUND_FRAME_BYTES` is a per-connection ceiling because one reader decodes one frame at a time.
pub const CLIENT_INBOUND_FRAME_BYTES: usize = MAX_BODY_LEN as usize;
/// `CLIENT_RETAINED_RESPONSE_BYTES` caps bytes retained in pending stream queues, and separately caps unary responses their callers have not yet polled.
///
/// Queueing charges each item before a consumer reads it.
/// The two pools are owner-wide, not per-request: exhausting one fails whichever frame charges it next, which need not be the frame holding the bytes.
/// A failed stream item cancels only that stream; a failed unary response fails only that request.
/// Each pool admits one maximum-sized item plus 1_048_576 bytes.
/// One connection can retain at most `2 * CLIENT_RETAINED_RESPONSE_BYTES + CLIENT_INBOUND_FRAME_BYTES` bytes: one pool each for stream items and unary responses, plus the frame being decoded.
pub const CLIENT_RETAINED_RESPONSE_BYTES: usize = MAX_BODY_LEN as usize + 1_048_576;

/// `CLIENT_DISCOVERY_SLOTS` caps concurrent connection-file snapshots process-wide.
///
const CLIENT_DISCOVERY_SLOTS: usize = 64;

/// The blocking closure holds each `CLIENT_DISCOVERY_SLOTS` permit.
/// A detached worker still holds its `CLIENT_DISCOVERY_SLOTS` permit.
static DISCOVERY_SLOTS: LazyLock<Arc<tokio::sync::Semaphore>> =
    LazyLock::new(|| Arc::new(tokio::sync::Semaphore::new(CLIENT_DISCOVERY_SLOTS)));

const FIRST_APPLICATION_CORRELATION: u64 = 1;
const MAX_ERROR_CODE_BYTES: usize = 128;
const MAX_ERROR_MESSAGE_BYTES: usize = 512;
/// Exact send-outcome classifications used by recovery policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendOutcome {
    /// Request bytes provably never reached the writer.
    NotSent,
    /// Some request bytes may have reached the peer without a terminal.
    OutcomeUnknown,
    /// The reader observed a matching host terminal.
    Terminal,
}

impl SendOutcome {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotSent => "not_sent",
            Self::OutcomeUnknown => "outcome_unknown",
            Self::Terminal => "terminal",
        }
    }
}

impl fmt::Display for SendOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `CallError` formatting excludes raw host terminal messages.
#[derive(Clone, PartialEq, Eq)]
pub struct CallError {
    outcome: SendOutcome,
    code: String,
    message: String,
    retry_after: Option<Duration>,
}

impl CallError {
    fn new(outcome: SendOutcome, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            outcome,
            code: bounded_code(&code.into()),
            message: bounded_text(&message.into(), MAX_ERROR_MESSAGE_BYTES),
            retry_after: None,
        }
    }

    fn local(outcome: SendOutcome, code: &'static str, message: &'static str) -> Self {
        Self::new(outcome, code, message)
    }

    /// `None` means the body is not a canonical `ErrorBody` (§6.2): a JSON object
    /// with string `code` and `message`, and an unsigned `retry_after_ms` when present.
    /// Unknown members are permitted.
    ///
    /// `max_depth` is the whole-body nesting bound (§7.1) for a channel-0 body; a routed error
    /// body is bounded only by framing and its unknown members are skipped without a depth check.
    fn host_terminal(body: &[u8], max_depth: Option<usize>) -> Option<Self> {
        // Only the recognized members are materialized; unknown members and the message are
        // skipped over in the raw input so a large member never costs a second allocation.
        let fields = ErrorBodyFields::scan(body, max_depth)?;
        let code = fields.code.as_str();
        let retry_after = fields.retry_after_ms.map(Duration::from_millis);
        // Raw terminal messages may contain request, credential, or identity data.
        // `CallError` retains the bounded terminal code and discards the raw terminal message.
        // `host.` identifies host-supplied codes; the raw code is bounded on its own so a
        // conforming code at the host's limit survives the prefix.
        let code = if is_conforming_code(code, MAX_ERROR_CODE_BYTES) {
            format!("host.{code}")
        } else {
            "host.remote_error".to_owned()
        };
        Some(Self {
            outcome: SendOutcome::Terminal,
            code,
            message: bounded_text(
                "host returned a terminal error (message redacted)",
                MAX_ERROR_MESSAGE_BYTES,
            ),
            retry_after,
        })
    }

    /// The error that the client's reader makes of `body`, a routed terminal one, for the tests of those who get it.
    #[cfg(feature = "test-support")]
    pub fn host_terminal_for_test(body: &[u8]) -> Option<Self> {
        Self::host_terminal(body, None)
    }

    /// Send classification.
    pub const fn outcome(&self) -> SendOutcome {
        self.outcome
    }

    /// `CallError::new` bounds the error code.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The error message is bounded.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// The host's advisory backoff from a terminal `retry_after_ms`, when it sent one.
    /// It is neither a lease nor an admission guarantee.
    pub const fn retry_after(&self) -> Option<Duration> {
        self.retry_after
    }
}

impl fmt::Debug for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallError")
            .field("outcome", &self.outcome)
            .field("code", &self.code)
            .field("message", &self.message)
            .field("retry_after", &self.retry_after)
            .finish()
    }
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} ({})", self.outcome, self.message, self.code)
    }
}

impl Error for CallError {}

/// Discovery, authentication, ring setup, or owner-lifecycle failure.
#[derive(Clone, PartialEq, Eq)]
pub struct ClientError {
    code: &'static str,
    message: &'static str,
}

/// The message of the `setup_failed` that a full daemon gives.
const DAEMON_FULL: &str = "the daemon serves as many connections as it can";

impl ClientError {
    fn new(code: &'static str, message: &'static str) -> Self {
        Self { code, message }
    }

    /// The failure code is stable.
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// Whether the daemon authenticated this connect and answered that each of its connections is taken. The code is
    /// `setup_failed` then, as for every other setup that fails behind the authentication.
    pub fn is_daemon_full(&self) -> bool {
        self.message == DAEMON_FULL
    }
}

impl fmt::Debug for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientError")
            .field("code", &self.code)
            .field("message", &self.message)
            .finish()
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}

impl Error for ClientError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// Response bytes. The client does not interpret application payloads.
    pub body: Vec<u8>,
    /// The host sets `binary` when it marks the body as binary.
    pub binary: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HostStatusSnapshot {
    pub health: HealthStatus,
    /// The host's wire word, for [`is_own_wire`](crate::is_own_wire); `None` where the answer names none that is well formed.
    /// If `is_own_wire` returns `false` and either `WireStatus` decoding or `HealthStatus::parse` fails, the snapshot reports `HealthStatus::Failing` with an empty `metrics.components` object.
    pub wire_digest: Option<String>,
    pub metrics: serde_json::Value,
    pub shared_memory: serde_json::Value,
}

/// The host emits each item in stream order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamItem {
    /// Item bytes.
    pub body: Vec<u8>,
    /// The host sets the item's binary flag.
    pub binary: bool,
}

#[derive(Debug, Clone)]
pub struct RequestOptions {
    /// Total operation budget. Queueing, publication, and terminal wait share it.
    pub timeout: Duration,
    pub cancellation: Option<CancellationToken>,
    /// Sets the frame's binary flag; the host exposes it as `RequestCtx::binary`.
    /// Routed bodies are opaque to transport, so either encoding is legal (§7.1).
    pub binary: bool,
}

impl Default for RequestOptions {
    fn default() -> Self {
        Self {
            timeout: CLIENT_REQUEST_TIMEOUT,
            cancellation: None,
            binary: false,
        }
    }
}

/// A route opened on one `Client`, fenced to that client's connection generation.
///
/// The wire identifies a route by `(channel, epoch)` only; a later daemon incarnation can
/// hand out the same tuple for an unrelated route. Carrying the client generation makes a
/// handle retained across a reconnect fail with `route_not_live` instead of addressing
/// whatever route the new generation allocated at that tuple (§14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClientRoute {
    handle: RouteHandle,
    generation: u64,
}

impl ClientRoute {
    /// The wire `(channel, epoch)` this route uses on its own generation.
    pub const fn handle(&self) -> RouteHandle {
        self.handle
    }
}

/// Process-wide counter that gives each connected `Client` a distinct generation id.
static CLIENT_GENERATIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// The client manages one authenticated daemon generation through this connection.
///
/// Once the connection has ended, `open_route`, `request`, `request_stream`, `host_status` and `host_shutdown` fail
/// with `client_closed`, not sent; `close_route` finds no route left and returns `Ok`; and `close` joins the client's
/// tasks and returns `Ok`, or `shutdown_timeout` where they outlast its deadline.
pub struct Client {
    inner: Arc<Inner>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("closed", &self.inner.closed.load(Ordering::Acquire))
            .finish_non_exhaustive()
    }
}

impl Client {
    /// Securely discovers, authenticates, and attaches one ring generation.
    ///
    /// Discovery validates one descriptor-anchored snapshot before any dial.
    ///
    /// A connect cut off by its one deadline, `CLIENT_HANDSHAKE_TIMEOUT`, fails with `handshake_timeout`, also
    /// where it waits for the daemon's proof. A step's own failure that stands ready as the deadline passes is
    /// still reported as that failure, `setup_failed` for one. `authentication_failed` is every failure of the
    /// authentication but its timeout, a wrong proof among them. `connection_retired` is a connection that ended
    /// before this call handed it over.
    pub async fn connect(path: impl AsRef<Path>) -> Result<Self, ClientError> {
        Self::connect_accepting(path, |_| true).await
    }

    /// Connects as [`Client::connect`] does, for a client that runs in the process of the daemon it dials. Such a one has
    /// a place beside those of all other clients ([`crate::HostLimits::own_connections`]), so neither takes one from the
    /// other. At a daemon of another process it is a client as any other.
    pub async fn connect_own(path: impl AsRef<Path>) -> Result<Self, ClientError> {
        let own = OwnHello::new().map_err(authentication_error)?;
        Self::connect_as(path, |_| true, Some(own)).await
    }

    /// Connects as [`Client::connect`] does where `accept` takes the publication that discovery read, and dials
    /// nothing, failing with `discovery_rejected`, where it does not. `accept` judges the one snapshot the dial then
    /// uses, and it runs only behind a discovery that succeeded within the handshake deadline. It runs on the
    /// calling task, between the discovery and the dial, and the time it takes is spent from that same deadline,
    /// under which the dial and the handshake then wait.
    pub async fn connect_accepting(
        path: impl AsRef<Path>,
        accept: impl FnOnce(&ConnectionInfo) -> bool + Send,
    ) -> Result<Self, ClientError> {
        Self::connect_as(path, accept, None).await
    }

    async fn connect_as(
        path: impl AsRef<Path>,
        accept: impl FnOnce(&ConnectionInfo) -> bool + Send,
        own: Option<OwnHello>,
    ) -> Result<Self, ClientError> {
        // The deadline starts before discovery, not after it. §11.2 spends one
        // 2-second budget on discovery, setup-socket authentication, and ring attachment
        // together, so starting the clock after the snapshot would give a
        // stalled filesystem unbounded time and then hand the handshake a fresh
        // budget. The snapshot also runs on a blocking pool: it is synchronous
        // filesystem work, and on a wedged mount it would otherwise occupy an
        // async worker for as long as the mount takes.
        let deadline = Instant::now() + CLIENT_HANDSHAKE_TIMEOUT;
        let path = path.as_ref().to_path_buf();
        // `DISCOVERY_SLOTS` limits concurrent discovery snapshots.
        // `spawn_blocking` cannot cancel submitted work.
        // Dropping the join handle detaches the closure.
        // A filesystem syscall on a wedged mount retains its blocking worker until the call returns.
        // Each reconnect attempt can strand another blocking worker until its filesystem call returns.
        // Each timed-out attempt can strand a blocking worker until the filesystem call returns.
        // The permit limits blocking workers occupied by abandoned mounts.
        // A detached worker retains the permit, so the cap counts active workers rather than waiting callers.
        // Waiting for a permit spends the handshake deadline budget.
        // Permit exhaustion surfaces as `handshake_timeout`.
        let permit = timeout_at(deadline, Arc::clone(&DISCOVERY_SLOTS).acquire_owned())
            .await
            .map_err(|_| ClientError::new("handshake_timeout", "client handshake timed out"))?
            .expect("discovery semaphore is never closed");
        let info = timeout_at(
            deadline,
            tokio::task::spawn_blocking(move || {
                let _permit = permit;
                read_for_client(path)
            }),
        )
        .await
        .map_err(|_| ClientError::new("handshake_timeout", "client handshake timed out"))?
        .map_err(|_| ClientError::new("discovery_failed", "secure discovery failed"))?
        .map_err(|error| {
            use crate::connection_file::ConnectionFileError as E;
            let code = match error {
                E::Replaced { .. } => "discovery_replaced",
                E::Insecure { .. } => "discovery_insecure",
                _ => "discovery_failed",
            };
            ClientError::new(code, "secure discovery failed")
        })?;
        if !accept(&info) {
            return Err(ClientError::new(
                "discovery_rejected",
                "the discovered publication was not accepted",
            ));
        }
        Self::connect_info(info, deadline, own).await
    }

    /// `own` stands until the connection does, so the host finds it behind the proof.
    async fn connect_info(
        info: ConnectionInfo,
        deadline: Instant,
        own: Option<OwnHello>,
    ) -> Result<Self, ClientError> {
        let mut stream = timeout_at(deadline, UnixStream::connect(&info.setup_socket))
            .await
            .map_err(|_| ClientError::new("handshake_timeout", "client handshake timed out"))?
            .map_err(|_| ClientError::new("dial_failed", "daemon dial failed"))?;
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(ClientError::new(
                "handshake_timeout",
                "client handshake timed out",
            ));
        }
        // The single handshake deadline (§11) answers `handshake_timeout` from every substage,
        // the authentication's own timer, which runs over the same budget, among them.
        let authenticated = timeout_at(
            deadline,
            authenticate_client_as(&mut stream, &info, remaining, own.as_ref()),
        )
        .await
        .map_err(|_| ClientError::new("handshake_timeout", "client handshake timed out"))?
        .map_err(authentication_error)?;
        let setup_failed = || ClientError::new("setup_failed", "shared-memory setup failed");
        let setup_error = |error: crate::setup_socket::SetupError| match error {
            crate::setup_socket::SetupError::Timeout => {
                ClientError::new("handshake_timeout", "client handshake timed out")
            }
            crate::setup_socket::SetupError::Full => ClientError::new("setup_failed", DAEMON_FULL),
            _ => setup_failed(),
        };
        let (descriptor, descriptors) = crate::setup_socket::activate_client(&mut stream, deadline)
            .await
            .map_err(setup_error)?;
        let cancel = CancellationToken::new();
        let read_budget = Arc::new(ByteCounter::new(CLIENT_INBOUND_FRAME_BYTES));
        // §11.2: the client attaches both directions, then commits activation.
        // The bridge thread owns the attached rings, so commit waits for its readiness report and only then hands it the setup socket.
        let RingBridge {
            write: ring_tx,
            read: ring_rx,
            setup: setup_tx,
            thread: bridge,
        } = start_ring_bridge(
            descriptor,
            descriptors,
            cancel.clone(),
            Arc::clone(&read_budget),
            deadline,
        )
        .await?;
        #[cfg(feature = "test-support")]
        activation_gate();
        crate::setup_socket::commit_activation(&mut stream, deadline)
            .await
            .map_err(setup_error)?;
        let setup_stream = stream.into_std().map_err(|_| setup_failed())?;
        setup_stream
            .set_nonblocking(false)
            .map_err(|_| setup_failed())?;
        setup_tx.send(setup_stream).map_err(|_| setup_failed())?;
        let (data_tx, data_rx) = mpsc::channel(WRITER_QUEUE_FRAMES);
        let (control_tx, control_rx) = mpsc::channel(CLIENT_CONTROL_QUEUE_FRAMES);
        let bridge_wake = Arc::downgrade(&ring_tx.wake);
        let inner = Arc::new(Inner {
            generation: CLIENT_GENERATIONS.fetch_add(1, Ordering::Relaxed),
            ping_watermark: Mutex::new(0),
            daemon_id: info.daemon_id,
            daemon_ver: authenticated.daemon_ver,
            closed: AtomicBool::new(false),
            retired: AtomicBool::new(false),
            cancel,
            correlations: Mutex::new(Correlations::new(FIRST_APPLICATION_CORRELATION)),
            admission: Mutex::new(()),
            pending: Mutex::new(HashMap::new()),
            streams: Mutex::new(0),
            routes: Mutex::new(HashSet::new()),
            binds: Mutex::new(BindTracking::default()),
            queue_budget: Arc::new(ByteCounter::new(CLIENT_DATA_QUEUED_BYTES)),
            control_budget: Arc::new(ByteCounter::new(CLIENT_CONTROL_QUEUED_BYTES)),
            _read_budget: read_budget,
            retained_budget: Arc::new(ByteCounter::new(CLIENT_RETAINED_RESPONSE_BYTES)),
            unary_budget: Arc::new(ByteCounter::new(CLIENT_RETAINED_RESPONSE_BYTES)),
            data_tx,
            control_tx,
            close_lock: tokio::sync::Mutex::new(()),
            reader: tokio::sync::Mutex::new(None),
            writer: tokio::sync::Mutex::new(None),
            bridge: Mutex::new(BridgeJoin::Thread(bridge)),
            bridge_wake,
            #[cfg(test)]
            after_reserve: Mutex::new(None),
        });
        // The owner exists before the tasks: until the `Ok` return hands it
        // over, every way out of this function, a drop at either slot await
        // among them, drops `client`, whose `Drop` retires the generation.
        let client = Self {
            inner: Arc::clone(&inner),
        };
        // The task is the `WriterTask` itself, which retires also where it is never polled.
        let writer = tokio::spawn(writer_loop(
            Arc::clone(&inner),
            ring_tx,
            data_rx,
            control_rx,
        ));
        let reader_inner = Arc::clone(&inner);
        let reader = tokio::spawn(async move {
            ring_reader_loop(reader_inner, ring_rx).await;
        });
        *inner.writer.lock().await = Some(writer);
        *inner.reader.lock().await = Some(reader);
        // The reader runs on another worker and can retire this generation
        // before the constructor returns — a peer that closes or sends
        // connection `Goodbye` right after setup does exactly that.
        // Returning a "ready" client then defers the failure to the first
        // operation, which reports `client_closed` as `NotSent`; the
        // history_summarizer does not reconnect on that path, so a daemon reload race
        // would abort the run instead of establishing a replacement.
        if inner.retired.load(Ordering::Acquire) {
            return Err(ClientError::new(
                "connection_retired",
                "connection retired during setup",
            ));
        }
        Ok(client)
    }

    /// Whether the connection stands, as far as the client knows.
    pub fn is_live(&self) -> bool {
        !self.inner.closed.load(Ordering::Acquire) && !self.inner.retired.load(Ordering::Acquire)
    }

    /// Authentication verifies the daemon ID against secure discovery and the proof transcript.
    pub fn daemon_id(&self) -> [u8; DAEMON_ID_LEN] {
        self.inner.daemon_id
    }

    /// Returns the daemon version obtained during authentication.
    pub fn daemon_ver(&self) -> &str {
        &self.inner.daemon_ver
    }

    /// Opens a full `(channel, epoch)` route under one absolute 30-second deadline.
    pub async fn open_route(
        &self,
        target: RouteTarget,
        identity: RouteIdentity,
    ) -> Result<ClientRoute, CallError> {
        let mut identity = identity;
        if self.inner.closed.load(Ordering::Acquire) {
            // The caller's facts may be arbitrarily deep; they are dismantled iteratively
            // before this frame drops them.
            if let Some(facts) = identity.admission_facts.take() {
                drop_json_iteratively(facts);
            }
            return Err(CallError::local(
                SendOutcome::NotSent,
                "client_closed",
                "client is closed",
            ));
        }
        // The clock starts before encoding: identity is caller-controlled input, and its
        // clone and serialization spend the operation's budget like any other stage.
        let deadline = Instant::now() + CLIENT_ROUTE_OPEN_TIMEOUT;
        let body = match route_open_body(&target, &identity) {
            Ok(body) => body,
            Err(error) => {
                // A rejected value may be arbitrarily deep; `serde_json::Value`'s destructor
                // recurses, so it is flattened before this frame drops it.
                if let Some(facts) = identity.admission_facts.take() {
                    drop_json_iteratively(facts);
                }
                return Err(error);
            }
        };
        let mut backoff = Duration::from_millis(25);
        loop {
            let response = self
                .inner
                .unary(
                    RouteHandle {
                        channel: 0,
                        epoch: 0,
                    },
                    body.clone(),
                    false,
                    deadline,
                    None,
                )
                .await;
            match response {
                Ok(response) => {
                    // `parse_route_open` must return a usable tag, channel, and epoch.
                    // Without a usable tag, channel, and epoch, the client cannot name the host-bound route.
                    // The client cannot send route `Goodbye` for a route it cannot name.
                    // Leaving the connection live after an unnameable route lets repeated opens strand host-side routes and channel permits.
                    // Retiring the connection obliges the host to settle every route on the generation.
                    // The host must settle the route for which `parse_route_open` produced no handle.
                    let handle = match parse_route_open(&response.body) {
                        Ok(handle) => handle,
                        Err(error) => {
                            self.inner.retire("invalid_route_response");
                            return Err(error);
                        }
                    };
                    // Holding `routes` while inserting and checking `closed` prevents `close` from missing a newly opened handle.
                    // A close between response receipt and handle insertion can leave the handle outside the drained set.
                    // Returning that handle would produce `Ok` even though its first use fails with `client_closed`.
                    // `close` takes precedence over a concurrent successful route open.
                    // `close` sends connection `Goodbye`, so this race needs no route `Goodbye`.
                    // A successful `parse_route_open` proves the request bytes reached the host.
                    // Returning `NotSent` would falsely mark the route open replay-safe.
                    {
                        let mut routes = lock_unpoisoned(&self.inner.routes);
                        if self.inner.closed.load(Ordering::Acquire) {
                            return Err(CallError::local(
                                SendOutcome::OutcomeUnknown,
                                "client_closed",
                                "client is closed",
                            ));
                        }
                        // A route `Goodbye` that raced this insert already settled the route on the host.
                        let mut binds = lock_unpoisoned(&self.inner.binds);
                        binds.publishing.remove(&handle);
                        if binds.torn_down.remove(&handle) {
                            return Err(CallError::local(
                                SendOutcome::Terminal,
                                "route_gone",
                                "host closed the route before it was published",
                            ));
                        }
                        drop(binds);
                        // Live routes have distinct channels; a handle already cached is a host
                        // protocol violation, and sharing it would let one caller's close break the other.
                        if !routes.insert(handle) {
                            drop(routes);
                            self.inner.retire("invalid_route_response");
                            return Err(CallError::local(
                                SendOutcome::Terminal,
                                "invalid_route_response",
                                "host returned a route handle that is already live",
                            ));
                        }
                    }
                    return Ok(ClientRoute {
                        handle,
                        generation: self.inner.generation,
                    });
                }
                Err(error)
                    if error.outcome == SendOutcome::Terminal
                        && matches!(
                            error.code.as_str(),
                            "host.unknown_module"
                                | "host.module_reloading"
                                | "host.target_unavailable"
                                | "host.module_timeout"
                        )
                        && Instant::now() < deadline =>
                {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    tokio::time::sleep(backoff.min(remaining)).await;
                    backoff = (backoff * 2).min(Duration::from_millis(500));
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// The request body is never replayed.
    ///
    /// Once the connection has ended, a call fails with `client_closed`, not sent. Where the end refuses a call
    /// before its admission, the code is `connection_retired` or `route_not_live`, not sent. Where it settles a
    /// pending call, the code is that of what ended the connection, with the call's own send outcome:
    /// `connection_retired` where the client's writer task was dropped, as with its runtime. The call's own timeout
    /// check, cancellation, deadline or response can answer ahead of the end. `writer_queue_full` refuses one call
    /// on a live connection.
    pub async fn request(
        &self,
        route: ClientRoute,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<Response, CallError> {
        let route = self.require_route(route)?;
        let deadline = request_deadline(options.timeout)?;
        self.inner
            .unary(route, body, options.binary, deadline, options.cancellation)
            .await
    }

    /// Starts a streamed call, which fails as [`Client::request`] does. `stream_capacity` answers ahead of the
    /// admission, so it does not say that the connection is live. A stream pending at the connection's end yields
    /// its queued items and then the terminal error, with its own send outcome.
    pub async fn request_stream(
        &self,
        route: ClientRoute,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<ResponseStream, CallError> {
        let route = self.require_route(route)?;
        self.inner.start_stream(route, body, options)
    }

    /// Idempotently closes one exact route generation.
    ///
    /// `settle_route` removes `route` before `send_control_wait`; later calls return `Ok(())` without sending `Goodbye`.
    /// Retiring the generation on a failed wait makes setup-socket teardown release the host-side route.
    pub async fn close_route(&self, route: ClientRoute) -> Result<(), ClientError> {
        // A handle from another generation names nothing here; it is idempotently closed.
        if route.generation != self.inner.generation {
            return Ok(());
        }
        let route = route.handle;
        if !self.inner.settle_route(route) {
            return Ok(());
        }
        let deadline = Instant::now() + CLIENT_SHUTDOWN_TIMEOUT;
        let result = self
            .inner
            .send_control_wait(FrameType::Goodbye, FrameId::routed(route, 0), deadline)
            .await;
        if result.is_err() {
            self.inner.retire("route_close_timeout");
        }
        result
    }

    /// `Ok` means the complete `host.shutdown` response frame reached the socket; the connection remains open.
    pub async fn host_shutdown(&self) -> Result<(), CallError> {
        if self.inner.closed.load(Ordering::Acquire) {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "client_closed",
                "client is closed",
            ));
        }
        let body = serde_json::to_vec(&serde_json::json!({"op": OP_HOST_SHUTDOWN}))
            .expect("static host.shutdown request serializes");
        let deadline = Instant::now() + CLIENT_SHUTDOWN_TIMEOUT;
        let response = self
            .inner
            .unary(
                RouteHandle {
                    channel: 0,
                    epoch: 0,
                },
                body,
                false,
                deadline,
                None,
            )
            .await?;
        // §7.1: the tag must be unique and the whole object within the control nesting bound.
        let acknowledged = control_op(&response.body).as_deref() == Some(OP_HOST_SHUTDOWN)
            && serde_json::from_slice::<Value>(&response.body)
                .is_ok_and(|value| !exceeds_control_depth(&value));
        if !acknowledged {
            // A channel-0 response that is not the tagged JSON object §7.1 requires is framing corruption, not an application result.
            self.inner.retire("invalid_shutdown_response");
            return Err(CallError::local(
                SendOutcome::Terminal,
                "invalid_shutdown_response",
                "host.shutdown response did not echo the operation",
            ));
        }
        Ok(())
    }

    /// The `answer` of `host.project.export_page`: one page of all that a hand-over of the project carries, every
    /// person's own memories among it, or the state that says why there is none. It is read on no route. A connection
    /// whose caller gives up the call is retired where the page arrives behind that.
    pub async fn project_export_page(
        &self,
        page: &ProjectPage,
        timeout: Duration,
    ) -> Result<Value, CallError> {
        #[derive(serde::Deserialize)]
        struct Answered {
            op: String,
            answer: Value,
        }
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let mut body = serde_json::to_value(page).expect("strings serialize");
        body["op"] = OP_HOST_PROJECT_EXPORT_PAGE.into();
        let body = body.to_string().into_bytes();
        let deadline = request_deadline(timeout)?;
        let response = self
            .inner
            .unary_of(PendingKind::Page, control, body, false, deadline, None)
            .await?;
        recognized_keys_are_unique(&response.body, &["op", "answer"])
            .then(|| serde_json::from_slice::<Answered>(&response.body).ok())
            .flatten()
            .filter(|body| body.op == OP_HOST_PROJECT_EXPORT_PAGE)
            .map(|body| body.answer)
            .filter(|answer| answer.is_object() && !exceeds_control_depth(answer))
            .ok_or_else(|| {
                self.inner.retire("invalid_export_page_response");
                CallError::local(
                    SendOutcome::Terminal,
                    "invalid_export_page_response",
                    "host.project.export_page response is malformed",
                )
            })
    }

    /// Reads the host-owned readiness snapshot without opening a route or sending an application body.
    pub async fn host_status(&self) -> Result<HostStatusSnapshot, CallError> {
        if self.inner.closed.load(Ordering::Acquire) {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "client_closed",
                "client is closed",
            ));
        }
        let deadline = Instant::now() + CLIENT_REQUEST_TIMEOUT;
        let response = self
            .inner
            .unary(
                RouteHandle {
                    channel: 0,
                    epoch: 0,
                },
                serde_json::to_vec(&serde_json::json!({"op": OP_HOST_STATUS}))
                    .expect("static host.status request serializes"),
                false,
                deadline,
                None,
            )
            .await?;
        // A channel-0 response that is not the tagged JSON object §7.1 requires is framing corruption, not an application result.
        Self::host_status_snapshot(&response.body).ok_or_else(|| {
            self.inner.retire("invalid_host_status_response");
            CallError::local(
                SendOutcome::Terminal,
                "invalid_host_status_response",
                "host.status response is malformed",
            )
        })
    }

    fn host_status_snapshot(body: &[u8]) -> Option<HostStatusSnapshot> {
        // Unknown members are tolerated so a host that adds a field does not turn
        // every status read into a terminal error on older clients.
        #[derive(serde::Deserialize)]
        struct WireNames {
            op: String,
            #[serde(default, deserialize_with = "crate::wire_digest::published")]
            wire_digest: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct WireStatus {
            health: String,
            metrics: WireMetrics,
            shared_memory: serde_json::Value,
        }
        /// §7.6: `metrics.components` is a required object; other members are passed through.
        #[derive(serde::Deserialize)]
        struct WireMetrics {
            components: serde_json::Map<String, serde_json::Value>,
            #[serde(flatten)]
            rest: serde_json::Map<String, serde_json::Value>,
        }

        // §7.1: recognized members appear once, and unknown members count toward the nesting bound.
        if !recognized_keys_are_unique(body, HOST_STATUS_MEMBERS) {
            return None;
        }
        // Decoding `WireNames` from `body` gives `crate::wire_digest::published` the original JSON text of `wire_digest`.
        let names: WireNames = serde_json::from_slice(body).ok()?;
        if names.op != OP_HOST_STATUS {
            return None;
        }
        let value = serde_json::from_slice::<Value>(body).ok().filter(|value| {
            !exceeds_control_depth(value)
                && nested_recognized_keys_are_unique(body, "metrics", &["components"])
        });
        let decoded = value.and_then(|value| serde_json::from_value::<WireStatus>(value).ok());
        let health = decoded
            .as_ref()
            .and_then(|status| HealthStatus::parse(&status.health));
        let (decoded, health) = match (decoded, health) {
            (Some(decoded), Some(health)) => (decoded, health),
            _ if !crate::is_own_wire(names.wire_digest.as_deref()) => {
                return Some(HostStatusSnapshot {
                    health: HealthStatus::Failing,
                    wire_digest: names.wire_digest,
                    metrics: serde_json::json!({"components": {}}),
                    shared_memory: Value::Null,
                });
            }
            _ => return None,
        };
        let mut metrics = decoded.metrics.rest;
        metrics.insert(
            "components".to_owned(),
            serde_json::Value::Object(decoded.metrics.components),
        );
        Some(HostStatusSnapshot {
            health,
            wire_digest: names.wire_digest,
            metrics: serde_json::Value::Object(metrics),
            shared_memory: decoded.shared_memory,
        })
    }

    pub async fn close(&self) -> Result<(), ClientError> {
        let deadline = Instant::now() + CLIENT_SHUTDOWN_TIMEOUT;
        let _close = timeout_at(deadline, self.inner.close_lock.lock())
            .await
            .map_err(|_| {
                self.inner.retire("shutdown_timeout");
                ClientError::new("shutdown_timeout", "client shutdown timed out")
            })?;
        let mut guard = CloseGuard::new(&self.inner);
        let already_closed = self.inner.mark_closed(|_| ());
        let mut result = Ok(());
        if !already_closed {
            self.inner.settle_all("owner_close");
            let routes: Vec<_> = lock_unpoisoned(&self.inner.routes).drain().collect();
            let goodbyes = routes
                .into_iter()
                .map(|route| FrameId::routed(route, 0))
                .chain(std::iter::once(FrameId::control(0)));
            for id in goodbyes {
                if self
                    .inner
                    .send_control_wait(FrameType::Goodbye, id, deadline)
                    .await
                    .is_err()
                {
                    if !self.inner.retired.load(Ordering::Acquire) {
                        result = Err(ClientError::new(
                            "shutdown_timeout",
                            "client shutdown timed out",
                        ));
                    }
                    break;
                }
            }
            self.inner.cancel.cancel();
        }
        if !self.inner.join_tasks_until(deadline).await {
            result = Err(ClientError::new(
                "shutdown_timeout",
                "client shutdown timed out",
            ));
        }
        guard.disarm();
        result
    }

    /// Resolves a caller's route to its wire handle, refusing handles from other generations.
    fn require_route(&self, route: ClientRoute) -> Result<RouteHandle, CallError> {
        if self.inner.closed.load(Ordering::Acquire) {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "client_closed",
                "client is closed",
            ));
        }
        if route.generation != self.inner.generation
            || !lock_unpoisoned(&self.inner.routes).contains(&route.handle)
        {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "route_not_live",
                "route is not live on this generation",
            ));
        }
        Ok(route.handle)
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.inner.retire("owner_drop");
    }
}

struct CloseGuard<'a> {
    inner: &'a Inner,
    armed: bool,
}

impl<'a> CloseGuard<'a> {
    const fn new(inner: &'a Inner) -> Self {
        Self { inner, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for CloseGuard<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.inner.retire("owner_close_dropped");
        }
    }
}

/// `ResponseStream` consumes one bounded stream. Dropping `ResponseStream` emits a best-effort Cancel.
pub struct ResponseStream {
    inner: Weak<Inner>,
    key: PendingKey,
    correlation: u64,
    items: mpsc::Receiver<ChargedItem>,
    terminal: oneshot::Receiver<Result<(), CallError>>,
    finished: bool,
}

impl fmt::Debug for ResponseStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResponseStream")
            .field("correlation", &self.correlation)
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}

impl ResponseStream {
    pub const fn correlation(&self) -> u64 {
        self.correlation
    }

    /// Returns next ordered item, `None` after StreamEnd, or terminal error.
    pub async fn next(&mut self) -> Result<Option<StreamItem>, CallError> {
        if self.finished {
            return Ok(None);
        }
        // The pending entry holds the queue's sender, and each settlement drops the entry once the terminal is sent. So the
        // queue closes behind its last item, and the terminal is read once it has. Read beside an open queue, a terminal
        // can overtake an item that arrived since the queue was found empty.
        if let Some(item) = self.items.recv().await {
            return Ok(Some(item.into_public()));
        }
        let terminal = (&mut self.terminal).await;
        self.finished = true;
        terminal
            .unwrap_or_else(|_| Err(retired_error(SendOutcome::OutcomeUnknown)))
            .map(|()| None)
    }

    /// Cancels the stream once. Cleanup remains epoch- and correlation-scoped.
    pub fn cancel(&mut self) -> Result<(), CallError> {
        if self.finished {
            return Ok(());
        }
        self.finished = true;
        // Close the response channel before draining it so the reader task cannot refill it.
        self.items.close();
        while self.items.try_recv().is_ok() {}
        if let Some(inner) = self.inner.upgrade() {
            inner.cancel_key(self.key, "cancelled")?;
        }
        Ok(())
    }
}

impl Drop for ResponseStream {
    fn drop(&mut self) {
        let _ = self.cancel();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PendingKey {
    channel: u16,
    epoch: u32,
    corr: u64,
}

impl PendingKey {
    fn new(route: RouteHandle, corr: u64) -> Self {
        Self {
            channel: route.channel,
            epoch: route.epoch,
            corr,
        }
    }

    fn route(self) -> RouteHandle {
        RouteHandle {
            channel: self.channel,
            epoch: self.epoch,
        }
    }
}

/// Publication states of one queued request.
///
/// `QUEUED` → `HANDED` when the writer takes the frame; `HANDED` → `WRITING` when the
/// bridge thread starts the ring write. A frame in `HANDED` sits in the bridge's channel
/// and has provably not reached the ring, so it classifies `NotSent` like `QUEUED`;
/// only `WRITING` and `WRITTEN` are publication-ambiguous.
const QUEUED: u8 = 0;
const WRITING: u8 = 1;
const WRITTEN: u8 = 2;
const CANCELLED: u8 = 3;
const HANDED: u8 = 4;

/// Indicates whether `stop` removed the pending entry.
///
/// `Cancelled` means this stop settled the caller; `AlreadyTaken` means another owner may still send a terminal result.
/// flight.
#[derive(Debug)]
enum PendingRemoval {
    /// This stop removed the entry and settled the caller.
    Cancelled,
    /// The entry was gone, so another owner may still send a terminal result.
    AlreadyTaken,
}

struct PendingState {
    publish: Arc<AtomicU8>,
    kind: PendingKind,
}

/// The bridge thread's join state across `close` attempts.
enum BridgeJoin {
    Thread(std::thread::JoinHandle<()>),
    /// The blocking join task, shared so a `close` that times out or is dropped mid-await
    /// leaves it for the next `close`; the inner `None` marks a completed join.
    Joining(Arc<tokio::sync::Mutex<Option<JoinHandle<()>>>>),
    Done,
}

/// Who held the channel-0 response handed to `release_stranded_route`.
#[derive(Clone, Copy)]
enum BindOwner {
    /// The response's caller dropped it, or it could not be retained; the bind is unowned.
    Abandoned,
    /// No pending entry matched the response carrying this correlation; a duplicate terminal
    /// for a bind another caller owns must be dropped, a distinct bind reusing the handle must not.
    None { correlation: u64 },
}

/// A route `Goodbye` can arrive after the bind response has woken `open_route`
/// but before it inserts the handle. `publishing` holds handles in that window,
/// and `torn_down` the subset the host has closed, so the insert can refuse a
/// dead route while an unknown or duplicate `Goodbye` stays the idempotent
/// no-op §6.2 defines. Both sets are bounded by the pending-request cap.
#[derive(Default)]
struct BindTracking {
    publishing: HashSet<RouteHandle>,
    torn_down: HashSet<RouteHandle>,
    /// The latest bind the host installed on each channel this generation, kept for the whole
    /// generation and bounded by the channel space. A later bind on the channel must carry a
    /// strictly greater epoch, or a delayed `Goodbye` from the old incarnation would exactly
    /// match and tear down the new route; a response repeating the recorded epoch *and*
    /// correlation is a duplicate terminal and is dropped, even after the route closed.
    channel_history: HashMap<u16, ChannelBind>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ChannelBind {
    epoch: u32,
    /// The correlation whose response delivered the bind.
    correlation: u64,
}

impl BindTracking {
    /// Whether a bind for `handle` delivered by `correlation` may be accepted, and if so
    /// records it. `Ok(false)` is a duplicate of the recorded bind; `Err(())` is a reuse that
    /// does not advance the epoch.
    fn accept(&mut self, handle: RouteHandle, correlation: u64) -> Result<bool, ()> {
        match self.channel_history.get(&handle.channel) {
            Some(prior) if prior.epoch == handle.epoch && prior.correlation == correlation => {
                Ok(false)
            }
            Some(prior) if handle.epoch <= prior.epoch => Err(()),
            _ => {
                self.channel_history.insert(
                    handle.channel,
                    ChannelBind {
                        epoch: handle.epoch,
                        correlation,
                    },
                );
                Ok(true)
            }
        }
    }
}

/// A unary response held for its caller. `_charge` returns the body's bytes to
/// `retained_budget` when the caller consumes or abandons the response.
struct RetainedResponse {
    response: Response,
    _charge: ByteCharge,
}

impl fmt::Debug for RetainedResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.response.fmt(f)
    }
}

type UnaryTerminal = Result<RetainedResponse, CallError>;

enum PendingKind {
    Unary(oneshot::Sender<UnaryTerminal>),
    /// A `host.project.export_page`, whose answer alone may pass the cap of a channel-0 body.
    Page(oneshot::Sender<UnaryTerminal>),
    Stream {
        /// `ResponseStream::next` reads the terminal once each clone of this sender is dropped.
        items: mpsc::Sender<ChargedItem>,
        terminal: oneshot::Sender<Result<(), CallError>>,
        /// Dropping the pending entry cancels its deadline watcher.
        /// The guard covers every settlement path because each path drops the pending entry.
        _settled: DropGuard,
    },
}

struct Inner {
    /// Distinguishes this connection's routes from a reconnected client's; see `ClientRoute`.
    generation: u64,
    /// Highest host `Ping` correlation seen; the host's namespace is monotonic (§8.3).
    ping_watermark: Mutex<u64>,
    daemon_id: [u8; DAEMON_ID_LEN],
    daemon_ver: String,
    closed: AtomicBool,
    retired: AtomicBool,
    cancel: CancellationToken,
    correlations: Mutex<Correlations>,
    admission: Mutex<()>,
    pending: Mutex<HashMap<PendingKey, PendingState>>,
    streams: Mutex<usize>,
    routes: Mutex<HashSet<RouteHandle>>,
    /// Binds delivered to an `open_route` caller but not yet inserted into `routes`,
    /// and among those the ones the host has since closed. Locked after `routes`.
    binds: Mutex<BindTracking>,
    queue_budget: Arc<ByteCounter>,
    /// The client reserves queue capacity for header-only control frames so data traffic cannot starve Pong, Cancel, or Goodbye.
    control_budget: Arc<ByteCounter>,
    /// Reserved for the body of the one frame the reader is decoding. Separate
    /// from `retained_budget` so queue retention can never deny an otherwise
    /// valid inbound frame; see `CLIENT_INBOUND_FRAME_BYTES`.
    _read_budget: Arc<ByteCounter>,
    retained_budget: Arc<ByteCounter>,
    /// Unpolled unary responses. Separate from `retained_budget` so a stream
    /// backlog cannot discard a successfully received unary response.
    unary_budget: Arc<ByteCounter>,
    data_tx: mpsc::Sender<QueuedFrame>,
    control_tx: mpsc::Sender<QueuedFrame>,
    close_lock: tokio::sync::Mutex<()>,
    reader: tokio::sync::Mutex<Option<JoinHandle<()>>>,
    writer: tokio::sync::Mutex<Option<JoinHandle<()>>>,
    /// The ring bridge thread, joined by `join_tasks_until` after the writer and reader.
    /// A join that misses the shutdown deadline leaves its blocking task here so a later
    /// `close` waits on the same join instead of reporting success early.
    bridge: Mutex<BridgeJoin>,
    /// The bridge's poll eventfd. `retire` signals it so a drop-only teardown
    /// does not depend on the writer task being polled again to wake the bridge.
    /// `Weak` so the fd still closes with the writer and bridge, not with `Inner`.
    bridge_wake: Weak<OwnedFd>,
    /// Run once by the next `admit` that reserves a slot, ahead of the insert of its pending entry, with
    /// `admission`, `pending` and `correlations` held. Work that takes one of them, a retirement among it, needs
    /// another thread, which the hook must not join.
    #[cfg(test)]
    after_reserve: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl Inner {
    async fn unary(
        self: &Arc<Self>,
        route: RouteHandle,
        body: Vec<u8>,
        binary: bool,
        deadline: Instant,
        cancellation: Option<CancellationToken>,
    ) -> Result<Response, CallError> {
        let kind = PendingKind::Unary;
        self.unary_of(kind, route, body, binary, deadline, cancellation)
            .await
    }

    async fn unary_of(
        self: &Arc<Self>,
        kind: fn(oneshot::Sender<UnaryTerminal>) -> PendingKind,
        route: RouteHandle,
        body: Vec<u8>,
        binary: bool,
        deadline: Instant,
        cancellation: Option<CancellationToken>,
    ) -> Result<Response, CallError> {
        // A token cancelled before the call must not enqueue anything.
        // Admission must reject pre-cancelled tokens because `select!` runs only after admission.
        // Once writer admission succeeds, the writer may claim the frame despite the biased cancellation `select!`.
        if cancellation
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
        {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "cancelled",
                "request was cancelled",
            ));
        }
        let (tx, rx) = oneshot::channel();
        let (key, publish) = self.admit(route, body, binary, kind(tx), deadline)?;
        let mut guard = UnaryAdmissionGuard::new(Arc::clone(self), key, rx);
        let cancelled = cancellation.unwrap_or_default();
        // The stop branches borrow `rx` after `select!` because `dispatch` removes the pending entry before sending a terminal; a stop in that window must await the authoritative result.
        enum Stopped {
            Terminal(UnaryTerminal),
            Cancelled,
            DeadlineExpired,
        }
        let stopped = tokio::select! {
            biased;
            result = &mut guard.rx => Stopped::Terminal(
                result.unwrap_or_else(|_| Err(retired_error(classify(&publish)))),
            ),
            () = cancelled.cancelled() => Stopped::Cancelled,
            () = tokio::time::sleep_until(deadline) => Stopped::DeadlineExpired,
        };
        let result = match stopped {
            Stopped::Terminal(result) => result,
            Stopped::Cancelled => {
                self.stop_or_take_terminal(
                    key,
                    &mut guard.rx,
                    &publish,
                    "cancelled",
                    "request was cancelled",
                )
                .await
            }
            Stopped::DeadlineExpired => {
                self.stop_or_take_terminal(
                    key,
                    &mut guard.rx,
                    &publish,
                    "deadline_expired",
                    "request deadline expired",
                )
                .await
            }
        };
        guard.disarm();
        // Consuming the response releases its retained charge with `_charge`.
        result.map(|retained| retained.response)
    }

    fn start_stream(
        self: &Arc<Self>,
        route: RouteHandle,
        body: Vec<u8>,
        options: RequestOptions,
    ) -> Result<ResponseStream, CallError> {
        let deadline = request_deadline(options.timeout)?;
        // The client rejects pre-cancelled tokens before admission because the writer can transmit a request before its cancellation watcher starts.
        if options
            .cancellation
            .as_ref()
            .is_some_and(CancellationToken::is_cancelled)
        {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "cancelled",
                "request was cancelled",
            ));
        }
        {
            let mut streams = lock_unpoisoned(&self.streams);
            if *streams >= CLIENT_MAX_LIVE_STREAMS {
                return Err(CallError::local(
                    SendOutcome::NotSent,
                    "stream_capacity",
                    "live stream capacity exhausted",
                ));
            }
            *streams += 1;
        }
        let (item_tx, item_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal_rx) = oneshot::channel();
        let settled = CancellationToken::new();
        let admitted = self.admit(
            route,
            body,
            options.binary,
            PendingKind::Stream {
                items: item_tx,
                terminal: terminal_tx,
                _settled: settled.clone().drop_guard(),
            },
            deadline,
        );
        let (key, _publish) = match admitted {
            Ok(value) => value,
            Err(error) => {
                *lock_unpoisoned(&self.streams) -= 1;
                return Err(error);
            }
        };
        // A default token keeps the cancellation branch available when no cancellation token is supplied.
        let cancel = options.cancellation.unwrap_or_default();
        let weak = Arc::downgrade(self);
        tokio::spawn(async move {
            tokio::select! {
                biased;
                // The client must not cancel a correlation the host may have reused.
                () = settled.cancelled() => {}
                () = cancel.cancelled() => {
                    if let Some(inner) = weak.upgrade() {
                        let _ = inner.cancel_key(key, "cancelled");
                    }
                }
                () = tokio::time::sleep_until(deadline) => {
                    if let Some(inner) = weak.upgrade() {
                        let _ = inner.cancel_key(key, "deadline_expired");
                    }
                }
            }
        });
        Ok(ResponseStream {
            inner: Arc::downgrade(self),
            key,
            correlation: key.corr,
            items: item_rx,
            terminal: terminal_rx,
            finished: false,
        })
    }

    fn admit(
        &self,
        route: RouteHandle,
        body: Vec<u8>,
        binary: bool,
        kind: PendingKind,
        deadline: Instant,
    ) -> Result<(PendingKey, Arc<AtomicU8>), CallError> {
        if self.closed.load(Ordering::Acquire) || self.retired.load(Ordering::Acquire) {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "connection_retired",
                "connection generation is retired",
            ));
        }
        if Instant::now() >= deadline {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "deadline_expired",
                "request deadline expired before admission",
            ));
        }
        let _admission = lock_unpoisoned(&self.admission);
        let mut pending = lock_unpoisoned(&self.pending);
        if self.closed.load(Ordering::Acquire) || self.retired.load(Ordering::Acquire) {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "connection_retired",
                "connection generation is retired",
            ));
        }
        if route
            != (RouteHandle {
                channel: 0,
                epoch: 0,
            })
            && !lock_unpoisoned(&self.routes).contains(&route)
        {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "route_not_live",
                "route is not live on this generation",
            ));
        }
        if Instant::now() >= deadline {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "deadline_expired",
                "request deadline expired before admission",
            ));
        }
        if pending.len() >= CLIENT_MAX_PENDING_REQUESTS {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "pending_capacity",
                "pending request capacity exhausted",
            ));
        }
        let mut correlations = lock_unpoisoned(&self.correlations);
        let Some(corr) = correlations.allocate() else {
            // §8.3: after `u64::MAX` the sender MUST retire the generation and reconnect before another request.
            // `retire` re-enters `admission`, so the guards are released before the call.
            drop(correlations);
            drop(pending);
            drop(_admission);
            self.retire("correlations_exhausted");
            return Err(CallError::local(
                SendOutcome::NotSent,
                "correlations_exhausted",
                "correlation space exhausted after u64::MAX",
            ));
        };
        let key = PendingKey::new(route, corr);
        let publish = Arc::new(AtomicU8::new(QUEUED));
        let frame = match encode_data_frame(
            route,
            corr,
            body,
            binary,
            deadline,
            Arc::clone(&publish),
            &self.queue_budget,
        ) {
            Ok(frame) => frame,
            Err(error) => {
                correlations.restore(corr);
                return Err(error);
            }
        };
        // Reserve inside the locks, ahead of the insert: a full queue gives back the correlation and has no entry to undo.
        // The send stays under `admission` because the host's ingress watermark rejects a correlation below the last one
        // it saw: two admissions must enter the queue in allocation order. It runs after `pending`
        // and `correlations` are released so the writer's waker never fires under those locks.
        let permit = match self.data_tx.try_reserve() {
            Ok(permit) => permit,
            Err(mpsc::error::TrySendError::Full(())) => {
                correlations.restore(corr);
                return Err(CallError::local(
                    SendOutcome::NotSent,
                    "writer_queue_full",
                    "writer data queue is full",
                ));
            }
            Err(mpsc::error::TrySendError::Closed(())) => {
                // The queues close only behind a recorded close, which the check above reads under the
                // same lock (see `WriterTask`), so no writer's end reaches this arm. It answers as one
                // would, with the guards released ahead of `retire` as on exhausted correlations.
                drop(frame);
                drop(correlations);
                drop(pending);
                drop(_admission);
                self.retire("connection_retired");
                return Err(CallError::local(
                    SendOutcome::NotSent,
                    "connection_retired",
                    "connection generation is retired",
                ));
            }
        };
        #[cfg(test)]
        if let Some(hook) = lock_unpoisoned(&self.after_reserve).take() {
            hook();
        }
        pending.insert(
            key,
            PendingState {
                publish: Arc::clone(&publish),
                kind,
            },
        );
        drop(correlations);
        drop(pending);
        permit.send(frame);
        drop(_admission);
        Ok((key, publish))
    }

    /// `stop_or_take_terminal` stops a pending unary request and prefers a terminal that beat the stop.
    ///
    /// `dispatch` removes the pending entry before publishing the terminal, so cancellation or deadline in that window finds nothing to cancel.
    /// When `remove` finds no entry, the caller awaits the terminal instead of returning a local error.
    async fn stop_or_take_terminal(
        &self,
        key: PendingKey,
        rx: &mut oneshot::Receiver<UnaryTerminal>,
        publish: &AtomicU8,
        code: &'static str,
        message: &'static str,
    ) -> UnaryTerminal {
        let stopped = match self.cancel_key(key, code) {
            Ok(PendingRemoval::AlreadyTaken) => {
                return rx
                    .await
                    .unwrap_or_else(|_| Err(retired_error(classify(publish))));
            }
            // `cancel_key` has already settled the channel, so `try_recv` observes its own result.
            Ok(PendingRemoval::Cancelled) => {
                if let Ok(result) = rx.try_recv() {
                    return result;
                }
                None
            }
            Err(error) => Some(error.outcome),
        };
        let outcome = stopped.unwrap_or_else(|| classify(publish));
        Err(CallError::local(outcome, code, message))
    }

    fn cancel_key(&self, key: PendingKey, code: &'static str) -> Result<PendingRemoval, CallError> {
        let state = lock_unpoisoned(&self.pending).remove(&key);
        let Some(state) = state else {
            return Ok(PendingRemoval::AlreadyTaken);
        };
        let outcome = cancel_classification(&state.publish);
        self.finish_pending(state, CallError::local(outcome, code, "request stopped"));
        if outcome == SendOutcome::OutcomeUnknown {
            // Control requests use identity 0/0, but §6.2 permits `Cancel` only for a pending nonzero correlation on a current nonzero route.
            // `cancel_key` preserves `OutcomeUnknown` because the request may already have reached the host.
            // OutcomeUnknown prevents the caller from treating the request as replay-safe.
            if key.channel == 0 {
                return Ok(PendingRemoval::Cancelled);
            }
            // `Cancel` is best-effort cleanup.
            // A failed Cancel enqueue returns an error without changing the request's OutcomeUnknown.
            // A concurrently retired generation can make the Cancel outcome NotSent.
            // Replacing OutcomeUnknown with the Cancel's NotSent outcome would incorrectly mark a possibly delivered request as replay-safe.
            // is replay-safe.
            if let Err(error) = self.send_control(
                FrameType::Cancel,
                pure_header_flags(),
                FrameId {
                    channel: key.channel,
                    epoch: key.epoch,
                    corr: key.corr,
                },
                None,
            ) {
                return Err(CallError::new(outcome, error.code, error.message));
            }
        }
        Ok(PendingRemoval::Cancelled)
    }

    /// `flags` is explicit because `Pong` must echo `Ping` flags exactly, while §6.1 permits any valid priority.
    fn send_control(
        &self,
        ty: FrameType,
        flags: Flags,
        id: FrameId,
        ack: Option<oneshot::Sender<()>>,
    ) -> Result<(), CallError> {
        if self.retired.load(Ordering::Acquire) {
            return Err(retired_error(SendOutcome::NotSent));
        }
        let header = frame_header(ty, flags, id, 0).map_err(|_| {
            CallError::local(
                SendOutcome::NotSent,
                "encode_failed",
                "control encode failed",
            )
        })?;
        // `send_control` uses the reserved pool so ordinary requests cannot prevent control-frame admission.
        // Non-`Cancel` control-capacity exhaustion retires the generation.
        // Cancel is best-effort cleanup; its exhaustion does not retire the generation.
        let exhausted = || {
            if ty != FrameType::Cancel {
                self.retire("control_capacity_exhausted");
            }
            CallError::local(
                SendOutcome::Terminal,
                "control_capacity_exhausted",
                "reserved control admission exhausted",
            )
        };
        // Cleanup traffic admits only up to its own ceilings; the remainder is `Pong`'s.
        let limit = match ty {
            FrameType::Cancel => CLIENT_CANCEL_QUEUE_FRAMES * HEADER_LEN,
            FrameType::Goodbye => CLIENT_CLEANUP_QUEUE_FRAMES * HEADER_LEN,
            _ => CLIENT_CONTROL_QUEUED_BYTES,
        };
        let charge = self
            .control_budget
            .charge_within(HEADER_LEN, limit)
            .ok_or_else(exhausted)?;
        let frame = QueuedFrame {
            header,
            body: Vec::new(),
            charge,
            publish: None,
            ack,
            deadline: Instant::now() + CLIENT_FRAME_TIMEOUT,
            expires: Instant::now() + CLIENT_FRAME_TIMEOUT,
        };
        if self.control_tx.try_send(frame).is_err() {
            return Err(exhausted());
        }
        Ok(())
    }

    async fn send_control_wait(
        &self,
        ty: FrameType,
        id: FrameId,
        deadline: Instant,
    ) -> Result<(), ClientError> {
        let (tx, rx) = oneshot::channel();
        self.send_control(ty, pure_header_flags(), id, Some(tx))
            .map_err(|_| {
                ClientError::new(
                    "control_capacity_exhausted",
                    "client control admission failed",
                )
            })?;
        timeout_at(deadline, rx)
            .await
            .map_err(|_| ClientError::new("shutdown_timeout", "client shutdown timed out"))?
            .map_err(|_| ClientError::new("connection_retired", "connection retired"))
    }

    /// Whether `header` opens the answer to a `host.project.export_page` that a caller waits for.
    fn awaits_page(&self, header: &EnvelopeHeader) -> bool {
        let key = PendingKey {
            channel: header.channel,
            epoch: header.epoch,
            corr: header.corr,
        };
        let pending = lock_unpoisoned(&self.pending);
        let kind = pending.get(&key).map(|state| &state.kind);
        header.ty == FrameType::Response && matches!(kind, Some(PendingKind::Page(_)))
    }

    fn dispatch(self: &Arc<Self>, header: EnvelopeHeader, body: Vec<u8>, charge: ByteCharge) {
        match header.ty {
            FrameType::Ping => {
                // §8.3: the host's Ping correlations are a monotonic no-reuse namespace of
                // their own; a repeat or a step backwards is a protocol violation.
                {
                    let mut watermark = lock_unpoisoned(&self.ping_watermark);
                    if header.corr <= *watermark {
                        drop(watermark);
                        drop(charge);
                        self.retire("protocol_violation");
                        return;
                    }
                    *watermark = header.corr;
                }
                // `Pong` echoes `Ping` flags exactly.
                let _ = self.send_control(
                    FrameType::Pong,
                    header.flags,
                    FrameId::control(header.corr),
                    None,
                );
            }
            FrameType::Goodbye if header.channel == 0 => self.retire("connection_goodbye"),
            FrameType::Goodbye => {
                let route = RouteHandle {
                    channel: header.channel,
                    epoch: header.epoch,
                };
                self.settle_route_from_host(route);
            }
            FrameType::Push => {}
            FrameType::Response | FrameType::Error | FrameType::StreamEnd => {
                // A malformed `Error` body is structurally illegal (§6.2) and closes the generation whether or not a correlation matches.
                let host_error = if header.ty == FrameType::Error {
                    match CallError::host_terminal(
                        &body,
                        (header.channel == 0).then_some(crate::control::MAX_CONTROL_DEPTH),
                    ) {
                        Some(error) => Some(error),
                        None => {
                            drop(charge);
                            let key = PendingKey {
                                channel: header.channel,
                                epoch: header.epoch,
                                corr: header.corr,
                            };
                            // The matching entry is taken first so `retire` cannot settle it
                            // under a generic code, and `retire` runs before the caller wakes
                            // so a woken task cannot admit new work after the violation.
                            let state = lock_unpoisoned(&self.pending).remove(&key);
                            self.retire("protocol_violation");
                            if let Some(state) = state {
                                self.finish_pending(
                                    state,
                                    CallError::local(
                                        SendOutcome::OutcomeUnknown,
                                        "protocol_violation",
                                        "host sent a malformed error body",
                                    ),
                                );
                            }
                            return;
                        }
                    }
                } else {
                    None
                };
                let key = PendingKey {
                    channel: header.channel,
                    epoch: header.epoch,
                    corr: header.corr,
                };
                let state = lock_unpoisoned(&self.pending).remove(&key);
                let Some(state) = state else {
                    // A `Response` on identity 0/0 can carry a route bound for an `open_route` caller that dropped or timed out.
                    // An abandoned `open_route` on identity 0/0 cannot withdraw its bind because §6.2 permits no `Cancel`.
                    if header.ty == FrameType::Response && header.channel == 0 {
                        drop(charge);
                        self.release_stranded_route(
                            &body,
                            BindOwner::None {
                                correlation: header.corr,
                            },
                        );
                    }
                    return;
                };
                match state.kind {
                    PendingKind::Unary(tx) | PendingKind::Page(tx) => {
                        let result = match header.ty {
                            FrameType::Response => {
                                // A matched bind is checked against the route cache before it is
                                // retained or released: §6.2 permits a channel to be reused only
                                // after its prior route is cleaned up, so any live or in-flight
                                // route on the same channel, at any epoch, is a protocol violation.
                                let bound =
                                    if header.channel == 0 && header.len <= MAX_CONTROL_BODY_LEN {
                                        parse_route_open(&body).ok()
                                    } else {
                                        None
                                    };
                                if let Some(handle) = bound
                                    && {
                                        // `routes` before `binds`, matching `open_route`.
                                        let routes = lock_unpoisoned(&self.routes);
                                        let binds = lock_unpoisoned(&self.binds);
                                        let same_channel =
                                            |route: &RouteHandle| route.channel == handle.channel;
                                        // A handle whose earlier bind was torn down before its
                                        // opener resumed still has one marker outstanding; a reuse
                                        // would let two openers share it. A reused channel must
                                        // advance its epoch past every earlier bind on it; a matched
                                        // response has a pending entry, so it is never a duplicate.
                                        let mut binds = binds;
                                        routes.iter().any(same_channel)
                                            || binds.publishing.iter().any(same_channel)
                                            || binds.torn_down.contains(&handle)
                                            || !matches!(
                                                binds.accept(handle, header.corr),
                                                Ok(true)
                                            )
                                    }
                                {
                                    drop(charge);
                                    self.retire("invalid_route_response");
                                    return;
                                }
                                // The response is retained until the caller polls it, so its bytes
                                // move from the read reservation to the retained budget; a caller that
                                // never polls cannot hold more than `CLIENT_RETAINED_RESPONSE_BYTES`.
                                match self.unary_budget.charge(body.len()) {
                                    Some(retained) => {
                                        // The bind is now in flight to its caller; a route `Goodbye`
                                        // that lands before the insert must be remembered. The
                                        // channel scan above makes this insert's failure unreachable.
                                        if let Some(handle) = bound {
                                            lock_unpoisoned(&self.binds).publishing.insert(handle);
                                        }
                                        Ok(RetainedResponse {
                                            response: Response {
                                                body,
                                                binary: header.flags.is_binary(),
                                            },
                                            _charge: retained,
                                        })
                                    }
                                    None => {
                                        // The body is discarded, so a route the host bound for this caller can only be released here.
                                        if header.channel == 0 {
                                            self.release_stranded_route(
                                                &body,
                                                BindOwner::Abandoned,
                                            );
                                        }
                                        Err(CallError::local(
                                            // The reader observed the host's terminal; only the local copy is lost, so a retry would duplicate a completed operation.
                                            SendOutcome::Terminal,
                                            "response_retention_exhausted",
                                            "retained response capacity exhausted",
                                        ))
                                    }
                                }
                            }
                            FrameType::Error => Err(host_error.expect("validated above")),
                            FrameType::StreamEnd => Err(CallError::local(
                                SendOutcome::Terminal,
                                "unexpected_stream",
                                "unary request received stream terminal",
                            )),
                            _ => unreachable!(),
                        };
                        drop(charge);
                        // A receiver dropped between `pending.remove(&key)` and `tx.send(result)` strands a successful bind exactly like an absent pending entry.
                        if let Err(Ok(retained)) = tx.send(result)
                            && header.channel == 0
                        {
                            self.release_stranded_route(
                                &retained.response.body,
                                BindOwner::Abandoned,
                            );
                        }
                    }
                    PendingKind::Stream { terminal, .. } => {
                        drop(charge);
                        // Direct settlement retires the deadline watcher without calling `finish_pending`.
                        // `PendingKind::Stream::_settled`.
                        let terminal_result = match header.ty {
                            FrameType::StreamEnd => Ok(()),
                            FrameType::Error => Err(host_error.expect("validated above")),
                            FrameType::Response => Err(CallError::local(
                                SendOutcome::Terminal,
                                "unexpected_response",
                                "stream received unary response terminal",
                            )),
                            _ => unreachable!(),
                        };
                        let _ = terminal.send(terminal_result);
                        self.release_stream();
                    }
                }
            }
            FrameType::StreamData => {
                let key = PendingKey {
                    channel: header.channel,
                    epoch: header.epoch,
                    corr: header.corr,
                };
                let mut pending = lock_unpoisoned(&self.pending);
                let Some(state) = pending.get_mut(&key) else {
                    return;
                };
                match &mut state.kind {
                    PendingKind::Unary(_) | PendingKind::Page(_) => {
                        let state = pending.remove(&key).expect("entry exists");
                        drop(pending);
                        self.finish_pending(
                            state,
                            CallError::local(
                                // The best-effort `Cancel` may leave the run executing or committing.
                                // `Terminal` would suppress OutcomeUnknown recovery.
                                // The frame handler does not drain stream frames for a unary correlation.
                                // A unary correlation has no legal stream frames.
                                // Stream frames are invalid for unary correlations.
                                SendOutcome::OutcomeUnknown,
                                "unexpected_stream",
                                "unary request received stream data",
                            ),
                        );
                        let _ = self.send_control(
                            FrameType::Cancel,
                            pure_header_flags(),
                            FrameId {
                                channel: key.channel,
                                epoch: key.epoch,
                                corr: key.corr,
                            },
                            None,
                        );
                    }
                    PendingKind::Stream { items, .. } => {
                        // The stream queue charges retained bytes against the queue budget so held items cannot exhaust the reader's frame reservation.
                        // The stream handler treats retention-budget exhaustion as stream saturation.
                        // The stream handler cancels the saturated stream without advancing its generation.
                        // the generation.
                        let retained = self.retained_budget.charge(body.len());
                        let item = retained.map(|retained| ChargedItem {
                            body,
                            binary: header.flags.is_binary(),
                            _charge: retained,
                        });
                        // The reader releases the read reservation when bytes are retained or discarded.
                        drop(charge);
                        // Reserve under the lock, send after releasing it: `send` runs the consumer's waker.
                        let items = items.clone();
                        let permit =
                            item.and_then(|item| items.try_reserve().ok().map(|p| (p, item)));
                        if let Some((permit, item)) = permit {
                            drop(pending);
                            permit.send(item);
                        } else {
                            let state = pending.remove(&key).expect("entry exists");
                            drop(pending);
                            self.finish_pending(
                                state,
                                CallError::local(
                                    // The handler uses `OutcomeUnknown` because local overflow occurs after sending the request.
                                    // The handler observed no terminal frame.
                                    // The best-effort `Cancel` may not reach the host.
                                    // The run may still be committing.
                                    // `Terminal` would falsely claim authoritative settlement.
                                    SendOutcome::OutcomeUnknown,
                                    "stream_saturated",
                                    "stream consumer queue saturated",
                                ),
                            );
                            let _ = self.send_control(
                                FrameType::Cancel,
                                pure_header_flags(),
                                FrameId {
                                    channel: key.channel,
                                    epoch: key.epoch,
                                    corr: key.corr,
                                },
                                None,
                            );
                        }
                    }
                }
            }
            _ => self.retire("protocol_violation"),
        }
    }

    /// `release_stranded_route` releases a late route bind that no caller can own.
    ///
    /// The handler sends a best-effort route `Goodbye` for a successful bind that no caller can cache.
    /// The handler closes the connection only when it cannot queue the route `Goodbye`.
    /// The handler does not send `Goodbye` when the body names no route.
    ///
    /// A cached bind belongs to the caller that received it.
    /// The handler does not treat a duplicate terminal for a cached bind as stranded.
    /// Sending `Goodbye` would close a route still in use.
    fn release_stranded_route(&self, body: &[u8], owner: BindOwner) {
        // §7.1: every channel-0 body is a tagged JSON object within the control nesting
        // bound; a violation is structural whether or not a caller was waiting for it.
        if !is_tagged_control_body(body)
            || serde_json::from_slice::<Value>(body)
                .is_ok_and(|value| exceeds_control_depth(&value))
            || !control_recognized_keys_are_unique(body)
        {
            self.retire("protocol_violation");
            return;
        }
        let route = match parse_route_open(body) {
            Ok(route) => route,
            Err(_) => {
                // A body tagged `route.open` with no usable handle names a route the host installed
                // but the client can never close; only the generation's teardown releases it.
                if names_route_open(body) {
                    self.retire("invalid_route_response");
                }
                return;
            }
        };
        {
            // `routes` is taken before `binds`, matching `open_route`.
            let routes = lock_unpoisoned(&self.routes);
            let mut binds = lock_unpoisoned(&self.binds);
            match owner {
                BindOwner::None { correlation } => match binds.accept(route, correlation) {
                    // A repeat of the recorded bind is a duplicate terminal and is dropped
                    // (§6.2), whether the route is live, publishing, or already closed.
                    Ok(false) => return,
                    // The host installed a new route on this channel. Any live or in-flight
                    // route there was replaced without cleanup, so the retained handle can no
                    // longer be trusted; otherwise the stranded bind is released below.
                    Ok(true) => {
                        let same_channel = |other: &RouteHandle| other.channel == route.channel;
                        if routes.iter().any(same_channel)
                            || binds.publishing.iter().any(same_channel)
                        {
                            drop(binds);
                            drop(routes);
                            self.retire("invalid_route_response");
                            return;
                        }
                    }
                    // A reuse that does not advance the epoch would let a delayed `Goodbye`
                    // for the old incarnation match the new route.
                    Err(()) => {
                        drop(binds);
                        drop(routes);
                        self.retire("invalid_route_response");
                        return;
                    }
                },
                // The response's own caller is gone, so its tracking ends here. The bind was
                // already recorded when it was delivered or when retention refused it.
                BindOwner::Abandoned => {
                    if routes.contains(&route) {
                        return;
                    }
                    binds.publishing.remove(&route);
                    binds.torn_down.remove(&route);
                }
            }
        }
        if self
            .send_control(
                FrameType::Goodbye,
                pure_header_flags(),
                FrameId::routed(route, 0),
                None,
            )
            .is_err()
        {
            self.retire("stranded_route_cleanup_failed");
        }
    }

    fn finish_pending(&self, state: PendingState, error: CallError) {
        match state.kind {
            PendingKind::Unary(tx) | PendingKind::Page(tx) => {
                let _ = tx.send(Err(error));
            }
            PendingKind::Stream { terminal, .. } => {
                let _ = terminal.send(Err(error));
                // Dropping `state` retires the deadline watcher.
                // see `PendingKind::Stream::_settled`.
                self.release_stream();
            }
        }
    }

    fn release_stream(&self) {
        let mut streams = lock_unpoisoned(&self.streams);
        *streams = streams.saturating_sub(1);
    }

    ///
    /// The route settlement sends no per-correlation `Cancel`.
    /// `settle_all` also sends no `Cancel` frames.
    /// reason.
    fn settle_route(&self, route: RouteHandle) -> bool {
        self.settle_route_inner(route, false)
    }

    /// A host route `Goodbye` for a bind that was delivered but not yet published is
    /// remembered so `open_route` cannot publish the dead handle; any other unmatched
    /// `Goodbye` is the idempotent no-op §6.2 defines.
    fn settle_route_from_host(&self, route: RouteHandle) {
        self.settle_route_inner(route, true);
    }

    fn settle_route_inner(&self, route: RouteHandle, remember_unmatched: bool) -> bool {
        let pending = {
            let _admission = lock_unpoisoned(&self.admission);
            let mut pending = lock_unpoisoned(&self.pending);
            let mut routes = lock_unpoisoned(&self.routes);
            if !routes.remove(&route) {
                if remember_unmatched {
                    let mut binds = lock_unpoisoned(&self.binds);
                    if binds.publishing.remove(&route) {
                        binds.torn_down.insert(route);
                    }
                }
                return false;
            }
            drop(routes);
            let keys: Vec<_> = pending
                .keys()
                .copied()
                .filter(|key| key.route() == route)
                .collect();
            keys.into_iter()
                .filter_map(|key| pending.remove(&key).map(|state| (key, state)))
                .collect::<Vec<_>>()
        };
        for (_key, state) in pending {
            let outcome = cancel_classification(&state.publish);
            self.finish_pending(
                state,
                CallError::local(outcome, "route_gone", "request stopped"),
            );
        }
        true
    }

    fn settle_all(&self, code: &'static str) {
        let pending = {
            let _admission = lock_unpoisoned(&self.admission);
            std::mem::take(&mut *lock_unpoisoned(&self.pending))
        };
        for (_, state) in pending {
            let outcome = cancel_classification(&state.publish);
            self.finish_pending(
                state,
                CallError::local(outcome, code, "connection generation closed"),
            );
        }
    }

    /// Flips `closed` inside the admission and route critical sections and runs
    /// `transition` there. `admit` checks `closed` under `admission` before it
    /// enqueues, and `open_route` checks it under `routes` before it inserts, so
    /// no request is queued and no handle is published after this returns.
    /// Returns the previous `closed` value.
    fn mark_closed(&self, transition: impl FnOnce(&mut HashSet<RouteHandle>)) -> bool {
        let _admission = lock_unpoisoned(&self.admission);
        let mut routes = lock_unpoisoned(&self.routes);
        let already = self.closed.swap(true, Ordering::AcqRel);
        transition(&mut routes);
        if !already {
            *lock_unpoisoned(&self.binds) = BindTracking::default();
        }
        already
    }

    fn retire(&self, code: &'static str) {
        // The retirement latch and the route cache clear share the closed transition.
        let mut first = false;
        self.mark_closed(|routes| {
            first = !self.retired.swap(true, Ordering::AcqRel);
            if first {
                routes.clear();
            }
        });
        if !first {
            return;
        }
        self.settle_all(code);
        self.cancel.cancel();
        if let Some(wake) = self.bridge_wake.upgrade() {
            signal_eventfd(&wake);
        }
    }

    async fn join_tasks_until(&self, deadline: Instant) -> bool {
        let mut within_deadline = true;
        // The shared deadline bounds total shutdown time across all tasks.
        // A `yield_now` loop re-queues itself every iteration.
        // A `yield_now` loop spins the worker for the whole shutdown budget.
        // The handle stays in its slot while awaited so a cancelled `close()`
        // leaves it for the next `close()` to join instead of detaching the task.
        for slot in [&self.writer, &self.reader] {
            let mut slot = slot.lock().await;
            let Some(task) = slot.as_mut() else {
                continue;
            };
            if tokio::time::timeout_at(deadline, &mut *task).await.is_err() {
                within_deadline = false;
                // `abort` only schedules cancellation; a task in non-yielding work finishes
                // that work first. The aborted handle stays in its slot so a later `close`
                // joins it under its own deadline instead of blocking this one past it.
                task.abort();
                continue;
            }
            *slot = None;
        }
        // The bridge exits on its own once cancelled: the writer's dropped
        // `RingWriteSender` wakes its poll (every park, including one on the
        // capacity doorbell, watches that eventfd) and the reader's dropped
        // receiver fails its `blocking_send`. Joining it here keeps the setup
        // socket and mappings from outliving a successful `close`.
        // The join task lives in the slot while it is awaited, so a `close` future dropped
        // mid-await leaves the next `close` waiting on the same join rather than on nothing.
        let join = {
            let mut slot = lock_unpoisoned(&self.bridge);
            if let BridgeJoin::Thread(bridge) = std::mem::replace(&mut *slot, BridgeJoin::Done) {
                *slot = BridgeJoin::Joining(Arc::new(tokio::sync::Mutex::new(Some(
                    tokio::task::spawn_blocking(move || {
                        let _ = bridge.join();
                    }),
                ))));
            }
            match &*slot {
                BridgeJoin::Done => return within_deadline,
                BridgeJoin::Joining(join) => Arc::clone(join),
                BridgeJoin::Thread(_) => unreachable!("replaced above"),
            }
        };
        let joined = tokio::time::timeout_at(deadline, async {
            let mut task = join.lock().await;
            if let Some(handle) = task.as_mut() {
                let _ = handle.await;
                *task = None;
            }
        })
        .await;
        if joined.is_err() {
            within_deadline = false;
        } else {
            *lock_unpoisoned(&self.bridge) = BridgeJoin::Done;
        }
        within_deadline
    }
}

/// Owns the terminal receiver so a caller dropped after delivery still releases what it never claimed.
struct UnaryAdmissionGuard {
    inner: Arc<Inner>,
    key: PendingKey,
    rx: oneshot::Receiver<UnaryTerminal>,
    armed: bool,
}

impl UnaryAdmissionGuard {
    const fn new(inner: Arc<Inner>, key: PendingKey, rx: oneshot::Receiver<UnaryTerminal>) -> Self {
        Self {
            inner,
            key,
            rx,
            armed: true,
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for UnaryAdmissionGuard {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        // `AlreadyTaken` means `dispatch` delivered a terminal this caller never polled.
        // A channel-0 success sitting in `rx` is a route bind nobody owns, so it is released like an unmatched one.
        if matches!(
            self.inner.cancel_key(self.key, "caller_dropped"),
            Ok(PendingRemoval::AlreadyTaken)
        ) && self.key.channel == 0
        {
            // `close` makes a concurrent `tx.send` fail and hand the value back to `dispatch`, which releases it; a value already sent is still readable here.
            self.rx.close();
            if let Ok(Ok(retained)) = self.rx.try_recv() {
                self.inner
                    .release_stranded_route(&retained.response.body, BindOwner::Abandoned);
            }
        }
    }
}

struct Correlations {
    next: Option<u64>,
}

impl Correlations {
    const fn new(first: u64) -> Self {
        Self { next: Some(first) }
    }

    fn allocate(&mut self) -> Option<u64> {
        let current = self.next?;
        self.next = current.checked_add(1);
        Some(current)
    }

    fn restore(&mut self, correlation: u64) {
        if self.next == correlation.checked_add(1)
            || (correlation == u64::MAX && self.next.is_none())
        {
            self.next = Some(correlation);
        }
    }
}

struct ByteCounter {
    cap: usize,
    used: Mutex<usize>,
    wake: Mutex<Option<Weak<OwnedFd>>>,
    /// Set while the bridge thread is parked waiting for this budget.
    /// A release signals the wake fd only then, avoiding a syscall when no
    /// thread waits.
    parked: AtomicBool,
}

impl ByteCounter {
    const fn new(cap: usize) -> Self {
        Self {
            cap,
            used: Mutex::new(0),
            wake: Mutex::new(None),
            parked: AtomicBool::new(false),
        }
    }

    fn charge(self: &Arc<Self>, bytes: usize) -> Option<ByteCharge> {
        self.charge_within(bytes, self.cap)
    }

    /// Charges `bytes` only if the total stays at or below `limit`, a ceiling at or below
    /// `cap` that lets one class of caller leave headroom for another.
    fn charge_within(self: &Arc<Self>, bytes: usize, limit: usize) -> Option<ByteCharge> {
        let mut used = lock_unpoisoned(&self.used);
        let next = used.checked_add(bytes)?;
        if next > self.cap.min(limit) {
            return None;
        }
        *used = next;
        Some(ByteCharge {
            owner: Arc::downgrade(self),
            bytes,
        })
    }

    const fn capacity(&self) -> usize {
        self.cap
    }

    fn set_wake(&self, wake: &Arc<OwnedFd>) {
        *lock_unpoisoned(&self.wake) = Some(Arc::downgrade(wake));
    }

    #[cfg(test)]
    fn used(&self) -> usize {
        *lock_unpoisoned(&self.used)
    }
}

struct ByteCharge {
    owner: Weak<ByteCounter>,
    bytes: usize,
}

impl ByteCharge {
    /// A zero-byte charge for bodiless frames. Holding one keeps every
    /// inbound frame's accounting uniform: an absent charge never reaches
    /// `dispatch`, so "no charge" cannot be misread as an exhausted budget.
    #[cfg(test)]
    const fn none() -> Self {
        Self {
            owner: Weak::new(),
            bytes: 0,
        }
    }
}

impl Drop for ByteCharge {
    fn drop(&mut self) {
        if let Some(owner) = self.owner.upgrade() {
            {
                let mut used = lock_unpoisoned(&owner.used);
                *used = used.saturating_sub(self.bytes);
            }
            // Read `parked` only after releasing `used`; the waiter sets it before its
            // final `charge` under the same lock, which rules out a lost wake.
            if owner.parked.load(Ordering::SeqCst)
                && let Some(wake) = lock_unpoisoned(&owner.wake)
                    .as_ref()
                    .and_then(Weak::upgrade)
            {
                signal_eventfd(&wake);
            }
        }
    }
}

struct ChargedItem {
    body: Vec<u8>,
    binary: bool,
    /// account for.
    _charge: ByteCharge,
}

impl ChargedItem {
    fn into_public(self) -> StreamItem {
        StreamItem {
            body: self.body,
            binary: self.binary,
        }
    }
}

struct QueuedFrame {
    header: EnvelopeHeader,
    body: Vec<u8>,
    charge: ByteCharge,
    publish: Option<Arc<AtomicU8>>,
    ack: Option<oneshot::Sender<()>>,
    /// The ring write uses a connection-scoped deadline, not the caller's
    /// request deadline. Expiry here retires the whole generation, so a
    /// request-scoped value would let one short request fail every other
    /// in-flight request; the request's own deadline watcher settles that
    /// single caller.
    deadline: Instant,
    /// The operation's own absolute deadline. Publication is refused once it
    /// passes so a request cannot execute after its caller was told it expired;
    /// that refusal is a zero-byte failure for this frame alone and never
    /// retires the generation. Control frames use `deadline`.
    expires: Instant,
}

/// How the bridge disposed of one frame without a transport failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Publication {
    Published,
    /// The frame was cancelled or settled while it waited in the channel; nothing was written.
    Skipped,
    /// The operation deadline passed before commit; nothing was published and the generation stays live.
    Expired,
}

struct RingWrite {
    header: EnvelopeHeader,
    body: Vec<u8>,
    /// `min(expires, deadline)`: the bridge neither waits for capacity nor commits past it.
    commit_by: StdInstant,
    /// The bridge moves this `HANDED` → `WRITING` before the first ring attempt and back to
    /// `QUEUED` before it reports a zero-byte failure, so a cancellation that observes either
    /// classifies the request `NotSent`.
    publish: Option<Arc<AtomicU8>>,
    completed: oneshot::Sender<Result<Publication, SendFailure>>,
    deadline: StdInstant,
}

struct RingWriteSender {
    tx: std::sync::mpsc::SyncSender<RingWrite>,
    /// Header-only controls (`Pong`, `Cancel`, `Goodbye`) travel on their own lane so the
    /// bridge attempts them before a data backlog; a `Pong` stuck behind capacity-blocked
    /// data would let the host's pong deadline invalidate a healthy client.
    control_tx: std::sync::mpsc::SyncSender<RingWrite>,
    wake: Arc<OwnedFd>,
}

impl RingWriteSender {
    fn try_send(&self, write: RingWrite) -> Result<(), std::sync::mpsc::TrySendError<RingWrite>> {
        self.tx.try_send(write)?;
        signal_eventfd(&self.wake);
        Ok(())
    }

    fn try_send_control(
        &self,
        write: RingWrite,
    ) -> Result<(), std::sync::mpsc::TrySendError<RingWrite>> {
        self.control_tx.try_send(write)?;
        signal_eventfd(&self.wake);
        Ok(())
    }
}

impl Drop for RingWriteSender {
    fn drop(&mut self) {
        signal_eventfd(&self.wake);
    }
}

type RingFrameReceiver = mpsc::Receiver<(EnvelopeHeader, Vec<u8>, ByteCharge)>;

/// The mapped ring cannot express host death: a host that exits without a
/// Goodbye leaves its rings looking merely idle, so the setup socket is the
/// only liveness signal. `MSG_PEEK` keeps the probe side-effect free.
fn setup_peer_closed(stream: &StdUnixStream) -> bool {
    use std::os::fd::AsFd;
    let mut probe = [0u8; 1];
    match rustix::net::recv(
        stream.as_fd(),
        &mut probe,
        rustix::net::RecvFlags::PEEK | rustix::net::RecvFlags::DONTWAIT,
    ) {
        Ok(_) => true,
        Err(rustix::io::Errno::AGAIN) | Err(rustix::io::Errno::INTR) => false,
        Err(_) => true,
    }
}

fn signal_eventfd(fd: &OwnedFd) {
    let _ = rustix::io::write(fd, &1u64.to_ne_bytes());
}

fn drain_eventfd(fd: &OwnedFd) {
    let mut value = [0u8; size_of::<u64>()];
    let _ = rustix::io::read(fd, &mut value);
}

/// Holds the client between the grant of its rings and their activation until the file that
/// `EIDNARA_ACTIVATION_GATE` names is read to its end.
#[cfg(feature = "test-support")]
fn activation_gate() {
    if let Some(gate) = std::env::var_os("EIDNARA_ACTIVATION_GATE") {
        let _ = std::fs::read(gate);
    }
}

/// One attached ring bridge. The thread is parked until `setup` delivers the
/// committed setup socket, so attachment completes before activation commits.
struct RingBridge {
    write: RingWriteSender,
    read: RingFrameReceiver,
    setup: oneshot::Sender<StdUnixStream>,
    thread: std::thread::JoinHandle<()>,
}

/// Test hooks the bridge thread runs at fixed points. Keying each hook by the bridge's wake
/// eventfd keeps concurrent bridge tests in one process from taking each other's hook.
#[cfg(test)]
mod bridge_hooks {
    use std::os::fd::{AsRawFd, OwnedFd, RawFd};
    use std::sync::Mutex;

    type Hook = Box<dyn FnOnce() + Send>;

    static BEFORE_CAPACITY_ARM: Mutex<Vec<(RawFd, Hook)>> = Mutex::new(Vec::new());

    /// Runs `hook` once on the bridge whose wake eventfd is `wake`, immediately before that
    /// bridge's next `arm_capacity_wait`.
    pub(super) fn install_before_capacity_arm(
        wake: &OwnedFd,
        hook: impl FnOnce() + Send + 'static,
    ) {
        super::lock_unpoisoned(&BEFORE_CAPACITY_ARM).push((wake.as_raw_fd(), Box::new(hook)));
    }

    pub(super) fn before_capacity_arm(wake: &OwnedFd) {
        let hook = {
            let mut pending = super::lock_unpoisoned(&BEFORE_CAPACITY_ARM);
            pending
                .iter()
                .position(|(key, _)| *key == wake.as_raw_fd())
                .map(|index| pending.swap_remove(index).1)
        };
        if let Some(hook) = hook {
            hook();
        }
    }
}

struct LaneRound {
    /// True when an occupied lane publishes a frame or reports `Publication::Expired`.
    resolved: bool,
    failed: bool,
}

fn attempt_pending_writes(
    endpoint: &crate::ring_transport::RingClientEndpoint,
    lanes: [&mut Option<RingWrite>; 2],
) -> LaneRound {
    let mut round = LaneRound {
        resolved: false,
        failed: false,
    };
    for lane in lanes {
        let Some(write) = lane.as_ref() else {
            continue;
        };
        let attempt = endpoint.try_send_bounded(write.header, &write.body, write.commit_by);
        let outcome = match attempt {
            Ok(TrySend::Published) => Ok(Publication::Published),
            // An exhausted ring leaves the write queued while its commit deadline holds.
            Ok(TrySend::Exhausted) if StdInstant::now() < write.commit_by => continue,
            Ok(TrySend::Exhausted) => Err(SendFailure::Deadline),
            Err(failure) => Err(failure),
        };
        let write = lane.take().expect("lane holds the attempted write");
        // A commit deadline expiring before the frame deadline resolves only this write as
        // `Publication::Expired`.
        let result = match outcome {
            Err(SendFailure::Deadline) if StdInstant::now() < write.deadline => {
                Ok(Publication::Expired)
            }
            other => other,
        };
        if matches!(
            result,
            Ok(Publication::Expired) | Err(SendFailure::Deadline | SendFailure::Unreserved)
        ) && let Some(state) = &write.publish
        {
            // Zero bytes were published; the state is restored before the outcome is
            // observable so a concurrent stop classifies `NotSent`.
            let _ = state.compare_exchange(WRITING, QUEUED, Ordering::AcqRel, Ordering::Acquire);
        }
        round.failed = result.is_err();
        let _ = write.completed.send(result);
        if round.failed {
            return round;
        }
        round.resolved = true;
    }
    round
}

async fn start_ring_bridge(
    descriptor: serde_json::Value,
    descriptors: [OwnedFd; crate::setup_socket::RING_DESCRIPTOR_COUNT],
    cancel: CancellationToken,
    read_budget: Arc<ByteCounter>,
    ready_deadline: Instant,
) -> Result<RingBridge, ClientError> {
    let (write_tx, write_rx) = std::sync::mpsc::sync_channel::<RingWrite>(CLIENT_DATA_QUEUE_FRAMES);
    let (control_write_tx, control_write_rx) =
        std::sync::mpsc::sync_channel::<RingWrite>(CLIENT_CONTROL_QUEUE_FRAMES);
    let wake_fd = Arc::new(
        rustix::event::eventfd(
            0,
            rustix::event::EventfdFlags::CLOEXEC | rustix::event::EventfdFlags::NONBLOCK,
        )
        .map_err(|_| ClientError::new("setup_failed", "shared-memory setup failed"))?,
    );
    let worker_wake = Arc::clone(&wake_fd);
    read_budget.set_wake(&wake_fd);
    let (read_tx, read_rx) = mpsc::channel(CLIENT_DATA_QUEUE_FRAMES);
    let (ready_tx, ready_rx) = oneshot::channel::<Result<(), ()>>();
    let (setup_tx, setup_rx) = oneshot::channel::<StdUnixStream>();
    let thread = std::thread::Builder::new()
        .name("host-ring-client".to_owned())
        .spawn(move || {
            let endpoint = crate::ring_transport::RingClientEndpoint::attach_with_descriptors(
                &descriptor,
                descriptors,
            );
            let Ok(endpoint) = endpoint else {
                let _ = ready_tx.send(Err(()));
                return;
            };
            let Ok(data_ready) = endpoint.from_host.duplicate_data_ready() else {
                let _ = ready_tx.send(Err(()));
                return;
            };
            let Ok(capacity_ready) = endpoint.to_host.duplicate_capacity_ready() else {
                let _ = ready_tx.send(Err(()));
                return;
            };
            if ready_tx.send(Ok(())).is_err() {
                return;
            }
            // A dropped sender means activation never committed; the rings are released with the thread.
            let Ok(mut setup) = setup_rx.blocking_recv() else {
                return;
            };
            // A half-close or a post-setup write makes the setup socket readable
            // with no `HUP`; `setup_peer_closed` treats both as teardown, so the
            // idle poll watches `IN` alongside `HUP | ERR`.
            let setup_events = rustix::event::PollFlags::IN
                | rustix::event::PollFlags::HUP
                | rustix::event::PollFlags::ERR;
            // A write whose inventory is exhausted stays here across loop iterations and
            // retries when the host returns capacity; inbound frames keep draining meanwhile.
            // Controls have their own slot and are attempted first because their reserve is
            // independent of the ordinary classes a data backlog exhausts.
            let mut pending_control: Option<RingWrite> = None;
            let mut pending_data: Option<RingWrite> = None;
            while !cancel.is_cancelled() {
                let mut disconnected = false;
                for (slot, rx) in [
                    (&mut pending_control, &control_write_rx),
                    (&mut pending_data, &write_rx),
                ] {
                    if slot.is_some() {
                        continue;
                    }
                    match rx.try_recv() {
                        Ok(write) => {
                            if write
                                .publish
                                .as_ref()
                                .is_some_and(|state| !claim_for_publish(state))
                            {
                                let _ = write.completed.send(Ok(Publication::Skipped));
                            } else {
                                *slot = Some(write);
                            }
                        }
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => disconnected = true,
                        Err(std::sync::mpsc::TryRecvError::Empty) => {}
                    }
                }
                if disconnected {
                    break;
                }
                let round =
                    attempt_pending_writes(&endpoint, [&mut pending_control, &mut pending_data]);
                if round.failed {
                    break;
                }
                let wrote = round.resolved;
                // `endpoint.try_recv_with` advances the ring's consumed cursor,
                // so refusing a charge would discard a valid response. Waiting
                // is backpressure against `ring_reader_loop`, which releases
                // each queued charge as it drains; cancellation ends the wait.
                // Frames wider than `read_budget.capacity()` cannot be admitted
                // by any drain, so they refuse without waiting.
                let charge = |bytes: usize| {
                    if bytes > read_budget.capacity() {
                        return None;
                    }
                    if let Some(charge) = read_budget.charge(bytes) {
                        return Some(charge);
                    }
                    // `parked` must be visible before the next `charge` attempt so a
                    // release between that attempt and `poll` still signals the fd.
                    read_budget.parked.store(true, Ordering::SeqCst);
                    let admitted = loop {
                        if let Some(charge) = read_budget.charge(bytes) {
                            break Some(charge);
                        }
                        if cancel.is_cancelled() {
                            break None;
                        }
                        let mut fds = [
                            rustix::event::PollFd::new(&*worker_wake, rustix::event::PollFlags::IN),
                            rustix::event::PollFd::new(&setup, setup_events),
                        ];
                        let polled = loop {
                            match rustix::event::poll(&mut fds, None) {
                                Ok(_) => break true,
                                Err(rustix::io::Errno::INTR) if !cancel.is_cancelled() => {
                                    continue;
                                }
                                Err(_) => break false,
                            }
                        };
                        if !polled || fds[1].revents().intersects(setup_events) {
                            break None;
                        }
                        if fds[0].revents().contains(rustix::event::PollFlags::IN) {
                            drain_eventfd(&worker_wake);
                        }
                    };
                    read_budget.parked.store(false, Ordering::SeqCst);
                    admitted
                };
                match endpoint.try_recv_with(charge) {
                    Ok(Some(frame)) => {
                        if read_tx.blocking_send(frame).is_err() {
                            break;
                        }
                        continue;
                    }
                    Ok(None) => {}
                    Err(_) => break,
                }
                if wrote {
                    continue;
                }
                if setup_peer_closed(&setup) {
                    break;
                }
                match endpoint.from_host.arm_data_wait() {
                    Ok(false) => continue,
                    Ok(true) => {}
                    Err(_) => break,
                }
                // The ring re-checks one reservation while arming; the control lane's is used
                // when both lanes are blocked because its reserve is the one a data backlog
                // cannot exhaust, and the recheck below covers the other lane.
                let armed_lane = pending_control.as_ref().or(pending_data.as_ref());
                let capacity_armed = if let Some(write) = armed_lane {
                    let inventory = endpoint.inventory_for_frame(&write.header, write.body.len());
                    #[cfg(test)]
                    bridge_hooks::before_capacity_arm(&worker_wake);
                    match endpoint
                        .to_host
                        .arm_capacity_wait(inventory, write.body.len())
                    {
                        Ok(true) => {
                            // The arm re-checked one lane; the other lane's return also rang no
                            // doorbell if it landed before `parked` was set.
                            let recheck = attempt_pending_writes(
                                &endpoint,
                                [&mut pending_control, &mut pending_data],
                            );
                            if recheck.failed {
                                break;
                            }
                            if recheck.resolved {
                                if endpoint.to_host.complete_capacity_wait().is_err()
                                    || endpoint.from_host.complete_data_wait().is_err()
                                {
                                    break;
                                }
                                continue;
                            }
                            true
                        }
                        Ok(false) => {
                            // Capacity moved between the attempt and the arm; retry at once.
                            let _ = endpoint.from_host.complete_data_wait();
                            continue;
                        }
                        Err(_) => break,
                    }
                } else {
                    false
                };
                // The earliest pending commit deadline bounds the park: a host that never
                // returns capacity cannot hold a frame past its deadline, and the next attempt
                // classifies the expiry.
                let park_until = pending_control
                    .iter()
                    .chain(pending_data.iter())
                    .map(|write| write.commit_by)
                    .min();
                let mut fds = [
                    rustix::event::PollFd::new(&*worker_wake, rustix::event::PollFlags::IN),
                    rustix::event::PollFd::new(&data_ready, rustix::event::PollFlags::IN),
                    rustix::event::PollFd::new(&setup, setup_events),
                    rustix::event::PollFd::new(&capacity_ready, rustix::event::PollFlags::IN),
                ];
                let watched = if capacity_armed { 4 } else { 3 };
                let poll_ready = loop {
                    // Recomputed per attempt: `poll` takes a relative timeout, so a retry after
                    // `EINTR` with the original value would restart the wait.
                    let timeout = park_until.map(|until| {
                        let remaining = until.saturating_duration_since(StdInstant::now());
                        rustix::event::Timespec {
                            tv_sec: remaining.as_secs().try_into().unwrap_or(i64::MAX),
                            tv_nsec: remaining.subsec_nanos().into(),
                        }
                    });
                    match rustix::event::poll(&mut fds[..watched], timeout.as_ref()) {
                        Ok(_) => break true,
                        Err(rustix::io::Errno::INTR) if !cancel.is_cancelled() => continue,
                        Err(_) => break false,
                    }
                };
                if !poll_ready {
                    break;
                }
                if fds[0].revents().contains(rustix::event::PollFlags::IN) {
                    drain_eventfd(&worker_wake);
                }
                if fds[1].revents().contains(rustix::event::PollFlags::IN)
                    && endpoint.from_host.complete_data_wait().is_err()
                {
                    break;
                }
                if fds[2].revents().intersects(setup_events) {
                    break;
                }
                if capacity_armed
                    && fds[3].revents().contains(rustix::event::PollFlags::IN)
                    && endpoint.to_host.complete_capacity_wait().is_err()
                {
                    break;
                }
            }
            // Clear both `parked` markers before the bridge drops its doorbell fds.
            let _ = endpoint.to_host.complete_capacity_wait();
            let _ = endpoint.from_host.complete_data_wait();
            if let Ok(goodbye) = crate::setup_socket::encoded_goodbye() {
                let _ = setup.write_all(&goodbye);
            }
            let _ = setup.shutdown(std::net::Shutdown::Both);
        })
        .map_err(|_| ClientError::new("setup_failed", "shared-memory setup failed"))?;
    // The attachment wait expires at the handshake deadline and yields while it waits.
    // A synchronous wait would hold this worker for the whole remaining budget on a stalled attach.
    // A thread that reports readiness after the timeout sees a dropped receiver and returns without joining.
    timeout_at(ready_deadline, ready_rx)
        .await
        .map_err(|_| ClientError::new("handshake_timeout", "client handshake timed out"))?
        .map_err(|_| ClientError::new("setup_failed", "shared-memory setup failed"))?
        .map_err(|_| ClientError::new("setup_failed", "shared-memory setup failed"))?;
    Ok(RingBridge {
        write: RingWriteSender {
            tx: write_tx,
            control_tx: control_write_tx,
            wake: wake_fd,
        },
        read: read_rx,
        setup: setup_tx,
        thread,
    })
}

/// Each in-flight frame owns its completion channel, so awaiting the window head is safe even when the bridge's control lane completes a later frame first.
const WRITER_WINDOW: usize = 32;
/// Data channel depth: `CLIENT_DATA_QUEUE_FRAMES` less the frames the writer may hold in flight.
const WRITER_QUEUE_FRAMES: usize = CLIENT_DATA_QUEUE_FRAMES - WRITER_WINDOW;
const _: () = assert!(WRITER_QUEUE_FRAMES > 0);

struct InFlight {
    publish: Option<Arc<AtomicU8>>,
    ack: Option<oneshot::Sender<()>>,
    charge: ByteCharge,
    deadline: Instant,
    completed: oneshot::Receiver<Result<Publication, SendFailure>>,
}

/// Retires the generation when it drops.
struct RetireAtEnd(Arc<Inner>);

impl Drop for RetireAtEnd {
    fn drop(&mut self) {
        self.0.retire("connection_retired");
    }
}

/// The writer's future, which retires the generation at its end while both queues are open. The retirement waits
/// out an admission between its reserve and its send, so it finds that call among the pending ones.
/// Spawn it directly: built inside an `async` block, it would exist only from the first poll, and a writer
/// dropped ahead of that would retire nothing.
struct WriterTask {
    // Declared, and so dropped, ahead of `frames`, which owns the queues' receivers.
    _retire: RetireAtEnd,
    frames: Pin<Box<dyn Future<Output = ()> + Send>>,
}

impl Future for WriterTask {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        self.frames.as_mut().poll(cx)
    }
}

/// Builds the writer's task around `write_frames`, the loop.
fn writer_loop(
    inner: Arc<Inner>,
    write: RingWriteSender,
    data_rx: mpsc::Receiver<QueuedFrame>,
    control_rx: mpsc::Receiver<QueuedFrame>,
) -> WriterTask {
    WriterTask {
        _retire: RetireAtEnd(Arc::clone(&inner)),
        frames: Box::pin(write_frames(inner, write, data_rx, control_rx)),
    }
}

async fn write_frames(
    inner: Arc<Inner>,
    write: RingWriteSender,
    mut data_rx: mpsc::Receiver<QueuedFrame>,
    mut control_rx: mpsc::Receiver<QueuedFrame>,
) {
    // One window per bridge lane. Each lane is FIFO on its own channel, so awaiting a
    // lane's head is exact, and a control that finishes while the data head waits for
    // capacity is reaped at once: its acknowledgement and control-budget charge never
    // wait behind a blocked data write.
    let mut data_window: VecDeque<InFlight> = VecDeque::with_capacity(WRITER_WINDOW);
    let mut control_window: VecDeque<InFlight> = VecDeque::with_capacity(WRITER_WINDOW);
    // Frames behind a failed head are still `HANDED` in the bridge channel and classify
    // `NotSent` on their own; only a head the bridge reported as zero-byte needs resetting.
    let fail = |inner: &Inner, head_not_sent: Option<&InFlight>| {
        if let Some(state) = head_not_sent.and_then(|h| h.publish.as_ref()) {
            let _ = state.compare_exchange(WRITING, QUEUED, Ordering::AcqRel, Ordering::Acquire);
        }
        inner.retire("write_failed");
    };
    // Hands one frame to its lane. `Err(())` means the bridge is gone.
    let hand = |write: &RingWriteSender,
                data_window: &mut VecDeque<InFlight>,
                control_window: &mut VecDeque<InFlight>,
                frame: QueuedFrame| {
        if frame
            .publish
            .as_ref()
            .is_some_and(|state| !claim_for_write(state))
        {
            return Ok(());
        }
        let (completed_tx, completed_rx) = oneshot::channel();
        // Only liveness traffic bypasses data. `Cancel` and `Goodbye` govern requests
        // already queued ahead of them and must publish after those requests (§6.3).
        let is_control = frame.publish.is_none() && frame.header.ty == FrameType::Pong;
        let ring_write = RingWrite {
            header: frame.header,
            body: frame.body,
            commit_by: frame.deadline.min(frame.expires).into_std(),
            publish: frame.publish.clone(),
            completed: completed_tx,
            deadline: frame.deadline.into_std(),
        };
        let sent = if is_control {
            write.try_send_control(ring_write)
        } else {
            write.try_send(ring_write)
        };
        if sent.is_err() {
            // The bridge never received the frame, so nothing reached the ring.
            if let Some(state) = &frame.publish {
                state.store(QUEUED, Ordering::Release);
            }
            return Err(());
        }
        let in_flight = InFlight {
            publish: frame.publish,
            ack: frame.ack,
            charge: frame.charge,
            deadline: frame.deadline,
            completed: completed_rx,
        };
        if is_control {
            control_window.push_back(in_flight);
        } else {
            data_window.push_back(in_flight);
        }
        Ok(())
    };
    enum Step {
        Data(Completion),
        Control(Completion),
        Intake(Option<QueuedFrame>),
    }
    type Completion = Result<
        Result<Result<Publication, SendFailure>, oneshot::error::RecvError>,
        tokio::time::error::Elapsed,
    >;
    /// Awaits a lane head under its deadline; an empty lane never completes.
    async fn await_head(
        head: Option<(
            Instant,
            &mut oneshot::Receiver<Result<Publication, SendFailure>>,
        )>,
    ) -> Completion {
        match head {
            Some((deadline, completed)) => timeout_at(deadline, completed).await,
            None => std::future::pending().await,
        }
    }
    // `Cancel` and `Goodbye` taken from `control_rx` while only the `Pong` slot is free
    // wait here, in order, for a data slot; they never consume the liveness reservation.
    // Bounded by the control channel's capacity, since each entry came out of it.
    let mut held: VecDeque<QueuedFrame> = VecDeque::new();
    // The last local, so it drops first: a panic that unwinds the loop retires ahead of the queues' close too.
    let _retire = RetireAtEnd(Arc::clone(&inner));
    loop {
        let in_flight = data_window.len() + control_window.len();
        // One window slot is reserved for `Pong` so liveness is never stuck behind a full
        // backlog; `Cancel` and `Goodbye` share the data lane and its slots.
        let room_for_pong = in_flight < WRITER_WINDOW;
        let room_for_data = in_flight + 1 < WRITER_WINDOW;
        let next = if room_for_data && let Some(frame) = held.pop_front() {
            Some(frame)
        } else if room_for_pong && let Ok(frame) = control_rx.try_recv() {
            if frame.header.ty == FrameType::Pong {
                Some(frame)
            } else {
                held.push_back(frame);
                continue;
            }
        } else if room_for_data && let Ok(frame) = data_rx.try_recv() {
            Some(frame)
        } else if in_flight == 0 {
            tokio::select! {
                biased;
                () = inner.cancel.cancelled() => break,
                // `Inner` holds `control_tx` and `data_tx`, so a closed channel is unreachable while `inner` is held.
                // Break on channel closure so every wait remains inside the cancellation `select!`.
                frame = control_rx.recv() => match frame {
                    Some(frame) => Some(frame),
                    None => break,
                },
                frame = data_rx.recv() => match frame {
                    Some(frame) => Some(frame),
                    None => break,
                },
            }
        } else {
            None
        };
        if let Some(frame) = next {
            if hand(&write, &mut data_window, &mut control_window, frame).is_err() {
                fail(&inner, None);
                break;
            }
            continue;
        }
        let step = {
            let data_head = data_window
                .front_mut()
                .map(|head| (head.deadline, &mut head.completed));
            let control_head = control_window
                .front_mut()
                .map(|head| (head.deadline, &mut head.completed));
            tokio::select! {
                biased;
                () = inner.cancel.cancelled() => break,
                result = await_head(control_head) => Step::Control(result),
                result = await_head(data_head) => Step::Data(result),
                // A control arriving while both heads are blocked still gets the `Pong` slot.
                frame = control_rx.recv(), if room_for_pong => Step::Intake(frame),
            }
        };
        let (head, written) = match step {
            Step::Intake(Some(frame)) => {
                if frame.header.ty == FrameType::Pong {
                    if hand(&write, &mut data_window, &mut control_window, frame).is_err() {
                        fail(&inner, None);
                        break;
                    }
                } else {
                    held.push_back(frame);
                }
                continue;
            }
            Step::Intake(None) => break,
            Step::Data(result) => (
                data_window.pop_front().expect("data window is non-empty"),
                result,
            ),
            Step::Control(result) => (
                control_window
                    .pop_front()
                    .expect("control window is non-empty"),
                result,
            ),
        };
        match written {
            Ok(Ok(Ok(Publication::Published))) => {}
            Ok(Ok(Ok(Publication::Skipped | Publication::Expired))) => {
                // Nothing was published; the bridge already left the state `NotSent`-classified
                // and the caller was settled by whoever cancelled it or by its deadline watcher.
                drop(head.charge);
                continue;
            }
            Ok(Ok(Err(SendFailure::Deadline | SendFailure::Unreserved))) => {
                // Zero bytes reached the ring, so the frame returns to `QUEUED` and retirement classifies it `NotSent`.
                fail(&inner, Some(&head));
                break;
            }
            _ => {
                fail(&inner, None);
                break;
            }
        }
        if let Some(state) = &head.publish {
            state.store(WRITTEN, Ordering::Release);
        }
        if let Some(ack) = head.ack {
            let _ = ack.send(());
        }
        drop(head.charge);
    }
}

async fn ring_reader_loop(inner: Arc<Inner>, mut read: RingFrameReceiver) {
    while let Some((header, body, charge)) = read.recv().await {
        let is_legal = match inner.awaits_page(&header) {
            true => validate_within(&header, MAX_BODY_LEN),
            false => validate_inbound(&header),
        };
        if is_legal.is_err() || body.len() != header.len as usize {
            inner.retire("protocol_violation");
            return;
        }
        inner.dispatch(header, body, charge);
        if inner.retired.load(Ordering::Acquire) {
            return;
        }
    }
    inner.retire("eof");
}

/// The instant a request expires, or a local `invalid_timeout` error when the timeout does
/// not fit in the monotonic clock.
fn request_deadline(timeout: Duration) -> Result<Instant, CallError> {
    Instant::now().checked_add(timeout).ok_or_else(|| {
        CallError::local(
            SendOutcome::NotSent,
            "invalid_timeout",
            "request timeout is out of range",
        )
    })
}

fn validate_inbound(header: &EnvelopeHeader) -> Result<(), ()> {
    // §7.1 caps channel-0 bodies at 65,536 bytes, but for the answer of §7.26.
    validate_within(header, MAX_CONTROL_BODY_LEN)
}

/// [`validate_inbound`] with `cap` as the most bytes of a channel-0 body.
fn validate_within(header: &EnvelopeHeader, cap: u32) -> Result<(), ()> {
    if header.len > MAX_BODY_LEN {
        return Err(());
    }
    if header.channel == 0 && header.len > cap {
        return Err(());
    }
    match header.ty {
        // A terminal answers either a control request (0/0) or a routed one.
        // `decode_header` rejects mixed zero/nonzero channel/epoch pairs.
        FrameType::Response | FrameType::Error => {
            if header.corr == 0 {
                return Err(());
            }
            // §7.1 permits UTF-8 JSON only on channel 0.
            if header.channel == 0 && header.flags.is_binary() {
                return Err(());
            }
        }
        FrameType::StreamData | FrameType::StreamEnd => {
            if header.corr == 0 || header.channel == 0 || header.epoch == 0 {
                return Err(());
            }
            // The direct profile encodes stream termination in the header.
            // A `StreamEnd` body is structural corruption in the direct profile.
            // The framing layer does not classify `StreamEnd` as pure-header.
            if matches!(header.ty, FrameType::StreamEnd) && header.len != 0 {
                return Err(());
            }
        }
        FrameType::Push => {
            // `Push` frames must use correlation 0 because they are unsolicited.
            // A `Push` correlation would claim a pending request that the frame cannot answer.
            if header.channel == 0 || header.epoch == 0 || header.corr != 0 {
                return Err(());
            }
        }
        FrameType::Ping => {
            if header.channel != 0 || header.epoch != 0 || header.corr == 0 {
                return Err(());
            }
        }
        FrameType::Goodbye => {
            if header.corr != 0 || (header.channel != 0 && header.epoch == 0) {
                return Err(());
            }
        }
        _ => return Err(()),
    }
    // Pure-header frames must set binary 0, last 0, and admission Normal, but
    // §6.1 permits any valid priority — matching the framing layer's own check
    // in the host frame reader. Comparing the whole flag byte would retire the
    // generation over a conforming Ping that merely chose Interactive.
    if header.ty.is_pure_header()
        && (header.len != 0
            || header.flags.is_binary()
            || header.flags.is_last()
            || header.flags.admission_class() != Some(AdmissionClass::Normal))
    {
        return Err(());
    }
    Ok(())
}

fn encode_data_frame(
    route: RouteHandle,
    corr: u64,
    body: Vec<u8>,
    binary: bool,
    expires: Instant,
    publish: Arc<AtomicU8>,
    budget: &Arc<ByteCounter>,
) -> Result<QueuedFrame, CallError> {
    let header = frame_header(
        FrameType::Request,
        Flags::new(binary, Priority::Interactive, false),
        FrameId::routed(route, corr),
        body.len(),
    )
    .map_err(|_| {
        CallError::local(
            SendOutcome::NotSent,
            "body_too_large",
            "request body exceeds wire limit",
        )
    })?;
    let charge = budget.charge(HEADER_LEN + body.len()).ok_or_else(|| {
        CallError::local(
            SendOutcome::NotSent,
            "queued_byte_capacity",
            "shared queued-byte capacity exhausted",
        )
    })?;
    Ok(QueuedFrame {
        header,
        body,
        charge,
        publish: Some(publish),
        ack: None,
        deadline: Instant::now() + CLIENT_FRAME_TIMEOUT,
        expires,
    })
}

/// Rejects an identity the host's `bind` would refuse, before any of it is cloned or
/// serialized. The checks mirror `control.rs` so oversized caller input is refused by
/// cheap length and depth inspection rather than by a full encoding.
fn check_route_identity(target: &RouteTarget, identity: &RouteIdentity) -> Result<(), CallError> {
    use crate::control::{
        MAX_ADMISSION_FACTS_BYTES, MAX_ADMISSION_FACTS_DEPTH, MAX_CAPABILITIES, MAX_CAPABILITY_LEN,
        MAX_CREDENTIAL_FINGERPRINTS, MAX_HARNESS_LEN, MAX_LAUNCH_NONCE_LEN, MAX_MODULE_ID_LEN,
        MAX_PRINCIPAL_LEN, MAX_PROJECT_ROOT_LEN, MAX_SESSION_LEN, check_string,
    };
    let invalid = |_: String| {
        CallError::local(
            SendOutcome::NotSent,
            "invalid_identity",
            "route identity exceeds the protocol's bounds",
        )
    };
    check_string("module_id", &target.module_id, MAX_MODULE_ID_LEN, true).map_err(invalid)?;
    // The path's bytes are inspected in place; a lossy copy would allocate before the length check.
    let project_root = std::os::unix::ffi::OsStrExt::as_bytes(identity.project_root.as_os_str());
    if project_root.len() > MAX_PROJECT_ROOT_LEN {
        return Err(invalid(String::new()));
    }
    let project_root = std::str::from_utf8(project_root).map_err(|_| {
        CallError::local(
            SendOutcome::NotSent,
            "invalid_identity",
            "route identity path is not UTF-8",
        )
    })?;
    check_string("project_root", project_root, MAX_PROJECT_ROOT_LEN, true).map_err(invalid)?;
    if !project_root.starts_with('/') {
        return Err(invalid(String::new()));
    }
    check_string("harness", &identity.harness, MAX_HARNESS_LEN, true).map_err(invalid)?;
    check_string("session", &identity.session, MAX_SESSION_LEN, true).map_err(invalid)?;
    if let Some(principal) = &identity.principal {
        check_string("identity.principal", principal, MAX_PRINCIPAL_LEN, true).map_err(invalid)?;
    }
    // Present optional strings must be nonempty, as the host requires.
    if let Some(module) = &identity.consumer_module_id {
        check_string(
            "consumer_identity.module_id",
            module,
            MAX_MODULE_ID_LEN,
            true,
        )
        .map_err(invalid)?;
    }
    if let Some(nonce) = &identity.consumer_launch_nonce {
        check_string(
            "consumer_identity.launch_nonce",
            nonce,
            MAX_LAUNCH_NONCE_LEN,
            true,
        )
        .map_err(invalid)?;
    }
    if identity.consumer_capabilities.len() > MAX_CAPABILITIES
        || identity.credential_fingerprints.len() > MAX_CREDENTIAL_FINGERPRINTS
        || identity.provider_addresses.iter().any(|(provider, entry)| {
            !crate::model_execution::provider_address::is_entry(provider, entry)
        })
    {
        return Err(invalid(String::new()));
    }
    for capability in &identity.consumer_capabilities {
        check_string("consumer capability", capability, MAX_CAPABILITY_LEN, true)
            .map_err(invalid)?;
    }
    for (provider, fingerprint) in &identity.credential_fingerprints {
        // The host accepts exactly these providers and 64 lowercase hex characters.
        if !crate::control::CREDENTIAL_FINGERPRINT_PROVIDERS.contains(&provider.as_str())
            || fingerprint.len() != 64
            || !fingerprint
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(invalid(String::new()));
        }
    }
    // The lower-bound walk refuses oversized values after bounded work; a value that passes
    // it has at most `MAX_ADMISSION_FACTS_BYTES` raw bytes, so the exact encoding that the
    // host measures can then be computed at bounded cost (escapes expand a byte at most sixfold).
    if identity.admission_facts.as_ref().is_some_and(|facts| {
        !json_within_bounds(facts, MAX_ADMISSION_FACTS_BYTES, MAX_ADMISSION_FACTS_DEPTH)
            || !compact_json_fits(facts, MAX_ADMISSION_FACTS_BYTES)
    }) {
        return Err(invalid(String::new()));
    }
    Ok(())
}

/// Whether `value`'s compact encoding is at most `cap` bytes; the counting writer stops the
/// serializer as soon as the cap is exceeded.
fn compact_json_fits(value: &Value, cap: usize) -> bool {
    struct Remaining(usize);
    impl std::io::Write for Remaining {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            match self.0.checked_sub(buf.len()) {
                Some(remaining) => {
                    self.0 = remaining;
                    Ok(buf.len())
                }
                None => Err(std::io::Error::other("cap exceeded")),
            }
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    serde_json::to_writer(Remaining(cap), value).is_ok()
}

/// Whether `value` nests no deeper than `max_depth` and its compact encoding is at most
/// `max_bytes`. The walk is iterative and charges each node a lower bound of its encoded
/// size from `len()` alone, without scanning string contents, so it stops after work
/// proportional to `max_bytes` on any caller-built value; the host applies the exact
/// bound to what is sent.
fn json_within_bounds(value: &Value, max_bytes: usize, max_depth: usize) -> bool {
    // An encoding of exactly `max_bytes` is within the bound.
    let mut budget = max_bytes;
    let mut charge = |bytes: usize| -> bool {
        match budget.checked_sub(bytes) {
            Some(remaining) => {
                budget = remaining;
                true
            }
            None => false,
        }
    };
    let mut frontier: Vec<(&Value, usize)> = vec![(value, 0)];
    while let Some((node, depth)) = frontier.pop() {
        let lower_bound = match node {
            Value::Null => 4,
            Value::Bool(_) => 4,
            Value::Number(_) => 1,
            // Quotes plus the raw bytes; escapes only lengthen the encoding.
            Value::String(text) => text.len() + 2,
            // Brackets plus one separator per child.
            Value::Array(items) => 2 + items.len().saturating_sub(1),
            Value::Object(map) => {
                // Keys are charged one at a time so a very wide object stops at the cap.
                for key in map.keys() {
                    if !charge(key.len() + 3) {
                        return false;
                    }
                }
                2 + map.len().saturating_sub(1)
            }
        };
        if !charge(lower_bound) {
            return false;
        }
        let children: Box<dyn Iterator<Item = &Value>> = match node {
            Value::Array(items) => Box::new(items.iter()),
            Value::Object(map) => Box::new(map.values()),
            _ => continue,
        };
        if depth + 1 > max_depth {
            return false;
        }
        frontier.extend(children.map(|child| (child, depth + 1)));
    }
    true
}

fn route_open_body(target: &RouteTarget, identity: &RouteIdentity) -> Result<Vec<u8>, CallError> {
    check_route_identity(target, identity)?;
    let project_root = identity.project_root.to_str().ok_or_else(|| {
        CallError::local(
            SendOutcome::NotSent,
            "invalid_identity",
            "route identity path is not UTF-8",
        )
    })?;
    let kind = match target.kind {
        TargetKind::ToolProvider => "tool_provider",
        TargetKind::ManagementSurface => "management_surface",
    };
    let mut request = serde_json::json!({
        "op": OP_ROUTE_OPEN,
        "target": {"kind": kind, "module_id": target.module_id},
        "identity": {
            "project_root": project_root,
            "harness": identity.harness,
            "session": identity.session
        },
        "consumer_capabilities": identity.consumer_capabilities
    });
    if let Some(principal) = &identity.principal {
        request["identity"]["principal"] = serde_json::json!(principal);
    }
    // `bind` reads a present `null` as no facts, so a caller-supplied `Some(Null)` cannot be
    // transmitted as a value; it is refused here rather than silently dropped.
    if let Some(facts) = identity.admission_facts.as_ref() {
        if facts.is_null() {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "invalid_identity",
                "admission_facts cannot be an explicit null",
            ));
        }
        request["admission_facts"] = facts.clone();
    }
    // `bind` decodes an absent `credential_fingerprints` member as an empty map.
    if !identity.credential_fingerprints.is_empty() {
        request["identity"]["credential_fingerprints"] =
            serde_json::json!(identity.credential_fingerprints);
    }
    if !identity.provider_addresses.is_empty() {
        request["identity"]["provider_addresses"] = serde_json::json!(identity.provider_addresses);
    }
    // `bind` requires both members when `consumer_identity` is present, so a
    // half-specified consumer identity is rejected before sending.
    match (
        identity.consumer_module_id.as_ref(),
        identity.consumer_launch_nonce.as_ref(),
    ) {
        (Some(module_id), Some(launch_nonce)) => {
            request["consumer_identity"] = serde_json::json!({
                "module_id": module_id,
                "launch_nonce": launch_nonce
            });
        }
        (None, None) => {}
        _ => {
            return Err(CallError::local(
                SendOutcome::NotSent,
                "invalid_identity",
                "consumer identity requires both module_id and launch_nonce",
            ));
        }
    }
    let body = serde_json::to_vec(&request).map_err(|_| {
        CallError::local(
            SendOutcome::NotSent,
            "invalid_identity",
            "route-open request could not be encoded",
        )
    })?;
    // §7.1 caps channel-0 bodies; the host rejects a larger request before dispatch.
    if body.len() > MAX_CONTROL_BODY_LEN as usize {
        return Err(CallError::local(
            SendOutcome::NotSent,
            "invalid_identity",
            "route-open request exceeds the control body limit",
        ));
    }
    Ok(body)
}

/// The recognized members of a canonical `ErrorBody` (§6.2), read in one pass. A repeated
/// recognized member, a missing or mistyped `code` or `message`, or a `retry_after_ms` that
/// is not an unsigned integer makes the body non-canonical; unknown members are skipped.
struct ErrorBodyFields {
    code: String,
    retry_after_ms: Option<u64>,
}

impl ErrorBodyFields {
    fn scan(body: &[u8], max_depth: Option<usize>) -> Option<Self> {
        use serde::de::{DeserializeSeed, Deserializer, MapAccess, Visitor};
        use serde_json::value::RawValue;
        struct Fields(Option<usize>);
        impl<'de> Visitor<'de> for Fields {
            type Value = Option<ErrorBodyFields>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a canonical error body")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut code: Option<String> = None;
                let mut message_seen = false;
                let mut retry: Option<Option<u64>> = None;
                while let Some(key) = map.next_key::<BoundedKey>()? {
                    match key.0.as_deref() {
                        Some("code") => {
                            if code.is_some() {
                                return Ok(None);
                            }
                            // Retained only up to the bound; a longer code is nonconforming
                            // and decodes as a placeholder past the bound, never a full copy.
                            let raw = map.next_value::<&RawValue>()?;
                            code = Some(match decode_short_string(raw, MAX_ERROR_CODE_BYTES) {
                                None => return Ok(None),
                                Some(Some(value)) => value,
                                Some(None) => " ".repeat(MAX_ERROR_CODE_BYTES + 1),
                            });
                        }
                        Some("message") => {
                            if message_seen {
                                return Ok(None);
                            }
                            // The text is redacted; only its type is checked, on the raw
                            // input, so an escape-heavy message is never unescaped.
                            if !map.next_value::<&RawValue>()?.get().starts_with('"') {
                                return Ok(None);
                            }
                            message_seen = true;
                        }
                        Some("retry_after_ms") => {
                            if retry.is_some() {
                                return Ok(None);
                            }
                            let Ok(value) = map.next_value::<u64>() else {
                                return Ok(None);
                            };
                            retry = Some(Some(value));
                        }
                        _ => {
                            // Unknown values are skipped in the raw input; on channel 0 they
                            // still count toward the nesting bound (this object is depth 1).
                            let raw = map.next_value::<&RawValue>()?;
                            if self
                                .0
                                .is_some_and(|max_depth| 1 + raw_json_depth(raw.get()) > max_depth)
                            {
                                return Ok(None);
                            }
                        }
                    }
                }
                match (code, message_seen) {
                    (Some(code), true) => Ok(Some(ErrorBodyFields {
                        code,
                        retry_after_ms: retry.flatten(),
                    })),
                    _ => Ok(None),
                }
            }
        }
        struct Seed(Option<usize>);
        impl<'de> DeserializeSeed<'de> for Seed {
            type Value = Option<ErrorBodyFields>;
            fn deserialize<D: Deserializer<'de>>(
                self,
                deserializer: D,
            ) -> Result<Self::Value, D::Error> {
                deserializer.deserialize_map(Fields(self.0))
            }
        }
        let mut deserializer = serde_json::Deserializer::from_slice(body);
        let fields = Seed(max_depth).deserialize(&mut deserializer).ok()??;
        deserializer.end().ok()?;
        Some(fields)
    }
}

/// Every JSON escape decodes to fewer bytes than it occupies, and `\uXXXX` is the tightest
/// at six source bytes per decoded byte; a raw string longer than this cannot decode within
/// `max_decoded` bytes, so it is never decoded at all.
const fn raw_string_bound(max_decoded: usize) -> usize {
    2 + 6 * max_decoded
}

/// Decodes a raw JSON string whose decoded form fits in `max_decoded` bytes. `None` is not a
/// string; `Some(None)` is a string that decodes past the bound, recognized from its raw length
/// or its decoded length without ever holding more than `raw_string_bound(max_decoded)` bytes.
fn decode_short_string(
    raw: &serde_json::value::RawValue,
    max_decoded: usize,
) -> Option<Option<String>> {
    let raw = raw.get();
    if !raw.starts_with('"') {
        return None;
    }
    if raw.len() > raw_string_bound(max_decoded) {
        return Some(None);
    }
    let decoded: String = serde_json::from_str(raw).ok()?;
    Some((decoded.len() <= max_decoded).then_some(decoded))
}

/// Nesting depth of a syntactically valid raw JSON value: each open object or array is one
/// level, scalars are zero, and delimiters inside strings are inert (§7.1).
fn raw_json_depth(raw: &str) -> usize {
    let mut depth = 0usize;
    let mut deepest = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for byte in raw.bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'[' | b'{' => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}

/// A top-level key, retained only when it could name a recognized member; a longer key is an
/// unknown member and is skipped in the raw input rather than unescaped or copied.
struct BoundedKey(Option<String>);

const MAX_RECOGNIZED_KEY_BYTES: usize = 32;

impl<'de> serde::Deserialize<'de> for BoundedKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = <&'de serde_json::value::RawValue>::deserialize(deserializer)?;
        // Object keys are always strings, so the only non-`Some` outcome is a long key.
        Ok(BoundedKey(
            decode_short_string(raw, MAX_RECOGNIZED_KEY_BYTES).flatten(),
        ))
    }
}

/// Whether, inside the top-level object member `parent` of `body`, each key in `recognized`
/// appears at most once. A `parent` that is absent or not an object passes; the caller's
/// typed decode reports those shapes.
fn nested_recognized_keys_are_unique(body: &[u8], parent: &str, recognized: &[&str]) -> bool {
    use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};
    struct Inner<'r>(&'r [&'r str]);
    impl<'de> DeserializeSeed<'de> for Inner<'_> {
        type Value = bool;
        fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
            struct V<'r>(&'r [&'r str]);
            impl<'de> Visitor<'de> for V<'_> {
                type Value = bool;
                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("a JSON value")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<bool, A::Error> {
                    let mut seen = vec![false; self.0.len()];
                    while let Some(key) = map.next_key::<BoundedKey>()? {
                        map.next_value::<IgnoredAny>()?;
                        if let Some(index) = key
                            .0
                            .as_deref()
                            .and_then(|key| self.0.iter().position(|name| *name == key))
                        {
                            if seen[index] {
                                return Ok(false);
                            }
                            seen[index] = true;
                        }
                    }
                    Ok(true)
                }
                fn visit_bool<E>(self, _: bool) -> Result<bool, E> {
                    Ok(true)
                }
                fn visit_i64<E>(self, _: i64) -> Result<bool, E> {
                    Ok(true)
                }
                fn visit_u64<E>(self, _: u64) -> Result<bool, E> {
                    Ok(true)
                }
                fn visit_f64<E>(self, _: f64) -> Result<bool, E> {
                    Ok(true)
                }
                fn visit_str<E>(self, _: &str) -> Result<bool, E> {
                    Ok(true)
                }
                fn visit_unit<E>(self) -> Result<bool, E> {
                    Ok(true)
                }
                fn visit_seq<A: serde::de::SeqAccess<'de>>(
                    self,
                    mut seq: A,
                ) -> Result<bool, A::Error> {
                    while seq.next_element::<IgnoredAny>()?.is_some() {}
                    Ok(true)
                }
            }
            deserializer.deserialize_any(V(self.0))
        }
    }
    struct Outer<'r>(&'r str, &'r [&'r str]);
    impl<'de> DeserializeSeed<'de> for Outer<'_> {
        type Value = bool;
        fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
            struct V<'r>(&'r str, &'r [&'r str]);
            impl<'de> Visitor<'de> for V<'_> {
                type Value = bool;
                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("a JSON object")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<bool, A::Error> {
                    let mut unique = true;
                    while let Some(key) = map.next_key::<BoundedKey>()? {
                        if key.0.as_deref() == Some(self.0) {
                            unique &= map.next_value_seed(Inner(self.1))?;
                        } else {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                    Ok(unique)
                }
            }
            deserializer.deserialize_map(V(self.0, self.1))
        }
    }
    let mut deserializer = serde_json::Deserializer::from_slice(body);
    Outer(parent, recognized)
        .deserialize(&mut deserializer)
        .unwrap_or(false)
}

/// Whether each key in `recognized` appears at most once at the top level of `body`.
/// A repeated recognized member would let the last occurrence win silently; repeated
/// unknown members are ignored like any other unknown member. Nested objects are skipped;
/// a body that is not an object fails the caller's shape check anyway.
fn recognized_keys_are_unique(body: &[u8], recognized: &[&str]) -> bool {
    use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};
    struct TopLevel<'r>(&'r [&'r str]);
    impl<'de> Visitor<'de> for TopLevel<'_> {
        type Value = bool;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<bool, A::Error> {
            let mut seen = vec![false; self.0.len()];
            while let Some(key) = map.next_key::<BoundedKey>()? {
                map.next_value::<IgnoredAny>()?;
                if let Some(index) = key
                    .0
                    .as_deref()
                    .and_then(|key| self.0.iter().position(|name| *name == key))
                {
                    if seen[index] {
                        return Ok(false);
                    }
                    seen[index] = true;
                }
            }
            Ok(true)
        }
    }
    struct Seed<'r>(&'r [&'r str]);
    impl<'de> DeserializeSeed<'de> for Seed<'_> {
        type Value = bool;
        fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<bool, D::Error> {
            deserializer.deserialize_map(TopLevel(self.0))
        }
    }
    let mut deserializer = serde_json::Deserializer::from_slice(body);
    Seed(recognized)
        .deserialize(&mut deserializer)
        .unwrap_or(false)
}

/// Whether a decoded channel-0 body nests deeper than the §7.1 control bound. The walk is
/// iterative; the body is already bounded, so its work is bounded.
fn exceeds_control_depth(value: &Value) -> bool {
    !json_within_bounds(value, usize::MAX, crate::control::MAX_CONTROL_DEPTH)
}

/// The `op` tag of a channel-0 body: a JSON object with exactly one string `op` (§7.1).
/// `None` for anything else, including a repeated `op`, which would let the last one win.
fn control_op(body: &[u8]) -> Option<String> {
    if !recognized_keys_are_unique(body, &["op"]) {
        return None;
    }
    let value = serde_json::from_slice::<Value>(body).ok()?;
    value.get("op")?.as_str().map(str::to_owned)
}

/// Drops `value` without recursing into nested containers, so a hostile depth cannot
/// overflow the stack the way the derived destructor would. Containers are consumed one
/// child at a time through their own iterators, so a wide container is never copied into a
/// second buffer and the extra memory stays proportional to nesting depth.
fn drop_json_iteratively(value: Value) {
    enum Cursor {
        Array(std::vec::IntoIter<Value>),
        Object(serde_json::map::IntoIter),
    }
    let mut stack: Vec<Cursor> = Vec::new();
    let mut next = Some(value);
    loop {
        match next.take() {
            Some(Value::Array(items)) => stack.push(Cursor::Array(items.into_iter())),
            Some(Value::Object(map)) => stack.push(Cursor::Object(map.into_iter())),
            Some(_) => {}
            None => {}
        }
        let Some(top) = stack.last_mut() else {
            return;
        };
        next = match top {
            Cursor::Array(items) => items.next(),
            Cursor::Object(entries) => entries.next().map(|(_, child)| child),
        };
        if next.is_none() {
            // An exhausted iterator owns no more values; dropping it is O(1).
            stack.pop();
        }
    }
}

const HOST_STATUS_MEMBERS: &[&str] = &["op", "health", "wire_digest", "metrics", "shared_memory"];

/// Whether a channel-0 response body repeats none of the recognized members of its
/// operation. A body naming an unknown operation has no recognized members beyond `op`.
fn control_recognized_keys_are_unique(body: &[u8]) -> bool {
    let recognized: &[&str] = match control_op(body).as_deref() {
        Some(OP_ROUTE_OPEN) => &["op", "route_channel", "route_epoch"],
        Some(OP_HOST_STATUS) => HOST_STATUS_MEMBERS,
        _ => &["op"],
    };
    recognized_keys_are_unique(body, recognized)
        && (control_op(body).as_deref() != Some(OP_HOST_STATUS)
            || nested_recognized_keys_are_unique(body, "metrics", &["components"]))
}

fn names_route_open(body: &[u8]) -> bool {
    control_op(body).as_deref() == Some(OP_ROUTE_OPEN)
}

fn is_tagged_control_body(body: &[u8]) -> bool {
    control_op(body).is_some()
}

fn parse_route_open(body: &[u8]) -> Result<RouteHandle, CallError> {
    let invalid = || {
        CallError::local(
            SendOutcome::Terminal,
            "invalid_route_response",
            "host returned an invalid route-open response",
        )
    };
    if !recognized_keys_are_unique(body, &["op", "route_channel", "route_epoch"]) {
        return Err(invalid());
    }
    let value = serde_json::from_slice::<Value>(body).map_err(|_| invalid())?;
    // §7.1: unknown members count toward the control nesting bound.
    if exceeds_control_depth(&value) {
        return Err(invalid());
    }
    if value.get("op").and_then(Value::as_str) != Some(OP_ROUTE_OPEN) {
        return Err(CallError::local(
            SendOutcome::Terminal,
            "invalid_route_response",
            "host returned an invalid route-open response",
        ));
    }
    let channel = value
        .get("route_channel")
        .and_then(Value::as_u64)
        .and_then(|value| u16::try_from(value).ok())
        .filter(|value| *value != 0)
        .ok_or_else(|| {
            CallError::local(
                SendOutcome::Terminal,
                "invalid_route_response",
                "host returned an invalid route-open response",
            )
        })?;
    let epoch = value
        .get("route_epoch")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .filter(|value| *value != 0)
        .ok_or_else(|| {
            CallError::local(
                SendOutcome::Terminal,
                "invalid_route_response",
                "host returned an invalid route-open response",
            )
        })?;
    Ok(RouteHandle { channel, epoch })
}

/// The writer takes a queued frame for the bridge.
fn claim_for_write(state: &AtomicU8) -> bool {
    state
        .compare_exchange(QUEUED, HANDED, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
}

/// The bridge starts the ring write. A failure means the frame was cancelled or settled while
/// it waited in the channel; the bridge then skips it without publishing.
fn claim_for_publish(state: &AtomicU8) -> bool {
    state
        .compare_exchange(HANDED, WRITING, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
}

fn classify(state: &AtomicU8) -> SendOutcome {
    match state.load(Ordering::Acquire) {
        QUEUED | HANDED | CANCELLED => SendOutcome::NotSent,
        _ => SendOutcome::OutcomeUnknown,
    }
}

fn cancel_classification(state: &AtomicU8) -> SendOutcome {
    if state
        .compare_exchange(QUEUED, CANCELLED, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
        || state
            .compare_exchange(HANDED, CANCELLED, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    {
        SendOutcome::NotSent
    } else {
        classify(state)
    }
}

/// The authentication's own timer runs over the handshake's budget, so its timeout answers
/// `handshake_timeout`. Every other error, a wrong proof and an exchange that broke off among them, answers
/// `authentication_failed`.
fn authentication_error(error: AuthError) -> ClientError {
    match error {
        AuthError::Timeout { .. } => {
            ClientError::new("handshake_timeout", "client handshake timed out")
        }
        _ => ClientError::new("authentication_failed", "daemon authentication failed"),
    }
}

fn retired_error(outcome: SendOutcome) -> CallError {
    CallError::local(
        outcome,
        "generation_retired",
        "connection generation retired",
    )
}

fn lock_unpoisoned<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A code is kept verbatim only when every character is in the allowed set and
/// it fits `MAX_ERROR_CODE_BYTES`. Filtering characters out could alias a
/// nonconforming value onto a reserved code (`unknown_module!` → `unknown_module`)
/// and trigger that code's recovery rule, so the whole value falls back instead.
fn bounded_code(code: &str) -> String {
    if is_conforming_code(code, MAX_ERROR_CODE_BYTES) {
        code.to_owned()
    } else {
        "remote_error".to_owned()
    }
}

fn is_conforming_code(code: &str, max_bytes: usize) -> bool {
    !code.is_empty()
        && code.len() <= max_bytes
        && code
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

fn bounded_text(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::response_flags;

    /// A channel-0 error body, bounded by the control nesting limit.
    fn control_terminal(body: &[u8]) -> Option<CallError> {
        CallError::host_terminal(body, Some(crate::control::MAX_CONTROL_DEPTH))
    }

    fn test_inner(
        queued_bytes: usize,
    ) -> (
        Arc<Inner>,
        mpsc::Receiver<QueuedFrame>,
        mpsc::Receiver<QueuedFrame>,
    ) {
        let (data_tx, data_rx) = mpsc::channel(WRITER_QUEUE_FRAMES);
        let (control_tx, control_rx) = mpsc::channel(CLIENT_CONTROL_QUEUE_FRAMES);
        (
            Arc::new(Inner {
                generation: CLIENT_GENERATIONS.fetch_add(1, Ordering::Relaxed),
                ping_watermark: Mutex::new(0),
                daemon_id: [0; DAEMON_ID_LEN],
                daemon_ver: "eidnara-host/0.0.0-test".to_owned(),
                closed: AtomicBool::new(false),
                retired: AtomicBool::new(false),
                cancel: CancellationToken::new(),
                correlations: Mutex::new(Correlations::new(FIRST_APPLICATION_CORRELATION)),
                admission: Mutex::new(()),
                pending: Mutex::new(HashMap::new()),
                streams: Mutex::new(0),
                routes: Mutex::new(HashSet::from([route(1), route(2)])),
                binds: Mutex::new(BindTracking::default()),
                queue_budget: Arc::new(ByteCounter::new(queued_bytes)),
                control_budget: Arc::new(ByteCounter::new(CLIENT_CONTROL_QUEUED_BYTES)),
                _read_budget: Arc::new(ByteCounter::new(CLIENT_INBOUND_FRAME_BYTES)),
                retained_budget: Arc::new(ByteCounter::new(CLIENT_RETAINED_RESPONSE_BYTES)),
                unary_budget: Arc::new(ByteCounter::new(CLIENT_RETAINED_RESPONSE_BYTES)),
                data_tx,
                control_tx,
                close_lock: tokio::sync::Mutex::new(()),
                reader: tokio::sync::Mutex::new(None),
                writer: tokio::sync::Mutex::new(None),
                bridge: Mutex::new(BridgeJoin::Done),
                bridge_wake: Weak::new(),
                after_reserve: Mutex::new(None),
            }),
            data_rx,
            control_rx,
        )
    }

    fn route(epoch: u32) -> RouteHandle {
        RouteHandle { channel: 7, epoch }
    }

    fn retained_fixture(body: &[u8]) -> RetainedResponse {
        RetainedResponse {
            response: Response {
                body: body.to_vec(),
                binary: false,
            },
            _charge: ByteCharge::none(),
        }
    }

    /// Simulates the writer handing a frame to the bridge and the bridge starting its write.
    fn bridge_claims(state: &AtomicU8) -> bool {
        claim_for_write(state) && claim_for_publish(state)
    }

    #[test]
    fn a_status_answer_names_its_word_whatever_the_rest_of_it_holds() {
        let own = crate::wire_digest();
        let foreign = "0".repeat(64);
        let word = |word: &str| format!(r#""wire_digest":"{word}","#);
        let raw = format!(r#""wire_digest":{{"$serde_json::private::RawValue":"\"{own}\""}},"#);
        for (members, health, named) in [
            (word(own), "ok", Some(Some(own))),
            (word(own), "fine", None),
            (word(&foreign), "ok", Some(Some(foreign.as_str()))),
            (word(&foreign), "fine", Some(Some(foreign.as_str()))),
            (String::new(), "fine", Some(None)),
            (raw, "ok", Some(None)),
            (r#""wire_digest":1e999,"#.to_owned(), "ok", Some(None)),
            (word(own).repeat(2), "ok", None),
        ] {
            let body = format!(
                r#"{{"op":"host.status","health":"{health}",{members}"metrics":{{"components":{{}}}},"shared_memory":{{}}}}"#
            );
            let read = Client::host_status_snapshot(body.as_bytes());
            let word = read.as_ref().map(|read| read.wire_digest.as_deref());
            assert_eq!(word, named, "{body}");
        }
    }

    /// The cap of a channel-0 body is lifted for the response to a page that a caller waits for, and for nothing else.
    ///
    /// Rejects a client that lifts it for every response on channel 0, for an error, or for a page that nobody waits
    /// for.
    #[test]
    fn only_the_awaited_page_may_pass_the_cap_of_a_control_body() {
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let admit = |kind| {
            let deadline = Instant::now() + Duration::from_secs(60);
            let admitted = inner.admit(control, Vec::new(), false, kind, deadline);
            admitted.expect("admitted").0
        };
        let page = admit(PendingKind::Page(oneshot::channel().0));
        let other = admit(PendingKind::Unary(oneshot::channel().0));
        let header = |ty, key: PendingKey| EnvelopeHeader {
            len: MAX_CONTROL_BODY_LEN + 1,
            ty,
            flags: response_flags(false, true),
            channel: key.channel,
            epoch: key.epoch,
            corr: key.corr,
        };
        let answer = header(FrameType::Response, page);
        assert!(inner.awaits_page(&answer));
        assert!(validate_within(&answer, MAX_BODY_LEN).is_ok());
        assert!(!inner.awaits_page(&header(FrameType::Error, page)));
        assert!(!inner.awaits_page(&header(FrameType::Response, other)));
        lock_unpoisoned(&inner.pending).remove(&page);
        assert!(!inner.awaits_page(&answer));
        inner.retire("test_done");
    }

    fn unary_sender() -> (PendingKind, oneshot::Receiver<UnaryTerminal>) {
        let (tx, rx) = oneshot::channel();
        (PendingKind::Unary(tx), rx)
    }

    async fn ack_controls(mut rx: mpsc::Receiver<QueuedFrame>, count: usize) {
        for _ in 0..count {
            let mut frame = rx.recv().await.expect("control frame");
            frame
                .ack
                .take()
                .expect("close control has ack")
                .send(())
                .ok();
        }
    }

    #[test]
    fn max_correlation_is_used_once_then_exhausted() {
        let mut correlations = Correlations::new(u64::MAX);
        assert_eq!(correlations.allocate(), Some(u64::MAX));
        assert_eq!(correlations.allocate(), None);
        correlations.restore(u64::MAX);
        assert_eq!(correlations.allocate(), Some(u64::MAX));
        assert_eq!(correlations.allocate(), None);
    }

    #[tokio::test]
    async fn real_admission_exhausts_after_max_without_second_charge_or_frame() {
        let (inner, data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.correlations).next = Some(u64::MAX);
        let deadline = Instant::now() + Duration::from_secs(1);
        let (first_kind, _first_rx) = unary_sender();
        let (key, _) = inner
            .admit(route(1), Vec::new(), false, first_kind, deadline)
            .expect("u64::MAX is admitted once");
        assert_eq!(key.corr, u64::MAX);
        let charged = inner.queue_budget.used();
        assert_eq!(data_rx.len(), 1);

        let (second_kind, _second_rx) = unary_sender();
        let error = inner
            .admit(route(1), Vec::new(), false, second_kind, deadline)
            .expect_err("correlation space is exhausted");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "correlations_exhausted");
        assert_eq!(data_rx.len(), 1);
        assert_eq!(inner.queue_budget.used(), charged);
        assert!(
            inner.retired.load(Ordering::Acquire),
            "§8.3: a generation past u64::MAX must retire before another request"
        );
        assert!(
            inner.cancel.is_cancelled(),
            "retirement stops the writer and reader tasks"
        );

        drop(data_rx);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    /// A closed writer channel retires the generation, so a call already pending settles at once with
    /// `connection_retired` instead of at its deadline.
    #[tokio::test]
    async fn a_closed_writer_channel_retires_and_settles_the_pending_calls() {
        let (inner, data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(30);
        let (pending_kind, mut pending_rx) = unary_sender();
        inner
            .admit(route(1), Vec::new(), false, pending_kind, deadline)
            .expect("the first call is queued");
        let (claimed_kind, mut claimed_rx) = unary_sender();
        let (_, claimed) = inner
            .admit(route(1), Vec::new(), false, claimed_kind, deadline)
            .expect("the second call is queued");
        assert!(
            bridge_claims(&claimed),
            "the bridge starts the second call's write"
        );
        drop(data_rx);

        let (kind, _rx) = unary_sender();
        let error = inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect_err("a closed channel takes no frame");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "connection_retired");
        assert!(inner.retired.load(Ordering::Acquire));
        assert!(inner.cancel.is_cancelled());
        let settled = pending_rx
            .try_recv()
            .expect("the pending call is settled at once")
            .expect_err("with an error");
        assert_eq!(settled.code(), "connection_retired");
        assert_eq!(settled.outcome(), SendOutcome::NotSent);
        let settled = claimed_rx
            .try_recv()
            .expect("the claimed call is settled at once")
            .expect_err("with an error");
        assert_eq!(settled.code(), "connection_retired");
        assert_eq!(settled.outcome(), SendOutcome::OutcomeUnknown);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    /// Woken where a pending call settles, it records whether both queues are open there.
    struct QueuesAtSettlement {
        inner: Arc<Inner>,
        open: AtomicBool,
    }

    impl std::task::Wake for QueuesAtSettlement {
        fn wake(self: Arc<Self>) {
            let closed = self.inner.data_tx.is_closed() || self.inner.control_tx.is_closed();
            self.open.store(!closed, Ordering::Release);
        }
    }

    fn watch_settlement(
        inner: &Arc<Inner>,
        rx: &mut oneshot::Receiver<UnaryTerminal>,
    ) -> Arc<QueuesAtSettlement> {
        let watch = Arc::new(QueuesAtSettlement {
            inner: Arc::clone(inner),
            open: AtomicBool::new(false),
        });
        let waker = std::task::Waker::from(Arc::clone(&watch));
        assert!(
            Pin::new(rx)
                .poll(&mut Context::from_waker(&waker))
                .is_pending(),
            "the call is pending"
        );
        watch
    }

    /// The writer task's end by the drop of its future, before its first poll too, retires the generation while
    /// its queues are open, stops the generation's other tasks, and settles the pending call and the pending
    /// stream, each with its own send outcome.
    #[test]
    fn the_writers_end_retires_the_generation_and_settles_the_pending_calls() {
        for (polled, state, outcome) in [
            (true, HANDED, SendOutcome::NotSent),
            (true, WRITING, SendOutcome::OutcomeUnknown),
            (false, QUEUED, SendOutcome::NotSent),
        ] {
            let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
            let deadline = Instant::now() + Duration::from_secs(30);
            let (kind, mut rx) = unary_sender();
            let (_, publish) = inner
                .admit(route(1), Vec::new(), false, kind, deadline)
                .expect("the call is queued");
            let settlement = watch_settlement(&inner, &mut rx);
            let (items_tx, _items_rx) = mpsc::channel(1);
            let (terminal_tx, mut terminal_rx) = oneshot::channel();
            let stream_kind = PendingKind::Stream {
                items: items_tx,
                terminal: terminal_tx,
                _settled: CancellationToken::new().drop_guard(),
            };
            inner
                .admit(route(1), Vec::new(), false, stream_kind, deadline)
                .expect("the stream is queued");
            // `_writes` keeps the write uncompleted, so the writer's drop settles the call and no failed write does.
            let (write, _writes, _control_writes) = fake_ring_writer();
            let runtime = writer_runtime();
            runtime.spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
            if polled {
                runtime.block_on(tokio::task::yield_now());
            }
            if state == WRITING {
                assert!(claim_for_publish(&publish), "the bridge starts the write");
            }
            assert_eq!(
                publish.load(Ordering::Acquire),
                state,
                "polled={polled}: a polled writer has taken the call's frame"
            );
            drop(runtime);
            assert!(
                inner.retired.load(Ordering::Acquire),
                "polled={polled}: the writer's end retires the generation"
            );
            assert!(
                inner.cancel.is_cancelled(),
                "polled={polled}: the writer's end stops the reader and the bridge"
            );
            assert!(
                settlement.open.load(Ordering::Acquire),
                "polled={polled}: the queues stand open at the retirement"
            );
            let settled = rx
                .try_recv()
                .expect("the pending call is settled at once")
                .expect_err("with an error");
            assert_eq!(settled.code(), "connection_retired");
            assert_eq!(settled.outcome(), outcome);
            // No case starts the stream's write.
            let ended = terminal_rx
                .try_recv()
                .expect("the pending stream is settled at once")
                .expect_err("with an error");
            assert_eq!(ended.code(), "connection_retired");
            assert_eq!(ended.outcome(), SendOutcome::NotSent);
            assert_eq!(inner.queue_budget.used(), 0);
        }
    }

    /// Starts `end`, which ends the writer, on a thread of its own behind the next call's reserve.
    /// The thread waits for the admission the hook runs in, so the hook gives it up to 250 ms and does not join it:
    /// time for a writer that wrongly closes its queue without that wait to show it. A thread that starts later ends the
    /// writer behind the send, and no right writer depends on which it is.
    /// Yields the thread, and whether the queue stood open when the hook ended.
    fn end_the_writer_behind_the_next_reserve<T: Send + 'static>(
        inner: &Inner,
        end: impl FnOnce() -> T + Send + 'static,
    ) -> std::sync::mpsc::Receiver<(std::thread::JoinHandle<T>, bool)> {
        let queue = inner.data_tx.clone();
        let (ending_tx, ending) = std::sync::mpsc::channel();
        *lock_unpoisoned(&inner.after_reserve) = Some(Box::new(move || {
            let thread = std::thread::spawn(end);
            let waited = StdInstant::now();
            while !queue.is_closed() && waited.elapsed() < Duration::from_millis(250) {
                std::thread::sleep(Duration::from_millis(1));
            }
            ending_tx
                .send((thread, !queue.is_closed()))
                .expect("the test waits");
        }));
        ending
    }

    /// A call holds its reserved slot when the writer ends; the writer's end waits for the call's send and then
    /// settles it.
    #[test]
    fn a_writer_that_ends_between_a_calls_reserve_and_its_send_settles_the_call() {
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (write, _writes, _control_writes) = fake_ring_writer();
        let runtime = writer_runtime();
        runtime.spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        let ending = end_the_writer_behind_the_next_reserve(&inner, move || drop(runtime));
        let (kind, mut rx) = unary_sender();
        let deadline = Instant::now() + Duration::from_secs(30);
        inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("the call holds its slot");
        let (thread, open) = ending.try_recv().expect("the hook ran");
        thread.join().expect("the writer's runtime is dropped");
        assert!(inner.retired.load(Ordering::Acquire));
        assert!(open, "the queue stands open while the call holds its slot");
        let settled = rx
            .try_recv()
            .expect("the call is settled at once")
            .expect_err("with an error");
        assert_eq!(settled.code(), "connection_retired");
        assert_eq!(settled.outcome(), SendOutcome::NotSent);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    /// The waker of the data queue's reader. A frame's send wakes it on the sending thread, and it keeps whether
    /// the admission is held there.
    struct AdmissionAtSend {
        inner: Arc<Inner>,
        held: Mutex<Option<bool>>,
    }

    impl std::task::Wake for AdmissionAtSend {
        fn wake(self: Arc<Self>) {
            let held = matches!(
                self.inner.admission.try_lock(),
                Err(std::sync::TryLockError::WouldBlock)
            );
            *lock_unpoisoned(&self.held) = Some(held);
        }
    }

    /// A call's send runs inside its admission, the lock a retirement waits for
    /// (`closing_under_admission_blocks_a_late_enqueue`).
    #[test]
    fn a_call_holds_the_admission_through_its_send() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let at_send = Arc::new(AdmissionAtSend {
            inner: Arc::clone(&inner),
            held: Mutex::new(None),
        });
        let waker = std::task::Waker::from(Arc::clone(&at_send));
        assert!(
            data_rx
                .poll_recv(&mut Context::from_waker(&waker))
                .is_pending(),
            "the queue is empty"
        );
        let (kind, _rx) = unary_sender();
        let deadline = Instant::now() + Duration::from_secs(30);
        inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("the call is queued");
        assert_eq!(
            *lock_unpoisoned(&at_send.held),
            Some(true),
            "the send wakes the queue's reader inside the admission"
        );
    }

    /// A panic inside the writer's loop retires as every other end does: ahead of the queues' close, and behind the
    /// send of a call that holds its slot.
    #[test]
    fn a_writer_that_panics_retires_ahead_of_its_queues_close() {
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(30);
        let (kind, mut pending) = unary_sender();
        inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("the first call is queued");
        let settlement = watch_settlement(&inner, &mut pending);
        let (write, _writes, _control_writes) = fake_ring_writer();
        // This runtime has no timers, so the writer panics when it waits for the first call's write under a deadline.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("writer runtime");
        let writer = runtime.spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        let ending =
            end_the_writer_behind_the_next_reserve(&inner, move || runtime.block_on(writer));
        let (kind, mut reserved) = unary_sender();
        inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("the second call holds its slot");
        let (thread, open) = ending.try_recv().expect("the hook ran");
        let ended = thread.join().expect("the writer's runtime ran");
        assert!(ended.expect_err("the writer panicked").is_panic());
        assert!(inner.retired.load(Ordering::Acquire));
        assert!(open, "the queue stands open while the call holds its slot");
        assert!(
            settlement.open.load(Ordering::Acquire),
            "the queues stand open at the retirement"
        );
        for rx in [&mut pending, &mut reserved] {
            let settled = rx
                .try_recv()
                .expect("the call is settled at once")
                .expect_err("with an error");
            assert_eq!(settled.code(), "connection_retired");
            assert_eq!(settled.outcome(), SendOutcome::NotSent);
        }
        assert_eq!(inner.queue_budget.used(), 0);
    }

    /// Behind the writer's end the retirement has cleared the routes, so `close_route` finds nothing to close. A
    /// `close` that waits on its Goodbye at that end finds the connection retired and returns `Ok`; a `close_route`
    /// that waits so fails, and the calls of other routes read the writer's end and not the route's.
    #[tokio::test]
    async fn closes_at_the_writers_end_read_a_retired_connection() {
        for (waiting, whole, result, sibling_code) in [
            (false, false, Ok(()), "connection_retired"),
            (true, true, Ok(()), "owner_close"),
            (true, false, Err("connection_retired"), "connection_retired"),
        ] {
            let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
            let (write, _writes, _control_writes) = fake_ring_writer();
            let runtime = writer_runtime();
            runtime.spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
            let deadline = Instant::now() + Duration::from_secs(30);
            let (kind, mut sibling) = unary_sender();
            inner
                .admit(route(2), Vec::new(), false, kind, deadline)
                .expect("a call of the other route is queued");
            let client = Client {
                inner: Arc::clone(&inner),
            };
            let closed_route = ClientRoute {
                handle: route(1),
                generation: inner.generation,
            };
            let mut closing: Pin<Box<dyn Future<Output = Result<(), ClientError>> + '_>> = if whole
            {
                Box::pin(client.close())
            } else {
                Box::pin(client.close_route(closed_route))
            };
            if waiting {
                let mut idle = Context::from_waker(std::task::Waker::noop());
                assert!(closing.as_mut().poll(&mut idle).is_pending());
                assert_eq!(
                    inner.control_budget.used(),
                    HEADER_LEN,
                    "a Goodbye is queued"
                );
            }
            // A runtime is not dropped inside another one.
            std::thread::spawn(move || drop(runtime))
                .join()
                .expect("the writer's runtime is dropped");
            assert_eq!(
                closing.await.map_err(|error| error.code()),
                result,
                "waiting={waiting}, whole={whole}"
            );
            let settled = sibling
                .try_recv()
                .expect("the other route's call is settled")
                .expect_err("with an error");
            assert_eq!(
                settled.code(),
                sibling_code,
                "waiting={waiting}, whole={whole}"
            );
            assert_eq!(settled.outcome(), SendOutcome::NotSent);
        }
    }

    /// The authentication's timeout answers `handshake_timeout` at every stage; a wrong proof and three samples of
    /// the other errors answer `authentication_failed`.
    #[test]
    fn only_the_authentications_timeout_answers_handshake_timeout() {
        use crate::auth::AuthStage;
        for stage in [
            AuthStage::ClientHello,
            AuthStage::ServerProof,
            AuthStage::ClientAuth,
        ] {
            let timeout = AuthError::Timeout {
                stage,
                deadline: CLIENT_HANDSHAKE_TIMEOUT,
            };
            assert_eq!(
                authentication_error(timeout).code(),
                "handshake_timeout",
                "{stage:?}"
            );
        }
        let others = [
            AuthError::InvalidServerProof,
            AuthError::DaemonIdMismatch,
            AuthError::UnexpectedEof {
                stage: AuthStage::ServerProof,
                expected: 32,
                actual: 0,
            },
            AuthError::Io {
                stage: AuthStage::ClientHello,
                source: std::io::ErrorKind::BrokenPipe.into(),
            },
        ];
        for error in others {
            assert_eq!(authentication_error(error).code(), "authentication_failed");
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn close_wins_against_admission_blocked_on_pending() {
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let client = Arc::new(Client {
            inner: Arc::clone(&inner),
        });
        let pending = lock_unpoisoned(&inner.pending);
        let closer = {
            let client = Arc::clone(&client);
            tokio::spawn(async move { client.close().await })
        };
        while !inner.closed.load(Ordering::Acquire) {
            std::thread::yield_now();
        }
        loop {
            match inner.admission.try_lock() {
                Err(std::sync::TryLockError::WouldBlock) => break,
                Err(std::sync::TryLockError::Poisoned(_)) => panic!("admission lock poisoned"),
                Ok(guard) => drop(guard),
            }
            std::thread::yield_now();
        }
        let admission = {
            let inner = Arc::clone(&inner);
            tokio::task::spawn_blocking(move || {
                let (kind, _rx) = unary_sender();
                inner.admit(
                    route(1),
                    b"must-not-write".to_vec(),
                    false,
                    kind,
                    Instant::now() + Duration::from_secs(1),
                )
            })
        };
        drop(pending);
        let acknowledger = tokio::spawn(ack_controls(control_rx, 3));

        closer.await.unwrap().expect("close completes");
        acknowledger.await.unwrap();
        let error = admission
            .await
            .unwrap()
            .expect_err("close wins admission ordering");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "connection_retired");
        assert!(lock_unpoisoned(&inner.pending).is_empty());
        assert!(data_rx.is_empty(), "losing admission queues no write");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn exact_route_close_wins_against_admission_blocked_on_pending() {
        let (inner, data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let pending = lock_unpoisoned(&inner.pending);
        let closer = {
            let inner = Arc::clone(&inner);
            tokio::task::spawn_blocking(move || inner.settle_route(route(1)))
        };
        loop {
            match inner.admission.try_lock() {
                Err(std::sync::TryLockError::WouldBlock) => break,
                Err(std::sync::TryLockError::Poisoned(_)) => panic!("admission lock poisoned"),
                Ok(guard) => drop(guard),
            }
            std::thread::yield_now();
        }
        let admission = {
            let inner = Arc::clone(&inner);
            tokio::task::spawn_blocking(move || {
                let (kind, _rx) = unary_sender();
                inner.admit(
                    route(1),
                    b"must-not-write".to_vec(),
                    false,
                    kind,
                    Instant::now() + Duration::from_secs(1),
                )
            })
        };
        drop(pending);

        assert!(closer.await.unwrap(), "exact route was live");
        let error = admission
            .await
            .unwrap()
            .expect_err("closed route rejects admission");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "route_not_live");
        assert!(lock_unpoisoned(&inner.pending).is_empty());
        assert!(data_rx.is_empty(), "losing admission queues no write");
        assert!(lock_unpoisoned(&inner.routes).contains(&route(2)));
    }

    #[tokio::test]
    async fn admission_winning_is_settled_by_close() {
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(1);
        let (kind, rx) = unary_sender();
        let (_key, publish) = inner
            .admit(route(1), b"admitted".to_vec(), false, kind, deadline)
            .expect("admission wins");
        let client = Client {
            inner: Arc::clone(&inner),
        };
        let acknowledger = tokio::spawn(ack_controls(control_rx, 3));

        client.close().await.expect("close completes");
        acknowledger.await.unwrap();
        let error = rx.await.unwrap().expect_err("close settles admitted work");
        assert_eq!(error.code(), "owner_close");
        assert_eq!(classify(&publish), SendOutcome::NotSent);
        assert!(lock_unpoisoned(&inner.pending).is_empty());
        assert_eq!(data_rx.len(), 1, "admission queued exactly one frame");
    }

    #[tokio::test]
    async fn cancel_winning_queued_prevents_writer_claim_and_frame() {
        let (inner, data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(1);
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(route(1), b"must-not-send".to_vec(), false, kind, deadline)
            .expect("admitted");
        inner.cancel_key(key, "cancelled").expect("cancel queued");
        let error = rx.await.expect("settled").expect_err("cancelled");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(publish.load(Ordering::Acquire), CANCELLED);
        assert!(!bridge_claims(&publish));
        assert!(control_rx.try_recv().is_err(), "not-sent needs no Cancel");

        let (write, writes, _control_writes) = fake_ring_writer();
        let writer = tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(
            matches!(writes.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)),
            "cancel-winning queued request must publish no ring frame"
        );
        assert_eq!(inner.queue_budget.used(), 0);
        inner.cancel.cancel();
        writer.await.unwrap();
    }

    #[tokio::test]
    async fn writer_winning_cancel_is_outcome_unknown_and_queues_cancel() {
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                b"possibly-sent".to_vec(),
                false,
                kind,
                Instant::now() + Duration::from_secs(1),
            )
            .expect("admitted");
        assert!(bridge_claims(&publish), "writer wins QUEUED CAS");
        inner.cancel_key(key, "cancelled").expect("cancel writing");
        let error = rx.await.expect("settled").expect_err("cancelled");
        assert_eq!(error.outcome(), SendOutcome::OutcomeUnknown);
        let cancel = control_rx.recv().await.expect("Cancel queued");
        assert_eq!(cancel.header.ty, FrameType::Cancel);
        assert_eq!(publish.load(Ordering::Acquire), WRITING);
        drop(data_rx.recv().await);
        drop(cancel);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    /// A runtime for the writer alone: it polls only inside `block_on`, and its drop ends the writer.
    fn writer_runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("writer runtime")
    }

    /// A bridge stand-in: the writer's data and control lanes, received by the test.
    fn fake_ring_writer() -> (
        RingWriteSender,
        std::sync::mpsc::Receiver<RingWrite>,
        std::sync::mpsc::Receiver<RingWrite>,
    ) {
        let (tx, writes) = std::sync::mpsc::sync_channel(WRITER_WINDOW);
        let (control_tx, control_writes) = std::sync::mpsc::sync_channel(WRITER_WINDOW);
        let wake = Arc::new(
            rustix::event::eventfd(
                0,
                rustix::event::EventfdFlags::CLOEXEC | rustix::event::EventfdFlags::NONBLOCK,
            )
            .unwrap(),
        );
        (
            RingWriteSender {
                tx,
                control_tx,
                wake,
            },
            writes,
            control_writes,
        )
    }

    async fn settle_one_write_with(failure: SendFailure) -> CallError {
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, rx) = unary_sender();
        let (_key, publish) = inner
            .admit(
                route(1),
                b"never-reserved".to_vec(),
                false,
                kind,
                Instant::now() + Duration::from_secs(5),
            )
            .expect("admitted");
        let (write, writes, _control_writes) = fake_ring_writer();
        let writer = tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        let ring_write = tokio::task::spawn_blocking(move || {
            writes
                .recv_timeout(Duration::from_secs(2))
                .expect("writer hands the frame to the bridge")
        })
        .await
        .expect("bridge receive task");
        assert!(claim_for_publish(&publish), "the bridge starts the write");
        ring_write
            .completed
            .send(Err(failure))
            .expect("writer awaits completion");
        writer.await.expect("writer exits after retiring");
        assert!(inner.retired.load(Ordering::Acquire));
        rx.await.expect("settled").expect_err("retired")
    }

    #[tokio::test]
    async fn an_operation_that_expires_before_publication_fails_alone() {
        // The bridge refuses to commit past the operation deadline; the writer treats that as a per-frame zero-byte failure and keeps the generation.
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, _rx) = unary_sender();
        let expires = Instant::now() + Duration::from_millis(20);
        let (_key, publish) = inner
            .admit(route(1), b"late".to_vec(), false, kind, expires)
            .expect("admitted");
        let (write, writes, _control_writes) = fake_ring_writer();
        let writer = tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        let ring_write = tokio::task::spawn_blocking(move || {
            writes
                .recv_timeout(Duration::from_secs(2))
                .expect("writer hands the frame to the bridge")
        })
        .await
        .expect("bridge receive task");
        assert_eq!(ring_write.commit_by, expires.into_std());
        assert!(claim_for_publish(&publish), "the bridge starts the write");
        tokio::time::sleep_until(expires + Duration::from_millis(5)).await;
        // The bridge restores `QUEUED` before it reports the expiry.
        assert!(
            publish
                .compare_exchange(WRITING, QUEUED, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        );
        ring_write
            .completed
            .send(Ok(Publication::Expired))
            .expect("writer awaits completion");
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "an expired operation must not retire the generation"
        );
        assert_eq!(publish.load(Ordering::Acquire), QUEUED);
        inner.cancel.cancel();
        writer.await.expect("writer exits on cancel");
    }

    #[tokio::test]
    async fn retirement_settles_frames_waiting_behind_a_blocked_head_as_not_sent() {
        // Frames the writer handed to the bridge but the bridge has not started are `HANDED`, which proves zero bytes reached the ring.
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut receivers = Vec::new();
        let mut publishes = Vec::new();
        for _ in 0..3 {
            let (kind, rx) = unary_sender();
            let (_key, publish) = inner
                .admit(route(1), Vec::new(), false, kind, deadline)
                .expect("admitted");
            receivers.push(rx);
            publishes.push(publish);
        }
        let (write, writes, _control_writes) = fake_ring_writer();
        let writer = tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        // The bridge takes the head and blocks on ring capacity; the rest wait in its channel.
        let head = tokio::task::spawn_blocking(move || {
            let head = writes
                .recv_timeout(Duration::from_secs(2))
                .expect("writer hands the head to the bridge");
            (head, writes)
        })
        .await
        .expect("bridge receive task");
        let (head, writes) = head;
        assert!(claim_for_publish(&publishes[0]));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(publishes[1].load(Ordering::Acquire), HANDED);
        assert_eq!(publishes[2].load(Ordering::Acquire), HANDED);

        inner.retire("connection_goodbye");
        let mut outcomes = Vec::new();
        for rx in receivers {
            outcomes.push(rx.await.expect("settled").expect_err("retired").outcome());
        }
        assert_eq!(
            outcomes[0],
            SendOutcome::OutcomeUnknown,
            "the head may have been written"
        );
        assert_eq!(outcomes[1], SendOutcome::NotSent);
        assert_eq!(outcomes[2], SendOutcome::NotSent);
        drop(head);
        drop(writes);
        writer.await.expect("writer exits on cancel");
    }

    #[tokio::test]
    async fn a_frame_cancelled_while_handed_is_skipped_by_the_bridge() {
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(5),
            )
            .expect("admitted");
        assert!(claim_for_write(&publish), "the writer takes the frame");
        inner.cancel_key(key, "cancelled").expect("cancel");
        let error = rx.await.expect("settled").expect_err("cancelled");
        assert_eq!(
            error.outcome(),
            SendOutcome::NotSent,
            "a handed frame has not reached the ring"
        );
        assert!(
            !claim_for_publish(&publish),
            "the bridge must skip a cancelled frame"
        );
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn a_duplicate_bind_terminal_during_publication_is_dropped() {
        // The bind was delivered to its caller (so it is `publishing`); a duplicate unmatched terminal must not release it.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let (tx, _rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                control,
                Vec::new(),
                false,
                PendingKind::Unary(tx),
                Instant::now() + Duration::from_secs(60),
            )
            .expect("control request admitted");
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);
        let bound = RouteHandle {
            channel: 9,
            epoch: 3,
        };
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": bound.channel,
            "route_epoch": bound.epoch,
        }))
        .expect("body encodes");
        let header = |corr: u64| EnvelopeHeader {
            len: u32::try_from(body.len()).expect("fits"),
            ty: FrameType::Response,
            flags: response_flags(false, false),
            channel: 0,
            epoch: 0,
            corr,
        };
        inner.dispatch(header(key.corr), body.clone(), ByteCharge::none());
        assert!(lock_unpoisoned(&inner.binds).publishing.contains(&bound));
        // The duplicate arrives before `open_route` inserts the handle.
        inner.dispatch(header(key.corr), body.clone(), ByteCharge::none());
        assert!(
            control_rx.try_recv().is_err(),
            "a duplicate terminal for a bind being published sends no Goodbye"
        );
        assert!(lock_unpoisoned(&inner.binds).publishing.contains(&bound));
        assert!(!inner.retired.load(Ordering::Acquire));
        // The same handle from a different correlation is a distinct bind that reused it.
        inner.dispatch(header(key.corr + 1), body, ByteCharge::none());
        assert!(
            inner.retired.load(Ordering::Acquire),
            "a reused handle from another correlation retires"
        );
    }

    #[test]
    fn a_route_from_another_client_generation_is_not_live() {
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let client = Client {
            inner: Arc::clone(&inner),
        };
        let own = ClientRoute {
            handle: route(1),
            generation: inner.generation,
        };
        assert_eq!(client.require_route(own).expect("own route"), route(1));
        let stale = ClientRoute {
            handle: route(1),
            generation: inner.generation + 1,
        };
        let error = client
            .require_route(stale)
            .expect_err("a handle from another generation names nothing here");
        assert_eq!(error.code(), "route_not_live");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        drop(client);
    }

    #[tokio::test]
    async fn a_route_goodbye_that_races_the_bind_is_not_published() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let bound = RouteHandle {
            channel: 9,
            epoch: 3,
        };
        // An unknown route `Goodbye` is an idempotent no-op and leaves no record.
        inner.settle_route_from_host(bound);
        assert!(lock_unpoisoned(&inner.binds).torn_down.is_empty());
        let responder_inner = Arc::clone(&inner);
        let responder = tokio::spawn(async move {
            let frame = data_rx.recv().await.expect("route.open request");
            let body = serde_json::to_vec(&serde_json::json!({
                "op": "route.open",
                "route_channel": bound.channel,
                "route_epoch": bound.epoch,
            }))
            .expect("body encodes");
            responder_inner.dispatch(
                EnvelopeHeader {
                    len: u32::try_from(body.len()).expect("fits"),
                    ty: FrameType::Response,
                    flags: response_flags(false, false),
                    channel: 0,
                    epoch: 0,
                    corr: frame.header.corr,
                },
                body,
                ByteCharge::none(),
            );
            // The bind is delivered but `open_route` has not run yet; the host closes the route now.
            assert!(
                responder_inner
                    .binds
                    .lock()
                    .expect("binds lock")
                    .publishing
                    .contains(&bound)
            );
            responder_inner.settle_route_from_host(bound);
        });
        let client = Client {
            inner: Arc::clone(&inner),
        };
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let error = client
            .open_route(target, identity_fixture())
            .await
            .expect_err("a route the host already closed is not published");
        assert_eq!(error.code(), "route_gone");
        assert_eq!(error.outcome(), SendOutcome::Terminal);
        assert!(!lock_unpoisoned(&inner.routes).contains(&bound));
        {
            let binds = lock_unpoisoned(&inner.binds);
            assert!(binds.torn_down.is_empty(), "the record is consumed");
            assert!(binds.publishing.is_empty());
        }
        responder.await.expect("responder");
        drop(client);
    }

    #[tokio::test]
    async fn a_cancel_stays_behind_the_request_it_governs() {
        // `Cancel` follows the data lane so it publishes after the request it names.
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, _rx) = unary_sender();
        let (key, _publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(5),
            )
            .expect("admitted");
        let (write, writes, control_writes) = fake_ring_writer();
        let writer = tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        let request = tokio::task::spawn_blocking(move || {
            let request = writes
                .recv_timeout(Duration::from_secs(2))
                .expect("request reaches the bridge");
            (request, writes)
        })
        .await
        .expect("bridge receive task");
        let (request, writes) = request;
        inner
            .send_control(
                FrameType::Cancel,
                pure_header_flags(),
                FrameId {
                    channel: key.channel,
                    epoch: key.epoch,
                    corr: key.corr,
                },
                None,
            )
            .expect("cancel admitted");
        let cancel = tokio::task::spawn_blocking(move || {
            writes
                .recv_timeout(Duration::from_secs(2))
                .expect("the Cancel follows the request on the data lane")
        })
        .await
        .expect("bridge receive task");
        assert_eq!(cancel.header.ty, FrameType::Cancel);
        assert!(
            control_writes.try_recv().is_err(),
            "a Cancel never takes the liveness lane"
        );
        inner.retire("test_done");
        drop(request);
        drop(cancel);
        writer.await.expect("writer exits on cancel");
    }

    #[tokio::test]
    async fn a_pong_bypasses_a_data_backlog_that_fills_the_window() {
        // One in-flight slot is reserved for controls, and controls ride their own lane to the bridge.
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut receivers = Vec::new();
        for _ in 0..(WRITER_WINDOW - 1) {
            let (kind, rx) = unary_sender();
            inner
                .admit(route(1), Vec::new(), false, kind, deadline)
                .expect("admitted");
            receivers.push(rx);
        }
        let (write, writes, control_writes) = fake_ring_writer();
        let writer = tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx));
        // The bridge holds every data frame without completing it.
        let held = tokio::task::spawn_blocking(move || {
            let held: Vec<RingWrite> = (0..(WRITER_WINDOW - 1))
                .map(|_| {
                    writes
                        .recv_timeout(Duration::from_secs(2))
                        .expect("writer fills the data window")
                })
                .collect();
            (held, writes)
        })
        .await
        .expect("bridge receive task");
        let (held, writes) = held;
        // A causal control queued first must not take the liveness slot.
        inner
            .send_control(
                FrameType::Goodbye,
                pure_header_flags(),
                FrameId::routed(route(2), 0),
                None,
            )
            .expect("goodbye admitted");
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert!(
            writes.try_recv().is_err(),
            "a Goodbye waits for a data slot rather than taking the Pong slot"
        );
        inner
            .send_control(
                FrameType::Pong,
                pure_header_flags(),
                FrameId::control(7),
                None,
            )
            .expect("reserved control admitted");
        let pong = tokio::task::spawn_blocking(move || {
            control_writes
                .recv_timeout(Duration::from_secs(2))
                .expect("the Pong reaches the bridge's control lane while data is blocked")
        })
        .await
        .expect("control receive task");
        assert_eq!(pong.header.ty, FrameType::Pong);
        // The control's completion is reaped while the data head is still blocked.
        let charged = inner.control_budget.used();
        assert!(
            charged > 0,
            "the Pong holds a control charge until it completes"
        );
        pong.completed
            .send(Ok(Publication::Published))
            .expect("writer awaits the control completion");
        tokio::time::timeout(Duration::from_secs(2), async {
            while inner.control_budget.used() == charged {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .expect("a completed control releases its charge behind a blocked data head");
        // Completing one data frame frees a slot; the held Goodbye is handed on the data lane.
        let mut held = held;
        let first = held.remove(0);
        first
            .completed
            .send(Ok(Publication::Published))
            .expect("writer awaits the data completion");
        let goodbye = tokio::task::spawn_blocking(move || {
            writes
                .recv_timeout(Duration::from_secs(2))
                .expect("the held Goodbye follows once a data slot opens")
        })
        .await
        .expect("bridge receive task");
        assert_eq!(goodbye.header.ty, FrameType::Goodbye);
        inner.retire("test_done");
        drop(held);
        writer.await.expect("writer exits on cancel");
    }

    #[tokio::test]
    async fn a_failed_write_is_not_sent_unless_ring_space_was_reserved() {
        // `Deadline` and `Unreserved` failures publish zero bytes and settle `NotSent`;
        // `Reserved` fails after `commit` may have published the frame, so it stays
        // `OutcomeUnknown`.
        for (failure, outcome) in [
            (SendFailure::Deadline, SendOutcome::NotSent),
            (SendFailure::Unreserved, SendOutcome::NotSent),
            (SendFailure::Reserved, SendOutcome::OutcomeUnknown),
        ] {
            let error = settle_one_write_with(failure).await;
            assert_eq!(error.outcome(), outcome, "{failure:?}");
            assert_eq!(error.code(), "write_failed");
        }
    }

    #[tokio::test]
    async fn failed_cancel_enqueue_keeps_outcome_unknown() {
        let (inner, mut data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                b"possibly-sent".to_vec(),
                false,
                kind,
                Instant::now() + Duration::from_secs(1),
            )
            .expect("admitted");
        assert!(bridge_claims(&publish), "writer claims the request");
        // Retiring without draining pending makes the best-effort `Cancel` enqueue fail with `NotSent`.
        inner.retired.store(true, Ordering::Release);

        let error = inner
            .cancel_key(key, "cancelled")
            .expect_err("Cancel cannot be queued on a retired generation");
        assert_eq!(
            error.outcome(),
            SendOutcome::OutcomeUnknown,
            "a claimed request stays possibly-sent when its Cancel cannot be queued"
        );
        assert_eq!(error.code(), "generation_retired");
        let settled = rx.await.expect("settled").expect_err("cancelled");
        assert_eq!(settled.outcome(), SendOutcome::OutcomeUnknown);
        drop(data_rx.recv().await);
        drop(control_rx);
    }

    #[tokio::test]
    async fn settled_stream_retires_its_deadline_watcher() {
        // `cancel_key` and terminal-frame dispatch settle through different paths; removing the watcher entry is the only cleanup common to both.
        for terminal in [None, Some(FrameType::StreamEnd)] {
            let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
            let (items_tx, _items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
            let (terminal_tx, terminal_rx) = oneshot::channel();
            let settled = CancellationToken::new();
            let (key, _publish) = inner
                .admit(
                    route(1),
                    Vec::new(),
                    false,
                    PendingKind::Stream {
                        items: items_tx,
                        terminal: terminal_tx,
                        _settled: settled.clone().drop_guard(),
                    },
                    Instant::now() + Duration::from_secs(600),
                )
                .expect("stream admitted");
            assert!(
                !settled.is_cancelled(),
                "the watcher must stay armed while the stream is live"
            );
            drop(data_rx.recv().await);

            match terminal {
                None => {
                    inner.cancel_key(key, "cancelled").expect("stream settled");
                }
                Some(ty) => inner.dispatch(
                    EnvelopeHeader {
                        len: 0,
                        ty,
                        flags: response_flags(false, true),
                        channel: key.channel,
                        epoch: key.epoch,
                        corr: key.corr,
                    },
                    Vec::new(),
                    ByteCharge::none(),
                ),
            }

            assert!(
                settled.is_cancelled(),
                "settling via {terminal:?} must retire the watcher instead of \
                 leaving it asleep until the deadline"
            );
            assert!(lock_unpoisoned(&inner.pending).is_empty());
            let _ = terminal_rx.await;
        }
    }

    #[tokio::test]
    async fn cancels_cannot_exhaust_the_pong_reserve() {
        let (inner, mut data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut cancelled = 0usize;
        for _ in 0..CLIENT_CONTROL_QUEUE_FRAMES {
            let (kind, _rx) = unary_sender();
            let (key, publish) = inner
                .admit(route(1), Vec::new(), false, kind, deadline)
                .expect("admitted");
            assert!(bridge_claims(&publish));
            drop(data_rx.recv().await);
            // A possibly-sent request queues a best-effort Cancel until its own ceiling.
            match inner.cancel_key(key, "cancelled") {
                Ok(_) => cancelled += 1,
                Err(error) => {
                    assert_eq!(error.code(), "control_capacity_exhausted");
                    assert!(
                        !inner.retired.load(Ordering::Acquire),
                        "an over-limit Cancel is dropped, not fatal"
                    );
                }
            }
        }
        assert_eq!(cancelled, CLIENT_CANCEL_QUEUE_FRAMES);
        assert_eq!(control_rx.len(), CLIENT_CANCEL_QUEUE_FRAMES);
        // Goodbyes fill the cleanup ceiling but not the Pong reserve.
        for i in 0..(CLIENT_CLEANUP_QUEUE_FRAMES - CLIENT_CANCEL_QUEUE_FRAMES) {
            inner
                .send_control(
                    FrameType::Goodbye,
                    pure_header_flags(),
                    FrameId::routed(
                        RouteHandle {
                            channel: 100 + i as u16,
                            epoch: 1,
                        },
                        0,
                    ),
                    None,
                )
                .expect("Goodbye admits up to the cleanup ceiling");
        }
        assert!(
            inner
                .send_control(
                    FrameType::Goodbye,
                    pure_header_flags(),
                    FrameId::routed(
                        RouteHandle {
                            channel: 200,
                            epoch: 1
                        },
                        0
                    ),
                    None,
                )
                .is_err(),
            "a Goodbye past the cleanup ceiling is refused"
        );
        assert!(
            inner.retired.load(Ordering::Acquire),
            "a refused Goodbye is fatal, as before"
        );
        // A fresh generation: the Pong reserve is untouchable by cleanup traffic.
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        for i in 0..CLIENT_CLEANUP_QUEUE_FRAMES {
            inner
                .send_control(
                    FrameType::Goodbye,
                    pure_header_flags(),
                    FrameId::routed(
                        RouteHandle {
                            channel: 100 + i as u16,
                            epoch: 1,
                        },
                        0,
                    ),
                    None,
                )
                .expect("Goodbye admits up to the cleanup ceiling");
        }
        inner
            .send_control(
                FrameType::Pong,
                pure_header_flags(),
                FrameId::control(9),
                None,
            )
            .expect("Pong admits from its reserve");
        assert!(!inner.retired.load(Ordering::Acquire));
        inner.retire("test_done");
    }

    #[test]
    fn a_duplicate_op_tag_is_never_read_as_a_valid_tag() {
        assert!(!is_tagged_control_body(
            br#"{"op":"route.open","op":"future"}"#
        ));
        assert!(!names_route_open(
            br#"{"op":"route.open","op":"future","route_channel":7,"route_epoch":77}"#
        ));
        assert_eq!(control_op(br#"{"op":"wrong","op":"host.shutdown"}"#), None);
        assert_eq!(
            control_op(br#"{"op":"host.shutdown","x":1,"x":2}"#).as_deref(),
            Some("host.shutdown")
        );
    }

    /// Dispatches a `route.open` response binding `handle` for the pending correlation `corr`.
    fn deliver_bind(inner: &Arc<Inner>, corr: u64, handle: RouteHandle) {
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": handle.channel,
            "route_epoch": handle.epoch,
        }))
        .expect("body encodes");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: 0,
                epoch: 0,
                corr,
            },
            body,
            ByteCharge::none(),
        );
    }

    /// Admits a unary control request and drains its queued frame.
    fn open_control(
        inner: &Arc<Inner>,
        data_rx: &mut mpsc::Receiver<QueuedFrame>,
    ) -> (
        PendingKey,
        oneshot::Receiver<Result<RetainedResponse, CallError>>,
    ) {
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let (tx, rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                control,
                Vec::new(),
                false,
                PendingKind::Unary(tx),
                Instant::now() + Duration::from_secs(60),
            )
            .expect("control request admitted");
        assert!(bridge_claims(&publish));
        let _ = data_rx.try_recv();
        (key, rx)
    }

    #[tokio::test]
    async fn a_reused_channel_must_advance_its_epoch() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deliver = |key: PendingKey, handle: RouteHandle| deliver_bind(&inner, key.corr, handle);
        let open = open_control;
        let first = RouteHandle {
            channel: 40,
            epoch: 77,
        };
        let (key, rx) = open(&inner, &mut data_rx);
        deliver(key, first);
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "first bind is legal"
        );
        drop(rx);
        // The opener never inserted it, so the route is fully cleaned up on the client.
        lock_unpoisoned(&inner.binds).publishing.remove(&first);
        // The same channel at a strictly greater epoch is a legal reuse.
        let (key, _rx) = open(&inner, &mut data_rx);
        deliver(
            key,
            RouteHandle {
                channel: 40,
                epoch: 78,
            },
        );
        assert!(!inner.retired.load(Ordering::Acquire));
        lock_unpoisoned(&inner.binds).publishing.clear();
        // The old epoch again is not.
        let (key, _rx) = open(&inner, &mut data_rx);
        deliver(key, first);
        assert!(inner.retired.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn a_repeated_bind_terminal_after_close_is_dropped() {
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let handle = RouteHandle {
            channel: 41,
            epoch: 5,
        };
        let (key, rx) = open_control(&inner, &mut data_rx);
        deliver_bind(&inner, key.corr, handle);
        rx.await.expect("settled").expect("bind delivered");
        // The opener publishes the route, the caller uses it, then closes it.
        {
            let mut binds = lock_unpoisoned(&inner.binds);
            assert!(binds.publishing.remove(&handle));
            lock_unpoisoned(&inner.routes).insert(handle);
        }
        assert!(inner.settle_route(handle));
        while control_rx.try_recv().is_ok() {}
        // A delayed repeat of the delivering response is a duplicate terminal (§6.2): no
        // cleanup `Goodbye`, no retirement.
        deliver_bind(&inner, key.corr, handle);
        assert!(!inner.retired.load(Ordering::Acquire));
        assert!(
            control_rx.try_recv().is_err(),
            "a duplicate terminal sends nothing"
        );
        // The same handle under a different correlation is a distinct bind that failed to
        // advance the epoch.
        deliver_bind(&inner, key.corr + 1, handle);
        assert!(inner.retired.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn a_bind_refused_by_retention_still_claims_its_epoch() {
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let _exhausted = inner
            .unary_budget
            .charge(CLIENT_RETAINED_RESPONSE_BYTES)
            .expect("the whole retention budget");
        let handle = RouteHandle {
            channel: 42,
            epoch: 3,
        };
        let (key, rx) = open_control(&inner, &mut data_rx);
        deliver_bind(&inner, key.corr, handle);
        let error = rx
            .await
            .expect("settled")
            .expect_err("retention is exhausted");
        assert_eq!(error.code(), "response_retention_exhausted");
        assert_eq!(
            error.outcome(),
            SendOutcome::Terminal,
            "the reader observed the host terminal; only the local copy is lost"
        );
        assert!(!inner.retired.load(Ordering::Acquire));
        let cleanup = control_rx
            .try_recv()
            .expect("the abandoned bind is released");
        assert_eq!(cleanup.header.ty, FrameType::Goodbye);
        assert_eq!(cleanup.header.channel, handle.channel);
        assert_eq!(cleanup.header.epoch, handle.epoch);
        // The host installed the route even though this client discarded it, so a later bind
        // on the channel must still outrank it.
        drop(_exhausted);
        let (key, _rx) = open_control(&inner, &mut data_rx);
        deliver_bind(&inner, key.corr, handle);
        assert!(inner.retired.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn a_reused_host_ping_correlation_retires() {
        let (inner, _data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let ping = |corr: u64| EnvelopeHeader {
            len: 0,
            ty: FrameType::Ping,
            flags: pure_header_flags(),
            channel: 0,
            epoch: 0,
            corr,
        };
        inner.dispatch(ping(5), Vec::new(), ByteCharge::none());
        inner.dispatch(ping(6), Vec::new(), ByteCharge::none());
        assert_eq!(control_rx.try_recv().expect("pong").header.corr, 5);
        assert_eq!(control_rx.try_recv().expect("pong").header.corr, 6);
        assert!(!inner.retired.load(Ordering::Acquire));
        // A repeat, then (on a fresh generation) a step backwards, each retire.
        inner.dispatch(ping(6), Vec::new(), ByteCharge::none());
        assert!(inner.retired.load(Ordering::Acquire));
        assert!(
            control_rx.try_recv().is_err(),
            "no Pong for a reused correlation"
        );

        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        inner.dispatch(ping(9), Vec::new(), ByteCharge::none());
        inner.dispatch(ping(3), Vec::new(), ByteCharge::none());
        assert!(inner.retired.load(Ordering::Acquire));
    }

    #[test]
    fn a_host_code_at_the_host_limit_survives_the_prefix() {
        let code = "c".repeat(MAX_ERROR_CODE_BYTES);
        let body = serde_json::to_vec(&serde_json::json!({"code": code, "message": "m"})).unwrap();
        let error = control_terminal(&body).expect("canonical body");
        assert_eq!(error.code(), format!("host.{code}"));
        let over = "c".repeat(MAX_ERROR_CODE_BYTES + 1);
        let body = serde_json::to_vec(&serde_json::json!({"code": over, "message": "m"})).unwrap();
        assert_eq!(
            control_terminal(&body).expect("canonical body").code(),
            "host.remote_error"
        );
        // A frame-sized code is bounded during the scan rather than copied.
        let huge = "c".repeat(1 << 20);
        let body = serde_json::to_vec(&serde_json::json!({"code": huge, "message": "m"})).unwrap();
        assert_eq!(
            control_terminal(&body).expect("canonical body").code(),
            "host.remote_error"
        );
    }

    #[test]
    fn rejected_deep_facts_are_dropped_without_recursion() {
        // Deeper than any stack the derived destructor could unwind; only the iterative drop survives.
        let mut deep = Value::Null;
        for _ in 0..1_000_000 {
            deep = Value::Array(vec![deep]);
        }
        drop_json_iteratively(deep);
        // Wide containers are consumed through their own iterators, one child at a time.
        let wide = Value::Array(
            (0..1_000_000)
                .map(|_| Value::Array(vec![Value::Null]))
                .collect(),
        );
        drop_json_iteratively(wide);
        let mut map = serde_json::Map::new();
        for i in 0..100_000 {
            map.insert(i.to_string(), Value::Array(vec![Value::Null]));
        }
        drop_json_iteratively(Value::Object(map));
    }

    #[tokio::test]
    async fn an_unmatched_bind_on_a_live_channel_at_another_epoch_retires() {
        let (inner, _data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let live = route(1);
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": live.channel,
            "route_epoch": live.epoch + 40,
        }))
        .expect("body encodes");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: 0,
                epoch: 0,
                corr: 4242,
            },
            body,
            ByteCharge::none(),
        );
        assert!(inner.retired.load(Ordering::Acquire));
        assert!(
            control_rx.try_recv().is_err(),
            "the generation retires instead of sending a route Goodbye"
        );
    }

    #[test]
    fn a_route_open_response_with_duplicate_recognized_fields_is_invalid() {
        assert!(
            parse_route_open(
                br#"{"op":"route.open","route_channel":9,"route_channel":8,"route_epoch":3}"#
            )
            .is_err()
        );
        // Unknown members count toward the §7.1 control nesting bound.
        let deep_unknown = format!(
            r#"{{"op":"route.open","route_channel":9,"route_epoch":3,"x":{}1{}}}"#,
            "[".repeat(crate::control::MAX_CONTROL_DEPTH),
            "]".repeat(crate::control::MAX_CONTROL_DEPTH)
        );
        assert!(parse_route_open(deep_unknown.as_bytes()).is_err());
        let shallow_unknown = r#"{"op":"route.open","route_channel":9,"route_epoch":3,"x":[[1]]}"#;
        assert!(parse_route_open(shallow_unknown.as_bytes()).is_ok());
        assert!(
            parse_route_open(
                br#"{"op":"route.open","route_channel":9,"route_epoch":3,"x":1,"x":2}"#
            )
            .is_ok(),
            "repeated unknown members are ignored"
        );
    }

    #[tokio::test]
    async fn a_matched_bind_for_a_live_channel_retires_at_any_epoch_before_retention() {
        // The channel scan retires an overlapping live channel before retention accounting;
        // otherwise full retention releases the new handle with `Goodbye`.
        let live = route(1);
        for (epoch, retention_full) in [
            (live.epoch, false),
            (live.epoch + 40, false),
            (live.epoch + 1, true),
        ] {
            let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
            assert!(lock_unpoisoned(&inner.routes).contains(&live));
            let deadline = Instant::now() + Duration::from_secs(60);
            let deliver = |key: PendingKey, body: Vec<u8>| {
                inner.dispatch(
                    EnvelopeHeader {
                        len: u32::try_from(body.len()).expect("fits"),
                        ty: FrameType::Response,
                        flags: response_flags(false, false),
                        channel: key.channel,
                        epoch: key.epoch,
                        corr: key.corr,
                    },
                    body,
                    ByteCharge::none(),
                );
            };
            if retention_full {
                let (kind, _filler_rx) = unary_sender();
                let (filler, publish) = inner
                    .admit(route(1), Vec::new(), false, kind, deadline)
                    .expect("admitted");
                assert!(bridge_claims(&publish));
                drop(data_rx.recv().await);
                deliver(filler, vec![0u8; CLIENT_RETAINED_RESPONSE_BYTES]);
            }

            let (tx, _rx) = oneshot::channel();
            let (key, publish) = inner
                .admit(
                    RouteHandle {
                        channel: 0,
                        epoch: 0,
                    },
                    Vec::new(),
                    false,
                    PendingKind::Unary(tx),
                    deadline,
                )
                .expect("control request admitted");
            assert!(bridge_claims(&publish));
            drop(data_rx.recv().await);
            let body = serde_json::to_vec(&serde_json::json!({
                "op": "route.open",
                "route_channel": live.channel,
                "route_epoch": epoch,
            }))
            .expect("body encodes");
            deliver(key, body);
            assert!(
                inner.retired.load(Ordering::Acquire),
                "epoch {epoch}, retention_full {retention_full}"
            );
            assert!(
                control_rx.try_recv().is_err(),
                "the overlap retires rather than releasing the new handle"
            );
        }
    }

    #[tokio::test]
    async fn route_settlement_never_floods_the_reserved_control_queue() {
        // Sending one `Cancel` per claimed request can exhaust the 32 reserved control slots; `send_control` then retires the generation and disconnects unrelated routes.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let route = route(1);
        lock_unpoisoned(&inner.routes).insert(route);
        for _ in 0..CLIENT_CONTROL_QUEUE_FRAMES + 1 {
            let (kind, _rx) = unary_sender();
            let (_key, publish) = inner
                .admit(
                    route,
                    Vec::new(),
                    false,
                    kind,
                    Instant::now() + Duration::from_secs(60),
                )
                .expect("admitted");
            // Claiming a request classifies its settlement as possibly sent, which requires a `Cancel`.
            assert!(bridge_claims(&publish));
            drop(data_rx.recv().await);
        }

        assert!(inner.settle_route(route));

        assert!(
            !inner.retired.load(Ordering::Acquire),
            "route settlement must not retire the generation"
        );
        assert!(
            control_rx.try_recv().is_err(),
            "route Goodbye already settles the host side; per-correlation Cancel adds only overflow risk"
        );
        assert!(lock_unpoisoned(&inner.pending).is_empty());
    }

    #[test]
    fn inbound_validation_enforces_the_direct_profile_table() {
        let header =
            |ty: FrameType, channel: u16, epoch: u32, corr: u64, len: u32| EnvelopeHeader {
                len,
                ty,
                flags: if ty.is_pure_header() {
                    pure_header_flags()
                } else {
                    Flags::new(false, Priority::Interactive, false)
                },
                channel,
                epoch,
                corr,
            };

        assert!(validate_inbound(&header(FrameType::Response, 0, 0, 7, 4)).is_ok());
        assert!(validate_inbound(&header(FrameType::Response, 3, 9, 7, 4)).is_ok());
        assert!(validate_inbound(&header(FrameType::StreamData, 3, 9, 7, 4)).is_ok());
        assert!(validate_inbound(&header(FrameType::StreamEnd, 3, 9, 7, 0)).is_ok());
        assert!(validate_inbound(&header(FrameType::Push, 3, 9, 0, 4)).is_ok());

        assert!(validate_inbound(&header(FrameType::Response, 3, 0, 7, 4)).is_ok());

        assert!(validate_inbound(&header(FrameType::StreamEnd, 3, 9, 7, 1)).is_err());

        assert!(validate_inbound(&header(FrameType::Push, 3, 9, 5, 4)).is_err());

        // §7.1 caps channel-0 bodies at 65,536 bytes.
        assert!(
            validate_inbound(&header(FrameType::Response, 0, 0, 7, MAX_CONTROL_BODY_LEN)).is_ok()
        );
        assert!(
            validate_inbound(&header(
                FrameType::Response,
                0,
                0,
                7,
                MAX_CONTROL_BODY_LEN + 1
            ))
            .is_err()
        );
        // A routed body is opaque and keeps the framing cap.
        assert!(
            validate_inbound(&header(
                FrameType::Response,
                3,
                9,
                7,
                MAX_CONTROL_BODY_LEN + 1
            ))
            .is_ok()
        );

        // §6.2 requires stream frames to use routed identities.
        // A control identity is structurally illegal, not merely unmatched.
        assert!(validate_inbound(&header(FrameType::StreamData, 0, 0, 7, 4)).is_err());
        assert!(validate_inbound(&header(FrameType::StreamEnd, 0, 0, 7, 0)).is_err());
        // A terminal may still answer a control request.
        assert!(validate_inbound(&header(FrameType::Response, 0, 0, 7, 4)).is_ok());
        assert!(validate_inbound(&header(FrameType::Error, 0, 0, 7, 4)).is_ok());

        // Channel-0 bodies must be UTF-8 JSON.
        // A binary terminal on channel 0 is malformed.
        let binary_control = EnvelopeHeader {
            len: 4,
            ty: FrameType::Response,
            flags: response_flags(true, true),
            channel: 0,
            epoch: 0,
            corr: 7,
        };
        assert!(validate_inbound(&binary_control).is_err());
        // A routed body stays opaque and may be binary.
        let binary_routed = EnvelopeHeader {
            channel: 3,
            epoch: 9,
            ..binary_control
        };
        assert!(validate_inbound(&binary_routed).is_ok());

        assert!(validate_inbound(&header(FrameType::Response, 3, 9, 0, 4)).is_err());
        assert!(validate_inbound(&header(FrameType::Ping, 0, 0, 7, 0)).is_ok());
        assert!(validate_inbound(&header(FrameType::Ping, 1, 0, 7, 0)).is_err());
        assert!(validate_inbound(&header(FrameType::Goodbye, 0, 0, 0, 0)).is_ok());
        assert!(validate_inbound(&header(FrameType::Goodbye, 3, 9, 0, 1)).is_err());
        assert!(validate_inbound(&header(FrameType::Request, 3, 9, 7, 4)).is_err());
    }

    #[tokio::test]
    async fn a_ping_at_any_valid_priority_is_answered_with_an_exact_flag_echo() {
        // `Ping` fixes binary, last, and admission flags; priority may use any valid value.
        // `Pong` must echo `Ping`'s flags exactly.
        for priority in [
            Priority::Passive,
            Priority::Interactive,
            Priority::Background,
        ] {
            let (inner, _data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
            let flags = Flags::new(false, priority, false);
            let ping = EnvelopeHeader {
                len: 0,
                ty: FrameType::Ping,
                flags,
                channel: 0,
                epoch: 0,
                corr: 41,
            };
            assert!(
                validate_inbound(&ping).is_ok(),
                "{priority:?} is a valid Ping priority, not a reason to retire"
            );

            inner.dispatch(ping, Vec::new(), ByteCharge::none());

            let pong = control_rx.recv().await.expect("Pong queued");
            assert_eq!(pong.header.ty, FrameType::Pong);
            assert_eq!(
                pong.header.flags, flags,
                "the Pong must echo the Ping's flag byte, not the client's default"
            );
            assert!(!inner.retired.load(Ordering::Acquire));
            drop(pong);
        }

        // `Ping` fixes binary, last, and admission flags.
        for flags in [
            Flags::new(true, Priority::Passive, false),
            Flags::new(false, Priority::Passive, true),
        ] {
            let ping = EnvelopeHeader {
                len: 0,
                ty: FrameType::Ping,
                flags,
                channel: 0,
                epoch: 0,
                corr: 41,
            };
            assert!(validate_inbound(&ping).is_err());
        }
    }

    #[tokio::test]
    async fn a_zero_length_stream_item_is_delivered_without_retiring() {
        // Only `StreamEnd` must be empty; zero-length `StreamData` is valid.
        // A zero-length `StreamData` incurs no charge because it carries no bytes.
        // A zero-length `StreamData` must reach the stream instead of retiring it.
        // generation.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (items_tx, mut items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, _terminal_rx) = oneshot::channel();
        let (key, _publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(60),
            )
            .expect("stream admitted");
        drop(data_rx.recv().await);

        inner.dispatch(
            EnvelopeHeader {
                len: 0,
                ty: FrameType::StreamData,
                flags: response_flags(false, false),
                channel: key.channel,
                epoch: key.epoch,
                corr: key.corr,
            },
            Vec::new(),
            ByteCharge::none(),
        );

        assert!(
            !inner.retired.load(Ordering::Acquire),
            "an empty item carries a no-op charge, not an exhausted budget"
        );
        let item = items_rx.try_recv().expect("the empty item is delivered");
        assert!(item.body.is_empty());
        assert!(lock_unpoisoned(&inner.pending).contains_key(&key));
    }

    #[tokio::test]
    async fn an_out_of_range_timeout_is_rejected_instead_of_panicking() {
        // `Duration::MAX` means no timeout; reject an unrepresentable deadline with a typed error instead of panicking.
        let error = request_deadline(Duration::MAX).expect_err("unrepresentable");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "invalid_timeout");
        assert!(request_deadline(Duration::from_secs(30)).is_ok());
    }

    #[tokio::test]
    async fn a_pre_cancelled_stream_never_enqueues_a_frame() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let cancelled = CancellationToken::new();
        cancelled.cancel();

        let error = inner
            .start_stream(
                route(1),
                b"must-not-send".to_vec(),
                RequestOptions {
                    timeout: Duration::from_secs(30),
                    cancellation: Some(cancelled),
                    binary: false,
                },
            )
            .expect_err("an already-cancelled token admits nothing");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "cancelled");
        assert!(
            data_rx.try_recv().is_err(),
            "a cancelled stream must not reach the writer"
        );
        assert!(lock_unpoisoned(&inner.pending).is_empty());
        assert_eq!(
            *lock_unpoisoned(&inner.streams),
            0,
            "no live stream charged"
        );
    }

    #[tokio::test]
    async fn a_pre_cancelled_unary_never_enqueues_a_frame() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let cancelled = CancellationToken::new();
        cancelled.cancel();

        let error = inner
            .unary(
                route(1),
                b"must-not-send".to_vec(),
                false,
                Instant::now() + Duration::from_secs(30),
                Some(cancelled),
            )
            .await
            .expect_err("an already-cancelled token admits nothing");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "cancelled");
        assert!(
            data_rx.try_recv().is_err(),
            "a cancelled request must not reach the writer"
        );
        assert!(lock_unpoisoned(&inner.pending).is_empty());
    }

    #[tokio::test]
    async fn a_terminal_that_wins_the_cancellation_race_is_not_discarded() {
        // Remove the pending entry before publishing the terminal so a concurrent stop cannot cancel a completed request.
        // A stop after `dispatch` removes the pending entry finds nothing to cancel.
        // Reporting a local error after the host answers would discard that answer and force outcome-unknown recovery for a settled operation.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(60),
            )
            .expect("admitted");
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);

        // A concurrent stop cannot enqueue `Cancel` after the terminal becomes observable.
        let state = lock_unpoisoned(&inner.pending)
            .remove(&key)
            .expect("entry exists");
        match state.kind {
            PendingKind::Unary(tx) | PendingKind::Page(tx) => tx
                .send(Ok(retained_fixture(b"authoritative")))
                .expect("terminal published"),
            PendingKind::Stream { .. } => unreachable!("admitted a unary request"),
        }

        let mut rx = rx;
        let response = inner
            .stop_or_take_terminal(key, &mut rx, &publish, "cancelled", "request was cancelled")
            .await
            .expect("the observed terminal wins over the local stop");
        assert_eq!(response.response.body, b"authoritative");
    }

    #[tokio::test]
    async fn a_terminal_still_in_flight_wins_over_the_local_stop() {
        // Removing the pending entry before sending the terminal prevents a concurrent stop from cancelling a completed request.
        // A single `try_recv` can report `OutcomeUnknown` after the host answered if `dispatch` holds the sender before publishing the terminal.
        // stop must wait for the owner that holds the sender.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(60),
            )
            .expect("admitted");
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);

        let state = lock_unpoisoned(&inner.pending)
            .remove(&key)
            .expect("entry exists");
        let PendingKind::Unary(tx) = state.kind else {
            unreachable!("admitted a unary request")
        };

        let mut rx = rx;
        let stop = async {
            inner
                .stop_or_take_terminal(key, &mut rx, &publish, "cancelled", "request was cancelled")
                .await
        };
        let publish_terminal = async {
            // `publish_terminal` waits after `stop` observes the absent entry and before the owner publishes.
            tokio::task::yield_now().await;
            tx.send(Ok(retained_fixture(b"authoritative")))
                .expect("terminal published");
        };
        let (result, ()) = tokio::join!(stop, publish_terminal);
        let response = result.expect("the in-flight terminal wins over the local stop");
        assert_eq!(response.response.body, b"authoritative");
    }

    #[tokio::test]
    async fn a_dropped_sender_after_an_absent_entry_reports_the_send_outcome() {
        // When generation retirement removes the pending entry, it drops the sender.
        // Generation retirement can drop the sender after taking the pending entry.
        // `stop` must classify generation-retirement removal from publish state.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(60),
            )
            .expect("admitted");
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);
        drop(
            lock_unpoisoned(&inner.pending)
                .remove(&key)
                .expect("entry exists"),
        );

        let mut rx = rx;
        let error = inner
            .stop_or_take_terminal(key, &mut rx, &publish, "cancelled", "request was cancelled")
            .await
            .expect_err("a dropped sender publishes no terminal");
        assert_eq!(error.code, "generation_retired");
        assert_eq!(
            error.outcome,
            SendOutcome::OutcomeUnknown,
            "a claimed request whose sender vanished may still have been delivered"
        );
    }

    /// A route that names no principal sends no such member; one that names it sends the name as given.
    #[test]
    fn a_principal_is_sent_only_where_one_is_named() {
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        let sent = |identity: &RouteIdentity| {
            let body = route_open_body(&target, identity).expect("body encodes");
            let body: Value = serde_json::from_slice(&body).expect("valid JSON");
            body["identity"].get("principal").cloned()
        };
        assert_eq!(sent(&identity), None);
        identity.principal = Some("al\u{ed}ce \"a\"".to_owned());
        assert_eq!(sent(&identity), Some(serde_json::json!("al\u{ed}ce \"a\"")));
        for refused in [String::new(), "p".repeat(257), "al\0ice".to_owned()] {
            identity.principal = Some(refused);
            let error = route_open_body(&target, &identity).expect_err("outside the bounds");
            assert_eq!(error.code(), "invalid_identity");
        }
    }

    #[test]
    fn absent_admission_facts_are_omitted_rather_than_sent_as_null() {
        // The host reads every present member as `Some(..)`.
        // `bind` observes caller-omitted facts when a present member is null.
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        let body = route_open_body(&target, &identity).expect("body encodes");
        let value: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON");
        assert!(
            value.get("admission_facts").is_none(),
            "absent facts must not appear as an explicit null"
        );

        identity.admission_facts = Some(serde_json::json!({"tier": "gold"}));
        let body = route_open_body(&target, &identity).expect("body encodes");
        let value: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON");
        assert_eq!(
            value["admission_facts"],
            serde_json::json!({"tier": "gold"})
        );

        // The host reads a present null as no facts, so it cannot be transmitted as a value.
        identity.admission_facts = Some(Value::Null);
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("explicit null facts")
                .code(),
            "invalid_identity"
        );
    }

    #[test]
    fn credential_fingerprints_ride_inside_identity_only_when_present() {
        // `bind` reads `identity.credential_fingerprints`.
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        let body = route_open_body(&target, &identity).expect("body encodes");
        let value: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON");
        assert!(
            value["identity"].get("credential_fingerprints").is_none(),
            "an empty map is omitted rather than sent as {{}}"
        );

        let fingerprint = "a".repeat(64);
        identity
            .credential_fingerprints
            .insert("anthropic".to_owned(), fingerprint.clone());
        let body = route_open_body(&target, &identity).expect("body encodes");
        let value: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON");
        assert_eq!(
            value["identity"]["credential_fingerprints"],
            serde_json::json!({"anthropic": fingerprint}),
            "fingerprints are nested under identity where bind reads them"
        );
    }

    #[test]
    fn provider_addresses_ride_inside_identity_only_when_present() {
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        let sent = |identity: &RouteIdentity| -> serde_json::Value {
            let body = route_open_body(&target, identity).expect("body encodes");
            serde_json::from_slice(&body).expect("valid JSON")
        };
        assert!(
            sent(&identity)["identity"]
                .get("provider_addresses")
                .is_none()
        );

        for (provider, entry) in [
            ("amazon-bedrock", "not_moved"),
            ("openai", "https://gw.corp/v1"),
        ] {
            identity
                .provider_addresses
                .insert(provider.to_owned(), entry.to_owned());
        }
        assert_eq!(
            sent(&identity)["identity"]["provider_addresses"],
            serde_json::json!({"amazon-bedrock": "not_moved", "openai": "https://gw.corp/v1"})
        );
        // A caller that prints the identity prints no address.
        let printed = format!("{identity:?}");
        assert!(printed.contains("provider_addresses: 2"), "{printed}");
        assert!(!printed.contains("gw.corp"), "{printed}");
    }

    #[test]
    fn an_identity_outside_the_protocol_bounds_is_rejected_before_encoding() {
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        identity.session = "s".repeat(crate::control::MAX_SESSION_LEN + 1);
        let error = route_open_body(&target, &identity).expect_err("oversized session");
        assert_eq!(error.code(), "invalid_identity");
        assert_eq!(error.outcome(), SendOutcome::NotSent);

        let mut identity = identity_fixture();
        identity.consumer_capabilities = vec!["c".to_owned(); crate::control::MAX_CAPABILITIES + 1];
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("too many capabilities")
                .code(),
            "invalid_identity"
        );

        let mut identity = identity_fixture();
        let mut deep = serde_json::json!(1);
        for _ in 0..=crate::control::MAX_ADMISSION_FACTS_DEPTH {
            deep = serde_json::json!([deep]);
        }
        identity.admission_facts = Some(deep);
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("too deep")
                .code(),
            "invalid_identity"
        );

        let mut identity = identity_fixture();
        identity.admission_facts = Some(serde_json::json!({
            "blob": "x".repeat(crate::control::MAX_ADMISSION_FACTS_BYTES)
        }));
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("facts over the byte cap")
                .code(),
            "invalid_identity"
        );
        let mut identity = identity_fixture();
        identity.admission_facts = Some(serde_json::json!({"blob": "x".repeat(64)}));
        route_open_body(&target, &identity).expect("small facts encode");

        // Exactly at the byte cap is accepted, matching the host's `>` comparison.
        let mut identity = identity_fixture();
        let exact = crate::control::MAX_ADMISSION_FACTS_BYTES - 2;
        identity.admission_facts = Some(Value::String("x".repeat(exact)));
        route_open_body(&target, &identity).expect("a value encoding to exactly the cap");
        identity.admission_facts = Some(Value::String("x".repeat(exact + 1)));
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("one byte over the cap")
                .code(),
            "invalid_identity"
        );

        // The bounds walk is exact on depth and never scans string contents.
        // (Building or dropping a `Value` far deeper than this recurses inside serde_json itself,
        // so the walk is exercised on a value the test thread can hold safely.)
        let mut identity = identity_fixture();
        let mut deep = serde_json::json!(1);
        for _ in 0..200 {
            deep = serde_json::json!([deep]);
        }
        assert!(!json_within_bounds(
            &deep,
            usize::MAX,
            crate::control::MAX_ADMISSION_FACTS_DEPTH
        ));
        assert!(json_within_bounds(&deep, usize::MAX, 200));
        assert!(!json_within_bounds(&deep, usize::MAX, 199));
        // A wide array is charged one byte per separator; the byte bound stops it.
        let wide = Value::Array(vec![Value::Null; 4096]);
        assert!(!json_within_bounds(&wide, 4096, 1));
        assert!(json_within_bounds(&wide, 6 * 4096, 1));
        identity.admission_facts = Some(deep);
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("very deep facts")
                .code(),
            "invalid_identity"
        );

        let mut identity = identity_fixture();
        identity
            .credential_fingerprints
            .insert("anthropic".to_owned(), "x".repeat(1 << 20));
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("oversized fingerprint")
                .code(),
            "invalid_identity"
        );
        let mut identity = identity_fixture();
        identity
            .credential_fingerprints
            .insert("other".to_owned(), "a".repeat(64));
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("unknown provider")
                .code(),
            "invalid_identity"
        );
        // Every admitted provider at once is the documented maximum (§7.1: at most 4 entries).
        let mut identity = identity_fixture();
        for provider in crate::control::CREDENTIAL_FINGERPRINT_PROVIDERS {
            identity
                .credential_fingerprints
                .insert(provider.to_owned(), "a".repeat(64));
        }
        route_open_body(&target, &identity).expect("one fingerprint per admitted provider");

        for (provider, entry) in [
            ("other", "not_moved"),
            ("anthropic", "https://GW.corp"),
            ("amazon-bedrock", "https://gw.corp"),
        ] {
            let mut identity = identity_fixture();
            identity
                .provider_addresses
                .insert(provider.to_owned(), entry.to_owned());
            let error = route_open_body(&target, &identity).expect_err("outside the form");
            assert_eq!(error.code(), "invalid_identity", "{provider}: {entry}");
            assert_eq!(error.outcome(), SendOutcome::NotSent);
        }
    }

    #[test]
    fn duplicate_recognized_error_fields_are_malformed() {
        assert!(control_terminal(br#"{"code":"first","code":"second","message":"m"}"#).is_none());
        assert!(control_terminal(br#"{"code":"c","message":"a","message":"b"}"#).is_none());
        // Unknown members, even repeated, are ignored (§7.4).
        assert!(control_terminal(br#"{"code":"c","message":"m","x":1,"x":2}"#).is_some());
    }

    #[test]
    fn preflight_mirrors_the_host_identity_rules() {
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        identity.project_root = std::path::PathBuf::from("relative/root");
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("relative root")
                .code(),
            "invalid_identity"
        );
        let mut identity = identity_fixture();
        identity.consumer_capabilities = vec![String::new()];
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("empty capability")
                .code(),
            "invalid_identity"
        );
        let mut identity = identity_fixture();
        identity.consumer_module_id = Some(String::new());
        identity.consumer_launch_nonce = Some("n".to_owned());
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("empty module id")
                .code(),
            "invalid_identity"
        );
        // Escapes count toward the exact facts bound the host applies.
        let mut identity = identity_fixture();
        identity.admission_facts = Some(Value::String("\n".repeat(5_000)));
        assert_eq!(
            route_open_body(&target, &identity)
                .expect_err("escaped encoding exceeds the facts cap")
                .code(),
            "invalid_identity"
        );
    }

    #[test]
    fn error_bodies_are_bounded_by_the_control_depth_and_never_copy_unknown_keys() {
        let deep_unknown = format!(
            r#"{{"code":"c","message":"m","x":{}1{}}}"#,
            "[".repeat(crate::control::MAX_CONTROL_DEPTH),
            "]".repeat(crate::control::MAX_CONTROL_DEPTH)
        );
        assert!(control_terminal(deep_unknown.as_bytes()).is_none());
        // A routed error body is bounded by framing only; the same nesting is skipped.
        assert!(CallError::host_terminal(deep_unknown.as_bytes(), None).is_some());
        let shallow_unknown = r#"{"code":"c","message":"m","x":[[1]]}"#;
        assert!(control_terminal(shallow_unknown.as_bytes()).is_some());
        // Delimiters inside strings never count toward depth.
        let bracket_strings = format!(
            r#"{{"code":"c","message":"m","x":"{}\"{}"}}"#,
            "[".repeat(crate::control::MAX_CONTROL_DEPTH),
            "{".repeat(crate::control::MAX_CONTROL_DEPTH)
        );
        assert!(control_terminal(bracket_strings.as_bytes()).is_some());
        // A huge unknown key is skipped; `BoundedKey` retains nothing past the recognized length.
        let long_key = format!(
            r#"{{"code":"c","message":"m","{}":1}}"#,
            "k".repeat(1 << 16)
        );
        assert!(control_terminal(long_key.as_bytes()).is_some());
    }

    #[test]
    fn escaped_recognized_keys_are_still_recognized_within_the_raw_bound() {
        let escaped = r#"{"\u0063ode":"c","\u006dessage":"m","retry_after_\u006ds":5}"#;
        let error = control_terminal(escaped.as_bytes()).expect("canonical body");
        assert_eq!(error.code(), "host.c");
        assert_eq!(error.retry_after(), Some(Duration::from_millis(5)));
        // The same key repeated under another spelling is still a repeat.
        let repeated = r#"{"code":"c","\u0063ode":"d","message":"m"}"#;
        assert!(control_terminal(repeated.as_bytes()).is_none());
    }

    #[test]
    fn short_string_decoding_never_holds_more_than_the_raw_bound() {
        use serde_json::value::RawValue;
        let raw = |text: &str| serde_json::from_str::<Box<RawValue>>(text).expect("valid json");
        // An escape-heavy string at the bound decodes; one raw byte more is refused unread.
        let at_bound = format!(r#""{}""#, r"\u0041".repeat(MAX_ERROR_CODE_BYTES));
        assert_eq!(at_bound.len(), raw_string_bound(MAX_ERROR_CODE_BYTES));
        assert_eq!(
            decode_short_string(&raw(&at_bound), MAX_ERROR_CODE_BYTES),
            Some(Some("A".repeat(MAX_ERROR_CODE_BYTES)))
        );
        let long_code = format!(r#""{}""#, r"\u0041".repeat(MAX_ERROR_CODE_BYTES + 1));
        assert_eq!(
            decode_short_string(&raw(&long_code), MAX_ERROR_CODE_BYTES),
            Some(None)
        );
        // Within the raw bound, the decoded length still decides.
        let plain_long = format!(r#""{}""#, "c".repeat(MAX_ERROR_CODE_BYTES + 1));
        assert_eq!(
            decode_short_string(&raw(&plain_long), MAX_ERROR_CODE_BYTES),
            Some(None)
        );
        assert_eq!(decode_short_string(&raw("1"), MAX_ERROR_CODE_BYTES), None);
        // An escape-heavy message of frame size is type-checked without being unescaped.
        let message = r"\u0041".repeat(1 << 18);
        let body = format!(r#"{{"code":"c","message":"{message}"}}"#);
        assert_eq!(
            control_terminal(body.as_bytes()).expect("canonical").code(),
            "host.c"
        );
        let body = format!(r#"{{"code":"c","message":["{message}"]}}"#);
        assert!(control_terminal(body.as_bytes()).is_none());
    }

    #[test]
    fn nested_recognized_keys_are_checked_inside_metrics() {
        let body = br#"{"op":"host.status","metrics":{"components":{},"components":{}}}"#;
        assert!(!nested_recognized_keys_are_unique(
            body,
            "metrics",
            &["components"]
        ));
        let body = br#"{"op":"host.status","metrics":{"components":{},"x":1,"x":2}}"#;
        assert!(nested_recognized_keys_are_unique(
            body,
            "metrics",
            &["components"]
        ));
        let body = br#"{"op":"host.status"}"#;
        assert!(nested_recognized_keys_are_unique(
            body,
            "metrics",
            &["components"]
        ));
    }

    #[test]
    fn a_host_terminal_carries_its_retry_delay() {
        let error = control_terminal(br#"{"code":"queue_full","message":"m","retry_after_ms":50}"#)
            .expect("canonical body");
        assert_eq!(error.retry_after(), Some(Duration::from_millis(50)));
        let error =
            control_terminal(br#"{"code":"queue_full","message":"m"}"#).expect("canonical body");
        assert_eq!(error.retry_after(), None);
        for body in [
            &br#"{"code":"queue_full","message":"m","retry_after_ms":"soon"}"#[..],
            br#"{"code":"queue_full","message":"m","retry_after_ms":null}"#,
            br#"{"code":"queue_full","message":"m","retry_after_ms":-1}"#,
            br#"{"code":"queue_full","message":"m","retry_after_ms":1.5}"#,
        ] {
            assert!(
                control_terminal(body).is_none(),
                "a present retry_after_ms must be an unsigned integer: {}",
                String::from_utf8_lossy(body)
            );
        }
    }

    #[tokio::test]
    async fn an_untagged_response_to_a_dropped_control_caller_retires() {
        // The send-failure path hands the body to `release_stranded_route`, which validates the §7.1 shape itself.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let (tx, rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                control,
                Vec::new(),
                false,
                PendingKind::Unary(tx),
                Instant::now() + Duration::from_secs(60),
            )
            .expect("control request admitted");
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);
        drop(rx);
        let body = b"not json".to_vec();
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: control.channel,
                epoch: control.epoch,
                corr: key.corr,
            },
            body,
            ByteCharge::none(),
        );
        assert!(inner.retired.load(Ordering::Acquire));
    }

    #[test]
    fn a_half_specified_consumer_identity_is_rejected_before_sending() {
        // `bind` requires both members of a present `consumer_identity`.
        let target = RouteTarget {
            kind: TargetKind::ToolProvider,
            module_id: "context".to_owned(),
        };
        let mut identity = identity_fixture();
        identity.consumer_module_id = Some("local_embeddings".to_owned());
        let error = route_open_body(&target, &identity).expect_err("nonce is missing");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "invalid_identity");

        identity.consumer_module_id = None;
        identity.consumer_launch_nonce = Some("nonce".to_owned());
        let error = route_open_body(&target, &identity).expect_err("module id is missing");
        assert_eq!(error.code(), "invalid_identity");

        identity.consumer_module_id = Some("local_embeddings".to_owned());
        let body = route_open_body(&target, &identity).expect("both members encode");
        let value: serde_json::Value = serde_json::from_slice(&body).expect("valid JSON");
        assert_eq!(
            value["consumer_identity"],
            serde_json::json!({"module_id": "local_embeddings", "launch_nonce": "nonce"})
        );
    }

    fn identity_fixture() -> RouteIdentity {
        RouteIdentity {
            project_root: std::path::PathBuf::from("/tmp/project"),
            harness: "opencode".to_owned(),
            session: "session".to_owned(),
            principal: None,
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: std::collections::BTreeMap::new(),
            provider_addresses: Default::default(),
        }
    }

    #[tokio::test]
    async fn dropped_unary_future_cleans_pending_and_possibly_sent_request() {
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let task_inner = Arc::clone(&inner);
        let request = tokio::spawn(async move {
            task_inner
                .unary(
                    route(1),
                    b"stalled-peer".to_vec(),
                    false,
                    Instant::now() + Duration::from_secs(60),
                    None,
                )
                .await
        });
        let frame = data_rx.recv().await.expect("request admitted");
        let publish = frame.publish.as_ref().expect("data publication state");
        assert!(
            bridge_claims(publish),
            "simulate stalled writer after claim"
        );
        request.abort();
        assert!(request.await.expect_err("request aborted").is_cancelled());

        assert!(lock_unpoisoned(&inner.pending).is_empty());
        let cancel = control_rx.recv().await.expect("possibly-sent Cancel");
        assert_eq!(cancel.header.ty, FrameType::Cancel);
        drop(frame);
        drop(cancel);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    #[tokio::test]
    async fn dropped_close_retires_and_repeated_close_joins_tasks() {
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let writer_cancel = inner.cancel.clone();
        *inner.writer.lock().await = Some(tokio::spawn(async move {
            writer_cancel.cancelled().await;
        }));
        let reader_cancel = inner.cancel.clone();
        *inner.reader.lock().await = Some(tokio::spawn(async move {
            reader_cancel.cancelled().await;
        }));
        let client = Arc::new(Client {
            inner: Arc::clone(&inner),
        });
        let closing = {
            let client = Arc::clone(&client);
            tokio::spawn(async move { client.close().await })
        };
        while !inner.closed.load(Ordering::Acquire) {
            tokio::task::yield_now().await;
        }
        closing.abort();
        assert!(closing.await.expect_err("close aborted").is_cancelled());
        assert!(inner.retired.load(Ordering::Acquire));
        assert!(inner.cancel.is_cancelled());

        timeout_at(Instant::now() + Duration::from_secs(1), client.close())
            .await
            .expect("second close bounded")
            .expect("second close succeeds");
        assert!(inner.writer.lock().await.is_none());
        assert!(inner.reader.lock().await.is_none());
    }

    #[tokio::test]
    async fn data_capacity_spares_control_reserve_and_does_not_burn_correlation() {
        let (inner, data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(1);
        let mut receivers = Vec::new();
        for _ in 0..WRITER_QUEUE_FRAMES {
            let (kind, rx) = unary_sender();
            inner
                .admit(route(1), Vec::new(), false, kind, deadline)
                .expect("data slot");
            receivers.push(rx);
        }
        let next_before = lock_unpoisoned(&inner.correlations).next;
        let (kind, _rx) = unary_sender();
        let error = inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect_err("a frame past the queue depth is rejected");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "writer_queue_full");
        assert_eq!(lock_unpoisoned(&inner.correlations).next, next_before);

        inner
            .send_control(
                FrameType::Pong,
                pure_header_flags(),
                FrameId::control(99),
                None,
            )
            .expect("reserved control remains available");
        let pong = control_rx.recv().await.expect("queued Pong");
        assert_eq!(pong.header.ty, FrameType::Pong);
        drop(pong);
        assert_eq!(data_rx.len(), WRITER_QUEUE_FRAMES);

        inner.retire("test_done");
        drop(data_rx);
        drop(control_rx);
        drop(receivers);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    /// A full queue refuses one call and leaves the connection usable: once a slot frees, the next
    /// call is queued under the correlation the refusal gave back.
    #[tokio::test]
    async fn a_full_writer_queue_leaves_the_connection_usable() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(30);
        for _ in 0..WRITER_QUEUE_FRAMES {
            let (kind, _rx) = unary_sender();
            inner
                .admit(route(1), Vec::new(), false, kind, deadline)
                .expect("data slot");
        }
        let refused = lock_unpoisoned(&inner.correlations)
            .next
            .expect("a correlation");
        let (kind, _rx) = unary_sender();
        let error = inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect_err("a frame past the queue depth is refused");
        assert_eq!(error.code(), "writer_queue_full");
        drop(data_rx.try_recv().expect("a queued frame"));

        let (kind, _rx) = unary_sender();
        let (key, _publish) = inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("the freed slot takes the next call");
        assert_eq!(key.corr, refused);
        assert!(
            !inner.cancel.is_cancelled(),
            "the writer and the reader go on"
        );
    }

    #[tokio::test]
    async fn control_exhaustion_retires_and_releases_all_queued_bytes() {
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        for corr in 1..=CLIENT_CONTROL_QUEUE_FRAMES as u64 {
            inner
                .send_control(
                    FrameType::Pong,
                    pure_header_flags(),
                    FrameId::control(corr),
                    None,
                )
                .expect("reserved slot");
        }
        let error = inner
            .send_control(
                FrameType::Pong,
                pure_header_flags(),
                FrameId::control(99),
                None,
            )
            .expect_err("33rd control retires generation");
        assert_eq!(error.code(), "control_capacity_exhausted");
        assert!(inner.retired.load(Ordering::Acquire));
        drop(data_rx);
        drop(control_rx);
        assert_eq!(inner.queue_budget.used(), 0);
        assert!(lock_unpoisoned(&inner.pending).is_empty());
    }

    #[tokio::test]
    async fn data_saturation_never_starves_a_control_frame() {
        // Control frames must not charge the request-body pool: failed data charges reject one caller, but failed control charges retire the generation.
        // Control frames use a separate budget because queued data can otherwise retire the generation when Pong or Cancel admission fails.
        let (inner, data_rx, mut control_rx) = test_inner(HEADER_LEN);
        let (kind, _rx) = unary_sender();
        inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(1),
            )
            .expect("data header fills the whole data budget");
        assert_eq!(
            inner.queue_budget.used(),
            HEADER_LEN,
            "the data pool is now saturated"
        );

        inner
            .send_control(
                FrameType::Pong,
                pure_header_flags(),
                FrameId::control(1),
                None,
            )
            .expect("a reserved control frame does not compete with request bytes");
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "ordinary traffic must never retire the generation through a starved control frame"
        );
        assert_eq!(inner.control_budget.used(), HEADER_LEN);
        let queued = control_rx.try_recv().expect("Pong queued");
        assert_eq!(queued.header.ty, FrameType::Pong);

        drop(data_rx);
        drop(control_rx);
        assert_eq!(inner.queue_budget.used(), 0);
    }

    #[tokio::test]
    async fn stale_epoch_terminal_cannot_settle_reused_channel() {
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, mut rx) = unary_sender();
        let (key, _) = inner
            .admit(
                route(2),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(1),
            )
            .expect("admit current epoch");
        drop(data_rx.recv().await);
        inner.dispatch(
            EnvelopeHeader {
                len: 0,
                ty: FrameType::Response,
                flags: response_flags(false, true),
                channel: key.channel,
                epoch: 1,
                corr: key.corr,
            },
            Vec::new(),
            ByteCharge::none(),
        );
        assert!(matches!(
            rx.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        assert!(lock_unpoisoned(&inner.pending).contains_key(&key));
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn saturated_stream_fails_alone_and_queues_cancel() {
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (items_tx, _items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal_rx) = oneshot::channel();
        let (stream_key, _) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(1),
            )
            .expect("stream admitted");
        drop(data_rx.recv().await);
        let (unary_kind, mut unary_rx) = unary_sender();
        let (unary_key, _) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                unary_kind,
                Instant::now() + Duration::from_secs(1),
            )
            .expect("unrelated unary admitted");
        drop(data_rx.recv().await);

        for _ in 0..=CLIENT_STREAM_QUEUE_ITEMS {
            let charge = inner.retained_budget.charge(1).expect("retained byte");
            inner.dispatch(
                EnvelopeHeader {
                    len: 1,
                    ty: FrameType::StreamData,
                    flags: response_flags(false, false),
                    channel: stream_key.channel,
                    epoch: stream_key.epoch,
                    corr: stream_key.corr,
                },
                vec![1],
                charge,
            );
        }
        let error = terminal_rx
            .await
            .expect("terminal sender")
            .expect_err("saturated stream fails");
        assert_eq!(error.code(), "stream_saturated");
        // Saturation occurs after publication without a terminal frame; because Cancel is best-effort, report `OutcomeUnknown` rather than `Terminal`.
        assert_eq!(error.outcome(), SendOutcome::OutcomeUnknown);
        let cancel = control_rx.recv().await.expect("stream Cancel");
        assert_eq!(cancel.header.ty, FrameType::Cancel);

        inner.dispatch(
            EnvelopeHeader {
                len: 0,
                ty: FrameType::Response,
                flags: response_flags(false, true),
                channel: unary_key.channel,
                epoch: unary_key.epoch,
                corr: unary_key.corr,
            },
            Vec::new(),
            ByteCharge::none(),
        );
        assert!(unary_rx.try_recv().expect("unary settled").is_ok());
        assert!(lock_unpoisoned(&inner.pending).is_empty());
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn unary_stream_data_is_unknown_not_terminal() {
        // `StreamData` is nonterminal and Cancel is best-effort, so report `OutcomeUnknown` rather than `Terminal`.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (kind, mut rx) = unary_sender();
        let (key, _publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(60),
            )
            .expect("admitted");
        drop(data_rx.recv().await);

        inner.dispatch(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::StreamData,
                flags: response_flags(false, false),
                channel: key.channel,
                epoch: key.epoch,
                corr: key.corr,
            },
            vec![1],
            inner.retained_budget.charge(1).expect("retained byte"),
        );

        let error = rx
            .try_recv()
            .expect("unary settled")
            .expect_err("stream data on a unary is a violation");
        assert_eq!(error.code(), "unexpected_stream");
        assert_eq!(error.outcome(), SendOutcome::OutcomeUnknown);
        let cancel = control_rx.recv().await.expect("scoped Cancel");
        assert_eq!(cancel.header.ty, FrameType::Cancel);
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn cancelling_a_stream_releases_its_queued_item_charges() {
        // Cancellation releases queued-item charges because `next` stops at `finished`; otherwise a retained stream pins the owner budget.
        // generation.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (items_tx, items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal_rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(60),
            )
            .expect("stream admitted");
        // The host streams items only after receiving the request.
        // The writer has claimed the request before the host streams items.
        // `OutcomeUnknown` emits the `Cancel` frame.
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);

        let mut stream = ResponseStream {
            inner: Arc::downgrade(&inner),
            key,
            correlation: key.corr,
            items: items_rx,
            terminal: terminal_rx,
            finished: false,
        };

        // Queued items simulate a slow consumer.
        // them.
        const ITEMS: usize = 4;
        for _ in 0..ITEMS {
            inner.dispatch(
                EnvelopeHeader {
                    len: 8,
                    ty: FrameType::StreamData,
                    flags: response_flags(false, false),
                    channel: key.channel,
                    epoch: key.epoch,
                    corr: key.corr,
                },
                vec![7; 8],
                inner.retained_budget.charge(8).expect("retained bytes"),
            );
        }
        assert_eq!(inner.retained_budget.used(), ITEMS * 8);

        stream.cancel().expect("cancel succeeds");
        assert_eq!(
            inner.retained_budget.used(),
            0,
            "cancel released every queued item's charge while the stream is still alive"
        );
        // `stream` remains alive so cancellation releases queued charges before `ResponseStream::drop`.
        assert!(
            stream
                .next()
                .await
                .expect("cancelled stream ends")
                .is_none()
        );
        let cancel = control_rx.recv().await.expect("scoped Cancel");
        assert_eq!(cancel.header.ty, FrameType::Cancel);
        inner.retire("test_done");
        drop(stream);
    }

    #[tokio::test]
    async fn an_abandoned_control_open_releases_a_late_bound_route() {
        // `open_route` can write the request before its caller drops or times out.
        // `open_route` responses can arrive after the pending entry is removed.
        // A late route-bind response without a pending entry strands the binding unless the client sends `Goodbye`.
        // The client never learns the route handle, so it cannot send a route `Goodbye`.
        // Each repeated abandonment consumes a host-side route and channel permit.
        // The client must send a best-effort route `Goodbye` for late binds it cannot own.
        // The client closes the connection only when route `Goodbye` cannot be queued.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let (tx, _rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                control,
                Vec::new(),
                false,
                PendingKind::Unary(tx),
                Instant::now() + Duration::from_secs(60),
            )
            .expect("control request admitted");
        // The host answers only a request it received, so the writer claimed it.
        // The writer's claim makes the abandonment `OutcomeUnknown`.
        // Identity 0/0 has no legal `Cancel`.
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);

        let removal = inner
            .cancel_key(key, "caller_dropped")
            .expect("abandoning a control request never fails");
        assert!(matches!(removal, PendingRemoval::Cancelled));
        assert!(
            control_rx.try_recv().is_err(),
            "identity 0/0 has no legal Cancel, so abandoning emits no control frame"
        );

        let bound = RouteHandle {
            channel: 9,
            epoch: 3,
        };
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": bound.channel,
            "route_epoch": bound.epoch,
        }))
        .expect("body encodes");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits a frame length"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: control.channel,
                epoch: control.epoch,
                corr: key.corr,
            },
            body,
            ByteCharge::none(),
        );

        let goodbye = control_rx
            .try_recv()
            .expect("a stranded bind is released with a route Goodbye");
        assert_eq!(goodbye.header.ty, FrameType::Goodbye);
        let header = goodbye.header;
        assert_eq!(header.channel, bound.channel, "the exact stranded channel");
        assert_eq!(header.epoch, bound.epoch, "the exact stranded epoch");
        assert_eq!(header.corr, 0, "a route Goodbye carries correlation 0");
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "reclaiming one route must not take unrelated routes with it"
        );
        assert!(
            !lock_unpoisoned(&inner.routes).contains(&bound),
            "a late bind never enters the client cache"
        );
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn a_bind_delivered_to_a_caller_dropped_before_polling_is_released() {
        // `tx.send` succeeds while the receiver is alive; the caller can still be dropped before it polls the value.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let (tx, rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                control,
                Vec::new(),
                false,
                PendingKind::Unary(tx),
                Instant::now() + Duration::from_secs(60),
            )
            .expect("control request admitted");
        let guard = UnaryAdmissionGuard::new(Arc::clone(&inner), key, rx);
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);

        let bound = RouteHandle {
            channel: 9,
            epoch: 3,
        };
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": bound.channel,
            "route_epoch": bound.epoch,
        }))
        .expect("body encodes");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits a frame length"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: control.channel,
                epoch: control.epoch,
                corr: key.corr,
            },
            body,
            ByteCharge::none(),
        );
        assert!(
            control_rx.try_recv().is_err(),
            "a delivered bind is not released while its receiver is alive"
        );

        drop(guard);
        let goodbye = control_rx
            .try_recv()
            .expect("the dropped caller releases the bind it never claimed");
        assert_eq!(goodbye.header.ty, FrameType::Goodbye);
        assert_eq!(goodbye.header.channel, bound.channel);
        assert_eq!(goodbye.header.epoch, bound.epoch);
        assert!(!inner.retired.load(Ordering::Acquire));
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn a_bind_answered_to_a_dropped_receiver_is_released() {
        // `dispatch` removes the pending entry before it sends the terminal, so a receiver dropped in that window bypasses the absent-entry path.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let control = RouteHandle {
            channel: 0,
            epoch: 0,
        };
        let (tx, rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                control,
                Vec::new(),
                false,
                PendingKind::Unary(tx),
                Instant::now() + Duration::from_secs(60),
            )
            .expect("control request admitted");
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);
        drop(rx);

        let bound = RouteHandle {
            channel: 9,
            epoch: 3,
        };
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": bound.channel,
            "route_epoch": bound.epoch,
        }))
        .expect("body encodes");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits a frame length"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: control.channel,
                epoch: control.epoch,
                corr: key.corr,
            },
            body,
            ByteCharge::none(),
        );

        let goodbye = control_rx
            .try_recv()
            .expect("a bind nobody can receive is released with a route Goodbye");
        assert_eq!(goodbye.header.ty, FrameType::Goodbye);
        assert_eq!(goodbye.header.channel, bound.channel);
        assert_eq!(goodbye.header.epoch, bound.epoch);
        assert!(
            lock_unpoisoned(&inner.pending).is_empty(),
            "the pending entry was consumed by the terminal"
        );
        assert!(!inner.retired.load(Ordering::Acquire));
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn a_duplicate_bind_terminal_never_closes_an_owned_route() {
        // An unmatched control `Response` can represent a stranded route binding.
        // Only an unmatched route-bind response can indicate a stranded binding; duplicate terminals for delivered routes must not trigger cleanup.
        // `inner.routes` distinguishes stranded binds from routes the caller owns; only stranded binds receive `Goodbye`.
        let (inner, _data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let owned = route(1);
        assert!(
            lock_unpoisoned(&inner.routes).contains(&owned),
            "the fixture owns this route"
        );
        // The fixture's route was delivered by this correlation; a repeat of it is a duplicate.
        lock_unpoisoned(&inner.binds).channel_history.insert(
            owned.channel,
            ChannelBind {
                epoch: owned.epoch,
                correlation: FIRST_APPLICATION_CORRELATION,
            },
        );
        let body = serde_json::to_vec(&serde_json::json!({
            "op": "route.open",
            "route_channel": owned.channel,
            "route_epoch": owned.epoch,
        }))
        .expect("body encodes");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits a frame length"),
                ty: FrameType::Response,
                flags: response_flags(false, false),
                channel: 0,
                epoch: 0,
                corr: FIRST_APPLICATION_CORRELATION,
            },
            body,
            ByteCharge::none(),
        );

        assert!(
            control_rx.try_recv().is_err(),
            "an owned route is never released by a duplicate bind terminal"
        );
        assert!(
            lock_unpoisoned(&inner.routes).contains(&owned),
            "the owned route stays live"
        );
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn token_cancelling_a_stream_leaves_its_queued_items_reachable() {
        // `cancel_key` cannot reach the caller-held receiver, so queued items remain charged to the owner-wide retained budget.
        // `cancel_key` leaves `finished` false, so `next` can drain queued items.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (items_tx, items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal_rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(60),
            )
            .expect("stream admitted");
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);
        let mut stream = ResponseStream {
            inner: Arc::downgrade(&inner),
            key,
            correlation: key.corr,
            items: items_rx,
            terminal: terminal_rx,
            finished: false,
        };

        const ITEMS: usize = 4;
        for _ in 0..ITEMS {
            inner.dispatch(
                EnvelopeHeader {
                    len: 8,
                    ty: FrameType::StreamData,
                    flags: response_flags(false, false),
                    channel: key.channel,
                    epoch: key.epoch,
                    corr: key.corr,
                },
                vec![7; 8],
                inner.retained_budget.charge(8).expect("retained bytes"),
            );
        }
        assert_eq!(inner.retained_budget.used(), ITEMS * 8);

        let _ = inner.cancel_key(key, "cancelled");
        assert!(
            !stream.finished,
            "a watcher cancellation does not short-circuit the consumer"
        );

        // Every queued item is still delivered, in order, before the terminal.
        let mut drained = 0;
        loop {
            match stream.next().await {
                Ok(Some(item)) => {
                    assert_eq!(item.body, vec![7; 8]);
                    drained += 1;
                }
                Ok(None) => panic!("a cancelled stream reports its cancellation"),
                Err(error) => {
                    assert_eq!(error.code(), "cancelled");
                    break;
                }
            }
        }
        assert_eq!(drained, ITEMS, "the queued items survive the cancellation");
        assert_eq!(
            inner.retained_budget.used(),
            0,
            "draining the cancelled stream releases every charge"
        );
        inner.retire("test_done");
        drop(stream);
    }

    /// The reader thread can hand over the last item and the end once a poll has found the queue empty. The end is then
    /// there to read, and the call still gives the item first.
    #[tokio::test]
    async fn an_end_seen_behind_an_empty_queue_waits_for_the_item_ahead_of_it() {
        let (items_tx, items) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal) = oneshot::channel();
        let mut stream = ResponseStream {
            inner: Weak::new(),
            key: PendingKey::new(route(1), 7),
            correlation: 7,
            items,
            terminal,
            finished: false,
        };
        terminal_tx.send(Ok(())).expect("the stream listens");
        {
            let mut next = std::pin::pin!(stream.next());
            let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(
                next.as_mut().poll(&mut cx).is_pending(),
                "the queue is open, so an item can be on its way"
            );
            let item = ChargedItem {
                body: vec![7],
                binary: false,
                _charge: ByteCharge::none(),
            };
            assert!(items_tx.try_send(item).is_ok());
            drop(items_tx);
            let item = next.await.expect("no error").expect("the item");
            assert_eq!(item.body, [7]);
        }
        assert!(stream.next().await.expect("the end").is_none());
    }

    #[tokio::test]
    async fn dropping_a_token_cancelled_stream_releases_its_queued_charges() {
        // Dropping an unpolled watcher-cancelled stream releases its retained bytes.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        lock_unpoisoned(&inner.routes).insert(route(1));
        let (items_tx, items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal_rx) = oneshot::channel();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(60),
            )
            .expect("stream admitted");
        assert!(bridge_claims(&publish), "the writer claimed the request");
        drop(data_rx.recv().await);
        let stream = ResponseStream {
            inner: Arc::downgrade(&inner),
            key,
            correlation: key.corr,
            items: items_rx,
            terminal: terminal_rx,
            finished: false,
        };

        const ITEMS: usize = 4;
        for _ in 0..ITEMS {
            inner.dispatch(
                EnvelopeHeader {
                    len: 8,
                    ty: FrameType::StreamData,
                    flags: response_flags(false, false),
                    channel: key.channel,
                    epoch: key.epoch,
                    corr: key.corr,
                },
                vec![7; 8],
                inner.retained_budget.charge(8).expect("retained bytes"),
            );
        }
        let _ = inner.cancel_key(key, "cancelled");
        assert_eq!(inner.retained_budget.used(), ITEMS * 8);

        drop(stream);
        assert_eq!(
            inner.retained_budget.used(),
            0,
            "dropping the consumer releases every queued charge"
        );
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn retained_stream_bytes_never_deny_a_maximum_sized_frame() {
        // Admitted connections must accept every otherwise-valid frame under the wire contract.
        // A shared pool can make an unrelated maximum-sized terminal unreadable when another consumer retains queued bytes.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (items_tx, _items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, _terminal_rx) = oneshot::channel();
        let (key, _publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(60),
            )
            .expect("stream admitted");
        drop(data_rx.recv().await);

        let queued = 2 * 1024 * 1024;
        let charge = inner._read_budget.charge(queued).expect("read reservation");
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(queued).expect("fits a frame length"),
                ty: FrameType::StreamData,
                flags: response_flags(true, false),
                channel: key.channel,
                epoch: key.epoch,
                corr: key.corr,
            },
            vec![0; queued],
            charge,
        );

        assert_eq!(
            inner.retained_budget.used(),
            queued,
            "a queued item is accounted against retention, not the read reservation"
        );
        assert_eq!(
            inner._read_budget.used(),
            0,
            "the read reservation is released once the bytes are retained"
        );
        assert!(
            inner._read_budget.charge(MAX_BODY_LEN as usize).is_some(),
            "queued bytes must not deny the reader a maximum-sized frame"
        );
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn exhausted_retention_cancels_only_the_saturating_stream() {
        // Retention exhaustion is local to the affected stream, like item-queue overflow.
        // When retention is exhausted, `dispatch` cancels only the affected stream.
        // The stream cancellation preserves the generation and its unrelated routes.
        let (inner, mut data_rx, mut control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (items_tx, _items_rx) = mpsc::channel(CLIENT_STREAM_QUEUE_ITEMS);
        let (terminal_tx, terminal_rx) = oneshot::channel();
        let (key, _publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                PendingKind::Stream {
                    items: items_tx,
                    terminal: terminal_tx,
                    _settled: CancellationToken::new().drop_guard(),
                },
                Instant::now() + Duration::from_secs(60),
            )
            .expect("stream admitted");
        drop(data_rx.recv().await);

        let hold = inner
            .retained_budget
            .charge(CLIENT_RETAINED_RESPONSE_BYTES)
            .expect("retention fully held by an existing consumer");
        let charge = inner._read_budget.charge(1).expect("read reservation");
        inner.dispatch(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::StreamData,
                flags: response_flags(false, false),
                channel: key.channel,
                epoch: key.epoch,
                corr: key.corr,
            },
            vec![7],
            charge,
        );

        let error = terminal_rx
            .await
            .expect("terminal sender")
            .expect_err("the stream that could not retain its item fails");
        assert_eq!(error.code(), "stream_saturated");
        assert_eq!(error.outcome(), SendOutcome::OutcomeUnknown);
        let cancel = control_rx.recv().await.expect("stream Cancel");
        assert_eq!(cancel.header.ty, FrameType::Cancel);
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "a saturated consumer must not retire the generation"
        );
        assert_eq!(
            inner._read_budget.used(),
            0,
            "the discarded item releases the read reservation"
        );
        drop(hold);
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn a_malformed_route_open_success_retires_the_generation() {
        // The host binds routes whose success bodies omit the channel and epoch, so clients cannot send those routes `Goodbye`.
        // Keeping the connection live lets repeated opens strand host-side routes and channel permits.
        // Retiring the connection obliges the host to settle stranded routes and channel permits.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let client = Client {
            inner: Arc::clone(&inner),
        };
        let open = tokio::spawn(async move {
            client
                .open_route(
                    RouteTarget {
                        kind: TargetKind::ManagementSurface,
                        module_id: "context".to_owned(),
                    },
                    identity_fixture(),
                )
                .await
        });

        let frame = data_rx.recv().await.expect("route.open request");
        let header = frame.header;
        inner.dispatch(
            EnvelopeHeader {
                len: 0,
                ty: FrameType::Response,
                flags: response_flags(false, true),
                channel: 0,
                epoch: 0,
                corr: header.corr,
            },
            br#"{"ok":true}"#.to_vec(),
            ByteCharge::none(),
        );

        let error = open
            .await
            .expect("open task")
            .expect_err("a success body without a route is not a route");
        assert_eq!(error.code(), "invalid_route_response");
        assert!(
            inner.retired.load(Ordering::Acquire),
            "an unnameable binding must not be left on a live generation"
        );
        assert!(
            lock_unpoisoned(&inner.routes).is_empty(),
            "retirement drops the generation's routes"
        );
    }

    #[test]
    fn queue_and_retained_charges_release_exactly() {
        let budget = Arc::new(ByteCounter::new(10));
        let first = budget.charge(7).expect("first charge");
        assert!(budget.charge(4).is_none());
        assert_eq!(budget.used(), 7);
        drop(first);
        assert_eq!(budget.used(), 0);
    }

    /// Exact fit charges, one over refuses without charging, and a request that would overflow
    /// the counter refuses as well instead of wrapping; every refusal leaves the budget intact
    /// and the release of the exact charge recovers full capacity.
    #[test]
    fn client_budget_exact_fit_one_over_and_checked_overflow_are_bounded() {
        let budget = Arc::new(ByteCounter::new(10));
        let exact = budget.charge(10).expect("exact fit charges");
        assert_eq!(budget.used(), 10);
        assert!(budget.charge(1).is_none(), "one over the ceiling refuses");
        assert!(
            budget.charge(usize::MAX).is_none(),
            "a charge that would overflow the counter refuses rather than wrapping"
        );
        assert_eq!(budget.used(), 10, "refusals charge nothing");
        drop(exact);
        assert_eq!(budget.used(), 0);
        assert!(
            budget.charge(11).is_none(),
            "one over an empty budget still refuses"
        );
        assert!(
            budget.charge_within(6, 5).is_none(),
            "a class ceiling below cap binds"
        );
        let within = budget
            .charge_within(5, 5)
            .expect("exact class ceiling charges");
        assert!(
            budget.charge(6).is_none(),
            "the shared cap counts every class"
        );
        assert!(
            budget.charge(5).is_some(),
            "the remaining headroom is exact"
        );
        drop(within);
    }

    #[test]
    fn a_nonconforming_remote_code_never_aliases_a_reserved_one() {
        assert_eq!(bounded_code("unknown_module"), "unknown_module");
        assert_eq!(bounded_code("a.b-c_1"), "a.b-c_1");
        assert_eq!(bounded_code("unknown_module!"), "remote_error");
        assert_eq!(bounded_code("unknown module"), "remote_error");
        assert_eq!(bounded_code(""), "remote_error");
        assert_eq!(
            bounded_code(&"x".repeat(MAX_ERROR_CODE_BYTES + 1)),
            "remote_error"
        );
        assert_eq!(
            bounded_code(&"x".repeat(MAX_ERROR_CODE_BYTES)).len(),
            MAX_ERROR_CODE_BYTES
        );
    }

    #[tokio::test]
    async fn a_failed_bridge_handoff_settles_not_sent() {
        // The bridge receiver is gone before the writer hands over a claimed frame, so nothing reached the ring.
        let (inner, data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, rx) = unary_sender();
        inner
            .admit(
                route(1),
                b"never-handed-over".to_vec(),
                false,
                kind,
                Instant::now() + Duration::from_secs(5),
            )
            .expect("admitted");
        let (write, writes, _control_writes) = fake_ring_writer();
        drop(writes);
        tokio::spawn(writer_loop(Arc::clone(&inner), write, data_rx, control_rx))
            .await
            .expect("writer exits after retiring");
        let error = rx.await.expect("settled").expect_err("retired");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert_eq!(error.code(), "write_failed");
    }

    #[tokio::test]
    async fn closing_under_admission_blocks_a_late_enqueue() {
        // `admit` checks `closed` while holding `admission`; `mark_closed` takes the same lock, so no frame is queued after `closed` flips.
        let (inner, data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let admission = lock_unpoisoned(&inner.admission);
        let closer = std::thread::spawn({
            let inner = Arc::clone(&inner);
            move || inner.mark_closed(|_| ())
        });
        std::thread::sleep(Duration::from_millis(50));
        assert!(
            !inner.closed.load(Ordering::Acquire),
            "closed waits for admission"
        );
        drop(admission);
        assert!(!closer.join().expect("closer completes"), "first close");
        let (kind, _rx) = unary_sender();
        let error = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(5),
            )
            .expect_err("closed generation admits nothing");
        assert_eq!(error.code(), "connection_retired");
        assert_eq!(data_rx.len(), 0);
    }

    /// A call that passed the admission's first check and then waited for its lock behind a retirement reads the
    /// recorded close under that lock: it is refused, not sent, and queues nothing, while the queues are open.
    /// A control call, which no cleared route refuses.
    #[test]
    fn a_call_that_waits_for_the_admission_behind_a_retirement_is_refused_under_its_lock() {
        let (inner, data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        // The retirement takes the admission and waits here, ahead of its record.
        let routes = lock_unpoisoned(&inner.routes);
        let retiring = std::thread::spawn({
            let inner = Arc::clone(&inner);
            move || inner.retire("connection_retired")
        });
        let waited = StdInstant::now();
        while inner.admission.try_lock().is_ok() {
            assert!(
                waited.elapsed() < Duration::from_secs(5),
                "the retirement takes the admission ahead of the routes"
            );
            std::thread::yield_now();
        }
        let (started_tx, started) = std::sync::mpsc::channel();
        let calling = std::thread::spawn({
            let inner = Arc::clone(&inner);
            move || {
                let control = RouteHandle {
                    channel: 0,
                    epoch: 0,
                };
                let (kind, _rx) = unary_sender();
                let deadline = Instant::now() + Duration::from_secs(30);
                started_tx.send(()).expect("the test waits");
                inner.admit(control, Vec::new(), false, kind, deadline)
            }
        });
        // Time for the started call to pass its first check and wait for the admission. A call that comes later is
        // refused by that check, so no assertion on a right client rests on the wait.
        started.recv().expect("the call starts");
        std::thread::sleep(Duration::from_millis(50));
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "the retirement waits for the routes"
        );
        drop(routes);
        retiring.join().expect("the retirement ends");
        let error = calling
            .join()
            .expect("the call ends")
            .expect_err("a retired generation admits nothing");
        assert_eq!(error.code(), "connection_retired");
        assert_eq!(error.outcome(), SendOutcome::NotSent);
        assert!(lock_unpoisoned(&inner.pending).is_empty());
        assert!(data_rx.is_empty(), "no frame is queued");
    }

    #[test]
    fn only_a_canonical_error_body_parses() {
        for body in [
            &b"not json"[..],
            br#"{"message":"m"}"#,
            br#"{"code":"c"}"#,
            br#"{"code":1,"message":"m"}"#,
            br#"{"code":"c","message":null}"#,
            br#"["code","message"]"#,
        ] {
            assert!(
                control_terminal(body).is_none(),
                "{} must be rejected",
                String::from_utf8_lossy(body)
            );
        }
        let error =
            control_terminal(br#"{"code":"c","message":"m","retry_after_ms":5,"extra":true}"#)
                .expect("unknown members are permitted");
        assert_eq!(error.code(), "host.c");
    }

    #[tokio::test]
    async fn a_malformed_error_body_retires_the_generation() {
        // §6.2: a structurally illegal body closes the generation.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let (kind, rx) = unary_sender();
        let (key, publish) = inner
            .admit(
                route(1),
                Vec::new(),
                false,
                kind,
                Instant::now() + Duration::from_secs(5),
            )
            .expect("admitted");
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);
        let body = b"{\"message\":\"no code\"}".to_vec();
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits"),
                ty: FrameType::Error,
                flags: response_flags(false, false),
                channel: key.channel,
                epoch: key.epoch,
                corr: key.corr,
            },
            body,
            ByteCharge::none(),
        );
        assert!(inner.retired.load(Ordering::Acquire));
        let error = rx.await.expect("settled").expect_err("retired");
        assert_eq!(error.code(), "protocol_violation");
        assert_eq!(error.outcome(), SendOutcome::OutcomeUnknown);
    }

    #[tokio::test]
    async fn a_malformed_error_for_an_unmatched_correlation_still_retires() {
        // Structural validation precedes the stale-terminal drop (§6.2).
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let body = b"garbage".to_vec();
        inner.dispatch(
            EnvelopeHeader {
                len: u32::try_from(body.len()).expect("fits"),
                ty: FrameType::Error,
                flags: response_flags(false, false),
                channel: 7,
                epoch: 1,
                corr: 99,
            },
            body,
            ByteCharge::none(),
        );
        assert!(inner.retired.load(Ordering::Acquire));
    }

    #[tokio::test]
    async fn a_malformed_unmatched_control_response_retires_but_a_stale_tagged_one_is_dropped() {
        // §7.1: a channel-0 body that is not a tagged JSON object with unique recognized keys
        // is a protocol violation even when no correlation matches. `release_stranded_route`
        // reads a repeated `op` as untagged.
        let unmatched = |body: &[u8]| EnvelopeHeader {
            len: u32::try_from(body.len()).expect("fits"),
            ty: FrameType::Response,
            flags: response_flags(false, false),
            channel: 0,
            epoch: 0,
            corr: 4242,
        };
        for body in [
            &b"not json"[..],
            br#"{"op":"route.open","op":"future","route_channel":7,"route_epoch":77}"#,
            br#"{"op":"host.status","health":"ok","health":"failing"}"#,
        ] {
            let (inner, _data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
            inner.dispatch(unmatched(body), body.to_vec(), ByteCharge::none());
            assert!(
                inner.retired.load(Ordering::Acquire),
                "{} must retire",
                String::from_utf8_lossy(body)
            );
            assert!(control_rx.is_empty());
        }

        // A tagged stale response that names no route is dropped without retiring.
        let (inner, _data_rx, control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let body = br#"{"op":"host.status"}"#.to_vec();
        inner.dispatch(unmatched(&body), body, ByteCharge::none());
        assert!(!inner.retired.load(Ordering::Acquire));
        assert!(control_rx.is_empty());
    }

    #[test]
    fn queued_and_in_flight_frames_and_data_and_control_bytes_partition_their_ceilings() {
        assert_eq!(
            WRITER_QUEUE_FRAMES + WRITER_WINDOW,
            CLIENT_DATA_QUEUE_FRAMES
        );
        assert_eq!(
            CLIENT_DATA_QUEUED_BYTES + CLIENT_CONTROL_QUEUED_BYTES,
            CLIENT_QUEUED_BYTES
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_admissions_enter_the_queue_in_correlation_order() {
        // The host's ingress watermark rejects a correlation below the last one it saw.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut tasks = Vec::new();
        for _ in 0..64 {
            let inner = Arc::clone(&inner);
            tasks.push(tokio::spawn(async move {
                let (kind, _rx) = unary_sender();
                inner
                    .admit(route(1), Vec::new(), false, kind, deadline)
                    .expect("admitted");
            }));
        }
        for task in tasks {
            task.await.expect("admission task");
        }
        let mut last = 0;
        for _ in 0..64 {
            let frame = data_rx.recv().await.expect("queued frame");
            assert!(
                frame.header.corr > last,
                "correlation {} was queued after {}",
                frame.header.corr,
                last
            );
            last = frame.header.corr;
        }
        inner.retire("test_done");
    }

    #[tokio::test]
    async fn an_unconsumed_unary_response_holds_a_retained_charge() {
        // A caller that never polls cannot hold bytes past `CLIENT_RETAINED_RESPONSE_BYTES`.
        let (inner, mut data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let deadline = Instant::now() + Duration::from_secs(5);
        let deliver = |key: PendingKey, body: Vec<u8>| {
            inner.dispatch(
                EnvelopeHeader {
                    len: u32::try_from(body.len()).expect("fits"),
                    ty: FrameType::Response,
                    flags: response_flags(false, false),
                    channel: key.channel,
                    epoch: key.epoch,
                    corr: key.corr,
                },
                body,
                ByteCharge::none(),
            );
        };
        let (kind, first_rx) = unary_sender();
        let (first, publish) = inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("admitted");
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);
        deliver(first, vec![0u8; MAX_BODY_LEN as usize]);
        assert_eq!(inner.unary_budget.used(), MAX_BODY_LEN as usize);

        // The remaining 1 MiB admits a smaller response but not a second maximum one.
        let (kind, second_rx) = unary_sender();
        let (second, publish) = inner
            .admit(route(1), Vec::new(), false, kind, deadline)
            .expect("admitted");
        assert!(bridge_claims(&publish));
        drop(data_rx.recv().await);
        deliver(second, vec![0u8; MAX_BODY_LEN as usize]);
        let error = second_rx
            .await
            .expect("settled")
            .expect_err("retention is exhausted");
        assert_eq!(error.code(), "response_retention_exhausted");
        assert_eq!(
            error.outcome(),
            SendOutcome::Terminal,
            "the reader observed the host terminal"
        );
        assert!(
            !inner.retired.load(Ordering::Acquire),
            "only the saturating request fails"
        );

        // Consuming the first response returns its bytes.
        let retained = first_rx.await.expect("settled").expect("delivered");
        assert_eq!(retained.response.body.len(), MAX_BODY_LEN as usize);
        drop(retained);
        assert_eq!(inner.unary_budget.used(), 0);
        inner.retire("test_done");
    }

    #[test]
    fn retire_sets_closed_under_the_routes_lock() {
        // `open_route` checks `closed` and inserts while holding `routes`.
        // Holding `routes` here must block `retire` from advancing past `closed` until the insert is visible to it.
        let (inner, _data_rx, _control_rx) = test_inner(CLIENT_QUEUED_BYTES);
        let routes = lock_unpoisoned(&inner.routes);
        let retiring = std::thread::spawn({
            let inner = Arc::clone(&inner);
            move || inner.retire("test_race")
        });
        std::thread::sleep(Duration::from_millis(50));
        assert!(
            !inner.closed.load(Ordering::Acquire),
            "closed must not flip while an opener holds the route lock"
        );
        drop(routes);
        retiring.join().expect("retire completes");
        assert!(inner.closed.load(Ordering::Acquire));
        assert!(lock_unpoisoned(&inner.routes).is_empty());
    }

    #[test]
    fn outcome_spellings_are_exact() {
        assert_eq!(SendOutcome::NotSent.as_str(), "not_sent");
        assert_eq!(SendOutcome::OutcomeUnknown.as_str(), "outcome_unknown");
        assert_eq!(SendOutcome::Terminal.as_str(), "terminal");
    }

    #[tokio::test]
    async fn ring_bridge_drains_inbound_and_queued_writes() {
        let rings = shm_transport::backend::ring::DuplexRing::create(
            &crate::ring_transport::ring_profile(),
        )
        .expect("duplex ring");
        let (descriptor, descriptors) =
            crate::ring_transport::worker_descriptor(&rings).expect("descriptor");
        let (client_end, _host_end) = StdUnixStream::pair().expect("socket pair");
        let RingBridge {
            write,
            read: mut read_rx,
            setup,
            thread: _,
        } = start_ring_bridge(
            descriptor,
            descriptors,
            CancellationToken::new(),
            Arc::new(ByteCounter::new(CLIENT_INBOUND_FRAME_BYTES)),
            Instant::now() + CLIENT_HANDSHAKE_TIMEOUT,
        )
        .await
        .expect("bridge");
        setup
            .send(client_end)
            .expect("bridge awaits the setup socket");

        let outbound = EnvelopeHeader {
            len: 0,
            ty: FrameType::Request,
            flags: pure_header_flags(),
            channel: 1,
            epoch: 1,
            corr: 1,
        };
        let mut completions = Vec::new();
        for _ in 0..8 {
            let (completed, rx) = oneshot::channel();
            write
                .tx
                .try_send(RingWrite {
                    header: outbound,
                    body: Vec::new(),
                    commit_by: StdInstant::now() + Duration::from_secs(1),
                    publish: None,
                    completed,
                    deadline: StdInstant::now() + Duration::from_secs(1),
                })
                .expect("queue write without waking worker");
            completions.push(rx);
        }
        rings
            .first
            .try_reserve(
                0,
                EnvelopeHeader {
                    len: 0,
                    ty: FrameType::Response,
                    flags: response_flags(false, true),
                    channel: 1,
                    epoch: 1,
                    corr: 1,
                }
                .encode(),
            )
            .expect("reserve inbound")
            .commit(0)
            .expect("publish inbound");
        signal_eventfd(&write.wake);

        let frame = tokio::time::timeout(Duration::from_millis(250), read_rx.recv())
            .await
            .expect("inbound frame starved behind queued writes")
            .expect("bridge closed");
        assert_eq!(frame.0.ty, FrameType::Response);
        for completion in completions {
            tokio::time::timeout(Duration::from_millis(250), completion)
                .await
                .expect("queued write stranded after eventfd drain")
                .expect("bridge dropped write completion")
                .expect("queued write failed");
        }
    }

    #[tokio::test]
    async fn ring_bridge_retires_when_host_drops_setup_socket() {
        let rings = shm_transport::backend::ring::DuplexRing::create(
            &crate::ring_transport::ring_profile(),
        )
        .expect("duplex ring");
        let (descriptor, descriptors) =
            crate::ring_transport::worker_descriptor(&rings).expect("descriptor");
        let (client_end, host_end) = StdUnixStream::pair().expect("socket pair");
        let RingBridge {
            write: _write_tx,
            read: mut read_rx,
            setup,
            thread: _,
        } = start_ring_bridge(
            descriptor,
            descriptors,
            CancellationToken::new(),
            Arc::new(ByteCounter::new(CLIENT_INBOUND_FRAME_BYTES)),
            Instant::now() + CLIENT_HANDSHAKE_TIMEOUT,
        )
        .await
        .expect("bridge");
        setup
            .send(client_end)
            .expect("bridge awaits the setup socket");
        drop(host_end);
        // A hang here means the bridge never observed the dead setup socket.
        assert!(read_rx.recv().await.is_none());
    }

    /// Attaches a bridge to `rings`, delivers its setup socket, and returns the pieces a test
    /// drives. The host end of the setup socket is returned so the bridge never sees a closed
    /// peer while the test holds it.
    async fn attached_bridge(
        rings: &shm_transport::backend::ring::DuplexRing,
        cancel: CancellationToken,
    ) -> (
        RingWriteSender,
        RingFrameReceiver,
        std::thread::JoinHandle<()>,
        StdUnixStream,
    ) {
        let (descriptor, descriptors) =
            crate::ring_transport::worker_descriptor(rings).expect("descriptor");
        let (client_end, host_end) = StdUnixStream::pair().expect("socket pair");
        let RingBridge {
            write,
            read,
            setup,
            thread,
        } = start_ring_bridge(
            descriptor,
            descriptors,
            cancel,
            Arc::new(ByteCounter::new(CLIENT_INBOUND_FRAME_BYTES)),
            Instant::now() + CLIENT_HANDSHAKE_TIMEOUT,
        )
        .await
        .expect("bridge");
        setup
            .send(client_end)
            .expect("bridge awaits the setup socket");
        (write, read, thread, host_end)
    }

    fn bridge_write(
        ty: FrameType,
        channel: u16,
        corr: u64,
        body: Vec<u8>,
        commit_by: StdInstant,
    ) -> (
        RingWrite,
        oneshot::Receiver<Result<Publication, SendFailure>>,
    ) {
        let (completed, rx) = oneshot::channel();
        let flags = if body.is_empty() {
            pure_header_flags()
        } else {
            Flags::new(false, Priority::Interactive, false)
        };
        let header = EnvelopeHeader {
            len: body.len() as u32,
            ty,
            flags,
            channel,
            epoch: 1,
            corr,
        };
        (
            RingWrite {
                header,
                body,
                commit_by,
                publish: None,
                completed,
                deadline: commit_by,
            },
            rx,
        )
    }

    /// With ordinary descriptor headroom exhausted, a queued data frame waits on the host's
    /// capacity doorbell, a `Pong` behind it publishes from the control reserve at once, and one
    /// descriptor consumption by the host wakes the bridge without a timer or any inbound data.
    #[tokio::test]
    async fn ring_bridge_blocked_data_waits_for_capacity_while_controls_bypass() {
        let rings = shm_transport::backend::ring::DuplexRing::create(
            &crate::ring_transport::ring_profile(),
        )
        .expect("duplex ring");
        let ordinary = rings.second.geometry().ordinary_descriptors() as usize;
        let cancel = CancellationToken::new();
        let (write, _read, _thread, _host_end) = attached_bridge(&rings, cancel.clone()).await;
        let far = StdInstant::now() + Duration::from_secs(30);

        // Ordinary descriptor headroom: the host consumes nothing, so the 33rd frame cannot
        // reserve a slot however many 4 KiB blocks remain.
        let mut published = Vec::new();
        for corr in 1..=ordinary as u64 {
            let (ring_write, rx) = bridge_write(FrameType::Request, 1, corr, vec![7], far);
            write.try_send(ring_write).expect("queue");
            published.push(rx);
        }
        for rx in published {
            tokio::time::timeout(Duration::from_secs(5), rx)
                .await
                .expect("published within headroom")
                .expect("bridge alive")
                .expect("published");
        }
        // The hook fires once, immediately before the bridge's first `arm_capacity_wait`: a
        // bridge that retried the exhausted reservation without arming would never reach it.
        let (armed_tx, armed_rx) = oneshot::channel::<()>();
        bridge_hooks::install_before_capacity_arm(&write.wake, move || {
            let _ = armed_tx.send(());
        });
        let (blocked, blocked_rx) =
            bridge_write(FrameType::Request, 1, ordinary as u64 + 1, vec![9], far);
        write.try_send(blocked).expect("queue blocked");
        let mut blocked_rx = blocked_rx;
        assert!(
            tokio::time::timeout(Duration::from_millis(200), &mut blocked_rx)
                .await
                .is_err(),
            "the frame past ordinary headroom must wait, not fail"
        );
        tokio::time::timeout(Duration::from_secs(5), armed_rx)
            .await
            .expect("the blocked bridge arms the capacity wait instead of retrying")
            .expect("hook ran");

        // A control behind the blocked data uses the control reserve.
        let (pong, pong_rx) = bridge_write(FrameType::Pong, 0, 77, Vec::new(), far);
        write.try_send_control(pong).expect("queue pong");
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), pong_rx)
                .await
                .expect("pong publishes past blocked data")
                .expect("bridge alive"),
            Ok(Publication::Published)
        );
        assert!(
            tokio::time::timeout(Duration::from_millis(100), &mut blocked_rx)
                .await
                .is_err(),
            "the control's publication frees no ordinary headroom"
        );

        // The host consumes descriptors: capacity readiness alone wakes the bridge. Ordinary
        // headroom counts every outstanding descriptor, so with the Pong also outstanding two
        // consumptions are needed before the 33rd ordinary frame fits; the first wakes the
        // bridge for a retry that stays exhausted, the second admits it.
        let first = rings
            .second
            .try_receive()
            .expect("receive")
            .expect("a published frame");
        assert_eq!(first.to_vec().unwrap(), [7]);
        assert!(
            tokio::time::timeout(Duration::from_millis(100), &mut blocked_rx)
                .await
                .is_err(),
            "one consumption with the Pong outstanding leaves ordinary headroom exhausted"
        );
        let second = rings
            .second
            .try_receive()
            .expect("receive")
            .expect("a second published frame");
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), blocked_rx)
                .await
                .expect("capacity return wakes the blocked write")
                .expect("bridge alive"),
            Ok(Publication::Published)
        );
        drop(first);
        drop(second);
        cancel.cancel();
        signal_eventfd(&write.wake);
    }

    /// A frame the host never makes room for fails alone when its own operation deadline
    /// passes, as `Expired` with nothing published, while the connection stays live; a frame
    /// that also outlives the connection frame deadline retires the bridge as `Deadline`.
    #[tokio::test]
    async fn ring_bridge_blocked_write_expires_at_its_deadline_without_publishing() {
        let rings = shm_transport::backend::ring::DuplexRing::create(
            &crate::ring_transport::ring_profile(),
        )
        .expect("duplex ring");
        let ordinary = rings.second.geometry().ordinary_descriptors() as usize;
        let cancel = CancellationToken::new();
        let (write, _read, thread, _host_end) = attached_bridge(&rings, cancel.clone()).await;
        let far = StdInstant::now() + Duration::from_secs(30);
        for corr in 1..=ordinary as u64 {
            let (ring_write, rx) = bridge_write(FrameType::Request, 1, corr, vec![1], far);
            write.try_send(ring_write).expect("queue");
            tokio::time::timeout(Duration::from_secs(5), rx)
                .await
                .expect("published")
                .expect("bridge alive")
                .expect("published");
        }

        // Operation deadline before the connection deadline: `Expired`, bridge live.
        let (completed, expiring_rx) = oneshot::channel();
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 1,
            epoch: 1,
            corr: ordinary as u64 + 1,
        };
        write
            .try_send(RingWrite {
                header,
                body: vec![2],
                commit_by: StdInstant::now() + Duration::from_millis(150),
                publish: None,
                completed,
                deadline: far,
            })
            .expect("queue");
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), expiring_rx)
                .await
                .expect("the park ends at the operation deadline")
                .expect("bridge alive"),
            Ok(Publication::Expired)
        );

        // Connection frame deadline: `Deadline`, and the bridge retires.
        let (frame_deadline, deadline_rx) = bridge_write(
            FrameType::Request,
            1,
            ordinary as u64 + 2,
            vec![3],
            StdInstant::now() + Duration::from_millis(150),
        );
        write.try_send(frame_deadline).expect("queue");
        assert_eq!(
            tokio::time::timeout(Duration::from_secs(5), deadline_rx)
                .await
                .expect("the park ends at the frame deadline")
                .expect("bridge alive"),
            Err(SendFailure::Deadline)
        );
        tokio::task::spawn_blocking(move || thread.join())
            .await
            .expect("join task")
            .expect("bridge thread exits after a frame-deadline failure");

        // Nothing past headroom was published: exactly `ordinary` frames are consumable.
        let mut consumed = 0;
        while let Some(lease) = rings.second.try_receive().expect("receive") {
            consumed += 1;
            drop(lease);
        }
        assert_eq!(consumed, ordinary);

        // The exited bridge left neither doorbell parked: a host publish after the exit
        // signals nothing and the host's ring stays out of quarantine.
        rings
            .first
            .try_reserve(
                0,
                EnvelopeHeader {
                    len: 0,
                    ty: FrameType::Response,
                    flags: response_flags(false, true),
                    channel: 1,
                    epoch: 1,
                    corr: 1,
                }
                .encode(),
            )
            .expect("reserve after the bridge exited")
            .commit(0)
            .expect("a publish after the bridge exited must not quarantine the host ring");
        assert!(!rings.first.is_quarantined());
    }

    /// A host consumption between the exhausted attempt and the capacity arm rings no doorbell,
    /// because `parked` is still clear. Only a fresh attempt after the arm observes the freed
    /// slot. No inbound data or writes occur and the 30 s deadline cannot publish the frame, so
    /// publication within 2 s proves the recheck.
    #[tokio::test]
    async fn ring_bridge_capacity_returned_in_the_arm_window_is_not_a_lost_wake() {
        let rings = shm_transport::backend::ring::DuplexRing::create(
            &crate::ring_transport::ring_profile(),
        )
        .expect("duplex ring");
        let ordinary = rings.second.geometry().ordinary_descriptors() as usize;
        let cancel = CancellationToken::new();
        let (write, _read, _thread, _host_end) = attached_bridge(&rings, cancel.clone()).await;
        let far = StdInstant::now() + Duration::from_secs(30);
        for corr in 1..=ordinary as u64 {
            let (ring_write, rx) = bridge_write(FrameType::Request, 1, corr, vec![1], far);
            write.try_send(ring_write).expect("queue");
            tokio::time::timeout(Duration::from_secs(5), rx)
                .await
                .expect("published")
                .expect("bridge alive")
                .expect("published");
        }

        // The bridge reports that it is about to arm and blocks until the host has consumed.
        let (window_tx, window_rx) = oneshot::channel::<()>();
        let (consumed_tx, consumed_rx) = std::sync::mpsc::channel::<()>();
        bridge_hooks::install_before_capacity_arm(&write.wake, move || {
            let _ = window_tx.send(());
            let _ = consumed_rx.recv();
        });
        let (blocked, blocked_rx) =
            bridge_write(FrameType::Request, 1, ordinary as u64 + 1, vec![2], far);
        write.try_send(blocked).expect("queue blocked");
        tokio::time::timeout(Duration::from_secs(5), window_rx)
            .await
            .expect("the bridge reaches the capacity arm")
            .expect("hook ran");
        // One consumption frees one ordinary descriptor slot; the lease stays held so the
        // consumption is the only capacity transition.
        let consumed = rings
            .second
            .try_receive()
            .expect("receive")
            .expect("a published frame");
        // A direct channel receive skips the poll, so drain `write.wake` before the post-arm recheck.
        drain_eventfd(&write.wake);
        consumed_tx.send(()).expect("bridge waits in the hook");

        assert_eq!(
            tokio::time::timeout(Duration::from_secs(2), blocked_rx)
                .await
                .expect("a return in the arm window must not park the write to its deadline")
                .expect("bridge alive"),
            Ok(Publication::Published)
        );
        drop(consumed);
        cancel.cancel();
        signal_eventfd(&write.wake);
    }
}
