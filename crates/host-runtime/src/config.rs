//! Host configuration: identity, limits, timing, and the memory reservations startup checks
//! before it binds.

use std::path::PathBuf;
use std::time::Duration;

use crate::auth::{MAX_AUTH_MESSAGE_LEN, server_proof_message_bytes};
use crate::connection_file::{ConnectionInfo, DAEMON_ID_LEN, KEY_LEN, MAX_CONNECTION_FILE_LEN};
use crate::wire::{HEADER_LEN, MAX_BODY_LEN};

pub use shm_transport::setup_auth::DAEMON_VER_PREFIX;

/// floor.
pub const MIN_RESIDENT_BYTES: u64 =
    MAX_BODY_LEN as u64 + EGRESS_RESERVED_BYTES + SCRATCH_RESERVED_BYTES;

pub(crate) const EGRESS_RESERVED_BYTES: u64 = MAX_BODY_LEN as u64 + HEADER_LEN as u64;

/// Terminal obligations one connection may hold for admitted requests. Each admitted request
/// takes one credit before dispatch and the credit follows the terminal's transport block until
/// the block physically returns, so a connection can never owe more terminals than its reserved
/// terminal inventory can carry while one block stays free for a pre-admission rejection. The
/// value is the terminal class count of `ring_transport::ring_profile()` less one;
/// `aggregate_overflow_is_rejected_before_activation` pins it against the geometry. A `host.status`
/// answer takes one credit too and holds it until its block returns, so an answer that fits one
/// terminal slice is encoded from the terminal encoding bytes beside the admitted terminals'.
pub const TERMINAL_CREDITS_PER_CONNECTION: usize = 63;

/// Largest terminal frame the error serializer can produce: a 128-byte code and a 4,096-byte
/// message, every byte a control character that escapes to six (`\u00XX`), plus the longest
/// `retry_after_ms`, the JSON envelope, and the header. `dispatch::terminal_frame_bytes_match_the_serializer` pins this against the
/// serializer, and the 32 KiB terminal block class holds it with room to spare.
pub(crate) const TERMINAL_FRAME_BYTES: u64 = 25_426;

/// Private encoding bytes reserved per connection for terminal and rejection bodies, and for
/// `host.status` answers that fit one slice: one slice
/// per credit plus one for the pre-admission rejection path. These bytes are charged from their
/// own budget, never from the ordinary egress floor, so a saturated egress pool cannot starve an
/// error terminal. The `host.shutdown` success response (42 bytes) is charged to the same budget
/// and has no slice of its own in this sizing.
pub(crate) const TERMINAL_RESERVED_BYTES_PER_CONNECTION: u64 =
    (TERMINAL_CREDITS_PER_CONNECTION as u64 + 1) * TERMINAL_FRAME_BYTES;

/// Working memory startup reserves beyond one inbound body and one egress frame. Sized for
/// LocalEmbeddings's worst parse reservation, its full queued-batch budget, one admitted maximum
/// query, per-item and envelope headroom, the waiter headroom, and the retained job
/// metadata slice; `validate_serving_limits` checks the same combined bound for configured
/// limits. Ring arena bytes are budgeted separately by the transport's admission limits.
pub(crate) const SCRATCH_RESERVED_BYTES: u64 = (MAX_BODY_LEN as u64 * 5 / 2)
    + (6 * 1024 * 1024)
    + 256
    + (64 * 1024)
    + LOCAL_EMBEDDINGS_WAITER_HEADROOM_BYTES
    + RETAINED_METADATA_RESERVED_BYTES;

/// Startup rejects `max_waiting_queries >= 1` without this headroom.
/// Each waiter slot carries twice the default maximum text, the response scratch, and one maximal returned vector.
pub(crate) const LOCAL_EMBEDDINGS_WAITER_HEADROOM_BYTES: u64 =
    4 * (2 * 1024 * 1024 + 256 + 64 * 1024);

/// Retained job metadata occupies this slice for the full retention window.
/// Validation excludes this slice when reserving parse and page capacity.
/// The reservation prevents a full retention set from starving the worst-case advertised request.
/// Without this reservation, retained metadata can leave insufficient capacity for an identical maximum-batch replay until expiry.
pub(crate) const RETAINED_METADATA_RESERVED_BYTES: u64 = 2 * 1024 * 1024;

/// `MAX_CONFIG_DURATION` bounds configured deadlines and periods to prevent `Instant + Duration` overflow panics.
/// Validation rejects unbounded durations such as `Duration::MAX` to prevent `Instant + Duration` overflow panics.
/// The one-year cap stays below the `Instant + Duration` overflow range.
pub const MAX_CONFIG_DURATION: Duration = Duration::from_secs(365 * 24 * 60 * 60);

/// The SHA-256 of zero bytes.
pub const UNSTAGED_PAYLOAD_MANIFEST_DIGEST: &str =
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// Each `HostLimits` field gates an independent resource class; exhausting one class does not consume another.
#[derive(Debug, Clone)]
pub struct HostLimits {
    /// The host closes excess unauthenticated sockets without reading client bytes.
    pub max_handshakes: usize,
    /// Connections of all clients together, beside those of `own_connections` and `command_connections`. The three cannot
    /// exceed [`crate::ring_transport::affordable_connections`], and the default is what that leaves.
    pub max_connections: usize,
    /// Connections that clients in the process of the host have for themselves ([`crate::Client::connect_own`]). No other
    /// client gets one, and with one or more of them such a client takes none of `max_connections`.
    pub own_connections: usize,
    /// Connections that an operator's commands on one workspace, and a stop or restart by command, have for themselves
    /// ([`crate::Client::connect_command`]). No other client gets one, and with one or more of them such a command takes
    /// none of `max_connections`. The default is two, so that one command that takes long holds up no other workspace's.
    pub command_connections: usize,
    /// `max_routes` limits live routes across all connections and cannot exceed the `u16` channel namespace.
    /// namespace).
    pub max_routes: usize,
    /// `max_pending_requests` limits consumer requests admitted but not yet settled across all connections, apart from
    /// `host.shutdown`, which each connection bounds for itself.
    pub max_pending_requests: usize,
    pub max_handler_tasks: usize,
    /// The cap includes inbound bodies, handler-owned request bodies, parser scratch, request-derived input ownership, encoded frames, writer queues, and handler-declared retained bytes.
    /// The limit accounts for named logical payloads, not exact process RSS.
    ///
    /// `max_resident_bytes` reserves a fixed egress slice for output and a fixed scratch slice for parsing; only the remaining capacity admits inbound frames.
    /// Increasing `max_resident_bytes` enlarges only the inbound admission pool; the scratch slice stays fixed.
    /// Components that need more request scratch than the fixed slice must declare limits that accommodate that scratch.
    /// `max_resident_bytes` must be at least [`MIN_RESIDENT_BYTES`].
    /// Startup requires catalog and retained reservations to leave capacity for one maximum ingress body.
    pub max_resident_bytes: u64,
    pub writer_queue_frames: usize,
}

impl Default for HostLimits {
    fn default() -> Self {
        let connections =
            usize::try_from(crate::ring_transport::affordable_connections()).unwrap_or(usize::MAX);
        let (own_connections, command_connections) = (1, 2);
        let kept = own_connections + command_connections;
        Self {
            max_handshakes: 32,
            max_connections: connections.saturating_sub(kept).max(1),
            own_connections,
            command_connections,
            max_routes: 1024,
            max_pending_requests: 1024,
            max_handler_tasks: 256,
            // The default `HostLimits` value assumes no component declares retained bytes.
            // The runtime subtracts the catalog reservation and each declared `retained_resident_bytes` from the resident-byte budget.
            // `HostLimits::default` cannot account for the components linked by a composite.
            // A composition with retained components must set its resident-byte budget explicitly.
            // The resident-byte budget must include the composition's floor plus all declared `retained_resident_bytes`.
            // Startup rejects composites whose resident-byte budget is below their floor plus declared retained bytes rather than over-offering ingress.
            max_resident_bytes: MIN_RESIDENT_BYTES + MAX_BODY_LEN as u64,
            writer_queue_frames: 64,
        }
    }
}

impl HostLimits {
    /// The connections that can stand at once, those of the host's own process and of an operator's commands among them.
    pub fn all_connections(&self) -> usize {
        self.max_connections
            .saturating_add(self.own_connections)
            .saturating_add(self.command_connections)
    }

    /// The connections of one holder at most ([`crate::ConnectionPlace`]): half of those of all clients, so that the other
    /// half is left to the others, and the one of a host that serves one.
    pub fn connections_of_one_holder(&self) -> usize {
        (self.max_connections / 2).max(1)
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        let zeros = [
            ("max_handshakes", self.max_handshakes),
            ("max_connections", self.max_connections),
            ("max_routes", self.max_routes),
            ("max_pending_requests", self.max_pending_requests),
            ("max_handler_tasks", self.max_handler_tasks),
            ("writer_queue_frames", self.writer_queue_frames),
        ];
        for (name, value) in zeros {
            if value == 0 {
                return Err(ConfigError::ZeroLimit { name });
            }
            if value > tokio::sync::Semaphore::MAX_PERMITS {
                return Err(ConfigError::LimitTooLarge {
                    name,
                    configured: value,
                    maximum: tokio::sync::Semaphore::MAX_PERMITS,
                });
            }
        }
        if self.max_routes > u16::MAX as usize {
            return Err(ConfigError::LimitTooLarge {
                name: "max_routes",
                configured: self.max_routes,
                maximum: u16::MAX as usize,
            });
        }
        // Ring admission refuses more connections than the ceiling on committed ring bytes affords, so the connection gate and ring admission share one bound.
        let affordable =
            usize::try_from(crate::ring_transport::affordable_connections()).unwrap_or(usize::MAX);
        if self.all_connections() > affordable {
            return Err(ConfigError::LimitTooLarge {
                name: "max_connections",
                configured: self.max_connections,
                maximum: affordable
                    .saturating_sub(self.own_connections)
                    .saturating_sub(self.command_connections),
            });
        }
        if self.max_resident_bytes < MIN_RESIDENT_BYTES {
            return Err(ConfigError::ResidentBytesBelowInteropMinimum {
                configured: self.max_resident_bytes,
                minimum: MIN_RESIDENT_BYTES,
            });
        }
        // The transport, resident, and terminal ceilings stay distinct; their sum must still be
        // representable so admission never reasons about a wrapped aggregate.
        self.checked_aggregate()?;
        // Tokio semaphores cap permits below `u32::MAX` on 32-bit targets; byte-granular charges must fit in that cap so `ByteBudget::new` cannot panic.
        // counts.
        let max_budget_bytes = (tokio::sync::Semaphore::MAX_PERMITS as u64).min(u32::MAX as u64);
        if self.max_resident_bytes > max_budget_bytes {
            return Err(ConfigError::ResidentBytesTooLarge {
                configured: self.max_resident_bytes,
                maximum: max_budget_bytes,
            });
        }
        Ok(())
    }
}

/// The complete byte commitment a configuration admits: three distinct ceilings and their
/// checked sum. `total` is a virtual commitment, not a residency claim: pool mappings are
/// sparse and private copies are bounded by the resident pools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResidentAggregate {
    /// Mapped bytes plus private ledgers for the pools of all connections, from the transport's
    /// checked layout charges.
    pub transport_bytes: u64,
    /// `max_resident_bytes`: ingress admission, egress, and scratch slices.
    pub host_bytes: u64,
    /// Dedicated terminal encoding bytes for all connections, outside `host_bytes`.
    pub terminal_bytes: u64,
    /// `transport_bytes + host_bytes + terminal_bytes`.
    pub total: u64,
}

impl HostLimits {
    /// Terminal encoding bytes reserved for all connections.
    pub fn terminal_reserved_bytes(&self) -> Result<u64, ConfigError> {
        u64::try_from(self.all_connections())
            .ok()
            .and_then(|connections| connections.checked_mul(TERMINAL_RESERVED_BYTES_PER_CONNECTION))
            .ok_or(ConfigError::AggregateOverflow)
    }

    /// The checked aggregate of the transport, resident, and terminal ceilings. Fails on
    /// arithmetic overflow rather than admitting a configuration whose total cannot be stated.
    pub fn checked_aggregate(&self) -> Result<ResidentAggregate, ConfigError> {
        let per_connection = crate::ring_transport::ring_profile()
            .charges()
            .committed_bytes()
            .ok_or(ConfigError::AggregateOverflow)?;
        let transport_bytes = u64::try_from(self.all_connections())
            .ok()
            .and_then(|connections| connections.checked_mul(per_connection))
            .ok_or(ConfigError::AggregateOverflow)?;
        let terminal_bytes = self.terminal_reserved_bytes()?;
        let total = transport_bytes
            .checked_add(self.max_resident_bytes)
            .and_then(|sum| sum.checked_add(terminal_bytes))
            .ok_or(ConfigError::AggregateOverflow)?;
        Ok(ResidentAggregate {
            transport_bytes,
            host_bytes: self.max_resident_bytes,
            terminal_bytes,
            total,
        })
    }
}

/// Each operation owns exactly one absolute deadline or period.
/// Stages within an operation share its deadline budget.
#[derive(Debug, Clone)]
pub struct HostTiming {
    /// The authentication deadline covers the whole three-message exchange for each accepted socket.
    pub auth_deadline: Duration,
    /// The frame deadline covers the remaining header and body after the first header byte arrives.
    /// Idle waiting between frames is unbounded (protocol §6.3).
    /// The frame deadline also bounds writing one dequeued frame to the consumer.
    /// The host retires a peer that stops reading instead of allowing it to pin shared egress budget indefinitely.
    /// budget indefinitely.
    pub frame_deadline: Duration,
    /// A writer whose oldest unwritten frame that holds egress bytes (or, with its pending set
    /// full, of any charge) has stood this long while a charge of another connection waits on the
    /// shared egress budget, or while the host drains for a shutdown, is retired as its holder
    /// (protocol §7.6). Under such a wait this, and
    /// not `frame_deadline`, is the time a peer has to take such a frame, so set it above the time
    /// a supported client needs for one largest frame. A value above `frame_deadline` has no
    /// effect: the frame deadline retires the writer first. `shutdown_deadline` still ends a drain,
    /// for a peer inside this bound too. With the number of connections it also
    /// bounds how long a frame waits for its bytes ([`Self::budget_wait`]).
    pub stall_bound: Duration,
    /// The budget covers the bind, route-gone, initialization, and health callbacks and the shutdown
    /// of an incarnation that recorded `running`; expiry is host-fatal.
    /// A wait step that a suspension wakes more than 1 s late charges the callback's poll CPU time,
    /// capped at the step's scheduled length plus 1 s, and at least that length when the step
    /// before it was that late too (protocol §9.3).
    pub lifecycle_callback_deadline: Duration,
    /// The route-close budget settles or cancels one route's admitted work.
    pub route_close_budget: Duration,
    /// How long a client waits for a connection where each is taken, before it is told so, counted from the accept. A
    /// connection that ends gives its place back a moment later. It is spent from the client's own two seconds for the
    /// whole setup, so keep it well below them. It has to be shorter than `transport_setup_deadline`, which the wait for
    /// the memory of the rings spends as well. Zero is no wait.
    pub place_wait: Duration,
    pub transport_setup_deadline: Duration,
    /// The shutdown deadline covers the whole graceful-shutdown drain.
    pub shutdown_deadline: Duration,
    pub health_interval: Duration,
    /// How long the handler has for the list of `host.projects`, which is answered as unavailable behind it.
    pub projects_bound: Duration,
}

/// The most other connections that a frame's wait for a shared budget grows with, so that no answer waits longer for its
/// bytes than the 62 seconds of the defaults that the wire document states, however many connections a host serves.
const STALLED_OTHERS: usize = 16;

impl HostTiming {
    /// How long a frame, on its way in or out, waits for bytes of a budget that all connections
    /// share before its own connection is retired (protocol §7.6). Each other connection of a client and of the
    /// host itself counts as one that can hold those bytes for the stall bound, one behind the other, and is then
    /// retired; where the frame deadline is the shorter of the two, it ends a holder first. What the stall bound
    /// does not end, such as a handler that has not sent yet, has the frame deadline on top. The connections of an
    /// operator's commands can hold those bytes too. They are left out so that the wait stays as long as it was, and
    /// the time on top has to cover them, as it has to cover what stands past [`STALLED_OTHERS`].
    pub fn budget_wait(&self, limits: &HostLimits) -> Duration {
        let others = limits
            .max_connections
            .saturating_add(limits.own_connections)
            .saturating_sub(1)
            .min(STALLED_OTHERS);
        let others = u32::try_from(others).unwrap_or(u32::MAX);
        self.stall_bound
            .min(self.frame_deadline)
            .saturating_mul(others)
            .saturating_add(self.frame_deadline)
    }
}

impl Default for HostTiming {
    fn default() -> Self {
        Self {
            auth_deadline: Duration::from_secs(2),
            frame_deadline: Duration::from_secs(30),
            stall_bound: Duration::from_secs(2),
            lifecycle_callback_deadline: Duration::from_secs(30),
            route_close_budget: Duration::from_secs(5),
            place_wait: Duration::from_secs(1),
            transport_setup_deadline: Duration::from_secs(2),
            shutdown_deadline: Duration::from_secs(10),
            health_interval: Duration::from_secs(30),
            projects_bound: Duration::from_secs(1),
        }
    }
}

/// The host probes consumer liveness with Ping and client Pong.
///
/// Set `invalidate_on_missed` to false for clients that cannot answer Ping to preserve healthy long-running awaits.
/// Enabling `invalidate_on_missed` for clients that cannot answer Ping kills healthy long-running awaits.
#[derive(Debug, Clone)]
pub struct LivenessPolicy {
    pub ping_interval: Duration,
    pub pong_deadline: Duration,
    pub invalidate_on_missed: bool,
}

/// `HostInit` is a host-owned synthetic initialization payload handed to the linked handler.
/// The host hands the payload to the linked handler before the listener binds (protocol §8.1 steps 3–4).
#[derive(Clone, Default)]
pub struct HostInit {
    pub host_capabilities: Vec<String>,
    /// Managed deployments pass an opaque resolved storage descriptor.
    /// The handler deserializes the descriptor; the host never reads it.
    pub storage: Option<serde_json::Value>,
}

impl std::fmt::Debug for HostInit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The storage descriptor can carry credentials or deployment metadata.
        // presence only.
        f.debug_struct("HostInit")
            .field("host_capabilities", &self.host_capabilities)
            .field("storage", &self.storage.is_some())
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct HostConfig {
    /// Diagnostics, including `HostConfig`'s derived `Debug`, report only whether storage is present.
    /// contains `eidnara/run/connection.json`.
    pub data_dir: Option<PathBuf>,
    /// The host publishes `daemon_ver` and echoes it in the authentication `ServerProof`.
    pub daemon_ver: String,
    /// Tests set a different `wire_digest`, or `None`, to simulate another build's host.
    #[cfg(feature = "test-support")]
    pub wire_digest: Option<String>,
    /// `payload_manifest_digest` must contain 64 lowercase hex characters and defaults to `UNSTAGED_PAYLOAD_MANIFEST_DIGEST`.
    /// [`UNSTAGED_PAYLOAD_MANIFEST_DIGEST`].
    pub payload_manifest_digest: String,
    pub init: HostInit,
    pub limits: HostLimits,
    pub timing: HostTiming,
    /// `None` sends no Pings at all.
    pub liveness: Option<LivenessPolicy>,
}

impl Default for HostConfig {
    fn default() -> Self {
        Self {
            data_dir: None,
            daemon_ver: format!("{DAEMON_VER_PREFIX}{}", env!("CARGO_PKG_VERSION")),
            #[cfg(feature = "test-support")]
            wire_digest: Some(crate::wire_digest().to_owned()),
            payload_manifest_digest: UNSTAGED_PAYLOAD_MANIFEST_DIGEST.to_owned(),
            init: HostInit::default(),
            limits: HostLimits::default(),
            timing: HostTiming::default(),
            liveness: None,
        }
    }
}

impl HostConfig {
    /// The connection file and the `host.status` response share this `wire_digest`.
    pub(crate) fn published_wire_digest(&self) -> Option<String> {
        #[cfg(feature = "test-support")]
        let word = self.wire_digest.clone();
        #[cfg(not(feature = "test-support"))]
        let word = Some(crate::wire_digest().to_owned());
        word
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        self.limits.validate()?;
        if self.daemon_ver.is_empty() {
            return Err(ConfigError::EmptyDaemonVer);
        }
        if !self.daemon_ver.starts_with(DAEMON_VER_PREFIX) {
            return Err(ConfigError::DaemonVerMissingPrefix {
                expected: DAEMON_VER_PREFIX,
            });
        }
        if !crate::lifecycle::is_canonical_payload_digest(&self.payload_manifest_digest) {
            return Err(ConfigError::InvalidPayloadDigest {
                len: self.payload_manifest_digest.len(),
            });
        }
        // JSON serializes byte arrays as number arrays with one to three digits per byte, so sizing must use worst-case fills.
        // Validation must account for worst-case JSON byte-array encoding so generated bytes cannot exceed the caps at runtime.
        let auth_message_bytes = server_proof_message_bytes(&self.daemon_ver);
        let connection_file_bytes = serde_json::to_vec_pretty(&ConnectionInfo {
            setup_socket: "/tmp/eidnara-host.sock".to_owned(),
            key: vec![u8::MAX; KEY_LEN],
            daemon_id: [u8::MAX; DAEMON_ID_LEN],
            pid: u32::MAX,
            daemon_ver: self.daemon_ver.clone(),
            wire_digest: self.published_wire_digest(),
        })
        .expect("fixed publication shape serializes")
        .len();
        if auth_message_bytes > MAX_AUTH_MESSAGE_LEN as usize
            || connection_file_bytes > MAX_CONNECTION_FILE_LEN
        {
            return Err(ConfigError::DaemonVerTooLarge {
                auth_message_bytes,
                connection_file_bytes,
            });
        }
        let durations = [
            ("auth_deadline", self.timing.auth_deadline),
            ("frame_deadline", self.timing.frame_deadline),
            ("stall_bound", self.timing.stall_bound),
            (
                "lifecycle_callback_deadline",
                self.timing.lifecycle_callback_deadline,
            ),
            ("route_close_budget", self.timing.route_close_budget),
            (
                "transport_setup_deadline",
                self.timing.transport_setup_deadline,
            ),
            ("shutdown_deadline", self.timing.shutdown_deadline),
            ("health_interval", self.timing.health_interval),
            ("projects_bound", self.timing.projects_bound),
        ];
        for (name, value) in durations {
            if value.is_zero() {
                return Err(ConfigError::ZeroDuration { name });
            }
            if value > MAX_CONFIG_DURATION {
                return Err(ConfigError::DurationTooLarge { name });
            }
        }
        if self.timing.place_wait >= self.timing.transport_setup_deadline {
            return Err(ConfigError::PlaceWaitTooLong);
        }
        if let Some(liveness) = &self.liveness {
            if liveness.ping_interval.is_zero() || liveness.pong_deadline.is_zero() {
                return Err(ConfigError::ZeroDuration {
                    name: "liveness period",
                });
            }
            if liveness.ping_interval > MAX_CONFIG_DURATION
                || liveness.pong_deadline > MAX_CONFIG_DURATION
            {
                return Err(ConfigError::DurationTooLarge {
                    name: "liveness period",
                });
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    ZeroLimit {
        name: &'static str,
    },
    LimitTooLarge {
        name: &'static str,
        configured: usize,
        maximum: usize,
    },
    ZeroDuration {
        name: &'static str,
    },
    DurationTooLarge {
        name: &'static str,
    },
    /// A setup whose deadline ends within the wait for a place closes the socket without a word.
    PlaceWaitTooLong,
    EmptyDaemonVer,
    /// `daemon_ver` is bound into every handshake proof, so peers expect the published prefix.
    DaemonVerMissingPrefix {
        expected: &'static str,
    },
    /// The error carries only the offending length to keep diagnostics bounded.
    InvalidPayloadDigest {
        len: usize,
    },
    DaemonVerTooLarge {
        auth_message_bytes: usize,
        connection_file_bytes: usize,
    },
    ResidentBytesBelowInteropMinimum {
        configured: u64,
        minimum: u64,
    },
    ResidentBytesTooLarge {
        configured: u64,
        maximum: u64,
    },
    /// The transport commitment plus resident bytes for `max_connections` overflows `u64`.
    AggregateOverflow,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroLimit { name } => write!(f, "host limit {name} must be nonzero"),
            Self::LimitTooLarge {
                name,
                configured,
                maximum,
            } => write!(
                f,
                "host limit {name} is {configured}; supported maximum is {maximum}"
            ),
            Self::ZeroDuration { name } => write!(f, "host duration {name} must be nonzero"),
            Self::DurationTooLarge { name } => write!(
                f,
                "host duration {name} exceeds the supported maximum of {} seconds",
                MAX_CONFIG_DURATION.as_secs()
            ),
            Self::PlaceWaitTooLong => write!(
                f,
                "host duration place_wait must be shorter than transport_setup_deadline"
            ),
            Self::EmptyDaemonVer => write!(f, "daemon_ver must be nonempty"),
            Self::DaemonVerMissingPrefix { expected } => {
                write!(f, "daemon_ver must start with {expected:?}")
            }
            Self::InvalidPayloadDigest { len } => write!(
                f,
                "payload_manifest_digest must be 64 lowercase hex characters; got {len} bytes"
            ),
            Self::DaemonVerTooLarge {
                auth_message_bytes,
                connection_file_bytes,
            } => write!(
                f,
                "daemon_ver makes auth/publication too large ({auth_message_bytes}/{connection_file_bytes} bytes)"
            ),
            Self::ResidentBytesBelowInteropMinimum {
                configured,
                minimum,
            } => write!(
                f,
                "max_resident_bytes {configured} is below the host floor {minimum} \
                 (one maximum frame plus the egress and scratch reservations); \
                 raise max_resident_bytes to at least {minimum}"
            ),
            Self::ResidentBytesTooLarge {
                configured,
                maximum,
            } => write!(
                f,
                "max_resident_bytes {configured} exceeds supported maximum {maximum}"
            ),
            Self::AggregateOverflow => write!(
                f,
                "the transport and resident byte aggregate for max_connections overflows; lower max_connections or max_resident_bytes"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_validate() {
        HostConfig::default().validate().expect("defaults valid");
    }

    #[test]
    fn noncanonical_payload_digests_are_rejected() {
        for digest in [
            String::new(),
            "short".to_owned(),
            "E".repeat(64),
            "e".repeat(63),
            "e".repeat(65),
            format!("sha256:{}", "e".repeat(57)),
        ] {
            let config = HostConfig {
                payload_manifest_digest: digest.clone(),
                ..Default::default()
            };
            assert!(
                matches!(
                    config.validate(),
                    Err(ConfigError::InvalidPayloadDigest { .. })
                ),
                "digest {digest:?} must fail validation"
            );
        }
        HostConfig {
            payload_manifest_digest: "e".repeat(64),
            ..Default::default()
        }
        .validate()
        .expect("a canonical digest validates");
    }

    #[test]
    fn zero_limits_rejected() {
        let limits = HostLimits {
            max_routes: 0,
            ..Default::default()
        };
        assert_eq!(
            limits.validate(),
            Err(ConfigError::ZeroLimit { name: "max_routes" })
        );
    }

    #[test]
    fn the_resident_cap_splits_into_three_non_overlapping_pools() {
        let frame = MAX_BODY_LEN as u64;
        assert_eq!(
            MIN_RESIDENT_BYTES,
            frame + EGRESS_RESERVED_BYTES + SCRATCH_RESERVED_BYTES,
            "the floor must be exactly the sum of the three pools"
        );
        // `MIN_RESIDENT_BYTES` leaves one `MAX_BODY_LEN` after reserving the egress and scratch slices.
        let admission_at_floor =
            MIN_RESIDENT_BYTES - EGRESS_RESERVED_BYTES - SCRATCH_RESERVED_BYTES;
        assert_eq!(admission_at_floor, frame);
        // deployment tuning.
        let defaults = HostLimits::default();
        assert!(defaults.max_resident_bytes >= MIN_RESIDENT_BYTES);
        let admission_at_default =
            defaults.max_resident_bytes - EGRESS_RESERVED_BYTES - SCRATCH_RESERVED_BYTES;
        assert!(admission_at_default > frame);
        // egress guarantees.
        assert!(
            admission_at_default - frame > 0,
            "catalog headroom comes out of admission, not the reserved slices"
        );
    }

    #[test]
    fn byte_budget_below_interop_minimum_rejected() {
        let mut limits = HostLimits {
            max_resident_bytes: MIN_RESIDENT_BYTES - 1,
            ..Default::default()
        };
        assert!(matches!(
            limits.validate(),
            Err(ConfigError::ResidentBytesBelowInteropMinimum { .. })
        ));
        limits.max_resident_bytes = MIN_RESIDENT_BYTES;
        limits.validate().expect("exact minimum accepted");
        // The terminal encoding slice is its own ceiling beside the resident pools; the
        // aggregate sums all three with checked arithmetic.
        let aggregate = limits.checked_aggregate().expect("aggregate");
        assert_eq!(aggregate.host_bytes, MIN_RESIDENT_BYTES);
        assert_eq!(
            aggregate.terminal_bytes,
            limits.all_connections() as u64 * TERMINAL_RESERVED_BYTES_PER_CONNECTION
        );
        assert_eq!(
            aggregate.total,
            aggregate.transport_bytes + MIN_RESIDENT_BYTES + aggregate.terminal_bytes
        );
        assert!(aggregate.transport_bytes > 0);
    }

    #[test]
    fn aggregate_overflow_is_rejected_before_activation() {
        // `max_connections` is already capped by the affordable count, so overflow can only
        // arrive through the resident budget: a total that cannot be stated is refused rather
        // than admitted with a wrapped ceiling.
        let limits = HostLimits {
            max_resident_bytes: u64::MAX,
            ..Default::default()
        };
        assert!(matches!(
            limits.checked_aggregate(),
            Err(ConfigError::AggregateOverflow)
        ));
        let exact = HostLimits::default();
        let aggregate = exact.checked_aggregate().expect("default aggregate");
        assert_eq!(
            aggregate.terminal_bytes,
            exact.all_connections() as u64 * 64 * TERMINAL_FRAME_BYTES,
            "63 credits plus one pre-admission rejection slice per connection"
        );
        assert_eq!(
            TERMINAL_CREDITS_PER_CONNECTION as u32 + 1,
            crate::ring_transport::ring_profile()
                .geometry()
                .class(shm_transport::pool::BlockClass::Terminal)
                .count,
            "one credit per reserved terminal block, less the block kept for a pre-admission \
             rejection"
        );
    }

    #[test]
    fn oversize_byte_budget_rejected() {
        let limits = HostLimits {
            max_resident_bytes: u32::MAX as u64 + 1,
            ..Default::default()
        };
        assert!(matches!(
            limits.validate(),
            Err(ConfigError::ResidentBytesTooLarge { .. })
        ));
    }

    #[test]
    fn constructor_capacity_bounds_are_validated() {
        let too_many_routes = HostLimits {
            max_routes: u16::MAX as usize + 1,
            ..Default::default()
        };
        assert!(matches!(
            too_many_routes.validate(),
            Err(ConfigError::LimitTooLarge {
                name: "max_routes",
                ..
            })
        ));

        let too_many_tasks = HostLimits {
            max_handler_tasks: tokio::sync::Semaphore::MAX_PERMITS + 1,
            ..Default::default()
        };
        assert!(matches!(
            too_many_tasks.validate(),
            Err(ConfigError::LimitTooLarge {
                name: "max_handler_tasks",
                ..
            })
        ));
    }

    #[test]
    fn daemon_version_boundary_keeps_auth_and_discovery_readable() {
        let versioned = |len: usize| format!("{DAEMON_VER_PREFIX}{}", "v".repeat(len));
        let mut first_rejected = None;
        for len in 1..=10_000 {
            let config = HostConfig {
                daemon_ver: versioned(len),
                ..Default::default()
            };
            if matches!(
                config.validate(),
                Err(ConfigError::DaemonVerTooLarge { .. })
            ) {
                first_rejected = Some(len);
                break;
            }
        }
        let first_rejected = first_rejected.expect("a finite auth cap exists");
        HostConfig {
            daemon_ver: versioned(first_rejected - 1),
            ..Default::default()
        }
        .validate()
        .expect("the exact accepted boundary is usable");
        assert!(matches!(
            HostConfig {
                daemon_ver: versioned(first_rejected),
                ..Default::default()
            }
            .validate(),
            Err(ConfigError::DaemonVerTooLarge { .. })
        ));
    }

    #[test]
    fn daemon_version_must_carry_the_published_prefix() {
        assert!(
            HostConfig::default()
                .daemon_ver
                .starts_with(DAEMON_VER_PREFIX)
        );
        for daemon_ver in [
            "1.2.3",
            "host/1.2.3",
            "eidnara-host-1.2.3",
            " eidnara-host/1.2.3",
        ] {
            let config = HostConfig {
                daemon_ver: daemon_ver.to_owned(),
                ..Default::default()
            };
            assert!(
                matches!(
                    config.validate(),
                    Err(ConfigError::DaemonVerMissingPrefix {
                        expected: DAEMON_VER_PREFIX
                    })
                ),
                "daemon_ver {daemon_ver:?} must fail validation"
            );
        }
    }

    #[test]
    fn zero_durations_rejected() {
        let mut config = HostConfig::default();
        config.timing.shutdown_deadline = Duration::ZERO;
        assert!(matches!(
            config.validate(),
            Err(ConfigError::ZeroDuration { .. })
        ));

        // A zero stall bound would retire a writer for any unwritten egress frame the moment
        // another connection's charge waits; a validation that left the bound out admits it.
        let mut config = HostConfig::default();
        config.timing.stall_bound = Duration::ZERO;
        assert!(matches!(
            config.validate(),
            Err(ConfigError::ZeroDuration {
                name: "stall_bound"
            })
        ));
    }

    /// The wire document states the stall bound's default (Section 7.6), and the daemon's
    /// stopped-reader test allows a round that bound and a margin of 1.5 s, so a default of 3 s
    /// passes there. A default that leaves the stated 2 s fails here, and so does a document that
    /// no longer states it.
    #[test]
    fn the_stall_bound_defaults_to_the_two_seconds_the_wire_document_states() {
        assert!(
            include_str!("../../../docs/host-wire-protocol.md")
                .contains("(`stall_bound`, default 2 s)")
        );
        assert_eq!(HostTiming::default().stall_bound, Duration::from_secs(2));
    }

    /// The wire document states what a frame waits for the bytes of a shared budget at most with the
    /// defaults (Section 7.6): the stall bound once for each other connection of a client and of the host itself, up to
    /// sixteen of them, and the frame deadline. Those of an operator's commands do not count. A
    /// frame deadline below the stall bound ends a holder first, so it counts in its place.
    #[test]
    fn the_wait_for_a_shared_budget_grows_with_the_connections_as_the_wire_document_states() {
        let mut timing = HostTiming::default();
        let limits = HostLimits::default();
        let wait = timing.budget_wait(&limits);
        assert_eq!(wait, Duration::from_secs(62));
        assert!(
            include_str!("../../../docs/host-wire-protocol.md").contains(&format!(
                "No more than 16 others are counted, so it is {} s at most with the defaults",
                wait.as_secs()
            ))
        );
        timing.frame_deadline = Duration::from_millis(100);
        assert_eq!(timing.budget_wait(&limits), Duration::from_millis(1_700));
        let commands_alone = HostLimits {
            max_connections: 0,
            own_connections: 0,
            ..limits
        };
        assert_eq!(timing.budget_wait(&commands_alone), timing.frame_deadline);
    }

    /// A host that waited for a place until its setup deadline would close the socket and say nothing.
    #[test]
    fn the_wait_for_a_place_ends_inside_the_deadline_of_the_setup() {
        let mut config = HostConfig::default();
        let setup = config.timing.transport_setup_deadline;
        for (wait, valid) in [
            (Duration::ZERO, true),
            (setup - Duration::from_millis(1), true),
            (setup, false),
            (Duration::MAX, false),
        ] {
            config.timing.place_wait = wait;
            let refused = (!valid).then_some(ConfigError::PlaceWaitTooLong);
            assert_eq!(config.validate().err(), refused, "{wait:?}");
        }
    }

    #[test]
    fn overflowing_durations_rejected() {
        let mut config = HostConfig::default();
        config.timing.shutdown_deadline = Duration::MAX;
        assert!(matches!(
            config.validate(),
            Err(ConfigError::DurationTooLarge {
                name: "shutdown_deadline"
            })
        ));

        let config = HostConfig {
            liveness: Some(LivenessPolicy {
                ping_interval: Duration::from_secs(30),
                pong_deadline: Duration::MAX,
                invalidate_on_missed: false,
            }),
            ..Default::default()
        };
        assert!(matches!(
            config.validate(),
            Err(ConfigError::DurationTooLarge { .. })
        ));

        let mut config = HostConfig::default();
        config.timing.shutdown_deadline = MAX_CONFIG_DURATION;
        config.validate().expect("exact maximum accepted");
    }
}
