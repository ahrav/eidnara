//! Kernel health projection: a sampler task reads `KernelStore::facts` on a
//! timer and publishes one immutable snapshot; `health()` loads the snapshot
//! and reads no more of the store than its refused commits, which are in memory.

use std::sync::Arc;
use std::time::{Duration, Instant};

use arc_swap::ArcSwap;
use kernel::{KernelFacts, KernelStore, MAIN_FILE_WARN_BYTES, commit_refusal::CommitTransition};
use serde::Serialize;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::serving::lag_threshold_tripped;
use super::{KernelOpenCoordinator, KernelState, UnavailableReason};

pub const SAMPLE_INTERVAL: Duration = Duration::from_secs(30);
pub const SAMPLE_RETRY_INTERVAL: Duration = Duration::from_secs(5);
/// A `Ready` block published longer ago than this reads as unavailable: ten
/// steady intervals leaves room for slow artifact walks while still exposing a
/// sampler that has stopped publishing. Measured on the monotonic clock, so a
/// wall-clock step neither hides nor fakes a stall.
pub const SAMPLE_STALE_AFTER: Duration = Duration::from_secs(300);

/// The `kernel` block under `metrics.components.eidnara.metrics`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KernelHealthBlock {
    pub kernel_state: KernelState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unavailable_reason: Option<UnavailableReason>,
    /// Milliseconds since the epoch when the facts were sampled; `None` until
    /// the first sample lands.
    pub sampled_at_ms: Option<i64>,
    #[serde(flatten)]
    pub facts: Option<KernelFactsBlock>,
    /// The open store's latch where a failed or a stale sample proves it; facts carry the member themselves.
    #[serde(
        rename = "artifact_ingestion_fail_closed",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub latched: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KernelFactsBlock {
    pub core_file_bytes: u64,
    pub core_file_warn: bool,
    pub artifact_usage_bytes: u64,
    pub artifact_cap_bytes: u64,
    pub artifact_warn: bool,
    /// The artifact store has latched: each new artifact ingest is refused until the store is opened again.
    pub artifact_ingestion_fail_closed: bool,
    pub outbox_position_lag: Option<i64>,
    pub oldest_unconsumed_age_ms: Option<i64>,
    pub retained_outbox_rows: u64,
    pub required_consumer_count: u64,
    pub lag_threshold_tripped: bool,
}

impl KernelFactsBlock {
    /// Every lag field, including the threshold verdict, comes from the one
    /// outbox snapshot inside `facts`, so the displayed lag and the flag agree.
    /// The sampler reads `facts` over the consumers a read is judged by, so
    /// the block and a gated read report one verdict.
    pub fn from_facts(facts: &KernelFacts) -> Self {
        let lag = &facts.outbox_lag;
        Self {
            core_file_bytes: facts.main_file_bytes,
            core_file_warn: facts.main_file_bytes >= MAIN_FILE_WARN_BYTES,
            artifact_usage_bytes: facts.artifact_budget.usage_bytes,
            artifact_cap_bytes: facts.artifact_budget.cap_bytes,
            artifact_warn: facts.artifact_budget.warn,
            artifact_ingestion_fail_closed: facts.artifact_ingestion_fail_closed,
            outbox_position_lag: lag.position_lag,
            oldest_unconsumed_age_ms: lag.oldest_unconsumed_age_ms,
            retained_outbox_rows: facts.retained_outbox_rows,
            required_consumer_count: lag.consumer_count,
            lag_threshold_tripped: lag_threshold_tripped(lag),
        }
    }
}

impl KernelHealthBlock {
    /// Whether this block alone downgrades the daemon's health status. An
    /// empty required-consumer set does not: it is reported as a readiness
    /// warning only.
    pub fn degrades_health(&self) -> bool {
        self.kernel_state != KernelState::Ready
            || self
                .facts
                .as_ref()
                .is_some_and(|facts| facts.lag_threshold_tripped)
    }

    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).expect("kernel health block serializes")
    }

    fn ready(sampled_at_ms: i64, facts: KernelFactsBlock) -> Self {
        Self {
            kernel_state: KernelState::Ready,
            unavailable_reason: None,
            sampled_at_ms: Some(sampled_at_ms),
            facts: Some(facts),
            latched: false,
        }
    }

    /// Health must not read a failed sample as a healthy `Ready` store.
    fn sample_failed(sampled_at_ms: i64, latched: bool) -> Self {
        Self {
            kernel_state: KernelState::Unavailable,
            unavailable_reason: Some(UnavailableReason::StoreUnavailable),
            sampled_at_ms: Some(sampled_at_ms),
            facts: None,
            latched,
        }
    }

    /// The block a reader reports in place of a stale `Ready` block: unavailable,
    /// with the stale sample time preserved so the age stays visible.
    pub fn stale(sampled_at_ms: Option<i64>, latched: bool) -> Self {
        Self {
            kernel_state: KernelState::Unavailable,
            unavailable_reason: Some(UnavailableReason::StoreUnavailable),
            sampled_at_ms,
            facts: None,
            latched,
        }
    }
}

/// One published block plus the monotonic instant after which a `Ready` block
/// is stale.
pub(crate) struct PublishedBlock {
    pub(crate) block: KernelHealthBlock,
    stale_at: Instant,
}

impl PublishedBlock {
    /// `sampled` is when the block's facts were read, so a walk that already
    /// ran past the bound publishes a block that is stale on arrival.
    fn sampled_at(block: KernelHealthBlock, sampled: Instant) -> Self {
        Self {
            block,
            stale_at: sampled + SAMPLE_STALE_AFTER,
        }
    }

    pub(crate) fn is_stale(&self) -> bool {
        self.block.kernel_state == KernelState::Ready && Instant::now() >= self.stale_at
    }

    /// The block readers report: the published block, or its stale projection
    /// once a `Ready` block has outlived [`SAMPLE_STALE_AFTER`]. The `bool`
    /// is whether the projection applied.
    pub(crate) fn reported(&self) -> (KernelHealthBlock, bool) {
        if self.is_stale() {
            let facts = self.block.facts.as_ref();
            let latched = facts.is_some_and(|facts| facts.artifact_ingestion_fail_closed);
            let stale = KernelHealthBlock::stale(self.block.sampled_at_ms, latched);
            (stale, true)
        } else {
            (self.block.clone(), false)
        }
    }
}

/// Published projection the sampler writes and `health()` reads.
pub(crate) struct KernelHealthProjection {
    snapshot: ArcSwap<PublishedBlock>,
}

impl KernelHealthProjection {
    pub(crate) fn new() -> Self {
        Self {
            snapshot: ArcSwap::from_pointee(PublishedBlock::sampled_at(
                KernelHealthBlock {
                    kernel_state: KernelState::Starting,
                    unavailable_reason: None,
                    sampled_at_ms: None,
                    facts: None,
                    latched: false,
                },
                Instant::now(),
            )),
        }
    }

    pub(crate) fn load(&self) -> Arc<PublishedBlock> {
        self.snapshot.load_full()
    }

    pub(crate) fn publish(&self, block: KernelHealthBlock, sampled: Instant) {
        self.snapshot
            .store(Arc::new(PublishedBlock::sampled_at(block, sampled)));
    }

    /// Moves the current block's stale deadline to now.
    #[cfg(feature = "test-support")]
    pub(crate) fn expire(&self) {
        self.snapshot.rcu(|current| PublishedBlock {
            block: current.block.clone(),
            stale_at: Instant::now(),
        });
    }
}

impl KernelOpenCoordinator {
    /// Current phase without facts; the sampler fills the facts in.
    fn phase_block(&self, sampled_at_ms: Option<i64>) -> KernelHealthBlock {
        let state = self.state();
        KernelHealthBlock {
            kernel_state: state,
            unavailable_reason: (state == KernelState::Unavailable)
                .then(|| self.unavailable_reason()),
            sampled_at_ms,
            facts: None,
            latched: false,
        }
    }

    /// Republishes the phase with no facts, for transitions that happen
    /// between samples such as open failure or shutdown.
    pub(crate) fn publish_phase(&self) {
        let sampled_at_ms = self.health.load().block.sampled_at_ms;
        self.health
            .publish(self.phase_block(sampled_at_ms), Instant::now());
    }

    /// `cancel` is checked by the blocking sampler so shutdown can stop an
    /// in-progress sample.
    pub(crate) async fn sample(&self, now_ms: i64, cancel: &CancellationToken) -> bool {
        let store = match self.kernel_store() {
            Ok(store) => store,
            Err(_) => {
                self.publish_phase();
                return false;
            }
        };
        let started = Instant::now();
        let cancel = cancel.clone();
        let unserved = self.unserved_consumers();
        let latch = Arc::clone(&store);
        let worker = tokio::task::spawn_blocking(move || {
            store
                .facts_unless(now_ms, unserved, &|| cancel.is_cancelled())
                .map(|facts| facts.as_ref().map(KernelFactsBlock::from_facts))
        });
        let block = match worker.await {
            Ok(Ok(Some(facts))) => KernelHealthBlock::ready(now_ms, facts),
            Ok(Ok(None)) => return false,
            Ok(Err(error)) => {
                reportln!("daemon: kernel facts sample failed: {error:?}");
                KernelHealthBlock::sample_failed(now_ms, latch.artifact_ingestion_fail_closed())
            }
            // A worker panic must not end the sampler; the next tick retries.
            Err(error) => {
                reportln!("daemon: kernel facts sampler worker failed: {error}");
                KernelHealthBlock::sample_failed(now_ms, latch.artifact_ingestion_fail_closed())
            }
        };
        let sampled = block.facts.is_some();
        // The store may have been replaced while the worker ran; the phase wins.
        self.publish_if_ready(block, started) && sampled
    }

    pub(crate) async fn run_sampler(self: Arc<Self>, cancel: CancellationToken) {
        loop {
            let sampled = tokio::select! {
                _ = cancel.cancelled() => return,
                sampled = self.sample(crate::now_ms(), &cancel) => sampled,
            };
            let interval = if sampled {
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
    /// `block` as an answer carries it: with what the open store says at this answer of its refused intent commits,
    /// which no sample holds. A block without a sample's facts carries the member as `true` alone, since its absence
    /// means unknown.
    pub(crate) fn answer_json(&self, block: &KernelHealthBlock) -> Value {
        let mut answer = block.to_json();
        if let Ok(store) = self.kernel_store() {
            match store.refused_commits() {
                Some(refused) => {
                    answer["commit_refused_for_storage"] = true.into();
                    answer["commit_refusal_cause"] = refused.cause.as_str().into();
                }
                None if block.facts.is_some() => {
                    answer["commit_refused_for_storage"] = false.into();
                }
                None => {}
            }
        }
        answer
    }
}

/// `store` with the daemon as its observer: the log gets a line at the first intent commit refused for storage and one
/// at the first that lands behind it. The writer behind [`host_runtime::reportln`] never waits and drops a line that
/// the log refuses, so no line can hold or end a commit. A latch that the same call sets behind the commit's end, at the
/// cleanup of a refused ingest, comes too late for the first line.
pub(super) fn observed(store: KernelStore) -> KernelStore {
    store.observe_refused_commits(|store, transition| {
        let restart = if store.artifact_ingestion_fail_closed() {
            "the artifact store is latched and needs a restart"
        } else {
            "no restart is needed"
        };
        match transition {
            CommitTransition::Refused(refused) => reportln!(
                "daemon: kernel store refused a commit for storage ({}); inspect the data volume, {restart}",
                refused.cause.as_str()
            ),
            CommitTransition::Landed(refused) => {
                let first = chrono::DateTime::from_timestamp_millis(refused.first_at_ms)
                    .unwrap_or_default()
                    .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
                reportln!(
                    "daemon: kernel store takes commits again, {} refused for storage since {first}; {restart}",
                    refused.count
                );
            }
        }
    });
    store
}
