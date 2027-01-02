//! This module runs one authenticated connection generation.
//!
//! Each generation owns its correlation watermark, membership lookups, pending correlation index, ping namespace, and writer; the global registry owns route cleanup.

use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::wire::{FrameType, HEADER_LEN};
use tokio::net::UnixStream;
use tokio::sync::OwnedSemaphorePermit;
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;
use tokio_util::task::{AbortOnDropHandle, TaskTracker};

use crate::composite::catch_child_panic;
use crate::control::{
    CODE_INVALID_CONTROL_REQUEST, CONTEXT_COMPONENT, ControlAction, parse_control,
};
use crate::dispatch::{
    close_generation, dispatch_request, emit_error_terminal, handle_cancel, open_route,
};
use crate::frame_channel::{FrameSender, InboundEvent, OutboundFrame, ReadClose, RejectedFrame};
use crate::handler::HostHandler;
use crate::panic_boundary::redact;
use crate::places::ConnectionPlace;
use crate::ring_transport::{Places, PrepareError, PreparedRing, ShmReceiver};
use crate::routing::CloseDecision;
use crate::runtime::HostShared;
use crate::wire::{FrameId, encode_owned_frame, pure_header_flags};

/// The pending-request map contains only consumer-originated requests; host Pings use a separate namespace.
pub type PendingKey = (u16, u32, u64);

/// The most off-reader rejections and `host.shutdown` requests of one connection that hold a permit at once. Each gives
/// its permit back once its answer is published to the peer's ring, or is dropped unpublished. The next one closes the
/// connection, also for a client that reads and sends more than these at once, faster than they are published.
const MAX_INFLIGHT_BUSY_REJECTS: usize = 32;

///
/// The reader accepts a Pong only when it observes the Pong at or after the Ping's `written_at`.
/// The writer sets `written_at` immediately after `write_all` returns.
///
/// The reader accepts a Pong observed at or after `written_at` even if it locks `pings` before the writer.
///
/// A Pong received before `complete_write` can have an `answered_at` before `completed_at`.
/// The peer can read the ring before the writer records `completed_at`, so timestamps cannot distinguish a guessed correlation from a real Pong.
/// A peer can answer after receiving the bytes without reading them; no observer can distinguish that answer from a real answer.
/// The writer's per-frame stall deadline catches a peer that stops draining its socket.
pub struct PingProbe {
    pub flags: u8,
    pub sent: Instant,
    pub written_at: Option<Instant>,
    pub answered_at: Option<Instant>,
}

impl PingProbe {
    /// Returns `true` when an already-recorded Pong settles the probe, so the caller removes it.
    /// Otherwise the probe becomes answerable and its Pong deadline starts at `completed_at`.
    pub fn complete_write(&mut self, completed_at: Instant, pong_deadline: Duration) -> bool {
        match self.answered_at {
            Some(answered_at)
                if answered_at.saturating_duration_since(completed_at) < pong_deadline =>
            {
                true
            }
            _ => {
                self.answered_at = None;
                self.sent = completed_at;
                self.written_at = Some(completed_at);
                false
            }
        }
    }
}

pub struct PendingEntry {
    pub cancel: CancellationToken,
    pub settlement: Arc<crate::dispatch::Settlement>,
    /// The pending-request permit is released when the entry leaves the map, so a request whose
    /// dispatch task was aborted keeps counting against `max_pending_requests` until its route
    /// close settles it.
    pub(crate) _pending_permit: tokio::sync::OwnedSemaphorePermit,
}

/// Generation-owned state shared with the registry and dispatch tasks.
pub struct GenerationCore {
    pub id: u64,
    /// Cancellation retires the generation: reads stop, admitted work settles as cancelled, and the generation emits fail closed.
    pub token: CancellationToken,
    /// `read_cancel` stops the read side and generation-local frame producers but leaves the writer running to flush already-started terminals.
    pub read_cancel: CancellationToken,
    /// `read_tasks` contains read-loop tasks that can enqueue frames independently of route drains.
    /// Shutdown closes and joins this set before queuing connection Goodbye.
    pub read_tasks: TaskTracker,
    /// The connection owner is released after shutdown queues Goodbye so it cannot tear down the writer while the producer fence drains.
    pub shutdown_complete: CancellationToken,
    pub writer: FrameSender,
    pub pending: Mutex<HashMap<PendingKey, PendingEntry>>,
    /// The `pings` map stores outstanding host-originated Pings by correlation with their flags and send time.
    pub pings: Mutex<HashMap<u64, PingProbe>>,
    /// Bounds this connection's no-dispatch rejections and `host.shutdown` requests together, so a client that floods
    /// control frames past global capacity cannot create unbounded `server_busy` rejection-emission tasks. The next one
    /// past the bound retires the generation.
    pub busy_rejects: Arc<tokio::sync::Semaphore>,
    /// One credit per admitted request, taken before dispatch and released only when the
    /// terminal's transport block physically returns. Sized so admitted terminals can never
    /// exceed the connection's reserved terminal inventory while one block stays free for a
    /// pre-admission rejection.
    pub terminal_credits: Arc<tokio::sync::Semaphore>,
    pub next_ping_corr: std::sync::atomic::AtomicU64,
    /// The connection's place among those of its holder, once a route has named one.
    pub(crate) place: ConnectionPlace,
    /// Whether the hello said that an operator's command connects, which bounds what the connection may ask for
    /// ([`crate::RequestCtx::is_command`]).
    pub is_command: bool,
}

/// Runs one accepted setup socket to completion: authenticate, transfer the
/// fixed ring descriptors, commit activation, then retain the socket only as
/// peer-lifetime evidence while application frames use the ring.
///
/// `handshake_permit` releases when authenticated capacity is acquired or the socket closes. Where no capacity comes
/// free within `place_wait`, or at once for an operator's command, the peer gets the message that says so in place of the
/// descriptors.
///
/// This task owns the setup socket and ring candidate together. Any setup
/// failure or unexpected socket closure retires that exact ring generation.
pub async fn run_connection<H: HostHandler>(
    shared: Arc<HostShared<H>>,
    mut stream: UnixStream,
    handshake_permit: OwnedSemaphorePermit,
) {
    // The wait for a place is spent from the client's own two seconds, which run while it signs in too.
    let place_deadline = Instant::now() + shared.timing.place_wait;
    let auth = crate::auth::authenticate_server(
        &mut stream,
        shared.auth_key.bytes(),
        &shared.daemon_id,
        &shared.daemon_ver,
        shared.timing.auth_deadline,
    )
    .await;
    // `role` is unverified reporting metadata.
    // `role` does not affect admission for a valid proof.
    let Ok(peer) = auth else {
        return;
    };

    // Authenticated capacity is acquired before the generation is published. A connection that ends gives its permit
    // back behind its close, and the memory of its rings once its peer has let go of them, so the last place can be free
    // a moment later than its client knows. A start check dials and closes right ahead of the connection that stays.
    // The process keeps places for its own clients and for an operator's commands, so that its runs, those commands and the
    // terminals take none from each other.
    let places = if shared.limits.own_connections > 0 && peer.is_own() {
        Places::Own
    } else if shared.limits.command_connections > 0 && peer.is_command() {
        Places::Commands
    } else {
        Places::Clients
    };
    let (permits, permit_by) = match places {
        Places::Own => (&shared.own_permits, place_deadline),
        // It asks again by itself. A row of commands that waited here would hold every slot in which a client signs in.
        // So it gets one look for the memory of its rings too, and is told at once where a command that is gone holds it.
        Places::Commands => (&shared.command_permits, Instant::now()),
        Places::Clients => (&shared.connection_permits, place_deadline),
    };
    let permit = match permits.clone().try_acquire_owned() {
        Ok(permit) => Some(permit),
        Err(_) => tokio::select! {
            // Every place comes free behind a stop, so nobody is told of a full daemon then.
            () = shared.shutdown.cancelled() => return,
            waited = timeout_at(permit_by, permits.clone().acquire_owned()) => {
                waited.ok().and_then(Result::ok)
            }
        },
    };
    let Some(connection_permit) = permit else {
        // The write holds the handshake permit.
        return tell_full(&shared, &mut stream).await;
    };
    drop(handshake_permit);
    let _connection_permit = connection_permit;

    // One deadline caps total setup time, anchored before preparation starts.
    let setup_deadline = Instant::now() + shared.timing.transport_setup_deadline;
    let ring = Arc::clone(&shared.ring);
    let ingress = shared.ingress_budget.clone();
    let queue_frames = shared.limits.writer_queue_frames;
    let frame_deadline = shared.timing.frame_deadline;
    let held = crate::ring_transport::HeldEgress {
        egress: shared.egress_budget.clone(),
        bound: shared.timing.stall_bound,
        budget_wait: shared.timing.budget_wait(&shared.limits),
    };
    let mut prepared = tokio::task::spawn_blocking(move || {
        let room_by = permit_by.into_std();
        ring.prepare_held(
            ingress,
            queue_frames,
            frame_deadline,
            Some(held),
            room_by,
            places,
        )
    });
    // A timed-out `prepare` continues because `spawn_blocking` cannot abort it.
    // A dropped `CancellationToken` does not cancel `root`; late completion
    // discards `sender` and cancels `root`.
    let prepared = match timeout_at(setup_deadline, &mut prepared).await {
        Ok(joined) => joined,
        Err(_) => {
            shared.spawn_tracked(async move {
                if let Ok(Ok(late)) = prepared.await {
                    late.sender.discard();
                    late.root.cancel();
                }
            });
            return;
        }
    };
    let PreparedRing {
        seat,
        descriptor,
        descriptors,
        sender,
        receiver,
        io,
        root,
        read_cancel,
    } = match prepared {
        Ok(Ok(prepared)) => prepared,
        Ok(Err(PrepareError::NoRoom)) => return tell_full(&shared, &mut stream).await,
        Ok(Err(PrepareError::Unavailable)) | Err(_) => return,
    };
    let Ok(token) = activation_token() else {
        sender.discard();
        root.cancel();
        return;
    };
    if crate::setup_socket::activate_server(
        &mut stream,
        &descriptors,
        &descriptor,
        token.as_str(),
        setup_deadline,
    )
    .await
    .is_err()
    {
        sender.discard();
        root.cancel();
        return;
    }
    drop(descriptors);
    shared.ring.record_activation();

    let io_task = AbortOnDropHandle::new(shared.tracker.spawn(io));
    // A command and a run of the host's own take no place of the clients, which are those that the holders share.
    let place = match places {
        Places::Clients => ConnectionPlace::among(&shared.holders, seat),
        Places::Own | Places::Commands => ConnectionPlace::default(),
    };
    let generation = new_generation(
        &shared,
        root.clone(),
        read_cancel.clone(),
        sender,
        place,
        peer.is_command(),
    );
    let peer_gen = Arc::clone(&generation);
    let peer_read_cancel = read_cancel.clone();
    let peer_ring = Arc::clone(&shared.ring);
    shared.spawn_tracked(generation.read_tasks.track_future(async move {
        tokio::select! {
            biased;
            () = peer_read_cancel.cancelled() => {}
            close = crate::setup_socket::observe_peer(&mut stream) => {
                if close != crate::setup_socket::PeerClose::Goodbye {
                    peer_ring.record_peer_death();
                }
                peer_gen.token.cancel();
                peer_gen.read_cancel.cancel();
            }
        }
    }));
    serve_generation(&shared, generation, receiver, io_task).await;
    shared.ring.record_reclamation();
}

/// Tells a peer that proved the key why it gets no connection.
async fn tell_full<H: HostHandler>(shared: &HostShared<H>, stream: &mut UnixStream) {
    let deadline = Instant::now() + shared.timing.transport_setup_deadline;
    let _ = crate::setup_socket::send_full(stream, deadline).await;
}

fn activation_token() -> Result<String, ()> {
    activation_token_with(|bytes| getrandom::getrandom(bytes).map_err(|_| ()))
}

fn activation_token_with(fill: impl FnOnce(&mut [u8; 32]) -> Result<(), ()>) -> Result<String, ()> {
    let mut bytes = [0u8; 32];
    fill(&mut bytes)?;
    Ok(bytes
        .iter()
        .fold(String::with_capacity(64), |mut text, byte| {
            use std::fmt::Write;
            let _ = write!(text, "{byte:02x}");
            text
        }))
}

fn new_generation<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    token: CancellationToken,
    read_cancel: CancellationToken,
    writer: FrameSender,
    place: ConnectionPlace,
    is_command: bool,
) -> Arc<GenerationCore> {
    Arc::new(GenerationCore {
        id: shared.gen_counter.fetch_add(1, Ordering::SeqCst),
        token,
        read_cancel,
        read_tasks: TaskTracker::new(),
        shutdown_complete: CancellationToken::new(),
        writer,
        pending: Mutex::new(HashMap::new()),
        pings: Mutex::new(HashMap::new()),
        busy_rejects: Arc::new(tokio::sync::Semaphore::new(MAX_INFLIGHT_BUSY_REJECTS)),
        // A connection never holds more admitted terminals than the pending pool could grant it.
        terminal_credits: Arc::new(tokio::sync::Semaphore::new(
            crate::config::TERMINAL_CREDITS_PER_CONNECTION.min(shared.limits.max_pending_requests),
        )),
        next_ping_corr: std::sync::atomic::AtomicU64::new(1),
        place,
        is_command,
    })
}

/// Serves one finalized frame channel to retirement: register, read, drain,
/// close. Returns the candidate handoff if the read loop granted one, so the
/// caller can promote or reap it after this channel is fully torn down.
async fn serve_generation<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: Arc<GenerationCore>,
    channel: ShmReceiver,
    mut io_task: AbortOnDropHandle<()>,
) {
    // Retained past `generation`: the writer must be told to stop even when a
    // handler still holds a sender clone through a retained RequestCtx.
    let writer_finish = generation.writer.clone();
    // The read loop registers before the generation is published.
    // The read loop's tracker token prevents shutdown from observing an empty producer set.
    // The tracker token covers the interval between generation insertion and the first read-loop poll.
    let read_task = generation
        .read_tasks
        .track_future(read_loop(shared, &generation, channel));
    {
        let mut connections = shared.connections.lock().expect("connections lock");
        // Checking the shutdown token prevents registration after `host.shutdown` commits.
        // `host.shutdown` cancels the token before the shutdown sequence stores `draining`.
        // A socket accepted before `host.shutdown` commits must not register after that commit.
        if shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled() {
            discard_unregistered_generation(&generation);
            return;
        }
        connections.insert(generation.id, Arc::clone(&generation));
    }
    if let Some(policy) = shared.liveness.clone() {
        // `liveness` is a child of `read_cancel`, so retirement still stops the loop;
        // the grant path cancels only `liveness` to stop Pings.
        let stop = generation.read_cancel.child_token();
        let gen_ping = Arc::clone(&generation);
        shared.spawn_tracked(generation.read_tasks.track_future(liveness_loop(
            gen_ping,
            policy,
            stop.clone(),
        )));
    }

    let read_exit = read_task.await;
    generation.read_cancel.cancel();
    match read_exit {
        // the generation continues draining in protocol order.
        // A cancelled `generation.token` indicates retirement rather than draining, so the code falls through to the silent close.
        ReadExit::HostCancelled if !generation.token.is_cancelled() => {}
        // Peer-driven retirement closes silently.
        // Cancelling `generation.token` prevents off-reader emissions from succeeding.
        // Discarding `generation.writer` drops queued frames.
        // After a corrupt frame, the client receives no terminal or Goodbye.
        // (protocol §6.3).
        ReadExit::HostCancelled | ReadExit::Peer => {
            generation.token.cancel();
            generation.writer.discard();
        }
    }
    // `begin_close_generation` makes in-flight binds finish through `CloseWins` instead of installing routes on a retiring generation.
    // `read_tasks` keeps `route.open` wrappers alive until shutdown waits for them.
    let begun_closes = shared.registry.begin_close_generation(generation.id);
    generation.read_tasks.close();
    generation.read_tasks.wait().await;
    if shared.draining.load(Ordering::SeqCst) {
        generation.shutdown_complete.cancelled().await;
    }

    close_generation(shared, &generation, begun_closes).await;
    // The candidate driver (tracked in `read_tasks`, so already joined) is
    // the only writer of the promotion slot; taking the handoff after the
    // wait is what makes the transfer race-free.
    drop(generation);
    // `writer_finish.finish()` is required because handler-held sender clones are inert.
    writer_finish.finish();
    // The writer drains queued terminals and Goodbye after the handles drop.
    // The writer enforces `frame_deadline` for each frame.
    // No additional deadline applies to the writer-task join.
    // A stalled peer cannot delay the join beyond the writer's self-retirement.
    let _ = (&mut io_task).await;
}

fn discard_unregistered_generation(generation: &GenerationCore) {
    generation.read_cancel.cancel();
    generation.token.cancel();
    generation.writer.discard();
}

/// Only `HostCancelled` may keep the writer draining; `Peer` retires silently.
#[derive(Debug)]
pub(crate) enum ReadExit {
    HostCancelled,
    Peer,
}

/// Serves validated frames until close. Returning retires the generation.
pub(crate) async fn read_loop<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    mut channel: ShmReceiver,
) -> ReadExit {
    // Highest consumer Request correlation seen; any non-increasing Request
    // closes the generation before dispatch (protocol §8.3, V44). A promoted
    // candidate starts at 2 so application correlations begin at 3 (§7.7.4).
    let mut watermark: u64 = 0;

    loop {
        let event = match channel.recv().await {
            Ok(event) => event,
            Err(ReadClose::Cancelled) => return ReadExit::HostCancelled,
            Err(ReadClose::CleanEof) | Err(ReadClose::Corrupt(_)) | Err(ReadClose::Overloaded) => {
                return ReadExit::Peer;
            }
        };
        // Once a close is seen here, what the endpoint had received ahead of it is dispatched no more (protocol §12); the
        // request in hand may still be, where the close comes behind this look. A graceful drain cancels `read_cancel`
        // alone and still serves what it had received.
        if generation.token.is_cancelled() {
            return ReadExit::Peer;
        }

        match event {
            InboundEvent::Rejected(RejectedFrame { corr }) => {
                // `read_loop` uses `RejectedFrame.corr` because the header provides a trustworthy correlation even when declared-body drain fails (protocol §7.1).
                // `read_loop` emits no-permit rejections off-reader so contended egress cannot block queued Pongs during declared-body drain.
                // be drained.
                if corr <= watermark {
                    return ReadExit::Peer;
                }
                watermark = corr;
                // Off-reader like the other rejections (contended egress
                // must not block this reader from a queued Pong). Rejected
                // frames consume no pending
                // permit, so the per-generation rejection semaphore is what
                // bounds these emissions, each until its frame is published. Acquired BEFORE spawning: past the
                // bound a peer streaming oversize bodies would otherwise
                // accumulate tasks and captured Arcs, so
                // exhaustion retires instead.
                let Ok(reject_permit) = generation.busy_rejects.clone().try_acquire_owned() else {
                    generation.token.cancel();
                    generation.writer.discard();
                    return ReadExit::Peer;
                };
                let shared_task = Arc::clone(shared);
                let gen_task = Arc::clone(generation);
                shared.spawn_tracked(generation.read_tasks.track_future(async move {
                    crate::dispatch::emit_authoritative_rejection(
                        &shared_task,
                        &gen_task,
                        FrameId::control(corr),
                        CODE_INVALID_CONTROL_REQUEST,
                        "control body exceeds profile cap",
                        reject_permit,
                    )
                    .await;
                }));
            }
            InboundEvent::Frame(frame) => {
                let header = frame.header;
                // A pure-header frame carries nothing to copy, so its lease returns here; a
                // return that cannot ring the peer's doorbell is a transport fault and ends the
                // generation before the frame is applied.
                let frame = if header.ty.is_pure_header() {
                    if frame.release().is_err() {
                        return ReadExit::Peer;
                    }
                    None
                } else {
                    Some(frame)
                };
                match header.ty {
                    FrameType::Request => {
                        let Some(frame) = frame else {
                            return ReadExit::Peer;
                        };
                        if header.corr <= watermark {
                            return ReadExit::Peer;
                        }
                        watermark = header.corr;
                        if header.channel == 0 {
                            // The transport bounded this body at `MAX_CONTROL_BODY_LEN`, so the
                            // private copy is finite; a copy that disagrees with the header is
                            // structural corruption and closes the generation.
                            let Some((corr, action)) = decode_control_frame(frame, &shared.targets)
                            else {
                                return ReadExit::Peer;
                            };
                            handle_control(shared, generation, corr, action).await;
                        } else {
                            if header.epoch == 0 {
                                return ReadExit::Peer;
                            }
                            dispatch_request(shared, generation, frame).await;
                        }
                    }
                    FrameType::Cancel => {
                        // Valid frames require the current route and a nonzero correlation (protocol §6.2 table).
                        if header.channel == 0 || header.epoch == 0 || header.corr == 0 {
                            return ReadExit::Peer;
                        }
                        handle_cancel(generation, (header.channel, header.epoch, header.corr));
                    }
                    FrameType::Pong => {
                        if header.channel != 0 || header.corr == 0 {
                            return ReadExit::Peer;
                        }
                        let now = Instant::now();
                        let mut pings = generation.pings.lock().expect("pings lock");
                        match pings.get_mut(&header.corr) {
                            // The `Pong` payload must exactly match the sent `Ping` payload.
                            // The connection retains a matching Pong until the writer confirms that its probe was written.
                            Some(probe) if probe.flags == header.flags.0 => {
                                match probe.written_at {
                                    // After write completion, `sent` is the completion instant.
                                    // The Pong deadline starts at the write-completion instant.
                                    // Scheduler delay does not extend the Pong deadline.
                                    // A Pong received after the deadline leaves the probe for expiry.
                                    Some(_) => {
                                        let in_deadline =
                                            shared.liveness.as_ref().is_none_or(|p| {
                                                now.duration_since(probe.sent) < p.pong_deadline
                                            });
                                        if in_deadline {
                                            pings.remove(&header.corr);
                                        }
                                    }
                                    // Before write completion, `sent` is only the enqueue instant.
                                    // The Pong deadline cannot be evaluated before write completion.
                                    // A Ping queued behind large frames can receive a Pong before it is written.
                                    // A Pong received before write completion must not be rejected as late.
                                    // The write-completion hook evaluates stored Pongs against the completion instant.
                                    None => probe.answered_at = Some(now),
                                }
                            }
                            _ => {}
                        }
                    }
                    FrameType::Goodbye => {
                        if header.channel == 0 {
                            if header.corr != 0 {
                                return ReadExit::Peer;
                            }
                            // A channel-0 `Goodbye` closes the connection (protocol §9.4).
                            return ReadExit::Peer;
                        }
                        if header.epoch == 0 || header.corr != 0 {
                            return ReadExit::Peer;
                        }
                        // The Closing transition is synchronous, so any later
                        // frame on this route observes `unknown_channel`; the
                        // drain and route-gone callback run on a tracked task
                        // because awaiting them here would stall every other
                        // frame on this connection — including Pong replies,
                        // which missed-Pong invalidation would misread as a
                        // dead peer.
                        let handle = crate::handler::RouteHandle {
                            channel: header.channel,
                            epoch: header.epoch,
                        };
                        let (close_fence, decision) =
                            shared.begin_goodbye_close(handle, generation.id);
                        // Duplicate, stale, and mid-bind Goodbyes require no cleanup.
                        // Spawning for duplicate, stale, or mid-bind Goodbyes would allow client-pipelined no-op tasks.
                        // Clients could pipeline unbounded no-op tasks because pure-header frames have zero capacity cost.
                        if matches!(decision, CloseDecision::Owner { .. }) {
                            let shared_task = Arc::clone(shared);
                            let close = async move {
                                let _close_fence = close_fence;
                                crate::dispatch::close_route_decision(
                                    &shared_task,
                                    handle,
                                    decision,
                                )
                                .await;
                            };
                            shared.spawn_tracked(generation.read_tasks.track_future(close));
                        }
                    }
                    // Consumer-originated role violations close the generation
                    // `Ping` is host-to-consumer only (protocol §6.2).
                    // A consumer `Ping` closes the generation because handling it requires an implicit host `Pong` extension.
                    FrameType::Response
                    | FrameType::StreamData
                    | FrameType::StreamEnd
                    | FrameType::Error
                    | FrameType::Push
                    | FrameType::Hello
                    | FrameType::HelloAck
                    | FrameType::Ping => return ReadExit::Peer,
                }
            }
        }
    }
}

/// Copies a channel-0 body into private bytes and decodes it there. The transport lease is
/// returned before the decoder runs, so a peer rewriting the block cannot change a message
/// under the parser, and the control path never waits on application-input bytes. `None`
/// means the copied body disagreed with its header.
fn decode_control_frame(
    frame: crate::frame_channel::InboundFrame,
    targets: &crate::control::TargetIndex,
) -> Option<(u64, ControlAction)> {
    let corr = frame.header.corr;
    let binary = frame.header.flags.is_binary();
    let private = frame.into_private().ok()?;
    let action = parse_control(&private.body, binary, targets);
    // The private bytes and their ingress charge end with the decode.
    drop(private);
    Some((corr, action))
}

pub(crate) async fn handle_control<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    corr: u64,
    action: ControlAction,
) {
    // An operator's command opens a command-line client's route and no harness's, so its place serves no session.
    let action = match action {
        ControlAction::RouteOpen { target, identity }
            if generation.is_command
                && !(target.module_id == CONTEXT_COMPONENT && identity.harness == "cli") =>
        {
            ControlAction::Reject {
                code: crate::control::CODE_UNSUPPORTED_OPERATION,
                message: "no route of an operator's command".to_owned(),
            }
        }
        action => action,
    };
    // Every channel-0 request but `host.shutdown` — including semantic rejections — is one
    // consumer request against the global unsettled bound; at capacity the
    // no-dispatch `server_busy` terminal takes precedence over the semantic
    // error (protocol §8.3).
    //
    // Reserved `route.open` uses the reserved pool so it remains possible when the general pool is full.
    //
    // `host.shutdown` stands under the bound of its own connection that no-dispatch rejections share, so no other
    // connection's requests can have a stop refused. With that bound held it closes the connection.
    let pending_pool = match &action {
        ControlAction::RouteOpen { target, .. }
            if shared.targets.class_of(&target.module_id)
                == Some(crate::handler::RouteClass::Reserved) =>
        {
            &shared.reserved_pending_permits
        }
        ControlAction::HostShutdown => &generation.busy_rejects,
        _ => &shared.pending_permits,
    };
    let Ok(pending_permit) = pending_pool.clone().try_acquire_owned() else {
        if matches!(action, ControlAction::HostShutdown) {
            // No rejection, which would try the same bound again.
            generation.token.cancel();
            generation.writer.discard();
            return;
        }
        crate::dispatch::emit_rejection(
            shared,
            generation,
            FrameId::control(corr),
            crate::control::CODE_SERVER_BUSY,
            "pending request capacity exhausted",
        )
        .await;
        return;
    };

    match action {
        ControlAction::Reject { code, message } => {
            // The read loop queues emission because terminal-budget acquisition can block.
            // The acquired permit bounds queued emissions.
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_tracked(generation.read_tasks.track_future(async move {
                let _pending_permit = pending_permit;
                emit_error_terminal(
                    &shared_task.terminal_budget,
                    &gen_task,
                    FrameId::control(corr),
                    code,
                    &message,
                )
                .await;
            }));
        }
        ControlAction::CatalogList { module_id_filter } => {
            // The read loop queues the catalog response because egress-budget acquisition can block.
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_tracked(generation.read_tasks.track_future(async move {
                let _pending_permit = pending_permit;
                let body = shared_task.catalog.body(module_id_filter.as_deref());
                if emit_catalog_response(
                    &shared_task.egress_budget,
                    &gen_task,
                    FrameId::control(corr),
                    body,
                    None,
                )
                .await
                .is_err()
                {
                    gen_task.token.cancel();
                }
            }));
        }
        ControlAction::HostShutdown => {
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_tracked(generation.read_tasks.track_future(async move {
                let permit = pending_permit;
                crate::dispatch::handle_host_shutdown(&shared_task, &gen_task, corr, permit).await;
            }));
        }
        ControlAction::HostStatus => {
            #[cfg(feature = "test-support")]
            if host_status_is_refused(&shared.daemon_id) {
                crate::dispatch::emit_rejection(
                    shared,
                    generation,
                    FrameId::control(corr),
                    crate::control::CODE_SERVER_BUSY,
                    "host.status is refused for a test",
                )
                .await;
                return;
            }
            // The answer takes one of the connection's terminal credits, as an admitted request's terminal does, and
            // holds it until its block returns, so a connection that asks and reads nothing holds no more of the
            // terminal reserve than its credits; with none left the request is refused busy.
            let Ok(credit) = generation.terminal_credits.clone().try_acquire_owned() else {
                crate::dispatch::emit_rejection(
                    shared,
                    generation,
                    FrameId::control(corr),
                    crate::control::CODE_SERVER_BUSY,
                    "terminal capacity exhausted",
                )
                .await;
                return;
            };
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_tracked(generation.read_tasks.track_future(async move {
                let _pending_permit = pending_permit;
                #[cfg(feature = "test-support")]
                if HOLD_HOST_STATUS.load(Ordering::Acquire) {
                    gen_task.read_cancel.cancelled().await;
                    return;
                }
                // Sanitizing from the borrowed snapshot avoids one unbudgeted deep clone of the raw metrics per request; the guard drops before the await.
                let body = {
                    let report = shared_task
                        .health_snapshot
                        .read()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    let mut diagnostics = shared_task.ring.diagnostics();
                    // The three ceilings and their checked sum, so an operator reads one
                    // commitment figure instead of adding limits by hand. Overflow was refused
                    // at configuration validation, so this cannot fail on a running host.
                    if let (Ok(aggregate), serde_json::Value::Object(fields)) =
                        (shared_task.limits.checked_aggregate(), &mut diagnostics)
                    {
                        fields.insert(
                            "aggregate".to_owned(),
                            serde_json::json!({
                                "transport_bytes": aggregate.transport_bytes,
                                "host_bytes": aggregate.host_bytes,
                                "terminal_bytes": aggregate.terminal_bytes,
                                "total": aggregate.total,
                            }),
                        );
                    }
                    let open_files = crate::OpenFiles::read(&shared_task.limits);
                    if open_files.falls_short()
                        && let serde_json::Value::Object(fields) = &mut diagnostics
                    {
                        fields.insert(
                            "open_files".to_owned(),
                            serde_json::json!({
                                "limit": open_files.limit,
                                "needed": open_files.needed,
                            }),
                        );
                    }
                    crate::control::host_status_response_json(
                        &report,
                        diagnostics,
                        shared_task.wire_digest.as_deref(),
                    )
                };
                // An answer that fits one terminal slice is charged to the terminal reserve, so a client that stops
                // reading cannot starve it through the egress pool; a larger one is charged to the egress pool, since
                // the reserve is sized at one slice a credit.
                let budget =
                    if body.len() + HEADER_LEN <= crate::config::TERMINAL_FRAME_BYTES as usize {
                        &shared_task.terminal_budget
                    } else {
                        &shared_task.egress_budget
                    };
                if emit_catalog_response(
                    budget,
                    &gen_task,
                    FrameId::control(corr),
                    &body,
                    Some(credit),
                )
                .await
                .is_err()
                {
                    gen_task.token.cancel();
                }
            }));
        }
        ControlAction::HostProjects => {
            // The handler reads its stores, so the read loop does not wait for it. Its one bound is this deadline.
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_tracked(generation.read_tasks.track_future(async move {
                let _pending_permit = pending_permit;
                let deadline = Instant::now() + shared_task.timing.projects_bound;
                let ask = || shared_task.handler.projects(deadline.into_std());
                let list = timeout_at(deadline, redact(catch_child_panic(ask))).await;
                if list.is_err() {
                    // Behind a directory that never answers, the handler itself writes no line.
                    crate::reportln!("eidnara-host: host.projects ended at its bound: a store, a directory or an earlier read is slow");
                }
                let body = crate::projects::response_json(list.ok().and_then(Result::ok).flatten());
                if emit_catalog_response(
                    &shared_task.egress_budget,
                    &gen_task,
                    FrameId::control(corr),
                    body.as_bytes(),
                    None,
                )
                .await
                .is_err()
                {
                    gen_task.token.cancel();
                }
            }));
        }
        ControlAction::RouteOpen { target, identity } => {
            // The read loop must not wait for bind callbacks because they may be slow.
            // The wrapper must be abort-exempt because it owns its route's cleanup.
            // Rejected or close-raced binds must emit `route-gone` exactly once.
            // self-bounded.
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_lifecycle(generation.read_tasks.track_future(async move {
                let _pending_permit = pending_permit;
                open_route(shared_task, gen_task, corr, target, *identity).await;
            }));
        }
    }
}

async fn emit_catalog_response(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    id: FrameId,
    body: &[u8],
    credit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> Result<(), ()> {
    if body.len() > crate::wire::MAX_BODY_LEN as usize
        || generation.writer.is_retired()
        || generation.token.is_cancelled()
    {
        return Err(());
    }
    let mut frame = reserve_catalog_frame(budget, generation, id, body).await?;
    frame.credit = credit;
    generation.writer.send(frame).await.map_err(|_| ())
}

async fn reserve_catalog_frame(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    id: FrameId,
    body: &[u8],
) -> Result<OutboundFrame, ()> {
    let frame_bytes = body.len().checked_add(HEADER_LEN).ok_or(())?;
    let charged_bytes = u32::try_from(frame_bytes).map_err(|_| ())?;
    let deadline = generation.writer.budget_deadline();
    let charge =
        crate::dispatch::charge_frame_or_cancel(budget, generation, charged_bytes, deadline, None)
            .await
            .ok_or(())?;
    if generation.token.is_cancelled() {
        return Err(());
    }

    let mut owned_body = Vec::with_capacity(frame_bytes);
    owned_body.extend_from_slice(body);
    let bytes = encode_owned_frame(
        FrameType::Response,
        crate::wire::response_flags(false, true),
        id,
        owned_body,
    )
    .map_err(|_| ())?;
    Ok(OutboundFrame {
        bytes,
        tail: Vec::new(),
        direct: None,
        charge,
        written: None,
        credit: None,
    })
}

async fn liveness_loop(
    generation: Arc<GenerationCore>,
    policy: crate::config::LivenessPolicy,
    stop: CancellationToken,
) {
    let mut next_ping_at = Instant::now() + policy.ping_interval;
    loop {
        // The loop wakes at the earlier of the next Ping tick and the earliest outstanding Pong deadline to avoid delaying the next Ping after an answered Pong.
        let wake_at = {
            let pings = generation.pings.lock().expect("pings lock");
            pings
                .values()
                .filter(|probe| probe.written_at.is_some())
                .map(|probe| probe.sent + policy.pong_deadline)
                .min()
                .map_or(next_ping_at, |deadline| deadline.min(next_ping_at))
        };
        tokio::select! {
            () = stop.cancelled() => return,
            () = tokio::time::sleep_until(wake_at) => {}
        }
        let now = Instant::now();
        let expired = {
            let pings = generation.pings.lock().expect("pings lock");
            pings.values().any(|probe| {
                probe.written_at.is_some() && now.duration_since(probe.sent) >= policy.pong_deadline
            })
        };
        if expired && policy.invalidate_on_missed {
            generation.token.cancel();
            return;
        }
        {
            let mut pings = generation.pings.lock().expect("pings lock");
            if expired {
                pings.clear();
            } else if !pings.is_empty() {
                // When a Ping is unexpired, the loop adds no Ping and advances `next_ping_at`; otherwise a past tick would spin until the Pong arrives or its deadline expires.
                next_ping_at = now + policy.ping_interval;
                continue;
            }
        }
        if now < next_ping_at {
            // After an on-time Pong wakes the loop at its former deadline, the next Ping waits for `next_ping_at`.
            continue;
        }
        next_ping_at = now + policy.ping_interval;
        let corr = generation.next_ping_corr.fetch_add(1, Ordering::SeqCst);
        let flags = pure_header_flags();
        // `generation.pings` must contain the correlation before the Ping reaches the wire; otherwise the read loop drops a fast Pong as unmatched.
        generation.pings.lock().expect("pings lock").insert(
            corr,
            PingProbe {
                flags: flags.0,
                sent: Instant::now(),
                written_at: None,
                answered_at: None,
            },
        );
        let bytes = crate::wire::encode_owned_frame(
            FrameType::Ping,
            flags,
            crate::wire::FrameId::control(corr),
            Vec::new(),
        )
        .expect("header-only Ping always encodes");
        let (written_tx, written_rx) = tokio::sync::oneshot::channel();
        // The hook runs in the writer task at write completion, so the probe is answerable when the Ping can reach the peer.
        // An async notification could let a Pong arrive before the hook records completion.
        let gen_probe = Arc::clone(&generation);
        let pong_deadline = policy.pong_deadline;
        let written_hook = Box::new(move |completed_at: Instant| {
            let mut pings = gen_probe.pings.lock().expect("pings lock");
            if let Some(probe) = pings.get_mut(&corr)
                && probe.complete_write(completed_at, pong_deadline)
            {
                pings.remove(&corr);
            }
            let _ = written_tx.send(());
        });
        let send = generation.writer.send(crate::frame_channel::OutboundFrame {
            bytes,
            tail: Vec::new(),
            direct: None,
            charge: crate::wire::ByteCharge::none(),
            written: Some(written_hook),
            credit: None,
        });
        let sent = tokio::select! {
            biased;
            () = stop.cancelled() => return,
            sent = send => sent,
        };
        if sent.is_err() {
            return;
        }
        // The writer hook anchors expiry; waiting on `written_rx` only paces the loop.
        tokio::select! {
            () = stop.cancelled() => return,
            written = written_rx => {
                if written.is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(feature = "test-support")]
static HOLD_HOST_STATUS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Test hook: from this call on, this process's host admits each `host.status` request and never answers it. The
/// request holds its pending permit and its credit until its connection's read side ends, so a client that connected
/// and authenticated gets no reply to its status call.
#[cfg(feature = "test-support")]
pub fn hold_host_status_for_test() {
    HOLD_HOST_STATUS.store(true, Ordering::Release);
}

#[cfg(feature = "test-support")]
static REFUSED_HOST_STATUS: Mutex<Vec<[u8; 16]>> = Mutex::new(Vec::new());

/// Test hook: from this call on, the host of this process whose daemon id is `daemon_id` refuses each `host.status`
/// request with `server_busy` at once, and serves every other request as before. A client then learns no wire word
/// of a host whose `route.open` it could still send.
#[cfg(feature = "test-support")]
pub fn refuse_host_status_for_test(daemon_id: [u8; 16]) {
    let mut refused = REFUSED_HOST_STATUS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    refused.push(daemon_id);
}

#[cfg(feature = "test-support")]
fn host_status_is_refused(daemon_id: &[u8; 16]) -> bool {
    let refused = REFUSED_HOST_STATUS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    refused.contains(daemon_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame_channel::frame_sender;

    fn unwritten_probe(sent: Instant) -> PingProbe {
        PingProbe {
            flags: 0,
            sent,
            written_at: None,
            answered_at: None,
        }
    }

    /// The reader can record the Pong between ring publication and the writer's timestamp.
    #[test]
    fn a_pong_recorded_on_either_side_of_the_completion_instant_settles_the_probe() {
        let sent = Instant::now();
        let completed_at = sent + Duration::from_millis(5);
        for answered_at in [
            sent + Duration::from_millis(1),
            completed_at + Duration::from_millis(500),
        ] {
            let mut probe = unwritten_probe(sent);
            probe.answered_at = Some(answered_at);

            assert!(
                probe.complete_write(completed_at, Duration::from_secs(1)),
                "answer at {:?} after send must settle the probe",
                answered_at.duration_since(sent)
            );
        }
    }

    #[test]
    fn a_late_or_missing_pong_arms_the_deadline_from_the_completion_instant() {
        let sent = Instant::now();
        let completed_at = sent + Duration::from_millis(5);

        let mut unanswered = unwritten_probe(sent);
        assert!(!unanswered.complete_write(completed_at, Duration::from_secs(1)));
        assert_eq!(unanswered.sent, completed_at);
        assert_eq!(unanswered.written_at, Some(completed_at));
        assert_eq!(unanswered.answered_at, None);

        let mut late = unwritten_probe(sent);
        late.answered_at = Some(completed_at + Duration::from_secs(2));
        assert!(!late.complete_write(completed_at, Duration::from_secs(1)));
        assert_eq!(late.answered_at, None);
        assert_eq!(late.written_at, Some(completed_at));
    }

    #[test]
    fn activation_entropy_failure_is_redacted_without_panicking() {
        let result = std::panic::catch_unwind(|| activation_token_with(|_| Err(())));
        assert!(matches!(result, Ok(Err(()))));
    }

    #[tokio::test]
    async fn shutdown_registration_rejection_leaves_no_graceful_drain_work() {
        let token = CancellationToken::new();
        let read_cancel = token.child_token();
        let (writer, queue) = frame_sender(1, token.clone(), Duration::from_secs(1));
        let generation = GenerationCore {
            id: 1,
            token,
            read_cancel,
            read_tasks: TaskTracker::new(),
            shutdown_complete: CancellationToken::new(),
            writer,
            pending: Mutex::new(HashMap::new()),
            pings: Mutex::new(HashMap::new()),
            busy_rejects: Arc::new(tokio::sync::Semaphore::new(1)),
            terminal_credits: Arc::new(tokio::sync::Semaphore::new(
                crate::config::TERMINAL_CREDITS_PER_CONNECTION,
            )),
            next_ping_corr: std::sync::atomic::AtomicU64::new(1),
            place: Default::default(),
            is_command: false,
        };

        discard_unregistered_generation(&generation);

        assert!(generation.read_cancel.is_cancelled());
        assert!(generation.token.is_cancelled());
        assert!(queue.discard.is_cancelled());
        generation.read_tasks.close();
        tokio::time::timeout(Duration::from_millis(10), generation.read_tasks.wait())
            .await
            .expect("never-started read loop must not force shutdown");
    }
}
