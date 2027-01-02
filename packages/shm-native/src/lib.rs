#![deny(unsafe_op_in_unsafe_fn)]

mod lifecycle;
mod napi_buffers;
mod scheduling;
mod setup;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::os::fd::{AsFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use napi::bindgen_prelude::{AsyncTask, Buffer, FnArgs, Function, Object};
use napi::{Env, Error, JsValue, Result, Status, Task, Unknown, ValueType, sys};
use napi_derive::napi;
use shm_transport::backend::ring::{HOST_TO_PEER_LANE, PEER_TO_HOST_LANE, PoolGrant};
use shm_transport::backend::ring::{ProducerError, ProducerReservation, Ring, RingError};
use shm_transport::descriptor::{WIRE_HEADER_BYTES, check_wire_header};
use shm_transport::lease::PayloadLease;
use shm_transport::pool::{BlockClass, Inventory};
use shm_transport::profile::host_payload_pool_profile;

use napi_buffers::ExternalRef;

const PROFILE: &str = shm_transport::profile::HOST_PAYLOAD_POOL_PROFILE;
const TOKENIZER_INPUT_ERROR: &str = "tokenizer input must be a string";
const TOKENIZER_FAILURE: &str = "native tokenizer failed";

/// The one bounded, redacted failure every malformed raw descriptor maps
/// to. Grant bytes, pids, fds, and key names never reach error messages.
const DESCRIPTOR_ERROR: &str = "invalid shared-memory descriptor";

#[napi(object)]
pub struct NativeTestPair {
    pub first: u32,
    pub second: u32,
    /// Ordinary descriptor slots per direction: how many frames a producer can publish before
    /// the consumer acknowledges any.
    pub descriptor_depth: u32,
    /// Largest body one ordinary block of the smallest class carries.
    pub smallest_body_capacity: u32,
    /// Blocks in the smallest ordinary class.
    pub smallest_class_count: u32,
}

#[napi(object)]
pub struct NativeSetupOptions {
    pub setup_socket: String,
    pub key: Buffer,
    pub daemon_id: Buffer,
    pub daemon_ver: String,
    pub timeout_ms: u32,
}

struct ActiveLease {
    // Owned: the lease keeps its backing mapped and returns the block on drop or `release`,
    // independently of the `Ring` that received it.
    lease: PayloadLease,
    buffers: Vec<ExternalRef>,
}

struct ActiveProducer {
    reservation: ProducerReservation<'static>,
    buffers: Vec<ExternalRef>,
}

struct PendingChannel {
    to_host: Box<Ring>,
    from_host: Box<Ring>,
    setup: Option<setup::PendingSetup>,
    reservation: GrantReservation,
}

struct Channel {
    // Field order is load-bearing: Rust drops fields in declaration order, so
    // every reservation that borrows `to_host` is dropped before its ring. Leases
    // own their backing and need no such order; they are dropped first anyway so
    // their returns publish while the channel still exists.
    producers: HashMap<u32, ActiveProducer>,
    active: HashMap<u32, ActiveLease>,
    // Aliases whose detachment failed; retained so the channel entry (and its
    // mapping) stays alive while a JS view may still be attached.
    stranded: Vec<ExternalRef>,
    to_host: Box<Ring>,
    from_host: Box<Ring>,
    next_producer: u32,
    next_lease: u32,
    // `next_lease` as of the previous readiness evaluation. A handler that took no frame since
    // then is not consuming, so a frame that it was offered does not earn another redispatch.
    dispatched_lease: u32,
    // The newest frame that a dispatch was started for, so that one which the handler left
    // unread earns no second one.
    offered: u64,
    // Set when `poll` found the ring empty and armed its data wait; a lease clears it. A signal
    // can clear the marker of that arm later. It then rings, so the wake that follows finds no
    // lease, and readiness arms again.
    data_armed: bool,
    closed: bool,
    // Latched when a receive-side failure was the peer hanging up on a drained ring; later
    // polls stay empty and `peer_closed` reports the hang-up.
    hung_up: bool,
    setup: Option<UnixStream>,
    // Held for its Drop: releasing the process-wide claim exactly when the
    // channel entry is removed keeps quarantined and alias-holding entries
    // reserved for as long as their mapping lives.
    _reservation: Option<GrantReservation>,
}

/// Process-wide claim on the encoded grants backing live channels.
///
/// Attachment exclusivity must span worker threads: each thread consults its
/// own `REGISTRY`, but every thread maps the same shared memory, so a grant
/// active on any thread is a concurrently duplicated descriptor on all of
/// them.
static ACTIVE_GRANTS: Mutex<BTreeSet<Vec<u8>>> = Mutex::new(BTreeSet::new());

/// Environment cleanup hook runs, process-wide.
static CLEANUP_RUNS: AtomicU64 = AtomicU64::new(0);
/// Alias-free channels the cleanup hook closed and dropped.
static CLEANUP_CLOSED_CHANNELS: AtomicU64 = AtomicU64::new(0);
/// Alias-holding channels the cleanup hook quarantined and leaked with their mapping. The
/// mapping and its charge persist until process exit, also after a worker thread ends.
static CLEANUP_QUARANTINED_CHANNELS: AtomicU64 = AtomicU64::new(0);

struct GrantReservation {
    grants: [Vec<u8>; 2],
}

impl GrantReservation {
    /// Atomically claims both lane grants; either grant already active
    /// anywhere in the process is a replayed or duplicated descriptor.
    fn claim(first: Vec<u8>, second: Vec<u8>) -> Result<Self> {
        let mut active = ACTIVE_GRANTS
            .lock()
            .map_err(|_| error("native grant registry is poisoned"))?;
        if active.contains(&first) || active.contains(&second) {
            return Err(error("shared-memory descriptor is already attached"));
        }
        active.insert(first.clone());
        active.insert(second.clone());
        Ok(Self {
            grants: [first, second],
        })
    }
}

impl Channel {
    /// Whether a JavaScript view of this channel's storage may still be attached: such a
    /// channel keeps its entry and its mapping until every alias is detached.
    fn holds_aliases(&self) -> bool {
        !(self.producers.is_empty() && self.active.is_empty() && self.stranded.is_empty())
    }

    /// Ends a dispatch for the frames of this channel: `true` asks for another one, `false`
    /// leaves the next frame to the doorbell or to a `poll` of the handler.
    fn settle_data(&mut self) -> std::result::Result<bool, RingError> {
        let progressed = self.next_lease != self.dispatched_lease;
        self.dispatched_lease = self.next_lease;
        if self.from_host.has_data()? {
            // A frame that no dispatch has offered, or one behind a lease that this one took.
            // One that the handler was offered and left waits for its next `poll`.
            let newest = self.from_host.newest_seen();
            let unoffered = self.offered != newest;
            self.offered = newest;
            return Ok(progressed || unoffered);
        }
        // `poll` armed the wait behind the lease that this dispatch took.
        if progressed && self.data_armed {
            return Ok(false);
        }
        // A wake that brought no lease may be that of a signal that cleared the marker of an
        // earlier arm, so that arm is not trusted. A refusal means that something came since
        // the look above.
        self.from_host.complete_data_wait()?;
        Ok(!self.from_host.arm_data_wait()?)
    }
}

impl Drop for GrantReservation {
    fn drop(&mut self) {
        if let Ok(mut active) = ACTIVE_GRANTS.lock() {
            for grant in &self.grants {
                active.remove(grant);
            }
        }
    }
}

#[derive(Default)]
struct Registry {
    next_channel: u32,
    next_pending: u32,
    channels: HashMap<u32, Channel>,
    pending: HashMap<u32, PendingChannel>,
    reactor: Option<scheduling::Reactor>,
    cleanup_registered: bool,
}

thread_local! {
    static REGISTRY: RefCell<Registry> = RefCell::new(Registry::default());
}

fn error(message: &'static str) -> Error {
    Error::new(Status::GenericFailure, message)
}

fn descriptor_error() -> Error {
    error(DESCRIPTOR_ERROR)
}

/// Swallows a JavaScript exception thrown by a hostile accessor or Proxy
/// trap during a raw property read, so the bounded descriptor error — not
/// provider-authored text — is what reaches the caller.
fn clear_pending_exception(env: &Env) {
    let mut pending = false;
    // SAFETY: env is the current environment.
    if unsafe { sys::napi_is_exception_pending(env.raw(), &mut pending) } == sys::Status::napi_ok
        && pending
    {
        let mut exception = std::ptr::null_mut();
        // SAFETY: exception receives the cleared value, which is discarded.
        let _ = unsafe { sys::napi_get_and_clear_last_exception(env.raw(), &mut exception) };
    }
}

fn cleared_descriptor_error(env: &Env) -> Error {
    clear_pending_exception(env);
    descriptor_error()
}

/// Reads one raw property exactly once. Missing/undefined properties and
/// throwing getters both map to the bounded descriptor error.
fn descriptor_field<'env>(env: &Env, object: &Object<'env>, name: &str) -> Result<Unknown<'env>> {
    match object.get::<Unknown<'env>>(name) {
        Ok(Some(value)) => Ok(value),
        Ok(None) => Err(descriptor_error()),
        Err(_) => Err(cleared_descriptor_error(env)),
    }
}

/// Decodes one raw numeric field without N-API numeric narrowing: the
/// value must already be a JavaScript number whose exact double is a
/// non-negative-zero integer inside `[min, max]`. `NaN`, infinities,
/// fractions, `-0`, and out-of-range values are all rejected before any
/// truncating cast exists.
fn integer_field(env: &Env, object: &Object<'_>, name: &str, min: f64, max: f64) -> Result<f64> {
    let value = descriptor_field(env, object, name)?;
    if value
        .get_type()
        .map_err(|_| cleared_descriptor_error(env))?
        != ValueType::Number
    {
        return Err(descriptor_error());
    }
    // SAFETY: the value was type-checked as Number above.
    let number: f64 = unsafe { value.cast::<f64>() }.map_err(|_| cleared_descriptor_error(env))?;
    if !number.is_finite()
        || number.fract() != 0.0
        || (number == 0.0 && number.is_sign_negative())
        || number < min
        || number > max
    {
        return Err(descriptor_error());
    }
    Ok(number)
}

/// Decodes one raw string field, bounding its length BEFORE materializing
/// it so a hostile oversized string is rejected without allocation.
fn string_field(env: &Env, object: &Object<'_>, name: &str, max_len: usize) -> Result<String> {
    let value = descriptor_field(env, object, name)?;
    if value
        .get_type()
        .map_err(|_| cleared_descriptor_error(env))?
        != ValueType::String
    {
        return Err(descriptor_error());
    }
    let mut len = 0usize;
    // SAFETY: value is a live string in env; a null buffer queries length.
    let status = unsafe {
        sys::napi_get_value_string_utf8(env.raw(), value.raw(), std::ptr::null_mut(), 0, &mut len)
    };
    if status != sys::Status::napi_ok || len > max_len {
        return Err(cleared_descriptor_error(env));
    }
    // SAFETY: the value was type-checked as String above.
    unsafe { value.cast::<String>() }.map_err(|_| cleared_descriptor_error(env))
}

fn strict_hex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let ascii = text.as_bytes();
    if ascii.len() != N * 2 {
        return None;
    }
    // Strict lowercase hexadecimal only, matching the host encoder;
    // `from_str_radix` would also admit uppercase and sign prefixes.
    fn nibble(byte: u8) -> Option<u8> {
        match byte {
            b'0'..=b'9' => Some(byte - b'0'),
            b'a'..=b'f' => Some(byte - b'a' + 10),
            _ => None,
        }
    }
    let mut bytes = [0u8; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = nibble(ascii[index * 2])? << 4 | nibble(ascii[index * 2 + 1])?;
    }
    Some(bytes)
}

/// `Ring::attach` validates a grant against its own mapping, not against `PROFILE`, so two
/// self-consistent grants with different geometry would otherwise attach as one channel.
pub(crate) fn grant_matches_profile(grant: PoolGrant) -> bool {
    let Ok(profile) = host_payload_pool_profile() else {
        return false;
    };
    grant.geometry() == profile.geometry()
        && grant.mapping_bytes() == profile.mapping_bytes_per_direction()
}

/// Whether `hex` decodes as a current-layout grant. Test fixtures use this to prove a
/// descriptor is valid before mutating it, so a rejection they then assert comes from the
/// mutation rather than from a stale grant encoding.
#[napi]
pub fn grant_decodes(hex: String) -> bool {
    strict_hex::<{ PoolGrant::encoded_len() }>(&hex)
        .and_then(|bytes| PoolGrant::decode(bytes).ok())
        .is_some_and(grant_matches_profile)
}

/// Duplicates caller-supplied descriptor numbers with `fcntl`, which reports `EBADF` for
/// closed descriptors. A `BorrowedFd` would assert a validity JavaScript cannot guarantee.
fn clone_descriptors(fds: [i32; 3]) -> Result<[OwnedFd; 3]> {
    let mut descriptors = Vec::with_capacity(3);
    for fd in fds {
        // SAFETY: `fcntl` accepts arbitrary descriptor numbers; a negative result is handled below.
        let duplicate = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 0) };
        if duplicate < 0 {
            return Err(error("shared-memory attachment failed"));
        }
        // SAFETY: a non-negative `F_DUPFD_CLOEXEC` result is a fresh descriptor this process owns.
        descriptors.push(unsafe { OwnedFd::from_raw_fd(duplicate) });
    }
    descriptors
        .try_into()
        .map_err(|_| error("shared-memory attachment failed"))
}

fn attach_ring(descriptors: [OwnedFd; 3], grant: PoolGrant) -> Result<Ring> {
    let ring =
        Ring::attach(descriptors, grant).map_err(|_| error("shared-memory attachment failed"))?;
    // Setup attaches only fresh pools: traffic already in flight means the pool was not created
    // for this attachment.
    if !ring.is_fresh() {
        return Err(error("shared-memory attachment failed"));
    }
    Ok(ring)
}

fn cleanup_created_refs(
    env: &Env,
    ring: &Ring,
    stranded: &mut Vec<ExternalRef>,
    buffers: Vec<ExternalRef>,
) -> Result<()> {
    if napi_buffers::detach_all(env, &buffers).is_err() {
        // A failed detach leaves JS views possibly attached to ring memory.
        // The references move into `stranded` so their lifetime records (and
        // the channel entry holding the mapping) survive until a later
        // detachment succeeds.
        ring.enter_quarantine();
        stranded.extend(buffers);
        return Err(error(
            "external alias state is unknown; storage quarantined",
        ));
    }
    if napi_buffers::delete_all(env, buffers).is_err() {
        ring.enter_quarantine();
        return Err(error("external alias cleanup failed; storage quarantined"));
    }
    Ok(())
}

// Retries detachment of aliases stranded by an earlier failed cleanup. Entries
// leave `stranded` only once detachment succeeds, so the channel stays
// registered while any alias may still be attached.
fn detach_stranded(env: &Env, channel: &mut Channel) -> Result<()> {
    if channel.stranded.is_empty() {
        return Ok(());
    }
    if napi_buffers::detach_all(env, &channel.stranded).is_err() {
        return Err(error(
            "external alias state is unknown; storage quarantined",
        ));
    }
    if napi_buffers::delete_all(env, std::mem::take(&mut channel.stranded)).is_err() {
        return Err(error("external alias cleanup failed; storage quarantined"));
    }
    Ok(())
}

fn detach_active(env: &Env, channel: &mut Channel, token: u32, complete: bool) -> Result<()> {
    let Some(active) = channel.active.remove(&token) else {
        return Err(error("receive lease is already released"));
    };
    if napi_buffers::detach_all(env, &active.buffers).is_err() {
        channel.from_host.enter_quarantine();
        channel.active.insert(token, active);
        return Err(error("receive alias state is unknown; storage quarantined"));
    }
    // Past the successful detach the token is consumed: these failures carry the prefix the
    // JavaScript wrapper uses to release its handle rather than offer a retry that would fail as
    // already released.
    if napi_buffers::delete_all(env, active.buffers).is_err() {
        channel.from_host.enter_quarantine();
        return Err(consumed_error(
            "receive alias cleanup failed; storage quarantined",
        ));
    }
    if complete {
        active
            .lease
            .release()
            .map_err(|_| consumed_error("receive completion failed"))?;
    }
    Ok(())
}

fn detach_producer(
    env: &Env,
    channel: &mut Channel,
    token: u32,
) -> Result<ProducerReservation<'static>> {
    let Some(active) = channel.producers.remove(&token) else {
        return Err(error("producer reservation is already released"));
    };
    if napi_buffers::detach_all(env, &active.buffers).is_err() {
        channel.to_host.enter_quarantine();
        channel.producers.insert(token, active);
        return Err(error(
            "producer alias state is unknown; storage quarantined",
        ));
    }
    if napi_buffers::delete_all(env, active.buffers).is_err() {
        channel.to_host.enter_quarantine();
        return Err(consumed_error(
            "producer alias cleanup failed; storage quarantined",
        ));
    }
    Ok(active.reservation)
}

/// Detaches every alias the channel still holds. A failure does not stop the sweep: the
/// remaining producers, leases, and stranded views are still detached, and the first
/// failure is returned once every alias has been processed.
fn detach_all_aliases(env: &Env, channel: &mut Channel, complete_leases: bool) -> Result<()> {
    let mut first_failure = None;
    let mut record = |result: Result<()>| {
        if let Err(failure) = result
            && first_failure.is_none()
        {
            first_failure = Some(failure);
        }
    };
    let producer_tokens: Vec<u32> = channel.producers.keys().copied().collect();
    for token in producer_tokens {
        record(detach_producer(env, channel, token).map(ProducerReservation::abort));
    }
    let tokens: Vec<u32> = channel.active.keys().copied().collect();
    for token in tokens {
        record(detach_active(env, channel, token, complete_leases));
    }
    record(detach_stranded(env, channel));
    first_failure.map_or(Ok(()), Err)
}

fn close_channel(env: &Env, channel: &mut Channel) -> Result<()> {
    channel.closed = true;
    if let Some(mut setup) = channel.setup.take() {
        setup::goodbye(&mut setup);
    }
    detach_all_aliases(env, channel, true)
}

fn quarantine_channel(env: &Env, channel: &mut Channel) -> Result<()> {
    channel.closed = true;
    // The quarantine retains the mapping, not the peer. Holding `setup` keeps the host's connection permit and both rings for the process lifetime.
    if let Some(mut setup) = channel.setup.take() {
        setup::goodbye(&mut setup);
    }
    channel.to_host.enter_quarantine();
    channel.from_host.enter_quarantine();
    detach_all_aliases(env, channel, false)
}

fn insert_channel(registry: &mut Registry, channel: Channel) -> Result<u32> {
    let id = allocate_token(&mut registry.next_channel, &registry.channels)
        .ok_or_else(|| error("native channel identity exhausted"))?;
    registry.channels.insert(id, channel);
    Ok(id)
}

/// Wrapping permits token reuse after `u32` exhaustion; `in_use` prevents collisions with
/// outstanding tokens.
fn allocate_token<T>(next: &mut u32, in_use: &HashMap<u32, T>) -> Option<u32> {
    // Among any `len + 2` consecutive values at most `len` are in use and at most one is
    // zero, so that many attempts always reach a free token.
    let attempts = in_use.len().saturating_add(2);
    for _ in 0..attempts {
        *next = next.wrapping_add(1);
        if *next != 0 && !in_use.contains_key(next) {
            return Some(*next);
        }
    }
    None
}

/// Runs while the environment is torn down, when JavaScript cannot run and no handle scope
/// is open, so it makes no N-API call that needs either. An alias-free channel says goodbye
/// and drops its mapping. A channel that still holds an alias cannot detach it here: it is
/// quarantined, keeps its charge, and is leaked with its mapping until process exit, which
/// outlives a worker thread's environment.
fn cleanup_env(_raw_env: usize) {
    CLEANUP_RUNS.fetch_add(1, Ordering::Relaxed);
    REGISTRY.with(|registry| {
        if let Ok(mut registry) = registry.try_borrow_mut() {
            if let Some(mut reactor) = registry.reactor.take() {
                reactor.shutdown();
            }
            registry.pending.clear();
            for (_, mut channel) in registry.channels.drain() {
                channel.closed = true;
                if let Some(mut setup) = channel.setup.take() {
                    setup::goodbye(&mut setup);
                }
                if channel.holds_aliases() {
                    channel.to_host.enter_quarantine();
                    channel.from_host.enter_quarantine();
                    CLEANUP_QUARANTINED_CHANNELS.fetch_add(1, Ordering::Relaxed);
                    std::mem::forget(channel);
                } else {
                    CLEANUP_CLOSED_CHANNELS.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
    });
}

fn ensure_cleanup(env: &Env, registry: &mut Registry) -> Result<()> {
    if registry.cleanup_registered {
        return Ok(());
    }
    let raw = env.raw() as usize;
    env.add_async_cleanup_hook(raw, cleanup_env)?;
    registry.cleanup_registered = true;
    Ok(())
}

#[napi]
pub fn estimate_tokens(text: Unknown<'_>) -> Result<u32> {
    if text.get_type().map_err(|_| error(TOKENIZER_INPUT_ERROR))? != ValueType::String {
        return Err(error(TOKENIZER_INPUT_ERROR));
    }
    // SAFETY: the value was type-checked as String above.
    let text: String =
        unsafe { text.cast::<String>() }.map_err(|_| error(TOKENIZER_INPUT_ERROR))?;
    u32::try_from(tokenizer::estimate_tokens(&text)).map_err(|_| error(TOKENIZER_FAILURE))
}

#[napi]
pub fn napi_version(env: &Env) -> Result<u32> {
    let mut version = 0u32;
    // SAFETY: version points to writable storage and env is current.
    let status = unsafe { napi::sys::napi_get_version(env.raw(), &mut version) };
    if status == napi::sys::Status::napi_ok {
        Ok(version)
    } else {
        Err(error("N-API version probe failed"))
    }
}

#[napi]
pub fn build_profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

#[napi]
pub fn build_target() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

#[napi]
pub fn qualified_test_profile() -> &'static str {
    PROFILE
}

/// FNV-1a digest of the sources this addon was built from, computed by `build.rs`.
#[napi]
pub fn source_digest() -> &'static str {
    env!("EIDNARA_SHM_NATIVE_SOURCE_DIGEST")
}

#[napi]
pub fn create_external_probe<'env>(env: &'env Env, length: u32) -> Result<Unknown<'env>> {
    napi_buffers::create_owned_probe(env, length as usize)
}

#[napi]
pub fn detach_array_buffer(env: &Env, buffer: Unknown<'_>) -> Result<bool> {
    napi_buffers::detach_value(env, buffer)
}

#[napi]
pub fn register_cleanup_probe(env: &Env, path: String) -> Result<()> {
    lifecycle::register_cleanup_marker(env, PathBuf::from(path))
}

#[napi]
pub fn probe_cleanup_hooks(env: &Env) -> Result<()> {
    lifecycle::probe_async_cleanup_hooks(env)
}

/// False once the reactor has dropped the channel, including after a dead peer.
#[napi]
pub fn is_watching(channel_id: u32) -> bool {
    REGISTRY.with(|registry| {
        registry.try_borrow().is_ok_and(|registry| {
            registry
                .reactor
                .as_ref()
                .is_some_and(|reactor| reactor.is_registered(channel_id))
        })
    })
}

/// Whether a producer token is still registered. A wrapper asks this after a partial close so
/// a token the sweep already consumed retires while one the sweep could not detach stays
/// releasable. A busy registry (a re-entrant query from inside a native callback) is an
/// error rather than `false`, so the wrapper never retires a token it could not observe.
#[napi]
pub fn producer_registered(channel_id: u32, token: u32) -> Result<bool> {
    REGISTRY.with(|registry| {
        let registry = registry
            .try_borrow()
            .map_err(|_| error("native channel is busy"))?;
        Ok(registry
            .channels
            .get(&channel_id)
            .is_some_and(|channel| channel.producers.contains_key(&token)))
    })
}

/// Receive-lease counterpart of `producer_registered`.
#[napi]
pub fn lease_registered(channel_id: u32, token: u32) -> Result<bool> {
    REGISTRY.with(|registry| {
        let registry = registry
            .try_borrow()
            .map_err(|_| error("native channel is busy"))?;
        Ok(registry
            .channels
            .get(&channel_id)
            .is_some_and(|channel| channel.active.contains_key(&token)))
    })
}

/// Whether the channel entry still exists; a failed close is "consumed" only when it is gone.
#[napi]
pub fn channel_registered(channel_id: u32) -> Result<bool> {
    REGISTRY.with(|registry| {
        let registry = registry
            .try_borrow()
            .map_err(|_| error("native channel is busy"))?;
        Ok(registry.channels.contains_key(&channel_id))
    })
}

#[napi]
pub fn native_leak_diagnostics() -> u32 {
    napi_buffers::leak_diagnostics().min(u64::from(u32::MAX)) as u32
}

#[napi]
pub fn active_external_ref_count() -> u32 {
    napi_buffers::active_external_refs().min(u64::from(u32::MAX)) as u32
}

#[napi]
pub fn set_external_view_failpoint(call: u32) {
    napi_buffers::set_external_view_failpoint(call);
}

/// Makes the `call`th alias detachment from now fail; `0` disarms.
#[napi]
pub fn set_detach_failpoint(call: u32) {
    napi_buffers::set_detach_failpoint(call);
}

/// Makes the `call`th reference deletion from now fail; `0` disarms.
#[napi]
pub fn set_delete_failpoint(call: u32) {
    napi_buffers::set_delete_failpoint(call);
}

/// Makes the `call`th external reference creation from now fail; `0` disarms.
#[napi]
pub fn set_reference_failpoint(call: u32) {
    napi_buffers::set_reference_failpoint(call);
}

/// Loses the `call`th readiness call from now, as where the runtime accepts it and never runs
/// it; `0` disarms.
#[napi]
pub fn set_lost_call_failpoint(call: u32) {
    scheduling::set_lost_call_failpoint(call);
}

/// Process-wide teardown counts: `[cleanup hook runs, alias-free channels the hook closed,
/// alias-holding channels the hook quarantined and leaked, borrowed views finalized]`.
#[napi]
pub fn teardown_diagnostics() -> Vec<u32> {
    let clamp = |value: u64| value.min(u64::from(u32::MAX)) as u32;
    vec![
        clamp(CLEANUP_RUNS.load(Ordering::Relaxed)),
        clamp(CLEANUP_CLOSED_CHANNELS.load(Ordering::Relaxed)),
        clamp(CLEANUP_QUARANTINED_CHANNELS.load(Ordering::Relaxed)),
        clamp(napi_buffers::finalized_views()),
    ]
}

#[napi]
pub fn worker_limit() -> u32 {
    scheduling::WORKER_LIMIT
}

#[napi]
pub fn active_channel_count() -> Result<u32> {
    REGISTRY.with(|registry| {
        u32::try_from(
            registry
                .try_borrow()
                .map_err(|_| error("native channel registry is busy"))?
                .channels
                .len(),
        )
        .map_err(|_| error("native channel count overflow"))
    })
}

#[napi]
pub fn attach(env: &Env, descriptor: Unknown<'_>) -> Result<u32> {
    {
        const GRANT_HEX_LEN: usize = PoolGrant::encoded_len() * 2;
        // The raw descriptor is checked before bindgen narrowing or coercion.
        // Rejected descriptors produce no side effects.
        if descriptor.get_type().map_err(|_| descriptor_error())? != ValueType::Object {
            return Err(descriptor_error());
        }
        // SAFETY: the value was type-checked as Object above.
        let object = unsafe { descriptor.cast::<Object>() }.map_err(|_| descriptor_error())?;
        let profile = string_field(env, &object, "profile", 256)?;
        if profile != PROFILE {
            return Err(error("shared-memory profile is unavailable"));
        }
        let host_to_peer_fds = [
            integer_field(env, &object, "hostToPeerFd", 0.0, f64::from(i32::MAX))? as i32,
            integer_field(
                env,
                &object,
                "hostToPeerDataReadyFd",
                0.0,
                f64::from(i32::MAX),
            )? as i32,
            integer_field(
                env,
                &object,
                "hostToPeerCapacityReadyFd",
                0.0,
                f64::from(i32::MAX),
            )? as i32,
        ];
        let peer_to_host_fds = [
            integer_field(env, &object, "peerToHostFd", 0.0, f64::from(i32::MAX))? as i32,
            integer_field(
                env,
                &object,
                "peerToHostDataReadyFd",
                0.0,
                f64::from(i32::MAX),
            )? as i32,
            integer_field(
                env,
                &object,
                "peerToHostCapacityReadyFd",
                0.0,
                f64::from(i32::MAX),
            )? as i32,
        ];
        let host_to_peer_grant = PoolGrant::decode(
            strict_hex(&string_field(
                env,
                &object,
                "hostToPeerGrant",
                GRANT_HEX_LEN,
            )?)
            .ok_or_else(descriptor_error)?,
        )
        .map_err(|_| descriptor_error())?;
        let peer_to_host_grant = PoolGrant::decode(
            strict_hex(&string_field(
                env,
                &object,
                "peerToHostGrant",
                GRANT_HEX_LEN,
            )?)
            .ok_or_else(descriptor_error)?,
        )
        .map_err(|_| descriptor_error())?;
        // Both directions form one duplex pair over two distinct backing
        // objects; an aliased fd or grant collapses them onto one ring.
        let distinct = host_to_peer_fds
            .into_iter()
            .chain(peer_to_host_fds)
            .collect::<BTreeSet<_>>();
        if distinct.len() != 6
            || host_to_peer_grant.lane() != HOST_TO_PEER_LANE
            || peer_to_host_grant.lane() != PEER_TO_HOST_LANE
            || !grant_matches_profile(host_to_peer_grant)
            || !grant_matches_profile(peer_to_host_grant)
        {
            return Err(descriptor_error());
        }
        // Duplicating is the first descriptor operation: an unopened number fails here as a
        // resolution failure. The distinct-number check cannot detect `dup` aliases, so the
        // duplicates are compared as open files before any mapping or registry insertion.
        let host_to_peer = clone_descriptors(host_to_peer_fds)?;
        let peer_to_host = clone_descriptors(peer_to_host_fds)?;
        let files: Vec<BorrowedFd<'_>> = host_to_peer
            .iter()
            .chain(&peer_to_host)
            .map(AsFd::as_fd)
            .collect();
        setup::reject_aliased_files(&files).map_err(|failure| {
            if failure.kind() == std::io::ErrorKind::InvalidData {
                descriptor_error()
            } else {
                error("shared-memory attachment failed")
            }
        })?;
        // Exclusive active attachment: a grant already backing a live
        // channel anywhere in this process is a replayed or concurrently
        // duplicated descriptor. The claim is process-wide because worker
        // threads each hold their own `REGISTRY` yet map the same memory.
        let reservation = GrantReservation::claim(
            host_to_peer_grant.encode().to_vec(),
            peer_to_host_grant.encode().to_vec(),
        )?;
        let from_host = attach_ring(host_to_peer, host_to_peer_grant)?;
        let to_host = attach_ring(peer_to_host, peer_to_host_grant)?;
        REGISTRY.with(|registry| {
            let mut registry = registry
                .try_borrow_mut()
                .map_err(|_| error("native channel is busy"))?;
            ensure_cleanup(env, &mut registry)?;
            insert_channel(
                &mut registry,
                Channel {
                    producers: HashMap::new(),
                    active: HashMap::new(),
                    stranded: Vec::new(),
                    to_host: Box::new(to_host),
                    from_host: Box::new(from_host),
                    next_producer: 0,
                    next_lease: 0,
                    dispatched_lease: 0,
                    offered: 0,
                    data_armed: false,
                    closed: false,
                    hung_up: false,
                    setup: None,
                    _reservation: Some(reservation),
                },
            )
        })
    }
}

fn setup_error(failure: std::io::Error) -> Error {
    if setup::is_identity_mismatch(&failure) {
        error("shared-memory identity mismatch")
    } else if setup::is_host_full(&failure) {
        error("shared-memory setup failed: the daemon serves as many connections as it can")
    } else {
        error("shared-memory setup failed")
    }
}

pub struct BeginSetupTask {
    setup_socket: String,
    key: Vec<u8>,
    daemon_id: Vec<u8>,
    daemon_ver: String,
    timeout: Duration,
}

impl Task for BeginSetupTask {
    type Output = setup::PendingSetup;
    type JsValue = u32;

    fn compute(&mut self) -> Result<Self::Output> {
        setup::begin_connect(
            std::path::Path::new(&self.setup_socket),
            &self.key,
            &self.daemon_id,
            &self.daemon_ver,
            self.timeout,
        )
        .map_err(setup_error)
    }

    fn resolve(&mut self, env: Env, mut pending: Self::Output) -> Result<Self::JsValue> {
        if pending.host_to_peer_grant == pending.peer_to_host_grant {
            return Err(descriptor_error());
        }
        let reservation = GrantReservation::claim(
            pending.host_to_peer_grant.encode().to_vec(),
            pending.peer_to_host_grant.encode().to_vec(),
        )?;
        let [
            host_mapping,
            host_data,
            host_capacity,
            peer_mapping,
            peer_data,
            peer_capacity,
        ] = pending.take_descriptors().map_err(setup_error)?;
        let from_host = attach_ring(
            [host_mapping, host_data, host_capacity],
            pending.host_to_peer_grant,
        )?;
        let to_host = attach_ring(
            [peer_mapping, peer_data, peer_capacity],
            pending.peer_to_host_grant,
        )?;
        REGISTRY.with(|registry| {
            let mut registry = registry
                .try_borrow_mut()
                .map_err(|_| error("native channel is busy"))?;
            ensure_cleanup(&env, &mut registry)?;
            let registry = &mut *registry;
            let id = allocate_token(&mut registry.next_pending, &registry.pending)
                .ok_or_else(|| error("native setup identity exhausted"))?;
            registry.pending.insert(
                id,
                PendingChannel {
                    to_host: Box::new(to_host),
                    from_host: Box::new(from_host),
                    setup: Some(pending),
                    reservation,
                },
            );
            Ok(id)
        })
    }
}

pub struct FinishSetupTask {
    pending_id: u32,
    setup: Option<setup::PendingSetup>,
}

impl Task for FinishSetupTask {
    type Output = UnixStream;
    type JsValue = u32;

    fn compute(&mut self) -> Result<Self::Output> {
        self.setup
            .take()
            .ok_or_else(|| error("shared-memory setup failed"))?
            .activate()
            .map_err(setup_error)
    }

    fn resolve(&mut self, _env: Env, stream: Self::Output) -> Result<Self::JsValue> {
        REGISTRY.with(|registry| {
            let mut registry = registry
                .try_borrow_mut()
                .map_err(|_| error("native channel is busy"))?;
            let pending = registry
                .pending
                .remove(&self.pending_id)
                .ok_or_else(|| error("shared-memory setup was cancelled"))?;
            insert_channel(
                &mut registry,
                Channel {
                    producers: HashMap::new(),
                    active: HashMap::new(),
                    stranded: Vec::new(),
                    to_host: pending.to_host,
                    from_host: pending.from_host,
                    next_producer: 0,
                    next_lease: 0,
                    dispatched_lease: 0,
                    offered: 0,
                    data_armed: false,
                    closed: false,
                    hung_up: false,
                    setup: Some(stream),
                    _reservation: Some(pending.reservation),
                },
            )
        })
    }

    fn reject(&mut self, _env: Env, failure: Error) -> Result<Self::JsValue> {
        REGISTRY.with(|registry| {
            if let Ok(mut registry) = registry.try_borrow_mut() {
                registry.pending.remove(&self.pending_id);
            }
        });
        Err(failure)
    }
}

#[napi]
pub fn connect_setup(options: NativeSetupOptions) -> AsyncTask<BeginSetupTask> {
    AsyncTask::new(BeginSetupTask {
        setup_socket: options.setup_socket,
        key: options.key.to_vec(),
        daemon_id: options.daemon_id.to_vec(),
        daemon_ver: options.daemon_ver,
        timeout: Duration::from_millis(u64::from(options.timeout_ms)),
    })
}

#[napi]
pub fn finish_setup(pending_id: u32) -> Result<AsyncTask<FinishSetupTask>> {
    let setup = REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        registry
            .pending
            .get_mut(&pending_id)
            .and_then(|pending| pending.setup.take())
            .ok_or_else(|| error("shared-memory setup was cancelled"))
    })?;
    Ok(AsyncTask::new(FinishSetupTask {
        pending_id,
        setup: Some(setup),
    }))
}

#[napi]
pub fn create_test_pair(env: &Env) -> Result<NativeTestPair> {
    {
        let profile = host_payload_pool_profile().map_err(|_| error("test profile unavailable"))?;
        let first_to_second = Ring::create(&profile, HOST_TO_PEER_LANE)
            .map_err(|_| error("shared-memory test pair creation failed"))?;
        let second_from_first = first_to_second
            .attachment()
            .and_then(|attachment| attachment.attach())
            .map_err(|_| error("shared-memory test pair creation failed"))?;
        let second_to_first = Ring::create(&profile, PEER_TO_HOST_LANE)
            .map_err(|_| error("shared-memory test pair creation failed"))?;
        let first_from_second = second_to_first
            .attachment()
            .and_then(|attachment| attachment.attach())
            .map_err(|_| error("shared-memory test pair creation failed"))?;
        REGISTRY.with(|registry| {
            let mut registry = registry
                .try_borrow_mut()
                .map_err(|_| error("native channel is busy"))?;
            ensure_cleanup(env, &mut registry)?;
            let first = insert_channel(
                &mut registry,
                Channel {
                    producers: HashMap::new(),
                    active: HashMap::new(),
                    stranded: Vec::new(),
                    to_host: Box::new(first_to_second),
                    from_host: Box::new(first_from_second),
                    next_producer: 0,
                    next_lease: 0,
                    dispatched_lease: 0,
                    offered: 0,
                    data_armed: false,
                    closed: false,
                    hung_up: false,
                    setup: None,
                    // Test pairs attach freshly created local rings, never a
                    // host descriptor, so no process-wide grant is claimed.
                    _reservation: None,
                },
            )?;
            let second = insert_channel(
                &mut registry,
                Channel {
                    producers: HashMap::new(),
                    active: HashMap::new(),
                    stranded: Vec::new(),
                    to_host: Box::new(second_to_first),
                    from_host: Box::new(second_from_first),
                    next_producer: 0,
                    next_lease: 0,
                    dispatched_lease: 0,
                    offered: 0,
                    data_armed: false,
                    closed: false,
                    hung_up: false,
                    setup: None,
                    _reservation: None,
                },
            )?;
            let geometry = profile.geometry();
            let smallest = geometry.classes()[0];
            Ok(NativeTestPair {
                first,
                second,
                descriptor_depth: geometry.ordinary_descriptors(),
                smallest_body_capacity: u32::try_from(smallest.body_capacity())
                    .map_err(|_| error("test profile unavailable"))?,
                smallest_class_count: smallest.count,
            })
        })
    }
}

/// Wire frame types that publish from the control reserve when they carry no body
/// (`Cancel`, `Ping`, `Pong`, `Goodbye`), and the two terminal types (`StreamEnd`, `Error`).
const CONTROL_FRAME_TYPES: [u8; 4] = [6, 7, 8, 11];
const TERMINAL_FRAME_TYPES: [u8; 2] = [4, 5];

/// The inventory a frame publishes from, by the same rule the host applies: a pure-header
/// control takes the control reserve, a terminal that fits the terminal class takes the
/// terminal reserve, and everything else, including a channel-0 `Request`, is ordinary.
fn inventory_for(ring: &Ring, header: &[u8; WIRE_HEADER_BYTES], body_len: usize) -> Inventory {
    let ty = header[4];
    if body_len == 0 && CONTROL_FRAME_TYPES.contains(&ty) {
        return Inventory::Control;
    }
    let terminal_capacity = ring.geometry().class(BlockClass::Terminal).body_capacity();
    if TERMINAL_FRAME_TYPES.contains(&ty) && body_len as u64 <= terminal_capacity {
        return Inventory::Terminal;
    }
    Inventory::Ordinary
}

#[napi]
pub fn produce(
    env: &Env,
    channel_id: u32,
    header: Buffer,
    capacity: u32,
    fill: Function<Vec<Unknown<'_>>, u32>,
    before_publish: Function<(), ()>,
) -> Result<()> {
    let header: [u8; WIRE_HEADER_BYTES] = header
        .as_ref()
        .try_into()
        .map_err(|_| error("wire header has invalid length"))?;
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        if channel.closed {
            return Err(error("native channel is closed"));
        }
        // Nonblocking: an exhausted inventory is reported as a full ring and the caller parks
        // on capacity readiness (`arm_capacity`) instead of this thread waiting.
        let inventory = inventory_for(&channel.to_host, &header, capacity as usize);
        let mut reservation = channel
            .to_host
            .try_reserve_in(inventory, capacity as usize, header)
            .map_err(reservation_error)?;
        let mut views = Vec::with_capacity(reservation.segment_count());
        let mut refs = Vec::with_capacity(reservation.segment_count());
        let built = (|| -> Result<()> {
            for index in 0..reservation.segment_count() {
                let span = reservation
                    .segment(index)
                    .map_err(|_| error("shared-memory reservation failed"))?
                    .ok_or_else(|| error("shared-memory reservation failed"))?;
                let (view, reference) =
                    napi_buffers::create_external_view(env, span.as_mut_ptr(), span.len())?;
                views.push(view);
                refs.push(reference);
            }
            Ok(())
        })();
        if let Err(build_error) = built {
            cleanup_created_refs(env, &channel.to_host, &mut channel.stranded, refs)?;
            return Err(build_error);
        }
        let written = fill.call(views);
        // The callback error carries the actionable diagnosis; a cleanup
        // failure is appended rather than replacing it.
        if let Err(cleanup_error) =
            cleanup_created_refs(env, &channel.to_host, &mut channel.stranded, refs)
        {
            return Err(match written {
                Err(callback_error) => Error::new(
                    Status::GenericFailure,
                    format!("{callback_error}; producer cleanup also failed: {cleanup_error}"),
                ),
                Ok(_) => cleanup_error,
            });
        }
        let written = written? as usize;
        reservation
            .advance(written)
            .map_err(|_| error("producer overflow"))?;
        // Header semantics are checked with the predicate `commit` applies before the
        // publication hook runs, so application bookkeeping never records a frame that
        // `commit` then rejects.
        let written_len = u64::try_from(written).map_err(|_| error("producer overflow"))?;
        check_wire_header(&header, written_len)
            .map_err(|_| error("wire header does not describe the committed body"))?;
        before_publish.call(())?;
        reservation
            .commit(written)
            .map_err(|_| error("producer underfill or invalid commit"))?;
        Ok(())
    })
}

/// Publishes `body`, a `Uint8Array` over an unshared `ArrayBuffer`, as one frame. Returns
/// `false` before reserving a frame when `UnsharedBytes::of` returns `None`.
#[napi]
pub fn produce_bytes(
    env: &Env,
    channel_id: u32,
    header: Buffer,
    body: Unknown<'_>,
    before_publish: Function<(), ()>,
) -> Result<bool> {
    let header: [u8; WIRE_HEADER_BYTES] = header
        .as_ref()
        .try_into()
        .map_err(|_| error("wire header has invalid length"))?;
    let Some(body) = napi_buffers::UnsharedBytes::of(env, body)? else {
        return Ok(false);
    };
    let body_len = body.len();
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        if channel.closed {
            return Err(error("native channel is closed"));
        }
        let inventory = inventory_for(&channel.to_host, &header, body_len);
        let mut reservation = channel
            .to_host
            .try_reserve_in(inventory, body_len, header)
            .map_err(reservation_error)?;
        // SAFETY: no JavaScript runs between `UnsharedBytes::of` and the end of this copy.
        reservation
            .write(unsafe { body.as_slice() })
            .map_err(|_| error("producer overflow"))?;
        let written_len = u64::try_from(body_len).map_err(|_| error("producer overflow"))?;
        check_wire_header(&header, written_len)
            .map_err(|_| error("wire header does not describe the committed body"))?;
        before_publish.call(())?;
        reservation
            .commit(body_len)
            .map_err(|_| error("producer underfill or invalid commit"))?;
        Ok(true)
    })
}

#[napi]
pub fn reserve(
    env: &Env,
    channel_id: u32,
    capacity: u32,
    deliver: Function<FnArgs<(u32, Vec<Unknown<'_>>)>, ()>,
) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        if channel.closed {
            return Err(error("native channel is closed"));
        }
        let ring_ptr: *const Ring = channel.to_host.as_ref();
        // SAFETY: `to_host` is boxed, so moving `Channel` does not move the
        // ring. `producers` is declared before `to_host`, so every stored
        // reservation drops before the ring on every Channel destruction path.
        let ring: &'static Ring = unsafe { &*ring_ptr };
        // A direct serializer's header is supplied at commit, so its frame is ordinary data;
        // the attempt does not block, and only a reserved block ever reaches the serializer.
        let reservation = ring
            .try_reserve(capacity as usize, [0; WIRE_HEADER_BYTES])
            .map_err(reservation_error)?;
        let mut views = Vec::with_capacity(reservation.segment_count());
        let mut refs = Vec::with_capacity(reservation.segment_count());
        let built = (|| -> Result<()> {
            for index in 0..reservation.segment_count() {
                let span = reservation
                    .segment(index)
                    .map_err(|_| error("shared-memory reservation failed"))?
                    .ok_or_else(|| error("shared-memory reservation failed"))?;
                let (view, reference) =
                    napi_buffers::create_external_view(env, span.as_mut_ptr(), span.len())?;
                views.push(view);
                refs.push(reference);
            }
            Ok(())
        })();
        if let Err(build_error) = built {
            cleanup_created_refs(env, &channel.to_host, &mut channel.stranded, refs)?;
            return Err(build_error);
        }
        let token = allocate_token(&mut channel.next_producer, &channel.producers)
            .ok_or_else(|| error("producer reservation identity exhausted"))?;
        channel.producers.insert(
            token,
            ActiveProducer {
                reservation,
                buffers: refs,
            },
        );
        if let Err(callback_error) = deliver.call(FnArgs::from((token, views))) {
            // The callback error carries the actionable diagnosis; a cleanup
            // failure is appended rather than replacing it.
            match detach_producer(env, channel, token) {
                Ok(reservation) => reservation.abort(),
                Err(cleanup_error) => {
                    return Err(Error::new(
                        Status::GenericFailure,
                        format!("{callback_error}; producer cleanup also failed: {cleanup_error}"),
                    ));
                }
            }
            return Err(callback_error);
        }
        Ok(())
    })
}

#[napi]
pub fn commit_reservation(
    env: &Env,
    channel_id: u32,
    token: u32,
    header: Buffer,
    written: u32,
    before_publish: Function<(), ()>,
) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        // The header is validated before detaching the producer token, so an invalid
        // length leaves the token's reservation retryable.
        let header: [u8; WIRE_HEADER_BYTES] = header
            .as_ref()
            .try_into()
            .map_err(|_| error("wire header has invalid length"))?;
        // The count is validated for the same reason: `advance` aborts the reservation on
        // overflow, which would make a rejected commit unretryable once the token is gone.
        let over_capacity = channel
            .producers
            .get(&token)
            .is_some_and(|active| written as usize > active.reservation.remaining());
        if over_capacity {
            return Err(error("producer overflow"));
        }
        // Header semantics (version, declared length) are checked with the same predicate
        // `commit` applies, while the token is still registered.
        check_wire_header(&header, u64::from(written))
            .map_err(|_| error("wire header does not describe the committed body"))?;
        let mut reservation = detach_producer(env, channel, token)?;
        // Past this point the token is consumed, so every failure carries the prefix the
        // JavaScript wrapper uses to release its handle instead of offering a retry that
        // would fail as already released.
        reservation
            .set_wire_header(header)
            .and_then(|()| reservation.advance(written as usize))
            .map_err(|_| consumed_error("producer overflow"))?;
        before_publish
            .call(())
            .map_err(|callback_error| consumed_error(&callback_error.to_string()))?;
        reservation
            .commit(written as usize)
            .map_err(|_| consumed_error("producer underfill or invalid commit"))?;
        Ok(())
    })
}

/// Prefix on errors raised after a handle's native token was detached; the JavaScript wrapper treats such an error as consuming the handle.
const HANDLE_CONSUMED_PREFIX: &str = "native handle consumed: ";

fn consumed_error(message: &str) -> Error {
    Error::new(
        Status::GenericFailure,
        format!("{HANDLE_CONSUMED_PREFIX}{message}"),
    )
}

#[napi]
pub fn abort_reservation(env: &Env, channel_id: u32, token: u32) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        // Abort is idempotent: an absent producer requires no cleanup.
        if !channel.producers.contains_key(&token) {
            return Ok(());
        }
        detach_producer(env, channel, token)?.abort();
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The observation costs a mutex and a socket peek, so it runs only for the one failure
    /// class it can classify.
    #[test]
    fn peer_hang_up_consults_the_observation_only_for_a_quarantined_ring() {
        let observed = std::cell::Cell::new(0);
        let observe = |answer: bool| {
            let observed = &observed;
            move || {
                observed.set(observed.get() + 1);
                answer
            }
        };
        assert!(peer_hung_up(&RingError::DoorbellFailed, observe(false)));
        assert!(!peer_hung_up(&RingError::InvalidSharedState, observe(true)));
        assert_eq!(observed.get(), 0);
        assert!(peer_hung_up(&RingError::Quarantined, observe(true)));
        assert!(!peer_hung_up(&RingError::Quarantined, observe(false)));
        assert_eq!(observed.get(), 2);
    }

    #[test]
    fn token_allocation_wraps_and_skips_outstanding_tokens() {
        let mut in_use: HashMap<u32, ()> = HashMap::new();
        in_use.insert(u32::MAX, ());
        in_use.insert(1, ());
        let mut next = u32::MAX - 1;
        // MAX is outstanding, 0 is never issued, 1 is outstanding: 2 is the first free token.
        assert_eq!(allocate_token(&mut next, &in_use), Some(2));
        assert_eq!(next, 2);
        assert_eq!(allocate_token(&mut next, &in_use), Some(3));

        let mut fresh = 0;
        assert_eq!(
            allocate_token(&mut fresh, &HashMap::<u32, ()>::new()),
            Some(1)
        );
    }

    #[test]
    fn profile_geometry_admits_the_pool_profile_and_rejects_another_geometry() {
        let profile = host_payload_pool_profile().expect("profile");
        let ring = Ring::create(&profile, 1).expect("ring");
        let grant = ring.attachment().expect("attachment").grant();
        assert!(grant_matches_profile(grant));
        let hex: String = grant.encode().iter().fold(String::new(), |mut text, byte| {
            use std::fmt::Write;
            write!(text, "{byte:02x}").unwrap();
            text
        });
        assert!(grant_decodes(hex.clone()));
        assert!(!grant_decodes(hex[..hex.len() - 2].to_owned()));

        let other = shm_transport::profile::pool_profile(
            shm_transport::descriptor::HardwareProfileId::new("other-geometry-v1")
                .expect("profile id"),
            shm_transport::pool::PoolGeometry::new(
                4,
                1,
                [
                    shm_transport::pool::ClassSpec::new(4096, 2),
                    shm_transport::pool::ClassSpec::new(8192, 1),
                    shm_transport::pool::ClassSpec::new(16384, 1),
                    shm_transport::pool::ClassSpec::new(32768, 1),
                    shm_transport::pool::ClassSpec::new(64 * 1024 * 1024 + 4096, 1),
                ],
                shm_transport::pool::ClassSpec::new(4096, 1),
                shm_transport::pool::ClassSpec::new(32768, 1),
            )
            .expect("geometry"),
        )
        .expect("other profile");
        assert_ne!(other.descriptor_depth(), profile.descriptor_depth());
        let other_ring = Ring::create(&other, 1).expect("ring");
        let other_grant = other_ring.attachment().expect("attachment").grant();
        assert!(!grant_matches_profile(other_grant));
    }

    /// A channel that receives from `from_host` and has done nothing yet.
    fn receiving(from_host: Ring) -> Channel {
        let profile = host_payload_pool_profile().expect("profile");
        Channel {
            producers: HashMap::new(),
            active: HashMap::new(),
            stranded: Vec::new(),
            to_host: Box::new(Ring::create(&profile, 2).expect("ring")),
            from_host: Box::new(from_host),
            next_producer: 0,
            next_lease: 0,
            dispatched_lease: 0,
            offered: 0,
            data_armed: false,
            closed: false,
            hung_up: false,
            setup: None,
            _reservation: None,
        }
    }

    fn publish(producer: &Ring) {
        let header = shm_transport::backend::ring::body_header(0).expect("header");
        let soon = std::time::Instant::now() + Duration::from_secs(10);
        let reservation = producer.reserve_until(0, header, soon).expect("room");
        reservation.commit(0).expect("commit");
    }

    fn rings(doorbell: &impl AsFd, within_seconds: i64) -> bool {
        let limit = rustix::event::Timespec {
            tv_sec: within_seconds,
            tv_nsec: 0,
        };
        loop {
            let mut ready = [rustix::event::PollFd::new(
                doorbell,
                rustix::event::PollFlags::IN,
            )];
            match rustix::event::poll(&mut ready, Some(&limit)) {
                Ok(count) => return count == 1,
                Err(rustix::io::Errno::INTR) => {}
                Err(error) => panic!("poll: {error}"),
            }
        }
    }

    /// A signal can clear the marker of an arm that was made behind its bump. It rings when it
    /// does, and that wake brings no frame, so its dispatch has to arm again: the next frame
    /// would ring nobody. The ring itself clears the marker here, as that signal does.
    #[test]
    fn a_dispatch_without_a_frame_arms_the_wait_anew() {
        let producer = Ring::create(&host_payload_pool_profile().unwrap(), 1).unwrap();
        let mut channel = receiving(producer.attachment().unwrap().attach().unwrap());
        let doorbell = channel.from_host.duplicate_data_ready().unwrap();
        channel.data_armed = channel.from_host.arm_data_wait().unwrap();
        assert!(channel.data_armed);
        channel.from_host.complete_data_wait().unwrap();

        assert_eq!(channel.settle_data(), Ok(false));
        publish(&producer);
        assert!(
            rings(&doorbell, 0),
            "the frame behind that dispatch rang nobody"
        );
    }

    /// A frame comes at every point of the end of a dispatch. Each is offered: by the answer of
    /// `settle_data`, or by the doorbell.
    #[test]
    fn a_frame_that_meets_the_end_of_a_dispatch_is_offered() {
        const FRAMES: u32 = 50_000;
        let consumer = Ring::create(&host_payload_pool_profile().unwrap(), 1).unwrap();
        let producing = consumer.attachment().unwrap();
        let taken = std::sync::atomic::AtomicU32::new(0);
        std::thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let producer = producing.attach().unwrap();
                for frame in 0..FRAMES {
                    while taken.load(std::sync::atomic::Ordering::Acquire) < frame {
                        std::hint::spin_loop();
                    }
                    (0..frame % 128).for_each(|_| std::hint::spin_loop());
                    publish(&producer);
                }
                // The ring hangs up with its producer, so it stays until the last frame is taken.
                while taken.load(std::sync::atomic::Ordering::Acquire) < FRAMES {
                    std::hint::spin_loop();
                }
            });
            let mut channel = receiving(consumer);
            let doorbell = channel.from_host.duplicate_data_ready().unwrap();
            let mut frames = 0;
            while frames < FRAMES {
                // A handler that takes what it finds and does not look again.
                if let Some(lease) = channel.from_host.try_receive().unwrap() {
                    lease.release().unwrap();
                    channel.next_lease += 1;
                    channel.data_armed = false;
                    frames += 1;
                    taken.store(frames, std::sync::atomic::Ordering::Release);
                }
                if frames < FRAMES && !channel.settle_data().unwrap() && !rings(&doorbell, 60) {
                    // Let the peer end before the failure is told.
                    taken.store(FRAMES, std::sync::atomic::Ordering::Release);
                    panic!("frame {frames} was neither offered nor rung");
                }
            }
            peer.join().unwrap();
        });
    }

    #[test]
    fn owned_lease_survives_the_channel_that_received_it() {
        let profile = host_payload_pool_profile().expect("profile");
        let producer = Ring::create(&profile, 1).expect("producer ring");
        let consumer = producer
            .attachment()
            .and_then(|attachment| attachment.attach())
            .expect("consumer ring");
        let mut reservation = producer
            .reserve_until(
                5,
                shm_transport::backend::ring::body_header(5).expect("header"),
                std::time::Instant::now() + Duration::from_secs(1),
            )
            .expect("reservation");
        reservation.write(b"owned").expect("write");
        reservation.commit(5).expect("commit");
        let lease = consumer.try_receive().expect("receive").expect("frame");
        let mut active = HashMap::new();
        active.insert(
            1,
            ActiveLease {
                lease,
                buffers: Vec::new(),
            },
        );
        let mut channel = Channel {
            producers: HashMap::new(),
            active,
            stranded: Vec::new(),
            to_host: Box::new(Ring::create(&profile, 2).expect("ring")),
            from_host: Box::new(consumer),
            next_producer: 0,
            next_lease: 1,
            dispatched_lease: 0,
            offered: 0,
            data_armed: false,
            closed: false,
            hung_up: false,
            setup: None,
            _reservation: None,
        };
        let mut active = std::mem::take(&mut channel.active);
        drop(channel);
        let held = active.remove(&1).expect("lease").lease;
        assert_eq!(
            std::sync::Arc::strong_count(held.retained()),
            1,
            "the consumer ring is gone; only the lease holds the backing"
        );
        assert_eq!(held.to_vec().expect("copy"), b"owned");
        held.release().expect("release");
        drop(producer);
    }

    #[test]
    fn channel_drops_borrowing_reservations_before_the_ring() {
        let profile = host_payload_pool_profile().expect("profile");
        let to_host = Box::new(Ring::create(&profile, 1).expect("producer ring"));
        let from_host = Ring::create(&profile, 2).expect("consumer ring");
        let ring_ptr: *const Ring = to_host.as_ref();
        // SAFETY: this mirrors `reserve`: `Channel` declares `producers` before
        // `to_host`, so the stored reservation is destroyed first.
        let ring: &'static Ring = unsafe { &*ring_ptr };
        let reservation = ring
            .reserve_until(
                0,
                [0; WIRE_HEADER_BYTES],
                std::time::Instant::now() + Duration::from_secs(1),
            )
            .expect("reservation");
        let mut producers = HashMap::new();
        producers.insert(
            1,
            ActiveProducer {
                reservation,
                buffers: Vec::new(),
            },
        );
        drop(Channel {
            producers,
            active: HashMap::new(),
            stranded: Vec::new(),
            to_host,
            from_host: Box::new(from_host),
            next_producer: 1,
            next_lease: 0,
            dispatched_lease: 0,
            offered: 0,
            data_armed: false,
            closed: false,
            hung_up: false,
            setup: None,
            _reservation: None,
        });
    }
}

#[napi]
pub fn watch(env: &Env, channel_id: u32, callback: Function<(), ()>) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        if registry
            .channels
            .get(&channel_id)
            .is_none_or(|channel| channel.closed)
        {
            return Err(error("native channel is closed"));
        }
        if registry.reactor.is_none() {
            registry.reactor = Some(scheduling::Reactor::new(env, callback)?);
        }
        let Registry {
            channels, reactor, ..
        } = &mut *registry;
        let channel = channels
            .get(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        reactor.as_mut().expect("reactor initialized").register(
            channel_id,
            &channel.from_host,
            channel.setup.as_ref(),
        )
    })
}

#[napi]
pub fn readiness_handled() -> bool {
    REGISTRY.with(|registry| {
        let Ok(mut registry) = registry.try_borrow_mut() else {
            return false;
        };
        let Registry {
            channels, reactor, ..
        } = &mut *registry;
        let Some(reactor) = reactor.as_mut() else {
            return false;
        };
        // Dispatch completion settles the capacity wakes sealed into `dispatched_capacity` at
        // dispatch start.
        for channel_id in reactor.take_capacity_ready() {
            let Some(channel) = channels.get_mut(&channel_id) else {
                continue;
            };
            if channel.to_host.complete_capacity_wait().is_err() {
                reactor.unregister(channel_id);
            }
        }
        for channel_id in reactor.take_ready() {
            if !reactor.is_registered(channel_id) {
                continue;
            }
            let Some(channel) = channels.get_mut(&channel_id) else {
                reactor.unregister(channel_id);
                continue;
            };
            match channel.settle_data() {
                Ok(true) => reactor.mark_ready(channel_id),
                Ok(false) => {}
                Err(_) => reactor.unregister(channel_id),
            }
        }
        // Readiness the watcher recorded during this dispatch, and channels re-queued above,
        // claim the next dispatch here.
        reactor.handled()
    })
}

/// Parks the channel's producer on the host's capacity doorbell for the frame described by
/// `header` and `capacity`. `true` means the wait is armed and the readiness callback will run
/// when the host consumes a descriptor or returns a block; `false` means that frame's
/// reservation may now succeed, so the caller retries at once. The channel must be watched
/// (`watch`) so the reactor can deliver the wake.
#[napi]
pub fn arm_capacity(channel_id: u32, header: Buffer, capacity: u32) -> Result<bool> {
    let header: [u8; WIRE_HEADER_BYTES] = header
        .as_ref()
        .try_into()
        .map_err(|_| error("wire header has invalid length"))?;
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let Registry {
            channels, reactor, ..
        } = &mut *registry;
        let channel = channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        if channel.closed {
            return Err(error("native channel is closed"));
        }
        let reactor = reactor
            .as_mut()
            .ok_or_else(|| error("native channel is not watched"))?;
        reactor.watch_capacity(channel_id, &channel.to_host)?;
        // A previous park's marker and any undrained token are cleared first so the new arm
        // observes the current generation; the recorded wake, if any, is consumed with them.
        channel
            .to_host
            .complete_capacity_wait()
            .map_err(|_| error("shared-memory capacity wait failed"))?;
        reactor.clear_capacity_ready(channel_id);
        let inventory = inventory_for(&channel.to_host, &header, capacity as usize);
        channel
            .to_host
            .arm_capacity_wait(inventory, capacity as usize)
            .map_err(|_| error("shared-memory capacity wait failed"))
    })
}

/// Whether the frame described by `header` and `capacity` finds a block and a descriptor now.
#[napi]
pub fn has_capacity(channel_id: u32, header: Buffer, capacity: u32) -> Result<bool> {
    let header: [u8; WIRE_HEADER_BYTES] = header
        .as_ref()
        .try_into()
        .map_err(|_| error("wire header has invalid length"))?;
    REGISTRY.with(|registry| {
        let registry = registry
            .try_borrow()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get(&channel_id)
            .filter(|channel| !channel.closed)
            .ok_or_else(|| error("native channel is closed"))?;
        let inventory = inventory_for(&channel.to_host, &header, capacity as usize);
        channel
            .to_host
            .has_capacity(inventory, capacity as usize)
            .map_err(|_| error("shared-memory capacity check failed"))
    })
}

/// Whether a receive-side ring failure means the peer hung up rather than misbehaved: the
/// doorbell reported the peer's end closed, or the ring was already quarantined after the
/// reactor or the setup socket observed the peer leave.
fn peer_hung_up(cause: &RingError, peer_observed_closed: impl FnOnce() -> bool) -> bool {
    match cause {
        RingError::DoorbellFailed => true,
        RingError::Quarantined => peer_observed_closed(),
        _ => false,
    }
}

fn peer_observed_closed(
    reactor: Option<&scheduling::Reactor>,
    channel_id: u32,
    channel: &Channel,
) -> bool {
    channel.hung_up
        || reactor.is_some_and(|reactor| reactor.peer_closed(channel_id))
        || channel.setup.as_ref().is_some_and(setup::peer_closed)
}

#[napi]
pub fn poll(
    env: &Env,
    channel_id: u32,
    deliver: Function<FnArgs<(u32, Buffer, Vec<Unknown<'_>>)>, ()>,
) -> Result<bool> {
    let Some((token, header, views)) = REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let registry = &mut *registry;
        let reactor = registry.reactor.as_ref();
        if let Some(reactor) = reactor {
            reactor.ensure_healthy()?;
        }
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        if channel.closed {
            return Err(error("native channel is closed"));
        }
        let lease = match channel.from_host.try_receive() {
            Ok(lease) => lease,
            // A drained ring whose peer hung up is empty for good: `poll` reports it empty and
            // `peerClosed` reports the hang-up, so the caller retires with end-of-stream instead
            // of a protocol violation.
            Err(cause)
                if peer_hung_up(&cause, || {
                    peer_observed_closed(reactor, channel_id, channel)
                }) =>
            {
                channel.hung_up = true;
                None
            }
            Err(_) => return Err(error("shared-memory receive failed")),
        };
        let Some(lease) = lease else {
            return Ok::<Option<(u32, Buffer, Vec<Unknown<'_>>)>, Error>(None);
        };
        channel.data_armed = false;
        let token = allocate_token(&mut channel.next_lease, &channel.active)
            .ok_or_else(|| error("receive lease identity exhausted"))?;
        let header = Buffer::from(lease.wire_header().to_vec());
        let mut views = Vec::with_capacity(1);
        let mut refs = Vec::with_capacity(1);
        let built = (|| -> Result<()> {
            // One contiguous body per block: exactly one exact-bounds view.
            let span = lease
                .body()
                .map_err(|_| error("shared-memory receive failed"))?;
            let (view, reference) =
                napi_buffers::create_external_view(env, span.as_mut_ptr(), span.len())?;
            views.push(view);
            refs.push(reference);
            Ok(())
        })();
        if let Err(build_error) = built {
            cleanup_created_refs(env, &channel.from_host, &mut channel.stranded, refs)?;
            return Err(build_error);
        }
        channel.active.insert(
            token,
            ActiveLease {
                lease,
                buffers: refs,
            },
        );
        Ok(Some((token, header, views)))
    })?
    else {
        REGISTRY.with(|registry| {
            let mut registry = registry
                .try_borrow_mut()
                .map_err(|_| error("native channel is busy"))?;
            let registry = &mut *registry;
            let reactor = registry.reactor.as_ref();
            let channel = registry
                .channels
                .get_mut(&channel_id)
                .ok_or_else(|| error("native channel is closed"))?;
            let should_block = match channel.from_host.arm_data_wait() {
                Ok(should_block) => Some(should_block),
                // Arming reads the doorbell; a peer that closed its end leaves nothing to wait
                // for and nothing to kick. The ring is quarantined by the failed arm, so
                // `peerClosed` reports it.
                Err(cause)
                    if peer_hung_up(&cause, || {
                        peer_observed_closed(reactor, channel_id, channel)
                    }) =>
                {
                    channel.hung_up = true;
                    None
                }
                Err(_) => return Err(error("shared-memory receive failed")),
            };
            channel.data_armed = should_block == Some(true);
            if should_block == Some(false)
                && let Some(reactor) = reactor
            {
                reactor.kick(channel_id);
            }
            Ok::<(), Error>(())
        })?;
        return Ok(false);
    };

    if let Err(callback_error) = deliver.call(FnArgs::from((token, header, views))) {
        let cleanup = REGISTRY.with(|registry| {
            let mut registry = registry
                .try_borrow_mut()
                .map_err(|_| error("native channel is busy"))?;
            let channel = registry
                .channels
                .get_mut(&channel_id)
                .ok_or_else(|| error("native channel is closed"))?;
            if channel.active.contains_key(&token) {
                detach_active(env, channel, token, true)?;
            }
            Ok::<(), Error>(())
        });
        // The callback error carries the actionable diagnosis; a cleanup
        // failure is appended rather than replacing it.
        if let Err(cleanup_error) = cleanup {
            return Err(Error::new(
                Status::GenericFailure,
                format!("{callback_error}; receive cleanup also failed: {cleanup_error}"),
            ));
        }
        return Err(callback_error);
    }
    Ok(true)
}

#[napi]
pub fn release(env: &Env, channel_id: u32, token: u32) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        detach_active(env, channel, token, true)
    })
}

/// A full ring is ordinary backpressure, so it carries a distinct message the caller can classify as retryable instead of terminal.
fn reservation_error(failure: ProducerError) -> Error {
    match failure {
        ProducerError::Exhausted | ProducerError::Deadline => error("shared-memory ring is full"),
        _ => error("shared-memory reservation failed"),
    }
}

#[napi]
pub fn peer_closed(channel_id: u32) -> Result<bool> {
    REGISTRY.with(|registry| {
        let registry = registry
            .try_borrow()
            .map_err(|_| error("native channel is busy"))?;
        let channel = registry
            .channels
            .get(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        // A quarantined consumer ring is also a dead peer: the doorbell drain saw the
        // peer's end close, or the peer rewrote a slot under a live lease.
        Ok(channel.hung_up
            || channel.from_host.is_quarantined()
            || registry
                .reactor
                .as_ref()
                .is_some_and(|reactor| reactor.peer_closed(channel_id))
            || channel.setup.as_ref().is_some_and(setup::peer_closed))
    })
}

#[napi]
pub fn close(env: &Env, channel_id: u32) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        if let Some(reactor) = registry.reactor.as_mut() {
            reactor.unregister(channel_id);
        }
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        let result = close_channel(env, channel);
        finish_close(&mut registry, channel_id, result)
    })
}

fn finish_close(registry: &mut Registry, channel_id: u32, result: Result<()>) -> Result<()> {
    let retained = registry
        .channels
        .get(&channel_id)
        .is_some_and(Channel::holds_aliases);
    if retained {
        return result;
    }
    // An alias-free channel is removed either way, but a cleanup failure (a reference whose
    // deletion failed after detachment) is still reported: nothing remains to retry through,
    // and a silent `Ok` would hide the leaked reference.
    registry.channels.remove(&channel_id);
    // The entry is gone, so the wrapper must not retry; the consumed prefix tells it to close.
    result.map_err(|error| consumed_error(&error.reason))
}

#[napi]
pub fn force_close(env: &Env, channel_id: u32) -> Result<()> {
    REGISTRY.with(|registry| {
        let mut registry = registry
            .try_borrow_mut()
            .map_err(|_| error("native channel is busy"))?;
        if let Some(reactor) = registry.reactor.as_mut() {
            reactor.unregister(channel_id);
        }
        let channel = registry
            .channels
            .get_mut(&channel_id)
            .ok_or_else(|| error("native channel is closed"))?;
        let result = quarantine_channel(env, channel);
        finish_close(&mut registry, channel_id, result)
    })
}
