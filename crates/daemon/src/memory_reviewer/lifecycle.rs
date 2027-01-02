//! The MemoryReviewer's operator surface and expiry maintenance: one task per data home samples content-free ledger facts from the Memory Store into the `metrics.memory_reviewer` block and runs the kind-specific cleanup between samples. The Memory Store closes jobs and frozen selections past their queue deadlines with recorded terminal outcomes. The Kernel retires expired MemoryReviewer-only captures and each captured message that a memory once cited, once no live row cites it and no memory review holds it, then abandons expired staging runs and review inputs, releases capture pins, and reclaims unreferenced artifacts through its own staging maintenance. Behind that it asks its collector again for the artifacts that a deleted session, an erased record or a message behind its last citation left. Neither sweep touches a live reservation, an accepted dependency, or an independent original: the Memory Store spares receipts in progress, and the Kernel's staging maintenance abandons only runs past their deadline and deletes only terminal rows past retention. The same pass prunes the capture queue under the hour's claim that an enqueue takes too, and last the Kernel's outbox: each row up to the lowest checkpoint of the registered consumers, whatever its age, and none where no consumer is registered.

use std::collections::HashSet;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use arc_swap::ArcSwap;
use kernel::source_identity::identity_digest;
use memory_store::{MemoryReviewerStatusFacts, MemoryStore};
use serde::Serialize;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::kernel_routes::erase::WaitingMessages;
use crate::kernel_routes::{KernelOpenCoordinator, KernelState, erase};
use crate::memory_capture::{PASS_TRUNCATION_WAIT, truncate_cleared_captures};
use crate::source_capture;

/// Idle interval between passes when the last slice advanced nothing and the sample landed.
pub const SAMPLE_INTERVAL: Duration = Duration::from_secs(30);
/// How long a pass works at most at the cuts that erases owe. The sample behind them is not to be stale by then
/// ([`SAMPLE_STALE_AFTER`]).
const CUTS_END_WITHIN: Duration = Duration::from_secs(4 * 60);
/// Interval after a pass that advanced cleanup or failed to sample, so a backlog drains and a failure is retried without waiting out the idle interval.
pub const SAMPLE_RETRY_INTERVAL: Duration = Duration::from_secs(5);
/// A `ready` block older than this reads as unavailable, on the monotonic clock.
pub const SAMPLE_STALE_AFTER: Duration = Duration::from_secs(300);
/// Cap on staging maintenance calls per slice. Only the staging-run deleter inside a call is batched; artifact GC walks every object each call, so a repeat is earned only by a full deleter batch.
pub const MAINTENANCE_PASSES_PER_SLICE: usize = 4;
/// The kind of a commit of [`end_uncited_captures`], which leads its operation key.
const CITATION_END: &str = "source-citation-end";
/// The commits whose ended artifacts each pass asks the collector for again: the pages of a session's retirement, the retirement of an erased record's claims, and the end of captured messages behind their last citation. Each is a producer and the kind that leads its operation key. An erase that ended `done` beside live evidence of the same bytes has overwritten the address in its own rows, so a walk that reads the erase's commit behind that finds no file by it.
pub(crate) const ENDED_BY: [(&str, &str); 3] = [
    (source_capture::PRODUCER, source_capture::SESSION_RETIRE),
    (erase::PRODUCER, erase::CLAIMS),
    (source_capture::PRODUCER, CITATION_END),
];

/// The most captures that one pass ends behind their last citation, in one commit: as many as the expiry sweep takes.
const CITATION_END_PAGE: NonZeroUsize =
    NonZeroUsize::new(kernel::MAX_EXPIRED_CAPTURES_PER_CALL).unwrap();
/// How long the read of [`end_uncited_captures`] waits for a pooled reader.
const CITATION_READ_WAIT: Duration = Duration::from_secs(5);

/// Whether the deployment owner's activation record admits MemoryReviewer disclosure, from a closed set: `open`, or the closed reason's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationState {
    Open,
    Closed(&'static str),
}

impl Serialize for ActivationStateText {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0.as_str())
    }
}

/// The wire spelling of an activation state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivationStateText(pub ActivationState);

impl ActivationState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed(reason) => reason,
        }
    }
}

impl From<&super::activation::Closed> for ActivationState {
    fn from(closed: &super::activation::Closed) -> Self {
        use super::activation::Closed;
        Self::Closed(match closed {
            Closed::Missing => "missing",
            Closed::Refused(_) => "refused",
            Closed::Unreadable(_) => "unreadable",
            Closed::Malformed => "malformed",
            Closed::IdentityMismatch(_) => "identity_mismatch",
            Closed::Unacknowledged => "unacknowledged",
            Closed::UnknownCredential => "unknown_credential",
            Closed::Undialable(_) => "unavailable",
        })
    }
}

/// The `memory_reviewer` block under the context component's metrics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MemoryReviewerHealthBlock {
    pub memory_reviewer_state: MemoryReviewerState,
    /// The activation gate as the worker last evaluated it; `unknown` until the worker's first pass, `stale` once that evaluation has outlived [`SAMPLE_STALE_AFTER`].
    pub activation_state: ActivationStateText,
    /// Milliseconds since the epoch when the facts were last sampled; `None` until the first sample lands.
    pub sampled_at_ms: Option<i64>,
    /// Jobs and selections the last sweep closed as expired.
    pub swept_jobs: u64,
    pub swept_selections: u64,
    #[serde(flatten)]
    pub facts: Option<MemoryReviewerStatusFacts>,
    #[serde(flatten)]
    pub session_review: SessionReviewCounts,
}

/// What the session review did since the daemon started. `PassOutcome::requests` counts the requests issued, those that no model received among them, and its debug text is a receipt's payload, so these stand here.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SessionReviewCounts {
    /// When the latest of `sessions_given_up` was recorded, in milliseconds since the epoch.
    pub session_given_up_at_ms: Option<i64>,
    /// Passes that read a session and went on with it.
    pub session_passes: u64,
    /// Requests that a model answered or can have seen.
    pub session_requests: u64,
    /// Receipts written with their attempts spent.
    pub sessions_given_up: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryReviewerState {
    Starting,
    Ready,
    Unavailable,
}

impl MemoryReviewerHealthBlock {
    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).expect("memory_reviewer health block serializes")
    }

    fn starting() -> Self {
        Self {
            memory_reviewer_state: MemoryReviewerState::Starting,
            activation_state: ActivationStateText(ActivationState::Closed("unknown")),
            sampled_at_ms: None,
            swept_jobs: 0,
            swept_selections: 0,
            facts: None,
            session_review: SessionReviewCounts::default(),
        }
    }

    /// Cleanup or sampling failed: the block reads as unavailable and keeps the last successful sample time, so the age of the last good sample stays visible.
    fn unavailable(sampled_at_ms: Option<i64>) -> Self {
        Self {
            memory_reviewer_state: MemoryReviewerState::Unavailable,
            activation_state: ActivationStateText(ActivationState::Closed("unknown")),
            sampled_at_ms,
            swept_jobs: 0,
            swept_selections: 0,
            facts: None,
            session_review: SessionReviewCounts::default(),
        }
    }
}

struct Published {
    block: MemoryReviewerHealthBlock,
    stale_at: Instant,
}

/// The worker's latest gate evaluation. `reason` is the operator-facing closed reason, which the wire block does not carry.
struct GateEvaluation {
    state: ActivationState,
    reason: Option<String>,
    /// When the evaluation stops being current: a worker that stopped evaluating must not keep reporting `open`.
    stale_at: Instant,
}

/// The sampler's published projection; `health()` reads it and never touches the store. The activation state is the worker's, published beside the sampler's block.
pub struct MemoryReviewerStatus {
    snapshot: ArcSwap<Published>,
    /// The owner's activation record as the worker last evaluated it; `None` until the first evaluation, which nothing can age.
    activation: ArcSwap<Option<GateEvaluation>>,
    /// A recorded approval opened during these process-local usage counts. Its direct reviews were not counted.
    recorded_usage_excluded: AtomicBool,
    /// When the worker's latest pass over projects under the review switch stops being current; `None` while no such project is under review.
    switched: ArcSwap<Option<Instant>>,
    session_review: Mutex<SessionReviewCounts>,
}

impl Default for MemoryReviewerStatus {
    fn default() -> Self {
        Self {
            snapshot: ArcSwap::from_pointee(Published {
                block: MemoryReviewerHealthBlock::starting(),
                stale_at: Instant::now() + SAMPLE_STALE_AFTER,
            }),
            activation: ArcSwap::from_pointee(None),
            recorded_usage_excluded: AtomicBool::new(false),
            switched: ArcSwap::from_pointee(None),
            session_review: Mutex::default(),
        }
    }
}

impl MemoryReviewerStatus {
    /// The block a reader reports: the published block, or its unavailable projection once a `ready` block has outlived [`SAMPLE_STALE_AFTER`], carrying the worker's latest activation state and the session review's counts either way. An activation older than [`SAMPLE_STALE_AFTER`] reports `stale`: the worker stopped evaluating the gate, so nothing vouches for `open`.
    pub fn reported(&self) -> MemoryReviewerHealthBlock {
        let now = Instant::now();
        let published = self.snapshot.load();
        let mut block = if published.block.memory_reviewer_state == MemoryReviewerState::Ready
            && now >= published.stale_at
        {
            MemoryReviewerHealthBlock::unavailable(published.block.sampled_at_ms)
        } else {
            published.block.clone()
        };
        block.activation_state = ActivationStateText(self.activation_state_at(now));
        block.session_review = *self.session_review();
        block
    }

    /// The session review's counts, for its pass to add to and for [`Self::reported`] to copy.
    pub(crate) fn session_review(&self) -> MutexGuard<'_, SessionReviewCounts> {
        (self.session_review.lock()).unwrap_or_else(PoisonError::into_inner)
    }

    /// The activation state [`Self::reported`] carries: `open` while a project under the review switch is under review, and the owner's record otherwise, with an expired evaluation reported as `stale`.
    pub fn activation_state(&self) -> ActivationState {
        self.activation_state_at(Instant::now())
    }

    fn activation_state_at(&self, now: Instant) -> ActivationState {
        if (**self.switched.load()).is_some_and(|stale_at| now < stale_at) {
            return ActivationState::Open;
        }
        self.recorded_state_at(now)
    }

    /// The state of the owner's activation record alone. The record admits the reviews it was written for, which are fact sets and the selections of a Memory Classifier slot; the review switch admits reviews of stored memories and nothing else.
    pub fn recorded_state(&self) -> ActivationState {
        self.recorded_state_at(Instant::now())
    }

    fn recorded_state_at(&self, now: Instant) -> ActivationState {
        match &**self.activation.load() {
            None => ActivationState::Closed("unknown"),
            Some(evaluation) if now >= evaluation.stale_at => ActivationState::Closed("stale"),
            Some(evaluation) => evaluation.state,
        }
    }

    /// Records whether the worker's pass found a project under the review switch to review.
    pub fn set_switched_review(&self, under_review: bool) {
        self.switched.store(Arc::new(
            under_review.then(|| Instant::now() + SAMPLE_STALE_AFTER),
        ));
    }

    pub fn set_activation(&self, state: ActivationState) {
        if state == ActivationState::Open {
            self.recorded_usage_excluded.store(true, Ordering::Release);
        }
        self.activation.store(Arc::new(Some(GateEvaluation {
            state,
            reason: None,
            stale_at: Instant::now() + SAMPLE_STALE_AFTER,
        })));
    }

    /// Whether direct reviews were excluded at any point during this daemon's usage counts.
    pub(crate) fn recorded_reviews_excluded_from_usage(&self) -> bool {
        self.recorded_usage_excluded.load(Ordering::Acquire)
    }

    /// Records a closed gate with its reason and returns whether the reason differs from the one recorded before, so a caller can report each distinct reason once rather than on every pass.
    pub fn set_closed(&self, state: ActivationState, reason: String) -> bool {
        let changed = self.closed_reason().as_deref() != Some(reason.as_str());
        self.activation.store(Arc::new(Some(GateEvaluation {
            state,
            reason: Some(reason),
            stale_at: Instant::now() + SAMPLE_STALE_AFTER,
        })));
        changed
    }

    /// The closed reason recorded with the latest gate evaluation; `None` before the first evaluation, while the gate is open, or when its closure carries no reason.
    pub fn closed_reason(&self) -> Option<String> {
        (**self.activation.load())
            .as_ref()
            .and_then(|evaluation| evaluation.reason.clone())
    }

    fn last_sampled_at_ms(&self) -> Option<i64> {
        self.snapshot.load().block.sampled_at_ms
    }

    fn publish(&self, block: MemoryReviewerHealthBlock, sampled: Instant) {
        self.snapshot.store(Arc::new(Published {
            block,
            stale_at: sampled + SAMPLE_STALE_AFTER,
        }));
    }

    /// Moves the current block's and the activation's stale deadlines to now.
    #[cfg(any(test, feature = "test-support"))]
    pub fn expire_for_test(&self) {
        self.snapshot.rcu(|current| Published {
            block: current.block.clone(),
            stale_at: Instant::now(),
        });
        self.activation.rcu(|current| {
            (**current).as_ref().map(|evaluation| GateEvaluation {
                state: evaluation.state,
                reason: evaluation.reason.clone(),
                stale_at: Instant::now(),
            })
        });
    }
}

/// What one pass did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    pub block: MemoryReviewerHealthBlock,
    /// Whether cleanup retired or reclaimed anything, so the next pass follows without the idle interval. The rows that the outbox's prune deletes do not count.
    pub advanced: bool,
    /// Whether every step that the pass answers for succeeded; one that failed publishes `unavailable` and the next pass follows at the retry interval. A failed deletion of old texts, a failed prune of the capture queue and a failed truncation of the Memory Store's log are lines of the log alone and leave this true.
    pub healthy: bool,
    /// What this pass's harness-capture expiry sweep did; zero when the sweep did not run or did not finish.
    pub harness_expiry: kernel::CaptureExpiry,
}

/// Releases every live review hold of this Memory Store incarnation whose result no completed receipt selects and no in-progress receipt can still select. A hold survives the transfer envelope on its own deadline, so a receipt the sweep closed, a losing generation, or a settlement that failed to release would otherwise keep evidence held until the review expiry; the queue deadline the row keeps already makes such a result unreadable, and this pass ends its retention. A hold of another store incarnation is left alone: a Kernel restored beside a replaced store has no receipt for any of them, and that absence is not orphaning. `cancelled` is read before every Kernel release; `None` means it fired, and the releases already made keep their effects. Otherwise returns the number released.
pub fn reconcile_review_holds(
    store: &MemoryStore,
    kernel: &kernel::KernelStore,
    now_ms: i64,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<usize>, String> {
    let incarnation = store
        .memory_reviewer_store_incarnation()
        .map_err(|error| error.to_string())?;
    // The Kernel admits at most this many active holds host-wide, so one listing covers every live review hold.
    let holds: Vec<_> = kernel
        .list_active_review_holds(now_ms, kernel::MAX_ACTIVE_MEMORY_REVIEWER_HOLDS_PER_HOST)
        .map_err(|error| error.to_string())?
        .into_iter()
        .filter(|hold| hold.binding.memstore_incarnation == incarnation)
        .collect();
    if holds.is_empty() {
        return Ok(Some(0));
    }
    // Both Memory Store sets are read once, ahead of any Kernel release, so filtering the holds performs no store probes; the selected set is asked for the listed holds' candidates only, so its size is bounded by the hold cap, not by the receipt ledger. The pending key carries no project: a receipt row names the Memory Store project, not the Kernel project digest of the root it ran under, so a same-identity receipt in another project keeps this project's hold until that receipt completes or the hold expires. Retention is the safe side; a release a live settlement still needs is the one this pass must never make.
    let pending: HashSet<(String, u64)> = store
        .in_progress_memory_reviewer_receipts()
        .map_err(|error| error.to_string())?
        .into_iter()
        .map(|(causal_identity, generation)| {
            (
                kernel::provisional_result_identity(&causal_identity, generation).candidate_id,
                generation,
            )
        })
        .collect();
    let selected: HashSet<(String, String, u64)> = store
        .selected_memory_reviewer_results(holds.iter().map(|hold| hold.binding.subject.as_str()))
        .map_err(|error| error.to_string())?
        .into_iter()
        .collect();
    let orphaned: Vec<_> = holds
        .into_iter()
        .filter(|hold| {
            let binding = &hold.binding;
            !pending.contains(&(binding.subject.clone(), binding.generation))
                && !selected.contains(&(
                    binding.project_digest.clone(),
                    binding.subject.clone(),
                    binding.generation,
                ))
        })
        .collect();
    let mut released = 0;
    for hold in orphaned {
        if cancelled() {
            return Ok(None);
        }
        match kernel.release_review_hold(&hold.hold_id, &hold.binding) {
            Ok(()) => released += 1,
            // Released or expired between the listing and this call: nothing left to end.
            Err(kernel::MemoryReviewerHoldError::Refused(
                kernel::MemoryReviewerHoldRefusal::Released
                | kernel::MemoryReviewerHoldRefusal::Expired,
            )) => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(Some(released))
}

/// Ends one page of the captured messages whose last citation ended ([`kernel::Envelope::captures_past_their_last_citation`]), [`CITATION_END_PAGE`] at most, and returns whether it made a commit. The commit lists the page anew under the writer, so that a message which a row came to cite, or a review to hold, since the read stays. Where either listing is empty, nothing is committed.
fn end_uncited_captures(
    kernel: &kernel::KernelStore,
    now_ms: i64,
) -> Result<bool, kernel::KernelError> {
    let page = |envelope: &kernel::Envelope<'_>| {
        envelope.captures_past_their_last_citation(now_ms, CITATION_END_PAGE)
    };
    let (tip, owed) =
        kernel.preview(Instant::now() + CITATION_READ_WAIT, |preview| page(preview))?;
    if owed.is_empty() {
        return Ok(false);
    }
    // The commit judges the page anew, so nothing rests on a receipt. The time beside the tip keeps an earlier one, whoever left it, from answering for this pass.
    let operation_key = format!("{CITATION_END}:{tip}@{now_ms}");
    let intent = kernel::CommitIntent {
        producer: source_capture::PRODUCER.to_owned(),
        request_digest: identity_digest(operation_key.as_bytes()),
        operation_key,
        actor: "daemon".to_owned(),
        cause: "last citation ended".to_owned(),
    };
    let mut none_left = false;
    let receipt = kernel.commit(intent, |envelope| {
        let owed = page(envelope)?;
        none_left = owed.is_empty();
        if none_left {
            return Err(kernel::KernelError::NotFound);
        }
        for id in &owed {
            envelope.retire_evidence(id)?;
        }
        Ok(String::new())
    });
    if none_left {
        return Ok(false);
    }
    Ok(!receipt?.replayed)
}

/// Returns whether capture expiry, the end of uncited captures, use-outcome expiry, staging maintenance, or an asked reclaim advanced, or `None` when `cancelled` fired before a step. The MemoryReviewer and harness capture sweeps and the end of uncited captures run first, so the artifact walk in staging maintenance sees the references they retired; the harness sweep's progress is stored in `harness_expiry` as soon as it returns. The use-outcome sweep runs after them. Last, behind the collection, the collector is asked again for what the commits of [`ENDED_BY`] left ([`kernel::KernelStore::reclaim_ended`]). That step reads `cancelled` ahead of each artifact.
fn kernel_slice(
    kernel: &kernel::KernelStore,
    now_ms: i64,
    cancelled: &dyn Fn() -> bool,
    harness_expiry: &std::cell::Cell<kernel::CaptureExpiry>,
) -> Result<Option<bool>, kernel::KernelError> {
    if cancelled() {
        return Ok(None);
    }
    let expiry = kernel.expire_local_file_captures(now_ms)?;
    let mut advanced = expiry.retired + expiry.retained > 0;
    if cancelled() {
        return Ok(None);
    }
    let harness = kernel.expire_harness_captures(now_ms)?;
    harness_expiry.set(harness);
    advanced |= harness.retired + harness.retained > 0;
    if cancelled() {
        return Ok(None);
    }
    // A failure here is the slice's answer behind the steps below, which need nothing of it.
    let ended = end_uncited_captures(kernel, now_ms);
    if cancelled() {
        return Ok(None);
    }
    // A cited use outcome is kept and counted again on every pass while its citation holds, so only retirements earn the next pass without the idle interval.
    advanced |= kernel.expire_use_outcomes(now_ms)?.retired > 0;
    let mut failed = 0;
    let maintain = || kernel.run_staging_maintenance(now_ms);
    let done = maintenance_slice(cancelled, &mut failed, maintain);
    // The Kernel holds its owed truncation behind a step that failed or a candidate that it counted as failed, and the
    // pass would else go on as if nothing were owed: once a pass the log says that the earlier text can still stand.
    if (done.is_err() || failed > 0) && kernel.owes_log_truncation() {
        reportln!(
            "daemon: the truncation of the Kernel store's log stays owed behind a maintenance step that failed (failed candidates: {failed})"
        );
    }
    let Some(maintained) = done? else {
        return Ok(None);
    };
    let (_, reclaimed) = kernel.reclaim_ended(&ENDED_BY, now_ms, cancelled)?;
    let ended = ended?;
    advanced |= ended || maintained || reclaimed > 0;
    Ok(Some(advanced))
}

/// Abandonment and artifact GC finish in one maintenance call; only the staging-run deleter is batched. A repeat call therefore costs a full artifact-object walk and buys nothing unless the deleter came up full, so that is the only result that earns one. The truncation of its log that the Kernel store owes is tried inside a call whose steps all answered and whose walk counted no failed candidate, and earns none: the next such call tries it again. `None` means `cancelled` fired before a call. `failed` takes the count of the walks' failed candidates over the calls.
fn maintenance_slice(
    cancelled: &dyn Fn() -> bool,
    failed: &mut usize,
    mut maintain: impl FnMut() -> Result<kernel::StagingMaintenanceResult, kernel::KernelError>,
) -> Result<Option<bool>, kernel::KernelError> {
    let mut advanced = false;
    for _ in 0..MAINTENANCE_PASSES_PER_SLICE {
        if cancelled() {
            return Ok(None);
        }
        let result = maintain()?;
        *failed += result.artifact_gc.failed_candidates;
        advanced |= result.abandoned_runs > 0
            || result.deleted_runs > 0
            || result.artifact_gc.reclaimed_objects > 0;
        if result.deleted_runs < kernel::STAGING_DELETE_BATCH_RUNS {
            break;
        }
    }
    Ok(Some(advanced))
}

/// One cleanup-and-sample pass: the Memory Store closes expired jobs and selections and retires the jobs and pages settled a retention window ago, some of the texts that an earlier release stored beside its summaries go, the capture queue is pruned where neither an enqueue nor a pass has done it within the hour, the words that a note's last write replaced go from their copies, the Memory Store's log is truncated where the mark of a cleared text stands, the Kernel runs one maintenance slice and prunes its outbox when it is ready, and the facts are sampled. `last_sampled_at_ms` is kept on the unavailable block when a step that the pass answers for fails ([`Pass::healthy`]). `cancelled` is read before every blocking step, but for the one page of the commit log that the asked reclaim reads; `None` means it fired, and the steps already taken keep their effects.
pub fn sweep_and_sample(
    store: &MemoryStore,
    kernel: Option<&kernel::KernelStore>,
    now_ms: i64,
    last_sampled_at_ms: Option<i64>,
    cancelled: &dyn Fn() -> bool,
) -> Option<Pass> {
    let harness_expiry = std::cell::Cell::new(kernel::CaptureExpiry::default());
    let unavailable = |advanced: bool| Pass {
        block: MemoryReviewerHealthBlock::unavailable(last_sampled_at_ms),
        advanced,
        healthy: false,
        harness_expiry: harness_expiry.get(),
    };
    if cancelled() {
        return None;
    }
    let (swept_jobs, swept_selections) = match store.expire_memory_reviewer_work(now_ms) {
        Ok((jobs, selections)) => (jobs as u64, selections as u64),
        Err(error) => {
            reportln!("daemon: memory_reviewer expiry sweep failed: {error}");
            if !cancelled() {
                truncate_cleared_captures(store, PASS_TRUNCATION_WAIT);
            }
            return Some(unavailable(false));
        }
    };
    let mut advanced = swept_jobs + swept_selections > 0;
    if cancelled() {
        return None;
    }
    // Jobs settled a retention window ago give their rows and their quota charge back, so review capacity follows the work of the last window. A sweep the store fails leaves those jobs for the next pass, and the Kernel's maintenance below still runs.
    let retirement = store.retire_settled_memory_reviewer_jobs(now_ms);
    match &retirement {
        Ok(retired) => advanced |= *retired > 0,
        Err(error) => reportln!("daemon: memory_reviewer retirement sweep failed: {error}"),
    }
    if cancelled() {
        return None;
    }
    // Nothing waits for them and nothing reads them, so a failure is a line of the log and no fault of the pass. The next one tries again.
    match store.delete_some_old_texts() {
        Ok(deleted) => advanced |= deleted > 0,
        Err(error) => {
            reportln!("daemon: old texts beside the summaries could not be deleted: {error}")
        }
    }
    if cancelled() {
        return None;
    }
    // Nobody waits for this one either. A sweep that fails inside its write keeps the hour's claim, so its next try is an hour later. One that could not begin its write has taken none, and the next pass tries again.
    match store.sweep_memory_captures(now_ms) {
        Ok(ended) => advanced |= ended > 0,
        Err(error) => reportln!("daemon: the capture queue could not be pruned: {error}"),
    }
    if cancelled() {
        return None;
    }
    // Nobody waits for this one either. One call takes them all, so what it took earns no early pass. The truncation behind it takes the words out of the log.
    if let Err(error) = store.drop_replaced_note_texts() {
        reportln!("daemon: the replaced words of the notes could not be taken out: {error}");
    }
    if cancelled() {
        return None;
    }
    truncate_cleared_captures(store, PASS_TRUNCATION_WAIT);
    if let Some(kernel) = kernel {
        if cancelled() {
            return None;
        }
        // A reconciliation failure is a failed step, but the Kernel's capture expiry, staging maintenance, and artifact reclamation below still run before the pass reports it.
        let reconciled = match reconcile_review_holds(store, kernel, now_ms, cancelled) {
            Ok(Some(released)) => {
                advanced |= released > 0;
                true
            }
            Ok(None) => return None,
            Err(error) => {
                reportln!("daemon: memory reviewer hold reconciliation failed: {error}");
                false
            }
        };
        match kernel_slice(kernel, now_ms, cancelled, &harness_expiry) {
            Ok(Some(slice_advanced)) => advanced |= slice_advanced,
            Ok(None) => return None,
            Err(error) => {
                reportln!("daemon: kernel staging maintenance failed: {error:?}");
                return Some(unavailable(advanced));
            }
        }
        if cancelled() {
            return None;
        }
        // Behind the reclamation of artifacts, so that a prune which fails, as on a full disk, does not keep space from being freed. One call deletes every row that all consumers have read, so what it deleted earns no early pass. With no consumer there is nothing to prune behind.
        match kernel.prune_outbox() {
            Ok(_) | Err(kernel::KernelError::NoRequiredConsumers) => {}
            Err(error) => {
                reportln!("daemon: the outbox could not be pruned: {error:?}");
                return Some(unavailable(advanced));
            }
        }
        if !reconciled {
            return Some(unavailable(advanced));
        }
    }
    if retirement.is_err() {
        return Some(unavailable(advanced));
    }
    if cancelled() {
        return None;
    }
    Some(match store.memory_reviewer_status_facts() {
        Ok(facts) => Pass {
            block: MemoryReviewerHealthBlock {
                memory_reviewer_state: MemoryReviewerState::Ready,
                activation_state: ActivationStateText(ActivationState::Closed("unknown")),
                sampled_at_ms: Some(now_ms),
                swept_jobs,
                swept_selections,
                facts: Some(facts),
                session_review: SessionReviewCounts::default(),
            },
            advanced,
            healthy: true,
            harness_expiry: harness_expiry.get(),
        },
        Err(error) => {
            reportln!("daemon: memory_reviewer facts sample failed: {error}");
            unavailable(advanced)
        }
    })
}

/// The daemon's contradiction-candidate sweep as one cleanup pass runs it: the counters, the daemon-level flag reader, and the watermark carried from pass to pass.
pub struct CandidateStep {
    pub counts: Arc<crate::contradiction_candidates::Candidates>,
    pub enabled: Arc<dyn Fn() -> bool + Send + Sync>,
    pub sweep: crate::contradiction_candidates::sweep::CandidateSweep,
}

/// [`sweep_and_sample`], then, when it was not cancelled, one candidate sweep under the flag `step.enabled` reads now. A panic inside the sweep is logged and keeps the pass; the watermark already stands past the page that panicked.
pub fn pass_then_sweep(
    store: &MemoryStore,
    kernel: Option<&kernel::KernelStore>,
    now_ms: i64,
    last_sampled_at_ms: Option<i64>,
    cancelled: &dyn Fn() -> bool,
    step: &mut CandidateStep,
) -> Option<Pass> {
    let pass = sweep_and_sample(store, kernel, now_ms, last_sampled_at_ms, cancelled)?;
    if !cancelled() {
        let enabled = (step.enabled)();
        let swept = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            step.sweep
                .run(store, kernel, enabled, &step.counts, now_ms, cancelled);
        }));
        if swept.is_err() {
            reportln!("daemon: contradiction candidate sweep panicked");
        }
    }
    Some(pass)
}

/// Blocking work runs off the runtime thread and is joined before the task ends, so shutdown observes physical completion. The blocking pass checks the token between steps, so the join waits for at most one in-flight step. Each pass runs through [`pass_then_sweep`]; the loop carries `step` from pass to pass, and a worker that fails restarts its watermark at the first row.
pub(crate) async fn run(
    status: Arc<MemoryReviewerStatus>,
    store: Arc<MemoryStore>,
    kernel: Arc<KernelOpenCoordinator>,
    capture: Arc<crate::source_capture::SourceCapture>,
    mut step: CandidateStep,
    erases: WaitingMessages,
    cancel: CancellationToken,
) {
    loop {
        let kernel_store = (kernel.state() == KernelState::Ready)
            .then(|| kernel.kernel_store().ok())
            .flatten();
        let started = Instant::now();
        let now_ms = crate::now_ms();
        let last_sampled_at_ms = status.last_sampled_at_ms();
        let store = Arc::clone(&store);
        let probe = cancel.clone();
        let erases = erases.clone();
        let mut carried = CandidateStep {
            counts: Arc::clone(&step.counts),
            enabled: Arc::clone(&step.enabled),
            sweep: std::mem::take(&mut step.sweep),
        };
        let mut worker = tokio::task::spawn_blocking(move || {
            // Ahead of the pass, which empties the log behind it.
            if let Some(kernel) = &kernel_store {
                let stopped = || probe.is_cancelled();
                let until = Instant::now() + CUTS_END_WITHIN;
                erases.pay_cuts(kernel, None, (until, &stopped));
            }
            let pass = pass_then_sweep(
                &store,
                kernel_store.as_deref(),
                now_ms,
                last_sampled_at_ms,
                &|| probe.is_cancelled(),
                &mut carried,
            );
            (pass, carried.sweep)
        });
        let pass = tokio::select! {
            _ = cancel.cancelled() => {
                // The pass finishes on its own thread before the task ends, so shutdown observes its physical completion.
                let _ = (&mut worker).await;
                return;
            }
            joined = &mut worker => match joined {
                Ok((Some(pass), sweep)) => {
                    step.sweep = sweep;
                    pass
                }
                Ok((None, _)) => return,
                Err(error) => {
                    reportln!(
                        "daemon: memory_reviewer sampler worker failed: {}",
                        crate::panic_words::how_it_ended(&error)
                    );
                    Pass {
                        block: MemoryReviewerHealthBlock::unavailable(last_sampled_at_ms),
                        advanced: false,
                        healthy: false,
                        harness_expiry: kernel::CaptureExpiry::default(),
                    }
                }
            },
        };
        capture.record_expiry(pass.harness_expiry);
        status.publish(pass.block, started);
        let interval = if pass.healthy && !pass.advanced {
            SAMPLE_INTERVAL
        } else {
            SAMPLE_RETRY_INTERVAL
        };
        tokio::select! {
            _ = cancel.cancelled() => return,
            _ = tokio::time::sleep(interval) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use memory_store::memory_reviewer_jobs::{
        CausalInputs, MEMORY_REVIEWER_QUEUE_LIFETIME_MS, MemoryReviewerJobOutcome,
        MemoryReviewerJobState, ProducerBinding, ReviewTarget,
    };

    use super::*;

    fn producer(index: u64) -> ProducerBinding {
        ProducerBinding {
            producer: "history_summarizer".to_string(),
            firing_id: format!("ses#{index}"),
            ordinal: index,
        }
    }

    fn inputs(index: u64) -> CausalInputs {
        CausalInputs {
            target: ReviewTarget::Memory {
                object_id: format!("memory-{index}"),
                source_revision: 1,
            },
            question_template: "extracted_facts".to_string(),
            signals: Vec::new(),
            required_evidence: Vec::new(),
            policy_versions: BTreeMap::new(),
        }
    }

    /// Stages one unsealed review input bound to `causal_identity` with the given queue deadline and returns its handle and binding.
    fn stage_review_input(
        kernel_store: &kernel::KernelStore,
        causal_identity: &str,
        recorded_at: i64,
        queue_deadline_at: i64,
    ) -> (kernel::ReviewStagedReference, kernel::ReviewBinding) {
        let binding = crate::memory_reviewer::handoff::review_binding(
            &"a".repeat(64),
            "memory",
            "ses",
            1,
            causal_identity,
        );
        let payload = kernel::ReviewPayload::Subject(kernel::ReviewSubject {
            facts: vec![kernel::ExtractedFact {
                text: "f".to_string(),
                spans: vec![kernel::SourceSpan {
                    alias: "s1".to_string(),
                    start: 0,
                    end: 1,
                }],
            }],
            origins: vec![kernel::SubjectOrigin {
                alias: "s1".to_string(),
                message_id: "m1".to_string(),
                ordinal: 1,
                block_ids: vec!["m1#0".to_string()],
                block_hashes: vec!["0".repeat(64)],
                ranges: vec![kernel::ByteRange { start: 0, end: 1 }],
            }],
        });
        let staged = kernel_store
            .stage_review_input(kernel::ReviewStagingSpec {
                extraction_run_id: "run-expired".to_string(),
                candidate_id: "subject-expired".to_string(),
                producer: "history_summarizer".to_string(),
                binding: binding.clone(),
                payload,
                recorded_at,
                queue_deadline_at,
                dependencies: None,
            })
            .unwrap();
        assert!(matches!(
            kernel_store.read_review_input(&staged, &binding, recorded_at),
            Err(kernel::ReviewReadError::Refused(
                kernel::ReviewReadRefusal::Unsealed
            ))
        ));
        (staged, binding)
    }

    /// Seeds one lapsed MemoryReviewer capture whose evidence a foreign observation cites, so the sweep can retire only its observation and must keep the evidence.
    fn seed_retained_capture(kernel_store: &kernel::KernelStore, lapses_at: i64) {
        use sha2::Digest as _;
        let intent = |key: &str| kernel::CommitIntent {
            producer: "lifecycle-test".to_string(),
            operation_key: key.to_string(),
            request_digest: format!("{:x}", sha2::Sha256::digest(key.as_bytes())),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        };
        kernel_store
            .commit(intent("domain"), |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "domain-object".to_string(),
                    name: "fixture".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "domain".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                Ok(String::new())
            })
            .unwrap();
        let payload = b"captured bytes";
        let digest = format!("{:x}", sha2::Sha256::digest(payload));
        let handle = kernel_store
            .ingest_artifact(kernel::ArtifactIngestRequest {
                intent: intent("capture"),
                payload: payload.to_vec(),
                evidence_id: "evidence-capture".to_string(),
                object_id: "evidence-object-capture".to_string(),
                object_kind: "evidence".to_string(),
                domain_id: "domain".to_string(),
                source_kind: kernel::LOCAL_FILE_SOURCE_KIND.to_string(),
                source_id: "notes.txt".to_string(),
                source_revision: 1,
                media_type: "text/plain".to_string(),
                retention_class: kernel::MEMORY_REVIEWER_CAPTURE_RETENTION_CLASS.to_string(),
                retain_until: Some(lapses_at),
                asserted_sensitivity: kernel::Sensitivity::Sensitive,
                provider_egress: kernel::ProviderEgress::LocalOnly,
                provenance: None,
            })
            .unwrap();
        kernel_store
            .commit(intent("observations"), |envelope| {
                envelope.record_local_file_capture(&kernel::LocalFileCaptureRequest {
                    project_digest: &"0a".repeat(32),
                    relative_path: "notes.txt",
                    captured_at: lapses_at - 1,
                    domain_id: "domain",
                    scope_id: None,
                    evidence_id: &handle.evidence_id,
                    artifact_digest: &digest,
                    byte_length: payload.len() as u64,
                })?;
                envelope.insert_observation(kernel::ObservationSpec {
                    observation_id: "foreign".to_string(),
                    object_id: "foreign-object".to_string(),
                    domain_id: "domain".to_string(),
                    proposition_id: None,
                    scope_id: None,
                    anchor_id: None,
                    evidence_id: Some(handle.evidence_id.clone()),
                    observation_kind: "note".to_string(),
                    payload: kernel::ObservationPayload {
                        summary: "independent support".to_string(),
                        classification: "note".to_string(),
                        detail: None,
                    },
                    observed_at: lapses_at - 1,
                    dependencies: Vec::new(),
                    source_kind: "test".to_string(),
                    source_id: "foreign".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Sensitive,
                })?;
                Ok(String::new())
            })
            .unwrap();
    }

    /// Retiring a retained capture's observation is cleanup work: the pass that did it follows without the idle interval, so a backlog of cited captures drains page after page; the pass after it, with nothing left, idles.
    #[test]
    fn retiring_a_retained_capture_counts_as_advancing() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let t0 = crate::now_ms();
        // A minute of slack past the wall clock: the Kernel judges the deadline against its own clock at the write, and opening two stores on a loaded runner has taken longer than a second.
        seed_retained_capture(&kernel_store, t0 + 60_000);
        let sweep_at = t0 + 61_000;
        let pass = sweep_and_sample(&store, Some(&kernel_store), sweep_at, None, &|| false)
            .expect("not cancelled");
        assert!(pass.healthy);
        assert!(
            kernel_store
                .local_file_capture("evidence-capture")
                .unwrap()
                .is_none(),
            "the capture's own observation was retired"
        );
        assert!(
            pass.advanced,
            "retiring a retained capture's observation is progress"
        );
        let again = sweep_and_sample(&store, Some(&kernel_store), sweep_at + 1, None, &|| false)
            .expect("not cancelled");
        assert!(!again.advanced, "nothing was left to retire");
    }

    /// The maintenance slice runs the harness-capture sweep: an expired `harness_capture` row is retired by one pass, and the capture report's expiry progress counts it.
    #[test]
    fn the_maintenance_slice_expires_harness_captures_and_reports_progress() {
        use sha2::Digest as _;
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let intent = |key: &str| kernel::CommitIntent {
            producer: "lifecycle-test".to_string(),
            operation_key: key.to_string(),
            request_digest: format!("{:x}", sha2::Sha256::digest(key.as_bytes())),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        };
        kernel_store
            .commit(intent("domain"), |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: "domain".to_string(),
                    object_id: "domain-object".to_string(),
                    name: "fixture".to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: "domain".to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                Ok(String::new())
            })
            .unwrap();
        kernel_store
            .ingest_exact_artifact(kernel::ArtifactIngestRequest {
                intent: intent("capture"),
                payload: b"captured message".to_vec(),
                evidence_id: "harness".to_string(),
                object_id: "harness-object".to_string(),
                object_kind: "evidence".to_string(),
                domain_id: "domain".to_string(),
                source_kind: "messages".to_string(),
                source_id: "message".to_string(),
                source_revision: 1,
                media_type: "text/plain".to_string(),
                retention_class: kernel::HARNESS_CAPTURE_RETENTION_CLASS.to_string(),
                retain_until: Some(5_000),
                asserted_sensitivity: kernel::Sensitivity::Sensitive,
                provider_egress: kernel::ProviderEgress::LocalOnly,
                provenance: None,
            })
            .unwrap();
        let early = sweep_and_sample(&store, Some(&kernel_store), 4_999, None, &|| false)
            .expect("not cancelled");
        assert!(!early.advanced, "not yet due");
        assert_eq!(early.harness_expiry, kernel::CaptureExpiry::default());
        let pass = sweep_and_sample(&store, Some(&kernel_store), 5_000, None, &|| false)
            .expect("not cancelled");
        assert!(pass.healthy && pass.advanced);
        assert_eq!(
            pass.harness_expiry,
            kernel::CaptureExpiry {
                retired: 1,
                retained: 0
            }
        );
        // The capture supervisor the loop records into reports the pass's progress.
        let capture = crate::source_capture::SourceCapture::default();
        capture.record_expiry(early.harness_expiry);
        capture.record_expiry(pass.harness_expiry);
        let report = capture.report(false, 0);
        assert_eq!(
            (&report["expiry_retired"], &report["expiry_retained"]),
            (&serde_json::json!(1), &serde_json::json!(0))
        );
        let (_, states) = kernel_store
            .object_states(&["harness-object".to_string()])
            .unwrap();
        assert!(
            states[0]
                .as_ref()
                .is_some_and(|state| state.object.invalidated_commit_seq.is_some()),
            "the expired evidence is retired"
        );
    }

    fn seed_expired_use_outcome(kernel_store: &kernel::KernelStore) {
        let intent = |key: &str| kernel::CommitIntent {
            producer: "lifecycle-test".to_string(),
            operation_key: key.to_string(),
            request_digest: "d".repeat(64),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        };
        let served_at = kernel_store
            .commit(intent("tick"), |_| Ok(String::new()))
            .unwrap()
            .commit_seq;
        kernel_store
            .commit(intent("serve"), |envelope| {
                envelope.insert_use_outcome(kernel::UseOutcomeSpec {
                    project_digest: "a".repeat(64),
                    harness: "opencode".to_string(),
                    session_id: "session".to_string(),
                    served_set_digest: kernel::served_set_digest([]),
                    composition_revision: 1,
                    served_commit_seq: served_at,
                    session_role: kernel::SessionRole::Primary,
                    recorded_at: 0,
                    decision_object_ids: Vec::new(),
                })
            })
            .unwrap();
    }

    fn use_outcome_retired(kernel_store: &kernel::KernelStore) -> bool {
        kernel_store
            .served_set(&"a".repeat(64), "opencode", "session")
            .unwrap()
            .unwrap()[0]
            .serve
            .invalidated_commit_seq
            .is_some()
    }

    /// The maintenance slice runs the use-outcome sweep whenever it is handed a Ready Kernel, with no activation record in place: an expired serving record is retired by one pass that counts as advancing, and the pass after it idles.
    #[test]
    fn the_maintenance_slice_expires_use_outcomes_with_the_activation_gate_closed() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        seed_expired_use_outcome(&kernel_store);
        let sweep_at = kernel::USE_OUTCOME_RETENTION_MS + 1;
        let pass = sweep_and_sample(&store, Some(&kernel_store), sweep_at, None, &|| false)
            .expect("not cancelled");
        assert!(pass.healthy);
        assert_eq!(
            pass.block.activation_state,
            ActivationStateText(ActivationState::Closed("unknown"))
        );
        assert!(
            pass.advanced,
            "retiring an expired serving record is progress"
        );
        assert!(use_outcome_retired(&kernel_store));
        let again = sweep_and_sample(&store, Some(&kernel_store), sweep_at + 1, None, &|| false)
            .expect("not cancelled");
        assert!(!again.advanced, "nothing was left to retire");
    }

    /// A cited expired record is kept and counted on every pass while its citation holds, so it is not progress: a pass that only keeps it idles.
    #[test]
    fn a_cited_use_outcome_kept_by_the_sweep_is_not_progress() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        seed_expired_use_outcome(&kernel_store);
        let use_outcome_id = kernel_store
            .served_set(&"a".repeat(64), "opencode", "session")
            .unwrap()
            .unwrap()[0]
            .serve
            .use_outcome_id
            .clone();
        kernel_store
            .commit(
                kernel::CommitIntent {
                    producer: "lifecycle-test".to_string(),
                    operation_key: "subject".to_string(),
                    request_digest: "d".repeat(64),
                    actor: "test".to_string(),
                    cause: "proof".to_string(),
                },
                |envelope| {
                    envelope.insert_domain(kernel::DomainSpec {
                        domain_id: "subject-domain".to_string(),
                        object_id: "subject".to_string(),
                        name: "subject".to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: "subject".to_string(),
                        source_revision: 1,
                        sensitivity: kernel::Sensitivity::Normal,
                    })?;
                    Ok(String::new())
                },
            )
            .unwrap();
        let connection =
            rusqlite::Connection::open(kernel_dir.path().join("kernel.sqlite")).unwrap();
        connection
            .execute_batch(&format!(
                "INSERT INTO admission_decisions(
                     admission_decision_id,subject_object_id,source_kind,source_id,
                     source_revision,source_class,taint_class,event_kind,maturity,
                     effective_maturity,disposition,visibility,outcome,sensitivity_class,
                     policy_revision,reason,commit_seq,decided_at,use_outcome_id
                 ) VALUES ('report','subject','fixture','subject',1,'explicit_user',
                           'user_explicit','contradict','candidate','candidate','contradicted',
                           'automatic','admit','normal',1,'fixture',1,1,'{use_outcome_id}');"
            ))
            .unwrap();
        let sweep_at = kernel::USE_OUTCOME_RETENTION_MS + 1;
        assert_eq!(
            kernel_store.expire_use_outcomes(sweep_at).unwrap().cited,
            1,
            "the sweep keeps and counts the cited record"
        );
        let pass = sweep_and_sample(&store, Some(&kernel_store), sweep_at + 1, None, &|| false)
            .expect("not cancelled");
        assert!(pass.healthy);
        assert!(!pass.advanced, "keeping a cited record is not progress");
        assert!(!use_outcome_retired(&kernel_store));
    }

    /// A cancellation observed after the capture sweeps stops the slice before the use-outcome sweep starts.
    #[test]
    fn a_cancelled_slice_stops_before_the_use_outcome_sweep() {
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        seed_expired_use_outcome(&kernel_store);
        let checks = std::cell::Cell::new(0);
        let after_the_capture_sweeps = || {
            checks.set(checks.get() + 1);
            checks.get() > 3
        };
        let harness = std::cell::Cell::new(kernel::CaptureExpiry::default());
        assert_eq!(
            kernel_slice(
                &kernel_store,
                kernel::USE_OUTCOME_RETENTION_MS + 1,
                &after_the_capture_sweeps,
                &harness,
            ),
            Ok(None)
        );
        assert_eq!(checks.get(), 4, "the capture sweeps ran");
        assert!(!use_outcome_retired(&kernel_store));
    }

    fn maintenance(
        deleted_runs: usize,
        reclaimed_objects: usize,
    ) -> kernel::StagingMaintenanceResult {
        kernel::StagingMaintenanceResult {
            abandoned_runs: 0,
            deleted_runs,
            artifact_gc: kernel::ArtifactGcResult {
                reclaimed_objects,
                ..kernel::ArtifactGcResult::default()
            },
        }
    }

    /// Only the staging-run deleter is batched; artifact GC and abandonment finish in one call. So a second maintenance call is worth its full object walk only when the deleter filled its batch, and any other progress still counts as advancement without repeating the call.
    #[test]
    fn the_maintenance_slice_repeats_only_while_the_deleter_batch_is_full() {
        let full = kernel::STAGING_DELETE_BATCH_RUNS;
        let scripted = |results: Vec<kernel::StagingMaintenanceResult>| {
            let mut results = results.into_iter();
            let mut calls = 0;
            let advanced = maintenance_slice(&|| false, &mut 0, || {
                calls += 1;
                Ok(results.next().expect("more calls than scripted results"))
            })
            .unwrap()
            .expect("not cancelled");
            (calls, advanced)
        };
        assert_eq!(
            scripted(vec![maintenance(0, 5)]),
            (1, true),
            "reclaimed artifacts advance but do not earn a second object walk"
        );
        assert_eq!(
            scripted(vec![maintenance(3, 0)]),
            (1, true),
            "a partial deleter batch drained everything eligible"
        );
        assert_eq!(scripted(vec![maintenance(0, 0)]), (1, false));
        assert_eq!(
            scripted(vec![
                maintenance(full, 0),
                maintenance(full, 0),
                maintenance(10, 0)
            ]),
            (3, true),
            "a full batch earns another call until the deleter comes up short"
        );
        assert_eq!(
            scripted(vec![maintenance(full, 0); MAINTENANCE_PASSES_PER_SLICE + 1]),
            (MAINTENANCE_PASSES_PER_SLICE, true),
            "the pass cap bounds a deep backlog"
        );
    }

    /// A lifecycle pass retires a job settled a retention window ago: the job's row leaves the store, its receipt charge returns to the quota the sample reports, and the pass counts as progress. A pass inside the window leaves the job.
    #[test]
    fn a_pass_retires_a_job_settled_a_retention_window_ago() {
        use memory_store::memory_reviewer_jobs::{
            MEMORY_REVIEWER_RECEIPT_CHARGE_BYTES, MEMORY_REVIEWER_SETTLED_RETENTION_MS,
        };
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let t0 = crate::now_ms();
        let memory_store::memory_reviewer_jobs::ReserveOutcome::Reserved(job) = store
            .reserve_memory_reviewer_job("git:p", &producer(1), &inputs(1), t0)
            .unwrap()
        else {
            panic!("fresh inputs reserve a job")
        };
        let expired_at = t0 + MEMORY_REVIEWER_QUEUE_LIFETIME_MS;
        let charged = |pass: &Pass| {
            pass.block
                .facts
                .as_ref()
                .expect("facts sampled")
                .receipt_charge_bytes
        };
        let settled =
            sweep_and_sample(&store, None, expired_at, None, &|| false).expect("not cancelled");
        assert_eq!(
            settled.block.swept_jobs, 1,
            "the queue deadline closed the job"
        );
        assert_eq!(charged(&settled), MEMORY_REVIEWER_RECEIPT_CHARGE_BYTES);
        let retire_at = expired_at + MEMORY_REVIEWER_SETTLED_RETENTION_MS;
        let early =
            sweep_and_sample(&store, None, retire_at - 1, None, &|| false).expect("not cancelled");
        assert!(!early.advanced);
        assert!(
            store
                .lookup_memory_reviewer_job("git:p", &job.causal_identity)
                .unwrap()
                .is_some()
        );
        // A pass cancelled after its expiry step returns before the retirement and leaves the job.
        let checks = std::cell::Cell::new(0);
        let cancelled_after_expiry = || {
            checks.set(checks.get() + 1);
            checks.get() > 1
        };
        assert!(sweep_and_sample(&store, None, retire_at, None, &cancelled_after_expiry).is_none());
        assert!(
            store
                .lookup_memory_reviewer_job("git:p", &job.causal_identity)
                .unwrap()
                .is_some()
        );
        let pass =
            sweep_and_sample(&store, None, retire_at, None, &|| false).expect("not cancelled");
        assert!(pass.healthy);
        assert!(pass.advanced, "retiring a settled job is progress");
        assert_eq!(charged(&pass), 0, "the retired job returned its charge");
        assert!(
            store
                .lookup_memory_reviewer_job("git:p", &job.causal_identity)
                .unwrap()
                .is_none()
        );
    }

    /// The texts that an earlier release stored beside its summaries go eight at a pass and without a new summary. A store that refuses one keeps them all for the next pass, and the rest of the pass goes on. A shutdown comes ahead of them.
    #[test]
    fn a_pass_deletes_some_of_the_texts_that_an_earlier_release_stored() {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let sql = |statement: &str| store.execute_tag_sql_for_test(statement).unwrap();
        let left = || -> i64 {
            store
                .with_fenced_conn_for_test(|tx| {
                    tx.query_row("SELECT COUNT(*) FROM chunk_transcripts", [], |row| {
                        row.get(0)
                    })
                })
                .unwrap()
        };
        sql(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 19)
             INSERT INTO chunk_transcripts(
                 session_id, history_segment_seq, start_ordinal, end_ordinal,
                 transcript_deflate, created_at_ms
             )
             SELECT CASE i % 2 WHEN 0 THEN 'a' ELSE 'b' END, i, i, i, x'0102', 1 FROM n",
        );
        let now_ms = crate::now_ms();
        let checks = std::cell::Cell::new(0);
        let shutdown = || {
            checks.set(checks.get() + 1);
            checks.get() > 2
        };
        assert!(sweep_and_sample(&store, None, now_ms, None, &shutdown).is_none());
        assert_eq!(left(), 19);

        let pass = || {
            let pass = sweep_and_sample(&store, None, now_ms, None, &|| false).unwrap();
            (pass.healthy, pass.advanced, left())
        };
        sql("CREATE TRIGGER kept BEFORE DELETE ON chunk_transcripts
             BEGIN SELECT RAISE(ABORT, 'kept'); END");
        assert_eq!(pass(), (true, false, 19));
        sql("DROP TRIGGER kept");
        assert_eq!(pass(), (true, true, 11));
        assert_eq!(pass(), (true, true, 3));
        assert_eq!(pass(), (true, true, 0));
        assert_eq!(pass(), (true, false, 0));
    }

    const HOUR_MS: i64 = 60 * 60 * 1000;
    const DAY_MS: i64 = 24 * HOUR_MS;

    fn open_store(dir: &std::path::Path) -> MemoryStore {
        MemoryStore::open_for_test(dir, "eidnara-memory_reviewer-lifecycle-test")
    }

    /// Queues one message of made-up words in the queue of `project` and `harness`, as an enqueue at `at_ms` does.
    fn queue_message(
        store: &MemoryStore,
        (project, harness): (&str, &str),
        message_id: &str,
        at_ms: i64,
    ) {
        let source = memory_store::memory_capture::CaptureSource {
            project,
            harness,
            session_id: message_id,
            message_id,
            role: "user",
            text: "made up words of a planted message",
        };
        store.enqueue_memory_capture(source, at_ms).unwrap();
    }

    /// The messages of the capture queue that hold their text, or with `expired` those that a prune gave up.
    fn captured_messages(store: &MemoryStore, expired: bool) -> Vec<String> {
        let held = match expired {
            true => "last_error='source_expired' AND text=''",
            false => "text<>''",
        };
        store
            .with_fenced_conn_for_test(|tx| {
                tx.prepare(&format!(
                    "SELECT message_id FROM memory_capture_jobs WHERE {held} ORDER BY message_id"
                ))?
                .query_map([], |row| row.get(0))?
                .collect()
            })
            .unwrap()
    }

    fn messages_with_text(store: &MemoryStore) -> Vec<String> {
        captured_messages(store, false)
    }

    #[test]
    fn a_pass_expires_a_capture_that_waited_with_no_later_message() {
        let dir = tempfile::tempdir().unwrap();
        let now_ms = crate::now_ms();
        queue_message(
            &open_store(dir.path()),
            ("/project", "pi"),
            "waits",
            now_ms - 400 * DAY_MS,
        );
        // The daemon starts over a store that holds the message.
        let store = open_store(dir.path());
        let pass = |at_ms| {
            let pass = sweep_and_sample(&store, None, at_ms, None, &|| false).unwrap();
            assert!(pass.healthy);
            (pass.advanced, messages_with_text(&store).len())
        };
        assert_eq!(pass(now_ms), (false, 1));
        assert_eq!(pass(now_ms + 30_000), (false, 1));
        // A shutdown that begins behind three steps.
        let checks = std::cell::Cell::new(0);
        let shutdown = || {
            checks.set(checks.get() + 1);
            checks.get() > 3
        };
        assert!(sweep_and_sample(&store, None, now_ms + HOUR_MS, None, &shutdown).is_none());
        assert_eq!(messages_with_text(&store).len(), 1);
        assert_eq!(pass(now_ms + HOUR_MS), (true, 0));
        assert_eq!(captured_messages(&store, true), ["waits"]);
        assert_eq!(pass(now_ms + HOUR_MS + 5_000), (false, 0));
    }

    /// A queue is a project, a principal of it or none, and a harness. Those that a harness has asked for an hour expire at
    /// seven days, and the others at 30. A queue that is asked for less than an hour is at work all the same, so its loss is
    /// none of elsewhere. The pass that expires a text truncates the store's log
    /// behind it, and one that expires none leaves the log as it is.
    #[test]
    fn a_pass_keeps_each_queue_to_its_own_age() {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path());
        let queued_ms = crate::now_ms();
        queue_message(&store, ("/asked:alice", "pi"), "asked", queued_ms);
        queue_message(&store, ("/asked:bob", "pi"), "bob", queued_ms);
        queue_message(&store, ("/asked", "pi"), "nobody", queued_ms);
        queue_message(&store, ("/asked:alice", "opencode"), "harness", queued_ms);
        queue_message(&store, ("/other", "pi"), "project", queued_ms);
        queue_message(&store, ("/other", "opencode"), "asked too", queued_ms);
        let log_bytes = std::cell::Cell::new(0);
        let pass = |at_ms| {
            let pass = sweep_and_sample(&store, None, at_ms, None, &|| false).unwrap();
            let log = std::fs::metadata(dir.path().join("memory.sqlite-wal"));
            log_bytes.set(log.unwrap().len());
            (pass.advanced, messages_with_text(&store))
        };
        let eight_days = queued_ms + 8 * DAY_MS;
        let ask = |(project, harness), at_ms| {
            store
                .pending_memory_captures(project, harness, at_ms)
                .unwrap();
        };
        ask(("/asked:alice", "pi"), eight_days - HOUR_MS);
        ask(("/other", "opencode"), eight_days - HOUR_MS);
        assert_eq!(pass(eight_days - HOUR_MS).1.len(), 6);
        assert!(log_bytes.get() > 0);
        ask(("/asked:alice", "opencode"), eight_days - HOUR_MS + 1);
        let unasked = ["bob", "harness", "nobody", "project"]
            .map(str::to_owned)
            .to_vec();
        assert_eq!(pass(eight_days), (true, unasked.clone()));
        assert_eq!(log_bytes.get(), 0);
        let told = store.take_given_up_captures(eight_days, false).unwrap();
        assert_eq!((told.sources, told.elsewhere), (2, 0));

        let thirty_days = queued_ms + 30 * DAY_MS;
        assert_eq!(pass(thirty_days - HOUR_MS), (false, unasked.clone()));
        assert_eq!(pass(thirty_days), (false, unasked));
        ask(("/asked:alice", "opencode"), thirty_days + HOUR_MS / 2);
        assert_eq!(pass(thirty_days + HOUR_MS), (true, Vec::new()));
        let told = store
            .take_given_up_captures(thirty_days + HOUR_MS, false)
            .unwrap();
        assert_eq!((told.sources, told.elsewhere), (4, 3));
        assert_eq!(captured_messages(&store, true).len(), 6);
    }

    /// A store that refuses the deletion of finished rows keeps the texts that the same prune expired, and counts none as
    /// given up. The next prune is an hour later, and the rest of the pass goes on.
    #[test]
    fn a_pass_stays_healthy_where_the_capture_queue_cannot_be_pruned() {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path());
        let now_ms = crate::now_ms();
        let queued_ms = now_ms - 400 * DAY_MS;
        queue_message(&store, ("/project", "pi"), "dropped", queued_ms);
        let dropped = store.drop_unprepared_captures("/project", "pi", false, None, queued_ms + 1);
        assert_eq!(dropped.unwrap().count, 1);
        queue_message(&store, ("/project", "pi"), "waits", queued_ms + 1);
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let kernel_db =
            rusqlite::Connection::open(kernel_dir.path().join("kernel.sqlite")).unwrap();
        let sql = |statement: &str| store.execute_tag_sql_for_test(statement).unwrap();
        let pass = |at_ms| {
            let pass = sweep_and_sample(&store, Some(&kernel_store), at_ms, None, &|| false);
            let pass = pass.unwrap();
            (
                pass.healthy,
                pass.advanced,
                messages_with_text(&store).len(),
            )
        };
        assert_eq!(pass(now_ms), (true, false, 1));
        let read = commit_domain(&kernel_store, "read", Some("search"));
        kernel_store
            .acknowledge_outbox("search", read, now_ms)
            .unwrap();
        sql("CREATE TRIGGER kept BEFORE DELETE ON memory_capture_jobs
             BEGIN SELECT RAISE(ABORT, 'kept'); END");
        assert_eq!(outbox_commits(&kernel_db), [read]);
        assert_eq!(pass(now_ms + HOUR_MS), (true, false, 1));
        assert!(outbox_commits(&kernel_db).is_empty());
        assert_eq!(store.take_given_up_captures(now_ms + HOUR_MS, false), None);
        sql("DROP TRIGGER kept");
        assert_eq!(pass(now_ms + HOUR_MS + 30_000), (true, false, 1));
        assert_eq!(pass(now_ms + 2 * HOUR_MS), (true, true, 0));
    }

    /// A pass whose truncation a reader holds off stays healthy and writes one line of the log, which names the error and no
    /// message. A child of the test binary runs it, since a line goes to the standard error of the process. A report of the
    /// child's own behind the pass ends what the parent reads, and a minute ends a child that never gets there.
    #[test]
    fn a_held_off_truncation_is_one_line_of_the_log() {
        const CHILD: &str = "EIDNARA_TEST_HELD_OFF_TRUNCATION_CHILD";
        const END: &str = "end of the child's reports";
        if std::env::var_os(CHILD).is_some() {
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(60));
                std::process::exit(1);
            });
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path());
            queue_message(&store, ("/project", "pi"), "dropped", 1);
            let reader = rusqlite::Connection::open(dir.path().join("memory.sqlite")).unwrap();
            reader.execute_batch("BEGIN").unwrap();
            let count = "SELECT COUNT(*) FROM memory_capture_jobs";
            let held: i64 = reader.query_row(count, [], |row| row.get(0)).unwrap();
            assert_eq!(held, 1);
            let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
            assert_eq!(dropped.unwrap().count, 1);
            let pass = sweep_and_sample(&store, None, 2, None, &|| false).unwrap();
            assert!(pass.healthy);
            reportln!("{END}");
            std::io::stdin().read_line(&mut String::new()).unwrap();
            return;
        }
        let (_, module) = module_path!().split_once("::").unwrap();
        let name = stringify!(a_held_off_truncation_is_one_line_of_the_log);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
            .env(CHILD, "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let log = std::io::BufReader::new(child.stderr.take().unwrap());
        let logged: Vec<String> = std::io::BufRead::lines(log)
            .map(Result::unwrap)
            .take_while(|line| !line.ends_with(END))
            .collect();
        assert!(
            child.wait_with_output().unwrap().status.success(),
            "{logged:?}"
        );
        assert!(!logged.iter().any(|line| line.contains("planted message")));
        let line = "daemon: the store's log could not be written back: store: storage backend: another connection held off the write-ahead log's truncation; the next pass tries again";
        let of_the_daemon: Vec<_> = (logged.iter())
            .filter(|line| line.contains(" daemon: "))
            .collect();
        assert!(
            matches!(&of_the_daemon[..], [one] if one.split_once(' ').unwrap().1 == line),
            "{logged:?}"
        );
    }

    /// A pass whose Kernel walk counted a candidate that failed, while the Kernel store owes a truncation of its log,
    /// says so in one line of the log with the count, once a pass; with nothing owed it writes no line. The candidate is
    /// a reclaim row whose digest is no artifact digest, which fails at every pass, and the store owes from its open on
    /// until the test's own checkpoint pays. A child of the test binary runs the passes, as for the line above. Rejects
    /// a pass that is silent about the held truncation and one that writes the line where nothing is owed.
    #[test]
    fn a_failed_candidate_under_an_owed_truncation_is_one_line_of_the_log_a_pass() {
        const CHILD: &str = "EIDNARA_TEST_OWED_TRUNCATION_CHILD";
        const END: &str = "end of the child's reports";
        if std::env::var_os(CHILD).is_some() {
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(60));
                std::process::exit(1);
            });
            let dir = tempfile::tempdir().unwrap();
            let store = open_store(dir.path());
            let kernel_dir = tempfile::tempdir().unwrap();
            let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
            let rows = "PRAGMA foreign_keys=OFF;
                INSERT INTO artifact_purge_tombstones
                  (artifact_digest,artifact_reference,operator_id,reason,purged_at,commit_seq)
                  VALUES ('ZZ','objects/zz/z','operator','secret',1,0);
                INSERT INTO artifact_pending_unlinks(artifact_digest,artifact_reference,created_at)
                  VALUES ('ZZ','objects/zz/z',1);";
            let kernel_db = kernel_dir.path().join("kernel.sqlite");
            let kernel_db = rusqlite::Connection::open(kernel_db).unwrap();
            kernel_db.execute_batch(rows).unwrap();
            drop(kernel_db);
            let pass = |at_ms| {
                let pass = sweep_and_sample(&store, Some(&kernel_store), at_ms, None, &|| false);
                assert!(pass.unwrap().healthy);
            };
            pass(2);
            pass(3);
            let soon = Instant::now() + Duration::from_secs(20);
            assert_eq!(kernel_store.checkpoint_truncate(soon), Ok(true));
            pass(4);
            reportln!("{END}");
            std::io::stdin().read_line(&mut String::new()).unwrap();
            return;
        }
        let (_, module) = module_path!().split_once("::").unwrap();
        let name =
            stringify!(a_failed_candidate_under_an_owed_truncation_is_one_line_of_the_log_a_pass);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
            .env(CHILD, "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let log = std::io::BufReader::new(child.stderr.take().unwrap());
        let logged: Vec<String> = std::io::BufRead::lines(log)
            .map(Result::unwrap)
            .take_while(|line| !line.ends_with(END))
            .collect();
        assert!(
            child.wait_with_output().unwrap().status.success(),
            "{logged:?}"
        );
        let line = "daemon: the truncation of the Kernel store's log stays owed behind a maintenance step that failed (failed candidates: 1)";
        let of_the_daemon: Vec<_> = (logged.iter())
            .filter(|line| line.contains(" daemon: "))
            .map(|line| line.split_once(' ').unwrap().1)
            .collect();
        assert_eq!(of_the_daemon, [line, line], "{logged:?}");
    }

    /// The truncation is the sixth step of a pass with no Kernel, and the pass asks for a cancellation ahead of it: a
    /// shutdown behind five steps leaves the log its bytes, and one behind six finds it truncated, where no pass missed the
    /// half second that it gives the truncation. It fails a pass that truncates and then asks, so that a shutdown waits
    /// for a reader.
    #[test]
    fn a_pass_asks_for_a_cancellation_ahead_of_the_truncation() {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path());
        queue_message(&store, ("/project", "pi"), "dropped", 1);
        let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
        assert_eq!(dropped.unwrap().count, 1);
        let log_bytes_behind = |steps: u32| {
            let asked = std::cell::Cell::new(0);
            let shutdown = || {
                asked.set(asked.get() + 1);
                asked.get() > steps
            };
            assert!(sweep_and_sample(&store, None, 2, None, &shutdown).is_none());
            let log = std::fs::metadata(dir.path().join("memory.sqlite-wal"));
            log.unwrap().len()
        };
        assert!(log_bytes_behind(5) > 0);
        assert!((0..5).any(|_| log_bytes_behind(6) == 0));
    }

    /// The pass takes the replaced words of a note ahead of its truncation, which a new edit asks for each time: of five
    /// passes one at least makes it in its half second. It fails a pass that takes the words behind the truncation, since
    /// each of those leaves what it wrote in the log.
    #[test]
    fn a_pass_truncates_the_log_behind_the_words_that_it_takes() {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path());
        let note = store.insert_note(memory_store::NoteInput {
            project_path: "/project",
            route_project_root: None,
            session_id: "session",
            content: "planted words",
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        });
        let note_id = note.unwrap().id;
        let leaves_an_empty_log = |version: i64| {
            let words = format!("planted words {version}");
            let words = Some(words.as_str());
            store
                .update_note_cas("/project", note_id, "active", version, words, None, None, 2)
                .unwrap();
            sweep_and_sample(&store, None, 2, None, &|| false).unwrap();
            let log = std::fs::metadata(dir.path().join("memory.sqlite-wal"));
            log.unwrap().len() == 0
        };
        assert!((0..5).any(leaves_an_empty_log));
    }

    /// The next pass begins 5 seconds behind the end of one that expired a message, and 30 seconds behind one that did no work.
    #[tokio::test(start_paused = true)]
    async fn the_loop_waits_longer_behind_a_pass_that_did_no_work() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(open_store(dir.path()));
        let queue = ("/project", "pi");
        let now_ms = crate::now_ms();
        queue_message(&store, queue, "waits", now_ms - 31 * DAY_MS);
        // The reading of this enqueue lies an hour back, so the first pass prunes, and those behind it do not.
        queue_message(&store, queue, "young", now_ms - HOUR_MS);
        let started = tokio::time::Instant::now();
        let (seen, mut passes) = tokio::sync::mpsc::unbounded_channel();
        let step = CandidateStep {
            counts: Arc::default(),
            // Each pass reads this flag once, and the paused clock stands still while a pass is at work.
            enabled: Arc::new(move || {
                seen.send(started.elapsed().as_secs()).unwrap();
                false
            }),
            sweep: Default::default(),
        };
        let cancel = CancellationToken::new();
        let task = tokio::spawn(run(
            Arc::default(),
            Arc::clone(&store),
            Arc::new(KernelOpenCoordinator::new()),
            Arc::default(),
            step,
            WaitingMessages::default(),
            cancel.clone(),
        ));
        let mut begun = Vec::new();
        while begun.len() < 4 {
            begun.push(passes.recv().await.unwrap());
        }
        assert_eq!(begun, [0, 5, 35, 65]);
        assert_eq!(captured_messages(&store, true), ["waits"]);
        cancel.cancel();
        task.await.unwrap();
    }

    /// Commits one domain, and with `consumer` registers it in the same commit. Returns the commit's number.
    fn commit_domain(
        kernel_store: &kernel::KernelStore,
        name: &str,
        consumer: Option<&str>,
    ) -> i64 {
        let intent = kernel::CommitIntent {
            producer: "lifecycle-test".to_string(),
            operation_key: name.to_string(),
            request_digest: "d".repeat(64),
            actor: "test".to_string(),
            cause: "proof".to_string(),
        };
        kernel_store
            .commit(intent, |envelope| {
                envelope.insert_domain(kernel::DomainSpec {
                    domain_id: name.to_string(),
                    object_id: format!("{name}-object"),
                    name: name.to_string(),
                    source_kind: "fixture".to_string(),
                    source_id: name.to_string(),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                if let Some(consumer) = consumer {
                    envelope.register_outbox_consumer(consumer, 1)?;
                }
                Ok(String::new())
            })
            .unwrap()
            .commit_seq
    }

    /// The commits whose rows stand in the outbox.
    fn outbox_commits(kernel_db: &rusqlite::Connection) -> Vec<i64> {
        kernel_db
            .prepare("SELECT DISTINCT commit_seq FROM outbox ORDER BY commit_seq")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    /// A prune that the Kernel refuses ends the pass as any other failed step of the Kernel does, and hides nothing of what
    /// the steps ahead of it did.
    #[test]
    fn a_pass_prunes_the_outbox_behind_its_consumers_checkpoint() {
        let (store_dir, kernel_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let store = open_store(store_dir.path());
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let kernel_db =
            rusqlite::Connection::open(kernel_dir.path().join("kernel.sqlite")).unwrap();
        seed_expired_use_outcome(&kernel_store);
        let read = commit_domain(&kernel_store, "read", Some("search"));
        let unread = commit_domain(&kernel_store, "unread", None);
        let now_ms = crate::now_ms();
        kernel_store
            .acknowledge_outbox("search", read, now_ms)
            .unwrap();
        let planted = outbox_commits(&kernel_db);
        assert!(planted.contains(&read) && planted.contains(&unread));
        let pass = || {
            let pass = sweep_and_sample(&store, Some(&kernel_store), now_ms, None, &|| false);
            let pass = pass.unwrap();
            (pass.healthy, pass.advanced)
        };
        kernel_db
            .execute_batch(
                "CREATE TRIGGER kept BEFORE DELETE ON outbox
                 BEGIN SELECT RAISE(ABORT, 'kept'); END",
            )
            .unwrap();
        assert_eq!(pass(), (false, true), "the use outcome was retired");
        assert!(use_outcome_retired(&kernel_store));
        assert_eq!(pass(), (false, false));
        let ahead = outbox_commits(&kernel_db);
        assert!(ahead.starts_with(&planted));
        kernel_db.execute_batch("DROP TRIGGER kept").unwrap();
        // The maintenance ends this run, and the first check behind that stands ahead of the prune.
        kernel_db
            .execute_batch(
                "INSERT INTO extraction_runs(extraction_run_id,extractor,sensitivity_class,
                   provenance_witness,redaction_metadata,started_at,heartbeat_at,lease_expires_at)
                 VALUES ('run','test','normal',X'00',X'00',0,0,1)",
            )
            .unwrap();
        let is_behind_the_maintenance = || -> bool {
            let ended = "SELECT terminal_state IS NOT NULL FROM extraction_runs";
            kernel_db.query_row(ended, [], |row| row.get(0)).unwrap()
        };
        assert!(!is_behind_the_maintenance());
        let stopped = sweep_and_sample(
            &store,
            Some(&kernel_store),
            now_ms,
            None,
            &is_behind_the_maintenance,
        );
        assert!(stopped.is_none() && is_behind_the_maintenance());
        assert_eq!(outbox_commits(&kernel_db), ahead);
        assert_eq!(pass(), (true, false), "no row is left for an early pass");
        let behind: Vec<i64> = ahead.into_iter().filter(|commit| *commit > read).collect();
        assert_eq!(outbox_commits(&kernel_db), behind);
        assert_eq!(behind[0], unread);
    }

    #[test]
    fn a_pass_with_no_consumer_prunes_nothing_and_stays_healthy() {
        let (store_dir, kernel_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let store = open_store(store_dir.path());
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let kernel_db =
            rusqlite::Connection::open(kernel_dir.path().join("kernel.sqlite")).unwrap();
        let unread = commit_domain(&kernel_store, "unread", None);
        let pass = sweep_and_sample(&store, Some(&kernel_store), crate::now_ms(), None, &|| {
            false
        })
        .unwrap();
        assert!(pass.healthy);
        assert_eq!(pass.block.memory_reviewer_state, MemoryReviewerState::Ready);
        assert_eq!(outbox_commits(&kernel_db), [unread]);
    }

    /// The sweep closes reserved work past its deadline with a recorded outcome, leaves live work alone, and the sample reports every count content-free; a staged review input past its deadline is abandoned by the Kernel's own maintenance in the same pass.
    #[test]
    fn the_sweep_closes_expired_work_and_the_sample_counts_the_rest() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let t0 = crate::now_ms();
        // One reservation far enough back to have expired, one live, one activated to Ready.
        store
            .reserve_memory_reviewer_job(
                "git:p",
                &producer(1),
                &inputs(1),
                t0 - MEMORY_REVIEWER_QUEUE_LIFETIME_MS - 1,
            )
            .unwrap();
        let live = match store
            .reserve_memory_reviewer_job("git:p", &producer(2), &inputs(2), t0)
            .unwrap()
        {
            memory_store::memory_reviewer_jobs::ReserveOutcome::Reserved(job) => job,
            other => panic!("{other:?}"),
        };
        let ready = match store
            .reserve_memory_reviewer_job("git:p", &producer(3), &inputs(3), t0)
            .unwrap()
        {
            memory_store::memory_reviewer_jobs::ReserveOutcome::Reserved(job) => job,
            other => panic!("{other:?}"),
        };
        store
            .activate_memory_reviewer_job(
                "git:p",
                &ready.causal_identity,
                &producer(3),
                &memory_store::memory_reviewer_jobs::MemoryReviewerJobInput {
                    subject: ready.target.clone(),
                    starting_references: Vec::new(),
                    question_template: "extracted_facts".to_string(),
                },
                t0,
            )
            .unwrap();
        // A review input whose queue deadline the sweep clock will have passed. The Kernel refuses a deadline the wall clock has already reached, so the deadline sits a minute out, well past any pause between reading `t0` and staging.
        let (staged, binding) =
            stage_review_input(&kernel_store, &live.causal_identity, t0, t0 + 60_000);

        let sweep_at = t0 + 120_000;
        let pass = sweep_and_sample(&store, Some(&kernel_store), sweep_at, None, &|| false)
            .expect("not cancelled");
        assert!(pass.healthy);
        assert!(
            pass.advanced,
            "the expired job and the abandoned run advanced cleanup"
        );
        let block = pass.block;
        assert_eq!(block.memory_reviewer_state, MemoryReviewerState::Ready);
        assert_eq!(block.sampled_at_ms, Some(sweep_at));
        assert_eq!(block.swept_jobs, 1);
        assert_eq!(block.swept_selections, 0);
        let facts = block.facts.expect("facts sampled");
        assert_eq!(facts.jobs_reserved, 1);
        assert_eq!(facts.jobs_ready, 1);
        assert_eq!(facts.jobs_expired, 1);
        assert_eq!(
            facts.jobs_expired_unseen, 1,
            "nothing ever claimed the expired job"
        );
        assert_eq!(
            facts.jobs_nonadmitted + facts.jobs_failed + facts.jobs_completed,
            0
        );
        assert_eq!(facts.attempts_attempted, 0);
        assert_eq!(facts.receipts_in_progress, 0);
        assert_eq!(
            facts.receipt_charge_bytes,
            3 * memory_store::memory_reviewer_jobs::MEMORY_REVIEWER_RECEIPT_CHARGE_BYTES
        );
        assert_eq!(
            facts.allowance_bytes,
            2 * memory_store::memory_reviewer_jobs::MEMORY_REVIEWER_JOB_ALLOWANCE_BYTES,
            "the expired job released its allowance"
        );
        assert_eq!(
            facts.metadata_bytes,
            facts.receipt_charge_bytes + facts.allowance_bytes
        );
        assert_eq!(
            facts.metadata_headroom_bytes,
            facts.metadata_quota_bytes - facts.metadata_bytes
        );
        assert_eq!(facts.nonadmissions, 0);
        assert_eq!(facts.sessions_with_reservation, 0);
        assert_eq!(
            store
                .lookup_memory_reviewer_job("git:p", &live.causal_identity)
                .unwrap()
                .unwrap()
                .state,
            MemoryReviewerJobState::Reserved,
            "a live reservation is not touched"
        );
        // The Kernel abandoned the expired staged input.
        assert!(matches!(
            kernel_store.read_review_input(&staged, &binding, sweep_at),
            Err(kernel::ReviewReadError::Refused(
                kernel::ReviewReadRefusal::Abandoned
            ))
        ));
        // A second pass sweeps nothing more, counts the same, and advances nothing, so the loop returns to its idle interval.
        let again = sweep_and_sample(
            &store,
            Some(&kernel_store),
            sweep_at + 1,
            Some(sweep_at),
            &|| false,
        )
        .expect("not cancelled");
        assert!(again.healthy);
        assert!(!again.advanced);
        assert_eq!(again.block.swept_jobs, 0);
        assert_eq!(again.block.facts.unwrap().jobs_expired, 1);
        assert_eq!(
            store
                .lookup_memory_reviewer_job(
                    "git:p",
                    &store
                        .reserve_memory_reviewer_job("git:p", &producer(1), &inputs(1), t0)
                        .map(|outcome| match outcome {
                            memory_store::memory_reviewer_jobs::ReserveOutcome::Existing(job) =>
                                job.causal_identity,
                            other => panic!("{other:?}"),
                        })
                        .unwrap()
                )
                .unwrap()
                .unwrap()
                .state,
            MemoryReviewerJobState::Terminal(MemoryReviewerJobOutcome::Expired),
            "the expired reservation keeps its recorded outcome and is not reopened"
        );
    }

    /// A repeated reason is not a change; an open gate clears the remembered reason, so the next closure is reported even when its reason matches the prior closure.
    #[test]
    fn a_closed_reason_changes_once_per_distinct_reason_and_an_open_gate_clears_it() {
        let status = MemoryReviewerStatus::default();
        assert_eq!(status.closed_reason(), None);
        assert!(status.set_closed(
            ActivationState::Closed("identity_mismatch"),
            "names another kernel incarnation".to_string()
        ));
        assert!(!status.set_closed(
            ActivationState::Closed("identity_mismatch"),
            "names another kernel incarnation".to_string()
        ));
        assert!(status.set_closed(
            ActivationState::Closed("identity_mismatch"),
            "names another provider".to_string()
        ));
        assert_eq!(
            status.closed_reason(),
            Some("names another provider".to_string())
        );
        assert_eq!(
            status.reported().activation_state.0,
            ActivationState::Closed("identity_mismatch")
        );
        status.set_activation(ActivationState::Open);
        assert_eq!(status.closed_reason(), None);
        assert!(status.set_closed(
            ActivationState::Closed("identity_mismatch"),
            "names another provider".to_string()
        ));
    }

    /// A project under the review switch reads as `open` whatever the owner's record says, and leaves the record's own state and its closed reason as they are, so the handoff of fact sets still follows the record.
    #[test]
    fn a_switched_review_reads_open_and_leaves_the_records_state() {
        let status = MemoryReviewerStatus::default();
        assert!(status.set_closed(
            ActivationState::Closed("unconfigured"),
            "no activation record".to_string()
        ));
        status.set_switched_review(true);
        assert_eq!(status.activation_state(), ActivationState::Open);
        assert_eq!(
            status.recorded_state(),
            ActivationState::Closed("unconfigured")
        );
        assert!(!status.set_closed(
            ActivationState::Closed("unconfigured"),
            "no activation record".to_string()
        ));
        status.set_switched_review(false);
        assert_eq!(
            status.activation_state(),
            ActivationState::Closed("unconfigured")
        );
    }

    /// Before the worker's first evaluation nothing can go stale: `unknown` outlives the staleness bound. An evaluation does age into `stale`.
    #[test]
    fn an_unevaluated_gate_stays_unknown_while_an_evaluation_ages_into_stale() {
        let status = MemoryReviewerStatus::default();
        status.expire_for_test();
        assert_eq!(
            status.reported().activation_state.0,
            ActivationState::Closed("unknown")
        );
        status.set_activation(ActivationState::Open);
        assert_eq!(status.reported().activation_state.0, ActivationState::Open);
        status.expire_for_test();
        assert_eq!(
            status.reported().activation_state.0,
            ActivationState::Closed("stale")
        );
    }

    /// A `ready` block outlives its staleness bound as `unavailable`, with the sample time kept; a fresh publication reports as published. The session review's counts stand in each of them, since no sample holds them.
    #[test]
    fn a_stale_ready_block_reads_as_unavailable() {
        let status = MemoryReviewerStatus::default();
        let counts = SessionReviewCounts {
            session_given_up_at_ms: Some(9),
            session_passes: 3,
            session_requests: 2,
            sessions_given_up: 1,
        };
        *status.session_review() = counts;
        assert_eq!(
            status.reported().memory_reviewer_state,
            MemoryReviewerState::Starting
        );
        assert_eq!(status.reported().session_review, counts, "no sample yet");
        status.publish(
            MemoryReviewerHealthBlock {
                memory_reviewer_state: MemoryReviewerState::Ready,
                activation_state: ActivationStateText(ActivationState::Open),
                sampled_at_ms: Some(7),
                swept_jobs: 0,
                swept_selections: 0,
                facts: Some(MemoryReviewerStatusFacts::default()),
                session_review: SessionReviewCounts::default(),
            },
            Instant::now(),
        );
        assert_eq!(status.reported().session_review, counts, "a new sample");
        assert_eq!(
            status.reported().memory_reviewer_state,
            MemoryReviewerState::Ready
        );
        status.expire_for_test();
        let stale = status.reported();
        assert_eq!(
            stale.memory_reviewer_state,
            MemoryReviewerState::Unavailable
        );
        assert_eq!(stale.sampled_at_ms, Some(7));
        assert_eq!(stale.session_review, counts, "a stale sample");
        assert!(stale.facts.is_none());
        // The JSON shape flattens the facts beside the state so the wire sanitizer reads one flat block.
        let json = MemoryReviewerHealthBlock {
            memory_reviewer_state: MemoryReviewerState::Ready,
            activation_state: ActivationStateText(ActivationState::Open),
            sampled_at_ms: Some(1),
            swept_jobs: 2,
            swept_selections: 0,
            facts: Some(MemoryReviewerStatusFacts {
                jobs_ready: 3,
                ..MemoryReviewerStatusFacts::default()
            }),
            session_review: SessionReviewCounts::default(),
        }
        .to_json();
        assert_eq!(json["memory_reviewer_state"], "ready");
        assert_eq!(json["jobs_ready"], 3);
        assert_eq!(json["swept_jobs"], 2);
    }

    /// The serialized block carries exactly the counters the wire contract lists, so a field added on one side cannot drift silently past the host sanitizer.
    #[test]
    fn the_block_carries_exactly_the_documented_counters() {
        const DOCUMENTED: [&str; 44] = [
            "memory_reviewer_state",
            "activation_state",
            "sampled_at_ms",
            "session_given_up_at_ms",
            "swept_jobs",
            "swept_selections",
            "jobs_reserved",
            "jobs_ready",
            "jobs_expired",
            "jobs_expired_unseen",
            "jobs_nonadmitted",
            "jobs_failed",
            "jobs_unknown",
            "jobs_completed",
            "jobs_abstained",
            "selections_frozen",
            "selections_enqueued",
            "selections_expired",
            "selections_failed_slot",
            "attempts_attempted",
            "attempts_acknowledged",
            "attempts_failed",
            "attempts_cancelled",
            "attempts_unknown",
            "attempts_not_dispatched",
            "attempts_open",
            "receipts_in_progress",
            "receipts_complete",
            "receipt_charge_bytes",
            "allowance_bytes",
            "metadata_bytes",
            "metadata_quota_bytes",
            "metadata_headroom_bytes",
            "projects_at_metadata_quota",
            "nonadmissions",
            "sessions_with_reservation",
            "latest_nonadmission_memory_reviewer_unavailable",
            "latest_nonadmission_capacity_full",
            "latest_nonadmission_evidence_unavailable",
            "latest_nonadmission_fact_set_rejected",
            "latest_nonadmission_subject_refused",
            "session_passes",
            "session_requests",
            "sessions_given_up",
        ];
        let json = MemoryReviewerHealthBlock {
            memory_reviewer_state: MemoryReviewerState::Ready,
            activation_state: ActivationStateText(ActivationState::Open),
            sampled_at_ms: Some(1),
            swept_jobs: 0,
            swept_selections: 0,
            facts: Some(MemoryReviewerStatusFacts::default()),
            session_review: SessionReviewCounts::default(),
        }
        .to_json();
        let mut keys: Vec<&str> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        let mut documented = DOCUMENTED.to_vec();
        documented.sort_unstable();
        assert_eq!(keys, documented);
        let wire = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/host-wire-protocol.md"
        ))
        .unwrap();
        for name in DOCUMENTED {
            assert!(
                wire.contains(&format!("`{name}`")),
                "{name} is not in the wire document"
            );
        }
    }

    /// A failed step that the pass answers for publishes `unavailable` with the last good sample time, never a `ready` block with zeroed sweep counts. Where the expiry of the reviewer's jobs fails, a cleared text is truncated all the same, and not by a pass that is shut down by then.
    #[test]
    fn a_failed_step_reads_as_unavailable_and_keeps_the_last_sample_time() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-failure-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        // A negative clock is refused by the Kernel's maintenance and by the store's expiry alike.
        let pass = sweep_and_sample(&store, Some(&kernel_store), -1, Some(41), &|| false)
            .expect("not cancelled");
        assert!(!pass.healthy);
        assert_eq!(
            pass.block.memory_reviewer_state,
            MemoryReviewerState::Unavailable
        );
        assert_eq!(pass.block.sampled_at_ms, Some(41));
        assert!(pass.block.facts.is_none());

        queue_message(&store, ("/project", "pi"), "dropped", 1);
        let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
        assert_eq!(dropped.unwrap().count, 1);
        store
            .execute_tag_sql_for_test("ALTER TABLE memory_reviewer_receipts RENAME TO away")
            .unwrap();
        store.expire_memory_reviewer_work(2).unwrap_err();
        let log_bytes = || {
            let log = std::fs::metadata(store_dir.path().join("memory.sqlite-wal"));
            log.unwrap().len()
        };
        // A shutdown that comes while the expiry fails ends the pass ahead of the truncation, which can block.
        let asked = std::cell::Cell::new(0);
        let shutdown = || {
            asked.set(asked.get() + 1);
            asked.get() > 1
        };
        let pass = sweep_and_sample(&store, None, 2, Some(41), &shutdown).unwrap();
        assert!(!pass.healthy);
        assert!(
            log_bytes() > 0,
            "a pass that is shut down truncates nothing"
        );
        let pass = sweep_and_sample(&store, None, 2, Some(41), &|| false).unwrap();
        assert!(!pass.healthy);
        assert_eq!(pass.block.sampled_at_ms, Some(41));
        assert_eq!(log_bytes(), 0, "a cleared text waits for no reviewer");
    }

    /// Cancellation is checked before each blocking step; an in-flight store sweep completes before cancellation prevents the Kernel slice.
    #[test]
    fn a_cancelled_pass_stops_before_its_next_step() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open(&MemoryStore::test_descriptor(
            store_dir.path(),
            "eidnara-memory_reviewer-lifecycle-cancel-test",
        ))
        .unwrap();
        let kernel_dir = tempfile::tempdir().unwrap();
        let kernel_store = kernel::KernelStore::open(kernel_dir.path()).unwrap();
        let t0 = crate::now_ms();
        let expired = match store
            .reserve_memory_reviewer_job(
                "git:p",
                &producer(1),
                &inputs(1),
                t0 - MEMORY_REVIEWER_QUEUE_LIFETIME_MS - 1,
            )
            .unwrap()
        {
            memory_store::memory_reviewer_jobs::ReserveOutcome::Reserved(job) => job,
            other => panic!("{other:?}"),
        };
        let (staged, binding) =
            stage_review_input(&kernel_store, &expired.causal_identity, t0, t0 + 60_000);
        let sweep_at = t0 + 61_000;
        let job_state = || {
            store
                .lookup_memory_reviewer_job("git:p", &expired.causal_identity)
                .unwrap()
                .unwrap()
                .state
        };

        assert!(sweep_and_sample(&store, Some(&kernel_store), sweep_at, None, &|| true).is_none());
        assert_eq!(
            job_state(),
            MemoryReviewerJobState::Reserved,
            "a probe that fires before the first step leaves the store untouched"
        );

        let checks = std::cell::Cell::new(0);
        let after_first = || {
            checks.set(checks.get() + 1);
            checks.get() > 1
        };
        assert!(
            sweep_and_sample(&store, Some(&kernel_store), sweep_at, None, &after_first).is_none()
        );
        assert_eq!(
            job_state(),
            MemoryReviewerJobState::Terminal(MemoryReviewerJobOutcome::Expired),
            "the step already in flight completes"
        );
        assert!(
            matches!(
                kernel_store.read_review_input(&staged, &binding, sweep_at),
                Err(kernel::ReviewReadError::Refused(
                    kernel::ReviewReadRefusal::Unsealed
                ))
            ),
            "the Kernel slice did not start"
        );
    }
}
