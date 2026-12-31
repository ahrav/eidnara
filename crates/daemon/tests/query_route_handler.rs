//! `retrieval.query` through the daemon handler.

mod support;

use std::num::NonZeroUsize;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::route_identity;
use daemon::projection_gates::ProjectionHook;
use daemon::projection_lifecycle::{
    Cause, ConsumerBinding, ControlState, LifecycleRequest, ProjectionLifecycle, Transition,
};
use daemon::query_route::{
    DenseLimits, EmbedFailure, EmbedResult, LimitsRefusal, QueryEmbedder, QueryRouteLimits,
};
use host_runtime::local_embeddings::inference::InferenceError;
use host_runtime::local_embeddings::{
    LocalEmbeddingsComponent, LocalEmbeddingsLimits, SHIPPED_MAX_WAITING_QUERIES,
};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use kernel::{KernelStore, MAX_ELIGIBILITY_CANDIDATES};
use retrieval::fusion::{FusionParameters, LaneWeights};
use serde_json::{Value, json};
use support::embedding_fixtures::{GENERATION, identity, kernel_incarnation_id};
use support::kernel_daemon::{KernelDaemon, SESSION, StartOptions};
use support::projection_gate::{campaign_json, manifest_json_with, open_gate, write_records};
use tokio_util::sync::CancellationToken;

fn limits() -> QueryRouteLimits {
    QueryRouteLimits {
        query_bytes: NonZeroUsize::new(256).unwrap(),
        probes: NonZeroUsize::new(16).unwrap(),
        lexical_scan_rows: NonZeroUsize::new(256).unwrap(),
        lexical_accepted: NonZeroUsize::new(64).unwrap(),
        lexical_qualifying_matches: NonZeroUsize::new(10_000).unwrap(),
        lexical_rank_budget: NonZeroUsize::new(15_000).unwrap(),
        validation_batch: NonZeroUsize::new(16).unwrap(),
        exact_page_rows: NonZeroUsize::new(16).unwrap(),
        exact_pages: NonZeroUsize::new(4).unwrap(),
        fused_union: NonZeroUsize::new(64).unwrap(),
        result_rows: NonZeroUsize::new(32).unwrap(),
        response_bytes: NonZeroUsize::new(1 << 16).unwrap(),
        deadline_ceiling: Duration::from_secs(20),
        fusion: FusionParameters::new(
            LaneWeights {
                exact: 1.0,
                lexical: 1.0,
                dense: 1.0,
            },
            60.0,
        )
        .unwrap(),
        dense: None,
    }
}

fn request(project: &Path, query: &str) -> Value {
    json!({
        "method": "retrieval.query",
        "session_id": SESSION,
        "project_root": project.to_str().unwrap(),
        "query": query,
        "remaining_ms": 5_000,
        "destination": "local",
    })
}

fn body(outcome: PreparedOutcome) -> Value {
    match outcome {
        PreparedOutcome::Response(output) => output.json_for_test().unwrap().clone(),
        PreparedOutcome::Error { code, message } => panic!("{code}: {message}"),
        PreparedOutcome::Streamed => panic!("streamed"),
    }
}

fn error_code(outcome: PreparedOutcome) -> String {
    match outcome {
        PreparedOutcome::Error { code, .. } => code,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn terminal(value: &Value) -> &str {
    assert_eq!(value["kind"], "terminal", "{value}");
    value["terminal"].as_str().unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scope_harness_and_disable_are_decided_before_any_candidate_read() {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project().to_owned();

    let mut foreign = request(&project, "id:rule");
    foreign["project_root"] = json!(project.join("elsewhere").to_str().unwrap());
    let refused = body(daemon.outcome(foreign).await);
    assert_eq!(refused["state"]["kind"], "invalid", "{refused}");
    assert_eq!(refused["state"]["reason"], "project_mismatch");

    let mut unbound = request(&project, "id:rule");
    unbound["session_id"] = json!("someone-else");
    assert!(matches!(
        daemon.outcome(unbound).await,
        PreparedOutcome::Error { .. }
    ));

    let disabled = body(daemon.outcome(request(&project, "id:rule")).await);
    assert_eq!(terminal(&disabled), "disabled");

    let mut over = limits();
    over.validation_batch = NonZeroUsize::new(MAX_ELIGIBILITY_CANDIDATES + 1).unwrap();
    assert_eq!(
        daemon.handler().set_query_route_limits(Some(over)),
        Err(LimitsRefusal::ValidationBatch {
            value: MAX_ELIGIBILITY_CANDIDATES + 1
        })
    );
    assert_eq!(
        terminal(&body(daemon.outcome(request(&project, "id:rule")).await)),
        "disabled",
        "a refused limit set installs nothing"
    );
    daemon
        .handler()
        .set_query_route_limits(Some(limits()))
        .unwrap();

    let mut mismatched = request(&project, "id:rule");
    mismatched["harness"] = json!("another-harness");
    assert_eq!(
        terminal(&body(daemon.outcome(mismatched).await)),
        "unauthorized"
    );

    let mut claimed = request(&project, "id:rule");
    claimed["harness"] = json!("test");
    let passed = body(daemon.outcome(claimed).await);
    assert_eq!(terminal(&passed), "lane_unavailable");
    // No admission records are installed, so the refusal names the missing manifest.
    assert_eq!(passed["reason"], "no_manifest");

    let mut missing = request(&project, "id:rule");
    missing.as_object_mut().unwrap().remove("remaining_ms");
    assert_eq!(error_code(daemon.outcome(missing).await), "invalid_params");

    let mut destination = request(&project, "id:rule");
    destination["destination"] = json!("cloud");
    assert_eq!(
        error_code(daemon.outcome(destination.clone()).await),
        "invalid_params"
    );
    destination["destination"] = json!("remote");
    assert_eq!(
        terminal(&body(daemon.outcome(destination).await)),
        "lane_unavailable"
    );

    let mut destination = request(&project, "id:rule");
    destination["destination"] = json!(7);
    assert_eq!(
        error_code(daemon.outcome(destination).await),
        "invalid_params"
    );

    let long = request(&project, &"x".repeat(300));
    assert_eq!(error_code(daemon.outcome(long).await), "invalid_params");

    let mut unknown = request(&project, "id:rule");
    unknown["occurrence_ids"] = json!(["deadbeef"]);
    assert_eq!(error_code(daemon.outcome(unknown).await), "invalid_params");

    daemon.handler().set_query_route_limits(None).unwrap();
    assert_eq!(
        terminal(&body(daemon.outcome(request(&project, "id:rule")).await)),
        "disabled"
    );
    daemon.shutdown().await;
}

/// An installed limit set does not serve a route whose memory is off, whatever harness opened it: it answers `disabled`
/// to every request of its project, also to one whose body or harness claim another route refuses, and names a root of
/// another project first. The route opened ahead of the switch is the control that the same requests answer otherwise.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_route_whose_memory_is_off_is_disabled_under_an_installed_limit_set() {
    let daemon = KernelDaemon::start().await;
    let project = daemon.project().to_owned();
    daemon
        .handler()
        .set_query_route_limits(Some(limits()))
        .unwrap();
    std::fs::create_dir_all(project.join(".eidnara")).unwrap();
    let off = r#"{"memory": {"enabled": false}}"#;
    std::fs::write(project.join(".eidnara/eidnara.jsonc"), off).unwrap();
    let plain = request(&project, "id:rule");
    let mut claimed = plain.clone();
    claimed["harness"] = json!("another-harness");
    let mut malformed = plain.clone();
    malformed["query"] = json!(7);

    let on = |request| daemon.outcome(request);
    let (ranked, units) = daemon.outcome_observed(plain.clone(), false).await;
    assert_eq!(terminal(&body(ranked)), "lane_unavailable");
    assert_ne!(units, 0, "the ranking submits its work");
    assert_eq!(terminal(&body(on(claimed.clone()).await)), "unauthorized");
    assert_eq!(error_code(on(malformed.clone()).await), "invalid_params");
    for (channel, harness) in [(21, "opencode"), (22, "pi"), (23, "cli")] {
        let route = daemon.bind_another(channel, harness).await;
        for request in [&plain, &claimed, &malformed] {
            let handler = daemon.handler();
            let (answer, units) = handler
                .dispatch_value_for_test_observed(route, request.clone(), false)
                .await;
            let disabled = json!({"kind": "terminal", "terminal": "disabled"});
            assert_eq!((body(answer), units), (disabled, 0), "{harness}: {request}");
        }
        let foreign = request(&project.join("elsewhere"), "id:rule");
        let answer = body(daemon.outcome_on(route, foreign).await);
        assert_eq!(answer["state"]["reason"], "project_mismatch", "{harness}");
    }
    daemon.shutdown().await;
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

/// A daemon whose scheduled slices converged a family over an empty kernel, with the route enabled.
async fn converged_daemon() -> KernelDaemon {
    converged_daemon_with(&[]).await
}

/// [`converged_daemon`] under a fixture manifest whose `overrides` replace the named limits.
async fn converged_daemon_with(overrides: &[(&str, u64)]) -> KernelDaemon {
    converged_daemon_on(overrides, None).await
}

async fn converged_daemon_on(
    overrides: &[(&str, u64)],
    lane: Option<LocalEmbeddingsComponent>,
) -> KernelDaemon {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let kernel_root = home.join("eidnara").join("context");
    {
        let seed = KernelStore::open(kernel_root.join("kernel")).unwrap();
        drop(seed);
    }
    let incarnation = kernel_incarnation_id(&kernel_root);
    let identity = identity(&incarnation);
    write_records(
        &home,
        &manifest_json_with(&identity, &ProjectionHook::ALL, overrides),
        &campaign_json(&identity),
    );
    let request_record = LifecycleRequest {
        transition: Transition::Rebuilding,
        selected_generation: "unregistered".to_owned(),
        kernel_incarnation_id: incarnation,
        consumer: ConsumerBinding {
            consumer_id: "search-lifecycle".to_owned(),
            generation_id: GENERATION.to_owned(),
        },
        cause: Cause::DeletedAfterPruning,
        attempt_id: "rebuild-attempt".to_owned(),
        recovery_target: None,
        allowance: 3,
        deadline: now() + 60_000,
        authorization_ref: None,
    };
    let lifecycle = ProjectionLifecycle::open(&home).unwrap();
    lifecycle
        .record(&open_gate(), &request_record, now())
        .unwrap();

    let daemon = KernelDaemon::start_with(StartOptions {
        data: Some(data),
        lane,
        ..Default::default()
    })
    .await;
    daemon
        .handler()
        .set_query_route_limits(Some(limits()))
        .unwrap();
    let started = Instant::now();
    loop {
        if matches!(lifecycle.read(), ControlState::Current(_)) {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "scheduled slices did not reach Current: {:?}",
            lifecycle.read()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    daemon
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_running_daemon_serves_the_route_from_its_converged_family() {
    let daemon = converged_daemon().await;
    let project = daemon.project().to_owned();
    let fused = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(fused["kind"], "fused", "{fused}");
    assert_eq!(fused["degraded"], false);
    assert_eq!(fused["truncated"], false);
    assert_eq!(fused["lanes"]["exact"]["status"], "complete");
    assert_eq!(fused["lanes"]["lexical"]["status"], "complete");
    assert_eq!(fused["lanes"]["dense"]["status"], "undeclared");
    assert!(fused["entries"].as_array().unwrap().is_empty());

    let mut claimed = request(&project, "id:rule explicit contract");
    claimed["harness"] = json!("test");
    assert_eq!(body(daemon.outcome(claimed).await)["kind"], "fused");

    let store = daemon.store();
    let canonical = (store.tip().unwrap(), store.lease_epoch());
    daemon.handler().set_query_route_limits(None).unwrap();
    assert_eq!(
        terminal(&body(
            daemon
                .outcome(request(&project, "id:rule explicit contract"))
                .await
        )),
        "disabled"
    );
    assert_eq!((store.tip().unwrap(), store.lease_epoch()), canonical);
    daemon
        .handler()
        .set_query_route_limits(Some(limits()))
        .unwrap();
    let again = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(again, fused, "re-enabling needs no data change");
    assert_eq!((store.tip().unwrap(), store.lease_epoch()), canonical);

    let mut lapsed = request(&project, "id:rule explicit contract");
    lapsed["remaining_ms"] = json!(0);
    assert_eq!(error_code(daemon.outcome(lapsed).await), "invalid_params");
    daemon.shutdown().await;
}

async fn until(what: &str, holds: impl Fn() -> bool) {
    let started = Instant::now();
    while !holds() {
        assert!(started.elapsed() < Duration::from_secs(30), "never: {what}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

struct ScriptedEmbedder {
    outcome: EmbedResult,
    calls: AtomicUsize,
    delay: Duration,
}

impl QueryEmbedder for ScriptedEmbedder {
    fn embed<'a>(
        &'a self,
        _text: &'a str,
        _deadline: tokio::time::Instant,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = EmbedResult> + Send + 'a>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            tokio::time::sleep(self.delay).await;
            self.outcome.clone()
        })
    }
}

/// Holds its thread for `held` within one poll and answers `outcome` afterwards, so no timer of the route ends the wait in between. `handed` keeps the deadline it was given and the instant of the call.
struct UnyieldingEmbedder {
    outcome: EmbedResult,
    calls: AtomicUsize,
    handed: std::sync::OnceLock<(tokio::time::Instant, tokio::time::Instant)>,
    held: Duration,
}

impl QueryEmbedder for UnyieldingEmbedder {
    fn embed<'a>(
        &'a self,
        _text: &'a str,
        deadline: tokio::time::Instant,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = EmbedResult> + Send + 'a>> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.handed
                .set((deadline, tokio::time::Instant::now()))
                .unwrap();
            std::thread::sleep(self.held);
            self.outcome.clone()
        })
    }
}

fn dense_limits() -> QueryRouteLimits {
    let mut limits = limits();
    limits.dense = Some(DenseLimits {
        k: NonZeroUsize::new(8).unwrap(),
        page_rows: NonZeroUsize::new(4).unwrap(),
        max_rows: NonZeroUsize::new(64).unwrap(),
        unit_norm_tolerance: 1e-3,
    });
    limits
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn the_query_is_embedded_by_the_lane_before_the_scan_and_the_lane_degrades_typed() {
    let daemon = converged_daemon().await;
    let project = daemon.project().to_owned();
    daemon
        .handler()
        .set_query_route_limits(Some(dense_limits()))
        .unwrap();

    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(answer["kind"], "fused", "{answer}");
    assert_eq!(answer["degraded"], false);
    assert_eq!(answer["lanes"]["dense"]["status"], "complete");

    for reason in ["busy", "starting", "disabled"] {
        let embedder = Arc::new(ScriptedEmbedder {
            outcome: Err(EmbedFailure::Unavailable(reason)),
            calls: AtomicUsize::new(0),
            delay: Duration::ZERO,
        });
        daemon
            .handler()
            .set_query_embedder_for_test(Some(Arc::clone(&embedder) as Arc<dyn QueryEmbedder>));
        let started = Instant::now();
        let answer = body(
            daemon
                .outcome(request(&project, "id:rule explicit contract"))
                .await,
        );
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(answer["kind"], "fused", "{answer}");
        assert_eq!(answer["degraded"], true);
        assert_eq!(answer["lanes"]["dense"]["status"], "unavailable");
        assert_eq!(answer["lanes"]["dense"]["reason"], reason);
        assert_eq!(answer["lanes"]["exact"]["status"], "complete");
        assert_eq!(embedder.calls.load(Ordering::SeqCst), 1);
    }

    let faulted = Arc::new(ScriptedEmbedder {
        outcome: Err(EmbedFailure::Faulted),
        calls: AtomicUsize::new(0),
        delay: Duration::ZERO,
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&faulted) as Arc<dyn QueryEmbedder>));
    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(terminal(&answer), "lane_unavailable");
    assert_eq!(answer["reason"], "embedding_failed");

    // Behind half of the 4,000 ms budget and ahead of three quarters, so a share of three quarters takes this vector. The scan has the 2 s behind the share.
    let slow = Arc::new(ScriptedEmbedder {
        outcome: Ok(vec![1.0; 8]),
        calls: AtomicUsize::new(0),
        delay: Duration::from_millis(2_500),
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&slow) as Arc<dyn QueryEmbedder>));
    let mut outlasted = request(&project, "id:rule explicit contract");
    outlasted["remaining_ms"] = json!(4_000);
    let (outcome, units) = daemon.outcome_observed(outlasted, false).await;
    let answer = body(outcome);
    assert_eq!(answer["kind"], "fused", "{answer}");
    assert_eq!(answer["degraded"], true);
    assert_eq!(
        answer["lanes"]["dense"],
        json!({"status": "unavailable", "reason": "slow"}),
        "an embedder that outlasts its share of the budget degrades its lane alone"
    );
    assert_eq!(slow.calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        Arc::strong_count(&slow),
        2,
        "the wait is dropped, not left to a task: this test and the handler's override hold the embedder"
    );
    assert_eq!(units, 1, "the other lanes are scanned once");

    // One poll that returns behind the share, at 2,000 ms, and well ahead of the deadline: the timer has had no turn, and the answer comes too late all the same.
    let mut late = request(&project, "id:rule explicit contract");
    late["remaining_ms"] = json!(4_000);
    for outcome in [
        Ok(vec![1.0 / 8f32.sqrt(); 8]),
        Err(EmbedFailure::Unavailable("busy")),
        Err(EmbedFailure::Faulted),
    ] {
        let unyielding = Arc::new(UnyieldingEmbedder {
            outcome,
            calls: AtomicUsize::new(0),
            handed: Default::default(),
            held: Duration::from_millis(2_100),
        });
        daemon
            .handler()
            .set_query_embedder_for_test(Some(Arc::clone(&unyielding) as Arc<dyn QueryEmbedder>));
        let asked = tokio::time::Instant::now();
        let (outcome, units) = daemon.outcome_observed(late.clone(), false).await;
        // The request's deadline lies 4 s behind the point at which the handler derives its budget, which is behind `asked` and ahead of the embedder's call.
        let (deadline, called) = *unyielding.handed.get().unwrap();
        assert!(
            deadline - asked >= Duration::from_secs(4)
                && deadline - called <= Duration::from_secs(4),
            "the embedder is handed the request's deadline: {:?} behind the request and {:?} behind the call",
            deadline - asked,
            deadline - called
        );
        let answer = body(outcome);
        assert_eq!(answer["kind"], "fused", "{answer}");
        assert_eq!(answer["degraded"], true);
        assert_eq!(
            answer["lanes"]["dense"],
            json!({"status": "unavailable", "reason": "slow"}),
            "an answer first seen behind the share does not decide the search"
        );
        assert_eq!(unyielding.calls.load(Ordering::SeqCst), 1);
        assert_eq!(units, 1);
    }

    let mut lapsing = request(&project, "id:rule explicit contract");
    lapsing["remaining_ms"] = json!(200);
    for outcome in [Ok(vec![1.0; 8]), Err(EmbedFailure::Faulted)] {
        let unyielding = Arc::new(UnyieldingEmbedder {
            outcome,
            calls: AtomicUsize::new(0),
            handed: Default::default(),
            held: Duration::from_millis(400),
        });
        daemon
            .handler()
            .set_query_embedder_for_test(Some(Arc::clone(&unyielding) as Arc<dyn QueryEmbedder>));
        let (outcome, units) = daemon.outcome_observed(lapsing.clone(), false).await;
        assert_eq!(
            terminal(&body(outcome)),
            "deadline",
            "a budget that has lapsed when the wait ends is the request's verdict"
        );
        assert_eq!(unyielding.calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            units, 0,
            "no scan unit is submitted after the deadline lapsed"
        );
    }

    // The refusal is the one that a query gets which waits in the lane's queue while the lane shuts down.
    for (outcome, delay, ends) in [
        (
            Ok(vec![1.0 / 8f32.sqrt(); 8]),
            Duration::from_millis(1_500),
            "answers inside",
        ),
        (
            Err(EmbedFailure::Unavailable("disabled")),
            Duration::from_millis(1_500),
            "refuses inside",
        ),
        (
            Ok(vec![1.0 / 8f32.sqrt(); 8]),
            Duration::from_secs(4),
            "outlasts",
        ),
    ] {
        let waiting = Arc::new(ScriptedEmbedder {
            outcome,
            calls: AtomicUsize::new(0),
            delay,
        });
        daemon
            .handler()
            .set_query_embedder_for_test(Some(Arc::clone(&waiting) as Arc<dyn QueryEmbedder>));
        let ((outcome, units), ()) = tokio::join!(
            daemon.outcome_observed(request(&project, "id:rule explicit contract"), false),
            async {
                until("the embedder is called", || {
                    waiting.calls.load(Ordering::SeqCst) == 1
                })
                .await;
                daemon.handler().set_query_route_limits(None).unwrap();
            }
        );
        assert_eq!(
            terminal(&body(outcome)),
            "disabled",
            "a route disabled inside the wait starts no scan where the embedder {ends} the share"
        );
        assert_eq!(units, 0);
        daemon
            .handler()
            .set_query_route_limits(Some(dense_limits()))
            .unwrap();
    }

    let waiting = Arc::new(ScriptedEmbedder {
        outcome: Ok(vec![1.0 / 8f32.sqrt(); 8]),
        calls: AtomicUsize::new(0),
        delay: Duration::from_secs(4),
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&waiting) as Arc<dyn QueryEmbedder>));
    let cancel = CancellationToken::new();
    let started = Instant::now();
    let ((outcome, units), ()) = tokio::join!(
        daemon.outcome_cancellable(
            request(&project, "id:rule explicit contract"),
            cancel.clone()
        ),
        async {
            until("the embedder is called", || {
                waiting.calls.load(Ordering::SeqCst) == 1
            })
            .await;
            cancel.cancel();
        }
    );
    assert_eq!(terminal(&body(outcome)), "cancelled");
    assert!(
        started.elapsed() < Duration::from_millis(2_500),
        "a cancelled request leaves its wait ahead of the share: {:?}",
        started.elapsed()
    );
    assert_eq!(units, 0, "no scan unit is submitted after cancellation");

    let faulting = Arc::new(UnyieldingEmbedder {
        outcome: Err(EmbedFailure::Faulted),
        calls: AtomicUsize::new(0),
        handed: Default::default(),
        held: Duration::from_millis(1_500),
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&faulting) as Arc<dyn QueryEmbedder>));
    let cancel = CancellationToken::new();
    let canceller = tokio::spawn({
        let (faulting, cancel) = (Arc::clone(&faulting), cancel.clone());
        async move {
            until("the embedder is called", || {
                faulting.calls.load(Ordering::SeqCst) == 1
            })
            .await;
            cancel.cancel();
        }
    });
    let (outcome, units) = daemon
        .outcome_cancellable(request(&project, "id:rule explicit contract"), cancel)
        .await;
    canceller.await.unwrap();
    assert_eq!(
        terminal(&body(outcome)),
        "cancelled",
        "a cancellation is the verdict also where the embedder faults behind it"
    );
    assert_eq!(units, 0);

    let queued = Arc::new(ScriptedEmbedder {
        outcome: Ok(vec![1.0; 8]),
        calls: AtomicUsize::new(0),
        delay: Duration::ZERO,
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&queued) as Arc<dyn QueryEmbedder>));
    let (outcome, units) = daemon
        .outcome_observed(request(&project, "id:rule explicit contract"), true)
        .await;
    let answer = body(outcome);
    assert_eq!(terminal(&answer), "cancelled");
    assert_eq!(
        queued.calls.load(Ordering::SeqCst),
        0,
        "a request cancelled before its embedding step starts is not embedded"
    );
    assert_eq!(units, 0, "no scan unit is submitted after cancellation");

    daemon.handler().set_query_embedder_for_test(None);
    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(answer["lanes"]["dense"]["status"], "complete");
    daemon.shutdown().await;
}

/// Without a selected family the pin refuses the request, so its vector would serve nobody. The test above is the control: over a selected family the same request is embedded once. The home holds no record, so neither the request nor a slice begins the load of the idle lane behind the handler.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_prose_request_is_not_embedded_where_no_family_is_selected() {
    use host_runtime::local_embeddings::LocalEmbeddingsStatus;
    let data = tempfile::tempdir().unwrap();
    let lane = support::embedding_fixtures::lane_of_a_manifest_alone(data.path()).await;
    let daemon = KernelDaemon::start_with(StartOptions {
        data: Some(data),
        lane: Some(lane.clone()),
        ..Default::default()
    })
    .await;
    let within = Instant::now() + Duration::from_secs(30);
    while daemon.handler().search_lifecycle().is_none() {
        assert!(Instant::now() < within, "the owner starts with the store");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let project = daemon.project().to_owned();
    daemon
        .handler()
        .set_query_route_limits(Some(dense_limits()))
        .unwrap();
    let embedder = Arc::new(ScriptedEmbedder {
        outcome: Ok(vec![1.0 / 8f32.sqrt(); 8]),
        calls: AtomicUsize::new(0),
        delay: Duration::ZERO,
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&embedder) as Arc<dyn QueryEmbedder>));

    for _ in 0..3 {
        let answer = body(
            daemon
                .outcome(request(&project, "id:rule explicit contract"))
                .await,
        );
        assert_eq!(terminal(&answer), "lane_unavailable");
        assert_eq!(answer["reason"], "no_manifest");
    }
    // A slice holds the manager for a moment every five seconds, and a request that meets it is embedded.
    assert!(
        embedder.calls.load(Ordering::SeqCst) <= 1,
        "{} of 3 requests were embedded",
        embedder.calls.load(Ordering::SeqCst)
    );
    assert!(matches!(lane.status(), LocalEmbeddingsStatus::Idle));
    daemon.shutdown().await;
}

/// A prose query of more atoms than `probes` that names no object: the exact lane is undeclared and the lexical lane
/// refuses it, so the dense lane alone can serve it. A ready lane answers it `fused` and `degraded`. Where the
/// embedding lane is `busy`, or its call outlasts the embedding's share of the budget, every declared lane has
/// failed and the request ends as `lane_unavailable` with `no_lane`: not as `deadline`, not as a fused answer with no
/// lane behind it, and not under the dense lane's own reason. Beside the same embedders the lexical lane still serves
/// short prose, with the dense lane's reason in the answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_query_the_dense_lane_alone_can_serve_is_no_lane_where_that_lane_is_busy_or_slow() {
    let daemon = converged_daemon().await;
    let limits = dense_limits();
    let words: Vec<String> = (0..=limits.probes.get())
        .map(|i| format!("word{i}"))
        .collect();
    let query = words.join(" ");
    daemon
        .handler()
        .set_query_route_limits(Some(limits))
        .unwrap();
    let mut asked = request(daemon.project(), &query);
    asked["remaining_ms"] = json!(4_000);
    let mut short = request(daemon.project(), "word0 word1");
    short["remaining_ms"] = json!(4_000);

    let answer = body(daemon.outcome(asked.clone()).await);
    assert_eq!(answer["kind"], "fused", "{answer}");
    assert_eq!(answer["degraded"], true);
    assert_eq!(
        answer["lanes"],
        json!({
            "exact": {"status": "undeclared"},
            "lexical": {"status": "unavailable", "reason": "too_many_atoms"},
            "dense": {"status": "complete"},
        }),
        "a ready dense lane serves the query alone"
    );

    // The second embedder would answer, 2,500 ms in, the vector that the fixture's engine gives this query and the ready lane served above: behind the share's end at 2,000 ms and ahead of the deadline, so a handler that takes it answers `fused`. The row does not show when the wait ended. The scan has the 2 s behind the share.
    for (outcome, delay, reason) in [
        (
            Err(EmbedFailure::Unavailable("busy")),
            Duration::ZERO,
            "busy",
        ),
        (
            Ok(support::embedding_fixtures::TestEngine::vector_for(&query)),
            Duration::from_millis(2_500),
            "slow",
        ),
    ] {
        let embedder = Arc::new(ScriptedEmbedder {
            outcome,
            calls: AtomicUsize::new(0),
            delay,
        });
        daemon
            .handler()
            .set_query_embedder_for_test(Some(Arc::clone(&embedder) as Arc<dyn QueryEmbedder>));
        // Beside the same embedder the lexical lane serves prose it does not refuse: what leaves no lane below is its refusal with the dense lane's failure, not that failure beside a query that names no object.
        let answer = body(daemon.outcome(short.clone()).await);
        assert_eq!(answer["kind"], "fused", "{answer}");
        assert_eq!(answer["lanes"]["lexical"]["status"], "complete");
        assert_eq!(
            answer["lanes"]["dense"],
            json!({"status": "unavailable", "reason": reason})
        );

        let (outcome, units) = daemon.outcome_observed(asked.clone(), false).await;
        let answer = body(outcome);
        assert_eq!(
            terminal(&answer),
            "lane_unavailable",
            "no lane is left where the dense lane is {reason}: {answer}"
        );
        assert_eq!(answer["reason"], "no_lane", "{answer}");
        assert_eq!(answer.get("lanes"), None, "{answer}");
        assert_eq!(
            units, 1,
            "the scan decides that no lane is left, not the handler ahead of it"
        );
        assert_eq!(
            embedder.calls.load(Ordering::SeqCst),
            2,
            "each of the two requests is embedded once"
        );
    }
    daemon.shutdown().await;
}

/// A request that is one selector has no prose to embed; the handler skips the embedding step and the dense lane stays undeclared while the exact lane serves.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_selector_only_request_is_never_embedded_and_leaves_the_dense_lane_undeclared() {
    let daemon = converged_daemon().await;
    let project = daemon.project().to_owned();
    daemon
        .handler()
        .set_query_route_limits(Some(dense_limits()))
        .unwrap();
    let embedder = Arc::new(ScriptedEmbedder {
        outcome: Ok(vec![1.0 / 8f32.sqrt(); 8]),
        calls: AtomicUsize::new(0),
        delay: Duration::ZERO,
    });
    daemon
        .handler()
        .set_query_embedder_for_test(Some(Arc::clone(&embedder) as Arc<dyn QueryEmbedder>));

    let answer = body(daemon.outcome(request(&project, "id:rule")).await);
    assert_eq!(answer["kind"], "fused", "{answer}");
    assert_eq!(answer["degraded"], false);
    assert_eq!(answer["lanes"]["exact"]["status"], "complete");
    assert_eq!(answer["lanes"]["lexical"]["status"], "undeclared");
    assert_eq!(answer["lanes"]["dense"]["status"], "undeclared");
    assert_eq!(
        embedder.calls.load(Ordering::SeqCst),
        0,
        "a selector-only request is not embedded"
    );

    let refused = daemon.outcome(request(&project, "   ")).await;
    assert_eq!(error_code(refused), "invalid_params");
    assert_eq!(
        embedder.calls.load(Ordering::SeqCst),
        0,
        "a request the selector classifier refuses is not embedded"
    );

    let mut over_bound: Vec<String> = (0..=limits().probes.get())
        .map(|i| format!("id:rule{i}"))
        .collect();
    over_bound.push("explicit contract".to_string());
    let refused = daemon
        .outcome(request(&project, &over_bound.join(" ")))
        .await;
    assert_eq!(error_code(refused), "invalid_params");
    assert_eq!(
        embedder.calls.load(Ordering::SeqCst),
        0,
        "a request of more `id:` selectors than `probes` is refused before it is embedded"
    );

    let refused = daemon.outcome(request(&project, "!!!")).await;
    assert_eq!(error_code(refused), "invalid_params");
    let answer = body(daemon.outcome(request(&project, "id:rule,id:other")).await);
    assert_eq!(answer["lanes"]["dense"]["status"], "undeclared", "{answer}");
    assert_eq!(
        embedder.calls.load(Ordering::SeqCst),
        0,
        "punctuation outside selector mentions is not prose and is not embedded"
    );

    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(answer["lanes"]["dense"]["status"], "complete");
    assert_eq!(embedder.calls.load(Ordering::SeqCst), 1);
    daemon.shutdown().await;
}

/// Inference that runs and declares its artifact unusable is a fault, not a busy lane: the request ends `embedding_failed`, and the lane it disabled reports `disabled` to the next request. The first slice behind the fault finds no ready lane to take the projection's identity from and closes the route, which then answers `lane_not_ready`. Slices start every five seconds, so the test holds them back until the answer between the two is read.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn an_artifact_fault_during_inference_is_embedding_failed_and_the_lane_is_disabled_after() {
    use daemon::search_lifecycle_owner::SliceEvent;
    let daemon = converged_daemon().await;
    let project = daemon.project().to_owned();
    daemon
        .handler()
        .set_query_route_limits(Some(dense_limits()))
        .unwrap();
    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(answer["lanes"]["dense"]["status"], "complete", "{answer}");

    let (arrived, at_its_start) = std::sync::mpsc::channel();
    let (release, held) = std::sync::mpsc::channel::<()>();
    let held = std::sync::Mutex::new(held);
    let owner = daemon.handler().search_lifecycle().unwrap();
    owner.tap_slice_events_for_test(move |event| {
        if matches!(event, SliceEvent::Waiting { .. }) {
            let _ = arrived.send(());
            // Nothing is sent. The wait ends when `release` is dropped, by a failed assertion as well.
            let _ = held.lock().unwrap().recv();
        }
    });
    // One loop runs the slices in turn, so none is under way once the next one waits at its start.
    tokio::task::spawn_blocking(move || at_its_start.recv_timeout(Duration::from_secs(30)))
        .await
        .unwrap()
        .expect("a slice starts");

    daemon
        .engine()
        .fail_next(InferenceError::Artifact("artifact unusable".to_owned()));
    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(terminal(&answer), "lane_unavailable");
    assert_eq!(answer["reason"], "embedding_failed");

    let answer = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(answer["kind"], "fused", "{answer}");
    assert_eq!(answer["degraded"], true);
    assert_eq!(answer["lanes"]["dense"]["status"], "unavailable");
    assert_eq!(answer["lanes"]["dense"]["reason"], "disabled");

    drop(release);
    let started = Instant::now();
    let closed = loop {
        let answer = body(
            daemon
                .outcome(request(&project, "id:rule explicit contract"))
                .await,
        );
        if answer["kind"] == "terminal" {
            break answer;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "no slice closed the route: {answer}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    assert_eq!(terminal(&closed), "lane_unavailable");
    assert_eq!(closed["reason"], "lane_not_ready", "{closed}");
    daemon.shutdown().await;
}

/// Under the production limit set, memories committed to a running daemon reach the route through the claim sources and the qualified projection, and each served claim carries the canonical decision it validates to.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn committed_memories_are_served_with_canonical_references_under_production_limits() {
    let daemon = converged_daemon_with(&[("catchup_lag_commits", 1_000)]).await;
    daemon
        .handler()
        .set_query_route_limits(Some(QueryRouteLimits::production()))
        .unwrap();
    let created = daemon
        .commit(
            "create",
            vec![json!({"op": "insert_decision", "spec": {
                "decision_id": "rule-decision",
                "object_id": "rule",
                "domain_id": "memory",
                "decision_kind": "PROJECT_RULES",
                "payload": {"summary": "Keep the public contract explicit.", "rationale": "because rule"},
                "source_id": "rule-lineage",
                "source_revision": 1,
            }})],
        )
        .await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    daemon.handler().resume_claim_sources_for_test();
    let served = served_entries(&daemon, "id:rule explicit contract").await;
    for entry in served["entries"].as_array().unwrap() {
        assert_eq!(entry["canonical"]["decision_object_id"], "rule", "{served}");
        assert_eq!(entry["canonical"]["source_revision"], 1, "{served}");
    }
    assert!(serde_json::to_vec(&served).unwrap().len() <= 65_536);
    daemon.shutdown().await;
}

/// The plugins' search takes the decisions of the route's answer in order and gives each a place of its limit, an expired one too. With eight expired rejected approaches that say the word more often than the one live memory, it finds that memory within a limit of five only where the route leaves the expired ones out.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn eight_expired_records_leave_a_live_memory_within_a_search_of_five() {
    let daemon = converged_daemon_with(&[("catchup_lag_commits", 1_000)]).await;
    daemon
        .handler()
        .set_query_route_limits(Some(QueryRouteLimits::production()))
        .unwrap();
    let insert = |object: &str, kind: &str, summary: &str| {
        json!({"op": "insert_decision", "spec": {
            "decision_id": format!("{object}-decision"),
            "object_id": object,
            "domain_id": "memory",
            "decision_kind": kind,
            "payload": {"summary": summary, "rationale": format!("because {object}")},
            "source_id": format!("{object}-lineage"),
            "source_revision": 1,
        }})
    };
    let expired = "Trigger: zeta zeta\nRejected strategy: zeta zeta\nRejection reason: zeta zeta\nExpires at: 1";
    let expired = (0..8)
        .map(|n| insert(&format!("expired-{n}"), "REJECTED_APPROACH", expired))
        .collect();
    let live = vec![insert(
        "live",
        "PROJECT_RULES",
        "The gateway retries a zeta call once.",
    )];
    // The projection applies commits in order, so an answer that names `live` ranks over the expired records' rows too.
    for (key, operations) in [("expired", expired), ("live", live)] {
        let created = daemon.commit(key, operations).await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
    }
    daemon.handler().resume_claim_sources_for_test();
    let started = Instant::now();
    let ranked = loop {
        let answer = body(daemon.outcome(request(daemon.project(), "zeta")).await);
        let mut ranked: Vec<String> = Vec::new();
        for entry in answer["entries"].as_array().into_iter().flatten() {
            let decision = entry["canonical"]["decision_object_id"].as_str().unwrap();
            if !ranked.iter().any(|known| known == decision) {
                ranked.push(decision.to_owned());
            }
        }
        if ranked.iter().any(|decision| decision == "live") {
            break ranked;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{answer}");
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let limit = 5;
    assert_eq!(ranked.into_iter().take(limit).collect::<Vec<_>>(), ["live"]);
    daemon.shutdown().await;
}

/// The route's answer to `query`, once a memory that was just committed reaches it: the family is briefly unavailable while the lifecycle catches up with the commit.
async fn served_entries(daemon: &KernelDaemon, query: &str) -> Value {
    served_by(query, || daemon.outcome(request(daemon.project(), query))).await
}

async fn served_by<F: Future<Output = PreparedOutcome>>(query: &str, ask: impl Fn() -> F) -> Value {
    let started = Instant::now();
    loop {
        let fused = body(ask().await);
        if fused["kind"] == "fused" && !fused["entries"].as_array().unwrap().is_empty() {
            break fused;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "no committed memory reached the route for {query:?}: {fused}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// A decision of the kind of a pasted block of a user message (`PASTED_TEXT`) is a memory the claim sources publish and the route serves like any other: words of its stored text find it through the lexical lane with the canonical decision it validates to, served labeled, and words it does not hold do not. The row is committed here through `kernel.commit`, with the kind and the stored text of a pasted block and with that route's lineage and admission, not capture's; the handler tests of `memory.pasted_text.enabled` show the row capture writes and that explicit search serves it labeled.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_pasted_block_is_found_through_the_route_by_words_of_its_stored_text() {
    let daemon = converged_daemon_with(&[("catchup_lag_commits", 1_000)]).await;
    daemon
        .handler()
        .set_query_route_limits(Some(QueryRouteLimits::production()))
        .unwrap();
    let created = daemon
        .commit(
            "create",
            vec![
                json!({"op": "insert_decision", "spec": {
                    "decision_id": "paste-decision",
                    "object_id": "paste",
                    "domain_id": "memory",
                    "decision_kind": "PASTED_TEXT",
                    "payload": {
                        "summary": "From a user message: The staging import stopped again after the schema change, this is what the worker printed:\n```\n14:02:12 row 8841: column \"region\" is null\n```",
                        "rationale": "{\"source\":\"memory_capture\",\"session\":\"ses\",\"message\":\"native-user-1\",\"lifetime\":\"status\",\"speaker\":\"other\"}",
                    },
                    "source_id": "paste-lineage",
                    "source_revision": 1,
                }}),
                json!({"op": "insert_decision", "spec": {
                    "decision_id": "rule-decision",
                    "object_id": "rule",
                    "domain_id": "memory",
                    "decision_kind": "PROJECT_RULES",
                    "payload": {"summary": "Keep the public contract explicit.", "rationale": "because rule"},
                    "source_id": "rule-lineage",
                    "source_revision": 1,
                }}),
            ],
        )
        .await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    daemon.handler().resume_claim_sources_for_test();
    // The lead-in's words and a word of the pasted line.
    for query in ["staging import stopped", "region"] {
        let found = served_entries(&daemon, query).await;
        for entry in found["entries"].as_array().unwrap() {
            assert_eq!(entry["canonical"]["decision_object_id"], "paste", "{found}");
            assert_eq!(entry["canonical"]["source_revision"], 1, "{found}");
            assert_eq!(entry["canonical"]["visibility"], "labeled", "{found}");
            assert!(entry["lanes"].get("lexical").is_some(), "{found}");
        }
    }
    // The other memory's words find that memory and not the block.
    let other = served_entries(&daemon, "explicit contract").await;
    for entry in other["entries"].as_array().unwrap() {
        assert_eq!(entry["canonical"]["decision_object_id"], "rule", "{other}");
    }
    daemon.shutdown().await;
}

/// The plugins' memory tool stores a finding of an investigation under the kind `FINDING`, which is on no list of the daemon, with what showed it as the rationale. The route finds it for another session, in another harness, by words of its summary and by a word that its rationale alone holds. A route that ranked the kinds on its list alone would find it by neither, and one that ranked no rationale would miss the second. The fixture's limits declare no dense lane, so the words alone find each row.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_finding_is_found_through_the_route_by_words_of_its_summary_and_of_its_evidence() {
    let daemon = converged_daemon_with(&[("catchup_lag_commits", 1_000)]).await;
    let decision = |id: &str, kind: &str, summary: &str, rationale: &str| {
        json!({"op": "insert_decision", "spec": {
            "decision_id": format!("{id}-decision"),
            "object_id": id,
            "domain_id": "memory",
            "decision_kind": kind,
            "payload": {"summary": summary, "rationale": rationale},
            "source_id": format!("{id}-lineage"),
            "source_revision": 1,
        }})
    };
    let created = daemon
        .commit(
            "create",
            vec![
                decision(
                    "finding",
                    "FINDING",
                    "The nightly import stops at the staging queue.",
                    "src/queue.rs:41 returns AttemptsExhausted",
                ),
                decision(
                    "rule",
                    "PROJECT_RULES",
                    "Keep the public contract explicit.",
                    "because rule",
                ),
            ],
        )
        .await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    daemon.handler().resume_claim_sources_for_test();
    let (route, session) = (
        RouteHandle {
            channel: 9,
            epoch: 1,
        },
        "second-session",
    );
    let identity = route_identity(daemon.project(), "opencode", session);
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    for (query, object) in [
        ("explicit contract", "rule"),
        ("nightly import", "finding"),
        ("AttemptsExhausted", "finding"),
    ] {
        let mut asked = request(daemon.project(), query);
        asked["session_id"] = json!(session);
        let found = served_by(query, || daemon.outcome_on(route, asked.clone())).await;
        assert_eq!(found["lanes"]["dense"]["status"], "undeclared", "{found}");
        for entry in found["entries"].as_array().unwrap() {
            let canonical = &entry["canonical"];
            assert_eq!(canonical["decision_object_id"], object, "{found}");
            assert_eq!(canonical["source_revision"], 1, "{found}");
            assert_eq!(canonical["visibility"], "labeled", "{found}");
        }
    }
    daemon.shutdown().await;
}

/// AC5 daemon cell: once the running daemon's family certifies its inventory at the tip, a whole-request `id:` selector is answered directly through the real handler, pin, and certificate, while the same identifier mentioned beside prose is resolved and served through hybrid retrieval. Both answers carry only the authored decision.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_running_daemon_answers_a_certified_explicit_identifier_directly() {
    use daemon::query_route::{ExactRoute, HybridCause};
    let daemon = converged_daemon_with(&[("catchup_lag_commits", 1_000)]).await;
    daemon
        .handler()
        .set_query_route_limits(Some(QueryRouteLimits::production()))
        .unwrap();
    let created = daemon
        .commit(
            "create",
            vec![json!({"op": "insert_decision", "spec": {
                "decision_id": "rule-decision",
                "object_id": "rule",
                "domain_id": "memory",
                "decision_kind": "PROJECT_RULES",
                "payload": {"summary": "Keep the public contract explicit.", "rationale": "because rule"},
                "source_id": "rule-lineage",
                "source_revision": 1,
            }})],
        )
        .await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    daemon.handler().resume_claim_sources_for_test();
    let project = daemon.project().to_owned();
    let started = Instant::now();
    let direct = loop {
        let answer = body(daemon.outcome(request(&project, "id:rule")).await);
        let routed = daemon.handler().last_exact_route_for_test();
        // The family serves uncertified until its catch-up covers the commit and the consumer acknowledges it.
        if routed == Some(ExactRoute::Direct) {
            break answer;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the family never certified the commit: {routed:?} {answer}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let entries = direct["entries"].as_array().unwrap();
    assert!(!entries.is_empty(), "{direct}");
    for entry in entries {
        assert_eq!(entry["canonical"]["decision_object_id"], "rule", "{direct}");
        assert_eq!(entry["canonical"]["source_revision"], 1, "{direct}");
        assert!(entry["lanes"].get("lexical").is_none(), "{direct}");
    }
    assert_eq!(direct["lanes"]["exact"]["status"], "complete");
    assert_eq!(direct["lanes"]["lexical"]["status"], "undeclared");
    assert_eq!(direct["lanes"]["dense"]["status"], "undeclared");

    let mixed = body(
        daemon
            .outcome(request(&project, "id:rule explicit contract"))
            .await,
    );
    assert_eq!(
        daemon.handler().last_exact_route_for_test(),
        Some(ExactRoute::Hybrid(HybridCause::Mention))
    );
    for entry in mixed["entries"].as_array().unwrap() {
        assert_eq!(entry["canonical"]["decision_object_id"], "rule", "{mixed}");
    }
    let mixed_ids: Vec<&Value> = mixed["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| &entry["occurrence_id"])
        .collect();
    for entry in entries {
        assert!(
            mixed_ids.contains(&&entry["occurrence_id"]),
            "every directly served occurrence is also served through hybrid retrieval: {mixed}"
        );
    }
    daemon.shutdown().await;
}

/// The `search_admission` block `session.status` reports.
async fn search_admission(daemon: &KernelDaemon) -> Value {
    let status = daemon
        .call(json!({"method": "session.status", "session_id": SESSION}))
        .await;
    status["search_admission"].clone()
}

/// Polls `session.status` until its `search_admission` block equals `expected`.
async fn await_admission(daemon: &KernelDaemon, expected: Value) {
    let started = Instant::now();
    loop {
        let admission = search_admission(daemon).await;
        if admission == expected {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "search admission stayed {admission}, expected {expected}"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// AC2: installed records that are absent, malformed, readable by others, bound to another identity, or carry failed harness evidence enable no hook, and both `session.status` and the route's refusal name the admission failure by its code. Neither carries the records' content.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn refused_records_name_the_admission_failure_in_status_and_route() {
    for (label, expected) in [
        ("absent", "no_manifest"),
        ("malformed", "records_malformed"),
        ("wrongly owned", "records_refused"),
        ("stale identity", ""),
        ("failed harness", "evidence_failed"),
    ] {
        let data = tempfile::tempdir().unwrap();
        let home = data.path().to_owned();
        let kernel_root = home.join("eidnara").join("context");
        drop(KernelStore::open(kernel_root.join("kernel")).unwrap());
        let current = identity(&kernel_incarnation_id(&kernel_root));
        let mut written = None;
        match label {
            "failed harness" => {
                let mut campaign = campaign_json(&current);
                let harness = campaign["harness_runs"]
                    .as_object_mut()
                    .unwrap()
                    .values_mut()
                    .next()
                    .unwrap();
                *harness = json!({"outcome": "failed"});
                let manifest = manifest_json_with(&current, &ProjectionHook::ALL, &[]);
                write_records(&home, &manifest, &campaign);
                written = Some(campaign);
            }
            "malformed" => {
                support::projection_gate::write_record(
                    &home,
                    daemon::projection_admission::MANIFEST_RECORD,
                    b"{\"protocol_version\": sentinel-record-content",
                );
                write_records(
                    &home,
                    &json!({"sentinel-record-content": true}),
                    &campaign_json(&current),
                );
            }
            "wrongly owned" => {
                write_records(
                    &home,
                    &manifest_json_with(&current, &ProjectionHook::ALL, &[]),
                    &campaign_json(&current),
                );
                let manifest = home
                    .join(daemon::projection_admission::ADMISSION_DIR)
                    .join(daemon::projection_admission::MANIFEST_RECORD);
                std::fs::set_permissions(
                    &manifest,
                    std::os::unix::fs::PermissionsExt::from_mode(0o644),
                )
                .unwrap();
            }
            "stale identity" => {
                // Records gathered under another vector generation epoch than the lane's.
                let mut stale = current.clone();
                stale.generation_epoch += 1;
                let campaign = campaign_json(&stale);
                write_records(
                    &home,
                    &manifest_json_with(&stale, &ProjectionHook::ALL, &[]),
                    &campaign,
                );
                written = Some(campaign);
            }
            _ => {}
        }
        let daemon = KernelDaemon::start_in(data, None).await;
        daemon
            .handler()
            .set_query_route_limits(Some(limits()))
            .unwrap();
        // The stale case is refused on the manifest's or the evidence's identity, whichever the gate reaches first.
        let accepts = |reason: &str| match expected {
            "" => ["manifest_identity", "evidence_identity"].contains(&reason),
            expected => reason == expected,
        };
        let started = Instant::now();
        let reason = loop {
            let admission = search_admission(&daemon).await;
            if admission["state"] == "refused" && admission["reason"].as_str().is_some_and(accepts)
            {
                break admission["reason"].as_str().unwrap().to_owned();
            }
            assert!(
                started.elapsed() < Duration::from_secs(60),
                "{label}: admission stayed {admission}"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        };
        let project = daemon.project().to_owned();
        let refused = body(daemon.outcome(request(&project, "anything")).await);
        assert_eq!(terminal(&refused), "lane_unavailable", "{label}: {refused}");
        assert_eq!(refused["reason"], reason.as_str(), "{label}: {refused}");
        let shown = refused.to_string() + &search_admission(&daemon).await.to_string();
        assert!(
            !shown.contains("sentinel-record-content"),
            "{label}: {shown}"
        );
        if written.is_some() {
            for content in [
                current.tokenizer_fingerprint.as_str(),
                current.embedding_model.as_str(),
                "passed",
            ] {
                assert!(
                    !shown.contains(content),
                    "{label}: the refusal exposes record content {content:?}: {shown}"
                );
            }
        }
        daemon.shutdown().await;
    }
}

/// AC1, AC5: installed records alone, with no recorded request and no test registration helper, register the projection through the daemon's own slice loop; `session.status` moves from refused to admitted and the route serves a fused answer from the registered family. An always-disabled registration would leave the route refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn installed_records_alone_register_a_family_the_route_serves() {
    let data = tempfile::tempdir().unwrap();
    let home = data.path().to_owned();
    let kernel_root = home.join("eidnara").join("context");
    drop(KernelStore::open(kernel_root.join("kernel")).unwrap());
    let current = identity(&kernel_incarnation_id(&kernel_root));
    write_records(
        &home,
        &manifest_json_with(&current, &ProjectionHook::ALL, &[]),
        &campaign_json(&current),
    );
    let daemon = KernelDaemon::start_in(data, None).await;
    daemon
        .handler()
        .set_query_route_limits(Some(limits()))
        .unwrap();
    await_admission(&daemon, json!({"state": "admitted"})).await;
    let lifecycle = support::flock::open_lifecycle(&home);
    let started = Instant::now();
    let project = daemon.project().to_owned();
    let fused = loop {
        let answer = body(
            daemon
                .outcome(request(&project, "id:rule explicit contract"))
                .await,
        );
        if answer["kind"] == "fused" {
            break answer;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the registered family never served: {answer}, {:?}",
            lifecycle.read()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(fused["lanes"]["exact"]["status"], "complete", "{fused}");
    let current = loop {
        if let ControlState::Current(current) = lifecycle.read() {
            break current;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "the registration never reached Current: {:?}",
            lifecycle.read()
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(current.cause, Cause::Registration);
    assert_eq!(
        body(
            daemon
                .outcome(request(&project, "id:rule explicit contract"))
                .await
        )["kind"],
        "fused"
    );
    daemon.shutdown().await;
}

/// An embedding call that returns, but later than the search's budget. Under the route's production limits a stored
/// memory is committed and served; then each of three searches meets a native call that takes 5.5 s, half a second
/// more than the budget of 5 s. Each search answers the memory from its lexical and exact lanes with the dense lane
/// reported `slow`, where a wait with the whole budget would answer `deadline` with no entry. The lane is the
/// fixture's, which lets no query wait, so a second search beside the same call meets `busy` at once, where the
/// shipped lane lets four wait. Once the call has returned the dense lane serves again.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn a_search_answers_its_other_lanes_where_the_embedding_call_outlives_its_budget() {
    let daemon = converged_daemon_with(&[("catchup_lag_commits", 1_000)]).await;
    daemon
        .handler()
        .set_query_route_limits(Some(QueryRouteLimits::production()))
        .unwrap();
    let created = daemon
        .commit(
            "create",
            vec![json!({"op": "insert_decision", "spec": {
                "decision_id": "rule-decision",
                "object_id": "rule",
                "domain_id": "memory",
                "decision_kind": "PROJECT_RULES",
                "payload": {"summary": "Keep the public contract explicit.", "rationale": "because rule"},
                "source_id": "rule-lineage",
                "source_revision": 1,
            }})],
        )
        .await;
    assert_eq!(created["state"]["kind"], "available", "{created}");
    daemon.handler().resume_claim_sources_for_test();
    let project = daemon.project().to_owned();
    let search = async || {
        let asked = request(&project, "id:rule explicit contract");
        let answer = tokio::time::timeout(Duration::from_secs(30), daemon.outcome(asked)).await;
        body(answer.expect("a search ends while the call is held"))
    };
    // The dense lane is complete once the memory's own vector is stored and no call holds the engine, so the next search is the one that meets its gate.
    let started = Instant::now();
    loop {
        let fused = search().await;
        if fused["kind"] == "fused"
            && !fused["entries"].as_array().unwrap().is_empty()
            && fused["lanes"]["dense"]["status"] == "complete"
        {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the dense lane never served the committed memory: {fused}"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    let mut searches = Vec::new();
    for _ in 0..3 {
        // The call is held until both searches have answered, and for 5.5 s at least.
        let calls = daemon.engine().calls();
        let gate = support::embedding_fixtures::GateGuard(daemon.engine().block_calls());
        // The worker of the search before lets go of the lane just behind its answer, and a search ahead of that meets `busy` with no call of its own. The search that starts the call is the one measured.
        let started = Instant::now();
        let (asked, answer) = loop {
            let asked = Instant::now();
            let answer = search().await;
            if daemon.engine().calls() > calls || started.elapsed() > Duration::from_secs(5) {
                break (asked, answer);
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        };
        let waited = asked.elapsed();
        let beside = search().await;
        tokio::time::sleep(Duration::from_millis(5_500).saturating_sub(asked.elapsed())).await;
        drop(gate);
        // The held call has the lane until its worker lets go, and every search ahead of that meets `busy`. The first other answer comes behind the call.
        let released = Instant::now();
        let after = loop {
            let after = search().await;
            if after["lanes"]["dense"]["reason"] != "busy" {
                break after;
            }
            assert!(
                released.elapsed() < Duration::from_secs(5),
                "the lane stays busy behind the call: {after}"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        };
        searches.push((waited, answer, beside, after));
    }
    daemon.shutdown().await;
    let answers: Vec<String> = searches
        .iter()
        .map(|(waited, answer, ..)| {
            format!(
                "{} ms: kind {}, terminal {}, entries {}, dense {}",
                waited.as_millis(),
                answer["kind"],
                answer["terminal"],
                answer["entries"].as_array().map_or(0, Vec::len),
                answer["lanes"]["dense"]
            )
        })
        .collect();
    assert!(
        searches.iter().all(|(_, answer, ..)| {
            answer["kind"] == "fused"
                && answer["entries"]
                    .as_array()
                    .is_some_and(|entries| !entries.is_empty())
        }),
        "each search answers the stored memory: {answers:#?}"
    );
    for (waited, answer, beside, after) in &searches {
        assert_eq!(answer["degraded"], true);
        assert_eq!(
            answer["lanes"]["dense"],
            json!({"status": "unavailable", "reason": "slow"})
        );
        let entries = answer["entries"].as_array().unwrap();
        for entry in entries {
            assert_eq!(entry["canonical"]["decision_object_id"], "rule", "{answer}");
            assert!(entry["lanes"].get("dense").is_none(), "{answer}");
        }
        for lane in ["exact", "lexical"] {
            assert!(
                entries.iter().any(|entry| !entry["lanes"][lane].is_null()),
                "the {lane} lane serves the memory: {answer}"
            );
        }
        assert!(
            *waited >= Duration::from_millis(2_500),
            "the call has half of the 5 s budget: {waited:?}"
        );
        assert_eq!(
            beside["lanes"]["dense"],
            json!({"status": "unavailable", "reason": "busy"}),
            "the call outlives the wait of its own search and holds the lane: {beside}"
        );
        assert_eq!(
            after["lanes"]["dense"]["status"], "complete",
            "the dense lane serves again once the call has returned: {after}"
        );
    }
}

/// The shipped lane lets four queries wait behind the running one. While one native call is held, its own search and
/// the four behind it each wait their share of 2 s and answer `slow`, a further one meets `busy` ahead of any share,
/// and the four leave the queue without a call of their own. Once the held call has returned the next search is
/// complete.
#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn searches_queued_behind_a_held_call_wait_their_own_share_on_the_shipped_lane() {
    let engine = support::embedding_fixtures::TestEngine::new();
    let lane = support::embedding_fixtures::component(
        &engine,
        LocalEmbeddingsLimits {
            max_waiting_queries: SHIPPED_MAX_WAITING_QUERIES,
            ..Default::default()
        },
    );
    let daemon = converged_daemon_on(&[], Some(lane.clone())).await;
    let project = daemon.project().to_owned();
    daemon
        .handler()
        .set_query_route_limits(Some(dense_limits()))
        .unwrap();
    let search = async || {
        let mut asked = request(&project, "id:rule explicit contract");
        asked["remaining_ms"] = json!(4_000);
        let started = Instant::now();
        let answer = tokio::time::timeout(Duration::from_secs(30), daemon.outcome(asked)).await;
        let answer = body(answer.expect("a search ends while the call is held"));
        (started.elapsed(), answer)
    };
    let (_, answer) = search().await;
    assert_eq!(answer["lanes"]["dense"]["status"], "complete", "{answer}");

    let calls = engine.calls();
    let gate = support::embedding_fixtures::GateGuard(engine.block_calls());
    let (holder, queued, further) = tokio::join!(
        search(),
        async {
            until("the first search holds the engine", || {
                engine.calls() == calls + 1
            })
            .await;
            tokio::join!(search(), search(), search(), search())
        },
        async {
            until("four searches wait", || {
                lane.waiting_queries_for_test() == SHIPPED_MAX_WAITING_QUERIES
            })
            .await;
            search().await
        }
    );
    for (waited, answer) in [holder, queued.0, queued.1, queued.2, queued.3] {
        assert_eq!(answer["kind"], "fused", "{answer}");
        assert_eq!(answer["degraded"], true);
        assert_eq!(
            answer["lanes"]["dense"],
            json!({"status": "unavailable", "reason": "slow"})
        );
        assert!(waited >= Duration::from_secs(2), "{waited:?}");
    }
    let (waited, answer) = further;
    assert_eq!(answer["kind"], "fused", "{answer}");
    assert_eq!(
        answer["lanes"]["dense"],
        json!({"status": "unavailable", "reason": "busy"})
    );
    assert!(waited < Duration::from_secs(2), "{waited:?}");

    until("the four leave the queue", || {
        lane.waiting_queries_for_test() == 0
    })
    .await;
    drop(gate);
    let (_, answer) = search().await;
    assert_eq!(answer["lanes"]["dense"]["status"], "complete", "{answer}");
    assert_eq!(
        engine.calls(),
        calls + 2,
        "the held call and the last search's are the engine's only two"
    );
    daemon.shutdown().await;
}
