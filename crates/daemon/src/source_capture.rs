//! Publishes the native message text and tool results of a transform window as kernel source descriptors from a background supervisor, after the transform response is handed to the wire writer.
//!
//! Capture runs when `source_capture.enabled` and `memory.enabled` both permit it in the route's consent snapshot and the session is not a subagent's; otherwise the adapters never run. Once the pass has built its response, the handler offers the pass's native records to [`SourceCapture::offer`], which charges the retained window to the supervisor's own byte budget. When the response is handed to the wire writer, [`CaptureHandoff::into_job`] takes the store's single publication slot; a refused offer or handoff (`refused_window_too_large`, `refused_resident_short`, `refused_queue_full`, `refused_shutting_down`) drops its reference and charge at once. The accepted job owns the slot permit, the charges, and its completion: it runs the adapters, charges their copies, skips units the memo already knows, and publishes at most one screened batch under a 5 s budget whose origin is the handoff's acceptance. The response bytes never wait on the kernel or the job.
//!
//! Kernel receipts are the durable record. The memo is a bounded, process-local cache keyed by the store's incarnation and each unit's native identity, revision, and representation; an entry holds the request digest, a disposition, and the time a pending unit first waited, never window bytes. A memo hit with an equal digest suppresses the kernel probe; after a restart the memo is empty and the kernel answers from its receipts. Pending units are offered ahead of units the memo does not know. A window refused at a full slot and never offered again is lost to capture; the next pass that carries it is captured.
//!
//! Logs and counters carry a closed vocabulary of stages and reasons with counts and byte totals, never unit text, paths, identities, or digests.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use host_runtime::wire::{ByteBudget, ByteCharge};
use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    CommitIntent, CommitReadIncarnation, CommitReadTarget, KernelError, KernelStore,
    ProviderEgress, Sensitivity,
};
use serde_json::{Value, json};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

mod settlement;
#[cfg(test)]
pub(crate) use settlement::Settlement;
use settlement::Settlements;
pub(crate) use settlement::{Observed, SettlementOutcome, settle};
use tokio_util::sync::CancellationToken;

use crate::harness_sources::{
    Harness, MAX_SOURCE_BATCH_BYTES, MAX_SOURCE_UNIT_BYTES, PublishError, Published,
    Representation, SessionIdentity, SourcePublisher, SourceUnit, UnitDisposition,
    opencode_units_within, pi_units_within, publish_screened, publish_screened_between,
    receipt_key_of, retire_descriptors, retire_uncited_evidence,
};
use crate::healing::SerializerProfile;
use crate::kernel_routes::{KernelOpenCoordinator, ProjectBinding};
use crate::memory_capture::UserConsent;
use crate::project_docs::{ComposedReads, DocumentPath, DocumentRead};
use crate::repository_identity::{
    DerivationFailure, MAX_ROOT_WALK_COMMITS, RepositoryIdentity, derive,
};
use crate::transient::{TransientAnswers, TransientTools};

/// The cooperative budget of one publication, from handoff acceptance.
pub(crate) const CAPTURE_BUDGET: Duration = Duration::from_secs(5);
/// The share of the job's budget a repository identity derivation may spend, so a walk that does not finish leaves the window and the documents' commits the rest.
pub(crate) const REPOSITORY_WALK_BUDGET: Duration = Duration::from_secs(2);
/// The supervisor's byte budget: the retained window, the adapters' copies, and the batch's artifact preparation.
const MAX_RETAINED_WINDOW_BYTES: usize = 32 * 1024 * 1024;
/// Artifact preparation copies an admitted batch a bounded number of times.
const ARTIFACT_PREPARATION_BYTES: usize = 4 * MAX_SOURCE_BATCH_BYTES;
/// Capture scopes recorded as ensured before the record starts over; a cleared record costs one replayed scope commit per project.
const MAX_RECORDED_PROJECTS: usize = 1024;
/// The memo's byte budget, counting each entry's two key copies, digest, and bookkeeping.
const MEMO_BUDGET_BYTES: usize = 4 * 1024 * 1024;
/// Bookkeeping bytes charged per memo entry beside its key copies and digest, including its table slot.
const MEMO_ENTRY_OVERHEAD_BYTES: usize = 192;
/// The supervisor's retained bytes: its byte budget plus the memo budget.
pub(crate) const RETAINED_BYTES_BOUND: u64 =
    MAX_RETAINED_WINDOW_BYTES as u64 + MEMO_BUDGET_BYTES as u64;

/// How far back the user can have written an answer to OpenCode's `question` tool, or a comment on a line, that a pass still takes: as far as the plugin offers one. The window of a session that goes on can hold older ones, of a time when no release read them.
const MAX_ANSWER_OR_COMMENT_AGE_MS: i64 = 48 * 60 * 60 * 1_000;

/// The domain every captured descriptor belongs to; one lineage lives in one domain.
const CAPTURE_DOMAIN_ID: &str = "harness-capture";
pub(crate) const PRODUCER: &str = "eidnara-daemon/source-capture";

/// Declares the closed vocabulary with each variant's report and log name.
macro_rules! counts {
    ($($variant:ident => $name:literal,)*) => {
        /// The closed vocabulary of counters, gauges, job ends, and log reasons; every value is a count, a byte total, or milliseconds.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(crate) enum Count {
            $($variant,)*
        }

        impl Count {
            const ALL: [Self; [$($name),*].len()] = [$(Self::$variant),*];

            const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name,)*
                }
            }
        }
    };
}

pub(crate) use counts;

counts! {
    Admitted => "admitted",
    RefusedQueueFull => "refused_queue_full",
    RefusedResidentShort => "refused_resident_short",
    RefusedWindowTooLarge => "refused_window_too_large",
    RefusedShuttingDown => "refused_shutting_down",
    Completed => "completed",
    Discarded => "discarded",
    SessionInvalidated => "session_invalidated",
    KernelUnavailable => "kernel_unavailable",
    Deadline => "deadline",
    KernelError => "kernel_error",
    WorkerPanicked => "worker_panicked",
    AdapterRefused => "adapter_refused",
    TransientSourceCapture => "transient_source_capture",
    TransientFailedCommand => "transient_failed_command",
    UnitsPublished => "units_published",
    UnitsReplayed => "units_replayed",
    UnitsMemoSkipped => "units_memo_skipped",
    UnitsDeferred => "units_deferred",
    UnitsUnitTooLarge => "units_unit_too_large",
    UnitsIdentityConflict => "units_identity_conflict",
    UnitsRefusedTerminal => "units_refused_terminal",
    UnitsRefusedRetryable => "units_refused_retryable",
    UnitsSuperseded => "units_superseded",
    Active => "active",
    RetainedBytes => "retained_bytes",
    PublishMsLast => "publish_ms_last",
    PublishMsMax => "publish_ms_max",
    DocumentsUnchanged => "documents_unchanged",
    DocumentsRetired => "documents_retired",
    DocumentsMissing => "documents_missing",
    DocumentsNotRegular => "documents_not_regular",
    DocumentsOversize => "documents_oversize",
    DocumentsNotUtf8 => "documents_not_utf8",
    DocumentsUnreadable => "documents_unreadable",
    DocumentsRefused => "documents_refused",
    ExpiryRetired => "expiry_retired",
    ExpiryRetained => "expiry_retained",
    DecisionsCited => "decisions_cited",
    DecisionsSourceCaptureOff => "decisions_source_capture_off",
    DecisionsSourceIdUnjoinable => "decisions_source_id_unjoinable",
    DecisionsPublishBudgetExpired => "decisions_publish_budget_expired",
    DecisionsDescriptorNotFound => "decisions_descriptor_not_found",
    DecisionsAnchored => "decisions_anchored",
    DecisionsHeadUnavailable => "decisions_head_unavailable",
    DecisionsApprovalRefused => "decisions_approval_refused",
}

/// The memory-capture decision reasons: five citation reasons, two anchor
/// reasons, then the count of user statements stored without the approval
/// the Kernel refused.
const DECISION_COUNTS: [Count; 8] = [
    Count::DecisionsCited,
    Count::DecisionsSourceCaptureOff,
    Count::DecisionsSourceIdUnjoinable,
    Count::DecisionsPublishBudgetExpired,
    Count::DecisionsDescriptorNotFound,
    Count::DecisionsAnchored,
    Count::DecisionsHeadUnavailable,
    Count::DecisionsApprovalRefused,
];

struct Counters([AtomicU64; Count::ALL.len()]);

impl Default for Counters {
    fn default() -> Self {
        Self(std::array::from_fn(|_| AtomicU64::new(0)))
    }
}

impl Counters {
    fn at(&self, count: Count) -> &AtomicU64 {
        &self.0[count as usize]
    }

    fn add(&self, count: Count, value: usize) {
        self.at(count).fetch_add(value as u64, Ordering::Relaxed);
    }

    fn sub(&self, count: Count, value: usize) {
        self.at(count).fetch_sub(value as u64, Ordering::Relaxed);
    }

    fn load(&self, count: Count) -> u64 {
        self.at(count).load(Ordering::Relaxed)
    }
}

/// One log line from a fixed stage, a closed reason, and a count; nothing a unit carried reaches it.
fn log_line(stage: &'static str, reason: Count, count: usize) -> String {
    format!(
        "daemon: source capture {stage}: {} ({count})",
        reason.name()
    )
}

fn log(stage: &'static str, reason: Count, count: usize) {
    reportln!("{}", log_line(stage, reason, count));
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Disposition {
    Published,
    Terminal,
    Pending { since_ms: i64 },
}

struct MemoEntry {
    digest: String,
    disposition: Disposition,
}

/// Bounded, byte-accounted, process-local; the kernel's receipts stay the only durable record.
#[derive(Default)]
struct Memo {
    entries: HashMap<String, MemoEntry>,
    order: VecDeque<String>,
    bytes: usize,
}

impl Memo {
    /// Each key lives in the map and in the eviction order.
    fn entry_bytes(key: &str, digest: &str) -> usize {
        2 * key.len() + digest.len() + MEMO_ENTRY_OVERHEAD_BYTES
    }

    fn get(&self, key: &str) -> Option<&MemoEntry> {
        self.entries.get(key)
    }

    fn record(&mut self, key: String, digest: String, disposition: Disposition) {
        let disposition = match self.entries.get(&key) {
            Some(previous) => {
                self.bytes -= Self::entry_bytes(&key, &previous.digest);
                // A deferral keeps the time the unit first waited.
                match (&previous.disposition, disposition) {
                    (Disposition::Pending { .. }, Disposition::Pending { .. })
                        if previous.digest == digest =>
                    {
                        previous.disposition.clone()
                    }
                    (_, disposition) => disposition,
                }
            }
            None => {
                self.order.push_back(key.clone());
                disposition
            }
        };
        self.bytes += Self::entry_bytes(&key, &digest);
        self.entries.insert(
            key,
            MemoEntry {
                digest,
                disposition,
            },
        );
        while self.bytes > MEMO_BUDGET_BYTES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(evicted) = self.entries.remove(&oldest) {
                self.bytes -= Self::entry_bytes(&oldest, &evicted.digest);
            }
        }
    }

    fn oldest_pending_since(&self) -> Option<i64> {
        self.entries
            .values()
            .filter_map(|entry| match entry.disposition {
                Disposition::Pending { since_ms } => Some(since_ms),
                _ => None,
            })
            .min()
    }
}

/// The daemon's capture supervisor: one publication slot for its one kernel store, its byte budget, the memo, the delete epoch, and counters.
pub(crate) struct SourceCapture {
    slot: Arc<Semaphore>,
    budget: ByteBudget,
    memo: Mutex<Memo>,
    /// The database incarnation and project of each capture scope a commit has ensured. The scope commit's receipt replays without rerunning the commit, so a recorded pair needs no second commit; a new database incarnation keys a new pair.
    ensured_scopes: Mutex<HashSet<String>>,
    /// Each project's repository identity, fixed for the incarnation once a derivation settles it, so a repository that changes mid-incarnation moves its documents at the next restart rather than between passes.
    repository_ids: Mutex<HashMap<String, RepositoryIdentity>>,
    swept_paths: Mutex<HashSet<String>>,
    /// The latest composition of each project whose list a documents batch applied ([`ComposedReads::order`]), recorded ahead of the batch's reads, so that one which fails behind its sweep still holds off an earlier one. A job runs behind its pass's response, so it can run behind the job of a pass that composed later, and its documents batch then applies nothing.
    applied_compositions: Mutex<HashMap<String, u64>>,
    /// The last walk of [`Self::end_unlisted`].
    unlisted_walk: Mutex<Option<UnlistedWalk>>,
    /// The number of the last `session.delete`, which advances it under the capture commit gate. A job whose session was deleted since it was taken publishes nothing ([`crate::memory_capture::DeletedSessions::deleted_since`]).
    delete_epoch: AtomicU64,
    counters: Counters,
    /// Each session's latest handoff outcome, which a memory-capture submit
    /// waits on before its citation lookup.
    settlements: Mutex<Settlements>,
    /// Submits that found a `Running` entry and armed a wait.
    #[cfg(test)]
    pub(crate) settlement_waits: AtomicU64,
    /// Memory-capture publications that may run a citation lookup.
    #[cfg(test)]
    pub(crate) citation_publishes: AtomicU64,
    #[cfg(test)]
    pub(crate) before_publish: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// Runs inside the batch publication after screening and before the commit, where a purge reaches the commit without the pre-screen seeing it.
    #[cfg(test)]
    pub(crate) between_screen_and_commit: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// Runs after a documents batch retires stale-identity rows and before it publishes, where a crash leaves the path with no live row.
    #[cfg(test)]
    pub(crate) between_document_retire_and_publish: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// Runs before a project's repository identity is derived, where a slow walk spends the job's budget.
    #[cfg(test)]
    pub(crate) before_repository_derivation: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    #[cfg(test)]
    pub(crate) before_stale_sweep: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    /// F23: when set, `session.delete` returns after the Kernel retirement commits and before the memory-store delete: an application-fault cut between the two commits.
    #[cfg(test)]
    pub(crate) stop_after_retirement: AtomicBool,
    /// Runs in `session.delete` between its Kernel step, if any, and the memory store's delete, under the capture gate.
    #[cfg(test)]
    pub(crate) before_session_sweep: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl Default for SourceCapture {
    fn default() -> Self {
        Self {
            slot: Arc::new(Semaphore::new(1)),
            budget: ByteBudget::new(MAX_RETAINED_WINDOW_BYTES as u64),
            memo: Mutex::default(),
            ensured_scopes: Mutex::default(),
            repository_ids: Mutex::default(),
            swept_paths: Mutex::default(),
            applied_compositions: Mutex::default(),
            unlisted_walk: Mutex::default(),
            delete_epoch: AtomicU64::new(0),
            counters: Counters::default(),
            settlements: Mutex::default(),
            #[cfg(test)]
            settlement_waits: AtomicU64::new(0),
            #[cfg(test)]
            citation_publishes: AtomicU64::new(0),
            #[cfg(test)]
            before_publish: Mutex::new(None),
            #[cfg(test)]
            between_screen_and_commit: Mutex::new(None),
            #[cfg(test)]
            between_document_retire_and_publish: Mutex::new(None),
            #[cfg(test)]
            before_repository_derivation: Mutex::new(None),
            #[cfg(test)]
            before_stale_sweep: Mutex::new(None),
            #[cfg(test)]
            stop_after_retirement: AtomicBool::new(false),
            #[cfg(test)]
            before_session_sweep: Mutex::new(None),
        }
    }
}

/// Whether the route's consent snapshot, the session, and the profile admit capture at all; otherwise no adapter runs. The profile's harness must be the one the route claims, so the harness capture stamps on a descriptor is the one `session.delete` retires by. The failure recorder reads the same consent before it records a failed command from a tool result.
pub(crate) fn consents(
    config: &crate::config::DaemonConfig,
    is_subagent: bool,
    profile: SerializerProfile,
    route_harness: &str,
) -> bool {
    config.source_capture_enabled
        && config.memory_enabled
        && !is_subagent
        && profile.serves_native()
        && profile_harness(profile).is_some_and(|harness| harness.as_str() == route_harness)
}

/// The harness whose native records a serializer profile carries.
fn profile_harness(profile: SerializerProfile) -> Option<Harness> {
    match profile {
        SerializerProfile::Pi => Some(Harness::Pi),
        SerializerProfile::OpencodeAiSdk => Some(Harness::OpenCode),
        _ => None,
    }
}

/// A consented pass's native window, held by the pass until its response is built.
pub(crate) struct Offer {
    pub profile: SerializerProfile,
    pub session_id: String,
    pub project: ProjectBinding,
    pub window: Vec<Arc<Value>>,
    /// [`SourceCapture::epoch`] before the pass ran.
    pub epoch: u64,
    /// Where the pass leaves the configured repository documents it reads for its prompt; `None` when the route injects no documents. A pass that composes no prompt block leaves none.
    pub documents: Option<Arc<crate::project_docs::DocumentReads>>,
    /// The route's frozen `contradiction_candidates.enabled`: the job then keeps each published unit's text for one candidate pass after it ends.
    pub candidates: bool,
    /// The bound route's transient tools, of whose results the job publishes no unit.
    pub transient_tools: TransientTools,
    /// The answers in the window, of which the job publishes none either.
    pub transient_answers: TransientAnswers,
}

/// What a `Completed` job that published at least one unit hands to the candidate pass once the slot is released: each published unit's exact text with its receipt, the project, and the job's retained charge, which stays charged until the pass drops this.
pub(crate) struct SettledPublication {
    pub(crate) project: ProjectBinding,
    pub(crate) units: Vec<(String, Published)>,
    _retained: RetainedCharge,
}

/// A charged window waiting for its response to reach the wire writer. Dropping it releases the charge.
pub(crate) struct CaptureHandoff {
    capture: Arc<SourceCapture>,
    window: Vec<Arc<Value>>,
    session: SessionIdentity,
    project: ProjectBinding,
    epoch: u64,
    window_bytes: usize,
    retained: RetainedCharge,
    documents: PendingDocuments,
    candidates: bool,
    transient_tools: TransientTools,
    /// How many messages hold an answer that was cut.
    answers: usize,
}

/// The document reads a capture holds until its documents batch plans them. A handoff, job or batch that ends with reads still held drops them, and the drop counts them as `documents_refused`; the reads wait for the next pass that composes the block.
struct PendingDocuments {
    capture: Arc<SourceCapture>,
    /// `None` where the pass composed no prompt block. A pass that composed one holds a read for each path of its list, none for an empty list, and retires the project's captured documents beyond the list ([`CaptureJob::retire_unlisted`]).
    composed: Option<ComposedReads>,
    /// The project's repository identity, derived before the commit gate so a slow walk holds no other capture or session deletion.
    identity: Option<Derivation>,
}

/// A repository identity derivation's outcome.
type Derivation = Result<RepositoryIdentity, DerivationFailure>;

impl PendingDocuments {
    /// Whether the pass read a document.
    fn has_reads(&self) -> bool {
        (self.composed.as_ref()).is_some_and(|composed| !composed.reads.is_empty())
    }
}

impl Drop for PendingDocuments {
    fn drop(&mut self) {
        if let Some(composed) = &self.composed {
            self.capture
                .counters
                .add(Count::DocumentsRefused, composed.reads.len());
        }
    }
}

/// A charge against the supervisor's budget, mirrored in the `retained_bytes` gauge while it lives.
struct RetainedCharge {
    capture: Arc<SourceCapture>,
    bytes: usize,
    _charge: ByteCharge,
}

impl RetainedCharge {
    fn take(capture: &Arc<SourceCapture>, bytes: usize) -> Option<Self> {
        let charge = capture.budget.try_charge(bytes)?;
        capture.counters.add(Count::RetainedBytes, bytes);
        Some(Self {
            capture: Arc::clone(capture),
            bytes,
            _charge: charge,
        })
    }
}

impl Drop for RetainedCharge {
    fn drop(&mut self) {
        self.capture.counters.sub(Count::RetainedBytes, self.bytes);
    }
}

/// The top-up target amortizes budget charges across copied units; admission falls back to the exact deficit when the target charge fails.
const COPY_TOP_UP_BYTES: usize = 64 * 1024;

struct CopyCharge<'a> {
    capture: &'a Arc<SourceCapture>,
    granted: usize,
    used: usize,
    top_ups: Vec<RetainedCharge>,
}

impl CopyCharge<'_> {
    fn admit(&mut self, bytes: usize) -> bool {
        self.used = self.used.saturating_add(bytes);
        let Some(deficit) = self
            .used
            .checked_sub(self.granted)
            .filter(|deficit| *deficit > 0)
        else {
            return true;
        };
        let Some(charge) = RetainedCharge::take(self.capture, deficit.max(COPY_TOP_UP_BYTES))
            .or_else(|| RetainedCharge::take(self.capture, deficit))
        else {
            return false;
        };
        self.granted += charge.bytes;
        self.top_ups.push(charge);
        true
    }
}

/// Counts the slot as active while the permit lives, so a panicking job releases both.
struct ActiveSlot {
    capture: Arc<SourceCapture>,
    session: SessionIdentity,
    acceptance: u64,
    _permit: OwnedSemaphorePermit,
}

impl Drop for ActiveSlot {
    /// A slot released by a job that recorded no end, such as one dropped
    /// unrun, ends its settlement as `Discarded`.
    fn drop(&mut self) {
        self.capture.counters.sub(Count::Active, 1);
        self.capture
            .settlements()
            .end_if_running(&self.session, self.acceptance, Count::Discarded);
    }
}

impl SourceCapture {
    /// Charges a consented pass's native window and the documents it read for capture. `None` when the pass has no window and composed no prompt block, and when the window bound or the budget refuses it; a refusal is counted and retains nothing.
    pub(crate) fn offer(self: &Arc<Self>, offer: Offer) -> Option<CaptureHandoff> {
        let harness = profile_harness(offer.profile)?;
        // The documents the pass read when it composed its prompt block are the ones captured; a refusal below drops them counted.
        let documents = PendingDocuments {
            capture: Arc::clone(self),
            composed: crate::project_docs::take_reads(offer.documents.as_deref()),
            identity: None,
        };
        if offer.window.is_empty() && documents.composed.is_none() {
            return None;
        }
        let (window, answers) =
            (offer.transient_answers).cut_from(offer.window, offer.profile, &offer.transient_tools);
        // What a transient result holds is neither kept nor counted, so no gauge shows its size.
        let without = |record: Arc<Value>| {
            offer
                .transient_tools
                .without_results(&record)
                .map_or(record, Arc::new)
        };
        let window: Vec<_> = window.into_iter().map(without).collect();
        let window_bytes: usize = window
            .iter()
            .map(|value| crate::retained_size::value_retained_bytes(value))
            .sum();
        let document_bytes: usize = documents
            .composed
            .iter()
            .flat_map(|composed| &composed.reads)
            .map(|(_, read)| match read {
                DocumentRead::Text(text) => text.len(),
                _ => 0,
            })
            .sum();
        // The adapters copy about the window's bytes once more, and the job tops up for any excess. A document's text is charged twice as well: its unit holds it, and the second share covers the copy publication makes.
        let bytes = window_bytes
            .saturating_add(document_bytes)
            .saturating_mul(2)
            .saturating_add(ARTIFACT_PREPARATION_BYTES);
        if bytes > MAX_RETAINED_WINDOW_BYTES {
            self.refuse(Count::RefusedWindowTooLarge);
            return None;
        }
        let Some(retained) = RetainedCharge::take(self, bytes) else {
            self.refuse(Count::RefusedResidentShort);
            return None;
        };
        Some(CaptureHandoff {
            capture: Arc::clone(self),
            window,
            session: SessionIdentity {
                project_id: offer.project.digest().to_owned(),
                harness,
                session_id: offer.session_id,
            },
            project: offer.project,
            epoch: offer.epoch,
            window_bytes,
            retained,
            documents,
            candidates: offer.candidates,
            transient_tools: offer.transient_tools,
            answers,
        })
    }

    /// Whether no job holds the slot.
    #[cfg(any(test, feature = "test-support", feature = "direct-host-fixture"))]
    pub(crate) fn is_idle(&self) -> bool {
        self.slot.available_permits() == 1
    }

    #[cfg(any(test, feature = "test-support", feature = "direct-host-fixture"))]
    pub(crate) fn settled_report(&self, draining: bool, now_ms: i64) -> (Value, bool) {
        let idle = self.is_idle();
        (self.report(draining, now_ms), idle)
    }

    /// Empties the memo and the ensured-scope record, as a restart does.
    #[cfg(test)]
    pub(crate) fn forget_memo_for_test(&self) {
        *self.memo() = Memo::default();
        self.ensured_scopes().clear();
        self.repository_ids().clear();
        self.swept_paths().clear();
    }

    fn repository_ids(&self) -> MutexGuard<'_, HashMap<String, RepositoryIdentity>> {
        self.repository_ids
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn applied_compositions(&self) -> MutexGuard<'_, HashMap<String, u64>> {
        self.applied_compositions
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn swept_paths(&self) -> MutexGuard<'_, HashSet<String>> {
        self.swept_paths
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Counts the `skips` of `path`: results of transient tools, and what is withheld with an answer to one. The log gets the path's name alone, once for the route that `tools` is of.
    pub(crate) fn leave_out(&self, path: Count, tools: &TransientTools, skips: usize) {
        self.counters.add(path, skips);
        if skips > 0 && tools.note_told(path.name()) {
            reportln!(
                "daemon: left out a transient tool's result or the answer to one: {}",
                path.name()
            );
        }
    }

    pub(crate) fn refuse(&self, refusal: Count) {
        self.counters.add(refusal, 1);
        log("handoff refused", refusal, 1);
    }

    /// Refuses a pass's handoff and records the session's publish as refused.
    pub(crate) fn refuse_handoff(&self, refusal: Count, session: &SessionIdentity) {
        self.refuse(refusal);
        self.settlements().refuse(session);
    }

    /// Observes every session's entry under one lock, so at most one of
    /// them is `Running`; each observation then settles on its own with
    /// [`settle`], and the waits together end by that one entry's deadline.
    pub(crate) fn observe_settlements(&self, sessions: &[SessionIdentity]) -> Vec<Observed> {
        let mut settlements = self.settlements();
        let observed: Vec<Observed> = sessions
            .iter()
            .map(|session| settlements.observe(session))
            .collect();
        #[cfg(test)]
        self.settlement_waits.fetch_add(
            observed
                .iter()
                .filter(|observed| observed.is_running())
                .count() as u64,
            Ordering::Relaxed,
        );
        observed
    }

    /// What the session's source publish has reached now, without waiting:
    /// a running publish reads as `BudgetExpired`.
    pub(crate) fn settlement_now(&self, session: &SessionIdentity) -> SettlementOutcome {
        self.settlements().now(session)
    }

    /// A poisoned record is a lost record: it restarts empty, which reads as
    /// settled everywhere, and keeps its acceptance count so a running job's
    /// end never matches a later entry.
    fn settlements(&self) -> MutexGuard<'_, Settlements> {
        self.settlements.lock().unwrap_or_else(|poisoned| {
            self.settlements.clear_poison();
            let mut settlements = poisoned.into_inner();
            settlements.clear();
            settlements
        })
    }

    #[cfg(test)]
    pub(crate) fn settlement_for_test(&self, session: &SessionIdentity) -> Option<Settlement> {
        self.settlements().state(session)
    }

    /// A poisoned memo is a lost cache: it starts empty and the kernel's receipts answer.
    fn memo(&self) -> MutexGuard<'_, Memo> {
        self.memo.lock().unwrap_or_else(|poisoned| {
            self.memo.clear_poison();
            let mut memo = poisoned.into_inner();
            *memo = Memo::default();
            memo
        })
    }

    /// A poisoned record is an empty one: the next job of each project replays its scope commit.
    fn ensured_scopes(&self) -> MutexGuard<'_, HashSet<String>> {
        self.ensured_scopes.lock().unwrap_or_else(|poisoned| {
            self.ensured_scopes.clear_poison();
            let mut scopes = poisoned.into_inner();
            scopes.clear();
            scopes
        })
    }

    /// The delete epoch a pass samples before it runs.
    pub(crate) fn epoch(&self) -> u64 {
        self.delete_epoch.load(Ordering::Acquire)
    }

    /// Numbers a deletion and empties the memo, so the next pass of any session asks the kernel, as after a restart. The caller holds the capture commit gate and has left the session's id there with this number.
    pub(crate) fn count_deletion(&self) {
        self.delete_epoch.fetch_add(1, Ordering::AcqRel);
        *self.memo() = Memo::default();
    }

    /// Adds one Kernel maintenance pass's harness-capture expiry progress: captures retired outright, and captures whose descriptors were retired while a citation kept their evidence.
    pub(crate) fn record_expiry(&self, expiry: kernel::CaptureExpiry) {
        self.counters.add(Count::ExpiryRetired, expiry.retired);
        self.counters.add(Count::ExpiryRetained, expiry.retained);
    }

    /// Retires the live captured documents of every project at the paths that the user's own list does not hold, whatever the switches say, and returns whether the next call should come early: it ended one, or more is left. None ends where the user's file tells no list. A walk reads the rows page by page, and a call that stops leaves the rows behind the last one that it looked at to the next call. A new walk begins only where the list or the store's tip has changed since the last one began. The list is read ahead of the rows and again ahead of each retirement, and one that changed between ends the call, so that a copy which a session stored under a newer list stays. A row that fails the Kernel's checks stays too, and the log tells how many did.
    pub(crate) fn end_unlisted(
        &self,
        store: &KernelStore,
        list: &UserConsent<Option<Vec<DocumentPath>>>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, KernelError> {
        let (mut ended, mut unsound) = (0, 0);
        let is_left = self.walk_unlisted(store, list, cancelled, &mut ended, &mut unsound);
        if ended > 0 {
            log(LEFT_THE_LIST, Count::DocumentsRetired, ended);
        }
        if unsound > 0 {
            log("row in the store stays", Count::KernelError, unsound);
        }
        match is_left {
            Err(KernelError::Deadline) => Ok(true),
            is_left => Ok(is_left? || ended > 0),
        }
    }

    /// The work of [`Self::end_unlisted`]: whether it stopped ahead of the walk's end, with the rows that it ended and those that failed their checks.
    pub(crate) fn walk_unlisted(
        &self,
        store: &KernelStore,
        list: &UserConsent<Option<Vec<DocumentPath>>>,
        cancelled: &dyn Fn() -> bool,
        ended: &mut usize,
        unsound: &mut usize,
    ) -> Result<bool, KernelError> {
        if cancelled() {
            return Ok(true);
        }
        let Some(listed) = list.word() else {
            return Ok(false);
        };
        let budget = EvalBudget::new(Some(Instant::now() + UNLISTED_BUDGET), Arc::default());
        let from = store.capture_commit_read_target_within_budget(&budget)?;
        let mut held = (self.unlisted_walk.lock()).unwrap_or_else(PoisonError::into_inner);
        let goes_on = |walk: &UnlistedWalk| {
            let same_history = walk.from.incarnation == from.incarnation;
            walk.listed == listed && same_history && (walk.after.is_some() || walk.from == from)
        };
        let walk = held.take().filter(goes_on).unwrap_or(UnlistedWalk {
            listed,
            from,
            after: Some(String::new()),
        });
        let walk = held.insert(walk);
        while let Some(after) = walk.after.clone() {
            if cancelled() {
                return Ok(true);
            }
            let (class, rows) = (OccurrenceClass::RepositoryDocuments, DOCUMENT_PAGE_ROWS);
            let (_, (history, (page, failed))) =
                store.preview_within_budget(&budget, |preview| {
                    let page = preview.sound_source_descriptors(class, Some(&after), rows)?;
                    Ok((preview.incarnation(), page))
                })?;
            *unsound += failed;
            for row in page.rows {
                let path = crate::git_reconcile::identity_field(&row, "relative_path");
                let is_listed = (walk.listed.iter()).any(|listed| Some(listed.as_str()) == path);
                let id = row.object_id;
                if row.domain_id == CAPTURE_DOMAIN_ID && !is_listed {
                    if list.word().as_ref() != Some(&walk.listed) || cancelled() {
                        return Ok(true);
                    }
                    // The list can change while the end waits for the writer.
                    let wait = budget.bounded_by(Instant::now() + WRITER_WAIT);
                    match CaptureJob::retire_document(store, &wait, history, &id, LEFT_THE_LIST) {
                        Ok(is_ended) => *ended += usize::from(is_ended),
                        Err(KernelError::CorruptCanonicalRow | KernelError::Conflict) => {
                            *unsound += 1
                        }
                        Err(error) => return Err(error),
                    }
                }
                walk.after = Some(id);
            }
            walk.after = page.next;
        }
        // What was stored since an earlier call began this walk can stand behind its back.
        Ok(walk.from != from)
    }

    /// Adds one committed memory-capture publish's capture decisions, one
    /// citation reason and one anchor reason each, and one approval-refused
    /// count for each user statement the publish stored labeled after the
    /// Kernel's admission policy refused its approval. Logs each reason's
    /// count.
    pub(crate) fn record_capture_decisions(&self, reasons: &[Count]) {
        debug_assert!(
            reasons
                .iter()
                .all(|reason| DECISION_COUNTS.contains(reason))
        );
        for reason in DECISION_COUNTS {
            let count = reasons.iter().filter(|seen| **seen == reason).count();
            if count > 0 {
                self.counters.add(reason, count);
                log("memory decisions", reason, count);
            }
        }
    }

    /// The observability set: every [`Count`] by name, the active slot reported as draining once shutdown began, and the age of the oldest pending unit.
    pub(crate) fn report(&self, draining: bool, now_ms: i64) -> Value {
        let mut report = serde_json::Map::new();
        for count in Count::ALL
            .into_iter()
            .filter(|count| *count != Count::Active)
        {
            report.insert(count.name().to_owned(), json!(self.counters.load(count)));
        }
        let active = self.counters.load(Count::Active);
        report.insert(
            "active".to_owned(),
            json!(if draining { 0 } else { active }),
        );
        report.insert(
            "draining".to_owned(),
            json!(if draining { active } else { 0 }),
        );
        let oldest = self
            .memo()
            .oldest_pending_since()
            .map(|since| now_ms.saturating_sub(since).max(0));
        report.insert("oldest_deferred_age_ms".to_owned(), json!(oldest));
        Value::Object(report)
    }
}

impl CaptureHandoff {
    /// The supervisor this handoff charges.
    pub(crate) fn supervisor(&self) -> Arc<SourceCapture> {
        Arc::clone(&self.capture)
    }

    /// Takes the store's publication slot and starts the job's 5 s budget. `None` when a batch already holds the slot; the refusal is counted and the handoff's charge released.
    pub(crate) fn into_job(
        self,
        kernel: Arc<KernelOpenCoordinator>,
        commit_gate: Arc<crate::memory_capture::CommitGate>,
        cancel: CancellationToken,
    ) -> Option<CaptureJob> {
        let Ok(permit) = Arc::clone(&self.capture.slot).try_acquire_owned() else {
            self.capture
                .refuse_handoff(Count::RefusedQueueFull, &self.session);
            return None;
        };
        self.capture.counters.add(Count::Active, 1);
        // One instant starts the job's budget and bounds a submit's wait on it.
        let accepted_at = tokio::time::Instant::now();
        let acceptance = self
            .capture
            .settlements()
            .accept(&self.session, accepted_at);
        let interrupt = Arc::new(AtomicBool::new(false));
        Some(CaptureJob {
            budget: EvalBudget::new(
                Some(accepted_at.into_std() + CAPTURE_BUDGET),
                Arc::clone(&interrupt),
            ),
            interrupt,
            kernel,
            commit_gate,
            cancel,
            slot: ActiveSlot {
                capture: Arc::clone(&self.capture),
                session: self.session.clone(),
                acceptance,
                _permit: permit,
            },
            _retained: self.retained,
            capture: self.capture,
            window: self.window,
            project: self.project,
            epoch: self.epoch,
            window_bytes: self.window_bytes,
            documents: self.documents,
            kept_for_pass: self.candidates.then(std::cell::RefCell::default),
            transient_tools: self.transient_tools,
            answers: self.answers,
        })
    }
}

/// One accepted capture: the blocking closure owns the slot, the charges, and the window until it returns.
pub(crate) struct CaptureJob {
    capture: Arc<SourceCapture>,
    budget: EvalBudget,
    interrupt: Arc<AtomicBool>,
    kernel: Arc<KernelOpenCoordinator>,
    commit_gate: Arc<crate::memory_capture::CommitGate>,
    cancel: CancellationToken,
    _retained: RetainedCharge,
    /// Declared after the charge, so an unwinding job releases its charge before the slot it holds frees.
    slot: ActiveSlot,
    window: Vec<Arc<Value>>,
    project: ProjectBinding,
    epoch: u64,
    window_bytes: usize,
    documents: PendingDocuments,
    /// The text and receipt of each unit this job published, kept only when the route consents to candidates.
    kept_for_pass: Option<std::cell::RefCell<Vec<(String, Published)>>>,
    transient_tools: TransientTools,
    /// How many messages hold an answer that was cut.
    answers: usize,
}

impl CaptureJob {
    /// The session the job publishes for.
    pub(crate) fn session(&self) -> &SessionIdentity {
        &self.slot.session
    }

    /// Runs the publication and returns its end; the settled publication is dropped.
    #[cfg(test)]
    pub(crate) async fn run(self) -> Count {
        self.run_settled().await.0
    }

    /// Runs the publication on the blocking pool and returns once it physically completes, with the publication a candidate pass scores; the blocking closure has returned, so the slot permit is released and the commit gate is free. Cancellation interrupts the budget, so the job stops before its next kernel wait; the wait for completion is then bounded by the budget, the capture commit gate's current holder, and the adapters' work on the window.
    pub(crate) async fn run_settled(self) -> (Count, Option<SettledPublication>) {
        self.capture.counters.add(Count::Admitted, 1);
        let interrupt = Arc::clone(&self.interrupt);
        let cancel = self.cancel.clone();
        let capture = Arc::clone(&self.capture);
        let (session, acceptance) = (self.slot.session.clone(), self.slot.acceptance);
        let mut join = tokio::task::spawn_blocking(move || self.publish_settled());
        let joined = tokio::select! {
            joined = &mut join => joined,
            () = cancel.cancelled() => {
                interrupt.store(true, Ordering::Release);
                join.await
            }
        };
        // A failed join dropped the slot, the charges, and the window while the closure unwound.
        let end = match joined {
            Ok(settled) => return settled,
            Err(error) if error.is_panic() => Count::WorkerPanicked,
            Err(_) => Count::Discarded,
        };
        capture.counters.add(end, 1);
        capture.settlements().end(&session, acceptance, end);
        log("job ended", end, 1);
        (end, None)
    }

    /// Publishes, then releases the slot permit by dropping the job before it returns. The pass holds a charge for the kept texts and receipts in place of the job's charge; when the budget cannot take it while the job's charge is still held, the pass keeps the job's larger charge.
    fn publish_settled(mut self) -> (Count, Option<SettledPublication>) {
        let end = self.publish();
        let CaptureJob {
            capture,
            project,
            _retained,
            slot,
            kept_for_pass,
            ..
        } = self;
        let units = kept_for_pass
            .map(std::cell::RefCell::into_inner)
            .unwrap_or_default();
        // A kept unit's commit landed and the memo holds it, whatever ended the job after that commit, so the pass sees it now or never.
        if units.is_empty() {
            // The charge drops before the slot frees, so an offer that takes the slot meets the budget this job released.
            drop(_retained);
            drop(slot);
            return (end, None);
        }
        let kept: usize = units
            .iter()
            .map(|(text, published)| {
                text.capacity()
                    + published.object_id.len()
                    + published.occurrence_id.len()
                    + published.evidence_object_id.len()
                    + published.evidence_id.len()
                    + std::mem::size_of::<(String, Published)>()
            })
            .sum();
        let retained = RetainedCharge::take(&capture, kept).unwrap_or(_retained);
        drop(slot);
        (
            end,
            Some(SettledPublication {
                project,
                units,
                _retained: retained,
            }),
        )
    }

    /// Keeps a published unit's text and receipt for the candidate pass when the route consents to one.
    fn keep_published(&self, disposition: &UnitDisposition, text: String) {
        if let (Some(kept), UnitDisposition::Published(published)) =
            (&self.kept_for_pass, disposition)
        {
            kept.borrow_mut().push((text, published.clone()));
        }
    }

    fn end(&self, end: Count) -> Count {
        self.capture
            .settlements()
            .end(&self.slot.session, self.slot.acceptance, end);
        self.capture.counters.add(end, 1);
        if end != Count::Completed {
            log("job ended", end, 1);
        }
        end
    }

    fn publish(&mut self) -> Count {
        if self.cancel.is_cancelled() {
            return self.end(Count::Discarded);
        }
        let Ok(store) = self.kernel.kernel_store() else {
            return self.end(Count::KernelUnavailable);
        };
        if self.budget.is_exhausted() {
            return self.end(Count::Deadline);
        }
        let mut documents = PendingDocuments {
            capture: Arc::clone(&self.capture),
            composed: self.documents.composed.take(),
            identity: None,
        };
        let Some((units, mut copies)) = self.units() else {
            return self.end(Count::RefusedResidentShort);
        };
        if units.is_empty() && documents.composed.is_none() {
            return self.end(Count::Completed);
        }
        let incarnation = match store.database_incarnation_id_within_budget(&self.budget) {
            Ok(incarnation) => incarnation,
            Err(error) => return self.end(kernel_end(error)),
        };
        let scope_id = self.project.scope_id();
        let publisher = SourcePublisher {
            kernel: &store,
            domain_id: CAPTURE_DOMAIN_ID,
            scope_id: Some(&scope_id),
            egress: ProviderEgress::LocalOnly,
            sensitivity: Sensitivity::Sensitive,
        };
        // A memo key names the unit's native identity in class field order with its revision and representation; `well_formed_value` rejects control characters, so U+001F separates encodable identity fields unambiguously.
        let mut identities: Vec<(String, String)> = Vec::with_capacity(units.len());
        for unit in &units {
            let fields = unit.class.identity_fields().iter();
            let key = [incarnation.as_str(), unit.class.code(), &unit.revision]
                .into_iter()
                .chain([unit.representation.as_str()])
                .chain(fields.map(|field| unit.identity_value(field).unwrap_or_default()))
                .collect::<Vec<_>>()
                .join("\u{1f}");
            let digest = publisher.request_digest(unit);
            // `seen` holds a second copy of the key and digest.
            if !copies.admit(2 * (key.len() + digest.len())) {
                return self.end(Count::RefusedResidentShort);
            }
            identities.push((key, digest));
        }
        let found: Vec<Option<bool>> = {
            let memo = self.capture.memo();
            let known = |(key, digest): &(String, String)| {
                memo.get(key).filter(|entry| entry.digest == *digest)
            };
            identities
                .iter()
                .map(|identity| {
                    known(identity)
                        .map(|entry| matches!(entry.disposition, Disposition::Pending { .. }))
                })
                .collect()
        };
        let (mut pending, mut unknown) = (Vec::new(), Vec::new());
        // Each `seen` entry records the first occurrence's digest and whether this pass offers that occurrence.
        let mut seen: HashMap<String, (String, bool)> = HashMap::with_capacity(identities.len());
        let mut conflicts = 0;
        for ((unit, (key, digest)), found) in units.into_iter().zip(identities).zip(found) {
            let keyed = found.is_some() || receipt_key_of(&unit).is_some();
            if keyed {
                if let Some((first, offered)) = seen.get(&key) {
                    if *offered && *first != digest {
                        conflicts += 1;
                    }
                    continue;
                }
                seen.insert(key.clone(), (digest.clone(), found != Some(false)));
            }
            match found {
                Some(true) => pending.push((unit, Some((key, digest)))),
                Some(false) => self.capture.counters.add(Count::UnitsMemoSkipped, 1),
                None => unknown.push((unit, keyed.then_some((key, digest)))),
            }
        }
        if conflicts > 0 {
            self.capture
                .counters
                .add(Count::UnitsIdentityConflict, conflicts);
            log("unit terminal", Count::UnitsIdentityConflict, conflicts);
        }
        let (candidates, keys): (Vec<SourceUnit>, Vec<Option<(String, String)>>) =
            pending.into_iter().chain(unknown).unzip();
        if candidates.is_empty() && documents.composed.is_none() {
            return self.end(Count::Completed);
        }
        #[cfg(test)]
        run_hook(&self.capture.before_publish);
        if self.cancel.is_cancelled() {
            return self.end(Count::Discarded);
        }
        if documents.has_reads() {
            documents.identity = Some(self.repository_identity());
        }
        // A panic under the gate is caught here and resumed once the guard is released, so this job poisons no gate. A later holder would take a poisoned gate too (`CommitGate`).
        let gate = self
            .commit_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let published = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if gate.deleted_since(&self.slot.session.session_id, self.epoch) {
                return Count::SessionInvalidated;
            }
            self.publish_locked(
                &store,
                &publisher,
                &incarnation,
                candidates,
                keys,
                documents,
            )
        }));
        drop(gate);
        match published {
            // The end is recorded after the gate is released, so a submit
            // woken by it never waits on the gate behind this job.
            Ok(end) => self.end(end),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    }

    /// Publishes under the capture commit gate, which knows of no deletion of the session since the pass; `keys[i]` is the memo key of `candidates[i]`.
    fn publish_locked(
        &self,
        store: &KernelStore,
        publisher: &SourcePublisher<'_>,
        incarnation: &str,
        candidates: Vec<SourceUnit>,
        keys: Vec<Option<(String, String)>>,
        documents: PendingDocuments,
    ) -> Count {
        // A pass that only retires needs no scope, and commits nothing where it finds nothing to retire.
        if (!candidates.is_empty() || documents.has_reads())
            && let Err(error) = self.ensure_scope(store, incarnation)
        {
            return kernel_end(error);
        }
        if self.budget.is_exhausted() {
            return Count::Deadline;
        }
        if candidates.is_empty() {
            let end = self.capture_documents(store, publisher, incarnation, documents);
            return end;
        }
        let observed_at = crate::now_ms();
        let started = Instant::now();
        let result = publish_screened_between(
            publisher,
            &candidates,
            observed_at,
            Some(&self.budget),
            || {
                #[cfg(test)]
                run_hook(&self.capture.between_screen_and_commit);
            },
        );
        let held = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let counters = &self.capture.counters;
        counters
            .at(Count::PublishMsLast)
            .store(held, Ordering::Relaxed);
        counters
            .at(Count::PublishMsMax)
            .fetch_max(held, Ordering::Relaxed);
        let mut memo = self.capture.memo();
        match result {
            Ok(dispositions) => {
                for ((disposition, key), unit) in dispositions.into_iter().zip(keys).zip(candidates)
                {
                    self.keep_published(&disposition, unit.text);
                    let (count, recorded) = classify(disposition, observed_at);
                    counters.add(count, 1);
                    if let Some((key, digest)) = key {
                        memo.record(key, digest, recorded);
                    }
                }
                drop(memo);
                self.capture_documents(store, publisher, incarnation, documents)
            }
            Err(refusal) => {
                let culprit = refusal.conflicting_unit();
                for (index, key) in keys.iter().enumerate() {
                    let Some((key, digest)) = key else {
                        continue;
                    };
                    if culprit == Some(index) {
                        counters.add(Count::UnitsIdentityConflict, 1);
                        memo.record(key.clone(), digest.clone(), Disposition::Terminal);
                        log("unit terminal", Count::UnitsIdentityConflict, 1);
                    } else {
                        memo.record(
                            key.clone(),
                            digest.clone(),
                            Disposition::Pending {
                                since_ms: observed_at,
                            },
                        );
                    }
                }
                drop(memo);
                let documents = self.capture_documents(store, publisher, incarnation, documents);
                if documents != Count::Completed {
                    log("documents ended", documents, 1);
                }
                kernel_end(refusal.error)
            }
        }
    }

    /// Captures the configured documents the pass read when it composed its prompt block, in their own batch after the window's, under the commit gate, and returns how the batch ended.
    ///
    /// - Identity: the project, its repository identity ([`crate::repository_identity`]), and the path. A derivation the environment cuts short refuses every read as `documents_refused`, retires nothing at a listed path, publishes nothing, and memoizes nothing.
    /// - A path whose read settles its current lineage (text to publish, unchanged text, or a verified missing file) first retires every live row this capture's domain owns for the path under another repository identity.
    /// - Text whose bytes equal the live revision's artifact is unchanged.
    /// - Other text publishes at the lineage's historical head plus one, which the descriptor commit checks as the expected head; a head that moved refuses as `documents_refused`, and text that exact retention refuses keeps the row the path has.
    /// - `documents_refused` also counts every read the pass's capture drops before this batch handles it: a refused or dropped handoff, a job that ends before the batch, a deadline, a failed preview, or a failed retirement.
    /// - A verified missing file retires its live revision when this capture's domain owns it; every other read is counted and retires nothing.
    /// - Ahead of the reads, the project's rows at paths that the pass's list does not hold retire ([`Self::retire_unlisted`]), whatever the reads found and whether or not the identity was derived.
    /// - Each retirement takes the evidence that its row alone cites, and so does a publication for the revision it replaces, in its own commit.
    /// - A batch of an earlier composition than the last one applied to the project ends, publishes and settles nothing, and its reads count as `documents_refused`.
    ///
    /// A refused document leaves the window's publication as it was, and a refused window leaves the documents to this batch. A read this job drops, through a refusal, a busy slot, or a deadline, waits for the next pass that composes the block; that compose reads afresh and republishes what differs from the live revision, so the lineage converges on the latest compose read.
    fn capture_documents(
        &self,
        store: &KernelStore,
        publisher: &SourcePublisher<'_>,
        incarnation: &str,
        mut documents: PendingDocuments,
    ) -> Count {
        // Until the plan takes the reads, a return drops them counted.
        let Some(composed) = &documents.composed else {
            return Count::Completed;
        };
        let count = composed.reads.len();
        let project_id = &self.slot.session.project_id;
        let applied = self.capture.applied_compositions().get(project_id).copied();
        if applied > Some(composed.order) {
            return Count::Completed;
        }
        if let Err(error) = self.retire_unlisted(store, composed) {
            return kernel_end(error);
        }
        (self.capture.applied_compositions()).insert(project_id.clone(), composed.order);
        if count == 0 {
            return Count::Completed;
        }
        if self.budget.is_exhausted() {
            return Count::Deadline;
        }
        // `publish` derives the identity of every pass that holds document reads.
        let identity = documents.identity.take();
        let identity = match identity.unwrap_or(Err(DerivationFailure::Unreadable)) {
            Ok(identity) => identity,
            Err(failure) => {
                log("documents refused", Count::DocumentsRefused, count);
                return match failure {
                    DerivationFailure::Budget => Count::Deadline,
                    DerivationFailure::Unreadable => Count::Completed,
                };
            }
        };
        let reads = (documents.composed.take()).map_or_else(Vec::new, |composed| composed.reads);
        let repository_id = identity.value(&self.slot.session.project_id);
        let plan = match self.plan_documents(store, incarnation, repository_id, reads) {
            Ok(plan) => plan,
            Err(error) => {
                self.capture.counters.add(Count::DocumentsRefused, count);
                return kernel_end(error);
            }
        };
        let history = plan.history;
        let retire = |id: &str, cause: &str| self.retire(store, history, id, cause);
        // Every stale row retires in its own commit before the current lineage publishes, so a crash between the two leaves the path with no live row rather than two.
        for object_id in plan.stale {
            if let Err(error) = retire(&object_id, "repository identity changed") {
                self.capture.counters.add(Count::DocumentsRefused, count);
                return kernel_end(error);
            }
        }
        self.capture.swept_paths().extend(plan.swept);
        #[cfg(test)]
        run_hook(&self.capture.between_document_retire_and_publish);
        let mut units = Vec::new();
        // Reads handled so far; a failed retirement counts every other read as refused.
        let mut handled = 0;
        for step in plan.steps {
            match step {
                DocumentStep::Publish(unit) => units.push(unit),
                DocumentStep::Retire(object_id) => {
                    if let Err(error) = retire(&object_id, "repository document removed") {
                        self.capture
                            .counters
                            .add(Count::DocumentsRefused, count - handled);
                        return kernel_end(error);
                    }
                    handled += 1;
                }
                DocumentStep::Skip(skip) => {
                    self.capture.counters.add(skip, 1);
                    handled += 1;
                }
            }
        }
        if units.is_empty() {
            return Count::Completed;
        }
        match publish_screened(publisher, &units, crate::now_ms(), Some(&self.budget)) {
            Ok(dispositions) => {
                for (disposition, unit) in dispositions.into_iter().zip(units) {
                    self.keep_published(&disposition, unit.text);
                    let count = match disposition {
                        UnitDisposition::Published(published) if published.replayed => {
                            Count::UnitsReplayed
                        }
                        UnitDisposition::Published(_) => Count::UnitsPublished,
                        // Every other disposition of a document counts here: a refused identity or revision, an oversize or deferred unit.
                        _ => Count::DocumentsRefused,
                    };
                    self.capture.counters.add(count, 1);
                }
                Count::Completed
            }
            Err(refusal) => {
                self.capture
                    .counters
                    .add(Count::DocumentsRefused, units.len());
                kernel_end(refusal.error)
            }
        }
    }

    fn plan_documents(
        &self,
        store: &KernelStore,
        incarnation: &str,
        repository_id: &str,
        documents: Vec<(DocumentPath, DocumentRead)>,
    ) -> Result<DocumentPlan, KernelError> {
        let project_id = self.slot.session.project_id.as_str();
        let unswept: Vec<Option<String>> = {
            let swept = self.capture.swept_paths();
            documents
                .iter()
                .map(|(path, _)| {
                    let path = path.as_str();
                    let key = format!("{incarnation}\u{1f}{project_id}\u{1f}{path}");
                    (!swept.contains(&key)).then_some(key)
                })
                .collect()
        };
        let (_, plan) = store.preview_within_budget(&self.budget, |preview| {
            let (mut settled, mut swept) = (Vec::new(), Vec::new());
            let mut steps = Vec::with_capacity(documents.len());
            for ((path, read), key) in documents.into_iter().zip(unswept) {
                let step = self.plan_document(preview, repository_id, path.as_str(), read)?;
                if let Some(key) = key.filter(|_| step.settles_lineage()) {
                    settled.push(path);
                    swept.push(key);
                }
                steps.push(step);
            }
            #[cfg(test)]
            if !settled.is_empty() {
                run_hook(&self.capture.before_stale_sweep);
            }
            let settled_paths: Vec<&str> = settled.iter().map(DocumentPath::as_str).collect();
            let stale = stale_documents(preview, project_id, repository_id, &settled_paths)?;
            Ok(DocumentPlan {
                history: preview.incarnation(),
                steps,
                stale,
                swept,
            })
        })?;
        Ok(plan)
    }

    /// The project's repository identity, derived once per incarnation; an environmental failure memoizes nothing, so the next pass derives again.
    fn repository_identity(&self) -> Result<RepositoryIdentity, DerivationFailure> {
        let project_id = &self.slot.session.project_id;
        if let Some(identity) = self.capture.repository_ids().get(project_id) {
            return Ok(identity.clone());
        }
        // A private interrupt the job's cancellation still raises: the walk's own deadline ends the walk alone, never the job.
        let walk = self
            .budget
            .linked()
            .bounded_by(Instant::now() + REPOSITORY_WALK_BUDGET);
        #[cfg(test)]
        run_hook(&self.capture.before_repository_derivation);
        let identity = derive(self.project.root(), &walk, MAX_ROOT_WALK_COMMITS)?;
        Ok(self
            .capture
            .repository_ids()
            .entry(project_id.clone())
            .or_insert(identity)
            .clone())
    }

    /// What capture does with one configured document, given its lineage's live revision.
    fn plan_document(
        &self,
        preview: &kernel::Preview<'_>,
        repository_id: &str,
        path: &str,
        read: DocumentRead,
    ) -> Result<DocumentStep, KernelError> {
        let text = match read {
            // Text within the read cap but past the unit cap counts with the reads past the read cap.
            DocumentRead::Text(text) if text.len() > MAX_SOURCE_UNIT_BYTES => {
                return Ok(DocumentStep::Skip(Count::DocumentsOversize));
            }
            DocumentRead::Text(text) => Some(text),
            DocumentRead::Missing => None,
            DocumentRead::NotRegular => return Ok(DocumentStep::Skip(Count::DocumentsNotRegular)),
            DocumentRead::Oversize => return Ok(DocumentStep::Skip(Count::DocumentsOversize)),
            DocumentRead::NotUtf8 => return Ok(DocumentStep::Skip(Count::DocumentsNotUtf8)),
            DocumentRead::Unreadable => return Ok(DocumentStep::Skip(Count::DocumentsUnreadable)),
        };
        let project_id = self.slot.session.project_id.as_str();
        let identity = vec![
            ("project_id", project_id.to_owned()),
            ("repository_id", repository_id.to_owned()),
            ("relative_path", path.to_owned()),
        ];
        let lineage = document_lineage(&identity)?;
        // The live revision is read with every row check: a retirement names it, and a changed document publishes through the descriptor commit, which checks the predecessor it supersedes. A row another domain owns is not this capture's revision: a missing file retires nothing, and a publication is refused as a mismatched domain.
        let live = preview
            .live_source_descriptor_of_lineage(OccurrenceClass::RepositoryDocuments, &lineage)?
            .filter(|row| row.domain_id == CAPTURE_DOMAIN_ID);
        let Some(text) = text else {
            return Ok(
                live.map_or(DocumentStep::Skip(Count::DocumentsMissing), |row| {
                    DocumentStep::Retire(row.object_id)
                }),
            );
        };
        if live.is_some_and(|row| {
            row.detail.artifact_digest == crate::project_docs::sha256_hex(text.as_bytes())
        }) {
            return Ok(DocumentStep::Skip(Count::DocumentsUnchanged));
        }
        // Text that exact retention refuses replaces nothing, so the path keeps the row it has, one of an earlier repository identity too.
        if kernel::exact_text_refusal(&text).is_some() {
            return Ok(DocumentStep::Skip(Count::DocumentsRefused));
        }
        let head = preview.source_lineage_head(&lineage)?.unwrap_or(0);
        Ok(DocumentStep::Publish(SourceUnit {
            class: OccurrenceClass::RepositoryDocuments,
            identity,
            revision: (head + 1).to_string(),
            representation: Representation::Text,
            text,
            role: "document".to_owned(),
            not_typed: false,
            outcome: None,
        }))
    }

    /// Retires every live capture-domain row of the project at a path that the list of the composing pass does not hold, each counted as `documents_retired`; none where a default list stands in for a refused one, since the user's own list then leaves no document out. Every composing pass asks, with no record of an earlier answer: between two routes that hold different lists, the pass that composed last decides.
    fn retire_unlisted(
        &self,
        store: &KernelStore,
        composed: &ComposedReads,
    ) -> Result<(), KernelError> {
        let project_id = self.slot.session.project_id.as_str();
        let (_, (history, unlisted)) = store.preview_within_budget(&self.budget, |preview| {
            // Every documents batch reads here first: a repeat that finds its documents published or retired confirms the writes of the attempts before it.
            preview.record_acknowledged_tip()?;
            let history = preview.incarnation();
            if composed.list_refused {
                return Ok((history, Vec::new()));
            }
            let unlisted = document_rows(preview, project_id, |_, path| {
                !(composed.reads.iter()).any(|(listed, _)| listed.as_str() == path)
            })?;
            Ok((history, unlisted))
        })?;
        for object_id in unlisted {
            self.retire(store, history, &object_id, LEFT_THE_LIST)?;
        }
        Ok(())
    }

    /// [`Self::retire_document`] within the job's budget, counted as `documents_retired` where this job ended the row.
    fn retire(
        &self,
        store: &KernelStore,
        history: CommitReadIncarnation,
        object_id: &str,
        cause: &str,
    ) -> Result<(), KernelError> {
        let ended = Self::retire_document(store, &self.budget, history, object_id, cause)?;
        self.capture
            .counters
            .add(Count::DocumentsRetired, usize::from(ended));
        Ok(())
    }

    /// Retires the revision `object_id` of a document, which the caller read live in `history`, and in the same commit the evidence it cites where no other live row cites it, within `budget`, and returns whether this call ended it. One that has ended since is left, with the evidence that its end left standing, and no receipt tells of an end that was none. The receipt is keyed by the revision, so a retry replays it; one beside a live row is [`KernelError::CorruptCanonicalRow`].
    fn retire_document(
        store: &KernelStore,
        budget: &EvalBudget,
        history: CommitReadIncarnation,
        object_id: &str,
        cause: &str,
    ) -> Result<bool, KernelError> {
        let digest = kernel::source_identity::identity_digest(object_id.as_bytes());
        let is_live = |envelope: &kernel::Envelope<'_>| -> Result<bool, KernelError> {
            let state = envelope.object_state(object_id)?;
            Ok(state.is_some_and(|state| state.object.invalidated_commit_seq.is_none()))
        };
        let mut has_ended = false;
        let receipt = store.commit_with_cancellable_wait(
            budget,
            || false,
            CommitIntent {
                producer: PRODUCER.to_owned(),
                operation_key: format!("source-document-retire:{digest}"),
                request_digest: digest,
                actor: "repository".to_owned(),
                cause: cause.to_owned(),
            },
            false,
            |envelope| {
                // A restore can give the id to another document.
                store.require_incarnation(history)?;
                has_ended = !is_live(envelope)?;
                if has_ended {
                    return Err(KernelError::NotFound);
                }
                let cited = envelope.source_descriptor_evidence(object_id)?;
                envelope.retire_observation(object_id)?;
                retire_uncited_evidence(envelope, cited.iter().map(|(_, evidence)| evidence))?;
                Ok(String::new())
            },
        );
        if has_ended {
            return Ok(false);
        }
        if !receipt?.replayed {
            return Ok(true);
        }
        let (_, stands) = store.preview_within_budget(budget, |preview| {
            Ok(preview.incarnation() == history && is_live(preview)?)
        })?;
        if stands {
            return Err(KernelError::CorruptCanonicalRow);
        }
        Ok(false)
    }

    /// Every unit of the window, in record order, but for the results of transient tools, which are counted, and answers and comments older than [`MAX_ANSWER_OR_COMMENT_AGE_MS`], with the charges for copies beyond the window share the offer charged; a record the adapter refuses contributes none and is counted. `None` once the budget refuses a unit's copy, which the adapter drops before building the next one.
    fn units(&self) -> Option<(Vec<SourceUnit>, CopyCharge<'_>)> {
        let mut units = Vec::new();
        let (mut refused, mut left_out) = (0, self.answers);
        let mut copies = CopyCharge {
            capture: &self.capture,
            granted: self.window_bytes,
            used: 0,
            top_ups: Vec::new(),
        };
        let mut stopped = false;
        let oldest = crate::now_ms().saturating_sub(MAX_ANSWER_OR_COMMENT_AGE_MS);
        for record in &self.window {
            let admit = &mut |bytes| copies.admit(bytes);
            let leaves_out = &mut |tool_name: &str| {
                let is_transient = self.transient_tools.matches(tool_name);
                left_out += usize::from(is_transient);
                is_transient
            };
            let session = &self.slot.session;
            let adapted = match session.harness {
                Harness::OpenCode => {
                    opencode_units_within(session, record, oldest, leaves_out, admit)
                }
                Harness::Pi => pi_units_within(session, record, leaves_out, admit),
            };
            match adapted {
                Ok(Some(adapted)) => units.extend(adapted),
                Ok(None) => {
                    stopped = true;
                    break;
                }
                Err(_) => refused += 1,
            }
        }
        if refused > 0 {
            self.capture.counters.add(Count::AdapterRefused, refused);
            log("adapter", Count::AdapterRefused, refused);
        }
        let path = Count::TransientSourceCapture;
        (self.capture).leave_out(path, &self.transient_tools, left_out);
        (!stopped).then_some((units, copies))
    }

    /// Materializes the capture domain and the project's scope; the receipt makes every later attempt a replay.
    fn ensure_scope(&self, store: &KernelStore, incarnation: &str) -> Result<(), KernelError> {
        let ensured = format!("{incarnation}\u{1f}{}", self.project.digest());
        if self.capture.ensured_scopes().contains(&ensured) {
            return Ok(());
        }
        let operation_key = format!("{}:source-capture:scope", self.project.digest());
        let intent = CommitIntent {
            producer: PRODUCER.to_owned(),
            request_digest: kernel::source_identity::identity_digest(operation_key.as_bytes()),
            operation_key,
            actor: self.slot.session.harness.as_str().to_owned(),
            cause: "source capture scope".to_owned(),
        };
        let project = &self.project;
        store.commit_within_budget(&self.budget, intent, |envelope| {
            let mut domains = HashSet::new();
            crate::kernel_routes::commit::ensure_domain(envelope, CAPTURE_DOMAIN_ID, &mut domains)?;
            let (mut ready, mut refused) = (false, None);
            crate::kernel_routes::commit::ensure_scope(
                envelope,
                project,
                &mut ready,
                &mut domains,
                &mut refused,
            )?;
            Ok(String::new())
        })?;
        let mut scopes = self.capture.ensured_scopes();
        if scopes.len() >= MAX_RECORDED_PROJECTS {
            scopes.clear();
        }
        scopes.insert(ensured);
        Ok(())
    }
}

/// A unit's counter and the memo disposition its outcome leaves: a publication or replay is known, a size, conflict, or permanent refusal is terminal, and a deferral or retryable refusal waits for the next pass.
fn classify(disposition: UnitDisposition, observed_at: i64) -> (Count, Disposition) {
    let pending = Disposition::Pending {
        since_ms: observed_at,
    };
    match disposition {
        UnitDisposition::Published(published) if published.replayed => {
            (Count::UnitsReplayed, Disposition::Published)
        }
        UnitDisposition::Published(_) => (Count::UnitsPublished, Disposition::Published),
        UnitDisposition::UnitTooLarge => (Count::UnitsUnitTooLarge, Disposition::Terminal),
        UnitDisposition::Deferred => (Count::UnitsDeferred, pending),
        UnitDisposition::Refused(PublishError::IdentityReused) => {
            (Count::UnitsIdentityConflict, Disposition::Terminal)
        }
        UnitDisposition::Refused(refusal) if refusal.is_permanent() => {
            (Count::UnitsRefusedTerminal, Disposition::Terminal)
        }
        UnitDisposition::Refused(_) => (Count::UnitsRefusedRetryable, pending),
        UnitDisposition::Superseded => (Count::UnitsSuperseded, Disposition::Terminal),
    }
}

/// Live descriptors one session-retirement page retires. A page's commit writes up to two outbox rows for each, that of its evidence too, and a consumer takes a commit whole or not at all.
pub(crate) const SESSION_RETIREMENT_PAGE: usize = 128;
/// Pages one session-retirement inventory snapshot lists. The snapshot is one read transaction, so its pages commit while it reads on, and at most this many listed pages wait for their commit.
const SESSION_INVENTORY_PAGES: usize = 16;
/// How long a session-retirement preview waits for a pooled reader, and each hand-over of an artifact to the collector for the writer. No longer than the Kernel's `BUSY_TIMEOUT_MS` (`crates/kernel/src/open.rs`), its wait for a lock that another process holds: [`hand_over`] ends its hand-overs at one that this wait has passed.
const PREVIEW_WAIT: Duration = Duration::from_secs(5);
/// The kind of a session-retirement page, which leads its operation key.
pub(crate) const SESSION_RETIRE: &str = "source-session-retire";
/// Leads the bytes a session-retirement page's receipt key binds.
const SESSION_RETIREMENT_FORMAT: &str = "source-session-retire.v1";

/// One captured session: the identity fields its `messages` and `raw_tool_spans` descriptors name.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CapturedSession<'a> {
    pub(crate) project_id: &'a str,
    pub(crate) harness: &'a str,
    pub(crate) session_id: &'a str,
}

/// One page of a session's retirement: descriptors in creation order, and the evidence they cite, each as its object id and its artifact's digest.
type SessionPage = (Vec<String>, Vec<(String, String)>);

/// Hands each artifact that a session's retirement named ([`retire_session_pages`]) to the collector ([`KernelStore::reclaim_artifact`]), each with a wait of its own for the writer. The caller has let go of the capture commit gate: a hand-over runs two write transactions and unlinks durably, and under the gate every capture of another session would wait for all of them. Behind it a capture that commits to the Kernel waits for the writer, which one hand-over holds at a time. The retirement that named the artifacts has ended its lister; the lister of another deletion can run beside a hand-over and holds one of the two pooled readers while it waits for a page to be taken, and a hand-over that finds no reader within its wait ends the hand-overs as any that used up its whole wait. An artifact that the collector leaves, as under a live row of another session, a pin, which a current search projection keeps on each capture it took up, or a descriptor that a registered consumer has yet to pass or that no consumer is registered to pass, or whose hand-over never came, as behind one that used up its whole wait, is asked for again by the maintenance pass and stays for as long as the collector keeps it; a repeated deletion does not hand it over again. A hand-over that fails is logged, changes no answer, and may have removed the file already.
pub(crate) fn hand_over(store: &KernelStore, artifacts: &HashSet<String>) {
    let (mut left, mut failed) = (artifacts.len(), 0);
    for digest in artifacts {
        let until = Instant::now() + PREVIEW_WAIT;
        let handed = store.reclaim_artifact(digest, crate::now_ms(), until);
        left -= 1;
        failed += usize::from(handed.is_err());
        // A hand-over that took the whole wait met a busy writer or a lock which another process holds. Each further one would wait anew, and the deletion's answer with it.
        if Instant::now() >= until {
            left += usize::from(handed == Ok(false));
            break;
        }
    }
    if failed + left > 0 {
        reportln!(
            "daemon: source capture session delete: hand-overs failed ({failed}), not made ({left})"
        );
    }
}

/// Retires the live `messages` and `raw_tool_spans` descriptors of `session` in at most `pages` pages of at most `page_rows` descriptors, and in each page's commit the evidence its descriptors name that no live row cites ([`retire_page`]). Behind them it retires, in pages that `pages` does not count, the uncited captures whose descriptors ended earlier. The artifacts that the pages name join `artifacts`, those of a page whose commit failed too, and the caller hands them to the collector once it has let go of the capture commit gate ([`hand_over`]). Returns `true` once the inventory has passed both classes and no such uncited capture is left, and `false` when the page bound ends first. The inventory makes one keyset pass over each class; each snapshot lists up to [`SESSION_INVENTORY_PAGES`] pages and the next snapshot resumes where it stopped. A scoped thread lists while this thread commits: full pages leave as soon as they are listed, each class's descriptors in creation order, so commits of one class overlap the listing of the next. Creation order keeps one page's writes on neighbouring registry and observation rows. The caller holds the capture commit gate, which serializes capture publication with retirement, so the one pass lists every descriptor the session holds. Each page is one commit, and `ahead` runs ahead of each. A retry starts a fresh pass. The session and the page's sorted object ids determine the page's receipt key ([`session_page_intent`]), and for a page of captures without a live descriptor their evidence object ids and the tip it was read at; a replayed receipt means the inventory listed rows a committed page retired, which is [`KernelError::Conflict`]. The maintenance expiry sweep can retire listed rows first, and the page then retires the remaining rows. Evidence that a live row outside the session cites stays live and readable, and a later deletion retires it once that citation has ended.
///
/// # Errors
///
/// Returns the first error of `ahead` or of a commit, or else the first inventory error; pages committed before it stay retired. A listing thread that the system does not start is [`KernelError::Io`], with nothing retired.
pub(crate) fn retire_session_pages<E: From<KernelError>>(
    store: &KernelStore,
    session: CapturedSession<'_>,
    page_rows: std::num::NonZeroUsize,
    pages: usize,
    artifacts: &mut HashSet<String>,
    ahead: &mut dyn FnMut() -> Result<(), E>,
) -> Result<bool, E> {
    let listed = std::thread::scope(|scope| {
        let (sender, receiver) =
            std::sync::mpsc::sync_channel::<SessionPage>(SESSION_INVENTORY_PAGES);
        let lister = std::thread::Builder::new()
            .spawn_scoped(scope, move || {
                list_session_pages(store, session, page_rows, pages, &sender)
            })
            .map_err(|_| KernelError::Io)?;
        for (created, evidence) in receiver {
            let mut page = created.clone();
            page.sort_unstable();
            let intent = session_page_intent(session, &page);
            ahead()?;
            retire_page(store, intent, &created, &evidence, artifacts)?;
        }
        lister
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            .map_err(E::from)
    })?;
    if !listed {
        return Ok(false);
    }
    let session_fields = [session.project_id, session.harness, session.session_id];
    loop {
        let (tip, left) = store.preview(Instant::now() + PREVIEW_WAIT, |preview| {
            preview.captures_without_live_descriptor(&session_fields, page_rows)
        })?;
        if left.is_empty() {
            return Ok(true);
        }
        // Evidence that a row came to cite ahead of the commit stays, and a later page can name it again: the tip keeps their receipts apart.
        let mut page: Vec<String> = left.iter().map(|(id, _)| id.clone()).collect();
        page.push(format!("@{tip}"));
        let intent = session_page_intent(session, &page);
        ahead()?;
        retire_page(store, intent, &[], &left, artifacts)?;
        if left.len() < page_rows.get() {
            return Ok(true);
        }
    }
}

/// Commits one page of a session's retirement: the live ones of `descriptors`, then each of `evidence` that no live row cites. The page's artifacts join `artifacts` first: a commit that failed can be durable, and a live row keeps the artifact of one that is not.
fn retire_page(
    store: &KernelStore,
    intent: CommitIntent,
    descriptors: &[String],
    evidence: &[(String, String)],
    artifacts: &mut HashSet<String>,
) -> Result<(), KernelError> {
    artifacts.extend(evidence.iter().map(|(_, digest)| digest.clone()));
    let receipt = store.commit(intent, |envelope| {
        retire_descriptors(envelope, descriptors)?;
        retire_uncited_evidence(envelope, evidence.iter().map(|(id, _)| id))?;
        Ok(String::new())
    })?;
    if receipt.replayed {
        return Err(KernelError::Conflict);
    }
    Ok(())
}

/// Lists `session`'s pages for [`retire_session_pages`] into `out`, at most `pages` of them, and returns whether the inventory passed both classes. Stops once the committing side has gone.
fn list_session_pages(
    store: &KernelStore,
    session: CapturedSession<'_>,
    page_rows: std::num::NonZeroUsize,
    pages: usize,
    out: &std::sync::mpsc::SyncSender<SessionPage>,
) -> Result<bool, KernelError> {
    let mut cursor = InventoryCursor::default();
    let mut remaining = pages;
    while remaining > 0 {
        let snapshot_pages = remaining.min(SESSION_INVENTORY_PAGES);
        let (_, listed) = store.preview(Instant::now() + PREVIEW_WAIT, |preview| {
            // A repeat that finds no page left confirms the retirements of the attempts before it.
            preview.record_acknowledged_tip()?;
            let mut cursor = cursor.clone();
            let mut left = snapshot_pages;
            let mut pending: Vec<(i64, String, (String, String))> = Vec::new();
            let send = |chunk: &[(i64, String, (String, String))]| {
                let rows = chunk.iter().cloned();
                out.send(rows.map(|(_, id, evidence)| (id, evidence)).unzip())
                    .is_ok()
            };
            while let (Some(&class), Some(room)) = (
                SESSION_CLASSES.get(cursor.class),
                std::num::NonZeroUsize::new(
                    left.saturating_mul(page_rows.get())
                        .saturating_sub(pending.len()),
                ),
            ) {
                let found = preview.live_source_descriptors_with(
                    class,
                    "session_id",
                    &[session.session_id],
                    cursor.after.as_deref(),
                    room,
                )?;
                let mut batch = found
                    .rows
                    .iter()
                    .filter(|row| {
                        crate::git_reconcile::identity_field(row, "project_id")
                            == Some(session.project_id)
                            && crate::git_reconcile::identity_field(row, "harness")
                                == Some(session.harness)
                    })
                    .map(|row| {
                        let (_, evidence) = preview
                            .source_descriptor_evidence(&row.object_id)?
                            .ok_or(KernelError::CorruptCanonicalRow)?;
                        let evidence = (evidence, row.detail.artifact_digest.clone());
                        Ok((row.created_commit_seq, row.object_id.clone(), evidence))
                    })
                    .collect::<Result<Vec<_>, KernelError>>()?;
                batch.sort_unstable();
                pending.extend(batch);
                while pending.len() >= page_rows.get() {
                    if !send(&pending[..page_rows.get()]) {
                        return Ok(None);
                    }
                    pending.drain(..page_rows.get());
                    left -= 1;
                }
                cursor = match found.next {
                    Some(next) => InventoryCursor {
                        class: cursor.class,
                        after: Some(next),
                    },
                    None => InventoryCursor {
                        class: cursor.class + 1,
                        after: None,
                    },
                };
            }
            if !pending.is_empty() {
                if !send(&pending) {
                    return Ok(None);
                }
                left -= 1;
            }
            Ok(Some((cursor, snapshot_pages - left)))
        })?;
        let Some((next, listed_pages)) = listed else {
            return Ok(false);
        };
        if next.class == SESSION_CLASSES.len() {
            return Ok(true);
        }
        remaining -= listed_pages;
        cursor = next;
    }
    Ok(false)
}

/// The receipt of one session-retirement page: keyed and fingerprinted by the format tag, the session's identity fields, and `page`: the sorted object ids of its descriptors or, for captures without a live descriptor, their evidence ids as listed and the tip they were read at.
pub(crate) fn session_page_intent(session: CapturedSession<'_>, page: &[String]) -> CommitIntent {
    let mut bytes = Vec::new();
    for part in [
        SESSION_RETIREMENT_FORMAT,
        session.project_id,
        session.harness,
        session.session_id,
    ]
    .into_iter()
    .chain(page.iter().map(String::as_str))
    {
        bytes.extend_from_slice(&(part.len() as u64).to_be_bytes());
        bytes.extend_from_slice(part.as_bytes());
    }
    let digest = kernel::source_identity::identity_digest(&bytes);
    CommitIntent {
        producer: PRODUCER.to_owned(),
        operation_key: format!("{SESSION_RETIRE}:{digest}"),
        request_digest: digest,
        actor: session.harness.to_owned(),
        cause: "session deleted".to_owned(),
    }
}

const SESSION_CLASSES: [OccurrenceClass; 2] =
    [OccurrenceClass::Messages, OccurrenceClass::RawToolSpans];

/// Where a session's inventory resumes: in `SESSION_CLASSES[class]` past the object id `after`. A `class` past the last one marks the inventory complete.
#[derive(Debug, Clone, Default)]
struct InventoryCursor {
    class: usize,
    after: Option<String>,
}

struct DocumentPlan {
    /// The history that the plan's rows were read in.
    history: CommitReadIncarnation,
    /// Each read's step under the project's repository identity, in read order.
    steps: Vec<DocumentStep>,
    /// The live rows of the inventoried paths under another repository identity, which retire before any step runs.
    stale: Vec<String>,
    /// The `swept_paths` keys of the inventoried paths, recorded once every stale row has retired.
    swept: Vec<String>,
}

/// What capture does with one configured document.
enum DocumentStep {
    Publish(SourceUnit),
    Retire(String),
    Skip(Count),
}

impl DocumentStep {
    /// Whether the read decides the path's current lineage: text to publish or unchanged, or a verified missing file. Only such a path moves off every other repository identity; a read that decides nothing keeps the row the path has.
    fn settles_lineage(&self) -> bool {
        matches!(
            self,
            Self::Publish(_)
                | Self::Retire(_)
                | Self::Skip(Count::DocumentsUnchanged | Count::DocumentsMissing)
        )
    }
}

/// Runs a test hook with its mutex released, so the hook can take the capture's own locks.
#[cfg(test)]
pub(crate) fn run_hook(slot: &Mutex<Option<Arc<dyn Fn() + Send + Sync>>>) {
    let hook = slot.lock().expect("capture hook mutex").clone();
    if let Some(hook) = hook {
        hook();
    }
}

/// The lineage of a document identity. A lineage names the identity, the class, and the representation, never the revision, so any revision encodes it.
fn document_lineage(identity: &[(&'static str, String)]) -> Result<String, KernelError> {
    let identity: Vec<(&str, &str)> = identity
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    kernel::source_identity::encode_preserving_span(&kernel::source_identity::Occurrence {
        class: OccurrenceClass::RepositoryDocuments.code(),
        identity: &identity,
        revision: "1",
        representation: Representation::Text.as_str(),
        span: None,
    })
    .map(|encoded| encoded.lineage_id)
    .map_err(|_| KernelError::InvalidInput)
}

/// Where a walk of [`SourceCapture::end_unlisted`] stands.
struct UnlistedWalk {
    /// The user's list that the walk goes by.
    listed: Vec<DocumentPath>,
    /// The store's history and tip at the walk's start.
    from: CommitReadTarget,
    /// The object id to go on behind, and `None` once the walk has reached its end.
    after: Option<String>,
}

/// Live document rows one page of [`document_rows`] or of [`SourceCapture::end_unlisted`] reads.
const DOCUMENT_PAGE_ROWS: std::num::NonZeroUsize = std::num::NonZeroUsize::new(256).unwrap();
/// The cause of a retirement by the list, by a composing pass and by the maintenance pass.
const LEFT_THE_LIST: &str = "repository document left the list";
/// How long one [`SourceCapture::end_unlisted`] reads and retires. What it leaves is for the next one. The one of a test build is no limit that a loaded machine reaches.
const UNLISTED_BUDGET: Duration = Duration::from_secs(if cfg!(test) { 600 } else { 10 });
/// How long one end of it waits for the store's writer behind its look at the list.
const WRITER_WAIT: Duration = Duration::from_millis(if cfg!(test) { 2_000 } else { 250 });

/// The live capture-domain document rows of `project_id` at a path in `paths` whose `repository_id` differs from `repository_id`: lineages an earlier identity of the same checkout left live.
fn stale_documents(
    preview: &kernel::Envelope<'_>,
    project_id: &str,
    repository_id: &str,
    paths: &[&str],
) -> Result<Vec<String>, KernelError> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    document_rows(preview, project_id, |repository, path| {
        repository != Some(repository_id) && paths.contains(&path)
    })
}

/// The live capture-domain document rows of `project_id` that `selects` takes by their `repository_id` and their `relative_path`.
fn document_rows(
    preview: &kernel::Envelope<'_>,
    project_id: &str,
    selects: impl Fn(Option<&str>, &str) -> bool,
) -> Result<Vec<String>, KernelError> {
    let mut selected = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = preview.live_source_descriptors_with(
            OccurrenceClass::RepositoryDocuments,
            "project_id",
            &[project_id],
            after.as_deref(),
            DOCUMENT_PAGE_ROWS,
        )?;
        selected.extend(
            page.rows
                .iter()
                .filter(|row| {
                    let field = |name| crate::git_reconcile::identity_field(row, name);
                    row.domain_id == CAPTURE_DOMAIN_ID
                        && field("relative_path")
                            .is_some_and(|path| selects(field("repository_id"), path))
                })
                .map(|row| row.object_id.clone()),
        );
        match page.next {
            Some(next) => after = Some(next),
            None => return Ok(selected),
        }
    }
}

fn kernel_end(error: KernelError) -> Count {
    match error {
        KernelError::Deadline => Count::Deadline,
        _ => Count::KernelError,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every log line is built from a fixed stage, a closed reason, and a count, so no input byte can reach it.
    #[test]
    fn log_lines_carry_only_fixed_codes_and_counts() {
        for reason in Count::ALL {
            let line = log_line("handoff refused", reason, 1);
            assert!(
                line.bytes().all(|byte| byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || b" :_()".contains(&byte)),
                "{line}"
            );
        }
    }

    /// The restart simulation forgets every per-process record, so the next job of a project replays its scope commit as a restarted daemon would.
    #[test]
    fn forgetting_the_memo_for_a_test_forgets_the_scope_record_too() {
        let capture = SourceCapture::default();
        capture
            .ensured_scopes()
            .insert("incarnation\u{1f}project".to_owned());
        capture.forget_memo_for_test();
        assert!(capture.ensured_scopes().is_empty());
    }

    #[test]
    fn the_memo_stays_within_its_byte_budget_and_keeps_the_first_deferral() {
        let mut memo = Memo::default();
        memo.record("k".into(), "d".into(), Disposition::Pending { since_ms: 5 });
        memo.record("k".into(), "d".into(), Disposition::Pending { since_ms: 9 });
        assert_eq!(memo.oldest_pending_since(), Some(5));
        memo.record("k".into(), "d".into(), Disposition::Published);
        assert_eq!(memo.oldest_pending_since(), None);
        for index in 0..100_000 {
            memo.record(
                format!("key-{index:064}"),
                "d".repeat(64),
                Disposition::Published,
            );
        }
        assert!(memo.bytes <= MEMO_BUDGET_BYTES);
        assert_eq!(
            memo.bytes,
            memo.entries
                .iter()
                .map(|(key, entry)| Memo::entry_bytes(key, &entry.digest))
                .sum::<usize>()
        );
        assert!(memo.get("k").is_none(), "the oldest entries were evicted");
    }

    #[test]
    fn a_settled_report_counts_the_job_that_released_the_slot() {
        let capture = Arc::new(SourceCapture::default());
        let job = Arc::clone(&capture.slot).try_acquire_owned().unwrap();
        let memo = capture.memo();
        let reader = {
            let capture = Arc::clone(&capture);
            std::thread::spawn(move || capture.settled_report(false, 0))
        };
        std::thread::sleep(Duration::from_millis(200));
        capture.counters.add(Count::UnitsPublished, 1);
        drop(job);
        drop(memo);
        let (report, idle) = reader.join().unwrap();
        if idle {
            assert_eq!(
                report["units_published"],
                json!(1),
                "an idle report missed the count of the job that released the slot while `report` waited on the memo lock"
            );
        }
    }
}
