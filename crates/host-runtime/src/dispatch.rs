//! This module dispatches requests and orchestrates first-terminal-wins settlement and route/generation closure.
//! close orchestration.
//!
//! Logical settlement is distinct from socket-write outcome:
//! `Settlement` records which terminal won; the writer reports whether bytes were sent.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, PoisonError};

use crate::wire::{EnvelopeHeader, Flags, FrameType, HEADER_LEN};
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout, timeout_at};
use tokio_util::sync::CancellationToken;
use tokio_util::task::{AbortOnDropHandle, TaskTracker};

use crate::connection::{GenerationCore, PendingEntry, PendingKey};
use crate::control::{CODE_CANCELLED, CODE_INTERNAL_ERROR, CODE_SERVER_BUSY, CODE_UNKNOWN_CHANNEL};
use crate::frame_channel::{DirectFrame, InboundFrame, OutboundFrame};
use crate::handler::{
    HostHandler, OutputBuffer, OutputParts, RequestCtx, RequestOutcome, RouteHandle, StreamClosed,
};
use crate::model_execution::backend::Harness;
use crate::person::Caller;
use crate::routing::{BindInstall, CloseDecision};
use crate::runtime::HostShared;
use crate::wire::{FrameId, encode_owned_frame, pure_header_flags, response_flags};

/// `Settlement` arbitrates first-terminal-wins settlement for one correlation.
///
/// `order` prevents stream items from being queued after a terminal.
/// `order` makes the `won` check race-free.
/// `won` flips exactly once when handler completion, cancellation, route close, or teardown arrives first.
pub struct Settlement {
    won: AtomicBool,
    /// `queued` is read and written under `order`. It is set once the winning terminal has
    /// reached the writer, or the attempt has retired the generation. `won` set with `queued`
    /// clear after the route's tasks stopped marks a winning `settle` aborted before queuing;
    /// the route close emits `cancelled` for that request.
    queued: AtomicBool,
    order: tokio::sync::Mutex<()>,
    /// `streamed` is set once any `StreamData` item reaches the writer.
    /// A streamed response may terminate only with `StreamEnd` or `Error` (protocol §8.3).
    /// later unary `Response` from the handler is a contract violation.
    streamed: AtomicBool,
    /// The request's terminal credit. It moves onto the terminal frame at settlement and from
    /// there onto the frame's block, where the endpoint releases it at the physical return; a
    /// settlement that emits nothing drops it here.
    credit: std::sync::Mutex<Option<tokio::sync::OwnedSemaphorePermit>>,
}

impl Settlement {
    /// A settlement carrying the admitted request's terminal credit.
    pub fn with_credit(credit: Option<tokio::sync::OwnedSemaphorePermit>) -> Arc<Self> {
        Arc::new(Self {
            won: AtomicBool::new(false),
            queued: AtomicBool::new(false),
            order: tokio::sync::Mutex::new(()),
            streamed: AtomicBool::new(false),
            credit: std::sync::Mutex::new(credit),
        })
    }

    /// A settle aborted after it took the credit returned that credit to the generation; the
    /// retried terminal waits here for a fresh one. The wait has no deadline of its own:
    /// `settle_stopped_route_work` bounds it with its emission deadline and drops that one
    /// terminal when the deadline passes first. `Err` reports a retired generation, which has
    /// no use for the terminal, or a closed credit pool.
    pub(crate) async fn reattach_credit(&self, generation: &GenerationCore) -> Result<(), ()> {
        let missing = self
            .credit
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_none();
        if missing {
            if generation.token.is_cancelled() || generation.writer.is_retired() {
                return Err(());
            }
            let credit = tokio::select! {
                biased;
                () = generation.token.cancelled() => return Err(()),
                credit = generation.terminal_credits.clone().acquire_owned() => {
                    credit.map_err(|_| ())?
                }
            };
            *self
                .credit
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(credit);
        }
        Ok(())
    }

    fn take_credit(&self) -> Option<tokio::sync::OwnedSemaphorePermit> {
        self.credit
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
    }

    /// Reports `won`; whether the terminal reached the writer is `queued`.
    pub fn is_settled(&self) -> bool {
        self.won.load(Ordering::SeqCst)
    }

    fn has_streamed(&self) -> bool {
        self.streamed.load(Ordering::SeqCst)
    }
}

pub enum Terminal {
    Response {
        body: OutputBuffer,
        binary: bool,
    },
    Error {
        code: String,
        message: String,
        retry_after_ms: Option<u64>,
    },
    StreamEnd,
}

/// `MAX_TERMINAL_CODE_LEN` and `MAX_TERMINAL_MESSAGE_LEN` bound diagnostics held across egress waits without budget charge.
const MAX_TERMINAL_CODE_LEN: usize = 128;
const MAX_TERMINAL_MESSAGE_LEN: usize = 4096;

fn bounded_terminal_error(code: String, message: String, retry_after_ms: Option<u64>) -> Terminal {
    if code.len() > MAX_TERMINAL_CODE_LEN || message.len() > MAX_TERMINAL_MESSAGE_LEN {
        return Terminal::Error {
            code: CODE_INTERNAL_ERROR.to_owned(),
            message: "handler error exceeds diagnostic limit".to_owned(),
            retry_after_ms: None,
        };
    }
    Terminal::Error {
        code,
        message,
        retry_after_ms,
    }
}

/// `escaped_json_len` returns the escaped UTF-8 byte length of `s` without materializing it.
fn escaped_json_len(s: &str) -> usize {
    s.bytes()
        .map(|byte| match byte {
            b'"' | b'\\' | 0x08 | 0x09 | 0x0A | 0x0C | 0x0D => 2,
            0x00..=0x1F => 6,
            _ => 1,
        })
        .sum()
}

fn decimal_u64_len(value: u64) -> usize {
    value.checked_ilog10().map_or(1, |log| log as usize + 1)
}

fn error_body_len(code: &str, message: &str, retry_after_ms: Option<u64>) -> usize {
    const ERROR_ENVELOPE_OVERHEAD: usize = r#"{"code":"","message":""}"#.len();
    const RETRY_AFTER_FIELD_OVERHEAD: usize = b",\"retry_after_ms\":".len();
    escaped_json_len(code)
        .saturating_add(escaped_json_len(message))
        .saturating_add(ERROR_ENVELOPE_OVERHEAD)
        .saturating_add(retry_after_ms.map_or(0, |value| {
            RETRY_AFTER_FIELD_OVERHEAD.saturating_add(decimal_u64_len(value))
        }))
}

/// The caller must acquire capacity before building an error terminal body.
/// `charge_frame_or_cancel` charges `bytes` to `budget`, the one its caller names. It is the one
/// place the charge of a frame the host sends waits, and the wait is recorded under the
/// generation's writer. An answer passes the writer's `budget_deadline`: other connections hold
/// what it waits for, and its own peer has no part in the wait. A stop of the host passes the one
/// deadline that bounds its whole answer.
///
/// `None` means no charge. A cancelled request (`also_cancelled`) or generation ends the wait and
/// cancels nothing; a frame larger than the budget, or a wait past `deadline`, cancels the
/// generation.
pub(crate) async fn charge_frame_or_cancel(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    bytes: u32,
    deadline: Instant,
    also_cancelled: Option<&CancellationToken>,
) -> Option<crate::wire::ByteCharge> {
    let request_cancelled = async {
        match also_cancelled {
            Some(token) => token.cancelled().await,
            None => std::future::pending().await,
        }
    };
    tokio::select! {
        biased;
        () = request_cancelled => None,
        () = generation.token.cancelled() => None,
        charge = timeout_at(deadline, budget.charge_for(bytes, generation.writer.id())) => match charge {
            Ok(Some(charge)) => Some(charge),
            // `None` means the frame exceeds the budget's capacity and no release can ever admit it.
            Ok(None) | Err(_) => {
                generation.token.cancel();
                None
            }
        },
    }
}

/// The budget charges bytes before `error_body_json_into` allocates the body.
/// errors wait on the budget as bytes, not as retained encoded buffers.
/// `charged_error_body` returns the deadline of the frame's own writer, counted from the grant of its bytes.
/// The returned deadline keeps serialization and queueing within one admission window.
async fn charged_error_body(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    code: &str,
    message: &str,
    retry_after_ms: Option<u64>,
) -> Result<(OutputBuffer, Instant), ()> {
    let (code, message, retry_after_ms) =
        if error_body_len(code, message, retry_after_ms) > crate::wire::MAX_BODY_LEN as usize {
            (
                CODE_INTERNAL_ERROR,
                "handler error exceeds frame limit",
                None,
            )
        } else {
            (code, message, retry_after_ms)
        };
    let body_len = error_body_len(code, message, retry_after_ms);
    if generation.writer.is_retired() || generation.token.is_cancelled() {
        return Err(());
    }
    let frame_bytes = u32::try_from(body_len + HEADER_LEN).map_err(|_| ())?;
    let deadline = generation.writer.budget_deadline();
    let charge = charge_frame_or_cancel(budget, generation, frame_bytes, deadline, None)
        .await
        .ok_or(())?;
    let deadline = generation.writer.admission_deadline();
    let body = error_body_json_into(
        // Without header capacity, `encode_owned_frame` reallocates the body buffer.
        // Reallocation transiently retains two near-maximum bodies under one charge.
        Vec::with_capacity(body_len + HEADER_LEN),
        code,
        message,
        retry_after_ms,
    );
    debug_assert_eq!(body.len(), body_len, "escaped length model diverged");
    Ok((
        OutputBuffer {
            body,
            direct: None,
            charge,
            max_len: body_len,
        },
        deadline,
    ))
}

/// Writing directly to `buf` avoids allocating a `serde_json::Value`.
/// models exactly.
fn error_body_json_into(
    mut buf: Vec<u8>,
    code: &str,
    message: &str,
    retry_after_ms: Option<u64>,
) -> Vec<u8> {
    buf.extend_from_slice(b"{\"code\":");
    serde_json::to_writer(&mut buf, code).expect("string serialization cannot fail");
    buf.extend_from_slice(b",\"message\":");
    serde_json::to_writer(&mut buf, message).expect("string serialization cannot fail");
    if let Some(retry_after_ms) = retry_after_ms {
        buf.extend_from_slice(b",\"retry_after_ms\":");
        serde_json::to_writer(&mut buf, &retry_after_ms)
            .expect("integer serialization cannot fail");
    }
    buf.push(b'}');
    buf
}

/// `Err` means the generation can no longer emit.
///
/// Structural-corruption and connection-teardown closes must remain silent rather than emit terminals.
pub async fn emit_frame(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    ty: FrameType,
    flags: Flags,
    id: FrameId,
    body: Vec<u8>,
) -> Result<(), ()> {
    emit_frame_with_credit(budget, generation, ty, flags, id, body, None).await
}

/// `emit_frame` for a terminal that carries the request's credit to its block.
async fn emit_frame_with_credit(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    ty: FrameType,
    flags: Flags,
    id: FrameId,
    body: Vec<u8>,
    credit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> Result<(), ()> {
    emit_frame_inner(budget, generation, ty, flags, id, body, None, None, credit).await
}

/// `deadline` bounds charging, enqueueing, and write completion in one admission window.
#[allow(clippy::too_many_arguments)]
async fn emit_frame_with_written(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    ty: FrameType,
    flags: Flags,
    id: FrameId,
    body: Vec<u8>,
    written: Option<Box<dyn FnOnce(Instant) + Send>>,
    deadline: Instant,
) -> Result<(), ()> {
    emit_frame_inner(
        budget,
        generation,
        ty,
        flags,
        id,
        body,
        written,
        Some(deadline),
        None,
    )
    .await
}

/// `window` bounds charging, enqueueing and write completion together. Without one the charge waits by
/// the writer's budget deadline, and the writer takes the charged frame by its own.
#[allow(clippy::too_many_arguments)]
async fn emit_frame_inner(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    ty: FrameType,
    flags: Flags,
    id: FrameId,
    body: Vec<u8>,
    written: Option<Box<dyn FnOnce(Instant) + Send>>,
    window: Option<Instant>,
    credit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> Result<(), ()> {
    if body.len() > crate::wire::MAX_BODY_LEN as usize
        || generation.writer.is_retired()
        || generation.token.is_cancelled()
    {
        return Err(());
    }
    let charge = if body.is_empty() {
        crate::wire::ByteCharge::none()
    } else {
        let frame_bytes = u32::try_from(body.len() + HEADER_LEN).map_err(|_| ())?;
        let deadline = window.unwrap_or_else(|| generation.writer.budget_deadline());
        charge_frame_or_cancel(budget, generation, frame_bytes, deadline, None)
            .await
            .ok_or(())?
    };
    let deadline = window.unwrap_or_else(|| generation.writer.admission_deadline());
    let (bytes, tail) = crate::wire::encode_split_frame(ty, flags, id, body).map_err(|_| ())?;
    generation
        .writer
        .send_before(
            OutboundFrame {
                bytes,
                tail,
                direct: None,
                charge,
                written,
                credit,
            },
            deadline,
        )
        .await
        .map_err(|_| ())
}

/// The charge transfers directly to the writer without a second budget acquisition.
/// `charged_error_body` reuses its admission deadline so error emission remains one bounded operation.
async fn emit_reserved_frame(
    generation: &GenerationCore,
    ty: FrameType,
    flags: Flags,
    id: FrameId,
    body: OutputBuffer,
    deadline: Instant,
    credit: Option<tokio::sync::OwnedSemaphorePermit>,
) -> Result<(), ()> {
    if generation.writer.is_retired() || generation.token.is_cancelled() {
        return Err(());
    }
    let (bytes, tail, direct, charge) = match body.into_parts() {
        OutputParts::Owned(body, charge) => {
            let (bytes, tail) =
                crate::wire::encode_split_frame(ty, flags, id, body).map_err(|_| ())?;
            (bytes, tail, None, charge)
        }
        OutputParts::Direct(body, charge) => {
            let len = u32::try_from(body.len).map_err(|_| ())?;
            let header = EnvelopeHeader {
                len,
                ty,
                flags,
                channel: id.channel,
                epoch: id.epoch,
                corr: id.corr,
            };
            (
                Vec::new(),
                Vec::new(),
                Some(DirectFrame::new(header, body.len, body.serializer)),
                charge,
            )
        }
    };
    generation
        .writer
        .send_before(
            OutboundFrame {
                bytes,
                tail,
                direct,
                charge,
                written: None,
                credit,
            },
            deadline,
        )
        .await
        .map_err(|_| ())
}

/// The host emits one terminal `Error` for a correlation with no settlement object.
pub async fn emit_error_terminal(
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    id: FrameId,
    code: &str,
    message: &str,
) {
    let Ok((body, deadline)) = charged_error_body(budget, generation, code, message, None).await
    else {
        generation.token.cancel();
        return;
    };
    if emit_reserved_frame(
        generation,
        FrameType::Error,
        response_flags(false, true),
        id,
        body,
        deadline,
        None,
    )
    .await
    .is_err()
    {
        generation.token.cancel();
    }
}

/// The `settle` function settles a request with `terminal` only if no earlier call settled it.
/// The `settle` function returns whether it won the settlement race.
/// Holding `settlement.order` until terminal emission prevents late stream items from following the terminal.
pub async fn settle(
    settlement: &Settlement,
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    route: RouteHandle,
    corr: u64,
    terminal: Terminal,
) -> bool {
    let _order = settlement.order.lock().await;
    if settlement.won.swap(true, Ordering::SeqCst) {
        return false;
    }
    emit_won_terminal(settlement, budget, generation, route, corr, terminal).await;
    settlement.queued.store(true, Ordering::SeqCst);
    true
}

async fn emit_won_terminal(
    settlement: &Settlement,
    budget: &crate::wire::ByteBudget,
    generation: &GenerationCore,
    route: RouteHandle,
    corr: u64,
    terminal: Terminal,
) {
    // The credit rides the terminal frame to its block and returns with the block.
    let credit = settlement.take_credit();
    let (ty, flags, body) = match terminal {
        Terminal::Response { body, binary } => {
            // `settlement.order` serializes stream emission, so `has_streamed()` must be checked while holding it.
            if settlement.has_streamed() {
                drop(body);
                let Ok((error_body, deadline)) = charged_error_body(
                    budget,
                    generation,
                    CODE_INTERNAL_ERROR,
                    "handler returned a unary response after streaming",
                    None,
                )
                .await
                else {
                    generation.token.cancel();
                    return;
                };
                if emit_reserved_frame(
                    generation,
                    FrameType::Error,
                    response_flags(false, true),
                    FrameId::routed(route, corr),
                    error_body,
                    deadline,
                    credit,
                )
                .await
                .is_err()
                {
                    generation.token.cancel();
                }
                return;
            }
            if emit_reserved_frame(
                generation,
                FrameType::Response,
                response_flags(binary, true),
                FrameId::routed(route, corr),
                body,
                generation.writer.admission_deadline(),
                credit,
            )
            .await
            .is_err()
            {
                generation.token.cancel();
            }
            return;
        }
        Terminal::Error {
            code,
            message,
            retry_after_ms,
        } => {
            let Ok((body, deadline)) =
                charged_error_body(budget, generation, &code, &message, retry_after_ms).await
            else {
                generation.token.cancel();
                return;
            };
            if emit_reserved_frame(
                generation,
                FrameType::Error,
                response_flags(false, true),
                FrameId::routed(route, corr),
                body,
                deadline,
                credit,
            )
            .await
            .is_err()
            {
                generation.token.cancel();
            }
            return;
        }
        Terminal::StreamEnd => (
            FrameType::StreamEnd,
            response_flags(false, true),
            Vec::new(),
        ),
    };
    if emit_frame_with_credit(
        budget,
        generation,
        ty,
        flags,
        FrameId::routed(route, corr),
        body,
        credit,
    )
    .await
    .is_err()
    {
        generation.token.cancel();
    }
}

/// `StreamSink` serializes stream-item emission for each request.
#[derive(Clone)]
pub struct StreamSink {
    pub(crate) settlement: Arc<Settlement>,
    pub(crate) generation: Arc<GenerationCore>,
    pub(crate) budget: crate::wire::ByteBudget,
    pub(crate) route: RouteHandle,
    pub(crate) corr: u64,
    pub(crate) cancel: CancellationToken,
}

impl StreamSink {
    pub(crate) async fn reserve(&self, max_len: usize) -> Result<OutputBuffer, StreamClosed> {
        // Terminal selection closes `StreamSink` so escaped contexts cannot reserve buffers that `send` cannot emit.
        if max_len > crate::wire::MAX_BODY_LEN as usize
            || self.cancel.is_cancelled()
            || self.settlement.won.load(Ordering::SeqCst)
        {
            return Err(StreamClosed);
        }
        let bytes = u32::try_from(max_len + HEADER_LEN).map_err(|_| StreamClosed)?;
        let deadline = self.generation.writer.budget_deadline();
        let charge = charge_frame_or_cancel(
            &self.budget,
            &self.generation,
            bytes,
            deadline,
            Some(&self.cancel),
        )
        .await
        .ok_or(StreamClosed)?;
        if self.cancel.is_cancelled()
            || self.generation.token.is_cancelled()
            || self.settlement.won.load(Ordering::SeqCst)
        {
            return Err(StreamClosed);
        }
        Ok(OutputBuffer {
            body: Vec::with_capacity(max_len + HEADER_LEN),
            direct: None,
            charge,
            max_len,
        })
    }

    pub(crate) async fn reserve_direct(
        &self,
        exact_len: usize,
        serializer: crate::frame_channel::DirectWrite,
    ) -> Result<OutputBuffer, StreamClosed> {
        if exact_len > crate::wire::MAX_BODY_LEN as usize
            || self.cancel.is_cancelled()
            || self.settlement.won.load(Ordering::SeqCst)
        {
            return Err(StreamClosed);
        }
        let bytes = u32::try_from(exact_len + crate::wire::HEADER_LEN).map_err(|_| StreamClosed)?;
        let deadline = self.generation.writer.budget_deadline();
        let charge = charge_frame_or_cancel(
            &self.budget,
            &self.generation,
            bytes,
            deadline,
            Some(&self.cancel),
        )
        .await
        .ok_or(StreamClosed)?;
        if self.cancel.is_cancelled()
            || self.generation.token.is_cancelled()
            || self.settlement.won.load(Ordering::SeqCst)
        {
            return Err(StreamClosed);
        }
        Ok(OutputBuffer {
            body: Vec::new(),
            direct: Some(crate::handler::DirectOutput {
                len: exact_len,
                serializer,
            }),
            charge,
            max_len: exact_len,
        })
    }

    pub(crate) async fn send(&self, item: OutputBuffer, binary: bool) -> Result<(), StreamClosed> {
        if self.cancel.is_cancelled() {
            return Err(StreamClosed);
        }
        let _order = self.settlement.order.lock().await;
        if self.settlement.won.load(Ordering::SeqCst) || self.cancel.is_cancelled() {
            return Err(StreamClosed);
        }
        tokio::select! {
            biased;
            () = self.cancel.cancelled() => Err(StreamClosed),
            result = emit_reserved_frame(
                &self.generation,
                FrameType::StreamData,
                response_flags(binary, false),
                FrameId::routed(self.route, self.corr),
                item,
                self.generation.writer.admission_deadline(),
                None,
            ) => match result {
                Ok(()) => {
                    self.settlement.streamed.store(true, Ordering::SeqCst);
                    Ok(())
                }
                Err(()) => Err(StreamClosed),
            },
        }
    }
}

/// The connection reader emits one no-dispatch rejection terminal in a task while the per-generation bound permits it.
/// The rejection holds its permit until its frame is published.
pub async fn emit_rejection<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    id: FrameId,
    code: &'static str,
    message: &'static str,
) {
    match generation.busy_rejects.clone().try_acquire_owned() {
        Ok(permit) => {
            let shared_task = Arc::clone(shared);
            let gen_task = Arc::clone(generation);
            shared.spawn_tracked(generation.read_tasks.track_future(async move {
                emit_authoritative_rejection(&shared_task, &gen_task, id, code, message, permit)
                    .await;
            }));
        }
        Err(_) => {
            // The connection reader retires the generation once 32 no-dispatch rejections and stops together are unsettled; awaiting inline can starve queued Pong processing for as long as a charge waits.
            generation.token.cancel();
            generation.writer.discard();
        }
    }
}

/// The host serves one authenticated `host.shutdown` request against its commit latch.
///
/// The `CommitOnAck` hook commits and cancels the host after the writer completes the frame.
/// The writer runs the hook only after writing the full frame.
/// Charge, encoding, enqueue, writer-retirement, and partial-write failures leave the hook unrun.
/// Charge, encoding, enqueue, writer-retirement, and partial-write failures drop the hook without running it, reopening ownership for a later requester.
/// Contenders wait for the active attempt's outcome; only a committed attempt replies without a second commit.
/// Contenders receive a reply without a second commit only after the active attempt commits.
/// `permit`, the request's place under its connection's bound, is held until the answer is published or given up.
pub async fn handle_host_shutdown<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    corr: u64,
    permit: tokio::sync::OwnedSemaphorePermit,
) {
    // The shutdown answer draws on the terminal reserve at both places below that write it, as
    // control rejections do, so its charge never waits for egress bytes that a peer holds unread. It still waits for
    // the terminal reserve, and behind the attempt of another requester that owns the latch.
    let answer_budget = &shared.terminal_budget;
    loop {
        // A reopen between `try_own` and the first poll must be handled because `notify_waiters` wakes only enabled or polled futures.
        // forever.
        let changed = shared.shutdown_latch.changed();
        tokio::pin!(changed);
        changed.as_mut().enable();
        match shared.shutdown_latch.try_own() {
            crate::lifecycle::LatchDecision::Owner => break,
            crate::lifecycle::LatchDecision::Committed => {
                // A prior attempt already linearized the stop; this request
                // still settles with its own correlated success.
                let (written, completed) = oneshot::channel();
                let deadline = generation.writer.admission_deadline();
                let settled = if emit_frame_with_written(
                    answer_budget,
                    generation,
                    FrameType::Response,
                    response_flags(false, true),
                    FrameId::control(corr),
                    crate::control::host_shutdown_response_json(),
                    Some(Box::new(move |_| {
                        let _ = written.send(());
                    })),
                    deadline,
                )
                .await
                .is_err()
                {
                    false
                } else {
                    matches!(
                        tokio::time::timeout_at(deadline, completed).await,
                        Ok(Ok(()))
                    )
                };
                if !settled {
                    generation.token.cancel();
                }
                return;
            }
            crate::lifecycle::LatchDecision::Wait => {
                tokio::select! {
                    biased;
                    () = generation.token.cancelled() => return,
                    () = &mut changed => continue,
                }
            }
        }
    }

    // `CommitOnAck` is constructed before fallible operations so Drop reopens the latch on early return or panic unwind.
    let commit = crate::lifecycle::CommitOnAck::new(
        Arc::clone(&shared.shutdown_latch),
        shared.shutdown.clone(),
    );
    let body = crate::control::host_shutdown_response_json();
    if generation.writer.is_retired() || generation.token.is_cancelled() {
        return;
    }
    let deadline = generation.writer.admission_deadline();
    let frame_bytes = u32::try_from(body.len() + HEADER_LEN).expect("fixed-size body");
    let Some(charge) =
        charge_frame_or_cancel(answer_budget, generation, frame_bytes, deadline, None).await
    else {
        return;
    };
    let Ok(bytes) = encode_owned_frame(
        FrameType::Response,
        response_flags(false, true),
        FrameId::control(corr),
        body,
    ) else {
        // The generation is cancelled when encoding fails so the requester receives either a response or cancellation.
        generation.token.cancel();
        return;
    };
    let _ = generation
        .writer
        .send_before(
            OutboundFrame {
                bytes,
                tail: Vec::new(),
                direct: None,
                charge,
                written: Some(Box::new({
                    let shared = Arc::clone(shared);
                    move |_completed_at| {
                        // The write acknowledgement is the commit point.
                        // `shutdown_sequence` restores admission only after the accept loop observes cancellation.
                        shared.draining.store(true, Ordering::SeqCst);
                        shared.registry.freeze_admission();
                        commit.acknowledge();
                        drop(permit);
                    }
                })),
                credit: None,
            },
            deadline,
        )
        .await;
    // Earlier stalled frames can delay the committing response until the write deadline.
    // The task below holds the write to the admission deadline, so stalled earlier frames cannot retain `ResponseInFlight` indefinitely. It ends once a shutdown from another source begins; the drain's stall rule, where an earlier frame holds egress bytes, and the writer's own frame deadline then bound the write, and the shutdown deadline bounds the drain.
    // Write-deadline expiry before commit retires the generation.
    // Retiring the generation drops `CommitOnAck` without committing and reopens the latch.
    let shutdown = shared.shutdown.clone();
    let gen_watch = Arc::clone(generation);
    tokio::spawn(async move {
        tokio::select! {
            biased;
            () = shutdown.cancelled() => {}
            () = gen_watch.token.cancelled() => {}
            () = tokio::time::sleep_until(deadline) => {
                gen_watch.token.cancel();
            }
        }
    });
}

/// Emits a rejection that no dispatch stands behind. `permit`, its place under the connection's bound, goes with the
/// frame: it is given back once the frame is published, or wherever the frame or its making is dropped. Each failure that a caller
/// can reach on the way has retired the writer or cancelled the generation already.
pub(crate) async fn emit_authoritative_rejection<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    id: FrameId,
    code: &'static str,
    message: &'static str,
    permit: tokio::sync::OwnedSemaphorePermit,
) {
    let Ok((body, deadline)) =
        charged_error_body(&shared.terminal_budget, generation, code, message, None).await
    else {
        return;
    };
    let OutputParts::Owned(body, charge) = body.into_parts() else {
        return;
    };
    let Ok(bytes) = encode_owned_frame(FrameType::Error, response_flags(false, true), id, body)
    else {
        return;
    };
    let _ = generation
        .writer
        .send_before(
            OutboundFrame {
                bytes,
                tail: Vec::new(),
                direct: None,
                charge,
                written: Some(Box::new(move |_| drop(permit))),
                credit: None,
            },
            deadline,
        )
        .await;
}

///
/// Route lookup proves `unknown_channel` without consuming capacity; capacity rejections prove no dispatch; only then is the single handler task spawned.
/// Returns a frame's lease before any copy. `false` means the return doorbell failed: the
/// generation is retired and the caller must not queue anything on it.
fn release_before_copy(
    frame: crate::frame_channel::InboundFrame,
    generation: &GenerationCore,
) -> bool {
    if frame.release().is_err() {
        generation.token.cancel();
        generation.writer.discard();
        return false;
    }
    true
}

pub(crate) const INLINE_PRIVATE_COPY_MAX_BYTES: usize = 64 * 1024;

pub async fn dispatch_request<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    frame: InboundFrame,
) {
    let header = frame.header;
    let route = RouteHandle {
        channel: header.channel,
        epoch: header.epoch,
    };
    let corr = header.corr;

    if shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled() {
        if !release_before_copy(frame, generation) {
            return;
        }
        emit_rejection(
            shared,
            generation,
            FrameId::routed(route, corr),
            CODE_SERVER_BUSY,
            "host is shutting down",
        )
        .await;
        return;
    }

    // `register_dispatch` rechecks admission before dispatch.
    // The tracker wraps the dispatch future so route close can wait for it to stop even if the waiting future is dropped.
    let Some((route_tracker, class, cancel)) = shared.registry.route_tracker(route, generation.id)
    else {
        if !release_before_copy(frame, generation) {
            return;
        }
        emit_rejection(
            shared,
            generation,
            FrameId::routed(route, corr),
            CODE_UNKNOWN_CHANNEL,
            "no live route for this channel and epoch",
        )
        .await;
        return;
    };
    let (pending_pool, task_pool) = match class {
        crate::handler::RouteClass::General => (&shared.pending_permits, &shared.task_permits),
        crate::handler::RouteClass::Reserved => (
            &shared.reserved_pending_permits,
            &shared.reserved_task_permits,
        ),
    };

    // One terminal credit per admitted request, taken before any pending or task permit: the
    // credit reserves the terminal's delivery storage and returns only when that block does, so
    // a connection cannot admit more requests than its reserved terminal inventory can settle.
    let Ok(terminal_credit) = generation.terminal_credits.clone().try_acquire_owned() else {
        if !release_before_copy(frame, generation) {
            return;
        }
        emit_rejection(
            shared,
            generation,
            FrameId::routed(route, corr),
            CODE_SERVER_BUSY,
            "terminal capacity exhausted",
        )
        .await;
        return;
    };

    // Admission acquires permits synchronously with the read loop to prevent clients from queueing unbounded dispatch tasks ahead of the capacity gate.
    let Ok(pending_permit) = pending_pool.clone().try_acquire_owned() else {
        if !release_before_copy(frame, generation) {
            return;
        }
        emit_rejection(
            shared,
            generation,
            FrameId::routed(route, corr),
            CODE_SERVER_BUSY,
            "pending request capacity exhausted",
        )
        .await;
        return;
    };
    let Ok(task_permit) = task_pool.clone().try_acquire_owned() else {
        if !release_before_copy(frame, generation) {
            return;
        }
        emit_rejection(
            shared,
            generation,
            FrameId::routed(route, corr),
            CODE_SERVER_BUSY,
            "handler task capacity exhausted",
        )
        .await;
        return;
    };

    // The pending entry is visible before the read loop processes later frames, so a pipelined `Cancel` finds the correlation.
    let settlement = Settlement::with_credit(Some(terminal_credit));
    let key: PendingKey = (route.channel, route.epoch, corr);
    generation.pending.lock().expect("pending lock").insert(
        key,
        PendingEntry {
            cancel: cancel.clone(),
            settlement: Arc::clone(&settlement),
            _pending_permit: pending_permit,
        },
    );

    // `Ok(None)` starts the request; `Ok(Some(rejection))` settles it without dispatch.
    let (start_tx, start_rx) = oneshot::channel::<Option<(&'static str, &'static str)>>();
    let shared_task = Arc::clone(shared);
    let gen_task = Arc::clone(generation);
    // The route completion fence covers the handler callback because dropping the outer task only requests callback abort.
    // Without the handler fence, route close could see the tracker empty while request code still runs.
    let handler_fence = route_tracker.clone();
    let outer = shared.spawn_tracked(route_tracker.track_future(async move {
        let rejection = match start_rx.await {
            Ok(None) => None,
            Ok(Some(rejection)) => Some(rejection),
            Err(_) => {
                release_before_copy(frame, &gen_task);
                remove_pending(&gen_task, key);
                return;
            }
        };
        if let Some((code, message)) = rejection {
            // Registration lost to route close or frozen admission. The lease returns before the
            // credited rejection is settled, so a failed return doorbell ends the generation and
            // no terminal is queued over a transport that cannot be woken.
            if release_before_copy(frame, &gen_task) {
                settle(
                    &settlement,
                    &shared_task.terminal_budget,
                    &gen_task,
                    route,
                    corr,
                    Terminal::Error {
                        code: code.to_owned(),
                        message: message.to_owned(),
                        retry_after_ms: None,
                    },
                )
                .await;
            }
            remove_pending(&gen_task, key);
            return;
        }

        if cancel.is_cancelled() {
            // The lease returns before any copy; a failed return doorbell ends the generation.
            if !release_before_copy(frame, &gen_task) {
                remove_pending(&gen_task, key);
                return;
            }
            settle(
                &settlement,
                &shared_task.terminal_budget,
                &gen_task,
                route,
                corr,
                cancelled_terminal(),
            )
            .await;
            remove_pending(&gen_task, key);
            return;
        }

        let binary = header.flags.is_binary();
        // Blocking work belongs to request, route, and host trackers.
        // Cancellation waits for request work after the handler task ends.
        // Route close also covers work submitted by a surviving task.
        // The host tracker retains work when forced shutdown aborts dispatch.
        let request_work = TaskTracker::new();
        let ledgers = crate::handler::WorkLedgers {
            request: request_work.clone(),
            route: handler_fence.clone(),
            host: shared_task.tracker.clone(),
        };
        // The private copy is request-scoped blocking work: cancellation and route close join
        // it, so the transport block cannot be returned or its charge refunded while the copy is
        // still reading. The lease is released inside `into_private`, before any storage or
        // response work, and a copied length that disagrees with the header is a structural
        // fault that ends the generation.
        let copied = if frame.len() <= INLINE_PRIVATE_COPY_MAX_BYTES {
            // A copy up to `INLINE_PRIVATE_COPY_MAX_BYTES` completes within this poll.
            if ledgers.route.is_closed() {
                if !release_before_copy(frame, &gen_task) {
                    remove_pending(&gen_task, key);
                    return;
                }
                Err(crate::handler::BlockingWorkFailed::RouteClosing)
            } else {
                Ok(frame.into_private())
            }
        } else {
            let body_len = header.len;
            ledgers
                .run_blocking(move || {
                    crate::inbound_copy_gate::pass(body_len);
                    frame.into_private()
                })
                .await
        };
        let private = match copied {
            Ok(Ok(private)) => private,
            Ok(Err(_)) => {
                gen_task.token.cancel();
                gen_task.writer.discard();
                remove_pending(&gen_task, key);
                return;
            }
            Err(_) => {
                // The route closed or the runtime stopped before the copy could run; the lease
                // returned with the dropped work and no private bytes exist.
                settle(
                    &settlement,
                    &shared_task.terminal_budget,
                    &gen_task,
                    route,
                    corr,
                    cancelled_terminal(),
                )
                .await;
                remove_pending(&gen_task, key);
                return;
            }
        };
        if cancel.is_cancelled() {
            drop(private);
            settle(
                &settlement,
                &shared_task.terminal_budget,
                &gen_task,
                route,
                corr,
                cancelled_terminal(),
            )
            .await;
            remove_pending(&gen_task, key);
            return;
        }
        let sink = StreamSink {
            settlement: Arc::clone(&settlement),
            generation: Arc::clone(&gen_task),
            budget: shared_task.egress_budget.clone(),
            route,
            corr,
            cancel: cancel.clone(),
        };
        let ctx = RequestCtx {
            route,
            caller: gen_task.caller,
            // A handler that moves the body into a background task retains ingress accounting in that task.
            body: crate::handler::InputBuffer {
                body: private.body,
                _charge: private.charge,
            },
            binary,
            cancel: cancel.clone(),
            stream: sink,
            scratch: shared_task.scratch_budget.clone(),
            work: ledgers,
        };
        let handler = Arc::clone(&shared_task.handler);
        let inner = shared_task.spawn_tracked(handler_fence.track_future(async move {
            // The task permit belongs to the callback task so capacity frees when the handler finishes rather than when terminal emission settles.
            let _task_permit = task_permit;
            // Construct the callback under the sync guard and poll it under the async guard so synchronous prologue panics reach the redacting hook.
            let callback = crate::panic_boundary::redact_sync(|| handler.handle(ctx));
            crate::panic_boundary::redact(callback).await
        }));
        let mut inner = AbortOnDropHandle::new(inner);

        tokio::select! {
            biased;
            () = cancel.cancelled() => {
                inner.abort();
                let _ = (&mut inner).await;
                // The aborted handler may have left blocking work running; the cancellation
                // settles only once that work has finished.
                request_work.close();
                request_work.wait().await;
                settle(
                    &settlement,
                    &shared_task.terminal_budget,
                    &gen_task,
                    route,
                    corr,
                    cancelled_terminal(),
                )
                .await;
            }
            joined = &mut inner => {
                let terminal = match joined {
                    Ok(RequestOutcome::Response { .. }) if settlement.has_streamed() => {
                        // After `StreamData`, protocol §8.3 permits only `StreamEnd` or `Error`; a unary `Response` would corrupt the client's stream state.
                        Terminal::Error {
                            code: CODE_INTERNAL_ERROR.to_owned(),
                            message: "handler returned a unary response after streaming"
                                .to_owned(),
                            retry_after_ms: None,
                        }
                    }
                    Ok(RequestOutcome::Response { body, binary })
                        if body.len() <= crate::wire::MAX_BODY_LEN as usize => {
                            Terminal::Response { body, binary }
                        }
                    Ok(RequestOutcome::Response { .. }) => Terminal::Error {
                        code: CODE_INTERNAL_ERROR.to_owned(),
                        message: "handler response exceeds frame limit".to_owned(),
                        retry_after_ms: None,
                    },
                    Ok(RequestOutcome::Error {
                        code,
                        message,
                        retry_after_ms,
                    }) => {
                        // max_pending_requests settlements.
                        bounded_terminal_error(code, message, retry_after_ms)
                    }
                    Ok(RequestOutcome::Streamed) => Terminal::StreamEnd,
                    Err(join_err) if join_err.is_panic() => Terminal::Error {
                        code: CODE_INTERNAL_ERROR.to_owned(),
                        message: "handler request task failed".to_owned(),
                        retry_after_ms: None,
                    },
                    Err(_) => {
                        remove_pending(&gen_task, key);
                        return;
                    }
                };
                settle(&settlement, &shared_task.terminal_budget, &gen_task, route, corr, terminal).await;
            }
        }
        remove_pending(&gen_task, key);
    }));

    if shared
        .registry
        .register_dispatch(route, generation.id, outer.abort_handle())
        .is_some()
    {
        let _ = start_tx.send(None);
    } else {
        // The rejection settles on the dispatch task, off the connection reader, after the lease
        // returns.
        let rejection = if shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled()
        {
            (CODE_SERVER_BUSY, "host is shutting down")
        } else {
            (
                CODE_UNKNOWN_CHANNEL,
                "no live route for this channel and epoch",
            )
        };
        let _ = start_tx.send(Some(rejection));
    }
}

fn remove_pending(generation: &GenerationCore, key: PendingKey) {
    let removed = {
        let mut pending = generation.pending.lock().expect("pending lock");
        pending.remove(&key)
    };
    drop(removed);
}

fn cancelled_terminal() -> Terminal {
    Terminal::Error {
        code: CODE_CANCELLED.to_owned(),
        message: "request cancelled".to_owned(),
        retry_after_ms: None,
    }
}

/// How long the answer to a `route.open` waits for [`HostHandler::harness_unavailable`].
const RUNNER_QUESTION_BUDGET: std::time::Duration = std::time::Duration::from_millis(250);

/// The last answer to a question about a missing runner, for each harness that has none by it. It is of the harnesses that
/// this build knows alone, since the harness of a route is free text.
#[derive(Default)]
pub struct RunnerAnswers(std::sync::Mutex<HashMap<Harness, &'static str>>);

impl RunnerAnswers {
    fn answers(&self) -> std::sync::MutexGuard<'_, HashMap<Harness, &'static str>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn keep(&self, harness: Option<Harness>, answer: Option<&'static str>) {
        let Some(harness) = harness else { return };
        match answer {
            Some(reason) => self.answers().insert(harness, reason),
            None => self.answers().remove(&harness),
        };
    }

    fn last(&self, harness: Option<Harness>) -> Option<&'static str> {
        self.answers().get(&harness?).copied()
    }
}

/// What the handler says of a missing runner. Its question can read a file, so that is asked off the workers and outside of
/// the bind's deadline, which ends the host. A question that does not end within the budget, or gets no thread, is no answer
/// that there is a runner: the route opens with the last answer for its harness, and without the word where there was none.
/// A late question keeps its answer for the next route. The question has a thread of its own, since a runtime that is dropped
/// waits for every job of its blocking pool: a read that hangs ends with the process and does not hold its exit. The
/// thread owns the question and not the handler, which the shutdown drops ahead of the instance lock. One question runs at
/// a time, so such a read costs one thread, and each later route waits for the budget alone.
async fn missing_runner<H: HostHandler>(
    shared: &HostShared<H>,
    identity: &crate::handler::RouteIdentity,
) -> Option<&'static str> {
    let ask = crate::panic_boundary::redact_sync(|| shared.handler.harness_unavailable(identity))?;
    let harness = Harness::parse(&identity.harness);
    let questions = Arc::clone(&shared.runner_questions);
    let answers = Arc::clone(&shared.runner_answers);
    let answer = async move {
        let question = questions.acquire_owned().await.ok()?;
        let (say, said) = oneshot::channel();
        std::thread::Builder::new()
            .name("runner-question".to_owned())
            .spawn(move || {
                let _question = question;
                let answer = crate::panic_boundary::redact_sync(ask);
                answers.keep(harness, answer);
                let _ = say.send(answer);
            })
            .ok()?;
        said.await.ok()
    };
    match timeout(RUNNER_QUESTION_BUDGET, answer).await {
        Ok(Some(answer)) => answer,
        _ => shared.runner_answers.last(harness),
    }
}

/// How long the file system has for its answer to [`lies_outside`].
const HOME_LOOK_BUDGET: std::time::Duration = std::time::Duration::from_secs(5);

/// Whether `caller` is the person and may have no route to `root`. A file system that gives no answer shows no home.
async fn lies_outside<H: HostHandler>(
    shared: &HostShared<H>,
    caller: Caller,
    root: &std::path::Path,
) -> bool {
    let (Caller::Person, Some(person)) = (caller, &shared.person) else {
        return false;
    };
    let (person, root) = (person.clone(), root.to_owned());
    let look = tokio::task::spawn_blocking(move || person.holds(&root));
    !matches!(timeout(HOME_LOOK_BUDGET, look).await, Ok(Ok(true)))
}

pub async fn open_route<H: HostHandler>(
    shared: Arc<HostShared<H>>,
    generation: Arc<GenerationCore>,
    corr: u64,
    target: crate::handler::RouteTarget,
    identity: crate::handler::RouteIdentity,
) {
    let ending = || shared.draining.load(Ordering::SeqCst) || shared.shutdown.is_cancelled();
    // Ahead of the question, which no refused route is worth.
    let is_outside =
        !ending() && lies_outside(&shared, generation.caller, &identity.project_root).await;
    let harness_unavailable = if is_outside || ending() {
        None
    } else {
        missing_runner(&shared, &identity).await
    };
    if ending() {
        emit_error_terminal(
            &shared.terminal_budget,
            &generation,
            FrameId::control(corr),
            crate::control::CODE_TARGET_UNAVAILABLE,
            "host is shutting down",
        )
        .await;
        return;
    }
    if is_outside {
        emit_error_terminal(
            &shared.terminal_budget,
            &generation,
            FrameId::control(corr),
            crate::person::OUTSIDE_HOME,
            "the project lies in none of the folders that the daemon serves this person",
        )
        .await;
        return;
    }
    let class = shared
        .targets
        .class_of(&target.module_id)
        .expect("validated route.open target is indexed");
    let Some(handle) = shared.registry.reserve(&generation, class) else {
        emit_error_terminal(
            &shared.terminal_budget,
            &generation,
            FrameId::control(corr),
            crate::control::CODE_TARGET_UNAVAILABLE,
            "route capacity exhausted",
        )
        .await;
        return;
    };

    let handler = Arc::clone(&shared.handler);
    let bind_deadline = shared.timing.lifecycle_callback_deadline;
    let bind_watchdog = Arc::clone(&shared);
    let bind_task = shared.spawn_lifecycle(async move {
        let callback =
            crate::panic_boundary::redact_sync(|| handler.bind_compared(handle, target, identity));
        match crate::lifecycle_deadline::within(
            bind_deadline,
            crate::panic_boundary::redact(callback),
        )
        .await
        {
            Ok(answer) => Some(answer),
            Err(crate::lifecycle_deadline::Expired) => {
                bind_watchdog.fatal.trip(
                    &bind_watchdog.shutdown,
                    "bind callback deadline expired".to_owned(),
                );
                None
            }
        }
    });
    let (outcome, differences) = match shared.lifecycle_join("bind", bind_task).await {
        Ok(Some(answer)) => answer,
        Ok(None) | Err(crate::runtime::LifecycleFailure { running: None }) => {
            close_unpublished_bind(&shared, handle).await;
            return;
        }
        Err(crate::runtime::LifecycleFailure {
            running: Some(aborted),
        }) => {
            // Route-gone runs only after the callback has stopped; the handler must not see
            // both `bind` and `route_gone` executing for one handle.
            let _ = aborted.await;
            close_unpublished_bind(&shared, handle).await;
            return;
        }
    };

    match outcome {
        crate::handler::BindOutcome::Accept => match shared.registry.install_bound(handle) {
            BindInstall::Installed => {
                let body = crate::control::route_open_response_json(
                    handle.channel,
                    handle.epoch,
                    differences,
                    harness_unavailable,
                );
                if emit_frame(
                    &shared.egress_budget,
                    &generation,
                    FrameType::Response,
                    response_flags(false, true),
                    FrameId::control(corr),
                    body,
                )
                .await
                .is_err()
                {
                    generation.token.cancel();
                }
            }
            BindInstall::CloseWins => {
                // (protocol AE8).
                finish_route_close(&shared, handle).await;
            }
        },
        crate::handler::BindOutcome::Reject { code, message } => {
            // request-error terminals.
            let (code, message) =
                if code.len() > MAX_TERMINAL_CODE_LEN || message.len() > MAX_TERMINAL_MESSAGE_LEN {
                    (
                        CODE_INTERNAL_ERROR.to_owned(),
                        "bind rejection exceeds diagnostic limit".to_owned(),
                    )
                } else {
                    (code, message)
                };
            close_unpublished_bind(&shared, handle).await;
            let code = if code.is_empty() {
                "bind_rejected".to_owned()
            } else {
                code
            };
            emit_error_terminal(
                &shared.terminal_budget,
                &generation,
                FrameId::control(corr),
                &code,
                &message,
            )
            .await;
        }
    }
}

/// Runs the handler's `route_gone` callback once per route under the lifecycle deadline.
/// `true` tells the caller to finalize the route.
#[must_use]
async fn run_route_gone<H: HostHandler>(shared: &Arc<HostShared<H>>, handle: RouteHandle) -> bool {
    if !shared.registry.mark_gone_started(handle) {
        return false;
    }
    let handler = Arc::clone(&shared.handler);
    let deadline = shared.timing.lifecycle_callback_deadline;
    let watchdog = Arc::clone(shared);
    let task = shared.spawn_lifecycle(async move {
        let callback = crate::panic_boundary::redact_sync(|| handler.route_gone(handle));
        if crate::lifecycle_deadline::within(deadline, crate::panic_boundary::redact(callback))
            .await
            .is_err()
        {
            watchdog.fatal.trip(
                &watchdog.shutdown,
                "route_gone callback deadline expired".to_owned(),
            );
        }
    });
    match shared.lifecycle_join("route_gone", task).await {
        Ok(()) => true,
        Err(failure) => failure.running.is_none(),
    }
}

/// A bind that observed its handle without publishing the route still owes route-gone before the handle closes.
async fn close_unpublished_bind<H: HostHandler>(shared: &Arc<HostShared<H>>, handle: RouteHandle) {
    shared.registry.take_rejected_bind(handle);
    finish_route_close(shared, handle).await;
}

pub(crate) async fn close_route_decision<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    handle: RouteHandle,
    decision: CloseDecision,
) {
    if settle_route_work(shared, handle, decision).await {
        finish_route_close(shared, handle).await;
    }
}

pub(crate) async fn finish_route_close<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    handle: RouteHandle,
) -> bool {
    let finalize = run_route_gone(shared, handle).await;
    if finalize {
        shared.registry.finalize_close(handle);
    }
    finalize
}

/// Returns whether the caller owes `finish_route_close`. It returns `false` when another owner
/// runs route-gone: the bind task, an earlier close, or the deferred close this call spawns for
/// work that outlives both close windows.
pub(crate) async fn settle_route_work<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    handle: RouteHandle,
    decision: CloseDecision,
) -> bool {
    match decision {
        CloseDecision::AlreadyGone | CloseDecision::DeferredToBind => false,
        CloseDecision::Owner {
            generation,
            aborts,
            tracker,
        } => {
            let entries: Vec<(PendingKey, Arc<Settlement>)> = generation
                .pending
                .lock()
                .expect("pending lock")
                .iter()
                .filter(|(key, _)| key.0 == handle.channel && key.1 == handle.epoch)
                .map(|(key, entry)| {
                    entry.cancel.cancel();
                    (*key, Arc::clone(&entry.settlement))
                })
                .collect();

            // route-gone must follow dispatch tasks actually stopping.
            let deadline = Instant::now() + shared.timing.route_close_budget;
            tracker.close();
            if timeout_at(deadline, tracker.wait()).await.is_err() {
                for abort in &aborts {
                    abort.abort();
                }
                // A task observes abort only when it yields.
                // A future that never yields prevents its task from observing abort.
                let post_abort_deadline = Instant::now() + shared.timing.route_close_budget;
                if timeout_at(post_abort_deadline, tracker.wait())
                    .await
                    .is_err()
                {
                    // Request code still runs, so route-gone and the route's terminals follow the
                    // end of its tracked work.
                    spawn_deferred_route_close(shared, handle, generation, entries, tracker);
                    return false;
                }
                settle_stopped_route_work(
                    shared,
                    handle,
                    &generation,
                    &entries,
                    post_abort_deadline,
                )
                .await;
            }
            remove_route_pending(&generation, &entries);
            true
        }
    }
}

pub(crate) async fn settle_stopped_route_work<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    handle: RouteHandle,
    generation: &Arc<GenerationCore>,
    entries: &[(PendingKey, Arc<Settlement>)],
    deadline: Instant,
) {
    // Aborting a dispatch task can interrupt settlement before terminal emission completes;
    // `queued` marks the requests whose terminal reached the writer. Requests that still hold
    // their terminal credit go first, so a retry's wait for a fresh credit cannot delay them
    // under the shared deadline.
    let emit_credited = async {
        let mut retries = Vec::new();
        for (key, settlement) in entries {
            let _order = settlement.order.lock().await;
            if settlement.queued.load(Ordering::SeqCst) {
                continue;
            }
            if settlement.won.swap(true, Ordering::SeqCst) {
                retries.push((key, settlement));
                continue;
            }
            emit_won_terminal(
                settlement,
                &shared.terminal_budget,
                generation,
                handle,
                key.2,
                cancelled_terminal(),
            )
            .await;
            settlement.queued.store(true, Ordering::SeqCst);
        }
        retries
    };
    let Ok(retries) = timeout_at(deadline, emit_credited).await else {
        generation.token.cancel();
        return;
    };
    for (key, settlement) in retries {
        let _order = settlement.order.lock().await;
        // A retry whose credit does not free by the deadline leaves that request without a
        // terminal: its route is already closed, and the connection keeps serving its other
        // routes instead of retiring for one request.
        let credited = timeout_at(deadline, settlement.reattach_credit(generation)).await;
        if !matches!(credited, Ok(Ok(()))) || Instant::now() >= deadline {
            drop(settlement.take_credit());
            settlement.queued.store(true, Ordering::SeqCst);
            continue;
        }
        let emitted = timeout_at(
            deadline,
            emit_won_terminal(
                settlement,
                &shared.terminal_budget,
                generation,
                handle,
                key.2,
                cancelled_terminal(),
            ),
        )
        .await;
        settlement.queued.store(true, Ordering::SeqCst);
        if emitted.is_err() {
            generation.token.cancel();
            return;
        }
    }
}

fn remove_route_pending(generation: &GenerationCore, entries: &[(PendingKey, Arc<Settlement>)]) {
    let removed: Vec<PendingEntry> = {
        let mut pending = generation.pending.lock().expect("pending lock");
        entries
            .iter()
            .filter_map(|(key, _)| pending.remove(key))
            .collect()
    };
    drop(removed);
}

fn spawn_deferred_route_close<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    handle: RouteHandle,
    generation: Arc<GenerationCore>,
    entries: Vec<(PendingKey, Arc<Settlement>)>,
    tracker: TaskTracker,
) {
    let owner = Arc::clone(shared);
    let deferred_at = Instant::now();
    let held = tracker.len();
    let deferred_work = shared.defer_route_work(&tracker);
    let task = shared.deferred_closes.track_future(async move {
        tracker.wait().await;
        let stopped_after = deferred_at.elapsed();
        // Terminal emission receives a fresh `route_close_budget` after tracked work stops.
        let deadline = Instant::now() + owner.timing.route_close_budget;
        settle_stopped_route_work(&owner, handle, &generation, &entries, deadline).await;
        remove_route_pending(&generation, &entries);
        let outcome = if finish_route_close(&owner, handle).await {
            "route-gone ran"
        } else {
            "route-gone belongs to another owner or is still running"
        };
        stderr_line(format!(
            "eidnara-host: route {}/{} work stopped {} ms into its deferred close; {outcome}",
            handle.channel,
            handle.epoch,
            stopped_after.as_millis()
        ));
    });
    // `spawn_lifecycle` keeps forced shutdown's `abort_all` from dropping this owner. During
    // forced shutdown `force_drain` may retake the same Closing route; `mark_gone_started`
    // gives route-gone to one owner, and the other leaves finalization to it.
    shared.spawn_lifecycle(task);
    if deferred_work > MAX_DEFERRED_WORK {
        shared.fatal.trip(
            &shared.shutdown,
            format!("{deferred_work} route-tracker entries outlived their routes' close budget"),
        );
    }
    stderr_line(format!(
        "eidnara-host: route {}/{} work outlived its close budget; route-gone runs when it stops ({held} held, {deferred_work} across deferred closes)",
        handle.channel, handle.epoch
    ));
}

/// `MAX_DEFERRED_WORK` limits the live route-tracker entries held by deferred closes. A running
/// `run_blocking` job holds two entries (its closure's completion token and its join task's
/// clone) and an unfinished dispatch task holds one, so about 32 stalled blocking jobs fit, well
/// below Tokio's default blocking-pool limit of 512 threads.
pub(crate) const MAX_DEFERRED_WORK: usize = 64;

/// Stderr logging is best-effort: one long-lived writer thread drains a bounded queue, and a
/// line that finds the queue full behind a stalled stderr is dropped. A line whose writer thread does
/// not start is dropped too, and the next line starts one. The caller never waits for stderr. What is written is a
/// [`crate::dated_line`] of this call, whose text is cut past 64 KiB.
pub fn stderr_line(line: String) {
    if let Ok(queue) = report_queue() {
        let _ = queue.try_send(crate::dated_line(&crate::cut_report(line)));
    }
}

/// Starts the writer thread of [`stderr_line`] ahead of a caller that reports under a lock, so that its first report
/// starts it only where this start is refused.
pub fn start_stderr_writer() {
    let _ = report_queue();
}

fn report_queue() -> std::io::Result<std::sync::mpsc::SyncSender<String>> {
    use std::sync::{Mutex, mpsc};
    static QUEUE: Mutex<Option<mpsc::SyncSender<String>>> = Mutex::new(None);
    crate::keep_started(&QUEUE, || {
        let (tx, rx) = mpsc::sync_channel::<String>(64);
        std::thread::Builder::new()
            .name("eidnara-host-stderr".to_owned())
            .spawn(move || {
                use std::io::Write;
                for line in rx {
                    let _ = std::io::stderr().write_all((line + "\n").as_bytes());
                }
            })?;
        Ok(tx)
    })
}

pub async fn close_generation<H: HostHandler>(
    shared: &Arc<HostShared<H>>,
    generation: &Arc<GenerationCore>,
    begun: Vec<(RouteHandle, CloseDecision)>,
) {
    generation.token.cancel();
    let mut closes = tokio::task::JoinSet::new();
    let sweep = shared.registry.begin_close_generation(generation.id);
    for (handle, decision) in begun.into_iter().chain(sweep) {
        let shared = Arc::clone(shared);
        closes.spawn(async move {
            close_route_decision(&shared, handle, decision).await;
        });
    }
    while closes.join_next().await.is_some() {}
    shared
        .connections
        .lock()
        .expect("connections lock")
        .remove(&generation.id);
}

pub async fn force_close_all_routes<H: HostHandler>(shared: &Arc<HostShared<H>>) {
    let mut drains = tokio::task::JoinSet::new();
    for (handle, aborts, tracker) in shared.registry.force_drain() {
        let shared = Arc::clone(shared);
        drains.spawn(async move {
            for abort in &aborts {
                abort.abort();
            }
            tracker.close();
            if timeout(shared.timing.lifecycle_callback_deadline, tracker.wait())
                .await
                .is_err()
            {
                // Do not finalize while request code may still execute.
                shared.fatal.trip(
                    &shared.shutdown,
                    "dispatch task did not stop before route-gone".to_owned(),
                );
                return;
            }
            finish_route_close(&shared, handle).await;
        });
    }
    while drains.join_next().await.is_some() {}
}

/// Best-effort connection `Goodbye` (0/0/0), queued after drain terminals so
/// clients do not retire the generation before those terminals arrive
/// (protocol §12 step 4).
pub async fn send_connection_goodbye(
    generation: Arc<GenerationCore>,
    deadline: tokio::time::Instant,
) {
    let bytes = encode_owned_frame(
        FrameType::Goodbye,
        pure_header_flags(),
        FrameId::control(0),
        Vec::new(),
    )
    .expect("header-only Goodbye always encodes");
    let (written, completed) = tokio::sync::oneshot::channel();
    if generation
        .writer
        .send_before(
            OutboundFrame {
                bytes,
                tail: Vec::new(),
                direct: None,
                charge: crate::wire::ByteCharge::none(),
                written: Some(Box::new(move |_| {
                    let _ = written.send(());
                })),
                credit: None,
            },
            deadline,
        )
        .await
        .is_ok()
    {
        let _ = tokio::time::timeout_at(deadline, completed).await;
    }
}

pub fn handle_cancel(generation: &GenerationCore, key: PendingKey) {
    let pending = generation.pending.lock().expect("pending lock");
    if let Some(entry) = pending.get(&key)
        && !entry.settlement.is_settled()
    {
        entry.cancel.cancel();
    }
}

#[cfg(test)]
mod tests {
    use super::{Terminal, bounded_terminal_error, error_body_json_into, error_body_len};

    #[test]
    fn error_body_length_model_is_exact_with_and_without_retry_hint() {
        for retry_after_ms in [None, Some(0), Some(9), Some(10), Some(50), Some(u64::MAX)] {
            let code = "quoted\"code";
            let message = "line one\nline two\\tail";
            let expected = error_body_len(code, message, retry_after_ms);
            let body =
                error_body_json_into(Vec::with_capacity(expected), code, message, retry_after_ms);
            assert_eq!(body.len(), expected);
            assert_eq!(body.capacity(), expected);

            let parsed: serde_json::Value =
                serde_json::from_slice(&body).expect("valid error JSON");
            assert_eq!(parsed["code"], code);
            assert_eq!(parsed["message"], message);
            match retry_after_ms {
                Some(value) => assert_eq!(parsed["retry_after_ms"], value),
                None => assert!(parsed.get("retry_after_ms").is_none()),
            }
        }
    }

    #[test]
    fn terminal_frame_bytes_match_the_serializer() {
        use crate::config::TERMINAL_FRAME_BYTES;
        use crate::wire::HEADER_LEN;
        // Every byte a control character: the widest JSON escape the serializer emits.
        let code = "\u{1}".repeat(super::MAX_TERMINAL_CODE_LEN);
        let message = "\u{1}".repeat(super::MAX_TERMINAL_MESSAGE_LEN);
        let body = error_body_json_into(Vec::new(), &code, &message, Some(u64::MAX));
        assert_eq!(body.len(), error_body_len(&code, &message, Some(u64::MAX)));
        assert_eq!(
            (body.len() + HEADER_LEN) as u64,
            TERMINAL_FRAME_BYTES,
            "the reserved terminal slice is exactly the serializer's worst case"
        );
        let terminal_block_body_capacity = crate::ring_transport::ring_profile()
            .geometry()
            .class(shm_transport::pool::BlockClass::Terminal)
            .body_capacity();
        assert!(
            TERMINAL_FRAME_BYTES <= terminal_block_body_capacity,
            "terminal frame {TERMINAL_FRAME_BYTES} must fit a terminal block body of \
             {terminal_block_body_capacity}"
        );
    }

    #[test]
    fn diagnostic_limit_substitution_drops_retry_hint() {
        let terminal = bounded_terminal_error("x".repeat(129), "message".to_owned(), Some(50));
        let Terminal::Error {
            code,
            message,
            retry_after_ms,
        } = terminal
        else {
            panic!("expected error terminal");
        };
        assert_eq!(code, "internal_error");
        assert_eq!(message, "handler error exceeds diagnostic limit");
        assert_eq!(retry_after_ms, None);
    }
}
