//! Mandatory shared-memory payload-pool transport.
//!
//! One dedicated OS thread creates and owns both `!Send` pool endpoints. Host
//! tasks exchange frame tickets and completion notifications with that thread.
//! The backing charge is shared with every owned lease the endpoint hands out,
//! so it settles when the last lease returns, while the worker charge settles
//! when the thread exits.

use std::collections::VecDeque;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant as StdInstant};
use std::{fmt, io};

use crate::setup_socket::RING_DESCRIPTOR_COUNT;
use crate::wire::{EnvelopeHeader, FrameType, decode_header};
use shm_transport::backend::retained::Retained;
use shm_transport::backend::ring::{DuplexRing, ProducerError, ProducerReservation, Ring};
use shm_transport::backend::ring::{HOST_TO_PEER_LANE, PEER_TO_HOST_LANE, PoolGrant};
use shm_transport::pool::Inventory;
use shm_transport::profile::{
    AdmissionController, BackingAdmission, HostLimits as ShmHostLimits, ResourceCharges,
    TargetProfile,
};
use tokio::io::unix::AsyncFd;
use tokio::sync::mpsc;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::frame_channel::{
    DirectFrame, InboundEvent, InboundFrame, OutboundFrame, ReadClose, RejectedFrame, SenderQueue,
    frame_sender, validate_inbound_header,
};
use crate::wire::{ByteBudget, MAX_CONTROL_BODY_LEN};

/// Current pool profile accepted by every process in one release.
pub const RING_PROFILE: &str = shm_transport::profile::HOST_PAYLOAD_POOL_PROFILE;

/// Test-only observer invoked after each successful frame publication with the type, channel,
/// epoch, and correlation. It receives no descriptors, payloads, or provider data.
#[doc(hidden)]
pub type PublishHook = Arc<dyn Fn(FrameType, u16, u32, u64) + Send + Sync>;

/// What one endpoint's publisher reports to: the publish hook and the transport-wide count of
/// direct frames whose body failed to serialize.
#[derive(Clone, Default)]
struct PublishObservers {
    hook: Option<PublishHook>,
    direct_serialize_failures: Arc<AtomicU64>,
}

impl PublishObservers {
    #[cfg(test)]
    fn with_hook(hook: PublishHook) -> Self {
        Self {
            hook: Some(hook),
            ..Self::default()
        }
    }
}

pub fn ring_profile() -> TargetProfile {
    shm_transport::profile::host_payload_pool_profile()
        .expect("static shared-memory profile is valid")
}

/// Admission limits sufficient for one connection.
pub fn per_connection_limits() -> ShmHostLimits {
    let charges = ring_profile().charges();
    ShmHostLimits {
        descriptors: charges.descriptors,
        mapping_bytes: charges.mapping_bytes,
        ledger_bytes: charges.ledger_bytes,
        leases: charges.leases,
        mappings: charges.mappings,
        file_descriptors: charges.file_descriptors,
        wake_handles: charges.wake_handles,
        workers: charges.workers,
        client_instances: charges.client_instances,
        pinned_workers: charges.pinned_workers,
    }
}

/// The most transport bytes that can become resident, not the bytes that are: every admitted
/// connection's whole layout and private ledgers. It has room for thirty-five of them: thirty-two clients, the daemon's own
/// runs together, and two of an operator's commands. A touched page is never returned to the kernel, so
/// what one holds depends on how many blocks of a class were in use at once and on their bodies.
pub const MAX_RING_COMMITTED_BYTES: u64 = (6 << 30) + (256 << 20);

/// Connections whose complete checked transport charge fits under
/// [`MAX_RING_COMMITTED_BYTES`]; never below one.
pub fn affordable_connections() -> u64 {
    let committed = ring_profile()
        .charges()
        .committed_bytes()
        .unwrap_or(u64::MAX);
    MAX_RING_COMMITTED_BYTES
        .checked_div(committed)
        .unwrap_or(1)
        .max(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessLimitsError {
    /// Requested connections exceed the aggregate arena limit. Callers must
    /// admit no more than `affordable` connections.
    ExceedsCommittedBytes {
        requested: u64,
        affordable: u64,
    },
    ChargeOverflow,
}

impl fmt::Display for ProcessLimitsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExceedsCommittedBytes {
                requested,
                affordable,
            } => write!(
                formatter,
                "{requested} shared-memory connections exceed the {affordable} affordable under \
                 {MAX_RING_COMMITTED_BYTES} committed ring bytes"
            ),
            Self::ChargeOverflow => formatter.write_str("shared-memory resource limits overflow"),
        }
    }
}

impl std::error::Error for ProcessLimitsError {}

/// Returns an error when `connections` exceeds [`affordable_connections`] so
/// the connection gate and ring admission use the same limit.
pub fn process_limits(connections: usize) -> Result<ShmHostLimits, ProcessLimitsError> {
    let one = per_connection_limits();
    let affordable = affordable_connections();
    let requested = u64::try_from(connections)
        .map_err(|_| ProcessLimitsError::ChargeOverflow)?
        .max(1);
    if requested > affordable {
        return Err(ProcessLimitsError::ExceedsCommittedBytes {
            requested,
            affordable,
        });
    }
    let scale = |charge: u64| {
        charge
            .checked_mul(requested)
            .ok_or(ProcessLimitsError::ChargeOverflow)
    };
    Ok(ShmHostLimits {
        descriptors: scale(one.descriptors)?,
        mapping_bytes: scale(one.mapping_bytes)?,
        ledger_bytes: scale(one.ledger_bytes)?,
        leases: scale(one.leases)?,
        mappings: scale(one.mappings)?,
        file_descriptors: scale(one.file_descriptors)?,
        wake_handles: scale(one.wake_handles)?,
        workers: scale(one.workers)?,
        client_instances: scale(one.client_instances)?,
        pinned_workers: scale(one.pinned_workers)?,
    })
}

/// Process-wide owner of ring admission and endpoint creation.
pub struct RingTransport {
    profile: Arc<TargetProfile>,
    admission: Arc<AdmissionController>,
    /// The room of the clients in the host's own process. It is apart, since a connection that has ended holds its room
    /// for as long as its peer holds the rings, and gives its permit back before that.
    own_admission: Arc<AdmissionController>,
    /// The room of an operator's commands, apart for the same reason.
    command_admission: Arc<AdmissionController>,
    /// Those of all together.
    limits: ShmHostLimits,
    activations: AtomicU64,
    peer_deaths: AtomicU64,
    /// Connection generations that ended. This is not released backing: an ended generation
    /// may leave owned leases live, which `returns` below reports separately.
    reclamations: AtomicU64,
    exhaustions: AtomicU64,
    /// Admission refusals by the first exhausted resource, so an operator can tell which
    /// ceiling refused rather than reading one aggregate count.
    refusals: Mutex<std::collections::BTreeMap<&'static str, u64>>,
    backings: Arc<BackingRegistry>,
    /// How many endpoint threads have run to their end and dropped their own hold on both charges, and the wake of the
    /// connections that wait for room. A charge can still stand behind that: a lease of the host's or a quarantine
    /// holds it.
    room_given: Arc<(Mutex<u64>, std::sync::Condvar)>,
    /// How often a connection that waits for room looks for it where nothing wakes it: [`ROOM_LOOK`], and longer in
    /// the test of the wake.
    room_look: Duration,
    /// Shared with each endpoint thread so a caught panic is counted after
    /// the thread has already left `run_endpoint`.
    endpoint_panics: Arc<AtomicU64>,
    /// Shared with each endpoint's publisher, which counts a direct frame whose serializer
    /// failed, panicked, or wrote other than its declared length.
    direct_serialize_failures: Arc<AtomicU64>,
    publish_hook: Mutex<Option<PublishHook>>,
    /// Test hook: the next endpoint fails after duplicating its descriptors and before handing
    /// them to the caller, the last point at which nothing has been exposed to a peer.
    #[cfg(any(test, feature = "test-support"))]
    fail_next_descriptor_transfer: Arc<std::sync::atomic::AtomicBool>,
    /// Test hook: the next endpoint whose peer keeps its rings past the grace finds its charge
    /// refused by the quarantine, as a failure of the accounting leaves it.
    #[cfg(test)]
    fail_next_quarantine: Arc<std::sync::atomic::AtomicBool>,
}

pub(crate) struct PreparedRing {
    /// The memory of the two rings, which is counted until this no longer upgrades.
    pub(crate) seat: crate::places::Seat,
    pub(crate) descriptor: serde_json::Value,
    pub(crate) descriptors: [OwnedFd; RING_DESCRIPTOR_COUNT],
    pub(crate) sender: crate::frame_channel::FrameSender,
    pub(crate) receiver: ShmReceiver,
    pub(crate) io: std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>>,
    pub(crate) root: CancellationToken,
    pub(crate) read_cancel: CancellationToken,
}

/// Return obligations and released backing, sampled independently; see `RingTransport::return_snapshot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReturnSnapshot {
    /// Payload leases this host holds across every mapped backing: the host's own return
    /// obligations to the peer. Leases the peer holds live in the peer's process and are not
    /// counted here.
    pub outstanding: u64,
    /// Backings still mapped by an endpoint handle or a lease.
    pub live_backings: u64,
    /// Backings whose last holder dropped, in this process and in the peer.
    pub released_backings: u64,
    /// `released_backings * mapping_bytes_per_direction`.
    pub released_backing_bytes: u64,
}

/// Every retained backing this transport created, weakly. A backing that no longer upgrades
/// has lost its last holder in this process, whose drop unmaps it: its leases returned and its
/// handles dropped. Admission and endpoint exit prune dead entries, so the registry is bounded
/// by live backings, those whose leases are still in flight, and those whose charge is
/// quarantined, not by the number of connections ever prepared.
#[derive(Default)]
struct BackingRegistry {
    entries: Mutex<Vec<Weak<Retained>>>,
    /// Connections whose charge is quarantined. Locked before `entries`.
    quarantined: Mutex<Vec<QuarantinedConnection>>,
    /// Backings proved released and pruned from `entries`.
    released: AtomicU64,
}

/// A connection whose peer still held its rings when the release grace ended. While it stands in
/// the registry, its backings' unmapping here proves nothing about the storage, so they do not
/// count as released.
struct QuarantinedConnection {
    backings: [Weak<Retained>; 2],
    /// The host's ends of both data doorbells, kept past the rings to read the peer's release.
    doorbells: [UnixStream; 2],
    charge: Arc<BackingAdmission>,
}

impl QuarantinedConnection {
    /// Returns the charge to the active total if both doorbells read end-of-file, and says
    /// whether it did.
    fn return_charge(&self) -> bool {
        peer_released(&self.doorbells) && self.charge.return_quarantined().is_ok()
    }
}

impl BackingRegistry {
    /// Returns the charge of each quarantined connection whose peer has let go. Then drops the
    /// entries that no longer upgrade, counting each as a released backing, except those of a
    /// connection still quarantined, which stay; and folds `live` over the entries that upgrade.
    fn prune(&self, mut live: impl FnMut(&Retained)) {
        let mut quarantined = self.quarantined.lock().expect("quarantine registry lock");
        quarantined.retain(|connection| !connection.return_charge());
        let mut entries = self.entries.lock().expect("backing registry lock");
        entries.retain(|backing| match backing.upgrade() {
            Some(retained) => {
                live(&retained);
                true
            }
            None => {
                let unproved = quarantined
                    .iter()
                    .flat_map(|connection| &connection.backings)
                    .any(|held| held.ptr_eq(backing));
                if !unproved {
                    self.released.fetch_add(1, Ordering::Relaxed);
                }
                unproved
            }
        });
    }

    fn register(&self, rings: &DuplexRing) {
        self.entries
            .lock()
            .expect("backing registry lock")
            .extend([rings.first.retained(), rings.second.retained()].map(Arc::downgrade));
    }

    /// Records that `rings`' connection is about to move `charge` to quarantine. Runs before the
    /// rings drop, so no pass counts their backings as released; a pass that reads the doorbells
    /// before `charge` is quarantined returns nothing and leaves the record for a later one.
    fn quarantine(
        &self,
        rings: &DuplexRing,
        doorbells: [UnixStream; 2],
        charge: Arc<BackingAdmission>,
    ) {
        self.quarantined
            .lock()
            .expect("quarantine registry lock")
            .push(QuarantinedConnection {
                backings: [rings.first.retained(), rings.second.retained()].map(Arc::downgrade),
                doorbells,
                charge,
            });
    }

    /// Drops the record of `charge`'s connection, whose charge the accounting refused to move to
    /// quarantine: it stays counted as active and no pass can return it. Its backings leave the
    /// registry uncounted, since nothing proved them released. One that a lease of the host's still
    /// maps leaves with them, so `return_snapshot` counts neither it nor that lease from here on.
    fn forget(&self, charge: &Arc<BackingAdmission>) {
        let mut quarantined = self.quarantined.lock().expect("quarantine registry lock");
        let Some(index) = quarantined
            .iter()
            .position(|connection| Arc::ptr_eq(&connection.charge, charge))
        else {
            return;
        };
        let gone = quarantined.swap_remove(index).backings;
        let mut entries = self.entries.lock().expect("backing registry lock");
        entries.retain(|backing| !gone.iter().any(|held| held.ptr_eq(backing)));
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RingUnavailable;

impl std::fmt::Display for RingUnavailable {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("shared-memory ring is unavailable")
    }
}

impl std::error::Error for RingUnavailable {}

/// Whose places a connection takes one of, and whose room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Places {
    Clients,
    /// Of the clients in the host's own process.
    Own,
    /// Of an operator's commands.
    Commands,
}

/// Why a connection gets no rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PrepareError {
    /// The other connections hold all that the limits give, also those that have ended and whose peers still hold
    /// their rings.
    NoRoom,
    Unavailable,
}

impl PrepareError {
    /// The room of another connection cures a limit that is reached, and no fault of the accounting.
    fn of(error: shm_transport::profile::AdmissionError) -> Self {
        use shm_transport::profile::AdmissionError as E;
        match error {
            E::PhysicalCoreBudgetExceeded
            | E::PhysicalCoresUnverified
            | E::ChargeOverflow
            | E::ChargeUnderflow
            | E::AccountingUnavailable => Self::Unavailable,
            _ => Self::NoRoom,
        }
    }
}

impl From<RingUnavailable> for PrepareError {
    fn from(_: RingUnavailable) -> Self {
        Self::Unavailable
    }
}

/// How often a connection that waits for the room of another one looks for it where nothing wakes it. An endpoint that
/// ends wakes it; a lease of the host's that returns behind its endpoint, a quarantined peer that lets go, and an
/// endpoint that fails at its start are found by the look.
const ROOM_LOOK: Duration = Duration::from_millis(10);

impl RingTransport {
    /// The process-wide transport of a host with room for `connections` clients, for `own` more in its own process and for
    /// `commands` of an operator.
    pub fn for_host(
        connections: usize,
        own: usize,
        commands: usize,
    ) -> Result<Self, ProcessLimitsError> {
        let all = connections
            .checked_add(own)
            .and_then(|all| all.checked_add(commands))
            .ok_or(ProcessLimitsError::ChargeOverflow)?;
        Ok(Self {
            own_admission: Arc::new(AdmissionController::new(process_limits(own)?)),
            command_admission: Arc::new(AdmissionController::new(process_limits(commands)?)),
            limits: process_limits(all)?,
            ..Self::for_ring_profile(process_limits(connections)?)
        })
    }

    /// A transport with finite admission limits, all of them for clients of other processes.
    pub fn for_ring_profile(limits: ShmHostLimits) -> Self {
        let profile = Arc::new(ring_profile());
        let admission = Arc::new(AdmissionController::new(limits));
        Self {
            profile,
            own_admission: Arc::clone(&admission),
            command_admission: Arc::clone(&admission),
            admission,
            limits,
            activations: AtomicU64::new(0),
            peer_deaths: AtomicU64::new(0),
            reclamations: AtomicU64::new(0),
            exhaustions: AtomicU64::new(0),
            refusals: Mutex::new(std::collections::BTreeMap::new()),
            backings: Arc::new(BackingRegistry::default()),
            room_given: Arc::default(),
            room_look: ROOM_LOOK,
            endpoint_panics: Arc::new(AtomicU64::new(0)),
            direct_serialize_failures: Arc::new(AtomicU64::new(0)),
            publish_hook: Mutex::new(None),
            #[cfg(any(test, feature = "test-support"))]
            fail_next_descriptor_transfer: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            #[cfg(test)]
            fail_next_quarantine: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        }
    }

    /// Return obligations and released backing, read in one pass over the backing registry:
    /// `outstanding` counts the leases this host holds across every backing still mapped, not
    /// the leases the peer holds, which live in the peer's process;
    /// `released_backings` counts backings whose last holder has dropped, each of which
    /// returned `mapping_bytes_per_direction` bytes. Leases return on other threads while the
    /// pass runs, so the two counts are independent samples, not one atomic snapshot.
    ///
    /// The pass also returns the charge of each quarantined connection whose peer has let go,
    /// which [`Self::accounting`] then reads; that method makes no pass of its own.
    pub fn return_snapshot(&self) -> ReturnSnapshot {
        let mut outstanding = 0u64;
        let mut live = 0u64;
        self.backings.prune(|retained| {
            live += 1;
            outstanding = outstanding.saturating_add(retained.outstanding_returns());
        });
        let released = self.backings.released.load(Ordering::Relaxed);
        ReturnSnapshot {
            outstanding,
            live_backings: live,
            released_backings: released,
            released_backing_bytes: released
                .saturating_mul(self.profile.mapping_bytes_per_direction()),
        }
    }

    fn record_refusal(&self, error: shm_transport::profile::AdmissionError) {
        use shm_transport::profile::AdmissionError as E;
        let resource = match error {
            E::DescriptorLimit => "descriptors",
            E::MappingByteLimit => "mapping_bytes",
            E::LedgerByteLimit => "ledger_bytes",
            E::LeaseLimit => "leases",
            E::MappingLimit => "mappings",
            E::FileDescriptorLimit => "file_descriptors",
            E::WakeHandleLimit => "wake_handles",
            E::WorkerLimit => "workers",
            E::ClientInstanceLimit => "client_instances",
            E::PhysicalCoreBudgetExceeded | E::PhysicalCoresUnverified => "pinned_workers",
            E::ChargeOverflow | E::ChargeUnderflow | E::AccountingUnavailable => "accounting",
        };
        *self
            .refusals
            .lock()
            .expect("refusal counter lock")
            .entry(resource)
            .or_insert(0) += 1;
    }

    /// Returns redacted aggregate admission accounting, of all clients together.
    pub fn accounting(
        &self,
    ) -> Result<shm_transport::profile::AccountingSnapshot, shm_transport::profile::AdmissionError>
    {
        let mut all = self.admission.snapshot()?;
        let sum = |one: ResourceCharges, other: ResourceCharges| {
            one.checked_add(other)
                .ok_or(shm_transport::profile::AdmissionError::ChargeOverflow)
        };
        for kept in [&self.own_admission, &self.command_admission] {
            if !Arc::ptr_eq(&self.admission, kept) {
                let kept = kept.snapshot()?;
                all.active = sum(all.active, kept.active)?;
                all.quarantined = sum(all.quarantined, kept.quarantined)?;
            }
        }
        Ok(all)
    }

    /// Bounded, aggregate-only state for authenticated doctor output.
    pub fn diagnostics(&self) -> serde_json::Value {
        let charges = |value: ResourceCharges| {
            serde_json::json!({
                "descriptors": value.descriptors,
                "mapping_bytes": value.mapping_bytes,
                "ledger_bytes": value.ledger_bytes,
                "leases": value.leases,
                "mappings": value.mappings,
                "file_descriptors": value.file_descriptors,
                "wake_handles": value.wake_handles,
                "workers": value.workers,
                "client_instances": value.client_instances,
                "pinned_workers": value.pinned_workers,
            })
        };
        let limits = serde_json::json!({
            "descriptors": self.limits.descriptors,
            "mapping_bytes": self.limits.mapping_bytes,
            "ledger_bytes": self.limits.ledger_bytes,
            "leases": self.limits.leases,
            "mappings": self.limits.mappings,
            "file_descriptors": self.limits.file_descriptors,
            "wake_handles": self.limits.wake_handles,
            "workers": self.limits.workers,
            "client_instances": self.limits.client_instances,
            "pinned_workers": self.limits.pinned_workers,
        });
        // Ahead of `accounting`: this pass returns the charges of peers that have let go.
        let returns = self.return_snapshot();
        let refusals: serde_json::Map<String, serde_json::Value> = self
            .refusals
            .lock()
            .expect("refusal counter lock")
            .iter()
            .map(|(resource, count)| ((*resource).to_owned(), serde_json::json!(count)))
            .collect();
        let (state, error_class, accounting) = match self.accounting() {
            Ok(accounting) => (
                "healthy",
                serde_json::Value::Null,
                serde_json::json!({
                    "active": charges(accounting.active),
                    "quarantined": charges(accounting.quarantined),
                }),
            ),
            Err(_) => (
                "terminal",
                serde_json::Value::String("setup_failure".to_owned()),
                serde_json::Value::Null,
            ),
        };
        serde_json::json!({
            "state": state,
            "error_class": error_class,
            "artifact": {
                "profile": RING_PROFILE,
            },
            "bounds": limits,
            "accounting": accounting,
            "activation": {"completed": self.activations.load(Ordering::Acquire)},
            "peer_death": {"observed": self.peer_deaths.load(Ordering::Acquire)},
            // `completed` counts connection generations that ended; released backing is the
            // separate `returns` quantity below. The key is a wire name and stays.
            "reclamation": {
                "completed": self.reclamations.load(Ordering::Acquire),
                "meaning": "connection generations ended",
            },
            "returns": {
                "outstanding": returns.outstanding,
                "live_backings": returns.live_backings,
                "released_backings": returns.released_backings,
                "released_backing_bytes": returns.released_backing_bytes,
            },
            "exhaustion": {
                "observed": self.exhaustions.load(Ordering::Acquire),
                "by_resource": refusals,
            },
            "endpoint_panic": {"observed": self.endpoint_panics.load(Ordering::Acquire)},
            "direct_serialize_failure": {
                "observed": self.direct_serialize_failures.load(Ordering::Acquire),
            },
        })
    }

    pub(crate) fn record_activation(&self) {
        self.activations.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_peer_death(&self) {
        self.peer_deaths.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn record_reclamation(&self) {
        self.reclamations.fetch_add(1, Ordering::Relaxed);
    }

    /// Test hook: install a publication observer for connections prepared
    /// after this call. The hook runs on the endpoint thread after the ring
    /// commit.
    #[doc(hidden)]
    pub fn set_publish_hook(&self, hook: PublishHook) {
        *self.publish_hook.lock().expect("publish hook lock") = Some(hook);
    }

    /// Test hook: the next `prepare` duplicates its descriptors and then fails before
    /// returning them, as a failed grant transfer would.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    pub fn fail_next_descriptor_transfer(&self) {
        self.fail_next_descriptor_transfer
            .store(true, Ordering::Release);
    }

    /// [`Self::prepare_held`] with no stall rule and no wait for room.
    #[cfg(test)]
    pub(crate) fn prepare(
        &self,
        ingress: ByteBudget,
        queue_frames: usize,
        frame_deadline: Duration,
    ) -> Result<PreparedRing, RingUnavailable> {
        self.prepare_held(
            ingress,
            queue_frames,
            frame_deadline,
            None,
            StdInstant::now(),
            Places::Clients,
        )
        .map_err(|_| RingUnavailable)
    }

    /// Prepares one connection's rings and starts its endpoint. With `held` the writer runs under
    /// the rule that retires a holder of the shared egress budget; `None` leaves the frame
    /// deadline as the only bound on a writer whose peer does not read. Where the limits leave no room it waits for
    /// that of a connection which ends, on the calling thread and until `room_by`. The room is that of `places`: no client
    /// takes that which is kept for another kind.
    pub(crate) fn prepare_held(
        &self,
        ingress: ByteBudget,
        queue_frames: usize,
        frame_deadline: Duration,
        held: Option<HeldEgress>,
        room_by: StdInstant,
        places: Places,
    ) -> Result<PreparedRing, PrepareError> {
        let limits = match places {
            Places::Clients => &self.admission,
            Places::Own => &self.own_admission,
            Places::Commands => &self.command_admission,
        };
        let admission = loop {
            // Both are read ahead of the look: the look that refuses then starts at `room_by` or behind it, and an
            // endpoint that ends behind the look ends the wait below.
            let is_last = StdInstant::now() >= room_by;
            let given = *self.room_given.0.lock().expect("room lock");
            // A quarantined peer that has let go since the last pass gives its capacity back here.
            self.backings.prune(|_| {});
            let error = match limits.admit(&self.profile, None) {
                Ok(admission) => break admission,
                Err(error) => error,
            };
            let refusal = PrepareError::of(error);
            if refusal == PrepareError::NoRoom && !is_last {
                let (count, wake) = &*self.room_given;
                let count = count.lock().expect("room lock");
                // The wait ends at `room_by`, and the last look follows it at once.
                let look = room_by.saturating_duration_since(StdInstant::now());
                let look = look.min(self.room_look);
                drop(wake.wait_timeout_while(count, look, |now| *now == given));
                continue;
            }
            self.exhaustions.fetch_add(1, Ordering::Relaxed);
            self.record_refusal(error);
            return Err(refusal);
        };
        // The worker charge ends with the endpoint thread; the backing charge ends with the
        // last owned lease of either direction, or moves to quarantine.
        let (worker_admission, backing_admission) = admission.split();
        let backing_admission = Arc::new(backing_admission);
        let seat = Arc::downgrade(&backing_admission);
        let root = CancellationToken::new();
        let read_cancel = root.child_token();
        let budget_wait = held
            .as_ref()
            .map_or(frame_deadline, |held| held.budget_wait);
        let (sender, queue) = frame_sender(queue_frames, root.clone(), frame_deadline);
        let sender = sender.with_budget_timeout(budget_wait);
        let held = held.map(|held| StallWatch {
            begun: held.egress.wait_begun(),
            writer: sender.id(),
            egress: held.egress,
            bound: held.bound,
        });
        // One slot beyond `queue_frames` is reserved for the terminal event, so a fault or cancellation is reported even when the receiver has stopped draining.
        let inbound_capacity = queue_frames
            .saturating_add(1)
            .min(tokio::sync::Semaphore::MAX_PERMITS);
        let (inbound_tx, inbound_rx) = mpsc::channel(inbound_capacity);
        let terminal = inbound_tx
            .clone()
            .try_reserve_owned()
            .expect("a fresh inbound channel has a free slot");
        let inbound = Inbound {
            sender: inbound_tx.clone(),
            terminal,
        };
        let (initialized_tx, initialized_rx) = std::sync::mpsc::sync_channel(1);
        let (done_tx, done_rx) = tokio::sync::oneshot::channel();
        let profile = Arc::clone(&self.profile);
        let worker_root = root.clone();
        let worker_read_cancel = read_cancel.clone();
        let observers = PublishObservers {
            hook: self.publish_hook.lock().expect("publish hook lock").clone(),
            direct_serialize_failures: Arc::clone(&self.direct_serialize_failures),
        };
        let endpoint_panics = Arc::clone(&self.endpoint_panics);
        let backing_registry = Arc::clone(&self.backings);
        let room_given = Arc::clone(&self.room_given);
        #[cfg(any(test, feature = "test-support"))]
        let fail_transfer = Arc::clone(&self.fail_next_descriptor_transfer);
        #[cfg(test)]
        let fail_quarantine = Arc::clone(&self.fail_next_quarantine);
        let panic_root = root.clone();
        let panic_retired = queue.retired.clone();
        // Held outside `run_endpoint` so a panic there can still deliver an
        // explicit non-clean close instead of a bare channel drop.
        let panic_inbound = inbound_tx;

        let spawned = std::thread::Builder::new()
            .name("host-shm-endpoint".to_owned())
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_io()
                    .enable_time()
                    .build();
                let rings = runtime
                    .as_ref()
                    .map_err(|_| RingUnavailable)
                    .and_then(|_| DuplexRing::create(&profile).map_err(|_| RingUnavailable));
                let (runtime, rings) = match (runtime, rings) {
                    (Ok(runtime), Ok(rings)) => (runtime, rings),
                    _ => {
                        // Nothing was exposed to a peer: every charge refunds with the drops.
                        let _ = initialized_tx.send(Err(RingUnavailable));
                        drop(worker_admission);
                        return;
                    }
                };
                rings.retain_charge(Arc::clone(&backing_admission));
                backing_registry.register(&rings);
                let transfer = worker_descriptor(&rings);
                // The duplicated descriptors close with the discarded value, unsent.
                #[cfg(any(test, feature = "test-support"))]
                let transfer = transfer.and_then(|transfer| {
                    if fail_transfer.swap(false, Ordering::AcqRel) {
                        Err(())
                    } else {
                        Ok(transfer)
                    }
                });
                // Every descriptor the endpoint needs is taken before any reaches the peer, so a
                // connection refused for want of one refunds every charge with the drops.
                let (Ok((descriptor, descriptors)), Some(doorbells)) =
                    (transfer, data_doorbells(&rings))
                else {
                    let _ = initialized_tx.send(Err(RingUnavailable));
                    return;
                };
                let Ok(wakes) = register_wakes(runtime.handle(), &rings, &doorbells) else {
                    let _ = initialized_tx.send(Err(RingUnavailable));
                    return;
                };
                if initialized_tx.send(Ok((descriptor, descriptors))).is_err() {
                    return;
                }
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    runtime.block_on(run_endpoint(
                        &rings,
                        wakes,
                        queue,
                        queue_frames,
                        inbound,
                        ingress,
                        budget_wait,
                        frame_deadline,
                        held,
                        worker_root,
                        worker_read_cancel,
                        observers,
                    ))
                }));
                if outcome.is_err() {
                    endpoint_panics.fetch_add(1, Ordering::Relaxed);
                    panic_retired.cancel();
                    panic_root.cancel();
                    let _ = panic_inbound
                        .try_send(Err(ReadClose::Corrupt("shared-memory endpoint panicked")));
                }
                drop(panic_inbound);
                // The endpoint has exited, so `io` completes now; the charges settle below, after
                // the peer-release wait, without delaying the caller.
                let _ = done_tx.send(());
                // The endpoint's own descriptors close ahead of the refund, the runtime's here and the doorbells' below,
                // so a connection that takes this room does not find them still open.
                drop(runtime);
                // The backing refunds only once both doorbells read end-of-file, which proves the
                // peer dropped its rings and every lease. An orderly peer tears its rings down right
                // after Goodbye, so the wait is short; a peer that keeps a mapping past the grace
                // moves the charge to the quarantined bucket rather than refunding storage it holds.
                let quarantined = !await_peer_release(&doorbells, PEER_RELEASE_GRACE);
                if quarantined {
                    backing_registry.quarantine(&rings, doorbells, Arc::clone(&backing_admission));
                } else {
                    drop(doorbells);
                }
                drop(rings);
                #[cfg(test)]
                if quarantined && fail_quarantine.swap(false, Ordering::AcqRel) {
                    backing_admission.retain_uncertain();
                }
                if quarantined && backing_admission.quarantine().is_err() {
                    // Quarantine accounting failed: the charge stays counted rather than falling
                    // through to a refund of storage nobody proved released, and nothing can
                    // return it, so the registry keeps no record of the connection.
                    backing_admission.retain_uncertain();
                    backing_registry.forget(&backing_admission);
                }
                // A released backing with no lease in flight has unmapped; one still leased is
                // pruned by a later admission or snapshot. A peer that let go since the grace ended
                // gives its charge back here.
                backing_registry.prune(|_| {});
                // The backing charge refunds when the last lease returns and this clone drops;
                // the worker charge refunds with the thread.
                drop(backing_admission);
                drop(worker_admission);
                // Every connection that waits for room looks again now, and not at its next look. All of them are woken:
                // both classes wait on the one count, and the pass above can have returned other charges too.
                *room_given.0.lock().expect("room lock") += 1;
                room_given.1.notify_all();
            });
        if spawned.is_err() {
            return Err(PrepareError::Unavailable);
        }
        let (descriptor, descriptors) = initialized_rx.recv().map_err(|_| RingUnavailable)??;
        let receiver = ShmReceiver {
            inbound: inbound_rx,
        };
        let io = Box::pin(async move {
            let _ = done_rx.await;
        });
        Ok(PreparedRing {
            seat,
            descriptor,
            descriptors,
            sender,
            receiver,
            io,
            root,
            read_cancel,
        })
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct WireDescriptor {
    profile: String,
    host_to_peer_grant: String,
    peer_to_host_grant: String,
}

pub(crate) fn worker_descriptor(
    rings: &DuplexRing,
) -> Result<(serde_json::Value, [OwnedFd; RING_DESCRIPTOR_COUNT]), ()> {
    let descriptor = WireDescriptor {
        profile: RING_PROFILE.to_owned(),
        host_to_peer_grant: encode_hex(&rings.first.grant().encode()),
        peer_to_host_grant: encode_hex(&rings.second.grant().encode()),
    };
    let [first_mapping, first_data, first_capacity] =
        rings.first.attachment().map_err(|_| ())?.into_parts().0;
    let [second_mapping, second_data, second_capacity] =
        rings.second.attachment().map_err(|_| ())?.into_parts().0;
    let descriptors = [
        first_mapping,
        first_data,
        first_capacity,
        second_mapping,
        second_data,
        second_capacity,
    ];
    Ok((
        serde_json::to_value(descriptor).map_err(|_| ())?,
        descriptors,
    ))
}

/// How long a retiring endpoint waits for the peer to drop its rings and leases before the
/// backing charge is treated as retained by the peer.
const PEER_RELEASE_GRACE: Duration = Duration::from_secs(2);

/// Whether the peer releases both rings, waited for until one deadline `grace` from now. End-of-file stays
/// once a doorbell reads it, so the two are waited for in turn.
fn await_peer_release(doorbells: &[UnixStream; 2], grace: Duration) -> bool {
    let deadline = StdInstant::now() + grace;
    doorbells
        .iter()
        .all(|doorbell| doorbell_reaches_eof(doorbell, deadline))
}

/// Whether `doorbell` reads end-of-file, waited for until `deadline`. One last look follows the deadline, so
/// a release right behind it still counts. Between two looks the thread parks until the peer closes its end.
/// A queued wake token ends no park, so a peer that keeps writing them does not set the pace of the looks,
/// and the look behind the close reads through the tokens. An interrupted `poll` is followed by a look at
/// once, and a failed one by a look 10 ms later, or at the deadline, so a repeated failure does not spin.
fn doorbell_reaches_eof(doorbell: &UnixStream, deadline: StdInstant) -> bool {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use rustix::io::Errno;
    loop {
        if doorbell_at_eof(doorbell) {
            return true;
        }
        let left = deadline.saturating_duration_since(StdInstant::now());
        if left.is_zero() {
            return false;
        }
        let timeout = Timespec {
            tv_sec: left.as_secs().try_into().unwrap_or(i64::MAX),
            tv_nsec: left.subsec_nanos().into(),
        };
        // Each error but an interruption returns at once, so `left` is still what is left.
        let mut end = [PollFd::new(doorbell, PollFlags::RDHUP)];
        if poll(&mut end, Some(&timeout)).is_err_and(|error| error != Errno::INTR) {
            std::thread::sleep(left.min(Duration::from_millis(10)));
        }
    }
}

/// Duplicates of the host's ends of both data doorbells, set non-blocking for `doorbell_at_eof`.
fn data_doorbells(rings: &DuplexRing) -> Option<[UnixStream; 2]> {
    let end = |ring: &Ring| {
        let end = UnixStream::from(ring.duplicate_data_ready().ok()?);
        end.set_nonblocking(true).ok().map(|()| end)
    };
    Some([end(&rings.first)?, end(&rings.second)?])
}

/// A lease the peer keeps from the host-to-peer pool holds that pool's doorbell end open, so both
/// directions must read end-of-file before the backing counts as released.
fn peer_released(doorbells: &[UnixStream; 2]) -> bool {
    doorbells.iter().all(doorbell_at_eof)
}

/// A stream doorbell reads end-of-file only after its peer end is closed, which is how a peer that
/// exited or dropped its attachment appears to the host.
fn doorbell_at_eof(mut doorbell: &UnixStream) -> bool {
    use std::io::{ErrorKind, Read};
    // The ring is already retired, so consuming pending wake tokens here has no reader to
    // starve. A peer that exited with a token unread surfaces as `ECONNRESET` once, then EOF.
    let mut buffer = [0u8; 4096];
    for _ in 0..16 {
        match doorbell.read(&mut buffer) {
            Ok(0) => return true,
            Ok(_) => {}
            Err(error) => match error.kind() {
                ErrorKind::ConnectionReset | ErrorKind::Interrupted => {}
                _ => return false,
            },
        }
    }
    false
}

fn encode_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

pub(crate) struct ShmReceiver {
    inbound: mpsc::Receiver<Result<InboundEvent, ReadClose>>,
}

type InboundSender = mpsc::Sender<Result<InboundEvent, ReadClose>>;

/// The endpoint's handle on the receiver: ordinary events wait for capacity, the terminal event never does.
struct Inbound {
    sender: InboundSender,
    terminal: mpsc::OwnedPermit<Result<InboundEvent, ReadClose>>,
}

impl Inbound {
    fn close(self, close: ReadClose) {
        self.terminal.send(Err(close));
    }
}

impl ShmReceiver {
    /// A receiver over a test-owned channel, so `read_loop` can be driven with hand-built events.
    #[cfg(test)]
    pub(crate) fn from_channel(inbound: mpsc::Receiver<Result<InboundEvent, ReadClose>>) -> Self {
        Self { inbound }
    }

    pub(crate) async fn recv(&mut self) -> Result<InboundEvent, ReadClose> {
        self.inbound
            .recv()
            .await
            .unwrap_or(Err(ReadClose::CleanEof))
    }
}

/// Registers what an endpoint parks on: the readiness of the peer's publications, on the end that
/// later reads its release, and the capacity of the outbound direction. Descriptor acknowledgements
/// and payload returns from the peer ring the second, so a blocked ticket waits there instead of
/// parking the owner inside an uninterruptible reserve.
fn register_wakes<'a>(
    runtime: &tokio::runtime::Handle,
    rings: &DuplexRing,
    doorbells: &'a [UnixStream; 2],
) -> io::Result<(AsyncFd<BorrowedFd<'a>>, AsyncFd<OwnedFd>)> {
    let _context = runtime.enter();
    let capacity = rings.first.duplicate_capacity_ready();
    let capacity = AsyncFd::new(capacity.map_err(io::Error::other)?)?;
    Ok((AsyncFd::new(doorbells[1].as_fd())?, capacity))
}

#[allow(clippy::too_many_arguments)]
async fn run_endpoint(
    rings: &DuplexRing,
    (readiness, capacity): (AsyncFd<BorrowedFd<'_>>, AsyncFd<OwnedFd>),
    mut queue: SenderQueue,
    queue_capacity: usize,
    inbound: Inbound,
    ingress: ByteBudget,
    budget_wait: Duration,
    frame_deadline: Duration,
    mut held: Option<StallWatch>,
    root: CancellationToken,
    read_cancel: CancellationToken,
    observers: PublishObservers,
) {
    let discard = queue.discard.clone();
    let finish = queue.finish.clone();
    let mut inbound = Some(inbound);
    let mut publisher = Publisher::new(&rings.first, queue_capacity, frame_deadline, observers);
    // One descriptor depth of receives after `read_cancel` covers every frame committed before it.
    let post_cancel_depth =
        usize::try_from(rings.second.grant().geometry().descriptor_depth()).unwrap_or(usize::MAX);
    let mut post_cancel_frames: Option<usize> = None;
    let mut finishing = false;
    loop {
        // The loop checks lifecycle tokens before receiving frames so sustained inbound traffic cannot bypass the `select!` below.
        if discard.is_cancelled() || root.is_cancelled() {
            return;
        }
        if finish.is_cancelled() {
            finishing = true;
        }
        // Returns and consumptions since the last pass settle credits and may unblock a ticket. Sustained inbound
        // traffic, which keeps this loop from its park, meets the stall rule here on each pass.
        if let Err(close) = publisher.pump_or_retire(&rings.first, held.as_ref()) {
            fail(&mut inbound, &mut queue, &root, close);
            return;
        }
        let mut received = false;
        if let Some(inbound_sender) = inbound.as_ref().map(|inbound| &inbound.sender) {
            let cancelled = read_cancel.is_cancelled();
            let drain_exhausted =
                cancelled && *post_cancel_frames.get_or_insert(post_cancel_depth) == 0;
            let outcome = if drain_exhausted {
                Ok(false)
            } else {
                receive_one_held(
                    rings,
                    &mut queue,
                    &mut publisher,
                    &capacity,
                    inbound_sender,
                    &ingress,
                    budget_wait,
                    &mut held,
                    &root,
                    &read_cancel,
                )
                .await
            };
            match outcome {
                Ok(true) => {
                    received = true;
                    if let Some(remaining) = post_cancel_frames.as_mut() {
                        *remaining = remaining.saturating_sub(1);
                    }
                }
                Ok(false) => {
                    if cancelled && let Some(inbound) = inbound.take() {
                        inbound.close(ReadClose::Cancelled);
                    }
                }
                Err(close) => {
                    fail(&mut inbound, &mut queue, &root, close);
                    return;
                }
            }
        }

        let drained = if received {
            // Directions alternate under sustained inbound traffic: each
            // received frame is followed by at most one queued outbound
            // frame, taken without waiting, so a peer that refills the
            // inbound ring as slots release cannot starve responses, Pings,
            // and close frames while host-to-peer capacity is free.
            if publisher.can_accept() {
                queue.try_recv().ok()
            } else {
                None
            }
        } else if finishing && publisher.can_accept() {
            match queue.drain_finished() {
                Some(frame) => Some(frame),
                None if publisher.has_pending() => None,
                None => return,
            }
        } else {
            None
        };
        let queued = if received || drained.is_some() {
            drained
        } else {
            let data_armed = if inbound.is_some() {
                match rings.second.arm_data_wait() {
                    Ok(false) => continue,
                    Ok(true) => true,
                    Err(_) => {
                        fail(
                            &mut inbound,
                            &mut queue,
                            &root,
                            ReadClose::Corrupt("shared-memory data wait failed"),
                        );
                        return;
                    }
                }
            } else {
                false
            };
            // A blocked ticket parks on capacity readiness; an unblocked publisher never arms
            // it, so an idle owner does not wake on every peer return.
            let capacity_armed = match publisher.arm_capacity_wait(&rings.first) {
                Ok(armed) => armed,
                Err(()) => {
                    fail(
                        &mut inbound,
                        &mut queue,
                        &root,
                        ReadClose::Corrupt("shared-memory capacity wait failed"),
                    );
                    return;
                }
            };
            if publisher.has_pending() && !capacity_armed {
                // Capacity moved between the attempt and the arm; retry without blocking.
                if data_armed {
                    let _ = rings.second.complete_data_wait();
                }
                continue;
            }
            let holding = holding_since(held.as_ref(), &publisher);
            tokio::select! {
                biased;
                () = discard.cancelled() => return,
                () = finish.cancelled(), if !finishing => {
                    finishing = true;
                    None
                }
                () = read_cancel.cancelled(), if inbound.is_some() => None,
                frame = queue.recv(), if !finishing && publisher.can_accept() => match frame {
                    Some(frame) => Some(frame),
                    None if publisher.has_pending() => None,
                    None => return,
                },
                ready = readiness.readable(), if data_armed => {
                    let Ok(mut guard) = ready else {
                        fail(
                            &mut inbound,
                            &mut queue,
                            &root,
                            ReadClose::Corrupt("shared-memory readiness failed"),
                        );
                        return;
                    };
                    guard.clear_ready();
                    if rings.second.complete_data_wait().is_err() {
                        fail(
                            &mut inbound,
                            &mut queue,
                            &root,
                            ReadClose::Corrupt("shared-memory data wait failed"),
                        );
                        return;
                    }
                    None
                },
                ready = capacity.readable(), if capacity_armed => {
                    let Ok(mut guard) = ready else {
                        fail(
                            &mut inbound,
                            &mut queue,
                            &root,
                            ReadClose::Corrupt("shared-memory readiness failed"),
                        );
                        return;
                    };
                    guard.clear_ready();
                    if rings.first.complete_capacity_wait().is_err() {
                        fail(
                            &mut inbound,
                            &mut queue,
                            &root,
                            ReadClose::Corrupt("shared-memory capacity wait failed"),
                        );
                        return;
                    }
                    None
                },
                () = tokio::time::sleep_until(publisher.earliest_deadline()), if publisher.has_pending() => {
                    // A ticket outlived the frame deadline while parked: the peer is not
                    // draining, and the generation retires instead of waiting forever.
                    fail(
                        &mut inbound,
                        &mut queue,
                        &root,
                        ReadClose::Corrupt("shared-memory publish failed"),
                    );
                    return;
                }
                // The stall wake retires nothing itself: the loop's next pass pumps what the
                // peer returned since this park was armed and reads the rule on what is left.
                () = held_beside_waiters(held.as_mut(), holding) => None,
                () = root.cancelled() => return,
            }
        };
        if let Some(queued) = queued {
            publisher.push(queued);
        }
        if publisher.pump(&rings.first).is_err() {
            fail(
                &mut inbound,
                &mut queue,
                &root,
                ReadClose::Corrupt("shared-memory publish failed"),
            );
            return;
        }
    }
}

// `ShmReceiver::recv` maps a closed channel to `CleanEof`, so a fault must be sent explicitly before `inbound` drops.
fn fail(
    inbound: &mut Option<Inbound>,
    queue: &mut SenderQueue,
    root: &CancellationToken,
    close: ReadClose,
) {
    if let Some(inbound) = inbound.take() {
        inbound.close(close);
    }
    queue.retired.cancel();
    root.cancel();
}

// Teardown must not depend on the receiver draining: a full channel under `discard` or `root` cancellation yields instead of blocking the endpoint.
/// Hands `event` to the receiver, for as long as [`publish_while`] lets it wait.
async fn deliver(
    inbound: &InboundSender,
    discard: &CancellationToken,
    root: &CancellationToken,
    event: Result<InboundEvent, ReadClose>,
) -> Result<(), ReadClose> {
    tokio::select! {
        biased;
        sent = inbound.send(event) => sent.map_err(|_| ReadClose::Cancelled),
        () = discard.cancelled() => Err(ReadClose::Cancelled),
        () = root.cancelled() => Err(ReadClose::Cancelled),
    }
}

/// [`receive_one_held`] without the stall rule.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
async fn receive_one(
    rings: &DuplexRing,
    queue: &mut SenderQueue,
    publisher: &mut Publisher,
    capacity: &tokio::io::unix::AsyncFd<OwnedFd>,
    inbound: &InboundSender,
    ingress: &ByteBudget,
    budget_wait: Duration,
    root: &CancellationToken,
    read_cancel: &CancellationToken,
) -> Result<bool, ReadClose> {
    receive_one_held(
        rings,
        queue,
        publisher,
        capacity,
        inbound,
        ingress,
        budget_wait,
        &mut None,
        root,
        read_cancel,
    )
    .await
}

/// Receives one peer frame. Both of its waits, for the ingress budget and for the host's own receiver, run through
/// [`publish_while`]: the endpoint publishes to a peer that reads during either, and a peer that leaves a frame
/// unwritten for the bound of the stall rule `held` while another waits is retired there.
#[allow(clippy::too_many_arguments)]
async fn receive_one_held(
    rings: &DuplexRing,
    queue: &mut SenderQueue,
    publisher: &mut Publisher,
    capacity: &tokio::io::unix::AsyncFd<OwnedFd>,
    inbound: &InboundSender,
    ingress: &ByteBudget,
    budget_wait: Duration,
    held: &mut Option<StallWatch>,
    root: &CancellationToken,
    read_cancel: &CancellationToken,
) -> Result<bool, ReadClose> {
    let Some(lease) = rings
        .second
        .try_receive()
        .map_err(|_| ReadClose::Corrupt("shared-memory receive failed"))?
    else {
        return Ok(false);
    };
    let header = decode_header(&lease.wire_header())
        .map_err(|_| ReadClose::Corrupt("invalid shared-memory header"))?;
    validate_inbound_header(header)?;
    let discard = queue.discard.clone();
    if header.ty == FrameType::Request && header.channel == 0 && header.len > MAX_CONTROL_BODY_LEN {
        lease
            .release()
            .map_err(|_| ReadClose::Corrupt("shared-memory completion failed"))?;
        let rejected = Ok(InboundEvent::Rejected(RejectedFrame { corr: header.corr }));
        let delivery = deliver(inbound, &discard, root, rejected);
        publish_while(rings, queue, publisher, capacity, held, delivery).await?;
        return Ok(true);
    }

    let deadline = Instant::now() + budget_wait;
    let charge = async {
        tokio::select! {
            biased;
            // An available budget charges before the lifecycle arms are polled, so a frame committed before read cancellation still drains; only a frame that must wait for budget yields to cancellation.
            // With no charge the declared body exceeds the ingress budget's capacity outright; no release can admit it.
            charge = ingress.charge(header.len) => charge.map(Some).ok_or(ReadClose::Overloaded),
            // Read cancellation stops only the read side: dropping `lease` discards the frame and `Ok(false)` lets the writer keep draining.
            () = read_cancel.cancelled() => Ok(None),
            // The endpoint loop observes `discard` and exits; the dropped lease discards the frame.
            () = discard.cancelled() => Ok(None),
            // The peer and transport are healthy; only the ingress budget is
            // saturated. Overloaded retires the generation without branding
            // it corrupt, so the admission charge releases cleanly.
            () = tokio::time::sleep_until(deadline) => Err(ReadClose::Overloaded),
        }
    };
    let Some(charge) = publish_while(rings, queue, publisher, capacity, held, charge).await? else {
        return Ok(false);
    };
    // The lease travels with the frame; the private copy happens where the request's work
    // ledgers can join it, and the block returns from there.
    let received = Ok(InboundEvent::Frame(InboundFrame::new(
        header, lease, charge,
    )));
    let delivery = deliver(inbound, &discard, root, received);
    publish_while(rings, queue, publisher, capacity, held, delivery).await?;
    Ok(true)
}

/// Runs `wait`, a wait of the receive side, to its end while the endpoint goes on publishing: it takes queued frames
/// while the publisher has room for them and pumps as the peer returns capacity. A ticket past its frame deadline and
/// the stall rule `held`, read behind each pump, end the wait and retire the generation from here as they do at the
/// endpoint's own park.
async fn publish_while<T>(
    rings: &DuplexRing,
    queue: &mut SenderQueue,
    publisher: &mut Publisher,
    capacity: &tokio::io::unix::AsyncFd<OwnedFd>,
    held: &mut Option<StallWatch>,
    wait: impl Future<Output = Result<T, ReadClose>>,
) -> Result<T, ReadClose> {
    tokio::pin!(wait);
    loop {
        // A blocked ticket parks on capacity readiness during `wait` too; otherwise a peer return
        // would publish nothing until its end.
        let capacity_armed = if publisher.has_pending() {
            match publisher.arm_capacity_wait(&rings.first) {
                Ok(true) => true,
                Ok(false) => {
                    publisher.pump_or_retire(&rings.first, held.as_ref())?;
                    continue;
                }
                Err(()) => return Err(ReadClose::Corrupt("shared-memory capacity wait failed")),
            }
        } else {
            false
        };
        let holding = holding_since(held.as_ref(), publisher);
        tokio::select! {
            biased;
            ended = &mut wait => return ended,
            queued = queue.recv(), if publisher.can_accept() => match queued {
                Some(queued) => publisher.push(queued),
                None => return Err(ReadClose::Cancelled),
            },
            ready = capacity.readable(), if capacity_armed => {
                let Ok(mut guard) = ready else {
                    return Err(ReadClose::Corrupt("shared-memory readiness failed"));
                };
                guard.clear_ready();
                if rings.first.complete_capacity_wait().is_err() {
                    return Err(ReadClose::Corrupt("shared-memory capacity wait failed"));
                }
            },
            () = tokio::time::sleep_until(publisher.earliest_deadline()), if publisher.has_pending() => {
                return Err(ReadClose::Corrupt("shared-memory publish failed"));
            }
            // The stall wake retires nothing itself: the pump below comes ahead of the rule.
            () = held_beside_waiters(held.as_mut(), holding) => {}
        }
        publisher.pump_or_retire(&rings.first, held.as_ref())?;
    }
}

/// Which pool inventory a queued frame draws from. Pure-header controls use the reserved
/// control class; `Error` and `StreamEnd` terminals that fit use the reserved terminal class;
/// everything else is ordinary data. A channel-0 `Request` is never a control here: the host
/// does not send one, and the classifier treats any `Request` as ordinary.
fn inventory_for(header: &EnvelopeHeader, body_len: usize, terminal_capacity: u64) -> Inventory {
    match header.ty {
        ty if ty.is_pure_header() && body_len == 0 => Inventory::Control,
        FrameType::Error | FrameType::StreamEnd if body_len as u64 <= terminal_capacity => {
            Inventory::Terminal
        }
        _ => Inventory::Ordinary,
    }
}

/// The rule that retires a connection holding the shared egress budget unread: its oldest
/// unwritten frame that holds bytes of `egress` (or, with its pending set full, its oldest frame of
/// any charge) has stood for `bound` while a wait beside it stands on `egress`, a charge of another
/// connection or the host's drain ([`ByteBudget::wait_to_drain`]).
pub(crate) struct HeldEgress {
    pub(crate) egress: ByteBudget,
    pub(crate) bound: Duration,
    /// How long a frame of this connection waits for bytes that all connections share, the egress
    /// budget's and the ingress budget's alike ([`crate::config::HostTiming::budget_wait`]).
    pub(crate) budget_wait: Duration,
}

/// [`HeldEgress`] as one writer watches it.
struct StallWatch {
    egress: ByteBudget,
    writer: u64,
    bound: Duration,
    begun: tokio::sync::watch::Receiver<()>,
}

/// Why a writer retires under [`HeldEgress`].
const HELD_EGRESS: &str = "shared-memory peer held the egress budget unread";

/// What the host's log says of that retirement. It names no connection and nothing of its frames.
const HELD_EGRESS_LINE: &str = "eidnara-host: closed a connection that left answers unread past the stall bound while another answer or the host's stop waited";

impl StallWatch {
    /// Whether the frame that entered the pending set at `oldest` has stood for the bound while
    /// a wait beside this writer stands.
    fn due(&self, oldest: Option<StdInstant>) -> bool {
        oldest.is_some_and(|oldest| oldest.elapsed() >= self.bound)
            && self.egress.waits_beside(self.writer)
    }
}

/// When the oldest of `publisher`'s unwritten frames that hold egress bytes entered its pending set
/// (or, with
/// its pending set full, the oldest of any charge); `None` without a watch or such a frame. A
/// frame charged to no budget or to the terminal reserve frees nothing for a waiter, so with room
/// in the pending set it is never held against its writer.
fn holding_since(held: Option<&StallWatch>, publisher: &Publisher) -> Option<StdInstant> {
    held.and_then(|held| publisher.oldest_drawing_on(&held.egress))
}

/// Resolves once [`StallWatch::due`] holds: at the bound of the frame that entered the pending set
/// at `oldest` while a wait beside this writer stands, or when such a wait begins later. Pending
/// without a watch or a frame.
async fn held_beside_waiters(held: Option<&mut StallWatch>, oldest: Option<StdInstant>) {
    let (Some(held), Some(oldest)) = (held, oldest) else {
        return std::future::pending().await;
    };
    tokio::time::sleep_until(Instant::from_std(oldest) + held.bound).await;
    loop {
        // Marked seen before the read, so a wait recorded after the read wakes `changed`.
        held.begun.borrow_and_update();
        if held.egress.waits_beside(held.writer) {
            return;
        }
        if held.begun.changed().await.is_err() {
            // Cannot run: `held.egress` owns the notifier's sender, so it outlives this wait.
            return std::future::pending().await;
        }
    }
}

/// One admitted frame the endpoint has not yet published.
struct PendingFrame {
    frame: OutboundFrame,
    header: Option<EnvelopeHeader>,
    inventory: Inventory,
    /// Body length the reservation is sized for; with `inventory`, the bound a capacity wait
    /// re-checks before parking.
    body_len: usize,
    /// Publication must complete before this instant or the generation retires.
    deadline: StdInstant,
}

impl PendingFrame {
    /// The request stream this frame belongs to, for the data-before-terminal rule. Pure-header
    /// controls carry host correlations from their own namespace and are never a stream
    /// prefix, so a `Ping` sharing a number with a consumer request does not hold its
    /// terminal back.
    fn stream_key(&self) -> Option<(u16, u64)> {
        self.header
            .filter(|header| !header.ty.is_pure_header())
            .map(|header| (header.channel, header.corr))
    }
}

/// The endpoint's single publication owner. Frames enter in admission order; ordinary frames
/// publish in that order, and while the head is blocked on ordinary capacity, eligible reserved
/// frames behind it publish from their own inventories: pure-header controls always, and a
/// terminal only when no earlier pending frame shares its `(channel, corr)`, so a terminal never
/// skips its own stream prefix. `Goodbye` is not eligible: it follows every admitted frame.
/// Every attempt is nonblocking; the owner parks on capacity readiness between attempts.
struct Publisher {
    pending: VecDeque<PendingFrame>,
    /// Frames the owner may hold unpublished at once. Together with the admission queue this
    /// bounds every unpublished ticket to twice the configured queue depth.
    capacity: usize,
    frame_deadline: Duration,
    terminal_capacity: u64,
    hook: Option<PublishHook>,
    direct_serialize_failures: Arc<AtomicU64>,
    /// Terminal credit held per block until the block physically returns.
    credits: Vec<Option<tokio::sync::OwnedSemaphorePermit>>,
}

impl Publisher {
    fn new(
        ring: &Ring,
        capacity: usize,
        frame_deadline: Duration,
        observers: PublishObservers,
    ) -> Self {
        let geometry = ring.geometry();
        let mut credits = Vec::with_capacity(geometry.block_count() as usize);
        credits.resize_with(geometry.block_count() as usize, || None);
        Self {
            pending: VecDeque::new(),
            capacity: capacity.max(1),
            frame_deadline,
            terminal_capacity: geometry
                .class(shm_transport::pool::BlockClass::Terminal)
                .body_capacity(),
            hook: observers.hook,
            direct_serialize_failures: observers.direct_serialize_failures,
            credits,
        }
    }

    fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Inventory and bound of the head frame, which `pump` left pending only because its
    /// reservation was exhausted; a capacity wait arms against this reservation.
    fn blocked_head(&self) -> Option<(Inventory, usize)> {
        self.pending
            .front()
            .map(|pending| (pending.inventory, pending.body_len))
    }

    /// Arms the capacity doorbell for the blocked head. `Ok(true)` means the caller should park
    /// on capacity readiness; `Ok(false)` means nothing is blocked or capacity moved, so the
    /// caller pumps again instead. `Err` is a ring failure the caller retires on.
    ///
    /// The ring re-checks only the head's reservation when it arms. A reserved frame behind the
    /// head draws from its own inventory, so a return of that inventory before the arm bumps
    /// the generation without a token and the head's check cannot see it. One pump after the
    /// arm publishes such a frame; when it does, the arm is undone and the caller loops.
    fn arm_capacity_wait(&mut self, ring: &Ring) -> Result<bool, ()> {
        let Some((inventory, bound)) = self.blocked_head() else {
            return Ok(false);
        };
        if !ring.arm_capacity_wait(inventory, bound).map_err(|_| ())? {
            return Ok(false);
        }
        let before = self.pending.len();
        self.pump(ring)?;
        if self.pending.len() == before {
            return Ok(true);
        }
        ring.complete_capacity_wait().map_err(|_| ())?;
        Ok(false)
    }

    /// Whether another admitted frame may move from the queue into the owner's pending set.
    fn can_accept(&self) -> bool {
        self.pending.len() < self.capacity
    }

    /// When the oldest pending frame whose charge holds bytes of `budget` entered the pending set,
    /// by the clock it carries: the peer's taking the head does not start that clock again for the
    /// frames behind it.
    /// Pending frames stand in admission order, so the first that draws on `budget` is the oldest.
    /// A full publisher counts its oldest frame of any charge, since frames queued behind it can
    /// hold bytes of `budget` it cannot see.
    fn oldest_drawing_on(&self, budget: &ByteBudget) -> Option<StdInstant> {
        let mut pending = self.pending.iter();
        if self.can_accept() {
            pending.find(|pending| pending.frame.charge.draws_on(budget))
        } else {
            pending.next()
        }
        .and_then(|pending| pending.deadline.checked_sub(self.frame_deadline))
    }

    fn earliest_deadline(&self) -> Instant {
        let earliest = self
            .pending
            .iter()
            .map(|pending| pending.deadline)
            .min()
            .unwrap_or_else(StdInstant::now);
        Instant::from_std(earliest)
    }

    fn push(&mut self, frame: OutboundFrame) {
        let header = match &frame.direct {
            Some(direct) => decode_header(&direct.header()).ok(),
            None => frame
                .bytes
                .get(..crate::wire::HEADER_LEN)
                .and_then(|header| header.try_into().ok())
                .and_then(|header: [u8; crate::wire::HEADER_LEN]| decode_header(&header).ok()),
        };
        let body_len = match &frame.direct {
            Some(direct) => direct.body_len(),
            None => frame
                .bytes
                .len()
                .saturating_sub(crate::wire::HEADER_LEN)
                .saturating_add(frame.tail.len()),
        };
        let inventory = header.as_ref().map_or(Inventory::Ordinary, |header| {
            inventory_for(header, body_len, self.terminal_capacity)
        });
        self.pending.push_back(PendingFrame {
            frame,
            header,
            inventory,
            body_len,
            deadline: StdInstant::now() + self.frame_deadline,
        });
    }

    /// Settles returned blocks, then publishes everything eligible. `Err` means a frame failed
    /// for a reason a retry cannot clear or outlived its deadline; the caller retires the
    /// generation. Publication failure after commit is reported the same way.
    fn pump(&mut self, ring: &Ring) -> Result<(), ()> {
        let credits = &mut self.credits;
        ring.take_reclaimed(|block| {
            if let Some(slot) = credits.get_mut(block as usize) {
                // The credit follows the block: it is released here, at the physical return.
                *slot = None;
            }
        })
        .map_err(|_| ())?;
        let now = StdInstant::now();
        if self.pending.iter().any(|pending| pending.deadline <= now) {
            return Err(());
        }
        let mut index = 0;
        let mut head_blocked = false;
        while index < self.pending.len() {
            let pending = &self.pending[index];
            let eligible = if index == 0 {
                true
            } else if head_blocked {
                match pending.inventory {
                    Inventory::Control => pending
                        .header
                        .is_some_and(|header| header.ty != FrameType::Goodbye),
                    Inventory::Terminal => {
                        let key = pending.stream_key();
                        !self
                            .pending
                            .iter()
                            .take(index)
                            .any(|earlier| earlier.stream_key() == key)
                    }
                    Inventory::Ordinary => false,
                }
            } else {
                // The head published; the next frame is the new head.
                true
            };
            if !eligible {
                index += 1;
                continue;
            }
            match self.try_publish(ring, index)? {
                true => {
                    // Removed at `index`; the same index now names the next frame.
                    if index == 0 {
                        head_blocked = false;
                    }
                }
                false => {
                    if index == 0 {
                        head_blocked = true;
                    }
                    index += 1;
                }
            }
        }
        Ok(())
    }

    /// Pumps, then reads the stall rule `held` on what is left, so that a frame is never held against a peer that has
    /// returned a block for it. The one place that reads a writer's retirement under the rule and reports it; the caller
    /// retires the generation with the close in `Err`.
    fn pump_or_retire(&mut self, ring: &Ring, held: Option<&StallWatch>) -> Result<(), ReadClose> {
        self.pump(ring)
            .map_err(|()| ReadClose::Corrupt("shared-memory publish failed"))?;
        if held.is_some_and(|watch| watch.due(self.oldest_drawing_on(&watch.egress))) {
            crate::reportln!("{HELD_EGRESS_LINE}");
            return Err(ReadClose::Corrupt(HELD_EGRESS));
        }
        Ok(())
    }

    /// Publishes the pending frame at `index` if its inventory has capacity. `Ok(false)` leaves
    /// the frame pending.
    fn try_publish(&mut self, ring: &Ring, index: usize) -> Result<bool, ()> {
        let (inventory, deadline) = {
            let pending = &self.pending[index];
            (pending.inventory, pending.deadline)
        };
        let frame = &self.pending[index].frame;
        let (header, body_len): ([u8; crate::wire::HEADER_LEN], usize) = match &frame.direct {
            Some(direct) => (direct.header(), direct.body_len()),
            None => {
                let (header, first_body) = frame
                    .bytes
                    .split_at_checked(crate::wire::HEADER_LEN)
                    .ok_or(())?;
                (
                    header.try_into().map_err(|_| ())?,
                    first_body.len().checked_add(frame.tail.len()).ok_or(())?,
                )
            }
        };
        let reservation = match ring.try_reserve_in(inventory, body_len, header) {
            Ok(reservation) => reservation,
            Err(ProducerError::Exhausted) => return Ok(false),
            Err(_) => return Err(()),
        };
        let block = reservation.block();
        let PendingFrame {
            frame,
            header: decoded,
            ..
        } = self.pending.remove(index).ok_or(())?;
        let OutboundFrame {
            bytes,
            tail,
            direct,
            charge,
            written,
            credit,
        } = frame;
        let failures = &self.direct_serialize_failures;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match direct {
            Some(direct) => {
                publish_direct(reservation, direct, body_len, deadline).map_err(|failure| {
                    if failure == DirectFailure::Body {
                        failures.fetch_add(1, Ordering::Relaxed);
                    }
                })
            }
            None => publish_owned(reservation, &bytes, &tail, body_len, deadline),
        }));
        if !matches!(result, Ok(Ok(()))) {
            return Err(());
        }
        if let Some(slot) = self.credits.get_mut(block as usize) {
            *slot = credit;
        }
        if let (Some(hook), Some(header)) = (self.hook.as_ref(), decoded) {
            hook(header.ty, header.channel, header.epoch, header.corr);
        }
        if let Some(written) = written {
            written(Instant::now());
        }
        drop(charge);
        Ok(true)
    }
}

/// Why a direct frame did not publish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DirectFailure {
    /// The serializer returned an error, panicked, or wrote other than the declared length.
    Body,
    /// The body was written whole and the commit was refused, as past the frame deadline.
    Commit,
}

fn publish_direct(
    mut reservation: ProducerReservation<'_>,
    direct: DirectFrame,
    body_len: usize,
    deadline: StdInstant,
) -> Result<(), DirectFailure> {
    let mut writer = ReservationWriter {
        reservation: &mut reservation,
        written: 0,
    };
    let serialized = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::panic_boundary::redact_sync(|| direct.serialize(&mut writer))
    }));
    if !matches!(serialized, Ok(Ok(()))) || writer.written != body_len {
        return Err(DirectFailure::Body);
    }
    commit_before(reservation, body_len, deadline).map_err(|()| DirectFailure::Commit)
}

fn publish_owned(
    mut reservation: ProducerReservation<'_>,
    bytes: &[u8],
    tail: &[u8],
    body_len: usize,
    deadline: StdInstant,
) -> Result<(), ()> {
    let (_, first_body) = bytes.split_at_checked(crate::wire::HEADER_LEN).ok_or(())?;
    reservation.write(first_body).map_err(|_| ())?;
    reservation.write(tail).map_err(|_| ())?;
    commit_before(reservation, body_len, deadline)
}

// Serialization runs after the reservation is taken, so the deadline is re-checked at commit; dropping an uncommitted reservation aborts it.
fn commit_before(
    reservation: ProducerReservation<'_>,
    body_len: usize,
    deadline: StdInstant,
) -> Result<(), ()> {
    if StdInstant::now() >= deadline {
        return Err(());
    }
    reservation.commit(body_len).map_err(|_| ())?;
    Ok(())
}

struct ReservationWriter<'reservation, 'ring> {
    reservation: &'reservation mut ProducerReservation<'ring>,
    /// Bytes the reservation accepted, compared with the declared length after serialization.
    written: usize,
}

impl io::Write for ReservationWriter<'_, '_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.reservation.write(bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::WriteZero,
                "shared-memory reservation exhausted",
            )
        })?;
        self.written += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Thread-confined peer endpoint: the managed Rust client's bridge and the integration tests
/// attach through it.
pub struct RingClientEndpoint {
    /// Peer-to-host producer direction.
    pub to_host: Ring,
    /// Host-to-peer consumer direction.
    pub from_host: Ring,
}

impl RingClientEndpoint {
    /// Attaches a descriptor and its setup-socket file descriptors.
    pub fn attach_with_descriptors(
        descriptor: &serde_json::Value,
        descriptors: [OwnedFd; RING_DESCRIPTOR_COUNT],
    ) -> Result<Self, RingClientError> {
        let descriptor: WireDescriptor =
            serde_json::from_value(descriptor.clone()).map_err(|_| RingClientError)?;
        if descriptor.profile != RING_PROFILE {
            return Err(RingClientError);
        }
        let [
            from_mapping,
            from_data,
            from_capacity,
            to_mapping,
            to_data,
            to_capacity,
        ] = descriptors;
        let from_host_grant = decode_grant(&descriptor.host_to_peer_grant)?;
        let to_host_grant = decode_grant(&descriptor.peer_to_host_grant)?;
        let expected = ring_profile();
        if from_host_grant.geometry() != to_host_grant.geometry()
            || from_host_grant.geometry() != expected.geometry()
            || from_host_grant.lane() != HOST_TO_PEER_LANE
            || to_host_grant.lane() != PEER_TO_HOST_LANE
        {
            return Err(RingClientError);
        }
        let from_host = Ring::attach([from_mapping, from_data, from_capacity], from_host_grant)
            .map_err(|_| RingClientError)?;
        let to_host = Ring::attach([to_mapping, to_data, to_capacity], to_host_grant)
            .map_err(|_| RingClientError)?;
        // Setup attaches only fresh pools: a pool with traffic already in flight was not created
        // for this activation.
        if !from_host.is_fresh() || !to_host.is_fresh() {
            return Err(RingClientError);
        }
        Ok(Self { to_host, from_host })
    }

    /// Parks on the capacity doorbell until the frame's inventory has room or `deadline`
    /// passes, then publishes. The inventory follows the frame exactly as in
    /// [`Self::try_send_bounded`].
    pub fn send(
        &self,
        header: EnvelopeHeader,
        body: &[u8],
        deadline: StdInstant,
    ) -> Result<(), SendFailure> {
        let inventory = self.inventory_for_frame(&header, body.len());
        let reservation = self
            .to_host
            .reserve_until_in(inventory, body.len(), header.encode(), deadline)
            .map_err(|error| match error {
                ProducerError::Deadline => SendFailure::Deadline,
                _ => SendFailure::Unreserved,
            })?;
        self.publish(reservation, body, deadline)
    }

    /// Publishes one frame without waiting for capacity. The inventory follows the frame:
    /// pure-header controls take the control reserve, terminals that fit take the terminal
    /// reserve, everything else is ordinary. `Ok(TrySend::Exhausted)` means the inventory has
    /// no block or descriptor headroom right now and nothing was charged; the caller parks on
    /// the capacity doorbell (`to_host.arm_capacity_wait`) and retries. A frame whose deadline
    /// has passed is refused before commit and publishes nothing.
    pub fn try_send_bounded(
        &self,
        header: EnvelopeHeader,
        body: &[u8],
        frame_deadline: StdInstant,
    ) -> Result<TrySend, SendFailure> {
        let inventory = self.inventory_for_frame(&header, body.len());
        if StdInstant::now() >= frame_deadline {
            return Err(SendFailure::Deadline);
        }
        let reservation = match self
            .to_host
            .try_reserve_in(inventory, body.len(), header.encode())
        {
            Ok(reservation) => reservation,
            Err(ProducerError::Exhausted) => return Ok(TrySend::Exhausted),
            Err(_) => return Err(SendFailure::Unreserved),
        };
        self.publish(reservation, body, frame_deadline)
            .map(|()| TrySend::Published)
    }

    pub(crate) fn inventory_for_frame(
        &self,
        header: &EnvelopeHeader,
        body_len: usize,
    ) -> Inventory {
        let terminal_capacity = self
            .to_host
            .geometry()
            .class(shm_transport::pool::BlockClass::Terminal)
            .body_capacity();
        inventory_for(header, body_len, terminal_capacity)
    }

    /// The body copy runs after reservation, so `publish` re-checks `frame_deadline` before
    /// `commit`; dropping an uncommitted reservation publishes nothing.
    fn publish(
        &self,
        mut reservation: ProducerReservation<'_>,
        body: &[u8],
        frame_deadline: StdInstant,
    ) -> Result<(), SendFailure> {
        // A failed `write` aborts the reservation, so nothing was published.
        reservation
            .write(body)
            .map_err(|_| SendFailure::Unreserved)?;
        if StdInstant::now() >= frame_deadline {
            return Err(SendFailure::Deadline);
        }
        // `commit` aborts on a quarantined ring without publishing, but its error does not say
        // whether the quarantine was seen before or after publication. Checking here first
        // classifies the common pre-commit case as zero-byte; only a quarantine that lands
        // between this check and `commit` stays ambiguous.
        if self.to_host.is_quarantined() {
            return Err(SendFailure::Unreserved);
        }
        reservation
            .commit(body.len())
            .map_err(|_| SendFailure::Reserved)?;
        Ok(())
    }

    pub fn try_recv(&self) -> Result<Option<(EnvelopeHeader, Vec<u8>)>, RingClientError> {
        self.try_recv_with(|_| Some(()))
            .map(|frame| frame.map(|(header, body, ())| (header, body)))
    }

    pub(crate) fn try_recv_with<T>(
        &self,
        charge: impl FnOnce(usize) -> Option<T>,
    ) -> Result<Option<(EnvelopeHeader, Vec<u8>, T)>, RingClientError> {
        let Some(lease) = self.from_host.try_receive().map_err(|_| RingClientError)? else {
            return Ok(None);
        };
        let header = decode_header(&lease.wire_header()).map_err(|_| RingClientError)?;
        let Some(charge) = charge(lease.len()) else {
            lease.release().map_err(|_| RingClientError)?;
            return Err(RingClientError);
        };
        let body = lease.to_vec().map_err(|_| RingClientError)?;
        lease.release().map_err(|_| RingClientError)?;
        Ok(Some((header, body, charge)))
    }
}

fn decode_grant(grant: &str) -> Result<PoolGrant, RingClientError> {
    PoolGrant::decode(decode_hex(grant)?).map_err(|_| RingClientError)
}

fn decode_hex<const N: usize>(text: &str) -> Result<[u8; N], RingClientError> {
    let text = text.as_bytes();
    if text.len() != N * 2 {
        return Err(RingClientError);
    }
    fn nibble(byte: u8) -> Result<u8, RingClientError> {
        match byte {
            b'0'..=b'9' => Ok(byte - b'0'),
            b'a'..=b'f' => Ok(byte - b'a' + 10),
            _ => Err(RingClientError),
        }
    }
    let mut bytes = [0u8; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = nibble(text[index * 2])? << 4 | nibble(text[index * 2 + 1])?;
    }
    Ok(bytes)
}

/// Redacted test-peer attachment or I/O failure.
#[derive(Clone, Copy)]
pub struct RingClientError;

/// Outcome of a nonblocking publication attempt that did not fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrySend {
    /// The frame is committed and visible to the host.
    Published,
    /// The frame's inventory had no free block or descriptor headroom; nothing was charged.
    Exhausted,
}

/// The stage at which [`RingClientEndpoint::send`] failed.
///
/// A frame that never obtained a reservation wrote zero bytes; after reservation, the host's view is unknown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendFailure {
    /// The ring stayed full until the reservation deadline, or the frame deadline passed before commit; no bytes were published and a later attempt can succeed.
    Deadline,
    /// The frame was aborted before publication for a reason a retry cannot clear, such as a quarantined ring or a body that does not fit its reservation; no bytes were published.
    Unreserved,
    /// `commit` failed and may have published the frame.
    Reserved,
}

impl fmt::Debug for RingClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RingClientError(<redacted>)")
    }
}

impl fmt::Display for RingClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("shared-memory peer operation failed")
    }
}

impl std::error::Error for RingClientError {}

#[cfg(test)]
impl RingClientEndpoint {
    /// Returns an error if no frame arrives before `timeout`.
    pub(crate) fn recv(
        &self,
        timeout: Duration,
    ) -> Result<(EnvelopeHeader, Vec<u8>), RingClientError> {
        let deadline = StdInstant::now() + timeout;
        loop {
            if let Some(frame) = self.try_recv()? {
                return Ok(frame);
            }
            if !self
                .from_host
                .wait_for_data(deadline)
                .map_err(|_| RingClientError)?
            {
                return Err(RingClientError);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wire::{Flags, Priority};

    /// The backing charge settles after `io` completes, once the peer-release wait ends.
    /// Blocks until the endpoint thread has settled its backing after `io` completed: the
    /// thread waits for doorbell end-of-file before refunding or quarantining, so accounting
    /// and the backing registry lag `io` by up to `PEER_RELEASE_GRACE`.
    fn wait_until(settled: impl Fn() -> bool) {
        let deadline = StdInstant::now() + Duration::from_secs(5);
        while !settled() && StdInstant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    async fn settled_accounting(
        transport: &RingTransport,
        settled: impl Fn(&shm_transport::profile::AccountingSnapshot) -> bool,
    ) -> shm_transport::profile::AccountingSnapshot {
        let deadline = StdInstant::now() + Duration::from_secs(5);
        loop {
            let snapshot = transport.accounting().unwrap();
            if settled(&snapshot) || StdInstant::now() >= deadline {
                return snapshot;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    struct TestCharge {
        used: Arc<std::sync::atomic::AtomicUsize>,
        bytes: usize,
    }

    impl Drop for TestCharge {
        fn drop(&mut self) {
            self.used.fetch_sub(self.bytes, Ordering::SeqCst);
        }
    }

    #[test]
    fn production_profile_affords_thirty_two_connections_under_the_byte_ceiling() {
        let one = per_connection_limits();
        assert_eq!(one.mapping_bytes, 2 * 95_825_920);
        assert_eq!(one.ledger_bytes, 2 * 187 * 44);
        assert_eq!(MAX_RING_COMMITTED_BYTES, 6_710_886_400);
        assert_eq!(affordable_connections(), 35);
        let limits = crate::config::HostLimits::default();
        let kept = (limits.own_connections, limits.command_connections);
        assert_eq!((limits.max_connections, kept), (32, (1, 2)));
        assert_eq!(limits.connections_of_one_holder(), 16);
    }

    #[test]
    fn process_limits_reject_counts_above_the_committed_byte_ceiling() {
        let affordable = affordable_connections();
        let one = per_connection_limits();
        assert_eq!(
            affordable,
            MAX_RING_COMMITTED_BYTES / (one.mapping_bytes + one.ledger_bytes),
            "affordable count is the byte ceiling divided by one connection's complete charge"
        );
        assert!(affordable >= 1);
        let exact = process_limits(usize::try_from(affordable).unwrap()).expect("affordable");
        assert_eq!(exact.mapping_bytes, one.mapping_bytes * affordable);
        assert_eq!(exact.ledger_bytes, one.ledger_bytes * affordable);
        assert_eq!(exact.wake_handles, one.wake_handles * affordable);
        assert_eq!(
            process_limits(usize::try_from(affordable + 1).unwrap()),
            Err(ProcessLimitsError::ExceedsCommittedBytes {
                requested: affordable + 1,
                affordable,
            }),
            "one connection above the ceiling is rejected, not clamped"
        );
        assert_eq!(
            process_limits(0).expect("zero rounds up to one ring"),
            process_limits(1).expect("one ring")
        );
    }

    #[test]
    fn shared_memory_workers_have_no_periodic_polling() {
        let endpoint = include_str!("ring_transport.rs");
        let client = include_str!("client.rs");
        let micro_poll = concat!("Duration::from_micros(", "50)");
        assert!(!endpoint.contains(micro_poll));
        assert!(!client.contains(micro_poll));
        assert!(!endpoint.contains(concat!("POLL_", "INTERVAL")));
        // The client bridge parks on the capacity doorbell; it neither slices a blocking
        // reservation nor retries on a timer.
        assert!(!client.contains(concat!("BRIDGE_RESERVE", "_SLICE")));
        assert!(!client.contains(concat!("reserve_", "until")));
        assert!(!client.contains(concat!(".send_", "bounded(")));
    }

    #[tokio::test]
    async fn finish_wakes_after_read_cancellation_with_unread_peer_data() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            read_cancel,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);

        read_cancel.cancel();
        assert!(matches!(receiver.recv().await, Err(ReadClose::Cancelled)));
        peer.send(
            EnvelopeHeader {
                len: 0,
                ty: FrameType::Goodbye,
                flags: crate::wire::pure_header_flags(),
                channel: 0,
                epoch: 0,
                corr: 0,
            },
            &[],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes late Goodbye");
        sender.finish();

        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("finished endpoint wakes despite unread peer data")
            .expect("endpoint task joins");
    }

    /// Kernel thread ids of live endpoint threads. `comm` truncates names to 15 bytes.
    fn endpoint_thread_ids() -> std::collections::BTreeSet<u32> {
        std::fs::read_dir("/proc/self/task")
            .expect("task directory")
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let tid: u32 = entry.file_name().to_str()?.parse().ok()?;
                let comm = std::fs::read_to_string(entry.path().join("comm")).ok()?;
                comm.trim()
                    .starts_with(&"host-shm-endpoint"[..15])
                    .then_some(tid)
            })
            .collect()
    }

    /// User plus system clock ticks consumed by `threads`, from `/proc/self/task/<tid>/stat`
    /// fields 14 and 15.
    fn cpu_ticks(threads: &std::collections::BTreeSet<u32>) -> u64 {
        threads
            .iter()
            .map(|tid| {
                let stat = std::fs::read_to_string(format!("/proc/self/task/{tid}/stat"))
                    .unwrap_or_default();
                let after_comm = stat.rsplit_once(')').map_or("", |(_, rest)| rest);
                let fields: Vec<&str> = after_comm.split_whitespace().collect();
                let tick = |index: usize| -> u64 {
                    fields.get(index).and_then(|v| v.parse().ok()).unwrap_or(0)
                };
                tick(11) + tick(12)
            })
            .sum()
    }

    /// A finishing endpoint whose head is blocked on peer capacity parks on capacity
    /// readiness instead of re-running the publisher until the peer drains or the frame
    /// deadline passes.
    #[tokio::test]
    async fn a_finishing_endpoint_with_a_blocked_head_parks_instead_of_spinning() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let before = endpoint_thread_ids();
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            receiver: _receiver,
            io,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(5))
            .expect("ring prepares");
        let endpoint_threads: std::collections::BTreeSet<u32> =
            endpoint_thread_ids().difference(&before).copied().collect();
        assert!(
            !endpoint_threads.is_empty(),
            "the endpoint thread is visible"
        );
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);

        // The peer holds every block of the smallest ordinary class. Receiving as frames land
        // keeps the sender queue and the ordinary descriptors from filling first.
        let count = ring_profile()
            .geometry()
            .class(shm_transport::pool::BlockClass::Ordinary(0))
            .count as usize;
        let mut held = Vec::with_capacity(count);
        for corr in 0..count as u64 {
            sender
                .send(frame(FrameType::StreamData, 7, corr, b"fill"))
                .await
                .expect("fill frame admits");
            while let Some(lease) = peer.from_host.try_receive().expect("peer receives") {
                held.push(lease);
            }
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        while held.len() < count {
            assert!(
                tokio::time::Instant::now() < deadline,
                "fill frames publish"
            );
            match peer.from_host.try_receive().expect("peer receives") {
                Some(lease) => held.push(lease),
                None => tokio::time::sleep(Duration::from_millis(1)).await,
            }
        }
        // One more ordinary frame blocks at the head; Goodbye waits behind it.
        sender
            .send(frame(FrameType::StreamData, 7, 99, b"blocked"))
            .await
            .expect("blocked frame admits");
        sender
            .send(frame(FrameType::Goodbye, 0, 0, &[]))
            .await
            .expect("goodbye admits");
        sender.finish();
        tokio::time::sleep(Duration::from_millis(50)).await;

        let ticks_before = cpu_ticks(&endpoint_threads);
        tokio::time::sleep(Duration::from_millis(500)).await;
        let ticks = cpu_ticks(&endpoint_threads) - ticks_before;
        assert!(
            ticks < 10,
            "a finishing endpoint blocked on peer capacity used {ticks} clock ticks in 500ms"
        );

        // Returning the held blocks lets the head and then Goodbye publish; the endpoint exits.
        drop(held);
        tokio::time::timeout(Duration::from_secs(2), io)
            .await
            .expect("endpoint exits once the peer returns capacity")
            .expect("endpoint task joins");
        let (head, _) = peer.try_recv().unwrap().expect("blocked head published");
        assert_eq!((head.ty, head.corr), (FrameType::StreamData, 99));
        let (goodbye, _) = peer.try_recv().unwrap().expect("goodbye published");
        assert_eq!(goodbye.ty, FrameType::Goodbye);
    }

    /// The writer queue depth of [`writer_held_by_its_peer`]: its pending set holds this many
    /// frames, and as many again queue behind.
    const HELD_QUEUE_FRAMES: usize = 8;

    /// A writer under [`HeldEgress`] with `bound` and `frame_deadline`, whose peer holds every
    /// block of the smallest ordinary class and then `behind` more frames wait unwritten in the
    /// publisher, admitted together, each holding one byte of the egress budget when `charged`
    /// and else one byte of another budget, as a terminal's charge on the terminal reserve does.
    /// Returns the prepared ring, the peer, its held leases, the egress budget with every byte
    /// charged, and the instant the frames behind were sent.
    async fn writer_held_by_its_peer(
        transport: &RingTransport,
        bound: Duration,
        behind: u64,
        charged: bool,
        ingress: ByteBudget,
        frame_deadline: Duration,
    ) -> (
        PreparedRing,
        RingClientEndpoint,
        Vec<shm_transport::lease::PayloadLease>,
        (ByteBudget, crate::wire::ByteCharge),
        tokio::time::Instant,
    ) {
        let egress = ByteBudget::new(16);
        let spared = if charged { behind as usize } else { 0 };
        let spent = egress
            .try_charge(16 - spared)
            .expect("the whole budget is free");
        let held = HeldEgress {
            egress: egress.clone(),
            bound,
            budget_wait: frame_deadline,
        };
        let prepared = transport
            .prepare_held(
                ingress,
                HELD_QUEUE_FRAMES,
                frame_deadline,
                Some(held),
                StdInstant::now(),
                Places::Clients,
            )
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(
            &prepared.descriptor,
            prepared
                .descriptors
                .each_ref()
                .map(|fd| fd.try_clone().expect("descriptor duplicates")),
        )
        .expect("peer attaches");
        let count = ring_profile()
            .geometry()
            .class(shm_transport::pool::BlockClass::Ordinary(0))
            .count as usize;
        let mut leases = Vec::with_capacity(count);
        for corr in 0..count as u64 {
            prepared
                .sender
                .send(frame(FrameType::StreamData, 7, corr, b"fill"))
                .await
                .expect("fill frame admits");
            while let Some(lease) = peer.from_host.try_receive().expect("peer receives") {
                leases.push(lease);
            }
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        while leases.len() < count {
            assert!(
                tokio::time::Instant::now() < deadline,
                "fill frames publish"
            );
            match peer.from_host.try_receive().expect("peer receives") {
                Some(lease) => leases.push(lease),
                None => tokio::time::sleep(Duration::from_millis(1)).await,
            }
        }
        let sent = tokio::time::Instant::now();
        let terminal = ByteBudget::new(16);
        for corr in 0..behind {
            let mut held = frame(FrameType::StreamData, 7, 100 + corr, b"held");
            held.charge = if charged { &egress } else { &terminal }
                .try_charge(1)
                .expect("a byte for the frame");
            prepared.sender.send(held).await.expect("held frame admits");
        }
        (prepared, peer, leases, (egress, spent), sent)
    }

    /// The peer takes one frame in each `period`, returning a block so that the next frame lands,
    /// until the writer closes: the close and the count of frames taken, or `None` past `within`.
    async fn closed_beside_a_reader_of_one_frame_in_each_period(
        receiver: &mut ShmReceiver,
        peer: &RingClientEndpoint,
        leases: &mut Vec<shm_transport::lease::PayloadLease>,
        period: Duration,
        within: Duration,
    ) -> Option<(Result<InboundEvent, ReadClose>, usize)> {
        let mut taken = 0;
        tokio::time::timeout(within, async {
            loop {
                tokio::select! {
                    closed = receiver.recv() => break (closed, taken),
                    () = tokio::time::sleep(period) => {
                        drop(leases.pop());
                        let landed = tokio::time::Instant::now() + period;
                        while tokio::time::Instant::now() < landed {
                            if let Some(lease) = peer.from_host.try_receive().expect("peer receives") {
                                leases.push(lease);
                                taken += 1;
                                break;
                            }
                            tokio::time::sleep(Duration::from_millis(1)).await;
                        }
                    }
                }
            }
        })
        .await
        .ok()
    }

    /// E1, E2: a writer whose oldest unwritten frame has stood for the stall bound while a
    /// charge of another connection waits is retired then, and not before; a frame taken later
    /// does not set its clock. A rule that retired at the frame deadline alone, at once, or by
    /// the newest frame's age fails here.
    #[tokio::test]
    async fn a_writer_retires_at_the_stall_bound_while_another_connection_waits() {
        let bound = Duration::from_secs(1);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, _peer, _leases, (egress, mut spent), sent) = writer_held_by_its_peer(
            &transport,
            bound,
            1,
            true,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, other).await }
        });
        tokio::time::sleep(Duration::from_millis(600)).await;
        let mut later = frame(FrameType::StreamData, 7, 200, b"later");
        later.charge = spent.split(1).expect("a byte for the later frame");
        sender.send(later).await.expect("later frame admits");
        let closed = tokio::time::timeout(Duration::from_secs(5), receiver.recv())
            .await
            .expect("the holder is retired well before the frame deadline");
        let at = sent.elapsed();
        assert!(
            matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))),
            "the writer retires under the stall rule"
        );
        assert!(
            at >= bound,
            "retired after {at:?}, before the bound {bound:?}"
        );
        assert!(
            at < bound + Duration::from_millis(500),
            "retired {at:?} behind its oldest frame, past the bound and its margin"
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
        // The endpoint hands over the close before it marks the writer retired; its end is
        // behind both.
        assert!(sender.is_retired());
    }

    /// E2: the stall rule counts only another connection's wait. A writer behind which its own
    /// connection's answer waits keeps its frame deadline; a rule that counted every wait
    /// retires it here.
    #[tokio::test]
    async fn a_writer_is_not_retired_for_its_own_connections_wait() {
        let bound = Duration::from_millis(200);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, _peer, _leases, (egress, _spent), _sent) = writer_held_by_its_peer(
            &transport,
            bound,
            1,
            true,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            root,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        let own = sender.id();
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, own).await }
        });
        assert!(
            tokio::time::timeout(bound * 4, receiver.recv())
                .await
                .is_err(),
            "a writer is not retired for the wait of its own connection"
        );
        assert!(!sender.is_retired());
        waiter.abort();
        root.cancel();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// E2: with no charge waiting the stall rule does not fire, so a writer behind which nobody
    /// waits keeps its frame deadline; and a wait of another connection that begins after the
    /// bound wakes the parked writer, which then retires at once. A retirement with nobody
    /// waiting fails the first half; a writer that reads the waits only on its own clock fails
    /// the second.
    #[tokio::test]
    async fn a_writer_with_no_wait_behind_it_keeps_its_frame_deadline_until_a_wait_begins() {
        let bound = Duration::from_secs(1);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, _peer, _leases, (egress, _spent), _sent) = writer_held_by_its_peer(
            &transport,
            bound,
            1,
            true,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        assert!(
            tokio::time::timeout(bound + Duration::from_millis(200), receiver.recv())
                .await
                .is_err(),
            "a writer behind which nobody waits is not retired"
        );
        assert!(!sender.is_retired());
        let other = sender.id().wrapping_add(1_000_000);
        let begun = tokio::time::Instant::now();
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, other).await }
        });
        let closed = tokio::time::timeout(Duration::from_secs(5), receiver.recv())
            .await
            .expect("the wait that begins wakes the writer");
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        assert!(
            begun.elapsed() < Duration::from_millis(500),
            "the writer retired {:?} behind the wait's start",
            begun.elapsed()
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// E2: a writer behind which nobody waits is retired by its frame deadline and not by the
    /// stall rule, though its frames stand more than seven bounds. A rule that retired any holder
    /// some bounds on with nobody waiting fails here.
    #[tokio::test]
    async fn a_writer_with_nobody_waiting_retires_at_its_frame_deadline() {
        let bound = Duration::from_millis(200);
        let frame_deadline = Duration::from_millis(1_500);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, _peer, _leases, _egress, sent) = writer_held_by_its_peer(
            &transport,
            bound,
            1,
            true,
            ByteBudget::new(1 << 20),
            frame_deadline,
        )
        .await;
        let PreparedRing {
            mut receiver, io, ..
        } = prepared;
        let io = tokio::spawn(io);
        let closed = tokio::time::timeout(Duration::from_secs(5), receiver.recv())
            .await
            .expect("the frame deadline retires the writer");
        assert!(
            matches!(
                closed,
                Err(ReadClose::Corrupt("shared-memory publish failed"))
            ),
            "the frame deadline, not the stall rule, retires the writer"
        );
        assert!(
            sent.elapsed() >= frame_deadline,
            "retired {:?} behind its frame, before its deadline",
            sent.elapsed()
        );
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// A reader that takes one frame in each period shorter than the bound does not reset the
    /// clock of the frames behind: they were admitted together, and the writer retires at the
    /// bound of that clock while another connection waits. A clock that started again at each
    /// frame taken would keep this reader for ever.
    #[tokio::test]
    async fn a_reader_that_takes_one_frame_in_each_period_is_retired_by_the_frames_own_clock() {
        let bound = Duration::from_millis(500);
        let period = Duration::from_millis(100);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, peer, mut leases, (egress, _spent), sent) = writer_held_by_its_peer(
            &transport,
            bound,
            8,
            true,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        let other = sender.id().wrapping_add(1_000_000);
        // The whole budget, so the bytes each frame taken returns do not end the wait.
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(16, other).await }
        });
        let (closed, taken) = closed_beside_a_reader_of_one_frame_in_each_period(
            &mut receiver,
            &peer,
            &mut leases,
            period,
            bound + Duration::from_secs(2),
        )
        .await
        .expect("the frames' own clock retires the reader at the bound");
        let at = sent.elapsed();
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        assert!(
            taken >= 3,
            "the reader took a frame in each period: {taken}"
        );
        assert!(
            at >= bound,
            "retired after {at:?}, before the bound {bound:?}"
        );
        assert!(
            at < bound + Duration::from_secs(1),
            "retired {at:?} behind its frames' admission, past the bound and its margin"
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// A writer with room in its pending set whose unwritten frames hold no bytes of the egress
    /// budget frees nothing for a waiter, so the stall rule does not retire it while another
    /// connection waits. A rule that aged every pending frame, whatever it holds, retires it here.
    /// An egress frame taken behind that frame is then aged by its own clock: a rule that read the
    /// head of the pending set alone never retires the writer, and one that took the head's clock
    /// retires it before the egress frame's bound.
    #[tokio::test]
    async fn a_writer_whose_unwritten_frames_hold_no_egress_is_not_retired() {
        let bound = Duration::from_millis(200);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, _peer, _leases, (egress, mut spent), _sent) = writer_held_by_its_peer(
            &transport,
            bound,
            1,
            false,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, other).await }
        });
        assert!(
            tokio::time::timeout(bound * 4, receiver.recv())
                .await
                .is_err(),
            "a writer that holds no egress bytes is not retired for another's wait"
        );
        assert!(!sender.is_retired());
        let mut later = frame(FrameType::StreamData, 7, 200, b"later");
        later.charge = spent
            .split(1)
            .expect("a byte of egress for the later frame");
        let taken = tokio::time::Instant::now();
        sender.send(later).await.expect("later frame admits");
        let closed = tokio::time::timeout(Duration::from_secs(5), receiver.recv())
            .await
            .expect("the writer retires behind its egress frame");
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        assert!(
            taken.elapsed() >= bound,
            "retired {:?} behind its egress frame, before the bound",
            taken.elapsed()
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// A writer whose pending set is full of frames that hold no egress bytes counts its oldest
    /// frame of any charge, since answers queued behind it, as the one here, can hold the budget:
    /// the writer retires at the bound while another connection waits. A rule that aged only the
    /// pending frames that draw on egress keeps it to the frame deadline.
    #[tokio::test]
    async fn a_full_writer_queue_counts_its_oldest_frame_of_any_charge() {
        let bound = Duration::from_millis(400);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (prepared, _peer, _leases, (egress, mut spent), sent) = writer_held_by_its_peer(
            &transport,
            bound,
            HELD_QUEUE_FRAMES as u64,
            false,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        let mut queued = frame(FrameType::StreamData, 7, 300, b"queued");
        queued.charge = spent.split(1).expect("a byte for the queued answer");
        sender.send(queued).await.expect("the answer queues");
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, other).await }
        });
        let closed = tokio::time::timeout(Duration::from_secs(5), receiver.recv())
            .await
            .expect("the full writer is retired well before the frame deadline");
        let at = sent.elapsed();
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        assert!(
            at >= bound,
            "retired after {at:?}, before the bound {bound:?}"
        );
        assert!(
            at < bound + Duration::from_secs(1),
            "retired {at:?} behind its frames, past the bound and its margin"
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// A reader that takes one frame in each period from a full writer does not restart its clock:
    /// each frame taken lets a newer one into the pending set, which stays full, and the writer
    /// retires at the bound of the oldest frame it still holds while another connection waits. A
    /// full set that counted its newest frame keeps this reader until its admission queue is empty
    /// and the answer that holds the budget has stood the bound, one period for each frame of the
    /// queue's depth later; the margin is one period less.
    #[tokio::test]
    async fn a_full_writer_read_one_frame_in_each_period_is_retired_by_its_oldest_frame() {
        let bound = Duration::from_millis(500);
        let period = Duration::from_millis(100);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        // Frames that hold no egress fill the pending set and, but for one place, the queue behind.
        let (prepared, peer, mut leases, (egress, mut spent), sent) = writer_held_by_its_peer(
            &transport,
            bound,
            2 * HELD_QUEUE_FRAMES as u64 - 1,
            false,
            ByteBudget::new(1 << 20),
            Duration::from_secs(30),
        )
        .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        // The answer that holds the budget's byte is the last in the admission queue.
        let mut queued = frame(FrameType::StreamData, 7, 300, b"queued");
        queued.charge = spent.split(1).expect("a byte for the queued answer");
        sender.send(queued).await.expect("the answer queues");
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, other).await }
        });
        let (closed, taken) = closed_beside_a_reader_of_one_frame_in_each_period(
            &mut receiver,
            &peer,
            &mut leases,
            period,
            bound + Duration::from_secs(2),
        )
        .await
        .expect("the oldest frame's clock retires the reader at the bound");
        let at = sent.elapsed();
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        assert!(
            taken >= 1,
            "the reader took a frame and let a newer one into the full set: {taken}"
        );
        assert!(
            at >= bound,
            "retired after {at:?}, before the bound {bound:?}"
        );
        assert!(
            at < bound + period * (HELD_QUEUE_FRAMES as u32 - 1),
            "retired {at:?} behind its oldest frame, past the bound and its margin"
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// A peer that sends while it does not read parks its endpoint on the ingress budget; the
    /// stall rule holds there too, so the writer retires at the bound and not at the 30 s frame
    /// deadline. A rule read only at the endpoint's own park fails here.
    #[tokio::test]
    async fn a_writer_parked_on_the_ingress_budget_retires_at_the_stall_bound() {
        let bound = Duration::from_millis(400);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let ingress = ByteBudget::new(1);
        let _ingress_spent = ingress.try_charge(1).expect("the ingress byte is free");
        let (prepared, peer, _leases, (egress, _spent), sent) =
            writer_held_by_its_peer(&transport, bound, 1, true, ingress, Duration::from_secs(30))
                .await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        let io = tokio::spawn(io);
        peer.send(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::Request,
                flags: Flags::new(false, Priority::Interactive, false),
                channel: 7,
                epoch: 1,
                corr: 1,
            },
            &[1],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes a request the ingress budget cannot take");
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, other).await }
        });
        let closed = tokio::time::timeout(Duration::from_secs(5), receiver.recv())
            .await
            .expect("the holder parked on ingress is retired well before the frame deadline");
        let at = sent.elapsed();
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        assert!(
            at >= bound,
            "retired after {at:?}, before the bound {bound:?}"
        );
        assert!(
            at < bound + Duration::from_secs(1),
            "retired {at:?} behind its frames, past the bound and its margin"
        );
        waiter.abort();
        let _ = tokio::time::timeout(Duration::from_secs(2), io).await;
    }

    /// A request whose bytes the ingress budget cannot take stands past the frame deadline, which is
    /// for frames that this connection's own peer does not take, and is handed over once others give
    /// bytes back inside the wait for a shared budget. The wait ends too: a further request, for
    /// which nobody gives any, retires its connection.
    #[tokio::test]
    async fn a_request_waits_for_ingress_bytes_past_the_frame_deadline_and_not_for_ever() {
        let (frame_deadline, budget_wait) = (Duration::from_millis(200), Duration::from_secs(2));
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let ingress = ByteBudget::new(1);
        let spent = ingress.try_charge(1).expect("the ingress byte is free");
        let held = HeldEgress {
            egress: ByteBudget::new(1),
            bound: frame_deadline,
            budget_wait,
        };
        let PreparedRing {
            descriptor,
            descriptors,
            sender: _sender,
            mut receiver,
            io,
            ..
        } = transport
            .prepare_held(
                ingress,
                HELD_QUEUE_FRAMES,
                frame_deadline,
                Some(held),
                StdInstant::now(),
                Places::Clients,
            )
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        let request = |corr| EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr,
        };
        let send = |corr| {
            peer.send(
                request(corr),
                &[1],
                StdInstant::now() + Duration::from_secs(1),
            )
            .expect("peer publishes a request")
        };
        send(1);
        let early = tokio::time::timeout(frame_deadline * 3, receiver.recv()).await;
        assert!(early.is_err(), "the request waits past the frame deadline");
        drop(spent);
        let Ok(Ok(InboundEvent::Frame(first))) =
            tokio::time::timeout(Duration::from_secs(5), receiver.recv()).await
        else {
            panic!("the request is handed over once the byte is free");
        };
        // The first request keeps the byte, so nobody gives one to the second.
        let asked = tokio::time::Instant::now();
        send(2);
        let closed = tokio::time::timeout(budget_wait * 3, receiver.recv())
            .await
            .expect("the wait for the budget ends");
        assert!(matches!(closed, Err(ReadClose::Overloaded)));
        assert!(asked.elapsed() >= budget_wait, "{:?}", asked.elapsed());
        drop(first);
        drop(peer);
        let _ = tokio::time::timeout(Duration::from_secs(5), io).await;
    }

    #[test]
    fn construction_has_no_ring_side_effects() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let accounting = transport.accounting().unwrap();
        assert_eq!(accounting.active, ResourceCharges::ZERO);
        assert_eq!(accounting.quarantined, ResourceCharges::ZERO);
    }

    #[test]
    fn diagnostics_report_fixed_identity_bounds_accounting_and_lifecycle_counts() {
        let limits = per_connection_limits();
        let transport = RingTransport::for_ring_profile(limits);
        transport.record_activation();
        transport.record_peer_death();
        transport.record_reclamation();

        let diagnostics = transport.diagnostics();
        assert_eq!(diagnostics["state"], "healthy");
        assert_eq!(diagnostics["error_class"], serde_json::Value::Null);
        assert_eq!(
            diagnostics["artifact"],
            serde_json::json!({"profile": RING_PROFILE})
        );
        assert_eq!(diagnostics["bounds"]["mapping_bytes"], limits.mapping_bytes);
        assert_eq!(diagnostics["bounds"]["ledger_bytes"], limits.ledger_bytes);
        assert_eq!(diagnostics["bounds"]["wake_handles"], limits.wake_handles);
        assert_eq!(diagnostics["accounting"]["active"]["mapping_bytes"], 0);
        assert_eq!(diagnostics["accounting"]["quarantined"]["mapping_bytes"], 0);
        assert_eq!(diagnostics["activation"]["completed"], 1);
        assert_eq!(diagnostics["peer_death"]["observed"], 1);
        assert_eq!(diagnostics["reclamation"]["completed"], 1);
        assert_eq!(diagnostics["exhaustion"]["observed"], 0);

        // The profile id spells "payload"; only the literal it names is allowed to.
        let encoded = diagnostics.to_string().replace(RING_PROFILE, "");
        for secret_field in [
            "socket_path",
            "native_handle",
            "mapping_descriptor",
            "activation_token",
            "authentication_key",
            "payload",
            "mapped_address",
        ] {
            assert!(!encoded.contains(secret_field));
        }
    }

    #[test]
    fn grant_hex_is_strict_lowercase_ascii_without_panics() {
        assert_eq!(decode_hex::<2>("00af").unwrap(), [0x00, 0xaf]);
        assert!(decode_hex::<2>("00AF").is_err());
        assert!(decode_hex::<1>("+0").is_err());
        let non_ascii = std::panic::catch_unwind(|| decode_hex::<2>("0é0"));
        assert!(matches!(non_ascii, Ok(Err(_))));
    }

    #[test]
    fn setup_rejects_grants_whose_lanes_do_not_match_their_direction() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            mut descriptor,
            descriptors,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let fields = descriptor.as_object_mut().unwrap();
        let host_to_peer = fields.remove("host_to_peer_grant").unwrap();
        let peer_to_host = fields.remove("peer_to_host_grant").unwrap();
        fields.insert("host_to_peer_grant".to_owned(), peer_to_host);
        fields.insert("peer_to_host_grant".to_owned(), host_to_peer);
        let [
            from_mapping,
            from_data,
            from_capacity,
            to_mapping,
            to_data,
            to_capacity,
        ] = descriptors;
        let swapped = [
            to_mapping,
            to_data,
            to_capacity,
            from_mapping,
            from_data,
            from_capacity,
        ];
        assert!(
            RingClientEndpoint::attach_with_descriptors(&descriptor, swapped).is_err(),
            "each grant attaches to its own mapping, but lane 1 is not host-to-peer"
        );
    }

    #[test]
    fn inbound_materialization_cannot_exceed_its_byte_budget() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let from_host = rings.first.attachment().unwrap().attach().unwrap();
        let to_host = rings.second.attachment().unwrap().attach().unwrap();
        let endpoint = RingClientEndpoint { to_host, from_host };
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Response,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 0,
            epoch: 0,
            corr: 1,
        };
        for byte in [1, 2] {
            let mut reservation = rings.first.try_reserve(1, header.encode()).unwrap();
            reservation.write(&[byte]).unwrap();
            reservation.commit(1).unwrap();
        }
        let used = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let charge = |bytes| {
            let previous = used.fetch_add(bytes, Ordering::SeqCst);
            if previous + bytes > 1 {
                used.fetch_sub(bytes, Ordering::SeqCst);
                None
            } else {
                Some(TestCharge {
                    used: Arc::clone(&used),
                    bytes,
                })
            }
        };

        let first = endpoint.try_recv_with(charge).unwrap().unwrap();
        assert_eq!(first.1, [1]);
        assert_eq!(used.load(Ordering::SeqCst), 1);
        assert!(endpoint.try_recv_with(charge).is_err());
        assert_eq!(used.load(Ordering::SeqCst), 1);
        drop(first);
        assert_eq!(used.load(Ordering::SeqCst), 0);
    }

    fn capacity_fd(rings: &DuplexRing) -> tokio::io::unix::AsyncFd<OwnedFd> {
        tokio::io::unix::AsyncFd::new(rings.first.duplicate_capacity_ready().unwrap()).unwrap()
    }

    /// Returns one of the peer's blocks and drains the return's doorbell, as where a return's bit
    /// is published and its doorbell not yet rung. No await can stand between the two here, so the
    /// endpoint's reactor reads no doorbell.
    fn return_unseen(rings: &DuplexRing, held: &mut Vec<shm_transport::lease::PayloadLease>) {
        held.pop().unwrap().release().expect("the block returns");
        rings
            .first
            .complete_capacity_wait()
            .expect("the return's doorbell drains");
    }

    /// The next frame at the consumer is the stream frame `corr` with `body`. A frame dropped
    /// unpublished frees its bytes as a published one does, so the budget alone does not tell.
    fn assert_published(consumer: &Ring, corr: u64, body: &[u8]) {
        let lease = consumer
            .try_receive()
            .unwrap()
            .expect("the frame reached the ring");
        let header = decode_header(&lease.wire_header()).unwrap();
        assert_eq!((header.ty, header.corr), (FrameType::StreamData, corr));
        assert_eq!(lease.to_vec().unwrap(), body);
    }

    /// Holds every terminal-class block on the consumer side so an eligible terminal frame
    /// blocks on its own inventory.
    fn exhaust_terminal_class(
        producer: &Ring,
        consumer: &Ring,
    ) -> Vec<shm_transport::lease::PayloadLease> {
        let count = producer
            .geometry()
            .class(shm_transport::pool::BlockClass::Terminal)
            .count;
        (0..count)
            .map(|_| {
                let mut reservation = producer
                    .try_reserve_in(
                        Inventory::Terminal,
                        1,
                        shm_transport::backend::ring::body_header(1).unwrap(),
                    )
                    .expect("fill terminal reservation");
                reservation.write(&[1]).unwrap();
                reservation.commit(1).unwrap();
                consumer.try_receive().unwrap().expect("filled terminal")
            })
            .collect()
    }

    /// Holds every control-class block on the consumer side so a pure-header control blocks
    /// on its own inventory.
    fn exhaust_control_class(
        producer: &Ring,
        consumer: &Ring,
    ) -> Vec<shm_transport::lease::PayloadLease> {
        let count = producer
            .geometry()
            .class(shm_transport::pool::BlockClass::Control)
            .count;
        (0..count)
            .map(|_| {
                let reservation = producer
                    .try_reserve_in(
                        Inventory::Control,
                        0,
                        shm_transport::backend::ring::body_header(0).unwrap(),
                    )
                    .expect("fill control reservation");
                reservation.commit(0).unwrap();
                consumer.try_receive().unwrap().expect("filled control")
            })
            .collect()
    }

    /// A blocked host `Ping` whose correlation equals a channel-0 `Error`'s consumer
    /// correlation is not that error's stream prefix; the error still bypasses.
    #[test]
    fn a_blocked_ping_sharing_a_correlation_does_not_hold_back_a_channel_zero_error() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let ordinary = exhaust_smallest_class(&rings.first, &consumer);
        let controls = exhaust_control_class(&rings.first, &consumer);
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_secs(5),
            PublishObservers::default(),
        );
        publisher.push(frame(FrameType::StreamData, 7, 1, b"blocked"));
        publisher.push(frame(FrameType::Ping, 0, 5, b""));
        publisher.push(frame(FrameType::Error, 0, 5, b"{}"));
        publisher.pump(&rings.first).expect("pump");
        assert_eq!(
            publisher.pending.len(),
            2,
            "the ordinary head and the Ping stay blocked; the error publishes"
        );
        assert!(
            publisher
                .pending
                .iter()
                .all(|pending| pending.inventory != Inventory::Terminal),
            "no terminal remains pending"
        );
        drop(ordinary);
        drop(controls);
    }

    /// `Publisher::arm_capacity_wait` must return `Ok(false)` and publish an eligible terminal
    /// when a terminal block returns after a blocked pump and before arming, even though the
    /// ordinary head stays exhausted.
    #[test]
    fn arming_publishes_a_bypassable_terminal_whose_block_returned_before_arming() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let ordinary = exhaust_smallest_class(&rings.first, &consumer);
        let mut terminals = exhaust_terminal_class(&rings.first, &consumer);
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_secs(5),
            PublishObservers::default(),
        );
        publisher.push(frame(FrameType::StreamData, 7, 1, b"blocked"));
        publisher.push(frame(FrameType::Error, 9, 2, b"{}"));
        publisher
            .pump(&rings.first)
            .expect("both frames stay blocked");
        assert_eq!(publisher.pending.len(), 2);

        terminals.pop().unwrap().release().unwrap();
        assert_eq!(
            publisher.arm_capacity_wait(&rings.first),
            Ok(false),
            "the returned terminal block makes the eligible terminal publishable"
        );
        assert_eq!(
            publisher.pending.len(),
            1,
            "the terminal published past the still-blocked ordinary head"
        );
        drop(ordinary);
        drop(terminals);
    }

    /// `arm_capacity_wait` must return `Ok(false)` when capacity returns after a blocked pump
    /// and before arming.
    #[test]
    fn arming_against_the_blocked_head_refuses_to_park_over_a_return_before_arming() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let mut publisher = Publisher::new(
            &rings.first,
            1,
            Duration::from_secs(5),
            PublishObservers::default(),
        );
        publisher.push(frame(FrameType::StreamData, 7, 1, b"blocked"));
        publisher.pump(&rings.first).expect("blocked pump");
        let (inventory, bound) = publisher.blocked_head().expect("the head is blocked");
        assert_eq!(inventory, Inventory::Ordinary);

        held.pop().unwrap().release().unwrap();
        assert_eq!(
            rings.first.arm_capacity_wait(inventory, bound),
            Ok(false),
            "capacity is already back; parking would wait for an unrelated return"
        );
        publisher
            .pump(&rings.first)
            .expect("pump publishes the head");
        assert!(!publisher.has_pending());
        drop(held);
    }

    /// A blocked ticket's frame deadline must still retire the generation while `receive_one`
    /// waits for inbound delivery space.
    #[tokio::test]
    async fn a_blocked_ticket_deadline_retires_the_generation_while_delivery_is_blocked() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let held = exhaust_smallest_class(&rings.first, &consumer);
        // One blocked ordinary ticket with a short deadline.
        let mut publisher = Publisher::new(
            &rings.first,
            1,
            Duration::from_millis(300),
            PublishObservers::default(),
        );
        publisher.push(frame(FrameType::StreamData, 7, 1, b"blocked"));
        publisher.pump(&rings.first).expect("blocked pump");
        assert!(publisher.has_pending());

        // The peer commits a request the budget grants at once; delivery is what blocks,
        // because the inbound channel already holds an undrained event.
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let mut reservation = rings.second.try_reserve(1, header.encode()).unwrap();
        reservation.write(&[7]).unwrap();
        reservation.commit(1).unwrap();
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let (inbound, _received) = mpsc::channel(1);
        inbound
            .try_send(Err(ReadClose::CleanEof))
            .expect("fill the inbound channel");
        let budget = ByteBudget::new(1024);
        let capacity = capacity_fd(&rings);
        let root = CancellationToken::new();
        let read_cancel = CancellationToken::new();
        let result = tokio::time::timeout(
            Duration::from_secs(2),
            receive_one(
                &rings,
                &mut queue,
                &mut publisher,
                &capacity,
                &inbound,
                &budget,
                Duration::from_secs(5),
                &root,
                &read_cancel,
            ),
        )
        .await
        .expect("the blocked ticket's deadline ends the delivery wait");
        assert!(
            matches!(
                result,
                Err(ReadClose::Corrupt("shared-memory publish failed"))
            ),
            "a ticket past its deadline retires the generation: {result:?}"
        );
        drop(held);
    }

    /// Has the peer send one request more than the receiver's channel takes, the last of them a control request over the
    /// profile's cap where `oversize`, and returns once the endpoint has taken the last from the ring, which it then waits
    /// to hand over, as the frame or as its rejection, for as long as nobody reads the channel.
    async fn block_the_delivery(peer: &RingClientEndpoint, oversize: bool) {
        let last = HELD_QUEUE_FRAMES as u64 + 1;
        for corr in 1..=last {
            let (channel, epoch, len) = if oversize && corr == last {
                (0, 0, MAX_CONTROL_BODY_LEN + 1)
            } else {
                (7, 1, 1)
            };
            peer.send(
                EnvelopeHeader {
                    len,
                    ty: FrameType::Request,
                    flags: Flags::new(false, Priority::Interactive, false),
                    channel,
                    epoch,
                    corr,
                },
                &vec![1; len as usize],
                StdInstant::now() + Duration::from_secs(10),
            )
            .expect("peer publishes a request");
        }
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        while peer.to_host.inventory().descriptors_outstanding > 0 {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the endpoint takes every request"
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    }

    /// The stall rule holds while the endpoint waits to hand a request to the host's own receiver: a peer that takes
    /// nothing is retired at the bound inside that wait, though the receiver's channel stays full. A delivery wait that
    /// reads no rule keeps the writer to its 30 s frame deadline and fails here.
    #[tokio::test]
    async fn a_stopped_holder_is_retired_at_the_bound_inside_a_delivery_wait() {
        retired_inside_a_delivery_wait(false, false).await;
    }

    /// The same while the endpoint waits to hand over the rejection of a control request over the profile's cap. A wait
    /// that covers the handing over of frames alone fails here.
    #[tokio::test]
    async fn a_stopped_holder_is_retired_at_the_bound_inside_the_wait_to_hand_over_a_rejection() {
        retired_inside_a_delivery_wait(true, false).await;
    }

    /// The same for a frame that the wait itself takes from the queue, with nothing unwritten as the wait begins: the
    /// frame's own entry starts its bound. A wait that reads its oldest frame once, as it begins, never wakes for this
    /// one and keeps the writer to its frame deadline.
    #[tokio::test]
    async fn a_frame_taken_inside_a_delivery_wait_is_held_to_the_bound_from_its_own_entry() {
        retired_inside_a_delivery_wait(false, true).await;
    }

    /// `late` sends the frame that holds the egress byte only once the delivery is blocked, beside another connection's
    /// charge for that byte.
    async fn retired_inside_a_delivery_wait(oversize: bool, late: bool) {
        let bound = Duration::from_secs(1);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let ingress = ByteBudget::new(1 << 20);
        let frame_deadline = Duration::from_secs(30);
        let behind = u64::from(!late);
        let (prepared, peer, _leases, (egress, mut spent), mut sent) =
            writer_held_by_its_peer(&transport, bound, behind, true, ingress, frame_deadline).await;
        let PreparedRing {
            sender,
            mut receiver,
            io,
            ..
        } = prepared;
        block_the_delivery(&peer, oversize).await;
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn(async move { egress.charge_for(1, other).await });
        if late {
            let mut held = frame(FrameType::StreamData, 7, 100, b"held");
            held.charge = spent.split(1).expect("a byte for the frame");
            sent = tokio::time::Instant::now();
            sender.send(held).await.expect("the frame queues");
        }
        tokio::time::timeout(Duration::from_secs(10), io)
            .await
            .expect("the holder is retired inside the delivery wait");
        assert!(
            sent.elapsed() >= bound,
            "retired after {:?}, before the bound",
            sent.elapsed()
        );
        for _ in 0..HELD_QUEUE_FRAMES {
            assert!(receiver.recv().await.is_ok(), "a request handed over");
        }
        let closed = receiver.recv().await;
        assert!(matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))));
        waiter.abort();
    }

    /// A writer's discard ends an endpoint that waits to hand a request over while nobody reads the receiver's channel:
    /// the test cancels nothing else. A delivery that looks at the root alone stands there until the host is torn down.
    #[tokio::test]
    async fn a_discard_ends_an_endpoint_that_waits_to_hand_a_request_over() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            receiver: _receiver,
            io,
            ..
        } = transport
            .prepare(
                ByteBudget::new(1 << 20),
                HELD_QUEUE_FRAMES,
                Duration::from_secs(30),
            )
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        block_the_delivery(&peer, false).await;
        sender.discard();
        tokio::time::timeout(Duration::from_secs(10), io)
            .await
            .expect("the discard ends the endpoint inside the delivery wait");
    }

    const STALL_LINES_CHILD_ENV: &str = "EIDNARA_HOST_RING_STALL_LINES_CHILD";
    const STALL_LINES_CHILD_PUBLISHED: &str =
        "the ring stall lines' child published into returned room";
    const STALL_LINES_CHILD_END: &str = "the ring stall lines' child is done";

    /// The line of a stall retirement is written where a writer is retired and nowhere else. A second run of this binary
    /// first has a stall wake publish into room that the peer had returned, which retires nobody, and then has a holder
    /// retired inside a delivery wait: its standard error holds no line for the first and one for the second. A host
    /// that writes the line where the rule is due ahead of its pump, or in the wait and again in the endpoint's loop,
    /// fails here.
    #[test]
    fn a_stall_line_is_written_once_for_a_retirement_and_not_for_a_wake_that_publishes() {
        use std::io::BufRead as _;
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "ring_transport::tests::stall_lines_child",
                "--ignored",
                "--nocapture",
            ])
            .env(STALL_LINES_CHILD_ENV, "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("the child starts");
        // The child ends itself at its own bound, which ends this read, and stays until its last report is read here.
        let mut lines = Vec::new();
        for line in std::io::BufReader::new(child.stderr.take().unwrap()).lines() {
            let line = line.expect("the child's standard error reads to its last report");
            let line = (line.split_once("Z ")).map_or(line.clone(), |(_, text)| text.to_owned());
            lines.push(line);
            if lines
                .last()
                .is_some_and(|line| line == STALL_LINES_CHILD_END)
            {
                break;
            }
        }
        drop(child.stdin.take());
        let status = child.wait().expect("the child ends");
        assert!(status.success(), "the child failed: {lines:#?}");
        // The host's queue keeps the child's own marks in order with its reports.
        let reports = lines.iter().filter(|line| {
            line.starts_with("eidnara-host") || line.starts_with("the ring stall lines'")
        });
        assert_eq!(
            reports.collect::<Vec<_>>(),
            [
                STALL_LINES_CHILD_PUBLISHED,
                HELD_EGRESS_LINE,
                STALL_LINES_CHILD_END
            ]
        );
    }

    #[tokio::test]
    #[ignore = "a child role that its parent test starts"]
    async fn stall_lines_child() {
        if std::env::var_os(STALL_LINES_CHILD_ENV).is_none() {
            return;
        }
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(90));
            std::process::exit(1);
        });
        a_stall_wake_publishes_and_retires_nobody().await;
        crate::reportln!("{STALL_LINES_CHILD_PUBLISHED}");
        retired_inside_a_delivery_wait(false, false).await;
        crate::reportln!("{STALL_LINES_CHILD_END}");
        let _ = std::io::stdin().read_line(&mut String::new());
    }

    /// The first case of [`stall_lines_child`]: a frame stands blocked past the stall bound with nobody waiting, the peer
    /// returns a block whose doorbell the wait never reads, and another connection's charge then begins to wait. The
    /// stall wake is the first to pump behind the return, with the rule due ahead of that pump: it publishes the frame,
    /// whose bytes reach the waiter, and the wait ends with the grant and retires nobody.
    async fn a_stall_wake_publishes_and_retires_nobody() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let egress = ByteBudget::new(2);
        let mut publisher = Publisher::new(
            &rings.first,
            8,
            Duration::from_secs(30),
            PublishObservers::default(),
        );
        let mut blocked = frame(FrameType::StreamData, 7, 1, b"blocked");
        blocked.charge = egress.try_charge(2).expect("the budget's bytes");
        publisher.push(blocked);
        publisher.pump(&rings.first).expect("blocked pump");
        let bound = Duration::from_millis(100);
        let mut watch = Some(StallWatch {
            begun: egress.wait_begun(),
            writer: 0,
            egress: egress.clone(),
            bound,
        });
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(30));
        let capacity = capacity_fd(&rings);
        let (granted, grant) = tokio::sync::oneshot::channel();
        let ended = {
            let grant = async { grant.await.map_err(|_| ReadClose::Cancelled) };
            let publishing = publish_while(
                &rings,
                &mut queue,
                &mut publisher,
                &capacity,
                &mut watch,
                grant,
            );
            tokio::pin!(publishing);
            assert!(
                tokio::time::timeout(bound * 2, &mut publishing)
                    .await
                    .is_err(),
                "with nobody waiting the frame stands past the bound"
            );
            assert_eq!(egress.available(), 0, "the frame still holds its bytes");
            return_unseen(&rings, &mut held);
            assert!(
                tokio::time::timeout(bound * 2, &mut publishing)
                    .await
                    .is_err(),
                "the wait reads no doorbell for the return"
            );
            assert_eq!(egress.available(), 0, "nothing pumps ahead of the waiter");
            tokio::spawn({
                let egress = egress.clone();
                async move {
                    let charge = egress.charge_for(1, u64::MAX).await;
                    let _ = granted.send(());
                    charge
                }
            });
            tokio::time::timeout(Duration::from_secs(10), publishing).await
        };
        assert!(
            matches!(ended, Ok(Ok(()))),
            "the wake publishes, and the wait ends with the waiter's grant: {ended:?}"
        );
        assert!(!publisher.has_pending(), "the wake published the frame");
        assert_published(&consumer, 1, b"blocked");
        drop(held);
    }

    /// A peer that reads is published to while the endpoint waits to hand its request over: the frame blocked on the
    /// ring and one queued behind it land once the peer returns its blocks, their bytes reach another connection, and
    /// every request is handed over once the receiver reads again. A delivery wait that publishes nothing holds both
    /// frames and their bytes for as long as it lasts and fails here.
    #[tokio::test]
    async fn a_peer_that_reads_is_published_to_inside_a_delivery_wait() {
        published_to_inside_a_delivery_wait(false).await;
    }

    /// The same while the endpoint waits to hand over a rejection, which arrives in its turn once the receiver reads. One
    /// that is dropped at the full channel fails here, where the retirement alone would pass.
    #[tokio::test]
    async fn a_peer_that_reads_is_published_to_inside_the_wait_to_hand_over_a_rejection() {
        published_to_inside_a_delivery_wait(true).await;
    }

    async fn published_to_inside_a_delivery_wait(oversize: bool) {
        let bound = Duration::from_secs(20);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let ingress = ByteBudget::new(1 << 20);
        let frame_deadline = Duration::from_secs(30);
        let (prepared, peer, leases, (egress, mut spent), _sent) =
            writer_held_by_its_peer(&transport, bound, 1, true, ingress, frame_deadline).await;
        let PreparedRing {
            sender,
            mut receiver,
            io: _io,
            ..
        } = prepared;
        block_the_delivery(&peer, oversize).await;
        let mut queued = frame(FrameType::StreamData, 7, 200, b"queued");
        queued.charge = spent.split(1).expect("a byte for the queued frame");
        sender.send(queued).await.expect("the frame queues");
        let other = sender.id().wrapping_add(1_000_000);
        let waiter = tokio::spawn(async move { egress.charge_for(2, other).await });
        drop(leases);
        let granted = tokio::time::timeout(Duration::from_secs(10), waiter).await;
        assert!(
            matches!(granted, Ok(Ok(Some(_)))),
            "both frames' bytes reach the other connection inside the delivery wait"
        );
        for (corr, body) in [(100, b"held".as_slice()), (200, b"queued")] {
            assert_published(&peer.from_host, corr, body);
        }
        let last = HELD_QUEUE_FRAMES as u64 + 1;
        for corr in 1..=last {
            let event = tokio::time::timeout(Duration::from_secs(10), receiver.recv()).await;
            let handed_over = match &event {
                Ok(Ok(InboundEvent::Frame(frame))) => {
                    frame.header.corr == corr && !(oversize && corr == last)
                }
                Ok(Ok(InboundEvent::Rejected(rejected))) => {
                    rejected.corr == corr && oversize && corr == last
                }
                _ => false,
            };
            assert!(handed_over, "request {corr} is handed over");
        }
        assert!(!sender.is_retired());
    }

    /// A queue with a `Ping` on it, and a publish hook that has the peer take each `Ping` as it lands and, short of `most`
    /// of them, queues the next one ahead of the wait's next pass, so a frame stands ready at every pass. Also returns
    /// the count of `Ping`s published. A ring stays on its thread, and this one runs both the test and the hook.
    fn a_ping_ready_at_every_pass(
        consumer: Ring,
        most: u64,
    ) -> (SenderQueue, PublishHook, Arc<AtomicU64>) {
        let (sender, queue) = frame_sender(1, CancellationToken::new(), Duration::from_secs(30));
        let queue_a_ping = move || {
            let ping = sender.send(frame(FrameType::Ping, 0, 1, &[]));
            let mut ping = std::pin::pin!(tokio::task::unconstrained(ping));
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            assert!(
                matches!(
                    ping.as_mut().poll(&mut context),
                    std::task::Poll::Ready(Ok(_))
                ),
                "the queue takes a Ping"
            );
        };
        queue_a_ping();
        thread_local! {
            static PEER: std::cell::OnceCell<Ring> = const { std::cell::OnceCell::new() };
        }
        assert!(PEER.with(|peer| peer.set(consumer).is_ok()));
        let pings = Arc::new(AtomicU64::new(0));
        let published = Arc::clone(&pings);
        let hook: PublishHook = Arc::new(move |ty, _, _, _| {
            assert_eq!(ty, FrameType::Ping, "the held frame stays unpublished");
            let landed = published.fetch_add(1, Ordering::SeqCst) + 1;
            let ping = PEER.with(|peer| peer.get().unwrap().try_receive().unwrap());
            ping.expect("the Ping landed").release().unwrap();
            if landed < most {
                queue_a_ping();
            }
        });
        (queue, hook, pings)
    }

    /// The shared wait looks at its own wait ahead of the queue in each pass: with a `Ping` ready on the queue at every
    /// pass, 64 of them one behind the other, it ends once its wait does, at the wait's tenth poll, with `Ping`s still
    /// to come. A helper that polls its wait behind its other arms reaches it only once the host has no frame left to
    /// send, and holds the receive side until then: it takes all 64 first and fails here.
    #[tokio::test]
    async fn the_shared_wait_ends_with_its_wait_though_a_frame_is_ready_at_every_pass() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let (mut queue, hook, pings) = a_ping_ready_at_every_pass(consumer, 64);
        let mut publisher = Publisher::new(
            &rings.first,
            8,
            Duration::from_secs(30),
            PublishObservers::with_hook(hook),
        );
        let capacity = capacity_fd(&rings);
        let mut polls = 0;
        let wait = std::future::poll_fn(|context| {
            polls += 1;
            if polls < 10 {
                context.waker().wake_by_ref();
                return std::task::Poll::Pending;
            }
            std::task::Poll::Ready(Ok(()))
        });
        let mut no_rule = None;
        let ended = publish_while(
            &rings,
            &mut queue,
            &mut publisher,
            &capacity,
            &mut no_rule,
            wait,
        );
        let ended = tokio::time::timeout(Duration::from_secs(10), ended).await;
        let pings = pings.load(Ordering::SeqCst);
        assert!(
            matches!(ended, Ok(Ok(()))),
            "the wait ends at its tenth poll: {ended:?} behind {pings} Pings"
        );
        assert_eq!(
            pings, 9,
            "one Ping in each of the nine passes ahead of the wait's end, with more to come"
        );
    }

    /// The ingress-budget wait reads the stall rule behind each of its pumps. A `Ping` stands ready on the queue at
    /// every pass, so the arms behind the queue's never run, the stall wake among them, and the writer retires at the
    /// bound all the same. A wait that reads the rule behind its stall wake alone ends at its own deadline here.
    #[tokio::test]
    async fn an_ingress_wait_with_a_frame_ready_at_every_pass_retires_its_writer_at_the_bound() {
        let bound = Duration::from_secs(2);
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let held = exhaust_smallest_class(&rings.first, &consumer);
        let (mut queue, hook, pings) = a_ping_ready_at_every_pass(consumer, u64::MAX);
        let egress = ByteBudget::new(2);
        let mut publisher = Publisher::new(
            &rings.first,
            8,
            Duration::from_secs(30),
            PublishObservers::with_hook(hook),
        );
        let mut blocked = frame(FrameType::StreamData, 7, 1, b"blocked");
        blocked.charge = egress.try_charge(2).expect("the budget's bytes");
        let taken = StdInstant::now();
        publisher.push(blocked);
        publisher.pump(&rings.first).expect("blocked pump");
        let mut watch = Some(StallWatch {
            begun: egress.wait_begun(),
            writer: 0,
            egress: egress.clone(),
            bound,
        });
        let mut begun = egress.wait_begun();
        let waiter = tokio::spawn({
            let egress = egress.clone();
            async move { egress.charge_for(1, u64::MAX).await }
        });
        tokio::time::timeout(Duration::from_secs(10), begun.changed())
            .await
            .expect("the charge that waits is signalled")
            .expect("the budget stands");
        assert!(egress.waits_beside(0), "the wait stands beside writer 0");
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let mut reservation = rings.second.try_reserve(1, header.encode()).unwrap();
        reservation.write(&[7]).unwrap();
        reservation.commit(1).unwrap();
        let ingress = ByteBudget::new(1);
        let _spent = ingress.try_charge(1).expect("the ingress byte is free");
        let (inbound, _received) = mpsc::channel(1);
        let (root, read_cancel) = (CancellationToken::new(), CancellationToken::new());
        let capacity = capacity_fd(&rings);
        let closed = receive_one_held(
            &rings,
            &mut queue,
            &mut publisher,
            &capacity,
            &inbound,
            &ingress,
            Duration::from_secs(10),
            &mut watch,
            &root,
            &read_cancel,
        );
        let closed = tokio::time::timeout(Duration::from_secs(30), closed)
            .await
            .expect("the ingress wait ends by its own deadline at the latest");
        assert!(
            matches!(closed, Err(ReadClose::Corrupt(HELD_EGRESS))),
            "the stall rule ends the wait: {closed:?} after {:?}",
            taken.elapsed()
        );
        assert!(taken.elapsed() >= bound, "{:?}", taken.elapsed());
        assert!(
            pings.load(Ordering::SeqCst) > 1,
            "the wait took a Ping and the one queued behind it"
        );
        waiter.abort();
        drop(held);
    }

    /// The shared wait takes queued frames only while the publisher's pending set has room, as the endpoint's own park
    /// does: with the head blocked and five frames on the queue, a pending set of two takes two and leaves three on the
    /// queue, whose own bound holds their senders, and a pending set of eight takes all five. A wait that takes whatever
    /// the queue offers holds five frames in a set of two and fails here.
    #[tokio::test]
    async fn the_shared_wait_takes_no_more_queued_frames_than_the_pending_set_holds() {
        for (pending_set, taken) in [(2, 2), (8, 5)] {
            let rings = DuplexRing::create(&ring_profile()).unwrap();
            let consumer = rings.first.attachment().unwrap().attach().unwrap();
            let held = exhaust_smallest_class(&rings.first, &consumer);
            let (sender, mut queue) =
                frame_sender(8, CancellationToken::new(), Duration::from_secs(30));
            for corr in 1..=5 {
                sender
                    .send(frame(FrameType::StreamData, 7, corr, b"queued"))
                    .await
                    .expect("the queue takes the frame");
            }
            let mut publisher = Publisher::new(
                &rings.first,
                pending_set,
                Duration::from_secs(30),
                PublishObservers::default(),
            );
            let capacity = capacity_fd(&rings);
            // Ends at its tenth poll and asks for the next one each time: the helper polls it once in each of its passes,
            // more of them than there are frames to take.
            let mut polls = 0;
            let wait = std::future::poll_fn(|context| {
                polls += 1;
                if polls < 10 {
                    context.waker().wake_by_ref();
                    return std::task::Poll::Pending;
                }
                std::task::Poll::Ready(Ok(()))
            });
            let mut no_rule = None;
            let ended = publish_while(
                &rings,
                &mut queue,
                &mut publisher,
                &capacity,
                &mut no_rule,
                wait,
            );
            let ended = tokio::time::timeout(Duration::from_secs(10), ended)
                .await
                .expect("the wait ends at its tenth poll");
            assert!(ended.is_ok(), "{ended:?}");
            assert_eq!(
                publisher.pending.len(),
                taken,
                "of five queued frames, a pending set of {pending_set} holds {taken}"
            );
            let left: Vec<u64> = std::iter::from_fn(|| queue.try_recv().ok())
                .map(|frame| decode_header(&frame.bytes).unwrap().corr)
                .collect();
            let expected: Vec<u64> = (taken as u64 + 1..=5).collect();
            assert_eq!(left, expected, "the rest stand on the queue in their order");
            drop(held);
        }
    }

    /// A peer return during the ingress-budget wait publishes the blocked ticket instead of
    /// waiting for the budget or the frame deadline.
    #[tokio::test]
    async fn a_budget_wait_publishes_a_blocked_ticket_when_the_peer_returns_capacity() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let published = Arc::new(Mutex::new(Vec::new()));
        let observed = Arc::clone(&published);
        let hook: PublishHook = Arc::new(move |ty, channel, _, _| {
            observed.lock().unwrap().push((ty, channel));
        });
        // The publisher is full with one blocked ordinary ticket, so no queued frame can
        // move it.
        let mut publisher = Publisher::new(
            &rings.first,
            1,
            Duration::from_secs(5),
            PublishObservers::with_hook(hook),
        );
        publisher.push(frame(FrameType::StreamData, 7, 1, b"blocked"));
        publisher.pump(&rings.first).expect("blocked pump");
        assert!(publisher.has_pending() && !publisher.can_accept());

        // The peer commits a request whose one byte the ingress budget cannot grant.
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let mut reservation = rings.second.try_reserve(1, header.encode()).unwrap();
        reservation.write(&[7]).unwrap();
        reservation.commit(1).unwrap();
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let (inbound, _received) = mpsc::channel(1);
        let budget = ByteBudget::new(1);
        let _held_byte = budget.try_charge(1).expect("hold the only byte");
        let capacity = capacity_fd(&rings);
        let root = CancellationToken::new();
        let read_cancel = CancellationToken::new();
        let receive = receive_one(
            &rings,
            &mut queue,
            &mut publisher,
            &capacity,
            &inbound,
            &budget,
            Duration::from_millis(400),
            &root,
            &read_cancel,
        );
        let returned = held.pop().unwrap();
        let return_after_poll = async move {
            tokio::task::yield_now().await;
            std::thread::spawn(move || drop(returned)).join().unwrap();
        };
        let (result, ()) = tokio::join!(receive, return_after_poll);
        assert!(
            matches!(result, Err(ReadClose::Overloaded)),
            "the budget never frees, so the wait still ends at the frame deadline"
        );
        assert_eq!(
            *published.lock().unwrap(),
            vec![(FrameType::StreamData, 7)],
            "the peer's return published the blocked ticket during the budget wait"
        );
        assert!(!publisher.has_pending());
        drop(held);
    }

    /// A stall wake reads the rule behind a pump. The peer returns a block once its frame is past
    /// the bound, the test drains the return's doorbell before the endpoint's reactor sees it, as
    /// where a return's bit is published and its doorbell not yet rung, and another connection's
    /// wait then begins: the wake publishes the frame into the returned room and retires nothing.
    /// A wake that retired on the frame's age as read before the wait closes this peer and fails
    /// here.
    #[tokio::test]
    async fn a_stall_wake_publishes_into_returned_room_before_it_reads_the_rule() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let egress = ByteBudget::new(2);
        let mut publisher = Publisher::new(
            &rings.first,
            8,
            Duration::from_secs(30),
            PublishObservers::default(),
        );
        let mut blocked = frame(FrameType::StreamData, 7, 1, b"blocked");
        blocked.charge = egress.try_charge(2).expect("the budget's bytes");
        publisher.push(blocked);
        publisher.pump(&rings.first).expect("blocked pump");
        let bound = Duration::from_millis(100);
        let mut watch = Some(StallWatch {
            begun: egress.wait_begun(),
            writer: 0,
            egress: egress.clone(),
            bound,
        });
        // The peer commits a request whose one byte the ingress budget cannot grant.
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let mut reservation = rings.second.try_reserve(1, header.encode()).unwrap();
        reservation.write(&[7]).unwrap();
        reservation.commit(1).unwrap();
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let (inbound, _received) = mpsc::channel(1);
        let ingress = ByteBudget::new(1);
        let _held_byte = ingress.try_charge(1).expect("hold the only byte");
        let capacity = capacity_fd(&rings);
        let (root, read_cancel) = (CancellationToken::new(), CancellationToken::new());
        let (result, waiter) = {
            let receive = receive_one_held(
                &rings,
                &mut queue,
                &mut publisher,
                &capacity,
                &inbound,
                &ingress,
                Duration::from_millis(800),
                &mut watch,
                &root,
                &read_cancel,
            );
            tokio::pin!(receive);
            assert!(
                tokio::time::timeout(bound * 2, &mut receive).await.is_err(),
                "with nobody waiting the frame stands past the bound"
            );
            assert_eq!(egress.available(), 0, "the frame still holds its bytes");
            return_unseen(&rings, &mut held);
            let waiter = tokio::spawn({
                let egress = egress.clone();
                async move { egress.charge_for(1, u64::MAX).await }
            });
            (receive.await, waiter)
        };
        assert!(
            matches!(result, Err(ReadClose::Overloaded)),
            "the wake retires nothing, and the wait ends at the ingress deadline: {result:?}"
        );
        assert!(!publisher.has_pending(), "the wake published the frame");
        let granted = tokio::time::timeout(Duration::from_secs(2), waiter).await;
        assert!(
            matches!(granted, Ok(Ok(Some(_)))),
            "the published frame's bytes reach the waiter"
        );
        assert_published(&consumer, 1, b"blocked");
        drop(held);
    }

    /// The same at the endpoint's own park, on its loop: a block comes back unseen while the writer
    /// is parked past the bound, another connection's wait begins, and the stall wake's pass
    /// publishes the frame, whose bytes the waiter is granted while the endpoint runs on. A park
    /// that retired on the age it read before it slept ends the endpoint first and fails here.
    #[tokio::test]
    async fn a_parked_writer_publishes_into_returned_room_before_it_reads_the_rule() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let egress = ByteBudget::new(2);
        let bound = Duration::from_millis(100);
        let watch = StallWatch {
            begun: egress.wait_begun(),
            writer: 0,
            egress: egress.clone(),
            bound,
        };
        let root = CancellationToken::new();
        let (sender, queue) = frame_sender(1, root.clone(), Duration::from_secs(30));
        let mut blocked = frame(FrameType::StreamData, 7, 1, b"blocked");
        blocked.charge = egress.try_charge(2).expect("the budget's bytes");
        sender.send(blocked).await.expect("the frame admits");
        let (events, _received) = mpsc::channel(1);
        let inbound = Inbound {
            terminal: events.clone().try_reserve_owned().unwrap(),
            sender: events,
        };
        let doorbells = data_doorbells(&rings).unwrap();
        let endpoint = run_endpoint(
            &rings,
            register_wakes(&tokio::runtime::Handle::current(), &rings, &doorbells).unwrap(),
            queue,
            8,
            inbound,
            ByteBudget::new(1024),
            Duration::from_secs(30),
            Duration::from_secs(30),
            Some(watch),
            root.clone(),
            root.child_token(),
            PublishObservers::default(),
        );
        tokio::pin!(endpoint);
        assert!(
            tokio::time::timeout(bound * 2, &mut endpoint)
                .await
                .is_err(),
            "with nobody waiting the writer is parked past the bound"
        );
        assert_eq!(egress.available(), 0, "the frame still holds its bytes");
        return_unseen(&rings, &mut held);
        let waiter = tokio::spawn(async move { egress.charge_for(1, u64::MAX).await });
        tokio::select! {
            biased;
            () = &mut endpoint => panic!("the endpoint ended before the waiter was granted"),
            granted = tokio::time::timeout(Duration::from_secs(20), waiter) => assert!(
                matches!(granted, Ok(Ok(Some(_)))),
                "the frame's bytes reach the waiter"
            ),
        }
        assert_published(&consumer, 1, b"blocked");
        drop(held);
    }

    /// The stall wake stays pending past its frame's bound while nobody waits or its own
    /// connection's charge waits alone, beside another connection's wait while its writer holds no
    /// frame, and ahead of the bound beside such a wait; it resolves once both hold. A wake that
    /// resolved earlier retires nobody, since the loop reads the rule again, but spins its writer.
    /// The clock is paused, so no pause of the machine reaches the test.
    #[tokio::test(start_paused = true)]
    async fn the_stall_wake_waits_for_the_bound_and_for_another_connections_wait() {
        let bound = Duration::from_secs(2);
        let egress = ByteBudget::new(1);
        let _spent = egress.try_charge(1).expect("the budget's byte");
        let mut watch = StallWatch {
            begun: egress.wait_begun(),
            writer: 0,
            egress: egress.clone(),
            bound,
        };
        let oldest = Some(Instant::now().into_std());
        let wake = held_beside_waiters(Some(&mut watch), oldest);
        assert!(
            tokio::time::timeout(bound * 4, wake).await.is_err(),
            "past the bound with nobody waiting the wake stays pending"
        );
        let wait_of = |writer| {
            let egress = egress.clone();
            tokio::spawn(async move { egress.charge_for(1, writer).await })
        };
        let _own = wait_of(0);
        tokio::task::yield_now().await;
        assert!(egress.waits_beside(u64::MAX), "the own wait is recorded");
        let wake = held_beside_waiters(Some(&mut watch), oldest);
        assert!(
            tokio::time::timeout(bound * 4, wake).await.is_err(),
            "past the bound beside its own connection's wait the wake stays pending"
        );
        let _waiter = wait_of(u64::MAX);
        tokio::task::yield_now().await;
        assert!(egress.waits_beside(0), "the other wait is recorded");
        let wake = held_beside_waiters(Some(&mut watch), None);
        assert!(
            tokio::time::timeout(bound * 4, wake).await.is_err(),
            "beside a wait a writer that holds no frame gets no wake"
        );
        let oldest = Some(Instant::now().into_std());
        let mut wake = Box::pin(held_beside_waiters(Some(&mut watch), oldest));
        assert!(
            tokio::time::timeout(bound - Duration::from_millis(1), &mut wake)
                .await
                .is_err(),
            "ahead of the bound beside a wait the wake stays pending"
        );
        tokio::time::timeout(Duration::from_millis(20), wake)
            .await
            .expect("at the bound beside a wait the wake resolves");
    }

    /// Once a blocked head publishes into a returned block, the oldest frame that draws on the egress
    /// budget is the one behind it, by the instant that frame entered the pending set. A clock kept
    /// from the backlog's first frame, or started again as the head publishes, fails here.
    #[test]
    fn the_frame_behind_a_published_head_is_aged_by_its_own_entry() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let egress = ByteBudget::new(2);
        let mut publisher = Publisher::new(
            &rings.first,
            8,
            Duration::from_secs(30),
            PublishObservers::default(),
        );
        let charged = |corr| {
            let mut charged = frame(FrameType::StreamData, 7, corr, b"held");
            charged.charge = egress.try_charge(1).expect("a byte for the frame");
            charged
        };
        publisher.push(charged(1));
        publisher.pump(&rings.first).expect("blocked pump");
        let between = StdInstant::now();
        let oldest = publisher.oldest_drawing_on(&egress);
        assert!(
            oldest.is_some_and(|oldest| oldest < between),
            "the blocked head is the oldest"
        );
        publisher.push(charged(2));
        let behind = StdInstant::now();
        held.pop().unwrap().release().unwrap();
        publisher
            .pump(&rings.first)
            .expect("the returned block takes the head");
        assert_eq!(publisher.pending.len(), 1);
        assert_published(&consumer, 1, b"held");
        let oldest = publisher.oldest_drawing_on(&egress);
        assert!(
            oldest.is_some_and(|oldest| (between..=behind).contains(&oldest)),
            "the frame behind the published head has the clock of its own entry"
        );
        drop(held);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn control_frame_body_is_copied_out_of_the_ring() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let grant = rings.first.grant();
        let geometry = grant.geometry();
        assert_eq!(geometry.descriptor_depth(), 48);
        assert_eq!(geometry.ordinary_descriptors(), 32);
        assert_eq!(geometry.block_count(), 187);
        assert_eq!(
            grant.mapping_bytes(),
            ring_profile().mapping_bytes_per_direction()
        );
        let body = b"copy";
        let header = EnvelopeHeader {
            len: body.len() as u32,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 0,
            epoch: 0,
            corr: 1,
        };
        let mut reservation = rings
            .second
            .try_reserve(body.len(), header.encode())
            .unwrap();
        reservation.write(body).unwrap();
        reservation.commit(body.len()).unwrap();

        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let (inbound, mut received) = mpsc::channel(1);
        assert!(
            receive_one(
                &rings,
                &mut queue,
                &mut Publisher::new(
                    &rings.first,
                    1,
                    Duration::from_secs(1),
                    PublishObservers::default()
                ),
                &capacity_fd(&rings),
                &inbound,
                &ByteBudget::new(1024),
                Duration::from_secs(1),
                &CancellationToken::new(),
                &CancellationToken::new(),
            )
            .await
            .unwrap()
        );
        let InboundEvent::Frame(frame) = received.recv().await.unwrap().unwrap() else {
            panic!("expected copied frame");
        };
        assert_eq!(frame.into_private().unwrap().body, body);
        assert!(
            rings.second.try_receive().unwrap().is_none(),
            "the ring slot is released once the body is copied out"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn budget_wait_observes_read_cancellation_without_retiring() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let body = [7u8];
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 0,
            epoch: 0,
            corr: 1,
        };
        let mut reservation = rings.second.try_reserve(1, header.encode()).unwrap();
        reservation.write(&body).unwrap();
        reservation.commit(1).unwrap();
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let (inbound, _received) = mpsc::channel(1);
        let cancel = CancellationToken::new();
        let cancellation = cancel.clone();
        let root = CancellationToken::new();
        // A held charge leaves the budget genuinely waiting; a zero-capacity budget would refuse the frame outright.
        let budget = ByteBudget::new(1);
        let _held = budget.try_charge(1).expect("hold the only byte");
        let mut publisher = Publisher::new(
            &rings.first,
            1,
            Duration::from_secs(1),
            PublishObservers::default(),
        );
        let capacity = capacity_fd(&rings);
        let receive = receive_one(
            &rings,
            &mut queue,
            &mut publisher,
            &capacity,
            &inbound,
            &budget,
            Duration::from_secs(1),
            &root,
            &cancellation,
        );
        let cancel_after_poll = async move {
            tokio::task::yield_now().await;
            cancel.cancel();
        };
        let (result, ()) = tokio::join!(receive, cancel_after_poll);
        assert!(
            matches!(result, Ok(false)),
            "read cancellation is not a transport fault"
        );
        assert!(
            !queue.retired.is_cancelled(),
            "read cancellation must leave the writer draining"
        );
        assert!(
            rings.second.try_receive().unwrap().is_none(),
            "the parked frame is discarded with its lease"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn budget_wait_observes_discard_without_retiring() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 0,
            epoch: 0,
            corr: 1,
        };
        let mut reservation = rings.second.try_reserve(1, header.encode()).unwrap();
        reservation.write(&[7]).unwrap();
        reservation.commit(1).unwrap();
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let discard = queue.discard.clone();
        let (inbound, _received) = mpsc::channel(1);
        let budget = ByteBudget::new(1);
        let _held = budget.try_charge(1).expect("hold the only byte");
        let root = CancellationToken::new();
        let read_cancel = CancellationToken::new();
        let mut publisher = Publisher::new(
            &rings.first,
            1,
            Duration::from_secs(1),
            PublishObservers::default(),
        );
        let capacity = capacity_fd(&rings);
        let receive = receive_one(
            &rings,
            &mut queue,
            &mut publisher,
            &capacity,
            &inbound,
            &budget,
            Duration::from_secs(1),
            &root,
            &read_cancel,
        );
        let discard_after_poll = async move {
            tokio::task::yield_now().await;
            discard.cancel();
        };
        let started = Instant::now();
        let (result, ()) = tokio::join!(receive, discard_after_poll);
        assert!(
            matches!(result, Ok(false)),
            "discard ends the budget wait without a transport fault"
        );
        assert!(
            started.elapsed() < Duration::from_millis(500),
            "discard must not wait for the frame deadline"
        );
        assert!(!queue.retired.is_cancelled());
    }

    #[tokio::test]
    async fn read_cancellation_drains_frames_committed_before_it() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            read_cancel,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 1, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        let depth = ring_profile().geometry().ordinary_descriptors() as usize;
        for corr in 1..=depth as u64 {
            peer.send(
                EnvelopeHeader {
                    len: 1,
                    ty: FrameType::Request,
                    flags: Flags::new(false, Priority::Interactive, false),
                    channel: 7,
                    epoch: 1,
                    corr,
                },
                &[1],
                StdInstant::now() + Duration::from_secs(1),
            )
            .expect("peer fills the ring");
        }
        // With a one-frame inbound queue, most of the ring is still uncommitted to the receiver when the read side is cancelled.
        let first = receiver.recv().await.expect("first frame");
        drop(first);
        read_cancel.cancel();

        let mut forwarded = 1usize;
        loop {
            match receiver.recv().await {
                Ok(InboundEvent::Frame(frame)) => {
                    assert_eq!(frame.header.corr, forwarded as u64 + 1);
                    forwarded += 1;
                }
                Ok(InboundEvent::Rejected(_)) => panic!("unexpected rejection"),
                Err(ReadClose::Cancelled) => break,
                Err(other) => panic!("unexpected close {other:?}"),
            }
        }
        assert_eq!(
            forwarded, depth,
            "every frame the peer committed before read cancellation is delivered before Cancelled"
        );
        assert!(!sender.is_retired());
        sender.finish();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits after finish")
            .expect("endpoint task joins");
    }

    #[tokio::test]
    async fn cancellation_reports_after_one_ring_depth_under_sustained_inbound() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            seat: _,
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            read_cancel,
            root,
        } = transport
            .prepare(ByteBudget::new(1 << 20), 64, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        let depth = ring_profile().geometry().ordinary_descriptors() as usize;
        let request = |corr: u64| EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr,
        };
        let deadline = || StdInstant::now() + Duration::from_secs(1);
        for corr in 1..=depth as u64 {
            peer.send(request(corr), &[1], deadline())
                .expect("peer fills the ring");
        }
        read_cancel.cancel();

        let mut forwarded = 0usize;
        let mut next_corr = depth as u64 + 1;
        loop {
            match receiver.recv().await {
                Ok(InboundEvent::Frame(frame)) => {
                    forwarded += 1;
                    drop(frame);
                    peer.send(request(next_corr), &[1], deadline())
                        .expect("peer refills the released slot");
                    next_corr += 1;
                }
                Ok(InboundEvent::Rejected(_)) => panic!("unexpected rejection"),
                Err(ReadClose::Cancelled) => break,
                Err(other) => panic!("unexpected close {other:?}"),
            }
            // Frames the peer filled before cancellation were already forwarded; after it, the
            // endpoint receives at most one descriptor depth more before reporting Cancelled.
            assert!(
                forwarded <= depth + ring_profile().descriptor_depth() as usize + 1,
                "a peer that refills every released slot must not postpone Cancelled past one descriptor depth"
            );
        }
        assert!(
            !sender.is_retired(),
            "read cancellation must leave the writer draining"
        );
        assert!(!root.is_cancelled());
        sender.finish();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits after finish")
            .expect("endpoint task joins");
    }

    #[tokio::test]
    async fn root_cancellation_is_observed_under_sustained_inbound() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender: _sender,
            mut receiver,
            io,
            root,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 64, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let mut io = tokio::spawn(io);
        let depth = ring_profile().geometry().ordinary_descriptors() as usize;
        let request = |corr: u64| EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr,
        };
        for corr in 1..=depth as u64 {
            peer.send(
                request(corr),
                &[1],
                StdInstant::now() + Duration::from_secs(1),
            )
            .expect("peer fills the ring");
        }
        let first = receiver.recv().await.expect("first frame");
        drop(first);
        root.cancel();
        let mut next_corr = depth as u64 + 1;
        let exited = tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                tokio::select! {
                    joined = &mut io => {
                        joined.expect("endpoint task joins");
                        return;
                    }
                    event = receiver.recv() => {
                        if let Ok(InboundEvent::Frame(frame)) = event {
                            drop(frame);
                            let _ = peer.send(
                                request(next_corr),
                                &[1],
                                StdInstant::now() + Duration::from_millis(100),
                            );
                            next_corr += 1;
                        }
                    }
                }
            }
        })
        .await;
        assert!(
            exited.is_ok(),
            "root cancellation must stop the endpoint while the peer keeps the ring full"
        );
    }

    #[tokio::test]
    async fn root_cancellation_is_observed_while_the_inbound_queue_is_full() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender: _sender,
            receiver,
            io,
            root,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 1, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        for corr in 1..=4u64 {
            peer.send(
                EnvelopeHeader {
                    len: 1,
                    ty: FrameType::Request,
                    flags: Flags::new(false, Priority::Interactive, false),
                    channel: 7,
                    epoch: 1,
                    corr,
                },
                &[1],
                StdInstant::now() + Duration::from_secs(1),
            )
            .expect("peer fills the ring");
        }
        // Nothing drains `receiver`, so the endpoint parks on a full inbound queue.
        tokio::time::sleep(Duration::from_millis(100)).await;
        root.cancel();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("root cancellation must stop an endpoint blocked on a full inbound queue")
            .expect("endpoint task joins");
        drop(receiver);
        drop(peer);
        let accounting = settled_accounting(&transport, |accounting| {
            accounting.active == ResourceCharges::ZERO
        })
        .await;
        assert_eq!(
            accounting.active,
            ResourceCharges::ZERO,
            "a cancelled endpoint over a healthy ring refunds its admission once the peer releases"
        );
    }

    #[tokio::test]
    async fn transport_fault_is_reported_while_the_inbound_queue_is_full() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 1, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        peer.send(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::Request,
                flags: Flags::new(false, Priority::Interactive, false),
                channel: 7,
                epoch: 1,
                corr: 1,
            },
            &[1],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes one frame");
        // Nothing drains `receiver`, so the one-frame queue is full when the fault lands.
        tokio::time::sleep(Duration::from_millis(100)).await;
        peer.to_host.enter_quarantine();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("a fault must retire the endpoint without waiting for the receiver to drain")
            .expect("endpoint task joins");
        assert!(sender.is_retired());
        assert!(matches!(receiver.recv().await, Ok(InboundEvent::Frame(_))));
        assert!(
            matches!(receiver.recv().await, Err(ReadClose::Corrupt(_))),
            "the terminal event follows the queued frame instead of a bare channel drop"
        );
    }

    #[tokio::test]
    async fn endpoint_panic_is_reported_while_the_inbound_queue_is_full() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        transport.set_publish_hook(Arc::new(|_, _, _, _| panic!("completion hook panics")));
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            root,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 1, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        peer.send(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::Request,
                flags: Flags::new(false, Priority::Interactive, false),
                channel: 7,
                epoch: 1,
                corr: 1,
            },
            &[1],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes one frame");
        // Nothing drains `receiver`, so the one-frame queue is full when the hook panics.
        tokio::time::sleep(Duration::from_millis(100)).await;
        let goodbye = OutboundFrame {
            bytes: crate::wire::encode_frame(
                FrameType::Goodbye,
                crate::wire::pure_header_flags(),
                crate::wire::FrameId::control(0),
                &[],
            )
            .expect("header-only frame encodes"),
            tail: Vec::new(),
            direct: None,
            charge: crate::wire::ByteCharge::none(),
            written: None,
            credit: None,
        };
        sender.send(goodbye).await.expect("frame admits");
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("a panicking endpoint exits without the receiver draining")
            .expect("endpoint task joins");
        assert!(sender.is_retired());
        assert!(root.is_cancelled());
        assert_eq!(transport.diagnostics()["endpoint_panic"]["observed"], 1);
        assert!(matches!(receiver.recv().await, Ok(InboundEvent::Frame(_))));
        assert!(
            matches!(
                receiver.recv().await,
                Err(ReadClose::Corrupt("shared-memory endpoint panicked"))
            ),
            "the panic reason follows the queued frame instead of a bare channel drop"
        );
    }

    #[tokio::test]
    async fn a_peer_still_attached_after_an_orderly_close_keeps_the_backing_charge_in_quarantine() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let begun = StdInstant::now();
        let PreparedRing {
            descriptor,
            descriptors,
            io,
            root,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        // The host retires the generation, as a channel-0 Goodbye does, while the peer keeps
        // both rings attached.
        root.cancel();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits")
            .expect("endpoint task joins");
        assert_eq!(
            transport.accounting().unwrap().active.workers,
            1,
            "the worker thread is still alive while it waits for the peer to release"
        );
        let accounting = settled_accounting(&transport, |accounting| {
            accounting.active == ResourceCharges::ZERO
        })
        .await;
        let held = begun.elapsed();
        assert_eq!(accounting.active, ResourceCharges::ZERO);
        assert_ne!(
            accounting.quarantined,
            ResourceCharges::ZERO,
            "the peer still maps both pools, so nothing is proved released"
        );
        // The charge moves two seconds behind the endpoint's exit (`docs/payload-pool-protocol.md`, Section 9).
        // The endpoint can exit ahead of the cancellation, since its sender is dropped where the connection is
        // prepared, so the time runs from ahead of that. A host that stalls for a second fails the upper bound,
        // as it fails the endpoint's exit above.
        assert!(
            (Duration::from_secs(2)..Duration::from_secs(3)).contains(&held),
            "the peer kept the charge active for {held:?}"
        );
        drop(peer);
    }

    /// A backing whose charge moved to quarantine was not proved released, so the released
    /// counters must not count it when the host-side handles unmap.
    #[tokio::test]
    async fn a_quarantined_backing_is_not_counted_as_released() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            io,
            root,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        root.cancel();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits")
            .expect("endpoint task joins");
        let accounting = settled_accounting(&transport, |accounting| {
            accounting.quarantined != ResourceCharges::ZERO
        })
        .await;
        assert_ne!(accounting.quarantined, ResourceCharges::ZERO);
        let snapshot = transport.return_snapshot();
        assert_eq!(
            snapshot.released_backings, 0,
            "a quarantined backing is still mapped by the peer and is not proved released"
        );
        assert_eq!(
            snapshot.live_backings, 0,
            "no host-side handle or lease keeps the quarantined backing mapped"
        );
        assert_eq!(transport.diagnostics()["returns"]["released_backings"], 0);
        drop(peer);
    }

    /// A frame the host still holds when its connection quarantines is an outstanding return on
    /// a live backing; quarantine must keep that obligation visible without counting the backing
    /// released while the peer keeps its rings.
    #[tokio::test]
    async fn a_host_held_lease_stays_observable_after_its_backing_quarantines() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (peer, held) = retired_beside_its_peer(&transport).await;
        let accounting = settled_accounting(&transport, |accounting| {
            accounting.quarantined != ResourceCharges::ZERO
        })
        .await;
        assert_ne!(accounting.quarantined, ResourceCharges::ZERO);
        let snapshot = transport.return_snapshot();
        assert_eq!(
            snapshot.outstanding, 1,
            "the host still owes the peer this frame's return"
        );
        assert_eq!(
            snapshot.live_backings, 1,
            "the backing the held frame maps is still live"
        );
        assert_eq!(snapshot.released_backings, 0);
        held.release().expect("release");
        let snapshot = transport.return_snapshot();
        assert_eq!(snapshot.outstanding, 0);
        assert_eq!(
            snapshot.released_backings, 0,
            "the host's last return proves nothing about a peer that keeps its rings"
        );
        drop(peer);
    }

    /// Retires a connection whose peer keeps its rings, and returns the peer with one frame of
    /// its that the host still holds. The endpoint thread quarantines the charge when the
    /// release grace ends.
    async fn retired_beside_its_peer(
        transport: &RingTransport,
    ) -> (RingClientEndpoint, InboundFrame) {
        let PreparedRing {
            descriptor,
            descriptors,
            sender: _sender,
            mut receiver,
            io,
            root,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        peer.send(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::Request,
                flags: Flags::new(false, Priority::Interactive, false),
                channel: 7,
                epoch: 1,
                corr: 1,
            },
            &[1],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes");
        let Ok(InboundEvent::Frame(held)) = receiver.recv().await else {
            panic!("the host receives the frame");
        };
        root.cancel();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits")
            .expect("endpoint task joins");
        (peer, held)
    }

    /// Active and quarantined connections and released backings, as one `host.status` reads them.
    fn status_counts(transport: &RingTransport) -> (u64, u64, u64) {
        let status = transport.diagnostics();
        let count = |value: &serde_json::Value| value.as_u64().expect("a count");
        (
            count(&status["accounting"]["active"]["client_instances"]),
            count(&status["accounting"]["quarantined"]["client_instances"]),
            count(&status["returns"]["released_backings"]),
        )
    }

    /// Rejects a host that keeps a quarantined charge after the peer dropped its rings, one that
    /// returns it when the first ring is gone, one that reads the doorbells for a status but not
    /// for a connect, and one that forgets the returned backings instead of counting them.
    #[tokio::test]
    async fn a_quarantined_charge_returns_once_the_peer_has_dropped_its_rings() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (peer, held) = retired_beside_its_peer(&transport).await;
        drop(held);
        wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        assert_eq!(status_counts(&transport), (0, 1, 0));
        let RingClientEndpoint { to_host, from_host } = peer;
        drop(from_host);
        assert_eq!(status_counts(&transport), (0, 1, 0));
        drop(to_host);
        assert_eq!(status_counts(&transport), (0, 0, 2));

        // The next connect reads the doorbells itself: no status is read behind this drop.
        let (peer, held) = retired_beside_its_peer(&transport).await;
        drop(held);
        wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        drop(peer);
        assert!(
            transport
                .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
                .is_ok(),
            "the returned charge gives a connection again"
        );
    }

    /// Rejects a host that returns every charge when one peer lets go, one that returns another's,
    /// and one that stops at the first quarantined connection.
    #[tokio::test]
    async fn five_quarantined_charges_return_with_their_own_peers() {
        let transport = RingTransport::for_ring_profile(process_limits(5).expect("five fit"));
        let mut peers = Vec::new();
        let mut held = Vec::new();
        for _ in 0..5 {
            let (peer, frame) = retired_beside_its_peer(&transport).await;
            peers.push(peer);
            held.push(frame);
        }
        wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        assert_eq!(status_counts(&transport), (0, 5, 0));
        // The second and the fourth stay, so peers let go ahead of, between and behind them. The
        // host keeps a frame of those two alone, so a charge of theirs that returns stays active.
        for index in [4, 2, 0] {
            drop(held.remove(index));
            drop(peers.remove(index));
        }
        assert_eq!(status_counts(&transport), (0, 2, 6));
        drop(peers);
        assert_eq!(status_counts(&transport), (2, 0, 8));
        drop(held);
        assert_eq!(status_counts(&transport), (0, 0, 10));

        let prepare = || transport.prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1));
        let given: Vec<_> = (0..5)
            .map(|_| prepare().expect("a connection is given"))
            .collect();
        assert!(prepare().is_err(), "no sixth connection is given");
        drop(given);
    }

    /// Rejects a prepare that gives up at its first look, one that counts each look as a refusal, and one that waits
    /// past its time.
    #[tokio::test]
    async fn a_connection_waits_for_the_room_of_one_that_ends() {
        let transport = Arc::new(RingTransport::for_ring_profile(per_connection_limits()));
        let first = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let prepare_within = |wait: Duration| {
            let transport = Arc::clone(&transport);
            let budget = ByteBudget::new(1 << 20);
            let room_by = StdInstant::now() + wait;
            tokio::task::spawn_blocking(move || {
                transport.prepare_held(
                    budget,
                    8,
                    Duration::from_secs(1),
                    None,
                    room_by,
                    Places::Clients,
                )
            })
        };
        let begun = StdInstant::now();
        let refused = prepare_within(Duration::from_millis(50)).await.unwrap();
        assert!(matches!(refused, Err(PrepareError::NoRoom)));
        assert!(begun.elapsed() >= Duration::from_millis(50));
        assert_eq!(transport.exhaustions.load(Ordering::Relaxed), 1);

        let waiting = prepare_within(Duration::from_secs(5));
        tokio::time::sleep(Duration::from_millis(30)).await;
        assert!(!waiting.is_finished(), "the first one still has the room");
        first.root.cancel();
        drop(first);
        assert!(waiting.await.unwrap().is_ok(), "the room came back");
        assert_eq!(transport.exhaustions.load(Ordering::Relaxed), 1);
    }

    /// Starts a connection that waits for room for an hour at the most, on a thread of its own, and returns once that
    /// thread has given the processor up in its wait, or has ended: whether it got its rings, its task, and its count of
    /// voluntary switches from ahead of the wait. A first run through a refused look, the status file or a send can wait
    /// for the disk, and each such wait counts as a voluntary switch, so the thread runs each once ahead of the count.
    /// One that the wait never lets go stays in it, on no runtime's thread.
    fn waiting_for_room(
        transport: Arc<RingTransport>,
    ) -> (std::sync::mpsc::Receiver<bool>, rustix::thread::Pid, u64) {
        let prepare = move |room_by: StdInstant| {
            let budget = ByteBudget::new(1 << 20);
            transport.prepare_held(
                budget,
                8,
                Duration::from_secs(1),
                None,
                room_by,
                Places::Clients,
            )
        };
        let (started, start) = std::sync::mpsc::channel();
        let (done, answer) = std::sync::mpsc::channel();
        let waiter = std::thread::spawn(move || {
            let task = rustix::thread::gettid();
            assert!(prepare(StdInstant::now()).is_err(), "the room is taken");
            for _ in 0..2 {
                started.send((task, voluntary_switches(task))).unwrap();
            }
            let prepared = prepare(StdInstant::now() + Duration::from_secs(3600));
            let _ = done.send(prepared.is_ok());
        });
        let (task, before) = start.iter().nth(1).expect("the waiting thread's start");
        let parked = (0..5_000).any(|_| {
            std::thread::sleep(Duration::from_millis(1));
            waiter.is_finished() || voluntary_switches(task) > before
        });
        assert!(parked, "the waiting thread gave the processor up");
        (answer, task, before)
    }

    /// Rejects a wait that finds the room of an endpoint that ends at its next look alone: the next look is an hour away
    /// here, so the end itself has to wake the connection that waits. While the first connection has the room the
    /// waiting thread stays parked for ten looks of the usual period: a wait that sleeps one such period at a time gives
    /// the processor up ten times and fails, and one that spins between its looks never gives it up and fails too.
    #[test]
    fn an_endpoint_that_ends_wakes_the_connection_that_waits_for_its_room() {
        let mut transport = RingTransport::for_ring_profile(per_connection_limits());
        transport.room_look = Duration::from_secs(3600);
        let transport = Arc::new(transport);
        let first = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let (woken, task, before) = waiting_for_room(Arc::clone(&transport));
        std::thread::sleep(10 * ROOM_LOOK);
        let early = woken.try_recv();
        assert_eq!(early.ok(), None, "the first one still has the room");
        let parks = voluntary_switches(task) - before;
        assert!(
            parks <= 3,
            "the waiting thread parked {parks} times while the first one had the room"
        );
        first.root.cancel();
        drop(first);
        let woken = woken.recv_timeout(Duration::from_secs(10));
        assert_eq!(
            woken.ok(),
            Some(true),
            "the end of the first one woke the wait"
        );
    }

    /// Rejects a wait that looks again only where an endpoint's end wakes it, or only at its deadline: room that comes
    /// back with no wake, here a charge that no endpoint holds, is found by the look of the usual period.
    #[test]
    fn a_connection_that_waits_finds_room_that_comes_back_with_no_wake() {
        let transport = Arc::new(RingTransport::for_ring_profile(per_connection_limits()));
        let held = transport.admission.admit(&transport.profile, None);
        let held = held.expect("the one room");
        let (found, _, _) = waiting_for_room(Arc::clone(&transport));
        drop(held);
        let found = found.recv_timeout(Duration::from_secs(10));
        assert_eq!(found.ok(), Some(true), "the look found the room");
    }

    /// Rejects a wait that parks for a whole look where less is left until `room_by`: the look is an hour away here, and
    /// the connection that waits is refused at its deadline, once.
    #[test]
    fn a_connection_that_waits_for_room_is_refused_at_its_deadline_and_not_at_its_next_look() {
        let mut transport = RingTransport::for_ring_profile(per_connection_limits());
        transport.room_look = Duration::from_secs(3600);
        let transport = Arc::new(transport);
        let waiter = Arc::clone(&transport);
        let prepare = move |room_by: StdInstant| {
            let budget = ByteBudget::new(1 << 20);
            waiter.prepare_held(
                budget,
                8,
                Duration::from_secs(1),
                None,
                room_by,
                Places::Clients,
            )
        };
        let _first = prepare(StdInstant::now()).expect("ring prepares");
        let (done, refused) = std::sync::mpsc::channel();
        // A thread of its own: one that parks for the hour stays in its wait.
        std::thread::spawn(move || {
            let refused = prepare(StdInstant::now() + Duration::from_millis(50));
            let _ = done.send(matches!(refused, Err(PrepareError::NoRoom)));
        });
        let refused = refused.recv_timeout(Duration::from_secs(10));
        assert_eq!(refused.ok(), Some(true), "the wait ended at its deadline");
        assert_eq!(transport.exhaustions.load(Ordering::Relaxed), 1);
    }

    /// Rejects a wait that starts again in full, and one that gives up, on a wake that brings no room: the look is an
    /// hour away here, the host's own connection ends while another client waits, and that client is refused at its
    /// deadline.
    #[test]
    fn a_connection_woken_by_the_other_class_is_still_refused_at_its_deadline() {
        let mut transport = RingTransport::for_host(1, 1, 1).expect("three fit");
        transport.room_look = Duration::from_secs(3600);
        let prepare = move |room_by: StdInstant, places: Places| {
            let budget = ByteBudget::new(1 << 20);
            transport.prepare_held(budget, 8, Duration::from_secs(1), None, room_by, places)
        };
        let _client = prepare(StdInstant::now(), Places::Clients).expect("the room of a client");
        let own = prepare(StdInstant::now(), Places::Own).expect("its own room");
        let room_by = StdInstant::now() + Duration::from_millis(300);
        let (done, refused) = std::sync::mpsc::channel();
        // A thread of its own: one that parks for the hour stays in its wait.
        std::thread::spawn(move || {
            let refused = prepare(room_by, Places::Clients);
            let _ = done.send(matches!(refused, Err(PrepareError::NoRoom)));
        });
        // The wake comes once the other client waits, and well ahead of its deadline.
        std::thread::sleep(Duration::from_millis(100));
        own.root.cancel();
        drop(own);
        let refused = refused.recv_timeout(Duration::from_secs(10));
        assert_eq!(refused.ok(), Some(true), "the wait ended at its deadline");
        assert!(StdInstant::now() >= room_by, "and not ahead of it");
    }

    /// Rejects one room for two kinds: a client would take that of the host's own process or of an operator's command,
    /// behind connections that have ended and whose peers still hold their rings.
    #[tokio::test]
    async fn no_other_client_takes_the_room_of_the_hosts_own_process() {
        let transport = RingTransport::for_host(1, 1, 1).expect("three fit");
        let prepare = |places: Places| {
            let budget = ByteBudget::new(1 << 20);
            let wait = Duration::from_secs(1);
            transport.prepare_held(budget, 8, wait, None, StdInstant::now(), places)
        };
        let _client = prepare(Places::Clients).expect("the room of a client");
        assert!(matches!(
            prepare(Places::Clients),
            Err(PrepareError::NoRoom)
        ));
        let _own = prepare(Places::Own).expect("its own room");
        assert!(matches!(prepare(Places::Own), Err(PrepareError::NoRoom)));
        let _command = prepare(Places::Commands).expect("the room of a command");
        assert!(matches!(
            prepare(Places::Commands),
            Err(PrepareError::NoRoom)
        ));
        let status = transport.diagnostics();
        assert_eq!(status["accounting"]["active"]["client_instances"], 3);
        assert_eq!(status["bounds"]["client_instances"], 3);
    }

    /// Rejects a pass that drops its record of a connection whose peer let go before the charge
    /// moved to quarantine: nothing would return that charge.
    #[test]
    fn a_release_read_before_the_charge_is_quarantined_returns_it_on_a_later_pass() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (worker, charge) = transport
            .admission
            .admit(&transport.profile, None)
            .unwrap()
            .split();
        drop(worker);
        let charge = Arc::new(charge);
        let rings = DuplexRing::create(&transport.profile).unwrap();
        rings.retain_charge(Arc::clone(&charge));
        transport.backings.register(&rings);
        let doorbells = data_doorbells(&rings).unwrap();
        transport
            .backings
            .quarantine(&rings, doorbells, Arc::clone(&charge));
        // The peer's ends were never handed out, so they close here.
        drop(rings);
        assert_eq!(status_counts(&transport), (1, 0, 0));
        charge.quarantine().unwrap();
        drop(charge);
        assert_eq!(status_counts(&transport), (0, 0, 2));
    }

    /// Rejects a host that refunds the returned charge while it still maps one of the backings
    /// through a lease of its own, and one that counts that backing as released.
    #[tokio::test]
    async fn a_returned_charge_stays_active_while_the_host_holds_a_lease() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (peer, held) = retired_beside_its_peer(&transport).await;
        wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        assert_eq!(status_counts(&transport), (0, 1, 0));
        drop(peer);
        assert_eq!(status_counts(&transport), (1, 0, 1));
        let prepare = || transport.prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1));
        assert!(
            prepare().is_err(),
            "the host's lease still holds the charge"
        );
        held.release().expect("release");
        assert_eq!(status_counts(&transport), (0, 0, 2));
        assert!(prepare().is_ok(), "the refunded charge gives a connection");
    }

    #[test]
    fn a_doorbell_with_a_queued_token_ahead_of_end_of_file_still_reads_as_released() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let peer = rings.first.attachment().unwrap().attach().unwrap();
        assert_eq!(peer.arm_data_wait(), Ok(true), "the peer parks on data");
        let mut reservation = rings
            .first
            .try_reserve(1, shm_transport::backend::ring::body_header(1).unwrap())
            .unwrap();
        reservation.write(&[1]).unwrap();
        reservation.commit(1).unwrap();
        // The peer exits with the publication's token unread, which Linux reports to the host's
        // end as `ECONNRESET` on the first read and end-of-file on the next.
        drop(peer);
        assert!(doorbell_at_eof(&data_doorbells(&rings).unwrap()[0]));
    }

    /// How often the thread `task` of this process gave the processor up of its own accord.
    fn voluntary_switches(task: rustix::thread::Pid) -> u64 {
        let status = std::fs::read_to_string(format!("/proc/self/task/{task}/status")).unwrap();
        let count = status
            .lines()
            .find_map(|row| row.strip_prefix("voluntary_ctxt_switches:"))
            .unwrap();
        count.trim().parse().unwrap()
    }

    /// Runs the wait on a spare pair of doorbells, to its deadline and then to a release, and reads the
    /// status file, on the calling thread. A first run through that code can wait for the disk to bring its
    /// pages in, and each such wait counts as a voluntary switch; a counted wait comes behind this one.
    fn warm_the_wait() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let doorbells = data_doorbells(&rings).unwrap();
        let ends = [&rings.first, &rings.second].map(|ring| ring.attachment().unwrap());
        assert!(!await_peer_release(&doorbells, Duration::from_millis(1)));
        drop(ends);
        assert!(await_peer_release(&doorbells, Duration::from_millis(1)));
        voluntary_switches(rustix::thread::gettid());
    }

    /// The answer of a wait for a peer's release, and how often its thread parked. `peer` takes the peer's ends
    /// of the two doorbells once that thread has given the processor up or ended, or after 5,000 looks for that,
    /// so that a wait that spins ends too.
    fn wait_beside(grace: Duration, peer: impl FnOnce([UnixStream; 2])) -> (bool, u64) {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let doorbells = data_doorbells(&rings).unwrap();
        let ends = [&rings.first, &rings.second].map(|ring| {
            let ([_, end, _], _) = ring.attachment().unwrap().into_parts();
            UnixStream::from(end)
        });
        let (started, start) = std::sync::mpsc::channel();
        let wait = std::thread::spawn(move || {
            warm_the_wait();
            let task = rustix::thread::gettid();
            started.send((task, voluntary_switches(task))).unwrap();
            // The count starts behind the send, whose first run can wait for the disk as the wait's can.
            let before = voluntary_switches(task);
            let released = await_peer_release(&doorbells, grace);
            (released, voluntary_switches(task) - before)
        });
        let (task, before) = start.recv().unwrap();
        let _ = (0..5_000).find(|_| {
            std::thread::sleep(Duration::from_millis(1));
            wait.is_finished() || voluntary_switches(task) > before
        });
        peer(ends);
        wait.join().unwrap()
    }

    /// The wait for a peer's release parks until a doorbell reads end-of-file, so the waiting thread gives the
    /// processor up once or twice for a peer that writes thirty wake tokens to each of its rings and lets go
    /// behind them. The test takes a third time as slack. A wait that each token wakes, or that looks at the
    /// doorbells every 10 ms, gives it up some thirty times and fails, and so does a wait that spins, which
    /// never gives it up. A peer that writes the same tokens and keeps both ends is not released: a wait that
    /// takes a doorbell which a token made readable for one at its end answers that it is.
    #[test]
    fn the_wait_for_a_peers_release_parks_past_wake_tokens_until_end_of_file() {
        use std::io::Write;
        let tokens = |ends: &mut [UnixStream; 2]| {
            for _ in 0..30 {
                std::thread::sleep(Duration::from_millis(10));
                for end in ends.iter_mut() {
                    end.write_all(&[1]).unwrap();
                }
            }
        };
        let (released, parked) = wait_beside(Duration::from_secs(30), |mut ends| tokens(&mut ends));
        assert!(released);
        assert!(
            (1..=3).contains(&parked),
            "the waiting thread parked {parked} times"
        );
        let mut kept = None;
        let (released, _) = wait_beside(Duration::from_millis(100), |mut ends| {
            tokens(&mut ends);
            kept = Some(ends);
        });
        assert!(!released, "the peer wrote tokens and kept both of its ends");
    }

    /// The two doorbells share one grace of 1 s, and a peer has all of it. One that lets its first ring go 0.3 s
    /// into the grace and its second at 0.6 s is released: a wait that gives up at half the grace reads it as not
    /// released. One that lets its first ring go at 0.8 s and its second at 1.5 s is not released: a wait that
    /// gives the second doorbell a grace of its own runs to 1.8 s and reads that peer as released. For each peer
    /// the thread parks once on each doorbell, and the test takes a third time as slack: a wait that looks every
    /// 250 ms parks four times or more for the second peer, whether or not the peer's close also wakes it. On a
    /// loaded host a peer that runs 0.4 s late lets its second ring go behind the grace, and a waiting thread
    /// that wakes half a second late finds the second ring gone at its last look; each fails this test with no
    /// fault in the wait. Where the second peer's first ring goes 0.2 s late, the wait ends ahead of the second
    /// doorbell, and the test then passes without asking it.
    #[test]
    fn the_second_doorbell_has_what_the_first_left_of_the_grace() {
        for (first_gone, second_gone, inside) in [(300, 600, true), (800, 1_500, false)] {
            let (released, parked) = wait_beside(Duration::from_secs(1), |[first, second]| {
                std::thread::sleep(Duration::from_millis(first_gone));
                drop(first);
                std::thread::sleep(Duration::from_millis(second_gone - first_gone));
                drop(second);
            });
            assert_eq!(
                released, inside,
                "rings let go {first_gone} ms and {second_gone} ms into a grace of 1 s"
            );
            assert!(
                (1..=3).contains(&parked),
                "the waiting thread parked {parked} times for rings let go {first_gone} ms and {second_gone} ms in"
            );
        }
    }

    /// A peer that drops its first ring and keeps the second is not released, also where the second doorbell is
    /// readable during the wait: it holds one token more than a look reads, so a look leaves it readable. The
    /// peer's end of the second doorbell stands for the ring it keeps. A wait that asks the first doorbell alone,
    /// or takes a readable doorbell for one at end-of-file, answers that the peer released; an endpoint would then
    /// leave the charge out of quarantine while the peer holds that ring. With under a second left and one
    /// doorbell at end-of-file the wait still parks: one that spins there parks 0 times. `LOOK` restates what one
    /// look of `doorbell_at_eof` reads, and the test fails where the two differ, so they change together. With no
    /// time left the wait still takes its one look and sees a peer that has let go.
    #[test]
    fn a_peer_that_keeps_its_second_ring_is_not_released() {
        use std::io::{Read, Write};
        const LOOK: usize = 16 * 4096;
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let doorbells = data_doorbells(&rings).unwrap();
        drop(rings.first.attachment().unwrap());
        let ([_, kept, _], _) = rings.second.attachment().unwrap().into_parts();
        let mut kept = UnixStream::from(kept);
        kept.write_all(&[1; LOOK + 1]).unwrap();
        assert!(!doorbell_at_eof(&doorbells[1]));
        let left = (&doorbells[1]).read(&mut [0; 2]).ok();
        assert_eq!(left, Some(1), "one look reads LOOK bytes");
        kept.write_all(&[1; LOOK + 1]).unwrap();
        warm_the_wait();
        let before = voluntary_switches(rustix::thread::gettid());
        assert!(!await_peer_release(&doorbells, Duration::from_millis(100)));
        let parked = voluntary_switches(rustix::thread::gettid()) - before;
        assert!(
            (1..=3).contains(&parked),
            "the waiting thread parked {parked} times"
        );
        // Two looks end at a token ahead of the end-of-file that the third one reads. The peer has closed by
        // then, so none of them is waited for: a wait that sleeps between its looks parks twice.
        kept.write_all(&[1; 2 * LOOK + 1]).unwrap();
        drop(kept);
        let before = voluntary_switches(rustix::thread::gettid());
        assert!(await_peer_release(&doorbells, Duration::from_secs(30)));
        let parked = voluntary_switches(rustix::thread::gettid()) - before;
        assert!(parked <= 1, "the waiting thread parked {parked} times");
        assert!(
            await_peer_release(&doorbells, Duration::ZERO),
            "a wait with no time left takes one look"
        );
    }

    #[tokio::test]
    async fn a_lease_the_peer_keeps_after_closing_holds_the_backing_charge_in_quarantine() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        let frame = OutboundFrame {
            bytes: crate::wire::encode_frame(
                FrameType::Response,
                Flags::new(false, Priority::Interactive, false),
                crate::wire::FrameId {
                    channel: 7,
                    epoch: 1,
                    corr: 1,
                },
                &[9],
            )
            .expect("frame encodes"),
            tail: Vec::new(),
            direct: None,
            charge: crate::wire::ByteCharge::none(),
            written: None,
            credit: None,
        };
        sender.send(frame).await.expect("frame admits");
        let deadline = StdInstant::now() + Duration::from_secs(1);
        let held = loop {
            if let Some(lease) = peer.from_host.try_receive().expect("receive") {
                break lease;
            }
            assert!(
                peer.from_host.wait_for_data(deadline).expect("wait"),
                "frame arrives"
            );
        };
        let RingClientEndpoint { to_host, from_host } = peer;
        drop(to_host);
        drop(from_host);
        assert!(matches!(receiver.recv().await, Err(ReadClose::Corrupt(_))));
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits after the peer closes")
            .expect("endpoint task joins");
        let accounting = settled_accounting(&transport, |accounting| {
            accounting.active == ResourceCharges::ZERO
        })
        .await;
        assert_eq!(held.to_vec().expect("copy"), [9]);
        assert_ne!(
            accounting.quarantined,
            ResourceCharges::ZERO,
            "the peer still maps the host-to-peer pool through its lease"
        );
        assert_eq!(status_counts(&transport), (0, 1, 0));
        held.release().expect("release");
        assert_eq!(status_counts(&transport), (0, 0, 2));
    }

    #[tokio::test]
    async fn peer_close_refunds_admission_although_the_backend_quarantines_the_ring() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        peer.send(
            EnvelopeHeader {
                len: 0,
                ty: FrameType::Goodbye,
                flags: crate::wire::pure_header_flags(),
                channel: 0,
                epoch: 0,
                corr: 0,
            },
            &[],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes Goodbye");
        // An orderly peer closes its attachment right after Goodbye, before the host cancels the generation.
        drop(peer);
        assert!(matches!(
            receiver.recv().await,
            Ok(InboundEvent::Frame(frame)) if frame.header.ty == FrameType::Goodbye
        ));
        assert!(
            matches!(receiver.recv().await, Err(ReadClose::Corrupt(_))),
            "the closed doorbell still ends the read side as a transport fault"
        );
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits after the peer closes")
            .expect("endpoint task joins");
        assert!(sender.is_retired());

        let accounting = settled_accounting(&transport, |accounting| {
            accounting.active == ResourceCharges::ZERO
        })
        .await;
        assert_eq!(accounting.active, ResourceCharges::ZERO);
        assert_eq!(
            accounting.quarantined,
            ResourceCharges::ZERO,
            "a peer that released its attachment does not consume host capacity"
        );
        assert!(
            transport
                .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
                .is_ok(),
            "the next connection admits after an orderly peer close"
        );
    }

    #[tokio::test]
    async fn root_cancellation_ends_a_budget_wait() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let budget = ByteBudget::new(1);
        let _held = budget.try_charge(1).expect("hold the only byte");
        let PreparedRing {
            descriptor,
            descriptors,
            sender: _sender,
            receiver: _receiver,
            io,
            root,
            ..
        } = transport
            .prepare(budget.clone(), 8, Duration::from_secs(30))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        peer.send(
            EnvelopeHeader {
                len: 1,
                ty: FrameType::Request,
                flags: Flags::new(false, Priority::Interactive, false),
                channel: 7,
                epoch: 1,
                corr: 1,
            },
            &[1],
            StdInstant::now() + Duration::from_secs(1),
        )
        .expect("peer publishes one frame");
        // The held byte parks the endpoint in the ingress wait for this frame.
        tokio::time::sleep(Duration::from_millis(100)).await;
        root.cancel();
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("root cancellation must end a budget wait well before the frame deadline")
            .expect("endpoint task joins");
        drop(peer);
        let accounting = settled_accounting(&transport, |accounting| {
            accounting.active == ResourceCharges::ZERO
        })
        .await;
        assert_eq!(accounting.active, ResourceCharges::ZERO);
    }

    #[test]
    fn a_commit_past_the_write_deadline_is_refused() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Response,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let deadline = StdInstant::now() + Duration::from_millis(20);
        let direct = DirectFrame::new(
            header,
            1,
            Box::new(|writer| {
                std::thread::sleep(Duration::from_millis(60));
                writer.write_all(&[1])
            }),
        );
        let reservation = rings
            .first
            .try_reserve(1, direct.header())
            .expect("reservation");
        assert_eq!(
            publish_direct(reservation, direct, 1, deadline),
            Err(DirectFailure::Commit),
            "a serializer that finishes after the deadline must not publish, and its whole body is not a serializer failure"
        );
        let attached = rings.first.attachment().unwrap().attach().unwrap();
        assert!(
            attached.try_receive().unwrap().is_none(),
            "the aborted reservation leaves no frame in the ring"
        );
    }

    #[test]
    fn a_client_send_past_its_frame_deadline_publishes_nothing() {
        // Capacity is free, so the reservation succeeds although the frame deadline has passed.
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let (descriptor, descriptors) = worker_descriptor(&rings).expect("descriptor");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let header = EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let now = StdInstant::now();
        assert_eq!(peer.send(header, &[1], now), Err(SendFailure::Deadline));
        assert!(
            rings.second.try_receive().unwrap().is_none(),
            "the aborted reservation leaves no frame in the ring"
        );
        let live_deadline = StdInstant::now() + Duration::from_secs(1);
        peer.send(header, &[1], live_deadline)
            .expect("a live frame deadline publishes");
        assert!(rings.second.try_receive().unwrap().is_some());
    }

    /// Both client publication paths classify a frame's inventory the same way: with ordinary
    /// descriptor headroom exhausted, a pure-header `Pong` publishes from the control reserve
    /// through `send` as it does through `try_send_bounded`, while a data frame stays refused.
    #[test]
    fn client_send_and_try_send_share_the_frame_inventory() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let (descriptor, descriptors) = worker_descriptor(&rings).expect("descriptor");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let request = |corr| EnvelopeHeader {
            len: 1,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr,
        };
        let deadline = StdInstant::now() + Duration::from_millis(200);
        let ordinary = u64::from(rings.second.geometry().ordinary_descriptors());
        for corr in 1..=ordinary {
            assert_eq!(
                peer.try_send_bounded(request(corr), &[1], deadline),
                Ok(TrySend::Published)
            );
        }
        assert_eq!(
            peer.try_send_bounded(request(ordinary + 1), &[1], deadline),
            Ok(TrySend::Exhausted),
            "ordinary descriptor headroom is exhausted"
        );
        let pong = EnvelopeHeader {
            len: 0,
            ty: FrameType::Pong,
            flags: crate::wire::pure_header_flags(),
            channel: 0,
            epoch: 1,
            corr: 99,
        };
        peer.send(pong, &[], deadline)
            .expect("a control publishes from its reserve past exhausted ordinary headroom");
        assert_eq!(
            peer.send(request(ordinary + 1), &[1], deadline),
            Err(SendFailure::Deadline),
            "a data frame still waits on ordinary headroom until its deadline"
        );
    }

    #[tokio::test]
    async fn quarantined_ring_moves_its_charges_to_the_quarantined_bucket() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let PreparedRing {
            descriptor,
            descriptors,
            sender,
            mut receiver,
            io,
            ..
        } = transport
            .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
            .expect("ring prepares");
        let peer = RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors)
            .expect("peer attaches");
        let io = tokio::spawn(io);
        let charges = ring_profile().charges();
        assert_eq!(transport.accounting().unwrap().active, charges);

        peer.to_host.enter_quarantine();
        assert!(
            matches!(receiver.recv().await, Err(ReadClose::Corrupt(_))),
            "a quarantined ring is a transport fault, not a clean close"
        );
        tokio::time::timeout(Duration::from_secs(1), io)
            .await
            .expect("endpoint exits after quarantine")
            .expect("endpoint task joins");
        assert!(sender.is_retired());

        let accounting = settled_accounting(&transport, |accounting| {
            accounting.active == ResourceCharges::ZERO
        })
        .await;
        assert_eq!(accounting.active, ResourceCharges::ZERO);
        assert_eq!(
            accounting.quarantined,
            ResourceCharges {
                workers: 0,
                pinned_workers: 0,
                ..charges
            },
            "a quarantined ring keeps its memory charges and refunds only its workers"
        );
        assert!(
            transport
                .prepare(ByteBudget::new(1 << 20), 8, Duration::from_secs(1))
                .is_err(),
            "quarantined charges still count against the admission limit"
        );
    }

    fn frame(ty: FrameType, channel: u16, corr: u64, body: &[u8]) -> OutboundFrame {
        let flags = if body.is_empty() && ty.is_pure_header() {
            crate::wire::pure_header_flags()
        } else {
            Flags::new(false, Priority::Interactive, ty != FrameType::StreamData)
        };
        let id = if channel == 0 {
            crate::wire::FrameId::control(corr)
        } else {
            crate::wire::FrameId::routed(crate::handler::RouteHandle { channel, epoch: 1 }, corr)
        };
        let (bytes, tail) =
            crate::wire::encode_split_frame(ty, flags, id, body.to_vec()).expect("frame encodes");
        OutboundFrame {
            bytes,
            tail,
            direct: None,
            charge: crate::wire::ByteCharge::none(),
            written: None,
            credit: None,
        }
    }

    /// Holds every block of the smallest ordinary class on the consumer side so an ordinary
    /// frame of that class blocks while descriptors and reserves stay free.
    fn exhaust_smallest_class(
        producer: &Ring,
        consumer: &Ring,
    ) -> Vec<shm_transport::lease::PayloadLease> {
        let count = producer
            .geometry()
            .class(shm_transport::pool::BlockClass::Ordinary(0))
            .count;
        (0..count)
            .map(|_| {
                let mut reservation = producer
                    .try_reserve(1, shm_transport::backend::ring::body_header(1).unwrap())
                    .expect("fill reservation");
                reservation.write(&[1]).unwrap();
                reservation.commit(1).unwrap();
                consumer.try_receive().unwrap().expect("filled frame")
            })
            .collect()
    }

    /// A valid `writer_queue_frames` may be as large as `Semaphore::MAX_PERMITS`; the pending
    /// set must not allocate that depth up front.
    #[test]
    fn a_publisher_does_not_preallocate_its_configured_depth() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let publisher = Publisher::new(
            &rings.first,
            tokio::sync::Semaphore::MAX_PERMITS,
            Duration::from_secs(1),
            PublishObservers::default(),
        );
        assert!(publisher.can_accept());
        assert_eq!(publisher.pending.capacity(), 0);
    }

    /// A failed return doorbell makes `into_private` return `PrivateCopyError::Transport`.
    #[test]
    fn into_private_reports_a_failed_return_wake_as_a_transport_error() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let mut held = exhaust_smallest_class(&rings.first, &consumer);
        let lease = held.pop().unwrap();
        assert_eq!(
            rings.first.arm_capacity_wait(Inventory::Ordinary, 1),
            Ok(true),
            "the producer parks, so the return must ring the doorbell"
        );
        // Dropping the producer closes its doorbell ends; the return's wake now fails.
        drop(rings);
        let header = EnvelopeHeader {
            len: lease.len() as u32,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 0,
            epoch: 0,
            corr: 1,
        };
        let budget = ByteBudget::new(16);
        let charge = budget.try_charge(lease.len()).unwrap();
        let frame = InboundFrame::new(header, lease, charge);
        assert_eq!(
            frame.into_private().err(),
            Some(crate::frame_channel::PrivateCopyError::Transport),
            "a failed return wake is a transport failure, not a private frame"
        );
        drop(held);
    }

    #[test]
    fn eligible_controls_and_unrelated_terminals_publish_past_a_blocked_ordinary_ticket() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let held = exhaust_smallest_class(&rings.first, &consumer);
        let published = Arc::new(Mutex::new(Vec::new()));
        let observed = Arc::clone(&published);
        let hook: PublishHook = Arc::new(move |ty, channel, _, _| {
            observed.lock().unwrap().push((ty, channel));
        });
        let mut publisher = Publisher::new(
            &rings.first,
            16,
            Duration::from_secs(5),
            PublishObservers::with_hook(hook),
        );
        // Ordinary data of the exhausted class blocks at the head.
        publisher.push(frame(FrameType::StreamData, 7, 1, b"data"));
        // Behind it: a Ping, an unrelated error terminal, this stream's own terminal, a second
        // unrelated stream's prefix and terminal, and Goodbye.
        publisher.push(frame(FrameType::Ping, 0, 9, &[]));
        publisher.push(frame(
            FrameType::Error,
            7,
            2,
            br#"{"code":"x","message":"y"}"#,
        ));
        publisher.push(frame(FrameType::StreamEnd, 7, 1, &[]));
        publisher.push(frame(FrameType::StreamData, 7, 3, b"more"));
        publisher.push(frame(FrameType::StreamEnd, 7, 3, &[]));
        publisher.push(frame(FrameType::Goodbye, 0, 0, &[]));
        publisher.pump(&rings.first).expect("pump");
        assert_eq!(
            *published.lock().unwrap(),
            vec![(FrameType::Ping, 0), (FrameType::Error, 7)],
            "only the Ping and the unrelated terminal bypass; a terminal never skips its own \
             prefix and Goodbye follows every admitted frame"
        );
        assert!(publisher.has_pending());
        // Returning one block from another thread frees the head; everything drains in order.
        let mut held = held;
        let returned = held.pop().unwrap();
        std::thread::spawn(move || drop(returned)).join().unwrap();
        publisher.pump(&rings.first).expect("pump after return");
        assert_eq!(
            published.lock().unwrap()[2..],
            [(FrameType::StreamData, 7), (FrameType::StreamEnd, 7)],
            "one returned block admits exactly the blocked head; its terminal then follows              from the terminal reserve, while the next stream's data blocks again"
        );
        assert!(publisher.has_pending());
        drop(held.pop());
        publisher.pump(&rings.first).expect("pump");
        assert_eq!(
            published.lock().unwrap()[4..],
            [
                (FrameType::StreamData, 7),
                (FrameType::StreamEnd, 7),
                (FrameType::Goodbye, 0)
            ],
            "the remaining frames keep admission order once capacity returns"
        );
        assert!(!publisher.has_pending());
        drop(held);
    }

    #[test]
    fn an_unreserved_direct_serializer_never_runs_and_a_reserved_one_runs_once() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let held = exhaust_smallest_class(&rings.first, &consumer);
        let runs = Arc::new(AtomicU64::new(0));
        let counted = Arc::clone(&runs);
        let header = EnvelopeHeader {
            len: 3,
            ty: FrameType::Response,
            flags: Flags::new(false, Priority::Interactive, true),
            channel: 7,
            epoch: 1,
            corr: 4,
        };
        let direct = DirectFrame::new(
            header,
            3,
            Box::new(move |writer| {
                counted.fetch_add(1, Ordering::SeqCst);
                writer.write_all(b"abc")
            }),
        );
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_secs(5),
            PublishObservers::default(),
        );
        publisher.push(OutboundFrame {
            bytes: Vec::new(),
            tail: Vec::new(),
            direct: Some(direct),
            charge: crate::wire::ByteCharge::none(),
            written: None,
            credit: None,
        });
        for _ in 0..3 {
            publisher.pump(&rings.first).expect("blocked pump");
        }
        assert_eq!(
            runs.load(Ordering::SeqCst),
            0,
            "no reservation, no serialization"
        );
        drop(held);
        publisher.pump(&rings.first).expect("pump after returns");
        assert_eq!(
            runs.load(Ordering::SeqCst),
            1,
            "one reservation, one serialization"
        );
        let lease = consumer.try_receive().unwrap().expect("published");
        assert_eq!(lease.to_vec().unwrap(), b"abc");
    }

    /// T3: a direct frame's egress charge is exactly its body plus header while the frame waits for ring capacity and while it serializes, and returns only once the frame publishes; a serializer that underfills, overfills, fails, or panics publishes nothing and returns the charge.
    #[test]
    fn a_direct_frame_holds_body_plus_header_until_commit_or_returns_it_on_failure() {
        const LEN: usize = 3;
        let charged = LEN + crate::wire::HEADER_LEN;
        let header = EnvelopeHeader {
            len: LEN as u32,
            ty: FrameType::Response,
            flags: Flags::new(false, Priority::Interactive, true),
            channel: 7,
            epoch: 1,
            corr: 4,
        };
        let arms: [(&str, crate::frame_channel::DirectWrite); 5] = [
            ("exact", Box::new(|writer| writer.write_all(b"abc"))),
            ("underfill", Box::new(|writer| writer.write_all(b"ab"))),
            ("overflow", Box::new(|writer| writer.write_all(b"abcd"))),
            (
                "error",
                Box::new(|writer| {
                    writer.write_all(b"a")?;
                    Err(io::Error::other("injected"))
                }),
            ),
            (
                "panic",
                Box::new(|writer| {
                    writer.write_all(b"a")?;
                    panic!("injected serializer panic")
                }),
            ),
        ];
        for (arm, serializer) in arms {
            let rings = DuplexRing::create(&ring_profile()).unwrap();
            let consumer = rings.first.attachment().unwrap().attach().unwrap();
            let held = exhaust_smallest_class(&rings.first, &consumer);
            let budget = ByteBudget::new(1024);
            let charge = budget.try_charge(charged).unwrap();
            let charged_while = |budget: &ByteBudget| 1024 - budget.available();
            let during = Arc::new(AtomicU64::new(u64::MAX));
            let (probe, observed) = (budget.clone(), Arc::clone(&during));
            let serializer: crate::frame_channel::DirectWrite = Box::new(move |writer| {
                observed.store((1024 - probe.available()) as u64, Ordering::SeqCst);
                serializer(writer)
            });
            let observers = PublishObservers::default();
            let failures = Arc::clone(&observers.direct_serialize_failures);
            let mut publisher = Publisher::new(&rings.first, 4, Duration::from_secs(5), observers);
            publisher.push(OutboundFrame {
                bytes: Vec::new(),
                tail: Vec::new(),
                direct: Some(DirectFrame::new(header, LEN, serializer)),
                charge,
                written: None,
                credit: None,
            });
            publisher.pump(&rings.first).expect("blocked pump");
            assert_eq!(charged_while(&budget), charged, "{arm}: held while pending");
            drop(held);
            let pumped = publisher.pump(&rings.first);
            assert_eq!(
                during.load(Ordering::SeqCst),
                charged as u64,
                "{arm}: held while serializing"
            );
            assert_eq!(
                charged_while(&budget),
                0,
                "{arm}: returned after the attempt"
            );
            assert!(!publisher.has_pending(), "{arm}");
            let received = consumer.try_receive().unwrap();
            if arm == "exact" {
                pumped.expect("exact publishes");
                assert_eq!(received.expect("published").to_vec().unwrap(), b"abc");
                assert_eq!(failures.load(Ordering::SeqCst), 0, "{arm}: nothing failed");
            } else {
                assert!(pumped.is_err(), "{arm}: the failure reaches the endpoint");
                assert_eq!(
                    failures.load(Ordering::SeqCst),
                    1,
                    "{arm}: the failed body is counted once"
                );
                assert!(received.is_none(), "{arm}: no partial frame is visible");
                assert!(
                    rings.first.try_reserve(LEN, header.encode()).is_ok(),
                    "{arm}: the aborted reservation leaves its slot reusable"
                );
            }
        }
    }

    #[test]
    fn a_terminal_credit_returns_with_its_block_not_with_settlement() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let credits = Arc::new(tokio::sync::Semaphore::new(1));
        let credit = credits.clone().try_acquire_owned().unwrap();
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_secs(5),
            PublishObservers::default(),
        );
        let mut terminal = frame(FrameType::Error, 7, 1, br#"{"code":"x","message":"y"}"#);
        terminal.credit = Some(credit);
        publisher.push(terminal);
        publisher.pump(&rings.first).expect("publish");
        assert_eq!(
            credits.available_permits(),
            0,
            "published, still held by the peer"
        );
        let lease = consumer.try_receive().unwrap().expect("terminal");
        publisher.pump(&rings.first).expect("pump while held");
        assert_eq!(
            credits.available_permits(),
            0,
            "consumed, still not returned"
        );
        lease.release().unwrap();
        publisher.pump(&rings.first).expect("pump after return");
        assert_eq!(
            credits.available_permits(),
            1,
            "the block returned, so the credit did"
        );
    }

    /// A second terminal reuses the block the first one returned; the credit on the second
    /// frame stays held until the peer releases that publication.
    #[test]
    fn a_credit_on_a_reused_block_waits_for_the_new_publication_to_return() {
        enum Peer {
            ReceiveAndRelease,
            ReceiveAndHold,
            ReleaseHeld,
        }
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let attachment = rings.first.attachment().unwrap();
        let (command_tx, command_rx) = std::sync::mpsc::channel::<Peer>();
        let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
        let peer = std::thread::spawn(move || {
            let consumer = attachment.attach().unwrap();
            let mut held = None;
            while let Ok(command) = command_rx.recv() {
                match command {
                    Peer::ReceiveAndRelease => {
                        consumer.try_receive().unwrap().unwrap().release().unwrap();
                    }
                    Peer::ReceiveAndHold => {
                        held = Some(consumer.try_receive().unwrap().unwrap());
                    }
                    Peer::ReleaseHeld => {
                        held.take().unwrap().release().unwrap();
                    }
                }
                done_tx.send(()).unwrap();
            }
        });
        let publications = Arc::new(AtomicU64::new(0));
        let hook_publications = Arc::clone(&publications);
        let hook_commands = command_tx.clone();
        let hook_done = Arc::new(Mutex::new(done_rx));
        let hook_wait = Arc::clone(&hook_done);
        let hook: PublishHook = Arc::new(move |_, _, _, _| {
            let command = if hook_publications.fetch_add(1, Ordering::SeqCst) == 0 {
                Peer::ReceiveAndRelease
            } else {
                Peer::ReceiveAndHold
            };
            hook_commands.send(command).unwrap();
            hook_wait.lock().unwrap().recv().unwrap();
        });
        let credits = Arc::new(tokio::sync::Semaphore::new(2));
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_secs(5),
            PublishObservers::with_hook(hook),
        );
        for corr in 1..=2 {
            let mut terminal = frame(FrameType::Error, 7, corr, br#"{"code":"x","message":"y"}"#);
            terminal.credit = Some(credits.clone().try_acquire_owned().unwrap());
            publisher.push(terminal);
        }
        publisher.pump(&rings.first).expect("publish both");
        assert_eq!(publications.load(Ordering::SeqCst), 2);
        assert_eq!(
            credits.available_permits(),
            1,
            "the first block returned; the second is held by the peer"
        );
        publisher
            .pump(&rings.first)
            .expect("pump while the reused block is held");
        assert_eq!(
            credits.available_permits(),
            1,
            "the reused block's earlier return must not release the credit on its new frame"
        );
        command_tx.send(Peer::ReleaseHeld).unwrap();
        hook_done.lock().unwrap().recv().unwrap();
        publisher.pump(&rings.first).expect("pump after the return");
        assert_eq!(credits.available_permits(), 2);
        // The hook holds the last command sender; dropping the publisher ends the peer loop.
        drop(publisher);
        drop(command_tx);
        peer.join().unwrap();
    }

    #[test]
    fn a_pending_ticket_past_its_deadline_retires_instead_of_waiting() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let held = exhaust_smallest_class(&rings.first, &consumer);
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_millis(10),
            PublishObservers::default(),
        );
        publisher.push(frame(FrameType::StreamData, 7, 1, b"late"));
        publisher.pump(&rings.first).expect("blocked pump");
        std::thread::sleep(Duration::from_millis(30));
        assert!(publisher.pump(&rings.first).is_err());
        drop(held);
    }

    #[test]
    fn inventory_classification_reserves_controls_and_small_terminals_only() {
        let capacity = 32 * 1024 - 20;
        let header = |ty, len| EnvelopeHeader {
            len,
            ty,
            flags: Flags::new(false, Priority::Interactive, true),
            channel: 0,
            epoch: 0,
            corr: 1,
        };
        assert_eq!(
            inventory_for(&header(FrameType::Ping, 0), 0, capacity),
            Inventory::Control
        );
        assert_eq!(
            inventory_for(&header(FrameType::Goodbye, 0), 0, capacity),
            Inventory::Control
        );
        assert_eq!(
            inventory_for(&header(FrameType::Error, 100), 100, capacity),
            Inventory::Terminal
        );
        assert_eq!(
            inventory_for(&header(FrameType::StreamEnd, 0), 0, capacity),
            Inventory::Terminal
        );
        assert_eq!(
            inventory_for(&header(FrameType::Error, 40_000), 40_000, capacity),
            Inventory::Ordinary,
            "a terminal past the reserve falls back to ordinary capacity"
        );
        assert_eq!(
            inventory_for(&header(FrameType::Request, 0), 0, capacity),
            Inventory::Ordinary,
            "a channel-0 Request is never a bypass control"
        );
        assert_eq!(
            inventory_for(&header(FrameType::Response, 5), 5, capacity),
            Inventory::Ordinary
        );
    }

    /// A private copy running on the blocking barrier keeps the transport block and its ingress
    /// charge held through Cancel, route close, and host shutdown; both return exactly once, after
    /// the copy physically completes.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn barrier_held_copy_returns_block_and_charge_once_after_physical_completion() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let body = vec![0xA5u8; 3_000];
        let header = EnvelopeHeader {
            len: body.len() as u32,
            ty: FrameType::Request,
            flags: Flags::new(false, Priority::Interactive, false),
            channel: 7,
            epoch: 1,
            corr: 1,
        };
        let mut reservation = rings
            .second
            .try_reserve(body.len(), header.encode())
            .unwrap();
        reservation.write(&body).unwrap();
        reservation.commit(body.len()).unwrap();

        let budget = ByteBudget::new(8 * 1024);
        let (_sender, mut queue) =
            frame_sender(1, CancellationToken::new(), Duration::from_secs(1));
        let (inbound, mut received) = mpsc::channel(1);
        assert!(
            receive_one(
                &rings,
                &mut queue,
                &mut Publisher::new(
                    &rings.first,
                    1,
                    Duration::from_secs(1),
                    PublishObservers::default()
                ),
                &capacity_fd(&rings),
                &inbound,
                &budget,
                Duration::from_secs(1),
                &CancellationToken::new(),
                &CancellationToken::new(),
            )
            .await
            .unwrap()
        );
        let InboundEvent::Frame(frame) = received.recv().await.unwrap().unwrap() else {
            panic!("expected a leased frame");
        };
        let retained = Arc::clone(rings.second.retained());
        assert_eq!(retained.outstanding_returns(), 1);
        let charged = budget.capacity() - budget.available();
        assert_eq!(
            charged,
            body.len(),
            "the ingress charge covers the private copy"
        );

        let ledgers = crate::handler::WorkLedgers {
            request: tokio_util::task::TaskTracker::new(),
            route: tokio_util::task::TaskTracker::new(),
            host: tokio_util::task::TaskTracker::new(),
        };
        let (gate_tx, gate_rx) = std::sync::mpsc::channel::<()>();
        let (started_tx, started_rx) = tokio::sync::oneshot::channel::<()>();
        let copy = ledgers.run_blocking(move || {
            let _ = started_tx.send(());
            let _ = gate_rx.recv();
            frame.into_private()
        });
        started_rx.await.unwrap();

        // Cancel, route close, and shutdown all arrive while the copy is still reading.
        ledgers.request.close();
        ledgers.route.close();
        ledgers.host.close();
        for tracker in [&ledgers.request, &ledgers.route, &ledgers.host] {
            assert!(
                tokio::time::timeout(Duration::from_millis(100), tracker.wait())
                    .await
                    .is_err(),
                "every ledger waits for the held copy"
            );
        }
        assert_eq!(
            retained.outstanding_returns(),
            1,
            "the block stays held while the copy is in flight"
        );
        assert_eq!(
            budget.capacity() - budget.available(),
            charged,
            "the charge is not refunded early"
        );

        gate_tx.send(()).unwrap();
        let private = copy.await.expect("copy joined").expect("copy succeeded");
        assert_eq!(private.body, body);
        for tracker in [&ledgers.request, &ledgers.route, &ledgers.host] {
            tokio::time::timeout(Duration::from_secs(5), tracker.wait())
                .await
                .expect("ledgers drain once the copy completes");
        }
        assert_eq!(
            retained.outstanding_returns(),
            0,
            "the block returns with the completed copy"
        );
        assert!(
            rings.second.try_receive().unwrap().is_none(),
            "no second frame appears from the returned block"
        );
        assert_eq!(
            budget.capacity() - budget.available(),
            charged,
            "the charge follows the private bytes, not the transport block"
        );
        drop(private);
        assert_eq!(
            budget.available(),
            budget.capacity(),
            "the charge returns exactly once, with the private bytes"
        );
    }

    /// The variable that makes [`prepare_under_each_descriptor_limit`] act.
    const SHORTAGE_CHILD: &str = "EIDNARA_TEST_DESCRIPTOR_SHORTAGE_CHILD";

    /// The child process of the test below, since the descriptor limit is the whole process's.
    /// From a limit that leaves no descriptor to one that leaves enough, each `prepare` is
    /// refused with every charge refunded, until one gives a connection whose endpoint publishes a
    /// frame while the limit still stands.
    #[test]
    #[ignore = "the child process of a_connection_is_given_only_with_every_descriptor_its_endpoint_needs"]
    fn prepare_under_each_descriptor_limit() {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        if std::env::var_os(SHORTAGE_CHILD).is_none() {
            return;
        }
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let unlimited = getrlimit(Resource::Nofile);
        let open = std::fs::File::open("/dev/null").unwrap();
        let lowest_free = u64::try_from(std::os::fd::AsRawFd::as_raw_fd(&open)).unwrap();
        drop(open);
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let (publishing, published) = std::sync::mpsc::channel();
        transport.set_publish_hook(Arc::new(move |_, _, _, _| {
            let _ = publishing.send(());
        }));
        for spare in 0..64 {
            let limit = Rlimit {
                current: Some(lowest_free + spare),
                ..unlimited
            };
            setrlimit(Resource::Nofile, limit).unwrap();
            let prepared = transport.prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1));
            let served = prepared.as_ref().map(|given| {
                let frame = frame(FrameType::Response, 7, 1, b"served");
                runtime.block_on(given.sender.send(frame)).is_ok()
                    && published.recv_timeout(Duration::from_secs(5)).is_ok()
            });
            setrlimit(Resource::Nofile, unlimited).unwrap();
            let Ok(served) = served else {
                wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
                let (active, quarantined, _) = status_counts(&transport);
                assert_eq!((active, quarantined), (0, 0), "refused with {spare} spare");
                continue;
            };
            assert!(spare > 0, "the limit refuses no descriptor");
            assert!(served, "given with {spare} spare, and nobody serves it");
            return;
        }
        panic!("64 spare descriptors give no connection");
    }

    /// Rejects an endpoint that takes one of its own descriptors once the peer's are handed out:
    /// short of descriptors, its peer is given a connection that nobody serves.
    #[test]
    fn a_connection_is_given_only_with_every_descriptor_its_endpoint_needs() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "ring_transport::tests::prepare_under_each_descriptor_limit",
                "--ignored",
                "--nocapture",
            ])
            .env(SHORTAGE_CHILD, "1")
            .output()
            .unwrap();
        let told = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && told.contains("1 passed"),
            "{told}{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// A failure after the endpoint duplicated its descriptors and before they reach a peer
    /// refunds every charge: the accounting returns to its prior value and the next connection
    /// admits under limits sized for one.
    #[test]
    fn a_failed_descriptor_transfer_refunds_only_unexposed_resources() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let before = transport.diagnostics()["accounting"].clone();
        transport.fail_next_descriptor_transfer();
        assert!(
            transport
                .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1))
                .is_err(),
            "admission.setup_failed_before_exposure"
        );
        let deadline = StdInstant::now() + Duration::from_secs(5);
        while transport.diagnostics()["accounting"] != before {
            assert!(
                StdInstant::now() < deadline,
                "the failed setup never refunded: {}",
                transport.diagnostics()["accounting"]
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(transport.diagnostics()["exhaustion"]["observed"], 0);
        let prepared = transport
            .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1))
            .expect("the refunded charge admits the next connection");
        assert_ne!(transport.diagnostics()["accounting"], before);
        drop(prepared);
    }

    /// Refusals name the resource that ran out. Limits for one connection admit the first
    /// `prepare` and refuse the second on the first field checked, and the refusal charges
    /// nothing: the live connection's accounting is unchanged and a third attempt after release
    /// succeeds.
    #[test]
    fn refusals_are_counted_by_exhausted_resource_and_charge_nothing() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let first = transport
            .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1))
            .expect("first connection admits");
        let active_before = transport.diagnostics()["accounting"]["active"].clone();
        assert!(
            transport
                .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1))
                .is_err(),
            "a second connection exceeds one connection's limits"
        );
        let diagnostics = transport.diagnostics();
        assert_eq!(diagnostics["exhaustion"]["observed"], 1);
        assert_eq!(
            diagnostics["exhaustion"]["by_resource"],
            serde_json::json!({"descriptors": 1}),
            "descriptors are the first limit checked, so the refusal is attributed there"
        );
        assert_eq!(
            diagnostics["accounting"]["active"], active_before,
            "a refusal charges nothing"
        );

        let PreparedRing {
            sender,
            io,
            root,
            descriptors,
            ..
        } = first;
        // No peer ever attached; closing its doorbell ends is what proves the release.
        drop(descriptors);
        root.cancel();
        drop(sender);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(io);
        // Backing charges end with the last owned lease; the endpoint held none, so the
        // returned charge admits the next connection once the thread proves the peer released.
        wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        let recovered = transport.prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1));
        assert!(
            recovered.is_ok(),
            "recovery follows the exhausted resource's own release"
        );
        assert_eq!(transport.diagnostics()["exhaustion"]["observed"], 1);
    }

    #[test]
    fn ended_connections_leave_no_dead_backing_entries_without_a_status_request() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        for _ in 0..3 {
            let PreparedRing {
                sender, io, root, ..
            } = transport
                .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1))
                .expect("connection admits");
            root.cancel();
            drop(sender);
            runtime.block_on(io);
            wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        }
        assert_eq!(
            transport.backings.entries.lock().unwrap().len(),
            0,
            "ended connections must not accumulate dead backing entries"
        );
        let snapshot = transport.return_snapshot();
        assert_eq!(snapshot.live_backings, 0);
        assert_eq!(snapshot.released_backings, 6);
    }

    #[test]
    fn return_snapshot_separates_outstanding_leases_from_released_backing() {
        let transport = RingTransport::for_ring_profile(per_connection_limits());
        // The outbound sender keeps the endpoint thread, and with it both backings, alive.
        let PreparedRing {
            seat: _,
            descriptor,
            descriptors,
            sender,
            receiver,
            io,
            root,
            read_cancel: _,
        } = transport
            .prepare(ByteBudget::new(1 << 20), 4, Duration::from_secs(1))
            .expect("ring prepares");
        let peer =
            RingClientEndpoint::attach_with_descriptors(&descriptor, descriptors).expect("peer");
        let before = transport.return_snapshot();
        assert_eq!(before.live_backings, 2);
        assert_eq!(before.released_backings, 0);
        assert_eq!(before.outstanding, 0);
        // The host's rings and this peer's rings share backing; one held lease on the peer side
        // is not counted here because the registry tracks host backings only.
        transport.record_reclamation();
        assert_eq!(
            transport.diagnostics()["reclamation"]["completed"],
            1,
            "generation ends are counted separately"
        );
        assert_eq!(transport.diagnostics()["returns"]["outstanding"], 0);
        assert_eq!(transport.diagnostics()["returns"]["released_backings"], 0);
        root.cancel();
        drop(sender);
        drop(peer);
        drop(receiver);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(io);
        wait_until(|| transport.return_snapshot().live_backings == 0);
        let after = transport.return_snapshot();
        assert_eq!(
            after.live_backings, 0,
            "both backings unmapped with the endpoint"
        );
        assert_eq!(after.released_backings, 2);
        assert_eq!(
            after.released_backing_bytes,
            2 * ring_profile().mapping_bytes_per_direction()
        );
    }

    /// A channel-0 `Response` that carries a terminal credit, as a `host.status` answer does, is published from
    /// ordinary inventory and keeps the credit as a terminal does: through publication and the peer's receipt, until
    /// the peer returns the block. A publisher that drops the credit of a frame outside the terminal class at
    /// publication fails at the first count.
    #[test]
    fn a_credited_response_keeps_its_credit_until_its_block_returns() {
        let rings = DuplexRing::create(&ring_profile()).unwrap();
        let consumer = rings.first.attachment().unwrap().attach().unwrap();
        let credits = Arc::new(tokio::sync::Semaphore::new(1));
        let mut publisher = Publisher::new(
            &rings.first,
            4,
            Duration::from_secs(5),
            PublishObservers::default(),
        );
        let mut answer = frame(FrameType::Response, 0, 9, br#"{"health":"ok"}"#);
        answer.credit = Some(credits.clone().try_acquire_owned().unwrap());
        publisher.push(answer);
        publisher.pump(&rings.first).expect("publish");
        assert_eq!(credits.available_permits(), 0, "published, still held");
        let lease = consumer.try_receive().unwrap().expect("the answer");
        let header = decode_header(&lease.wire_header()).expect("the answer's header");
        assert_eq!((header.ty, header.corr), (FrameType::Response, 9));
        publisher.pump(&rings.first).expect("pump while held");
        assert_eq!(credits.available_permits(), 0, "received, not returned");
        lease.release().unwrap();
        publisher.pump(&rings.first).expect("pump after return");
        assert_eq!(credits.available_permits(), 1, "the block returned");
    }

    /// Rejects a pass that takes a doorbell it did not read to its end as released, which returns
    /// the charge of a peer that holds its rings behind more tokens than one pass reads; and a pass
    /// that takes a token waiting ahead of end-of-file as the peer's hold.
    #[test]
    fn tokens_at_the_hosts_end_neither_stand_for_the_peers_release_nor_hide_it() {
        use std::io::{Read, Write};
        let (host, mut peer) = UnixStream::pair().unwrap();
        host.set_nonblocking(true).unwrap();
        peer.set_nonblocking(true).unwrap();
        // As many tokens as the socket takes.
        let mut written = 0;
        while let Ok(count) = peer.write(&[1; 1 << 15]) {
            written += count;
        }
        assert!(!doorbell_at_eof(&host), "the peer holds its end");
        assert_eq!(
            (&host).read(&mut [0]).ok(),
            Some(1),
            "the pass ended at its bound, with tokens unread"
        );
        drop(peer);
        let mut passes = 0;
        while !doorbell_at_eof(&host) {
            passes += 1;
            assert!(
                passes < written,
                "the peer's release is read behind its tokens"
            );
        }

        let (host, mut peer) = UnixStream::pair().unwrap();
        host.set_nonblocking(true).unwrap();
        peer.write_all(&[1]).unwrap();
        drop(peer);
        assert!(
            doorbell_at_eof(&host),
            "one pass reads through a token to the end-of-file behind it"
        );
    }

    /// `host.status` reads the transport's quantities under the member names it had before a
    /// quarantined charge could return. Rejects a status that gains, loses or renames a member of
    /// the object or of an object inside it.
    #[test]
    fn the_status_object_keeps_its_members() {
        let status = RingTransport::for_ring_profile(per_connection_limits()).diagnostics();
        let charges = [
            "client_instances",
            "descriptors",
            "file_descriptors",
            "leases",
            "ledger_bytes",
            "mapping_bytes",
            "mappings",
            "pinned_workers",
            "wake_handles",
            "workers",
        ];
        let returns = [
            "live_backings",
            "outstanding",
            "released_backing_bytes",
            "released_backings",
        ];
        let top = [
            "accounting",
            "activation",
            "artifact",
            "bounds",
            "direct_serialize_failure",
            "endpoint_panic",
            "error_class",
            "exhaustion",
            "peer_death",
            "reclamation",
            "returns",
            "state",
        ];
        let objects: [(&str, &[&str]); 13] = [
            ("", &top),
            ("/accounting", &["active", "quarantined"]),
            ("/accounting/active", &charges),
            ("/accounting/quarantined", &charges),
            ("/activation", &["completed"]),
            ("/artifact", &["profile"]),
            ("/bounds", &charges),
            ("/direct_serialize_failure", &["observed"]),
            ("/endpoint_panic", &["observed"]),
            ("/exhaustion", &["by_resource", "observed"]),
            ("/peer_death", &["observed"]),
            ("/reclamation", &["completed", "meaning"]),
            ("/returns", &returns),
        ];
        for (object, members) in objects {
            let value = status.pointer(object).and_then(|value| value.as_object());
            let mut names: Vec<_> = value.expect("an object").keys().cloned().collect();
            names.sort();
            assert_eq!(names, members, "the members of {object:?}");
        }
    }

    /// Rejects an endpoint that leaves its connection's record in the registry where the charge
    /// could not be quarantined. No pass can return such a charge, so the record, the two doorbell
    /// ends it holds and the entries of its backings would stay for the process's life. The host
    /// holds a frame of the connection through the refusal, so a backing left in the registry would
    /// count as released behind that frame's return. A second connection stands quarantined beside
    /// it, so a drop of another's record leaves that one's charge with no return.
    #[tokio::test]
    async fn a_charge_that_cannot_be_quarantined_leaves_no_record() {
        let transport = RingTransport::for_ring_profile(process_limits(2).expect("two fit"));
        let (bystander, held) = retired_beside_its_peer(&transport).await;
        drop(held);
        wait_until(|| transport.accounting().unwrap().active == ResourceCharges::ZERO);
        assert_eq!(status_counts(&transport), (0, 1, 0));
        transport
            .fail_next_quarantine
            .store(true, Ordering::Release);
        let (peer, held) = retired_beside_its_peer(&transport).await;
        // A worker's charge refunds last, behind the settlement of the backing's.
        wait_until(|| transport.accounting().unwrap().active.workers == 0);
        assert_eq!(
            status_counts(&transport),
            (1, 1, 0),
            "the refused charge stays counted as active, and nothing is proved released"
        );
        assert_eq!(transport.backings.quarantined.lock().unwrap().len(), 1);
        assert_eq!(transport.backings.entries.lock().unwrap().len(), 2);
        held.release().expect("release");
        assert_eq!(status_counts(&transport), (1, 1, 0));
        drop(peer);
        assert_eq!(status_counts(&transport), (1, 1, 0));
        drop(bystander);
        assert_eq!(status_counts(&transport), (1, 0, 2));
    }
}
