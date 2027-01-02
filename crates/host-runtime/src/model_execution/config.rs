//!
//! The product contract fixes these caps as constants rather than deployment configuration.
//! The product contract fixes these values so producers, host resource declarations, and the run supervisor use the same limits.
//! `ModelExecutionLimits::default` mirrors these constants one-to-one.
//! Production uses `ModelExecutionLimits` defaults; tests may lower limits through `ModelExecutionLimits`.

use std::time::Duration;

/// A `session.send` at exactly `MAX_SEND_BODY_BYTES` is admitted; the first byte beyond it is rejected before any run state exists.
pub const MAX_SEND_BODY_BYTES: usize = 512 * 1024;

/// The OpenCode adapter passes inline `OPENCODE_CONFIG_CONTENT` as one environment string.
/// Linux limits each argv or environment string to `MAX_ARG_STRLEN` (32 pages, approximately 128 KiB); exceeding it makes `exec(2)` fail with `E2BIG`.
/// 96 KiB leaves envelope headroom below `MAX_ARG_STRLEN`.
/// A send within `MAX_SEND_BODY_BYTES` can contain a `system` prompt exceeding this limit.
/// The adapter rejects runs whose `system` prompt exceeds `MAX_OPENCODE_CONFIG_BYTES` with a structured message naming that bound.
/// The adapter rejects oversized configuration before `exec(2)` can fail with `E2BIG`.
pub const MAX_OPENCODE_CONFIG_BYTES: usize = 96 * 1024;

/// Each resolved Pi provider extension holds an open descriptor for the whole run and contributes an `--extension <path>` argv pair.
/// The bound keeps both the descriptor table and argv within limits `exec(2)` enforces.
pub const MAX_PI_PROVIDER_EXTENSIONS: usize = 32;

/// `MAX_RUN_REPLAY_BYTES` includes terminal headroom so a full replay can record one terminal unit.
pub const MAX_RUN_REPLAY_BYTES: usize = 1024 * 1024;

/// Admission reserves part of `MAX_RUN_REPLAY_BYTES` for `run_started`, `harness_dispatch`, one `answering_model` unit, and one terminal unit.
/// The run's base reservation includes this headroom, so these appends cannot fail from budget pressure.
/// Without this reservation, an overflowing run could fail to record the error that stopped it.
/// Without this reservation, an admitted run could terminate before spawning.
pub const TERMINAL_HEADROOM_BYTES: usize = 4096;

/// Immutable request bytes, replay allocation, session and run keys, and tombstone metadata draw on `MAX_RETAINED_BYTES`.
/// The supervisor enforces `MAX_RETAINED_BYTES` as a single accounting bound.
pub const MAX_RETAINED_BYTES: u64 = 64 * 1024 * 1024;

/// ModelExecution derives route-identity headroom from `MAX_BOUND_ROUTES` and enforces that limit at bind time.
/// ModelExecution enforces `MAX_BOUND_ROUTES` even when the host configures a larger `max_routes` value.
/// Raising the host's `max_routes` cannot increase ModelExecution's retained route identities beyond the declared reservation.
pub const MAX_BOUND_ROUTES: usize = 1024;

/// Deriving headroom from the `control` validation constants prevents a raised identity bound from under-declaring the reservation.
pub const MAX_ROUTE_PROJECT_ROOT_BYTES: usize = crate::control::MAX_PROJECT_ROOT_LEN;
pub const MAX_ROUTE_SESSION_BYTES: usize = crate::control::MAX_SESSION_LEN;
pub const MAX_ROUTE_PRINCIPAL_BYTES: usize = crate::control::MAX_PRINCIPAL_LEN;
pub const MAX_ROUTE_CREDENTIAL_FINGERPRINTS: usize = crate::control::MAX_CREDENTIAL_FINGERPRINTS;

/// Each fingerprint entry stores a provider name of at most 16 bytes and a 64-byte hex digest.
const FINGERPRINT_ENTRY_BYTES: u64 = 16 + 64;

/// The route-identity map lives outside the supervisor budget.
/// At most [`MAX_BOUND_ROUTES`] route identities exist outside the supervisor budget.
/// Each route stores provider fingerprints in a `BTreeMap`.
/// Heap strings and the outer `HashMap` slot add per-route cost.
/// The 1024-byte term covers `BTreeMap` and outer `HashMap` allocation overhead.
/// The host reserves this headroom in addition to [`MAX_RETAINED_BYTES`].
pub const ROUTE_IDENTITY_HEADROOM_BYTES: u64 = (MAX_BOUND_ROUTES as u64)
    * (MAX_ROUTE_PROJECT_ROOT_BYTES as u64
        + MAX_ROUTE_SESSION_BYTES as u64
        + MAX_ROUTE_PRINCIPAL_BYTES as u64
        + MAX_ROUTE_CREDENTIAL_FINGERPRINTS as u64 * FINGERPRINT_ENTRY_BYTES
        + 1024);

/// Each concurrent subprocess buffers at most this much stdout before the runner stops it.
/// `SubprocessLimits::default` and the capture headroom read this one value.
pub const MAX_BACKEND_STDOUT_BYTES: usize = 4 * 1024 * 1024;

/// The streamed stdout cap bounds parsing work even when the retained transcript stays small.
pub const MAX_BACKEND_STREAMED_STDOUT_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Each concurrent subprocess buffers at most this much stderr for diagnostics.
pub const MAX_BACKEND_STDERR_BYTES: usize = 64 * 1024;

/// Transcript parsing can retain four additional transcript-sized values simultaneously.
/// The parser can retain an owned JSON value deserialized from a transcript line.
/// The parser can retain the extracted message text separately from the JSON value.
/// The failure classifier scans a lowercase copy of the message text.
/// These five simultaneous transcript-sized allocations justify the factor.
const CAPTURE_COPIES: u64 = 5;

/// The live backend transcript headroom covers worst-case capture outside the supervisor budget.
/// The host reserves this headroom in addition to the retained budget.
pub const BACKEND_CAPTURE_HEADROOM_BYTES: u64 = (MAX_BACKEND_PROCESSES as u64)
    * ((MAX_BACKEND_STDOUT_BYTES as u64 + MAX_BACKEND_STDERR_BYTES as u64) * CAPTURE_COPIES
        + MAX_SEND_BODY_BYTES as u64);

/// `SessionKey::meta_bytes` charges each identity string this many times: the session map and `Run` each retain a copy of all, and `BackendRequest` one of the session alone.
pub const SESSION_IDENTITY_COPIES: usize = 3;

/// `SessionKey::meta_bytes` adds this fixed overhead for map slots and key allocation.
pub const KEY_META_OVERHEAD_BYTES: usize = 128;

/// This headroom covers deletion tombstones that are installed without retained-budget charges.
/// A delete/eviction race can install an uncharged tombstone after the retained budget is exhausted.
/// At most [`MAX_TERMINAL_SESSIONS`] tombstone session keys can exist because each counts toward that cap.
/// Each tombstone key can consume the `meta_bytes` worst case.
/// Uncharged tombstone keys remain outside the retained budget until expiry or cap eviction.
/// The host reserves this headroom in addition to the retained budget.
pub const DELETION_TOMBSTONE_HEADROOM_BYTES: u64 = (MAX_TERMINAL_SESSIONS as u64)
    * ((MAX_ROUTE_PROJECT_ROOT_BYTES as u64
        + MAX_ROUTE_SESSION_BYTES as u64
        + MAX_ROUTE_PRINCIPAL_BYTES as u64)
        * SESSION_IDENTITY_COPIES as u64
        + KEY_META_OVERHEAD_BYTES as u64);

/// [`MAX_ENV_SNAPSHOT_BYTES`] caps the environment captured at daemon startup.
///
/// Linux bounds each exec payload rather than the inherited environment itself.
/// On Linux, the exec-payload limit is derived from `RLIMIT_STACK`.
/// Only a bounded capture makes this limit a true environment-size ceiling.
/// Startup rejects larger environments instead of exceeding the host-reserved ingress budget.
/// Oversize environments fail startup with a named limit rather than exceed ingress headroom.
/// Startup rejects oversize environments rather than truncate variables.
/// Truncation can silently remove provider credentials.
///
/// The 1536 KiB cap leaves 512 KiB below a 2 MiB exec-payload limit.
/// The child exec payload includes the snapshot, adapter variables, and argv.
/// The child exec payload also includes generation and identity controls.
/// Startup rejects snapshots that would cause child execs to fail with `E2BIG`.
pub const MAX_ENV_SNAPSHOT_BYTES: usize = 1536 * 1024;

/// Charging only string bytes would admit environments with many short variables without accounting for per-entry allocation costs.
/// `ENV_ENTRY_OVERHEAD_BYTES` charges each variable for container and allocation overhead beyond its string bytes.
pub const ENV_ENTRY_OVERHEAD_BYTES: usize = 128;

/// `OPENCODE_CONFIG_CONTENT` contributes at most [`MAX_OPENCODE_CONFIG_BYTES`] bytes to the child environment.
/// Each spawn materializes adapter variables in three child-environment representations.
/// `ADAPTER_ENV_HEADROOM_BYTES` is multiplied by three because each spawn holds three child-environment representations.
pub const ADAPTER_ENV_HEADROOM_BYTES: u64 = MAX_OPENCODE_CONFIG_BYTES as u64 + 8 * 1024;

/// Each concurrent spawn holds three additional snapshot representations at peak.
/// `spawn` materializes the exec-ready C-string array in the parent.
/// The three per-spawn representations are freed when the child exits.
/// Each per-spawn representation includes [`ADAPTER_ENV_HEADROOM_BYTES`] in addition to the snapshot.
/// Admission charges [`ENV_ENTRY_OVERHEAD_BYTES`] per variable against [`MAX_ENV_SNAPSHOT_BYTES`], covering each representation's container overhead.
pub const ENV_SNAPSHOT_HEADROOM_BYTES: u64 = (1 + 3 * MAX_BACKEND_PROCESSES as u64)
    * MAX_ENV_SNAPSHOT_BYTES as u64
    + 3 * MAX_BACKEND_PROCESSES as u64 * ADAPTER_ENV_HEADROOM_BYTES;

/// The host keeps one address for each harness and provider for as long as it runs.
pub const KEPT_ADDRESSES_HEADROOM_BYTES: u64 = 2
    * super::subprocess::EnvSnapshot::SUPPORTED_PROVIDERS.len() as u64
    * super::provider_address::MAX_ADDRESS_BYTES as u64;

/// The reservation includes the supervisor's enforced budget and retention classes outside that budget.
/// The host subtracts `DECLARED_RETAINED_RESIDENT_BYTES` from ingress headroom.
/// Ingress sizing around ModelExecution must use `DECLARED_RETAINED_RESIDENT_BYTES`, not `MAX_RETAINED_BYTES` alone.
pub const DECLARED_RETAINED_RESIDENT_BYTES: u64 = MAX_RETAINED_BYTES
    + ROUTE_IDENTITY_HEADROOM_BYTES
    + BACKEND_CAPTURE_HEADROOM_BYTES
    + DELETION_TOMBSTONE_HEADROOM_BYTES
    + KEPT_ADDRESSES_HEADROOM_BYTES
    + ENV_SNAPSHOT_HEADROOM_BYTES;

/// The supervisor retains at most 256 terminal or deletion-tombstone sessions.
/// Beyond 256 retained terminal or deletion-tombstone sessions, the supervisor evicts the oldest eligible entry.
pub const MAX_TERMINAL_SESSIONS: usize = 256;

/// The supervisor retains terminal replay and deletion tombstones for 15 minutes.
/// After 15 minutes, an expired entry reports `missing` and releases its charges.
pub const TERMINAL_RETENTION: Duration = Duration::from_secs(15 * 60);

/// The supervisor rejects the 33rd queued-or-running run before creating an index entry.
pub const MAX_ACTIVE_RUNS: usize = 32;

/// `MAX_COMMAND_CALLBACKS` limits concurrent non-subscription command callbacks to 32.
pub const MAX_COMMAND_CALLBACKS: usize = 32;

/// `MAX_SUBSCRIBERS_PER_RUN` limits each run to two concurrent subscribers.
pub const MAX_SUBSCRIBERS_PER_RUN: usize = 2;

pub const MAX_TOTAL_SUBSCRIBERS: usize = 64;

/// Runs admitted after all eight backend permits are occupied remain `queued` until a permit frees.
pub const MAX_BACKEND_PROCESSES: usize = 8;

/// The paired reservations prevent saturated ModelExecution work from consuming a general admission slot.
pub const RESERVED_PENDING_REQUESTS: usize = 96;

pub const RESERVED_HANDLER_TASKS: usize = 96;

/// `MAX_OUTPUT_TOKENS_BOUND` rejects `generation.max_output_tokens` values above 1,000,000.
/// Providers enforce per-model ceilings separately from this bound.
pub const MAX_OUTPUT_TOKENS_BOUND: u64 = 1_000_000;

/// A pre-admission harness probe that has not answered within this budget reports the harness unavailable.
/// Bounding the probe keeps stalled sends from holding every reserved handler slot while cancel, delete, and status requests wait behind them.
pub const AVAILABILITY_PROBE_BUDGET: Duration = Duration::from_secs(5);

/// `ModelExecutionLimits::default()` uses the fixed product-contract capacities.
///
/// `ModelExecutionLimits` lets deterministic tests exercise eviction, overflow, and saturation with smaller capacities.
#[derive(Debug, Clone)]
pub struct ModelExecutionLimits {
    pub max_active_runs: usize,
    pub max_command_callbacks: usize,
    pub max_subscribers_per_run: usize,
    pub max_total_subscribers: usize,
    pub max_backend_processes: usize,
    pub max_run_replay_bytes: usize,
    pub max_retained_bytes: u64,
    pub max_terminal_sessions: usize,
    pub terminal_retention: Duration,
}

impl Default for ModelExecutionLimits {
    fn default() -> Self {
        Self {
            max_active_runs: MAX_ACTIVE_RUNS,
            max_command_callbacks: MAX_COMMAND_CALLBACKS,
            max_subscribers_per_run: MAX_SUBSCRIBERS_PER_RUN,
            max_total_subscribers: MAX_TOTAL_SUBSCRIBERS,
            max_backend_processes: MAX_BACKEND_PROCESSES,
            max_run_replay_bytes: MAX_RUN_REPLAY_BYTES,
            max_retained_bytes: MAX_RETAINED_BYTES,
            max_terminal_sessions: MAX_TERMINAL_SESSIONS,
            terminal_retention: TERMINAL_RETENTION,
        }
    }
}
