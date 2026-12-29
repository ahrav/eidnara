mod support;

use support::local_embeddings::{
    BUDGET, DeterministicEngine, LocalEmbeddingsHost, batch_params, call, constraints, items,
    open_local_embeddings_route, ready_component, request_key, send_call, sha256_hex, test_lane,
};

use host_runtime::local_embeddings::{LocalEmbeddingsLimits, protocol};

const TY_ERROR: u8 = 5;

async fn spawn_query(
    host: &LocalEmbeddingsHost,
    lane: &host_runtime::local_embeddings::LaneInfo,
    text: &str,
    deadline_ms: u64,
) -> tokio::task::JoinHandle<support::raw_client::RawFrame> {
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let mut params = constraints(lane);
    params["text"] = text.into();
    params["deadline_ms"] = deadline_ms.into();
    let corr = send_call(&mut client, channel, epoch, "embed.query", params).await;
    tokio::spawn(async move {
        client
            .frames_until_corr(corr, BUDGET)
            .await
            .expect("query terminal")
            .1
    })
}

async fn yield_until(predicate: impl Fn() -> bool) {
    for attempt in 0..10_000 {
        if predicate() {
            return;
        }
        // A frame crosses other threads, which need wall time under load, and the paused clock gives none.
        if attempt >= 1_000 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        tokio::task::yield_now().await;
    }
    panic!("condition did not become true");
}

/// Waiting queries and queued batches share a scratch pool, so 64 MiB leaves no waiter headroom; use 8 MiB.
fn waiter_limits(max_waiting_queries: usize) -> LocalEmbeddingsLimits {
    LocalEmbeddingsLimits {
        max_waiting_queries,
        max_queued_request_bytes: 8 * 1024 * 1024,
        ..LocalEmbeddingsLimits::default()
    }
}

fn keep_paused_clock_manual() -> (
    std::sync::Arc<std::sync::atomic::AtomicBool>,
    tokio::task::JoinHandle<()>,
) {
    let running = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let task_running = std::sync::Arc::clone(&running);
    let task = tokio::spawn(async move {
        while task_running.load(std::sync::atomic::Ordering::SeqCst) {
            tokio::task::yield_now().await;
        }
    });
    (running, task)
}

#[tokio::test(start_paused = true)]
async fn bounded_query_waiters_are_fifo_and_reject_bound_plus_one() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let limits = LocalEmbeddingsLimits {
        query_retry_after_ms: 73,
        ..waiter_limits(2)
    };
    let component = ready_component(engine.clone(), limits);
    let host = LocalEmbeddingsHost::start(component.clone()).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();

    let first = spawn_query(&host, &lane, "first", 30_000).await;
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    // Each waiter uses a separate connection, so spawn order does not determine admission order.
    let second = spawn_query(&host, &lane, "second", 30_000).await;
    yield_until(|| component.waiting_queries_for_test() == 1).await;
    let third = spawn_query(&host, &lane, "third", 30_000).await;
    yield_until(|| component.waiting_queries_for_test() == 2).await;
    let fourth = spawn_query(&host, &lane, "fourth", 30_000).await;
    yield_until(|| fourth.is_finished()).await;
    let rejected = fourth.await.expect("fourth query task");
    assert_eq!(rejected.error_code(), "queue_full");
    assert_eq!(rejected.json()["retry_after_ms"], 73);

    DeterministicEngine::release_calls(&gate);
    for query in [first, second, third] {
        assert_eq!(
            query.await.expect("query task").ty,
            support::raw_client::TY_RESPONSE
        );
    }
    assert_eq!(
        *engine.call_texts.lock().expect("call text lock"),
        ["first", "second", "third"]
    );
    host.shutdown().await.expect("graceful shutdown");
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

#[tokio::test(start_paused = true)]
async fn expired_waiter_releases_its_slot_without_engine_work() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let limits = waiter_limits(1);
    let host = LocalEmbeddingsHost::start(ready_component(engine.clone(), limits)).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();

    let first = spawn_query(&host, &lane, "running", 30_000).await;
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    let mut expired_client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut expired_client).await;
    let mut expired_params = constraints(&lane);
    expired_params["text"] = "expired".into();
    expired_params["deadline_ms"] = 10.into();
    let expired_corr = send_call(
        &mut expired_client,
        channel,
        epoch,
        "embed.query",
        expired_params,
    )
    .await;
    let mut barrier_params = constraints(&lane);
    barrier_params["text"] = "barrier".into();
    barrier_params["deadline_ms"] = 30_000.into();
    let barrier_corr = send_call(
        &mut expired_client,
        channel,
        epoch,
        "embed.query",
        barrier_params,
    )
    .await;
    let barrier = expired_client
        .frames_until_corr(barrier_corr, BUDGET)
        .await
        .expect("waiter barrier terminal")
        .1;
    assert_eq!(barrier.error_code(), "queue_full");
    tokio::time::advance(std::time::Duration::from_millis(11)).await;
    let expired_terminal = expired_client
        .frames_until_corr(expired_corr, BUDGET)
        .await
        .expect("expired query terminal")
        .1;
    assert_eq!(expired_terminal.error_code(), "timeout");
    assert_eq!(
        expired_terminal.json()["message"],
        "the query deadline expired"
    );
    assert_eq!(engine.calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    let replacement = spawn_query(&host, &lane, "replacement", 30_000).await;
    tokio::task::yield_now().await;
    DeterministicEngine::release_calls(&gate);
    assert_eq!(
        first.await.expect("first query task").ty,
        support::raw_client::TY_RESPONSE
    );
    assert_eq!(
        replacement.await.expect("replacement query task").ty,
        support::raw_client::TY_RESPONSE
    );
    assert_eq!(
        *engine.call_texts.lock().expect("call text lock"),
        ["running", "replacement"]
    );
    host.shutdown().await.expect("graceful shutdown");
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

#[tokio::test(start_paused = true)]
async fn a_waiting_query_takes_the_slot_ahead_of_a_waiting_batch_text() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let limits = waiter_limits(2);
    let component = ready_component(engine.clone(), limits);
    let host = LocalEmbeddingsHost::start(component.clone()).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();

    let first = spawn_query(&host, &lane, "query-first", 30_000).await;
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    let second = spawn_query(&host, &lane, "query-second", 30_000).await;
    yield_until(|| component.waiting_queries_for_test() == 1).await;

    let mut batch_client = host.client().await;
    let (batch_channel, batch_epoch) = open_local_embeddings_route(&mut batch_client).await;
    let batch = call(
        &mut batch_client,
        batch_channel,
        batch_epoch,
        "embed.batch",
        batch_params(&lane, &items(&[("batch", "batch-middle")])),
    )
    .await;
    assert!(batch.json()["result"]["job_id"].is_string());
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    let third = spawn_query(&host, &lane, "query-third", 30_000).await;
    // The third query must be queued before the slot frees, or the batch text is the only waiter.
    yield_until(|| component.waiting_queries_for_test() == 2).await;

    DeterministicEngine::release_calls(&gate);
    for query in [first, second, third] {
        assert_eq!(
            query.await.expect("query task").ty,
            support::raw_client::TY_RESPONSE
        );
    }
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 4).await;
    assert_eq!(
        *engine.call_texts.lock().expect("call text lock"),
        ["query-first", "query-second", "query-third", "batch-middle"]
    );

    host.shutdown().await.expect("graceful shutdown");
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

/// One batch job of two texts takes one grant per text, so a query that starts waiting during the first text runs before the second.
#[tokio::test(start_paused = true)]
async fn a_multi_text_batch_yields_to_a_waiting_query_between_texts() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let component = ready_component(engine.clone(), waiter_limits(1));
    let host = LocalEmbeddingsHost::start(component.clone()).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();

    let mut batch_client = host.client().await;
    let (batch_channel, batch_epoch) = open_local_embeddings_route(&mut batch_client).await;
    let batch = call(
        &mut batch_client,
        batch_channel,
        batch_epoch,
        "embed.batch",
        batch_params(
            &lane,
            &items(&[("one", "batch-first"), ("two", "batch-second")]),
        ),
    )
    .await;
    assert!(batch.json()["result"]["job_id"].is_string());
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    let query = spawn_query(&host, &lane, "query-between", 30_000).await;
    // The query's frame crosses a socket, so the gate opens only once the scheduler holds it as a waiter.
    yield_until(|| component.waiting_queries_for_test() == 1).await;

    DeterministicEngine::release_calls(&gate);
    assert_eq!(
        query.await.expect("query task").ty,
        support::raw_client::TY_RESPONSE
    );
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 3).await;
    assert_eq!(
        *engine.call_texts.lock().expect("call text lock"),
        ["batch-first", "query-between", "batch-second"]
    );

    host.shutdown().await.expect("graceful shutdown");
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

#[tokio::test(start_paused = true)]
async fn shutdown_cancels_waiters_but_drains_started_query() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let limits = waiter_limits(1);
    let host = LocalEmbeddingsHost::start(ready_component(engine.clone(), limits)).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();

    let started = spawn_query(&host, &lane, "started", 30_000).await;
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    let mut waiting_client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut waiting_client).await;
    let mut waiting_params = constraints(&lane);
    waiting_params["text"] = "waiting".into();
    waiting_params["deadline_ms"] = 30_000.into();
    let waiting_corr = send_call(
        &mut waiting_client,
        channel,
        epoch,
        "embed.query",
        waiting_params,
    )
    .await;

    // Same-generation FIFO makes this a barrier: the second query can report
    // overload only after the first query occupies the sole waiter slot.
    let mut overflow_params = constraints(&lane);
    overflow_params["text"] = "overflow".into();
    overflow_params["deadline_ms"] = 30_000.into();
    let overflow_corr = send_call(
        &mut waiting_client,
        channel,
        epoch,
        "embed.query",
        overflow_params,
    )
    .await;
    let overflow = waiting_client
        .frames_until_corr(overflow_corr, BUDGET)
        .await
        .expect("waiter barrier terminal")
        .1;
    assert_eq!(overflow.error_code(), "queue_full");

    let shutdown = tokio::spawn(host.shutdown());
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(
        !shutdown.is_finished(),
        "shutdown must drain the started call"
    );
    assert_eq!(engine.calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    DeterministicEngine::release_calls(&gate);
    shutdown
        .await
        .expect("shutdown task")
        .expect("graceful shutdown");
    let _started_terminal = started.await.expect("started query task");
    let waiting_terminal = waiting_client
        .frames_until_corr(waiting_corr, BUDGET)
        .await
        .expect("waiting query terminal")
        .1;
    assert_eq!(waiting_terminal.error_code(), "cancelled");
    assert_eq!(waiting_terminal.json()["message"], "request cancelled");
    assert_eq!(
        *engine.call_texts.lock().expect("call text lock"),
        ["started"]
    );
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

#[tokio::test(start_paused = true)]
async fn route_loss_drops_queued_query_without_engine_work_and_releases_slot() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let limits = waiter_limits(1);
    let component = ready_component(engine.clone(), limits);
    let host = LocalEmbeddingsHost::start(component.clone()).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();

    let started = spawn_query(&host, &lane, "started", 30_000).await;
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;

    let mut lost = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut lost).await;
    let mut params = constraints(&lane);
    params["text"] = "lost".into();
    params["deadline_ms"] = 30_000.into();
    let corr = lost.next_corr();
    let body = serde_json::to_vec(&serde_json::json!({"method": "embed.query", "params": params}))
        .expect("request serializes");
    lost.send_frame(
        support::raw_client::TY_REQUEST,
        support::raw_client::FLAGS_INTERACTIVE,
        channel,
        epoch,
        corr,
        &body,
    )
    .await
    .expect("send queued query");
    yield_until(|| component.waiting_queries_for_test() == 1).await;
    let probe = spawn_query(&host, &lane, "probe", 30_000).await;
    let probe_terminal = probe.await.expect("probe query task");
    assert_eq!(probe_terminal.ty, TY_ERROR);
    assert_eq!(probe_terminal.error_code(), "queue_full");
    lost.send_frame(support::raw_client::TY_GOODBYE, 0, channel, epoch, 0, b"")
        .await
        .expect("close queued query route");
    drop(lost);
    yield_until(|| component.waiting_queries_for_test() == 0).await;
    assert_eq!(engine.calls.load(std::sync::atomic::Ordering::SeqCst), 1);

    let replacement = spawn_query(&host, &lane, "replacement", 30_000).await;
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    DeterministicEngine::release_calls(&gate);
    let _ = started.await.expect("started query task");
    assert_eq!(
        replacement.await.expect("replacement query task").ty,
        support::raw_client::TY_RESPONSE
    );
    assert_eq!(
        *engine.call_texts.lock().expect("call text lock"),
        ["started", "replacement"]
    );

    host.shutdown().await.expect("graceful shutdown");
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

/// Resident accounting rejects the bound-plus-one request with `queue_full`.
// `WAITER_BOUNDARY` is the largest feasible value under the startup scratch formula.
// Formula or pool changes require recomputing it.
// Each waiter slot reserves 2,162,944 bytes: twice `max_text_bytes`, 256 response bytes, and one maximal 65,536-byte vector.
// Queued text reserves `max_queued_request_bytes` (8,388,608 bytes).
// Queued metadata reserves 3,940,352 bytes for 64 jobs.
// Worst-case parsing reserves 100,708,352 bytes.
// The reservable pool is 182,781,184 bytes.
// The boundary is 31 because at most 32 waiter charges fit in the reservable pool.
const WAITER_BOUNDARY: usize = 31;

#[test]
fn unservable_startup_limits_are_refused_before_publication() {
    let engine = DeterministicEngine::new();
    host_runtime::local_embeddings::LocalEmbeddingsComponent::ready_with_engine(
        test_lane(),
        engine.clone(),
        waiter_limits(WAITER_BOUNDARY),
    )
    .expect("the boundary configuration is feasible");

    let cases = [
        (
            waiter_limits(WAITER_BOUNDARY + 1),
            "query admission capacity requires",
        ),
        (
            LocalEmbeddingsLimits {
                max_retained_result_bytes: 8 * 4 + 1 + 64,
                ..LocalEmbeddingsLimits::default()
            },
            "maximum batch result",
        ),
        (
            LocalEmbeddingsLimits {
                max_batch_items: 10_000_000,
                max_text_bytes: 30 * 1024 * 1024,
                max_batch_text_bytes: 30 * 1024 * 1024,
                max_retained_result_bytes: u64::MAX,
                ..LocalEmbeddingsLimits::default()
            },
            "parse reservation",
        ),
    ];
    for (limits, fragment) in cases {
        let error =
            match host_runtime::local_embeddings::LocalEmbeddingsComponent::ready_with_engine(
                test_lane(),
                engine.clone(),
                limits,
            ) {
                Ok(_) => panic!("limits violating {fragment:?} must fail startup"),
                Err(error) => error,
            };
        assert!(error.to_string().contains(fragment), "{error}");
    }
    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "a startup-rejected lane must not reach inference"
    );
}

/// Every waiter at the boundary runs over one client and one route, so the test opens a single
/// ring: the host admits a bounded number of rings per process, and the waiters share one
/// connection's correlations instead.
#[tokio::test(start_paused = true)]
async fn boundary_waiters_with_maximal_texts_are_all_admitted() {
    const BOUNDARY: usize = WAITER_BOUNDARY;
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();

    let component = ready_component(engine.clone(), waiter_limits(BOUNDARY));
    let host = LocalEmbeddingsHost::start(component.clone()).await;
    let (clock_running, clock_task) = keep_paused_clock_manual();
    let lane = test_lane();
    let text = "x".repeat(lane.max_text_bytes);
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let mut params = constraints(&lane);
    params["text"] = text.as_str().into();
    params["deadline_ms"] = 30_000_u64.into();

    let mut corrs =
        vec![send_call(&mut client, channel, epoch, "embed.query", params.clone()).await];
    yield_until(|| engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 1).await;
    for _ in 0..BOUNDARY {
        corrs.push(send_call(&mut client, channel, epoch, "embed.query", params.clone()).await);
        tokio::task::yield_now().await;
    }
    // Each waiter retains its decoded maximal text while the closed engine gate makes all boundary+1 charges coexist in the scratch pool.
    // Thirty-one maximal bodies decode before they park, so the wait allows more yields than
    // `yield_until`'s default.
    for _ in 0..100_000 {
        if component.waiting_queries_for_test() == BOUNDARY {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert_eq!(
        component.waiting_queries_for_test(),
        BOUNDARY,
        "every boundary waiter is parked at once behind the running query"
    );
    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "queued queries must not reach inference while the gate is closed"
    );

    DeterministicEngine::release_calls(&gate);
    let mut terminals = std::collections::HashMap::new();
    while terminals.len() < corrs.len() {
        let frame = client.frame_within(BUDGET).await.expect("query terminal");
        if corrs.contains(&frame.corr) {
            let corr = frame.corr;
            assert!(
                terminals.insert(corr, frame).is_none(),
                "duplicate terminal for correlation {corr}"
            );
        }
    }
    for corr in &corrs {
        let terminal = &terminals[corr];
        assert_eq!(
            terminal.ty,
            support::raw_client::TY_RESPONSE,
            "an admitted maximal query was rejected: {}",
            String::from_utf8_lossy(&terminal.body)
        );
    }
    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        BOUNDARY + 1,
        "every admitted query runs inference exactly once"
    );

    host.shutdown().await.expect("graceful shutdown");
    clock_running.store(false, std::sync::atomic::Ordering::SeqCst);
    clock_task.await.expect("clock keeper task");
}

#[tokio::test]
async fn models_list_returns_exactly_the_certified_entry() {
    let engine = DeterministicEngine::new();
    let limits = LocalEmbeddingsLimits {
        max_text_bytes: 123_456,
        ..LocalEmbeddingsLimits::default()
    };
    let advertised_max_text_bytes = limits.max_text_bytes;
    let host = LocalEmbeddingsHost::start(ready_component(engine, limits)).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;

    let frame = call(
        &mut client,
        channel,
        epoch,
        "models.list",
        serde_json::json!({}),
    )
    .await;
    let body = frame.json();
    let models = body["result"]["models"].as_array().expect("models array");
    assert_eq!(models.len(), 1);
    let lane = test_lane();
    assert_eq!(models[0]["model"], lane.model);
    assert_eq!(models[0]["fingerprint"], lane.fingerprint);
    assert_eq!(models[0]["table_epoch"], lane.table_epoch);
    assert_eq!(models[0]["dims"], lane.dims);
    assert_eq!(models[0]["max_input_tokens"], lane.max_tokens);
    assert_eq!(models[0]["max_input_bytes"], advertised_max_text_bytes);
    assert_eq!(models[0]["certified"], true);
    assert_eq!(models[0]["status"], "ready");
    assert_eq!(models[0]["recommended_batch"]["rows"], 16);
    assert_eq!(models[0]["recommended_batch"]["token_budget"], 8192);
    // The response accepts no legacy aliases.
    assert!(body["result"].get("entries").is_none());
    assert!(models[0].get("model_id").is_none());

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn embed_query_returns_a_bound_vector() {
    let engine = DeterministicEngine::new();
    let host = LocalEmbeddingsHost::start(ready_component(
        engine.clone(),
        LocalEmbeddingsLimits::default(),
    ))
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let mut params = constraints(&lane);
    params["text"] = "hello world".into();
    params["deadline_ms"] = 3000.into();
    let frame = call(&mut client, channel, epoch, "embed.query", params).await;
    let result = &frame.json()["result"];
    assert_eq!(result["model"], lane.model);
    assert_eq!(result["fingerprint"], lane.fingerprint);
    assert_eq!(result["table_epoch"], lane.table_epoch);
    assert_eq!(result["dims"], lane.dims);
    assert_eq!(result["done"], true);
    let vectors = result["vectors"].as_array().expect("vectors");
    assert_eq!(vectors.len(), 1);
    assert_eq!(vectors[0]["id"], "query");
    assert_eq!(vectors[0]["content_sha256"], sha256_hex("hello world"));
    let vector: Vec<f32> = vectors[0]["vector"]
        .as_array()
        .expect("vector")
        .iter()
        .map(|v| v.as_f64().expect("component") as f32)
        .collect();
    assert_eq!(vector, engine.vector_for("hello world"));

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn query_overload_preserves_tool_provider_capacity() {
    let engine = DeterministicEngine::new();
    engine.set_delay(std::time::Duration::from_secs(2));
    let limits = LocalEmbeddingsLimits {
        query_retry_after_ms: 73,
        ..LocalEmbeddingsLimits::default()
    };
    let host = LocalEmbeddingsHost::start_with(ready_component(engine.clone(), limits), |config| {
        config.limits.max_handler_tasks = 2
    })
    .await;
    let lane = test_lane();

    let mut first_client = host.client().await;
    let (first_channel, first_epoch) = open_local_embeddings_route(&mut first_client).await;
    let mut first_params = constraints(&lane);
    first_params["text"] = "slow query".into();
    first_params["deadline_ms"] = 3000.into();
    let first = tokio::spawn(async move {
        call(
            &mut first_client,
            first_channel,
            first_epoch,
            "embed.query",
            first_params,
        )
        .await
    });

    let started_by = tokio::time::Instant::now() + BUDGET;
    while engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        assert!(
            tokio::time::Instant::now() < started_by,
            "first query never reached inference"
        );
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }

    let mut overload_client = host.client().await;
    let (overload_channel, overload_epoch) =
        open_local_embeddings_route(&mut overload_client).await;
    let mut overload_params = constraints(&lane);
    overload_params["text"] = "queued query".into();
    overload_params["deadline_ms"] = 3000.into();
    let overloaded = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        call(
            &mut overload_client,
            overload_channel,
            overload_epoch,
            "embed.query",
            overload_params,
        ),
    )
    .await
    .expect("query overload must reject promptly");
    assert_eq!(overloaded.error_code(), "queue_full");
    assert_eq!(overloaded.json()["retry_after_ms"], 73);
    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "an overloaded query must not reach inference"
    );

    let mut tool_client = host.client().await;
    let (tool_channel, tool_epoch) = tool_client
        .route_open("context", "/workspace/project", "opencode", "tool")
        .await
        .expect("tool-provider route");
    let corr = tool_client.next_corr();
    tool_client
        .send_frame(
            support::raw_client::TY_REQUEST,
            support::raw_client::FLAGS_INTERACTIVE,
            tool_channel,
            tool_epoch,
            corr,
            b"tool request",
        )
        .await
        .expect("send tool-provider request");
    let (_, tool_frame) = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        tool_client.frames_until_corr(corr, BUDGET),
    )
    .await
    .expect("tool-provider request must retain capacity")
    .expect("tool-provider terminal");
    assert_eq!(tool_frame.ty, support::raw_client::TY_RESPONSE);
    assert_eq!(tool_frame.body, b"tool request");

    let first = first.await.expect("first query task");
    assert_eq!(first.ty, support::raw_client::TY_RESPONSE);
    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn embed_query_rejects_every_constraint_violation() {
    let engine = DeterministicEngine::new();
    let host = LocalEmbeddingsHost::start(ready_component(
        engine.clone(),
        LocalEmbeddingsLimits::default(),
    ))
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let base = |edit: fn(&mut serde_json::Value)| {
        let mut params = constraints(&lane);
        params["text"] = "hello".into();
        edit(&mut params);
        params
    };

    for (params, expected) in [
        (
            base(|p| p["model"] = "other-model".into()),
            "substitution_rejected",
        ),
        (
            base(|p| p["required_fingerprint"] = "different".into()),
            "substitution_rejected",
        ),
        (
            base(|p| p["required_epoch"] = 2.into()),
            "substitution_rejected",
        ),
        (
            base(|p| p["allow_equivalent"] = true.into()),
            "substitution_rejected",
        ),
        (
            base(|p| p["accept_declared"] = true.into()),
            "substitution_rejected",
        ),
        (
            base(|p| p["allow_equivalent"] = 1.into()),
            "schema_violation",
        ),
        (base(|p| p["text"] = 7.into()), "schema_violation"),
        (base(|p| p["text"] = "".into()), "schema_violation"),
        (base(|p| p["deadline_ms"] = 0.into()), "schema_violation"),
        (base(|p| p["unknown_extra"] = 1.into()), "schema_violation"),
        (
            base(|p| {
                p.as_object_mut().expect("object").remove("model");
            }),
            "schema_violation",
        ),
    ] {
        let frame = call(&mut client, channel, epoch, "embed.query", params).await;
        assert_eq!(frame.ty, TY_ERROR);
        assert_eq!(frame.error_code(), expected);
    }

    // Over-limit text is refused before hashing or inference.
    let mut params = constraints(&lane);
    params["text"] = "x".repeat(1024 * 1024 + 1).into();
    let frame = call(&mut client, channel, epoch, "embed.query", params).await;
    assert_eq!(frame.error_code(), "schema_violation");

    // The server rejects unsupported methods and malformed envelopes.
    let frame = call(
        &mut client,
        channel,
        epoch,
        "jobs.cancel",
        serde_json::json!({}),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    let corr = client.next_corr();
    client
        .send_frame(
            support::raw_client::TY_REQUEST,
            support::raw_client::FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            br#"{"method":"models.list","method":"embed.query"}"#,
        )
        .await
        .expect("send duplicate-key request");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.error_code(), "schema_violation");

    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "no invalid request may reach inference"
    );
    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn embed_batch_always_returns_a_job_descriptor() {
    let engine = DeterministicEngine::new();
    let host = LocalEmbeddingsHost::start(ready_component(
        engine.clone(),
        LocalEmbeddingsLimits::default(),
    ))
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let page = items(&[("item:0", "first text"), ("item:1", "second text")]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    let result = &frame.json()["result"];
    let job_id = result["job_id"].as_str().expect("job_id").to_owned();
    assert!(!job_id.is_empty());
    assert_eq!(result["request_key"], request_key(&lane, &page));
    assert_eq!(result["done"], false);
    assert!(result["retry_after_ms"].as_u64().expect("retry delay") > 0);
    assert!(
        result.get("vectors").is_none(),
        "vectors arrive only through embed.result"
    );

    // Vectors appear only through embed.result, in request order.
    let deadline = tokio::time::Instant::now() + BUDGET;
    let result = loop {
        let mut params = constraints(&lane);
        params["job_id"] = job_id.clone().into();
        params["request_key"] = request_key(&lane, &page).into();
        params["cursor"] = serde_json::Value::Null;
        let frame = call(&mut client, channel, epoch, "embed.result", params).await;
        let body = frame.json();
        if body["result"]["done"] == true {
            break body;
        }
        assert_eq!(body["result"]["done"], false);
        assert!(body["result"]["status"].is_string());
        assert!(
            tokio::time::Instant::now() < deadline,
            "job never became ready"
        );
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    };
    let vectors = result["result"]["vectors"].as_array().expect("vectors");
    assert_eq!(vectors.len(), 2);
    assert_eq!(vectors[0]["id"], "item:0");
    assert_eq!(vectors[0]["content_sha256"], sha256_hex("first text"));
    assert_eq!(vectors[1]["id"], "item:1");
    assert_eq!(result["result"]["fingerprint"], lane.fingerprint);
    assert!(result["result"].get("next_cursor").is_none());

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn full_job_admission_rejects_with_the_batch_retry_delay() {
    let engine = DeterministicEngine::new();
    let gate = engine.block_calls();
    let limits = LocalEmbeddingsLimits {
        max_queued_jobs: 1,
        retry_after_ms: 91,
        ..LocalEmbeddingsLimits::default()
    };
    let host = LocalEmbeddingsHost::start(ready_component(engine.clone(), limits)).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let running = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &items(&[("a", "running batch")])),
    )
    .await;
    assert!(running.json()["result"]["job_id"].is_string());
    let started_by = tokio::time::Instant::now() + BUDGET;
    while engine.calls.load(std::sync::atomic::Ordering::SeqCst) == 0 {
        assert!(
            tokio::time::Instant::now() < started_by,
            "the first batch never reached inference"
        );
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }

    let rejected = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &items(&[("b", "rejected batch")])),
    )
    .await;
    assert_eq!(rejected.ty, TY_ERROR);
    assert_eq!(rejected.error_code(), "queue_full");
    assert_eq!(rejected.json()["retry_after_ms"], 91);

    DeterministicEngine::release_calls(&gate);
    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn embed_batch_validation_rejects_over_limit_pages_and_admits_exact_boundaries() {
    let engine = DeterministicEngine::new();
    let limits = LocalEmbeddingsLimits {
        max_batch_items: 4,
        max_batch_text_bytes: 64,
        max_text_bytes: 32,
        ..Default::default()
    };
    let host = LocalEmbeddingsHost::start(ready_component(engine.clone(), limits)).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    // The server rejects a supplied content hash that differs from the hash computed from the content.
    let page = items(&[("item:0", "text")]);
    let mut params = batch_params(&lane, &page);
    params["items"][0]["content_sha256"] = sha256_hex("other text").into();
    let frame = call(&mut client, channel, epoch, "embed.batch", params).await;
    assert_eq!(frame.error_code(), "schema_violation");

    // The server rejects an invalid supplied request key.
    let mut params = batch_params(&lane, &page);
    params["request_key"] = sha256_hex("not the canonical key").into();
    let frame = call(&mut client, channel, epoch, "embed.batch", params).await;
    assert_eq!(frame.error_code(), "schema_violation");

    // The server rejects duplicate item IDs.
    let page = items(&[("dup", "a"), ("dup", "b")]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    // The server rejects batches with more items than the count bound.
    let page = items(&[("a", "1"), ("b", "2"), ("c", "3"), ("d", "4"), ("e", "5")]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    // The server rejects text that exceeds the per-text bound.
    let long = "x".repeat(33);
    let page = items(&[("a", long.as_str())]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    // The server rejects batches whose aggregate text exceeds the batch bound.
    let chunk = "y".repeat(32);
    let page = items(&[("a", chunk.as_str()), ("b", chunk.as_str()), ("c", "z")]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "rejected batches must not run inference"
    );

    // A page at exactly the item count and byte bounds admits.
    let sixteen = "z".repeat(16);
    let page = items(&[
        ("a", sixteen.as_str()),
        ("b", sixteen.as_str()),
        ("c", sixteen.as_str()),
        ("d", sixteen.as_str()),
    ]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    assert!(
        frame.json()["result"]["job_id"].is_string(),
        "exact count and byte boundaries admit"
    );
    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn equal_replays_reuse_one_job_and_one_inference() {
    let engine = DeterministicEngine::new();
    let host = LocalEmbeddingsHost::start(ready_component(
        engine.clone(),
        LocalEmbeddingsLimits::default(),
    ))
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    engine.set_delay(std::time::Duration::from_millis(100));
    let page = items(&[("item:0", "replay me")]);
    let params = batch_params(&lane, &page);

    // Replays received while a job is queued or running do not rerun the job.
    let first = call(&mut client, channel, epoch, "embed.batch", params.clone()).await;
    let job_id = first.json()["result"]["job_id"]
        .as_str()
        .expect("job")
        .to_owned();
    let second = call(&mut client, channel, epoch, "embed.batch", params.clone()).await;
    assert_eq!(second.json()["result"]["job_id"], job_id.as_str());

    // Replays after completion return the completed result without rerunning the job.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let third = call(&mut client, channel, epoch, "embed.batch", params.clone()).await;
    assert_eq!(third.json()["result"]["job_id"], job_id.as_str());
    assert_eq!(third.json()["result"]["status"], "ready");

    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "equal replays run inference exactly once"
    );

    // Resending a retained key over changed order, IDs, texts, or hashes is classified against the retained payload before the canonical-key check, so it is an idempotency conflict and never reruns the job.
    for other in [
        items(&[("item:0", "different text")]),
        items(&[("item:1", "replay me")]),
        items(&[("item:0", "replay me"), ("item:1", "extra")]),
    ] {
        let mut conflicting = batch_params(&lane, &other);
        conflicting["request_key"] = request_key(&lane, &page).into();
        let frame = call(&mut client, channel, epoch, "embed.batch", conflicting).await;
        assert_eq!(frame.error_code(), "idempotency_conflict");
    }
    // An unretained key that fails the canonical check is a malformed request.
    let mut fresh = batch_params(&lane, &items(&[("item:9", "fresh text")]));
    fresh["request_key"] = sha256_hex("some other key").into();
    let frame = call(&mut client, channel, epoch, "embed.batch", fresh).await;
    assert_eq!(frame.error_code(), "schema_violation");
    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "conflicts never replace or rerun the retained job"
    );

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn result_pages_preserve_order_and_cursor_discipline() {
    let engine = DeterministicEngine::new();
    let limits = LocalEmbeddingsLimits {
        max_page_vectors: 2,
        ..Default::default()
    };
    let host = LocalEmbeddingsHost::start(ready_component(engine, limits)).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let page = items(&[
        ("i0", "text zero"),
        ("i1", "text one"),
        ("i2", "text two"),
        ("i3", "text three"),
        ("i4", "text four"),
    ]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    let job_id = frame.json()["result"]["job_id"]
        .as_str()
        .expect("job")
        .to_owned();
    let key = request_key(&lane, &page);

    let poll = |cursor: serde_json::Value| {
        let mut params = constraints(&lane);
        params["job_id"] = job_id.clone().into();
        params["request_key"] = key.clone().into();
        params["cursor"] = cursor;
        params
    };

    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        let frame = call(
            &mut client,
            channel,
            epoch,
            "embed.result",
            poll(serde_json::Value::Null),
        )
        .await;
        if frame.json()["result"]["vectors"].is_array() {
            break;
        }
        assert!(tokio::time::Instant::now() < deadline);
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }

    // Boundary 4 is a legal page start, but a cursor built by hand carries no authenticator and never resolves.
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.result",
        poll(serde_json::Value::String(format!("{job_id}:4"))),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    let mut collected = Vec::new();
    let mut cursor = serde_json::Value::Null;
    let mut issued_second_page_cursor = None;
    let mut pages = 0;
    loop {
        let frame = call(
            &mut client,
            channel,
            epoch,
            "embed.result",
            poll(cursor.clone()),
        )
        .await;
        let body = frame.json();
        let result = &body["result"];
        pages += 1;
        for vector in result["vectors"].as_array().expect("vectors") {
            collected.push(vector["id"].as_str().expect("id").to_owned());
        }
        if result["done"] == true {
            assert!(result.get("next_cursor").is_none());
            break;
        }
        assert_eq!(result["done"], false);
        cursor = result["next_cursor"].clone();
        assert!(cursor.is_string(), "non-final pages carry a cursor");
        issued_second_page_cursor.get_or_insert_with(|| cursor.clone());
    }
    assert_eq!(pages, 3);
    assert_eq!(collected, vec!["i0", "i1", "i2", "i3", "i4"]);

    // Malformed, cross-job, past-end, and non-canonical cursors are schema violations.
    // `+2` and `02` are alternate encodings for boundary `2`, which the cursor schema rejects.
    for bad in [
        serde_json::Value::String("not-a-cursor".to_owned()),
        serde_json::Value::String(format!("{job_id}:3")),
        serde_json::Value::String(format!("{job_id}:999")),
        serde_json::Value::String("ffffffffffffffff-9:2".to_owned()),
        serde_json::Value::String(format!("{job_id}:+2")),
        serde_json::Value::String(format!("{job_id}:02")),
        serde_json::Value::String(format!("{job_id}:")),
    ] {
        let frame = call(&mut client, channel, epoch, "embed.result", poll(bad)).await;
        assert_eq!(frame.error_code(), "schema_violation");
    }

    // Re-reading a previously issued cursor is allowed when a lost response is retried with it.
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.result",
        poll(issued_second_page_cursor.expect("the first page issued a cursor")),
    )
    .await;
    let body = frame.json();
    assert_eq!(body["result"]["vectors"][0]["id"], "i2");

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn maximum_page_with_escaped_ids_fits_its_output_reservation() {
    let engine = DeterministicEngine::new();
    let lane = test_lane();
    let page: Vec<(String, String)> = (0..16)
        .map(|index| {
            let id = format!("{}{index:04x}", "\"\\\n\u{0001}".repeat(63));
            assert_eq!(id.len(), 256);
            (id, format!("text {index}"))
        })
        .collect();
    let vectors: Vec<Vec<f32>> = page
        .iter()
        .map(|(_, text)| engine.vector_for(text))
        .collect();
    let hashes: Vec<String> = page.iter().map(|(_, text)| sha256_hex(text)).collect();
    let views: Vec<protocol::VectorItemView<'_>> = page
        .iter()
        .zip(&hashes)
        .zip(&vectors)
        .map(|(((id, _), hash), vector)| protocol::VectorItemView {
            id,
            content_sha256: hash,
            vector,
        })
        .collect();
    let reservation = protocol::vector_body_reservation(&lane, &views, None);
    let mut encoded = Vec::new();
    protocol::write_vector_body(&mut encoded, &lane, &views, true, None)
        .expect("vector body serializes");
    assert!(
        encoded.len() <= reservation,
        "encoded body {} exceeds reservation {reservation}",
        encoded.len()
    );

    let host =
        LocalEmbeddingsHost::start(ready_component(engine, LocalEmbeddingsLimits::default())).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    let job_id = frame.json()["result"]["job_id"]
        .as_str()
        .expect("job")
        .to_owned();
    let key = request_key(&lane, &page);
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        let mut params = constraints(&lane);
        params["job_id"] = job_id.clone().into();
        params["request_key"] = key.clone().into();
        params["cursor"] = serde_json::Value::Null;
        let frame = call(&mut client, channel, epoch, "embed.result", params).await;
        assert_ne!(frame.ty, TY_ERROR, "escaped IDs must not exhaust output");
        let body = frame.json();
        if let Some(vectors) = body["result"]["vectors"].as_array() {
            assert_eq!(vectors.len(), page.len());
            for (actual, (expected, _)) in vectors.iter().zip(&page) {
                assert_eq!(actual["id"], expected.as_str());
            }
            break;
        }
        assert!(tokio::time::Instant::now() < deadline, "job never ready");
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }

    host.shutdown().await.expect("graceful shutdown");
}

/// The manifest permits any 128-byte model name.
/// Control characters in model names serialize as six-byte JSON escapes.
/// The reservation charges the serialized body length.
/// Charging source bytes undercounts the reservation by 640 bytes.
/// Control-character escapes add 640 bytes to the serialized model name.
#[test]
fn a_model_name_needing_escapes_fits_its_output_reservation() {
    let engine = DeterministicEngine::new();
    let mut lane = test_lane();
    lane.model = "\u{0001}".repeat(128);
    assert_eq!(lane.model.len(), 128, "the manifest model-name maximum");

    let hash = sha256_hex("text");
    let vector = engine.vector_for("text");
    let views = [protocol::VectorItemView {
        id: "i0",
        content_sha256: &hash,
        vector: &vector,
    }];

    let reservation = protocol::vector_body_reservation(&lane, &views, None);
    let mut encoded = Vec::new();
    protocol::write_vector_body(&mut encoded, &lane, &views, true, None)
        .expect("vector body serializes");
    assert!(
        encoded.len() <= reservation,
        "encoded body {} exceeds reservation {reservation}",
        encoded.len()
    );
}

#[tokio::test]
async fn embed_result_distinguishes_unknown_jobs_from_wrong_keys() {
    let engine = DeterministicEngine::new();
    let host =
        LocalEmbeddingsHost::start(ready_component(engine, LocalEmbeddingsLimits::default())).await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let page = items(&[("item:0", "keyed text")]);
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.batch",
        batch_params(&lane, &page),
    )
    .await;
    let live_job = frame.json()["result"]["job_id"]
        .as_str()
        .expect("job")
        .to_owned();

    let poll = |job_id: &str, key: &str| {
        let mut params = constraints(&lane);
        params["job_id"] = job_id.into();
        params["request_key"] = sha256_hex(key).into();
        params["cursor"] = serde_json::Value::Null;
        params
    };

    // Unknown, foreign-incarnation, and malformed job IDs never resolve to this module's jobs.
    for job_id in ["deadbeefdeadbeef-1", "0011223344556677-42", "no-dash-here"] {
        let frame = call(
            &mut client,
            channel,
            epoch,
            "embed.result",
            poll(job_id, "any"),
        )
        .await;
        assert_eq!(frame.error_code(), "module_restarted", "job {job_id}");
    }

    // A live job polled with a key other than its own is a malformed request, not a restart.
    let frame = call(
        &mut client,
        channel,
        epoch,
        "embed.result",
        poll(&live_job, "a different key"),
    )
    .await;
    assert_eq!(frame.error_code(), "schema_violation");

    host.shutdown().await.expect("graceful shutdown");
}

/// Rejecting an unknown field before its value leaves the value unread.
#[test]
fn an_unknown_top_level_field_is_rejected_without_reading_its_value() {
    let lane = test_lane();
    let limits = LocalEmbeddingsLimits::default();

    let elements = 4 * 1024 * 1024;
    let mut body = Vec::with_capacity(elements * 2 + 64);
    body.extend_from_slice(br#"{"method":"models.list","x":["#);
    for _ in 0..elements {
        body.extend_from_slice(b"0,");
    }
    body.truncate(body.len() - 1);
    body.extend_from_slice(b"]}");
    assert!(
        body.len() < 32 * 1024 * 1024,
        "the payload must stay under the body cap so the schema is the rejecting rule"
    );

    let error = protocol::parse_request_unreserved(&body, false, &lane, &limits)
        .expect_err("a field outside the request envelope is refused");
    assert_eq!(error.code, "schema_violation");

    // The parser rejects an unknown field before validating the remaining request.
    let accepted =
        protocol::parse_request_unreserved(br#"{"method":"models.list"}"#, false, &lane, &limits)
            .expect("the envelope without out-of-schema fields is accepted");
    assert_eq!(accepted, protocol::Request::ModelsList);
}

/// Requests nested nine levels deep reach the depth preflight.
/// The depth preflight rejects requests with `params` before `method` and delimiters in strings.
/// String content never counts toward depth.
#[tokio::test]
async fn a_routed_depth_nine_request_is_a_schema_violation() {
    let engine = DeterministicEngine::new();
    let host = LocalEmbeddingsHost::start(ready_component(
        engine.clone(),
        LocalEmbeddingsLimits::default(),
    ))
    .await;
    let mut client = host.client().await;
    let (channel, epoch) = open_local_embeddings_route(&mut client).await;
    let lane = test_lane();

    let depth9: &[u8] =
        br#"{"params":{"a":"}}}}{{{{","b":{"c":{"d":{"e":{"f":{"g":1}}}}}},"method":"embed.query"}"#;
    let corr = client.next_corr();
    client
        .send_frame(
            support::raw_client::TY_REQUEST,
            support::raw_client::FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            depth9,
        )
        .await
        .expect("send depth-nine request");
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("terminal");
    assert_eq!(frame.error_code(), "schema_violation");

    // String content never counts toward depth.
    let mut params = constraints(&lane);
    params["text"] = "}}}}}}}}{{{{[[[[]]]]".into();
    let frame = call(&mut client, channel, epoch, "embed.query", params).await;
    assert_eq!(frame.json()["result"]["done"], true);

    assert_eq!(
        engine.calls.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "the depth-nine request must never reach inference"
    );
    host.shutdown().await.expect("graceful shutdown");
}
