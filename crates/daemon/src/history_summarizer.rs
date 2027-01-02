//! The writer persists transitions through idle, firing, awaiting_producer, validating, and publishing.
//! The writer verifies the pinned ordinal-range chunk fingerprint and fails on mismatch.
//! The publish transaction uses CAS gating and exposes its writes through the m1 watermark.
//! The next materializing pass exposes publish writes through the m1 watermark without mutating cached render state.

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use memory_store::memory_reviewer_jobs::{
    MemoryReviewerJobError, MemoryReviewerJobOutcome, MemoryReviewerJobRefusal,
    MemoryReviewerJobState,
};
use memory_store::{
    HistorySegmentSetGeneration, HistorySummarizerChunkRange, HistorySummarizerChunkRetry,
    HistorySummarizerDurableState, HistorySummarizerEventCandidate, HistorySummarizerPhase,
    HistorySummarizerPrimerCandidate, HistorySummarizerPublishError,
    HistorySummarizerPublishPredicate, HistorySummarizerPublishRequest,
    HistorySummarizerPublishResult, HistorySummarizerRetryKey,
    HistorySummarizerSelectedMessageIdentity, HistorySummarizerUserMemoryCandidate, LoadedState,
    MemoryReviewerActivation, MemoryReviewerNonadmissionCode, MemoryStore, MemoryStoreError,
    PendingPublication, PublishEnd, StoredHistorySegment,
    summarizer_timeline::{
        AbandonClass, FiringOutcome, FiringTrigger, MODEL_FAILURES_CAPACITY, ModelFailure,
        ModelFailureCause, ModelFailures, NoFire, NoFireReason,
    },
};

use crate::history_summarizer_chunk::{counted_retry, is_placeholder_run_id};
use crate::history_summarizer_citations::{ClaimsOutcome, ExtractionOutcome, FrozenAliasTable};
use crate::history_summarizer_producer::{
    ErrorClass, ErrorClassification, HistorySummarizerProducer, HistorySummarizerProducerError,
    INVALID_MODEL_CODE, OVER_HOST_BOUND_CODE, ProducerOutput, RunHandle, RunState, attach_cleanup,
};
use crate::history_summarizer_validate::{
    HistorySummarizerChunk, HistorySummarizerValidationError, StoredHistorySegmentRange,
    ValidateOptions, ValidatedChunk, ValidatedHistorySegment, validate_history_summarizer_output,
};
use crate::memory_reviewer::handoff::{
    self, Handoff, HandoffError, HandoffRequest, HandoffTarget, PreparedActivation,
};
use crate::summarizer_failures::AdmittedRun;
use crate::transform::MAX_CAS_RETRIES;
use host_runtime::model_execution::backend::{
    HARNESS_UNAVAILABLE_DETAIL, is_content_doubt, is_content_filter, is_provider_answer,
    is_provider_stop, is_provider_unavailable, is_provider_unreached, is_stream_error,
};
use host_runtime::model_execution::protocol::ErrorScope;
use host_runtime::model_execution::subprocess::canonical_provider;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

/// `HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS` sets a 60-second cooldown after an abandoned history_summarizer firing.
pub const HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS: i64 = 60_000;

/// The longest cooldown that the daemon computes and that a read honors: one hour, the host's cap of a provider's retry delay.
const MAX_BACKOFF_MS: i64 = 3_600_000;

/// The stored end of the session's cooldown, where it is later than `now_ms` by at most [`MAX_BACKOFF_MS`]. An end further from it reads as over, whether the clock was set back after the stamp or a longer end was stored. The read clears nothing, so an end that is still stored holds again once the clock comes within the hour of it.
///
/// Every comparison of the stored end with a clock goes through here: a plain `now < end` holds a session for as long as a fast clock was ahead. Read `now_ms` after loading the state. A reading from before the load can stand more than an hour from an honest hour that was stored in between, and reads it as over.
pub(crate) fn active_backoff_until(
    summarizer: &HistorySummarizerDurableState,
    now_ms: i64,
) -> Option<i64> {
    paused_backoff_until(summarizer, 0, now_ms)
}

/// The end of a wait of `pause_ms` that follows the stored cooldown, where it is later than `now_ms`. The hour bounds the stored end alone: one of a full hour holds with its pause, and one that reads as over brings no pause either.
pub(crate) fn paused_backoff_until(
    summarizer: &HistorySummarizerDurableState,
    pause_ms: i64,
    now_ms: i64,
) -> Option<i64> {
    summarizer
        .failure_backoff_at_ms
        .filter(|until| until.saturating_sub(now_ms) <= MAX_BACKOFF_MS)
        .map(|until| until.saturating_add(pause_ms))
        .filter(|until| *until > now_ms)
}

/// The extra pause limits repeat charges when any attempt in the latest run has an unexplained failure. The first [`UNEXPLAINED_AT_A_MINUTE`] consecutive runs on the same model chain add zero to the stored cooldown. Each later run doubles the total wait until the extra pause reaches [`EXHAUSTED_CHUNK_PAUSE_MS`]. A successful summary or a model chain change resets the extra pause to zero.
///
/// [`EXHAUSTED_CHUNK_PAUSE_MS`]: crate::history_summarizer_chunk::EXHAUSTED_CHUNK_PAUSE_MS
pub(crate) fn unexplained_pause_ms(
    summarizer: &HistorySummarizerDurableState,
    model_chain: &[String],
) -> i64 {
    let Some(ended) = summarizer.model_failures.as_ref() else {
        return 0;
    };
    if !ended.unexplained || ended.model_chain_digest != model_chain_digest(model_chain) {
        return 0;
    }
    let doublings = ended.runs.saturating_sub(UNEXPLAINED_AT_A_MINUTE);
    let wait =
        HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS.saturating_mul(2_i64.saturating_pow(doublings));
    let longer = wait - HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS;
    longer.min(crate::history_summarizer_chunk::EXHAUSTED_CHUNK_PAUSE_MS)
}

/// Whether at least as many runs in a row ended without a summary as a chunk has before a placeholder can take its place, whatever the cause was: up to there each run tries something else. A user is told of it once. A placeholder does not end the row, and a run that gave way or that a restart cut is none of it. It is `false` where every model of the chain failed for what the harness has told already.
pub(crate) fn keeps_failing(
    summarizer: &HistorySummarizerDurableState,
    model_chain: &[String],
) -> bool {
    summarizer.model_failures.as_ref().is_some_and(|ended| {
        ended.runs >= crate::history_summarizer_chunk::PLACEHOLDER_AFTER_FAILURES
            && ended.model_chain_digest == model_chain_digest(model_chain)
            && ended
                .models
                .iter()
                .any(|model| !model.cause.is_told_at_the_route())
    })
}

/// The failed firings in a row behind which [`unexplained_pause_ms`] adds nothing yet.
const UNEXPLAINED_AT_A_MINUTE: u32 = 3;

const CHAIN_EXHAUSTED_PERMANENT_PREFIX: &str = "chain-exhausted-permanent:";
const AUTH_REQUIRED_PREFIX: &str = "auth-required:";
const UNKNOWN_ERROR_CLASS_PREFIX: &str = "unknown-error-class:";
/// The host's code for a send that its harness cannot serve.
const HARNESS_UNAVAILABLE_CODE: &str = "host.harness_unavailable";
/// The host's code for a subscription to a session that has no such run.
const RUN_MISSING_CODE: &str = "host.run_missing";

pub(crate) fn to_stored_history_segment(
    c: &ValidatedHistorySegment,
    created_at_ms: i64,
    boundary_dates: &BTreeMap<String, String>,
) -> StoredHistorySegment {
    StoredHistorySegment {
        sequence: c.sequence as i64,
        start_message: c.start_message as i64,
        end_message: c.end_message as i64,
        start_message_id: c.start_message_id.clone(),
        end_message_id: c.end_message_id.clone(),
        start_date: boundary_dates.get(&c.start_message_id).cloned(),
        end_date: boundary_dates.get(&c.end_message_id).cloned(),
        title: c.title.clone(),
        content: c.content.clone(),
        p1: c.p1.clone(),
        p2: c.p2.clone(),
        p3: c.p3.clone(),
        p4: c.p4.clone(),
        // The validator captures any `\d+`; the documented range is 1 through
        // 100, so the value is clamped before it narrows to `i32`.
        importance: c
            .importance
            .map(|i| i32::try_from(i.clamp(1, 100)).unwrap_or(100))
            .unwrap_or(50),
        episode_type: c.episode_type.clone(),
        // Strict validation rejects tierless output.
        // P1 determines `legacy` so a validation bypass cannot mark a flat row as v2.
        legacy: if c.p1.as_deref().is_some_and(|p1| !p1.trim().is_empty()) {
            0
        } else {
            1
        },
        created_at: created_at_ms,
        claims: c.claims.clone(),
    }
}

fn source_history_segment(
    history_segments: &[crate::history_summarizer_validate::ValidatedHistorySegment],
    origin: Option<u64>,
) -> Option<&crate::history_summarizer_validate::ValidatedHistorySegment> {
    origin
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| history_segments.get(index as usize))
}

fn to_store_event(
    event: &crate::history_summarizer_validate::ParsedEvent,
    history_segments: &[crate::history_summarizer_validate::ValidatedHistorySegment],
    created_at: i64,
) -> HistorySummarizerEventCandidate {
    HistorySummarizerEventCandidate {
        kind: event.kind.clone(),
        at_history_segment: event.at_history_segment,
        history_segment_id: source_history_segment(history_segments, event.at_history_segment)
            .map(|history_segment| history_segment.sequence),
        fields_json: serde_json::to_string(&event.fields).unwrap_or_else(|_| "{}".to_string()),
        created_at,
        harness: "module".to_string(),
    }
}

fn to_store_primer(
    candidate: &crate::history_summarizer_validate::PrimerCandidate,
    session_id: &str,
    project_path: &str,
    history_segments: &[crate::history_summarizer_validate::ValidatedHistorySegment],
    created_at: i64,
) -> HistorySummarizerPrimerCandidate {
    let source = source_history_segment(history_segments, candidate.origin_history_segment_index);
    let start = source.or_else(|| history_segments.first());
    let end = source.or_else(|| history_segments.last());
    HistorySummarizerPrimerCandidate {
        project_path: project_path.to_string(),
        session_id: session_id.to_string(),
        question: candidate.question.clone(),
        source_history_segment_start: start.map(|history_segment| history_segment.start_message),
        source_history_segment_end: end.map(|history_segment| history_segment.end_message),
        source_start_message_id: start
            .map(|history_segment| history_segment.start_message_id.clone())
            .unwrap_or_default(),
        source_end_message_id: end
            .map(|history_segment| history_segment.end_message_id.clone())
            .unwrap_or_default(),
        source_message_time: created_at,
        created_at,
    }
}

fn to_store_user_observation(
    observation: &crate::history_summarizer_validate::UserObservationCandidate,
    session_id: &str,
    history_segments: &[crate::history_summarizer_validate::ValidatedHistorySegment],
    created_at: i64,
) -> HistorySummarizerUserMemoryCandidate {
    let source = source_history_segment(history_segments, observation.origin_history_segment_index);
    let start = source.or_else(|| history_segments.first());
    let end = source.or_else(|| history_segments.last());
    HistorySummarizerUserMemoryCandidate {
        content: observation.content.clone(),
        session_id: session_id.to_string(),
        source_history_segment_start: start.map(|history_segment| history_segment.start_message),
        source_history_segment_end: end.map(|history_segment| history_segment.end_message),
        created_at,
    }
}

/// The snapshot fingerprint detects pinned-item insertion, removal, ID, kind, and byte-length changes.
/// The fingerprint records byte lengths rather than content bytes.
/// The fingerprint changes when chunk items are inserted, removed, or assigned different IDs or types.
/// The fingerprint ignores unrelated metadata drift and same-length content edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkSnapshotItem<'a> {
    pub id: &'a str,
    pub kind: &'a str,
    pub byte_len: usize,
}

pub fn compute_chunk_fingerprint(items: &[ChunkSnapshotItem<'_>]) -> String {
    let pieces = items
        .iter()
        .map(|item| format!("{}:{}:{}", item.id, item.kind, item.byte_len))
        .collect::<Vec<_>>()
        .join("|");
    crate::vector_generation::sha256_hex(pieces.as_bytes())
}

pub fn model_chain_digest(model_chain: &[String]) -> String {
    crate::vector_generation::sha256_hex(
        &serde_json::to_vec(model_chain).expect("a model chain serializes"),
    )
}

/// The key of a firing under `model_chain` and the configured `token_budget`.
pub(crate) fn retry_key(model_chain: &[String], token_budget: usize) -> HistorySummarizerRetryKey {
    HistorySummarizerRetryKey {
        model_chain_digest: model_chain_digest(model_chain),
        token_budget,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FireOutcome {
    Fired(HistorySummarizerDurableState),
    Busy(HistorySummarizerDurableState),
}

#[derive(Debug, thiserror::Error)]
pub enum HistorySummarizerStateError {
    #[error("history_summarizer invalid chunk range: from {from_ordinal} is after to {to_ordinal}")]
    InvalidRange { from_ordinal: u64, to_ordinal: u64 },
    #[error("history_summarizer invalid transition: event {event} cannot run from {from}", from = from.as_str())]
    InvalidTransition {
        from: HistorySummarizerPhase,
        event: &'static str,
    },
    #[error(
        "history_summarizer firing {firing_seq} is missing producer ids needed for reattach/publish"
    )]
    MissingProducerIds { firing_seq: u64 },
    #[error("history_summarizer chunk fingerprint mismatch: expected {expected}, found {found}")]
    FingerprintMismatch { expected: String, found: String },
    #[error("history_summarizer producer {field} takes {bytes} serialized bytes, over {limit}")]
    ProducerIdentityOverBound {
        field: &'static str,
        bytes: usize,
        limit: usize,
    },
    /// A write found no session row: a delete removed it, or no pass has committed one.
    #[error("history_summarizer state has no session row to stand on")]
    SessionRowMissing,
    /// The row has moved on since the messages of the firing were selected, and no model has been asked over them. The next pass selects anew.
    #[error(
        "history_summarizer firing gave way: the session has moved on since its messages were selected"
    )]
    GaveWay,
    #[error("store: {0}")]
    Store(MemoryStoreError),
    #[error("publish: {0}")]
    Publish(HistorySummarizerPublishError),
}

impl From<MemoryStoreError> for HistorySummarizerStateError {
    fn from(e: MemoryStoreError) -> Self {
        HistorySummarizerStateError::Store(e)
    }
}

impl From<HistorySummarizerPublishError> for HistorySummarizerStateError {
    fn from(e: HistorySummarizerPublishError) -> Self {
        HistorySummarizerStateError::Publish(e)
    }
}

/// The fire operation enforces single-flight.
/// A non-idle phase returns `Busy` with the unchanged state.
#[allow(clippy::too_many_arguments)] // The durable firing snapshot carries each fence explicitly.
pub fn fire(
    current: &HistorySummarizerDurableState,
    from_ordinal: u64,
    to_ordinal: u64,
    chunk_fingerprint: String,
    selected_range_identities: Vec<HistorySummarizerSelectedMessageIdentity>,
    expected_revert_epoch: u64,
    history_segment_set_generation: HistorySegmentSetGeneration,
    fired_at_ms: i64,
) -> Result<FireOutcome, HistorySummarizerStateError> {
    if from_ordinal > to_ordinal {
        return Err(HistorySummarizerStateError::InvalidRange {
            from_ordinal,
            to_ordinal,
        });
    }
    if current.state != HistorySummarizerPhase::Idle {
        return Ok(FireOutcome::Busy(current.clone()));
    }

    Ok(FireOutcome::Fired(HistorySummarizerDurableState {
        state: HistorySummarizerPhase::Firing,
        firing_seq: current.firing_seq.saturating_add(1),
        chunk_range: Some(HistorySummarizerChunkRange {
            from_ordinal,
            to_ordinal,
        }),
        chunk_fingerprint,
        selected_range_identities,
        producer_session_id: None,
        producer_run_id: None,
        producer_harness: None,
        fired_at_ms: Some(fired_at_ms),
        expected_revert_epoch,
        history_segment_set_generation,
        failure_backoff_at_ms: current.failure_backoff_at_ms,
        last_failure: current.last_failure.clone(),
        // A fire clears the prior skip reason.
        last_no_fire: None,
        consecutive_publish_failures: current.consecutive_publish_failures,
        consecutive_refusals: current.consecutive_refusals,
        chunk_retry: current.chunk_retry.clone(),
        // A reservation left by an earlier firing is not this firing's to publish; its job stays a capped reservation the expiry sweep closes.
        memory_reviewer_reservation: None,
        ..current.carried_forward()
    }))
}

pub fn producer_started(
    current: &HistorySummarizerDurableState,
    producer_session_id: String,
    producer_run_id: String,
    producer_harness: String,
) -> Result<HistorySummarizerDurableState, HistorySummarizerStateError> {
    require_phase(current, HistorySummarizerPhase::Firing, "producer_started")?;
    let mut next = current.clone();
    next.state = HistorySummarizerPhase::AwaitingProducer;
    next.producer_session_id = Some(producer_session_id);
    next.producer_run_id = Some(producer_run_id);
    // Recovery reattaches using the harness that started the run.
    next.producer_harness = Some(producer_harness);
    // Establishing a producer run clears failure detail and retry cooldown from the prior firing.
    let by_a_model = answered_by_a_model(&next);
    next.failure_backoff_at_ms.take_if(|_| by_a_model);
    next.last_failure = None;
    Ok(next)
}

pub fn output_received(
    current: &HistorySummarizerDurableState,
    _output_text: &str,
) -> Result<HistorySummarizerDurableState, HistorySummarizerStateError> {
    require_phase(
        current,
        HistorySummarizerPhase::AwaitingProducer,
        "output_received",
    )?;
    let mut next = current.clone();
    next.state = HistorySummarizerPhase::Validating;
    Ok(next)
}

pub fn validation_ok(
    current: &HistorySummarizerDurableState,
) -> Result<HistorySummarizerDurableState, HistorySummarizerStateError> {
    require_phase(current, HistorySummarizerPhase::Validating, "validation_ok")?;
    let mut next = current.clone();
    next.state = HistorySummarizerPhase::Publishing;
    Ok(next)
}

pub fn tx_committed(
    current: &HistorySummarizerDurableState,
) -> Result<HistorySummarizerDurableState, HistorySummarizerStateError> {
    require_phase(current, HistorySummarizerPhase::Publishing, "tx_committed")?;
    let mut next = current.cleared_of_in_flight_firing();
    next.consecutive_publish_failures = 0;
    Ok(next)
}

pub fn tx_conflict(
    current: &HistorySummarizerDurableState,
    failure_backoff_at_ms: i64,
) -> Result<HistorySummarizerDurableState, HistorySummarizerStateError> {
    require_phase(current, HistorySummarizerPhase::Publishing, "tx_conflict")?;
    Ok(abandon(
        current,
        failure_backoff_at_ms,
        AbandonClass::Invalidated,
    ))
}

/// The state machine releases the single-flight lease after a terminal, missing, or expired producer, validation rejection, or stale snapshot.
/// The state machine retains the failed firing sequence after releasing the lease.
/// The next fire increments the retained firing sequence.
pub fn abandon(
    current: &HistorySummarizerDurableState,
    failure_backoff_at_ms: i64,
    class: AbandonClass,
) -> HistorySummarizerDurableState {
    abandon_with_detail(current, failure_backoff_at_ms, None, class)
}

/// Durable state preserves failure detail independently of spawned-task stderr.
/// Without durable failure detail, a state dump cannot distinguish connect or bind failures from other failures.
pub fn abandon_with_detail(
    current: &HistorySummarizerDurableState,
    failure_backoff_at_ms: i64,
    detail: Option<String>,
    class: AbandonClass,
) -> HistorySummarizerDurableState {
    let mut next = HistorySummarizerDurableState {
        state: HistorySummarizerPhase::Idle,
        firing_seq: current.firing_seq,
        failure_backoff_at_ms: Some(
            failure_backoff_at_ms.max(current.source_retry_at_ms.unwrap_or(failure_backoff_at_ms)),
        ),
        last_failure: detail
            .map(|detail| bounded_detail(&detail))
            .or_else(|| current.last_failure.clone()),
        consecutive_publish_failures: current.consecutive_publish_failures,
        consecutive_refusals: current.consecutive_refusals,
        chunk_retry: current.chunk_retry.clone(),
        memory_reviewer_reservation: current.memory_reviewer_reservation.clone(),
        ..current.carried_forward()
    };
    next.record_outcome(FiringOutcome::Abandoned { class });
    next
}

/// The count behind one more `fault` of the chunk `range` under `key`; a count kept for a chunk starting elsewhere, or under another chain or budget, starts over. The end is the failed firing's own, so a later re-adoption knows which messages the count describes. `head` is the message it began with, by which a pass knows that another one has come to its place.
fn count_on_chunk(
    kept: Option<&HistorySummarizerChunkRetry>,
    range: &HistorySummarizerChunkRange,
    head: Option<&str>,
    key: &HistorySummarizerRetryKey,
    fault: ChunkFault,
) -> HistorySummarizerChunkRetry {
    let kept = counted_retry(kept, range.from_ordinal, key);
    let failures = kept.map_or(0, |retry| retry.failures);
    let mut overruns = kept.map_or(0, |retry| retry.overruns);
    let mut held_short = kept.and_then(|retry| retry.held_short);
    if let ChunkFault::HeldShort(place, limit) = fault {
        // The pair and the total stay in step. A pair of another limit gives its runs back, as a pass with this limit does, and a run that either count cannot take is counted in neither.
        let held = &mut held_short.get_or_insert_default()[place];
        let (at, mut runs) = held.unwrap_or((limit, 0));
        if at != limit {
            overruns = overruns.saturating_sub(std::mem::take(&mut runs).into());
        }
        let counted = runs.checked_add(1).zip(overruns.checked_add(1));
        (runs, overruns) = counted.unwrap_or((runs, overruns));
        *held = Some((limit, runs));
    }
    HistorySummarizerChunkRetry {
        chunk_start: range.from_ordinal,
        chunk_end: range.to_ordinal,
        chunk_head: head.map(str::to_owned),
        failures: match fault {
            ChunkFault::Failed => failures.saturating_add(1),
            ChunkFault::Certain => failures
                .saturating_add(1)
                .max(crate::history_summarizer_chunk::SHRINK_CHUNK_AFTER_FAILURES),
            ChunkFault::Overran | ChunkFault::HeldShort(..) => failures,
        },
        overruns: overruns.saturating_add(u32::from(fault == ChunkFault::Overran)),
        held_short,
        model_chain_digest: key.model_chain_digest.clone(),
        token_budget: key.token_budget,
    }
}

/// What a failed firing says of its chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkFault {
    /// A retry of the same bytes would likely fail again: the answer was refused, the provider found the text too long, or it refused the request for good.
    Failed,
    /// The same bytes would fail again for certain: the provider's content filter ended the answer, which is paid each time, or the request is over the host's bound. An error of the provider that can be about the content counts here too, since the same bytes can be refused again. It is one failure, and the next chunk is built under half of the budget at once. A chunk that is shorter than that goes out whole again.
    Certain,
    /// The run was ended by its time limit, the daemon's or the one that the harness sets on a request to the model's provider. A shorter chunk can be done in time, and a provider that hangs ends a run the same way, so this is no fault of the text.
    Overran,
    /// [`Self::Overran`] by the limit, in milliseconds, that the harness sets on a request to the provider at this place among those that the daemon calls. It is forgotten where that provider's limit changes.
    HeldShort(usize, u32),
}

/// What the end of a run by `err` says of the chunk that it was sent, `None` where that is nothing. A failed cancel or close around the run's own error says nothing of it either.
pub fn chunk_fault(err: &HistorySummarizerProducerError) -> Option<ChunkFault> {
    let err = without_cleanup(err);
    if is_over_host_bound(err) || ended_by_content_filter(err) || ended_in_content_doubt(err) {
        return Some(ChunkFault::Certain);
    }
    if chunk_failed_the_run(err) {
        return Some(ChunkFault::Failed);
    }
    if err.harness_limit_ms().is_some() {
        return Some(ChunkFault::Overran);
    }
    match err {
        HistorySummarizerProducerError::TimedOut => Some(ChunkFault::Overran),
        HistorySummarizerProducerError::RunFailed { detail, .. }
            if host_runtime::model_execution::backend::is_run_timeout(detail) =>
        {
            Some(ChunkFault::Overran)
        }
        _ => None,
    }
}

/// The run's own error: a failed cancel or close wraps it, and the wrapper says nothing of the chunk.
fn without_cleanup(err: &HistorySummarizerProducerError) -> &HistorySummarizerProducerError {
    let mut err = err;
    while let HistorySummarizerProducerError::CleanupFailed {
        primary: Some(primary),
        ..
    } = err
    {
        err = primary.as_ref();
    }
    err
}

fn is_over_host_bound(err: &HistorySummarizerProducerError) -> bool {
    err.code() == Some(OVER_HOST_BOUND_CODE)
}

/// Whether the content filter of the model's provider ended the answer of the run, by a word that is known for one.
fn ended_by_content_filter(err: &HistorySummarizerProducerError) -> bool {
    matches!(without_cleanup(err), HistorySummarizerProducerError::RunFailed { detail, .. } if is_content_filter(detail))
}

/// Whether the run ended on a provider's error that can be about the content of the request. It is told as no refusal of the content. The chunk goes to no further model in that firing and counts as behind a content filter's stop, so a later firing can send the first model the same messages.
fn ended_in_content_doubt(err: &HistorySummarizerProducerError) -> bool {
    matches!(without_cleanup(err), HistorySummarizerProducerError::RunFailed { detail, .. } if is_content_doubt(detail))
}

/// What the end of one model's run by `err` adds to the count of the chunk, where `falls_back` says that the firing asks another model behind it. An end that would come again for certain counts there as well, since the next firing asks this model with the same bytes whatever the ones behind it say. They are asked without a `retry_key` then, so a firing counts once, also where a restart comes between. `ran_over` keeps a wait of the firing that ended at the limit which the harness sets on a request to the provider of `model`, and which stands at the next firing too: it counts with the firing's last end where that end counts nothing, so an end behind it counts as it does without a limit. A restart forgets it, and the run that is taken up counts by its own end.
fn counted_behind_a_model(
    err: &HistorySummarizerProducerError,
    model: &str,
    falls_back: bool,
    ran_over: &mut Option<ChunkFault>,
) -> Option<ChunkFault> {
    let limit = without_cleanup(err).harness_limit_ms();
    if let (Some(limit), Some(place)) = (limit, crate::transform::ProviderTimeouts::place(model)) {
        *ran_over = Some(ChunkFault::HeldShort(place, limit));
    }
    let counts = |fault: &ChunkFault| !falls_back || *fault == ChunkFault::Certain;
    let counted = chunk_fault(err).filter(|fault| limit.is_none() && counts(fault));
    counted.or(ran_over.filter(|_| !falls_back))
}

/// Whether a run's own error says something about the chunk itself, so a retry of the same bytes would likely fail again.
/// A permanent failure counts only when the model provider reported it. A host setup failure fails every chunk the same way, and counting it would publish placeholders over history a working model could summarize.
fn chunk_failed_the_run(err: &HistorySummarizerProducerError) -> bool {
    if err.is_cross_incarnation_unknown() {
        return false;
    }
    let classification = err.classification();
    // A credential-source failure reached no model, so it says nothing about the chunk.
    if classification
        .is_some_and(|classification| classification.scope == ErrorScope::CredentialSource)
    {
        return false;
    }
    match classification.map(|classification| classification.class) {
        Some(ErrorClass::ContextOverflow) => true,
        Some(ErrorClass::Permanent) => matches!(
            err,
            HistorySummarizerProducerError::RunFailed { detail, .. }
                if host_runtime::model_execution::backend::is_provider_reported_failure(detail)
        ),
        _ => false,
    }
}

/// Keeps a Publishing firing that holds a MemoryReviewer reservation in place with the failure recorded, so recovery reconciles it against the reservation instead of refiring the model.
pub fn retain_with_detail(
    current: &HistorySummarizerDurableState,
    failure_backoff_at_ms: i64,
    detail: Option<String>,
) -> HistorySummarizerDurableState {
    let mut next = retain_backoff(current, failure_backoff_at_ms, detail);
    next.consecutive_publish_failures = current.consecutive_publish_failures.saturating_add(1);
    next
}

/// Arms the backoff without incrementing `consecutive_publish_failures`, for a refusal the store already counted.
fn retain_backoff(
    current: &HistorySummarizerDurableState,
    failure_backoff_at_ms: i64,
    detail: Option<String>,
) -> HistorySummarizerDurableState {
    let mut next = current.clone();
    next.failure_backoff_at_ms = Some(failure_backoff_at_ms);
    next.last_failure = detail
        .map(|detail| bounded_detail(&detail))
        .or_else(|| current.last_failure.clone());
    next
}

pub use memory_store::MAX_SUMMARIZER_DETAIL_BYTES;

pub(crate) fn bounded_detail(detail: &str) -> String {
    detail[..detail.floor_char_boundary(memory_store::MAX_RAW_SUMMARIZER_DETAIL_BYTES)].to_string()
}

/// Whether a state's recorded reservation belongs to its own firing; a reservation carried from an earlier firing is not one this firing can publish.
pub(crate) trait HoldsReservation {
    fn holds_reservation(&self) -> bool;
}

impl HoldsReservation for HistorySummarizerDurableState {
    fn holds_reservation(&self) -> bool {
        self.memory_reviewer_reservation
            .as_ref()
            .is_some_and(|held| held.firing_seq == self.firing_seq)
    }
}

pub fn verify_chunk_fingerprint(
    expected: &str,
    observed: &str,
) -> Result<(), HistorySummarizerStateError> {
    if expected == observed {
        Ok(())
    } else {
        Err(HistorySummarizerStateError::FingerprintMismatch {
            expected: expected.to_string(),
            found: observed.to_string(),
        })
    }
}

pub fn publish_predicate(
    state: &HistorySummarizerDurableState,
) -> Result<HistorySummarizerPublishPredicate, HistorySummarizerStateError> {
    let Some(producer_run_id) = state.producer_run_id.clone() else {
        return Err(HistorySummarizerStateError::MissingProducerIds {
            firing_seq: state.firing_seq,
        });
    };
    Ok(HistorySummarizerPublishPredicate {
        firing_seq: state.firing_seq,
        producer_run_id,
        chunk_fingerprint: state.chunk_fingerprint.clone(),
        selected_range_identities: state.selected_range_identities.clone(),
        history_segment_set_generation: state.history_segment_set_generation,
    })
}

/// Writes a firing's state onto the session's row and never creates it: a firing can outlive the commit of its session's delete, and a row made behind that commit would hold content of the deleted session.
/// A pass can commit between the read of the row and this write. The state is then written onto the row as that pass left it, since a model may have been paid for what it stands for. A writer that moved the firing itself on wins. So does any writer over the first write of a firing, onto an idle row: no model is asked yet, and a pass may have taken a message away that the prompt holds.
pub fn persist_history_summarizer_state(
    store: &MemoryStore,
    session_id: &str,
    next_state: HistorySummarizerDurableState,
) -> Result<u64, HistorySummarizerStateError> {
    write_firing_state(store, session_id, next_state, None)
}

/// As [`persist_history_summarizer_state`]. Where `next_state` ends the firing, `fault` is what its end says of the chunk. The count is in the same commit, so an end that is stored has its fault counted, whatever stops the daemon behind it.
fn write_firing_state(
    store: &MemoryStore,
    session_id: &str,
    next_state: HistorySummarizerDurableState,
    fault: Option<ChunkFault>,
) -> Result<u64, HistorySummarizerStateError> {
    let mut lost = None;
    let mut retries = 0;
    loop {
        let loaded = store.load(session_id)?;
        let row_version = loaded
            .row_version
            .ok_or(HistorySummarizerStateError::SessionRowMissing)?;
        let mut meta = loaded.meta.clone();
        let current = &meta.history_summarizer;
        let firing = (
            current.firing_seq,
            current.state.clone(),
            current.producer_run_id.clone(),
        );
        let is_first_write = current.state == HistorySummarizerPhase::Idle;
        if let Some((before, conflict)) = lost.take()
            && before != firing
        {
            return Err(HistorySummarizerStateError::Store(conflict));
        }
        if current.state == HistorySummarizerPhase::Idle
            && next_state.state != HistorySummarizerPhase::Idle
            && next_state.firing_seq == current.firing_seq
        {
            return Err(HistorySummarizerStateError::InvalidTransition {
                from: HistorySummarizerPhase::Idle,
                event: "resume_ended_firing",
            });
        }
        let durable = std::mem::replace(&mut meta.history_summarizer, next_state.clone());
        keep_fields_other_writers_own(&durable, &mut meta.history_summarizer);
        if let Some(fault) = fault
            && durable.firing_seq == next_state.firing_seq
            && let Some(counted) = counted_fault(store, session_id, &durable, fault)
        {
            meta.history_summarizer.chunk_retry = Some(counted);
        }
        if meta == loaded.meta {
            return Ok(row_version);
        }
        #[cfg(test)]
        BEFORE_STATE_COMMIT.with_borrow_mut(|hook| hook.iter_mut().for_each(|hook| hook()));
        match store.commit(session_id, Some(row_version), &loaded.core, &meta) {
            Err(conflict @ MemoryStoreError::CasConflict { .. })
                if !is_first_write && retries < MAX_CAS_RETRIES =>
            {
                retries += 1;
                lost = Some((firing, conflict));
            }
            written => return Ok(written?),
        }
    }
}

/// The count of the chunk that the firing in flight in `durable` was sent, with one more `fault`. `None` where the row holds no firing in flight; for a firing that an older build started, which does not say what it is counted under; and where a pass re-adopted one of its messages or found one gone, since the fault belongs to bytes no longer in the chunk. Such a pass commits the row, so one behind this look fails the write that the count is for.
fn counted_fault(
    store: &MemoryStore,
    session_id: &str,
    durable: &HistorySummarizerDurableState,
    fault: ChunkFault,
) -> Option<HistorySummarizerChunkRetry> {
    let range = durable.chunk_range.as_ref()?;
    let key = durable.retry_key.as_ref()?;
    if durable.withdrawn_selected_mid.is_some() {
        return None;
    }
    let selected = &durable.selected_range_identities;
    let mids: Vec<&str> = selected.iter().map(|message| &*message.mid).collect();
    let stored = store
        .load_block_identities(session_id, &mids)
        .inspect_err(|error| {
            reportln!(
                "daemon: history_summarizer chunk fault not counted for {session_id}: {error}"
            );
        })
        .ok()?;
    selected
        .iter()
        .all(|message| stored.get(&message.mid) == Some(&message.block_identities))
        .then(|| {
            let kept = durable.chunk_retry.as_ref();
            count_on_chunk(kept, range, mids.first().copied(), key, fault)
        })
}

#[cfg(test)]
thread_local! {
    /// Called between the read of the session's row and the write of a firing's state onto it.
    static BEFORE_STATE_COMMIT: std::cell::RefCell<Option<Box<dyn FnMut()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `write` at `row_version`, and again for as long as passes alone commit ahead of it: the firing still stands in Publishing. Each further try goes by the version of the row that showed that, since a second pass can have committed behind the one that the failed try met. What `write` needs of the row it checks in its own transaction.
fn write_behind_passes<T>(
    store: &MemoryStore,
    session_id: &str,
    firing_seq: u64,
    mut row_version: Option<u64>,
    mut write: impl FnMut(Option<u64>) -> Result<T, HistorySummarizerPublishError>,
) -> Result<T, HistorySummarizerPublishError> {
    let still_publishes_at = || {
        let loaded = store.load(session_id).ok()?;
        let stored = &loaded.meta.history_summarizer;
        let publishes =
            stored.state == HistorySummarizerPhase::Publishing && stored.firing_seq == firing_seq;
        loaded.row_version.filter(|_| publishes)
    };
    for _ in 0..MAX_CAS_RETRIES {
        match write(row_version) {
            Err(conflict @ HistorySummarizerPublishError::CasConflict { reason: None, .. }) => {
                let Some(found) = still_publishes_at() else {
                    return Err(conflict);
                };
                row_version = Some(found);
            }
            result => return result,
        }
    }
    write(row_version)
}

/// A firing advances from an in-memory state while other writers commit: a transform pass records eligibility, withdraws a selected message its window omits, stamps activations, and clears a chunk's retry count when it re-adopts one of its messages; publish and revert transactions count and settle earlier entries. Their fields are taken from the stored row: the eligibility and the withdrawal unless a fire, which advances the sequence, consumed them, the retry count, and every entry but the in-flight firing's own.
fn keep_fields_other_writers_own(
    durable: &HistorySummarizerDurableState,
    next: &mut HistorySummarizerDurableState,
) {
    if next.firing_seq == durable.firing_seq {
        next.pending_eligibility = durable.pending_eligibility.clone();
        next.withdrawn_selected_mid = durable.withdrawn_selected_mid.clone();
    }
    next.chunk_retry = durable.chunk_retry.clone();
    next.last_abandon = durable.last_abandon.clone();
    next.counters.published = durable.counters.published;
    next.counters.superseded_before_activation = durable.counters.superseded_before_activation;
    let in_flight = next.firing_seq;
    for entry in &mut next.recent_firings {
        if let Some(stored) = durable
            .recent_firings
            .iter()
            .find(|stored| stored.firing_seq == entry.firing_seq && stored.firing_seq != in_flight)
        {
            *entry = stored.clone();
        }
    }
}

/// Classifies the text the daemon records in `last_no_fire`.
pub(crate) fn classify_no_fire(text: &str) -> NoFire {
    let reason = match text {
        "busy" | "reattaching" | "recovering" | "recovered" => NoFireReason::Busy,
        "pending_rewrite" => NoFireReason::PendingRewrite,
        "no_models" => NoFireReason::NoModels,
        "missing_boundary" => NoFireReason::MissingBoundary,
        "backoff" => NoFireReason::Backoff,
        "continued_ordinal_offset_missing" => NoFireReason::ContinuedOrdinalOffsetMissing,
        text if text.starts_with("trigger_false") => NoFireReason::TriggerFalse,
        text if text.starts_with("assemble_failed:") => NoFireReason::AssembleFailed,
        text if text.starts_with("assemble:") => NoFireReason::AssembleNoFire,
        _ => NoFireReason::Other,
    };
    NoFire::new(reason, text)
}

/// Commits `next_state` only while the session row is still the one `loaded` observed. Its callers build `next_state` from `loaded` itself, so no other writer's field needs keeping. Another writer's commit in between wins: nothing is written over it and `None` is returned, so a check made against `loaded` cannot resurrect a state that writer already moved on from.
fn persist_history_summarizer_state_if_unmoved(
    store: &MemoryStore,
    session_id: &str,
    loaded: &LoadedState,
    next_state: HistorySummarizerDurableState,
) -> Result<Option<u64>, HistorySummarizerStateError> {
    let mut meta = loaded.meta.clone();
    meta.history_summarizer = next_state;
    match store.commit(session_id, loaded.row_version, &loaded.core, &meta) {
        Ok(row_version) => Ok(Some(row_version)),
        Err(MemoryStoreError::CasConflict { .. }) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Writes the first state of a firing onto the row that `fired` was made from. No model is asked yet, so it gives way to any writer that came in between. It never creates the row, as `persist_history_summarizer_state` does not.
fn persist_fired_state(
    store: &MemoryStore,
    session_id: &str,
    loaded: &LoadedState,
    fired: HistorySummarizerDurableState,
) -> Result<(), HistorySummarizerStateError> {
    if loaded.row_version.is_none() {
        return Err(HistorySummarizerStateError::SessionRowMissing);
    }
    #[cfg(test)]
    BEFORE_STATE_COMMIT.with_borrow_mut(|hook| hook.iter_mut().for_each(|hook| hook()));
    persist_history_summarizer_state_if_unmoved(store, session_id, loaded, fired)?
        .map(|_| ())
        .ok_or(HistorySummarizerStateError::GaveWay)
}

/// What the row of a running attempt says of the passes that came behind it, read ahead of the write that ends the attempt. A pass that finds a message of a running firing gone marks it on the row; behind that write the row is idle and no pass marks any.
struct PassesBehindAttempt {
    is_message_gone: bool,
    /// The clock of the last pass, by which one that comes later is known.
    last_pass_at_ms: i64,
}

impl PassesBehindAttempt {
    /// A row that cannot be read authorizes no further model.
    fn read(store: &MemoryStore, session_id: &str) -> Self {
        match store.load(session_id) {
            Ok(LoadedState { meta, .. }) => Self {
                is_message_gone: meta.history_summarizer.withdrawn_selected_mid.is_some(),
                last_pass_at_ms: meta.last_committed_pass_at_ms,
            },
            Err(_) => Self {
                is_message_gone: true,
                last_pass_at_ms: i64::MIN,
            },
        }
    }
}

pub trait HistorySummarizerPublicationFence: Send + Sync {
    fn publish(
        &self,
        store: &MemoryStore,
        request: HistorySummarizerPublishRequest<'_>,
    ) -> Result<HistorySummarizerPublishResult, HistorySummarizerPublishError>;
}

pub struct ValidatedPublishRequest<'a> {
    pub session_id: &'a str,
    pub project_path: &'a str,
    pub expected_row_version: Option<u64>,
    pub expected_revert_epoch: u64,
    pub predicate: &'a HistorySummarizerPublishPredicate,
    pub observed_chunk_fingerprint: &'a str,
    pub validated: &'a ValidatedChunk,
    /// User observations are stored only when the privacy collection gate is enabled.
    pub collect_user_memory_candidates: bool,
    pub publication_floor_ordinal: u64,
    /// When the publication was first attempted; every row it publishes is dated by it, and a republication keeps it.
    pub created_at_ms: i64,
    /// The present, for the reservation's deadline and the job's activation; a republication supplies its own.
    pub now_ms: i64,
    /// The daemon clock sampled just before this publication.
    pub published_at_ms: i64,
    /// `boundary_dates` maps native message IDs to YYYY-MM-DD dates; absent IDs have no date.
    pub boundary_dates: &'a BTreeMap<String, String>,
    /// A deadline set ahead of this publication: the firing's own, or that of a credential's source where it is later. A rest behind the publication ends no earlier.
    pub failure_backoff_at_ms: i64,
    pub publication_fence: Option<&'a dyn HistorySummarizerPublicationFence>,
    /// Q31: why this firing's fact candidates were not admitted to MemoryReviewer review, committed with the history. The caller decides it because the answer depends on what happened before publication (validation verdict, reservation refusal), not on the validated chunk alone.
    pub memory_reviewer_nonadmission: Option<MemoryReviewerNonadmissionCode>,
    /// KTD3: the reserved and staged job this publication activates with its history.
    pub memory_reviewer_activation: Option<&'a PreparedActivation>,
}

/// The commit re-checks the chunk fingerprint and abandons the matching firing before returning `HistorySummarizerStateError::FingerprintMismatch`.
/// Abandoning the matching firing prevents a stale producer from blocking a future fire.
///
/// Facts promote through additive inserts rather than updates.
/// A publish surfaces only on the next materializing pass.
/// HistorySegment and memory watermarks surface published facts without mutating cached render state.
pub fn publish_validated_chunk(
    store: &MemoryStore,
    request: ValidatedPublishRequest<'_>,
) -> Result<HistorySummarizerPublishResult, HistorySummarizerStateError> {
    if request.predicate.chunk_fingerprint != request.observed_chunk_fingerprint {
        // The chunk itself changed: a reservation for it can never publish.
        settle_unpublishable_reservation(store, &request)?;
        abandon_matching_run_with_detail(
            store,
            request.session_id,
            request.predicate,
            rest_behind_publication(&request, HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS),
            None,
            AbandonClass::FingerprintMismatch,
        )?;
        return Err(HistorySummarizerStateError::FingerprintMismatch {
            expected: request.predicate.chunk_fingerprint.clone(),
            found: request.observed_chunk_fingerprint.to_string(),
        });
    }

    let history_segments: Vec<StoredHistorySegment> = request
        .validated
        .history_segments
        .iter()
        .map(|c| to_stored_history_segment(c, request.created_at_ms, request.boundary_dates))
        .collect();
    let events: Vec<HistorySummarizerEventCandidate> = request
        .validated
        .events
        .iter()
        .map(|event| {
            to_store_event(
                event,
                &request.validated.history_segments,
                request.created_at_ms,
            )
        })
        .collect();
    let primer_candidates: Vec<HistorySummarizerPrimerCandidate> = request
        .validated
        .primer_candidates
        .iter()
        .map(|candidate| {
            to_store_primer(
                candidate,
                request.session_id,
                request.project_path,
                &request.validated.history_segments,
                request.created_at_ms,
            )
        })
        .collect();
    let user_memory_candidates: Vec<HistorySummarizerUserMemoryCandidate> =
        if request.collect_user_memory_candidates {
            request
                .validated
                .user_observations
                .iter()
                .map(|observation| {
                    to_store_user_observation(
                        observation,
                        request.session_id,
                        &request.validated.history_segments,
                        request.created_at_ms,
                    )
                })
                .collect()
        } else {
            Vec::new()
        };

    let publish_request = |expected_row_version| HistorySummarizerPublishRequest {
        session_id: request.session_id,
        expected_row_version,
        expected_revert_epoch: request.expected_revert_epoch,
        predicate: request.predicate,
        project_path: request.project_path,
        history_segments: &history_segments,
        events: &events,
        primer_candidates: &primer_candidates,
        user_memory_candidates: &user_memory_candidates,
        publication_floor_ordinal: request.publication_floor_ordinal,
        memory_reviewer_nonadmission: request.memory_reviewer_nonadmission,
        memory_reviewer_activation: request.memory_reviewer_activation.map(|prepared| {
            MemoryReviewerActivation {
                causal_identity: &prepared.causal_identity,
                producer: &prepared.producer,
                input: &prepared.input,
                now_ms: request.now_ms,
            }
        }),
        published_at_ms: request.published_at_ms,
    };
    let publish = |row_version| match request.publication_fence {
        Some(fence) => fence.publish(store, publish_request(row_version)),
        None => store.publish_history_summarizer_chunk(publish_request(row_version)),
    };
    let publish_result = if request.memory_reviewer_activation.is_some() {
        // A reserved firing keeps its output, and the next pass publishes that.
        publish(request.expected_row_version)
    } else {
        write_behind_passes(
            store,
            request.session_id,
            request.predicate.firing_seq,
            request.expected_row_version,
            publish,
        )
    };
    match publish_result {
        Ok(result) => Ok(result),
        Err(HistorySummarizerPublishError::FenceRejected { reason }) => {
            // The store's fence refused the firing's snapshot: the selected input or the segment set changed under it. A reservation it carried can never publish, and the run returns to `Idle`, without a failure cooldown behind a first refusal.
            settle_unpublishable_reservation(store, &request)?;
            abandon_refused_run(store, &request, &format!("publish rejected: {reason}"))?;
            Err(HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::FenceRejected { reason },
            ))
        }
        Err(HistorySummarizerPublishError::CallerFenceRejected { reason }) => {
            // The caller's own fence (a retired transform snapshot) refused before any write. Without a reservation the run returns to `Idle` for an immediate retry with a fresh snapshot; with one it stays in `Publishing` so recovery republishes the retained output.
            if request.memory_reviewer_activation.is_some() {
                let _ = store.record_history_summarizer_publish_failure_if_matching(
                    request.session_id,
                    request.predicate,
                );
            } else {
                store.abandon_history_summarizer_run_if_matching_with_publish_failure(
                    request.session_id,
                    request.predicate,
                    None,
                    Some(&format!("publish rejected: {reason}")),
                    PublishEnd::Failed,
                    AbandonClass::CallerFenceRejected,
                )?;
            }
            Err(HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::CallerFenceRejected { reason },
            ))
        }
        Err(error @ HistorySummarizerPublishError::HistorySegmentOverlap { .. }) => {
            // Storage-overlap handling treats a storage-detected overlap as a stale local race.
            // A storage-detected overlap makes the matching firing immediately idle.
            // Making the matching firing idle prevents a durable `Publishing` wedge.
            settle_unpublishable_reservation(store, &request)?;
            abandon_refused_run(store, &request, &format!("publish rejected: {error}"))?;
            Err(HistorySummarizerStateError::Publish(error))
        }
        Err(HistorySummarizerPublishError::CasConflict {
            expected,
            found,
            reason,
        }) => {
            // A reasoned conflict is a re-cut session, which no retry can publish into; a bare row-version conflict is another writer's ordinary commit, which a reserved firing retries.
            if request.memory_reviewer_activation.is_some() && reason.is_none() {
                let _ = store.record_history_summarizer_publish_failure_if_matching(
                    request.session_id,
                    request.predicate,
                );
            } else {
                let detail = reason
                    .clone()
                    .map(|reason| format!("publish rejected: {reason}"))
                    .or_else(|| Some("publish rejected: row-version CAS conflict".to_string()));
                settle_unpublishable_reservation(store, &request)?;
                abandon_matching_run_with_detail(
                    store,
                    request.session_id,
                    request.predicate,
                    rest_behind_publication(&request, HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS),
                    detail,
                    AbandonClass::Invalidated,
                )?;
            }
            Err(HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::CasConflict {
                    expected,
                    found,
                    reason,
                },
            ))
        }
        Err(err) => {
            // A publish error occurs after the producer completes its work.
            // The publish-error handler leaves the producer run available for normal recovery instead of abandoning it.
            // The publisher records publish failures so repeated publication errors remain visible.
            let _ = store.record_history_summarizer_publish_failure_if_matching(
                request.session_id,
                request.predicate,
            );
            Err(err.into())
        }
    }
}

/// A fence refused the history this reservation's candidate was extracted from (the selected input changed, or a competing publication moved the session on), so the job can never activate: the reservation and its retained publication are dropped and the job is closed, as expired when its deadline has passed and as not admitted otherwise, in one store write. Nothing advances, and nothing is rerun. The write is fenced on the attempted reservation, the request's firing holding the activation's job, so a late duplicate attempt or a later firing that adopted the same job finds nothing of its own to settle. It runs before the firing is abandoned: a firing that is idle never holds a reservation.
fn settle_unpublishable_reservation(
    store: &MemoryStore,
    request: &ValidatedPublishRequest<'_>,
) -> Result<(), HistorySummarizerStateError> {
    let Some(activation) = request.memory_reviewer_activation else {
        return Ok(());
    };
    let loaded = store.load(request.session_id)?;
    let Some(held) = loaded
        .meta
        .history_summarizer
        .memory_reviewer_reservation
        .as_ref()
    else {
        return Ok(());
    };
    if held.firing_seq != request.predicate.firing_seq
        || held.causal_identity != activation.causal_identity
    {
        return Ok(());
    }
    settle_reservation(
        store,
        request.session_id,
        request.project_path,
        held,
        request.now_ms,
    )?;
    Ok(())
}

/// Settles `held` in one store write; `Ok(false)` means the state no longer records it and nothing was touched. A refusal the store reports is a job this pass cannot close; the reservation is dropped either way.
pub(crate) fn settle_reservation(
    store: &MemoryStore,
    session_id: &str,
    project_path: &str,
    held: &memory_store::MemoryReviewerReservation,
    now_ms: i64,
) -> Result<bool, HistorySummarizerStateError> {
    match store.settle_memory_reviewer_reservation(session_id, held, project_path, now_ms) {
        Ok(settled) => Ok(settled),
        Err(MemoryReviewerJobError::Refused(refusal)) => Err(HistorySummarizerStateError::Publish(
            HistorySummarizerPublishError::MemoryReviewerActivation(refusal),
        )),
        Err(MemoryReviewerJobError::Store(error)) => Err(error.into()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestartAction {
    Done,
    ReattachProducer {
        producer_session_id: String,
        producer_run_id: String,
        /// The durable state records the harness under which the run started.
        /// Reattach uses the durable state's harness binding, not the resuming route's binding.
        producer_harness: Option<String>,
        firing_seq: u64,
        chunk_fingerprint: String,
    },
    AbandonedAndRefireEligible {
        firing_seq: u64,
    },
    /// The firing reserved a MemoryReviewer job and retained its publication; recovery republishes it locally under the same fences instead of refiring.
    RepublishReserved {
        firing_seq: u64,
    },
}

/// After restart, a committed publish loads as idle and returns `Done`.
/// A remaining `Publishing` row means the publish transaction did not commit.
/// Restart recovery abandons an uncommitted stale single-flight so a future eligible trigger can refire.
pub fn handle_restart_load(
    store: &MemoryStore,
    session_id: &str,
    failure_backoff_at_ms: i64,
) -> Result<RestartAction, HistorySummarizerStateError> {
    let loaded = store.load(session_id)?;
    let state = loaded.meta.history_summarizer.clone();
    match state.state {
        HistorySummarizerPhase::Idle => Ok(RestartAction::Done),
        HistorySummarizerPhase::AwaitingProducer => {
            // No harness holds a placeholder run, so there is nothing to reattach; the refire is another placeholder firing and needs no model.
            let run = match (
                state.producer_session_id.clone(),
                state.producer_run_id.clone(),
            ) {
                (Some(session), Some(run))
                    if !crate::history_summarizer_chunk::is_placeholder_run_id(&run) =>
                {
                    Some((session, run))
                }
                _ => None,
            };
            let Some((producer_session_id, producer_run_id)) = run else {
                let next = abandon(&state, failure_backoff_at_ms, AbandonClass::Restarted);
                persist_history_summarizer_state(store, session_id, next)?;
                return Ok(RestartAction::AbandonedAndRefireEligible {
                    firing_seq: state.firing_seq,
                });
            };
            Ok(RestartAction::ReattachProducer {
                producer_session_id,
                producer_run_id,
                producer_harness: state.producer_harness.clone(),
                firing_seq: state.firing_seq,
                chunk_fingerprint: state.chunk_fingerprint,
            })
        }
        HistorySummarizerPhase::Publishing if state.holds_reservation() => {
            Ok(RestartAction::RepublishReserved {
                firing_seq: state.firing_seq,
            })
        }
        HistorySummarizerPhase::Firing
        | HistorySummarizerPhase::Validating
        | HistorySummarizerPhase::Publishing => {
            let firing_seq = state.firing_seq;
            let next = abandon(&state, failure_backoff_at_ms, AbandonClass::Restarted);
            persist_history_summarizer_state(store, session_id, next)?;
            Ok(RestartAction::AbandonedAndRefireEligible { firing_seq })
        }
    }
}

pub struct RepublishRequest<'a> {
    pub store: &'a MemoryStore,
    pub session_id: &'a str,
    pub project_path: &'a str,
    pub memory_reviewer_handoff: Option<&'a HandoffTarget>,
    pub now_ms: i64,
    pub failure_backoff_at_ms: i64,
    pub publication_fence: Option<&'a dyn HistorySummarizerPublicationFence>,
    /// The privacy gate as configured now; user observations the firing retained are written only if it was open then and is open still.
    pub collect_user_memory_candidates: bool,
    /// The memory gate as configured now, off where the recovering pass carries `memory_enabled` as `false`. Facts accepted under a configuration that has since disabled memory are not handed to the MemoryReviewer: the reservation settles and the run goes idle under a backoff, and a later eligible trigger fires by its own gate. The producer reattach drops such facts through its validation options.
    pub memory_enabled: bool,
    /// Told of a model's summary once it is published.
    pub(crate) summarizer_run: Option<&'a AdmittedRun>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepublishOutcome {
    /// The retained publication committed, activating the job or recording its expiry.
    Published,
    /// The retained publication can never commit; the job is finished with a terminal outcome and the run is idle with nothing advanced.
    Settled,
    /// Nothing could be decided this pass (the Kernel is unavailable, the session row moved, the snapshot retired, or another pass settled or moved the session on first); the reservation, if it is still this firing's, waits for the next pass or its deadline.
    Retained,
}

/// Republishes a reserved firing's retained output without a model run. The reservation is reused as recorded, the subject is restaged or read back (or, past the deadline, nothing is staged and the publication records the expiry), and the publication runs under the fences the firing snapshot fixed. Every refusal is classified: a store fence, an unreadable or diverged retained output, or a proof the job cannot activate settles the reservation with a terminal outcome; a transient condition retains it with the backoff armed, so the next reattach waits instead of repeating the pass.
pub fn republish_reserved(
    request: RepublishRequest<'_>,
) -> Result<RepublishOutcome, HistorySummarizerDriveError> {
    let RepublishRequest {
        store,
        session_id,
        project_path,
        memory_reviewer_handoff,
        now_ms,
        failure_backoff_at_ms,
        publication_fence,
        collect_user_memory_candidates,
        memory_enabled,
        summarizer_run,
    } = request;
    let loaded = store.load(session_id)?;
    let publishing = loaded.meta.history_summarizer.clone();
    require_phase(&publishing, HistorySummarizerPhase::Publishing, "republish")?;
    let invalid = || HistorySummarizerStateError::InvalidTransition {
        from: publishing.state.clone(),
        event: "republish",
    };
    let (Some(reservation), Some(row_version)) = (
        publishing
            .memory_reviewer_reservation
            .clone()
            .filter(|_| publishing.holds_reservation()),
        loaded.row_version,
    ) else {
        return Err(invalid().into());
    };
    let settle = |detail: &str| {
        settle_republish(
            store,
            session_id,
            project_path,
            &publishing,
            now_ms,
            failure_backoff_at_ms,
            detail,
        )
    };
    if !memory_enabled {
        return settle("memory is disabled");
    }
    // A job the sweep already closed as expired proves the deadline passed, whatever clock this pass was given before it was spawned.
    let job = store
        .lookup_memory_reviewer_job(project_path, &reservation.causal_identity)
        .map_err(HistorySummarizerStateError::Store)?;
    let swept_expired = job.as_ref().is_some_and(|job| {
        job.state == MemoryReviewerJobState::Terminal(MemoryReviewerJobOutcome::Expired)
    });
    let expired = swept_expired || reservation.queue_deadline_ms <= now_ms;
    // Before the deadline the subject must be verified through the Kernel, so without a target nothing can be decided and the payload is not worth reading.
    let target = match (expired, memory_reviewer_handoff) {
        (true, _) => None,
        (false, Some(target)) => Some(target),
        (false, None) => {
            return retain_republish(store, session_id, publishing.firing_seq, |current| {
                retain_with_detail(
                    current,
                    failure_backoff_at_ms,
                    Some("memory_reviewer republish: no MemoryReviewer handoff target".to_string()),
                )
            });
        }
    };
    // Recovery publishes only against the job the reservation names, as this firing reserved it. A job that is gone under the current authority, reserved for another firing (which adopted it), or already past reservation is not replaced, rebound, or waited for: the reservation settles and the run goes idle under a backoff. Past the deadline a job the sweep already closed still publishes, recording the expiry.
    let names_reserved_job = swept_expired
        || job.as_ref().is_some_and(|job| {
            job.state == MemoryReviewerJobState::Reserved
                && handoff::firing_id_names(&job.producer, reservation.firing_seq)
        });
    if !names_reserved_job {
        return settle("the reservation no longer names a job this firing can publish");
    }
    // The retained output must be this firing's and must still read as the types this daemon publishes; anything else can never publish.
    let pending = match store.load_pending_publication(session_id) {
        Ok(Some((firing_seq, pending))) if firing_seq == reservation.firing_seq => pending,
        Ok(_) => return settle("no retained publication for the reservation"),
        Err(MemoryStoreError::Serde(_)) => {
            return settle("the retained publication is unreadable");
        }
        Err(error) => return Err(HistorySummarizerStateError::Store(error).into()),
    };
    let (Ok(validated), Ok(aliases)) = (
        serde_json::from_str::<ValidatedChunk>(&pending.validated_json),
        serde_json::from_str::<FrozenAliasTable>(&pending.aliases_json),
    ) else {
        return settle("the retained publication is unreadable");
    };
    let plan = match target {
        None => handoff::expired_activation(store, project_path, &reservation, row_version)
            .map(Box::new),
        Some(target) => {
            // The reservation names its job by the subject digest, the Kernel incarnation, and the review policies of the daemon that made it. A retained output that no longer reproduces that identity (a reincarnated Kernel, or an upgrade that changed the policies) would reserve a second job under a name the publication refuses, so it is settled before anything is reserved or staged.
            if !handoff::reservation_is_current(
                target,
                session_id,
                &validated.facts,
                &aliases,
                &reservation,
            ) {
                return settle("the retained output no longer names the reserved job");
            }
            match handoff::reserve_and_stage(
                target,
                &HandoffRequest {
                    store,
                    project: project_path,
                    session_id,
                    firing: &publishing,
                    facts: &validated.facts,
                    aliases: &aliases,
                    now_ms,
                },
                |_| Ok(row_version),
            ) {
                Ok(Handoff::Activate(prepared)) => Ok(prepared),
                // A matching reservation is reused, never reserved again, so a decision without an activation proves nothing about the job and is retried.
                Ok(Handoff::Settled | Handoff::Nonadmission(_)) => {
                    return retain_republish(store, session_id, publishing.firing_seq, |current| {
                        retain_with_detail(
                            current,
                            failure_backoff_at_ms,
                            Some(
                                "memory_reviewer republish: the handoff did not reuse the reservation"
                                    .to_string(),
                            ),
                        )
                    });
                }
                Err(error) => Err(error),
            }
        }
    };
    let prepared = match plan {
        Ok(prepared) => prepared,
        // The reservation's own job is gone: nothing to publish against.
        Err(HandoffError::Reserve(MemoryReviewerJobError::Refused(
            MemoryReviewerJobRefusal::Missing,
        ))) => {
            return settle("the reservation no longer names a publishable job");
        }
        // Staging or reading back failed for a reason a later pass may not see again.
        Err(error) => {
            return retain_republish(store, session_id, publishing.firing_seq, |current| {
                retain_with_detail(
                    current,
                    failure_backoff_at_ms,
                    Some(format!("memory_reviewer republish: {error}")),
                )
            });
        }
    };
    let predicate = publish_predicate(&publishing)?;
    match publish_validated_chunk(
        store,
        ValidatedPublishRequest {
            session_id,
            project_path,
            expected_row_version: Some(row_version),
            expected_revert_epoch: publishing.expected_revert_epoch,
            predicate: &predicate,
            observed_chunk_fingerprint: &publishing.chunk_fingerprint,
            validated: &validated,
            collect_user_memory_candidates: pending.collect_user_memory_candidates
                && collect_user_memory_candidates,
            publication_floor_ordinal: pending.publication_floor_ordinal,
            boundary_dates: &pending.boundary_dates,
            created_at_ms: pending.created_at_ms,
            now_ms,
            published_at_ms: crate::now_ms(),
            failure_backoff_at_ms: failure_backoff_at_ms.max(
                publishing
                    .source_retry_at_ms
                    .unwrap_or(failure_backoff_at_ms),
            ),
            publication_fence,
            memory_reviewer_nonadmission: None,
            memory_reviewer_activation: Some(&prepared),
        },
    ) {
        Ok(_) => {
            if let Some(run) = summarizer_run
                && answered_by_a_model(&publishing)
            {
                run.answered();
            }
            Ok(RepublishOutcome::Published)
        }
        // The publication settled the reservation itself: the input changed, the segment set moved on, or the session was re-cut.
        Err(HistorySummarizerStateError::Publish(
            HistorySummarizerPublishError::FenceRejected { .. }
            | HistorySummarizerPublishError::HistorySegmentOverlap { .. }
            | HistorySummarizerPublishError::CasConflict {
                reason: Some(_), ..
            },
        )) => Ok(RepublishOutcome::Settled),
        // The row moved or the snapshot retired under this pass; the store counted the refusal, and the next pass tries again after the backoff.
        Err(HistorySummarizerStateError::Publish(
            error @ (HistorySummarizerPublishError::CallerFenceRejected { .. }
            | HistorySummarizerPublishError::CasConflict { reason: None, .. }),
        )) => retain_republish(store, session_id, publishing.firing_seq, |current| {
            retain_backoff(
                current,
                failure_backoff_at_ms,
                Some(format!("memory_reviewer republish: {error}")),
            )
        }),
        // The job itself refuses to activate: the reservation is settled with a terminal outcome.
        Err(HistorySummarizerStateError::Publish(
            HistorySummarizerPublishError::MemoryReviewerActivation(
                MemoryReviewerJobRefusal::Terminal
                | MemoryReviewerJobRefusal::NotReserved
                | MemoryReviewerJobRefusal::ProducerMismatch
                | MemoryReviewerJobRefusal::InvalidRequest
                | MemoryReviewerJobRefusal::Missing,
            ),
        )) => settle("the job refused activation"),
        Err(error) => Err(error.into()),
    }
}

/// Leaves the firing `firing_seq`, while it still holds its reservation in Publishing, as `next` describes it, so the next reattach finds the backoff it armed; a later firing the session moved on to is not this pass's to mark.
fn retain_republish(
    store: &MemoryStore,
    session_id: &str,
    firing_seq: u64,
    next: impl FnOnce(&HistorySummarizerDurableState) -> HistorySummarizerDurableState,
) -> Result<RepublishOutcome, HistorySummarizerDriveError> {
    let loaded = store.load(session_id)?;
    let current = &loaded.meta.history_summarizer;
    if current.state == HistorySummarizerPhase::Publishing
        && current.firing_seq == firing_seq
        && current.holds_reservation()
    {
        persist_history_summarizer_state_if_unmoved(store, session_id, &loaded, next(current))?;
    }
    Ok(RepublishOutcome::Retained)
}

/// Finishes a reservation whose retained publication can never commit: the reservation and its retained publication are dropped and the job records a terminal outcome (expired past its deadline, not admitted otherwise) in one store write, and the firing is abandoned with nothing advanced. The write is fenced on the reservation `publishing` snapshotted; a state that no longer records it was moved on by another pass, whose firing, retained publication, and job are left alone.
fn settle_republish(
    store: &MemoryStore,
    session_id: &str,
    project_path: &str,
    publishing: &HistorySummarizerDurableState,
    now_ms: i64,
    failure_backoff_at_ms: i64,
    detail: &str,
) -> Result<RepublishOutcome, HistorySummarizerDriveError> {
    if let Some(held) = publishing.memory_reviewer_reservation.as_ref()
        && !settle_reservation(store, session_id, project_path, held, now_ms)?
    {
        return Ok(RepublishOutcome::Retained);
    }
    let loaded = store.load(session_id)?;
    let current = &loaded.meta.history_summarizer;
    if current.state == HistorySummarizerPhase::Publishing
        && current.firing_seq == publishing.firing_seq
    {
        persist_history_summarizer_state_if_unmoved(
            store,
            session_id,
            &loaded,
            abandon_with_detail(
                current,
                failure_backoff_at_ms,
                Some(format!("memory_reviewer reservation settled: {detail}")),
                AbandonClass::ReservationSettled,
            ),
        )?;
    }
    Ok(RepublishOutcome::Settled)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistorySummarizerRunSuccess {
    pub row_version: u64,
    pub producer_session_id: String,
    pub producer_run_id: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistorySummarizerDriveOutcome {
    Completed(HistorySummarizerRunSuccess),
    Busy(Box<HistorySummarizerDurableState>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistorySummarizerReattachOutcome {
    Done,
    Published(HistorySummarizerRunSuccess),
    RefireEligible {
        firing_seq: u64,
    },
    /// A reserved firing's retained publication was reconciled without a model run.
    Republished(RepublishOutcome),
}

#[derive(Debug)]
pub enum HistorySummarizerDriveError {
    NoModels,
    State(HistorySummarizerStateError),
    Producer(HistorySummarizerProducerError),
    ProducerConnect {
        source: Box<HistorySummarizerProducerError>,
        backoff_error: Option<Box<HistorySummarizerStateError>>,
    },
    Validation(HistorySummarizerValidationError),
    /// The MemoryReviewer reservation exists but staging or sealing failed; nothing was published and the reservation is retained.
    MemoryReviewerHandoff(HandoffError),
    /// The session was deleted, or its window archived, while its firing or the reattach of its run was at work. A run
    /// that had a name by then was sent one cancel within `CANCELLED_RUN_BOUND`, which can fail or go unanswered; a run
    /// without one was not. Nothing is written from then on. A summary that was stored just ahead of it is not taken back
    /// by this end: behind an archive it stays stored, and a delete has removed it with the session's rows.
    Cancelled,
}

impl fmt::Display for HistorySummarizerDriveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HistorySummarizerDriveError::NoModels => {
                write!(f, "history_summarizer model chain is empty")
            }
            HistorySummarizerDriveError::State(e) => write!(f, "state: {e}"),
            HistorySummarizerDriveError::MemoryReviewerHandoff(e) => {
                write!(f, "memory_reviewer handoff: {e}")
            }
            HistorySummarizerDriveError::Producer(e) => write!(f, "producer: {e}"),
            HistorySummarizerDriveError::ProducerConnect {
                source,
                backoff_error: Some(error),
            } => write!(
                f,
                "producer connect: {source}; durable backoff could not be recorded: {error}"
            ),
            HistorySummarizerDriveError::ProducerConnect {
                source,
                backoff_error: None,
            } => write!(f, "producer connect: {source}"),
            HistorySummarizerDriveError::Validation(e) => write!(f, "validation: {e}"),
            HistorySummarizerDriveError::Cancelled => write!(f, "cancelled: session deleted"),
        }
    }
}

impl std::error::Error for HistorySummarizerDriveError {}

impl From<HistorySummarizerStateError> for HistorySummarizerDriveError {
    fn from(e: HistorySummarizerStateError) -> Self {
        HistorySummarizerDriveError::State(e)
    }
}

impl From<HistorySummarizerProducerError> for HistorySummarizerDriveError {
    fn from(e: HistorySummarizerProducerError) -> Self {
        HistorySummarizerDriveError::Producer(e)
    }
}

impl From<HistorySummarizerValidationError> for HistorySummarizerDriveError {
    fn from(e: HistorySummarizerValidationError) -> Self {
        HistorySummarizerDriveError::Validation(e)
    }
}

impl From<MemoryStoreError> for HistorySummarizerDriveError {
    fn from(e: MemoryStoreError) -> Self {
        HistorySummarizerDriveError::State(HistorySummarizerStateError::Store(e))
    }
}

#[async_trait::async_trait]
pub trait HistorySummarizerProducerDriver: Send {
    /// One local accounting receipt for an acknowledged run. No transport read is needed.
    fn claim_usage_receipt(
        &self,
        _run_id: &str,
    ) -> Option<host_runtime::model_execution::usage::UsageReceipt> {
        None
    }

    async fn bind_session(
        &mut self,
        session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError>;
    async fn start(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
    ) -> Result<RunHandle, HistorySummarizerProducerError>;
    async fn start_with_generation(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        _max_output_tokens: u32,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        self.start(session_id, system, prompt, model).await
    }
    /// [`Self::start_with_generation`] under a send gate: `gate` is asked just before each send of the request's bytes, a replay included, and a send it refuses queues nothing. A driver that sends once asks it once, here.
    async fn start_with_generation_gated(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        max_output_tokens: u32,
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        if !gate() {
            return Err(crate::history_summarizer_producer::send_refused());
        }
        self.start_with_generation(session_id, system, prompt, model, max_output_tokens)
            .await
    }
    async fn await_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError>;
    async fn await_output_with_timeout(
        &mut self,
        run_id: &str,
        _timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.await_output(run_id).await
    }
    async fn redrain_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.await_output(run_id).await
    }
    async fn redrain_output_with_timeout(
        &mut self,
        run_id: &str,
        _timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.redrain_output(run_id).await
    }
    async fn status(&mut self, run_id: &str) -> Result<RunState, HistorySummarizerProducerError>;
    async fn cancel(&mut self, run_id: &str) -> Result<(), HistorySummarizerProducerError>;
    async fn close_attempt(&mut self) -> Result<(), HistorySummarizerProducerError> {
        self.close().await
    }
    async fn close(&mut self) -> Result<(), HistorySummarizerProducerError>;
    /// Terminal-path cleanup deletes the provider session; the default calls `close()`.
    /// Implementations that retain provider session data must delete it before closing.
    async fn purge_session(
        &mut self,
        _session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError> {
        self.close().await
    }
}

#[async_trait::async_trait]
impl HistorySummarizerProducerDriver for HistorySummarizerProducer {
    fn claim_usage_receipt(
        &self,
        run_id: &str,
    ) -> Option<host_runtime::model_execution::usage::UsageReceipt> {
        HistorySummarizerProducer::claim_usage_receipt(self, run_id)
    }

    async fn bind_session(
        &mut self,
        session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError> {
        HistorySummarizerProducer::bind_session(self, session_id.to_string());
        Ok(())
    }

    async fn start(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        HistorySummarizerProducer::start(self, session_id, system, prompt, model).await
    }

    async fn start_with_generation(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        max_output_tokens: u32,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        HistorySummarizerProducer::start_with_generation(
            self,
            session_id,
            system,
            prompt,
            model,
            max_output_tokens,
        )
        .await
    }

    async fn start_with_generation_gated(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        max_output_tokens: u32,
        gate: &(dyn Fn() -> bool + Sync),
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        HistorySummarizerProducer::start_with_generation_gated(
            self,
            session_id,
            system,
            prompt,
            model,
            max_output_tokens,
            gate,
        )
        .await
    }

    async fn await_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        HistorySummarizerProducer::await_output(self, run_id).await
    }

    async fn redrain_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        HistorySummarizerProducer::redrain_output(self, run_id).await
    }

    async fn await_output_with_timeout(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        HistorySummarizerProducer::await_output_with_timeout(self, run_id, timeout).await
    }

    async fn redrain_output_with_timeout(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        HistorySummarizerProducer::redrain_output_with_timeout(self, run_id, timeout).await
    }

    async fn status(&mut self, run_id: &str) -> Result<RunState, HistorySummarizerProducerError> {
        HistorySummarizerProducer::status(self, run_id).await
    }

    async fn cancel(&mut self, run_id: &str) -> Result<(), HistorySummarizerProducerError> {
        HistorySummarizerProducer::cancel(self, run_id).await
    }

    async fn close_attempt(&mut self) -> Result<(), HistorySummarizerProducerError> {
        HistorySummarizerProducer::close_attempt(self).await
    }

    async fn close(&mut self) -> Result<(), HistorySummarizerProducerError> {
        HistorySummarizerProducer::close(self).await
    }

    async fn purge_session(
        &mut self,
        session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError> {
        HistorySummarizerProducer::purge_session(self, session_id).await
    }
}

pub struct HistorySummarizerFireRequest<'a> {
    pub store: &'a MemoryStore,
    pub session_id: &'a str,
    pub project_path: &'a str,
    pub project_slug: &'a str,
    /// The awaiting state records `harness` so recovery reattaches to the run's ModelExecution identity.
    pub harness: &'a str,
    /// Told how the firing ended as soon as the session's row holds it, ahead of any cleanup that a cancellation can cut off. It is told nothing of the daemon's own placeholder, which is no run of a model.
    pub(crate) summarizer_run: Option<&'a AdmittedRun>,
    /// Reservation from the live session scope. Each actual attempt borrows a separate slot.
    pub(crate) usage_scope: Option<&'a crate::model_usage::PendingCall>,
    /// The producer sends `HISTORY_SUMMARIZER_SYSTEM_PROMPT` through `system`, never concatenates it into `prompt`, and omits `system` when the value is empty.
    pub system: &'a str,
    pub prompt: &'a str,
    pub model_chain: &'a [String],
    pub from_ordinal: u64,
    pub to_ordinal: u64,
    pub chunk_fingerprint: &'a str,
    pub selected_range_identities: Vec<HistorySummarizerSelectedMessageIdentity>,
    pub expected_revert_epoch: u64,
    pub history_segment_set_generation: HistorySegmentSetGeneration,
    pub observed_chunk_fingerprint: &'a str,
    pub validation_chunk: &'a HistorySummarizerChunk,
    pub boundary_dates: &'a BTreeMap<String, String>,
    pub prior_history_segments: &'a [StoredHistorySegmentRange],
    pub validate_options: ValidateOptions,
    pub now_ms: i64,
    pub failure_backoff_at_ms: i64,
    pub completion_now_ms: fn() -> i64,
    pub publication_fence: Option<&'a dyn HistorySummarizerPublicationFence>,
    /// Cancelled once `publication_fence` refuses for good, or once no route of the session has stood for the two minutes of `ROUTELESS_RUN_BOUND`, so that the run ends there and not with its model call.
    pub retired: Option<&'a CancellationToken>,
    /// Cancelled once the session is deleted or its window archived, so that the run ends there and nothing more is written.
    pub cancelled: Option<&'a CancellationToken>,
    /// The MemoryReviewer handoff an accepted fact set is reserved and staged through; `None` records the candidates as not admitted for an unavailable MemoryReviewer.
    pub memory_reviewer_handoff: Option<&'a HandoffTarget>,
    /// Set to true once a producer run starts.
    pub producer_started: Option<&'a AtomicBool>,
    /// The budget the prompt was presented under; the firing records it so a reattachment presents the same bytes.
    pub presented_token_budget: usize,
    /// The configured budget, ahead of any retry shrink, that a fault of the chunk is counted under.
    pub configured_token_budget: usize,
    /// What the entry path saw; each model attempt's timeline entry records it.
    pub trigger: FiringTrigger,
    /// What the session's harness gives a whole request to each provider. The wait for a model's answer ends at it where that is ahead of the daemon's own bound.
    pub provider_timeouts: crate::transform::ProviderTimeouts,
    /// The runs of this process at its host. `None` for the daemon's own placeholder, which asks no model and is stored beside a run that can still be at work.
    pub(crate) host_runs: Option<&'a HostRuns>,
}

/// A run that this process has at its host, with its first send and the `limit` that the session's harness sets on a whole request to the provider of `model`, by which it ends.
#[derive(Debug, Clone)]
pub(crate) struct HostRun {
    producer_session_id: String,
    pub(crate) run_id: String,
    model: String,
    limit: Option<Duration>,
    sent: tokio::time::Instant,
}

impl HostRun {
    fn ends_at(&self) -> tokio::time::Instant {
        self.sent + self.limit.unwrap_or_else(completion_wait_budget)
    }

    pub(crate) fn has_time(&self) -> bool {
        tokio::time::Instant::now() < self.ends_at()
    }
}

/// The run that each session has at the host, from the host's taking of it until its answer is read or its end is confirmed. One whose cancel the host did not confirm stays, whatever becomes of the session's row, and no model is asked beside it. The host and its runs end with this process, so a later one has none of them to know.
#[derive(Debug, Default)]
pub(crate) struct HostRuns(std::sync::Mutex<HashMap<String, HostRun>>);

impl HostRuns {
    fn held(&self) -> std::sync::MutexGuard<'_, HashMap<String, HostRun>> {
        self.0.lock().expect("host runs mutex")
    }

    pub(crate) fn of(&self, session_id: &str) -> Option<HostRun> {
        self.held().get(session_id).cloned()
    }

    /// Forgets `run_id`, and no later run of the session.
    pub(crate) fn over(&self, session_id: &str, run_id: &str) {
        (self.held()).retain(|id, run| id != session_id || run.run_id != run_id);
    }
}

pub struct HistorySummarizerReattachRequest<'a> {
    pub store: &'a MemoryStore,
    pub session_id: &'a str,
    pub project_path: &'a str,
    pub observed_chunk_fingerprint: &'a str,
    pub validation_chunk: &'a HistorySummarizerChunk,
    pub boundary_dates: &'a BTreeMap<String, String>,
    pub prior_history_segments: &'a [StoredHistorySegmentRange],
    pub validate_options: ValidateOptions,
    pub publication_floor_ordinal: u64,
    pub now_ms: i64,
    pub failure_backoff_at_ms: i64,
    pub completion_now_ms: fn() -> i64,
    pub publication_fence: Option<&'a dyn HistorySummarizerPublicationFence>,
    pub memory_reviewer_handoff: Option<&'a HandoffTarget>,
    /// As [`HistorySummarizerFireRequest::cancelled`].
    pub cancelled: Option<&'a CancellationToken>,
    /// Told of a model's summary once it is published.
    pub(crate) summarizer_run: Option<&'a AdmittedRun>,
    /// As [`HistorySummarizerFireRequest::host_runs`].
    pub(crate) host_runs: Option<&'a HostRuns>,
}

/// `HISTORY_SUMMARIZER_CHILD_SESSION_PREFIX` marks producer sessions as self-owned.
/// Re-transforming a producer request prepends m0/m1 framing and violates the expected `[system, user]` shape.
pub const HISTORY_SUMMARIZER_CHILD_SESSION_PREFIX: &str = "eidnara-history_summarizer:";

/// `completion_wait_budget` covers one history_summarizer run and one timeout recovery re-drain.
pub fn completion_wait_budget() -> Duration {
    Duration::from_secs(660)
}

/// An Emergency95 pass shares one wait budget across history_summarizer runs.
///
/// The live-run wait and an inline firing the rerun prepares share one deadline. A run that
/// outlasts the deadline keeps running; a later pass receives its publication.
pub const EMERGENCY_WAIT_BUDGET: Duration = Duration::from_secs(3);

#[cfg(test)]
pub(crate) const EMERGENCY_REPLY_MARGIN: Duration = Duration::from_millis(1_500);

/// Consumers must pass `MAX_WRAPUP_REQUEST_BUDGET` unchanged because it includes the margin.
/// Consumers must not add margin to `MAX_WRAPUP_REQUEST_BUDGET` because it includes the margin.
/// The producer has no round-count cap.
/// The producer drains chunks until the keep watermark or the configured drain budget expires.
/// The configured drain budget, not a chunk count, limits the drain.
pub const MAX_WRAPUP_REQUEST_BUDGET: Duration = Duration::from_secs(3_800);

/// A timed-out producer continues under the history_summarizer guard, so durable recovery matches an incremental firing.
pub fn wrapup_round_wait_budget() -> Duration {
    Duration::from_secs(600)
}

/// Consumers must pass the transform-call deadline unchanged because the transform module includes the margin.
/// Consumers must not add local margin because that would double-count the module's margin.
///
/// The timeout path forwards the raw request array and discards the transform result.
pub const MAX_EMERGENCY_REQUEST_BUDGET: Duration = Duration::from_secs(1500);

/// Build the llm-runner session id owned by Eidnara for one history_summarizer firing.
/// The firing sequence is part of the id so a fallback model attempt never resumes a
/// failed run under a different model.
///
/// Producer session IDs must be unique per `(lineage, firing)`.
/// Lineages under composite keys fold concurrently, and their firing sequences advance independently.
/// A project-scoped ID can assign one producer session to two lineages at the same sequence.
/// Sharing a producer session crosses lineage terminal-run tracking.
/// Terminal-run tracking would compare one lineage's expected run ID with another's found run ID.
/// Hashing prevents non-slug-safe composite-key delimiters from appearing in the ID.
/// The `eidnara-history_summarizer:` prefix lets self-exemption identify producer sessions.
pub fn history_summarizer_producer_session_id(
    project_slug: &str,
    session_id: &str,
    firing_seq: u64,
) -> String {
    let slug: String = project_slug
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "project" } else { slug };
    // Two long project names that share a prefix still name distinct producer sessions.
    let slug = if slug.len() > MAX_PRODUCER_SESSION_SLUG_BYTES {
        let digest = fnv1a_hex16(slug);
        format!(
            "{}-{digest}",
            &slug[..MAX_PRODUCER_SESSION_SLUG_BYTES - digest.len() - 1]
        )
    } else {
        slug.to_string()
    };
    let lineage = fnv1a_hex16(session_id);
    format!("eidnara-history_summarizer:{slug}:{lineage}:{firing_seq}")
}

const MAX_PRODUCER_SESSION_SLUG_BYTES: usize = 48;

pub const MAX_PRODUCER_IDENTITY_BYTES: usize =
    host_runtime::model_execution::protocol::MAX_RUN_ID_BYTES;

/// Zero-padding preserves the full 64-bit FNV-1a output.
fn fnv1a_hex16(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in input.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProducerFailureDecision {
    try_next_model: bool,
    failure_backoff_at_ms: i64,
    detail_prefix: Option<&'static str>,
}

fn decide_producer_failure<'m>(
    err: &HistorySummarizerProducerError,
    model: &'m str,
    remaining_models: &[String],
    blocked_providers: &mut Vec<&'m str>,
    all_failures_permanent: &mut bool,
    now_ms: i64,
    default_failure_backoff_at_ms: i64,
) -> ProducerFailureDecision {
    // Nor is another model asked with a text that one provider can have refused for its content.
    if err.is_cross_incarnation_unknown() || ended_in_content_doubt(err) {
        *all_failures_permanent = false;
        return ProducerFailureDecision {
            try_next_model: false,
            failure_backoff_at_ms: default_failure_backoff_at_ms,
            detail_prefix: None,
        };
    }
    if let Some(classification) = err.classification() {
        if classification.scope == ErrorScope::CredentialSource {
            return source_failure_decision(
                classification,
                model,
                remaining_models,
                blocked_providers,
                all_failures_permanent,
                now_ms,
                default_failure_backoff_at_ms,
            );
        }
        // The producer owns classification.
        // The consumer branches only on the producer's class tag and structured retry-after value.
        // Provider codes and messages are diagnostic only; they do not override the producer's class tag.
        return match classification.class {
            ErrorClass::Permanent => {
                let try_next = has_eligible_model(remaining_models, blocked_providers);
                ProducerFailureDecision {
                    try_next_model: try_next,
                    failure_backoff_at_ms: default_failure_backoff_at_ms,
                    detail_prefix: (!try_next && *all_failures_permanent)
                        .then_some(CHAIN_EXHAUSTED_PERMANENT_PREFIX),
                }
            }
            ErrorClass::Transient => {
                *all_failures_permanent = false;
                let try_next = has_eligible_model(remaining_models, blocked_providers);
                ProducerFailureDecision {
                    try_next_model: try_next,
                    failure_backoff_at_ms: if try_next {
                        default_failure_backoff_at_ms
                    } else {
                        classified_backoff_at_ms(
                            now_ms,
                            default_failure_backoff_at_ms,
                            classification,
                        )
                    },
                    detail_prefix: None,
                }
            }
            ErrorClass::AuthRequired => {
                *all_failures_permanent = false;
                block_provider(blocked_providers, provider_prefix(model));
                let try_next = has_eligible_model(remaining_models, blocked_providers);
                ProducerFailureDecision {
                    try_next_model: try_next,
                    failure_backoff_at_ms: default_failure_backoff_at_ms,
                    detail_prefix: (!try_next).then_some(AUTH_REQUIRED_PREFIX),
                }
            }
            ErrorClass::ContextOverflow => {
                *all_failures_permanent = false;
                // HistorySummarizer chunks are sized below every configured model window.
                // A source-classified overflow indicates an estimator error; a larger fallback would mask the bad budget and hide the health signal.
                ProducerFailureDecision {
                    try_next_model: false,
                    failure_backoff_at_ms: default_failure_backoff_at_ms,
                    detail_prefix: None,
                }
            }
        };
    }

    if err.has_class_field() {
        *all_failures_permanent = false;
        return ProducerFailureDecision {
            try_next_model: false,
            failure_backoff_at_ms: default_failure_backoff_at_ms,
            detail_prefix: Some(UNKNOWN_ERROR_CLASS_PREFIX),
        };
    }

    *all_failures_permanent = false;
    let heuristic = err.deprecated_heuristic_decision();
    let try_next = heuristic.retryable_model_failure
        && !heuristic.abort_or_overflow
        && has_eligible_model(remaining_models, blocked_providers);
    ProducerFailureDecision {
        try_next_model: try_next,
        failure_backoff_at_ms: default_failure_backoff_at_ms,
        detail_prefix: None,
    }
}

/// What can be said of a send of `model` that the host refused for its credential, or for where the session's harness calls the provider. The host's client drops the reason, so this tells what is known beside it: a provider that no run can call. For every other one the daemon has no credential, or another than the session, or makes no call by the address that the session's route stated.
fn refused_send_cause(harness: &str, model: &str) -> ModelFailureCause {
    match canonical_provider(harness, provider_prefix(model)) {
        Ok(_) => ModelFailureCause::CredentialMissing,
        Err(_) => ModelFailureCause::ProviderUnsupported,
    }
}

/// The cause that `reason` names, the subreason with which a run ended as `harness_unavailable`.
fn unavailable_run_cause(reason: &str) -> ModelFailureCause {
    // A failed cleanup is told behind the reason.
    match reason.split(';').next().unwrap_or_default() {
        "credential_missing" | "credential_value_too_large" => ModelFailureCause::CredentialMissing,
        "provider_unsupported" => ModelFailureCause::ProviderUnsupported,
        _ => ModelFailureCause::HarnessUnavailable,
    }
}

/// Why the run of `model` that ended with `err` gave no summary.
fn model_failure_cause(
    err: &HistorySummarizerProducerError,
    harness: &str,
    model: &str,
) -> ModelFailureCause {
    let mut run = err;
    while let HistorySummarizerProducerError::CleanupFailed {
        primary: Some(primary),
        ..
    } = run
    {
        run = primary.as_ref();
    }
    match run {
        HistorySummarizerProducerError::TimedOut => return ModelFailureCause::Unavailable,
        HistorySummarizerProducerError::Call(failure)
            if failure.code == HistorySummarizerProducerError::CREDENTIAL_UNAVAILABLE_CODE =>
        {
            return refused_send_cause(harness, model);
        }
        HistorySummarizerProducerError::Call(failure)
            if failure.code == HARNESS_UNAVAILABLE_CODE =>
        {
            return ModelFailureCause::HarnessUnavailable;
        }
        HistorySummarizerProducerError::Call(failure) if failure.code == INVALID_MODEL_CODE => {
            return ModelFailureCause::Refused;
        }
        HistorySummarizerProducerError::RunFailed { detail, .. } => {
            if let Some((_, reason)) = detail.split_once(HARNESS_UNAVAILABLE_DETAIL) {
                return unavailable_run_cause(reason);
            }
            // Whatever class the harness's words have: the next try can pass, and this one cost nothing.
            if is_provider_unreached(detail) {
                return ModelFailureCause::Unavailable;
            }
        }
        _ => {}
    }
    match run.classification() {
        Some(classification) if classification.scope == ErrorScope::CredentialSource => {
            match classification.class {
                ErrorClass::AuthRequired => ModelFailureCause::AwsLogin,
                _ => ModelFailureCause::AwsCredentials,
            }
        }
        Some(classification) => match classification.class {
            ErrorClass::AuthRequired => ModelFailureCause::CredentialRefused,
            // The next two classes also cover a run that the host, the harness or the network lost, which says nothing of the model.
            ErrorClass::Transient => match run {
                HistorySummarizerProducerError::RunFailed { detail, .. }
                    if !is_provider_unavailable(detail) =>
                {
                    ModelFailureCause::Unknown
                }
                _ => ModelFailureCause::Unavailable,
            },
            ErrorClass::Permanent => match run {
                // The model took the call, and another piece of the session can pass.
                HistorySummarizerProducerError::RunFailed { detail, .. }
                    if is_provider_stop(detail) =>
                {
                    ModelFailureCause::UnusableAnswer
                }
                HistorySummarizerProducerError::RunFailed { detail, .. }
                    if is_provider_answer(detail) && !is_stream_error(detail) =>
                {
                    ModelFailureCause::Refused
                }
                _ => ModelFailureCause::Unknown,
            },
            ErrorClass::ContextOverflow => ModelFailureCause::TooLong,
        },
        None => ModelFailureCause::Unknown,
    }
}

/// Whether `err`, which a second look at a run gave, tells how the run ended: with its own failure, or lost, since the host holds no such run.
fn tells_the_runs_end(err: &HistorySummarizerProducerError) -> bool {
    match err {
        HistorySummarizerProducerError::CleanupFailed {
            primary: Some(primary),
            ..
        } => tells_the_runs_end(primary),
        HistorySummarizerProducerError::RunFailed { .. } => true,
        HistorySummarizerProducerError::Call(failure) => failure.code == RUN_MISSING_CODE,
        _ => false,
    }
}

/// What a run says of its chunk whose first wait met its limit, where `err` is what the second look gave. One that does not tell the run's end leaves what the first wait has shown. A pause does tell why there is no answer, and it is no matter of the length.
fn fault_behind_a_limit(err: &HistorySummarizerProducerError) -> Option<ChunkFault> {
    let is_paused = matches!(
        without_cleanup(err),
        HistorySummarizerProducerError::RunPaused { .. }
    );
    let is_told = is_paused || tells_the_runs_end(err);
    chunk_fault(err).or_else(|| (!is_told).then_some(ChunkFault::Overran))
}

/// The models of a firing that gave no summary, up to [`MODEL_FAILURES_CAPACITY`]. Each keeps its place in the chain from the attempt on, since the name in the record can be redacted or cut and finds no model again.
struct FailedAttempts {
    model_chain_digest: String,
    /// The place, from 1, and what the session's row keeps.
    models: Vec<(u64, ModelFailure)>,
    unexplained: bool,
}

impl FailedAttempts {
    fn of(model_chain: &[String]) -> Self {
        FailedAttempts {
            model_chain_digest: model_chain_digest(model_chain),
            models: Vec::new(),
            unexplained: false,
        }
    }

    /// `index` is that of `model` in the chain, and `err` the end of its run where it gave no answer.
    fn note(
        &mut self,
        index: usize,
        model: &str,
        cause: ModelFailureCause,
        err: Option<&HistorySummarizerProducerError>,
    ) {
        let content_filter = err.is_some_and(ended_by_content_filter);
        let is_unnamed_stop =
            cause == ModelFailureCause::UnusableAnswer && err.is_some() && !content_filter;
        self.unexplained |= cause.is_unexplained() || is_unnamed_stop;
        if self.models.len() < MODEL_FAILURES_CAPACITY {
            let failure = ModelFailure {
                content_filter,
                over_host_bound: err.is_some_and(is_over_host_bound),
                harness_limit_ms: err.and_then(HistorySummarizerProducerError::harness_limit_ms),
                ..ModelFailure::new(model, cause)
            };
            self.models.push((index as u64 + 1, failure));
        }
    }

    /// What the end of this firing leaves in the row that held `before`.
    fn record(&self, before: Option<&ModelFailures>) -> ModelFailures {
        let runs = before
            .filter(|before| before.model_chain_digest == self.model_chain_digest)
            .map_or(0, |before| before.runs);
        ModelFailures {
            model_chain_digest: self.model_chain_digest.clone(),
            models: self.models.iter().map(|(_, model)| model.clone()).collect(),
            runs: runs.saturating_add(1),
            unexplained: self.unexplained,
        }
    }

    /// Tells `run` that it ended with these failures.
    fn report(&self, run: Option<&AdmittedRun>) {
        if let Some(run) = run {
            let places = self
                .models
                .iter()
                .map(|(place, model)| (*place, model.cause));
            run.failed(&self.model_chain_digest, places);
        }
    }
}

/// Whether the output that `state` holds is a model's and not the daemon's own placeholder, which stands in for one and says nothing of it.
fn answered_by_a_model(state: &HistorySummarizerDurableState) -> bool {
    !state
        .producer_run_id
        .as_deref()
        .is_some_and(is_placeholder_run_id)
}

/// `state` as the end of its firing leaves it when each of `failures` gave no summary. While a fallback follows (`ends` is false) the failures of the last firing stand.
fn with_model_failures(
    state: &HistorySummarizerDurableState,
    failures: &FailedAttempts,
    ends: bool,
) -> HistorySummarizerDurableState {
    let mut next = state.clone();
    if ends {
        next.model_failures = Some(failures.record(state.model_failures.as_ref()));
    }
    next
}

/// A credential-source failure reached no model, so it is not a model verdict: it never
/// marks the chain permanently exhausted. Every later model on the same provider would read
/// the same source, so those models are skipped, and only a model on another provider may
/// run. The firing's backoff honors the source's typed retry-after.
fn source_failure_decision<'m>(
    classification: ErrorClassification,
    model: &'m str,
    remaining_models: &[String],
    blocked_providers: &mut Vec<&'m str>,
    all_failures_permanent: &mut bool,
    now_ms: i64,
    default_failure_backoff_at_ms: i64,
) -> ProducerFailureDecision {
    *all_failures_permanent = false;
    block_provider(blocked_providers, provider_prefix(model));
    let try_next = has_eligible_model(remaining_models, blocked_providers);
    ProducerFailureDecision {
        try_next_model: try_next,
        // The source's retry holds even when a fallback is planned, because a fallback the
        // firing cannot confirm safe ends the firing on this backoff.
        failure_backoff_at_ms: classified_backoff_at_ms(
            now_ms,
            default_failure_backoff_at_ms,
            classification,
        ),
        detail_prefix: (!try_next && classification.class == ErrorClass::AuthRequired)
            .then_some(AUTH_REQUIRED_PREFIX),
    }
}

/// `hold_source_retry` stores a credential-source failure's retry deadline in `source_retry_at_ms`
/// and returns the maximum of `backoff_at_ms` and every source deadline the firing has seen.
/// A failed fallback preserves the credential-source retry deadline for the next firing.
fn hold_source_retry(
    source_retry_at_ms: &mut Option<i64>,
    err: &HistorySummarizerProducerError,
    backoff_at_ms: i64,
) -> i64 {
    if err
        .classification()
        .is_some_and(|classification| classification.scope == ErrorScope::CredentialSource)
    {
        *source_retry_at_ms = (*source_retry_at_ms).max(Some(backoff_at_ms));
    }
    backoff_at_ms.max(source_retry_at_ms.unwrap_or(backoff_at_ms))
}

pub(crate) fn completion_failure_backoff_at_ms(
    started_at_ms: i64,
    configured_backoff_at_ms: i64,
    completed_at_ms: i64,
) -> i64 {
    // A source deadline carried in the configured end counts from the source's failure, not from the start.
    let cooldown_ms = configured_backoff_at_ms
        .saturating_sub(started_at_ms)
        .clamp(0, MAX_BACKOFF_MS);
    completed_at_ms.saturating_add(cooldown_ms)
}

fn classified_backoff_at_ms(
    now_ms: i64,
    default_failure_backoff_at_ms: i64,
    classification: ErrorClassification,
) -> i64 {
    let Some(retry_after_secs) = classification.retry_after_secs else {
        return default_failure_backoff_at_ms;
    };
    let retry_after_ms = retry_after_secs
        .saturating_mul(1000)
        .min(MAX_BACKOFF_MS as u64) as i64;
    now_ms.saturating_add(HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS.max(retry_after_ms))
}

/// Failures that end a firing persist the returned backoff.
fn terminal_failure_backoff_at_ms(
    err: &HistorySummarizerProducerError,
    completed_at_ms: i64,
    failure_backoff_at_ms: i64,
) -> i64 {
    err.classification()
        .map_or(failure_backoff_at_ms, |classification| {
            if classification.class == ErrorClass::Transient
                || classification.scope == ErrorScope::CredentialSource
            {
                classified_backoff_at_ms(completed_at_ms, failure_backoff_at_ms, classification)
            } else {
                failure_backoff_at_ms
            }
        })
}

fn has_eligible_model(models: &[String], blocked_providers: &[&str]) -> bool {
    models
        .iter()
        .any(|model| !provider_is_blocked(blocked_providers, model))
}

fn provider_is_blocked(blocked_providers: &[&str], model: &str) -> bool {
    blocked_providers.contains(&provider_prefix(model))
}

/// `blocked_providers` borrows provider prefixes from the firing's model chain.
fn block_provider<'m>(blocked_providers: &mut Vec<&'m str>, provider: &'m str) {
    if !blocked_providers.contains(&provider) {
        blocked_providers.push(provider);
    }
}

fn provider_prefix(model: &str) -> &str {
    model
        .split_once('/')
        .map_or(model, |(provider, _)| provider)
}

fn prefixed_detail(prefix: Option<&str>, detail: String) -> String {
    match prefix {
        Some(prefix) => format!("{prefix}{detail}"),
        None => detail,
    }
}

/// The caller persists the durable transition before invoking `log_cleanup_failure`.
fn log_cleanup_failure(
    session_id: &str,
    operation: &str,
    result: &Result<(), HistorySummarizerProducerError>,
) {
    if let Err(err) = result {
        reportln!("daemon: history_summarizer {operation} cleanup failed for {session_id}: {err}");
    }
}

async fn close_and_log<P>(producer: &mut P, session_id: &str)
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    log_cleanup_failure(session_id, "close", &producer.close().await);
}

/// Leaves a started run behind a state write that failed, and gives that write's error back. The run is to be cancelled ahead of this. A run whose cancel failed can still be at work with nothing else that names it, so the log does. The row is left as it is, since it can be another firing's by now.
async fn leave_unwritten_run<P>(
    producer: &mut P,
    session_id: &str,
    run_id: &str,
    cancelled: Result<(), HistorySummarizerProducerError>,
    error: HistorySummarizerStateError,
) -> HistorySummarizerDriveError
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    log_cleanup_failure(session_id, &format!("cancel of run {run_id}"), &cancelled);
    close_and_log(producer, session_id).await;
    error.into()
}

/// What the fence of a wrapup's run answers once a later pass has begun.
pub(crate) fn retired_snapshot() -> HistorySummarizerPublishError {
    HistorySummarizerPublishError::CallerFenceRejected {
        reason: "transform snapshot generation changed before publication".to_string(),
    }
}

/// How long a run goes on behind the close of its session's last route. A route of the session that is bound at the end of it keeps the run. The bound lies above the 90 seconds that a request of a harness waits for the daemon at most, and below the run's own limit.
pub(crate) const ROUTELESS_RUN_BOUND: Duration = Duration::from_secs(120);

/// Why a retired run ends: by its caller's fence where it has one, and else by the bound of its session's routes alone.
fn retirement_refusal(request: &HistorySummarizerFireRequest<'_>) -> HistorySummarizerStateError {
    let fenced = request.publication_fence.map(|_| retired_snapshot());
    fenced.unwrap_or_else(routeless_refusal).into()
}

fn routeless_refusal() -> HistorySummarizerPublishError {
    let reason = format!("the session has had no route for {ROUTELESS_RUN_BOUND:?}");
    HistorySummarizerPublishError::CallerFenceRejected { reason }
}

/// `current` as the end of a firing under `refusal` leaves it: idle with no rest, so the next pass can begin a run.
fn refused_without_rest(
    current: &HistorySummarizerDurableState,
    refusal: &HistorySummarizerStateError,
) -> HistorySummarizerDurableState {
    let (detail, class) = (refusal.to_string(), AbandonClass::CallerFenceRejected);
    HistorySummarizerDurableState {
        failure_backoff_at_ms: None,
        ..abandon_with_detail(current, 0, Some(detail), class)
    }
}

/// Frees the row of a session without a route from the run that it waits for, where no firing of this process does. The next pass can begin a run, which asks for the end of this one first ([`HostRuns`]). `is_routeless` is asked behind each read of the row, so a run that began behind a new route is either seen there or has moved the row.
pub(crate) fn free_routeless_row(
    store: &MemoryStore,
    session_id: &str,
    is_routeless: impl Fn() -> bool,
) -> Result<(), HistorySummarizerStateError> {
    for _ in 0..=MAX_CAS_RETRIES {
        let loaded = store.load(session_id)?;
        let current = &loaded.meta.history_summarizer;
        if current.state != HistorySummarizerPhase::AwaitingProducer || !is_routeless() {
            return Ok(());
        }
        let freed = refused_without_rest(current, &routeless_refusal().into());
        #[cfg(test)]
        BEFORE_STATE_COMMIT.with_borrow_mut(|hook| hook.iter_mut().for_each(|hook| hook()));
        if persist_history_summarizer_state_if_unmoved(store, session_id, &loaded, freed)?.is_some()
        {
            return Ok(());
        }
    }
    Err(HistorySummarizerStateError::GaveWay)
}

/// Asks once more for the end of the run that the session still has at the host. While the host has not said that it is over its model can be at work, so the firing ends here with a rest and asks no model: a second run beside the first would be paid twice.
async fn confirm_end_of_earlier_run<P>(
    producer: &mut P,
    request: &HistorySummarizerFireRequest<'_>,
    host_runs: &HostRuns,
) -> Result<(), HistorySummarizerDriveError>
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    let (store, session_id) = (request.store, request.session_id);
    let Some(run) = host_runs.of(session_id) else {
        return Ok(());
    };
    let cancelled = match producer.bind_session(&run.producer_session_id).await {
        Ok(()) => producer.cancel(&run.run_id).await,
        Err(error) => Err(error),
    };
    let Err(error) = cancelled else {
        host_runs.over(session_id, &run.run_id);
        return Ok(());
    };
    let loaded = store.load(session_id)?;
    let rest_until_ms = completion_failure_backoff_at_ms(
        request.now_ms,
        request.failure_backoff_at_ms,
        (request.completion_now_ms)(),
    );
    let run_id = run.run_id;
    let detail = format!("the host has not confirmed the end of run {run_id}: {error}");
    let rested = retain_backoff(&loaded.meta.history_summarizer, rest_until_ms, Some(detail));
    // The session can have been deleted while the host was asked, and its row stays gone.
    if loaded.row_version.is_some() {
        persist_history_summarizer_state_if_unmoved(store, session_id, &loaded, rested)?;
    }
    close_and_log(producer, session_id).await;
    Err(error.into())
}

/// Resolves once `retired`, or another token of the request, is cancelled, and never without one.
async fn retirement(retired: Option<&CancellationToken>) {
    match retired {
        Some(retired) => retired.cancelled().await,
        None => std::future::pending().await,
    }
}

/// Ends the run that `awaiting` waits for, since its summary can be stored nowhere. The row goes to idle without a
/// cooldown, so the next pass can begin a run, and only while it holds this run. A cancel that failed can leave the
/// model at work with nothing else that names the run, so the log does.
/// Where the runner has not confirmed the cancel of a run with no fence of its caller, the row keeps naming the run: the model can still be at work, so the next pass follows that run again and begins no second one.
async fn end_retired_run<P>(
    producer: &mut P,
    request: &HistorySummarizerFireRequest<'_>,
    run_id: &str,
    awaiting: &HistorySummarizerDurableState,
    live_run: &Mutex<Option<String>>,
) -> HistorySummarizerDriveError
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    let (store, session_id) = (request.store, request.session_id);
    let cancelled = producer.cancel(run_id).await;
    log_cleanup_failure(session_id, &format!("cancel of run {run_id}"), &cancelled);
    live_run.lock().await.take_if(|_| cancelled.is_ok());
    let refusal = retirement_refusal(request);
    if request.publication_fence.is_none() && !cancellation_confirmed_stopped(&cancelled) {
        close_and_log(producer, session_id).await;
        return refusal.into();
    }
    let written = publish_predicate(awaiting).and_then(|predicate| {
        Ok(store.abandon_history_summarizer_run_if_matching(
            session_id,
            &predicate,
            None,
            Some(&refusal.to_string()),
            AbandonClass::CallerFenceRejected,
        )?)
    });
    close_and_log(producer, session_id).await;
    written.err().unwrap_or(refusal).into()
}

/// How long the end of a cancelled run is waited for: by its firing for the producer, whose own limit for a request is
/// thirty seconds, and by `session.delete` for the firing. The runner answers a cancel once the run's child is gone, and
/// gives one that does not leave at once five seconds, so a run can be ending there when this runs out.
pub(crate) const CANCELLED_RUN_BOUND: Duration = Duration::from_secs(2);

/// Ends `live_run` at the producer, where there is one, for a firing whose session is deleted or archived. It writes no
/// row. The log names a run whose cancel failed, or was not answered in time.
async fn end_cancelled_run<P: HistorySummarizerProducerDriver + ?Sized>(
    producer: &mut P,
    session_id: &str,
    live_run: &mut Option<String>,
) -> HistorySummarizerDriveError {
    if let Some(run_id) = live_run.clone() {
        let operation = format!("cancel of run {run_id}");
        match tokio::time::timeout(CANCELLED_RUN_BOUND, producer.cancel(&run_id)).await {
            Ok(cancelled) => {
                live_run.take_if(|_| cancelled.is_ok());
                log_cleanup_failure(session_id, &operation, &cancelled);
            }
            Err(_) => {
                reportln!("daemon: history_summarizer {operation} unanswered for {session_id}")
            }
        }
        close_and_log(producer, session_id).await;
    }
    HistorySummarizerDriveError::Cancelled
}

/// Returns true only when cancellation proves the provider run stopped.
///
/// Fallback requires proof that cancellation stopped the provider run because a second run may be billable.
/// The supervisor acquires its command permit before calling `run.cancel.cancel()`.
/// A saturated command semaphore returns terminal `queue_full` while the provider run continues.
/// Treating terminal errors other than `teardown_unconfirmed` as proof would authorize fallback after `queue_full`.
///
/// Only `Ok(())` proves that cancellation stopped the run or that the run is absent from the index.
/// Terminal errors leave the provider run state unproven and do not authorize a second run.
fn cancellation_confirmed_stopped(result: &Result<(), HistorySummarizerProducerError>) -> bool {
    result.is_ok()
}

/// A start failure proves its model did not run when the request never left the client
/// (`NotSent`) or `err.is_host_terminal()` identifies a host rejection. A `Terminal` carrying
/// a client-local code leaves the model's execution and billing status uncertain. The firing
/// ends model selection when a start failure leaves execution or billing uncertain.
pub(crate) fn start_effect_proven(err: &HistorySummarizerProducerError) -> bool {
    use crate::history_summarizer_producer::HistorySummarizerSendOutcome::{NotSent, Terminal};
    match err.send_outcome() {
        Some(NotSent) => true,
        Some(Terminal) => err.is_host_terminal(),
        _ => false,
    }
}

/// How long a run that is at work still has where its name came behind the end of its time.
const LATE_LOOK: Duration = Duration::from_secs(1);

/// `awaited` to its end, or to `ends_at`, whatever bound the driver has of its own. Only that end is told as [`HistorySummarizerProducerError::harness_limit`], where `limit` is one that the harness sets.
async fn within_bound<T>(
    limit: Option<Duration>,
    ends_at: tokio::time::Instant,
    awaited: impl Future<Output = Result<T, HistorySummarizerProducerError>>,
) -> Result<T, HistorySummarizerProducerError> {
    (tokio::time::timeout_at(ends_at, awaited).await).unwrap_or_else(|_| Err(at_its_bound(limit)))
}

fn is_a_bounds_end(err: &HistorySummarizerProducerError) -> bool {
    matches!(err, HistorySummarizerProducerError::TimedOut) || err.harness_limit_ms().is_some()
}

fn at_its_bound(limit: Option<Duration>) -> HistorySummarizerProducerError {
    let timed_out = HistorySummarizerProducerError::TimedOut;
    limit.map_or(timed_out, HistorySummarizerProducerError::harness_limit)
}

/// Drives one firing to its end, or to the cancellation of `request.cancelled`: the firing is then dropped where it
/// waits, and a run that it has at the producer is cancelled there. A start under way is waited for first, for at most
/// `CANCELLED_RUN_BOUND`, since its answer names the run. No firing begins beside an earlier run of the session whose end
/// the host has not confirmed, and a run that this one leaves so stays among the request's `host_runs`.
pub async fn run_history_summarizer_firing<P>(
    producer: &mut P,
    request: HistorySummarizerFireRequest<'_>,
) -> Result<HistorySummarizerDriveOutcome, HistorySummarizerDriveError>
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    let (cancelled, session_id) = (request.cancelled, request.session_id);
    let host_runs = request.host_runs;
    if let Some(host_runs) = host_runs {
        confirm_end_of_earlier_run(producer, &request, host_runs).await?;
    }
    let live_run = Mutex::default();
    let stop = async {
        retirement(cancelled).await;
        let answered = tokio::time::timeout(CANCELLED_RUN_BOUND, live_run.lock()).await;
        if answered.is_err() {
            reportln!("daemon: history_summarizer start left unanswered for {session_id}");
        }
    };
    let (outcome, left) = tokio::select! { biased;
        () = stop => {
            let mut left = live_run.into_inner();
            (Err(end_cancelled_run(producer, session_id, &mut left).await), left)
        }
        outcome = drive_firing(&mut *producer, request, &live_run) => (outcome, live_run.into_inner()),
    };
    if let Some(host_runs) = host_runs.filter(|_| left.is_none()) {
        host_runs.held().remove(session_id);
    }
    outcome
}

/// The firing of [`run_history_summarizer_firing`]. `live_run` names the run that is at the producer, and is held while a
/// start is under way: that run has no name yet. A run that is over, or whose cancel succeeded, loses its name. One whose
/// cancel failed keeps it, so a deletion that comes while the producer closes tries once more. That reaches the runner only
/// while the producer still has its connection, and the log names the run where it fails too.
async fn drive_firing<P>(
    producer: &mut P,
    request: HistorySummarizerFireRequest<'_>,
    live_run: &Mutex<Option<String>>,
) -> Result<HistorySummarizerDriveOutcome, HistorySummarizerDriveError>
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    if request.model_chain.is_empty() {
        return Err(HistorySummarizerDriveError::NoModels);
    }
    let harness_bytes = memory_store::serialized_str_len(request.harness);
    if harness_bytes > MAX_PRODUCER_IDENTITY_BYTES {
        return Err(HistorySummarizerDriveError::State(
            HistorySummarizerStateError::ProducerIdentityOverBound {
                field: "harness",
                bytes: harness_bytes,
                limit: MAX_PRODUCER_IDENTITY_BYTES,
            },
        ));
    }

    // Providers this firing skips after an `AuthRequired` verdict or a credential-source failure.
    let mut blocked_providers = Vec::new();
    let mut all_failures_permanent = true;
    let mut model_failures = FailedAttempts::of(request.model_chain);
    // The latest credential-source retry deadline this firing has seen. A failed fallback
    // preserves it for the next firing.
    let mut source_retry_at_ms: Option<i64> = None;
    // Whether a model ahead has added to the count of the chunk.
    let mut is_counted = false;
    // A wait of this firing that ended at the harness's limit.
    let mut ran_over = None;
    // Set by each attempt that a further model can follow.
    let mut passes_behind: Option<PassesBehindAttempt> = None;

    for (index, model) in request.model_chain.iter().enumerate() {
        if provider_is_blocked(&blocked_providers, model) {
            continue;
        }
        verify_chunk_fingerprint(
            request.chunk_fingerprint,
            request.observed_chunk_fingerprint,
        )?;
        let loaded = request.store.load(request.session_id)?;
        // A firing that is retired by now begins no call of a model: the first one behind a slow connect, or the next of its chain. The rest that a model ahead left in the row goes with it, so the next pass begins the run again.
        if request.retired.is_some_and(CancellationToken::is_cancelled) {
            let (store, id) = (request.store, request.session_id);
            let mut unrested = loaded.meta.history_summarizer.clone();
            close_and_log(producer, id).await;
            if unrested.failure_backoff_at_ms.take().is_some() {
                persist_history_summarizer_state_if_unmoved(store, id, &loaded, unrested)?;
            }
            return Err(retirement_refusal(&request).into());
        }
        // The messages were selected from the window of one pass, whose clock is `now_ms`. Behind a later one nobody has looked whether they are all there still. A write that is no pass's says nothing of the window.
        let last_pass_at_ms = loaded.meta.last_committed_pass_at_ms;
        let has_later_pass = match &passes_behind {
            None => last_pass_at_ms > request.now_ms,
            Some(seen) => last_pass_at_ms != seen.last_pass_at_ms,
        };
        let is_cut = loaded.meta.revert_epoch != request.expected_revert_epoch;
        // Of this run no model has been asked, so its session's count of runs that gave way decides. A message that is gone is refused at the end of a run that goes on.
        let unasked = request.summarizer_run.filter(|_| passes_behind.is_none());
        if is_cut || (has_later_pass && !unasked.is_some_and(AdmittedRun::goes_on)) {
            if let Some(run) = unasked {
                run.gave_way(is_cut);
            }
            close_and_log(producer, request.session_id).await;
            return Err(HistorySummarizerStateError::GaveWay.into());
        }
        let fired = match fire(
            &loaded.meta.history_summarizer,
            request.from_ordinal,
            request.to_ordinal,
            request.chunk_fingerprint.to_string(),
            request.selected_range_identities.clone(),
            request.expected_revert_epoch,
            request.history_segment_set_generation,
            request.now_ms,
        )? {
            FireOutcome::Busy(state) => {
                return Ok(HistorySummarizerDriveOutcome::Busy(Box::new(state)));
            }
            FireOutcome::Fired(mut state) => {
                state.record_fire(
                    request.trigger,
                    (request.completion_now_ms)(),
                    loaded
                        .meta
                        .history_summarizer
                        .last_no_fire
                        .as_deref()
                        .map(classify_no_fire),
                );
                state.presented_token_budget = Some(request.presented_token_budget);
                state.retry_key = (!is_counted)
                    .then(|| retry_key(request.model_chain, request.configured_token_budget));
                state.source_retry_at_ms = source_retry_at_ms;
                state
            }
        };
        if let Err(error) =
            persist_fired_state(request.store, request.session_id, &loaded, fired.clone())
        {
            if let (Some(run), HistorySummarizerStateError::GaveWay) = (unasked, &error) {
                run.gave_way(false);
            }
            close_and_log(producer, request.session_id).await;
            return Err(error.into());
        }
        if let Some(run) = unasked {
            run.began();
        }

        let producer_session_id = history_summarizer_producer_session_id(
            request.project_slug,
            request.session_id,
            fired.firing_seq,
        );
        let pending_usage = request
            .usage_scope
            .and_then(|scope| crate::model_usage::PendingCall::fork(scope, model));
        let mut starting = live_run.lock().await;
        let is_ended = || {
            let cancelled = request.cancelled;
            cancelled.is_some_and(CancellationToken::is_cancelled)
        };
        // No first send is handed to the connection where this gate, asked just ahead of it, finds the session deleted or
        // cannot tell: by the cancel, or by the row, which goes a moment ahead of the cancel, and a read of the row that
        // fails shows none. A delete that commits behind this look is left to the cancel. A start whose first send is out
        // can have begun a run, and its second send is what names that run for the cancel.
        let is_out = AtomicBool::new(false);
        let has_row = |id| request.store.has_cache_state(id).unwrap_or(false);
        let is_gone = || is_ended() || !has_row(request.session_id);
        // The harness's limit counts from the first send of this attempt, taken where the gate lets it go, behind its own read of the row: the host can have the run from then on, whenever its answer comes. A replay of the send begins no new count. It goes also behind the end of that time: its answer names the run that the first send can have begun, and only a run with a name is cancelled.
        let sent_at = std::sync::OnceLock::new();
        // Nor is one that finds the firing retired: nobody is there for the call.
        let is_retired = || request.retired.is_some_and(CancellationToken::is_cancelled);
        let gate = || {
            let goes = is_out.swap(true, Ordering::Relaxed) || !(is_retired() || is_gone());
            if goes {
                sent_at.get_or_init(tokio::time::Instant::now);
            }
            goes
        };
        let (session, system, prompt) = (&producer_session_id, request.system, request.prompt);
        let max_tokens = crate::history_summarizer_producer::HISTORY_SUMMARIZER_MAX_OUTPUT_TOKENS;
        let started = match producer
            .start_with_generation_gated(session, system, prompt, model, max_tokens, &gate)
            .await
        {
            Ok(handle)
                if memory_store::serialized_str_len(&handle.run_id)
                    > MAX_PRODUCER_IDENTITY_BYTES =>
            {
                let purge_result = producer.purge_session(&producer_session_id).await;
                Err(attach_cleanup(
                    HistorySummarizerProducerError::MissingRunId,
                    purge_result,
                    "purge",
                ))
            }
            started => started,
        };
        *starting = started.as_ref().ok().map(|run| run.run_id.clone());
        drop(starting);
        let named_at = tokio::time::Instant::now();
        let sent = *sent_at.get_or_init(|| named_at);
        // The harness's limit on a whole request to the model's provider, where it ends the wait ahead of the daemon's own.
        let own = crate::history_summarizer_producer::DEFAULT_AWAIT_TIMEOUT;
        let limit = (request.provider_timeouts.of(model)).filter(|limit| *limit < own);
        if let (Some(host_runs), Ok(run)) = (request.host_runs, &started) {
            let run = HostRun {
                producer_session_id: producer_session_id.clone(),
                run_id: run.run_id.clone(),
                model: model.clone(),
                limit,
                sent,
            };
            host_runs.held().insert(request.session_id.to_owned(), run);
        }
        // The arm of the cancel ends a firing that is cancelled by now here, ahead of any write.
        if is_ended() {
            std::future::pending::<()>().await;
        }
        let handle = match started {
            Err(err) if is_retired() && err.is_unsent() => {
                let refusal = retirement_refusal(&request);
                let unrested = refused_without_rest(&fired, &refusal);
                let written =
                    persist_history_summarizer_state(request.store, request.session_id, unrested);
                close_and_log(producer, request.session_id).await;
                return Err(written.err().unwrap_or(refusal).into());
            }
            Ok(handle) => {
                if let Some(started) = request.producer_started {
                    started.store(true, Ordering::Relaxed);
                }
                handle
            }
            Err(err) => {
                let completed_at_ms = (request.completion_now_ms)();
                let failure_backoff_at_ms = completion_failure_backoff_at_ms(
                    request.now_ms,
                    request.failure_backoff_at_ms,
                    completed_at_ms,
                );
                let mut decision = decide_producer_failure(
                    &err,
                    model,
                    &request.model_chain[index + 1..],
                    &mut blocked_providers,
                    &mut all_failures_permanent,
                    completed_at_ms,
                    failure_backoff_at_ms,
                );
                decision.failure_backoff_at_ms = hold_source_retry(
                    &mut source_retry_at_ms,
                    &err,
                    decision.failure_backoff_at_ms,
                );
                model_failures.note(
                    index,
                    model,
                    model_failure_cause(&err, request.harness, model),
                    Some(&err),
                );
                let behind = PassesBehindAttempt::read(request.store, request.session_id);
                let falls_back =
                    decision.try_next_model && start_effect_proven(&err) && !behind.is_message_gone;
                passes_behind = Some(behind);
                let fault = counted_behind_a_model(&err, model, falls_back, &mut ran_over);
                is_counted |= fault.is_some();
                write_firing_state(
                    request.store,
                    request.session_id,
                    abandon_with_detail(
                        &with_model_failures(&fired, &model_failures, !falls_back),
                        decision.failure_backoff_at_ms,
                        Some(prefixed_detail(
                            decision.detail_prefix,
                            format!("producer start ({model}): {err:?}"),
                        )),
                        AbandonClass::ProducerFailed,
                    ),
                    fault,
                )?;
                if falls_back {
                    let cleanup = producer.close_attempt().await;
                    log_cleanup_failure(request.session_id, "attempt close", &cleanup);
                    continue;
                }
                model_failures.report(request.summarizer_run);
                let close_result = producer.close().await;
                return Err(HistorySummarizerDriveError::Producer(attach_cleanup(
                    err,
                    close_result,
                    "close",
                )));
            }
        };

        let mut accounting = crate::model_usage::attach(pending_usage, || {
            producer.claim_usage_receipt(&handle.run_id)
        });
        let mut awaiting = producer_started(
            &fired,
            producer_session_id.clone(),
            handle.run_id.clone(),
            request.harness.to_owned(),
        )?;
        awaiting.current_firing_mut().producer_started_at_ms = Some((request.completion_now_ms)());
        let written =
            persist_history_summarizer_state(request.store, request.session_id, awaiting.clone());
        if let Err(error) = written {
            // The row does not name the run, so no later pass finds it again.
            let cancelled = producer.cancel(&handle.run_id).await;
            live_run.lock().await.take_if(|_| cancelled.is_ok());
            return Err(leave_unwritten_run(
                producer,
                request.session_id,
                &handle.run_id,
                cancelled,
                error,
            )
            .await);
        }
        let by_a_model = answered_by_a_model(&awaiting);
        if let Some(run) = request.summarizer_run
            && by_a_model
        {
            run.started();
        }

        // Behind the harness's limit nobody looks again, and its end is told as a provider that is busy, so the next model is asked.
        let limit = limit.filter(|_| by_a_model);
        let ends_at = sent + limit.unwrap_or_else(completion_wait_budget);
        let refused_late = AtomicBool::new(false);
        let wait = async {
            let id = &handle.run_id;
            let now = tokio::time::Instant::now;
            if now() < ends_at {
                let looked = within_bound(limit, ends_at, producer.await_output(id)).await;
                if now() < ends_at || !looked.as_ref().is_err_and(is_a_bounds_end) {
                    return looked;
                }
            }
            // The run's time has passed, in the wait, in the write of the row, or ahead of its name, as where its send was repeated. It can have ended all the same: its answer, a refusal among them, stands at the host then, is read however long that takes, and means what it means without a limit.
            if matches!(producer.status(id).await, Ok(RunState::Terminal)) {
                return producer.await_output(id).await;
            }
            // One that is at work is at its limit, whatever ends this look, and has a last second only where its name came late. A text that its provider can refuse for its content then goes to no next model all the same.
            if named_at < ends_at {
                return Err(at_its_bound(limit));
            }
            let looked = within_bound(limit, now() + LATE_LOOK, producer.await_output(id)).await;
            looked.map_err(|err| {
                refused_late.store(ended_in_content_doubt(&err), Ordering::Relaxed);
                at_its_bound(limit)
            })
        };
        let mut awaited = tokio::select! { biased;
            () = retirement(request.retired) => {
                return Err(end_retired_run(producer, &request, &handle.run_id, &awaiting, live_run).await);
            }
            awaited = wait => awaited,
        };
        // A driver whose own bound ended the wait ahead of the limit is asked to look once more. Where the limit ends that look, it is the end of a wait at the limit, with its next model, its hold and its count; every other end of the look is for the arm below.
        let mut looked = None;
        if matches!(awaited, Err(HistorySummarizerProducerError::TimedOut)) {
            let look = producer.redrain_output(&handle.run_id);
            let looked_again = tokio::select! { biased;
                () = retirement(request.retired) => {
                    return Err(end_retired_run(producer, &request, &handle.run_id, &awaiting, live_run).await);
                }
                looked_again = within_bound(limit, ends_at, look) => looked_again,
            };
            match looked_again {
                Err(err) if err.harness_limit_ms().is_some() => awaited = Err(err),
                looked_again => looked = Some(looked_again),
            }
        }
        let output = match awaited {
            Ok(output) => output,
            Err(HistorySummarizerProducerError::TimedOut) => {
                let looked_again = looked.unwrap_or(Err(HistorySummarizerProducerError::TimedOut));
                match looked_again {
                    Ok(output) => output,
                    Err(recovery_err) => {
                        let cancel_result = producer.cancel(&handle.run_id).await;
                        live_run.lock().await.take_if(|_| cancel_result.is_ok());
                        let detail = format!(
                            "producer output ({model}): timed out; recovery re-drain also failed: {recovery_err}"
                        );
                        let completed_at_ms = (request.completion_now_ms)();
                        let failure_backoff_at_ms = hold_source_retry(
                            &mut source_retry_at_ms,
                            &recovery_err,
                            terminal_failure_backoff_at_ms(
                                &recovery_err,
                                completed_at_ms,
                                completion_failure_backoff_at_ms(
                                    request.now_ms,
                                    request.failure_backoff_at_ms,
                                    completed_at_ms,
                                ),
                            ),
                        );
                        // The first wait did time out, so that is what is known where the second look does not tell the run's end.
                        let cause = match model_failure_cause(&recovery_err, request.harness, model)
                        {
                            ModelFailureCause::Unknown if !tells_the_runs_end(&recovery_err) => {
                                ModelFailureCause::Unavailable
                            }
                            cause => cause,
                        };
                        model_failures.note(index, model, cause, Some(&recovery_err));
                        let written = write_firing_state(
                            request.store,
                            request.session_id,
                            abandon_with_detail(
                                &with_model_failures(&awaiting, &model_failures, true),
                                failure_backoff_at_ms,
                                Some(detail),
                                AbandonClass::ProducerFailed,
                            ),
                            fault_behind_a_limit(&recovery_err).or(ran_over),
                        );
                        if let Err(error) = written {
                            return Err(leave_unwritten_run(
                                producer,
                                request.session_id,
                                &handle.run_id,
                                cancel_result,
                                error,
                            )
                            .await);
                        }
                        model_failures.report(request.summarizer_run);
                        let close_result = producer.close().await;
                        return Err(HistorySummarizerDriveError::Producer(attach_cleanup(
                            attach_cleanup(recovery_err, cancel_result, "cancel"),
                            close_result,
                            "close",
                        )));
                    }
                }
            }
            Err(err) => {
                let cancel_result = producer.cancel(&handle.run_id).await;
                live_run.lock().await.take_if(|_| cancel_result.is_ok());
                let completed_at_ms = (request.completion_now_ms)();
                let failure_backoff_at_ms = completion_failure_backoff_at_ms(
                    request.now_ms,
                    request.failure_backoff_at_ms,
                    completed_at_ms,
                );
                let mut decision = decide_producer_failure(
                    &err,
                    model,
                    &request.model_chain[index + 1..],
                    &mut blocked_providers,
                    &mut all_failures_permanent,
                    completed_at_ms,
                    failure_backoff_at_ms,
                );
                decision.failure_backoff_at_ms = hold_source_retry(
                    &mut source_retry_at_ms,
                    &err,
                    decision.failure_backoff_at_ms,
                );
                model_failures.note(
                    index,
                    model,
                    model_failure_cause(&err, request.harness, model),
                    Some(&err),
                );
                let behind = PassesBehindAttempt::read(request.store, request.session_id);
                let falls_back = decision.try_next_model
                    && !refused_late.load(Ordering::Relaxed)
                    && cancellation_confirmed_stopped(&cancel_result)
                    && !behind.is_message_gone;
                passes_behind = Some(behind);
                let fault = counted_behind_a_model(&err, model, falls_back, &mut ran_over);
                is_counted |= fault.is_some();
                let written = write_firing_state(
                    request.store,
                    request.session_id,
                    abandon_with_detail(
                        &with_model_failures(&awaiting, &model_failures, !falls_back),
                        decision.failure_backoff_at_ms,
                        Some(prefixed_detail(
                            decision.detail_prefix,
                            format!("producer output ({model}): {err:?}"),
                        )),
                        AbandonClass::ProducerFailed,
                    ),
                    fault,
                );
                if let Err(error) = written {
                    return Err(leave_unwritten_run(
                        producer,
                        request.session_id,
                        &handle.run_id,
                        cancel_result,
                        error,
                    )
                    .await);
                }
                if falls_back {
                    let cleanup = producer.close_attempt().await;
                    log_cleanup_failure(request.session_id, "cancel", &cancel_result);
                    log_cleanup_failure(request.session_id, "attempt close", &cleanup);
                    continue;
                }
                model_failures.report(request.summarizer_run);
                let close_result = producer.close().await;
                return Err(HistorySummarizerDriveError::Producer(attach_cleanup(
                    attach_cleanup(err, cancel_result, "cancel"),
                    close_result,
                    "close",
                )));
            }
        };

        *live_run.lock().await = None;
        // Counts only if validation refuses the answer.
        model_failures.note(index, model, ModelFailureCause::UnusableAnswer, None);
        let behind = PassesBehindAttempt::read(request.store, request.session_id);
        let falls_back = has_eligible_model(&request.model_chain[index + 1..], &blocked_providers)
            && !behind.is_message_gone;
        passes_behind = Some(behind);
        let failures_if_refused = (by_a_model && !falls_back)
            .then(|| model_failures.record(awaiting.model_failures.as_ref()));
        let publish_result = publish_output_from_awaiting(PublishOutputRequest {
            store: request.store,
            session_id: request.session_id,
            project_path: request.project_path,
            awaiting,
            output,
            failures_if_refused,
            falls_back,
            observed_chunk_fingerprint: request.observed_chunk_fingerprint,
            validation_chunk: request.validation_chunk,
            boundary_dates: request.boundary_dates,
            prior_history_segments: request.prior_history_segments,
            validate_options: request.validate_options,
            created_at_ms: request.now_ms,
            failure_started_at_ms: request.now_ms,
            // A rest behind the publication counts from the publication. Passing the held source
            // deadline keeps that rest's end at or after it.
            failure_backoff_at_ms: request
                .failure_backoff_at_ms
                .max(source_retry_at_ms.unwrap_or(request.failure_backoff_at_ms)),
            completion_now_ms: request.completion_now_ms,
            publication_fence: request.publication_fence,
            memory_reviewer_handoff: request.memory_reviewer_handoff,
            model,
        });
        let row_version = match publish_result {
            Ok(row_version) => row_version,
            Err(HistorySummarizerDriveError::Validation(err)) => {
                if let Some(credit) = accounting
                    .as_mut()
                    .and_then(crate::model_usage::AttachedCall::settle)
                {
                    credit.refuse();
                }
                if falls_back {
                    let cleanup = producer.close_attempt().await;
                    log_cleanup_failure(request.session_id, "attempt close", &cleanup);
                    continue;
                }
                if by_a_model {
                    model_failures.report(request.summarizer_run);
                }
                close_and_log(producer, request.session_id).await;
                return Err(HistorySummarizerDriveError::Validation(err));
            }
            Err(err) => {
                close_and_log(producer, request.session_id).await;
                return Err(err);
            }
        };
        if let Some(run) = request.summarizer_run
            && by_a_model
        {
            run.answered();
        }
        close_and_log(producer, request.session_id).await;
        return Ok(HistorySummarizerDriveOutcome::Completed(
            HistorySummarizerRunSuccess {
                row_version,
                producer_session_id,
                producer_run_id: handle.run_id,
                model: model.clone(),
            },
        ));
    }

    Err(HistorySummarizerDriveError::NoModels)
}

/// Follows the run of an earlier process to its end, or to the cancellation of `request.cancelled`, as
/// [`run_history_summarizer_firing`] does its own.
pub async fn reattach_history_summarizer_producer<P>(
    producer: &mut P,
    request: HistorySummarizerReattachRequest<'_>,
) -> Result<HistorySummarizerReattachOutcome, HistorySummarizerDriveError>
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    let (cancelled, session_id) = (request.cancelled, request.session_id);
    let mut live_run = None;
    tokio::select! { biased;
        () = retirement(cancelled) => Err(end_cancelled_run(producer, session_id, &mut live_run).await),
        outcome = drive_reattach(&mut *producer, request, &mut live_run) => outcome,
    }
}

/// `live_run` names the run from the first call that the producer answers for it.
async fn drive_reattach<P>(
    producer: &mut P,
    request: HistorySummarizerReattachRequest<'_>,
    live_run: &mut Option<String>,
) -> Result<HistorySummarizerReattachOutcome, HistorySummarizerDriveError>
where
    P: HistorySummarizerProducerDriver + ?Sized,
{
    let action = handle_restart_load(
        request.store,
        request.session_id,
        request.failure_backoff_at_ms,
    )?;
    let RestartAction::ReattachProducer {
        producer_session_id,
        producer_run_id,
        firing_seq,
        ..
    } = action
    else {
        return match action {
            RestartAction::Done => Ok(HistorySummarizerReattachOutcome::Done),
            RestartAction::AbandonedAndRefireEligible { firing_seq } => {
                Ok(HistorySummarizerReattachOutcome::RefireEligible { firing_seq })
            }
            RestartAction::RepublishReserved { .. } => republish_reserved(RepublishRequest {
                store: request.store,
                session_id: request.session_id,
                project_path: request.project_path,
                memory_reviewer_handoff: request.memory_reviewer_handoff,
                now_ms: request.now_ms,
                failure_backoff_at_ms: request.failure_backoff_at_ms,
                publication_fence: request.publication_fence,
                collect_user_memory_candidates: request
                    .validate_options
                    .user_memory_collection_enabled,
                memory_enabled: request.validate_options.memory_enabled,
                summarizer_run: request.summarizer_run,
            })
            .map(HistorySummarizerReattachOutcome::Republished),
            RestartAction::ReattachProducer { .. } => unreachable!(),
        };
    };

    producer.bind_session(&producer_session_id).await?;
    *live_run = Some(producer_run_id.clone());
    let state = match producer.status(&producer_run_id).await {
        Ok(state) => state,
        Err(err) => {
            let close_result = producer.close().await;
            return Err(HistorySummarizerDriveError::Producer(attach_cleanup(
                err,
                close_result,
                "close",
            )));
        }
    };

    let (host_runs, session_id) = (request.host_runs, request.session_id);
    let over = || host_runs.map_or((), |runs| runs.over(session_id, &producer_run_id));
    let known = host_runs.and_then(|host_runs| host_runs.of(session_id));
    let known = known.filter(|run| run.run_id == producer_run_id);
    let is_over = match state {
        RunState::Terminal => true,
        RunState::Active => false,
        RunState::Missing { .. } => {
            *live_run = None;
            // The host looks for a run under its project's path as well, which can be another one now. So a run of this process is ended by its ID, and one whose end is not confirmed holds the next.
            if known.is_some() && producer.cancel(&producer_run_id).await.is_ok() {
                over();
            }
            let failure_backoff_at_ms = completion_failure_backoff_at_ms(
                request.now_ms,
                request.failure_backoff_at_ms,
                (request.completion_now_ms)(),
            );
            abandon_current_state(
                request.store,
                request.session_id,
                failure_backoff_at_ms,
                AbandonClass::ProducerMissing,
            )?;
            close_and_log(producer, request.session_id).await;
            return Ok(HistorySummarizerReattachOutcome::RefireEligible { firing_seq });
        }
    };

    let loaded = request.store.load(request.session_id)?;
    let awaiting = loaded.meta.history_summarizer.clone();
    let mut met_its_limit = true;
    let answer = async {
        let first = producer.await_output(&producer_run_id).await;
        met_its_limit = matches!(first, Err(HistorySummarizerProducerError::TimedOut));
        if met_its_limit {
            producer.redrain_output(&producer_run_id).await
        } else {
            first
        }
    };
    // The run ends when it would have with its first wait, whoever waited for it until now. One that is over has its answer ready.
    let awaited = match known.as_ref().filter(|_| !is_over) {
        None => answer.await,
        Some(run) => within_bound(run.limit, run.ends_at(), answer).await,
    };
    let output = match awaited {
        Ok(output) => output,
        Err(err) => {
            let cancel_result = producer.cancel(&producer_run_id).await;
            if cancel_result.is_ok() {
                *live_run = None;
                over();
            }
            let detail_prefix = match err
                .classification()
                .map(|classification| classification.class)
            {
                Some(ErrorClass::AuthRequired) => Some(AUTH_REQUIRED_PREFIX),
                _ if err.has_class_field() && err.classification().is_none() => {
                    Some(UNKNOWN_ERROR_CLASS_PREFIX)
                }
                _ => None,
            };
            let completed_at_ms = (request.completion_now_ms)();
            let failure_backoff_at_ms = completion_failure_backoff_at_ms(
                request.now_ms,
                request.failure_backoff_at_ms,
                completed_at_ms,
            );
            let backoff_at_ms =
                terminal_failure_backoff_at_ms(&err, completed_at_ms, failure_backoff_at_ms);
            let written = abandon_current_state_with_detail(
                request.store,
                request.session_id,
                backoff_at_ms,
                Some(prefixed_detail(
                    detail_prefix,
                    format!("producer reattach output ({producer_run_id}): {err:?}"),
                )),
                AbandonClass::ProducerFailed,
                match &known {
                    Some(run) if err.harness_limit_ms().is_some() => {
                        counted_behind_a_model(&err, &run.model, false, &mut None)
                    }
                    _ if met_its_limit => fault_behind_a_limit(&err),
                    _ => chunk_fault(&err),
                },
            );
            if let Err(error) = written {
                return Err(leave_unwritten_run(
                    producer,
                    request.session_id,
                    &producer_run_id,
                    cancel_result,
                    error,
                )
                .await);
            }
            let close_result = producer.close().await;
            return Err(HistorySummarizerDriveError::Producer(attach_cleanup(
                attach_cleanup(err, cancel_result, "cancel"),
                close_result,
                "close",
            )));
        }
    };

    *live_run = None;
    over();
    let source_retry_at_ms = awaiting.source_retry_at_ms;
    let publish_result = publish_output_from_awaiting(PublishOutputRequest {
        store: request.store,
        session_id: request.session_id,
        project_path: request.project_path,
        awaiting,
        output,
        failures_if_refused: None,
        falls_back: false,
        observed_chunk_fingerprint: request.observed_chunk_fingerprint,
        validation_chunk: request.validation_chunk,
        boundary_dates: request.boundary_dates,
        prior_history_segments: request.prior_history_segments,
        validate_options: request.validate_options,
        created_at_ms: request.now_ms,
        failure_started_at_ms: request.now_ms,
        failure_backoff_at_ms: request
            .failure_backoff_at_ms
            .max(source_retry_at_ms.unwrap_or(request.failure_backoff_at_ms)),
        completion_now_ms: request.completion_now_ms,
        publication_fence: request.publication_fence,
        memory_reviewer_handoff: request.memory_reviewer_handoff,
        model: "-",
    });
    // A run that is taken up again is a model's: the daemon's own placeholder is never waited for.
    if let Some(run) = request.summarizer_run
        && publish_result.is_ok()
    {
        run.answered();
    }
    close_and_log(producer, request.session_id).await;
    let row_version = publish_result?;
    Ok(HistorySummarizerReattachOutcome::Published(
        HistorySummarizerRunSuccess {
            row_version,
            producer_session_id,
            producer_run_id,
            model: String::new(),
        },
    ))
}

struct PublishOutputRequest<'a> {
    store: &'a MemoryStore,
    session_id: &'a str,
    project_path: &'a str,
    awaiting: HistorySummarizerDurableState,
    output: ProducerOutput,
    /// The firing's model failures if validation refuses `output` and ends it; `None` while a fallback follows, for the daemon's own placeholder, and for a reattach, which does not know the model.
    failures_if_refused: Option<ModelFailures>,
    /// Another model is asked where validation refuses `output`, so that refusal is no fault of the chunk yet.
    falls_back: bool,
    observed_chunk_fingerprint: &'a str,
    validation_chunk: &'a HistorySummarizerChunk,
    boundary_dates: &'a BTreeMap<String, String>,
    prior_history_segments: &'a [StoredHistorySegmentRange],
    validate_options: ValidateOptions,
    created_at_ms: i64,
    failure_started_at_ms: i64,
    failure_backoff_at_ms: i64,
    completion_now_ms: fn() -> i64,
    publication_fence: Option<&'a dyn HistorySummarizerPublicationFence>,
    memory_reviewer_handoff: Option<&'a HandoffTarget>,
    /// The model that produced `output`; `-` when a reattach does not know it.
    model: &'a str,
}

/// The one fixed-shape line a validated chunk logs about its claims block:
/// the session, the outcome, its counts, and the model that wrote it. It is
/// logged at validation, so it counts a chunk whose publish later fails.
fn claims_diagnostic(session_id: &str, outcome: &ClaimsOutcome, model: &str) -> String {
    let (kind, kept, dropped, anchor_missing, failure) = match outcome {
        ClaimsOutcome::NotRequested => ("not_requested", 0, 0, 0, "-".to_string()),
        ClaimsOutcome::Rejected { failure } => ("rejected", 0, 0, 0, failure.to_string()),
        ClaimsOutcome::Accepted {
            kept,
            dropped,
            anchor_missing,
        } => (
            "accepted",
            *kept,
            *dropped,
            *anchor_missing,
            "-".to_string(),
        ),
    };
    format!(
        "daemon: history_summarizer claims session={session_id} outcome={kind} kept={kept} dropped={dropped} anchor_missing={anchor_missing} failure={failure} model={model}"
    )
}

fn publish_output_from_awaiting(
    request: PublishOutputRequest<'_>,
) -> Result<u64, HistorySummarizerDriveError> {
    let PublishOutputRequest {
        store,
        session_id,
        project_path,
        awaiting,
        output,
        failures_if_refused,
        falls_back,
        observed_chunk_fingerprint,
        validation_chunk,
        boundary_dates,
        prior_history_segments,
        validate_options,
        created_at_ms,
        failure_started_at_ms,
        failure_backoff_at_ms,
        completion_now_ms,
        publication_fence,
        memory_reviewer_handoff,
        model,
    } = request;
    let mut validating = output_received(&awaiting, &output.text)?;
    validating.current_firing_mut().output_received_at_ms = Some(completion_now_ms());
    persist_history_summarizer_state(store, session_id, validating.clone())?;

    let validation_result = if output.length_capped {
        Err(HistorySummarizerValidationError {
            message:
                "HistorySummarizer output hit the length cap; refusing a potentially partial document."
                    .to_string(),
        })
    } else {
        validate_history_summarizer_output(
            &output.text,
            validation_chunk,
            prior_history_segments,
            validate_options,
        )
    };
    let validated = match validation_result {
        Ok(validated) => validated,
        Err(err) => {
            let failure_backoff_at_ms = completion_failure_backoff_at_ms(
                failure_started_at_ms,
                failure_backoff_at_ms,
                completion_now_ms(),
            );
            let cap_hint = if output.length_capped {
                " [output hit the length cap: raise the output budget or shrink the chunk]"
            } else {
                ""
            };
            if failures_if_refused.is_some() {
                validating.model_failures = failures_if_refused;
            }

            let mut refused = abandon_with_detail(
                &validating,
                failure_backoff_at_ms,
                Some(format!("validate rejected: {err}{cap_hint}")),
                AbandonClass::ValidationRejected,
            );
            refused.current_firing_mut().refused_answer = Some(bounded_detail(&output.text));
            let fault = (!falls_back).then_some(ChunkFault::Failed);
            write_firing_state(store, session_id, refused, fault)?;
            return Err(HistorySummarizerDriveError::Validation(err));
        }
    };

    reportln!(
        "{}",
        claims_diagnostic(session_id, &validated.claims_outcome, model)
    );
    if answered_by_a_model(&validating) {
        validating.model_failures = None;
    }
    let publishing = validation_ok(&validating)?;
    let publishing_row_version =
        persist_history_summarizer_state(store, session_id, publishing.clone())?;
    let predicate = publish_predicate(&publishing)?;
    // A retained publication validates no claim again, so its table leaves the lift ranges out: a block of many short prose runs would take it past the store's text bound.
    let mut retained_aliases = validation_chunk.aliases.clone();
    for alias in &mut retained_aliases.aliases {
        alias.user_text.clear();
    }
    let decision = memory_reviewer_decision_before_publish(MemoryReviewerDecisionRequest {
        store,
        session_id,
        project_path,
        publishing: &publishing,
        publishing_row_version,
        validated: &validated,
        aliases: &validation_chunk.aliases,
        pending: PendingPublication {
            validated_json: serde_json::to_string(&validated).map_err(|error| {
                HistorySummarizerStateError::Store(MemoryStoreError::Serde(error.to_string()))
            })?,
            aliases_json: serde_json::to_string(&retained_aliases).map_err(|error| {
                HistorySummarizerStateError::Store(MemoryStoreError::Serde(error.to_string()))
            })?,
            boundary_dates: retained_boundary_dates(&validated, boundary_dates),
            publication_floor_ordinal: validated.unprocessed_from,
            collect_user_memory_candidates: validate_options.user_memory_collection_enabled,
            created_at_ms,
        },
        memory_reviewer_handoff,
        failure_started_at_ms,
        failure_backoff_at_ms,
        completion_now_ms,
    })?;
    let MemoryReviewerDecision {
        memory_reviewer_nonadmission,
        memory_reviewer_activation,
        publishing_row_version,
    } = decision;
    let published = publish_validated_chunk(
        store,
        ValidatedPublishRequest {
            session_id,
            project_path,
            expected_row_version: Some(publishing_row_version),
            expected_revert_epoch: publishing.expected_revert_epoch,
            predicate: &predicate,
            observed_chunk_fingerprint,
            validated: &validated,
            collect_user_memory_candidates: validate_options.user_memory_collection_enabled,
            publication_floor_ordinal: validated.unprocessed_from,
            boundary_dates,
            created_at_ms,
            now_ms: created_at_ms,
            published_at_ms: completion_now_ms(),
            failure_backoff_at_ms,
            publication_fence,
            memory_reviewer_nonadmission,
            memory_reviewer_activation: memory_reviewer_activation.as_deref(),
        },
    )?;
    Ok(published.row_version)
}

/// The dates the publication looks up: those of the validated segments' boundary messages. `boundary_dates` covers every dated message of the request, so retaining it whole would grow the bounded retained publication with the session rather than the chunk.
fn retained_boundary_dates(
    validated: &ValidatedChunk,
    boundary_dates: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    validated
        .history_segments
        .iter()
        .flat_map(|segment| [&segment.start_message_id, &segment.end_message_id])
        .filter_map(|id| {
            boundary_dates
                .get(id)
                .map(|date| (id.clone(), date.clone()))
        })
        .collect()
}

/// Writes the reservation into the Publishing state this firing persisted, fenced on the row version so a competing writer that moved the session on cannot be overwritten with a resurrected Publishing state. A pass that committed since that write moved nothing on.
fn persist_reservation(
    store: &MemoryStore,
    session_id: &str,
    publishing_row_version: u64,
    reservation: &memory_store::MemoryReviewerReservation,
    pending: &PendingPublication,
) -> Result<u64, HistorySummarizerStateError> {
    write_behind_passes(
        store,
        session_id,
        reservation.firing_seq,
        Some(publishing_row_version),
        |row_version| {
            store.record_memory_reviewer_reservation(
                session_id,
                row_version.unwrap_or(publishing_row_version),
                reservation,
                pending,
            )
        },
    )
    .map_err(HistorySummarizerStateError::Publish)
}

struct MemoryReviewerDecisionRequest<'a> {
    store: &'a MemoryStore,
    session_id: &'a str,
    project_path: &'a str,
    publishing: &'a HistorySummarizerDurableState,
    publishing_row_version: u64,
    validated: &'a ValidatedChunk,
    aliases: &'a FrozenAliasTable,
    /// Retained with the reservation so a local retry republishes the same output.
    pending: PendingPublication,
    memory_reviewer_handoff: Option<&'a HandoffTarget>,
    failure_started_at_ms: i64,
    failure_backoff_at_ms: i64,
    completion_now_ms: fn() -> i64,
}

/// What the publication carries for the MemoryReviewer, with the row version it must CAS against.
struct MemoryReviewerDecision {
    memory_reviewer_nonadmission: Option<MemoryReviewerNonadmissionCode>,
    memory_reviewer_activation: Option<Box<PreparedActivation>>,
    publishing_row_version: u64,
}

/// KTD3/Q31: an accepted set is reserved and staged before publication, and the reservation is written into the Publishing state the moment it exists; every other outcome is decided without a reservation. A failure after the reservation abandons the run with the reservation retained and does not publish.
fn memory_reviewer_decision_before_publish(
    request: MemoryReviewerDecisionRequest<'_>,
) -> Result<MemoryReviewerDecision, HistorySummarizerDriveError> {
    let MemoryReviewerDecisionRequest {
        store,
        session_id,
        project_path,
        publishing,
        publishing_row_version,
        validated,
        aliases,
        pending,
        memory_reviewer_handoff,
        failure_started_at_ms,
        failure_backoff_at_ms,
        completion_now_ms,
    } = request;
    let (ExtractionOutcome::Accepted { .. }, Some(target)) =
        (&validated.extraction, memory_reviewer_handoff)
    else {
        return Ok(MemoryReviewerDecision {
            memory_reviewer_nonadmission: memory_reviewer_nonadmission_before_reservation(
                &validated.extraction,
            ),
            memory_reviewer_activation: None,
            publishing_row_version,
        });
    };
    // Q31: a publication the store refuses to retain (past its envelope, or content the durable scan rejects) could never be recovered after the reservation, so nothing is reserved for it and the refusal is recorded like the Kernel's.
    if !store.pending_publication_retainable(session_id, &pending)? {
        return Ok(MemoryReviewerDecision {
            memory_reviewer_nonadmission: Some(MemoryReviewerNonadmissionCode::SubjectRefused),
            memory_reviewer_activation: None,
            publishing_row_version,
        });
    }
    // The reservation is clocked at completion, not at the firing's start: the producer wait can reach ten minutes, and the queue lifetime begins when capacity is reserved.
    let handoff = handoff::reserve_and_stage(
        target,
        &HandoffRequest {
            store,
            project: project_path,
            session_id,
            firing: publishing,
            facts: &validated.facts,
            aliases,
            now_ms: completion_now_ms(),
        },
        |reservation| {
            persist_reservation(
                store,
                session_id,
                publishing_row_version,
                reservation,
                &pending,
            )
        },
    );
    match handoff {
        Ok(Handoff::Activate(prepared)) => Ok(MemoryReviewerDecision {
            memory_reviewer_nonadmission: None,
            publishing_row_version: prepared.row_version,
            memory_reviewer_activation: Some(prepared),
        }),
        Ok(Handoff::Nonadmission(code)) => Ok(MemoryReviewerDecision {
            memory_reviewer_nonadmission: Some(code),
            memory_reviewer_activation: None,
            publishing_row_version,
        }),
        Ok(Handoff::Settled) => Ok(MemoryReviewerDecision {
            memory_reviewer_nonadmission: None,
            memory_reviewer_activation: None,
            publishing_row_version,
        }),
        Err(error) => {
            let failure_backoff_at_ms = completion_failure_backoff_at_ms(
                failure_started_at_ms,
                failure_backoff_at_ms,
                completion_now_ms(),
            );
            // After the reservation exists the firing stays in Publishing with the failure recorded, committed only over the row that was checked and only while that row is still this firing, so recovery reconciles it against the reservation instead of abandoning and refiring. Otherwise it is abandoned, fenced on this firing's predicate: a persist that lost its row-version race means another writer moved the session on, and that writer's state is not this firing's to mark or abandon.
            let loaded = store.load(session_id)?;
            let current = &loaded.meta.history_summarizer;
            let detail = Some(format!("memory_reviewer handoff failed: {error}"));
            if current.firing_seq == publishing.firing_seq && current.holds_reservation() {
                persist_history_summarizer_state_if_unmoved(
                    store,
                    session_id,
                    &loaded,
                    retain_with_detail(current, failure_backoff_at_ms, detail),
                )?;
            } else {
                abandon_matching_run_with_detail(
                    store,
                    session_id,
                    &publish_predicate(publishing)?,
                    failure_backoff_at_ms,
                    detail,
                    AbandonClass::HandoffFailed,
                )?;
            }
            Err(HistorySummarizerDriveError::MemoryReviewerHandoff(error))
        }
    }
}

/// Q31, before any reservation: a rejected optional fact set is a nonadmission with the validator's code; an accepted set that reaches here had no MemoryReviewer handoff to take it, so it is a nonadmission for an unavailable MemoryReviewer; an intentional no-fact or extraction-free run is not a nonadmission.
fn memory_reviewer_nonadmission_before_reservation(
    extraction: &ExtractionOutcome,
) -> Option<MemoryReviewerNonadmissionCode> {
    match extraction {
        ExtractionOutcome::NotRequested | ExtractionOutcome::NoFacts => None,
        ExtractionOutcome::Accepted { .. } => {
            Some(MemoryReviewerNonadmissionCode::MemoryReviewerUnavailable)
        }
        ExtractionOutcome::Rejected { failure } => {
            Some(MemoryReviewerNonadmissionCode::FactSetRejected { failure: *failure })
        }
    }
}

fn abandon_current_state(
    store: &MemoryStore,
    session_id: &str,
    failure_backoff_at_ms: i64,
    class: AbandonClass,
) -> Result<(), HistorySummarizerStateError> {
    abandon_current_state_with_detail(store, session_id, failure_backoff_at_ms, None, class, None)
}

fn abandon_current_state_with_detail(
    store: &MemoryStore,
    session_id: &str,
    failure_backoff_at_ms: i64,
    detail: Option<String>,
    class: AbandonClass,
    fault: Option<ChunkFault>,
) -> Result<(), HistorySummarizerStateError> {
    let loaded = store.load(session_id)?;
    write_firing_state(
        store,
        session_id,
        abandon_with_detail(
            &loaded.meta.history_summarizer,
            failure_backoff_at_ms,
            detail,
            class,
        ),
        fault,
    )?;
    Ok(())
}

fn require_phase(
    current: &HistorySummarizerDurableState,
    expected: HistorySummarizerPhase,
    event: &'static str,
) -> Result<(), HistorySummarizerStateError> {
    if current.state == expected {
        Ok(())
    } else {
        Err(HistorySummarizerStateError::InvalidTransition {
            from: current.state.clone(),
            event,
        })
    }
}

/// How long the next firing waits behind a refused summary when `refused_before` were refused in a row ahead of it. None behind the first: the input changed under the run, and a fresh snapshot can be stored at once. Behind the second a minute, and twice as long behind each further one, up to eight: each of them was paid for, and what refuses them has come back. The rest holds for a full session and for `session.wrapup` too, and no other summary can make room there meanwhile, so it stays short.
pub(crate) fn refusal_rest_ms(refused_before: u32) -> Option<i64> {
    const MAX_DOUBLINGS: u32 = 3;
    let doublings = refused_before.checked_sub(1)?;
    Some(HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS << doublings.min(MAX_DOUBLINGS))
}

/// Where a rest of `rest_ms` behind a publication that did not go through ends. It counts from the publication: the model ran between the start of the firing and that, and can have run for longer than the rest.
fn rest_behind_publication(request: &ValidatedPublishRequest<'_>, rest_ms: i64) -> i64 {
    request
        .published_at_ms
        .saturating_add(rest_ms)
        .max(request.failure_backoff_at_ms)
}

/// Fence rejection clears the matching run. It delays a fresh snapshot's retry only where refusals follow each other ([`refusal_rest_ms`]).
fn abandon_refused_run(
    store: &MemoryStore,
    request: &ValidatedPublishRequest<'_>,
    detail: &str,
) -> Result<Option<u64>, HistorySummarizerStateError> {
    let refused_before = store
        .load(request.session_id)?
        .meta
        .history_summarizer
        .consecutive_refusals;
    let rest_until =
        refusal_rest_ms(refused_before).map(|rest| rest_behind_publication(request, rest));
    Ok(
        store.abandon_history_summarizer_run_if_matching_with_publish_failure(
            request.session_id,
            request.predicate,
            rest_until,
            Some(detail),
            PublishEnd::Refused,
            AbandonClass::Invalidated,
        )?,
    )
}

fn abandon_matching_run_with_detail(
    store: &MemoryStore,
    session_id: &str,
    predicate: &HistorySummarizerPublishPredicate,
    failure_backoff_at_ms: i64,
    detail: Option<String>,
    class: AbandonClass,
) -> Result<Option<u64>, HistorySummarizerStateError> {
    Ok(
        store.abandon_history_summarizer_run_if_matching_with_publish_failure(
            session_id,
            predicate,
            Some(failure_backoff_at_ms),
            detail.as_deref(),
            PublishEnd::Failed,
            class,
        )?,
    )
}

#[cfg(test)]
#[path = "history_summarizer_handoff_tests.rs"]
mod handoff_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn record_fault(
        current: &HistorySummarizerDurableState,
        (from_ordinal, to_ordinal): (u64, u64),
        model_chain: &[String],
        token_budget: usize,
        fault: ChunkFault,
    ) -> HistorySummarizerDurableState {
        let range = HistorySummarizerChunkRange {
            from_ordinal,
            to_ordinal,
        };
        let key = retry_key(model_chain, token_budget);
        let counted = count_on_chunk(current.chunk_retry.as_ref(), &range, None, &key, fault);
        HistorySummarizerDurableState {
            chunk_retry: Some(counted),
            ..current.clone()
        }
    }

    fn record_chunk_failure(
        current: &HistorySummarizerDurableState,
        start: u64,
        end: u64,
        model_chain: &[String],
        token_budget: usize,
    ) -> HistorySummarizerDurableState {
        let failed = ChunkFault::Failed;
        record_fault(current, (start, end), model_chain, token_budget, failed)
    }

    fn record_chunk_overrun(
        current: &HistorySummarizerDurableState,
        start: u64,
        end: u64,
        model_chain: &[String],
        token_budget: usize,
    ) -> HistorySummarizerDurableState {
        let overran = ChunkFault::Overran;
        record_fault(current, (start, end), model_chain, token_budget, overran)
    }

    /// Whether the run that ended by `error` failed on its chunk.
    fn is_chunk_failure(error: &HistorySummarizerDriveError) -> bool {
        matches!(error, HistorySummarizerDriveError::Producer(err)
            if chunk_fault(err) == Some(ChunkFault::Failed))
    }

    #[test]
    fn the_emergency_wait_fits_inside_the_plugins_transform_deadline() {
        let source =
            include_str!("../../../packages/opencode-plugin/src/hooks/context/module-transport.ts");
        let deadline_ms: u64 = source
            .lines()
            .find_map(|line| {
                line.trim()
                    .strip_prefix("export const TRANSFORM_SEND_TIMEOUT_MS = ")
            })
            .and_then(|value| value.trim_end_matches(';').replace('_', "").parse().ok())
            .expect("module-transport.ts declares TRANSFORM_SEND_TIMEOUT_MS");
        let margin_ms = EMERGENCY_REPLY_MARGIN.as_millis() as u64;
        // The pass's first unit can also wait for the history reader,
        // outside the emergency budget: one wait its named-file and
        // document asks share (named_files::changes::PassWait).
        let reader_ms = crate::named_files::HISTORY_WAIT.as_millis() as u64;
        assert_eq!(reader_ms, 500);
        assert!(
            EMERGENCY_WAIT_BUDGET.as_millis() as u64 + reader_ms + margin_ms <= deadline_ms,
            "a {}ms emergency wait and a {reader_ms}ms reader wait leave under {margin_ms}ms of a {deadline_ms}ms transform deadline",
            EMERGENCY_WAIT_BUDGET.as_millis()
        );
    }

    #[test]
    fn chunk_failures_count_per_chunk_and_ignore_provider_errors() {
        let chain = vec!["prov/model".to_string()];
        let once = record_chunk_failure(
            &HistorySummarizerDurableState::default(),
            5,
            7,
            &chain,
            8_000,
        );
        let twice = record_chunk_failure(&once, 5, 7, &chain, 8_000);
        assert_eq!(
            twice.chunk_retry,
            Some(HistorySummarizerChunkRetry {
                chunk_start: 5,
                chunk_end: 7,
                chunk_head: None,
                failures: 2,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&chain),
                token_budget: 8_000,
            })
        );
        assert_eq!(
            record_chunk_failure(&twice, 9, 11, &chain, 8_000).chunk_retry,
            Some(HistorySummarizerChunkRetry {
                chunk_start: 9,
                chunk_end: 11,
                chunk_head: None,
                failures: 1,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&chain),
                token_budget: 8_000,
            }),
            "a different chunk restarts the count"
        );
        let other_chain = vec!["prov/other".to_string()];
        assert_eq!(
            record_chunk_failure(&twice, 5, 7, &other_chain, 8_000).chunk_retry,
            Some(HistorySummarizerChunkRetry {
                chunk_start: 5,
                chunk_end: 7,
                chunk_head: None,
                failures: 1,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&other_chain),
                token_budget: 8_000,
            }),
            "a different model chain restarts the count"
        );
        assert_eq!(
            record_chunk_failure(&twice, 5, 7, &chain, 4_000).chunk_retry,
            Some(HistorySummarizerChunkRetry {
                chunk_start: 5,
                chunk_end: 7,
                chunk_head: None,
                failures: 1,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&chain),
                token_budget: 4_000,
            }),
            "a different configured budget restarts the count"
        );
        assert_eq!(
            crate::history_summarizer_chunk::chunk_failures(
                twice.chunk_retry.as_ref(),
                5,
                &other_chain,
                8_000
            ),
            0,
            "a count under another chain does not shrink the chunk the new chain sees"
        );
        assert_eq!(
            crate::history_summarizer_chunk::chunk_failures(
                twice.chunk_retry.as_ref(),
                5,
                &chain,
                4_000
            ),
            0,
            "a count under another budget does not shrink the chunk the new budget sees"
        );
        assert_eq!(
            abandon_with_detail(&twice, 1, None, AbandonClass::ProducerFailed).chunk_retry,
            twice.chunk_retry
        );
        let legacy: HistorySummarizerChunkRetry = serde_json::from_value(serde_json::json!({
            "chunk_start": 5,
            "chunk_end": 7,
            "failures": 6,
            "model_chain": chain,
            "token_budget": 8_000,
        }))
        .unwrap();
        assert_eq!(legacy.model_chain_digest, "");
        let legacy_state = HistorySummarizerDurableState {
            chunk_retry: Some(legacy),
            ..HistorySummarizerDurableState::default()
        };
        assert_eq!(
            crate::history_summarizer_chunk::chunk_failures(
                legacy_state.chunk_retry.as_ref(),
                5,
                &chain,
                8_000
            ),
            0
        );
        assert_eq!(
            record_chunk_failure(&legacy_state, 5, 7, &chain, 8_000)
                .chunk_retry
                .map(|retry| retry.failures),
            Some(1),
            "a retry stored with the chain itself restarts its count"
        );
        let long_chain: Vec<String> = (0..1_000).map(|n| format!("prov/model-{n}")).collect();
        let long = record_chunk_failure(&twice, 5, 7, &long_chain, 8_000);
        assert_eq!(
            long.chunk_retry.as_ref().unwrap().model_chain_digest.len(),
            64
        );
        assert_eq!(
            crate::history_summarizer_chunk::chunk_failures(
                long.chunk_retry.as_ref(),
                5,
                &long_chain,
                8_000
            ),
            1
        );

        let failed = |class, detail: &str| {
            HistorySummarizerDriveError::Producer(HistorySummarizerProducerError::RunFailed {
                run_id: "run".into(),
                detail: detail.into(),
                classification: Some(ErrorClassification {
                    class,
                    retry_after_secs: None,
                    scope: ErrorScope::Model,
                }),
                class_field_present: true,
            })
        };
        let provider_refusal = "opencode provider reported an error (status 400)";
        assert!(is_chunk_failure(&failed(
            ErrorClass::Permanent,
            provider_refusal
        )));
        // Pi drops the provider's text, so its error stop cannot tell a refusal from an unknown model.
        assert!(!is_chunk_failure(&failed(
            ErrorClass::Permanent,
            "pi assistant stopped with reason \"error\""
        )));
        // A failed cancel or close wraps the provider refusal; the wrapper does not change what the provider said about the chunk.
        let HistorySummarizerDriveError::Producer(refusal) =
            failed(ErrorClass::Permanent, provider_refusal)
        else {
            unreachable!()
        };
        assert!(is_chunk_failure(&HistorySummarizerDriveError::Producer(
            attach_cleanup(
                attach_cleanup(
                    refusal,
                    Err(HistorySummarizerProducerError::TimedOut),
                    "cancel"
                ),
                Err(HistorySummarizerProducerError::TimedOut),
                "close"
            )
        )));
        assert!(is_chunk_failure(&failed(
            ErrorClass::ContextOverflow,
            "opencode backend exited with status 1"
        )));
        assert!(!is_chunk_failure(&failed(
            ErrorClass::Transient,
            provider_refusal
        )));
        assert!(!is_chunk_failure(&failed(
            ErrorClass::AuthRequired,
            provider_refusal
        )));
        // The host classes these permanent too, but they fail the same way for every chunk, so counting them would placeholder history during an environment outage.
        for setup_failure in [
            "opencode harness_unavailable: credential_missing",
            "pi harness_unavailable: closure_incomplete",
            "opencode backend run could not start (entity not found)",
            "pi backend was terminated by a signal",
            "opencode backend exited with status 1",
            "opencode run closed before subprocess dispatch",
            "pi assistant stopped with reason \"aborted\"",
        ] {
            assert!(
                !is_chunk_failure(&failed(ErrorClass::Permanent, setup_failure)),
                "{setup_failure}"
            );
        }
        assert!(!is_chunk_failure(&HistorySummarizerDriveError::Producer(
            HistorySummarizerProducerError::TimedOut
        )));
    }

    /// Shared reattach-test prologue: fire the trigger, mark the producer
    /// started ("producer-session"/"run-1" on pi), and commit the awaiting
    /// history_summarizer state for session "ses".
    fn seed_awaiting_history_summarizer(store: &MemoryStore) {
        let fired = match fire(
            &HistorySummarizerDurableState::default(),
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::new(1),
            1,
        )
        .unwrap()
        {
            FireOutcome::Fired(state) => state,
            FireOutcome::Busy(_) => unreachable!(),
        };
        let mut awaiting = producer_started(
            &fired,
            "producer-session".into(),
            "run-1".into(),
            "pi".into(),
        )
        .unwrap();
        awaiting.retry_key = Some(retry_key(&["prov/model-a".to_string()], 8_000));
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(awaiting),
                &test_selected_identity_delta(),
            )
            .unwrap();
    }

    use std::collections::VecDeque;

    use crate::history_summarizer_producer::HistorySummarizerSendOutcome;
    use cache_stability::CoreState;
    use memory_store::{ModuleMeta, StoredHistorySegment};
    use storage::{Isolation, StorageBackend, StorageDescriptor};

    fn store(dir: &std::path::Path) -> MemoryStore {
        MemoryStore::open(&StorageDescriptor {
            module_id: "eidnara-test".to_string(),
            storage_namespace: "memory".to_string(),
            isolation: Isolation::Module,
            backend: StorageBackend::Sqlite {
                path: dir.join("store.db").to_string_lossy().to_string(),
            },
        })
        .unwrap()
    }

    fn empty_boundary_dates() -> &'static BTreeMap<String, String> {
        static EMPTY: std::sync::OnceLock<BTreeMap<String, String>> = std::sync::OnceLock::new();
        EMPTY.get_or_init(BTreeMap::new)
    }

    #[test]
    fn the_claims_diagnostic_line_has_one_fixed_shape() {
        assert_eq!(
            claims_diagnostic(
                "ses",
                &ClaimsOutcome::Accepted {
                    kept: 3,
                    dropped: 1,
                    anchor_missing: 2
                },
                "prov/model-a"
            ),
            "daemon: history_summarizer claims session=ses outcome=accepted kept=3 dropped=1 anchor_missing=2 failure=- model=prov/model-a"
        );
        assert_eq!(
            claims_diagnostic(
                "ses",
                &ClaimsOutcome::Rejected {
                    failure:
                        crate::history_summarizer_citations::ExtractionFailure::MalformedClaims
                },
                "-"
            ),
            "daemon: history_summarizer claims session=ses outcome=rejected kept=0 dropped=0 anchor_missing=0 failure=malformed_claims model=-"
        );
        assert_eq!(
            claims_diagnostic("ses", &ClaimsOutcome::NotRequested, "m"),
            "daemon: history_summarizer claims session=ses outcome=not_requested kept=0 dropped=0 anchor_missing=0 failure=- model=m"
        );
    }

    fn comp(seq: i64, start: i64, end: i64, end_id: &str, p1: &str) -> StoredHistorySegment {
        StoredHistorySegment {
            sequence: seq,
            start_message: start,
            end_message: end,
            end_message_id: format!("{end_id}#0"),
            title: format!("C{seq}"),
            content: p1.to_string(),
            p1: Some(p1.to_string()),
            importance: 50,
            ..Default::default()
        }
    }

    #[test]
    fn stored_history_segment_legacy_flag_tracks_p1_presence() {
        let tiered = ValidatedHistorySegment {
            sequence: 1,
            start_message: 1,
            end_message: 2,
            start_message_id: "m1#0".into(),
            end_message_id: "m2#0".into(),
            title: "tiered".into(),
            content: "full".into(),
            p1: Some("full".into()),
            p2: Some("short".into()),
            p3: Some("brief".into()),
            p4: Some("".into()),
            importance: None,
            episode_type: None,
            claims: Vec::new(),
        };
        let flat = ValidatedHistorySegment {
            p1: None,
            p2: None,
            p3: None,
            p4: None,
            ..tiered.clone()
        };

        assert_eq!(
            to_stored_history_segment(&tiered, 1, empty_boundary_dates()).legacy,
            0
        );
        assert_eq!(
            to_stored_history_segment(&flat, 1, empty_boundary_dates()).legacy,
            1
        );
    }

    /// The validator accepts any `\d+` importance; an out-of-range value is
    /// clamped to the documented 1..=100 before it narrows to `i32`, so a
    /// value past `i32::MAX` cannot wrap negative and read as importance 1.
    #[test]
    fn stored_history_segment_importance_is_clamped_before_narrowing() {
        let base = ValidatedHistorySegment {
            sequence: 1,
            start_message: 1,
            end_message: 2,
            start_message_id: "m1#0".into(),
            end_message_id: "m2#0".into(),
            title: "t".into(),
            content: "c".into(),
            p1: Some("c".into()),
            p2: None,
            p3: None,
            p4: None,
            importance: None,
            episode_type: None,
            claims: Vec::new(),
        };
        for (raw, stored) in [
            (Some(4_294_967_295), 100),
            (Some(u64::MAX), 100),
            (Some(0), 1),
            (Some(60), 60),
            (None, 50),
        ] {
            let history_segment = ValidatedHistorySegment {
                importance: raw,
                ..base.clone()
            };
            assert_eq!(
                to_stored_history_segment(&history_segment, 1, empty_boundary_dates()).importance,
                stored,
                "importance {raw:?}"
            );
        }
    }

    fn flat_history_summarizer_xml(content: &str) -> String {
        format!(
            r#"<output>
<history_segments>
<history_segment start="2" end="3" title="flat">{content}</history_segment>
</history_segments>
<meta><messages_processed>2-3</messages_processed><unprocessed_from>4</unprocessed_from></meta>
</output>"#
        )
    }

    fn history_summarizer_xml(p1: &str) -> String {
        format!(
            r#"<output>
<history_segments>
<history_segment start="2" end="3" title="second arc" episode_type="feature" importance="60">
<p1>{p1}</p1>
<p2>second arc short</p2>
<p3>second arc</p3>
<p4 />
</history_segment>
</history_segments>
<meta><messages_processed>2-3</messages_processed><unprocessed_from>4</unprocessed_from></meta>
</output>"#
        )
    }

    fn history_summarizer_chunk() -> HistorySummarizerChunk {
        use crate::history_summarizer_validate::ChunkLine;
        HistorySummarizerChunk {
            aliases: Default::default(),
            start_index: 2,
            end_index: 4,
            lines: vec![
                ChunkLine {
                    ordinal: 2,
                    message_id: "m2#0".into(),
                    anchorable: true,
                },
                ChunkLine {
                    ordinal: 3,
                    message_id: "m3#0".into(),
                    anchorable: true,
                },
                ChunkLine {
                    ordinal: 4,
                    message_id: "m4#0".into(),
                    anchorable: true,
                },
            ],
            present_ordinals: vec![1, 2, 3, 4],
            tool_only_ranges: vec![],
            tool_only_ordinals: vec![],
            completed_tool_arcs: vec![],
        }
    }

    fn prior_ranges() -> Vec<StoredHistorySegmentRange> {
        vec![StoredHistorySegmentRange {
            start_message: 1,
            end_message: 1,
        }]
    }

    fn validate_options() -> ValidateOptions {
        ValidateOptions {
            sequence_offset: 1,
            in_emergency: true,
            memory_enabled: true,
            auto_promote: true,
            user_memory_collection_enabled: false,
            force_keep_last_history_segment: false,
        }
    }

    fn seed_prior_history_segment(store: &MemoryStore) {
        store
            .replace_history_segments("ses", &[comp(1, 1, 1, "m1", "C1 summary")])
            .unwrap();
    }

    #[test]
    fn a_recorded_failure_detail_is_cut_at_a_character_boundary_within_its_raw_bound() {
        let raw_bound = memory_store::MAX_RAW_SUMMARIZER_DETAIL_BYTES;
        let detail = format!("{}\u{e9}tail", "a".repeat(raw_bound - 1));
        let bounded = bounded_detail(&detail);
        assert_eq!(bounded, "a".repeat(raw_bound - 1));
        let short = "a short detail";
        assert_eq!(bounded_detail(short), short);
        let current = HistorySummarizerDurableState::default();
        let next = retain_backoff(&current, 5, Some(detail.clone()));
        assert_eq!(next.last_failure.as_deref(), Some(bounded.as_str()));
        let abandoned =
            abandon_with_detail(&current, 5, Some(detail), AbandonClass::ProducerFailed);
        assert_eq!(abandoned.last_failure.as_deref(), Some(bounded.as_str()));
    }

    fn test_selected_range_identities() -> Vec<HistorySummarizerSelectedMessageIdentity> {
        ["m2", "m3"]
            .into_iter()
            .map(|mid| HistorySummarizerSelectedMessageIdentity {
                mid: mid.to_string(),
                block_identities: vec![memory_store::BlockIdentity {
                    kind_tag: "text".to_string(),
                    byte_fingerprint: format!("{mid}-content-a"),
                    ..Default::default()
                }],
            })
            .collect()
    }

    fn test_meta_with_history_summarizer(
        history_summarizer: HistorySummarizerDurableState,
    ) -> ModuleMeta {
        ModuleMeta {
            history_summarizer,
            ..Default::default()
        }
    }

    fn test_selected_identity_delta() -> memory_store::BlockIdentityDelta {
        memory_store::BlockIdentityDelta {
            upserts: test_selected_range_identities()
                .into_iter()
                .map(|selected| (selected.mid, selected.block_identities))
                .collect(),
            ..Default::default()
        }
    }

    fn seed_test_selected_range_identities(store: &MemoryStore) {
        store.upsert_block_identities_for_test(
            "ses",
            test_selected_range_identities()
                .into_iter()
                .map(|selected| (selected.mid, selected.block_identities)),
        );
    }

    #[derive(Default)]
    struct ScriptedProducer {
        starts: VecDeque<Result<RunHandle, HistorySummarizerProducerError>>,
        outputs: VecDeque<Result<ProducerOutput, HistorySummarizerProducerError>>,
        statuses: VecDeque<Result<RunState, HistorySummarizerProducerError>>,
        cancel_results: VecDeque<Result<(), HistorySummarizerProducerError>>,
        close_results: VecDeque<Result<(), HistorySummarizerProducerError>>,
        observed_starts: Vec<(String, String)>,
        observed_sessions: Vec<String>,
        observed_systems: Vec<String>,
        await_run_ids: Vec<String>,
        cancels: Vec<String>,
        purges: Vec<String>,
        attempt_closes: usize,
        closes: usize,
        connection_closed: bool,
        on_start: Option<Box<dyn FnOnce() + Send>>,
        on_await_output: VecDeque<Option<Box<dyn FnOnce() + Send>>>,
        on_close_attempt: Option<Box<dyn FnOnce() + Send>>,
        on_close: Option<Box<dyn FnOnce() + Send>>,
    }

    impl ScriptedProducer {
        fn with_close_hook(mut self, hook: impl FnOnce() + Send + 'static) -> Self {
            self.on_close = Some(Box::new(hook));
            self
        }

        fn with_start(mut self, result: Result<RunHandle, HistorySummarizerProducerError>) -> Self {
            self.starts.push_back(result);
            self
        }

        fn with_output(
            mut self,
            result: Result<ProducerOutput, HistorySummarizerProducerError>,
        ) -> Self {
            self.outputs.push_back(result);
            self
        }

        fn with_status(mut self, result: Result<RunState, HistorySummarizerProducerError>) -> Self {
            self.statuses.push_back(result);
            self
        }

        fn with_cancel_result(
            mut self,
            result: Result<(), HistorySummarizerProducerError>,
        ) -> Self {
            self.cancel_results.push_back(result);
            self
        }

        fn with_close_result(mut self, result: Result<(), HistorySummarizerProducerError>) -> Self {
            self.close_results.push_back(result);
            self
        }

        /// Runs `hook` at the `await_output` call matching this hook's position; pass
        /// `with_await_output_passthrough` for calls before it.
        fn with_await_output_hook(mut self, hook: impl FnOnce() + Send + 'static) -> Self {
            self.on_await_output.push_back(Some(Box::new(hook)));
            self
        }

        fn with_await_output_passthrough(mut self) -> Self {
            self.on_await_output.push_back(None);
            self
        }
    }

    #[async_trait::async_trait]
    impl HistorySummarizerProducerDriver for ScriptedProducer {
        async fn bind_session(
            &mut self,
            session_id: &str,
        ) -> Result<(), HistorySummarizerProducerError> {
            self.observed_sessions.push(session_id.to_string());
            Ok(())
        }

        async fn start(
            &mut self,
            session_id: &str,
            system: &str,
            _prompt: &str,
            model: &str,
        ) -> Result<RunHandle, HistorySummarizerProducerError> {
            if self.connection_closed {
                return Err(HistorySummarizerProducerError::tagged_call(
                    "connection_closed",
                    "managed producer connection is closed",
                    ErrorClass::Permanent,
                    None,
                ));
            }
            self.observed_sessions.push(session_id.to_string());
            self.observed_systems.push(system.to_string());
            self.observed_starts
                .push((session_id.to_string(), model.to_string()));
            if let Some(hook) = self.on_start.take() {
                hook();
            }
            self.starts
                .pop_front()
                .expect("scripted start result available")
        }

        async fn await_output(
            &mut self,
            run_id: &str,
        ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
            self.await_run_ids.push(run_id.to_string());
            if let Some(Some(hook)) = self.on_await_output.pop_front() {
                hook();
            }
            self.outputs
                .pop_front()
                .expect("scripted output result available")
        }

        async fn status(
            &mut self,
            _run_id: &str,
        ) -> Result<RunState, HistorySummarizerProducerError> {
            self.statuses
                .pop_front()
                .expect("scripted status result available")
        }

        async fn cancel(&mut self, run_id: &str) -> Result<(), HistorySummarizerProducerError> {
            self.cancels.push(run_id.to_string());
            self.cancel_results.pop_front().unwrap_or(Ok(()))
        }

        async fn purge_session(
            &mut self,
            session_id: &str,
        ) -> Result<(), HistorySummarizerProducerError> {
            self.purges.push(session_id.to_string());
            Ok(())
        }

        async fn close_attempt(&mut self) -> Result<(), HistorySummarizerProducerError> {
            if let Some(hook) = self.on_close_attempt.take() {
                hook();
            }
            self.attempt_closes += 1;
            self.close_results.pop_front().unwrap_or(Ok(()))
        }

        async fn close(&mut self) -> Result<(), HistorySummarizerProducerError> {
            if let Some(hook) = self.on_close.take() {
                hook();
            }
            self.closes += 1;
            self.connection_closed = true;
            self.close_results.pop_front().unwrap_or(Ok(()))
        }
    }

    fn run_handle(id: &str) -> RunHandle {
        RunHandle {
            run_id: id.to_string(),
        }
    }

    fn host_rejected_start(message: &str) -> HistorySummarizerProducerError {
        use crate::history_summarizer_producer::{
            HistorySummarizerCallFailure, HistorySummarizerSendOutcome,
        };
        HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::Terminal,
            "host.provider_unavailable",
            message,
        ))
    }

    fn producer_output(text: String) -> ProducerOutput {
        ProducerOutput {
            text,
            length_capped: false,
            model: None,
        }
    }

    #[test]
    fn full_lineage_hash_separates_keys_that_collided_at_32_bits() {
        let first = history_summarizer_producer_session_id("proj", "lineage-ZiDxmBSjhQbv", 2);
        let second = history_summarizer_producer_session_id("proj", "lineage-OPeZDtvlh9LD", 2);

        assert_ne!(first, second);
        let first_hash = first.split(':').nth(2).expect("hash segment");
        let second_hash = second.split(':').nth(2).expect("hash segment");
        assert_eq!(first_hash.len(), 16);
        assert_eq!(second_hash.len(), 16);
        assert_eq!(
            &first_hash[..8],
            &second_hash[..8],
            "the regression keys collided under the former 32-bit prefix"
        );
    }

    #[test]
    fn producer_session_ids_are_lineage_scoped_under_one_project() {
        let parent = history_summarizer_producer_session_id("proj", "84b85b9f", 2);
        let subagent =
            history_summarizer_producer_session_id("proj", "84b85b9f\u{241F}a063e\u{241F}0", 2);
        assert_ne!(parent, subagent);
        assert!(parent.starts_with("eidnara-history_summarizer:"));
        assert!(subagent.starts_with("eidnara-history_summarizer:"));
        assert!(subagent.is_ascii());
        assert_ne!(
            parent,
            history_summarizer_producer_session_id("proj", "84b85b9f", 3)
        );
    }

    fn fire_request<'a>(
        store: &'a MemoryStore,
        prompt: &'a str,
        models: &'a [String],
        chunk: &'a HistorySummarizerChunk,
        prior: &'a [StoredHistorySegmentRange],
    ) -> HistorySummarizerFireRequest<'a> {
        seed_test_selected_range_identities(store);
        let history_segment_set_generation = store
            .load_history_summarizer_assembly_snapshot("ses", 6)
            .unwrap()
            .history_segment_set_generation;
        HistorySummarizerFireRequest {
            store,
            presented_token_budget: 8_000,
            configured_token_budget: 8_000,
            harness: "pi",
            session_id: "ses",
            project_path: "git:proj",
            project_slug: "proj",
            system: "role guidance",
            prompt,
            model_chain: models,
            from_ordinal: 2,
            to_ordinal: 4,
            chunk_fingerprint: "fp",
            selected_range_identities: test_selected_range_identities(),
            expected_revert_epoch: 0,
            history_segment_set_generation,
            observed_chunk_fingerprint: "fp",
            validation_chunk: chunk,
            boundary_dates: empty_boundary_dates(),
            prior_history_segments: prior,
            validate_options: validate_options(),
            now_ms: 123,
            failure_backoff_at_ms: 999,
            completion_now_ms: || 123,
            publication_fence: None,
            retired: None,
            cancelled: None,
            memory_reviewer_handoff: None,
            producer_started: None,
            summarizer_run: None,
            usage_scope: None,
            trigger: Default::default(),
            provider_timeouts: Default::default(),
            host_runs: None,
        }
    }

    fn reattach_request<'a>(
        store: &'a MemoryStore,
        chunk: &'a HistorySummarizerChunk,
        prior: &'a [StoredHistorySegmentRange],
    ) -> HistorySummarizerReattachRequest<'a> {
        HistorySummarizerReattachRequest {
            store,
            session_id: "ses",
            project_path: "git:proj",
            observed_chunk_fingerprint: "fp",
            validation_chunk: chunk,
            boundary_dates: empty_boundary_dates(),
            prior_history_segments: prior,
            validate_options: validate_options(),
            publication_floor_ordinal: 4,
            now_ms: 123,
            failure_backoff_at_ms: 999,
            completion_now_ms: || 123,
            publication_fence: None,
            memory_reviewer_handoff: None,
            cancelled: None,
            summarizer_run: None,
            host_runs: None,
        }
    }

    fn publishing_state() -> HistorySummarizerDurableState {
        HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Publishing,
            firing_seq: 3,
            chunk_range: Some(HistorySummarizerChunkRange {
                from_ordinal: 2,
                to_ordinal: 4,
            }),
            chunk_fingerprint: "fp".into(),
            selected_range_identities: test_selected_range_identities(),
            withdrawn_selected_mid: None,
            presented_token_budget: None,
            retry_key: None,
            producer_session_id: Some("producer-session".into()),
            producer_run_id: Some("run-3".into()),
            producer_harness: None,
            fired_at_ms: Some(10),
            expected_revert_epoch: 0,
            history_segment_set_generation: HistorySegmentSetGeneration::default(),
            failure_backoff_at_ms: None,
            source_retry_at_ms: None,
            last_failure: None,
            last_no_fire: None,
            consecutive_publish_failures: 0,
            consecutive_refusals: 0,
            chunk_retry: None,
            memory_reviewer_nonadmission: Default::default(),
            memory_reviewer_reservation: None,
            recent_firings: Vec::new(),
            counters: Default::default(),
            pending_eligibility: None,
            last_abandon: None,
            model_failures: None,
        }
    }

    /// Every non-in-flight field a constructor keeps: the timeline, the counters, the pending eligibility, the nonadmission facts, and the model failures.
    fn carried_set(
        state: &HistorySummarizerDurableState,
    ) -> (
        Vec<memory_store::summarizer_timeline::RecentFiring>,
        memory_store::summarizer_timeline::FiringCounters,
        Option<memory_store::summarizer_timeline::PendingEligibility>,
        memory_store::MemoryReviewerNonadmission,
        Option<ModelFailures>,
    ) {
        (
            state.recent_firings.clone(),
            state.counters,
            state.pending_eligibility.clone(),
            state.memory_reviewer_nonadmission,
            state.model_failures.clone(),
        )
    }

    /// The failures of a firing under the chain `models`, the first of which failed for each of `causes`.
    fn failed_models(models: &[&str], causes: &[ModelFailureCause]) -> ModelFailures {
        let chain: Vec<String> = models.iter().map(|model| model.to_string()).collect();
        ModelFailures {
            model_chain_digest: model_chain_digest(&chain),
            models: chain
                .iter()
                .zip(causes)
                .map(|(model, cause)| ModelFailure::new(model, *cause))
                .collect(),
            runs: 1,
            unexplained: causes.contains(&ModelFailureCause::Unknown),
        }
    }

    /// A Publishing firing whose carried set and in-flight fields are all non-default; its reservation belongs to an earlier firing, so publication accepts it without an activation.
    fn carried_publishing_state() -> HistorySummarizerDurableState {
        let mut state = HistorySummarizerDurableState {
            failure_backoff_at_ms: Some(5),
            last_failure: Some("earlier".into()),
            last_no_fire: Some("backoff".into()),
            consecutive_publish_failures: 2,
            consecutive_refusals: 0,
            memory_reviewer_nonadmission: memory_store::MemoryReviewerNonadmission {
                count: 4,
                latest: None,
            },
            memory_reviewer_reservation: Some(memory_store::MemoryReviewerReservation {
                firing_seq: 2,
                causal_identity: "c".repeat(64),
                candidate_id: "candidate".into(),
                payload_digest: "d".repeat(64),
                kernel_incarnation: "k".repeat(64),
                queue_deadline_ms: i64::MAX,
            }),
            model_failures: Some(failed_models(
                &["openai/model-a"],
                &[ModelFailureCause::CredentialRefused],
            )),
            ..publishing_state()
        };
        state.record_fire(FiringTrigger::default(), 10, None);
        state.counters.invalidated = 3;
        state.pending_eligibility = Some(memory_store::summarizer_timeline::PendingEligibility {
            eligible_at_ms: 9,
            no_fire: None,
        });
        state
    }

    #[test]
    fn every_reset_fire_and_abandon_constructor_keeps_the_carried_set() {
        let seed = carried_publishing_state();
        let expected = carried_set(&seed);
        let entry_outcome = |state: &HistorySummarizerDurableState| {
            state
                .recent_firings
                .iter()
                .find(|entry| entry.firing_seq == seed.firing_seq)
                .and_then(|entry| entry.outcome)
        };
        let abandoned = |class| Some(FiringOutcome::Abandoned { class });
        let dir = tempfile::tempdir().unwrap();
        let db = store(dir.path());
        let seeded = |state: &HistorySummarizerDurableState| {
            let current = db.load("ses").unwrap().row_version;
            db.commit_with_block_identities_for_test(
                "ses",
                current,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(state.clone()),
                &test_selected_identity_delta(),
            )
            .unwrap()
        };
        let stored = || db.load("ses").unwrap().meta.history_summarizer;
        let predicate = publish_predicate(&seed).unwrap();

        // Each row: constructor, resulting state, consecutive publish failures, whether the reservation is kept, the entry's outcome.
        let mut rows: Vec<(&str, HistorySummarizerDurableState, u32, bool, _)> = vec![
            (
                "cleared_of_in_flight_firing",
                seed.cleared_of_in_flight_firing(),
                0,
                false,
                None,
            ),
            ("tx_committed", tx_committed(&seed).unwrap(), 0, false, None),
            (
                "abandon",
                abandon(&seed, 1, AbandonClass::Restarted),
                2,
                true,
                abandoned(AbandonClass::Restarted),
            ),
            (
                "abandon_with_detail",
                abandon_with_detail(&seed, 1, None, AbandonClass::ProducerFailed),
                2,
                true,
                abandoned(AbandonClass::ProducerFailed),
            ),
            (
                "retain_with_detail",
                retain_with_detail(&seed, 1, None),
                3,
                true,
                None,
            ),
        ];
        let idle = seed.cleared_of_in_flight_firing();
        let FireOutcome::Fired(fired) = fire(
            &HistorySummarizerDurableState {
                consecutive_publish_failures: 2,
                consecutive_refusals: 0,
                memory_reviewer_reservation: seed.memory_reviewer_reservation.clone(),
                ..idle
            },
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::default(),
            20,
        )
        .unwrap() else {
            unreachable!("an idle state fires")
        };
        rows.push(("fire", fired, 2, false, None));
        seeded(&seed);
        db.abandon_history_summarizer_run_if_matching_with_publish_failure(
            "ses",
            &predicate,
            Some(1),
            None,
            PublishEnd::Refused,
            AbandonClass::Invalidated,
        )
        .unwrap()
        .unwrap();
        rows.push((
            "store abandon",
            stored(),
            3,
            true,
            abandoned(AbandonClass::Invalidated),
        ));
        let row_version = seeded(&seed);
        db.publish_history_summarizer_chunk(memory_store::HistorySummarizerPublishRequest {
            session_id: "ses",
            expected_row_version: Some(row_version),
            expected_revert_epoch: 0,
            predicate: &predicate,
            project_path: "git:proj",
            history_segments: &[],
            events: &[],
            primer_candidates: &[],
            user_memory_candidates: &[],
            publication_floor_ordinal: 4,
            memory_reviewer_nonadmission: None,
            memory_reviewer_activation: None,
            published_at_ms: 30,
        })
        .unwrap();
        rows.push((
            "publish",
            stored(),
            0,
            false,
            Some(FiringOutcome::Published { sequence: None }),
        ));
        let row_version = seeded(&seed);
        db.reset_session_for_recomp("ses", Some(row_version))
            .unwrap();
        rows.push(("reset_session_for_recomp", stored(), 0, false, None));

        for (name, next, publish_failures, keeps_reservation, outcome) in rows {
            let (firings, counters, pending, nonadmission, failures) = carried_set(&next);
            assert_eq!(firings.len(), 1, "{name}");
            assert_eq!(firings[0].fired_at_ms, expected.0[0].fired_at_ms, "{name}");
            assert_eq!(entry_outcome(&next), outcome, "{name}");
            assert_eq!(counters.firings, expected.1.firings, "{name}");
            assert_eq!(
                counters.invalidated,
                expected.1.invalidated + u64::from(outcome == abandoned(AbandonClass::Invalidated)),
                "{name}"
            );
            assert_eq!(counters.published, u64::from(name == "publish"), "{name}");
            assert_eq!(pending, expected.2, "{name}");
            assert_eq!(nonadmission, expected.3, "{name}");
            assert_eq!(failures, expected.4, "{name}");
            assert_eq!(
                next.consecutive_publish_failures, publish_failures,
                "{name}"
            );
            assert_eq!(
                next.memory_reviewer_reservation.is_some(),
                keeps_reservation,
                "{name}"
            );
        }
    }

    #[test]
    fn an_in_flight_persist_keeps_what_other_writers_stored_on_earlier_entries() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let mut earlier = HistorySummarizerDurableState {
            firing_seq: 1,
            ..Default::default()
        };
        earlier.record_fire(FiringTrigger::default(), 1, None);
        earlier.record_outcome(FiringOutcome::Published { sequence: Some(1) });
        let FireOutcome::Fired(mut in_flight) = fire(
            &earlier,
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::default(),
            5,
        )
        .unwrap() else {
            unreachable!("an idle state fires")
        };
        in_flight.record_fire(FiringTrigger::default(), 5, None);
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(in_flight.clone()),
                &test_selected_identity_delta(),
            )
            .unwrap();
        // A transform pass stamps the earlier firing's activation while the firing runs.
        let loaded = store.load("ses").unwrap();
        let mut stamped = loaded.meta.clone();
        stamped.history_summarizer.record_activation(0, 1, 7, false);
        store
            .commit("ses", loaded.row_version, &loaded.core, &stamped)
            .unwrap();

        let mut awaiting =
            producer_started(&in_flight, "session".into(), "run".into(), "pi".into()).unwrap();
        awaiting.current_firing_mut().producer_started_at_ms = Some(8);
        persist_history_summarizer_state(&store, "ses", awaiting).unwrap();

        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.recent_firings[0].activated_at_ms, Some(7));
        assert_eq!(state.recent_firings[1].producer_started_at_ms, Some(8));
    }

    /// A transform pass withdraws a selected message while the firing awaits the model; the
    /// firing's later transitions, built from its earlier snapshot, must not erase the
    /// withdrawal before the publication fence reads it. A new firing starts without one.
    #[test]
    fn an_in_flight_persist_keeps_a_withdrawal_another_writer_recorded() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let FireOutcome::Fired(fired) = fire(
            &HistorySummarizerDurableState::default(),
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::default(),
            5,
        )
        .unwrap() else {
            unreachable!("an idle state fires")
        };
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(fired.clone()),
                &test_selected_identity_delta(),
            )
            .unwrap();
        // The pass's window omits a selected message while the firing runs.
        let loaded = store.load("ses").unwrap();
        let mut withdrawn = loaded.meta.clone();
        withdrawn.history_summarizer.withdrawn_selected_mid = Some("m3".to_string());
        store
            .commit("ses", loaded.row_version, &loaded.core, &withdrawn)
            .unwrap();

        let awaiting =
            producer_started(&fired, "session".into(), "run".into(), "pi".into()).unwrap();
        assert_eq!(awaiting.withdrawn_selected_mid, None);
        persist_history_summarizer_state(&store, "ses", awaiting).unwrap();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::AwaitingProducer);
        assert_eq!(state.withdrawn_selected_mid.as_deref(), Some("m3"));

        let idle = abandon_with_detail(&state, 0, None, AbandonClass::ProducerFailed);
        persist_history_summarizer_state(&store, "ses", idle).unwrap();
        let FireOutcome::Fired(refired) = fire(
            &store.load("ses").unwrap().meta.history_summarizer,
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::default(),
            9,
        )
        .unwrap() else {
            unreachable!("an idle state fires")
        };
        persist_history_summarizer_state(&store, "ses", refired).unwrap();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.firing_seq, 2);
        assert_eq!(state.withdrawn_selected_mid, None);
    }

    /// A transform pass that re-adopts a chunk's message clears its retry count while the firing awaits the model; the firing's abandonment, built from its earlier snapshot, must not restore the count.
    #[test]
    fn an_in_flight_abandonment_keeps_a_retry_count_another_writer_cleared() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let idle = HistorySummarizerDurableState {
            chunk_retry: Some(HistorySummarizerChunkRetry {
                chunk_start: 2,
                chunk_end: 4,
                chunk_head: None,
                failures: 7,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&["prov/model".to_string()]),
                token_budget: 8_000,
            }),
            ..Default::default()
        };
        let FireOutcome::Fired(fired) = fire(
            &idle,
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::default(),
            5,
        )
        .unwrap() else {
            unreachable!("an idle state fires")
        };
        let awaiting =
            producer_started(&fired, "session".into(), "run".into(), "pi".into()).unwrap();
        assert_eq!(awaiting.chunk_retry, idle.chunk_retry);
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(awaiting.clone()),
                &test_selected_identity_delta(),
            )
            .unwrap();
        // The pass re-adopts a message in the chunk while the model runs.
        let loaded = store.load("ses").unwrap();
        let mut cleared = loaded.meta.clone();
        cleared.history_summarizer.chunk_retry = None;
        store
            .commit("ses", loaded.row_version, &loaded.core, &cleared)
            .unwrap();

        persist_history_summarizer_state(
            &store,
            "ses",
            abandon_with_detail(&awaiting, 60, None, AbandonClass::ProducerFailed),
        )
        .unwrap();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.chunk_retry, None, "{state:?}");
        assert_eq!(
            record_chunk_failure(&state, 2, 4, &["prov/model".to_string()], 8_000).chunk_retry,
            Some(HistorySummarizerChunkRetry {
                chunk_start: 2,
                chunk_end: 4,
                chunk_head: None,
                failures: 1,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&["prov/model".to_string()]),
                token_budget: 8_000,
            }),
            "the revised bytes start their own count"
        );
    }

    #[test]
    fn every_recorded_no_fire_text_has_a_closed_reason() {
        for (text, reason) in [
            ("busy", NoFireReason::Busy),
            ("reattaching", NoFireReason::Busy),
            ("recovering", NoFireReason::Busy),
            ("pending_rewrite", NoFireReason::PendingRewrite),
            ("trigger_false{eligible~3k}", NoFireReason::TriggerFalse),
            ("no_models", NoFireReason::NoModels),
            ("eidnara_off", NoFireReason::Other),
            ("compaction_off", NoFireReason::Other),
            ("config_unread", NoFireReason::Other),
            ("missing_boundary", NoFireReason::MissingBoundary),
            ("backoff", NoFireReason::Backoff),
            ("assemble:EmptyChunk", NoFireReason::AssembleNoFire),
            ("assemble_failed:io", NoFireReason::AssembleFailed),
            (
                "continued_ordinal_offset_missing",
                NoFireReason::ContinuedOrdinalOffsetMissing,
            ),
            ("state_load_failed:x", NoFireReason::Other),
            ("reconcile_pending", NoFireReason::Other),
        ] {
            let no_fire = classify_no_fire(text);
            assert_eq!(no_fire.reason, reason, "{text}");
            assert_eq!(no_fire.detail, text);
        }
    }

    static TICK_MS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1_000);

    fn ticking_clock() -> i64 {
        TICK_MS.fetch_add(10, std::sync::atomic::Ordering::SeqCst)
    }

    /// The connection is lost behind the start's first send, and the cancel comes before the second one goes out over a new
    /// connection. The first can have begun a run, so the second is sent all the same, and its run is cancelled once.
    #[tokio::test]
    async fn a_start_that_is_sent_again_is_cancelled_once() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let cancelled = CancellationToken::new();
        let (mut producer, asked) =
            crate::history_summarizer_producer::tests::a_producer_that_sends_its_start_again(
                cancelled.clone(),
            )
            .await;
        let mut request = fire_request(&store, "prompt", &models, &chunk, &prior);
        request.cancelled = Some(&cancelled);

        let ended = run_history_summarizer_firing(&mut producer, request).await;

        assert!(
            matches!(ended, Err(HistorySummarizerDriveError::Cancelled)),
            "{ended:?}"
        );
        assert_eq!(
            asked(),
            [
                vec!["session.send no run"],
                vec!["session.send no run", "run.cancel run-2"]
            ]
        );
        // The row is the one from ahead of the start: the run that is cancelled was never written.
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Firing);
        assert_eq!(state.producer_run_id, None);
    }

    #[tokio::test]
    async fn two_model_attempts_leave_two_ordered_independently_ended_entries() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta.clone();
        meta.history_summarizer.pending_eligibility =
            Some(memory_store::summarizer_timeline::PendingEligibility {
                eligible_at_ms: 500,
                no_fire: Some(classify_no_fire("busy")),
            });
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-invalid")))
            .with_output(Ok(producer_output(flat_history_summarizer_xml("flat"))))
            .with_start(Ok(run_handle("run-valid")))
            .with_output(Ok(producer_output(history_summarizer_xml("summary"))));
        let mut request = fire_request(&store, "prompt", &models, &chunk, &prior);
        request.completion_now_ms = ticking_clock;

        run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap();

        let state = store.load("ses").unwrap().meta.history_summarizer;
        let [rejected, published] = state.recent_firings.as_slice() else {
            panic!("two entries, got {:?}", state.recent_firings);
        };
        assert_eq!(published.firing_seq, rejected.firing_seq + 1);
        assert_eq!(
            rejected.outcome,
            Some(FiringOutcome::Abandoned {
                class: AbandonClass::ValidationRejected
            })
        );
        assert!(matches!(
            published.outcome,
            Some(FiringOutcome::Published { .. })
        ));
        assert_eq!(rejected.eligible_at_ms, Some(500));
        assert_eq!(
            rejected.last_no_fire.as_ref().map(|no_fire| no_fire.reason),
            Some(memory_store::summarizer_timeline::NoFireReason::Busy)
        );
        for entry in [rejected, published] {
            let stamps = [
                entry.eligible_at_ms,
                entry.fired_at_ms,
                entry.producer_started_at_ms,
                entry.output_received_at_ms,
            ];
            assert!(stamps.iter().all(Option::is_some), "{entry:?}");
            assert!(
                stamps.windows(2).all(|pair| pair[0] <= pair[1]),
                "{entry:?}"
            );
        }
        assert_eq!(rejected.published_at_ms, None);
        assert!(published.published_at_ms > published.output_received_at_ms);
        assert!(published.fired_at_ms > rejected.output_received_at_ms);
        assert_eq!(state.counters.firings, 2);
        assert_eq!(state.counters.published, 1);
        assert_eq!(state.counters.validation_rejected, 1);
        assert_eq!(state.pending_eligibility, None);
    }

    #[tokio::test]
    async fn wired_history_summarizer_happy_path_sends_validates_and_publishes() {
        let dir = tempfile::tempdir().unwrap();
        let main_store = store(dir.path());
        seed_prior_history_segment(&main_store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let text = history_summarizer_xml("second arc full and exact");
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(text)));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&main_store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected completed outcome");
        };
        assert_eq!(success.model, "prov/model-a");
        let expected_session = history_summarizer_producer_session_id("proj", "ses", 1);
        assert_eq!(success.producer_session_id, expected_session);
        assert_eq!(producer.observed_starts.len(), 1);
        assert_eq!(producer.observed_starts[0].0, expected_session);
        assert_eq!(
            producer.observed_systems,
            vec!["role guidance".to_string()],
            "exactly ONE send carries the system prompt; a reattach path never re-sends \
             (system rides the run's durable input, re-drained not re-sent)"
        );
        assert_eq!(producer.await_run_ids, vec!["run-1"]);

        let loaded = main_store.load("ses").unwrap();
        assert_eq!(
            loaded.meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
        assert_eq!(loaded.meta.publication_floor_ordinal, Some(4));
        let comps = main_store.load_history_segments("ses").unwrap();
        assert_eq!(
            comps.len(),
            2,
            "prior C1 preserved and history_summarizer C2 appended"
        );
        let c2 = comps.last().unwrap();
        assert_eq!(c2.end_message_id, "m3#0");
        assert_eq!(c2.p1.as_deref(), Some("second arc full and exact"));
        assert_eq!(c2.created_at, 123);
    }

    /// Rejects a change of the sign, or a refusal, where a summary is published: the history alone shows it with `(`.
    #[tokio::test]
    async fn a_summary_that_copied_a_marker_is_published_with_its_words() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let (chunk, prior) = (history_summarizer_chunk(), prior_ranges());
        let models = vec!["prov/model-a".to_string()];
        let (title, body) = (
            "[retracted @51: lamp.hue]",
            "Read [corrected @47: lamp.hue = teal].\r## 31-40 · Paint",
        );
        let text = history_summarizer_xml(body)
            .replace("title=\"second arc\"", &format!("title=\"{title}\""));
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(text)));
        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await;
        assert!(
            matches!(outcome, Ok(HistorySummarizerDriveOutcome::Completed(_))),
            "{outcome:?}"
        );
        let rows = store.load_history_segments("ses").unwrap();
        let [_, published] = rows.as_slice() else {
            panic!("two rows: {rows:?}");
        };
        assert_eq!(published.title, title);
        assert_eq!(
            (published.content.as_str(), published.p1.as_deref()),
            (body, Some(body))
        );
    }

    #[tokio::test]
    async fn selected_range_identity_drift_during_await_rejects_without_cooldown() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let hook_store = std::sync::Arc::clone(&store);
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(history_summarizer_xml("stale summary"))))
            .with_await_output_hook(move || {
                hook_store.upsert_block_identities_for_test(
                    "ses",
                    [(
                        "m2".to_string(),
                        vec![memory_store::BlockIdentity {
                            kind_tag: "text".to_string(),
                            byte_fingerprint: "m2-content-b".to_string(),
                            ..Default::default()
                        }],
                    )],
                );
            });

        let error = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(
            error,
            HistorySummarizerDriveError::State(HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::FenceRejected { .. }
            ))
        ));
        let loaded = store.load("ses").unwrap();
        assert_eq!(
            loaded.meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
        assert_eq!(loaded.meta.history_summarizer.failure_backoff_at_ms, None);
        assert_eq!(loaded.meta.publication_floor_ordinal, None);
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    }

    /// Commits the session's row as a pass does, with nothing of the firing changed.
    fn commit_as_a_pass(store: &MemoryStore) {
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.tail_identity_re_adopt_count += 1;
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
    }

    /// Has `writer` commit ahead of each write of a firing's state on this thread for which `loses` says so, by the number of the attempt.
    fn write_ahead_of_the_firing(
        loses: impl Fn(u32) -> bool + 'static,
        writer: impl Fn() + 'static,
    ) -> std::rc::Rc<std::cell::Cell<u32>> {
        let attempts = std::rc::Rc::new(std::cell::Cell::new(0));
        let counted = std::rc::Rc::clone(&attempts);
        BEFORE_STATE_COMMIT.set(Some(Box::new(move || {
            counted.set(counted.get() + 1);
            if loses(counted.get()) {
                writer();
            }
        })));
        attempts
    }

    #[tokio::test]
    async fn a_pass_that_commits_ahead_of_each_state_write_costs_no_summary() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
        let passes = std::sync::Arc::clone(&store);
        // The first write of the firing has its one attempt. Every other one loses its first attempt and has its second.
        let attempts = write_ahead_of_the_firing(
            |attempt| attempt % 2 == 0,
            move || commit_as_a_pass(&passes),
        );

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await;
        BEFORE_STATE_COMMIT.set(None);

        assert!(
            matches!(outcome, Ok(HistorySummarizerDriveOutcome::Completed(_))),
            "{outcome:?}"
        );
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);
        let meta = store.load("ses").unwrap().meta;
        assert_eq!(meta.history_summarizer.state, HistorySummarizerPhase::Idle);
        // Firing, and AwaitingProducer, Validating and Publishing, each behind one pass whose own field stands.
        assert_eq!(attempts.get(), 7);
        assert_eq!(meta.tail_identity_re_adopt_count, 3);
    }

    fn lost_to_another_writer<T>(outcome: &Result<T, HistorySummarizerDriveError>) -> bool {
        matches!(
            outcome,
            Err(HistorySummarizerDriveError::State(
                HistorySummarizerStateError::Store(MemoryStoreError::CasConflict { .. })
            ))
        )
    }

    fn gave_way<T>(outcome: &Result<T, HistorySummarizerDriveError>) -> bool {
        matches!(
            outcome,
            Err(HistorySummarizerDriveError::State(
                HistorySummarizerStateError::GaveWay
            ))
        )
    }

    /// The pass can have taken a message away that the prompt holds. A fallback's first write goes by the same prompt.
    #[tokio::test]
    async fn a_pass_ahead_of_the_first_write_of_a_firing_ends_it_before_its_model_is_asked() {
        // The number of the lost attempt, behind the first model's firing and its end in the second row.
        for (lost, asked) in [(1, 0), (3, 1)] {
            let dir = tempfile::tempdir().unwrap();
            let store = std::sync::Arc::new(store(dir.path()));
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
            let mut producer = ScriptedProducer::default()
                .with_start(Err(HistorySummarizerProducerError::tagged_call(
                    "host.provider_error",
                    "model id does not exist",
                    ErrorClass::Permanent,
                    None,
                )))
                .with_start(Ok(run_handle("run-2")))
                .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
            let passes = std::sync::Arc::clone(&store);
            let attempts = write_ahead_of_the_firing(
                move |attempt| attempt == lost,
                move || commit_as_a_pass(&passes),
            );

            let outcome = run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await;
            BEFORE_STATE_COMMIT.set(None);

            assert!(gave_way(&outcome), "{outcome:?}");
            assert_eq!(attempts.get(), lost);
            assert_eq!(producer.observed_starts.len(), asked);
            assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(state.state, HistorySummarizerPhase::Idle);
            assert_eq!(state.firing_seq, u64::try_from(asked).unwrap());
        }
    }

    /// Whichever write of a started run fails for good, the run is cancelled by its own id, the producer is closed, and the error is the one of the state.
    #[tokio::test]
    async fn a_started_run_whose_state_cannot_be_written_is_cancelled_and_closed() {
        let failed = || -> Result<ProducerOutput, _> {
            Err(HistorySummarizerProducerError::tagged_call(
                "provider_error",
                "model gone",
                ErrorClass::Permanent,
                None,
            ))
        };
        let timed_out = || Err(HistorySummarizerProducerError::TimedOut);
        // The outputs that the run gives, the attempts that are not lost, and where the row stands behind them.
        for (outputs, written, stands) in [
            (vec![], 1, HistorySummarizerPhase::Firing),
            (vec![failed()], 2, HistorySummarizerPhase::AwaitingProducer),
            (
                vec![timed_out(), timed_out()],
                2,
                HistorySummarizerPhase::AwaitingProducer,
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = std::sync::Arc::new(store(dir.path()));
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_cancel_result(Err(HistorySummarizerProducerError::TimedOut));
            producer.outputs = outputs.into();
            let passes = std::sync::Arc::clone(&store);
            let attempts = write_ahead_of_the_firing(
                move |attempt| attempt > written,
                move || commit_as_a_pass(&passes),
            );

            let outcome = run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await;
            BEFORE_STATE_COMMIT.set(None);

            assert!(lost_to_another_writer(&outcome), "{stands:?}: {outcome:?}");
            assert_eq!(attempts.get(), written + MAX_CAS_RETRIES + 1);
            assert_eq!(producer.cancels, ["run-1"], "{stands:?}");
            assert_eq!(producer.closes, 1, "{stands:?}");
            assert_eq!(producer.observed_starts.len(), 1);
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(state.state, stands);
        }

        // The run of an earlier daemon, taken up again.
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_awaiting_history_summarizer(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let mut producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Active))
            .with_output(failed());
        let passes = std::sync::Arc::clone(&store);
        write_ahead_of_the_firing(|_| true, move || commit_as_a_pass(&passes));
        let outcome = reattach_history_summarizer_producer(
            &mut producer,
            reattach_request(&store, &chunk, &prior),
        )
        .await;
        BEFORE_STATE_COMMIT.set(None);
        assert!(lost_to_another_writer(&outcome), "{outcome:?}");
        assert_eq!(producer.cancels, ["run-1"]);
        assert_eq!(producer.closes, 1);
    }

    /// Two passes commit behind each other. The next try goes by the row that the second one left, and not by the one that the failed try met.
    #[test]
    fn a_try_behind_a_lost_write_goes_by_the_version_that_was_read_last() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(publishing_state()),
                &test_selected_identity_delta(),
            )
            .unwrap();
        let version = || store.load("ses").unwrap().row_version;
        let first = version();
        let mut tried = Vec::new();
        write_behind_passes(&store, "ses", 3, first, |row_version| {
            tried.push(row_version);
            if tried.len() > 1 {
                return Ok(());
            }
            commit_as_a_pass(&store);
            let found = version().unwrap();
            commit_as_a_pass(&store);
            Err(HistorySummarizerPublishError::CasConflict {
                expected: row_version,
                found,
                reason: None,
            })
        })
        .unwrap();
        assert_eq!(tried, [first, version()]);
    }

    /// The phase that the row stands in, with the failures and the overruns that it counts.
    type PhaseAndCounts = (HistorySummarizerPhase, Option<(u32, u32)>);

    fn phase_and_counts(store: &MemoryStore) -> PhaseAndCounts {
        let state = store.load("ses").unwrap().meta.history_summarizer;
        let counts = state
            .chunk_retry
            .map(|retry| (retry.failures, retry.overruns));
        (state.state, counts)
    }

    /// `producer`, and what [`phase_and_counts`] says when it is closed, which a stop of the daemon can cut off.
    fn counts_at_close(
        producer: ScriptedProducer,
        store: &std::sync::Arc<MemoryStore>,
    ) -> (
        ScriptedProducer,
        std::sync::Arc<std::sync::Mutex<Option<PhaseAndCounts>>>,
    ) {
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let (store, seen_by_hook) = (std::sync::Arc::clone(store), std::sync::Arc::clone(&seen));
        let producer = producer.with_close_hook(move || {
            *seen_by_hook.lock().unwrap() = Some(phase_and_counts(&store));
        });
        (producer, seen)
    }

    type RunEnds = Vec<Result<ProducerOutput, HistorySummarizerProducerError>>;
    type EndAndCounts = (fn() -> RunEnds, (u32, u32));

    fn timed_out_twice() -> RunEnds {
        vec![
            Err(HistorySummarizerProducerError::TimedOut),
            Err(HistorySummarizerProducerError::TimedOut),
        ]
    }

    /// Ends a run with an error, one that this process began or one that it takes up behind a restart.
    async fn end_run(
        producer: ScriptedProducer,
        store: &MemoryStore,
        behind_a_restart: bool,
    ) -> HistorySummarizerDriveError {
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        if behind_a_restart {
            seed_awaiting_history_summarizer(store);
            let mut producer = producer.with_status(Ok(RunState::Active));
            let request = reattach_request(store, &chunk, &prior);
            reattach_history_summarizer_producer(&mut producer, request)
                .await
                .unwrap_err()
        } else {
            let mut producer = producer.with_start(Ok(run_handle("run-1")));
            let request = fire_request(store, "prompt", &models, &chunk, &prior);
            run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err()
        }
    }

    fn refused_by_the_provider() -> RunEnds {
        vec![Err(provider_rejection(ErrorScope::Model))]
    }

    fn provider_stop(message: &str) -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::RunFailed {
            run_id: "run-1".to_owned(),
            detail: message.to_owned(),
            classification: Some(ErrorClassification {
                class: ErrorClass::Permanent,
                retry_after_secs: None,
                scope: ErrorScope::Model,
            }),
            class_field_present: true,
        }
    }

    fn stopped_by_the_content_filter() -> RunEnds {
        let message = host_runtime::model_execution::backend::PI_CONTENT_FILTER_MESSAGE;
        vec![Err(provider_stop(message))]
    }

    fn refused_by_validation() -> RunEnds {
        vec![Ok(producer_output(flat_history_summarizer_xml("flat")))]
    }

    #[tokio::test]
    async fn the_commit_that_ends_a_run_counts_its_fault_ahead_of_the_close() {
        let ends: [EndAndCounts; 4] = [
            (timed_out_twice, (0, 1)),
            (stopped_by_the_content_filter, (4, 0)),
            (refused_by_the_provider, (1, 0)),
            (refused_by_validation, (1, 0)),
        ];
        for (outputs, counts) in ends {
            for behind_a_restart in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let store = std::sync::Arc::new(store(dir.path()));
                seed_prior_history_segment(&store);
                let (mut producer, at_close) = counts_at_close(ScriptedProducer::default(), &store);
                for output in outputs() {
                    producer = producer.with_output(output);
                }
                let error = end_run(producer, &store, behind_a_restart).await;
                let ended = (HistorySummarizerPhase::Idle, Some(counts));
                let seen = at_close.lock().unwrap().take();
                assert_eq!(
                    seen,
                    Some(ended.clone()),
                    "{error:?}, behind a restart: {behind_a_restart}"
                );
                assert_eq!(phase_and_counts(&store), ended, "{error:?}");
                let state = store.load("ses").unwrap().meta.history_summarizer;
                assert_eq!(state.retry_key, None, "no firing is in flight");
                let counted = state.chunk_retry.unwrap();
                let key = retry_key(&["prov/model-a".to_string()], 8_000);
                assert_eq!(counted.chunk_head.as_deref(), Some("m2"));
                assert_eq!(counted.model_chain_digest, key.model_chain_digest);
                assert_eq!(
                    (counted.chunk_start, counted.chunk_end, counted.token_budget),
                    (2, 4, 8_000)
                );
            }
        }
    }

    /// A run whose first wait met its limit is counted once, also where the second look finds no end of it. One that tells the end, or why there is none, has the last word. A first wait that failed otherwise met no limit.
    #[tokio::test]
    async fn a_run_that_met_its_limit_is_counted_where_the_second_look_fails() {
        let timed_out = || HistorySummarizerProducerError::TimedOut;
        let call = |outcome, code: &str| {
            HistorySummarizerProducerError::Call(
                crate::history_summarizer_producer::HistorySummarizerCallFailure::untagged(
                    outcome,
                    code,
                    "it failed",
                ),
            )
        };
        let lost = || call(HistorySummarizerSendOutcome::OutcomeUnknown, "disconnected");
        let cut_off = || HistorySummarizerProducerError::UnexpectedStreamEnd;
        let transient = || ErrorClassification {
            class: ErrorClass::Transient,
            retry_after_secs: None,
            scope: ErrorScope::Model,
        };
        let failed = || HistorySummarizerProducerError::RunFailed {
            run_id: "run-1".into(),
            detail: "the provider is overloaded".into(),
            classification: Some(transient()),
            class_field_present: true,
        };
        let paused = || HistorySummarizerProducerError::RunPaused {
            run_id: "run-1".into(),
            reason: Some("retry".into()),
            classification: Some(transient()),
            class_field_present: true,
        };
        let missing = || call(HistorySummarizerSendOutcome::Terminal, RUN_MISSING_CODE);
        let lost_twice = || attach_cleanup(lost(), Err(lost()), "close");
        type End<'a> = &'a dyn Fn() -> HistorySummarizerProducerError;
        type Case<'a> = (&'a [End<'a>], Option<(u32, u32)>);
        let overran = Some((0, 1));
        let cases: [Case<'_>; 8] = [
            (&[&timed_out, &lost], overran),
            (&[&timed_out, &cut_off], overran),
            (&[&timed_out, &lost_twice], overran),
            (&[&timed_out, &failed], None),
            (&[&timed_out, &paused], None),
            (&[&timed_out, &missing], None),
            (&[&lost], None),
            (&[&cut_off], None),
        ];
        for (looks, counts) in cases {
            for behind_a_restart in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let store = store(dir.path());
                seed_prior_history_segment(&store);
                let mut producer = ScriptedProducer::default();
                for look in looks {
                    producer = producer.with_output(Err(look()));
                }
                let error = end_run(producer, &store, behind_a_restart).await;
                assert_eq!(
                    phase_and_counts(&store),
                    (HistorySummarizerPhase::Idle, counts),
                    "{error:?}, behind a restart: {behind_a_restart}"
                );
            }
        }
    }

    #[tokio::test]
    async fn a_start_that_runs_into_its_time_is_counted_by_the_commit_that_ends_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let producer =
            ScriptedProducer::default().with_start(Err(HistorySummarizerProducerError::TimedOut));
        let (mut producer, at_close) = counts_at_close(producer, &store);
        let request = fire_request(&store, "prompt", &models, &chunk, &prior);
        run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();
        let seen = at_close.lock().unwrap().take();
        assert_eq!(seen, Some((HistorySummarizerPhase::Idle, Some((0, 1)))));
    }

    /// The last model's end is the firing's. What an earlier one failed for was not the last word on the chunk.
    #[tokio::test]
    async fn an_attempt_that_falls_back_counts_no_fault() {
        for first in [refused_by_the_provider, refused_by_validation] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_start(Ok(run_handle("run-2")));
            for output in first().into_iter().chain(timed_out_twice()) {
                producer = producer.with_output(output);
            }
            let request = fire_request(&store, "prompt", &models, &chunk, &prior);
            let error = run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();
            assert_eq!(producer.observed_starts.len(), 2, "{error:?}");
            let ended = (HistorySummarizerPhase::Idle, Some((0, 1)));
            assert_eq!(phase_and_counts(&store), ended, "{error:?}");
        }
    }

    /// The next firing asks the first model again with the same bytes, so its stop counts whatever the model behind it
    /// does, and once for the firing. A summary of that model ends the count.
    #[tokio::test]
    async fn a_content_filters_stop_counts_once_where_another_model_is_asked_behind_it() {
        let answered = || vec![Ok(producer_output(history_summarizer_xml("summary")))];
        let busy = || {
            vec![Err(HistorySummarizerProducerError::RunFailed {
                run_id: "run-2".to_owned(),
                detail: "the provider is overloaded".to_owned(),
                classification: Some(ErrorClassification {
                    class: ErrorClass::Transient,
                    retry_after_secs: None,
                    scope: ErrorScope::Model,
                }),
                class_field_present: true,
            })]
        };
        let seconds: [fn() -> RunEnds; 6] = [
            answered,
            busy,
            timed_out_twice,
            refused_by_the_provider,
            refused_by_validation,
            stopped_by_the_content_filter,
        ];
        for (case, second) in seconds.into_iter().enumerate() {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_start(Ok(run_handle("run-2")));
            for output in stopped_by_the_content_filter().into_iter().chain(second()) {
                producer = producer.with_output(output);
            }
            let request = fire_request(&store, "prompt", &models, &chunk, &prior);
            let ended = run_history_summarizer_firing(&mut producer, request).await;
            assert_eq!(producer.observed_starts.len(), 2, "case {case}");
            assert_eq!(ended.is_ok(), case == 0, "case {case}");
            let counts = (case != 0).then_some((4, 0));
            assert_eq!(
                phase_and_counts(&store),
                (HistorySummarizerPhase::Idle, counts),
                "case {case}"
            );
            let state = store.load("ses").unwrap().meta.history_summarizer;
            let told: Vec<bool> = (state.model_failures.iter())
                .flat_map(|failures| failures.models.iter().map(|model| model.content_filter))
                .collect();
            let expected = match case {
                0 => Vec::new(),
                _ => vec![true, case == 5],
            };
            assert_eq!(told, expected, "case {case}");
        }
    }

    /// An error that can be about the content goes to one model a firing, and counts as a filter's stop does, without being
    /// told as one. Rejects a further model that gets the same chunk, and a chunk that is asked about again with no count.
    #[tokio::test]
    async fn a_chunk_behind_a_doubt_goes_to_one_model_a_firing_and_counts_each_time() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut ends = Vec::new();
        for _ in 1..=3 {
            let detail = "pi provider reported an error that can be about the request's content";
            assert!(is_content_doubt(detail));
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_start(Ok(run_handle("run-2")))
                .with_output(Err(provider_stop(detail)))
                .with_output(Err(provider_stop(detail)));
            let request = fire_request(&store, "prompt", &models, &chunk, &prior);
            run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();
            let state = store.load("ses").unwrap().meta.history_summarizer;
            let told = (state.model_failures.iter())
                .flat_map(|failures| &failures.models)
                .any(|model| model.content_filter);
            let counts = phase_and_counts(&store).1;
            ends.push((producer.observed_starts.len(), counts, told));
        }
        let count = |failures| (1, Some((failures, 0)), false);
        assert_eq!(ends, [count(4), count(5), count(6)]);
    }

    /// A provider's words for a fault of the key or of the route are no doubt, though they name a policy: the next model
    /// gets the chunk, and its summary stands. Rejects a working model that is not asked, and a count of the chunk.
    #[tokio::test]
    async fn a_policy_of_the_account_leaves_the_chunk_to_the_next_model() {
        use host_runtime::model_execution::{backend::BackendTerminal, opencode, pi};
        for (status, text) in [
            (
                403,
                "Made up: this API key is blocked by the organization's policy",
            ),
            (
                404,
                "Made up: no endpoint matches the organization's data policy",
            ),
        ] {
            for end in [
                opencode::provider_error_end(false, Some(status), text),
                pi::provider_error_end(false, &format!("{status}: {text}")),
            ] {
                let BackendTerminal::Failed(error) = end else {
                    panic!("{end:?}")
                };
                let failed = HistorySummarizerProducerError::RunFailed {
                    run_id: "run-1".to_owned(),
                    detail: error.message,
                    classification: Some(ErrorClassification {
                        class: ErrorClass::from_wire(error.class.as_wire_str()).unwrap(),
                        retry_after_secs: None,
                        scope: ErrorScope::Model,
                    }),
                    class_field_present: true,
                };
                assert_eq!(chunk_fault(&failed), None, "{failed:?}");
                let dir = tempfile::tempdir().unwrap();
                let store = store(dir.path());
                seed_prior_history_segment(&store);
                let chunk = history_summarizer_chunk();
                let prior = prior_ranges();
                let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
                let mut producer = ScriptedProducer::default()
                    .with_start(Ok(run_handle("run-1")))
                    .with_start(Ok(run_handle("run-2")))
                    .with_output(Err(failed))
                    .with_output(Ok(producer_output(history_summarizer_xml("summary"))));
                let request = fire_request(&store, "prompt", &models, &chunk, &prior);
                let ended = run_history_summarizer_firing(&mut producer, request).await;
                assert!(ended.is_ok(), "{status}");
                assert_eq!(producer.observed_starts.len(), 2, "{status}");
                assert_eq!(phase_and_counts(&store).1, None, "{status}");
            }
        }
    }

    /// The daemon goes down while the second model is at work, and the next one takes that run up. The stop ahead of it was
    /// counted as this model was asked, so its own end adds nothing.
    #[tokio::test]
    async fn a_run_behind_a_counted_stop_adds_nothing_where_a_restart_comes_between() {
        let ends: [fn() -> RunEnds; 4] = [
            timed_out_twice,
            refused_by_the_provider,
            refused_by_validation,
            stopped_by_the_content_filter,
        ];
        for outputs in ends {
            let dir = tempfile::tempdir().unwrap();
            let store = std::sync::Arc::new(store(dir.path()));
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
            let row_at_the_end = std::sync::Arc::new(std::sync::Mutex::new(None));
            let seen_by_hook = std::sync::Arc::clone(&row_at_the_end);
            let hook_store = std::sync::Arc::clone(&store);
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_start(Ok(run_handle("run-2")))
                .with_await_output_passthrough()
                .with_await_output_hook(move || {
                    *seen_by_hook.lock().unwrap() = Some(hook_store.load("ses").unwrap().meta);
                });
            for output in stopped_by_the_content_filter()
                .into_iter()
                .chain(refused_by_the_provider())
            {
                producer = producer.with_output(output);
            }
            let request = fire_request(&store, "prompt", &models, &chunk, &prior);
            run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();

            let loaded = store.load("ses").unwrap();
            let meta = row_at_the_end.lock().unwrap().take().unwrap();
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();
            let counted = Some((4, 0));
            assert_eq!(
                phase_and_counts(&store),
                (HistorySummarizerPhase::AwaitingProducer, counted)
            );
            let mut later = ScriptedProducer::default().with_status(Ok(RunState::Active));
            for output in outputs() {
                later = later.with_output(output);
            }
            let request = reattach_request(&store, &chunk, &prior);
            let error = reattach_history_summarizer_producer(&mut later, request)
                .await
                .unwrap_err();
            assert_eq!(
                phase_and_counts(&store),
                (HistorySummarizerPhase::Idle, counted),
                "{error:?}"
            );
        }
    }

    /// The bound is the same for every model, so a request over it asks none, and the record says what it was.
    #[tokio::test]
    async fn a_start_over_the_hosts_bound_counts_and_ends_the_chain() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default().with_start(Err(over_the_hosts_bound()));
        let request = fire_request(&store, "prompt", &models, &chunk, &prior);
        run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();
        assert_eq!(producer.observed_starts.len(), 1);
        assert_eq!(
            phase_and_counts(&store),
            (HistorySummarizerPhase::Idle, Some((4, 0)))
        );
        let state = store.load("ses").unwrap().meta.history_summarizer;
        let told = ModelFailure {
            over_host_bound: true,
            ..ModelFailure::new("prov/model-a", ModelFailureCause::TooLong)
        };
        assert_eq!(state.model_failures.unwrap().models, [told]);
    }

    #[test]
    fn a_fault_is_counted_once_and_on_the_row_that_the_end_is_committed_onto() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_awaiting_history_summarizer(&store);
        let awaiting = store.load("ses").unwrap().meta.history_summarizer;
        let end = |firing: &HistorySummarizerDurableState| {
            let ended = abandon(firing, 60, AbandonClass::ProducerFailed);
            write_firing_state(&store, "ses", ended, Some(ChunkFault::Overran)).unwrap();
        };
        let counted_once = (HistorySummarizerPhase::Idle, Some((0, 1)));

        let passes = std::sync::Arc::clone(&store);
        let attempts =
            write_ahead_of_the_firing(|attempt| attempt < 4, move || commit_as_a_pass(&passes));
        end(&awaiting);
        assert_eq!(attempts.get(), 4);
        assert_eq!(phase_and_counts(&store), counted_once);
        end(&awaiting);
        assert_eq!(phase_and_counts(&store), counted_once, "it had ended");

        // A pass takes a message of the chunk up again with another content while the end is written.
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        let next = HistorySummarizerDurableState {
            firing_seq: awaiting.firing_seq + 1,
            chunk_retry: meta.history_summarizer.chunk_retry.clone(),
            ..awaiting
        };
        meta.history_summarizer = next.clone();
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        let pass = std::sync::Arc::clone(&store);
        let attempts = write_ahead_of_the_firing(
            |attempt| attempt == 1,
            move || {
                let mut revised = test_selected_range_identities().swap_remove(0);
                revised.block_identities[0].byte_fingerprint = "m2-content-b".to_string();
                pass.upsert_block_identities_for_test(
                    "ses",
                    [(revised.mid, revised.block_identities)],
                );
                commit_as_a_pass(&pass);
            },
        );
        end(&next);
        BEFORE_STATE_COMMIT.set(None);
        assert_eq!(attempts.get(), 2);
        assert_eq!(phase_and_counts(&store), counted_once, "nor is this one");
    }

    /// Commits the row as a pass does that comes behind the one of `fire_request`, with `change` made to it.
    fn commit_a_later_pass(store: &MemoryStore, change: impl FnOnce(&mut ModuleMeta)) {
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.last_committed_pass_at_ms = meta.last_committed_pass_at_ms.max(123) + 1;
        change(&mut meta);
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
    }

    /// Ahead of its first write a firing has paid for nothing, so it gives way to a pass that comes behind the one that its messages were selected by: ahead of its read of the row, and between that and the write. The row keeps what the pass wrote. A write that is no pass's, and the commit of the pass itself, stop nothing ahead of the read.
    #[tokio::test]
    async fn a_firing_gives_way_to_a_pass_that_comes_ahead_of_its_first_write() {
        let failures = || {
            Some(failed_models(
                &["prov/older"],
                &[ModelFailureCause::TooLong],
            ))
        };
        type Writer = fn(&MemoryStore);
        let cases: [(&str, Writer, bool); 6] = [
            ("a pass", |store| commit_a_later_pass(store, |_| {}), true),
            (
                "a pass that clears the failures of a replaced chain",
                |store| {
                    commit_a_later_pass(store, |meta| {
                        meta.history_summarizer.model_failures = None;
                    });
                },
                true,
            ),
            (
                "a pass that could not fire",
                |store| {
                    commit_a_later_pass(store, |meta| {
                        meta.history_summarizer.pending_eligibility =
                            Some(memory_store::summarizer_timeline::PendingEligibility {
                                eligible_at_ms: 124,
                                no_fire: None,
                            });
                    });
                },
                true,
            ),
            (
                "a cut",
                |store| {
                    let loaded = store.load("ses").unwrap();
                    let mut meta = loaded.meta;
                    meta.revert_epoch += 1;
                    store
                        .commit("ses", loaded.row_version, &loaded.core, &meta)
                        .unwrap();
                },
                true,
            ),
            ("a write that is no pass's", commit_as_a_pass, false),
            (
                "the commit of its own pass",
                |store| commit_a_later_pass(store, |meta| meta.last_committed_pass_at_ms = 123),
                false,
            ),
        ];
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        for (name, write, stops_ahead_of_the_read) in cases {
            for is_behind_the_read in [false, true] {
                let dir = tempfile::tempdir().unwrap();
                let store = std::sync::Arc::new(store(dir.path()));
                seed_prior_history_segment(&store);
                seed_failures(&store, &failures());
                let mut producer = ScriptedProducer::default()
                    .with_start(Ok(run_handle("run-1")))
                    .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
                let request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
                let left = std::rc::Rc::new(std::cell::RefCell::new(None));
                let (written, writer) = (std::rc::Rc::clone(&left), std::sync::Arc::clone(&store));
                let commit = move || {
                    write(&writer);
                    *written.borrow_mut() = Some(writer.load("ses").unwrap().meta);
                };
                if is_behind_the_read {
                    write_ahead_of_the_firing(|attempt| attempt == 1, commit);
                } else {
                    commit();
                }

                let outcome = run_history_summarizer_firing(&mut producer, request).await;
                BEFORE_STATE_COMMIT.set(None);

                let label = format!("{name}, behind the read: {is_behind_the_read}");
                let segments = store.load_history_segments("ses").unwrap().len();
                if !is_behind_the_read && !stops_ahead_of_the_read {
                    assert!(
                        matches!(outcome, Ok(HistorySummarizerDriveOutcome::Completed(_))),
                        "{label}: {outcome:?}"
                    );
                    assert_eq!(segments, 2, "{label}");
                    continue;
                }
                assert!(gave_way(&outcome), "{label}: {outcome:?}");
                assert!(producer.observed_starts.is_empty(), "{label}");
                assert_eq!(producer.closes, 1, "{label}");
                assert_eq!(segments, 1, "{label}");
                let stored = store.load("ses").unwrap().meta;
                assert_eq!(Some(stored), left.take(), "{label}");
            }
        }
    }

    /// A session whose requests come faster than its summarizer connects would never be folded. So behind three runs in a row that gave way to a pass that cut nothing, the next goes on, and with it the count begins anew. A cut is given way to each time and counts for nothing.
    #[tokio::test]
    async fn the_run_behind_three_that_gave_way_to_a_pass_goes_on() {
        #[derive(Clone, Copy, Debug)]
        enum Comes {
            BehindTheRead,
            Ahead,
            WithACut,
        }
        use Comes::{Ahead, BehindTheRead, WithACut};
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let failures = crate::summarizer_failures::SummarizerFailures::default();
        for (number, (comes, gives_way)) in [
            (BehindTheRead, true),
            (Ahead, true),
            (WithACut, true),
            (Ahead, true),
            (WithACut, true),
            (Ahead, false),
            (Ahead, true),
        ]
        .into_iter()
        .enumerate()
        {
            let run = failures.admit("pi", "ses");
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.summarizer_run = Some(&run);
            match comes {
                BehindTheRead => {
                    let writer = std::sync::Arc::clone(&store);
                    write_ahead_of_the_firing(
                        |attempt| attempt == 1,
                        move || commit_a_later_pass(&writer, |_| {}),
                    );
                }
                Ahead => {}
                WithACut => request.expected_revert_epoch += 1,
            }

            let outcome = run_history_summarizer_firing(&mut producer, request).await;
            BEFORE_STATE_COMMIT.set(None);

            let label = format!("run {number}, a pass comes {comes:?}: {outcome:?}");
            assert_eq!(gave_way(&outcome), gives_way, "{label}");
            assert_eq!(failures.last_gave_way("ses"), gives_way, "{label}");
            let asked = usize::from(!gives_way);
            assert_eq!(producer.observed_starts.len(), asked, "{label}");
            assert!(
                gives_way || matches!(outcome, Ok(HistorySummarizerDriveOutcome::Completed(_))),
                "{label}"
            );
        }
    }

    /// A pass that finds a message of a running firing gone marks it, and then no further model is asked over it: the failure of the first one ends the firing. Between two attempts the row is idle and no pass marks any, so there a later pass alone ends it.
    #[tokio::test]
    async fn no_further_model_is_asked_over_a_message_that_can_be_gone() {
        #[derive(Clone, Copy, Debug, PartialEq)]
        enum Fails {
            Start,
            Output,
            Answer,
        }
        #[derive(Clone, Copy, Debug, PartialEq)]
        enum Pass {
            FindsAll,
            MissesOne,
            ComesBetween,
        }
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        for fails in [Fails::Start, Fails::Output, Fails::Answer] {
            for pass in [Pass::FindsAll, Pass::MissesOne, Pass::ComesBetween] {
                let label = format!("{fails:?} {pass:?}");
                let dir = tempfile::tempdir().unwrap();
                let store = std::sync::Arc::new(store(dir.path()));
                seed_prior_history_segment(&store);
                let mut producer = ScriptedProducer::default();
                producer = match fails {
                    Fails::Start => {
                        producer.with_start(Err(host_rejected_start("provider overloaded")))
                    }
                    Fails::Output => producer
                        .with_start(Ok(run_handle("run-1")))
                        .with_output(Err(HistorySummarizerProducerError::tagged_call(
                            "provider_error",
                            "provider unavailable",
                            ErrorClass::Transient,
                            None,
                        ))),
                    Fails::Answer => producer
                        .with_start(Ok(run_handle("run-1")))
                        .with_output(Ok(producer_output(flat_history_summarizer_xml("flat")))),
                }
                .with_start(Ok(run_handle("run-2")))
                .with_output(Ok(producer_output(history_summarizer_xml("the second"))));
                let passes = std::sync::Arc::clone(&store);
                let hook: Box<dyn FnOnce() + Send> = Box::new(move || {
                    commit_a_later_pass(&passes, |meta| {
                        if pass == Pass::MissesOne {
                            meta.history_summarizer.withdrawn_selected_mid = Some("m2".to_string());
                        }
                    });
                });
                if pass == Pass::ComesBetween {
                    producer.on_close_attempt = Some(hook);
                } else {
                    producer.on_start = Some(hook);
                }

                let outcome = run_history_summarizer_firing(
                    &mut producer,
                    fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
                )
                .await;

                let starts = if pass == Pass::FindsAll { 2 } else { 1 };
                assert_eq!(
                    producer.observed_starts.len(),
                    starts,
                    "{label}: {outcome:?}"
                );
                assert_eq!(producer.closes, 1, "{label}");
                let stored = store.load("ses").unwrap().meta.history_summarizer;
                assert_eq!(stored.state, HistorySummarizerPhase::Idle, "{label}");
                match pass {
                    Pass::FindsAll => assert!(
                        matches!(outcome, Ok(HistorySummarizerDriveOutcome::Completed(_))),
                        "{label}: {outcome:?}"
                    ),
                    Pass::MissesOne => {
                        assert!(
                            matches!(
                                outcome,
                                Err(HistorySummarizerDriveError::Producer(_)
                                    | HistorySummarizerDriveError::Validation(_))
                            ),
                            "{label}: {outcome:?}"
                        );
                        let failures = stored.model_failures.expect("the end has its record");
                        assert_eq!(failures.models.len(), 1, "{label}");
                        assert_eq!(stored.chunk_retry, None, "{label}, counted on what is left");
                    }
                    Pass::ComesBetween => {
                        assert!(gave_way(&outcome), "{label}: {outcome:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_state_write_gives_way_to_a_writer_that_moved_the_firing_on() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let seeded = |firing_seq| HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Validating,
            firing_seq,
            ..HistorySummarizerDurableState::default()
        };
        fn commit(store: &MemoryStore, state: HistorySummarizerDurableState) {
            let loaded = store.load("ses").unwrap();
            let mut meta = loaded.meta;
            meta.history_summarizer = state;
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();
        }
        commit(&store, seeded(3));
        let next = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Publishing,
            ..seeded(3)
        };

        let other = std::sync::Arc::clone(&store);
        let attempts = write_ahead_of_the_firing(|_| true, move || commit(&other, seeded(4)));
        let lost = persist_history_summarizer_state(&store, "ses", next.clone());
        assert!(
            matches!(
                lost,
                Err(HistorySummarizerStateError::Store(
                    MemoryStoreError::CasConflict { .. }
                ))
            ),
            "{lost:?}"
        );
        assert_eq!(attempts.get(), 1);
        let stored = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(stored.firing_seq, 4, "the other firing stands");

        // Passes that never leave a gap end the attempts.
        commit(&store, seeded(3));
        let passes = std::sync::Arc::clone(&store);
        let attempts = write_ahead_of_the_firing(|_| true, move || commit_as_a_pass(&passes));
        let lost = persist_history_summarizer_state(&store, "ses", next);
        BEFORE_STATE_COMMIT.set(None);
        assert!(
            matches!(
                lost,
                Err(HistorySummarizerStateError::Store(
                    MemoryStoreError::CasConflict { .. }
                ))
            ),
            "{lost:?}"
        );
        assert_eq!(attempts.get(), MAX_CAS_RETRIES + 1);
    }

    #[tokio::test]
    async fn tail_identity_extension_during_await_still_publishes() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let hook_store = std::sync::Arc::clone(&store);
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "current summary",
            ))))
            .with_await_output_hook(move || {
                hook_store.upsert_block_identities_for_test(
                    "ses",
                    [(
                        "m5".to_string(),
                        vec![memory_store::BlockIdentity {
                            kind_tag: "text".to_string(),
                            byte_fingerprint: "later-content".to_string(),
                            ..Default::default()
                        }],
                    )],
                );
            });

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        assert!(matches!(
            outcome,
            HistorySummarizerDriveOutcome::Completed(_)
        ));
        let loaded = store.load("ses").unwrap();
        assert_eq!(loaded.meta.publication_floor_ordinal, Some(4));
        assert!(
            store
                .all_block_identities_for_test("ses")
                .contains_key("m5")
        );
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);
    }

    #[tokio::test]
    async fn fallback_retry_uses_new_session_and_overflow_short_circuits() {
        let dir = tempfile::tempdir().unwrap();
        let fallback_store = store(dir.path());
        seed_prior_history_segment(&fallback_store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(host_rejected_start("provider overloaded")))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "fallback model summary",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(
                &fallback_store,
                "placeholder prompt",
                &models,
                &chunk,
                &prior,
            ),
        )
        .await
        .unwrap();
        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected completed fallback outcome");
        };
        assert_eq!(success.model, "prov/model-b");
        assert_eq!(
            producer.observed_starts,
            vec![
                (
                    history_summarizer_producer_session_id("proj", "ses", 1),
                    "prov/model-a".to_string()
                ),
                (
                    history_summarizer_producer_session_id("proj", "ses", 2),
                    "prov/model-b".to_string()
                ),
            ],
            "fallback retries author a new session/run instead of resuming under another model"
        );
        assert_eq!(
            fallback_store
                .load("ses")
                .unwrap()
                .meta
                .history_summarizer
                .firing_seq,
            2
        );

        let dir = tempfile::tempdir().unwrap();
        let overflow_store = store(dir.path());
        seed_prior_history_segment(&overflow_store);
        let mut overflow = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::context_overflow("context window exceeded"),
        ));
        let err = run_history_summarizer_firing(
            &mut overflow,
            fire_request(
                &overflow_store,
                "placeholder prompt",
                &models,
                &chunk,
                &prior,
            ),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(
            overflow.observed_starts.len(),
            1,
            "overflow does not try the next model"
        );
        let state = overflow_store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.firing_seq, 1);
    }

    #[tokio::test]
    async fn a_producer_start_failure_records_a_bounded_detail() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec![format!("prov/{}", "\u{1}".repeat(4_000))];
        let mut producer = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::context_overflow("\"".repeat(4_000)),
        ));
        run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        let detail = state.last_failure.expect("the failure is recorded");
        assert!(detail.contains("producer start"), "{detail}");
        assert!(
            memory_store::serialized_str_len(&detail) <= MAX_SUMMARIZER_DETAIL_BYTES,
            "{}",
            detail.len()
        );
        assert!(
            memory_store::serialized_str_len(&detail) > MAX_SUMMARIZER_DETAIL_BYTES - 6,
            "the cut keeps as much as fits"
        );
    }

    #[tokio::test]
    async fn a_secret_bearing_start_failure_stays_within_its_bound_once_stored() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model".to_string()];
        let message = "password=abc next ".repeat(MAX_SUMMARIZER_DETAIL_BYTES / 18);
        let mut producer = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::context_overflow(message),
        ));
        run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        let detail = store
            .load("ses")
            .unwrap()
            .meta
            .history_summarizer
            .last_failure
            .expect("the failure is recorded");
        assert!(detail.contains("<REDACTED:password>"), "{detail}");
        assert!(
            memory_store::serialized_str_len(&detail) <= MAX_SUMMARIZER_DETAIL_BYTES,
            "{}",
            detail.len()
        );
    }

    async fn stored_start_failure_detail(message: String) -> String {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model".to_string()];
        let mut producer = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::context_overflow(message),
        ));
        run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        store
            .load("ses")
            .unwrap()
            .meta
            .history_summarizer
            .last_failure
            .expect("the failure is recorded")
    }

    fn checksummed_github_token() -> String {
        const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
        let body: String = (0..30)
            .map(|index| char::from(DIGITS[(index * 37 + 11) % DIGITS.len()]))
            .collect();
        let mut crc = u32::MAX;
        for byte in body.bytes() {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        let mut checksum = !crc;
        let mut encoded = [b'0'; 6];
        for slot in encoded.iter_mut().rev() {
            *slot = DIGITS[(checksum % 62) as usize];
            checksum /= 62;
        }
        format!("ghp_{body}{}", std::str::from_utf8(&encoded).unwrap())
    }

    #[tokio::test]
    async fn a_credential_that_crosses_the_detail_bound_is_redacted_whole() {
        let token = checksummed_github_token();
        let prefix_of = |text: &str| text.contains(&token[..12]);

        let probe = stored_start_failure_detail("MARKER".to_string()).await;
        let offset = probe.find("MARKER").expect("the message is recorded");
        let offset = memory_store::serialized_str_len(&probe[..offset]);
        let filler = MAX_SUMMARIZER_DETAIL_BYTES - 30 - offset - 1;
        let message = format!("{} {token} tail", "a".repeat(filler));
        let whole = context_core::redaction::redact_durable_text(&message).text;
        assert!(!prefix_of(&whole), "the whole message redacts the token");
        let full = probe.replace("MARKER", &message);
        let raw_cut =
            memory_store::prefix_within_serialized_bytes(&full, MAX_SUMMARIZER_DETAIL_BYTES);
        assert!(
            raw_cut.ends_with(&token[..30]),
            "the bound falls inside the token"
        );
        let cut_redacted = context_core::redaction::redact_durable_text(raw_cut).text;
        assert!(
            prefix_of(&cut_redacted),
            "a cut token is no longer recognized"
        );

        let detail = stored_start_failure_detail(message).await;

        assert!(!prefix_of(&detail), "{detail}");
        assert!(
            context_core::redaction::contains_redaction_token(&detail),
            "{detail}"
        );
        assert!(
            memory_store::serialized_str_len(&detail) <= MAX_SUMMARIZER_DETAIL_BYTES,
            "{}",
            detail.len()
        );
    }

    #[tokio::test]
    async fn a_run_id_over_the_producer_identity_bound_is_a_start_failure() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model".to_string()];
        let run_id = "\"".repeat(MAX_PRODUCER_IDENTITY_BYTES / 2 + 1);
        let mut producer = ScriptedProducer::default().with_start(Ok(run_handle(&run_id)));
        let error = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(
            matches!(
                error,
                HistorySummarizerDriveError::Producer(HistorySummarizerProducerError::MissingRunId)
            ),
            "{error}"
        );
        assert!(producer.await_run_ids.is_empty());
        assert_eq!(
            producer.purges,
            vec![history_summarizer_producer_session_id("proj", "ses", 1)],
            "the producer session is deleted so its run ends without sending the rejected id"
        );
        assert!(producer.cancels.is_empty(), "{:?}", producer.cancels);
        assert_eq!(producer.closes, 1);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.producer_run_id, None);
    }

    #[tokio::test]
    async fn a_harness_over_the_producer_identity_bound_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model".to_string()];
        let harness = "h".repeat(MAX_PRODUCER_IDENTITY_BYTES + 1);
        let mut producer = ScriptedProducer::default();
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        let before = store.load("ses").unwrap();
        request.harness = &harness;
        let error = run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();
        assert!(
            matches!(
                error,
                HistorySummarizerDriveError::State(
                    HistorySummarizerStateError::ProducerIdentityOverBound {
                        field: "harness",
                        ..
                    }
                )
            ),
            "{error}"
        );
        assert!(producer.observed_starts.is_empty());
        let after = store.load("ses").unwrap();
        assert_eq!(after.row_version, before.row_version);
        assert_eq!(
            after.meta.history_summarizer,
            before.meta.history_summarizer
        );
    }

    #[tokio::test]
    async fn cross_incarnation_unknown_records_completion_backoff_without_fallback() {
        fn completed_at() -> i64 {
            10_000
        }

        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_owned(), "prov/model-b".to_owned()];
        let mut producer = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::CrossIncarnationUnknown {
                daemon_changed: true,
                identity_changed: false,
            },
        ));
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.completion_now_ms = completed_at;

        let error = run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();

        assert!(matches!(
            error,
            HistorySummarizerDriveError::Producer(
                HistorySummarizerProducerError::CrossIncarnationUnknown { .. }
            )
        ));
        assert_eq!(producer.observed_starts.len(), 1);
        assert_eq!(producer.closes, 1);
        let history_summarizer = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(history_summarizer.state, HistorySummarizerPhase::Idle);
        assert_eq!(history_summarizer.failure_backoff_at_ms, Some(10_876));
    }

    async fn unproven_start_failure_witness(
        error: HistorySummarizerProducerError,
    ) -> (
        HistorySummarizerDriveError,
        ScriptedProducer,
        HistorySummarizerDurableState,
    ) {
        fn completed_at() -> i64 {
            10_000
        }
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_owned(), "prov/model-b".to_owned()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(error))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "unsafe fallback",
            ))));
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.completion_now_ms = completed_at;
        let error = run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        (error, producer, state)
    }

    #[tokio::test]
    async fn a_start_failure_with_an_unproven_effect_starts_no_second_model() {
        use crate::history_summarizer_producer::{
            HistorySummarizerCallFailure, HistorySummarizerSendOutcome,
        };
        let retry_looking =
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::OutcomeUnknown,
                "provider_unavailable",
                "transient rate_limit, retry later",
            ));
        let lost_response =
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                HistorySummarizerSendOutcome::Terminal,
                "response_retention_exhausted",
                "retained response capacity exhausted, retry later",
            ));
        for error in [
            retry_looking,
            lost_response,
            HistorySummarizerProducerError::MissingRunId,
        ] {
            let label = format!("{error:?}");
            let (returned, producer, state) = unproven_start_failure_witness(error).await;
            assert!(
                matches!(returned, HistorySummarizerDriveError::Producer(_)),
                "{label}"
            );
            assert!(
                !is_chunk_failure(&returned),
                "{label}: no chunk failure counted"
            );
            assert_eq!(
                producer.observed_starts.len(),
                1,
                "{label}: no second model"
            );
            assert_eq!(producer.observed_starts[0].1, "prov/model-a", "{label}");
            assert_eq!(state.state, HistorySummarizerPhase::Idle, "{label}");
            assert_eq!(state.failure_backoff_at_ms, Some(10_876), "{label}");
        }
    }

    #[test]
    fn only_a_not_sent_or_host_rejected_start_proves_the_model_did_not_run() {
        use crate::history_summarizer_producer::{
            HistorySummarizerCallFailure, HistorySummarizerSendOutcome,
        };
        let call = |outcome, code| {
            HistorySummarizerProducerError::Call(HistorySummarizerCallFailure::untagged(
                outcome,
                code,
                "retry later",
            ))
        };
        let wrapped = |primary| HistorySummarizerProducerError::CleanupFailed {
            operation: "close",
            primary: Some(Box::new(primary)),
            cleanup: Box::new(HistorySummarizerProducerError::TimedOut),
        };
        assert!(start_effect_proven(&call(
            HistorySummarizerSendOutcome::NotSent,
            "provider_unavailable"
        )));
        assert!(start_effect_proven(&call(
            HistorySummarizerSendOutcome::Terminal,
            "host.queue_full"
        )));
        for local_code in [
            "response_retention_exhausted",
            "unexpected_stream",
            "provider_unavailable",
        ] {
            assert!(
                !start_effect_proven(&call(HistorySummarizerSendOutcome::Terminal, local_code)),
                "{local_code}"
            );
        }
        assert!(!start_effect_proven(&call(
            HistorySummarizerSendOutcome::OutcomeUnknown,
            "host.queue_full"
        )));
        assert!(!start_effect_proven(
            &HistorySummarizerProducerError::MissingRunId
        ));
        assert!(start_effect_proven(&wrapped(call(
            HistorySummarizerSendOutcome::NotSent,
            "provider_unavailable"
        ))));
        assert!(start_effect_proven(&wrapped(call(
            HistorySummarizerSendOutcome::Terminal,
            "host.queue_full"
        ))));
        assert!(!start_effect_proven(&wrapped(call(
            HistorySummarizerSendOutcome::Terminal,
            "response_retention_exhausted"
        ))));
        assert!(!start_effect_proven(&wrapped(call(
            HistorySummarizerSendOutcome::OutcomeUnknown,
            "host.queue_full"
        ))));
    }

    #[tokio::test]
    async fn a_not_sent_start_failure_with_the_same_text_falls_back() {
        use crate::history_summarizer_producer::{
            HistorySummarizerCallFailure, HistorySummarizerSendOutcome,
        };
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_owned(), "prov/model-b".to_owned()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(HistorySummarizerProducerError::Call(
                HistorySummarizerCallFailure::untagged(
                    HistorySummarizerSendOutcome::NotSent,
                    "provider_unavailable",
                    "transient rate_limit, retry later",
                ),
            )))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml("safe fallback"))));
        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();
        assert!(matches!(
            outcome,
            HistorySummarizerDriveOutcome::Completed(_)
        ));
        assert_eq!(
            producer.observed_starts.len(),
            2,
            "a proven NotSent start falls back"
        );
    }

    /// The firing is retired while the attempt of its first model is closed, as where its session has had no route for
    /// the bound by then. The next model of the chain gets no call, the rest that the first model's failure left in the
    /// row goes, and the firing ends under the bound's reason.
    #[tokio::test]
    async fn a_firing_that_is_retired_between_two_models_calls_no_further_one() {
        use crate::history_summarizer_producer::{
            HistorySummarizerCallFailure, HistorySummarizerSendOutcome,
        };
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_owned(), "prov/model-b".to_owned()];
        let not_sent = HistorySummarizerCallFailure::untagged(
            HistorySummarizerSendOutcome::NotSent,
            "provider_unavailable",
            "transient rate_limit, retry later",
        );
        let mut producer = ScriptedProducer::default()
            .with_start(Err(HistorySummarizerProducerError::Call(not_sent)))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml("a fallback"))));
        let retired = CancellationToken::new();
        let retires = retired.clone();
        producer.on_close_attempt = Some(Box::new(move || retires.cancel()));
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.retired = Some(&retired);
        let ended = run_history_summarizer_firing(&mut producer, request).await;
        let told = ended.unwrap_err().to_string();
        assert!(
            told.ends_with("the session has had no route for 120s"),
            "{told}"
        );
        assert_eq!(producer.observed_starts.len(), 1, "{told}");
        assert!(
            producer.cancels.is_empty(),
            "no run began that a cancel could name"
        );
        let row = store.load("ses").unwrap().meta.history_summarizer;
        let rests = (row.state, row.failure_backoff_at_ms);
        assert_eq!(rests, (HistorySummarizerPhase::Idle, None), "{told}");
    }

    #[tokio::test]
    async fn permanent_class_advances_chain_immediately() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "model id does not exist",
                ErrorClass::Permanent,
                None,
            )))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "fallback after permanent",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected permanent failure to advance to fallback model");
        };
        assert_eq!(success.model, "prov/model-b");
        assert_eq!(producer.observed_starts.len(), 2);
        assert_eq!(producer.attempt_closes, 1);
        assert_eq!(producer.closes, 1);
        assert!(producer.connection_closed);
    }

    #[tokio::test]
    async fn output_failure_closes_attempt_routes_but_keeps_connection_for_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::tagged_call(
                "provider_error",
                "provider unavailable",
                ErrorClass::Transient,
                None,
            )))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "fallback output",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .expect("fallback uses still-open managed connection");

        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected fallback completion");
        };
        assert_eq!(success.model, "other/model-b");
        assert_eq!(producer.observed_starts.len(), 2);
        assert_eq!(producer.attempt_closes, 1);
        assert_eq!(producer.closes, 1);
        assert!(producer.connection_closed);
    }

    fn source_run_failure(class: ErrorClass) -> HistorySummarizerProducerError {
        source_run_failure_with_detail(class, "opencode AWS credential source is unavailable", 120)
    }

    fn source_run_failure_with_detail(
        class: ErrorClass,
        detail: &str,
        retry_after_secs: u64,
    ) -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::RunFailed {
            run_id: "run-1".to_owned(),
            detail: detail.to_owned(),
            classification: Some(ErrorClassification {
                class,
                retry_after_secs: Some(retry_after_secs),
                scope: ErrorScope::CredentialSource,
            }),
            class_field_present: true,
        }
    }

    #[tokio::test]
    async fn a_source_failure_skips_same_provider_models_and_falls_back_to_another_source() {
        for detail in [
            "opencode AWS credential source is unavailable",
            "opencode provider reported an error (status 400)",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec![
                "amazon-bedrock/model-a".to_owned(),
                "amazon-bedrock/model-b".to_owned(),
                "anthropic/model-c".to_owned(),
            ];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Err(source_run_failure_with_detail(
                    ErrorClass::Transient,
                    detail,
                    120,
                )))
                .with_start(Ok(run_handle("run-2")))
                .with_output(Ok(producer_output(history_summarizer_xml("other source"))));
            let outcome = run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await
            .unwrap();
            let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
                panic!("{detail:?}: expected the other source's model to publish");
            };
            assert_eq!(success.model, "anthropic/model-c", "{detail:?}");
            assert_eq!(
                producer.observed_starts.len(),
                2,
                "{detail:?}: model-b shares the failed source, by its typed scope"
            );
        }
    }

    #[tokio::test]
    async fn a_source_failure_with_no_other_source_waits_out_its_typed_retry() {
        fn completed_at() -> i64 {
            10_000
        }
        for class in [
            ErrorClass::Transient,
            ErrorClass::Permanent,
            ErrorClass::AuthRequired,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec![
                "amazon-bedrock/model-a".to_owned(),
                "amazon-bedrock/model-b".to_owned(),
            ];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Err(source_run_failure(class)));
            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.completion_now_ms = completed_at;
            let error = run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();
            assert!(!is_chunk_failure(&error), "{class:?}");
            assert_eq!(producer.observed_starts.len(), 1, "{class:?}");
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(
                state.failure_backoff_at_ms,
                Some(10_000 + 120_000),
                "{class:?}: the typed retry-after holds the next firing"
            );
            assert!(
                !state
                    .last_failure
                    .as_deref()
                    .is_some_and(|detail| detail.starts_with(CHAIN_EXHAUSTED_PERMANENT_PREFIX)),
                "{class:?}: a source failure is not a model verdict"
            );
            assert_eq!(
                state
                    .last_failure
                    .as_deref()
                    .is_some_and(|detail| detail.starts_with(AUTH_REQUIRED_PREFIX)),
                class == ErrorClass::AuthRequired,
                "{class:?}: only a login-required source names the login remediation"
            );
            assert_eq!(state.chunk_retry, None, "{class:?}");
        }
    }

    fn provider_rejection(scope: ErrorScope) -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::RunFailed {
            run_id: "run-1".to_owned(),
            detail: "opencode provider reported an error (status 400)".to_owned(),
            classification: Some(ErrorClassification {
                class: ErrorClass::Permanent,
                retry_after_secs: None,
                scope,
            }),
            class_field_present: true,
        }
    }

    #[test]
    fn a_run_ended_by_its_time_limit_is_told_from_a_failed_chunk() {
        let run_failed = |detail: &str, class| HistorySummarizerProducerError::RunFailed {
            run_id: "run-1".to_owned(),
            detail: detail.to_owned(),
            classification: Some(ErrorClassification {
                class,
                retry_after_secs: None,
                scope: ErrorScope::Model,
            }),
            class_field_present: true,
        };
        let wrapped = |primary| HistorySummarizerProducerError::CleanupFailed {
            operation: "cancel",
            primary: Some(Box::new(primary)),
            cleanup: Box::new(HistorySummarizerProducerError::TimedOut),
        };
        use host_runtime::model_execution::backend;
        let overran = Some(ChunkFault::Overran);
        let certain = Some(ChunkFault::Certain);
        let ended_by_the_host = "pi backend timed out after 660s";
        for (error, fault) in [
            (HistorySummarizerProducerError::TimedOut, overran),
            (wrapped(HistorySummarizerProducerError::TimedOut), overran),
            (
                run_failed(ended_by_the_host, ErrorClass::Transient),
                overran,
            ),
            (
                wrapped(run_failed(ended_by_the_host, ErrorClass::Transient)),
                overran,
            ),
            // The provider had no answer for now, or the cleanup alone took too long.
            (
                run_failed("the provider is overloaded", ErrorClass::Transient),
                None,
            ),
            (
                wrapped(run_failed(
                    "the provider is overloaded",
                    ErrorClass::Transient,
                )),
                None,
            ),
            (
                provider_rejection(ErrorScope::Model),
                Some(ChunkFault::Failed),
            ),
            (provider_rejection(ErrorScope::CredentialSource), None),
            (provider_stop(backend::PI_CONTENT_FILTER_MESSAGE), certain),
            (
                wrapped(provider_stop(backend::OPENCODE_CONTENT_FILTER_MESSAGE)),
                certain,
            ),
            (over_the_hosts_bound(), certain),
            // Nobody named a filter, so a second try can pass.
            (provider_stop(backend::PI_PROVIDER_STOP_MESSAGE), None),
            (
                provider_stop("pi connection to the provider failed or broke off"),
                None,
            ),
        ] {
            assert_eq!(chunk_fault(&error), fault, "{error:?}");
        }
    }

    fn over_the_hosts_bound() -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::over_host_bound(524_289)
    }

    /// The failures counted and the budget of the next chunk behind each of eight stops. The second request is half as long
    /// already. From there on it is one by one, as behind each other failure, and no count ends the tries.
    #[test]
    fn a_chunk_that_would_fail_again_for_certain_is_halved_at_once_and_then_as_every_other() {
        let chain = vec!["prov/model".to_string()];
        let budget = 32_000;
        let next = |state: &HistorySummarizerDurableState| {
            let retry = state.chunk_retry.as_ref();
            let next =
                crate::history_summarizer_chunk::firing_token_budget(budget, retry, 5, &chain);
            (retry.unwrap().failures, next)
        };
        let stopped = |state: &HistorySummarizerDurableState| {
            record_fault(state, (5, 7), &chain, budget, ChunkFault::Certain)
        };
        let mut state = HistorySummarizerDurableState::default();
        let mut behind_each = Vec::new();
        for _ in 0..8 {
            state = stopped(&state);
            behind_each.push(next(&state));
        }
        assert_eq!(
            behind_each,
            [
                (4, 16_000),
                (5, 8_000),
                (6, 4_000),
                (7, 2_000),
                (8, 1_000),
                (9, 1_000),
                (10, 1_000),
                (11, 1_000),
            ]
        );
        let mut failed = HistorySummarizerDurableState::default();
        for _ in 0..2 {
            failed = record_chunk_failure(&failed, 5, 7, &chain, budget);
        }
        assert_eq!(next(&stopped(&failed)), (4, 16_000), "behind two failures");
        for _ in 0..3 {
            failed = record_chunk_failure(&failed, 5, 7, &chain, budget);
        }
        assert_eq!(next(&stopped(&failed)), (6, 4_000), "behind five");
    }

    #[test]
    fn an_overrun_and_a_failure_are_counted_apart_on_one_chunk() {
        let chain = vec!["prov/model".to_string()];
        let counts = |state: &HistorySummarizerDurableState| {
            state
                .chunk_retry
                .as_ref()
                .map(|retry| (retry.chunk_start, retry.failures, retry.overruns))
        };
        let new = HistorySummarizerDurableState::default();
        let failed = record_chunk_failure(&new, 5, 7, &chain, 8_000);
        let both = record_chunk_overrun(&failed, 5, 6, &chain, 8_000);
        assert_eq!(counts(&both), Some((5, 1, 1)));
        let again = record_chunk_failure(&both, 5, 6, &chain, 8_000);
        assert_eq!(counts(&again), Some((5, 2, 1)));
        let further = record_chunk_overrun(&again, 9, 11, &chain, 8_000);
        assert_eq!(counts(&further), Some((9, 0, 1)));
        let stored_before = serde_json::json!({ "chunk_start": 5, "failures": 3 });
        let read: HistorySummarizerChunkRetry = serde_json::from_value(stored_before).unwrap();
        assert_eq!((read.failures, read.overruns), (3, 0));
    }

    #[test]
    fn refusals_in_a_row_rest_longer_each_time_up_to_eight_minutes() {
        let minutes = |refused_before| refusal_rest_ms(refused_before).map(|rest| rest / 60_000);
        assert_eq!(minutes(0), None);
        assert_eq!([1, 2, 3, 4].map(minutes), [1, 2, 4, 8].map(Some));
        assert_eq!([5, u32::MAX].map(minutes), [8; 2].map(Some));
    }

    /// The first refusal leaves no rest (`selected_range_identity_drift_during_await_rejects_without_cooldown`).
    #[tokio::test]
    async fn a_further_refusal_in_a_row_rests_before_the_next_firing() {
        // Other failures of a publication do not count for the rest: a reservation that hung or a full disk refuses no summary.
        // The model runs from 123 to 500,000, for longer than the first rest. The deadline of a credential's source is a floor of the rest and adds nothing to it.
        for (failed_before, refused_before, held_until, rests_until) in [
            (9, 0, 999, None),
            (1, 1, 999, Some(500_000 + 60_000)),
            (3, 3, 999, Some(500_000 + 4 * 60_000)),
            (3, 3, 700_000, Some(500_000 + 4 * 60_000)),
            (3, 3, 900_000, Some(900_000)),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = std::sync::Arc::new(store(dir.path()));
            seed_prior_history_segment(&store);
            let loaded = store.load("ses").unwrap();
            let mut meta = loaded.meta;
            meta.history_summarizer.consecutive_publish_failures = failed_before;
            meta.history_summarizer.consecutive_refusals = refused_before;
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string()];
            let hook_store = std::sync::Arc::clone(&store);
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Ok(producer_output(history_summarizer_xml("stale summary"))))
                .with_await_output_hook(move || {
                    hook_store.upsert_block_identities_for_test(
                        "ses",
                        [(
                            "m2".to_string(),
                            vec![memory_store::BlockIdentity {
                                kind_tag: "text".to_string(),
                                byte_fingerprint: "m2-content-b".to_string(),
                                ..Default::default()
                            }],
                        )],
                    );
                });

            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.completion_now_ms = || 500_000;
            request.failure_backoff_at_ms = held_until;
            run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();

            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(state.state, HistorySummarizerPhase::Idle);
            assert_eq!(state.consecutive_publish_failures, failed_before + 1);
            assert_eq!(state.consecutive_refusals, refused_before + 1);
            assert_eq!(state.failure_backoff_at_ms, rests_until);
        }
    }

    /// The store was not asked, so the summary was not refused: nothing counts as a refusal and nothing rests, however often it comes.
    #[tokio::test]
    async fn a_retired_snapshot_of_the_caller_is_no_refusal() {
        struct Retired;
        impl HistorySummarizerPublicationFence for Retired {
            fn publish(
                &self,
                _store: &MemoryStore,
                _request: HistorySummarizerPublishRequest<'_>,
            ) -> Result<HistorySummarizerPublishResult, HistorySummarizerPublishError> {
                Err(HistorySummarizerPublishError::CallerFenceRejected {
                    reason: "a newer pass began".to_string(),
                })
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.history_summarizer.consecutive_refusals = 2;
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        for failures in [1, 2] {
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.publication_fence = Some(&Retired);
            let outcome = run_history_summarizer_firing(&mut producer, request).await;
            assert!(
                matches!(
                    outcome,
                    Err(HistorySummarizerDriveError::State(
                        HistorySummarizerStateError::Publish(
                            HistorySummarizerPublishError::CallerFenceRejected { .. }
                        )
                    ))
                ),
                "{outcome:?}"
            );
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(state.state, HistorySummarizerPhase::Idle);
            assert_eq!(state.consecutive_publish_failures, failures);
            assert_eq!(state.consecutive_refusals, 2);
            assert_eq!(state.failure_backoff_at_ms, None);
        }
    }

    #[test]
    fn a_wrapped_source_failure_is_never_a_chunk_failure() {
        let wrap = |primary| {
            HistorySummarizerDriveError::Producer(HistorySummarizerProducerError::CleanupFailed {
                operation: "close",
                primary: Some(Box::new(primary)),
                cleanup: Box::new(HistorySummarizerProducerError::TimedOut),
            })
        };
        assert!(is_chunk_failure(&HistorySummarizerDriveError::Producer(
            provider_rejection(ErrorScope::Model)
        )));
        assert!(is_chunk_failure(&wrap(provider_rejection(
            ErrorScope::Model
        ))));
        assert!(!is_chunk_failure(&HistorySummarizerDriveError::Producer(
            provider_rejection(ErrorScope::CredentialSource)
        )));
        assert!(!is_chunk_failure(&wrap(provider_rejection(
            ErrorScope::CredentialSource
        ))));
        let wrapped =
            HistorySummarizerDriveError::Producer(HistorySummarizerProducerError::CleanupFailed {
                operation: "cancel",
                primary: Some(Box::new(source_run_failure(ErrorClass::Permanent))),
                cleanup: Box::new(HistorySummarizerProducerError::TimedOut),
            });
        assert!(!is_chunk_failure(&wrapped));
        let overflow_scoped =
            HistorySummarizerDriveError::Producer(HistorySummarizerProducerError::RunFailed {
                run_id: "run-1".to_owned(),
                detail: "opencode provider reported an error (status 400)".to_owned(),
                classification: Some(ErrorClassification {
                    class: ErrorClass::ContextOverflow,
                    retry_after_secs: None,
                    scope: ErrorScope::CredentialSource,
                }),
                class_field_present: true,
            });
        assert!(!is_chunk_failure(&overflow_scoped));
    }

    #[tokio::test]
    async fn a_source_failure_whose_cancel_is_unproven_starts_no_further_model() {
        for (cancel, fallback) in [
            (Err(HistorySummarizerProducerError::TimedOut), false),
            (Ok(()), true),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec![
                "amazon-bedrock/model-a".to_owned(),
                "anthropic/model-c".to_owned(),
            ];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Err(source_run_failure(ErrorClass::Transient)))
                .with_cancel_result(cancel)
                .with_start(Ok(run_handle("run-2")))
                .with_output(Ok(producer_output(history_summarizer_xml("other source"))));
            fn completed_at() -> i64 {
                10_000
            }
            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.completion_now_ms = completed_at;
            let result = run_history_summarizer_firing(&mut producer, request).await;
            assert_eq!(result.is_ok(), fallback);
            assert_eq!(
                producer.observed_starts.len(),
                if fallback { 2 } else { 1 },
                "an unproven cancel leaves the first run's effect unknown"
            );
            if !fallback {
                let state = store.load("ses").unwrap().meta.history_summarizer;
                assert_eq!(
                    state.failure_backoff_at_ms,
                    Some(10_000 + 120_000),
                    "the stopped fallback still honors the source's retry"
                );
            }
        }
    }

    #[tokio::test]
    async fn a_failed_fallback_keeps_the_source_retry_deadline() {
        fn completed_at() -> i64 {
            10_000
        }
        let fallback_start_failure = || {
            HistorySummarizerProducerError::tagged_call(
                "provider_error",
                "provider unavailable",
                ErrorClass::Transient,
                None,
            )
        };
        let fallback_output_failure = || HistorySummarizerProducerError::RunFailed {
            run_id: "run-2".to_owned(),
            detail: "opencode provider reported an error (status 503)".to_owned(),
            classification: Some(ErrorClassification {
                class: ErrorClass::Transient,
                retry_after_secs: None,
                scope: ErrorScope::Model,
            }),
            class_field_present: true,
        };
        let scripted: Vec<(&str, ScriptedProducer)> = vec![
            (
                "fallback start fails",
                ScriptedProducer::default()
                    .with_start(Ok(run_handle("run-1")))
                    .with_output(Err(source_run_failure(ErrorClass::Transient)))
                    .with_start(Err(fallback_start_failure())),
            ),
            (
                "fallback output fails",
                ScriptedProducer::default()
                    .with_start(Ok(run_handle("run-1")))
                    .with_output(Err(source_run_failure(ErrorClass::Transient)))
                    .with_start(Ok(run_handle("run-2")))
                    .with_output(Err(fallback_output_failure())),
            ),
            (
                "fallback output fails validation",
                ScriptedProducer::default()
                    .with_start(Ok(run_handle("run-1")))
                    .with_output(Err(source_run_failure(ErrorClass::Transient)))
                    .with_start(Ok(run_handle("run-2")))
                    .with_output(Ok(producer_output("not history_summarizer xml".to_owned()))),
            ),
        ];
        for (case, mut producer) in scripted {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec![
                "amazon-bedrock/model-a".to_owned(),
                "anthropic/model-c".to_owned(),
            ];
            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.completion_now_ms = completed_at;
            let result = run_history_summarizer_firing(&mut producer, request).await;
            assert!(result.is_err(), "{case}");
            assert_eq!(producer.observed_starts.len(), 2, "{case}");
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert!(
                state.failure_backoff_at_ms >= Some(10_000 + 120_000),
                "{case}: the failed firing holds the source's retry deadline, got {:?}",
                state.failure_backoff_at_ms
            );
        }
    }

    /// The firing starts at 123, and the source failure and the refused answer behind it both end at 10,000: the time ahead of the source failure lengthens no cooldown past the hour.
    #[tokio::test]
    async fn a_refused_fallback_behind_a_source_retry_of_an_hour_rests_for_the_hour() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec![
            "amazon-bedrock/model-a".to_owned(),
            "anthropic/model-c".to_owned(),
        ];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(source_run_failure_with_detail(
                ErrorClass::Transient,
                "opencode AWS credential source is unavailable",
                3_600,
            )))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output("not history_summarizer xml".to_owned())));
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.completion_now_ms = || 10_000;
        run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();
        assert_eq!(producer.observed_starts.len(), 2);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.failure_backoff_at_ms, Some(10_000 + 3_600_000));
    }

    #[tokio::test]
    async fn a_reattached_fallback_keeps_the_source_retry_deadline() {
        fn completed_at() -> i64 {
            10_000
        }
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec![
            "amazon-bedrock/model-a".to_owned(),
            "anthropic/model-c".to_owned(),
        ];
        // The hook runs while the fallback is `AwaitingProducer`; the state it captures is
        // what a daemon restart at that moment would reload.
        let captured = std::sync::Arc::new(std::sync::Mutex::new(None));
        let capture = std::sync::Arc::clone(&captured);
        let hook_store = std::sync::Arc::clone(&store);
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(source_run_failure(ErrorClass::Transient)))
            .with_await_output_passthrough()
            .with_start(Ok(run_handle("run-2")))
            .with_await_output_hook(move || {
                let state = hook_store.load("ses").unwrap().meta.history_summarizer;
                *capture.lock().unwrap() = Some(state);
            })
            .with_output(Ok(producer_output(history_summarizer_xml("other source"))));
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.completion_now_ms = completed_at;
        run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap();
        let awaiting = captured
            .lock()
            .unwrap()
            .take()
            .expect("awaiting state captured");
        assert_eq!(awaiting.state, HistorySummarizerPhase::AwaitingProducer);

        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.history_summarizer = awaiting;
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        let mut reattach = ScriptedProducer::default().with_status(Ok(RunState::Missing {
            detail: Some("gone".into()),
        }));
        let mut request = reattach_request(&store, &chunk, &prior);
        request.completion_now_ms = completed_at;
        let outcome = reattach_history_summarizer_producer(&mut reattach, request)
            .await
            .unwrap();
        assert!(matches!(
            outcome,
            HistorySummarizerReattachOutcome::RefireEligible { .. }
        ));
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert!(
            state.failure_backoff_at_ms >= Some(10_000 + 120_000),
            "the reattached fallback's failure holds the source's retry deadline, got {:?}",
            state.failure_backoff_at_ms
        );
    }

    #[tokio::test]
    async fn a_source_failure_on_the_recovery_redrain_holds_its_typed_retry() {
        fn completed_at() -> i64 {
            10_000
        }
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec![
            "amazon-bedrock/model-a".to_owned(),
            "anthropic/model-c".to_owned(),
        ];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::TimedOut))
            .with_output(Err(source_run_failure(ErrorClass::Transient)));
        let reported = crate::summarizer_failures::SummarizerFailures::default();
        let run = reported.admit("pi", "ses");
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.completion_now_ms = completed_at;
        request.summarizer_run = Some(&run);
        let error = run_history_summarizer_firing(&mut producer, request)
            .await
            .unwrap_err();
        assert!(!is_chunk_failure(&error));
        assert_eq!(
            producer.observed_starts.len(),
            1,
            "a re-drain failure ends the firing"
        );
        assert_eq!(
            reported.to_json().expect("the firing failed")["pi"]["models"],
            serde_json::json!([{"position": 1, "cause": "aws_credentials"}])
        );
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            state.failure_backoff_at_ms,
            Some(10_000 + 120_000),
            "the re-drained source failure holds its typed retry-after"
        );
        let first_failed = |cause, runs| {
            Some(ModelFailures {
                model_chain_digest: model_chain_digest(&models),
                models: vec![ModelFailure::new(&models[0], cause)],
                runs,
                unexplained: false,
            })
        };
        assert_eq!(
            state.model_failures,
            first_failed(ModelFailureCause::AwsCredentials, 1),
            "the second look knows more than that the first one timed out"
        );

        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-2")))
            .with_output(Err(HistorySummarizerProducerError::TimedOut))
            .with_output(Err(HistorySummarizerProducerError::TimedOut));
        run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            state.model_failures,
            first_failed(ModelFailureCause::Unavailable, 2)
        );
    }

    #[tokio::test]
    async fn chain_exhausted_all_permanent_records_marker() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "model a is permanently unavailable",
                ErrorClass::Permanent,
                None,
            )))
            .with_start(Err(HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "model b is permanently unavailable",
                ErrorClass::Permanent,
                None,
            )));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(producer.observed_starts.len(), 2);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.failure_backoff_at_ms, Some(999));
        assert!(
            state
                .last_failure
                .as_deref()
                .is_some_and(|detail| detail.starts_with(CHAIN_EXHAUSTED_PERMANENT_PREFIX)),
            "all-permanent chain exhaustion must be visible in durable state: {:?}",
            state.last_failure
        );
    }

    #[test]
    fn a_pause_follows_a_stored_end_and_none_that_reads_as_over() {
        let now = 10 * MAX_BACKOFF_MS;
        let until = |end: i64, pause: i64| {
            let summarizer = HistorySummarizerDurableState {
                failure_backoff_at_ms: Some(end),
                ..Default::default()
            };
            paused_backoff_until(&summarizer, pause, now)
        };
        assert_eq!(until(now + 1, 0), Some(now + 1));
        assert_eq!(until(now, 0), None);
        assert_eq!(until(now, 50), Some(now + 50));
        assert_eq!(until(now - 49, 50), Some(now + 1));
        assert_eq!(until(now - 50, 50), None);
        let hour = now + MAX_BACKOFF_MS;
        assert_eq!(until(hour, 50), Some(hour + 50));
        assert_eq!(until(hour + 1, 50), None);
    }

    /// A cause that nobody has named is bounded like one that has a name, and an outage that the provider answers itself waits no longer than before.
    #[test]
    fn runs_that_end_without_a_named_cause_come_again_less_and_less() {
        let chain = ["prov/model-a".to_string(), "prov/model-b".to_string()];
        let minutes = |runs: u32, causes: &[ModelFailureCause], chain: &[String]| {
            let state = HistorySummarizerDurableState {
                model_failures: Some(ModelFailures {
                    runs,
                    ..failed_models(&["prov/model-a", "prov/model-b"], causes)
                }),
                ..Default::default()
            };
            (HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS + unexplained_pause_ms(&state, chain)) / 60_000
        };
        let unknown = [ModelFailureCause::Unknown];
        let waits: Vec<i64> = (1..=10).map(|n| minutes(n, &unknown, &chain)).collect();
        assert_eq!(waits, [1, 1, 1, 2, 4, 8, 15, 15, 15, 15]);
        assert_eq!(minutes(0, &unknown, &chain), 1, "an earlier release's row");
        assert_eq!(minutes(u32::MAX, &unknown, &chain), 15);

        let busy = [ModelFailureCause::Unavailable; 2];
        assert_eq!(minutes(10, &busy, &chain), 1, "the provider said it");
        assert_eq!(minutes(10, &unknown, &chain[..1]), 1, "another chain");
    }

    /// Rejects a wait by the last attempt alone, and one by the models that the record has room for.
    #[tokio::test]
    async fn a_run_waits_longer_where_any_of_its_attempts_ended_without_a_named_cause() {
        use host_runtime::model_execution::backend::PI_PROVIDER_STOP_MESSAGE;
        type Attempt = fn() -> RunEnds;
        let stopped: Attempt = || vec![Err(provider_stop(PI_PROVIDER_STOP_MESSAGE))];
        let killed: Attempt = || vec![Err(provider_stop("pi backend was terminated by a signal"))];
        let named: Attempt = refused_by_the_provider;
        let cases: [(&[Attempt], i64); 7] = [
            (&[stopped], 60_000),
            (&[stopped, refused_by_validation], 60_000),
            (&[killed, named], 60_000),
            (&[named, named, named, named, killed], 60_000),
            (&[named, timed_out_twice], 0),
            (&[refused_by_validation], 0),
            (&[stopped_by_the_content_filter, refused_by_validation], 0),
        ];
        for (case, (ends, pause)) in cases.into_iter().enumerate() {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models: Vec<String> = (1..=ends.len()).map(|n| format!("prov/{n}")).collect();
            let mut producer = ScriptedProducer::default();
            for (model, end) in models.iter().zip(ends) {
                producer = producer.with_start(Ok(run_handle(model)));
                for output in end() {
                    producer = producer.with_output(output);
                }
            }
            let request = fire_request(&store, "prompt", &models, &chunk, &prior);
            run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();
            assert_eq!(producer.observed_starts.len(), ends.len(), "case {case}");
            let mut state = store.load("ses").unwrap().meta.history_summarizer;
            state.model_failures.as_mut().unwrap().runs = 4;
            assert_eq!(unexplained_pause_ms(&state, &models), pause, "case {case}");
        }
    }

    #[test]
    fn a_session_keeps_failing_behind_eight_runs_that_failed_in_a_row() {
        let chain = ["prov/model-a".to_string(), "prov/model-b".to_string()];
        let keeps_on = |chain: &[String], runs: u32, causes: &[ModelFailureCause]| {
            let state = HistorySummarizerDurableState {
                model_failures: Some(ModelFailures {
                    runs,
                    ..failed_models(&["prov/model-a", "prov/model-b"], causes)
                }),
                ..Default::default()
            };
            keeps_failing(&state, chain)
        };
        let keeps = |runs: u32, causes: &[ModelFailureCause]| keeps_on(&chain, runs, causes);
        let busy = [ModelFailureCause::Unavailable; 2];
        assert!(!keeps(7, &busy), "two models a run, and seven runs");
        assert!(keeps(8, &busy));
        assert!(keeps(9, &busy));
        assert!(!keeps_on(&chain[..1], 8, &busy), "another chain");
        assert!(!keeps_failing(&Default::default(), &chain));

        // The harness has told of the first two by the route, and of no other.
        let told = [
            ModelFailureCause::CredentialMissing,
            ModelFailureCause::HarnessUnavailable,
        ];
        assert!(!keeps(8, &told));
        assert!(keeps(8, &[told[0], ModelFailureCause::TooLong]));
        for cause in [
            ModelFailureCause::Unknown,
            ModelFailureCause::UnusableAnswer,
            ModelFailureCause::CredentialRefused,
        ] {
            assert!(keeps(8, &[cause]), "{cause:?}");
        }
    }

    /// `retry_after_secs` is a floor input: a short value cannot shorten the
    /// history_summarizer schedule, and a longer value pushes the backoff out, to an hour at most.
    #[tokio::test]
    async fn transient_retry_after_only_extends_the_backoff_schedule() {
        for (retry_after_secs, expected_backoff_at_ms) in [
            (5, 123 + HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS),
            (120, 123 + 120_000),
            (3_600, 123 + 3_600_000),
            (3_601, 123 + 3_600_000),
            (u64::MAX, 123 + 3_600_000),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string()];
            let mut producer = ScriptedProducer::default().with_start(Err(
                HistorySummarizerProducerError::tagged_call(
                    "host.provider_error",
                    "rate limited",
                    ErrorClass::Transient,
                    Some(retry_after_secs),
                ),
            ));

            let err = run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await
            .unwrap_err();

            assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(
                state.failure_backoff_at_ms,
                Some(expected_backoff_at_ms),
                "retry_after_secs={retry_after_secs}"
            );
        }
    }

    #[tokio::test]
    async fn auth_required_skips_same_provider_and_tries_different_provider() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec![
            "openai/model-a".to_string(),
            "openai/model-b".to_string(),
            "anthropic/model-c".to_string(),
        ];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "credential needs re-authentication",
                ErrorClass::AuthRequired,
                None,
            )))
            .with_start(Ok(run_handle("run-3")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "different provider summary",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected auth failure to try the different provider fallback");
        };
        assert_eq!(success.model, "anthropic/model-c");
        assert_eq!(
            producer.observed_starts,
            vec![
                (
                    history_summarizer_producer_session_id("proj", "ses", 1),
                    "openai/model-a".to_string()
                ),
                (
                    history_summarizer_producer_session_id("proj", "ses", 2),
                    "anthropic/model-c".to_string()
                ),
            ],
            "same-provider auth alternatives are skipped without opening a producer session"
        );
    }

    /// The first wait timed out. A second look that finds the run's end tells the cause, also where that is unknown; one that finds nothing leaves the timeout.
    #[tokio::test]
    async fn the_second_look_counts_where_it_tells_the_runs_end() {
        let call = |code: &str| {
            HistorySummarizerProducerError::Call(
                crate::history_summarizer_producer::HistorySummarizerCallFailure::untagged(
                    crate::history_summarizer_producer::HistorySummarizerSendOutcome::Terminal,
                    code,
                    "host returned a terminal error (message redacted)",
                ),
            )
        };
        let signaled = || HistorySummarizerProducerError::RunFailed {
            run_id: "run-1".into(),
            detail: "pi backend was terminated by a signal".into(),
            classification: Some(ErrorClassification {
                class: ErrorClass::Permanent,
                retry_after_secs: None,
                scope: ErrorScope::Model,
            }),
            class_field_present: true,
        };
        for (second_look, expected) in [
            (signaled(), ModelFailureCause::Unknown),
            (
                attach_cleanup(
                    signaled(),
                    Err(HistorySummarizerProducerError::TimedOut),
                    "close",
                ),
                ModelFailureCause::Unknown,
            ),
            (call(RUN_MISSING_CODE), ModelFailureCause::Unknown),
            (call("host.overloaded"), ModelFailureCause::Unavailable),
            (
                HistorySummarizerProducerError::UnexpectedStreamEnd,
                ModelFailureCause::Unavailable,
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["openai/model-a".to_owned()];
            let seen = format!("{second_look:?}");
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Err(HistorySummarizerProducerError::TimedOut))
                .with_output(Err(second_look));
            let reported = crate::summarizer_failures::SummarizerFailures::default();
            let run = reported.admit("pi", "ses");
            let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
            request.summarizer_run = Some(&run);
            run_history_summarizer_firing(&mut producer, request)
                .await
                .unwrap_err();
            assert_eq!(
                recorded_failures(&store),
                Some(failed_models(&["openai/model-a"], &[expected])),
                "{seen}"
            );
            assert_eq!(
                reported.to_json().expect("the firing failed")["pi"]["models"],
                serde_json::json!([{"position": 1, "cause": expected}]),
                "{seen}"
            );
        }
    }

    #[test]
    fn each_end_of_a_run_names_its_cause() {
        let run = |class, scope, detail: &str| HistorySummarizerProducerError::RunFailed {
            run_id: "run".into(),
            detail: detail.into(),
            classification: Some(ErrorClassification {
                class,
                retry_after_secs: None,
                scope,
            }),
            class_field_present: true,
        };
        let model = |class| {
            run(
                class,
                ErrorScope::Model,
                "opencode provider reported an error",
            )
        };
        use crate::history_summarizer_producer::host_terminal_for_test;
        let cause = |err: &HistorySummarizerProducerError, model: &str| {
            model_failure_cause(err, "opencode", model)
        };
        for (class, expected) in [
            (
                ErrorClass::AuthRequired,
                ModelFailureCause::CredentialRefused,
            ),
            (ErrorClass::Transient, ModelFailureCause::Unavailable),
            (ErrorClass::Permanent, ModelFailureCause::Refused),
            (ErrorClass::ContextOverflow, ModelFailureCause::TooLong),
        ] {
            assert_eq!(cause(&model(class), "openai/a"), expected, "{class:?}");
        }
        for (class, expected) in [
            (ErrorClass::AuthRequired, ModelFailureCause::AwsLogin),
            (ErrorClass::Transient, ModelFailureCause::AwsCredentials),
            (ErrorClass::Permanent, ModelFailureCause::AwsCredentials),
        ] {
            let source = run(
                class,
                ErrorScope::CredentialSource,
                "opencode AWS credential source is unavailable",
            );
            assert_eq!(cause(&source, "amazon-bedrock/a"), expected, "{class:?}");
        }
        assert_eq!(
            cause(&HistorySummarizerProducerError::TimedOut, "openai/a"),
            ModelFailureCause::Unavailable
        );
        assert_eq!(
            cause(&host_rejected_start("rejected"), "openai/a"),
            ModelFailureCause::Unknown
        );
        // Permanent as well: the provider ended the answer, which says nothing of the model's name, the credential or the
        // account.
        for stopped in [
            host_runtime::model_execution::backend::PI_PROVIDER_STOP_MESSAGE,
            host_runtime::model_execution::backend::PI_CONTENT_FILTER_MESSAGE,
            host_runtime::model_execution::backend::OPENCODE_CONTENT_FILTER_MESSAGE,
        ] {
            let stopped = run(ErrorClass::Permanent, ErrorScope::Model, stopped);
            let expected = ModelFailureCause::UnusableAnswer;
            assert_eq!(cause(&stopped, "openai/a"), expected, "{stopped:?}");
        }
        for class in [ErrorClass::Permanent, ErrorClass::Transient] {
            for detail in [
                "pi could not reach the provider",
                "opencode could not reach the provider",
                "opencode could not reach the provider before it exited with status 1",
            ] {
                let unreached = run(class, ErrorScope::Model, detail);
                assert_eq!(
                    cause(&unreached, "openai/a"),
                    ModelFailureCause::Unavailable
                );
            }
        }
        // Permanent as well, but nobody is known to have refused anything: the host or the harness lost the run, or an error
        // event of a stream has a text that names no other class.
        for lost in [
            "pi backend was terminated by a signal",
            "pi backend exited with status 1",
            "pi backend run could not start (permission denied)",
            "opencode backend output rejected: line 3",
            "opencode backend exceeded its bounded output limit",
            "pi connection to the provider failed or broke off",
            "pi reported an error without a reason",
            "opencode provider reported an error inside its answer (invalid_request_error) before it exited with status 1",
            "opencode provider reported an error inside its answer (response.failed)",
        ] {
            let lost = run(ErrorClass::Permanent, ErrorScope::Model, lost);
            assert_eq!(
                cause(&lost, "openai/a"),
                ModelFailureCause::Unknown,
                "{lost:?}"
            );
        }
        // A second run is worth a try behind each of these, and only the first four tell of the provider.
        for (detail, expected) in [
            (
                "opencode provider reported an error (status 429) before it exited with status 1",
                ModelFailureCause::Unavailable,
            ),
            (
                "opencode provider reported an error inside its answer (overloaded_error) before it exited with status 1",
                ModelFailureCause::Unavailable,
            ),
            (
                "pi backend timed out after 90s",
                ModelFailureCause::Unavailable,
            ),
            (
                "opencode backend exited with status 1",
                ModelFailureCause::Unavailable,
            ),
            (
                "pi backend output capture failed",
                ModelFailureCause::Unknown,
            ),
            (
                "opencode connection to the provider failed or broke off",
                ModelFailureCause::Unknown,
            ),
            (
                "aggregate retained budget is exhausted",
                ModelFailureCause::Unknown,
            ),
            (
                "run completed (stop) but the cleanup failed; success withheld",
                ModelFailureCause::Unknown,
            ),
        ] {
            let ended = run(ErrorClass::Transient, ErrorScope::Model, detail);
            assert_eq!(cause(&ended, "openai/a"), expected, "{detail}");
        }
        let no_provider = || {
            HistorySummarizerProducerError::Call(
                crate::history_summarizer_producer::HistorySummarizerCallFailure::untagged(
                    crate::history_summarizer_producer::HistorySummarizerSendOutcome::NotSent,
                    INVALID_MODEL_CODE,
                    "model 'gpt-6' is not in canonical provider/model form",
                ),
            )
        };
        for refused in [
            no_provider(),
            attach_cleanup(
                no_provider(),
                Err(HistorySummarizerProducerError::TimedOut),
                "close",
            ),
        ] {
            assert_eq!(cause(&refused, "gpt-6"), ModelFailureCause::Refused);
        }

        // One answer of the host for another key, a missing one and a provider it cannot call.
        let unadmitted = host_terminal_for_test("credential_unavailable");
        for (model, expected) in [
            ("openai/a", ModelFailureCause::CredentialMissing),
            ("openrouter/a", ModelFailureCause::ProviderUnsupported),
        ] {
            assert_eq!(cause(&unadmitted, model), expected, "{model}");
            // A harness that cannot run refuses whatever the credential is.
            assert_eq!(
                cause(&host_terminal_for_test("harness_unavailable"), model),
                ModelFailureCause::HarnessUnavailable,
                "{model}"
            );
        }
        // A run that ends names its reason.
        for (reason, expected) in [
            ("closure_incomplete", ModelFailureCause::HarnessUnavailable),
            ("credential_missing", ModelFailureCause::CredentialMissing),
            (
                "credential_value_too_large; additionally a cleanup failed",
                ModelFailureCause::CredentialMissing,
            ),
            (
                "provider_unsupported",
                ModelFailureCause::ProviderUnsupported,
            ),
        ] {
            let ended = run(
                ErrorClass::Permanent,
                ErrorScope::Model,
                &format!("opencode {HARNESS_UNAVAILABLE_DETAIL}{reason}"),
            );
            for model in ["openai/a", "anthropic/a"] {
                assert_eq!(cause(&ended, model), expected, "{model}, {reason}");
            }
        }

        let closed = attach_cleanup(
            model(ErrorClass::AuthRequired),
            Err(HistorySummarizerProducerError::TimedOut),
            "close",
        );
        assert_eq!(
            cause(&closed, "openai/a"),
            ModelFailureCause::CredentialRefused,
            "a failed cleanup does not hide the run's own end"
        );
    }

    /// The plugins hold a text for each cause of `summarizer-causes.json`; these are the daemon's causes.
    #[test]
    fn the_plugins_have_words_for_each_cause() {
        use ModelFailureCause::*;
        let every = [
            CredentialMissing,
            CredentialRefused,
            AwsLogin,
            AwsCredentials,
            ProviderUnsupported,
            Unavailable,
            Refused,
            HarnessUnavailable,
            TooLong,
            UnusableAnswer,
            Unknown,
        ];
        // A new cause has to be named here, and so in the fixture.
        let _listed = |cause: ModelFailureCause| match cause {
            CredentialMissing | CredentialRefused | AwsLogin | AwsCredentials
            | ProviderUnsupported | Unavailable | Refused | HarnessUnavailable | TooLong
            | UnusableAnswer | Unknown => (),
        };
        let known: Vec<ModelFailureCause> =
            serde_json::from_str(include_str!("../assets/summarizer-causes.json")).unwrap();
        assert_eq!(known, every);
    }

    #[tokio::test]
    async fn a_firing_without_a_summary_names_its_models_until_one_answers() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["openai/model-a".to_string(), "prov/model-b".to_string()];
        let failures = || {
            let state = store.load("ses").unwrap().meta.history_summarizer;
            state.model_failures
        };
        let refused_key = || {
            Err(HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "credential needs re-authentication",
                ErrorClass::AuthRequired,
                None,
            ))
        };

        let both = |runs| {
            Some(ModelFailures {
                runs,
                ..failed_models(
                    &["openai/model-a", "prov/model-b"],
                    &[
                        ModelFailureCause::CredentialRefused,
                        ModelFailureCause::UnusableAnswer,
                    ],
                )
            })
        };
        for runs in 1..=2 {
            let mut producer = ScriptedProducer::default()
                .with_start(refused_key())
                .with_start(Ok(run_handle("run-2")))
                .with_output(Ok(producer_output(flat_history_summarizer_xml("flat"))));
            run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await
            .expect_err("no model gave a summary");
            assert_eq!(failures(), both(runs), "two models, and one more run");
        }

        // The first model fails again. While the second one runs, the last firing's failures stand.
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let (seen_by_hook, hook_store) = (std::sync::Arc::clone(&seen), store.clone());
        let mut producer = ScriptedProducer::default()
            .with_start(refused_key())
            .with_start(Ok(run_handle("run-4")))
            .with_await_output_hook(move || {
                let state = hook_store.load("ses").unwrap().meta.history_summarizer;
                *seen_by_hook.lock().unwrap() = state.model_failures;
            })
            .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
        run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .expect("the second model answers");
        assert_eq!(*seen.lock().unwrap(), both(2));
        assert_eq!(failures(), None, "a model that answers clears them");
    }

    fn auth_required(message: &str) -> HistorySummarizerProducerError {
        HistorySummarizerProducerError::tagged_call(
            "host.provider_error",
            message,
            ErrorClass::AuthRequired,
            None,
        )
    }

    fn recorded_failures(store: &MemoryStore) -> Option<ModelFailures> {
        let state = store.load("ses").unwrap().meta.history_summarizer;
        state.model_failures
    }

    fn seed_failures(store: &MemoryStore, failures: &Option<ModelFailures>) {
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.history_summarizer.model_failures = failures.clone();
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
    }

    /// What the daemon reports when the producer is closed, which a cancellation of the firing can cut off.
    type ReportedAtClose = std::sync::Arc<std::sync::Mutex<Option<serde_json::Value>>>;

    fn report_at_close(
        producer: ScriptedProducer,
        reported: &crate::summarizer_failures::SummarizerFailures,
    ) -> (ScriptedProducer, ReportedAtClose) {
        let seen = ReportedAtClose::default();
        let (reported, seen_by_hook) = (reported.clone(), std::sync::Arc::clone(&seen));
        let producer = producer.with_close_hook(move || {
            *seen_by_hook.lock().unwrap() = reported.to_json();
        });
        (producer, seen)
    }

    /// A run fails in its answer: with a fallback behind it the last firing's failures stand, and without one the new ones replace them.
    #[tokio::test]
    async fn a_failed_answer_is_recorded_and_reported_when_the_firing_ends_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["openai/a".to_string(), "anthropic/b".to_string()];
        let older = Some(failed_models(
            &["prov/older"],
            &[ModelFailureCause::TooLong],
        ));
        seed_failures(&store, &older);
        let ended = |class, detail: &str| {
            Err(HistorySummarizerProducerError::RunFailed {
                run_id: "run".to_owned(),
                detail: detail.to_owned(),
                classification: Some(ErrorClassification {
                    class,
                    retry_after_secs: None,
                    scope: ErrorScope::Model,
                }),
                class_field_present: true,
            })
        };
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let (seen_by_hook, hook_store) = (std::sync::Arc::clone(&seen), store.clone());
        let producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_await_output_passthrough()
            .with_output(ended(
                ErrorClass::AuthRequired,
                "opencode provider reported an error (status 401)",
            ))
            .with_start(Ok(run_handle("run-2")))
            .with_await_output_hook(move || {
                *seen_by_hook.lock().unwrap() = recorded_failures(&hook_store);
            })
            .with_output(ended(
                ErrorClass::Permanent,
                "opencode provider reported an error (status 404)",
            ));
        let reported = crate::summarizer_failures::SummarizerFailures::default();
        let (mut producer, at_close) = report_at_close(producer, &reported);
        let run = reported.admit("opencode", "ses");
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.summarizer_run = Some(&run);
        run_history_summarizer_firing(&mut producer, request)
            .await
            .expect_err("no model gave a summary");
        assert_eq!(*seen.lock().unwrap(), older, "a fallback follows");
        assert_eq!(
            recorded_failures(&store),
            Some(failed_models(
                &["openai/a", "anthropic/b"],
                &[
                    ModelFailureCause::CredentialRefused,
                    ModelFailureCause::Refused
                ],
            ))
        );
        let told = Some(serde_json::json!({"opencode": {
            "model_chain_digest": model_chain_digest(&models),
            "models": [
                {"position": 1, "cause": "credential_refused"},
                {"position": 2, "cause": "refused"},
            ],
        }}));
        assert_eq!(reported.to_json(), told);
        assert_eq!(*at_close.lock().unwrap(), told, "ahead of the close");
        assert_eq!(reported.unsettled_for_test(), 0);
    }

    /// The first model's answer is refused while a fallback follows, and the fallback's summary clears the row and the report.
    #[tokio::test]
    async fn a_refused_answer_keeps_the_last_failures_until_the_fallback_answers() {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(store(dir.path()));
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["openai/a".to_string(), "anthropic/b".to_string()];
        let older = Some(failed_models(
            &["prov/older"],
            &[ModelFailureCause::TooLong],
        ));
        seed_failures(&store, &older);
        let reported = crate::summarizer_failures::SummarizerFailures::default();
        reported
            .admit("pi", "other")
            .failed("older", [(1, ModelFailureCause::TooLong)].into_iter());
        let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
        let (seen_by_hook, hook_store) = (std::sync::Arc::clone(&seen), store.clone());
        let producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_await_output_passthrough()
            .with_output(Ok(producer_output(flat_history_summarizer_xml("flat"))))
            .with_start(Ok(run_handle("run-2")))
            .with_await_output_hook(move || {
                *seen_by_hook.lock().unwrap() = recorded_failures(&hook_store);
            })
            .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
        let (mut producer, at_close) = report_at_close(producer, &reported);
        let run = reported.admit("pi", "ses");
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.summarizer_run = Some(&run);
        run_history_summarizer_firing(&mut producer, request)
            .await
            .expect("the fallback answers");
        assert_eq!(*seen.lock().unwrap(), older);
        assert_eq!(recorded_failures(&store), None);
        assert_eq!(*at_close.lock().unwrap(), None, "ahead of the close");
        assert_eq!(reported.to_json(), None);
    }

    /// Five models are tried and four are kept. The first one's name is no name that the store keeps as it is, and each still has its place.
    #[tokio::test]
    async fn the_first_four_failed_models_are_kept_with_their_places() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let secret = "/password=hunter-two";
        let long = format!("custom/{}{secret}", "m".repeat(512 - 7 - secret.len()));
        assert_eq!(long.len(), 512);
        let models = [
            long.as_str(),
            "openai/b",
            "openai/c",
            "google/d",
            "prov/e",
            "other/f",
        ]
        .map(str::to_owned);
        let mut producer = ScriptedProducer::default();
        for _ in 0..5 {
            producer = producer.with_start(Err(auth_required("no key")));
        }
        let reported = crate::summarizer_failures::SummarizerFailures::default();
        let run = reported.admit("pi", "ses");
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.summarizer_run = Some(&run);
        run_history_summarizer_firing(&mut producer, request)
            .await
            .expect_err("no model gave a summary");
        assert_eq!(producer.observed_starts.len(), 5, "one provider is skipped");
        let kept = recorded_failures(&store).expect("the firing failed").models;
        let names: Vec<&str> = kept.iter().map(|failure| failure.model.as_str()).collect();
        assert_eq!(names[1..], ["openai/b", "google/d", "prov/e"]);
        assert!(names[0].starts_with("custom/mmm"), "{}", names[0]);
        assert!(!names[0].contains("hunter-two"), "{}", names[0]);
        assert!(memory_store::serialized_str_len(names[0]) <= 512);
        let places = &reported.to_json().unwrap()["pi"]["models"];
        assert_eq!(
            *places,
            serde_json::json!([1, 2, 4, 5].map(|position| {
                serde_json::json!({"position": position, "cause": "credential_refused"})
            }))
        );
    }

    #[tokio::test]
    async fn a_refused_placeholder_leaves_the_model_failures() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["openai/a".to_string(), "anthropic/b".to_string()];
        let failures = Some(failed_models(
            &["openai/a", "anthropic/b"],
            &[
                ModelFailureCause::Refused,
                ModelFailureCause::CredentialMissing,
            ],
        ));
        seed_failures(&store, &failures);
        let mut placeholder = crate::history_summarizer_chunk::PlaceholderProducer::new(
            flat_history_summarizer_xml("Messages 2-3 were not summarized."),
        );
        let reported = crate::summarizer_failures::SummarizerFailures::default();
        let run = reported.admit("pi", "ses");
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.summarizer_run = Some(&run);
        let error = run_history_summarizer_firing(&mut placeholder, request)
            .await
            .expect_err("validation refuses it");
        assert!(matches!(error, HistorySummarizerDriveError::Validation(_)));
        let counted = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(counted.chunk_retry.map(|retry| retry.failures), Some(1));
        assert_eq!(recorded_failures(&store), failures);
        assert_eq!(reported.to_json(), None, "no model ran");
        assert_eq!(reported.unsettled_for_test(), 0, "nor is one to be resumed");
    }

    #[tokio::test]
    async fn the_daemons_placeholder_leaves_the_model_failures() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["openai/model-a".to_string()];
        let failures = Some(failed_models(
            &["openai/model-a"],
            &[ModelFailureCause::Refused],
        ));
        seed_failures(&store, &failures);

        let mut placeholder = crate::history_summarizer_chunk::PlaceholderProducer::new(
            history_summarizer_xml("Messages 2-3 were not summarized."),
        );
        let reported = crate::summarizer_failures::SummarizerFailures::default();
        reported
            .admit("pi", "other")
            .failed("chain", [(1, ModelFailureCause::Refused)].into_iter());
        let warned = reported.to_json();
        let run = reported.admit("pi", "ses");
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.summarizer_run = Some(&run);
        run_history_summarizer_firing(&mut placeholder, request)
            .await
            .expect("the placeholder publishes");
        assert_eq!(reported.to_json(), warned);
        assert_eq!(reported.unsettled_for_test(), 0);
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.model_failures, failures);
    }

    /// The host refuses a send before a model runs, for its provider's credential or for the harness. The firing ends
    /// there: the text goes to no other provider that the chain names, since the user has not asked for that. The
    /// refusals take the conversion that a real connection's failures take.
    #[tokio::test]
    async fn a_refused_send_ends_the_firing_at_the_first_model() {
        use crate::history_summarizer_producer::host_terminal_for_test;
        for (code, cause) in [
            (
                "credential_unavailable",
                ModelFailureCause::CredentialMissing,
            ),
            ("harness_unavailable", ModelFailureCause::HarnessUnavailable),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = ["openai/model-a", "openai/model-b", "anthropic/model-c"]
                .map(str::to_owned)
                .to_vec();
            let mut producer = ScriptedProducer::default()
                .with_start(Err(host_terminal_for_test(code)))
                .with_start(Ok(run_handle("run-answered")))
                .with_output(Ok(producer_output(history_summarizer_xml(
                    "the other provider's summary",
                ))));
            run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await
            .unwrap_err();
            let started: Vec<&str> = producer
                .observed_starts
                .iter()
                .map(|(_, model)| model.as_str())
                .collect();
            assert_eq!(started, ["openai/model-a"], "{code}");
            let state = store.load("ses").unwrap().meta.history_summarizer;
            let failures = state.model_failures.expect("the send was refused");
            assert_eq!(failures.models.len(), 1, "{code}");
            assert_eq!(failures.models[0].cause, cause, "{code}");
        }
    }

    #[tokio::test]
    async fn auth_required_all_same_provider_records_marker() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["openai/model-a".to_string(), "openai/model-b".to_string()];
        let mut producer = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "credential needs re-authentication",
                ErrorClass::AuthRequired,
                None,
            ),
        ));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(producer.observed_starts.len(), 1);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert!(
            state
                .last_failure
                .as_deref()
                .is_some_and(|detail| detail.starts_with(AUTH_REQUIRED_PREFIX)),
            "same-provider auth exhaustion must be visible in durable state: {:?}",
            state.last_failure
        );
    }

    #[tokio::test]
    async fn tagged_context_overflow_short_circuits_chain() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default().with_start(Err(
            HistorySummarizerProducerError::tagged_call(
                "host.provider_error",
                "context window exceeded",
                ErrorClass::ContextOverflow,
                None,
            ),
        ));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(producer.observed_starts.len(), 1);
    }

    #[tokio::test]
    async fn untagged_error_uses_deprecated_heuristic_and_counts_it() {
        crate::history_summarizer_producer::reset_deprecated_heuristic_uses_for_test();
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(host_rejected_start("provider overloaded")))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "heuristic fallback",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        assert!(matches!(
            outcome,
            HistorySummarizerDriveOutcome::Completed(_)
        ));
        assert!(
            crate::history_summarizer_producer::deprecated_heuristic_uses() >= 1,
            "an untagged producer error must increment the migration counter"
        );
    }

    #[tokio::test]
    async fn tagged_error_ignores_contradicting_heuristic_text() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Err(HistorySummarizerProducerError::tagged_call(
                "host.context_overflow",
                "overflow text would block retry under the deprecated heuristic",
                ErrorClass::Permanent,
                None,
            )))
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "tag wins summary",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected permanent tag to advance despite overflow text");
        };
        assert_eq!(success.model, "prov/model-b");
    }

    #[tokio::test]
    async fn reattach_terminal_redrains_from_start_without_second_send() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        seed_awaiting_history_summarizer(&store);
        let mut producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Terminal))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "terminal replay summary",
            ))));

        let outcome = reattach_history_summarizer_producer(
            &mut producer,
            reattach_request(&store, &chunk, &prior),
        )
        .await
        .unwrap();
        assert!(matches!(
            outcome,
            HistorySummarizerReattachOutcome::Published(_)
        ));
        assert!(
            producer.observed_starts.is_empty(),
            "reattach publishes replayed output without a second session.send"
        );
        assert_eq!(producer.observed_sessions, vec!["producer-session"]);
        assert_eq!(producer.await_run_ids, vec!["run-1"]);
        let c2 = store.load_history_segments("ses").unwrap().pop().unwrap();
        assert_eq!(c2.p1.as_deref(), Some("terminal replay summary"));
    }

    /// A run that is taken up again keeps its place: its summary says nothing against a run that was admitted behind it and failed.
    #[tokio::test]
    async fn a_reattached_summary_clears_only_a_failure_from_before_its_run() {
        for failed_first in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            seed_awaiting_history_summarizer(&store);
            let reported = crate::summarizer_failures::SummarizerFailures::default();
            let fail = || {
                reported
                    .admit("pi", "another session")
                    .failed("chain", [(1, ModelFailureCause::Refused)].into_iter());
            };
            if failed_first {
                fail();
            }
            reported.admit("pi", "ses").started();
            if !failed_first {
                fail();
            }
            let run = reported.resume("pi", "ses");
            let mut request = reattach_request(&store, &chunk, &prior);
            request.summarizer_run = Some(&run);
            let mut producer = ScriptedProducer::default()
                .with_status(Ok(RunState::Terminal))
                .with_output(Ok(producer_output(history_summarizer_xml("a summary"))));
            reattach_history_summarizer_producer(&mut producer, request)
                .await
                .unwrap();
            assert_eq!(reported.to_json().is_none(), failed_first);
        }
    }

    #[tokio::test]
    async fn reattach_equal_length_identity_drift_rejects_before_publish() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        seed_awaiting_history_summarizer(&store);
        store.upsert_block_identities_for_test(
            "ses",
            [(
                "m2".to_string(),
                vec![memory_store::BlockIdentity {
                    kind_tag: "text".to_string(),
                    byte_fingerprint: "m2-content-b".to_string(),
                    ..Default::default()
                }],
            )],
        );
        let mut producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Terminal))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "stale replay summary",
            ))));

        let error = reattach_history_summarizer_producer(
            &mut producer,
            reattach_request(&store, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(
            error,
            HistorySummarizerDriveError::State(HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::FenceRejected { .. }
            ))
        ));
        let loaded = store.load("ses").unwrap();
        assert_eq!(
            loaded.meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
        assert_eq!(loaded.meta.history_summarizer.failure_backoff_at_ms, None);
        assert_eq!(loaded.meta.publication_floor_ordinal, None);
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    }

    #[tokio::test]
    async fn concurrent_lineages_reattach_and_publish_in_isolated_sessions() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let left_lineage = "lineage-ZiDxmBSjhQbv";
        let right_lineage = "lineage-OPeZDtvlh9LD";
        let left_producer_session = history_summarizer_producer_session_id("proj", left_lineage, 1);
        let right_producer_session =
            history_summarizer_producer_session_id("proj", right_lineage, 1);
        assert_ne!(left_producer_session, right_producer_session);

        for (lineage, producer_session, run_id) in [
            (left_lineage, left_producer_session.as_str(), "run-left"),
            (right_lineage, right_producer_session.as_str(), "run-right"),
        ] {
            store
                .replace_history_segments(lineage, &[comp(1, 1, 1, "m1", "C1 summary")])
                .unwrap();
            let fired = match fire(
                &HistorySummarizerDurableState::default(),
                2,
                4,
                "fp".into(),
                test_selected_range_identities(),
                0,
                HistorySegmentSetGeneration::new(1),
                1,
            )
            .unwrap()
            {
                FireOutcome::Fired(state) => state,
                FireOutcome::Busy(_) => unreachable!(),
            };
            let awaiting = producer_started(
                &fired,
                producer_session.to_string(),
                run_id.to_string(),
                "pi".into(),
            )
            .unwrap();
            store
                .commit_with_block_identities_for_test(
                    lineage,
                    None,
                    &CoreState::empty(),
                    &test_meta_with_history_summarizer(awaiting),
                    &test_selected_identity_delta(),
                )
                .unwrap();
        }

        let mut left_producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Terminal))
            .with_output(Ok(producer_output(history_summarizer_xml("left summary"))));
        let mut right_producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Terminal))
            .with_output(Ok(producer_output(history_summarizer_xml("right summary"))));
        let left_request = HistorySummarizerReattachRequest {
            store: &store,
            session_id: left_lineage,
            project_path: "git:proj",
            observed_chunk_fingerprint: "fp",
            validation_chunk: &chunk,
            boundary_dates: empty_boundary_dates(),
            prior_history_segments: &prior,
            validate_options: validate_options(),
            publication_floor_ordinal: 4,
            now_ms: 123,
            failure_backoff_at_ms: 999,
            completion_now_ms: || 123,
            publication_fence: None,
            memory_reviewer_handoff: None,
            cancelled: None,
            summarizer_run: None,
            host_runs: None,
        };
        let right_request = HistorySummarizerReattachRequest {
            store: &store,
            session_id: right_lineage,
            project_path: "git:proj",
            observed_chunk_fingerprint: "fp",
            validation_chunk: &chunk,
            boundary_dates: empty_boundary_dates(),
            prior_history_segments: &prior,
            validate_options: validate_options(),
            publication_floor_ordinal: 4,
            now_ms: 123,
            failure_backoff_at_ms: 999,
            completion_now_ms: || 123,
            publication_fence: None,
            memory_reviewer_handoff: None,
            cancelled: None,
            summarizer_run: None,
            host_runs: None,
        };

        let (left, right) = tokio::join!(
            reattach_history_summarizer_producer(&mut left_producer, left_request),
            reattach_history_summarizer_producer(&mut right_producer, right_request),
        );

        assert!(matches!(
            left.unwrap(),
            HistorySummarizerReattachOutcome::Published(_)
        ));
        assert!(matches!(
            right.unwrap(),
            HistorySummarizerReattachOutcome::Published(_)
        ));
        assert_eq!(left_producer.observed_sessions, vec![left_producer_session]);
        assert_eq!(
            right_producer.observed_sessions,
            vec![right_producer_session]
        );
        let left_tail = store
            .load_history_segments(left_lineage)
            .unwrap()
            .pop()
            .unwrap();
        let right_tail = store
            .load_history_segments(right_lineage)
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(left_tail.p1.as_deref(), Some("left summary"));
        assert_eq!(right_tail.p1.as_deref(), Some("right summary"));
    }

    #[tokio::test]
    async fn reattach_missing_abandons_and_releases_single_flight() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let fired = match fire(
            &HistorySummarizerDurableState::default(),
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            0,
            HistorySegmentSetGeneration::default(),
            1,
        )
        .unwrap()
        {
            FireOutcome::Fired(state) => state,
            FireOutcome::Busy(_) => unreachable!(),
        };
        let awaiting = producer_started(
            &fired,
            "producer-session".into(),
            "run-1".into(),
            "pi".into(),
        )
        .unwrap();
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(awaiting),
                &test_selected_identity_delta(),
            )
            .unwrap();
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let mut producer = ScriptedProducer::default().with_status(Ok(RunState::Missing {
            detail: Some("gone".into()),
        }));

        let outcome = reattach_history_summarizer_producer(
            &mut producer,
            reattach_request(&store, &chunk, &prior),
        )
        .await
        .unwrap();
        assert_eq!(
            outcome,
            HistorySummarizerReattachOutcome::RefireEligible { firing_seq: 1 }
        );
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert!(matches!(
            fire(
                &state,
                2,
                4,
                "fp2".into(),
                Vec::new(),
                0,
                HistorySegmentSetGeneration::default(),
                2,
            )
            .unwrap(),
            FireOutcome::Fired(_)
        ));
    }

    #[tokio::test]
    async fn producer_timeout_redrain_recovers_completed_run_without_abandon() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::TimedOut))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "recovered summary",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();
        assert!(matches!(
            outcome,
            HistorySummarizerDriveOutcome::Completed(_)
        ));
        assert_eq!(producer.await_run_ids, vec!["run-1", "run-1"]);
        assert!(
            producer.cancels.is_empty(),
            "successful recovery must not abandon the run"
        );
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.failure_backoff_at_ms, None);
        assert_eq!(state.last_failure, None);
        let c2 = store.load_history_segments("ses").unwrap().pop().unwrap();
        assert_eq!(c2.p1.as_deref(), Some("recovered summary"));
    }

    #[tokio::test]
    async fn producer_timeout_recovery_timeout_abandons_and_best_effort_cancels() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::TimedOut))
            .with_output(Err(HistorySummarizerProducerError::TimedOut));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(producer.await_run_ids, vec!["run-1", "run-1"]);
        assert_eq!(producer.cancels, vec!["run-1"]);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.failure_backoff_at_ms, Some(999));
        let detail = state.last_failure.expect("failure detail recorded");
        assert!(
            detail.contains("timed out; recovery re-drain also failed")
                && detail.contains("prov/model-a"),
            "durable failure detail keeps the timeout + recovery cause: {detail}"
        );
    }

    #[tokio::test]
    async fn cancel_and_close_failures_surface_without_corrupting_abandon() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::tagged_call(
                "provider_error",
                "model gone",
                ErrorClass::Permanent,
                None,
            )))
            .with_cancel_result(Err(HistorySummarizerProducerError::TimedOut))
            .with_close_result(Err(HistorySummarizerProducerError::TimedOut));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        let HistorySummarizerDriveError::Producer(producer_err) = err else {
            panic!("expected producer error, got {err:?}");
        };
        assert_eq!(
            producer_err.classification().map(|c| c.class),
            Some(ErrorClass::Permanent),
            "cleanup failures must not change the primary retry policy"
        );
        let rendered = producer_err.to_string();
        assert!(
            rendered.contains("model gone") && rendered.contains("cleanup also failed"),
            "both diagnostics must survive: {rendered}"
        );
        assert_eq!(producer.cancels, vec!["run-1"]);
        assert_eq!(producer.closes, 1);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            state.state,
            HistorySummarizerPhase::Idle,
            "the durable abandon transition survives cleanup failures"
        );
        assert!(state.failure_backoff_at_ms.is_some());
        assert!(
            state
                .last_failure
                .expect("failure detail recorded")
                .contains("producer output")
        );
    }

    /// An unconfirmed cancellation cannot authorize another billable run.
    #[tokio::test]
    async fn unconfirmed_cancellation_stops_the_fallback_chain() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::tagged_call(
                "provider_error",
                "provider overloaded",
                ErrorClass::Transient,
                None,
            )))
            .with_cancel_result(Err(HistorySummarizerProducerError::tagged_call(
                "teardown_unconfirmed",
                "the harness process group could not be confirmed stopped",
                ErrorClass::Transient,
                None,
            )));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        let HistorySummarizerDriveError::Producer(producer_err) = err else {
            panic!("expected producer error, got {err:?}");
        };
        let rendered = producer_err.to_string();
        assert!(
            rendered.contains("teardown_unconfirmed"),
            "the unconfirmed cancellation must surface: {rendered}"
        );
        assert_eq!(producer.cancels, vec!["run-1"]);
        assert_eq!(
            producer.observed_starts.len(),
            1,
            "the fallback chain must not start another run"
        );
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            state.state,
            HistorySummarizerPhase::Idle,
            "the durable abandon transition still lands"
        );
        assert!(state.failure_backoff_at_ms.is_some());
    }

    /// Only `Ok(())` from cancel proves the provider run stopped. Every untagged
    /// cancel failure, whatever its send outcome or terminal code, leaves the run
    /// unproven and must not authorize a second billable run.
    #[tokio::test]
    async fn unproven_cancel_failures_never_authorize_fallback() {
        for (outcome, code) in [
            (
                HistorySummarizerSendOutcome::NotSent,
                "cancel_transport_failure",
            ),
            (
                HistorySummarizerSendOutcome::OutcomeUnknown,
                "cancel_transport_failure",
            ),
            (HistorySummarizerSendOutcome::Terminal, "queue_full"),
            (HistorySummarizerSendOutcome::Terminal, "closed"),
            (
                HistorySummarizerSendOutcome::Terminal,
                "teardown_unconfirmed",
            ),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let store = store(dir.path());
            seed_prior_history_segment(&store);
            let chunk = history_summarizer_chunk();
            let prior = prior_ranges();
            let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
            let mut producer = ScriptedProducer::default()
                .with_start(Ok(run_handle("run-1")))
                .with_output(Err(HistorySummarizerProducerError::tagged_call(
                    "provider_error",
                    "provider overloaded",
                    ErrorClass::Transient,
                    None,
                )))
                .with_cancel_result(Err(HistorySummarizerProducerError::Call(
                    crate::history_summarizer_producer::HistorySummarizerCallFailure::untagged(
                        outcome,
                        code,
                        "cancel did not prove the run stopped",
                    ),
                )));

            let err = run_history_summarizer_firing(
                &mut producer,
                fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
            )
            .await
            .unwrap_err();

            assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
            assert_eq!(producer.cancels, vec!["run-1"]);
            assert_eq!(
                producer.observed_starts.len(),
                1,
                "{outcome:?} `{code}` cancellation must not start a second billable run"
            );
            let state = store.load("ses").unwrap().meta.history_summarizer;
            assert_eq!(state.state, HistorySummarizerPhase::Idle);
            assert_eq!(state.failure_backoff_at_ms, Some(999));
        }
    }

    #[tokio::test]
    async fn close_failure_after_publish_keeps_the_completed_outcome() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "published summary",
            ))))
            .with_close_result(Err(HistorySummarizerProducerError::TimedOut));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();

        assert!(
            matches!(outcome, HistorySummarizerDriveOutcome::Completed(_)),
            "a route-release failure after publish must not refire published work"
        );
        assert_eq!(producer.closes, 1);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.last_failure, None);
        let published = store.load_history_segments("ses").unwrap().pop().unwrap();
        assert_eq!(published.p1.as_deref(), Some("published summary"));
    }

    #[tokio::test]
    async fn producer_timeout_recovery_run_mismatch_abandons() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::TimedOut))
            .with_output(Err(HistorySummarizerProducerError::TerminalRunMismatch {
                expected: "run-1".into(),
                found: Some("run-other".into()),
            }));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(producer.await_run_ids, vec!["run-1", "run-1"]);
        assert_eq!(producer.cancels, vec!["run-1"]);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.failure_backoff_at_ms, Some(999));
        let detail = state.last_failure.expect("failure detail recorded");
        assert!(
            detail.contains("timed out; recovery re-drain also failed")
                && detail.contains("run-1 received terminal control unit"),
            "a replay terminal for another run id must not publish this firing: {detail}"
        );
    }

    #[tokio::test]
    async fn length_capped_closed_output_is_rejected_before_publish() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut capped = producer_output(history_summarizer_xml("closed but incomplete summary"));
        capped.length_capped = true;
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-cap")))
            .with_output(Ok(capped));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(err, HistorySummarizerDriveError::Validation(_)));
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert!(
            state
                .last_failure
                .as_deref()
                .is_some_and(|detail| detail.contains("length cap"))
        );
    }

    #[tokio::test]
    async fn truncated_output_validation_reject_records_cap_hint() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut truncated = producer_output(history_summarizer_xml("truncated summary"));
        truncated.text.truncate(truncated.text.len() / 2);
        truncated.length_capped = true;
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-cap")))
            .with_output(Ok(truncated));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, HistorySummarizerDriveError::Validation(_)));
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        let detail = state.last_failure.expect("validate reject records detail");
        assert!(
            detail.contains("validate rejected") && detail.contains("length cap"),
            "truncation self-diagnoses from the state dump: {detail}"
        );
    }

    #[tokio::test]
    async fn producer_start_failure_records_durable_detail() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer =
            ScriptedProducer::default().with_start(Err(HistorySummarizerProducerError::Call(
                crate::history_summarizer_producer::HistorySummarizerCallFailure::untagged(
                    crate::history_summarizer_producer::HistorySummarizerSendOutcome::Terminal,
                    "route_rejected",
                    "no such module",
                ),
            )));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        let detail = state.last_failure.expect("failure detail recorded");
        assert!(
            detail.contains("producer start") && detail.contains("route_rejected"),
            "connect/bind-class failures are diagnosable from the state dump alone: {detail}"
        );

        let mut ok_producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-2")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "recovery summary",
            ))));
        run_history_summarizer_firing(
            &mut ok_producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap();
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            state.last_failure, None,
            "success clears the failure detail"
        );
    }

    #[tokio::test]
    async fn run_paused_abandons_and_refires() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "prov/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Err(HistorySummarizerProducerError::RunPaused {
                run_id: "run-1".into(),
                reason: Some("auth_required".into()),
                classification: None,
                class_field_present: false,
            }));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();

        assert!(matches!(err, HistorySummarizerDriveError::Producer(_)));
        assert_eq!(
            producer.observed_starts,
            vec![(
                history_summarizer_producer_session_id("proj", "ses", 1),
                "prov/model-a".to_string()
            )],
            "paused runs abandon the slot instead of retrying the next model"
        );
        assert_eq!(producer.cancels, vec!["run-1"]);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
        assert_eq!(state.failure_backoff_at_ms, Some(999));
        assert!(matches!(
            fire(
                &state,
                2,
                4,
                "fp2".into(),
                Vec::new(),
                0,
                HistorySegmentSetGeneration::default(),
                124,
            )
            .unwrap(),
            FireOutcome::Fired(_)
        ));
    }

    #[tokio::test]
    async fn reattach_fingerprint_mismatch_recovers_to_idle_and_releases_routes() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        seed_awaiting_history_summarizer(&store);
        let mut producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Terminal))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "summary for a changed tail",
            ))));

        let request = HistorySummarizerReattachRequest {
            store: &store,
            session_id: "ses",
            project_path: "git:proj",
            observed_chunk_fingerprint: "fp-changed",
            validation_chunk: &chunk,
            boundary_dates: empty_boundary_dates(),
            prior_history_segments: &prior,
            validate_options: validate_options(),
            publication_floor_ordinal: 4,
            now_ms: 123,
            failure_backoff_at_ms: 999,
            completion_now_ms: || 500_000,
            publication_fence: None,
            memory_reviewer_handoff: None,
            cancelled: None,
            summarizer_run: None,
            host_runs: None,
        };
        let err = reattach_history_summarizer_producer(&mut producer, request)
            .await
            .unwrap_err();
        assert!(matches!(
            err,
            HistorySummarizerDriveError::State(
                HistorySummarizerStateError::FingerprintMismatch { .. }
            )
        ));
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(
            state.state,
            HistorySummarizerPhase::Idle,
            "fingerprint mismatch must recover to Idle, never wedge in Publishing"
        );
        assert_eq!(state.failure_backoff_at_ms, Some(560_000));
        assert!(
            producer.closes >= 1,
            "routes must be released on the error path"
        );
    }

    #[tokio::test]
    async fn fresh_path_validation_rejection_releases_routes() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-1")))
            .with_output(Ok(producer_output(
                "not a valid history_summarizer document".to_string(),
            )));

        let err = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, HistorySummarizerDriveError::Validation(_)));
        assert_eq!(
            producer.closes, 1,
            "the route must be closed even when validate/publish errors out"
        );
        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.state, HistorySummarizerPhase::Idle);
    }

    #[tokio::test]
    async fn validation_rejection_advances_to_valid_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-invalid")))
            .with_output(Ok(producer_output(flat_history_summarizer_xml(
                "flat primary",
            ))))
            .with_start(Ok(run_handle("run-valid")))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "fallback summary",
            ))));

        let outcome = run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .expect("a valid fallback must publish after primary validation rejection");

        let HistorySummarizerDriveOutcome::Completed(success) = outcome else {
            panic!("expected completed fallback run");
        };
        assert_eq!(success.model, "other/model-b");
        assert_eq!(producer.observed_starts.len(), 2);
        assert_eq!(producer.attempt_closes, 1);
        assert_eq!(producer.closes, 1);
        assert!(producer.connection_closed);
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);
    }

    fn completion_after_long_model_run() -> i64 {
        120_000
    }

    #[tokio::test]
    async fn all_validation_rejections_preserve_final_error_and_start_cooldown_at_completion() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-invalid-a")))
            .with_output(Ok(producer_output(flat_history_summarizer_xml(
                "flat primary",
            ))))
            .with_start(Ok(run_handle("run-invalid-b")))
            .with_output(Ok(producer_output(flat_history_summarizer_xml(
                "flat fallback",
            ))));
        let mut request = fire_request(&store, "placeholder prompt", &models, &chunk, &prior);
        request.now_ms = 0;
        request.failure_backoff_at_ms = HISTORY_SUMMARIZER_FAILURE_BACKOFF_MS;
        request.completion_now_ms = completion_after_long_model_run;

        let err = run_history_summarizer_firing(&mut producer, request)
            .await
            .expect_err("the final validation rejection must be returned");
        let HistorySummarizerDriveError::Validation(final_error) = err else {
            panic!("expected final validation error");
        };
        let state = store.load("ses").unwrap().meta.history_summarizer;

        assert_eq!(producer.observed_starts.len(), 2);
        assert_eq!(
            store.load_history_segments("ses").unwrap().len(),
            1,
            "flat retries must not publish any new history_segment rows"
        );
        assert_eq!(
            state.last_failure.as_deref(),
            Some(format!("validate rejected: {final_error}").as_str()),
        );
        // The daemon logs the error and shows the failure in its status, so neither quotes the answer.
        assert!(
            !final_error.to_string().contains("flat fallback"),
            "{final_error}"
        );
        let begins: Vec<_> = state
            .recent_firings
            .iter()
            .map(|firing| firing.refused_answer.as_deref().expect("both were refused"))
            .collect();
        assert!(begins[0].contains("flat primary"), "{begins:?}");
        assert!(begins[1].contains("flat fallback"), "{begins:?}");
        assert_eq!(state.failure_backoff_at_ms, Some(180_000));
        assert!(
            completion_after_long_model_run() < state.failure_backoff_at_ms.unwrap(),
            "a model run longer than the cooldown must not leave immediate refire eligible"
        );
    }

    /// How a refused answer began outlives the firings behind it, so that somebody can tell why it was
    /// refused. A secret that the cut would halve is replaced ahead of it, since half a one is not known.
    #[tokio::test]
    async fn a_refused_answer_leaves_its_beginning_with_its_firing() {
        use memory_store::summarizer_timeline::REFUSED_ANSWER_MAX_BYTES;

        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string(), "other/model-b".to_string()];
        let token = checksummed_github_token();
        let opening = "I will not write that summary. ";
        let filler = "x".repeat(REFUSED_ANSWER_MAX_BYTES - opening.len() - 12);
        let refused = format!("{opening}{filler} {token} and more behind it");
        let mut producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-refused")))
            .with_output(Ok(producer_output(refused)))
            .with_start(Ok(run_handle("run-valid")))
            .with_output(Ok(producer_output(history_summarizer_xml("summary"))));

        run_history_summarizer_firing(
            &mut producer,
            fire_request(&store, "placeholder prompt", &models, &chunk, &prior),
        )
        .await
        .expect("the second model's summary is taken");

        let state = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(state.last_failure, None);
        let [refused, published] = state.recent_firings.as_slice() else {
            panic!("two entries, got {:?}", state.recent_firings);
        };
        assert_eq!(published.refused_answer, None);
        let begins = refused.refused_answer.as_deref().expect("it is kept");
        assert!(begins.starts_with(opening), "{begins}");
        assert!(!begins.contains(&token[..8]), "{begins}");
        assert!(begins.len() <= REFUSED_ANSWER_MAX_BYTES, "{begins}");
    }

    #[tokio::test]
    async fn narrative_gap_rejection_preserves_boundary_for_next_run() {
        use crate::history_summarizer_validate::ChunkLine;

        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = HistorySummarizerChunk {
            aliases: Default::default(),
            start_index: 2,
            end_index: 9,
            lines: (2..=9)
                .map(|ordinal| ChunkLine {
                    ordinal,
                    message_id: format!("m{ordinal}#0"),
                    anchorable: true,
                })
                .collect(),
            present_ordinals: (1..=9).collect(),
            tool_only_ranges: vec![],
            tool_only_ordinals: vec![],
            completed_tool_arcs: vec![],
        };
        let prior = prior_ranges();
        let models = vec!["prov/model-a".to_string()];
        let rejected_output = r#"<output><history_segments>
<history_segment start="2" end="2" title="first" episode_type="feature" importance="50"><p1>first</p1><p2>first</p2><p3>first</p3><p4 /></history_segment>
<history_segment start="8" end="9" title="second" episode_type="feature" importance="50"><p1>second</p1><p2>second</p2><p3>second</p3><p4 /></history_segment>
</history_segments><meta><unprocessed_from>10</unprocessed_from></meta></output>"#;
        let mut rejected_request = fire_request(&store, "messages 2-9", &models, &chunk, &prior);
        rejected_request.to_ordinal = 9;
        let mut rejecting_producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-gap")))
            .with_output(Ok(producer_output(rejected_output.to_string())));

        let error = run_history_summarizer_firing(&mut rejecting_producer, rejected_request)
            .await
            .expect_err("a five-message narrative gap must reject");
        assert!(matches!(error, HistorySummarizerDriveError::Validation(_)));
        let after_rejection = store
            .load_history_summarizer_assembly_snapshot("ses", 6)
            .unwrap();
        assert_eq!(after_rejection.newest_history_segments.len(), 1);
        assert_eq!(after_rejection.newest_history_segments[0].end_message, 1);
        assert_eq!(
            store.load("ses").unwrap().meta.publication_floor_ordinal,
            None
        );

        let accepted_output = r#"<output><history_segments>
<history_segment start="2" end="9" title="re-read" episode_type="feature" importance="50"><p1>all messages re-read</p1><p2>re-read</p2><p3>re-read</p3><p4 /></history_segment>
</history_segments><meta><unprocessed_from>10</unprocessed_from></meta></output>"#;
        let mut retry_request = fire_request(&store, "messages 2-9", &models, &chunk, &prior);
        retry_request.to_ordinal = 9;
        retry_request.now_ms = 1_000;
        let mut accepting_producer = ScriptedProducer::default()
            .with_start(Ok(run_handle("run-reread")))
            .with_output(Ok(producer_output(accepted_output.to_string())));
        let outcome = run_history_summarizer_firing(&mut accepting_producer, retry_request)
            .await
            .expect("the same ordinals remain publishable on the next run");

        assert!(matches!(
            outcome,
            HistorySummarizerDriveOutcome::Completed(_)
        ));
        let after_retry = store
            .load_history_summarizer_assembly_snapshot("ses", 6)
            .unwrap();
        assert_eq!(after_retry.newest_history_segments.len(), 2);
        assert_eq!(after_retry.newest_history_segments[1].start_message, 2);
        assert_eq!(after_retry.newest_history_segments[1].end_message, 9);
        assert_eq!(
            store.load("ses").unwrap().meta.publication_floor_ordinal,
            Some(10)
        );
    }

    #[test]
    fn validated_output_drives_publish_end_to_end() {
        use crate::history_summarizer_validate::{
            ChunkLine, HistorySummarizerChunk, ValidateOptions, validate_history_summarizer_output,
        };

        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        store
            .replace_history_segments("ses", &[comp(1, 1, 1, "m1", "C1 summary")])
            .unwrap();

        let text = r#"<output>
<history_segments>
<history_segment start="2" end="3" title="second arc" episode_type="feature" importance="60">
<p1>second arc full and exact</p1>
<p2>second arc short</p2>
<p3>second arc</p3>
<p4 />
</history_segment>
</history_segments>
<facts><ARCHITECTURE>* [s1:0-11] Publish facts in the same flow.</ARCHITECTURE></facts>
<events><causal_incident at_history_segment="1"><summary>event survives</summary></causal_incident></events>
<primer_candidates><primer at_history_segment="1">What did this publish preserve?</primer></primer_candidates>
<user_observations>* [at_history_segment=1] The user prefers durable history.</user_observations>
<meta><messages_processed>2-3</messages_processed><unprocessed_from>4</unprocessed_from></meta>
</output>"#;
        let mut aliases = crate::history_summarizer_citations::FrozenAliasTable::default();
        aliases.issue(crate::history_summarizer_citations::FrozenAlias {
            message_id: "m2".into(),
            ordinal: 2,
            block_ids: vec!["m2#0".into()],
            block_hashes: vec!["0".repeat(64)],
            presented: "second arc: publish facts through the same flow".into(),
            ..Default::default()
        });
        let chunk = HistorySummarizerChunk {
            aliases,
            start_index: 2,
            end_index: 4,
            lines: vec![
                ChunkLine {
                    ordinal: 2,
                    message_id: "m2#0".into(),
                    anchorable: true,
                },
                ChunkLine {
                    ordinal: 3,
                    message_id: "m3#0".into(),
                    anchorable: true,
                },
                ChunkLine {
                    ordinal: 4,
                    message_id: "m4#0".into(),
                    anchorable: true,
                },
            ],
            present_ordinals: vec![1, 2, 3, 4],
            tool_only_ranges: vec![],
            tool_only_ordinals: vec![],
            completed_tool_arcs: vec![],
        };
        let prior = [
            crate::history_summarizer_validate::StoredHistorySegmentRange {
                start_message: 1,
                end_message: 1,
            },
        ];
        let validated = validate_history_summarizer_output(
            text,
            &chunk,
            &prior,
            ValidateOptions {
                sequence_offset: 1,
                in_emergency: true, // skip discard-last so the single history_segment persists
                memory_enabled: true,
                auto_promote: true,
                user_memory_collection_enabled: true,
                force_keep_last_history_segment: false,
            },
        )
        .expect("validation succeeds");
        assert_eq!(validated.history_segments.len(), 1);
        assert_eq!(validated.history_segments[0].end_message_id, "m3#0");
        assert_eq!(
            validated.extraction,
            crate::history_summarizer_citations::ExtractionOutcome::Accepted { count: 1 }
        );
        assert_eq!(
            validated.facts[0].content,
            "Publish facts in the same flow."
        );
        // Q30: a bad citation rejects the fact set but leaves the same publishable history; publication below consumes only the history, so both variants publish identically.
        let rejected = validate_history_summarizer_output(
            &text.replace("[s1:0-11]", "[s1:0-999]"),
            &chunk,
            &prior,
            ValidateOptions {
                sequence_offset: 1,
                in_emergency: true,
                memory_enabled: true,
                auto_promote: true,
                user_memory_collection_enabled: true,
                force_keep_last_history_segment: false,
            },
        )
        .expect("history still validates");
        assert_eq!(rejected.history_segments, validated.history_segments);
        assert_eq!(
            rejected.extraction,
            crate::history_summarizer_citations::ExtractionOutcome::Rejected {
                failure: crate::history_summarizer_citations::ExtractionFailure::InvalidSpan
            }
        );
        assert!(rejected.facts.is_empty());

        seed_test_selected_range_identities(&store);
        let mut meta = store.load("ses").unwrap().meta;
        meta.history_summarizer = HistorySummarizerDurableState {
            state: HistorySummarizerPhase::Publishing,
            firing_seq: 1,
            chunk_range: Some(HistorySummarizerChunkRange {
                from_ordinal: 2,
                to_ordinal: 4,
            }),
            chunk_fingerprint: "fp".into(),
            selected_range_identities: test_selected_range_identities(),
            withdrawn_selected_mid: None,
            presented_token_budget: None,
            retry_key: None,
            producer_session_id: Some("ps".into()),
            producer_run_id: Some("run-1".into()),
            producer_harness: None,
            fired_at_ms: Some(1),
            expected_revert_epoch: 0,
            history_segment_set_generation: HistorySegmentSetGeneration::new(1),
            failure_backoff_at_ms: None,
            source_retry_at_ms: None,
            last_failure: None,
            last_no_fire: None,
            consecutive_publish_failures: 0,
            consecutive_refusals: 0,
            chunk_retry: None,
            memory_reviewer_nonadmission: Default::default(),
            memory_reviewer_reservation: None,
            recent_firings: Vec::new(),
            counters: Default::default(),
            pending_eligibility: None,
            last_abandon: None,
            model_failures: None,
        };
        let rv = store
            .commit(
                "ses",
                store.load("ses").unwrap().row_version,
                &store.load("ses").unwrap().core,
                &meta,
            )
            .unwrap();
        let predicate = publish_predicate(&meta.history_summarizer).unwrap();

        publish_validated_chunk(
            &store,
            ValidatedPublishRequest {
                session_id: "ses",
                project_path: "git:proj",
                expected_row_version: Some(rv),
                expected_revert_epoch: 0,
                predicate: &predicate,
                observed_chunk_fingerprint: "fp",
                validated: &validated,
                collect_user_memory_candidates: true,
                publication_floor_ordinal: 4,
                boundary_dates: empty_boundary_dates(),
                created_at_ms: 123,
                now_ms: 123,
                failure_backoff_at_ms: 0,
                publication_fence: None,
                memory_reviewer_nonadmission: None,
                memory_reviewer_activation: None,
                published_at_ms: 0,
            },
        )
        .expect("publish succeeds");

        let after = store.load("ses").unwrap();
        assert_eq!(
            after.meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
        assert_eq!(after.meta.publication_floor_ordinal, Some(4));
        let comps = store.load_history_segments("ses").unwrap();
        assert_eq!(comps.len(), 2, "C1 preserved, C2 appended");
        assert_eq!(store.load_history_segment_events("ses").unwrap().len(), 1);
        assert_eq!(store.load_primer_candidates("ses").unwrap().len(), 1);
        assert_eq!(store.load_user_memory_candidates("ses").unwrap().len(), 1);
        let c2 = comps.last().unwrap();
        assert_eq!(c2.end_message_id, "m3#0");
        assert_eq!(c2.p1.as_deref(), Some("second arc full and exact"));
        assert_eq!(c2.legacy, 0);
        assert_eq!(c2.created_at, 123);
    }

    /// Q31 before reservation: a rejected fact set records one nonadmission with the firing's identity in the same publication that advances history; a later no-fact success, an extraction-free run, a restart with the producer in flight, a validation failure, and a store reopen all leave the count and latest reason in place; an accepted set with no MemoryReviewer handoff is recorded as an unavailable MemoryReviewer.
    #[test]
    fn nonadmission_facts_survive_later_firings_failures_and_reopen() {
        use crate::history_summarizer_citations::{FrozenAlias, FrozenAliasTable};
        use crate::history_summarizer_validate::{
            ChunkLine, HistorySummarizerChunk, StoredHistorySegmentRange, ValidateOptions,
        };
        use memory_store::{ExtractionFailure, MemoryReviewerNonadmission, RecordedNonadmission};

        fn chunk(start: u64, end: u64) -> HistorySummarizerChunk {
            let mut aliases = FrozenAliasTable::default();
            for ordinal in start..=end {
                aliases.issue(FrozenAlias {
                    message_id: format!("m{ordinal}"),
                    ordinal,
                    block_ids: vec![format!("m{ordinal}#0")],
                    block_hashes: vec!["0".repeat(64)],
                    presented: "presented text".into(),
                    ..Default::default()
                });
            }
            HistorySummarizerChunk {
                aliases,
                start_index: start,
                end_index: end,
                lines: (start..=end)
                    .map(|ordinal| ChunkLine {
                        ordinal,
                        message_id: format!("m{ordinal}#0"),
                        anchorable: true,
                    })
                    .collect(),
                present_ordinals: (start..=end).collect(),
                tool_only_ranges: vec![],
                tool_only_ordinals: vec![],
                completed_tool_arcs: vec![],
            }
        }
        /// One segment `start..=end` plus `facts`, leaving `end + 1` unprocessed.
        fn output(start: u64, end: u64, facts: &str) -> ProducerOutput {
            let unprocessed_from = end + 1;
            ProducerOutput {
                text: format!(
                    r#"<output><history_segments><history_segment start="{start}" end="{end}" title="arc" episode_type="feature" importance="60"><p1>arc</p1><p2>arc</p2><p3>arc</p3><p4 /></history_segment></history_segments>{facts}<meta><unprocessed_from>{unprocessed_from}</unprocessed_from></meta></output>"#
                ),
                length_capped: false,
                model: None,
            }
        }
        /// The published ranges so far, as the validator's prior-coverage input.
        fn prior(store: &MemoryStore) -> Vec<StoredHistorySegmentRange> {
            store
                .load_history_segments("ses")
                .unwrap()
                .iter()
                .map(|segment| StoredHistorySegmentRange {
                    start_message: segment.start_message as u64,
                    end_message: segment.end_message as u64,
                })
                .collect()
        }
        let options = ValidateOptions {
            in_emergency: true,
            ..ValidateOptions::default()
        };
        const CITED: &str =
            "<facts><PROJECT_RULES>\n* [s1:0-9] presented\n</PROJECT_RULES></facts>";

        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        store
            .replace_history_segments("ses", &[comp(1, 1, 1, "m1", "C1 summary")])
            .unwrap();
        seed_awaiting_history_summarizer(&store);
        let nonadmission = || {
            store
                .load("ses")
                .unwrap()
                .meta
                .history_summarizer
                .memory_reviewer_nonadmission
        };
        let floor = || store.load("ses").unwrap().meta.publication_floor_ordinal;
        // Fires `from..=to` from the idle state and marks the producer started, as the live path does.
        let fire_next = |from: u64, to: u64| {
            let loaded = store.load("ses").unwrap();
            let segments = store.load_history_segments("ses").unwrap();
            let generation = HistorySegmentSetGeneration::new(
                segments.iter().map(|c| c.sequence).max().unwrap_or(0),
            );
            let fired = match fire(
                &loaded.meta.history_summarizer,
                from,
                to,
                "fp".into(),
                test_selected_range_identities(),
                0,
                generation,
                20,
            )
            .unwrap()
            {
                FireOutcome::Fired(state) => state,
                FireOutcome::Busy(_) => unreachable!("idle after publication"),
            };
            let awaiting = producer_started(
                &fired,
                "producer-session".into(),
                format!("run-{}", fired.firing_seq),
                "pi".into(),
            )
            .unwrap();
            let mut meta = loaded.meta.clone();
            meta.history_summarizer = awaiting.clone();
            store
                .commit("ses", loaded.row_version, &loaded.core, &meta)
                .unwrap();
            awaiting
        };
        let publish_with = |awaiting: HistorySummarizerDurableState,
                            output: ProducerOutput,
                            validation_chunk: &HistorySummarizerChunk,
                            validate_options: ValidateOptions| {
            publish_output_from_awaiting(PublishOutputRequest {
                store: &store,
                session_id: "ses",
                project_path: "git:proj",
                awaiting,
                failures_if_refused: None,
                falls_back: false,
                output,
                observed_chunk_fingerprint: "fp",
                validation_chunk,
                boundary_dates: empty_boundary_dates(),
                prior_history_segments: &prior(&store),
                validate_options,
                created_at_ms: 10,
                failure_started_at_ms: 10,
                failure_backoff_at_ms: 0,
                completion_now_ms: || 11,
                publication_fence: None,
                memory_reviewer_handoff: None,
                model: "test/model",
            })
        };
        let publish = |awaiting: HistorySummarizerDurableState,
                       output: ProducerOutput,
                       validation_chunk: &HistorySummarizerChunk| {
            publish_with(awaiting, output, validation_chunk, options)
        };

        // Firing 1 (2..=4): the fact cites an alias the chunk never issued; history publishes with the rejection recorded.
        let awaiting = store.load("ses").unwrap().meta.history_summarizer;
        publish(
            awaiting,
            output(
                2,
                3,
                "<facts><PROJECT_RULES>\n* [s9:0-4] unknown alias\n</PROJECT_RULES></facts>",
            ),
            &chunk(2, 4),
        )
        .expect("history publishes beside the rejected set");
        assert_eq!(floor(), Some(4));
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 2);
        let recorded = MemoryReviewerNonadmission {
            count: 1,
            latest: Some(RecordedNonadmission {
                firing_seq: 1,
                code: MemoryReviewerNonadmissionCode::FactSetRejected {
                    failure: ExtractionFailure::UnknownAlias,
                },
            }),
        };
        assert_eq!(nonadmission(), recorded);

        // Firing 2 (4..=6): an intentional no-fact output is not a nonadmission, and its
        // claims reach the stored segment without recording one either.
        let awaiting = fire_next(4, 6);
        assert_eq!(awaiting.memory_reviewer_nonadmission, recorded);
        publish(
            awaiting,
            output(
                4,
                5,
                "<facts><PROJECT_RULES>\n</PROJECT_RULES></facts><claims><claim><key>k.v</key><cite>[s1:0-9]</cite><value>presented</value><anchor>arc</anchor></claim><claim><key>k.dropped</key><cite>[s1:0-9]</cite><value>absent</value></claim></claims>",
            ),
            &chunk(4, 6),
        )
        .expect("no-fact output publishes");
        assert_eq!(floor(), Some(6));
        assert_eq!(nonadmission(), recorded);
        let published = store.load_history_segments("ses").unwrap();
        assert_eq!(
            published.last().unwrap().claims,
            [memory_store::Claim {
                key: "k.v".into(),
                value: "presented".into(),
                ordinal: 4,
                anchor: Some("arc".into()),
            }]
        );
        assert!(
            published[..published.len() - 1]
                .iter()
                .all(|s| s.claims.is_empty())
        );

        // Firing 3 (6..=8): a restart finds the producer in flight, abandons the firing, and keeps the facts.
        fire_next(6, 8);
        let mut loaded = store.load("ses").unwrap();
        loaded.meta.history_summarizer.state = HistorySummarizerPhase::Publishing;
        store
            .commit("ses", loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
        assert!(matches!(
            handle_restart_load(&store, "ses", 30).unwrap(),
            RestartAction::AbandonedAndRefireEligible { firing_seq: 3 }
        ));
        let after_restart = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(after_restart.state, HistorySummarizerPhase::Idle);
        assert_eq!(after_restart.memory_reviewer_nonadmission, recorded);

        // Firing 4 (6..=8): an extraction-free run (memory disabled) is not a nonadmission, whatever the model emitted.
        let awaiting = fire_next(6, 8);
        publish_with(
            awaiting,
            output(6, 7, CITED),
            &chunk(6, 8),
            ValidateOptions {
                memory_enabled: false,
                ..options
            },
        )
        .expect("extraction-free output publishes");
        assert_eq!(floor(), Some(8));
        assert_eq!(nonadmission(), recorded);

        // Firing 5 (8..=10): the envelope is invalid, so publication is rejected and the run abandoned; the facts survive the abandonment.
        let awaiting = fire_next(8, 10);
        let failure = publish(
            awaiting,
            ProducerOutput {
                text: "<output>not a history</output>".into(),
                length_capped: false,
                model: None,
            },
            &chunk(8, 10),
        );
        assert!(matches!(
            failure,
            Err(HistorySummarizerDriveError::Validation(_))
        ));
        let after_failure = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(after_failure.state, HistorySummarizerPhase::Idle);
        assert!(after_failure.last_failure.is_some());
        assert_eq!(floor(), Some(8));
        assert_eq!(nonadmission(), recorded);

        // Firing 6 (8..=10): an accepted set has no MemoryReviewer handoff yet, so it is recorded against this firing as an unavailable MemoryReviewer.
        let awaiting = fire_next(8, 10);
        let firing_seq = awaiting.firing_seq;
        publish(awaiting, output(8, 9, CITED), &chunk(8, 10))
            .expect("accepted set publishes its history");
        drop(store);

        // Reopening the store returns the same producer-owned facts.
        let reopened = self::store(dir.path());
        let loaded = reopened.load("ses").unwrap();
        assert_eq!(
            loaded.meta.history_summarizer.memory_reviewer_nonadmission,
            MemoryReviewerNonadmission {
                count: 2,
                latest: Some(RecordedNonadmission {
                    firing_seq,
                    code: MemoryReviewerNonadmissionCode::MemoryReviewerUnavailable,
                }),
            }
        );
        assert_eq!(loaded.meta.publication_floor_ordinal, Some(10));
    }

    #[test]
    fn chunk_fingerprint_uses_id_kind_and_byte_length() {
        let fingerprint = compute_chunk_fingerprint(&[
            ChunkSnapshotItem {
                id: "m1",
                kind: "user",
                byte_len: 3,
            },
            ChunkSnapshotItem {
                id: "m2",
                kind: "assistant",
                byte_len: 2,
            },
        ]);
        let digest = |pieces: &str| crate::vector_generation::sha256_hex(pieces.as_bytes());
        assert_eq!(fingerprint, digest("m1:user:3|m2:assistant:2"));
        for (bytes, byte_len) in [("", 0), ("🙂", 4), ("e\u{301}", 3), ("中文", 6)] {
            assert_eq!(bytes.len(), byte_len);
            assert_eq!(
                compute_chunk_fingerprint(&[ChunkSnapshotItem {
                    id: "m:|",
                    kind: "text",
                    byte_len: bytes.len(),
                }]),
                digest(&format!("m:|:text:{byte_len}"))
            );
        }
        assert_eq!(compute_chunk_fingerprint(&[]), digest(""));
        let long_id = "m".repeat(crate::wire::MAX_MID_BYTES);
        let many: Vec<_> = (0..10_000)
            .map(|byte_len| ChunkSnapshotItem {
                id: &long_id,
                kind: "tool_result",
                byte_len,
            })
            .collect();
        assert_eq!(compute_chunk_fingerprint(&many).len(), 64);
    }

    #[test]
    fn a_producer_session_id_keeps_a_bounded_slug() {
        let session = history_summarizer_producer_session_id(&"s".repeat(4_096), "ses", u64::MAX);
        assert!(session.len() <= MAX_PRODUCER_IDENTITY_BYTES, "{session}");
        let slug = session
            .strip_prefix("eidnara-history_summarizer:")
            .and_then(|rest| rest.split(':').next())
            .expect("the id carries a slug");
        assert_eq!(slug.len(), MAX_PRODUCER_SESSION_SLUG_BYTES, "{session}");
        assert!(!session.contains(&"s".repeat(MAX_PRODUCER_SESSION_SLUG_BYTES + 1)));
    }

    #[test]
    fn long_project_slugs_that_share_a_prefix_keep_distinct_producer_session_ids() {
        let shared = "p".repeat(MAX_PRODUCER_SESSION_SLUG_BYTES);
        let left = history_summarizer_producer_session_id(&format!("{shared}-left"), "ses", 1);
        let right = history_summarizer_producer_session_id(&format!("{shared}-right"), "ses", 1);
        assert_ne!(left, right);
        assert!(left.len() <= MAX_PRODUCER_IDENTITY_BYTES, "{left}");
        let short = history_summarizer_producer_session_id("proj", "ses", 1);
        assert_eq!(
            short,
            "eidnara-history_summarizer:proj:".to_string() + &fnv1a_hex16("ses") + ":1"
        );
    }

    #[test]
    fn pure_state_machine_happy_path_and_single_flight() {
        let idle = HistorySummarizerDurableState::default();
        let fired = match fire(
            &idle,
            2,
            5,
            "fp".into(),
            Vec::new(),
            0,
            HistorySegmentSetGeneration::default(),
            100,
        )
        .unwrap()
        {
            FireOutcome::Fired(state) => state,
            FireOutcome::Busy(_) => panic!("idle state must fire"),
        };
        assert_eq!(fired.state, HistorySummarizerPhase::Firing);
        assert_eq!(fired.firing_seq, 1);
        assert!(matches!(
            fire(
                &fired,
                6,
                7,
                "other".into(),
                Vec::new(),
                0,
                HistorySegmentSetGeneration::default(),
                101,
            )
            .unwrap(),
            FireOutcome::Busy(_)
        ));

        let awaiting = producer_started(&fired, "ps".into(), "run".into(), "pi".into()).unwrap();
        let validating = output_received(&awaiting, "text").unwrap();
        let publishing = validation_ok(&validating).unwrap();
        let idle_again = tx_committed(&publishing).unwrap();
        assert_eq!(idle_again.state, HistorySummarizerPhase::Idle);
        assert_eq!(idle_again.firing_seq, 1);
    }

    #[test]
    fn producer_establish_clears_failure_detail_and_backoff() {
        let idle = HistorySummarizerDurableState {
            failure_backoff_at_ms: Some(999),
            last_failure: Some("stale failure".into()),
            ..HistorySummarizerDurableState::default()
        };
        let fired = match fire(
            &idle,
            2,
            5,
            "fp".into(),
            Vec::new(),
            0,
            HistorySegmentSetGeneration::default(),
            100,
        )
        .unwrap()
        {
            FireOutcome::Fired(state) => state,
            FireOutcome::Busy(_) => panic!("idle state must fire"),
        };
        assert_eq!(fired.failure_backoff_at_ms, Some(999));
        let awaiting = producer_started(&fired, "ps".into(), "run".into(), "pi".into()).unwrap();
        assert_eq!(awaiting.failure_backoff_at_ms, None);
        assert_eq!(awaiting.last_failure, None);
    }

    #[test]
    fn fingerprint_mismatch_at_publish_abandons_and_releases_single_flight() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let mut publishing = publishing_state();
        publishing.record_fire(FiringTrigger::default(), 1, None);
        let meta = test_meta_with_history_summarizer(publishing);
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &meta,
                &test_selected_identity_delta(),
            )
            .unwrap();
        let loaded = store.load("ses").unwrap();
        let predicate = publish_predicate(&loaded.meta.history_summarizer).unwrap();
        let abandon_hook_calls = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let abandon_hook_calls_for_hook = std::sync::Arc::clone(&abandon_hook_calls);
        store.set_abandon_history_summarizer_hook(Box::new(move || {
            abandon_hook_calls_for_hook.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }));
        let err = publish_validated_chunk(
            &store,
            ValidatedPublishRequest {
                session_id: "ses",
                project_path: "git:proj",
                expected_row_version: loaded.row_version,
                expected_revert_epoch: 0,
                predicate: &predicate,
                observed_chunk_fingerprint: "different-fingerprint",
                validated: &ValidatedChunk::default(),
                collect_user_memory_candidates: false,
                publication_floor_ordinal: 5,
                boundary_dates: empty_boundary_dates(),
                created_at_ms: 0,
                now_ms: 0,
                failure_backoff_at_ms: 999,
                publication_fence: None,
                memory_reviewer_nonadmission: None,
                memory_reviewer_activation: None,
                published_at_ms: 2_000,
            },
        )
        .unwrap_err();
        assert!(matches!(
            err,
            HistorySummarizerStateError::FingerprintMismatch { .. }
        ));

        let after = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(after.state, HistorySummarizerPhase::Idle);
        assert_eq!(after.failure_backoff_at_ms, Some(62_000));
        assert_eq!(
            abandon_hook_calls.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "fingerprint cleanup must use the store's fenced abandon primitive"
        );
        // Only a resumed firing recomputes its chunk, so this class is the reattach path's alone.
        assert_eq!(
            after.recent_firings[0].outcome,
            Some(FiringOutcome::Abandoned {
                class: AbandonClass::FingerprintMismatch
            })
        );
        assert_eq!(after.counters.invalidated, 1);
        assert!(matches!(
            fire(
                &after,
                6,
                7,
                "new".into(),
                Vec::new(),
                0,
                HistorySegmentSetGeneration::default(),
                1000,
            )
            .unwrap(),
            FireOutcome::Fired(_)
        ));
    }

    #[test]
    fn fire_persists_expected_revert_epoch_for_reattach() {
        let fired = match fire(
            &HistorySummarizerDurableState::default(),
            2,
            5,
            "fp".into(),
            Vec::new(),
            42,
            HistorySegmentSetGeneration::default(),
            100,
        )
        .unwrap()
        {
            FireOutcome::Fired(state) => state,
            FireOutcome::Busy(_) => panic!("idle state must fire"),
        };
        assert_eq!(fired.expected_revert_epoch, 42);
        let awaiting = producer_started(&fired, "ps".into(), "run".into(), "pi".into()).unwrap();
        assert_eq!(awaiting.expected_revert_epoch, 42);
    }

    #[test]
    fn epoch_mismatch_publish_abandons_to_idle_with_detail() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let mut publishing = publishing_state();
        publishing.record_fire(FiringTrigger::default(), 1, None);
        let meta = ModuleMeta {
            revert_epoch: 1,
            ..test_meta_with_history_summarizer(publishing)
        };
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &meta,
                &test_selected_identity_delta(),
            )
            .unwrap();
        let loaded = store.load("ses").unwrap();
        let predicate = publish_predicate(&loaded.meta.history_summarizer).unwrap();

        let err = publish_validated_chunk(
            &store,
            ValidatedPublishRequest {
                session_id: "ses",
                project_path: "git:proj",
                expected_row_version: loaded.row_version,
                expected_revert_epoch: 0,
                predicate: &predicate,
                observed_chunk_fingerprint: "fp",
                validated: &ValidatedChunk::default(),
                collect_user_memory_candidates: false,
                publication_floor_ordinal: 5,
                boundary_dates: empty_boundary_dates(),
                created_at_ms: 0,
                now_ms: 0,
                failure_backoff_at_ms: 999,
                publication_fence: None,
                memory_reviewer_nonadmission: None,
                memory_reviewer_activation: None,
                published_at_ms: 2_000,
            },
        )
        .unwrap_err();
        assert!(matches!(
            err,
            HistorySummarizerStateError::Publish(HistorySummarizerPublishError::CasConflict { .. })
        ));

        let after = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(after.state, HistorySummarizerPhase::Idle);
        assert_eq!(after.failure_backoff_at_ms, Some(62_000));
        assert_eq!(
            after.last_failure.as_deref(),
            Some("publish rejected: revert epoch mismatch (session was re-cut mid-firing)")
        );
        assert!(store.load_history_segments("ses").unwrap().is_empty());
        // The stale publication ends the attempt; nothing of it can ever activate.
        let entry = &after.recent_firings[0];
        assert_eq!(
            entry.outcome,
            Some(FiringOutcome::Abandoned {
                class: AbandonClass::Invalidated
            })
        );
        assert_eq!(entry.activated_at_ms, None);
    }

    #[test]
    fn history_segment_generation_fence_releases_overlapped_publish_to_idle() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &test_meta_with_history_summarizer(publishing_state()),
                &test_selected_identity_delta(),
            )
            .unwrap();
        let predicate =
            publish_predicate(&store.load("ses").unwrap().meta.history_summarizer).unwrap();

        store
            .append_history_segments("ses", &[comp(1, 2, 4, "m4#0", "seeded summary")])
            .unwrap();
        let synced = store.load("ses").unwrap();
        store
            .commit("ses", synced.row_version, &synced.core, &synced.meta)
            .unwrap();
        let fresh = store.load("ses").unwrap();

        let validated = ValidatedChunk {
            history_segments: vec![
                crate::history_summarizer_validate::ValidatedHistorySegment {
                    sequence: 1,
                    start_message: 2,
                    end_message: 4,
                    start_message_id: "m2#0".to_string(),
                    end_message_id: "m4#0".to_string(),
                    title: "stale summary".to_string(),
                    content: "stale summary".to_string(),
                    p1: Some("stale summary".to_string()),
                    p2: None,
                    p3: None,
                    p4: None,
                    importance: Some(50),
                    episode_type: None,
                    claims: Vec::new(),
                },
            ],
            unprocessed_from: 5,
            ..Default::default()
        };
        let error = publish_validated_chunk(
            &store,
            ValidatedPublishRequest {
                session_id: "ses",
                project_path: "git:proj",
                expected_row_version: fresh.row_version,
                expected_revert_epoch: 0,
                predicate: &predicate,
                observed_chunk_fingerprint: "fp",
                validated: &validated,
                collect_user_memory_candidates: false,
                publication_floor_ordinal: 5,
                boundary_dates: empty_boundary_dates(),
                created_at_ms: 0,
                now_ms: 0,
                failure_backoff_at_ms: 999,
                publication_fence: None,
                memory_reviewer_nonadmission: None,
                memory_reviewer_activation: None,
                published_at_ms: 0,
            },
        )
        .unwrap_err();
        assert!(matches!(
            error,
            HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::FenceRejected { .. }
            )
        ));
        let after = store.load("ses").unwrap();
        assert_eq!(
            after.meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
        assert_eq!(after.meta.history_summarizer.failure_backoff_at_ms, None);
        let history_segments = store.load_history_segments("ses").unwrap();
        assert_eq!(
            history_segments.len(),
            1,
            "the stale publish must not append a second overlapping range"
        );
        assert!(
            crate::history_segment_coverage::oracle::resolve_coverage(&history_segments).is_ok()
        );
    }

    #[tokio::test]
    async fn reattach_carries_durable_revert_epoch_to_publish() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let chunk = history_summarizer_chunk();
        let prior = prior_ranges();
        let fired = match fire(
            &HistorySummarizerDurableState::default(),
            2,
            4,
            "fp".into(),
            test_selected_range_identities(),
            7,
            HistorySegmentSetGeneration::default(),
            1,
        )
        .unwrap()
        {
            FireOutcome::Fired(state) => state,
            FireOutcome::Busy(_) => unreachable!(),
        };
        let awaiting = producer_started(
            &fired,
            "producer-session".into(),
            "run-1".into(),
            "pi".into(),
        )
        .unwrap();
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &ModuleMeta {
                    revert_epoch: 8,
                    ..test_meta_with_history_summarizer(awaiting)
                },
                &test_selected_identity_delta(),
            )
            .unwrap();
        let mut producer = ScriptedProducer::default()
            .with_status(Ok(RunState::Terminal))
            .with_output(Ok(producer_output(history_summarizer_xml(
                "stale epoch summary",
            ))));

        let err = reattach_history_summarizer_producer(
            &mut producer,
            reattach_request(&store, &chunk, &prior),
        )
        .await
        .unwrap_err();
        assert!(matches!(
            err,
            HistorySummarizerDriveError::State(HistorySummarizerStateError::Publish(
                HistorySummarizerPublishError::CasConflict { .. }
            ))
        ));
        let after = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(after.state, HistorySummarizerPhase::Idle);
        assert_eq!(
            after.last_failure.as_deref(),
            Some("publish rejected: revert epoch mismatch (session was re-cut mid-firing)")
        );
        assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    }

    #[test]
    fn restart_mid_awaiting_exposes_reattach_ids() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let awaiting = producer_started(
            &match fire(
                &HistorySummarizerDurableState::default(),
                1,
                3,
                "fp".into(),
                test_selected_range_identities(),
                0,
                HistorySegmentSetGeneration::default(),
                10,
            )
            .unwrap()
            {
                FireOutcome::Fired(state) => state,
                FireOutcome::Busy(_) => unreachable!(),
            },
            "producer-session".into(),
            "run-1".into(),
            "pi".into(),
        )
        .unwrap();
        let meta = test_meta_with_history_summarizer(awaiting);
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &meta,
                &test_selected_identity_delta(),
            )
            .unwrap();

        let action = handle_restart_load(&store, "ses", 500).unwrap();
        assert_eq!(
            action,
            RestartAction::ReattachProducer {
                producer_session_id: "producer-session".into(),
                producer_run_id: "run-1".into(),
                producer_harness: Some("pi".into()),
                firing_seq: 1,
                chunk_fingerprint: "fp".into(),
            }
        );
        assert_eq!(
            store.load("ses").unwrap().meta.history_summarizer.state,
            HistorySummarizerPhase::AwaitingProducer,
            "reattach does not clear the durable single-flight"
        );
    }

    /// A placeholder firing has no run in any harness; a restart that finds one awaiting abandons it for a refire instead of asking the model harness for a run it never held.
    #[test]
    fn restart_mid_awaiting_placeholder_run_abandons_for_refire_without_reattach() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let mut awaiting = producer_started(
            &match fire(
                &HistorySummarizerDurableState::default(),
                1,
                3,
                "fp".into(),
                test_selected_range_identities(),
                0,
                HistorySegmentSetGeneration::default(),
                10,
            )
            .unwrap()
            {
                FireOutcome::Fired(state) => state,
                FireOutcome::Busy(_) => unreachable!(),
            },
            "producer-session".into(),
            crate::history_summarizer_chunk::placeholder_run_id("ses"),
            "pi".into(),
        )
        .unwrap();
        awaiting.chunk_retry = Some(HistorySummarizerChunkRetry {
            chunk_start: 1,
            chunk_end: 3,
            chunk_head: None,
            failures: 8,
            overruns: 0,
            held_short: None,
            model_chain_digest: model_chain_digest(&["prov/model".to_string()]),
            token_budget: 8_000,
        });
        let meta = test_meta_with_history_summarizer(awaiting);
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &meta,
                &test_selected_identity_delta(),
            )
            .unwrap();

        assert_eq!(
            handle_restart_load(&store, "ses", 500).unwrap(),
            RestartAction::AbandonedAndRefireEligible { firing_seq: 1 }
        );
        let after = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(after.state, HistorySummarizerPhase::Idle);
        assert_eq!(
            after.chunk_retry,
            Some(HistorySummarizerChunkRetry {
                chunk_start: 1,
                chunk_end: 3,
                chunk_head: None,
                failures: 8,
                overruns: 0,
                held_short: None,
                model_chain_digest: model_chain_digest(&["prov/model".to_string()]),
                token_budget: 8_000,
            }),
            "the refire is still a placeholder firing"
        );
    }

    #[test]
    fn restart_mid_publishing_with_committed_tx_detects_idle() {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let meta = test_meta_with_history_summarizer(publishing_state());
        store
            .commit_with_block_identities_for_test(
                "ses",
                None,
                &CoreState::empty(),
                &meta,
                &test_selected_identity_delta(),
            )
            .unwrap();
        let loaded = store.load("ses").unwrap();
        let predicate = publish_predicate(&loaded.meta.history_summarizer).unwrap();
        store
            .publish_history_summarizer_chunk(HistorySummarizerPublishRequest {
                session_id: "ses",
                expected_row_version: loaded.row_version,
                expected_revert_epoch: 0,
                predicate: &predicate,
                project_path: "git:proj",
                history_segments: &[comp(1, 2, 4, "m4", "summary")],
                events: &[],
                primer_candidates: &[],
                user_memory_candidates: &[],
                publication_floor_ordinal: 5,
                memory_reviewer_nonadmission: None,
                memory_reviewer_activation: None,
                published_at_ms: 0,
            })
            .unwrap();

        assert_eq!(
            handle_restart_load(&store, "ses", 500).unwrap(),
            RestartAction::Done
        );
        assert_eq!(
            store.load("ses").unwrap().meta.history_summarizer.state,
            HistorySummarizerPhase::Idle
        );
    }

    /// A provider that answers each model's run so long after its start was asked for, or never, by the clock of the runtime. `busy` fails the run of its model in that time, as a provider that is overloaded does.
    #[derive(Default)]
    struct TimedProvider {
        answers_after: BTreeMap<&'static str, Duration>,
        busy: Option<&'static str>,
        /// The model whose answer its provider's content filter ends, the one whose run ends on an error that can be about the content, and the one whose answer is no summary.
        filtered: Option<&'static str>,
        refused: Option<&'static str>,
        garbled: Option<&'static str>,
        /// The driver's own bound on a wait, where that is not the daemon's ten minutes.
        own_bound: Option<Duration>,
        /// How long the host's answer to a start is under way.
        start_takes: Duration,
        /// The opening of the subscription to a run's answer yields once, as one over a connection does.
        subscription_yields: bool,
        /// How long the reading of an answer takes behind that.
        reading_takes: Duration,
        /// The connection breaks so long behind the opening of the subscription.
        breaks_after: Option<Duration>,
        /// The answer to the first send is lost, and the send is repeated so long behind it. `sends` counts those that the gate let go. The host has taken the run at the first send where `first_send_is_taken` says so, and else at the one whose answer comes.
        resends_after: Option<Duration>,
        first_send_is_taken: bool,
        sends: usize,
        asked: Vec<String>,
        began: Option<tokio::time::Instant>,
        /// The waits under the driver's own bound, and the second looks behind them.
        own_waits: usize,
        second_looks: usize,
        /// The run of each cancel, and how long after its start the last one came.
        cancels: Vec<String>,
        cancelled_after: Duration,
        cancel_is_unconfirmed: bool,
    }

    impl TimedProvider {
        /// The host knows the run that its last start named, and answers for no other.
        fn holds(&self, run_id: &str) -> Result<(), HistorySummarizerProducerError> {
            let named = format!("run-{}", self.asked.len());
            let lost = HistorySummarizerProducerError::Protocol(format!("{run_id}, not {named}"));
            (run_id == named).then_some(()).ok_or(lost)
        }

        async fn answer(
            &self,
            within: Duration,
        ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
            let model = self.asked.last().expect("a run has begun").as_str();
            let began = self.began.expect("a run has begun");
            let answered = async {
                match self.answers_after.get(model) {
                    Some(after) => tokio::time::sleep_until(began + *after).await,
                    None => std::future::pending().await,
                }
            };
            let timed_out = |_| HistorySummarizerProducerError::TimedOut;
            tokio::time::timeout(within, answered)
                .await
                .map_err(timed_out)?;
            let failed = |detail: &str, class| HistorySummarizerProducerError::RunFailed {
                run_id: "run".to_owned(),
                detail: detail.to_owned(),
                classification: Some(ErrorClassification {
                    class,
                    retry_after_secs: None,
                    scope: ErrorScope::Model,
                }),
                class_field_present: true,
            };
            if self.busy == Some(model) {
                let busy = "opencode provider reported an error (status 529)";
                return Err(failed(busy, ErrorClass::Transient));
            }
            if self.filtered == Some(model) {
                let stop = host_runtime::model_execution::backend::PI_CONTENT_FILTER_MESSAGE;
                return Err(failed(stop, ErrorClass::Permanent));
            }
            if self.refused == Some(model) {
                let doubt =
                    "opencode provider reported an error that can be about the request's content";
                return Err(failed(doubt, ErrorClass::Permanent));
            }
            if self.garbled == Some(model) {
                return Ok(producer_output("no summary".to_owned()));
            }
            Ok(producer_output(history_summarizer_xml("summary")))
        }
    }

    #[async_trait::async_trait]
    impl HistorySummarizerProducerDriver for TimedProvider {
        async fn bind_session(&mut self, _: &str) -> Result<(), HistorySummarizerProducerError> {
            Ok(())
        }

        async fn start_with_generation_gated(
            &mut self,
            session_id: &str,
            system: &str,
            prompt: &str,
            model: &str,
            _max_output_tokens: u32,
            gate: &(dyn Fn() -> bool + Sync),
        ) -> Result<RunHandle, HistorySummarizerProducerError> {
            use crate::history_summarizer_producer::HistorySummarizerCallFailure as Failure;
            let lost = HistorySummarizerSendOutcome::OutcomeUnknown;
            let unknown = Failure::untagged(lost, "disconnected", "the answer was lost");
            for resend in std::iter::once(None).chain(self.resends_after.map(Some)) {
                tokio::time::sleep(resend.unwrap_or_default()).await;
                if !gate() {
                    return Err(HistorySummarizerProducerError::Call(unknown));
                }
                self.sends += 1;
                if self.first_send_is_taken && self.sends == 1 {
                    self.began = Some(tokio::time::Instant::now());
                }
            }
            let taken = self.began.take_if(|_| self.first_send_is_taken);
            let handle = self.start(session_id, system, prompt, model).await;
            self.began = taken.or(self.began);
            handle
        }

        async fn start(
            &mut self,
            _session_id: &str,
            _system: &str,
            _prompt: &str,
            model: &str,
        ) -> Result<RunHandle, HistorySummarizerProducerError> {
            self.asked.push(model.to_owned());
            self.began = Some(tokio::time::Instant::now());
            tokio::time::sleep(self.start_takes).await;
            Ok(run_handle(&format!("run-{}", self.asked.len())))
        }

        async fn await_output(
            &mut self,
            run_id: &str,
        ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
            self.holds(run_id)?;
            self.own_waits += 1;
            if self.subscription_yields {
                tokio::task::yield_now().await;
            }
            tokio::time::sleep(self.reading_takes).await;
            if let Some(breaks_after) = self.breaks_after {
                tokio::time::sleep(breaks_after).await;
                return Err(HistorySummarizerProducerError::UnexpectedStreamEnd);
            }
            let own = crate::history_summarizer_producer::DEFAULT_AWAIT_TIMEOUT;
            self.answer(self.own_bound.unwrap_or(own)).await
        }

        async fn redrain_output(
            &mut self,
            run_id: &str,
        ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
            self.holds(run_id)?;
            self.second_looks += 1;
            self.answer(Duration::from_secs(60)).await
        }

        async fn status(
            &mut self,
            run_id: &str,
        ) -> Result<RunState, HistorySummarizerProducerError> {
            self.holds(run_id)?;
            let model = self.asked.last().expect("a run has begun").as_str();
            let began = self.began.expect("a run has begun");
            let takes = self.answers_after.get(model);
            let is_over = takes.is_some_and(|takes| began.elapsed() >= *takes);
            Ok(if is_over {
                RunState::Terminal
            } else {
                RunState::Active
            })
        }

        async fn cancel(&mut self, run_id: &str) -> Result<(), HistorySummarizerProducerError> {
            self.cancels.push(run_id.to_owned());
            self.cancelled_after = self.began.expect("a run has begun").elapsed();
            if self.cancel_is_unconfirmed {
                return Err(HistorySummarizerProducerError::TimedOut);
            }
            Ok(())
        }

        async fn close(&mut self) -> Result<(), HistorySummarizerProducerError> {
            Ok(())
        }
    }

    /// Fires `chain` at `provider` under `limits`, a `provider_timeouts_ms`, by the firing's clock `now`: whether a summary was stored, how long the firing took, and what the session's row says of it.
    async fn fire_by(
        limits: serde_json::Value,
        chain: &[&str],
        provider: &mut TimedProvider,
        now: fn() -> i64,
    ) -> (bool, Duration, HistorySummarizerDurableState) {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        seed_prior_history_segment(&store);
        let (chunk, prior) = (history_summarizer_chunk(), prior_ranges());
        let models: Vec<String> = chain.iter().map(|model| (*model).to_owned()).collect();
        let mut request = fire_request(&store, "prompt", &models, &chunk, &prior);
        request.provider_timeouts = serde_json::from_value(limits).unwrap();
        request.completion_now_ms = now;
        let host_runs = HostRuns::default();
        request.host_runs = Some(&host_runs);
        let began = tokio::time::Instant::now();
        let outcome = run_history_summarizer_firing(provider, request).await;
        let is_left = host_runs.of("ses").is_some();
        assert_eq!(is_left, provider.cancel_is_unconfirmed, "{outcome:?}");
        let completed = matches!(outcome, Ok(HistorySummarizerDriveOutcome::Completed(_)));
        // The seeded segment, and the run's own where it is stored.
        let stored = store.load_history_segments("ses").unwrap().len() == 2;
        assert_eq!(stored, completed);
        let state = store.load("ses").unwrap().meta.history_summarizer;
        (stored, began.elapsed(), state)
    }

    async fn fire_under(
        limits: serde_json::Value,
        chain: &[&str],
        provider: &mut TimedProvider,
    ) -> (bool, Duration, HistorySummarizerDurableState) {
        fire_by(limits, chain, provider, || 123).await
    }

    fn counts(state: &HistorySummarizerDurableState) -> Option<(u32, u32)> {
        let retry = state.chunk_retry.as_ref()?;
        Some((retry.failures, retry.overruns))
    }

    /// The runs of the counted chunk that a harness's limit ended, by the place of each provider: Anthropic's is the second.
    fn held_short(state: &HistorySummarizerDurableState) -> [Option<(u32, u8)>; 4] {
        let retry = state.chunk_retry.as_ref();
        retry.and_then(|retry| retry.held_short).unwrap_or_default()
    }

    /// The limits that the session's failures name, by model.
    fn told_limits(state: &HistorySummarizerDurableState) -> Vec<Option<u32>> {
        let failed = state.model_failures.as_ref().map(|told| told.models.iter());
        (failed.into_iter().flatten())
            .map(|failure| failure.harness_limit_ms)
            .collect()
    }

    /// The wait for a model's answer ends at the limit that the harness sets on its provider, and behind it nobody looks again: the run is cancelled, the firing has failed with its backoff, the chunk has a run over its time and no failure, and the session's failures name the limit. So it is at the largest limit under the daemon's own bound. An answer ahead of the limit is stored. A provider that is busy ahead of it has its own cause, and no limit beside it.
    #[tokio::test(start_paused = true)]
    async fn a_wait_that_the_harness_limit_ends_is_a_run_over_its_time_without_a_second_look() {
        let ms = Duration::from_millis;
        for (limit, after, busy, summarized, took) in [
            (1_000, Some(2_000), false, false, 1_000),
            (1_000, None, false, false, 1_000),
            (1_000, Some(500), false, true, 500),
            (1_000, Some(500), true, false, 500),
            (599_999, None, false, false, 599_999),
        ] {
            let case = format!("{limit} ms, an answer after {after:?} ms, busy: {busy}");
            let mut provider = TimedProvider {
                busy: busy.then_some("anthropic/a"),
                answers_after: after
                    .map(|after| ("anthropic/a", ms(after)))
                    .into_iter()
                    .collect(),
                ..Default::default()
            };
            let limits =
                serde_json::json!({"anthropic": limit, "mistral": "no provider of the daemon's"});
            let (stored, elapsed, state) =
                fire_under(limits, &["anthropic/a"], &mut provider).await;
            assert_eq!((stored, elapsed), (summarized, ms(took)), "{case}");
            assert_eq!(
                (provider.own_waits, provider.second_looks),
                (1, 0),
                "{case}"
            );
            let cancelled: &[&str] = if summarized { &[] } else { &["run-1"] };
            assert_eq!(provider.cancels, cancelled, "{case}");
            if summarized {
                assert_eq!(state.model_failures, None);
                continue;
            }
            let ended = (HistorySummarizerPhase::Idle, Some(999));
            assert_eq!(
                (state.state.clone(), state.failure_backoff_at_ms),
                ended,
                "{case}"
            );
            assert_eq!(counts(&state), (!busy).then_some((0, 1)), "{case}");
            let at_limit = (!busy).then_some((limit, 1));
            assert_eq!(held_short(&state), [None, at_limit, None, None], "{case}");
            assert_eq!(told_limits(&state), [(!busy).then_some(limit)], "{case}");
            let failed = &state.model_failures.expect("no summary").models[0];
            assert_eq!(failed.cause, ModelFailureCause::Unavailable, "{case}");
        }
    }

    /// The limit is the firing's own to keep, whatever bound the driver has. A driver whose bound is ahead of the limit keeps its one more look, and that look ends at the limit as a first wait does: the run is cancelled, the next model is asked where the cancel is confirmed, and its summary is stored. Where the cancel is not confirmed no further model is asked.
    #[tokio::test(start_paused = true)]
    async fn a_second_look_behind_a_drivers_shorter_bound_ends_at_the_limit() {
        let ms = Duration::from_millis;
        let chain = ["anthropic/a", "openai/b"];
        let limits = serde_json::json!({"anthropic": 1_000});
        let slow_driver = |cancel_is_unconfirmed| TimedProvider {
            own_bound: Some(ms(400)),
            answers_after: BTreeMap::from([("openai/b", ms(200))]),
            cancel_is_unconfirmed,
            ..Default::default()
        };
        let mut provider = slow_driver(false);
        let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
        assert_eq!((stored, elapsed), (true, ms(1_200)));
        assert_eq!(provider.asked, chain);
        assert_eq!((provider.own_waits, provider.second_looks), (2, 1));
        assert_eq!(provider.cancels, ["run-1"]);
        assert_eq!(counts(&state), None);

        let mut provider = slow_driver(true);
        let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
        assert_eq!((stored, elapsed), (false, ms(1_000)));
        assert_eq!(provider.asked, ["anthropic/a"]);
        assert_eq!((provider.own_waits, provider.second_looks), (1, 1));
        assert_eq!(counts(&state), Some((0, 1)));
        assert_eq!(told_limits(&state), [Some(1_000)]);
        assert_eq!(state.failure_backoff_at_ms, Some(999));

        // A look that ends for another reason ends the firing, as without a limit: no further model is asked.
        let mut provider = TimedProvider {
            own_bound: Some(ms(400)),
            ..Default::default()
        };
        let long = serde_json::json!({"anthropic": 500_000});
        let (stored, elapsed, state) = fire_under(long, &chain, &mut provider).await;
        assert_eq!((stored, elapsed), (false, ms(60_400)));
        assert_eq!(provider.asked, ["anthropic/a"]);
        assert_eq!((provider.own_waits, provider.second_looks), (1, 1));
        assert_eq!(counts(&state), Some((0, 1)));
        assert_eq!(told_limits(&state), [None]);
    }

    /// The limit does not begin with the wait for the answer. The firing's clock is read between the send and that wait, and here that read takes 800 ms of the limit's 1,000: a limit that began with the wait would end 1,800 ms behind the start.
    #[tokio::test]
    async fn the_limit_does_not_begin_with_the_wait_for_the_answer() {
        let slow = || {
            std::thread::sleep(Duration::from_millis(800));
            123
        };
        let mut provider = TimedProvider::default();
        let limits = serde_json::json!({"anthropic": 1_000});
        let (stored, _, state) = fire_by(limits, &["anthropic/a"], &mut provider, slow).await;
        assert!(!stored);
        assert_eq!(told_limits(&state), [Some(1_000)]);
        let ended = provider.cancelled_after;
        assert!(ended < Duration::from_millis(1_600), "{ended:?}");
    }

    /// A limit at the daemon's own ten minutes or over them, and none, leave the wait as it was: the producer's own bound, one more look behind it, and a run over its time alone.
    #[tokio::test(start_paused = true)]
    async fn a_limit_that_is_not_under_the_daemons_own_bound_changes_nothing() {
        for limits in [
            serde_json::json!({"anthropic": 600_000}),
            serde_json::json!({"anthropic": 700_000}),
            serde_json::json!({"openai": 1_000}),
            serde_json::json!({}),
        ] {
            let mut provider = TimedProvider::default();
            let chain = ["anthropic/a", "openai/b"];
            let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
            assert!(!stored, "{limits}");
            assert_eq!(elapsed, Duration::from_secs(660), "{limits}");
            assert_eq!(provider.asked, ["anthropic/a"], "{limits}");
            assert_eq!(
                (provider.own_waits, provider.second_looks),
                (1, 1),
                "{limits}"
            );
            assert_eq!(counts(&state), Some((0, 1)), "{limits}");
            assert_eq!(held_short(&state), [None; 4], "{limits}");
            assert_eq!(told_limits(&state), [None], "{limits}");
        }
    }

    /// Behind a wait that a limit ended the next model of the chain is asked, by the limit of its own provider, where the cancel of the first run is confirmed. A summary that it gives is stored, and nothing stays counted against the chunk. Where it gives none, the firing counts one run over its time: under the second model's provider where that ended at its own limit, and under the first's where the second was busy. Where the cancel is not confirmed no further model is asked, the try has failed, and the run stays among those at the host, which holds the next one.
    #[tokio::test(start_paused = true)]
    async fn the_next_model_is_asked_behind_a_limit_where_the_cancel_is_confirmed() {
        let ms = Duration::from_millis;
        let chain = ["anthropic/a", "openai/b"];
        let answers = || BTreeMap::from([("openai/b", ms(200))]);
        let first_alone = serde_json::json!({"anthropic": 1_000});
        let both = serde_json::json!({"anthropic": 1_000, "openai": 100});
        for (limits, busy, took, cancels, counted, told) in [
            (&first_alone, None, 1_200, 1, None, vec![]),
            (
                &both,
                None,
                1_100,
                2,
                Some((0, 1)),
                vec![Some(1_000), Some(100)],
            ),
            (
                &first_alone,
                Some("openai/b"),
                1_200,
                2,
                Some((0, 1)),
                vec![Some(1_000), None],
            ),
        ] {
            let case = format!("{limits}, busy: {busy:?}");
            let mut provider = TimedProvider {
                answers_after: answers(),
                busy,
                ..Default::default()
            };
            let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
            assert_eq!((stored, elapsed), (counted.is_none(), ms(took)), "{case}");
            assert_eq!(provider.asked, chain, "{case}");
            assert_eq!(
                (provider.own_waits, provider.second_looks),
                (2, 0),
                "{case}"
            );
            assert_eq!(provider.cancels, ["run-1", "run-2"][..cancels], "{case}");
            assert_eq!(
                (counts(&state), told_limits(&state)),
                (counted, told),
                "{case}"
            );
            // Anthropic is the second and OpenAI the fourth of the providers that the daemon calls.
            let held = match (counted, busy) {
                (None, _) => [None; 4],
                (_, None) => [None, None, None, Some((100, 1))],
                (_, Some(_)) => [None, Some((1_000, 1)), None, None],
            };
            assert_eq!(held_short(&state), held, "{case}");
        }

        let mut provider = TimedProvider {
            answers_after: answers(),
            cancel_is_unconfirmed: true,
            ..Default::default()
        };
        let (stored, _, state) = fire_under(first_alone, &chain, &mut provider).await;
        assert!(!stored);
        assert_eq!(
            (provider.asked.as_slice(), provider.cancels.as_slice()),
            (&["anthropic/a".to_owned()][..], &["run-1".to_owned()][..]),
            "a run that can be alive has no second beside it"
        );
        assert_eq!(counts(&state), Some((0, 1)));
        assert_eq!(state.failure_backoff_at_ms, Some(999));
    }

    /// An end of a model behind one that ended at its limit counts as it does without a limit, and the limit's end adds no run over the time beside it: the firing counts once, by that end. A content filter's stop counts for the fourth failure at least, and an answer that is no summary for one.
    #[tokio::test(start_paused = true)]
    async fn an_end_that_counts_behind_a_limits_end_counts_as_without_a_limit() {
        let chain = ["anthropic/a", "openai/b"];
        let answers = || BTreeMap::from([("openai/b", Duration::from_millis(200))]);
        let stopped = TimedProvider {
            answers_after: answers(),
            filtered: Some("openai/b"),
            ..Default::default()
        };
        let garbled = TimedProvider {
            answers_after: answers(),
            garbled: Some("openai/b"),
            ..Default::default()
        };
        for (mut provider, counted) in [(stopped, (4, 0)), (garbled, (1, 0))] {
            let limits = serde_json::json!({"anthropic": 1_000});
            let (stored, elapsed, state) = fire_under(limits, &chain, &mut provider).await;
            assert_eq!((stored, elapsed), (false, Duration::from_millis(1_200)));
            assert_eq!(provider.asked, chain);
            assert_eq!(counts(&state), Some(counted));
        }
    }

    /// The limit counts from the first send of the run to the host, and not from the host's answer to it, which can come late, as behind a send that was lost and sent again: the run can be under way all that time.
    #[tokio::test(start_paused = true)]
    async fn the_limit_counts_from_the_first_send_and_not_from_its_answer() {
        let mut provider = TimedProvider {
            start_takes: Duration::from_millis(600),
            ..Default::default()
        };
        let limits = serde_json::json!({"anthropic": 1_000});
        let (stored, elapsed, state) = fire_under(limits, &["anthropic/a"], &mut provider).await;
        assert_eq!((stored, elapsed), (false, Duration::from_millis(1_000)));
        assert_eq!(provider.cancels, ["run-1"]);
        assert_eq!(told_limits(&state), [Some(1_000)]);
    }

    /// A wait that ended at the limit is kept where the model behind it ends behind its second look, for a cause that counts nothing: the firing counts the first model's run over the time, under its provider and its limit.
    #[tokio::test(start_paused = true)]
    async fn a_limits_end_is_kept_where_the_next_model_ends_behind_its_second_look() {
        let ms = Duration::from_millis;
        let chain = ["anthropic/a", "openai/b"];
        let mut provider = TimedProvider {
            own_bound: Some(ms(400)),
            answers_after: BTreeMap::from([("openai/b", ms(500))]),
            busy: Some("openai/b"),
            ..Default::default()
        };
        let limits = serde_json::json!({"anthropic": 1_000});
        let (stored, _, state) = fire_under(limits, &chain, &mut provider).await;
        assert!(!stored);
        assert_eq!(provider.asked, chain);
        assert_eq!((provider.own_waits, provider.second_looks), (2, 2));
        assert_eq!(counts(&state), Some((0, 1)));
        assert_eq!(held_short(&state), [None, Some((1_000, 1)), None, None]);
    }

    /// A send that is repeated begins no new count: the wait ends at the limit behind the first send, though the second went out 300 ms later and was answered 300 ms behind that. A send that is repeated behind the end of the attempt's time goes all the same, since its answer names the run. The first look at that run's answer has a second of its own, and the run is cancelled only then, by its name: 2,500 ms after the first send where the host had taken it there, and a second after the repeat began it.
    #[tokio::test(start_paused = true)]
    async fn a_repeated_send_begins_no_new_count_and_names_the_run_behind_the_attempts_time() {
        let ms = Duration::from_millis;
        let chain = ["anthropic/a", "openai/b"];
        let limits = serde_json::json!({"anthropic": 1_000});
        let mut provider = TimedProvider {
            resends_after: Some(ms(300)),
            start_takes: ms(300),
            cancel_is_unconfirmed: true,
            ..Default::default()
        };
        let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
        assert_eq!((stored, elapsed), (false, ms(1_000)));
        assert_eq!((provider.sends, provider.cancels.len()), (2, 1));
        assert_eq!(told_limits(&state), [Some(1_000)]);

        for (first_send_is_taken, went_on) in [(true, ms(2_500)), (false, ms(1_000))] {
            let mut provider = TimedProvider {
                resends_after: Some(ms(1_500)),
                first_send_is_taken,
                cancel_is_unconfirmed: true,
                ..Default::default()
            };
            let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
            assert_eq!((stored, elapsed), (false, ms(2_500)));
            assert_eq!(provider.sends, 2, "the second send goes");
            assert_eq!(provider.asked, ["anthropic/a"]);
            assert_eq!(provider.cancels, ["run-1"], "by the name that it brought");
            assert_eq!(provider.cancelled_after, went_on, "{first_send_is_taken}");
            assert_eq!(told_limits(&state), [Some(1_000)]);
        }
    }

    /// A run whose name came behind the limit's end, by a send that was repeated, can have ended in time. Its answer stands at the host then, and the first look takes it, though the opening of the subscription yields and the reading takes longer than a second: a summary is stored, and an error that can be about the content ends the chain there and counts for the fourth failure, as it does without a limit.
    #[tokio::test(start_paused = true)]
    async fn an_answer_that_stands_at_the_host_is_taken_where_the_runs_name_came_behind_the_limit()
    {
        let ms = Duration::from_millis;
        let chain = ["anthropic/a", "openai/b"];
        let limits = serde_json::json!({"anthropic": 1_000});
        for (refused, counted) in [(None, None), (Some("anthropic/a"), Some((4, 0)))] {
            let mut provider = TimedProvider {
                resends_after: Some(ms(1_500)),
                first_send_is_taken: true,
                answers_after: BTreeMap::from([("anthropic/a", ms(500))]),
                subscription_yields: true,
                reading_takes: ms(1_100),
                refused,
                ..Default::default()
            };
            let (stored, elapsed, state) = fire_under(limits.clone(), &chain, &mut provider).await;
            assert_eq!((stored, elapsed), (refused.is_none(), ms(2_600)));
            assert_eq!(provider.asked, ["anthropic/a"], "no next model is asked");
            assert_eq!(counts(&state), counted);
            assert_eq!(held_short(&state), [None; 4]);
        }
    }

    /// The name of a run comes ahead of its limit's end, the run is refused for its content, and the write of the row ends behind the limit. The refusal stands at the host and keeps its meaning, however long its reading takes: no next model is shown that content, and it counts for the fourth failure. It rejects a wait that is over with the limit where it has not begun yet.
    #[tokio::test]
    async fn a_refusal_behind_a_slow_write_keeps_its_meaning_and_goes_to_no_next_model() {
        let slow = || {
            std::thread::sleep(Duration::from_millis(300));
            123
        };
        let mut provider = TimedProvider {
            start_takes: Duration::from_millis(900),
            answers_after: BTreeMap::from([("anthropic/a", Duration::from_millis(950))]),
            refused: Some("anthropic/a"),
            subscription_yields: true,
            reading_takes: Duration::from_millis(50),
            ..Default::default()
        };
        let limits = serde_json::json!({"anthropic": 1_000});
        let chain = ["anthropic/a", "openai/b"];
        let (stored, _, state) = fire_by(limits, &chain, &mut provider, slow).await;
        assert!(!stored);
        assert_eq!(provider.asked, ["anthropic/a"]);
        assert_eq!(counts(&state), Some((4, 0)));
        assert_eq!(told_limits(&state), [None]);
    }

    /// The daemon's own eleven minutes count from the first send as well: an answer to the send that takes 20 seconds leaves the second look 40 of its 60. It rejects a wait and a look that each have their whole time.
    #[tokio::test(start_paused = true)]
    async fn a_slow_start_gives_a_run_no_time_beyond_the_daemons_own() {
        let mut provider = TimedProvider {
            start_takes: Duration::from_secs(20),
            ..Default::default()
        };
        let none = serde_json::json!({});
        let (stored, elapsed, _) = fire_under(none, &["anthropic/a"], &mut provider).await;
        assert_eq!((stored, elapsed), (false, Duration::from_secs(660)));
        assert_eq!((provider.own_waits, provider.second_looks), (1, 1));
    }

    /// The row of a session without a route is freed though a pass writes to it meanwhile. Where a route has opened by the second read, the row is the new visit's and stays. It rejects a write that is lost and told as done, and one that goes by the first look for a route.
    #[test]
    fn a_routeless_row_is_freed_behind_another_writer_and_kept_behind_a_new_route() {
        for opens in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = std::rc::Rc::new(store(dir.path()));
            let loaded = store.load("ses").unwrap();
            let mut meta = loaded.meta;
            meta.history_summarizer = HistorySummarizerDurableState {
                state: HistorySummarizerPhase::AwaitingProducer,
                firing_seq: 1,
                producer_run_id: Some("run-1".into()),
                ..Default::default()
            };
            store.commit("ses", None, &loaded.core, &meta).unwrap();
            let pass = std::rc::Rc::clone(&store);
            let attempts = write_ahead_of_the_firing(
                |attempt| attempt == 1,
                move || {
                    commit_as_a_pass(&pass);
                },
            );
            let is_routeless = || !(opens && attempts.get() > 0);
            let freed = free_routeless_row(&store, "ses", is_routeless);
            BEFORE_STATE_COMMIT.set(None);
            freed.unwrap();
            let state = store.load("ses").unwrap().meta.history_summarizer.state;
            let left = [
                HistorySummarizerPhase::Idle,
                HistorySummarizerPhase::AwaitingProducer,
            ];
            assert_eq!(state, left[usize::from(opens)]);
        }
    }

    /// A run whose name came behind the limit's end and that is at work still has passed its limit, whatever ends the look at it: a failure of its own, as of a run that the repeated send began, or a connection that breaks. It counts as a run at its limit. The next model is asked behind a broken connection whose run is confirmed to have ended, and no next model is shown a text that the first one's provider refused. Where the cancel is not confirmed, the run stays among those at the host.
    #[tokio::test(start_paused = true)]
    async fn a_run_at_work_behind_its_limit_counts_at_the_limit_whatever_ends_the_look() {
        let ms = Duration::from_millis;
        let limits = serde_json::json!({"anthropic": 1_000});
        for breaks_after in [None, Some(ms(500))] {
            for cancel_is_unconfirmed in [false, true] {
                let mut provider = TimedProvider {
                    resends_after: Some(ms(1_500)),
                    answers_after: BTreeMap::from([("anthropic/a", ms(500))]),
                    refused: Some("anthropic/a"),
                    breaks_after,
                    cancel_is_unconfirmed,
                    ..Default::default()
                };
                let chain = ["anthropic/a", "openai/b"];
                let (stored, elapsed, state) =
                    fire_under(limits.clone(), &chain, &mut provider).await;
                if breaks_after.is_some() && !cancel_is_unconfirmed {
                    assert_eq!(provider.asked, chain);
                    continue;
                }
                assert_eq!(provider.asked, ["anthropic/a"]);
                assert_eq!(provider.cancels, ["run-1"]);
                assert_eq!((stored, elapsed), (false, ms(2_000)));
                assert_eq!(counts(&state), Some((0, 1)));
                assert_eq!(held_short(&state), [None, Some((1_000, 1)), None, None]);
                assert_eq!(told_limits(&state), [Some(1_000)]);
            }
        }
    }

    /// The name of a run comes ahead of its limit's end, and the write of the row behind it. That run was named in time and gets no second of its own: it ends with the limit. The write takes 300 ms here, and the run would answer 1,000 ms behind the limit.
    #[tokio::test]
    async fn a_slow_write_gives_a_run_that_was_named_in_time_no_further_look() {
        let slow = || {
            std::thread::sleep(Duration::from_millis(300));
            123
        };
        let mut provider = TimedProvider {
            start_takes: Duration::from_millis(900),
            answers_after: BTreeMap::from([("anthropic/a", Duration::from_millis(2_000))]),
            ..Default::default()
        };
        let limits = serde_json::json!({"anthropic": 1_000});
        let (stored, _, state) = fire_by(limits, &["anthropic/a"], &mut provider, slow).await;
        assert!(!stored);
        assert_eq!(told_limits(&state), [Some(1_000)]);
    }

    /// The count by provider and the total stay in step. A pair of another limit gives its runs back to the total, as a pass with that limit does. A pair that is full takes no further run, and the total then takes none either. The run at the daemon's own limit stays through both.
    #[test]
    fn a_providers_count_and_the_total_stay_in_step() {
        let range = HistorySummarizerChunkRange {
            from_ordinal: 1,
            to_ordinal: 9,
        };
        let key = retry_key(&["anthropic/a".to_owned()], 8_000);
        let count = |kept: Option<&HistorySummarizerChunkRetry>, fault| {
            let counted = count_on_chunk(kept, &range, None, &key, fault);
            assert_eq!(counted.failures, 0);
            counted
        };
        // Anthropic is the second of the providers that the daemon calls.
        let of_anthropic = |pair| Some([None, Some(pair), None, None]);
        let mut counted = count(None, ChunkFault::Overran);
        for _ in 0..2 {
            counted = count(Some(&counted), ChunkFault::HeldShort(1, 100));
        }
        let in_step = (counted.overruns, counted.held_short);
        assert_eq!(in_step, (3, of_anthropic((100, 2))));
        counted = count(Some(&counted), ChunkFault::HeldShort(1, 200));
        let in_step = (counted.overruns, counted.held_short);
        assert_eq!(in_step, (2, of_anthropic((200, 1))));
        for _ in 0..300 {
            counted = count(Some(&counted), ChunkFault::HeldShort(1, 200));
        }
        let in_step = (counted.overruns, counted.held_short);
        assert_eq!(in_step, (256, of_anthropic((200, 255))));
    }
}
