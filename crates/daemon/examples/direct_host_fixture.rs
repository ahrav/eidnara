//! Runs a test-only, directly linked `host-runtime` process on Unix.
//!
//! A line-delimited JSON control socket selects deterministic backend outcomes.
//! Control lines are capped at 64 KiB, socket and state paths are owner-only,
//! and blocked calls are released in FIFO registration order.

#![forbid(unsafe_code)]

#[cfg(unix)]
#[path = "direct_host_fixture/case_script.rs"]
mod case_script;
/// The compression fidelity corpus, read through the daemon's own schema and digest check.
#[cfg(unix)]
#[path = "../src/compression_fidelity_corpus.rs"]
#[allow(dead_code)]
mod compression_fidelity_corpus;
/// The evaluator's cassette over `LlmExecutionBackend`, shared with the
/// integration tests by path so both sides read one schema.
#[cfg(unix)]
#[path = "../tests/support/eval_cassette.rs"]
#[allow(dead_code)]
mod eval_cassette;
/// The embedding lane a payload carries, built as `eidnara-host serve` builds it.
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "../src/bin/eidnara_host/payload_local_embeddings.rs"]
mod payload_local_embeddings;
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "../tests/support/projection_gate.rs"]
#[allow(dead_code)]
mod projection_gate;
/// The recorded cassette is published under the same contract as the
/// campaign's report and manifest.
#[cfg(unix)]
#[path = "../tests/support/publish.rs"]
#[allow(dead_code)]
mod publish;
/// The `review-witness` control and the MemoryReviewer fixtures it shares with the worker tests.
#[cfg(unix)]
#[path = "direct_host_fixture/review_witness.rs"]
mod review_witness;
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "search_admission_records/records.rs"]
mod search_admission;
#[cfg(unix)]
#[path = "direct_host_fixture/support.rs"]
#[allow(dead_code)]
mod support;

#[cfg(unix)]
mod unix {
    use std::collections::VecDeque;
    use std::error::Error;
    use std::fs;
    use std::io::{self, Write};
    use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use host_runtime::handler::RunnerQuestion;
    use host_runtime::local_embeddings::embed_tokens::EmbedTokens;
    use host_runtime::local_embeddings::inference::InferenceError;
    use host_runtime::local_embeddings::{
        EmbeddingEngine, LaneInfo, LocalEmbeddingsComponent, LocalEmbeddingsLimits,
    };
    use host_runtime::model_execution::ModelExecutionComponent;
    use host_runtime::model_execution::backend::{
        BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal, ErrorClass,
        EventSink, FinishReason, Harness, LlmExecutionBackend, SinkStatus,
    };
    use host_runtime::{CancellationToken, HostConfig, HostInit, StaticComposite};
    use serde::{Deserialize, Serialize};
    use sha2::Digest;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{UnixListener, UnixStream};
    use tokio::sync::oneshot;

    use crate::case_script::{
        Answer, AnswerFailure, CaseScript, Receipt, presented_records, scripted_summary,
    };
    use crate::eval_cassette::CassetteBackend;
    use crate::publish::write_then_rename;

    const CONTROL_FILE: &str = "direct-host-control.sock";
    const MAX_CONTROL_LINE: usize = 64 * 1024;
    const READY_TIMEOUT: Duration = Duration::from_secs(30);
    const CATALOG: [&str; 3] = [
        daemon::DEFAULT_MODULE_ID,
        host_runtime::local_embeddings::LOCAL_EMBEDDINGS_MODULE_ID,
        host_runtime::model_execution::MODEL_EXECUTION_MODULE_ID,
    ];

    #[derive(Debug, Clone, Copy)]
    enum NextBehavior {
        Success,
        Block,
        Failure,
    }

    /// Monotonic counters shared by backend futures and control connections.
    ///
    /// Sequential consistency keeps snapshots easy to interpret across threads;
    /// snapshots are observations, not atomic multi-counter transactions.
    #[derive(Default)]
    struct BackendCounters {
        started: AtomicU64,
        completed: AtomicU64,
        blocked: AtomicU64,
        active_blocked: AtomicU64,
        released: AtomicU64,
        failed: AtomicU64,
        cancelled: AtomicU64,
    }

    #[derive(Serialize)]
    struct CounterSnapshot {
        started: u64,
        completed: u64,
        blocked: u64,
        released: u64,
        failed: u64,
        cancelled: u64,
        /// Frames a recording cassette refused as carrying a secret-shaped
        /// span; zero without a recording.
        cassette_refused: u64,
    }

    impl BackendCounters {
        fn snapshot(&self) -> CounterSnapshot {
            CounterSnapshot {
                started: self.started.load(Ordering::SeqCst),
                completed: self.completed.load(Ordering::SeqCst),
                blocked: self.blocked.load(Ordering::SeqCst),
                released: self.released.load(Ordering::SeqCst),
                failed: self.failed.load(Ordering::SeqCst),
                cancelled: self.cancelled.load(Ordering::SeqCst),
                cassette_refused: 0,
            }
        }
    }

    /// One release channel per blocked invocation, oldest first.
    ///
    /// A counting semaphore alone can retain a release that cancellation leaves unconsumed, letting a later `Block` invocation resume without a matching `release-blocked-call`.
    /// cancellation wins the `biased` race in `execute` stays in the semaphore,
    /// and the next `Block` run consumes it immediately and completes without a
    /// matching `release-blocked-call`. That silently rewrites the fault schedule
    /// an E2E scenario is asserting against. Addressing a specific invocation
    /// makes an unconsumed release impossible to mistake for a pending one.
    /// The queued sender delivers the acknowledgment channel the run uses to confirm it resumed.
    type BlockedQueue = Arc<Mutex<VecDeque<(u64, oneshot::Sender<oneshot::Sender<()>>)>>>;

    fn fresh_incarnation() -> String {
        let mut nonce = [0u8; 16];
        getrandom::getrandom(&mut nonce).expect("OS entropy for the fixture incarnation");
        nonce.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    struct ControlledBackend {
        next: Mutex<NextBehavior>,
        /// While set, every call fails as a source outage would.
        outage: AtomicBool,
        latency: Option<Duration>,
        blocked: BlockedQueue,
        next_blocked_id: Arc<AtomicU64>,
        shutdown: CancellationToken,
        counters: Arc<BackendCounters>,
        /// Corpus case scripts; while armed, every admitted summarizer request consumes one entry.
        script: Arc<Mutex<CaseScript>>,
        /// Memory admission controls issued, which key their kernel intents.
        admissions: AtomicU64,
        /// Random per-process prefix of every admission token. Committed intents outlive the
        /// process in the state root, so a restarted fixture whose `admissions` count starts
        /// over at zero still issues keys no earlier incarnation committed.
        incarnation: String,
    }

    impl ControlledBackend {
        fn new(shutdown: CancellationToken) -> Arc<Self> {
            Arc::new(Self {
                next: Mutex::new(NextBehavior::Success),
                outage: AtomicBool::new(false),
                latency: std::env::var(SUMMARIZER_LATENCY_ENV)
                    .ok()
                    .and_then(|ms| ms.parse::<u64>().ok())
                    .map(Duration::from_millis),
                blocked: Arc::new(Mutex::new(VecDeque::new())),
                next_blocked_id: Arc::new(AtomicU64::new(0)),
                shutdown,
                counters: Arc::new(BackendCounters::default()),
                script: Arc::new(Mutex::new(CaseScript::default())),
                admissions: AtomicU64::new(0),
                incarnation: fresh_incarnation(),
            })
        }

        fn admission_token(&self) -> String {
            let issued = self.admissions.fetch_add(1, Ordering::SeqCst);
            format!("{}-{issued}", self.incarnation)
        }

        fn set_next(&self, behavior: NextBehavior) {
            *self.next.lock().expect("fixture backend behavior mutex") = behavior;
        }

        /// Hands one release to a blocked invocation and waits for it to resume.
        ///
        /// `oneshot::Sender::send` only proves the receiver still existed, not
        /// that the run selected the release branch: the `biased` select prefers
        /// shutdown and cancellation, so a release handed over at that instant is
        /// never consumed. Counting it here would report one invocation as both
        /// for a run that never resumed.
        /// The run acknowledges release consumption.
        /// A release that lost the race moves to the next waiting invocation.
        async fn release_blocked(&self) -> bool {
            loop {
                let Some((_id, sender)) = self
                    .blocked
                    .lock()
                    .expect("fixture blocked queue mutex")
                    .pop_front()
                else {
                    return false;
                };
                let (ack, resumed) = oneshot::channel();
                if sender.send(ack).is_err() {
                    // The invocation ended before the handoff; it already
                    // withdrew itself and counted its own outcome.
                    continue;
                }
                if resumed.await.is_ok() {
                    return true;
                }
                // Handed over but not consumed: the run lost to cancellation and
                // counted itself cancelled. Offer this release to the next one.
            }
        }

        fn terminal_error(message: &str) -> BackendTerminal {
            Self::typed_failure(message, "fixture_terminal")
        }

        fn typed_failure(message: &str, provider_code: &str) -> BackendTerminal {
            BackendTerminal::Failed(BackendError {
                class: ErrorClass::Permanent,
                message: message.to_owned(),
                retry_after_secs: None,
                provider_code: Some(provider_code.to_owned()),
            })
        }

        fn script(&self) -> std::sync::MutexGuard<'_, CaseScript> {
            lock_script(&self.script)
        }
    }

    fn lock_script(script: &Mutex<CaseScript>) -> std::sync::MutexGuard<'_, CaseScript> {
        script.lock().expect("fixture case script mutex")
    }

    /// What a summarizer request is answered with.
    enum Summary {
        /// The fixture's segments over the request's own presented lines.
        Default(String),
        /// An armed case script's answer, recorded once emitted.
        Scripted(Answer),
        /// An armed case script refused the request; the call fails typed.
        Refused(AnswerFailure),
    }

    fn summary_text(
        summary: Option<Summary>,
        fallback: &str,
        counters: &BackendCounters,
    ) -> Result<(String, Option<Receipt>), BackendTerminal> {
        match summary {
            None => Ok((fallback.to_owned(), None)),
            Some(Summary::Default(text)) => Ok((text, None)),
            Some(Summary::Scripted(answer)) => Ok((answer.text, Some(answer.receipt))),
            Some(Summary::Refused(failure)) => {
                counters.failed.fetch_add(1, Ordering::SeqCst);
                Err(ControlledBackend::typed_failure(
                    failure.message(),
                    failure.provider_code(),
                ))
            }
        }
    }

    fn emit_summary(
        events: &EventSink,
        summary: Option<Summary>,
        fallback: &str,
        script: &Mutex<CaseScript>,
        counters: &BackendCounters,
    ) -> Result<(), BackendTerminal> {
        let (text, receipt) = summary_text(summary, fallback, counters)?;
        let status = events.emit(BackendEvent::AssistantText {
            text,
            finish_reason: None,
        });
        if let Some(receipt) = receipt
            && status == SinkStatus::Accepted
        {
            lock_script(script).delivered(&receipt);
        }
        Ok(())
    }

    fn take_blocked_slot(counters: &BackendCounters) -> bool {
        counters
            .active_blocked
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |active| {
                active.checked_sub(1)
            })
            .is_ok()
    }

    fn register_blocked(
        queue: &BlockedQueue,
        next_id: &AtomicU64,
    ) -> (u64, oneshot::Receiver<oneshot::Sender<()>>) {
        let id = next_id.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = oneshot::channel();
        queue
            .lock()
            .expect("fixture blocked queue mutex")
            .push_back((id, tx));
        (id, rx)
    }

    /// Withdraws a blocked invocation that ended without consuming a release, so
    /// its slot cannot be handed a release no run is waiting for.
    fn withdraw_blocked(queue: &BlockedQueue, id: u64) {
        queue
            .lock()
            .expect("fixture blocked queue mutex")
            .retain(|(queued, _)| *queued != id);
    }

    /// Names an executable that answers summarizer prompts in place of the
    /// script: it reads `{"system", "prompt", "max_output_tokens"}` as JSON on
    /// stdin and prints the summarizer's answer, so a harness run can serve
    /// segments a real model wrote.
    const SUMMARIZER_COMMAND_ENV: &str = "EIDNARA_FIXTURE_SUMMARIZER_COMMAND";
    const SUMMARIZER_DUMP_ENV: &str = "EIDNARA_FIXTURE_SUMMARIZER_DUMP";
    /// Milliseconds every model call waits before it answers, the qualification
    /// campaign's fake-model latency.
    const SUMMARIZER_LATENCY_ENV: &str = "EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS";
    /// Set to `1`, a session whose harness calls a provider elsewhere differs from this host, as from `eidnara-host`.
    /// The harnesses of the tests call the tests' own peers, so the host takes such a session for its own otherwise.
    const MOVED_CLAIMS_DIFFER_ENV: &str = "EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER";
    /// Set to `1`, the host has no copy of Pi, as `eidnara-host` beside a Pi of another release: each route of Pi's is told
    /// so, and each model call of Pi's is refused.
    const NO_PI_COPY_ENV: &str = "EIDNARA_FIXTURE_NO_PI_COPY";

    /// Set to `1`, each call for a summary ends as one of a model that the credential has no access to.
    const SUMMARIES_REFUSED_ENV: &str = "EIDNARA_FIXTURE_SUMMARIES_REFUSED";

    fn missing_copy(harness: Harness) -> Option<&'static str> {
        let is_missing = std::env::var_os(NO_PI_COPY_ENV).is_some_and(|set| set == "1");
        (is_missing && harness == Harness::Pi).then_some("descriptor_absent")
    }

    /// Runs the configured summarizer command over one request as the leader
    /// of its own process group. Dropping this future before the command
    /// exits kills the whole group, so a caller racing it against
    /// cancellation leaves no orphan behind, not even a CLI the command
    /// shelled out to.
    async fn commanded_summary(
        command: &std::ffi::OsStr,
        request: &serde_json::Value,
    ) -> Result<String, String> {
        let mut child = tokio::process::Command::new(command)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| format!("summarizer command: {error}"))?;
        let mut group = ProcessGroupGuard(child.id());
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(request.to_string().as_bytes())
            .await
            .map_err(|error| format!("summarizer command stdin: {error}"))?;
        let output = child
            .wait_with_output()
            .await
            .map_err(|error| format!("summarizer command: {error}"))?;
        // The leader has exited and been reaped; the group id may be reused,
        // so a kill now could hit another process.
        group.0 = None;
        if !output.status.success() {
            return Err(format!(
                "summarizer command exited {}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        String::from_utf8(output.stdout)
            .map_err(|error| format!("summarizer command output: {error}"))
    }

    /// The process group a still-running summarizer command leads. Dropped
    /// while armed, it sends SIGKILL to the group, as the Suite D runner does
    /// on a deadline, so the command's descendants go with it.
    struct ProcessGroupGuard(Option<u32>);

    impl Drop for ProcessGroupGuard {
        fn drop(&mut self) {
            if let Some(group) = self.0 {
                let _ = std::process::Command::new("kill")
                    .args(["-9", "--", &format!("-{group}")])
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
            }
        }
    }

    impl LlmExecutionBackend for ControlledBackend {
        fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
            missing_copy(harness)
        }

        fn missing_runner(&self, harness: Harness) -> Option<RunnerQuestion> {
            missing_copy(harness).map(|reason| Box::new(move || Some(reason)) as RunnerQuestion)
        }

        fn execute(
            &self,
            request: BackendRequest,
            events: EventSink,
            cancel: CancellationToken,
        ) -> BackendFuture {
            self.counters.started.fetch_add(1, Ordering::SeqCst);
            let is_refused = std::env::var_os(SUMMARIES_REFUSED_ENV).is_some_and(|set| set == "1");
            if is_refused && presented_records(&request.prompt).is_some() {
                self.counters.failed.fetch_add(1, Ordering::SeqCst);
                let refused = BackendTerminal::Failed(BackendError {
                    class: ErrorClass::AuthRequired,
                    message: "fixture: no access to the model".to_owned(),
                    retry_after_secs: None,
                    provider_code: None,
                });
                return Box::pin(std::future::ready(refused));
            }
            let behavior = if self.outage.load(Ordering::SeqCst) {
                NextBehavior::Failure
            } else {
                std::mem::replace(
                    &mut *self.next.lock().expect("fixture backend behavior mutex"),
                    NextBehavior::Success,
                )
            };
            // A summarizer prompt is answered in the summarizer's format
            // whatever the scheduled behavior; the controls script transport
            // outcomes, not what a summary says.
            // An armed case script answers every summarizer prompt a scheduled
            // success or block will answer; a scheduled failure consumes nothing.
            let summary = presented_records(&request.prompt).map(|records| {
                let scripted = match behavior {
                    NextBehavior::Failure => None,
                    NextBehavior::Success | NextBehavior::Block => self.script().answer(&records),
                };
                match scripted {
                    Some(Ok(answer)) => Summary::Scripted(answer),
                    Some(Err(failure)) => Summary::Refused(failure),
                    None => Summary::Default(scripted_summary(&records)),
                }
            });
            // A requested dump is gate B's record of the run; a line it
            // cannot hold fails the call, typed, rather than leaving a file
            // that does not cover what the run measured. An empty variable,
            // which the driver always sets, asks for no dump.
            let undumped = summary
                .as_ref()
                .and_then(|_| std::env::var_os(SUMMARIZER_DUMP_ENV))
                .filter(|path| !path.is_empty())
                .and_then(|path| {
                    use std::io::Write;
                    // One record per write: the appends of concurrent calls
                    // land whole, so no record can interleave with another.
                    let mut line =
                        serde_json::json!({"system": request.system, "prompt": request.prompt})
                            .to_string();
                    line.push('\n');
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&path)
                        .and_then(|mut file| file.write_all(line.as_bytes()))
                        .err()
                        .map(|error| format!("summarizer dump {}: {error}", path.display()))
                });
            let commanded = matches!(summary, Some(Summary::Default(_)))
                .then(|| std::env::var_os(SUMMARIZER_COMMAND_ENV))
                .flatten()
                .filter(|command| !command.is_empty())
                .map(|command| {
                    let input = serde_json::json!({
                        "system": request.system,
                        "prompt": request.prompt,
                        "max_output_tokens": request.max_output_tokens,
                    });
                    (command, input)
                });
            let blocked = Arc::clone(&self.blocked);
            let next_blocked_id = Arc::clone(&self.next_blocked_id);
            let shutdown = self.shutdown.clone();
            let counters = Arc::clone(&self.counters);
            let script = Arc::clone(&self.script);
            let latency = self.latency;
            Box::pin(async move {
                if let Some(latency) = latency {
                    tokio::select! {
                        () = tokio::time::sleep(latency) => {}
                        () = shutdown.cancelled() => {
                            counters.cancelled.fetch_add(1, Ordering::SeqCst);
                            return ControlledBackend::terminal_error("fixture shutting down");
                        }
                        () = cancel.cancelled() => {
                            counters.cancelled.fetch_add(1, Ordering::SeqCst);
                            return ControlledBackend::terminal_error("fixture run cancelled");
                        }
                    }
                }
                if let Some(error) = undumped {
                    counters.failed.fetch_add(1, Ordering::SeqCst);
                    return ControlledBackend::terminal_error(&error);
                }
                match behavior {
                    NextBehavior::Success => {
                        let summary = match commanded {
                            Some((command, input)) => {
                                // The child is observed beside shutdown and
                                // cancellation, as the blocked path is; losing
                                // the race drops and so kills it.
                                let answer = tokio::select! {
                                    biased;
                                    () = shutdown.cancelled() => {
                                        counters.cancelled.fetch_add(1, Ordering::SeqCst);
                                        return ControlledBackend::terminal_error("fixture shutting down");
                                    }
                                    () = cancel.cancelled() => {
                                        counters.cancelled.fetch_add(1, Ordering::SeqCst);
                                        return ControlledBackend::terminal_error("fixture run cancelled");
                                    }
                                    answer = commanded_summary(&command, &input) => answer,
                                };
                                match answer {
                                    Ok(text) => Some(Summary::Default(text)),
                                    Err(error) => {
                                        counters.failed.fetch_add(1, Ordering::SeqCst);
                                        return ControlledBackend::terminal_error(&error);
                                    }
                                }
                            }
                            None => summary,
                        };
                        if let Err(terminal) =
                            emit_summary(&events, summary, "fixture-success", &script, &counters)
                        {
                            return terminal;
                        }
                        counters.completed.fetch_add(1, Ordering::SeqCst);
                        BackendTerminal::Completed {
                            finish_reason: FinishReason::Completed,
                        }
                    }
                    NextBehavior::Failure => {
                        counters.failed.fetch_add(1, Ordering::SeqCst);
                        ControlledBackend::terminal_error("fixture requested typed failure")
                    }
                    NextBehavior::Block => {
                        counters.blocked.fetch_add(1, Ordering::SeqCst);
                        counters.active_blocked.fetch_add(1, Ordering::SeqCst);
                        // Registered before the race so a release issued while
                        // this run is waiting reaches this run and no other.
                        let (id, release) = register_blocked(&blocked, &next_blocked_id);
                        tokio::select! {
                            biased;
                            () = shutdown.cancelled() => {
                                withdraw_blocked(&blocked, id);
                                take_blocked_slot(&counters);
                                counters.cancelled.fetch_add(1, Ordering::SeqCst);
                                ControlledBackend::terminal_error("fixture shutting down")
                            }
                            () = cancel.cancelled() => {
                                withdraw_blocked(&blocked, id);
                                take_blocked_slot(&counters);
                                counters.cancelled.fetch_add(1, Ordering::SeqCst);
                                ControlledBackend::terminal_error("fixture run cancelled")
                            }
                            granted = release => {
                                // This branch is the only place a release counts,
                                // so no invocation can be both released and
                                // cancelled. A dropped grant means the fixture is
                                // going away, which the cancellation branches own.
                                let Ok(ack) = granted else {
                                    withdraw_blocked(&blocked, id);
                                    take_blocked_slot(&counters);
                                    counters.cancelled.fetch_add(1, Ordering::SeqCst);
                                    return ControlledBackend::terminal_error("fixture release dropped");
                                };
                                take_blocked_slot(&counters);
                                counters.released.fetch_add(1, Ordering::SeqCst);
                                // The acknowledgment guarantees that the release waiter observes updated counters.
                                // the counters.
                                let _ = ack.send(());
                                if let Err(terminal) = emit_summary(
                                    &events,
                                    summary,
                                    "fixture-released",
                                    &script,
                                    &counters,
                                ) {
                                    return terminal;
                                }
                                counters.completed.fetch_add(1, Ordering::SeqCst);
                                BackendTerminal::Completed {
                                    finish_reason: FinishReason::Completed,
                                }
                            }
                        }
                    }
                }
            })
        }
    }

    struct DeterministicEngine;

    impl EmbeddingEngine for DeterministicEngine {
        fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
            Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
        }

        fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
            Ok(texts
                .iter()
                .map(|text| {
                    let digest = sha2::Sha256::digest(text.as_bytes());
                    let mut vector: Vec<f32> = digest[..8]
                        .iter()
                        .map(|byte| f32::from(*byte) + 1.0)
                        .collect();
                    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
                    for value in &mut vector {
                        *value /= norm;
                    }
                    vector
                })
                .collect())
        }
    }

    fn local_embeddings_component() -> LocalEmbeddingsComponent {
        let limits = LocalEmbeddingsLimits::default();
        LocalEmbeddingsComponent::ready_with_engine(
            LaneInfo {
                model: "direct-host-fixture".to_owned(),
                fingerprint: "a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234"
                    .to_owned(),
                table_epoch: 1,
                dims: 8,
                execution_provider: "cpu",
                max_tokens: 512,
                max_text_bytes: limits.max_text_bytes,
                provenance: serde_json::json!({"source": "direct host fixture"}),
                recommended_rows: 16,
                recommended_token_budget: 8_192,
            },
            Arc::new(DeterministicEngine),
            limits,
        )
        .expect("fixture LocalEmbeddings limits are valid")
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ControlRequest {
        id: u64,
        command: ControlCommand,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ControlId {
        id: u64,
        command: serde::de::IgnoredAny,
    }

    #[derive(Deserialize)]
    #[serde(tag = "name", rename_all = "kebab-case", deny_unknown_fields)]
    enum ControlCommand {
        BackendSuccess,
        BlockNextCall,
        ReleaseBlockedCall,
        TypedFailure,
        /// Every later call fails until `outage-end`.
        OutageBegin,
        OutageEnd,
        Counters,
        /// The newest native-serving pass's auto-search decision and its fate, as the host recorded it.
        UserHintOutcome,
        /// Whether a history_summarizer firing is still running for any session.
        HistorySummarizerLive,
        /// Whether a block-order judging run is still running for any project.
        BlockOrderJudgingLive,
        /// Queues corpus scenario IDs or `filler` entries for the next summarizer requests,
        /// replacing any queue.
        ScriptCases {
            entries: Vec<String>,
        },
        /// The case script's queue and consumption record.
        ScriptStatus,
        /// Records one admission event on an existing memory decision through the kernel's own
        /// admission engine: `code_observed` verifies it, `explicit_reject` and `quarantine`
        /// withdraw it from automatic surfaces.
        MemoryAdmission {
            object_id: String,
            event: MemoryEvent,
        },
        /// Commits a verified project memory, as repository code would establish it, into the
        /// project scope of the existing decision `anchor`.
        MemorySeed {
            anchor: String,
            object_id: String,
            category: String,
            text: String,
        },
        /// The native records of the source a scenario names.
        ScriptSource {
            scenario: String,
        },
        /// Runs a fixture-class and a production-class MemoryReviewer job over the host's stores for the MODULE root `project_root`, and answers what the review command must read back.
        ReviewWitness {
            project_root: String,
        },
        /// Runs MemoryReviewer passes until one settles nothing, and answers the runs settled.
        ReviewDrain,
        /// Every live message, tool, and repository-document descriptor at the kernel tip: its
        /// class, its identity fields, and under `source_class` the source class the Kernel
        /// admitted it under, `null` where the descriptor holds no admission. The admissions are
        /// read page by page behind the listing, each page in a preview of its own.
        LiveSourceDescriptors,
        /// The live `source_capture` metrics block and whether every capture job has settled.
        SourceCaptureReport,
        GracefulShutdown,
    }

    #[derive(Debug, Clone, Copy, Deserialize)]
    #[serde(rename_all = "snake_case")]
    enum MemoryEvent {
        CodeObserved,
        ExplicitReject,
        Quarantine,
    }

    fn admit(
        kernel: &kernel::KernelStore,
        token: &str,
        step: impl FnOnce(
            &mut kernel::Envelope<'_>,
        ) -> Result<kernel::AdmissionDecision, kernel::KernelError>,
    ) -> Result<ControlResult, &'static str> {
        let mut decided = None;
        kernel
            .commit(
                daemon::kernel_route_fixtures::intent(&format!("fixture-memory-admission-{token}")),
                |envelope| {
                    decided = Some(step(envelope)?);
                    Ok(String::new())
                },
            )
            .map_err(|error| {
                eprintln!("direct host fixture: memory admission refused: {error:?}");
                "admission_refused"
            })?;
        decided
            .map(|decision| ControlResult::Admission {
                effective_maturity: decision.effective_maturity.as_str(),
                disposition: decision.disposition.as_str(),
                visibility: decision.visibility.as_str(),
            })
            .ok_or("admission_refused")
    }

    /// Records `event` on `object_id` through the kernel's admission engine, under the classes
    /// the decision already carries.
    fn memory_admission(
        kernel: &kernel::KernelStore,
        object_id: &str,
        event: MemoryEvent,
        token: &str,
    ) -> Result<ControlResult, &'static str> {
        use daemon::kernel_route_fixtures::{admission, observe_code};
        use kernel::{EventKind, KernelError};
        admit(kernel, token, |envelope| {
            let (prior, _) = envelope
                .subject_admission(object_id)?
                .ok_or(KernelError::AdmissionPolicy)?;
            let classes = (prior.source_class, prior.taint_class);
            let kind = match event {
                MemoryEvent::CodeObserved => {
                    let observation = format!("{object_id}-observed-{token}");
                    return observe_code(envelope, object_id, &observation, classes);
                }
                MemoryEvent::ExplicitReject => EventKind::ExplicitReject,
                MemoryEvent::Quarantine => EventKind::Quarantine,
            };
            envelope.record_admission(admission(object_id, kind, None, classes))
        })
    }

    /// Commits a repository-sourced memory decision into `anchor`'s project scope and admits it
    /// on a code observation.
    fn memory_seed(
        kernel: &kernel::KernelStore,
        anchor: &str,
        object_id: &str,
        category: &str,
        text: &str,
        token: &str,
    ) -> Result<ControlResult, &'static str> {
        use daemon::kernel_route_fixtures::{
            MEMORY_DOMAIN, ensure_domain, memory_decision_spec, observe_code,
        };
        use kernel::{KernelError, SourceClass, TaintClass};
        admit(kernel, token, |envelope| {
            let scope = envelope
                .object_state(anchor)?
                .and_then(|state| state.scope_id)
                .ok_or(KernelError::NotFound)?;
            ensure_domain(envelope, MEMORY_DOMAIN)?;
            envelope.insert_decision(memory_decision_spec(object_id, &scope, category, text))?;
            observe_code(
                envelope,
                object_id,
                &format!("{object_id}-observed"),
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            )
        })
    }

    #[derive(Serialize)]
    struct ControlResponse<T: Serialize> {
        id: Option<u64>,
        ok: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        result: Option<T>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<ControlError>,
    }

    #[derive(Serialize)]
    struct ControlError {
        code: &'static str,
        message: &'static str,
    }

    #[derive(Serialize)]
    #[serde(untagged)]
    enum ControlResult {
        Ack {
            accepted: bool,
        },
        Counters(CounterSnapshot),
        /// The answer of a liveness control: whether the background work
        /// the control names is still running.
        Live {
            live: bool,
        },
        UserHint {
            outcome: Option<daemon::transform::UserHintPass>,
        },
        Script(crate::case_script::ScriptStatus),
        Admission {
            effective_maturity: &'static str,
            disposition: &'static str,
            visibility: &'static str,
        },
        Source(serde_json::Value),
        ReviewWitness(serde_json::Value),
    }

    /// One control frame after draining through its newline or end of stream.
    enum BoundedLine {
        Line(Vec<u8>),
        Oversized,
    }

    async fn read_bounded_line(stream: &mut UnixStream) -> io::Result<Option<BoundedLine>> {
        let mut line = Vec::with_capacity(256);
        let mut oversized = false;
        let mut byte = [0u8; 1];
        loop {
            let read = stream.read(&mut byte).await?;
            if read == 0 {
                return if line.is_empty() && !oversized {
                    Ok(None)
                } else if oversized {
                    Ok(Some(BoundedLine::Oversized))
                } else {
                    Ok(Some(BoundedLine::Line(line)))
                };
            }
            if byte[0] == b'\n' {
                return if oversized {
                    Ok(Some(BoundedLine::Oversized))
                } else {
                    if line.last() == Some(&b'\r') {
                        line.pop();
                    }
                    Ok(Some(BoundedLine::Line(line)))
                };
            }
            if line.len() < MAX_CONTROL_LINE {
                line.push(byte[0]);
            } else {
                oversized = true;
            }
        }
    }

    async fn write_response<T: Serialize>(
        stream: &mut UnixStream,
        response: &ControlResponse<T>,
    ) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(response).expect("fixture response serializes");
        if bytes.len() > MAX_CONTROL_LINE {
            bytes = serde_json::to_vec(&rejected(response.id, "response_too_large"))
                .expect("fixture rejection serializes");
        }
        stream.write_all(&bytes).await?;
        stream.write_all(b"\n").await
    }

    fn rejected(id: Option<u64>, code: &'static str) -> ControlResponse<ControlResult> {
        ControlResponse {
            id,
            ok: false,
            result: None,
            error: Some(ControlError {
                code,
                message: "control request rejected",
            }),
        }
    }

    fn live_source_descriptors(
        kernel: &kernel::KernelStore,
    ) -> Result<serde_json::Value, &'static str> {
        use kernel::source_identity::OccurrenceClass;
        let budget = kernel::applicability::EvalBudget::new(
            Some(std::time::Instant::now() + Duration::from_secs(5)),
            Arc::new(AtomicBool::new(false)),
        );
        let tip = kernel.tip().map_err(|_| "kernel_unavailable")?;
        let page_rows = std::num::NonZeroUsize::new(256).expect("nonzero");
        let mut rows = Vec::new();
        for class in [
            OccurrenceClass::Messages,
            OccurrenceClass::RawToolSpans,
            OccurrenceClass::RepositoryDocuments,
        ] {
            let mut after: Option<String> = None;
            loop {
                let page = kernel
                    .live_source_descriptors(class, tip, after.as_deref(), page_rows, &budget)
                    .map_err(|_| "kernel_unavailable")?;
                // The classes the Kernel admitted the page's descriptors under, which a capture rule decides, read in one preview within the call's budget.
                let (_, admissions) = kernel
                    .preview_within_budget(&budget, |preview| {
                        page.rows
                            .iter()
                            .map(|row| preview.subject_admission(&row.object_id))
                            .collect::<Result<Vec<_>, _>>()
                    })
                    .map_err(|_| "kernel_unavailable")?;
                for (row, admission) in page.rows.into_iter().zip(admissions) {
                    rows.push(serde_json::json!({
                        "class": row.detail.class,
                        "identity": row.detail.identity,
                        "source_class": admission.map(|(prior, _)| prior.source_class.as_str()),
                    }));
                }
                match page.next {
                    Some(next) => after = Some(next),
                    None => break,
                }
            }
        }
        Ok(serde_json::Value::Array(rows))
    }

    async fn handle_control_connection(
        mut stream: UnixStream,
        backend: Arc<ControlledBackend>,
        recorder: Option<Arc<CassetteBackend>>,
        core: Arc<daemon::HandlerCore>,
        shutdown: CancellationToken,
    ) -> io::Result<()> {
        loop {
            let line = tokio::select! {
                biased;
                line = read_bounded_line(&mut stream) => line?,
                () = shutdown.cancelled() => return Ok(()),
            };
            let Some(line) = line else {
                return Ok(());
            };
            let response = match line {
                BoundedLine::Oversized => rejected(None, "request_too_large"),
                BoundedLine::Line(line) => match serde_json::from_slice::<ControlRequest>(&line) {
                    Ok(request) => {
                        let outcome: Result<(ControlResult, bool), &'static str> = match request
                            .command
                        {
                            ControlCommand::BackendSuccess => {
                                backend.set_next(NextBehavior::Success);
                                Ok((ControlResult::Ack { accepted: true }, false))
                            }
                            ControlCommand::BlockNextCall => {
                                backend.set_next(NextBehavior::Block);
                                Ok((ControlResult::Ack { accepted: true }, false))
                            }
                            ControlCommand::ReleaseBlockedCall => Ok((
                                ControlResult::Ack {
                                    accepted: backend.release_blocked().await,
                                },
                                false,
                            )),
                            ControlCommand::TypedFailure => {
                                backend.set_next(NextBehavior::Failure);
                                Ok((ControlResult::Ack { accepted: true }, false))
                            }
                            ControlCommand::OutageBegin => {
                                backend.outage.store(true, Ordering::SeqCst);
                                Ok((ControlResult::Ack { accepted: true }, false))
                            }
                            ControlCommand::OutageEnd => {
                                backend.outage.store(false, Ordering::SeqCst);
                                Ok((ControlResult::Ack { accepted: true }, false))
                            }
                            ControlCommand::Counters => {
                                let mut counters = backend.counters.snapshot();
                                counters.cassette_refused = recorder
                                    .as_ref()
                                    .map_or(0, |recorder| recorder.redaction_refusals() as u64);
                                Ok((ControlResult::Counters(counters), false))
                            }
                            ControlCommand::UserHintOutcome => Ok((
                                ControlResult::UserHint {
                                    outcome: core.user_hint_outcome_for_test(),
                                },
                                false,
                            )),
                            ControlCommand::HistorySummarizerLive => Ok((
                                ControlResult::Live {
                                    live: core.history_summarizer_live_for_test(),
                                },
                                false,
                            )),
                            ControlCommand::BlockOrderJudgingLive => Ok((
                                ControlResult::Live {
                                    live: core.block_order_judging_live_for_test(),
                                },
                                false,
                            )),
                            ControlCommand::ScriptCases { entries } => backend
                                .script()
                                .select(&entries)
                                .map(|()| (ControlResult::Ack { accepted: true }, false))
                                .map_err(|error| error.code()),
                            ControlCommand::ScriptStatus => {
                                Ok((ControlResult::Script(backend.script().status()), false))
                            }
                            ControlCommand::MemoryAdmission { object_id, event } => {
                                let token = backend.admission_token();
                                core.kernel_store_for_test()
                                    .ok_or("kernel_unavailable")
                                    .and_then(|kernel| {
                                        memory_admission(&kernel, &object_id, event, &token)
                                    })
                                    .map(|result| (result, false))
                            }
                            ControlCommand::MemorySeed {
                                anchor,
                                object_id,
                                category,
                                text,
                            } => {
                                let token = backend.admission_token();
                                core.kernel_store_for_test()
                                    .ok_or("kernel_unavailable")
                                    .and_then(|kernel| {
                                        memory_seed(
                                            &kernel, &anchor, &object_id, &category, &text, &token,
                                        )
                                    })
                                    .map(|result| (result, false))
                            }
                            ControlCommand::ScriptSource { scenario } => {
                                crate::case_script::source_records(&scenario)
                                    .map(|records| (ControlResult::Source(records), false))
                                    .map_err(|error| error.code())
                            }
                            ControlCommand::LiveSourceDescriptors => core
                                .kernel_store_for_test()
                                .ok_or("kernel_unavailable")
                                .and_then(|kernel| live_source_descriptors(&kernel))
                                .map(|rows| (ControlResult::Source(rows), false)),
                            ControlCommand::SourceCaptureReport => {
                                let (report, idle) = core.source_capture_report_for_test();
                                Ok((
                                    ControlResult::Source(
                                        serde_json::json!({ "report": report, "idle": idle }),
                                    ),
                                    false,
                                ))
                            }
                            ControlCommand::ReviewWitness { project_root } => {
                                crate::review_witness::run(&core, &project_root)
                                    .await
                                    .map(|witness| (ControlResult::ReviewWitness(witness), false))
                            }
                            ControlCommand::ReviewDrain => core
                                .drain_memory_reviewer()
                                .await
                                .ok_or("memory_reviewer_unavailable")
                                .map(|settled| {
                                    (
                                        ControlResult::Source(
                                            serde_json::json!({ "settled": settled }),
                                        ),
                                        false,
                                    )
                                }),
                            ControlCommand::GracefulShutdown => {
                                Ok((ControlResult::Ack { accepted: true }, true))
                            }
                        };
                        let (result, stop) = match outcome {
                            Ok(outcome) => outcome,
                            Err(code) => {
                                write_response(&mut stream, &rejected(Some(request.id), code))
                                    .await?;
                                continue;
                            }
                        };
                        let response = ControlResponse {
                            id: Some(request.id),
                            ok: true,
                            result: Some(result),
                            error: None,
                        };
                        write_response(&mut stream, &response).await?;
                        if stop {
                            shutdown.cancel();
                            return Ok(());
                        }
                        continue;
                    }
                    Err(error) => {
                        let code = if error.to_string().contains("unknown variant") {
                            "unknown_command"
                        } else {
                            "malformed_request"
                        };
                        let id = serde_json::from_slice::<ControlId>(&line)
                            .ok()
                            .map(|probe| {
                                let _ = probe.command;
                                probe.id
                            });
                        rejected(id, code)
                    }
                },
            };
            write_response(&mut stream, &response).await?;
        }
    }

    async fn run_control_server(
        listener: Arc<UnixListener>,
        backend: Arc<ControlledBackend>,
        recorder: Option<Arc<CassetteBackend>>,
        core: Arc<daemon::HandlerCore>,
        shutdown: CancellationToken,
        accepting: tokio::sync::oneshot::Sender<()>,
    ) -> io::Result<()> {
        let _ = accepting.send(());
        let mut connections = tokio::task::JoinSet::new();
        loop {
            tokio::select! {
                biased;
                () = shutdown.cancelled() => break,
                accepted = listener.accept() => {
                    // A listener that stops accepting leaves the host without a control endpoint; cancelling the host surfaces the failure instead of hanging the fixture.
                    let (stream, _) = match accepted {
                        Ok(accepted) => accepted,
                        Err(error) => {
                            shutdown.cancel();
                            return Err(error);
                        }
                    };
                    let backend = Arc::clone(&backend);
                    let recorder = recorder.clone();
                    let core = Arc::clone(&core);
                    let shutdown = shutdown.clone();
                    connections.spawn(async move {
                        let _ =
                            handle_control_connection(stream, backend, recorder, core, shutdown)
                                .await;
                    });
                }
                Some(_) = connections.join_next(), if !connections.is_empty() => {}
            }
        }
        while connections.join_next().await.is_some() {}
        Ok(())
    }

    fn prepare_state_root(path: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
        if path.as_os_str().is_empty() {
            return Err("state root must not be empty".into());
        }
        if path.exists() {
            let metadata = fs::symlink_metadata(path)?;
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err("state root must be a real directory".into());
            }
        } else {
            fs::create_dir_all(path)?;
        }
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        if fs::symlink_metadata(path)?.permissions().mode() & 0o777 != 0o700 {
            return Err("state root is not owner-only".into());
        }
        Ok(())
    }

    /// Identity of the socket inode this fixture bound, so teardown unlinks only its own socket.
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct SocketIdentity {
        dev: u64,
        ino: u64,
    }

    fn socket_identity(path: &Path) -> io::Result<SocketIdentity> {
        let metadata = fs::symlink_metadata(path)?;
        Ok(SocketIdentity {
            dev: metadata.dev(),
            ino: metadata.ino(),
        })
    }

    /// Removes `path` only while it still names the socket this fixture bound; a successor that
    /// replaced a stale socket during a handover keeps its own.
    fn unlink_own_control_socket(path: &Path, own: SocketIdentity) -> io::Result<()> {
        match socket_identity(path) {
            Ok(current) if current == own => match fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            },
            Ok(_) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn bind_control_socket(path: &Path) -> Result<UnixListener, Box<dyn Error + Send + Sync>> {
        if let Ok(metadata) = fs::symlink_metadata(path) {
            if !metadata.file_type().is_socket() {
                return Err("control path exists and is not a socket".into());
            }
            // An accepting control socket must not be unlinked: its listener would stay live but unreachable.
            match std::os::unix::net::UnixStream::connect(path) {
                Ok(_) => {
                    return Err(
                        "another direct-host fixture is live at this state root; its control socket still accepts connections".into(),
                    );
                }
                Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                    fs::remove_file(path)?;
                }
                Err(error) => return Err(error.into()),
            }
        }
        let listener = UnixListener::bind(path)?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        if fs::symlink_metadata(path)?.permissions().mode() & 0o777 != 0o600 {
            return Err("control socket is not owner-only".into());
        }
        Ok(listener)
    }

    fn storage_init(root: &Path) -> Result<HostInit, Box<dyn Error + Send + Sync>> {
        let descriptor = daemon::managed_store_descriptor(root)?;
        Ok(HostInit {
            host_capabilities: Vec::new(),
            storage: Some(serde_json::to_value(descriptor).expect("storage descriptor serializes")),
        })
    }

    /// Readiness is this process's own incarnation publishing: the lifecycle record at `root` must classify `Running` and carry this process's PID, so a live managed host's publication or a crashed host's stale file at the same path does not count.
    fn own_incarnation_is_running(root: &Path) -> bool {
        host_runtime::probe_lifecycle(Some(root), &host_runtime::ProbeFreshness::default())
            .ok()
            .is_some_and(|observed| {
                observed.state == host_runtime::LifecycleState::Running
                    && observed
                        .record
                        .as_ref()
                        .is_some_and(|record| record.pid == std::process::id())
            })
    }

    /// `Ok` when no host process holds `root`'s runtime or lifetime lock; a held lock (a host starting, running, or stopping) or an unreadable lifecycle refuses.
    fn no_host_holds(root: &Path) -> Result<(), String> {
        match host_runtime::probe_lifecycle(Some(root), &host_runtime::ProbeFreshness::default()) {
            Ok(observed) if observed.instance_lock_free && observed.lifetime_lock_free => Ok(()),
            Ok(observed) => Err(format!(
                "a host holds the state root ({:?})",
                observed.state
            )),
            Err(error) => Err(format!(
                "the state root's lifecycle could not be read: {error:?}"
            )),
        }
    }

    async fn wait_for_publication(
        root: &Path,
        publication: &Path,
        host: &mut tokio::task::JoinHandle<Result<(), host_runtime::HostError>>,
    ) -> Result<(), Box<dyn Error + Send + Sync>> {
        let deadline = tokio::time::Instant::now() + READY_TIMEOUT;
        loop {
            if own_incarnation_is_running(root)
                && host_runtime::read_connection_file(publication).is_ok()
            {
                return Ok(());
            }
            if host.is_finished() {
                // Only `run` may await `host`; polling its completed `JoinHandle` again panics and skips control-socket cleanup.
                return Err("host exited before readiness".into());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err("host did not publish before readiness deadline".into());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    /// The model backend the fixture serves: its own controlled backend, that
    /// backend recorded into a cassette written at shutdown, or a cassette
    /// replayed strictly with the controlled backend never consulted.
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum CassetteMode {
        Off,
        Record { path: PathBuf, namespace: String },
        Replay { path: PathBuf, namespace: String },
    }

    struct Args {
        root: PathBuf,
        cassette: CassetteMode,
        harness_runtime: Option<PathBuf>,
        search: SearchRoute,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum SearchRoute {
        Legacy,
        Production { payload_manifest: PathBuf },
    }

    const USAGE: &str = "usage: direct_host_fixture --state-root <path> \
        [--cassette-record <file> | --cassette-replay <file>] [--cassette-namespace <ns>] \
        [--harness-runtime <file>] \
        [--query-route production --local-embeddings-manifest <payload-manifest.json>]";

    /// One pinned harness closure: its manifest and the directories its source roots name.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct ClosureSpec {
        manifest: host_runtime::harness_closure::ClosureManifest,
        source_roots: std::collections::BTreeMap<String, PathBuf>,
    }

    /// `--harness-runtime` runs ModelExecution through the real OpenCode and Pi backends: each
    /// closure is materialized and revalidated as `eidnara-host` does, the backends see only
    /// `credentials` as the startup envelope's rows, and OpenCode's inline config points each
    /// provider in `opencode_provider_base_urls` at its base URL. Pi reaches a peer through a
    /// provider extension its closure carries. The fixture owns its store alone: a fresh root, one
    /// process, Linux, so materialization runs without the launcher's transaction lock.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct HarnessRuntime {
        opencode: ClosureSpec,
        pi: ClosureSpec,
        opencode_provider_base_urls: std::collections::BTreeMap<String, String>,
        credentials: Vec<(String, String)>,
    }

    fn harness_runtime_component(
        root: &Path,
        spec: &Path,
    ) -> Result<ModelExecutionComponent, Box<dyn Error + Send + Sync>> {
        use host_runtime::harness_closure::{ClosureCandidate, HarnessClosureStore};
        use host_runtime::model_execution::backend::HarnessDispatchBackend;
        use host_runtime::model_execution::opencode::{OpenCodeBackend, OpenCodeRuntime};
        use host_runtime::model_execution::pi::{PiBackend, PiRuntimeDescriptor};
        use host_runtime::model_execution::subprocess::EnvSnapshot;
        use host_runtime::model_execution::subprocess::group_registry::StateRoot;

        let spec: HarnessRuntime = serde_json::from_slice(&std::fs::read(spec)?)?;
        let store_root = root.join("harness-closures");
        std::fs::create_dir_all(&store_root)?;
        std::fs::set_permissions(&store_root, std::fs::Permissions::from_mode(0o700))?;
        let store = HarnessClosureStore::open(&store_root)
            .map_err(|error| format!("closure store: {}", error.detail()))?;
        let materialize = |closure: ClosureSpec, harness: &str| {
            store
                .materialize(
                    &ClosureCandidate {
                        manifest: closure.manifest,
                        source_roots: closure.source_roots,
                    },
                    &std::collections::BTreeSet::new(),
                )
                .map(Arc::new)
                .map_err(|error| format!("{harness} closure: {}", error.detail()))
        };
        let env = EnvSnapshot::capture_from(
            spec.credentials
                .iter()
                .map(|(name, value)| (name.into(), value.into())),
        )?;
        let state_root = StateRoot::resolve(Some(root))?;

        let opencode = materialize(spec.opencode, "opencode")?;
        let executable_node = opencode
            .manifest()
            .executable
            .clone()
            .ok_or("opencode closure names no executable")?;
        let mut opencode = OpenCodeBackend::new(
            OpenCodeRuntime {
                closure: opencode,
                executable_node,
            },
            env.clone(),
            state_root.clone(),
        );
        for (provider, base_url) in &spec.opencode_provider_base_urls {
            opencode = opencode.with_provider_base_url(provider, base_url);
        }

        let pi = materialize(spec.pi, "pi")?;
        let interpreter_node = pi
            .manifest()
            .interpreter
            .clone()
            .ok_or("pi closure names no interpreter")?;
        let entrypoint_node = pi
            .manifest()
            .entrypoint
            .clone()
            .ok_or("pi closure names no entrypoint")?;
        let provider_extension_nodes = pi.manifest().extensions.clone();
        let pi = PiBackend::new(
            PiRuntimeDescriptor {
                closure: pi,
                interpreter_node,
                entrypoint_node,
                provider_extension_nodes,
            },
            env.clone(),
            state_root.clone(),
        );
        Ok(ModelExecutionComponent::new_with_credentials(
            Arc::new(HarnessDispatchBackend::new(
                Arc::new(opencode),
                Arc::new(pi),
            )),
            env,
            None,
            state_root,
        ))
    }

    #[cfg(not(target_os = "macos"))]
    #[derive(Deserialize)]
    struct PayloadManifest {
        files: Vec<PayloadFile>,
    }

    #[cfg(not(target_os = "macos"))]
    #[derive(Deserialize)]
    struct PayloadFile {
        path: String,
        sha256: String,
    }

    /// The production route's embedding lane and the fixture admission records derived from its bundle manifest, which `install` writes under the state root once the fixture owns it.
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    struct ProductionSearch {
        lane: LocalEmbeddingsComponent,
        runtime_manifest: Vec<u8>,
        campaign: Vec<u8>,
        model: String,
        payload_manifest: PathBuf,
    }

    impl ProductionSearch {
        fn install(&self, root: &Path) -> Result<(), Box<dyn Error + Send + Sync>> {
            daemon::projection_admission::install(root, &self.runtime_manifest, &self.campaign)
                .map_err(|refusal| format!("search admission records refused: {refusal}"))?;
            eprintln!(
                "direct_host_fixture: search route production, embedding model {}, payload {}, admission from fixture records",
                self.model,
                self.payload_manifest.display(),
            );
            Ok(())
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn production_search(
        payload_manifest: &Path,
    ) -> Result<ProductionSearch, Box<dyn Error + Send + Sync>> {
        use crate::payload_local_embeddings::{BUNDLE_MANIFEST, ORT_LIBRARY};
        let manifest: PayloadManifest = serde_json::from_slice(&fs::read(payload_manifest)?)?;
        let payload_root = payload_manifest
            .parent()
            .ok_or("the payload manifest path names no directory")?;
        let sha256_of = |path: &str| {
            manifest
                .files
                .iter()
                .find(|file| file.path == path)
                .map(|file| file.sha256.as_str())
        };
        for path in [ORT_LIBRARY, BUNDLE_MANIFEST] {
            if sha256_of(path).is_none() {
                return Err(format!("the payload manifest names no {path}").into());
            }
        }
        let bundle_bytes = fs::read(payload_root.join(BUNDLE_MANIFEST))?;
        let digest: String = sha2::Sha256::digest(&bundle_bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if sha256_of(BUNDLE_MANIFEST) != Some(digest.as_str()) {
            return Err("the bundle manifest's digest differs from the payload manifest's".into());
        }
        let bundle: serde_json::Value = serde_json::from_slice(&bundle_bytes)?;
        let (runtime_manifest, campaign) = crate::search_admission::records(&bundle)?;
        Ok(ProductionSearch {
            lane: crate::payload_local_embeddings::component(payload_root, sha256_of, None),
            runtime_manifest: serde_json::to_vec(&runtime_manifest)?,
            campaign: serde_json::to_vec(&campaign)?,
            model: bundle["model"].as_str().unwrap_or("unnamed").to_owned(),
            payload_manifest: payload_manifest.to_owned(),
        })
    }

    #[cfg(target_os = "macos")]
    fn production_search(
        _payload_manifest: &Path,
    ) -> Result<ProductionSearch, Box<dyn Error + Send + Sync>> {
        Err("the production search route runs the Linux embedding lane".into())
    }

    fn parse_args() -> Result<Args, Box<dyn Error + Send + Sync>> {
        parse_args_from(std::env::args_os().skip(1))
    }

    fn parse_args_from(
        mut args: impl Iterator<Item = std::ffi::OsString>,
    ) -> Result<Args, Box<dyn Error + Send + Sync>> {
        let (mut root, mut record, mut replay, mut namespace) = (None, None, None, None);
        let mut harness_runtime = None;
        let (mut query_route, mut embeddings_manifest) = (None, None);
        while let Some(flag) = args.next() {
            let value = args.next().ok_or(USAGE)?;
            match flag.to_str().ok_or(USAGE)? {
                "--state-root" => root = Some(PathBuf::from(&value)),
                "--cassette-record" => record = Some(PathBuf::from(&value)),
                "--cassette-replay" => replay = Some(PathBuf::from(&value)),
                "--harness-runtime" => harness_runtime = Some(PathBuf::from(&value)),
                "--cassette-namespace" => {
                    namespace = Some(value.to_str().ok_or(USAGE)?.to_string())
                }
                "--query-route" => query_route = Some(value.to_str().ok_or(USAGE)?.to_string()),
                "--local-embeddings-manifest" => embeddings_manifest = Some(PathBuf::from(&value)),
                _ => return Err(USAGE.into()),
            }
        }
        let root = root.ok_or(USAGE)?;
        let cassette = match (record, replay, namespace) {
            (None, None, None) => CassetteMode::Off,
            (Some(path), None, Some(namespace)) => CassetteMode::Record { path, namespace },
            (None, Some(path), Some(namespace)) => CassetteMode::Replay { path, namespace },
            _ => return Err(USAGE.into()),
        };
        if harness_runtime.is_some() && cassette != CassetteMode::Off {
            return Err(USAGE.into());
        }
        let search = match (query_route.as_deref(), embeddings_manifest) {
            (None, None) => SearchRoute::Legacy,
            (Some("production"), Some(payload_manifest)) => {
                SearchRoute::Production { payload_manifest }
            }
            _ => return Err(USAGE.into()),
        };
        Ok(Args {
            root,
            cassette,
            harness_runtime,
            search,
        })
    }

    pub async fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
        let Args {
            root,
            cassette,
            harness_runtime,
            search,
        } = parse_args()?;
        prepare_state_root(&root)?;
        let root = host_runtime::data_dir_path(Some(&root))?;
        daemon::name_sqlite_temporary_directory(&root)?;
        // The payload is validated before the socket is bound; its admission records are written only once this process owns the state root and has built its host.
        let production = match &search {
            SearchRoute::Legacy => None,
            SearchRoute::Production { payload_manifest } => {
                Some(production_search(payload_manifest)?)
            }
        };
        let shutdown = CancellationToken::new();
        let backend = ControlledBackend::new(shutdown.clone());
        let mut recording: Option<(Arc<CassetteBackend>, PathBuf)> = None;
        let model_backend: Arc<dyn LlmExecutionBackend> = match &cassette {
            CassetteMode::Off => Arc::clone(&backend) as Arc<dyn LlmExecutionBackend>,
            CassetteMode::Record { path, namespace } => {
                // The recording is renamed into place at exit; a file already
                // there is a cassette someone trusts, never replaced.
                if path.symlink_metadata().is_ok() {
                    return Err(format!("cassette destination exists: {}", path.display()).into());
                }
                let recorder = CassetteBackend::recording(
                    namespace,
                    Arc::clone(&backend) as Arc<dyn LlmExecutionBackend>,
                );
                recording = Some((Arc::clone(&recorder), path.clone()));
                recorder
            }
            CassetteMode::Replay { path, namespace } => {
                let file: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
                CassetteBackend::replaying(namespace, &file)
                    .map_err(|error| format!("cassette replay refused: {error:?}"))?
            }
        };
        // The cassette is checked and loaded above, before the socket is bound:
        // a refused start returns before there is a socket to leave behind.
        let control_path = root.join(CONTROL_FILE);
        // The lifecycle transaction lock serializes the stale-check, unlink, and bind against another fixture starting on the same root, so two fixtures cannot both read a refused connection and replace each other's socket.
        let (listener, own_socket) = {
            let _transaction =
                host_runtime::LifecycleTransactionLock::acquire_exclusive(Some(&root))?;
            let listener = Arc::new(bind_control_socket(&control_path)?);
            let own_socket = socket_identity(&control_path)?;
            (listener, own_socket)
        };
        let production_lane = production
            .as_ref()
            .map(|production| production.lane.clone());
        let publication =
            host_runtime::runtime_dir_path(Some(&root))?.join(host_runtime::CONNECTION_FILE_NAME);
        let model_execution = match &harness_runtime {
            Some(spec) => harness_runtime_component(&root, spec)?,
            None => ModelExecutionComponent::new(
                model_backend,
                host_runtime::model_execution::subprocess::group_registry::StateRoot::resolve(
                    Some(&root),
                )?,
            ),
        };
        let model_execution =
            if std::env::var_os(MOVED_CLAIMS_DIFFER_ENV).is_some_and(|set| set == "1") {
                model_execution
            } else {
                model_execution.taking_moved_claims()
            };
        // The worker runs here as it does under `eidnara-host`: a root whose user tier sets `memory_reviewer.enabled` is reviewed through this host's model execution. The fixture's envelope carries no credential for the reviewer's own connection, so an activation record opens nothing here.
        let memory_reviewer_host = Arc::new(daemon::memory_reviewer::worker::MemoryReviewerHost {
            supervisor: model_execution.supervisor(),
            credentials: Default::default(),
            credential_identities: Default::default(),
            worker_instance: "memory_reviewer-worker:direct-host-fixture".to_owned(),
            names_bedrock_endpoint: false,
        });
        let handler = daemon::Handler::new_with_connection_file(Some(publication.clone()))
            .with_memory_reviewer_host(memory_reviewer_host);
        let handler = match &production_lane {
            Some(lane) => {
                let handler = handler.with_local_embeddings(lane.clone());
                handler
                    .set_query_route_limits(Some(
                        daemon::query_route::QueryRouteLimits::production(),
                    ))
                    .map_err(|refusal| format!("query route limits refused: {refusal}"))?;
                handler
            }
            None => handler,
        };
        let (accepting_tx, accepting_rx) = tokio::sync::oneshot::channel();
        let control_shutdown = shutdown.clone();
        let control_backend = Arc::clone(&backend);
        let control_recorder = recording.as_ref().map(|(recorder, _)| Arc::clone(recorder));
        let control_core = handler.core_for_test();
        let control_listener = Arc::clone(&listener);
        let control_task = tokio::spawn(async move {
            run_control_server(
                control_listener,
                control_backend,
                control_recorder,
                control_core,
                control_shutdown,
                accepting_tx,
            )
            .await
        });
        accepting_rx
            .await
            .map_err(|_| "control server failed to start")?;

        let local_embeddings = production_lane.unwrap_or_else(local_embeddings_component);
        let composite = StaticComposite::new(handler, local_embeddings, model_execution)?;
        let config = HostConfig {
            data_dir: Some(root.clone()),
            daemon_ver: "eidnara-host/direct-host-fixture".to_owned(),
            init: storage_init(&root)?,
            limits: host_runtime::HostLimits {
                // The runtime deducts every linked component's declared retention from the resident budget, so the budget grows by the composite's own declarations.
                max_resident_bytes: host_runtime::HostLimits::default().max_resident_bytes
                    + host_runtime::HostHandler::resource_declarations(&composite)
                        .iter()
                        .map(|declaration| declaration.retained_resident_bytes)
                        .sum::<u64>(),
                ..host_runtime::HostLimits::default()
            },
            ..Default::default()
        };
        // The records are written after every fallible step that builds the host, so a start that fails before this point leaves the state root's admission as it found it. An install that fails partway can leave records from two payloads; the projection gate admits only records whose identity matches the running lane, so a mixed pair closes admission and search stays on the labeled snapshot fallback. A refused install also unlinks the socket this process bound.
        if let Some(production) = &production {
            // A daemon that owns the data home holds no fixture control socket, so its lifecycle record is checked too; the records are left untouched for it.
            if let Err(reason) = no_host_holds(&root) {
                let _ = unlink_own_control_socket(&control_path, own_socket);
                return Err(format!("{reason}; search admission records left unchanged").into());
            }
            production.install(&root).inspect_err(|_| {
                let _ = unlink_own_control_socket(&control_path, own_socket);
            })?;
        }
        let host_shutdown = shutdown.clone();
        let mut host =
            tokio::spawn(async move { host_runtime::run(composite, config, host_shutdown).await });

        let signal_shutdown = shutdown.clone();
        let signal_task = tokio::spawn(async move {
            let mut signal =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("SIGTERM handler installs");
            if signal.recv().await.is_some() {
                signal_shutdown.cancel();
            }
        });

        let ready = wait_for_publication(&root, &publication, &mut host).await;
        if ready.is_ok() {
            let record = serde_json::json!({
                "status": "ready",
                "catalog": CATALOG,
                "debug_assertions": cfg!(debug_assertions),
                "model_workers": host_runtime::model_execution::config::MAX_BACKEND_PROCESSES,
            });
            let mut stdout = io::stdout().lock();
            serde_json::to_writer(&mut stdout, &record)?;
            stdout.write_all(b"\n")?;
            stdout.flush()?;
        } else {
            shutdown.cancel();
        }

        let host_result = host.await?;
        shutdown.cancel();
        // A refused cassette is reported after the socket and publication are
        // cleaned up, so a refusal leaves no stale control socket behind.
        let cassette_written: Result<(), Box<dyn Error + Send + Sync>> = match recording {
            Some((recorder, path)) => recorder
                .file()
                .map_err(|error| format!("cassette refused: {error:?}").into())
                .and_then(|file| {
                    let bytes = serde_json::to_vec_pretty(&file)?;
                    write_then_rename(&path, &bytes)?;
                    Ok(())
                }),
            None => Ok(()),
        };
        signal_task.abort();
        let _ = signal_task.await;
        // The socket is unlinked while this listener is still bound, so a successor that connects in this window is accepted into the backlog and refuses to start rather than replacing the socket between the inode check and the unlink.
        let unlinked = unlink_own_control_socket(&control_path, own_socket);
        control_task.await??;
        drop(listener);
        unlinked?;
        host_result?;
        ready?;
        cassette_written
    }

    #[cfg(test)]
    mod tests {
        use daemon::kernel_route_fixtures::{
            commit_verified_memory, intent, project_scope_spec, seed_domain,
        };

        use super::*;
        use crate::case_script::Record;

        fn visibility(result: Result<ControlResult, &'static str>) -> Result<&'static str, String> {
            match result {
                Ok(ControlResult::Admission { visibility, .. }) => Ok(visibility),
                Ok(_) => Err("not an admission result".to_string()),
                Err(code) => Err(code.to_string()),
            }
        }

        fn sink(status: SinkStatus) -> EventSink {
            EventSink::new(Arc::new(move |_| status))
        }

        fn parse(args: &[&str]) -> Result<Args, String> {
            parse_args_from(args.iter().map(std::ffi::OsString::from))
                .map_err(|error| error.to_string())
        }

        #[test]
        fn the_production_route_takes_both_search_flags_and_the_default_stays_legacy() {
            let base = ["--state-root", "/state"];
            assert_eq!(parse(&base).unwrap().search, SearchRoute::Legacy);
            let production = parse(&[
                "--state-root",
                "/state",
                "--query-route",
                "production",
                "--local-embeddings-manifest",
                "/payload/payload-manifest.json",
            ])
            .unwrap();
            assert_eq!(
                production.search,
                SearchRoute::Production {
                    payload_manifest: PathBuf::from("/payload/payload-manifest.json")
                }
            );
            for refused in [
                &["--query-route", "production"][..],
                &[
                    "--local-embeddings-manifest",
                    "/payload/payload-manifest.json",
                ],
                &[
                    "--query-route",
                    "fused",
                    "--local-embeddings-manifest",
                    "/payload/payload-manifest.json",
                ],
            ] {
                let args: Vec<&str> = base.iter().chain(refused).copied().collect();
                assert_eq!(parse(&args).err().as_deref(), Some(USAGE), "{refused:?}");
            }
        }

        fn filler_summary(script: &Mutex<CaseScript>) -> Option<Summary> {
            let mut script = lock_script(script);
            script.select(&["filler".to_owned()]).unwrap();
            let records = [Record {
                start: 1,
                end: 1,
                text: "x".to_owned(),
            }];
            Some(Summary::Scripted(script.answer(&records).unwrap().unwrap()))
        }

        #[test]
        fn admission_controls_after_a_fixture_restart_apply_to_the_persisted_kernel() {
            let root = tempfile::tempdir().unwrap();
            let store = kernel::KernelStore::open(root.path()).unwrap();
            seed_domain(&store);
            store
                .commit(intent("project-scope"), |envelope| {
                    envelope.insert_scope(project_scope_spec("scope-project", "project-digest"))?;
                    Ok(String::new())
                })
                .unwrap();
            commit_verified_memory(
                &store,
                "anchor",
                "mem_anchor",
                "scope-project",
                "ARCHITECTURE",
                "anchor",
            );

            let first = ControlledBackend::new(CancellationToken::new());
            let seeded = memory_seed(
                &store,
                "mem_anchor",
                "mem_seeded",
                "ARCHITECTURE",
                "seeded",
                &first.admission_token(),
            );
            assert_eq!(visibility(seeded), Ok("automatic"));

            let restarted = ControlledBackend::new(CancellationToken::new());
            let withheld = memory_admission(
                &store,
                "mem_seeded",
                MemoryEvent::Quarantine,
                &restarted.admission_token(),
            );
            assert_eq!(visibility(withheld), Ok("audit_only"));
        }

        #[test]
        fn a_scripted_answer_counts_as_delivered_only_when_the_sink_accepts_it() {
            for (status, filled) in [(SinkStatus::Closed, 0), (SinkStatus::Accepted, 1)] {
                let script = Mutex::new(CaseScript::default());
                let counters = BackendCounters::default();
                let summary = filler_summary(&script);
                assert!(emit_summary(&sink(status), summary, "x", &script, &counters).is_ok());
                assert_eq!(lock_script(&script).status().filled, filled, "{status:?}");
            }
        }

        #[tokio::test]
        async fn an_oversized_response_reaches_the_client_as_a_typed_rejection() {
            let (mut server, mut client) = UnixStream::pair().unwrap();
            let response = ControlResponse {
                id: Some(7),
                ok: true,
                result: Some(serde_json::Value::String("x".repeat(MAX_CONTROL_LINE))),
                error: None,
            };
            write_response(&mut server, &response).await.unwrap();
            let line = match read_bounded_line(&mut client).await.unwrap() {
                Some(BoundedLine::Line(line)) => line,
                Some(BoundedLine::Oversized) => panic!("the rejection line was oversized"),
                None => panic!("the server closed the connection without a line"),
            };
            let rejection: serde_json::Value = serde_json::from_slice(&line).unwrap();
            assert_eq!(
                rejection,
                serde_json::json!({
                    "id": 7,
                    "ok": false,
                    "error": {"code": "response_too_large", "message": "control request rejected"},
                })
            );
        }
    }
}

/// The fixture allocates as `eidnara-host` does, so its passes measure the shipped allocator.
#[cfg(unix)]
#[global_allocator]
static GLOBAL_ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(unix)]
fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    daemon::process_memory::limit_c_heap_arenas();
    daemon::descriptor_table::reserve();
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()?
        .block_on(unix::run())
}

#[cfg(not(unix))]
fn main() {
    compile_error!("direct_host_fixture is Unix-only");
}
