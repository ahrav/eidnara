//! One breaker for every model run that the daemon starts through the supervisor.
//!
//! Each producer of the daemon (the History Summarizer's fold, the block-order judging, the classifier, the
//! MemoryReviewer's host path) decides by itself when to run failed work again, and none of them knows what the
//! others were just told. A provider that refuses is therefore asked again by each session and each kind of work on
//! its own schedule, and every such run starts a harness that sends the request several times more by its own
//! retries. [`ProviderBreakerBackend`] stands at the one place all of those runs pass: after a run that the provider
//! refused or did not answer, the next runs of the same harness, provider and model end at once, with no harness started,
//! with the refused run's own failure and the rest of the pause as its `retry_after_secs`. So each producer and each
//! surface reads a paused run as the refusal it stands for, the producers already read that field, and no wire shape
//! changes.
//!
//! The pause is the provider's own `retry_after_secs` where the refused run carried one, and otherwise
//! [`BASE_PAUSE`], doubled for each further refused run in a row and held at [`MAX_PAUSE`]. Behind the pause the next
//! run goes out as the probe. A completed run closes the breaker. A run that failed for what the request itself held
//! (`Permanent`, `ContextOverflow`) or for the credential source (`SourceFailed`, which has a cooldown of its own)
//! says nothing of the provider's state and changes nothing, and neither does a run that was cancelled.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use super::backend::{
    BackendError, BackendFuture, BackendRequest, BackendTerminal, ContextCapabilities, ErrorClass,
    EventSink, Harness, LlmExecutionBackend,
};
use crate::handler::RunnerQuestion;

/// The pause behind the first refused run where the provider named no wait.
pub const BASE_PAUSE: Duration = Duration::from_secs(60);
/// The longest pause that the doubling reaches.
pub const MAX_PAUSE: Duration = Duration::from_secs(15 * 60);
/// The longest wait that is taken from a provider's `retry_after_secs`.
pub const MAX_PROVIDER_WAIT: Duration = Duration::from_secs(60 * 60);

#[derive(Default)]
struct Breaker {
    refused_in_a_row: u32,
    paused_until: Option<Instant>,
    /// What the provider last refused with, which each paused run ends with in its turn.
    refusal: Option<BackendError>,
}

/// A harness, a provider and a model: a provider counts its limits by model, so a refused model pauses no other one.
type Key = (Harness, String, String);
type Breakers = Mutex<HashMap<Key, Breaker>>;

/// Wraps the host's backend. See the module's text.
pub struct ProviderBreakerBackend {
    inner: Arc<dyn LlmExecutionBackend>,
    breakers: Arc<Breakers>,
}

impl ProviderBreakerBackend {
    pub fn new(inner: Arc<dyn LlmExecutionBackend>) -> Self {
        Self {
            inner,
            breakers: Arc::default(),
        }
    }
}

fn lock(breakers: &Breakers) -> std::sync::MutexGuard<'_, HashMap<Key, Breaker>> {
    breakers
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The pause behind the `refused_in_a_row`-th refused run in a row.
fn pause_for(refused_in_a_row: u32, provider_wait: Option<u64>) -> Duration {
    let doubled = BASE_PAUSE
        .saturating_mul(1u32 << refused_in_a_row.saturating_sub(1).min(8))
        .min(MAX_PAUSE);
    match provider_wait {
        Some(secs) => doubled.max(Duration::from_secs(secs).min(MAX_PROVIDER_WAIT)),
        None => doubled,
    }
}

fn record(breakers: &Breakers, key: Key, terminal: &BackendTerminal, now: Instant) {
    let mut breakers = lock(breakers);
    match terminal {
        BackendTerminal::Completed { .. } => {
            breakers.remove(&key);
        }
        BackendTerminal::Failed(error) | BackendTerminal::FailedUnresolved(error)
            if matches!(
                error.class,
                ErrorClass::Transient | ErrorClass::AuthRequired
            ) =>
        {
            let breaker = breakers.entry(key).or_default();
            breaker.refused_in_a_row = breaker.refused_in_a_row.saturating_add(1);
            breaker.paused_until =
                Some(now + pause_for(breaker.refused_in_a_row, error.retry_after_secs));
            breaker.refusal = Some(error.clone());
        }
        BackendTerminal::Failed(_)
        | BackendTerminal::FailedUnresolved(_)
        | BackendTerminal::SourceFailed(_) => {}
    }
}

fn paused(refusal: BackendError, rest: Duration) -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        // Rounded up, so that a caller who waits this long finds the breaker past its pause.
        retry_after_secs: Some(rest.as_secs() + u64::from(rest.subsec_nanos() > 0)),
        ..refusal
    })
}

impl LlmExecutionBackend for ProviderBreakerBackend {
    fn execute(
        &self,
        request: BackendRequest,
        events: EventSink,
        cancel: CancellationToken,
    ) -> BackendFuture {
        let key = (
            request.harness,
            request.provider.clone(),
            request.model.clone(),
        );
        let now = Instant::now();
        let standing = lock(&self.breakers).get(&key).and_then(|breaker| {
            let rest = breaker.paused_until?.checked_duration_since(now)?;
            let refusal = breaker.refusal.clone()?;
            (!rest.is_zero()).then_some((refusal, rest))
        });
        if let Some((refusal, rest)) = standing {
            return Box::pin(async move { paused(refusal, rest) });
        }
        let run = self.inner.execute(request, events, cancel.clone());
        let breakers = Arc::clone(&self.breakers);
        Box::pin(async move {
            let terminal = run.await;
            if !cancel.is_cancelled() {
                record(&breakers, key, &terminal, Instant::now());
            }
            terminal
        })
    }

    fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
        self.inner.unavailable_reason(harness)
    }

    fn standing_reason(&self, harness: Harness) -> Option<&'static str> {
        self.inner.standing_reason(harness)
    }

    fn missing_runner(&self, harness: Harness) -> Option<RunnerQuestion> {
        self.inner.missing_runner(harness)
    }

    fn context_capabilities(&self, harness: Harness) -> ContextCapabilities {
        self.inner.context_capabilities(harness)
    }

    fn taken_in_capabilities(&self, harness: Harness) -> Option<ContextCapabilities> {
        self.inner.taken_in_capabilities(harness)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::model_execution::backend::{FinishReason, SinkStatus};

    /// Answers each run with the next scripted terminal and counts the runs that reached it.
    struct Scripted {
        terminals: Mutex<VecDeque<BackendTerminal>>,
        reached: AtomicUsize,
    }

    impl LlmExecutionBackend for Scripted {
        fn execute(
            &self,
            _request: BackendRequest,
            _events: EventSink,
            _cancel: CancellationToken,
        ) -> BackendFuture {
            self.reached.fetch_add(1, Ordering::SeqCst);
            let terminal = self
                .terminals
                .lock()
                .unwrap()
                .pop_front()
                .expect("the script holds a terminal for each run that reaches the backend");
            Box::pin(async move { terminal })
        }
    }

    const DONE: BackendTerminal = BackendTerminal::Completed {
        finish_reason: FinishReason::Completed,
    };

    fn refused(class: ErrorClass, retry_after_secs: Option<u64>) -> BackendTerminal {
        BackendTerminal::Failed(BackendError {
            class,
            message: "the provider refused".to_owned(),
            retry_after_secs,
            provider_code: None,
        })
    }

    fn breaker(script: Vec<BackendTerminal>) -> (ProviderBreakerBackend, Arc<Scripted>) {
        let scripted = Arc::new(Scripted {
            terminals: Mutex::new(script.into()),
            reached: AtomicUsize::new(0),
        });
        let inner: Arc<dyn LlmExecutionBackend> = scripted.clone();
        (ProviderBreakerBackend::new(inner), scripted)
    }

    async fn run(
        backend: &ProviderBreakerBackend,
        harness: Harness,
        provider: &str,
    ) -> BackendTerminal {
        run_under(backend, harness, provider, CancellationToken::new()).await
    }

    async fn run_under(
        backend: &ProviderBreakerBackend,
        harness: Harness,
        provider: &str,
        cancel: CancellationToken,
    ) -> BackendTerminal {
        // `provider` may name a model behind a slash, as `amazon-bedrock/another-model`.
        let (provider, model) = provider.split_once('/').unwrap_or((provider, "model"));
        let request = BackendRequest {
            prompt: String::new(),
            system: None,
            provider: provider.to_owned(),
            model: model.to_owned(),
            max_output_tokens: 1,
            harness,
            session: "session".to_owned(),
            run_id: "run".to_owned(),
        };
        let sink = EventSink::new(Arc::new(|_| SinkStatus::Accepted));
        backend.execute(request, sink, cancel).await
    }

    /// The class and the wait of a failed run. A run that the breaker ended has the rest of its pause as the wait.
    fn failure_of(terminal: &BackendTerminal) -> Option<(ErrorClass, Option<u64>)> {
        match terminal {
            BackendTerminal::Failed(error) => Some((error.class, error.retry_after_secs)),
            _ => None,
        }
    }

    /// A breaker that let every run through, or one that paused every provider or every model at once, fails here:
    /// the second run of the refused model must not reach the backend, and a run of another provider or model must.
    #[tokio::test(start_paused = true)]
    async fn a_refused_run_pauses_its_provider_alone_and_the_pause_doubles() {
        let (backend, scripted) = breaker(vec![
            refused(ErrorClass::Transient, None),
            DONE,
            DONE,
            refused(ErrorClass::Transient, None),
            DONE,
            DONE,
        ]);
        assert_eq!(
            failure_of(&run(&backend, Harness::Pi, "amazon-bedrock").await),
            Some((ErrorClass::Transient, None))
        );
        // The run behind it ends with the refusal's own failure, and the pause as its wait.
        let paused = run(&backend, Harness::Pi, "amazon-bedrock").await;
        assert_eq!(
            paused,
            BackendTerminal::Failed(BackendError {
                class: ErrorClass::Transient,
                message: "the provider refused".to_owned(),
                retry_after_secs: Some(60),
                provider_code: None,
            })
        );
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 1);
        assert_eq!(run(&backend, Harness::Pi, "anthropic").await, DONE);
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 2);
        let another = run(&backend, Harness::Pi, "amazon-bedrock/another-model").await;
        assert_eq!(another, DONE);
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 3);

        tokio::time::advance(Duration::from_secs(59)).await;
        assert_eq!(
            failure_of(&run(&backend, Harness::Pi, "amazon-bedrock").await),
            Some((ErrorClass::Transient, Some(1)))
        );
        tokio::time::advance(Duration::from_secs(1)).await;
        // The probe goes out and is refused: the second pause is twice the first.
        assert_eq!(
            failure_of(&run(&backend, Harness::Pi, "amazon-bedrock").await),
            Some((ErrorClass::Transient, None))
        );
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 4);
        assert_eq!(
            failure_of(&run(&backend, Harness::Pi, "amazon-bedrock").await),
            Some((ErrorClass::Transient, Some(120)))
        );

        tokio::time::advance(Duration::from_secs(120)).await;
        // A completed probe closes the breaker, and the run behind it starts at once.
        assert_eq!(run(&backend, Harness::Pi, "amazon-bedrock").await, DONE);
        assert_eq!(run(&backend, Harness::Pi, "amazon-bedrock").await, DONE);
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 6);
    }

    /// A breaker that dropped the provider's wait, or took it unbounded, fails here.
    #[tokio::test(start_paused = true)]
    async fn the_providers_own_wait_is_the_pause_where_it_is_longer() {
        for (stated, pause) in [(300, 300), (10, 60), (7_200, 3_600)] {
            let (backend, scripted) = breaker(vec![refused(ErrorClass::Transient, Some(stated))]);
            run(&backend, Harness::OpenCode, "amazon-bedrock").await;
            assert_eq!(
                failure_of(&run(&backend, Harness::OpenCode, "amazon-bedrock").await),
                Some((ErrorClass::Transient, Some(pause))),
                "a provider's wait of {stated} s"
            );
            assert_eq!(scripted.reached.load(Ordering::SeqCst), 1);
        }
    }

    /// A refused credential pauses as a refusal does. A fault of the request itself, a failed credential source and a
    /// cancelled run say nothing of the provider, and the run behind each reaches the backend.
    #[tokio::test(start_paused = true)]
    async fn only_what_the_provider_refused_opens_the_breaker() {
        let (backend, scripted) = breaker(vec![refused(ErrorClass::AuthRequired, None)]);
        run(&backend, Harness::Pi, "amazon-bedrock").await;
        assert_eq!(
            failure_of(&run(&backend, Harness::Pi, "amazon-bedrock").await),
            Some((ErrorClass::AuthRequired, Some(60)))
        );
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 1);

        let source_failed = BackendTerminal::SourceFailed(BackendError {
            class: ErrorClass::Transient,
            message: "the credential source failed".to_owned(),
            retry_after_secs: Some(75),
            provider_code: None,
        });
        let (backend, scripted) = breaker(vec![
            refused(ErrorClass::Permanent, None),
            refused(ErrorClass::ContextOverflow, None),
            source_failed,
            refused(ErrorClass::Transient, None),
            DONE,
        ]);
        for reached in 1..=3 {
            run(&backend, Harness::Pi, "amazon-bedrock").await;
            assert_eq!(scripted.reached.load(Ordering::SeqCst), reached);
        }
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        run_under(&backend, Harness::Pi, "amazon-bedrock", cancelled).await;
        assert_eq!(run(&backend, Harness::Pi, "amazon-bedrock").await, DONE);
        assert_eq!(scripted.reached.load(Ordering::SeqCst), 5);
    }
}
