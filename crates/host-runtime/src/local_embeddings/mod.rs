//! LocalEmbeddings is an optional, certified CPU-only local embedding component behind the `local_embeddings/management_surface` target.
//!
//! Missing configuration, invalid bundles, incompatible ONNX Runtime, and failed certification disable only LocalEmbeddings.
//! Artifact faults keep LocalEmbeddings's catalog identity published, make binds reject with `artifact_invalid`, and make internal health report degraded.
//! Panics and invariant violations mark the lane failing; the composite reports that state as host health.
//! A configured lane is idle until [`LocalEmbeddingsComponent::require`] or a bind asks for it; the first of them begins the one load.
//!
//! Jobs are process-local and ephemeral; route loss cancels only response delivery.
//! Every started native inference call remains owned by the component's incarnation tracker until the component stops.
//! Shutdown drains the incarnation tracker before release.

pub mod bundle;
pub mod embed_tokens;
pub mod inference;
pub mod jobs;
pub mod preflight;
pub mod protocol;
mod scheduler;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::TryAcquireError;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tokio_util::task::task_tracker::TaskTrackerToken;

use crate::composite::{CompositeComponent, SecondaryComponent};
use crate::handler::{
    BindOutcome, HealthReport, HealthStatus, InitError, ManifestSnapshot, RequestCtx,
    RequestOutcome, RouteHandle, RouteIdentity,
};
pub use embed_tokens::EmbedTokens;
use inference::{Backend, InferenceError, OrtIdentity};
use jobs::{AdmitOutcome, JobTable};
pub use jobs::{PollOutcome, ResultLease, ResultPage, failure_is_permanent};
pub use preflight::{
    AdmittedInput, DenseUnavailable, EmbeddingIdentity, EmbeddingInputLimits, InferenceFailureKind,
    LaneUnavailableState,
};
use protocol::{Request, RequestError};

pub const LOCAL_EMBEDDINGS_MODULE_ID: &str = "local_embeddings";

/// Only trusted startup configuration sets LocalEmbeddings's finite lane capacities.
/// Requests cannot select `LocalEmbeddingsLimits`; only trusted startup configuration provides them.
#[derive(Debug, Clone)]
pub struct LocalEmbeddingsLimits {
    /// `max_waiting_queries` limits queries waiting behind the one running query.
    /// When `max_waiting_queries` is zero, one query may run and every concurrent query is rejected immediately.
    pub max_waiting_queries: usize,
    pub max_queued_jobs: usize,
    pub max_queued_request_bytes: u64,
    pub max_retained_jobs: usize,
    /// `retained_resident_bytes` includes local-input capacity plus this retained-result cap.
    /// `HostLimits::max_resident_bytes` must fund that sum above the runtime floor.
    pub max_retained_result_bytes: u64,
    pub max_batch_items: usize,
    pub max_batch_text_bytes: usize,
    pub max_text_bytes: usize,
    pub max_page_vectors: usize,
    pub max_page_encoded_bytes: usize,
    pub retention: std::time::Duration,
    pub retry_after_ms: u64,
    pub query_retry_after_ms: u64,
}

impl LocalEmbeddingsLimits {
    /// `per_waiter_charge_bound` bounds resident memory retained by one admitted query while it waits for or uses the CPU lane.
    /// JSON decoding can retain twice the decoded text length as `String` capacity.
    /// The handler retains response scratch until it encodes the terminal response.
    /// A completed query keeps its returned vector (at most `MAX_DIMS` components) while its permit is held, so the bound covers one maximal vector too.
    pub fn per_waiter_charge_bound(&self) -> Option<u64> {
        u64::try_from(self.max_text_bytes)
            .ok()?
            .checked_mul(2)?
            .checked_add(RESPONSE_SCRATCH_BYTES as u64)?
            .checked_add(bundle::MAX_DIMS.checked_mul(std::mem::size_of::<f32>() as u64)?)
    }

    /// `query_admission_permits` returns permits for one running query plus every allowed waiter.
    /// `query_admission_permits` is the single derivation of the permit rule.
    pub(crate) fn query_admission_permits(&self) -> Option<usize> {
        self.max_waiting_queries
            .checked_add(1)
            .filter(|permits| *permits <= tokio::sync::Semaphore::MAX_PERMITS)
    }

    /// A job holds at most `max_batch_items` items, so no page can hold more.
    /// The pager places at least one item in every page.
    /// `page_item_bound` is shared by runtime page reservation and startup validation.
    /// Sharing `page_item_bound` keeps startup validation aligned with runtime page reservation.
    pub(crate) fn page_item_bound(&self) -> usize {
        self.max_page_vectors
            .max(1)
            .min(self.max_batch_items.max(1))
    }
}

/// Queries that wait for the inference slot behind the native call it runs in the shipped lane (#825 D26); a fifth is busy at once.
pub const SHIPPED_MAX_WAITING_QUERIES: usize = 4;

impl LocalEmbeddingsLimits {
    /// The limits the daemon's lane serves with: one text per inference call, as backfill admits
    /// single-item jobs and a query carries one text, and [`SHIPPED_MAX_WAITING_QUERIES`] waiting queries.
    /// One row keeps certification and every admitted batch at the single window the bundle certifies.
    pub fn shipped_lane() -> Self {
        Self {
            max_batch_items: 1,
            max_waiting_queries: SHIPPED_MAX_WAITING_QUERIES,
            ..Self::default()
        }
    }
}

impl Default for LocalEmbeddingsLimits {
    fn default() -> Self {
        let max_batch_items = 64;
        Self {
            max_waiting_queries: 0,
            max_queued_jobs: 64,
            max_queued_request_bytes: 64 * 1024 * 1024,
            max_retained_jobs: 64,
            max_retained_result_bytes: 64 * 1024 * 1024,
            max_batch_items,
            max_batch_text_bytes: 8 * 1024 * 1024,
            max_text_bytes: 1024 * 1024,
            max_page_vectors: 16,
            max_page_encoded_bytes: 2 * 1024 * 1024,
            retention: std::time::Duration::from_secs(15 * 60),
            retry_after_ms: 50,
            query_retry_after_ms: 50,
        }
    }
}

/// A component-level failure omits LocalEmbeddings from the deployment.
#[derive(Debug, Clone)]
pub struct LocalEmbeddingsConfig {
    pub bundle_dir: PathBuf,
    /// The configured digest covers `bundle_dir/manifest.json`.
    /// The daemon supplies the selected generation's digest.
    /// The selected generation's digest binds every bundle artifact to the generation where it was staged.
    /// Hermetic fixtures without a generation root supply `None`.
    pub bundle_manifest_sha256: Option<String>,
    pub ort_library: PathBuf,
    pub ort_library_sha256: String,
    pub limits: LocalEmbeddingsLimits,
}

/// The verified manifest pins the catalog-facing lane identity.
#[derive(Debug, Clone)]
pub struct LaneInfo {
    pub model: String,
    pub fingerprint: String,
    pub table_epoch: u64,
    pub dims: usize,
    pub execution_provider: &'static str,
    /// Inference truncates tokens at `max_tokens`.
    /// Clients must chunk at `max_tokens` rather than a hardcoded limit.
    pub max_tokens: u32,
    /// `max_text_bytes` limits the UTF-8 bytes in one query or batch item.
    /// Clients must enforce `max_tokens` and `max_text_bytes` because token count has no fixed UTF-8 byte ratio.
    pub max_text_bytes: usize,
    pub provenance: serde_json::Value,
    pub recommended_rows: u32,
    pub recommended_token_budget: u32,
}

impl LaneInfo {
    fn from_bundle(bundle: &bundle::VerifiedBundle) -> Self {
        let manifest = &bundle.manifest;
        Self {
            model: manifest.model.clone(),
            fingerprint: manifest.fingerprint.clone(),
            table_epoch: manifest.table_epoch,
            dims: manifest.dims as usize,
            execution_provider: "cpu",
            // The manifest schema limits `max_tokens` to 1_048_576.
            // Casting `manifest.max_tokens` to `u32` is lossless.
            max_tokens: manifest.max_tokens as u32,
            max_text_bytes: bundle.max_text_bytes,
            provenance: manifest.provenance.clone(),
            recommended_rows: manifest.recommended_batch.rows,
            recommended_token_budget: manifest.recommended_batch.token_budget,
        }
    }
}

/// Tests can substitute an `EmbeddingEngine` implementation.
pub trait EmbeddingEngine: Send + Sync + 'static {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError>;

    /// The full token count of `text` under the engine's own tokenizer, with nothing truncated and no padding.
    fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError>;
}

impl EmbeddingEngine for Backend {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
        Backend::embed(self, texts)
    }

    fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
        Backend::untruncated_token_len(self, text)
    }
}

struct ReadyLane {
    backend: Arc<dyn EmbeddingEngine>,
    lane: LaneInfo,
    /// Caching one `models.list` body per lane keeps its serialization off the request path, where no reservation covers it.
    models_list: Vec<u8>,
}

impl ReadyLane {
    fn new(backend: Arc<dyn EmbeddingEngine>, lane: LaneInfo) -> Self {
        let models_list = protocol::models_list_body(&lane);
        Self {
            backend,
            lane,
            models_list,
        }
    }
}

#[derive(Debug, Clone)]
pub enum LocalEmbeddingsStatus {
    Ready(LaneInfo),
    /// Configured, and nothing has asked for the lane, so its load has not begun.
    Idle,
    Starting,
    Disabled {
        reason: String,
    },
    Failing {
        reason: String,
    },
}

enum LaneState {
    /// `initialize` has not seen the lane yet.
    Uninitialized,
    Idle,
    Starting,
    Disabled {
        reason: String,
    },
    Ready(Arc<ReadyLane>),
    Failing {
        reason: String,
    },
    /// Late count failures may escalate runtime disablement, but cannot replace completed shutdown.
    ShutDown,
}

/// Ties load failures to their generation's stamp, including after a full startup check.
pub struct GenerationLoadCheck {
    pub generation: String,
    /// Outer file pin needed at load time only when startup deferred the model's hash.
    pub deferred_model: Option<crate::generation::ManifestFile>,
    pub store: crate::generation::GenerationStore,
}

struct LocalEmbeddingsInner {
    config: Option<LocalEmbeddingsConfig>,
    generation_check: Option<GenerationLoadCheck>,
    limits: LocalEmbeddingsLimits,
    state: Mutex<LaneState>,
    jobs: JobTable,
    /// In-process submissions have no request scratch charge, so they reserve their retained inputs here before allocation.
    local_inputs: crate::wire::ByteBudget,
    /// The one native inference slot: every native call, query or background text, runs under one of its grants.
    scheduler: Arc<scheduler::Scheduler>,
    /// One running query plus at most `max_waiting_queries` waiters may use the serialized CPU lane.
    /// Admission is a non-blocking count: it decides whether a query may wait, not where it enters the queue.
    /// Batch work is bounded separately by the job table.
    query_admission: Arc<tokio::sync::Semaphore>,
    /// The component owns every started native call through shutdown.
    tracker: TaskTracker,
    /// Shutdown cancels queued work and closes admission.
    closing: CancellationToken,
}

impl LocalEmbeddingsInner {
    /// A poisoned lock still yields the lane state, so a panicking holder cannot make every later caller panic.
    fn lock_state(&self) -> MutexGuard<'_, LaneState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A load that has begun. It settles the lane when it is dropped, so a load that panics, or that its runtime never runs, leaves the lane failing and no lane starting for good.
struct BegunLoad {
    inner: Arc<LocalEmbeddingsInner>,
    answer: Option<Result<ReadyLane, InferenceError>>,
    /// Released behind the write of the state, which shutdown waits for.
    _tracked: TaskTrackerToken,
}

impl Drop for BegunLoad {
    fn drop(&mut self) {
        let answer = self.answer.take().unwrap_or_else(|| {
            let reason = "the lane's load ended abnormally".to_owned();
            Err(InferenceError::Invariant(reason))
        });
        *self.inner.lock_state() = lane_state_after_load(answer);
    }
}

type LoadSlot = Mutex<Option<BegunLoad>>;

fn take_load(slot: &LoadSlot) -> Option<BegunLoad> {
    slot.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// Clones share one lane: a shutdown or disablement through any clone is observed by all of them.
#[derive(Clone)]
pub struct LocalEmbeddingsComponent {
    inner: Arc<LocalEmbeddingsInner>,
}

impl LocalEmbeddingsComponent {
    pub fn new(config: Option<LocalEmbeddingsConfig>) -> Self {
        Self::with_generation_check(config, None)
    }

    pub fn with_generation_check(
        config: Option<LocalEmbeddingsConfig>,
        generation_check: Option<GenerationLoadCheck>,
    ) -> Self {
        let limits = config
            .as_ref()
            .map(|config| config.limits.clone())
            .unwrap_or_default();
        // Invalid configured limits make `initialize` return its typed error before bundle work begins.
        // Construction must not panic so `initialize` can return the typed limit-validation error.
        let query_admission_permits = limits.query_admission_permits().unwrap_or(1);
        let max_waiting_queries = limits.max_waiting_queries;
        Self {
            inner: Arc::new(LocalEmbeddingsInner {
                config,
                generation_check,
                jobs: JobTable::new(limits.clone()),
                local_inputs: crate::wire::ByteBudget::new(constructor_local_input_capacity(
                    &limits,
                )),
                limits,
                state: Mutex::new(LaneState::Uninitialized),
                scheduler: scheduler::Scheduler::new(max_waiting_queries),
                query_admission: Arc::new(tokio::sync::Semaphore::new(query_admission_permits)),
                tracker: TaskTracker::new(),
                closing: CancellationToken::new(),
            }),
        }
    }

    pub fn unsupported(reason: &'static str) -> Self {
        let limits = LocalEmbeddingsLimits::default();
        let query_admission_permits = limits.query_admission_permits().unwrap_or(1);
        let max_waiting_queries = limits.max_waiting_queries;
        Self {
            inner: Arc::new(LocalEmbeddingsInner {
                config: None,
                generation_check: None,
                jobs: JobTable::new(limits.clone()),
                local_inputs: crate::wire::ByteBudget::new(constructor_local_input_capacity(
                    &limits,
                )),
                limits,
                state: Mutex::new(LaneState::Disabled {
                    reason: reason.to_owned(),
                }),
                scheduler: scheduler::Scheduler::new(max_waiting_queries),
                query_admission: Arc::new(tokio::sync::Semaphore::new(query_admission_permits)),
                tracker: TaskTracker::new(),
                closing: CancellationToken::new(),
            }),
        }
    }

    /// The test constructor creates a component with an immediately ready lane.
    /// The test constructor uses the supplied engine without bundle loading or ORT.
    ///
    /// # Errors
    ///
    /// `ready_with_engine` returns `bundle::BundleError` when lane or serving-limit validation fails.
    /// It enforces the startup bounds used for loaded bundles.
    pub fn ready_with_engine(
        mut lane: LaneInfo,
        engine: Arc<dyn EmbeddingEngine>,
        limits: LocalEmbeddingsLimits,
    ) -> Result<Self, bundle::BundleError> {
        bundle::validate_lane_identity(&lane)?;
        bundle::validate_serving_limits(lane.dims, lane.recommended_rows as usize, &limits)?;
        // `validate_serving_limits` rejects permit-count overflow.
        // Validated limits always have a permit count.
        let query_admission_permits = limits
            .query_admission_permits()
            .expect("validate_serving_limits proves the permit count");
        let max_waiting_queries = limits.max_waiting_queries;
        let local_input_bytes = checked_local_input_capacity(&limits)
            .expect("validate_serving_limits proves the local input capacity");
        lane.max_text_bytes = limits.max_text_bytes;
        Ok(Self {
            inner: Arc::new(LocalEmbeddingsInner {
                config: None,
                generation_check: None,
                jobs: JobTable::new(limits.clone()),
                local_inputs: crate::wire::ByteBudget::new(local_input_bytes),
                limits,
                state: Mutex::new(LaneState::Ready(Arc::new(ReadyLane::new(engine, lane)))),
                scheduler: scheduler::Scheduler::new(max_waiting_queries),
                query_admission: Arc::new(tokio::sync::Semaphore::new(query_admission_permits)),
                tracker: TaskTracker::new(),
                closing: CancellationToken::new(),
            }),
        })
    }

    /// Queries waiting for the inference slot behind the running native call.
    #[cfg(any(test, feature = "test-support"))]
    pub fn waiting_queries_for_test(&self) -> usize {
        self.inner.scheduler.waiting().0
    }

    /// # Errors
    ///
    /// Returns `bundle::BundleError` when the replacement identity or serving limits are invalid.
    #[cfg(any(test, feature = "test-support"))]
    pub fn replace_ready_with_engine_for_test(
        &self,
        mut lane: LaneInfo,
        engine: Arc<dyn EmbeddingEngine>,
    ) -> Result<(), bundle::BundleError> {
        bundle::validate_lane_identity(&lane)?;
        bundle::validate_serving_limits(
            lane.dims,
            lane.recommended_rows as usize,
            &self.inner.limits,
        )?;
        lane.max_text_bytes = self.inner.limits.max_text_bytes;
        *self.inner.lock_state() = LaneState::Ready(Arc::new(ReadyLane::new(engine, lane)));
        Ok(())
    }

    pub fn status(&self) -> LocalEmbeddingsStatus {
        match &*self.inner.lock_state() {
            LaneState::Ready(lane) => LocalEmbeddingsStatus::Ready(lane.lane.clone()),
            LaneState::Uninitialized => LocalEmbeddingsStatus::Disabled {
                reason: NOT_INITIALIZED.to_owned(),
            },
            LaneState::Idle => LocalEmbeddingsStatus::Idle,
            LaneState::Starting => LocalEmbeddingsStatus::Starting,
            LaneState::Disabled { reason } => LocalEmbeddingsStatus::Disabled {
                reason: reason.clone(),
            },
            LaneState::Failing { reason } => LocalEmbeddingsStatus::Failing {
                reason: reason.clone(),
            },
            LaneState::ShutDown => LocalEmbeddingsStatus::Disabled {
                reason: SHUT_DOWN_REASON.to_owned(),
            },
        }
    }

    /// Begins the load of an idle lane and returns at once; a lane in any other state stays as it is. The load runs on the Tokio runtime of the calling thread. It is tracked, so shutdown joins it. An idle lane exists only behind `initialize`.
    pub fn require(&self) {
        if let Some(config) = self.inner.config.clone() {
            let inner = Arc::clone(&self.inner);
            self.begin_load(move || load_lane(&config, inner.generation_check.as_ref()));
        }
    }

    fn begin_load(
        &self,
        load: impl FnOnce() -> Result<ReadyLane, InferenceError> + Send + 'static,
    ) {
        // Taken ahead of the look at `closing`: a shutdown that begins behind that look finds the load among those it joins, and writes its own state last.
        let tracked = self.inner.tracker.token();
        {
            let mut state = self.inner.lock_state();
            if !matches!(&*state, LaneState::Idle) || self.inner.closing.is_cancelled() {
                return;
            }
            *state = LaneState::Starting;
        }
        let slot: Arc<LoadSlot> = Arc::new(Mutex::new(Some(BegunLoad {
            inner: Arc::clone(&self.inner),
            answer: None,
            _tracked: tracked,
        })));
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let job_slot = Arc::clone(&slot);
        let job = move || {
            let begun = take_load(&job_slot);
            if let Some(mut begun) = begun {
                begun.answer = Some(load());
            }
        };
        // Where no thread can start for the job, Tokio panics and keeps the job in its queue. The load is taken out of it, so that the lane settles here and a later thread finds nothing to run.
        if let Err(payload) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            drop(runtime.spawn_blocking(job));
        })) {
            crate::composite::discard_payload(payload);
            drop(take_load(&slot));
        }
    }

    /// Asks for the lane and waits until its load has settled.
    #[cfg(any(test, feature = "test-support"))]
    pub async fn load_for_test(&self) {
        self.require();
        while matches!(self.status(), LocalEmbeddingsStatus::Starting) {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
    }

    fn ready_lane(&self) -> Option<Arc<ReadyLane>> {
        match &*self.inner.lock_state() {
            LaneState::Ready(lane) => Some(Arc::clone(lane)),
            _ => None,
        }
    }

    /// Judges one text for embedding under the ready lane: bytes first, then the exact untruncated count from the lane's own tokenizer, then the window.
    /// The count runs outside the `cpu` permit, so a refused text never contends with inference.
    ///
    /// # Errors
    ///
    /// Returns [`DenseUnavailable`] naming the first check that failed; the text is never part of the reason.
    /// A count failure settles the lane by the same classes as inference: `Artifact` disables it and `Invariant` marks it failing, with fixed reasons because a count error message can echo the text.
    /// Counter panics are quarantined as invariant failures. Invariants escalate runtime disablement, but completed shutdown remains disabled.
    pub fn preflight_embedding<'t>(
        &self,
        limits: EmbeddingInputLimits,
        text: &'t str,
    ) -> Result<AdmittedInput<'t>, DenseUnavailable> {
        let lane = self.ready_or_unavailable()?;
        self.preflight_ready(&lane, limits, text)
    }

    /// Identity checking precedes input validation so a replacement's limits or tokenizer cannot misclassify the expected lane's input.
    /// Count failures settle the lane as in [`Self::preflight_embedding`].
    ///
    /// # Errors
    ///
    /// Returns [`DenseUnavailable::IdentityChanged`] when the ready lane differs from `expected`; otherwise returns the same refusals as [`Self::preflight_embedding`].
    pub fn preflight_embedding_for_lane<'t>(
        &self,
        expected: &LaneInfo,
        text: &'t str,
    ) -> Result<AdmittedInput<'t>, DenseUnavailable> {
        let lane = self.ready_or_unavailable()?;
        if !EmbeddingIdentity::of_lane(expected).matches(&lane.lane) {
            return Err(DenseUnavailable::IdentityChanged);
        }
        self.preflight_ready(&lane, EmbeddingInputLimits::of_lane(expected), text)
    }

    /// Both entry points validate and count against their captured lane, without reading a replacement between identity checking and counting.
    fn preflight_ready<'t>(
        &self,
        lane: &ReadyLane,
        limits: EmbeddingInputLimits,
        text: &'t str,
    ) -> Result<AdmittedInput<'t>, DenseUnavailable> {
        let admitted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            preflight::admit(&lane.lane, &*lane.backend, limits, text)
        }))
        .map_err(|payload| {
            crate::composite::discard_payload(payload);
            mark_failing(&self.inner, "token counting panicked".to_owned());
            DenseUnavailable::CountUnavailable(InferenceFailureKind::Invariant)
        })?;
        if let Err(DenseUnavailable::CountUnavailable(kind)) = &admitted {
            match kind {
                InferenceFailureKind::Artifact => mark_disabled(
                    &self.inner,
                    "token counting declared the artifact unusable".to_owned(),
                ),
                InferenceFailureKind::Invariant => {
                    mark_failing(&self.inner, "token counting failed an invariant".to_owned())
                }
                InferenceFailureKind::Input | InferenceFailureKind::Execution => {}
            }
        }
        admitted
    }

    /// Embeds one admitted text, byte for byte as admitted, under the lane it was admitted for.
    ///
    /// # Errors
    ///
    /// Returns [`DenseUnavailable::IdentityChanged`] when the serving lane is no longer the admitting one, [`DenseUnavailable::ByteOverflow`] when the admitted bytes exceed the serving lane's own cap, [`DenseUnavailable::LaneUnavailable`] when no lane serves, [`DenseUnavailable::LaneBusy`] when another call holds the lane's permit, and [`DenseUnavailable::Inference`] when inference refuses or fails.
    #[cfg(any(test, feature = "test-support"))]
    pub fn embed_admitted(
        &self,
        admitted: &AdmittedInput<'_>,
    ) -> Result<Vec<f32>, DenseUnavailable> {
        let lane = self.serving_lane_for(admitted)?;
        let mut vectors = self
            .run_inference(&lane, &[admitted.text()])
            .map_err(|refusal| match refusal {
                EmbedRefusal::Busy => DenseUnavailable::LaneBusy {
                    retry_after_ms: self.inner.limits.query_retry_after_ms,
                },
                EmbedRefusal::Inference(error) => DenseUnavailable::Inference((&error).into()),
            })?;
        // `check_engine_vectors` accepted exactly one vector for the one text.
        Ok(vectors.pop().expect("one vector for one admitted text"))
    }

    /// The serving lane, when it is the lane `admitted` was admitted for and its byte cap still covers the admitted bytes.
    fn serving_lane_for(
        &self,
        admitted: &AdmittedInput<'_>,
    ) -> Result<Arc<ReadyLane>, DenseUnavailable> {
        let lane = self.ready_or_unavailable()?;
        if !admitted.identity().matches(&lane.lane) {
            return Err(DenseUnavailable::IdentityChanged);
        }
        // The byte cap is host configuration, not part of the identity, so a lane serving the
        // same bundle under a narrower cap must re-judge the admitted bytes as its own.
        if admitted.bytes() > lane.lane.max_text_bytes {
            return Err(DenseUnavailable::ByteOverflow {
                bytes: admitted.bytes(),
                max_bytes: lane.lane.max_text_bytes,
            });
        }
        Ok(lane)
    }

    /// Embeds one admitted query text through the inference scheduler. The query waits asynchronously, ahead of background texts, behind at most `max_waiting_queries` other queries; past that it is refused at once as busy. At `deadline` the wait ends as busy and the waiter leaves the queue. A native call already started keeps its grant and admission permit until it returns, after this future is dropped. The worker's copy of the text is bounded by the admission permit it holds: `per_waiter_charge_bound` budgets each permit for a text of `max_text_bytes`.
    ///
    /// # Errors
    ///
    /// Returns what [`Self::preflight_embedding_for_lane`] judged plus [`DenseUnavailable::LaneBusy`] for a full queue or an expired wait, [`DenseUnavailable::LaneUnavailable`] during shutdown, and [`DenseUnavailable::Inference`] when inference refuses or fails.
    pub async fn embed_query(
        &self,
        admitted: &AdmittedInput<'_>,
        deadline: tokio::time::Instant,
    ) -> Result<Vec<f32>, DenseUnavailable> {
        let lane = self.serving_lane_for(admitted)?;
        let busy = DenseUnavailable::LaneBusy {
            retry_after_ms: self.inner.limits.query_retry_after_ms,
        };
        let shut_down = DenseUnavailable::LaneUnavailable {
            state: LaneUnavailableState::Disabled,
        };
        if self.inner.closing.is_cancelled() {
            return Err(shut_down);
        }
        let permit = match Arc::clone(&self.inner.query_admission).try_acquire_owned() {
            Ok(permit) => permit,
            Err(TryAcquireError::Closed) => return Err(shut_down),
            Err(TryAcquireError::NoPermits) => return Err(busy),
        };
        let rx = self.spawn_query_worker(lane, admitted.text().to_owned(), deadline, permit);
        let verdict = tokio::select! {
            biased;
            verdict = rx => verdict,
            () = tokio::time::sleep_until(deadline) => return Err(busy),
        };
        match verdict {
            Ok(Ok(mut vectors)) => Ok(vectors.pop().expect("one vector for one admitted text")),
            Ok(Err(QueryFault::QueueFull | QueryFault::Expired)) => Err(busy),
            Ok(Err(QueryFault::Cancelled)) | Err(_) => Err(shut_down),
            Ok(Err(QueryFault::Engine(error))) => Err(DenseUnavailable::Inference((&error).into())),
        }
    }

    /// The job table's incarnation nonce; every job identifier this component issues starts with it, so a persisted job identifier names the host that admitted it.
    pub fn host_incarnation(&self) -> &str {
        self.inner.jobs.incarnation()
    }

    /// Admits one preflighted text into the job table as a single-item batch keyed by `item_id`, under the lane it was admitted for.
    /// The canonical request key binds the item and text to the admitting model, fingerprint, and epoch. A retained job is reused only under that identity.
    /// Admission reserves the dedicated local-input budget instead of wire scratch. Admission requires a Tokio runtime context because it starts an inference worker.
    ///
    /// # Errors
    ///
    /// Returns [`DenseUnavailable::LaneUnavailable`] when no lane serves and [`DenseUnavailable::IdentityChanged`] when the serving lane is no longer the admitting one.
    pub fn submit_admitted(
        &self,
        admitted: &AdmittedInput<'_>,
        item_id: &str,
    ) -> Result<SubmitOutcome, DenseUnavailable> {
        let lane = self.ready_or_unavailable()?;
        if !admitted.identity().matches(&lane.lane) {
            return Err(DenseUnavailable::IdentityChanged);
        }
        let Some(charge_bound) = local_input_charge_bound(item_id, admitted.text()) else {
            return Ok(SubmitOutcome::Refused("unsupported_shape"));
        };
        let content_sha256 = protocol::sha256_hex(admitted.text().as_bytes());
        let key = local_key(&lane.lane, item_id, &content_sha256);
        let payload_digest =
            jobs::payload_digest(&key, std::iter::once((item_id, content_sha256.as_str())));
        if let Some(outcome) = self.inner.jobs.probe_retained(&key, payload_digest) {
            return Ok(match outcome {
                AdmitOutcome::Existing(descriptor) => SubmitOutcome::Queued {
                    job_id: descriptor.job_id,
                },
                AdmitOutcome::Conflict => SubmitOutcome::Refused("idempotency_conflict"),
                AdmitOutcome::Closed => SubmitOutcome::Closing,
                _ => unreachable!("retained probe returns only retained outcomes"),
            });
        }
        let Some(mut charge) = self.inner.local_inputs.try_charge(charge_bound) else {
            return Ok(SubmitOutcome::Full);
        };
        let item = local_item(item_id, admitted.text(), content_sha256);
        let input_bytes = jobs::job_input_bytes(&key, std::slice::from_ref(&item));
        if let Some(outcome) = local_input_charge_mismatch(input_bytes, charge.bytes()) {
            debug_assert!(
                input_bytes <= charge.bytes(),
                "local input charge mismatch: input_bytes={input_bytes}, charge_bytes={}, capacity={}",
                charge.bytes(),
                self.inner.local_inputs.capacity(),
            );
            return Ok(outcome);
        }
        charge.shrink_to(input_bytes);
        let dims = lane.lane.dims;
        // The worker stands ahead of the job. A runtime that has ended drops it at its spawn and starts no native work: the table is left as it is, so no submission meets a job that no worker will run, and the caller charges nothing.
        let Some(handoff) = self.spawn_batch_worker(lane) else {
            return Ok(SubmitOutcome::Closing);
        };
        Ok(
            match self
                .inner
                .jobs
                .admit_charged(key.clone(), &key, vec![item], dims, &mut charge)
            {
                AdmitOutcome::Existing(descriptor) => SubmitOutcome::Queued {
                    job_id: descriptor.job_id,
                },
                AdmitOutcome::Admitted { job_id, seq } => {
                    self.hand_over(handoff, seq);
                    SubmitOutcome::Queued { job_id }
                }
                // The submitted key is its own canonical key, so only a retained key with a different payload can mismatch.
                AdmitOutcome::Conflict | AdmitOutcome::KeyMismatch => {
                    SubmitOutcome::Refused("idempotency_conflict")
                }
                AdmitOutcome::Full => SubmitOutcome::Full,
                AdmitOutcome::ResultTooLarge => SubmitOutcome::Refused("unsupported_shape"),
                AdmitOutcome::Closed => SubmitOutcome::Closing,
            },
        )
    }

    /// Whether this component's job table still holds `job_id`: queued, running, retaining a result, or completed with a served result page still alive. A job identifier from another incarnation is never held. The answer does not refresh the job's retention rank.
    pub fn holds_job(&self, job_id: &str) -> bool {
        self.inner.jobs.retains(job_id)
    }

    /// The table's status word for `job_id` (`queued`, `running`, `ready`, `failed`), or `None` once the table no longer holds it. `queued` and `running` mean native work this component still owns.
    pub fn job_status(&self, job_id: &str) -> Option<&'static str> {
        self.inner.jobs.status(job_id)
    }

    /// `wait_for_job` blocks the calling thread until `job_id` is ready or failed, `until` passes, or the job leaves the table, whichever comes first. Call `wait_for_job` only from a thread that may block.
    pub fn wait_for_job(&self, job_id: &str, until: std::time::Instant) {
        self.inner.jobs.wait_settled(job_id, until);
    }

    /// Whether a result page served for `job_id` is still alive. The job's own retained result does not count; only a page a caller still holds does.
    pub fn holds_result_page(&self, job_id: &str) -> bool {
        self.inner.jobs.result_in_use(job_id)
    }

    /// Polls using the frozen admitting lane, item identity, and text, so a replacement lane cannot retrieve another lane's result.
    /// A single-item job returns its whole result in one page; the page's lease keeps the result bytes counted while the caller holds the vector.
    /// A job identifier from another incarnation or an evicted job polls as [`PollOutcome::Restarted`]; a failed lane still answers for the jobs it settled.
    pub fn poll_admitted(
        &self,
        lane: &LaneInfo,
        job_id: &str,
        item_id: &str,
        text: &str,
    ) -> PollOutcome {
        let content_sha256 = protocol::sha256_hex(text.as_bytes());
        let key = local_key(lane, item_id, &content_sha256);
        self.inner.jobs.poll(job_id, &key, None)
    }

    /// One lock acquisition answers both whether a lane serves and, if not, which state refuses.
    fn ready_or_unavailable(&self) -> Result<Arc<ReadyLane>, DenseUnavailable> {
        let state = match &*self.inner.lock_state() {
            LaneState::Ready(lane) => return Ok(Arc::clone(lane)),
            LaneState::Idle | LaneState::Starting => LaneUnavailableState::Starting,
            LaneState::Disabled { reason } if is_unsupported_reason(reason) => {
                LaneUnavailableState::Unsupported
            }
            LaneState::Uninitialized | LaneState::Disabled { .. } | LaneState::ShutDown => {
                LaneUnavailableState::Disabled
            }
            LaneState::Failing { .. } => LaneUnavailableState::Failing,
        };
        Err(DenseUnavailable::LaneUnavailable { state })
    }

    /// `embed_blocking` shares the lane's single `cpu` permit with routed queries and batch workers, so at most one native call runs at a time.
    /// A lane whose permit is held or closed reports `Artifact` without waiting, because a synchronous caller cannot park on the async semaphore.
    /// `Invariant` errors mark the lane failing before returning, so later callers cannot obtain vectors from a suspect backend.
    /// The lane is read under one lock acquisition so a load that settles meanwhile cannot change the state between the readiness check and the reason lookup.
    #[cfg(any(test, feature = "test-support"))]
    pub fn embed_blocking(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
        // The synchronous path admits only what a routed batch could: the same item count, per-text, and aggregate byte bounds the lane was validated and certified against.
        let limits = &self.inner.limits;
        if texts.is_empty() || texts.len() > limits.max_batch_items {
            return Err(InferenceError::Input(format!(
                "text count {} is outside 1..={}",
                texts.len(),
                limits.max_batch_items
            )));
        }
        let mut total_bytes = 0usize;
        for text in texts {
            if text.is_empty() || text.len() > limits.max_text_bytes {
                return Err(InferenceError::Input(format!(
                    "text length {} is outside 1..={}",
                    text.len(),
                    limits.max_text_bytes
                )));
            }
            total_bytes = total_bytes.saturating_add(text.len());
        }
        if total_bytes > limits.max_batch_text_bytes {
            return Err(InferenceError::Input(format!(
                "aggregate text {total_bytes} bytes exceeds {}",
                limits.max_batch_text_bytes
            )));
        }
        let lane = {
            let state = self.inner.lock_state();
            match &*state {
                LaneState::Ready(lane) => Arc::clone(lane),
                LaneState::Uninitialized => {
                    return Err(InferenceError::Artifact(NOT_INITIALIZED.to_owned()));
                }
                LaneState::Idle | LaneState::Starting => {
                    return Err(InferenceError::Artifact(STARTING_REASON.to_owned()));
                }
                LaneState::Disabled { reason } | LaneState::Failing { reason } => {
                    return Err(InferenceError::Artifact(reason.clone()));
                }
                LaneState::ShutDown => {
                    return Err(InferenceError::Artifact(SHUT_DOWN_REASON.to_owned()));
                }
            }
        };
        self.run_inference(&lane, texts)
            .map_err(|refusal| match refusal {
                EmbedRefusal::Busy => InferenceError::Artifact(BUSY_REASON.to_owned()),
                EmbedRefusal::Inference(error) => error,
            })
    }

    /// Runs one native call for `lane` under a grant taken without waiting, settling failures and panics into the lane state.
    #[cfg(any(test, feature = "test-support"))]
    fn run_inference(
        &self,
        lane: &ReadyLane,
        texts: &[&str],
    ) -> Result<Vec<Vec<f32>>, EmbedRefusal> {
        let _grant = self
            .inner
            .scheduler
            .try_acquire()
            .ok_or(EmbedRefusal::Busy)?;
        // A concurrent holder can mark the lane failing between the state read and this acquisition; the captured backend must not run after that transition.
        if let Some(reason) = lane_failure_reason(&self.inner) {
            return Err(InferenceError::Artifact(reason).into());
        }
        // A panicking backend is quarantined the same way the routed workers quarantine a panicked blocking task; the caller sees the same `Invariant` instead of an unwind that leaves the lane `Ready`.
        let joined =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| lane.backend.embed(texts)))
                .map_err(|_| PanickedBackend);
        settle_inference(&self.inner, lane.lane.dims, texts.len(), joined)
            .map_err(EmbedRefusal::Inference)
    }
}

/// Why one native call did not run to a vector: the permit was held, or inference itself refused or failed.
#[cfg(any(test, feature = "test-support"))]
enum EmbedRefusal {
    Busy,
    Inference(InferenceError),
}

#[cfg(any(test, feature = "test-support"))]
impl From<InferenceError> for EmbedRefusal {
    fn from(error: InferenceError) -> Self {
        Self::Inference(error)
    }
}

/// The reason is retained uncharged for the component lifetime and cloned into status and error paths, so it is bounded to the shared diagnostic cap.
/// A lane disabled at runtime by an artifact fault can still have workers in flight; an invariant failure or panic from one of them must surface as `Failing`, so both `Ready` and `Disabled` transition.
fn mark_failing(inner: &LocalEmbeddingsInner, mut reason: String) {
    protocol::bound_diagnostic(&mut reason);
    let mut state = inner.lock_state();
    if matches!(&*state, LaneState::Ready(_) | LaneState::Disabled { .. }) {
        *state = LaneState::Failing { reason };
    }
}

fn mark_disabled(inner: &LocalEmbeddingsInner, mut reason: String) {
    protocol::bound_diagnostic(&mut reason);
    let mut state = inner.lock_state();
    if matches!(&*state, LaneState::Ready(_)) {
        *state = LaneState::Disabled { reason };
    }
}

/// How the job table answered an in-process single-item admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubmitOutcome {
    /// The job is queued, running, or already complete; poll it with [`LocalEmbeddingsComponent::poll_admitted`].
    Queued { job_id: String },
    /// Admission or result capacity is exhausted; the same submission may succeed once the table drains.
    Full,
    /// The table refuses the item for good: `idempotency_conflict` when its key is retained with a different payload, `unsupported_shape` when its identity exceeds [`jobs::MAX_ITEM_ID_BYTES`] or its single result exceeds the retained-result byte limit.
    Refused(&'static str),
    /// The component is shutting down and admits nothing, or its runtime has ended and dropped the job's worker at its spawn. Either way no native work starts for this submission.
    Closing,
}

// Wire and in-process requests share a job table; the prefix keeps their idempotency namespaces separate.
fn local_key(lane: &LaneInfo, item_id: &str, content_sha256: &str) -> String {
    let canonical =
        protocol::canonical_request_key_parts(lane, std::iter::once((item_id, content_sha256)));
    protocol::sha256_hex(format!("local\u{1f}{canonical}").as_bytes())
}

fn local_item(item_id: &str, text: &str, content_sha256: String) -> jobs::BatchItem {
    jobs::BatchItem {
        id: exact_string(item_id),
        content_sha256,
        text: exact_string(text),
    }
}

fn exact_string(value: &str) -> String {
    let mut owned = String::with_capacity(value.len());
    owned.push_str(value);
    owned
}

fn local_input_charge_bound(item_id: &str, text: &str) -> Option<usize> {
    Some(jobs::job_input_bytes_for_shape(
        protocol::CANONICAL_REQUEST_KEY_BYTES,
        std::iter::once(jobs::InputShape::exact(item_id.len(), text.len())?),
    ))
}

fn local_input_charge_mismatch(input_bytes: usize, charge_bytes: usize) -> Option<SubmitOutcome> {
    (input_bytes > charge_bytes).then_some(SubmitOutcome::Refused("unsupported_shape"))
}

fn checked_local_input_capacity(limits: &LocalEmbeddingsLimits) -> Option<u64> {
    let max_permits = u64::try_from(tokio::sync::Semaphore::MAX_PERMITS).unwrap_or(u64::MAX);
    bundle::max_queued_input_bytes(limits)
        .and_then(|queued| {
            bundle::max_retained_input_bytes(limits)
                .and_then(|retained| queued.checked_add(retained))
        })
        .filter(|capacity| *capacity <= max_permits)
}

fn constructor_local_input_capacity(limits: &LocalEmbeddingsLimits) -> u64 {
    checked_local_input_capacity(limits).unwrap_or(0)
}

fn declared_local_input_capacity(limits: &LocalEmbeddingsLimits) -> u64 {
    checked_local_input_capacity(limits).unwrap_or(u64::MAX)
}

/// Captured `Arc<ReadyLane>` values can outlive a failing state transition, so callers must not run a captured backend after the transition.
fn lane_failure_reason(inner: &LocalEmbeddingsInner) -> Option<String> {
    match &*inner.lock_state() {
        LaneState::Ready(_) => None,
        LaneState::Uninitialized => Some(NOT_INITIALIZED.to_owned()),
        LaneState::Idle | LaneState::Starting => Some(STARTING_REASON.to_owned()),
        LaneState::Disabled { reason } | LaneState::Failing { reason } => Some(reason.clone()),
        LaneState::ShutDown => Some(SHUT_DOWN_REASON.to_owned()),
    }
}

/// `STARTING_REASON` provides a fixed reason until the load settles the lane.
const STARTING_REASON: &str = "the local_embeddings lane is still starting";

/// `BUSY_REASON` reports a `cpu` permit that a synchronous caller could not take without waiting.
#[cfg(any(test, feature = "test-support"))]
const BUSY_REASON: &str = "the local_embeddings lane is busy";

const SHUT_DOWN_REASON: &str = "the local_embeddings lane is shut down";

/// The reason of a lane that `initialize` has not seen.
const NOT_INITIALIZED: &str = "not initialized";

/// The disabled reason the host passes to `LocalEmbeddingsComponent::unsupported` on a platform with no lane and for a generation that ships none.
/// Both the `local_embeddings_state` health metric and `LaneUnavailableState` classify a disabled lane by this reason, so the two projections cannot disagree.
const UNSUPPORTED_REASON: &str = "local_embeddings_unsupported";

fn is_unsupported_reason(reason: &str) -> bool {
    reason == UNSUPPORTED_REASON
}

/// Engines supplied through `ready_with_engine` bypass `Backend`'s own output checks, so the served-vector contract is enforced here for every engine: one row per input text, each with `dims` finite unit-norm components. A violation quarantines the lane like any other invariant failure.
fn check_engine_vectors(
    inner: &LocalEmbeddingsInner,
    dims: usize,
    expected_rows: usize,
    vectors: &[Vec<f32>],
) -> Result<(), String> {
    let violation = if vectors.len() != expected_rows {
        Some(format!(
            "inference returned {} vectors for {expected_rows} texts",
            vectors.len()
        ))
    } else {
        vectors
            .iter()
            .find_map(|vector| inference::validate_unit_vector(dims, vector).err())
    };
    if let Some(reason) = violation {
        mark_failing(inner, reason.clone());
        return Err(reason);
    }
    Ok(())
}

/// A backend panic caught on the synchronous path; it settles like a panicked blocking task.
struct PanickedBackend;

impl From<tokio::task::JoinError> for PanickedBackend {
    fn from(_: tokio::task::JoinError) -> Self {
        Self
    }
}

/// A background grant, or `None` once shutdown has begun.
async fn background_grant(inner: &LocalEmbeddingsInner) -> Option<scheduler::Grant> {
    tokio::select! {
        biased;
        () = inner.closing.cancelled() => None,
        grant = inner.scheduler.acquire(scheduler::Class::Background) => grant.ok(),
    }
}

/// Embeds `items` in order, one text per background grant, so a waiting query takes the slot between texts; `first` is the grant for the first text. Each vector is checked under the grant that produced it; the first failure ends the batch, and shutdown ends it as a retryable execution failure.
async fn embed_texts_in_turn(
    inner: &LocalEmbeddingsInner,
    lane: &Arc<ReadyLane>,
    items: Vec<jobs::BatchItem>,
    first: scheduler::Grant,
) -> Result<Vec<Vec<f32>>, InferenceError> {
    let shutting_down = || InferenceError::Execution("the host is shutting down".to_owned());
    let mut vectors = Vec::with_capacity(items.len());
    let mut next = Some(first);
    for item in items {
        let _grant = match next.take() {
            Some(grant) => grant,
            None => background_grant(inner).await.ok_or_else(shutting_down)?,
        };
        if let Some(reason) = lane_failure_reason(inner) {
            return Err(InferenceError::Artifact(reason));
        }
        let lane_blocking = Arc::clone(lane);
        let joined =
            tokio::task::spawn_blocking(move || lane_blocking.backend.embed(&[item.text.as_str()]))
                .await;
        vectors.extend(settle_inference(inner, lane.lane.dims, 1, joined)?);
    }
    Ok(vectors)
}

/// `Invariant` failures and panicked backends mark the lane failing before any sink receives the error, preventing later callers from receiving vectors from a suspect backend.
fn settle_inference(
    inner: &LocalEmbeddingsInner,
    dims: usize,
    expected_rows: usize,
    joined: Result<Result<Vec<Vec<f32>>, InferenceError>, impl Into<PanickedBackend>>,
) -> Result<Vec<Vec<f32>>, InferenceError> {
    match joined {
        Ok(Ok(vectors)) => {
            check_engine_vectors(inner, dims, expected_rows, &vectors)
                .map_err(InferenceError::Invariant)?;
            // The state lock orders validated completion against concurrent count failures.
            match lane_failure_reason(inner) {
                Some(reason) => Err(InferenceError::Artifact(reason)),
                None => Ok(vectors),
            }
        }
        // Reasons are bounded once here so the retained state and the propagated error carry the same capped text; an oversized error would otherwise be downgraded to `internal_error` at the terminal.
        Ok(Err(InferenceError::Invariant(mut reason))) => {
            protocol::bound_diagnostic(&mut reason);
            mark_failing(inner, reason.clone());
            Err(InferenceError::Invariant(reason))
        }
        // A runtime artifact fault means the backend declared its artifact unusable, so the lane is disabled rather than left serving it.
        Ok(Err(InferenceError::Artifact(mut reason))) => {
            protocol::bound_diagnostic(&mut reason);
            mark_disabled(inner, reason.clone());
            Err(InferenceError::Artifact(reason))
        }
        Ok(Err(InferenceError::Input(mut reason))) => {
            protocol::bound_diagnostic(&mut reason);
            Err(InferenceError::Input(reason))
        }
        Ok(Err(InferenceError::Execution(mut reason))) => {
            protocol::bound_diagnostic(&mut reason);
            Err(InferenceError::Execution(reason))
        }
        Err(_panicked) => {
            let reason = "inference task panicked".to_owned();
            mark_failing(inner, reason.clone());
            Err(InferenceError::Invariant(reason))
        }
    }
}

/// A distinct error wrapper prevents an engine from spoofing cancellation or expiry.
enum QueryFault {
    Cancelled,
    /// `max_waiting_queries` queries already waited for the inference slot.
    QueueFull,
    /// The deadline passed before the worker held the CPU permit, so no engine call was made.
    Expired,
    Engine(InferenceError),
}

/// The drop guard fails a batch job unless its worker disarms it, preventing a worker that unwinds, or that ends with its runtime before its first poll, from leaving the job queued or running with its charge held and its waiters asleep.
struct AbandonGuard {
    inner: Arc<LocalEmbeddingsInner>,
    seq: u64,
    armed: bool,
}

impl Drop for AbandonGuard {
    fn drop(&mut self) {
        if self.armed {
            // A worker that exits without publication reports a host task failure and leaves the lane serving.
            self.inner.jobs.publish_failed(
                self.seq,
                "internal_error".to_owned(),
                "batch worker exited before publication".to_owned(),
            );
        }
    }
}

const RESPONSE_SCRATCH_BYTES: usize = 256;

/// After `shrink_to(owned)`, the resident charge must contain `owned`; a smaller charge undercharges the request because `split_or_take` can return less than requested.
/// `shrink_covered` asserts in debug builds and returns `internal_error` in release builds when `charge.bytes() < owned`.
fn shrink_covered(
    charge: &mut crate::wire::ByteCharge,
    owned: usize,
) -> Result<(), RequestOutcome> {
    charge.shrink_to(owned);
    if charge.bytes() < owned {
        debug_assert!(
            false,
            "parse reservation ({} bytes) is smaller than the post-decode owned bytes ({owned})",
            charge.bytes(),
        );
        return Err(app_error(
            "internal_error",
            "the parse reservation did not cover the decoded request",
        ));
    }
    Ok(())
}

pub(crate) fn owned_input_bytes(request: &Request) -> usize {
    let owned = match request {
        // `Request::ModelsList` uses lane info and releases its charge before responding.
        Request::ModelsList => 0,
        Request::EmbedQuery { text, .. } => text.capacity(),
        Request::EmbedBatch {
            request_key,
            canonical_key,
            items,
        } => jobs::job_input_bytes(request_key, items)
            .saturating_add(request_key.capacity())
            .saturating_add(canonical_key.capacity()),
        Request::EmbedResult {
            job_id,
            request_key,
            cursor,
        } => job_id
            .capacity()
            .saturating_add(request_key.capacity())
            .saturating_add(cursor.as_ref().map_or(0, String::capacity)),
    };
    owned.saturating_add(RESPONSE_SCRATCH_BYTES)
}

fn request_error(error: RequestError) -> RequestOutcome {
    RequestOutcome::error(error.code, error.message)
}

fn app_error(code: &str, message: &str) -> RequestOutcome {
    RequestOutcome::error(code, message)
}

/// The handler is the only deadline owner, so one message covers a query that expired while queued and one that expired while running.
fn expired_query() -> RequestOutcome {
    app_error("timeout", "the query deadline expired")
}

async fn respond(ctx: &RequestCtx, body: &[u8]) -> RequestOutcome {
    let Ok(mut output) = ctx.reserve_output(body.len()).await else {
        return app_error("internal_error", "output reservation failed");
    };
    if output.extend_from_slice(body).is_err() {
        return app_error("internal_error", "output reservation too small");
    }
    RequestOutcome::Response {
        body: output,
        binary: false,
    }
}

/// `respond_vectors` reserves output before serialization so resident-byte accounting covers the body buffer.
/// Only vector-bearing response bodies use the paged-response path.
/// At most `max_handler_tasks` vector-bearing response bodies are in flight.
/// The reservation uses the page's item count rather than the page cap.
/// An oversized reservation holds egress budget for the buffer's lifetime.
async fn respond_vectors(
    ctx: &RequestCtx,
    lane: &LaneInfo,
    items: &[protocol::VectorItemView<'_>],
    done: bool,
    next_cursor: Option<&str>,
) -> RequestOutcome {
    let reservation = protocol::vector_body_reservation(lane, items, next_cursor);
    let Ok(mut output) = ctx.reserve_output(reservation).await else {
        return app_error("internal_error", "output reservation failed");
    };
    if protocol::write_vector_body(&mut output, lane, items, done, next_cursor).is_err() {
        return app_error("internal_error", "output reservation too small");
    }
    RequestOutcome::Response {
        body: output,
        binary: false,
    }
}

impl LocalEmbeddingsComponent {
    /// Spawns the tracked worker that waits for a query grant and runs one native call for `text`. The worker owns `hold` (admission permits and input charges) and its grant until the native call returns, even when the receiver is dropped; dropping the receiver while the worker still waits removes it from the queue.
    fn spawn_query_worker(
        &self,
        lane: Arc<ReadyLane>,
        text: String,
        deadline: tokio::time::Instant,
        hold: impl Send + 'static,
    ) -> tokio::sync::oneshot::Receiver<Result<Vec<Vec<f32>>, QueryFault>> {
        let (tx, rx) = tokio::sync::oneshot::channel::<Result<Vec<Vec<f32>>, QueryFault>>();
        let inner = Arc::clone(&self.inner);
        // The tracked task owns the native call; the handler future only waits for its response.
        // The handler owns the deadline: dropping `rx` on expiry or route loss closes `tx`, which cancels a queued call before native work starts.
        self.inner.tracker.spawn(async move {
            let _hold = hold;
            let mut tx = tx;
            let grant = tokio::select! {
                biased;
                () = inner.closing.cancelled() => {
                    let _ = tx.send(Err(QueryFault::Cancelled));
                    return;
                }
                // Once the grant is held, the native call runs to completion even if the receiver closes.
                () = tx.closed() => return,
                grant = inner.scheduler.acquire(scheduler::Class::Query) => grant,
            };
            let _grant = match grant {
                Ok(grant) => grant,
                Err(scheduler::Refusal::QueueFull) => {
                    let _ = tx.send(Err(QueryFault::QueueFull));
                    return;
                }
                Err(scheduler::Refusal::Closed) => {
                    let _ = tx.send(Err(QueryFault::Cancelled));
                    return;
                }
            };
            // The handler drops its receiver at the deadline, but a handler still hashing or descheduled has not dropped it yet; this check keeps an expired query from consuming the serialized lane.
            if tokio::time::Instant::now() >= deadline {
                let _ = tx.send(Err(QueryFault::Expired));
                return;
            }
            // A predecessor's invariant failure can mark the serialized lane while a query waits for the permit.
            // The failing-lane branch reports the lane's existing fault rather than creating a new one.
            if let Some(reason) = lane_failure_reason(&inner) {
                let _ = tx.send(Err(QueryFault::Engine(InferenceError::Artifact(reason))));
                return;
            }
            let lane_blocking = Arc::clone(&lane);
            let joined =
                tokio::task::spawn_blocking(move || lane_blocking.backend.embed(&[text.as_str()]))
                    .await;
            // The vector contract is checked here, while the permit is still held, so a malformed engine result quarantines the lane even when the handler has already expired or been cancelled and no later worker can slip past `lane_failure_reason` first.
            let result =
                settle_inference(&inner, lane.lane.dims, 1, joined).map_err(QueryFault::Engine);
            let _ = tx.send(result);
        });
        rx
    }

    /// `received_at` is the handler-entry instant, so the deadline covers preflight, reservation, and decoding rather than restarting after them.
    async fn handle_query(
        &self,
        ctx: &RequestCtx,
        lane: Arc<ReadyLane>,
        text: String,
        deadline_ms: Option<u64>,
        received_at: tokio::time::Instant,
        text_charge: crate::wire::ByteCharge,
    ) -> RequestOutcome {
        let deadline = received_at
            + std::time::Duration::from_millis(
                deadline_ms.unwrap_or(protocol::DEFAULT_DEADLINE_MS),
            );
        // Cancellation outranks expiry on every path: a query whose deadline passed while the host began shutting down reports `cancelled`, which clients retry as a transport-class failure.
        if self.inner.closing.is_cancelled() {
            return app_error("cancelled", "the host is shutting down");
        }
        // A query that spent its deadline on parsing is reported expired here, before it takes an admission slot or spawns a worker, and before saturation could misreport it as `queue_full`.
        if tokio::time::Instant::now() >= deadline {
            return expired_query();
        }
        // Shutdown closes `query_admission` before it drains the tracker, so a closed semaphore reports cancellation rather than overload.
        let query_permit = match Arc::clone(&self.inner.query_admission).try_acquire_owned() {
            Ok(permit) => permit,
            Err(TryAcquireError::Closed) => {
                return app_error("cancelled", "the host is shutting down");
            }
            Err(TryAcquireError::NoPermits) => {
                return RequestOutcome::error_retry_after(
                    "queue_full",
                    "query admission capacity is exhausted",
                    self.inner.limits.query_retry_after_ms,
                );
            }
        };
        // The handler's copy of the admission permit is released once the verdict arrives; the worker's copy remains held through native calls that can outlive request deadlines.
        let handler_query_permit = Arc::new(query_permit);
        let worker_query_permit = Arc::clone(&handler_query_permit);
        let content_sha256 = protocol::sha256_hex(text.as_bytes());
        let mut rx = self.spawn_query_worker(
            Arc::clone(&lane),
            text,
            deadline,
            (worker_query_permit, text_charge),
        );
        let result = tokio::select! {
            biased;
            result = &mut rx => match result {
                Err(_) => return app_error("internal_error", "the inference task was lost"),
                Ok(result) => result,
            },
            () = tokio::time::sleep_until(deadline) => return expired_query(),
        };
        // If both arms are ready after descheduling, `biased` selects the receiver, so a vector sent after the deadline needs this post-receive check to be rejected.
        // Cancellation takes precedence over expiry.
        if tokio::time::Instant::now() >= deadline && !matches!(result, Err(QueryFault::Cancelled))
        {
            return expired_query();
        }
        match result {
            Ok(vectors) => {
                // The worker already enforced one valid row; an empty verdict here is a host task fault, not an engine fault.
                let Some(vector) = vectors.first() else {
                    return app_error("internal_error", "the inference verdict carried no vector");
                };
                // The CPU lane is idle once the verdict arrives, so the handler's admission slot can be released before response reservation waits on egress. The returned vector then lives outside the slot's bound, so it is charged to the resident pool first; when that charge is unavailable the slot stays held as the bound instead. The worker's copy still covers a native call that outlives its receiver.
                let vector_bytes = vector.len().saturating_mul(std::mem::size_of::<f32>());
                let _vector_charge = match ctx.try_reserve_resident(vector_bytes) {
                    Some(charge) => {
                        drop(handler_query_permit);
                        Some(charge)
                    }
                    None => None,
                };
                let items = [protocol::VectorItemView {
                    id: "query",
                    content_sha256: &content_sha256,
                    vector,
                }];
                // Output reservation can wait on egress, so the deadline covers response construction too; dropping the future releases any reservation it holds.
                match tokio::time::timeout_at(
                    deadline,
                    respond_vectors(ctx, &lane.lane, &items, true, None),
                )
                .await
                {
                    Ok(outcome) => outcome,
                    Err(_) => expired_query(),
                }
            }
            Err(QueryFault::Cancelled) => app_error("cancelled", "the host is shutting down"),
            Err(QueryFault::QueueFull) => RequestOutcome::error_retry_after(
                "queue_full",
                "query admission capacity is exhausted",
                self.inner.limits.query_retry_after_ms,
            ),
            Err(QueryFault::Expired) => expired_query(),
            Err(QueryFault::Engine(InferenceError::Input(reason))) => {
                app_error("schema_violation", &reason)
            }
            Err(QueryFault::Engine(InferenceError::Execution(reason))) => {
                app_error("internal_error", &reason)
            }
            Err(QueryFault::Engine(InferenceError::Artifact(reason)))
            | Err(QueryFault::Engine(InferenceError::Invariant(reason))) => {
                app_error("artifact_invalid", &reason)
            }
        }
    }

    async fn handle_batch(
        &self,
        ctx: &RequestCtx,
        lane: Arc<ReadyLane>,
        request_key: String,
        canonical_key: String,
        items: Vec<jobs::BatchItem>,
        mut charge: crate::wire::ByteCharge,
    ) -> RequestOutcome {
        let retry_after_ms = self.inner.limits.retry_after_ms;
        // The worker stands ahead of the job, as in `submit_admitted`. A runtime that has ended dropped it at its spawn, so the reply says that nothing starts, as it does behind a closed admission; the handler's own poll can still end behind that refusal and serve this reply.
        let Some(handoff) = self.spawn_batch_worker(Arc::clone(&lane)) else {
            return app_error("cancelled", "the host is shutting down");
        };
        match self.inner.jobs.admit_charged(
            request_key.clone(),
            &canonical_key,
            items,
            lane.lane.dims,
            &mut charge,
        ) {
            AdmitOutcome::Existing(descriptor) => {
                // The waiting worker ends here and not behind the reply's write.
                drop(handoff);
                respond(
                    ctx,
                    &protocol::job_descriptor_body(
                        &descriptor.job_id,
                        &request_key,
                        descriptor.status,
                        retry_after_ms,
                    ),
                )
                .await
            }
            AdmitOutcome::Conflict => app_error(
                "idempotency_conflict",
                "the request_key is retained with a different payload",
            ),
            AdmitOutcome::KeyMismatch => app_error(
                "schema_violation",
                "request_key does not match the canonical payload",
            ),
            AdmitOutcome::Full => RequestOutcome::error_retry_after(
                "queue_full",
                "job admission capacity is exhausted",
                retry_after_ms,
            ),
            AdmitOutcome::ResultTooLarge => app_error(
                "schema_violation",
                "batch result exceeds the retained-result byte limit",
            ),
            AdmitOutcome::Closed => app_error("cancelled", "the host is shutting down"),
            AdmitOutcome::Admitted { job_id, seq } => {
                self.hand_over(handoff, seq);
                respond(
                    ctx,
                    &protocol::job_descriptor_body(&job_id, &request_key, "queued", retry_after_ms),
                )
                .await
            }
        }
    }

    /// Starts a worker that waits for its job. The caller admits the job behind the spawn and hands over the job's armed guard, or drops the handoff, which ends the worker. Returns `None` when a runtime that has ended dropped the worker inside the spawn; the caller then leaves the table as it is.
    fn spawn_batch_worker(
        &self,
        lane: Arc<ReadyLane>,
    ) -> Option<tokio::sync::oneshot::Sender<AbandonGuard>> {
        let inner = Arc::clone(&self.inner);
        let (handoff, job) = tokio::sync::oneshot::channel::<AbandonGuard>();
        let worker = self.inner.tracker.spawn(async move {
            // The guard is armed from the job's admission and is owned by the caller, by the channel or by this worker at every moment: a worker that a runtime drops, polled or not, fails a job that is still queued or running, and a job left queued would settle for nobody.
            let Ok(mut settle_guard) = job.await else {
                return;
            };
            let seq = settle_guard.seq;
            // The job stays queued until its first text holds the slot.
            let Some(first) = background_grant(&inner).await else {
                // Shutdown removes the queued job itself. Every later return leaves a job that is settled or gone, which the guard does not touch.
                settle_guard.armed = false;
                return;
            };
            if let Some(reason) = lane_failure_reason(&inner) {
                inner
                    .jobs
                    .publish_failed(seq, "artifact_invalid".to_owned(), reason);
                return;
            }
            let Some(items) = inner.jobs.start(seq) else {
                return;
            };
            match embed_texts_in_turn(&inner, &lane, items, first).await {
                Ok(vectors) => inner.jobs.publish_ready(seq, vectors),
                Err(InferenceError::Input(reason)) => {
                    inner
                        .jobs
                        .publish_failed(seq, "schema_violation".to_owned(), reason);
                }
                // A native execution fault is a retryable job failure; the identical resubmission replaces it.
                Err(InferenceError::Execution(reason)) => {
                    inner
                        .jobs
                        .publish_failed(seq, "internal_error".to_owned(), reason);
                }
                Err(InferenceError::Artifact(reason)) | Err(InferenceError::Invariant(reason)) => {
                    inner
                        .jobs
                        .publish_failed(seq, "artifact_invalid".to_owned(), reason);
                }
            }
            settle_guard.armed = false;
        });
        // The worker waits for its job, so it has ended here only where its runtime dropped it.
        (!worker.is_finished()).then_some(handoff)
    }

    /// Hands a job's armed guard to its waiting worker. Where the runtime has dropped that worker meanwhile, the guard drops here and fails the job.
    fn hand_over(&self, handoff: tokio::sync::oneshot::Sender<AbandonGuard>, seq: u64) {
        let _ = handoff.send(AbandonGuard {
            inner: Arc::clone(&self.inner),
            seq,
            armed: true,
        });
    }

    async fn handle_result(
        &self,
        ctx: &RequestCtx,
        lane: Arc<ReadyLane>,
        job_id: String,
        request_key: String,
        cursor: Option<String>,
    ) -> RequestOutcome {
        // The handler reserves the maximum page-metadata charge before polling because the measured metadata is unavailable until afterward.
        let page_meta_bound = self
            .inner
            .limits
            .page_item_bound()
            .saturating_mul(jobs::MAX_ITEM_ID_BYTES + jobs::CONTENT_SHA256_BYTES);
        let reserved = match ctx.try_reserve_resident(page_meta_bound) {
            Some(charge) => Some(charge),
            None => {
                self.inner.jobs.sweep();
                ctx.try_reserve_resident(page_meta_bound)
            }
        };
        let Some(mut meta_charge) = reserved else {
            return RequestOutcome::error_retry_after(
                "queue_full",
                "resident capacity for the result page is exhausted",
                self.inner.limits.retry_after_ms,
            );
        };
        match self
            .inner
            .jobs
            .poll(&job_id, &request_key, cursor.as_deref())
        {
            PollOutcome::Restarted => app_error(
                "module_restarted",
                "the job is unknown to this host incarnation",
            ),
            PollOutcome::KeyMismatch => {
                app_error("schema_violation", "request_key does not match the job")
            }
            PollOutcome::BadCursor => {
                app_error("schema_violation", "cursor is not valid for this job")
            }
            PollOutcome::Failed { code, message } => RequestOutcome::error(code, message),
            PollOutcome::Pending { status } => {
                respond(
                    ctx,
                    &protocol::pending_body(&job_id, status, self.inner.limits.retry_after_ms),
                )
                .await
            }
            PollOutcome::Page(page) => {
                let meta_bytes: usize = page
                    .vectors
                    .iter()
                    .map(|(id, hash, _)| id.len() + hash.len())
                    .sum();
                if let Err(outcome) = shrink_covered(&mut meta_charge, meta_bytes) {
                    return outcome;
                }
                let items: Vec<protocol::VectorItemView<'_>> = page
                    .vectors
                    .iter()
                    .map(|(id, hash, vector)| protocol::VectorItemView {
                        id,
                        content_sha256: hash,
                        vector,
                    })
                    .collect();
                let outcome = respond_vectors(
                    ctx,
                    &lane.lane,
                    &items,
                    page.done,
                    page.next_cursor.as_deref(),
                )
                .await;
                drop(meta_charge);
                outcome
            }
        }
    }
}

impl CompositeComponent for LocalEmbeddingsComponent {
    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: LOCAL_EMBEDDINGS_MODULE_ID.to_owned(),
            module_version: env!("CARGO_PKG_VERSION").to_owned(),
            provides: vec![serde_json::json!({"role": "management_surface"})],
            control_ops: Vec::new(),
        }
    }

    fn resources(&self) -> crate::handler::ResourceDeclaration {
        if self.inner.config.is_none() && self.ready_lane().is_none() {
            return crate::handler::ResourceDeclaration::default();
        }
        crate::handler::ResourceDeclaration {
            // The declared hold bound is the permit count so the startup starvation guard sees exactly the queries that can park.
            general_task_hold_bound: self.inner.limits.query_admission_permits().unwrap_or(1),
            // Local job inputs and retained results live outside ingress charges, so the runtime reserves both caps before sizing ingress.
            // The shared job-table limits prevent wire and local queues from both reaching their full configured count and text caps; reserving the full local cap is conservative.
            retained_resident_bytes: declared_local_input_capacity(&self.inner.limits)
                .saturating_add(self.inner.limits.max_retained_result_bytes),
            ..Default::default()
        }
    }

    /// A bind asks for the lane, and the client's next one finds it loading or settled.
    async fn bind(&self, _route: RouteHandle, _identity: RouteIdentity) -> BindOutcome {
        self.require();
        match self.status() {
            LocalEmbeddingsStatus::Ready(_) => BindOutcome::Accept,
            LocalEmbeddingsStatus::Idle | LocalEmbeddingsStatus::Starting => BindOutcome::Reject {
                code: "module_reloading".to_owned(),
                message: STARTING_REASON.to_owned(),
            },
            LocalEmbeddingsStatus::Disabled { .. } | LocalEmbeddingsStatus::Failing { .. } => {
                BindOutcome::Reject {
                    code: "artifact_invalid".to_owned(),
                    message: "the local_embeddings model bundle is unavailable".to_owned(),
                }
            }
        }
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        // A request-scoped deadline runs from here so a large body cannot buy itself a fresh deadline after parsing.
        let received_at = tokio::time::Instant::now();
        let Some(lane) = self.ready_lane() else {
            return app_error(
                "artifact_invalid",
                "the local_embeddings lane is unavailable",
            );
        };
        if let Err(error) = protocol::preflight(&ctx.body, ctx.binary) {
            return request_error(error);
        }
        let Some(reservation_bytes) =
            protocol::parse_reservation_bytes(ctx.body.len(), &self.inner.limits)
        else {
            // An overflowing reservation can never be admitted, so it is a size rejection rather than transient backpressure.
            return app_error(
                "schema_violation",
                "request body is too large for this host",
            );
        };
        // A reservation above `capacity` remains unadmittable after draining, so it gets a size rejection instead of `queue_full`.
        let capacity = ctx.resident_capacity();
        if reservation_bytes > capacity {
            return request_error(protocol::unservable_body_error(
                ctx.body.len(),
                reservation_bytes,
                capacity,
            ));
        }
        // The handler sweeps expired jobs after reservation failure because expired charges may be blocking admission.
        // Sweeping only after reservation failure avoids the job-table lock and expiry scan on successful requests.
        let reserved = match ctx.try_reserve_resident(reservation_bytes) {
            Some(charge) => Some(charge),
            None => {
                self.inner.jobs.sweep();
                ctx.try_reserve_resident(reservation_bytes)
            }
        };
        let Some(mut charge) = reserved else {
            return RequestOutcome::error_retry_after(
                "queue_full",
                "resident capacity for request parsing is exhausted",
                self.inner.limits.retry_after_ms,
            );
        };
        let request = match protocol::decode_request(&ctx.body, &lane.lane, &self.inner.limits) {
            Ok(request) => request,
            Err(error) => {
                drop(charge);
                return request_error(error);
            }
        };
        // `owned_input_bytes` must fit within `charge`.
        if let Err(outcome) = shrink_covered(&mut charge, owned_input_bytes(&request)) {
            return outcome;
        }
        match request {
            Request::ModelsList => {
                drop(charge);
                respond(&ctx, &lane.models_list).await
            }
            Request::EmbedQuery { text, deadline_ms } => {
                let text_charge = charge.split_or_take(text.capacity());
                let _handler_charge = charge;
                self.handle_query(&ctx, lane, text, deadline_ms, received_at, text_charge)
                    .await
            }
            Request::EmbedBatch {
                request_key,
                canonical_key,
                items,
            } => {
                self.handle_batch(&ctx, lane, request_key, canonical_key, items, charge)
                    .await
            }
            Request::EmbedResult {
                job_id,
                request_key,
                cursor,
            } => {
                let _handler_charge = charge;
                self.handle_result(&ctx, lane, job_id, request_key, cursor)
                    .await
            }
        }
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        match self.status() {
            LocalEmbeddingsStatus::Ready(_) => HealthReport {
                status: HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({"local_embeddings_state": "ready"})),
            },
            // Nothing needs the lane, so an idle one takes nothing from the host's health.
            LocalEmbeddingsStatus::Idle => HealthReport {
                status: HealthStatus::Ok,
                detail: None,
                metrics: Some(serde_json::json!({"local_embeddings_state": "idle"})),
            },
            LocalEmbeddingsStatus::Starting => HealthReport {
                status: HealthStatus::Degraded,
                detail: Some(STARTING_REASON.to_owned()),
                metrics: Some(serde_json::json!({"local_embeddings_state": "starting"})),
            },
            LocalEmbeddingsStatus::Disabled { reason } => HealthReport {
                status: HealthStatus::Degraded,
                metrics: Some(serde_json::json!({
                    "local_embeddings_state": if is_unsupported_reason(&reason) {
                        "unsupported"
                    } else {
                        "degraded"
                    }
                })),
                detail: Some(reason),
            },
            LocalEmbeddingsStatus::Failing { reason } => HealthReport {
                status: HealthStatus::Failing,
                detail: Some(reason),
                metrics: Some(serde_json::json!({"local_embeddings_state": "degraded"})),
            },
        }
    }

    /// Shutdown closes admission and cancels queued wrappers before joining every started native inference call through its incarnation.
    /// Shutdown never aborts a started native call.
    /// Token counting is not joined: each in-flight count retains its lane through an `Arc`, and its settlement cannot replace completed shutdown.
    /// The lane ends `Disabled` so a late `bind`, `health`, or `embed_blocking` observes the shutdown instead of a ready lane whose admission is closed.
    /// `embed_blocking` calls are not tracked, so shutdown joins them through the CPU permit: an in-flight blocking call holds that permit until it returns, and the terminal state is written while shutdown holds it, so a call that read `Ready` earlier observes `Disabled` when it rechecks after acquiring the permit, and a joined call that failed cannot overwrite the shutdown state.
    async fn shutdown(&self) -> Result<(), crate::composite::ShutdownError> {
        // Queued jobs leave the table ahead of the signal, so a worker that is dropped behind the signal without a poll finds no queued job to fail.
        self.inner.jobs.close_admission();
        self.inner.closing.cancel();
        // Closing `query_admission` before the tracker makes late queries observe cancellation instead of spawning workers into a draining tracker.
        self.inner.query_admission.close();
        // Closing the scheduler removes every queued waiter and refuses new ones, so only a held grant remains.
        self.inner.scheduler.close();
        self.inner.tracker.close();
        self.inner.tracker.wait().await;
        self.inner.jobs.clear();
        // Waiting for the slot to go idle joins an in-flight `embed_blocking` call; its own failure transition settles before the shutdown state is written.
        self.inner.scheduler.idle().await;
        *self.inner.lock_state() = LaneState::ShutDown;
        Ok(())
    }
}

impl SecondaryComponent for LocalEmbeddingsComponent {
    async fn initialize(&self) -> Result<(), InitError> {
        let mut state = self.inner.lock_state();
        // Only a fresh lane is initialized: a second call finds one that is ready, unsupported or has begun, and leaves it.
        if !matches!(&*state, LaneState::Uninitialized) {
            return Ok(());
        }
        if let Some(config) = &self.inner.config
            && let Err(error) = bundle::validate_limits(&config.limits)
        {
            return Err(InitError(format!(
                "local_embeddings limits are invalid: {}",
                error.0
            )));
        }
        *state = if self.inner.config.is_some() {
            // Bundle verification, ORT loading, and model construction wait for the first caller of `require`.
            LaneState::Idle
        } else {
            LaneState::Disabled {
                reason: "no bundle configured".to_owned(),
            }
        };
        Ok(())
    }
}

/// Verifies the bundle, loads ONNX Runtime, and certifies the model; it blocks its thread throughout.
fn load_lane(
    config: &LocalEmbeddingsConfig,
    generation_check: Option<&GenerationLoadCheck>,
) -> Result<ReadyLane, InferenceError> {
    let deferred_model = generation_check.and_then(|check| check.deferred_model.as_ref());
    let loaded = verify_and_load(config, deferred_model);
    if let Err(InferenceError::Artifact(reason)) = &loaded
        && let Some(check) = generation_check
    {
        use std::io::Write as _;
        let forgotten = check.store.forget_start_check(&check.generation);
        let mut log = std::io::stderr().lock();
        if let Err(error) = forgotten {
            let _ = writeln!(
                log,
                "eidnara-host: could not forget the generation check: {error}"
            );
        }
        let _ = write_artifact_failure(&mut log, reason);
    }
    loaded
}

fn write_artifact_failure(log: &mut impl std::io::Write, reason: &str) -> std::io::Result<()> {
    let is_checksum = reason.starts_with(bundle::ARTIFACT_HASH_MISMATCH)
        || reason == bundle::MANIFEST_HASH_MISMATCH
        || reason == inference::ORT_HASH_MISMATCH;
    // Artifact names and diagnostic fields never get to add a terminal control or another log record.
    let cause: String = reason
        .bytes()
        .take(192)
        .map(|byte| match byte {
            b' '..=b'~' => char::from(byte),
            _ => '?',
        })
        .collect();
    let asset = if reason == inference::ORT_HASH_MISMATCH {
        " (libonnxruntime.so)"
    } else {
        ""
    };
    let advice = if is_checksum {
        " Close the harnesses and stop the daemon before starting with an intact payload."
    } else {
        ""
    };
    writeln!(
        log,
        "eidnara-host: the search model could not be loaded: {cause}{asset}; search continues by words.{advice}"
    )
}

fn verify_and_load(
    config: &LocalEmbeddingsConfig,
    deferred_model: Option<&crate::generation::ManifestFile>,
) -> Result<ReadyLane, InferenceError> {
    let bundle = bundle::load_bundle(
        &config.bundle_dir,
        &config.limits,
        config.bundle_manifest_sha256.as_deref(),
    )
    .map_err(|error| InferenceError::Artifact(error.0))?;
    if deferred_model.is_some_and(|pin| {
        config.bundle_manifest_sha256.is_none()
            || bundle.manifest.model_file.sha256 != pin.sha256
            || bundle.onnx.len() as u64 != pin.size
    }) {
        return Err(InferenceError::Artifact(
            "model.onnx does not match its generation manifest".into(),
        ));
    }
    let ort = OrtIdentity {
        library: config.ort_library.clone(),
        sha256: config.ort_library_sha256.clone(),
    };
    let lane = LaneInfo::from_bundle(&bundle);
    let backend = Backend::load(bundle, &ort)?;
    Ok(ReadyLane::new(Arc::new(backend), lane))
}

/// A failed load disables or fails the lane alone, so the host keeps serving its other components.
fn lane_state_after_load(loaded: Result<ReadyLane, InferenceError>) -> LaneState {
    match loaded {
        Ok(lane) => LaneState::Ready(Arc::new(lane)),
        Err(InferenceError::Invariant(reason)) => LaneState::Failing { reason },
        Err(InferenceError::Artifact(reason))
        | Err(InferenceError::Input(reason))
        | Err(InferenceError::Execution(reason)) => LaneState::Disabled { reason },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoopEngine(f32);

    impl EmbeddingEngine for NoopEngine {
        fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
            Ok(texts.iter().map(|_| vec![self.0]).collect())
        }

        fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
            Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
        }
    }

    /// Holds every native call until released and records the most calls ever running at once.
    #[derive(Default)]
    struct GatedEngine {
        open: std::sync::Mutex<bool>,
        opened: std::sync::Condvar,
        running: std::sync::atomic::AtomicUsize,
        most: std::sync::atomic::AtomicUsize,
        calls: std::sync::atomic::AtomicUsize,
    }

    impl GatedEngine {
        fn release(&self) {
            *self.open.lock().unwrap() = true;
            self.opened.notify_all();
        }
    }

    impl EmbeddingEngine for GatedEngine {
        fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
            use std::sync::atomic::Ordering::SeqCst;
            let now = self.running.fetch_add(1, SeqCst) + 1;
            self.most.fetch_max(now, SeqCst);
            self.calls.fetch_add(1, SeqCst);
            let mut open = self.open.lock().unwrap();
            while !*open {
                open = self.opened.wait(open).unwrap();
            }
            drop(open);
            self.running.fetch_sub(1, SeqCst);
            Ok(texts.iter().map(|_| vec![1.0]).collect())
        }

        fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
            Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
        }
    }

    async fn yield_until(mut done: impl FnMut() -> bool) {
        for _ in 0..10_000 {
            if done() {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        }
        panic!("condition never held");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn queries_and_batch_texts_share_one_native_call_at_a_time() {
        use std::sync::atomic::Ordering::SeqCst;
        let engine = Arc::new(GatedEngine::default());
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::clone(&engine) as Arc<dyn EmbeddingEngine>,
            LocalEmbeddingsLimits {
                max_waiting_queries: 4,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let batch = component
            .preflight_embedding_for_lane(&lane(), "batch")
            .unwrap();
        for item in ["a", "b"] {
            assert!(matches!(
                component.submit_admitted(&batch, item).unwrap(),
                SubmitOutcome::Queued { .. }
            ));
        }
        yield_until(|| engine.calls.load(SeqCst) == 1).await;
        let far = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
        let mut queries = Vec::new();
        for _ in 0..4 {
            let component = component.clone();
            queries.push(tokio::spawn(async move {
                let admitted = component
                    .preflight_embedding_for_lane(&lane(), "query")
                    .unwrap();
                component.embed_query(&admitted, far).await
            }));
        }
        yield_until(|| component.inner.scheduler.waiting().0 == 4).await;
        // A running batch text is the holder, not a waiter, and still a fifth query cannot wait.
        let fifth = component
            .preflight_embedding_for_lane(&lane(), "query")
            .unwrap();
        assert!(matches!(
            component.embed_query(&fifth, far).await,
            Err(DenseUnavailable::LaneBusy { .. })
        ));
        engine.release();
        for query in queries {
            assert_eq!(query.await.unwrap().unwrap(), vec![1.0]);
        }
        yield_until(|| engine.calls.load(SeqCst) == 6).await;
        assert_eq!(
            engine.most.load(SeqCst),
            1,
            "native concurrency never exceeds one"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_timed_out_query_keeps_its_grant_and_permit_until_the_native_call_returns() {
        use std::sync::atomic::Ordering::SeqCst;
        let engine = Arc::new(GatedEngine::default());
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::clone(&engine) as Arc<dyn EmbeddingEngine>,
            LocalEmbeddingsLimits {
                max_waiting_queries: 1,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let permits = component.inner.query_admission.available_permits();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "query")
            .unwrap();
        let soon = tokio::time::Instant::now() + std::time::Duration::from_millis(50);
        assert!(matches!(
            component.embed_query(&admitted, soon).await,
            Err(DenseUnavailable::LaneBusy { .. })
        ));
        assert_eq!(engine.calls.load(SeqCst), 1, "the native call started");
        assert_eq!(
            component.inner.query_admission.available_permits(),
            permits - 1
        );
        assert!(component.inner.scheduler.try_acquire().is_none());
        engine.release();
        yield_until(|| component.inner.query_admission.available_permits() == permits).await;
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            component.inner.scheduler.idle(),
        )
        .await
        .unwrap();
        assert!(component.inner.scheduler.try_acquire().is_some());
    }

    /// Runs one native call per `step`, recording each call's text in call order.
    #[derive(Default)]
    struct SteppedEngine {
        steps: std::sync::Mutex<usize>,
        stepped: std::sync::Condvar,
        texts: std::sync::Mutex<Vec<String>>,
    }

    impl SteppedEngine {
        fn step(&self) {
            *self.steps.lock().unwrap() += 1;
            self.stepped.notify_all();
        }

        fn started(&self) -> usize {
            self.texts.lock().unwrap().len()
        }
    }

    impl EmbeddingEngine for SteppedEngine {
        fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
            self.texts
                .lock()
                .unwrap()
                .extend(texts.iter().map(|text| (*text).to_owned()));
            let mut steps = self.steps.lock().unwrap();
            while *steps == 0 {
                steps = self.stepped.wait(steps).unwrap();
            }
            *steps -= 1;
            Ok(texts.iter().map(|_| vec![1.0]).collect())
        }

        fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
            Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_batch_yields_the_slot_to_a_waiting_query_between_its_texts() {
        let engine = Arc::new(SteppedEngine::default());
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::clone(&engine) as Arc<dyn EmbeddingEngine>,
            LocalEmbeddingsLimits {
                max_waiting_queries: 1,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let first = component
            .preflight_embedding_for_lane(&lane(), "t1")
            .unwrap();
        let second = component
            .preflight_embedding_for_lane(&lane(), "t2")
            .unwrap();
        let SubmitOutcome::Queued { job_id: first_job } =
            component.submit_admitted(&first, "a").unwrap()
        else {
            panic!("the first text is queued");
        };
        yield_until(|| engine.started() == 1).await;
        let SubmitOutcome::Queued { job_id: second_job } =
            component.submit_admitted(&second, "b").unwrap()
        else {
            panic!("the second text is queued");
        };
        yield_until(|| component.inner.scheduler.waiting() == (0, 1)).await;
        let query = {
            let component = component.clone();
            tokio::spawn(async move {
                let admitted = component
                    .preflight_embedding_for_lane(&lane(), "q")
                    .unwrap();
                let far = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
                component.embed_query(&admitted, far).await
            })
        };
        yield_until(|| component.inner.scheduler.waiting() == (1, 1)).await;
        for _ in 0..3 {
            engine.step();
        }
        assert_eq!(query.await.unwrap().unwrap(), vec![1.0]);
        yield_until(|| engine.started() == 3).await;
        assert_eq!(*engine.texts.lock().unwrap(), ["t1", "q", "t2"]);
        yield_until(|| {
            component.job_status(&first_job) == Some("ready")
                && component.job_status(&second_job) == Some("ready")
        })
        .await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_expired_waiting_query_leaves_the_queue_before_the_slot_frees() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_waiting_queries: 1,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let holder = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Background)
            .await
            .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "q")
            .unwrap();
        let soon = tokio::time::Instant::now() + std::time::Duration::from_millis(20);
        assert!(matches!(
            component.embed_query(&admitted, soon).await,
            Err(DenseUnavailable::LaneBusy { .. })
        ));
        yield_until(|| component.inner.scheduler.waiting() == (0, 0)).await;
        drop(holder);
    }

    fn lane() -> LaneInfo {
        LaneInfo {
            model: "m".to_owned(),
            fingerprint: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                .to_owned(),
            table_epoch: 1,
            dims: 1,
            execution_provider: "cpu",
            max_tokens: 8,
            max_text_bytes: 16,
            provenance: serde_json::Value::Null,
            recommended_rows: 1,
            recommended_token_budget: 8,
        }
    }

    #[test]
    fn the_declared_hold_bound_is_the_query_permit_count() {
        for max_waiting_queries in [0usize, 1, 2, 5] {
            let limits = LocalEmbeddingsLimits {
                max_waiting_queries,
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            };
            let expected = limits
                .query_admission_permits()
                .expect("default-shaped limits have a permit count");
            let component = LocalEmbeddingsComponent::ready_with_engine(
                lane(),
                Arc::new(NoopEngine(1.0)),
                limits,
            )
            .expect("limits validate");
            assert_eq!(
                component.resources().general_task_hold_bound,
                expected,
                "max_waiting_queries {max_waiting_queries}"
            );
        }
    }

    #[test]
    fn local_job_inputs_are_declared_as_retained_resident_memory() {
        let limits = LocalEmbeddingsLimits {
            max_queued_jobs: 1,
            max_queued_request_bytes: 8 * 1024 * 1024,
            ..LocalEmbeddingsLimits::default()
        };
        let expected = limits
            .max_retained_result_bytes
            .checked_add(bundle::max_queued_input_bytes(&limits).unwrap())
            .and_then(|bytes| bytes.checked_add(bundle::max_retained_input_bytes(&limits).unwrap()))
            .unwrap();
        let component =
            LocalEmbeddingsComponent::ready_with_engine(lane(), Arc::new(NoopEngine(1.0)), limits)
                .expect("limits validate");

        assert_eq!(
            component.resources().retained_resident_bytes,
            expected,
            "local input retention is reserved outside ingress"
        );
    }

    #[test]
    fn local_input_charge_mismatch_is_an_unsupported_shape() {
        assert_eq!(
            local_input_charge_mismatch(2, 1),
            Some(SubmitOutcome::Refused("unsupported_shape"))
        );
        assert_eq!(local_input_charge_mismatch(1, 1), None);
    }

    #[tokio::test]
    async fn overflowing_unvalidated_limits_fail_initialization_without_panicking() {
        let limits = LocalEmbeddingsLimits {
            max_queued_jobs: usize::MAX,
            max_queued_request_bytes: u64::MAX,
            max_batch_items: usize::MAX,
            ..LocalEmbeddingsLimits::default()
        };
        let component = LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
            bundle_dir: PathBuf::from("unused"),
            bundle_manifest_sha256: None,
            ort_library: PathBuf::from("unused"),
            ort_library_sha256: String::new(),
            limits,
        }));
        let declaration = component.resources().retained_resident_bytes;
        let initialized = SecondaryComponent::initialize(&component).await;

        assert!(
            declaration == u64::MAX && initialized.is_err(),
            "unvalidated declaration={declaration}, initialize={initialized:?}"
        );
    }

    #[test]
    fn large_unvalidated_item_count_does_not_delay_construction() {
        let limits = LocalEmbeddingsLimits {
            max_batch_items: 1_000_000_000_000,
            ..LocalEmbeddingsLimits::default()
        };
        let (sent, received) = std::sync::mpsc::sync_channel(1);
        std::thread::spawn(move || {
            let component = LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
                bundle_dir: PathBuf::from("unused"),
                bundle_manifest_sha256: None,
                ort_library: PathBuf::from("unused"),
                ort_library_sha256: String::new(),
                limits,
            }));
            let _ = sent.send(component.resources().retained_resident_bytes);
        });

        received
            .recv_timeout(std::time::Duration::from_secs(1))
            .expect("construction must not iterate over the configured item count");
    }

    #[tokio::test]
    async fn maximal_retained_result_limit_declares_failure_without_panicking() {
        let limits = LocalEmbeddingsLimits {
            max_retained_result_bytes: u64::MAX,
            ..LocalEmbeddingsLimits::default()
        };
        let component = LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
            bundle_dir: PathBuf::from("unused"),
            bundle_manifest_sha256: None,
            ort_library: PathBuf::from("unused"),
            ort_library_sha256: String::new(),
            limits,
        }));

        assert_eq!(component.resources().retained_resident_bytes, u64::MAX);
        let error = SecondaryComponent::initialize(&component)
            .await
            .expect_err("the combined resource declaration must be representable");
        assert!(
            error
                .to_string()
                .contains("combined local input and retained result capacity overflows"),
            "{error}"
        );
    }

    struct CountingEngine(Arc<std::sync::atomic::AtomicUsize>);

    impl EmbeddingEngine for CountingEngine {
        fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(texts.iter().map(|_| vec![1.0]).collect())
        }

        fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
            Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
        }
    }

    #[tokio::test]
    async fn local_input_budget_refuses_before_copy_and_recovers_after_release() {
        let limits = LocalEmbeddingsLimits {
            max_queued_jobs: 1,
            max_queued_request_bytes: 8 * 1024 * 1024,
            ..LocalEmbeddingsLimits::default()
        };
        let queued_capacity = bundle::max_queued_input_bytes(&limits).unwrap() as usize;
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(CountingEngine(Arc::clone(&calls))),
            limits,
        )
        .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "local input")
            .unwrap();
        assert_eq!(
            component
                .submit_admitted(&admitted, &"x".repeat(jobs::MAX_ITEM_ID_BYTES + 1))
                .unwrap(),
            SubmitOutcome::Refused("unsupported_shape")
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        let capacity = component.inner.local_inputs.capacity();
        assert!(
            capacity > queued_capacity,
            "local capacity must also retain completed-job metadata"
        );
        let held = component.inner.local_inputs.try_charge(capacity).unwrap();

        assert_eq!(
            component.submit_admitted(&admitted, "item").unwrap(),
            SubmitOutcome::Full
        );
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 0);
        drop(held);

        let cpu = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Query)
            .await
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("released local budget admits work");
        };
        let charged = component.inner.local_inputs.available();
        assert_eq!(
            charged,
            capacity - local_input_charge_bound("item", "local input").unwrap(),
            "queued input holds its exact owned charge"
        );
        drop(cpu);
        component.inner.tracker.close();
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            component.inner.tracker.wait(),
        )
        .await
        .unwrap();
        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(matches!(
            component.poll_admitted(&lane(), &job_id, "item", "local input"),
            PollOutcome::Page(_)
        ));
        assert_eq!(
            component.inner.local_inputs.available(),
            capacity
                - jobs::retained_input_bytes(
                    protocol::CANONICAL_REQUEST_KEY_BYTES,
                    std::iter::once(("item".len(), jobs::CONTENT_SHA256_BYTES)),
                ),
            "completion keeps only key and item metadata"
        );
        component.inner.jobs.clear();
        assert_eq!(component.inner.local_inputs.available(), capacity);
    }

    #[tokio::test]
    async fn retained_local_replay_bypasses_saturated_input_budget() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_jobs: 1,
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let cpu = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Query)
            .await
            .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "retained replay")
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("first submit must queue")
        };
        let saturation = component
            .inner
            .local_inputs
            .try_charge(component.inner.local_inputs.available())
            .unwrap();

        assert_eq!(
            component.submit_admitted(&admitted, "item").unwrap(),
            SubmitOutcome::Queued { job_id }
        );

        component.inner.jobs.clear();
        drop(saturation);
        drop(cpu);
        component.inner.closing.cancel();
        component.inner.tracker.close();
        component.inner.tracker.wait().await;
    }

    /// A job whose worker ends with its runtime while the job is queued fails with the retryable code, so a thread that waits for it wakes and a poll answers. A submission behind the runtime's end answers `Closing`, and its item is free for a runtime that lives. It rejects a worker that settles only a job it has started, whose job would stay queued for nobody; a submission behind the runtime's end that leaves a queued job, which would hold its item; and one that answers `Queued` for a worker that the runtime dropped at its spawn, for which a dispatcher would charge an attempt.
    #[test]
    fn a_queued_job_settles_as_failed_when_its_worker_ends_with_the_runtime() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_jobs: 1,
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        // The lane's one slot is held, so the worker waits behind it with its job queued.
        let slot = runtime
            .block_on(component.inner.scheduler.acquire(scheduler::Class::Query))
            .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "alpha beta")
            .unwrap();
        let handle = runtime.handle().clone();
        let submit = |item: &str| {
            let _context = handle.enter();
            let SubmitOutcome::Queued { job_id } =
                component.submit_admitted(&admitted, item).unwrap()
            else {
                panic!("the submit must queue")
            };
            job_id
        };
        let assert_failed = |job_id: &str, item: &str| {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
            component.wait_for_job(job_id, until);
            assert_eq!(component.job_status(job_id), Some("failed"), "{item}");
            let PollOutcome::Failed { code, .. } =
                component.poll_admitted(&lane(), job_id, item, "alpha beta")
            else {
                panic!("a failed job answers a poll with its failure")
            };
            assert_eq!(code, "internal_error", "{item}");
        };
        let waiting = submit("waiting");
        runtime.block_on(yield_until(|| {
            component.inner.scheduler.waiting() == (0, 1)
        }));
        assert_eq!(component.job_status(&waiting), Some("queued"));

        // A thread waits for the queued job from ahead of the runtime's end. Its own deadline stands far behind the bound on its return, so a deadline that passes cannot stand for a wake. On a run where the thread reaches its wait only behind the failure, the return shows the settled job alone.
        let (woke, woken) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            let (entering, entered) = std::sync::mpsc::channel();
            let (component, waiting) = (&component, waiting.as_str());
            scope.spawn(move || {
                entering.send(()).unwrap();
                let far = std::time::Instant::now() + std::time::Duration::from_secs(120);
                component.wait_for_job(waiting, far);
                woke.send(()).unwrap();
            });
            entered.recv().unwrap();
            std::thread::sleep(std::time::Duration::from_millis(50));
            runtime.shutdown_timeout(std::time::Duration::from_secs(5));
            woken
                .recv_timeout(std::time::Duration::from_secs(30))
                .expect("the waiter wakes when its job fails");
        });
        assert_failed(&waiting, "waiting");

        // A blocking thread outlives its runtime and can still submit; that worker is dropped at its spawn, and the submission answers that nothing starts.
        {
            let _context = handle.enter();
            assert_eq!(
                component.submit_admitted(&admitted, "unpolled").unwrap(),
                SubmitOutcome::Closing
            );
        }
        drop(slot);

        // The job of the refused submission is failed and not queued, so it does not hold its item: the same submission runs on a runtime that lives.
        let second = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let resubmitted = {
            let _context = second.enter();
            let SubmitOutcome::Queued { job_id } =
                component.submit_admitted(&admitted, "unpolled").unwrap()
            else {
                panic!("the submission must queue on a runtime that lives")
            };
            job_id
        };
        second.block_on(yield_until(|| {
            component.job_status(&resubmitted) == Some("ready")
        }));
    }

    /// A worker that sees the lane's closing signal fails no job for the shutdown. Since the shutdown takes the queued jobs out of the table ahead of its signal, such a worker finds its job gone there and the disarm decides nothing; it keeps the worker's return right by itself, should a signal ever come ahead of the removal. The test gives that state: it signals with the job still in the table. It rejects a worker whose guard fails the job at that return.
    #[tokio::test]
    async fn a_worker_that_sees_the_shutdown_leaves_its_queued_job_to_it() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "alpha beta")
            .unwrap();
        // The job is admitted while the component is open, and the held slot keeps its worker from starting it.
        let slot = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Query)
            .await
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("the open component must queue the job")
        };
        component.inner.closing.cancel();
        component.inner.tracker.close();
        component.inner.tracker.wait().await;
        assert_eq!(component.job_status(&job_id), Some("queued"));

        // The shutdown waits for the slot to go idle.
        drop(slot);
        component.shutdown().await.unwrap();
        assert_eq!(component.job_status(&job_id), None);
    }

    /// The shutdown takes the queued jobs out of the table ahead of its signal to the workers. It rejects the other order, under which a worker that a runtime drops behind the signal, without a poll, fails a job that the shutdown owns, and a dispatcher records a retry for it. The waker stands where such a worker's drop would: it runs inside the signal.
    #[tokio::test]
    async fn the_shutdown_removes_a_queued_job_ahead_of_its_signal() {
        struct AtTheSignal {
            component: Arc<LocalEmbeddingsComponent>,
            job_id: String,
            seen: Mutex<Option<Option<&'static str>>>,
        }
        impl std::task::Wake for AtTheSignal {
            fn wake(self: Arc<Self>) {
                let status = self.component.job_status(&self.job_id);
                self.seen.lock().unwrap().get_or_insert(status);
            }
        }
        let component = Arc::new(
            LocalEmbeddingsComponent::ready_with_engine(
                lane(),
                Arc::new(NoopEngine(1.0)),
                LocalEmbeddingsLimits {
                    max_queued_request_bytes: 8 * 1024 * 1024,
                    ..LocalEmbeddingsLimits::default()
                },
            )
            .unwrap(),
        );
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "alpha beta")
            .unwrap();
        let slot = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Query)
            .await
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("the open component must queue the job")
        };
        yield_until(|| component.inner.scheduler.waiting() == (0, 1)).await;
        assert_eq!(component.job_status(&job_id), Some("queued"));

        let at_the_signal = Arc::new(AtTheSignal {
            component: Arc::clone(&component),
            job_id,
            seen: Mutex::new(None),
        });
        let waker = std::task::Waker::from(Arc::clone(&at_the_signal));
        let mut signal = std::pin::pin!(component.inner.closing.cancelled());
        let mut context = std::task::Context::from_waker(&waker);
        assert!(signal.as_mut().poll(&mut context).is_pending());

        drop(slot);
        component.shutdown().await.unwrap();
        assert_eq!(*at_the_signal.seen.lock().unwrap(), Some(None));
    }

    /// The wire handler answers `cancelled` for a batch whose worker the runtime dropped at its spawn, as it does behind a closed admission. The handler is polled once behind the end of its runtime, under that runtime's handle. It rejects a handler that answers `queued` for a job that the guard has failed already.
    #[test]
    fn a_batch_behind_the_end_of_its_runtime_is_answered_as_cancelled() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits::default(),
        )
        .unwrap();
        let ready = component.ready_or_unavailable().unwrap();
        let items = vec![local_item("item", "text", protocol::sha256_hex(b"text"))];
        let key = protocol::canonical_request_key(&lane(), &items);
        let ctx = crate::handler::tests::request_context();
        let charge = ctx
            .try_reserve_resident(jobs::job_input_bytes(&key, &items))
            .unwrap();
        let handle = runtime.handle().clone();
        drop(runtime);

        let _context = handle.enter();
        let mut reply =
            std::pin::pin!(component.handle_batch(&ctx, ready, key.clone(), key, items, charge));
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let std::task::Poll::Ready(outcome) = reply.as_mut().poll(&mut context) else {
            panic!("the refusal needs no second poll")
        };
        let RequestOutcome::Error { code, message, .. } = outcome else {
            panic!("a batch that no worker will run is answered with an error")
        };
        assert_eq!(
            (code.as_str(), message.as_str()),
            ("cancelled", "the host is shutting down")
        );
    }

    /// A worker that a live runtime accepted and dropped before its first poll fails its job under the id that the submission returned: the job's guard waits in the handoff, which drops with the worker. It rejects a worker that takes its guard up only once it runs, whose job would stay queued for nobody.
    #[test]
    fn a_worker_dropped_before_its_first_poll_fails_its_job() {
        // The runtime is entered and never driven, so the worker is accepted and not polled.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits::default(),
        )
        .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "alpha beta")
            .unwrap();
        let job_id = {
            let _context = runtime.enter();
            let SubmitOutcome::Queued { job_id } =
                component.submit_admitted(&admitted, "item").unwrap()
            else {
                panic!("a runtime that lives accepts the worker")
            };
            job_id
        };
        assert_eq!(component.job_status(&job_id), Some("queued"));

        drop(runtime);
        assert_eq!(component.job_status(&job_id), Some("failed"));
        let PollOutcome::Failed { code, .. } =
            component.poll_admitted(&lane(), &job_id, "item", "alpha beta")
        else {
            panic!("a failed job answers a poll with its failure")
        };
        assert_eq!(code, "internal_error");
    }

    /// A submission that is refused at its worker's spawn leaves the table as it is: the earlier failed job of its own item still answers under its old id, a ready result at the retention limit is still served, and no job of the refused submission is retained. It rejects a submission that admits its job ahead of the spawn, which replaces the failed job, evicts the ready result and leaves a failed job that another submission of the item could meet as queued.
    #[test]
    fn a_submission_refused_at_its_spawn_leaves_the_table_as_it_is() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_retained_jobs: 2,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "alpha beta")
            .unwrap();
        let handle = runtime.handle().clone();
        let submit = |item: &str| {
            let _context = handle.enter();
            component.submit_admitted(&admitted, item).unwrap()
        };
        let queued = |outcome: SubmitOutcome| {
            let SubmitOutcome::Queued { job_id } = outcome else {
                panic!("a runtime that lives accepts the worker")
            };
            job_id
        };
        // One ready result and one failed job fill the retention limit of two.
        let kept = queued(submit("kept"));
        runtime.block_on(yield_until(|| component.job_status(&kept) == Some("ready")));
        let slot = runtime
            .block_on(component.inner.scheduler.acquire(scheduler::Class::Query))
            .unwrap();
        let lost = queued(submit("lost"));
        runtime.block_on(yield_until(|| {
            component.inner.scheduler.waiting() == (0, 1)
        }));
        drop(runtime);
        drop(slot);
        assert_eq!(component.job_status(&lost), Some("failed"));

        assert_eq!(submit("lost"), SubmitOutcome::Closing);
        assert_eq!(submit("fresh"), SubmitOutcome::Closing);

        let PollOutcome::Failed { code, .. } =
            component.poll_admitted(&lane(), &lost, "lost", "alpha beta")
        else {
            panic!("the earlier failed job answers under its old id")
        };
        assert_eq!(code, "internal_error");
        assert!(matches!(
            component.poll_admitted(&lane(), &kept, "kept", "alpha beta"),
            PollOutcome::Page(_)
        ));
        let fresh = local_key(&lane(), "fresh", &protocol::sha256_hex(b"alpha beta"));
        assert!(!component.inner.jobs.key_is_retained(&fresh));
    }

    /// A worker that finds its lane failed fails the job with the lane's code and returns with its guard armed; the guard's late failure leaves that code. It rejects a guard that writes the retryable code over a settled job, for which a dispatcher would retry an input that the lane refused for good.
    #[tokio::test]
    async fn a_worker_that_finds_the_lane_failed_keeps_the_lanes_code() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let slot = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Query)
            .await
            .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "alpha beta")
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("the submit must queue")
        };
        // The lane fails while the worker waits for the slot, so the worker takes the lane's return and never starts the job.
        yield_until(|| component.inner.scheduler.waiting() == (0, 1)).await;
        mark_failing(&component.inner, "test failure".to_owned());
        drop(slot);
        component.inner.tracker.close();
        component.inner.tracker.wait().await;
        let PollOutcome::Failed { code, message } =
            component.poll_admitted(&lane(), &job_id, "item", "alpha beta")
        else {
            panic!("a job behind a failed lane answers a poll with its failure")
        };
        assert_eq!(
            (code.as_str(), message.as_str()),
            ("artifact_invalid", "test failure")
        );
    }

    #[test]
    fn retained_local_conflict_precedes_input_budget_refusal() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_jobs: 1,
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .unwrap();
        let admitted = component
            .preflight_embedding_for_lane(&lane(), "expected payload")
            .unwrap();
        let expected_digest = protocol::sha256_hex(admitted.text().as_bytes());
        let key = local_key(&lane(), "item", &expected_digest);
        let conflicting_digest = protocol::sha256_hex(b"different payload");
        assert!(matches!(
            component.inner.jobs.admit_uncharged_for_tests(
                key,
                vec![local_item(
                    "different",
                    "different payload",
                    conflicting_digest,
                )],
                1,
            ),
            jobs::AdmitOutcome::Admitted { .. }
        ));
        let saturation = component
            .inner
            .local_inputs
            .try_charge(component.inner.local_inputs.available())
            .unwrap();

        assert_eq!(
            component.submit_admitted(&admitted, "item").unwrap(),
            SubmitOutcome::Refused("idempotency_conflict")
        );

        component.inner.jobs.clear();
        drop(saturation);
    }

    #[test]
    fn an_unready_lane_reports_its_reason_without_panicking() {
        let component = LocalEmbeddingsComponent::unsupported("local_embeddings_unsupported");
        match component.embed_blocking(&["x"]) {
            Err(InferenceError::Artifact(reason)) => {
                assert_eq!(reason, "local_embeddings_unsupported")
            }
            other => panic!("expected an artifact error, got {other:?}"),
        }
        let component = LocalEmbeddingsComponent::new(None);
        match component.embed_blocking(&["x"]) {
            Err(InferenceError::Artifact(reason)) => assert_eq!(reason, "not initialized"),
            other => panic!("expected an artifact error, got {other:?}"),
        }
    }

    #[test]
    fn embed_blocking_shares_the_cpu_permit_and_reports_a_held_lane() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .expect("limits validate");
        let held = component
            .inner
            .scheduler
            .try_acquire()
            .expect("the lane slot is free");
        match component.embed_blocking(&["x"]) {
            Err(InferenceError::Artifact(reason)) => assert_eq!(reason, BUSY_REASON),
            other => panic!("expected a busy artifact error, got {other:?}"),
        }
        drop(held);
        assert_eq!(
            component
                .embed_blocking(&["x"])
                .expect("released lane embeds"),
            vec![vec![1.0]]
        );
        assert!(component.inner.scheduler.try_acquire().is_some());
    }

    /// A configured lane that is initialized and idle. The tests give it loads of their own.
    async fn idle_lane() -> LocalEmbeddingsComponent {
        let component = LocalEmbeddingsComponent::new(Some(LocalEmbeddingsConfig {
            bundle_dir: PathBuf::from("/nonexistent/bundle"),
            bundle_manifest_sha256: None,
            ort_library: PathBuf::from("/nonexistent/runtime"),
            ort_library_sha256: "ab".repeat(32),
            limits: LocalEmbeddingsLimits::default(),
        }));
        component.initialize().await.unwrap();
        assert!(matches!(component.status(), LocalEmbeddingsStatus::Idle));
        component
    }

    type Load = Box<dyn FnOnce() -> Result<ReadyLane, InferenceError> + Send>;

    /// Counts the loads that ran and holds each until its sender is gone.
    fn held_loads() -> (
        Arc<std::sync::atomic::AtomicUsize>,
        std::sync::mpsc::Sender<()>,
        impl Fn() -> Load,
    ) {
        let ran = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (release, held) = std::sync::mpsc::channel::<()>();
        let held = Arc::new(Mutex::new(held));
        let count = Arc::clone(&ran);
        let load = move || -> Load {
            let (ran, held) = (Arc::clone(&count), Arc::clone(&held));
            Box::new(move || {
                ran.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let _ = held.lock().unwrap().recv();
                Err(InferenceError::Artifact("the held load".to_owned()))
            })
        };
        (ran, release, load)
    }

    /// Every ask during a load finds that load, also behind a second `initialize`, which leaves a lane that has begun as it is.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn many_asks_begin_one_load() {
        use std::sync::atomic::Ordering::SeqCst;
        let component = idle_lane().await;
        let (ran, release, load) = held_loads();
        component.begin_load(load());
        yield_until(|| ran.load(SeqCst) == 1).await;
        component.begin_load(load());
        component.clone().initialize().await.unwrap();
        component.begin_load(load());
        assert!(matches!(
            component.status(),
            LocalEmbeddingsStatus::Starting
        ));
        drop(release);
        component.inner.tracker.close();
        component.inner.tracker.wait().await;
        assert_eq!(ran.load(SeqCst), 1);
        component.initialize().await.unwrap();
        match component.status() {
            LocalEmbeddingsStatus::Disabled { reason } => assert_eq!(reason, "the held load"),
            other => panic!("the load has settled the lane, got {other:?}"),
        }
    }

    /// A shutdown that waits for something else refuses a load while the lane is still idle, and leaves a state that no later call takes back.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn no_load_begins_behind_a_shutdown() {
        use std::sync::atomic::Ordering::SeqCst;
        let component = idle_lane().await;
        let (ran, release, load) = held_loads();
        drop(release);
        let busy = component.inner.tracker.token();
        let stopping = component.clone();
        let shutdown = tokio::spawn(async move { stopping.shutdown().await });
        yield_until(|| component.inner.closing.is_cancelled()).await;
        assert!(matches!(component.status(), LocalEmbeddingsStatus::Idle));
        component.begin_load(load());
        assert!(matches!(component.status(), LocalEmbeddingsStatus::Idle));
        drop(busy);
        shutdown.await.unwrap().unwrap();
        component.initialize().await.unwrap();
        component.begin_load(load());
        match component.status() {
            LocalEmbeddingsStatus::Disabled { reason } => assert_eq!(reason, SHUT_DOWN_REASON),
            other => panic!("a drained lane must be disabled, got {other:?}"),
        }
        assert_eq!(ran.load(SeqCst), 0);
    }

    /// A reason is a text for people. One that reads as that of a lane before `initialize` makes no such lane.
    #[tokio::test]
    async fn initialize_leaves_an_unsupported_lane_whatever_its_reason() {
        let component = LocalEmbeddingsComponent::unsupported(NOT_INITIALIZED);
        component.initialize().await.unwrap();
        match component.status() {
            LocalEmbeddingsStatus::Disabled { reason } => assert_eq!(reason, NOT_INITIALIZED),
            other => panic!("an unsupported lane stays as it is, got {other:?}"),
        }
    }

    fn a_route() -> (RouteHandle, RouteIdentity) {
        let route = RouteHandle {
            channel: 1,
            epoch: 1,
        };
        let identity = RouteIdentity {
            project_root: PathBuf::from("/"),
            harness: "test".to_owned(),
            session: "test".to_owned(),
            principal: None,
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
            provider_addresses: Default::default(),
        };
        (route, identity)
    }

    /// A load that panics, one asked for where no runtime is, one whose runtime is gone and one that gets no thread each leave the lane failing: it says so to a bind and in its health, and it shuts down.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_load_without_an_answer_leaves_the_lane_failing() {
        let panics = || -> Result<ReadyLane, InferenceError> { panic!("the loader") };
        let gone = {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .unwrap();
            let handle = runtime.handle().clone();
            runtime.shutdown_background();
            handle
        };
        // No address space holds a stack of that size, so the runtime lives and none of its threads can start.
        let starved = tokio::runtime::Builder::new_current_thread()
            .thread_stack_size(1 << 60)
            .build()
            .unwrap();
        for case in [
            "a panic",
            "no runtime",
            "a runtime that is gone",
            "no thread",
        ] {
            let component = idle_lane().await;
            let asked = component.clone();
            match case {
                "a panic" => asked.begin_load(panics),
                "no runtime" => std::thread::spawn(move || asked.require()).join().unwrap(),
                "no thread" => {
                    let _entered = starved.enter();
                    asked.require();
                }
                _ => {
                    let _entered = gone.enter();
                    asked.require();
                }
            }
            yield_until(|| !matches!(component.status(), LocalEmbeddingsStatus::Starting)).await;
            match component.status() {
                LocalEmbeddingsStatus::Failing { reason } => {
                    assert_eq!(reason, "the lane's load ended abnormally", "{case}")
                }
                other => panic!("{case}: {other:?}"),
            }
            let (route, identity) = a_route();
            assert!(matches!(
                component.bind(route, identity).await,
                BindOutcome::Reject { code, .. } if code == "artifact_invalid"
            ));
            let health = component.health().await;
            assert_eq!(health.status, HealthStatus::Failing, "{case}");
            assert_eq!(
                health.metrics.unwrap()["local_embeddings_state"],
                "degraded",
                "{case}"
            );
            tokio::time::timeout(std::time::Duration::from_secs(10), component.shutdown())
                .await
                .expect("a failed lane shuts down")
                .unwrap();
        }
        // The job without a thread lies in this runtime's queue up to here.
        starved.shutdown_background();
    }

    #[tokio::test]
    async fn shutdown_disables_the_lane_for_late_callers() {
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits {
                max_queued_request_bytes: 8 * 1024 * 1024,
                ..LocalEmbeddingsLimits::default()
            },
        )
        .expect("limits validate");
        assert!(matches!(
            component.status(),
            LocalEmbeddingsStatus::Ready(_)
        ));

        component.shutdown().await.expect("shutdown drains cleanly");

        match component.status() {
            LocalEmbeddingsStatus::Disabled { reason } => assert_eq!(reason, SHUT_DOWN_REASON),
            other => panic!("a drained lane must be disabled, got {other:?}"),
        }
        let (route, identity) = a_route();
        assert!(matches!(
            component.bind(route, identity).await,
            BindOutcome::Reject { code, .. } if code == "artifact_invalid"
        ));
        assert_eq!(component.health().await.status, HealthStatus::Degraded);
        match component.embed_blocking(&["x"]) {
            Err(InferenceError::Artifact(reason)) => assert_eq!(reason, SHUT_DOWN_REASON),
            other => panic!("a drained lane must refuse to embed, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn local_jobs_are_keyed_by_the_admitting_lane() {
        let lane_a = lane();
        let mut lane_b = lane_a.clone();
        lane_b.model = "replacement".to_owned();
        lane_b.fingerprint = "b2".repeat(32);
        lane_b.table_epoch += 1;
        let component = LocalEmbeddingsComponent::ready_with_engine(
            lane_a.clone(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits::default(),
        )
        .unwrap();
        let permit = component
            .inner
            .scheduler
            .acquire(scheduler::Class::Query)
            .await
            .unwrap();
        let mut jobs = Vec::new();
        for identity in [&lane_a, &lane_b] {
            let admitted = component
                .preflight_embedding(EmbeddingInputLimits::of_lane(identity), "same text")
                .unwrap();
            let submitted = component.submit_admitted(&admitted, "same-item").unwrap();
            assert_eq!(
                component.submit_admitted(&admitted, "same-item").unwrap(),
                submitted,
                "a retained job is idempotent within its lane"
            );
            let SubmitOutcome::Queued { job_id } = submitted else {
                panic!("submission must queue")
            };
            jobs.push(job_id);
            component
                .replace_ready_with_engine_for_test(lane_b.clone(), Arc::new(NoopEngine(-1.0)))
                .unwrap();
        }
        assert_ne!(
            jobs[0], jobs[1],
            "a replacement lane must get a distinct job"
        );
        drop(permit);
        component.inner.tracker.close();
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            component.inner.tracker.wait(),
        )
        .await
        .unwrap();
        mark_failing(&component.inner, "test failure".to_owned());
        for ((identity, job), expected) in
            [&lane_a, &lane_b].into_iter().zip(&jobs).zip([1.0, -1.0])
        {
            let PollOutcome::Page(page) =
                component.poll_admitted(identity, job, "same-item", "same text")
            else {
                panic!("settled jobs must remain pollable under their admitted lane")
            };
            assert_eq!(
                page.vectors[0].2.as_ref(),
                &[expected],
                "worker must retain its engine"
            );
            let other_job = if job == &jobs[0] { &jobs[1] } else { &jobs[0] };
            assert!(matches!(
                component.poll_admitted(identity, other_job, "same-item", "same text"),
                PollOutcome::KeyMismatch
            ));
        }
    }

    #[tokio::test]
    async fn wire_key_cannot_poll_local_job() {
        let identity = lane();
        let component = LocalEmbeddingsComponent::ready_with_engine(
            identity.clone(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits::default(),
        )
        .unwrap();
        let admitted = component
            .preflight_embedding(EmbeddingInputLimits::of_lane(&identity), "text")
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("submission must queue")
        };
        component.inner.tracker.close();
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            component.inner.tracker.wait(),
        )
        .await
        .unwrap();
        assert!(matches!(
            component.poll_admitted(&identity, &job_id, "item", "text"),
            PollOutcome::Page(_)
        ));
        let wire_key = protocol::canonical_request_key(
            &identity,
            &[local_item("item", "text", protocol::sha256_hex(b"text"))],
        );
        assert!(
            matches!(
                component.inner.jobs.poll(&job_id, &wire_key, None),
                PollOutcome::KeyMismatch
            ),
            "a wire canonical key must not poll a local job"
        );
    }

    #[test]
    fn load_failures_route_invariants_to_failing_and_artifacts_to_disabled() {
        match lane_state_after_load(Err(InferenceError::Invariant("bad norm".to_owned()))) {
            LaneState::Failing { reason } => assert_eq!(reason, "bad norm"),
            _ => panic!("an invariant failure must mark the lane failing"),
        }
        match lane_state_after_load(Err(InferenceError::Artifact("missing".to_owned()))) {
            LaneState::Disabled { reason } => assert_eq!(reason, "missing"),
            _ => panic!("an artifact failure must disable the lane"),
        }
        assert!(matches!(
            lane_state_after_load(Ok(ReadyLane::new(Arc::new(NoopEngine(1.0)), lane()))),
            LaneState::Ready(_)
        ));
    }

    #[tokio::test]
    async fn local_poll_uses_frozen_identity_even_when_the_lane_fails() {
        let identity = lane();
        let component = LocalEmbeddingsComponent::ready_with_engine(
            identity.clone(),
            Arc::new(NoopEngine(1.0)),
            LocalEmbeddingsLimits::default(),
        )
        .unwrap();
        let admitted = component
            .preflight_embedding(EmbeddingInputLimits::of_lane(&identity), "text")
            .unwrap();
        let SubmitOutcome::Queued { job_id } =
            component.submit_admitted(&admitted, "item").unwrap()
        else {
            panic!("submission must queue")
        };
        component.inner.tracker.close();
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            component.inner.tracker.wait(),
        )
        .await
        .unwrap();
        mark_failing(&component.inner, "test failure".to_owned());
        let PollOutcome::Page(page) = component.poll_admitted(&identity, &job_id, "item", "text")
        else {
            panic!("settled result must not depend on lane availability")
        };
        assert_eq!(page.vectors[0].2.as_ref(), &[1.0]);
        let mut wrong_lane = identity.clone();
        wrong_lane.table_epoch += 1;
        for (lane, item, text) in [
            (&wrong_lane, "item", "text"),
            (&identity, "other", "text"),
            (&identity, "item", "other"),
        ] {
            assert!(matches!(
                component.poll_admitted(lane, &job_id, item, text),
                PollOutcome::KeyMismatch
            ));
        }
    }

    struct GatedCountEngine {
        entered: std::sync::mpsc::Sender<()>,
        release: std::sync::Mutex<std::sync::mpsc::Receiver<InferenceError>>,
    }

    impl EmbeddingEngine for GatedCountEngine {
        fn embed(&self, _texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
            Err(InferenceError::Artifact("artifact fault".to_owned()))
        }

        fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
            if text == "artifact" {
                return Err(InferenceError::Artifact("count artifact fault".to_owned()));
            }
            self.entered.send(()).expect("test observes entry");
            let error = self
                .release
                .lock()
                .expect("release receiver")
                .recv()
                .expect("injected counter panic: release channel closed");
            Err(error)
        }
    }

    fn gated_count_component() -> (
        Arc<LocalEmbeddingsComponent>,
        std::sync::mpsc::Receiver<()>,
        std::sync::mpsc::Sender<InferenceError>,
    ) {
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let component = Arc::new(
            LocalEmbeddingsComponent::ready_with_engine(
                lane(),
                Arc::new(GatedCountEngine {
                    entered: entered_tx,
                    release: std::sync::Mutex::new(release_rx),
                }),
                LocalEmbeddingsLimits {
                    max_queued_request_bytes: 8 * 1024 * 1024,
                    ..LocalEmbeddingsLimits::default()
                },
            )
            .expect("limits validate"),
        );
        (component, entered_rx, release_tx)
    }

    #[test]
    fn frozen_preflight_settles_count_failures_and_panics() {
        for error in [
            InferenceError::Input("private input".to_owned()),
            InferenceError::Execution("private input".to_owned()),
            InferenceError::Artifact("private input".to_owned()),
            InferenceError::Invariant("private input".to_owned()),
        ] {
            let kind = InferenceFailureKind::from(&error);
            let (component, _entered, release) = gated_count_component();
            release.send(error).unwrap();
            assert_eq!(
                component.preflight_embedding_for_lane(&lane(), "private input"),
                Err(DenseUnavailable::CountUnavailable(kind))
            );
            match (kind, component.status()) {
                (
                    InferenceFailureKind::Input | InferenceFailureKind::Execution,
                    LocalEmbeddingsStatus::Ready(_),
                ) => {}
                (InferenceFailureKind::Artifact, LocalEmbeddingsStatus::Disabled { reason }) => {
                    assert_eq!(reason, "token counting declared the artifact unusable");
                }
                (InferenceFailureKind::Invariant, LocalEmbeddingsStatus::Failing { reason }) => {
                    assert_eq!(reason, "token counting failed an invariant");
                }
                (_, state) => panic!("unexpected state for {kind:?}: {state:?}"),
            }
        }

        let (component, _entered, release) = gated_count_component();
        drop(release);
        assert_eq!(
            component.preflight_embedding_for_lane(&lane(), "private input"),
            Err(DenseUnavailable::CountUnavailable(
                InferenceFailureKind::Invariant
            ))
        );
        let LocalEmbeddingsStatus::Failing { reason } = component.status() else {
            panic!("a counter panic quarantines the frozen lane");
        };
        assert_eq!(reason, "token counting panicked");
    }

    #[tokio::test]
    async fn a_count_failure_that_settles_after_shutdown_preserves_the_terminal_state() {
        let (component, entered_rx, release_tx) = gated_count_component();
        let budget = std::time::Duration::from_secs(5);
        let limits = EmbeddingInputLimits::of_lane(&lane());
        let counting = {
            let component = Arc::clone(&component);
            tokio::task::spawn_blocking(move || component.preflight_embedding(limits, "alpha beta"))
        };
        entered_rx
            .recv_timeout(budget)
            .expect("the count is entered");

        let shutdown = tokio::time::timeout(budget, component.shutdown()).await;
        let stopped = component.status();

        release_tx
            .send(InferenceError::Invariant("count overflowed".to_owned()))
            .expect("the count is released");
        let refusal = tokio::time::timeout(budget, counting)
            .await
            .expect("the released count completes within the budget")
            .expect("the counting thread joins")
            .expect_err("an invariant count fails the preflight");
        shutdown
            .expect("shutdown must not wait for the blocked count")
            .expect("shutdown drains cleanly");
        match stopped {
            LocalEmbeddingsStatus::Disabled { reason } => assert_eq!(reason, SHUT_DOWN_REASON),
            other => panic!("a drained lane must be disabled, got {other:?}"),
        }
        assert_eq!(
            refusal,
            DenseUnavailable::CountUnavailable(InferenceFailureKind::Invariant)
        );
        match component.status() {
            LocalEmbeddingsStatus::Disabled { reason } => assert_eq!(
                reason, SHUT_DOWN_REASON,
                "a late count failure must not overwrite completed shutdown"
            ),
            other => panic!("the terminal shutdown state must survive, got {other:?}"),
        }
        assert_eq!(component.health().await.status, HealthStatus::Degraded);
    }

    #[tokio::test]
    async fn a_count_invariant_escalates_runtime_disablement() {
        for artifact_source in ["inference", "count"] {
            let (component, entered_rx, release_tx) = gated_count_component();
            let budget = std::time::Duration::from_secs(5);
            let limits = EmbeddingInputLimits::of_lane(&lane());
            let counting = {
                let component = Arc::clone(&component);
                tokio::task::spawn_blocking(move || {
                    component.preflight_embedding(limits, "alpha beta")
                })
            };
            entered_rx
                .recv_timeout(budget)
                .expect("the count is entered");
            if artifact_source == "inference" {
                assert!(matches!(
                    component.embed_blocking(&["alpha"]),
                    Err(InferenceError::Artifact(_))
                ));
            } else {
                assert_eq!(
                    component.preflight_embedding(limits, "artifact"),
                    Err(DenseUnavailable::CountUnavailable(
                        InferenceFailureKind::Artifact
                    ))
                );
            }
            assert!(matches!(
                component.status(),
                LocalEmbeddingsStatus::Disabled { .. }
            ));
            release_tx
                .send(InferenceError::Invariant("count overflowed".to_owned()))
                .expect("the count is released");
            let result = tokio::time::timeout(budget, counting)
                .await
                .expect("the count completes")
                .expect("the count does not panic");
            assert_eq!(
                result,
                Err(DenseUnavailable::CountUnavailable(
                    InferenceFailureKind::Invariant
                ))
            );
            assert!(
                matches!(component.status(), LocalEmbeddingsStatus::Failing { .. }),
                "an invariant must escalate {artifact_source} disablement: {:?}",
                component.status()
            );
            assert_eq!(component.health().await.status, HealthStatus::Failing);
        }
    }

    #[tokio::test]
    async fn a_counter_panic_is_quarantined_as_a_content_free_invariant() {
        let (component, entered_rx, release_tx) = gated_count_component();
        let budget = std::time::Duration::from_secs(5);
        let limits = EmbeddingInputLimits::of_lane(&lane());
        let counting = {
            let component = Arc::clone(&component);
            tokio::task::spawn_blocking(move || component.preflight_embedding(limits, "alpha beta"))
        };
        entered_rx
            .recv_timeout(budget)
            .expect("the count is entered");
        drop(release_tx);
        let result = tokio::time::timeout(budget, counting)
            .await
            .expect("the count completes")
            .expect("preflight must contain a backend panic");
        assert_eq!(
            result,
            Err(DenseUnavailable::CountUnavailable(
                InferenceFailureKind::Invariant
            ))
        );
        let LocalEmbeddingsStatus::Failing { reason } = component.status() else {
            panic!("a counter panic quarantines the lane");
        };
        assert_eq!(reason, "token counting panicked");
        assert_eq!(component.health().await.status, HealthStatus::Failing);
        assert_eq!(
            component.preflight_embedding(limits, "alpha beta"),
            Err(DenseUnavailable::LaneUnavailable {
                state: LaneUnavailableState::Failing
            })
        );
    }
}
